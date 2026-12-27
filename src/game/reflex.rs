//! Reflex Engine: the last-instant verb the warning glyph always
//! promised but never delivered.
//!
//! Playtest evidence (2026-12-27, headless autopilot, release,
//! 3000 ticks x 3 seeds): `SinglePlayer` seed 1 ended `GameOver`
//! after 541 ticks (score 1260, food 19, deaths 3, grade D), seed 2
//! after 358 ticks (score 571, food 11, deaths 3) with the danger
//! autopsy reading "the wall ahead was visible — the warning glyph
//! means turn now, not next tick", and seed 3 after 630 ticks with
//! 3 deaths. The score ledger was pickup-dominated (890 of seed 1's
//! 1260; food only 42). Danger Sense telegraphs the trap, the
//! Wayfinder shows the route, Coilcraft sells body verbs — but when
//! the fatal cell is one tick away and the turn comes one tick too
//! late, there is still no verb at all. Death is a typing-speed
//! test, not a decision.
//!
//! The Reflex Engine fixes that vertically, for every mode the
//! arena director supports at once:
//!
//! * **A charged dodge meter (0..=100, starts empty).** Risk
//!   feeds it: food +12, a danger graze +15, escaping a pocket
//!   +20, a Trailblazer bonus +10, and a slow survival drip while
//!   Danger Sense reads Danger-or-worse — the worse the board, the
//!   faster the reflex charges.
//! * **The guard.** At the last instant of each movement tick
//!   (the sprint second tick included), once the tick's direction
//!   has settled — autopilot plan and buffered turn both applied,
//!   so a turn that was about to happen is never second-guessed —
//!   the next head cell is predicted from that direction.
//!   If that cell is lethal — wall, obstacle, mine, own body, a
//!   live rival — and the reflex is armed with at least
//!   [`REFLEX_COST`] charge and no cooldown, the snake deflects to
//!   the perpendicular turn with more flood-fill escape space,
//!   spends the charge, and leaves a cyan afterimage on the cell
//!   that would have killed it. Chained dodges inside the chain
//!   window pay escalating points.
//! * **R toggles armed/disarmed** (playing or paused, terminal and
//!   web) for players who want every death to be entirely their
//!   own. The HUD segment is always visible while supported, so
//!   the verb is discoverable before it is needed, and missed
//!   opportunities (lethal cell, not enough charge, no safe turn)
//!   are counted for the game-over summary instead of spammed.
//! * **It never steals another system's save.** A live Coilcraft
//!   guard or phase already absorbs the blow, so the reflex stays
//!   holstered and unspent; academy lessons are gated out so a
//!   scripted lesson board behaves exactly as authored.
//!
//! Pure arithmetic and flood fill, no RNG: seeded runs stay seeded,
//! and the same board always deflects identically in the terminal,
//! on the web, and in the playtest harness (whose autopilot
//! benefits from the guard exactly like a human would — that is
//! the point of the playtest evidence).

