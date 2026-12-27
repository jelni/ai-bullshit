//! Wayfinder Engine: the board is full of objectives, so the game
//! finally shows the route to the best one.
//!
//! Playtest evidence (2026-12-27, headless autopilot): `SinglePlayer`
//! seed 1 ran 820 ticks for 1158 points with a longest food gap of
//! 286 ticks, eating one golden patch and reclaiming 8 remnant
//! shards along the way; seed 2 died three times in 161 ticks for 55
//! points, ate no forage, reclaimed nothing, and never afforded a
//! Coilcraft verb. The board now holds food, bonus food, golden and
//! ripe forage, remnant hearts and shards, and a contract beacon —
//! but nothing shows the *route* to any of them, so players (and the
//! bot) wander between objectives, food gaps yawn, and early deaths
//! never convert into reclaim/forage loops because the way back is
//! invisible.
//!
//! The Wayfinder fixes that vertically, for every supported mode at
//! once:
//!
//! * **One live breadcrumb trail** to the best current objective,
//!   chosen by value versus true BFS path distance around obstacles
//!   and bodies (not Manhattan distance through walls), with urgency
//!   for objectives about to expire — a fading heart and a golden
//!   patch about to rot outrank plain food, a distant one does not.
//!   Dots and direction chevrons fade with distance, the target
//!   pulses, and the trail draws under every entity glyph.
//! * **Y cycles the preference** Auto -> Food -> Forage -> Remnant
//!   -> Off (playing or paused, terminal and web), so the player can
//!   ask for a specific kind of route or none at all.
//! * **Trailblazer flow**: stepping along the trail builds flow;
//!   reaching the target after following at least 60% of the route
//!   pays a route bonus scaled by distance and value, chains the
//!   combo, and refuels sprint stamina. Deviating decays flow
//!   gradually instead of resetting it, so a dodge around a rival
//!   costs a little, not everything.
//! * **Contested races are called**: when a rival is BFS-closer to
//!   the target than you are, the trail turns contested magenta and
//!   narration warns "rival closer" — race, or pick another route.
//! * **Blocked routes re-pick**: if the best objective is walled
//!   off, the trail routes to the next best and the HUD says what
//!   is blocked; if nothing is reachable, the blocked state shows
//!   instead of a lying trail.
//!
//! Pure arithmetic and BFS, no RNG: seeded runs stay seeded, and the
//! same board always wayfinds identically in the terminal, on the
//! web, and in the playtest harness (whose autopilot now counts the
//! wayfinder target among its destinations, so the bot stops
//! wandering past golden patches too).

use std::collections::{HashSet, VecDeque};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::{ForageStage, Game, GameState, RemnantKind};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Share of a route that must be followed for the Trailblazer bonus.
pub const TRAILBLAZER_SHARE_PERCENT: u32 = 60;
/// Shortest route (steps) that can pay a Trailblazer bonus; walking
/// two cells to adjacent food is not wayfinding.
pub const TRAILBLAZER_MIN_ROUTE: u32 = 4;
/// Cap on the Trailblazer route bonus, in points.
pub const TRAILBLAZER_BONUS_CAP: u32 = 40;
/// Flow lost per step off the trail (gradual decay, not a reset).
pub const FLOW_DECAY_PER_STEP: u32 = 2;
/// Score margin a challenger must beat the current target by to
/// steal the trail, so the route does not flip-flop every tick.
pub const TARGET_SWITCH_MARGIN: i64 = 40;

/// Which kind of objective the player wants routed to. `Y` cycles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WayfinderPreference {
    /// Best value-versus-distance objective of any kind.
    #[default]
    Auto,
    /// Food and bonus food only.
    Food,
    /// Ripe and golden forage only.
    Forage,
    /// Remnant heart and shards only.
    Remnant,
    /// No trail at all.
    Off,
}

