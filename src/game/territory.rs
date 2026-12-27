//! Territory Engine: the board remembers where you have been, and
//! closing a loop claims what is inside it.
//!
//! Playtest evidence (2026-12-27, headless autopilot, release,
//! 20000 ticks x 5 seeds): `SinglePlayer` seed 7 ended `GameOver`
//! after 1097 ticks with only 16 food and a longest food gap of
//! 405 ticks; seed 1 went 181 ticks between foods. In those gaps
//! the snake traverses most of the board and the board shows
//! nothing for it — traversal is dead time between pickups, and
//! the score ledger stays pickup-dominated (1184 of seed 1's
//! 1850). Rivals already steal food (17 stolen in both runs) but
//! leave no mark either. `TurfWar` mode proved painting is fun,
//! then locked it inside one mode.
//!
//! The Territory Engine generalises painting vertically, for
//! every mode the arena director supports at once:
//!
//! * **Ink.** Your head paints every cell it crosses emerald;
//!   each live rival paints in its own personality color. Paint
//!   fades over ~700 ticks (rivals ~500), so the map is a
//!   living record of the last minute of routing, not a
//!   permanent mural. Crossing rival paint steals the cell;
//!   rivals crossing yours steal it back. `K` toggles the
//!   overlay for players who want the clean floor.
//! * **Enclosure.** When your ink (plus the border and solid
//!   obstacles) forms a closed loop, everything inside is
//!   claimed at once as fortified turf — brighter, and it lasts
//!   twice as long. Enclosures of 8+ cells pay points per cell (at most once per 300 ticks)
//!   (capped), so drawing a deliberate loop around a corner of
//!   the board is a real verb with a real payoff, and the long
//!   food gaps become route-drawing instead of wandering. A
//!   "loop" that would claim over 40% of the board is a board
//!   split, not an enclosure, and claims nothing.
//! * **Milestones.** Holding 10/25/40/55/70/85% of the interior
//!   pays once each per run and charges the Reflex meter, so
//!   coverage is a progression track beside food — and rival
//!   paint visibly eats into it.
//!
//! Pure grid arithmetic, no RNG: seeded runs stay seeded, and
//! the same route paints identically in the terminal, on the
//! web, and in the playtest harness. Plain painting pays no
//! points (only enclosures and milestones do, and only once the
//! snake is long enough to be drawing loops on purpose), so
//! staged movement tests keep their exact scores.

use std::collections::{HashSet, VecDeque};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::{Game, GameMode, GameState};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Owner code for unpainted floor.
pub const TURF_NONE: u8 = 0;
/// Owner code for the player's ink.
pub const TURF_PLAYER: u8 = 1;
/// Owner code for rival `i` is `TURF_RIVAL_BASE + i`.
pub const TURF_RIVAL_BASE: u8 = 2;
/// Most owners tracked (player + three rivals).
pub const TURF_OWNERS: usize = 5;
/// Ticks player paint survives without being refreshed.
pub const TERRITORY_PLAYER_TTL: u16 = 700;
/// Ticks rival paint survives; your map outlasts theirs.
pub const TERRITORY_RIVAL_TTL: u16 = 500;
/// Ticks fortified (enclosed) turf survives.
pub const TERRITORY_FORTIFIED_TTL: u16 = 1400;
/// Smallest enclosure that pays points and announces itself.
pub const TERRITORY_ENCLOSE_MIN_CELLS: u32 = 8;
/// Points per enclosed cell.
pub const TERRITORY_ENCLOSE_POINTS_PER_CELL: u32 = 1;
/// Cap on one enclosure's points, so one huge loop cannot
/// outpay the whole food economy.
pub const TERRITORY_ENCLOSE_POINTS_CAP: u32 = 100;
/// Minimum ticks between paid enclosures.
///
/// Playtest evidence: without it, ink plus arena walls closed
/// 43 paid loops in one 1036-tick run for more points than the
/// rest of the score combined. Claims still happen during the
/// cooldown — only the payout, fanfare, and Reflex charge wait.
pub const TERRITORY_ENCLOSE_POINTS_COOLDOWN_TICKS: u64 = 300;
/// An enclosure larger than this share of the interior is a
/// board split, not a loop, and claims nothing.
pub const TERRITORY_ENCLOSE_MAX_SHARE_PERCENT: u32 = 40;
/// Minimum body length for enclosure/milestone points: a short
/// snake crossing its own trail is an accident, not cartography,
/// and staged tests keep their exact scores.
pub const TERRITORY_POINTS_MIN_BODY: usize = 6;
/// Coverage milestones (percent of interior), paid once each.
pub const TERRITORY_MILESTONES: [u32; 6] = [10, 25, 40, 55, 70, 85];
/// Reflex charge a milestone grants.
pub const TERRITORY_MILESTONE_REFLEX_FILL: f32 = 15.0;
/// Reflex charge an enclosure grants.
pub const TERRITORY_ENCLOSE_REFLEX_FILL: f32 = 10.0;