use std::collections::{HashSet, VecDeque};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::{Game, GameMode, GameState};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Meter capacity.
pub const REFLEX_MAX: f32 = 100.0;
/// Charge the meter starts a run with: none.
///
/// The first dodge is earned (roughly four food, or a graze plus
/// an escape), which is also what keeps the verb honest — a
/// banked dodge from tick zero silently rewrote every mode's
/// lethality semantics (130 staged-death tests across the mode
/// suite deflected instead of dying), while an earned dodge only
/// ever answers mistakes the player has already paid to survive.
pub const REFLEX_START: f32 = 0.0;
/// Charge one dodge spends.
pub const REFLEX_COST: f32 = 50.0;
/// Charge per food eaten.
pub const REFLEX_FOOD_FILL: f32 = 12.0;
/// Charge per danger graze.
pub const REFLEX_GRAZE_FILL: f32 = 15.0;
/// Charge per pocket escape.
pub const REFLEX_ESCAPE_FILL: f32 = 20.0;
/// Charge per Wayfinder Trailblazer bonus.
pub const REFLEX_TRAILBLAZER_FILL: f32 = 10.0;
/// Survival drip per tick while danger severity is at least 2.
pub const REFLEX_DANGER_DRIP: f32 = 0.05;
/// Ticks after a dodge during which another cannot fire, so one
/// pocket cannot chain-spend the whole meter in consecutive ticks.
pub const REFLEX_COOLDOWN_TICKS: u32 = 60;
/// Window in which chained dodges escalate the chain counter.
pub const REFLEX_CHAIN_WINDOW_TICKS: u64 = 300;
/// Base points for a dodge; each chain step adds
/// [`REFLEX_CHAIN_POINTS`] up to [`REFLEX_POINTS_CAP`].
pub const REFLEX_BASE_POINTS: u32 = 10;
/// Extra points per chain step past the first.
pub const REFLEX_CHAIN_POINTS: u32 = 5;
/// Cap on one dodge's points.
pub const REFLEX_POINTS_CAP: u32 = 40;
/// Flood-fill cap when comparing perpendicular escape space.
///
/// Deliberately larger than a standard board: capping at a few
/// hundred made most open-board dodges tie at the cap and fall to
/// the arbitrary tie-break, deflecting into the smaller half of
/// the board as often as not (playtest seed 3 died sooner with a
/// dodge than without one). Real space first, tie-breaks after.
pub const REFLEX_SPACE_CAP: u32 = 4096;
/// Afterimage lifetime in ticks.
pub const REFLEX_AFTERIMAGE_TTL: u32 = 24;
/// Minimum body length for the guard to engage; a three-cell snake
/// has no body to speak of and every turn is already free.
pub const REFLEX_MIN_BODY: usize = 3;
/// Minimum ticks between counted missed opportunities, so a snake
/// grinding along a wall counts once, not every tick.
pub const REFLEX_MISSED_WINDOW_TICKS: u64 = 60;

/// What kind of lethal cell a dodge avoided (or failed to).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReflexKind {
    /// Board border / out of bounds on a non-wrap board.
    Wall,
    /// The snake's own body.
    Body,
    /// Obstacle, mine, or a live rival's body.
    Hazard,
}

impl ReflexKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Wall => "wall",
            Self::Body => "body",
            Self::Hazard => "hazard",
        }
    }
}

/// Why a lethal next cell did not produce a dodge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReflexMiss {
    /// Meter below [`REFLEX_COST`].
    Insufficient,
    /// Still cooling down from the previous dodge.
    Cooldown,
    /// Both perpendicular cells were lethal too.
    NoSafeTurn,
}

impl ReflexMiss {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Insufficient => "not enough charge",
            Self::Cooldown => "still cooling down",
            Self::NoSafeTurn => "no safe turn",
        }
    }
}

/// One fading afterimage cell left by a dodge: where the head was,
/// the cell that would have killed it (`fatal`), and where it
/// deflected to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReflexAfterimage {
    pub point: Point,
    /// Ticks left before it fades out.
    pub ttl: u32,
    /// The would-be fatal cell, drawn as a lightning glyph.
    pub fatal: bool,
}

impl ReflexAfterimage {
    /// 0.0 (gone) ..= 1.0 (fresh), for rendering alpha/scale.
    #[must_use]
    pub fn fade(&self) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "ttl is a small tick count"
        )]
        {
            (self.ttl as f32 / REFLEX_AFTERIMAGE_TTL as f32).clamp(0.0, 1.0)
        }
    }
}

/// Unit step for a direction, as signed deltas.
#[must_use]
pub const fn direction_delta(direction: Direction) -> (i32, i32) {
    match direction {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    }
}

/// The two perpendicular turns from `direction`, left-hand turn
/// first — the deterministic tie-break when both turns offer the
/// same escape space.
#[must_use]
pub const fn perpendiculars(direction: Direction) -> [Direction; 2] {
    match direction {
        Direction::Up => [Direction::Left, Direction::Right],
        Direction::Down => [Direction::Right, Direction::Left],
        Direction::Left => [Direction::Down, Direction::Up],
        Direction::Right => [Direction::Up, Direction::Down],
    }
}

/// The cell one step from `head` in `direction`.
///
/// `None` when that step is lethal geometry: the border ring (or
/// beyond) on a non-wrap board. Wrap boards wrap across the full
/// board, exactly like the danger board.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "wrapped coordinates are reduced into board range first"
)]
pub fn next_cell(
    head: Point,
    direction: Direction,
    width: u16,
    height: u16,
    wrap: bool,
) -> Option<Point> {
    if width < 3 || height < 3 {
        return None;
    }
    let (dx, dy) = direction_delta(direction);
    let (mut x, mut y) = (i32::from(head.x) + dx, i32::from(head.y) + dy);
    if wrap {
        x = x.rem_euclid(i32::from(width));
        y = y.rem_euclid(i32::from(height));
    } else if x < 1 || y < 1 || x >= i32::from(width) - 1 || y >= i32::from(height) - 1 {
        return None;
    }
    Some(Point {
        x: x as u16,
        y: y as u16,
    })
}