impl WayfinderPreference {
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Auto => Self::Food,
            Self::Food => Self::Forage,
            Self::Forage => Self::Remnant,
            Self::Remnant => Self::Off,
            Self::Off => Self::Auto,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Food => "Food",
            Self::Forage => "Forage",
            Self::Remnant => "Remnant",
            Self::Off => "Off",
        }
    }

    /// Audio/juice detail code (see `AudioEvent::Wayfinder`).
    #[must_use]
    pub const fn audio_code(self) -> u8 {
        match self {
            Self::Auto => 0,
            Self::Food => 1,
            Self::Forage => 2,
            Self::Remnant => 3,
            Self::Off => 4,
        }
    }

    /// Whether this preference routes to `kind`. The contract beacon
    /// is Auto-only: it is a deadline, not a food group.
    #[must_use]
    pub const fn allows(self, kind: ObjectiveKind) -> bool {
        match self {
            Self::Auto => true,
            Self::Food => matches!(
                kind,
                ObjectiveKind::Food
                    | ObjectiveKind::BonusFood
                    | ObjectiveKind::Prey
            ),
            Self::Forage => matches!(
                kind,
                ObjectiveKind::GoldenForage | ObjectiveKind::RipeForage
            ),
            Self::Remnant => matches!(
                kind,
                ObjectiveKind::RemnantHeart | ObjectiveKind::RemnantShard
            ),
            Self::Off => false,
        }
    }
}

/// What the trail can point at. Every kind already exists on the
/// board; the Wayfinder only makes the route to it visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectiveKind {
    Food,
    BonusFood,
    GoldenForage,
    RipeForage,
    RemnantHeart,
    RemnantShard,
    ContractBeacon,
    Prey,
}

impl ObjectiveKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::BonusFood => "bonus food",
            Self::GoldenForage => "golden forage",
            Self::RipeForage => "ripe forage",
            Self::RemnantHeart => "heart shard",
            Self::RemnantShard => "remnant shard",
            Self::ContractBeacon => "contract beacon",
            Self::Prey => "prey",
        }
    }

    /// Short HUD label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::BonusFood => "bonus",
            Self::GoldenForage => "golden",
            Self::RipeForage => "ripe",
            Self::RemnantHeart => "heart",
            Self::RemnantShard => "shard",
            Self::ContractBeacon => "beacon",
            Self::Prey => "prey",
        }
    }

    /// HUD glyph; shape carries the kind even without color.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Food => '\u{25cf}',           // ●
            Self::BonusFood => '\u{2605}',      // ★
            Self::GoldenForage => '\u{2726}',   // ✦
            Self::RipeForage => '\u{25cb}',     // ○
            Self::RemnantHeart => '\u{2665}',   // ♥
            Self::RemnantShard => '\u{2020}',   // †
            Self::ContractBeacon => '\u{25c6}', // ◆
            Self::Prey => '\u{1f3f9}',         // 🏹
        }
    }

    /// 0..=7, for audio pitch (the heart sings lowest and warmest).
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::RemnantHeart => 0,
            Self::ContractBeacon => 1,
            Self::GoldenForage => 2,
            Self::BonusFood => 3,
            Self::RemnantShard => 4,
            Self::Food => 5,
            Self::RipeForage => 6,
            Self::Prey => 7,
        }
    }

    /// Trail/target color (r, g, b) before contested/blocked
    /// overrides and distance fading.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Food => (90, 235, 200),
            Self::BonusFood => (140, 255, 170),
            Self::GoldenForage => (255, 205, 60),
            Self::RipeForage => (150, 230, 130),
            Self::RemnantHeart => (255, 110, 145),
            Self::RemnantShard => (190, 160, 255),
            Self::ContractBeacon => (255, 215, 90),
            Self::Prey => (255, 178, 92),
        }
    }

    /// High-priority HUD kinds: expiring jackpots worth interrupting
    /// the strip rotation for.
    #[must_use]
    pub const fn is_urgent_kind(self) -> bool {
        matches!(self, Self::RemnantHeart | Self::GoldenForage)
    }
}

/// One objective on the board, as the game layer reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectiveCandidate {
    pub kind: ObjectiveKind,
    pub point: Point,
    /// Rough worth in points-equivalent, before distance/urgency.
    pub value: u32,
    /// Ticks until it expires/rots/dissolves, if it does.
    pub ticks_left: Option<u32>,
}

impl ObjectiveCandidate {
    #[must_use]
    pub const fn new(
        kind: ObjectiveKind,
        point: Point,
        value: u32,
        ticks_left: Option<u32>,
    ) -> Self {
        Self {
            kind,
            point,
            value,
            ticks_left,
        }
    }

    /// Urgency bonus for an expiring objective: worth up to +80 as
    /// the deadline closes inside 240 ticks, nothing beyond it.
    #[must_use]
    pub const fn urgency_bonus(&self) -> i64 {
        match self.ticks_left {
            Some(ticks) if ticks < 240 => {
                let bonus = (240 - ticks) / 3;
                if bonus > 80 {
                    80
                } else {
                    bonus as i64
                }
            }
            _ => 0,
        }
    }