/// Points a coverage milestone pays.
#[must_use]
pub const fn milestone_points(percent: u32) -> u32 {
    match percent {
        10 => 10,
        25 => 20,
        40 => 35,
        55 => 55,
        70 => 85,
        85 => 130,
        _ => 0,
    }
}

/// Points an enclosure of `cells` pays.
#[must_use]
pub const fn enclosure_points(cells: u32) -> u32 {
    let points = cells * TERRITORY_ENCLOSE_POINTS_PER_CELL;
    if points > TERRITORY_ENCLOSE_POINTS_CAP {
        TERRITORY_ENCLOSE_POINTS_CAP
    } else {
        points
    }
}

/// What one paint stroke did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintOutcome {
    /// Border / off-board cell: nothing painted.
    Ignored,
    /// The cell was unpainted.
    New,
    /// The cell already held this owner's paint; ttl refreshed.
    Refreshed,
    /// The cell held another owner's paint and changed hands.
    Stolen { from: u8 },
}

/// A territory moment `Game` should celebrate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerritoryEvent {
    /// A loop closed and claimed `cells` at once.
    Enclosed {
        cells: u32,
        points: u32,
        at: Point,
    },
    /// Coverage crossed a milestone percent.
    Milestone { percent: u32, points: u32 },
}

/// The whole territory state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Territory {
    /// Overlay visible; `K` toggles. Survives [`Territory::reset`].
    pub visible: bool,
    /// Board dimensions the grid was built for.
    pub width: u16,
    pub height: u16,
    /// Owner code per cell, row-major (`width * height`).
    pub owners: Vec<u8>,
    /// Ticks of paint life left per cell.
    pub ttl: Vec<u16>,
    /// Fortified (enclosure-claimed) flag per cell.
    pub fortified: Vec<bool>,
    /// Live painted cells per owner code.
    pub counts: [u32; TURF_OWNERS],
    /// Where the player's head painted last tick, so a sprint's
    /// skipped cell still gets inked.
    pub last_head: Option<Point>,
    /// Bitmask over [`TERRITORY_MILESTONES`] already paid.
    pub milestones_paid: u32,
    /// Peak player coverage, permille of the interior.
    pub peak_permille: u32,
    pub painted_total: u32,
    pub stolen_from_rivals: u32,
    pub lost_to_rivals: u32,
    pub faded_total: u32,
    pub enclosures: u32,
    pub enclosed_cells_total: u32,
    pub best_enclosure: u32,
    pub points_total: u32,
    pub toggles: u32,
    pub last_enclosure_tick: Option<u64>,
    /// Tick of the last *paid* enclosure, for the payout cooldown.
    pub last_paid_enclosure_tick: Option<u64>,
}

impl Default for Territory {
    fn default() -> Self {
        Self {
            visible: true,
            width: 0,
            height: 0,
            owners: Vec::new(),
            ttl: Vec::new(),
            fortified: Vec::new(),
            counts: [0; TURF_OWNERS],
            last_head: None,
            milestones_paid: 0,
            peak_permille: 0,
            painted_total: 0,
            stolen_from_rivals: 0,
            lost_to_rivals: 0,
            faded_total: 0,
            enclosures: 0,
            enclosed_cells_total: 0,
            best_enclosure: 0,
            points_total: 0,
            toggles: 0,
            last_enclosure_tick: None,
            last_paid_enclosure_tick: None,
        }
    }
}