/// Reachable free cells from `start` (inclusive), flood-filled
/// around `lethal`, capped at `cap`. Border cells are walls on
/// non-wrap boards; wrap boards wrap. A lethal `start` has no
/// space at all.
#[must_use]
#[expect(
    clippy::implicit_hasher,
    reason = "lethal sets are the game's own"
)]
pub fn flood_space(
    start: Point,
    width: u16,
    height: u16,
    wrap: bool,
    lethal: &HashSet<Point>,
    cap: u32,
) -> u32 {
    if lethal.contains(&start) || cap == 0 {
        return 0;
    }
    let mut seen: HashSet<Point> = HashSet::new();
    let mut queue: VecDeque<Point> = VecDeque::new();
    seen.insert(start);
    queue.push_back(start);
    while let Some(cell) = queue.pop_front() {
        if u32::try_from(seen.len()).unwrap_or(u32::MAX) >= cap {
            break;
        }
        for direction in [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ] {
            let Some(next) = next_cell(cell, direction, width, height, wrap) else {
                continue;
            };
            if lethal.contains(&next) || !seen.insert(next) {
                continue;
            }
            queue.push_back(next);
        }
    }
    u32::try_from(seen.len()).unwrap_or(u32::MAX).min(cap)
}

/// Pick the perpendicular dodge from `head`.
///
/// The turn whose next cell is non-lethal and opens onto more
/// flood-fill escape space; returns the direction, the cell it
/// enters, and that space. `None` when both turns are lethal —
/// the pocket wins.
#[must_use]
#[expect(
    clippy::implicit_hasher,
    reason = "lethal sets are the game's own"
)]
pub fn choose_dodge(
    head: Point,
    direction: Direction,
    width: u16,
    height: u16,
    wrap: bool,
    lethal: &HashSet<Point>,
) -> Option<(Direction, Point, u32)> {
    let mut best: Option<(Direction, Point, u32, bool)> = None;
    for turn in perpendiculars(direction) {
        let Some(cell) = next_cell(head, turn, width, height, wrap) else {
            continue;
        };
        if lethal.contains(&cell) {
            continue;
        }
        let space = flood_space(cell, width, height, wrap, lethal, REFLEX_SPACE_CAP);
        // Secondary: a turn that can keep going straight next tick
        // beats one that immediately needs another turn.
        let straight_clear = next_cell(cell, turn, width, height, wrap)
            .is_some_and(|ahead| !lethal.contains(&ahead));
        // Strictly greater wins, so a full tie keeps the
        // left-hand turn: same board, same dodge, every time.
        if best.is_none_or(|(_, _, best_space, best_clear)| {
            (space, straight_clear) > (best_space, best_clear)
        }) {
            best = Some((turn, cell, space, straight_clear));
        }
    }
    best.map(|(turn, cell, space, _)| (turn, cell, space))
}

/// Points a dodge pays at `chain` (1-based).
#[must_use]
pub const fn dodge_points(chain: u32) -> u32 {
    let points = REFLEX_BASE_POINTS
        + REFLEX_CHAIN_POINTS * chain.saturating_sub(1);
    if points > REFLEX_POINTS_CAP {
        REFLEX_POINTS_CAP
    } else {
        points
    }
}

/// The whole reflex state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Reflex {
    /// Armed by default; `R` toggles. The preference survives
    /// [`Reflex::reset`], like the Wayfinder preference.
    pub armed: bool,
    /// Charge, 0..=[`REFLEX_MAX`].
    pub meter: f32,
    /// Ticks until another dodge may fire.
    pub cooldown_ticks: u32,
    /// Current dodge chain (decays by window, not by tick).
    pub chain: u32,
    pub best_chain: u32,
    /// Sim tick of the last dodge, for chain/HUD recency.
    pub last_dodge_tick: Option<u64>,
    /// Sim tick of the last counted miss, for spam control.
    pub last_missed_tick: Option<u64>,
    /// Fading afterimage cells from recent dodges.
    pub afterimages: Vec<ReflexAfterimage>,
    pub dodges: u32,
    pub points_total: u32,
    pub missed: u32,
    pub missed_no_turn: u32,
    pub avoided_wall: u32,
    pub avoided_body: u32,
    pub avoided_hazard: u32,
    pub toggles: u32,
    pub full_charges: u32,
    /// Total charge ever earned (before caps), for the summary.
    pub charge_earned: f32,
}