    /// Value-versus-distance score at BFS `distance`. Distance is
    /// quadratic, so a golden patch across the board loses to food
    /// at your feet, but a golden patch at mid-board wins — and
    /// urgency can tip a race you would otherwise not run.
    #[must_use]
    pub fn score(&self, distance: u32) -> i64 {
        let dist = i64::from(distance);
        i64::from(self.value) * 10 - dist * dist / 2 - dist * 4
            + self.urgency_bonus()
    }
}

/// The objective the trail currently points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WayTarget {
    pub kind: ObjectiveKind,
    pub point: Point,
    pub value: u32,
    /// BFS steps from the head right now.
    pub distance: u32,
    /// Value-versus-distance score right now.
    pub score: i64,
}

/// Board geometry for one wayfinding pass. `blocked` holds obstacles
/// and bodies (the head and the about-to-move tail excluded by the
/// caller).
#[derive(Clone, Debug)]
pub struct WayBoard {
    pub width: u16,
    pub height: u16,
    pub wrap: bool,
    pub head: Point,
    pub blocked: HashSet<Point>,
}

/// Things the game layer must make visible/audible/narrated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WayfinderEvent {
    /// The trail (re)picked a target.
    TargetPicked { kind: ObjectiveKind, distance: u32 },
    /// A rival just became BFS-closer to the target than the player.
    Contested {
        kind: ObjectiveKind,
        distance: u32,
        rival_distance: u32,
    },
    /// The best objective is walled off; the trail re-picked (or
    /// found nothing reachable at all).
    Blocked { kind: ObjectiveKind },
    /// The head reached the target. `bonus` is the Trailblazer
    /// route bonus (0 when the route was not followed enough).
    Arrived {
        kind: ObjectiveKind,
        bonus: u32,
        stamina: f32,
        share_percent: u32,
        flow: u32,
    },
}

/// BFS shortest path from `start` to `goal`.
///
/// Excludes `start`, includes `goal`, `None` when walled off.
/// Non-wrap boards are interior-only (the border is wall); wrap
/// boards wrap. The goal cell itself is always enterable, even if
/// `blocked` lists it (an objective under a body segment is still
/// the destination).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::implicit_hasher,
    reason = "board coordinates are u16-sized; blocked sets are the game's own"
)]
pub fn bfs_path(
    width: u16,
    height: u16,
    wrap: bool,
    blocked: &HashSet<Point>,
    start: Point,
    goal: Point,
) -> Option<Vec<Point>> {
    // Fixed neighbour order: the same board always trails identically.
    const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    if start == goal {
        return Some(Vec::new());
    }
    if width < 3 || height < 3 {
        return None;
    }
    let (w, h) = (i32::from(width), i32::from(height));
    let index = |x: i32, y: i32| (y * w + x) as usize;
    let mut prev = vec![-1i32; (w * h) as usize];
    let mut queue = VecDeque::new();
    prev[index(i32::from(start.x), i32::from(start.y))] =
        index(i32::from(start.x), i32::from(start.y)) as i32;
    queue.push_back((i32::from(start.x), i32::from(start.y)));
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let (mut nx, mut ny) = (x + dx, y + dy);
            if wrap {
                nx = nx.rem_euclid(w);
                ny = ny.rem_euclid(h);
            } else if nx < 1 || ny < 1 || nx >= w - 1 || ny >= h - 1 {
                continue;
            }
            let idx = index(nx, ny);
            if prev[idx] != -1 {
                continue;
            }
            let point = Point {
                x: nx as u16,
                y: ny as u16,
            };
            if point != goal && blocked.contains(&point) {
                continue;
            }
            prev[idx] = index(x, y) as i32;
            if point == goal {
                let mut path = vec![point];
                let mut cursor = index(x, y);
                while cursor != index(i32::from(start.x), i32::from(start.y)) {
                    path.push(Point {
                        x: (cursor as i32 % w) as u16,
                        y: (cursor as i32 / w) as u16,
                    });
                    cursor = prev[cursor] as usize;
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back((nx, ny));
        }
    }
    None
}

/// Manhattan distance, for ranking unreachable candidates and
/// teleport detection only — routing itself is always BFS.
#[must_use]
pub const fn manhattan(a: Point, b: Point) -> u32 {
    a.x.abs_diff(b.x) as u32 + a.y.abs_diff(b.y) as u32
}

/// Direction chevron from one trail cell to the next.
#[must_use]
pub const fn chevron(from: Point, to: Point) -> char {
    if to.x > from.x {
        '\u{2192}' // →
    } else if to.x < from.x {
        '\u{2190}' // ←
    } else if to.y > from.y {
        '\u{2193}' // ↓
    } else if to.y < from.y {
        '\u{2191}' // ↑
    } else {
        '\u{b7}' // ·
    }
}