impl Territory {
    /// Modes where the floor is a shared arena (same set as the
    /// Reflex guard; `TurfWar` keeps its own authored painting).
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// New run: grid and statistics reset; the overlay preference
    /// stays.
    pub fn reset(&mut self) {
        let visible = self.visible;
        *self = Self::default();
        self.visible = visible;
    }

    /// Toggle the overlay (`K`). Returns the new visibility.
    pub const fn toggle(&mut self) -> bool {
        self.visible = !self.visible;
        self.toggles = self.toggles.saturating_add(1);
        self.visible
    }

    /// Size the grid to the board, clearing it when the board
    /// changed shape (mode switch, save from another board).
    pub fn ensure_board(&mut self, width: u16, height: u16) {
        if self.width == width
            && self.height == height
            && self.owners.len() == usize::from(width) * usize::from(height)
        {
            return;
        }
        self.width = width;
        self.height = height;
        let cells = usize::from(width) * usize::from(height);
        self.owners = vec![TURF_NONE; cells];
        self.ttl = vec![0; cells];
        self.fortified = vec![false; cells];
        self.counts = [0; TURF_OWNERS];
        self.last_head = None;
    }

    /// Paintable interior cells (border ring excluded).
    #[must_use]
    pub const fn interior_cells(&self) -> u32 {
        let w = self.width.saturating_sub(2) as u32;
        let h = self.height.saturating_sub(2) as u32;
        w * h
    }

    fn index(&self, point: Point) -> Option<usize> {
        if point.x == 0
            || point.y == 0
            || point.x >= self.width.saturating_sub(1)
            || point.y >= self.height.saturating_sub(1)
        {
            return None;
        }
        Some(usize::from(point.y) * usize::from(self.width) + usize::from(point.x))
    }