impl Default for Reflex {
    fn default() -> Self {
        Self {
            armed: true,
            meter: REFLEX_START,
            cooldown_ticks: 0,
            chain: 0,
            best_chain: 0,
            last_dodge_tick: None,
            last_missed_tick: None,
            afterimages: Vec::new(),
            dodges: 0,
            points_total: 0,
            missed: 0,
            missed_no_turn: 0,
            avoided_wall: 0,
            avoided_body: 0,
            avoided_hazard: 0,
            toggles: 0,
            full_charges: 0,
            charge_earned: 0.0,
        }
    }
}

impl Reflex {
    /// Modes where the floor is a shared arena (same set as Danger
    /// Sense, whose warnings the reflex answers).
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// New run: meter, chain, and statistics reset; the player's
    /// armed preference stays.
    pub fn reset(&mut self) {
        let armed = self.armed;
        *self = Self::default();
        self.armed = armed;
    }

    /// Toggle armed/disarmed (`R`). Returns the new state.
    pub const fn toggle(&mut self) -> bool {
        self.armed = !self.armed;
        self.toggles = self.toggles.saturating_add(1);
        self.armed
    }

    /// Whether a dodge could fire right now (ignoring the board).
    #[must_use]
    pub fn ready(&self) -> bool {
        self.armed && self.meter >= REFLEX_COST && self.cooldown_ticks == 0
    }

    /// Whether the meter holds at least one dodge, armed or not.
    #[must_use]
    pub fn charged(&self) -> bool {
        self.meter >= REFLEX_COST
    }

    /// Add charge, capped. Returns true when this fill took the
    /// meter from below full to full (the "ready" moment).
    pub fn fill(&mut self, amount: f32) -> bool {
        if amount <= 0.0 {
            return false;
        }
        let was_full = self.meter >= REFLEX_MAX;
        self.charge_earned += amount;
        self.meter = (self.meter + amount).min(REFLEX_MAX);
        let became_full = !was_full && self.meter >= REFLEX_MAX;
        if became_full {
            self.full_charges = self.full_charges.saturating_add(1);
        }
        became_full
    }