/// The whole wayfinder state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wayfinder {
    pub preference: WayfinderPreference,
    /// Objective the trail points at right now.
    pub target: Option<WayTarget>,
    /// Breadcrumb cells from just ahead of the head to the target
    /// (inclusive). Empty when Off, blocked-out, or already there.
    pub trail: Vec<Point>,
    /// Best objective that turned out walled off, if any.
    pub blocked: Option<WayTarget>,
    /// A rival is BFS-closer to the target than the player.
    pub contested: bool,
    /// Closest rival BFS distance to the target, if any rival lives.
    pub rival_distance: Option<u32>,
    /// Current Trailblazer flow: consecutive on-trail steps, decaying
    /// gradually off-trail.
    pub flow: u32,
    pub best_flow: u32,
    /// Route accounting for the current target.
    pub route_followed: u32,
    pub route_steps: u32,
    pub route_distance: u32,
    /// Head position last pass, for step accounting.
    pub prev_head: Option<Point>,
    pub targets_picked: u32,
    pub routes_completed: u32,
    pub trailblazer_bonuses: u32,
    pub bonus_points_total: u32,
    pub best_bonus: u32,
    pub contested_warnings: u32,
    pub blocked_repicks: u32,
    pub preference_cycles: u32,
    pub steps_followed: u32,
    pub steps_total: u32,
}

impl Default for Wayfinder {
    fn default() -> Self {
        Self {
            preference: WayfinderPreference::Auto,
            target: None,
            trail: Vec::new(),
            blocked: None,
            contested: false,
            rival_distance: None,
            flow: 0,
            best_flow: 0,
            route_followed: 0,
            route_steps: 0,
            route_distance: 0,
            prev_head: None,
            targets_picked: 0,
            routes_completed: 0,
            trailblazer_bonuses: 0,
            bonus_points_total: 0,
            best_bonus: 0,
            contested_warnings: 0,
            blocked_repicks: 0,
            preference_cycles: 0,
            steps_followed: 0,
            steps_total: 0,
        }
    }
}