    /// Owner code at `point` ([`TURF_NONE`] off-grid / border).
    #[must_use]
    pub fn owner_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|i| self.owners.get(i).copied())
            .unwrap_or(TURF_NONE)
    }

    /// Whether `point` is fortified (enclosure-claimed) turf.
    #[must_use]
    pub fn is_fortified(&self, point: Point) -> bool {
        self.index(point)
            .and_then(|i| self.fortified.get(i).copied())
            .unwrap_or(false)
    }

    /// Paint freshness at `point`, 0.0 (gone) ..= 1.0 (fresh),
    /// for rendering alpha.
    #[must_use]
    pub fn fade_at(&self, point: Point) -> f32 {
        let Some(i) = self.index(point) else {
            return 0.0;
        };
        let owner = self.owners.get(i).copied().unwrap_or(TURF_NONE);
        if owner == TURF_NONE {
            return 0.0;
        }
        let max = if self.fortified.get(i).copied().unwrap_or(false) {
            TERRITORY_FORTIFIED_TTL
        } else if owner == TURF_PLAYER {
            TERRITORY_PLAYER_TTL
        } else {
            TERRITORY_RIVAL_TTL
        };
        let left = self.ttl.get(i).copied().unwrap_or(0);
        (f32::from(left) / f32::from(max)).clamp(0.0, 1.0)
    }

    /// Live cells held by `owner`.
    #[must_use]
    pub fn cells_of(&self, owner: u8) -> u32 {
        self.counts
            .get(usize::from(owner))
            .copied()
            .unwrap_or(0)
    }

    /// Live cells held by all rivals together.
    #[must_use]
    pub fn rival_cells(&self) -> u32 {
        self.counts[TURF_RIVAL_BASE as usize..].iter().sum()
    }

    /// Player coverage, permille of the interior.
    #[must_use]
    pub fn coverage_permille(&self) -> u32 {
        let interior = self.interior_cells();
        if interior == 0 {
            return 0;
        }
        self.cells_of(TURF_PLAYER) * 1000 / interior
    }

    /// Player coverage, whole percent of the interior.
    #[must_use]
    pub fn coverage_percent(&self) -> u32 {
        self.coverage_permille() / 10
    }

    /// Ink color for an owner code: emerald for the player, the
    /// rival personality colors for rivals.
    #[must_use]
    pub const fn color(owner: u8) -> (u8, u8, u8) {
        match owner {
            TURF_PLAYER => (64, 230, 160),
            2 => (255, 80, 220),
            3 => (80, 140, 255),
            4 => (255, 170, 40),
            _ => (120, 120, 120),
        }
    }

    fn set_cell(&mut self, i: usize, owner: u8, ttl: u16, fortified: bool) {
        let old = self.owners[i];
        if old != TURF_NONE
            && old != owner
            && let Some(count) = self.counts.get_mut(usize::from(old))
        {
            *count = count.saturating_sub(1);
        }
        if old != owner
            && let Some(count) = self.counts.get_mut(usize::from(owner))
        {
            *count = count.saturating_add(1);
        }
        self.owners[i] = owner;
        self.ttl[i] = ttl;
        self.fortified[i] = fortified;
    }

    /// Paint one cell for `owner`. Plain painting is free and
    /// scoreless; only enclosures and milestones pay.
    pub fn paint(&mut self, point: Point, owner: u8) -> PaintOutcome {
        let Some(i) = self.index(point) else {
            return PaintOutcome::Ignored;
        };
        let ttl = if owner == TURF_PLAYER {
            TERRITORY_PLAYER_TTL
        } else {
            TERRITORY_RIVAL_TTL
        };
        let old = self.owners[i];
        if old == owner {
            // Refresh, but never downgrade fortified turf by
            // merely crossing it.
            if self.fortified[i] {
                self.ttl[i] = self.ttl[i].max(TERRITORY_FORTIFIED_TTL);
            } else {
                self.ttl[i] = ttl;
            }
            return PaintOutcome::Refreshed;
        }
        self.set_cell(i, owner, ttl, false);
        if owner == TURF_PLAYER {
            self.painted_total = self.painted_total.saturating_add(1);
            if old != TURF_NONE {
                self.stolen_from_rivals = self.stolen_from_rivals.saturating_add(1);
            }
        } else if old == TURF_PLAYER {
            self.lost_to_rivals = self.lost_to_rivals.saturating_add(1);
        }
        self.note_peak();
        if old == TURF_NONE {
            PaintOutcome::New
        } else {
            PaintOutcome::Stolen { from: old }
        }
    }

    fn note_peak(&mut self) {
        self.peak_permille = self.peak_permille.max(self.coverage_permille());
    }

    /// Age every painted cell by one tick; expired paint fades
    /// back to bare floor.
    pub fn decay_tick(&mut self) {
        for i in 0..self.owners.len() {
            if self.owners[i] == TURF_NONE {
                continue;
            }
            self.ttl[i] = self.ttl[i].saturating_sub(1);
            if self.ttl[i] == 0 {
                let old = self.owners[i];
                if let Some(count) = self.counts.get_mut(usize::from(old)) {
                    *count = count.saturating_sub(1);
                }
                self.owners[i] = TURF_NONE;
                self.fortified[i] = false;
                self.faded_total = self.faded_total.saturating_add(1);
            }
        }
    }

    /// Claim everything the player's ink encloses. Flood-fills
    /// from the interior border through cells that are neither
    /// player paint nor solid `blocked` cells; whatever the
    /// flood cannot reach is inside a loop and becomes fortified
    /// player turf. Returns the claimed cells (empty when the
    /// ink encloses nothing, or when the "enclosure" is really
    /// a board split larger than
    /// [`TERRITORY_ENCLOSE_MAX_SHARE_PERCENT`]).
    #[must_use]
    pub fn claim_enclosed(&mut self, blocked: &HashSet<Point>) -> Vec<Point> {
        if self.width < 3 || self.height < 3 {
            return Vec::new();
        }
        let (w, h) = (self.width, self.height);
        let mut reached = vec![false; usize::from(w) * usize::from(h)];
        let mut queue: VecDeque<Point> = VecDeque::new();
        let seed = |point: Point,
                        owners: &[u8],
                        reached: &mut [bool],
                        queue: &mut VecDeque<Point>| {
            let i = usize::from(point.y) * usize::from(w) + usize::from(point.x);
            if reached[i] || owners[i] == TURF_PLAYER || blocked.contains(&point) {
                return;
            }
            reached[i] = true;
            queue.push_back(point);
        };
        for x in 1..w - 1 {
            seed(Point { x, y: 1 }, &self.owners, &mut reached, &mut queue);
            seed(
                Point { x, y: h - 2 },
                &self.owners,
                &mut reached,
                &mut queue,
            );
        }
        for y in 1..h - 1 {
            seed(Point { x: 1, y }, &self.owners, &mut reached, &mut queue);
            seed(
                Point { x: w - 2, y },
                &self.owners,
                &mut reached,
                &mut queue,
            );
        }
        while let Some(cell) = queue.pop_front() {
            for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "neighbors are clamped to the interior below"
                )]
                let next = Point {
                    x: (i32::from(cell.x) + dx) as u16,
                    y: (i32::from(cell.y) + dy) as u16,
                };
                if next.x == 0 || next.y == 0 || next.x >= w - 1 || next.y >= h - 1 {
                    continue;
                }
                seed(next, &self.owners, &mut reached, &mut queue);
            }
        }
        let mut enclosed: Vec<Point> = Vec::new();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let point = Point { x, y };
                let i = usize::from(y) * usize::from(w) + usize::from(x);
                if !reached[i]
                    && self.owners[i] != TURF_PLAYER
                    && !blocked.contains(&point)
                {
                    enclosed.push(point);
                }
            }
        }
        let interior = self.interior_cells();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "enclosed cells are board-sized"
        )]
        let cells = enclosed.len() as u32;
        if cells == 0
            || interior == 0
            || cells * 100 > interior * TERRITORY_ENCLOSE_MAX_SHARE_PERCENT
        {
            return Vec::new();
        }
        for &point in &enclosed {
            if let Some(i) = self.index(point) {
                let old = self.owners[i];
                if old != TURF_NONE {
                    self.stolen_from_rivals =
                        self.stolen_from_rivals.saturating_add(1);
                }
                self.set_cell(i, TURF_PLAYER, TERRITORY_FORTIFIED_TTL, true);
            }
        }
        self.note_peak();
        enclosed
    }

    /// Record a settled enclosure for the summary. Returns its
    /// points (0 for a sub-threshold pocket).
    pub fn settle_enclosure(&mut self, cells: u32, tick: u64) -> u32 {
        if cells == 0 {
            return 0;
        }
        self.enclosures = self.enclosures.saturating_add(1);
        self.enclosed_cells_total =
            self.enclosed_cells_total.saturating_add(cells);
        self.best_enclosure = self.best_enclosure.max(cells);
        self.last_enclosure_tick = Some(tick);
        let cooled = self.last_paid_enclosure_tick.is_none_or(|last| {
            tick.saturating_sub(last) >= TERRITORY_ENCLOSE_POINTS_COOLDOWN_TICKS
        });
        let points = if cells >= TERRITORY_ENCLOSE_MIN_CELLS && cooled {
            self.last_paid_enclosure_tick = Some(tick);
            enclosure_points(cells)
        } else {
            0
        };
        self.points_total = self.points_total.saturating_add(points);
        points
    }

    /// Milestones crossed by current coverage and not yet paid.
    /// Marks them paid and returns `(percent, points)` pairs.
    pub fn take_milestones(&mut self) -> Vec<(u32, u32)> {
        let coverage = self.coverage_percent();
        let mut paid = Vec::new();
        for (index, &percent) in TERRITORY_MILESTONES.iter().enumerate() {
            let bit = 1u32 << index;
            if coverage >= percent && self.milestones_paid & bit == 0 {
                self.milestones_paid |= bit;
                let points = milestone_points(percent);
                self.points_total = self.points_total.saturating_add(points);
                paid.push((percent, points));
            }
        }
        paid
    }

    /// An enclosure landed recently enough to hold HUD priority.
    #[must_use]
    pub fn recently_enclosed(&self, tick: u64) -> bool {
        self.last_enclosure_tick
            .is_some_and(|last| tick.saturating_sub(last) <= 90)
    }

    /// Cartographer rank from peak coverage, for the summary.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match self.peak_permille {
            0..=99 => "Doodler",
            100..=249 => "Trailblazer",
            250..=399 => "Cartographer",
            400..=549 => "Landlord",
            550..=699 => "Sovereign",
            _ => "The Whole Map",
        }
    }

    /// HUD fragment, e.g. `🖌 turf 23% (rivals 9%) [K]`.
    /// Always non-empty while supported, so the verb is
    /// discoverable; hidden says how to bring it back.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.visible {
            return "\u{1f58c} turf off [K]".to_string();
        }
        let mut label = format!("\u{1f58c} turf {}%", self.coverage_percent());
        let interior = self.interior_cells();
        if interior > 0 && self.rival_cells() > 0 {
            let _ = write!(
                label,
                " (rivals {}%)",
                self.rival_cells() * 100 / interior
            );
        }
        if self.enclosures > 0 {
            let _ = write!(label, " · {} loops", self.enclosures);
        }
        label.push_str(" [K]");
        label
    }

    /// Game-over summary lines. Empty when nothing was painted:
    /// a quiet run stays quiet.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.painted_total == 0 && self.enclosures == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Territory {}: peak {}% of the board, {} enclosure(s) claiming {} cells (best {}) for {} pts",
            self.rank(),
            self.peak_permille / 10,
            self.enclosures,
            self.enclosed_cells_total,
            self.best_enclosure,
            self.points_total,
        )];
        if self.stolen_from_rivals > 0 || self.lost_to_rivals > 0 {
            lines.push(format!(
                "Turf war: stole {} cell(s) from rivals, lost {} to them; {} faded",
                self.stolen_from_rivals, self.lost_to_rivals, self.faded_total
            ));
        }
        lines
    }
}