    /// Food eaten charges the reflex. Returns the became-full flag.
    pub fn on_food(&mut self, eaten: u32) -> bool {
        #[expect(
            clippy::cast_precision_loss,
            reason = "food per tick is a handful at most"
        )]
        self.fill(REFLEX_FOOD_FILL * eaten as f32)
    }

    /// A danger graze charges the reflex.
    pub fn on_graze(&mut self) -> bool {
        self.fill(REFLEX_GRAZE_FILL)
    }

    /// Escaping a pocket charges the reflex.
    pub fn on_escape(&mut self) -> bool {
        self.fill(REFLEX_ESCAPE_FILL)
    }

    /// A Wayfinder Trailblazer bonus charges the reflex.
    pub fn on_trailblazer(&mut self) -> bool {
        self.fill(REFLEX_TRAILBLAZER_FILL)
    }

    /// One tick of survival drip; only real danger feeds it.
    pub fn on_danger_tick(&mut self, severity: u8) -> bool {
        if severity >= 2 {
            self.fill(REFLEX_DANGER_DRIP)
        } else {
            false
        }
    }

    /// Record a missed opportunity, at most once per
    /// [`REFLEX_MISSED_WINDOW_TICKS`]. Returns true when counted
    /// (the caller may narrate/sound it then, and only then).
    pub fn record_missed(&mut self, miss: ReflexMiss, tick: u64) -> bool {
        if self
            .last_missed_tick
            .is_some_and(|last| tick.saturating_sub(last) < REFLEX_MISSED_WINDOW_TICKS)
        {
            return false;
        }
        self.last_missed_tick = Some(tick);
        self.missed = self.missed.saturating_add(1);
        if miss == ReflexMiss::NoSafeTurn {
            self.missed_no_turn = self.missed_no_turn.saturating_add(1);
        }
        true
    }

    /// Settle a dodge that is about to happen: spend the charge,
    /// advance or restart the chain, start the cooldown, count the
    /// avoided kind. Returns `(chain, points)`.
    pub fn settle_dodge(&mut self, kind: ReflexKind, tick: u64) -> (u32, u32) {
        self.meter = (self.meter - REFLEX_COST).max(0.0);
        self.chain = if self
            .last_dodge_tick
            .is_some_and(|last| tick.saturating_sub(last) <= REFLEX_CHAIN_WINDOW_TICKS)
        {
            self.chain.saturating_add(1)
        } else {
            1
        };
        self.best_chain = self.best_chain.max(self.chain);
        self.last_dodge_tick = Some(tick);
        self.cooldown_ticks = REFLEX_COOLDOWN_TICKS;
        self.dodges = self.dodges.saturating_add(1);
        match kind {
            ReflexKind::Wall => {
                self.avoided_wall = self.avoided_wall.saturating_add(1);
            }
            ReflexKind::Body => {
                self.avoided_body = self.avoided_body.saturating_add(1);
            }
            ReflexKind::Hazard => {
                self.avoided_hazard = self.avoided_hazard.saturating_add(1);
            }
        }
        let points = dodge_points(self.chain);
        self.points_total = self.points_total.saturating_add(points);
        (self.chain, points)
    }

    /// Leave the afterimage triple for a dodge: old head, the
    /// would-be fatal cell, and the deflection cell.
    pub fn leave_afterimages(&mut self, head: Point, fatal: Point, deflected: Point) {
        self.afterimages.push(ReflexAfterimage {
            point: head,
            ttl: REFLEX_AFTERIMAGE_TTL,
            fatal: false,
        });
        self.afterimages.push(ReflexAfterimage {
            point: fatal,
            ttl: REFLEX_AFTERIMAGE_TTL,
            fatal: true,
        });
        self.afterimages.push(ReflexAfterimage {
            point: deflected,
            ttl: REFLEX_AFTERIMAGE_TTL * 3 / 4,
            fatal: false,
        });
        // A long chain should not leave a permanent mural.
        if self.afterimages.len() > 24 {
            let excess = self.afterimages.len() - 24;
            self.afterimages.drain(..excess);
        }
    }

    /// Age cooldown and afterimages by one tick.
    pub fn tick(&mut self) {
        self.cooldown_ticks = self.cooldown_ticks.saturating_sub(1);
        for image in &mut self.afterimages {
            image.ttl = image.ttl.saturating_sub(1);
        }
        self.afterimages.retain(|image| image.ttl > 0);
    }

    /// A dodge landed recently enough to hold HUD priority.
    #[must_use]
    pub fn recently_dodged(&self, tick: u64) -> bool {
        self.last_dodge_tick
            .is_some_and(|last| tick.saturating_sub(last) <= 90)
    }

    /// Electric cyan-white, distinct from every Wayfinder kind
    /// color: the reflex reads as a spark, not a route.
    #[must_use]
    pub const fn color() -> (u8, u8, u8) {
        (140, 240, 255)
    }

    /// HUD fragment, e.g. `⚡ reflex ▰▰▰▱▱ [R]`, with the chain
    /// while it is live. Always non-empty while supported, so the
    /// verb is discoverable; disarmed says so and how to re-arm.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.armed {
            return "\u{26a1} reflex off [R]".to_string();
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "meter is clamped to 0..=100"
        )]
        let filled = ((self.meter / REFLEX_MAX) * 5.0).round() as usize;
        let mut label = String::from("\u{26a1} reflex ");
        for index in 0..5 {
            label.push(if index < filled.min(5) {
                '\u{25b0}' // ▰
            } else {
                '\u{25b1}' // ▱
            });
        }
        if self.chain >= 2 {
            let _ = write!(label, " x{}", self.chain);
        }
        if self.cooldown_ticks > 0 {
            let _ = write!(label, " {}t", self.cooldown_ticks);
        }
        label.push_str(" [R]");
        label
    }

    /// Game-over summary lines. Empty when the reflex never fired
    /// and never missed: a quiet run stays quiet.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.dodges == 0 && self.missed == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Reflex {}: {} dodge(s) for {} pts (best chain x{}; avoided wall {}, body {}, hazard {})",
            if self.armed { "armed" } else { "disarmed" },
            self.dodges,
            self.points_total,
            self.best_chain,
            self.avoided_wall,
            self.avoided_body,
            self.avoided_hazard,
        )];
        if self.missed > 0 {
            lines.push(format!(
                "Reflex missed {} fatal cell(s) ({} with no safe turn) — charge it with food, grazes, and escapes",
                self.missed, self.missed_no_turn
            ));
        }
        lines
    }
}