impl Wayfinder {
    /// Modes where the floor is a shared arena (same set as forage
    /// and remnant, whose objectives the trail routes between).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::BiomeDirector::mode_supported(mode)
    }

    /// New run: statistics and trail reset, the player's preference
    /// stays (like the Focus HUD mode).
    pub fn reset(&mut self) {
        let preference = self.preference;
        *self = Self::default();
        self.preference = preference;
    }

    /// Cycle Auto -> Food -> Forage -> Remnant -> Off (`Y`). The
    /// trail re-picks on the next pass; flow and route reset, since
    /// the player just changed the question.
    pub fn cycle_preference(&mut self) -> WayfinderPreference {
        self.preference = self.preference.cycle();
        self.preference_cycles = self.preference_cycles.saturating_add(1);
        self.target = None;
        self.trail.clear();
        self.blocked = None;
        self.contested = false;
        self.rival_distance = None;
        self.flow = 0;
        self.route_followed = 0;
        self.route_steps = 0;
        self.route_distance = 0;
        self.preference
    }

    /// The next breadcrumb cell, if a trail is live.
    #[must_use]
    pub fn next_step(&self) -> Option<Point> {
        self.trail.first().copied()
    }

    /// Share of the current route followed so far, 0..=100.
    #[must_use]
    pub const fn route_share_percent(&self) -> u32 {
        match (self.route_followed * 100).checked_div(self.route_steps) {
            Some(share) => share,
            None => 100,
        }
    }

    /// Trail color right now: contested magenta overrides the
    /// kind color, so a lost race reads at a glance.
    #[must_use]
    pub fn trail_color(&self) -> (u8, u8, u8) {
        if self.contested {
            (255, 90, 200)
        } else {
            self.target
                .map_or((120, 200, 210), |target| target.kind.color())
        }
    }

    /// One wayfinding pass: account for the step just taken, settle
    /// an arrival, then (re)pick the best reachable objective and
    /// lay its trail. Cheap on a 40x20 board: one BFS per candidate
    /// plus one per rival head.
    #[expect(clippy::too_many_lines, reason = "one wayfinding pass, kept together")]
    pub fn update(
        &mut self,
        board: &WayBoard,
        candidates: &[ObjectiveCandidate],
        rival_heads: &[Point],
    ) -> Vec<WayfinderEvent> {
        let mut events = Vec::new();
        if self.preference == WayfinderPreference::Off {
            self.target = None;
            self.trail.clear();
            self.blocked = None;
            self.contested = false;
            self.rival_distance = None;
            self.prev_head = Some(board.head);
            return events;
        }

        self.account_step(board.head);

        // Arrival: the head is standing on the previous target.
        // Checked before re-picking, because the objective itself is
        // usually consumed by the same tick that lands on it.
        if let Some(previous) = self.target
            && board.head == previous.point
        {
            events.push(self.settle_arrival(previous));
            self.target = None;
            self.trail.clear();
        }

        // Score every allowed candidate by true BFS distance.
        let mut reachable: Vec<(ObjectiveCandidate, Vec<Point>)> = Vec::new();
        let mut unreachable: Vec<ObjectiveCandidate> = Vec::new();
        for candidate in candidates.iter().copied().filter(|candidate| {
            self.preference.allows(candidate.kind) && candidate.point != board.head
        }) {
            match bfs_path(
                board.width,
                board.height,
                board.wrap,
                &board.blocked,
                board.head,
                candidate.point,
            ) {
                Some(path) if !path.is_empty() => reachable.push((candidate, path)),
                _ => unreachable.push(candidate),
            }
        }

        // The blocked state: the objective that *would* have won on
        // value-versus-Manhattan is walled off. The trail re-picks
        // the next best; the HUD names what is blocked.
        let previous_blocked = self.blocked;
        self.blocked = unreachable
            .iter()
            .max_by_key(|candidate| {
                candidate.score(manhattan(board.head, candidate.point))
            })
            .filter(|candidate| {
                reachable.iter().all(|(rival, path)| {
                    candidate.score(manhattan(board.head, candidate.point))
                        > rival.score(
                            u32::try_from(path.len()).unwrap_or(u32::MAX),
                        )
                })
            })
            .map(|candidate| WayTarget {
                kind: candidate.kind,
                point: candidate.point,
                value: candidate.value,
                distance: manhattan(board.head, candidate.point),
                score: candidate.score(manhattan(board.head, candidate.point)),
            });
        if let Some(blocked) = self.blocked
            && previous_blocked.is_none_or(|old| {
                old.kind != blocked.kind || old.point != blocked.point
            })
        {
            self.blocked_repicks = self.blocked_repicks.saturating_add(1);
            events.push(WayfinderEvent::Blocked { kind: blocked.kind });
        }

        if reachable.is_empty() {
            self.target = None;
            self.trail.clear();
            self.contested = false;
            self.rival_distance = None;
            self.route_followed = 0;
            self.route_steps = 0;
            self.route_distance = 0;
            return events;
        }

        // Best reachable score wins, with hysteresis: the current
        // target keeps the trail unless a challenger beats it by
        // the switch margin, so routes (and their accounting) are
        // stable instead of flip-flopping between near-equals.
        let scored = |candidate: &ObjectiveCandidate, path: &[Point]| {
            candidate.score(u32::try_from(path.len()).unwrap_or(u32::MAX))
        };
        let best_index = reachable
            .iter()
            .enumerate()
            .max_by_key(|(_, (candidate, path))| scored(candidate, path))
            .map_or(0, |(index, _)| index);
        let chosen_index = self
            .target
            .and_then(|current| {
                reachable.iter().position(|(candidate, _)| {
                    candidate.kind == current.kind
                        && candidate.point == current.point
                })
            })
            .filter(|&index| {
                let (candidate, path) = &reachable[index];
                let (best, best_path) = &reachable[best_index];
                scored(candidate, path) + TARGET_SWITCH_MARGIN
                    >= scored(best, best_path)
            })
            .unwrap_or(best_index);
        let (candidate, path) = reachable.swap_remove(chosen_index);
        let distance = u32::try_from(path.len()).unwrap_or(u32::MAX);
        let same_route = self.target.is_some_and(|current| {
            current.kind == candidate.kind && current.point == candidate.point
        });
        if !same_route {
            self.targets_picked = self.targets_picked.saturating_add(1);
            self.route_followed = 0;
            self.route_steps = 0;
            self.route_distance = distance;
            events.push(WayfinderEvent::TargetPicked {
                kind: candidate.kind,
                distance,
            });
        }
        self.target = Some(WayTarget {
            kind: candidate.kind,
            point: candidate.point,
            value: candidate.value,
            distance,
            score: candidate.score(distance),
        });
        self.trail = path;

        // Contested race: the closest rival's BFS distance to the
        // same target, against yours.
        self.rival_distance = rival_heads
            .iter()
            .filter_map(|rival_head| {
                bfs_path(
                    board.width,
                    board.height,
                    board.wrap,
                    &board.blocked,
                    *rival_head,
                    candidate.point,
                )
                .map(|path| u32::try_from(path.len()).unwrap_or(u32::MAX))
            })
            .min();
        let was_contested = self.contested;
        self.contested = self
            .rival_distance
            .is_some_and(|rival| rival < distance);
        if self.contested && !was_contested {
            self.contested_warnings = self.contested_warnings.saturating_add(1);
            events.push(WayfinderEvent::Contested {
                kind: candidate.kind,
                distance,
                rival_distance: self.rival_distance.unwrap_or(0),
            });
        }
        events
    }

    /// Account for the head's move since the last pass against the
    /// trail that was showing: on-trail steps build flow and route
    /// share, off-trail steps decay flow gradually. A teleport
    /// (death/respawn) resets the route instead of counting a
    /// cross-board "step".
    fn account_step(&mut self, head: Point) {
        let Some(previous_head) = self.prev_head else {
            self.prev_head = Some(head);
            return;
        };
        self.prev_head = Some(head);
        if previous_head == head {
            return;
        }
        if manhattan(previous_head, head) > 2 {
            self.flow = 0;
            self.target = None;
            self.trail.clear();
            self.contested = false;
            self.route_followed = 0;
            self.route_steps = 0;
            self.route_distance = 0;
            return;
        }
        self.steps_total = self.steps_total.saturating_add(1);
        if let Some(index) = self.trail.iter().position(|cell| *cell == head) {
            // Sprinting moves two cells per pass; landing on the
            // second breadcrumb still counts both steps.
            let steps = u32::try_from(index + 1).unwrap_or(1).min(2);
            self.steps_followed = self.steps_followed.saturating_add(steps);
            if self.target.is_some() {
                self.route_steps = self.route_steps.saturating_add(steps);
                self.route_followed =
                    self.route_followed.saturating_add(steps);
            }
            if index <= 1 {
                self.flow = self.flow.saturating_add(1);
                self.best_flow = self.best_flow.max(self.flow);
            }
        } else {
            if self.target.is_some() {
                self.route_steps = self.route_steps.saturating_add(1);
            }
            self.flow = self.flow.saturating_sub(FLOW_DECAY_PER_STEP);
        }
    }

    /// Settle reaching `target`: pay the Trailblazer bonus when the
    /// route was genuinely followed, scaled by route distance and
    /// objective value, plus stamina for the next leg.
    fn settle_arrival(&mut self, target: WayTarget) -> WayfinderEvent {
        self.routes_completed = self.routes_completed.saturating_add(1);
        let share = self.route_share_percent();
        let bonus = if share >= TRAILBLAZER_SHARE_PERCENT
            && self.route_steps >= TRAILBLAZER_MIN_ROUTE
        {
            (2 + self.route_distance / 2 + target.value / 10)
                .min(TRAILBLAZER_BONUS_CAP)
        } else {
            0
        };
        let stamina = if bonus > 0 {
            8.0 + f32::from(u16::try_from(self.flow.min(24)).unwrap_or(24))
        } else {
            0.0
        };
        if bonus > 0 {
            self.trailblazer_bonuses =
                self.trailblazer_bonuses.saturating_add(1);
            self.bonus_points_total =
                self.bonus_points_total.saturating_add(bonus);
            self.best_bonus = self.best_bonus.max(bonus);
        }
        let event = WayfinderEvent::Arrived {
            kind: target.kind,
            bonus,
            stamina,
            share_percent: share,
            flow: self.flow,
        };
        self.route_followed = 0;
        self.route_steps = 0;
        self.route_distance = 0;
        event
    }

    /// HUD fragment, e.g. `🧭 ✦ golden 12 · flow 5` or, contested,
    /// `🧭 ♥ heart 9 · rival 6!`. Empty only when nothing is live
    /// and the preference is Auto (Off still shows, so the player
    /// knows why there is no trail and how to get it back).
    #[must_use]
    pub fn hud_label(&self) -> String {
        if self.preference == WayfinderPreference::Off {
            return "\u{1f9ed} wayfinder off (Y)".to_string();
        }
        let mut label = match self.target {
            Some(target) => format!(
                "\u{1f9ed} {} {} {}",
                target.kind.glyph(),
                target.kind.label(),
                target.distance
            ),
            None => match self.blocked {
                Some(blocked) => format!(
                    "\u{1f9ed} \u{2716} {} blocked",
                    blocked.kind.label()
                ),
                None => return String::new(),
            },
        };
        if self.contested {
            let _ = write!(
                label,
                " \u{b7} rival {}!",
                self.rival_distance.unwrap_or(0)
            );
        } else if self.flow >= 3 {
            let _ = write!(label, " \u{b7} flow {}", self.flow);
        }
        if self.target.is_some()
            && let Some(blocked) = self.blocked
        {
            let _ = write!(label, " \u{b7} \u{2716}{}", blocked.kind.label());
        }
        label
    }

    /// Game-over summary lines. Empty when the trail never ran.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.targets_picked == 0 && self.routes_completed == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Wayfinder {}: {} route(s) completed, {} Trailblazer bonus(es) for {} pts (best +{}, best flow {})",
            self.preference.name(),
            self.routes_completed,
            self.trailblazer_bonuses,
            self.bonus_points_total,
            self.best_bonus,
            self.best_flow,
        )];
        if self.contested_warnings > 0 || self.blocked_repicks > 0 {
            lines.push(format!(
                "Rival-closer warnings {}; blocked re-picks {}",
                self.contested_warnings, self.blocked_repicks
            ));
        }
        lines
    }
}