impl Game {
    /// Toggle the territory overlay (`K`), with the usual audio
    /// + narration + chat confirmation.
    pub fn toggle_territory(&mut self) -> bool {
        let visible = self.territory.toggle();
        self.emit_audio(AudioEvent::Territory {
            moment: 0,
            detail: u8::from(visible),
        });
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Territory,
            if visible {
                "Territory overlay on: your ink paints the board, loops claim what they enclose"
                    .to_string()
            } else {
                "Territory overlay off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Territory: {} (K toggles the ink overlay; close a loop to claim its inside).",
                if visible { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        visible
    }

    /// Territory tick (see `territory.rs`): fade old paint, ink
    /// the player's head path and each live rival's head, claim
    /// anything the ink now encloses, and pay coverage
    /// milestones. Runs after rivals move so their ink lands
    /// where they actually are.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fade, ink, enclose, milestones, celebrate"
    )]
    pub(crate) fn update_territory(&mut self) {
        if self.state != GameState::Playing
            || !Territory::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.territory.ensure_board(self.width, self.height);
        self.territory.decay_tick();

        // Ink the head, plus the cell a sprint tick skipped.
        let head = self.snake.head();
        let mut player_new = false;
        if let Some(last) = self.territory.last_head {
            let dx = i32::from(head.x) - i32::from(last.x);
            let dy = i32::from(head.y) - i32::from(last.y);
            if dx.abs() + dy.abs() == 2 {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "midpoint of two board cells is on the board"
                )]
                let mid = Point {
                    x: (i32::from(last.x) + dx / 2) as u16,
                    y: (i32::from(last.y) + dy / 2) as u16,
                };
                player_new |= matches!(
                    self.territory.paint(mid, TURF_PLAYER),
                    PaintOutcome::New | PaintOutcome::Stolen { .. }
                );
            }
        }
        player_new |= matches!(
            self.territory.paint(head, TURF_PLAYER),
            PaintOutcome::New | PaintOutcome::Stolen { .. }
        );
        self.territory.last_head = Some(head);

        // Rivals ink in their own colors; crossing your paint
        // steals it, exactly as yours steals theirs.
        for (index, rival) in self.rivals.rivals.iter().enumerate() {
            if !rival.alive {
                continue;
            }
            if let Some(rival_head) = rival.head() {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "at most three rivals"
                )]
                let owner = TURF_RIVAL_BASE + index as u8;
                self.territory.paint(rival_head, owner);
            }
        }

        let mut events: Vec<TerritoryEvent> = Vec::new();
        if player_new {
            let enclosed = self.territory.claim_enclosed(&self.obstacles);
            if !enclosed.is_empty() {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "enclosed cells are board-sized"
                )]
                let cells = enclosed.len() as u32;
                let at = enclosed[enclosed.len() / 2];
                let points = if self.snake.body.len() >= TERRITORY_POINTS_MIN_BODY {
                    self.territory.settle_enclosure(cells, self.sim_tick)
                } else {
                    // Claimed and fortified, but a short snake
                    // earns no cartography points yet.
                    self.territory.enclosures =
                        self.territory.enclosures.saturating_add(1);
                    self.territory.enclosed_cells_total = self
                        .territory
                        .enclosed_cells_total
                        .saturating_add(cells);
                    self.territory.best_enclosure =
                        self.territory.best_enclosure.max(cells);
                    self.territory.last_enclosure_tick = Some(self.sim_tick);
                    0
                };
                if points > 0 {
                    events.push(TerritoryEvent::Enclosed {
                        cells,
                        points,
                        at,
                    });
                }
            }
        }
        if self.snake.body.len() >= TERRITORY_POINTS_MIN_BODY {
            for (percent, points) in self.territory.take_milestones() {
                events.push(TerritoryEvent::Milestone { percent, points });
            }
        }

        for event in events {
            match event {
                TerritoryEvent::Enclosed {
                    cells,
                    points,
                    at,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(super::ScoreSource::Bonus, points);
                    let (hx, hy) = (f32::from(at.x), f32::from(at.y));
                    self.spawn_floating_text(
                        hx,
                        hy,
                        format!("ENCLOSED {cells} +{points}"),
                        crate::color::Color::Green,
                    );
                    self.spawn_particles(
                        hx,
                        hy,
                        16,
                        crate::color::Color::Green,
                        '\u{1f58c}',
                    );
                    let reflex_full =
                        self.reflex.fill(TERRITORY_ENCLOSE_REFLEX_FILL);
                    self.reflex_note_fill(reflex_full);
                    self.emit_audio(AudioEvent::Territory {
                        moment: 1,
                        detail: u8::try_from((cells / 8).min(24)).unwrap_or(24),
                    });
                    self.announcer.push(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Territory,
                        format!(
                            "Territory enclosed: {cells} cells claimed for {points} points; turf now {}%",
                            self.territory.coverage_percent()
                        ),
                    );
                }
                TerritoryEvent::Milestone { percent, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(super::ScoreSource::Bonus, points);
                    let head = self.snake.head();
                    let (hx, hy) = (f32::from(head.x), f32::from(head.y));
                    self.spawn_floating_text(
                        hx,
                        hy,
                        format!("TURF {percent}% +{points}"),
                        crate::color::Color::Green,
                    );
                    let reflex_full =
                        self.reflex.fill(TERRITORY_MILESTONE_REFLEX_FILL);
                    self.reflex_note_fill(reflex_full);
                    self.emit_audio(AudioEvent::Territory {
                        moment: 2,
                        detail: u8::try_from(percent.min(100)).unwrap_or(100),
                    });
                    self.announcer.push(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Territory,
                        format!(
                            "Territory milestone: {percent}% of the board held, +{points} points"
                        ),
                    );
                }
            }
        }
    }
}