impl Game {
    /// Toggle the reflex armed/disarmed (`R`), with the usual
    /// audio + narration + chat confirmation.
    pub fn toggle_reflex(&mut self) -> bool {
        let armed = self.reflex.toggle();
        self.emit_audio(AudioEvent::Reflex {
            moment: 0,
            detail: u8::from(armed),
        });
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Reflex,
            if armed {
                "Reflex armed: a charged dodge will deflect a fatal cell".to_string()
            } else {
                "Reflex disarmed: no last-instant dodge".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Reflex: {} (R toggles the charged last-instant dodge).",
                if armed { "armed" } else { "disarmed" }
            ),
            crate::color::Color::Cyan,
        ));
        armed
    }

    /// Classify the cell the head is about to enter. `None` means
    /// the step is safe and the guard stands down; `Some(kind)`
    /// names what would kill the snake there. The tail tip is
    /// excluded from the body check: it vacates this tick.
    fn reflex_fatal_kind(&self, head: Point, direction: Direction) -> Option<(ReflexKind, Point)> {
        let wrap = self.wrap_mode || self.mode == GameMode::Zen;
        let Some(cell) = next_cell(head, direction, self.width, self.height, wrap) else {
            // Border geometry: the fatal cell is the border cell
            // itself (clamped onto the board for the afterimage).
            let (dx, dy) = direction_delta(direction);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped into board range"
            )]
            let fatal = Point {
                x: (i32::from(head.x) + dx).clamp(0, i32::from(self.width) - 1) as u16,
                y: (i32::from(head.y) + dy).clamp(0, i32::from(self.height) - 1) as u16,
            };
            return Some((ReflexKind::Wall, fatal));
        };
        let body_len = self.snake.body.len();
        let in_body = self
            .snake
            .body
            .iter()
            .skip(1)
            .take(body_len.saturating_sub(2))
            .any(|segment| *segment == cell);
        if in_body {
            return Some((ReflexKind::Body, cell));
        }
        let in_rival = self
            .rivals
            .rivals
            .iter()
            .filter(|rival| rival.alive)
            .any(|rival| rival.body.contains(&cell));
        if self.obstacles.contains(&cell) || self.mines.contains(&cell) || in_rival {
            return Some((ReflexKind::Hazard, cell));
        }
        None
    }

    /// Every lethal cell on the board, for the dodge flood fill.
    /// Built only when a dodge is actually being considered, so
    /// the common tick pays one cell classification, not a set.
    fn reflex_lethal_cells(&self) -> HashSet<Point> {
        let mut lethal = self.obstacles.clone();
        lethal.extend(self.mines.iter().copied());
        let body_len = self.snake.body.len();
        lethal.extend(
            self.snake
                .body
                .iter()
                .skip(1)
                .take(body_len.saturating_sub(2))
                .copied(),
        );
        for rival in self.rivals.rivals.iter().filter(|rival| rival.alive) {
            lethal.extend(rival.body.iter().copied());
        }
        if let Some(player2) = &self.player2 {
            lethal.extend(player2.body.iter().copied());
        }
        for bot in &self.bots {
            lethal.extend(bot.body.iter().copied());
        }
        lethal
    }

    /// The guard itself (see `reflex.rs`): called inside
    /// `update_tick` after the tick's direction settles (autopilot
    /// plan and buffered turn applied), before movement. Predicts
    /// the next head cell from that direction and deflects a fatal
    /// step when charge, cooldown, and a safe perpendicular allow.
    /// Placement matters: guarding before the tick, from the
    /// previous direction, pre-empted turns the autopilot had
    /// already planned and fired 8-20 times per playtest run;
    /// guarding the settled direction fires only on genuine
    /// last-instant mistakes. Runs under autopilot too: it is a
    /// player verb the bot benefits from, which is exactly what
    /// the playtest measures.
    pub(crate) fn reflex_guard(&mut self) {
        if self.state != GameState::Playing
            || !Reflex::mode_supported(self.mode)
            || self.academy.is_active()
            || self.snake.body.len() < REFLEX_MIN_BODY
        {
            return;
        }
        // Another system's save is already on the table: a live
        // Coilcraft guard absorbs the blow and phase walks through
        // it, so the reflex neither spends nor counts a miss.
        if self.coilcraft.guard_active() || self.coilcraft.phase_active() {
            return;
        }
        let head = self.snake.head();
        let direction = self
            .snake
            .direction_queue
            .front()
            .copied()
            .unwrap_or(self.snake.direction);
        let Some((kind, fatal)) = self.reflex_fatal_kind(head, direction) else {
            return;
        };
        if !self.reflex.armed {
            return;
        }
        let tick = self.sim_tick;
        let miss = if self.reflex.cooldown_ticks > 0 {
            Some(ReflexMiss::Cooldown)
        } else if !self.reflex.charged() {
            Some(ReflexMiss::Insufficient)
        } else {
            None
        };
        if let Some(miss) = miss {
            self.reflex_record_miss(miss, kind);
            return;
        }
        let wrap = self.wrap_mode || self.mode == GameMode::Zen;
        let lethal = self.reflex_lethal_cells();
        let Some((turn, deflected, _space)) =
            choose_dodge(head, direction, self.width, self.height, wrap, &lethal)
        else {
            self.reflex_record_miss(ReflexMiss::NoSafeTurn, kind);
            return;
        };

        // Deflect: the queued turn (if any) was the fatal one, so
        // the queue clears rather than overriding the dodge.
        self.snake.direction = turn;
        self.snake.direction_queue.clear();
        let (chain, points) = self.reflex.settle_dodge(kind, tick);
        self.reflex.leave_afterimages(head, fatal, deflected);
        self.score = self.score.saturating_add(points);
        self.director
            .award(super::ScoreSource::Bonus, points);
        let (hx, hy) = (f32::from(head.x), f32::from(head.y));
        self.spawn_floating_text(
            hx,
            hy,
            format!("REFLEX x{chain} +{points}"),
            crate::color::Color::Cyan,
        );
        self.particles.ghost_flash(hx, hy, true);
        self.spawn_particles(hx, hy, 12, crate::color::Color::Cyan, '\u{26a1}');
        self.emit_audio(AudioEvent::Reflex {
            moment: 1,
            detail: u8::try_from(chain.min(24)).unwrap_or(24),
        });
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Reflex,
            format!(
                "Reflex dodge x{chain}: deflected off the {} for {points} points",
                kind.name()
            ),
        );
    }

    /// Count (and, once per window, sound/narrate) a fatal cell
    /// the reflex could not answer.
    fn reflex_record_miss(&mut self, miss: ReflexMiss, kind: ReflexKind) {
        if !self.reflex.record_missed(miss, self.sim_tick) {
            return;
        }
        self.emit_audio(AudioEvent::Reflex {
            moment: 3,
            detail: match miss {
                ReflexMiss::Insufficient => 0,
                ReflexMiss::Cooldown => 1,
                ReflexMiss::NoSafeTurn => 2,
            },
        });
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Reflex,
            format!(
                "Reflex missed the {}: {}",
                kind.name(),
                miss.name()
            ),
        );
    }

    /// Reflex tick (see `reflex.rs`): food charge, the danger
    /// survival drip, cooldown/afterimage aging, and the
    /// meter-full moment. Runs after Danger Sense so the drip
    /// reads this tick's severity.
    pub(crate) fn update_reflex(&mut self, food_before: u32) {
        if !Reflex::mode_supported(self.mode) {
            return;
        }
        let eaten = self.food_eaten_session.saturating_sub(food_before);
        let mut became_full = self.reflex.on_food(eaten);
        if self.state == GameState::Playing {
            became_full |= self
                .reflex
                .on_danger_tick(self.danger.assessment.level.severity());
        }
        self.reflex.tick();
        if became_full {
            self.emit_audio(AudioEvent::Reflex {
                moment: 2,
                detail: u8::from(self.reflex.armed),
            });
            self.announcer.push(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Reflex,
                "Reflex meter full: the dodge is charged".to_string(),
            );
        }
    }

    /// Sound the meter-full moment for fills that happen inside
    /// other systems' ticks (graze, escape, Trailblazer).
    pub(crate) fn reflex_note_fill(&mut self, became_full: bool) {
        if became_full {
            self.emit_audio(AudioEvent::Reflex {
                moment: 2,
                detail: u8::from(self.reflex.armed),
            });
        }
    }
}