impl Game {
    /// Cycle Auto -> Food -> Forage -> Remnant -> Off (`Y`), with
    /// the usual audio + narration + chat confirmation.
    pub fn cycle_wayfinder(&mut self) -> WayfinderPreference {
        let preference = self.wayfinder.cycle_preference();
        self.emit_audio(AudioEvent::Wayfinder {
            moment: 0,
            detail: preference.audio_code(),
        });
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Wayfinder,
            format!("Wayfinder {}", preference.name()),
        );
        self.chat_log.push_back((
            format!(
                "Wayfinder: {} (Y cycles Auto/Food/Forage/Remnant/Off).",
                preference.name()
            ),
            crate::color::Color::Cyan,
        ));
        preference
    }

    /// Every live objective on the board, as wayfinder candidates.
    fn wayfinder_candidates(&self) -> Vec<ObjectiveCandidate> {
        let mut candidates = vec![ObjectiveCandidate::new(
            ObjectiveKind::Food,
            self.food,
            30,
            None,
        )];
        if let Some((point, spawn_tick)) = self.bonus_food {
            let age = self.sim_tick.saturating_sub(spawn_tick);
            let left = u64::from(super::BONUS_TTL_TICKS).saturating_sub(age);
            candidates.push(ObjectiveCandidate::new(
                ObjectiveKind::BonusFood,
                point,
                45,
                u32::try_from(left).ok(),
            ));
        }
        if super::ForageEngine::mode_supported(self.mode) {
            for patch in &self.forage.patches {
                let (points, _, _) = patch.payoff();
                match patch.stage() {
                    ForageStage::Golden => {
                        let (sprout, ripe, golden, _) =
                            patch.species.stage_ticks();
                        let left =
                            (sprout + ripe + golden).saturating_sub(patch.age_ticks);
                        candidates.push(ObjectiveCandidate::new(
                            ObjectiveKind::GoldenForage,
                            patch.point,
                            35 + points,
                            Some(left),
                        ));
                    }
                    ForageStage::Ripe => {
                        candidates.push(ObjectiveCandidate::new(
                            ObjectiveKind::RipeForage,
                            patch.point,
                            10 + points,
                            None,
                        ));
                    }
                    ForageStage::Sprout | ForageStage::Rotten => {}
                }
            }
        }
        if super::RemnantEngine::mode_supported(self.mode) {
            for shard in &self.remnant.shards {
                if !shard.collectible() {
                    continue;
                }
                let (kind, value) = if shard.kind == RemnantKind::Heart {
                    (ObjectiveKind::RemnantHeart, 80)
                } else {
                    (ObjectiveKind::RemnantShard, 15 + shard.points())
                };
                candidates.push(ObjectiveCandidate::new(
                    kind,
                    shard.point,
                    value,
                    Some(shard.ticks_left()),
                ));
            }
        }
        if super::HuntEngine::mode_supported(self.mode) {
            for prey in &self.hunt.prey {
                candidates.push(ObjectiveCandidate::new(
                    ObjectiveKind::Prey,
                    prey.point,
                    // Discounted: prey runs, so its face value
                    // overstates the route; at full value the
                    // trail (and autopilot) farmed prey and
                    // starved on food (seed 7 gap 5210 ticks).
                    (prey.catch_points() / 4).clamp(8, 35),
                    None,
                ));
            }
        }
        if let Some(beacon) = self.contracts.beacon()
            && let Some(contract) = &self.contracts.active
        {
            candidates.push(ObjectiveCandidate::new(
                ObjectiveKind::ContractBeacon,
                beacon,
                contract.reward_score.clamp(30, 90),
                Some(contract.ticks_left()),
            ));
        }
        candidates
    }

    /// Wayfinder tick (see `wayfinder.rs`): re-pick the best
    /// objective, lay the breadcrumb trail, call contested races,
    /// and pay Trailblazer bonuses on arrival. Runs after forage,
    /// remnant, rivals, and contracts have settled for the tick, so
    /// every objective and head is final.
    #[expect(clippy::too_many_lines, reason = "one tick hook, events handled together")]
    pub(crate) fn update_wayfinder(&mut self) {
        if self.state != GameState::Playing
            || !Wayfinder::mode_supported(self.mode)
        {
            return;
        }
        let head = self.snake.head();
        let mut blocked = self.obstacles.clone();
        blocked.extend(self.mines.iter().copied());
        // Bodies block the trail, except the head (the start) and
        // the tail (it moves away this tick, so routing through it
        // is honest).
        let body_len = self.snake.body.len();
        blocked.extend(
            self.snake
                .body
                .iter()
                .skip(1)
                .take(body_len.saturating_sub(2))
                .copied(),
        );
        for rival in self.rivals.rivals.iter().filter(|rival| rival.alive) {
            blocked.extend(rival.body.iter().skip(1).copied());
        }
        if let Some(player2) = &self.player2 {
            blocked.extend(player2.body.iter().copied());
        }
        for bot in &self.bots {
            blocked.extend(bot.body.iter().copied());
        }
        let rival_heads: Vec<Point> = self
            .rivals
            .rivals
            .iter()
            .filter(|rival| rival.alive)
            .filter_map(super::Rival::head)
            .collect();
        let candidates = self.wayfinder_candidates();
        let board = WayBoard {
            width: self.width,
            height: self.height,
            wrap: self.wrap_mode,
            head,
            blocked,
        };
        for event in self.wayfinder.update(&board, &candidates, &rival_heads) {
            match event {
                WayfinderEvent::TargetPicked { .. } => {}
                WayfinderEvent::Contested {
                    kind,
                    distance,
                    rival_distance,
                } => {
                    self.emit_audio(AudioEvent::Wayfinder {
                        moment: 2,
                        detail: kind.level(),
                    });
                    self.announcer.push(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wayfinder,
                        format!(
                            "Rival closer to the {}: rival {rival_distance} steps, you {distance}",
                            kind.name()
                        ),
                    );
                }
                WayfinderEvent::Blocked { kind } => {
                    self.emit_audio(AudioEvent::Wayfinder {
                        moment: 3,
                        detail: kind.level(),
                    });
                    self.announcer.push(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wayfinder,
                        format!(
                            "The {} is walled off: trail re-picked the next best route",
                            kind.name()
                        ),
                    );
                }
                WayfinderEvent::Arrived {
                    kind,
                    bonus,
                    stamina,
                    share_percent,
                    flow,
                } => {
                    if bonus > 0 {
                        self.score = self.score.saturating_add(bonus);
                        // Trailblazer flow charges the reflex too.
                        let reflex_full = self.reflex.on_trailblazer();
                        self.reflex_note_fill(reflex_full);
                        self.director
                            .award(super::ScoreSource::Pickup, bonus);
                        let (chain, _) = self.director.combo.register_eat();
                        self.combo = chain;
                        if let Some(event) = self.momentum.refuel(stamina) {
                            self.handle_momentum_events(vec![event]);
                        }
                        self.emit_audio(AudioEvent::Wayfinder {
                            moment: 1,
                            detail: u8::try_from(flow.min(24)).unwrap_or(24),
                        });
                        let (hx, hy) = (f32::from(head.x), f32::from(head.y));
                        self.spawn_particles(
                            hx,
                            hy,
                            14,
                            crate::color::Color::Cyan,
                            '\u{1f9ed}',
                        );
                        self.spawn_floating_text(
                            hx,
                            hy,
                            format!("TRAILBLAZER +{bonus}"),
                            crate::color::Color::Cyan,
                        );
                        self.announcer.push(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Wayfinder,
                            format!(
                                "Trailblazer: followed {share_percent}% of the route to the {} for {bonus} points",
                                kind.name()
                            ),
                        );
                    }
                }
            }
        }
    }
}
