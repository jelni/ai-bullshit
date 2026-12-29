//! Beaver Engine: the water finally has an
//! engineer.
//!
//! Playtest evidence (2026-12-29, headless
//! autopilot runs, seeds 1-2): the runs ended at
//! ticks 167 and 525 with water covering about
//! 15% of the board, and that water was pure
//! scenery. The Water Engine routed it, the
//! Frost Engine skinned it, fish and frogs lived
//! in it — but nothing on the board *changed*
//! it. Rivers never rose, banks never flooded,
//! no structure ever appeared in the current,
//! and crossing the pond was the same swim on
//! tick 10 as on tick 1,000. The word `beaver`
//! appeared in zero source files.
//!
//! The Beaver Engine settles a colony on the
//! bank and lets it work:
//!
//! * **A lodge, a family, a plan.** On the first
//!   tick with water on the board a colony —
//!   adults, yearlings, and kits who stay home —
//!   founds a lodge on the best-flora bank cell
//!   beside the water and surveys a dam line
//!   across the nearest reach. The plan is a
//!   row of segments in the current; everything
//!   after is labour.
//! * **Gnaw, haul, build.** Workers (adults and
//!   yearlings) gnaw shore flora into logs —
//!   stumps stay behind as the receipt — haul
//!   them to the line, and raise one segment at
//!   a time, height 0..=9, until it stands
//!   complete. Watching a segment complete from
//!   nearby pays witness points; the colony
//!   does not need you, but it notices you.
//! * **The pond answers.** As completeness and
//!   mean height grow, the pond level rises
//!   behind the dam and backwater floods the
//!   low land beside the water into wetland:
//!   the board visibly changes under the
//!   colony's work, and the flooded margin is
//!   marked so the snake can read where the
//!   water went.
//! * **Weather argues back.** Storm and gale
//!   fronts, hard rain, and a high tide pile
//!   pressure on the line: leaks open in the
//!   weakest segment, and a surge can tear a
//!   complete segment down into a breach. The
//!   pond drains through the gap until the
//!   colony repairs it — repair jumps the
//!   queue ahead of new building. Flame on or
//!   beside the dam or lodge eats timber the
//!   same way fire eats ice.
//! * **Tail-slap.** A snake head (or a fox, or
//!   an owl) coming close to the lodge sends
//!   the colony diving: an alarm slap, everyone
//!   hidden, building paused until the bank is
//!   quiet again. Keep a respectful distance
//!   instead — still, not sprinting, in the
//!   ring beyond alarm range — and the colony
//!   settles around you for stillness points,
//!   the way the rabbits taught.
//! * **The dam is a bridge.** Crossing on top of
//!   completed segments is a dry crossing over
//!   water that used to mean a swim; four or
//!   more dam cells in one crossing pay by
//!   distance and the tallest timber trusted.
//!
//! Deterministic arithmetic over the other
//! engines' fields and seed+tick hashes: the
//! same bank always founds the same lodge and
//! raises the same dam, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Tallest a dam segment can be built.
pub const BEAVER_DAM_MAX: u8 = 9;
/// Height at which a segment stands complete
/// (holds water, bears the snake dry).
pub const BEAVER_DAM_COMPLETE: u8 = 5;
/// Most segments one dam line plans.
pub const BEAVER_PLAN_MAX: usize = 16;
/// Work credit one gnawed tree costs.
pub const BEAVER_GNAW_WORK: u32 = 24;
/// Logs one gnawed tree yields.
pub const BEAVER_LOGS_PER_TREE: u32 = 3;
/// Work credit one height level of dam costs.
pub const BEAVER_BUILD_WORK: u32 = 18;
/// Highest pond level behind the dam.
pub const BEAVER_POND_MAX: u8 = 9;
/// Pressure at or above which leaks open.
pub const BEAVER_LEAK_PRESSURE: u32 = 70;
/// Pressure at or above which surges strike.
pub const BEAVER_SURGE_PRESSURE: u32 = 90;
/// Ticks between surges under storm pressure.
pub const BEAVER_SURGE_TICKS: u32 = 150;
/// Height a surge tears off the weakest segment.
pub const BEAVER_SURGE_DAMAGE: u8 = 3;
/// Leak strength that costs a segment height.
pub const BEAVER_LEAK_BREAK: u8 = 4;
/// Head distance that slaps the alarm.
pub const BEAVER_ALARM_RADIUS: u32 = 3;
/// Predator distance that slaps the alarm.
pub const BEAVER_PREDATOR_RADIUS: u32 = 5;
/// Ticks the colony stays hidden after a slap.
pub const BEAVER_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const BEAVER_ALARM_COOLDOWN: u32 = 240;
/// Stillness ring: beyond alarm, within sight.
pub const BEAVER_STILL_MIN: u32 = 4;
pub const BEAVER_STILL_MAX: u32 = 7;
/// Quiet ticks one stillness takes.
pub const BEAVER_STILL_TICKS: u32 = 45;
/// Points one stillness beside the lodge pays.
pub const BEAVER_STILL_POINTS: u32 = 8;
/// Ticks until stillness can be kept again.
pub const BEAVER_STILL_COOLDOWN: u32 = 900;
/// Dam cells a dry crossing must span to pay.
pub const BEAVER_CROSSING_MIN: u32 = 4;
/// Head distance that witnesses a completion.
pub const BEAVER_WITNESS_RADIUS: u32 = 12;
/// Points for witnessing a segment complete.
pub const BEAVER_WITNESS_POINTS: u32 = 6;
/// Ticks of flame that cost a segment height.
pub const BEAVER_BURN_TICKS: u32 = 15;

/// What the colony is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BeaverState {
    /// No water found yet; no lodge.
    #[default]
    Searching,
    /// Gnawing shore flora into logs.
    Gnawing,
    /// Hauling and building the line.
    Building,
    /// Repairing a breach before anything else.
    Repairing,
    /// Dived and hidden after a tail-slap.
    Hidden,
    /// Dam complete; maintaining the pond.
    Settled,
}

impl BeaverState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a bank",
            Self::Gnawing => "gnawing",
            Self::Building => "building",
            Self::Repairing => "repairing the breach",
            Self::Hidden => "hidden",
            Self::Settled => "settled",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Gnawing => "gnawing",
            Self::Building => "building",
            Self::Repairing => "repairing",
            Self::Hidden => "hidden",
            Self::Settled => "settled",
        }
    }
}

/// The landscape fields one beaver tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct BeaverFields<'a> {
    /// Water depth per cell (0 = dry land).
    pub depth: &'a [u8],
    /// Flora density per cell (the timber).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (low land floods).
    pub level: &'a [u8],
}

impl BeaverFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8) {
        (
            self.depth.get(idx).copied().unwrap_or(0),
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
        )
    }
}

/// Pressure the weather puts on the dam line.
///
/// Storm and gale fronts load the current
/// hardest, hard rain swells it, and a high
/// tide backs water against the timber; a clear
/// calm day barely leans on it. Pure, so tests
/// and staged playtests can reason about one
/// front.
#[must_use]
pub fn beaver_pressure(
    front: Front,
    intensity: u8,
    tide_level_milli: i32,
) -> u32 {
    let base = match front {
        Front::Storm => 60,
        Front::Gale => 40,
        Front::Rain => 25,
        Front::Snowfall => 15,
        Front::Bloom | Front::LeafFall | Front::Fog => 8,
        Front::Clear | Front::Heatwave | Front::Frost => 4,
    };
    let gust = match front {
        Front::Storm => u32::from(intensity) * 20,
        Front::Gale => u32::from(intensity) * 15,
        Front::Rain => u32::from(intensity) * 12,
        _ => u32::from(intensity) * 2,
    };
    let tide = (tide_level_milli.max(0) / 400).min(25);
    #[expect(
        clippy::cast_sign_loss,
        reason = "tide term clamped non-negative above"
    )]
    let tide = tide as u32;
    base + gust + tide
}

/// Pond level the dam can hold: completeness
/// does most of the work, mean height the rest.
/// A half-built line holds a puddle; a complete
/// tall line holds the full pond.
#[must_use]
pub const fn beaver_pond_target(
    completeness_permille: u32,
    mean_height_tenths: u32,
) -> u8 {
    let held = completeness_permille * 7 / 1_000
        + mean_height_tenths * 3 / 90;
    if held > BEAVER_POND_MAX as u32 {
        BEAVER_POND_MAX
    } else {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to BEAVER_POND_MAX above"
        )]
        {
            held as u8
        }
    }
}

/// Points for a dry dam crossing: distance,
/// plus the tallest timber trusted, capped so
/// one long dam cannot outpay a level.
#[must_use]
pub const fn beaver_crossing_points(
    cells: u32,
    peak_height: u8,
) -> u32 {
    let points = cells + peak_height as u32;
    if points > 36 { 36 } else { points }
}

/// Workers on the line: adults and yearlings
/// labour, kits stay in the lodge, and nobody
/// works while the colony is hidden.
#[must_use]
pub const fn beaver_workers(
    adults: u8,
    yearlings: u8,
    hidden: bool,
) -> u32 {
    if hidden {
        0
    } else {
        adults as u32 + yearlings as u32
    }
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x))
        + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the colony's
/// only dice: same bank, same lodge.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the beaver engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeaverEvent {
    /// The colony founded its lodge.
    Founded { adults: u8, yearlings: u8, kits: u8 },
    /// A segment reached complete height.
    /// `points` is the witness payment (0 when
    /// nobody was near enough to see it).
    SegmentComplete {
        points: u32,
        complete: u32,
        planned: u32,
    },
    /// Every planned segment stands complete.
    DamComplete { segments: u32 },
    /// The pond rose to a new level.
    PondRose { level: u8, wetland: u32 },
    /// A surge or fire tore a segment down.
    Breach { height: u8, breaches: u32 },
    /// The breached segment stands complete
    /// again.
    Repaired { repairs: u32 },
    /// Tail-slap: the colony dived.
    Alarm { alarms: u32 },
    /// Quiet company beside the lodge paid.
    Stillness { points: u32, total: u32 },
    /// A dry dam crossing paid.
    Crossing {
        points: u32,
        cells: u32,
        total: u32,
    },
}

/// The colony's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/breach/dam latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BeaverEngine {
    /// Beaver marks visible (`:` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Dam height 0..=`BEAVER_DAM_MAX` per cell.
    pub dam: Vec<u8>,
    /// Leak strength per dam cell.
    pub leak: Vec<u8>,
    /// Wetland strength 0..=9 on flooded land.
    pub wetland: Vec<u8>,
    /// Gnawed-stump marks on shore flora.
    pub stump: Vec<u8>,
    /// Whether the fields are sized for this
    /// board.
    pub generated: bool,
    /// Whether the colony has founded a lodge.
    pub founded: bool,
    /// The lodge cell on the bank.
    pub lodge: Point,
    /// Lodge timber integrity 0..=9.
    pub lodge_integrity: u8,
    /// Planned dam segments, in build order.
    pub plan: Vec<Point>,
    /// The family: workers and kits at home.
    pub adults: u8,
    pub yearlings: u8,
    pub kits: u8,
    /// Logs stockpiled at the lodge.
    pub logs: u32,
    /// Head cell as of the last tick.
    pub head: Point,
    /// What the colony is doing.
    pub state: BeaverState,
    /// Pond level held behind the dam, 0..=9.
    pub pond_level: u8,
    /// Planned / complete / leaking segments and
    /// flooded cells as of the last tick.
    pub planned_segments: u32,
    pub complete_segments: u32,
    pub leaking_segments: u32,
    pub wetland_cells: u32,
    pub stump_cells: u32,
    /// Dam height / wetland under the head.
    pub head_dam: u8,
    pub head_wetland: u8,
    /// Pressure on the line as of the last tick.
    pub pressure: u32,
    /// Ticks left hidden after a tail-slap.
    pub hidden_ticks: u32,
    /// Quiet ticks kept in the stillness ring.
    pub still_ticks: u32,
    /// Consecutive complete-dam cells crossed.
    pub crossing_cells: u32,
    pub crossing_peak: u8,
    // Run ledger.
    pub ticks: u64,
    pub trees_gnawed: u32,
    pub logs_hauled: u32,
    pub segments_completed: u32,
    pub dam_completions: u32,
    pub breaches: u32,
    pub repairs: u32,
    pub alarms: u32,
    pub crossings: u32,
    pub crossing_points: u32,
    pub witnessed: u32,
    pub witness_points: u32,
    pub stillnesses: u32,
    pub stillness_points: u32,
    pub peak_pond_level: u8,
    pub peak_wetland_cells: u32,
    pub pond_ticks: u64,
    pub toggles: u32,
    work_credit: u32,
    pond_credit: i32,
    surge_countdown: u32,
    burn_credit: u32,
    breach_open: bool,
    dam_latched: bool,
    alarm_cooldown: u32,
    still_cooldown: u32,
    prev_head: Option<Point>,
}

impl Default for BeaverEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            dam: Vec::new(),
            leak: Vec::new(),
            wetland: Vec::new(),
            stump: Vec::new(),
            generated: false,
            founded: false,
            lodge: Point::default(),
            lodge_integrity: 9,
            plan: Vec::new(),
            adults: 0,
            yearlings: 0,
            kits: 0,
            logs: 0,
            head: Point::default(),
            state: BeaverState::Searching,
            pond_level: 0,
            planned_segments: 0,
            complete_segments: 0,
            leaking_segments: 0,
            wetland_cells: 0,
            stump_cells: 0,
            head_dam: 0,
            head_wetland: 0,
            pressure: 0,
            hidden_ticks: 0,
            still_ticks: 0,
            crossing_cells: 0,
            crossing_peak: 0,
            ticks: 0,
            trees_gnawed: 0,
            logs_hauled: 0,
            segments_completed: 0,
            dam_completions: 0,
            breaches: 0,
            repairs: 0,
            alarms: 0,
            crossings: 0,
            crossing_points: 0,
            witnessed: 0,
            witness_points: 0,
            stillnesses: 0,
            stillness_points: 0,
            peak_pond_level: 0,
            peak_wetland_cells: 0,
            pond_ticks: 0,
            toggles: 0,
            work_credit: 0,
            pond_credit: 0,
            surge_countdown: BEAVER_SURGE_TICKS,
            burn_credit: 0,
            breach_open: false,
            dam_latched: false,
            alarm_cooldown: 0,
            still_cooldown: 0,
            prev_head: None,
        }
    }
}

impl BeaverEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized on the next tick.
    pub fn reset(&mut self, seed: u64, width: u16, height: u16) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.seed = seed;
        self.width = width;
        self.height = height;
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    fn cells(&self) -> usize {
        usize::from(self.width) * usize::from(self.height)
    }

    fn index(&self, point: Point) -> Option<usize> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }
        Some(
            usize::from(point.y) * usize::from(self.width)
                + usize::from(point.x),
        )
    }

    fn point_at(&self, idx: usize) -> Point {
        let width = usize::from(self.width).max(1);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cells fit u16 coordinates"
        )]
        Point {
            x: (idx % width) as u16,
            y: (idx / width) as u16,
        }
    }

    fn neighbours(&self, idx: usize) -> [Option<usize>; 4] {
        let width = usize::from(self.width).max(1);
        let x = idx % width;
        [
            if x > 0 { Some(idx - 1) } else { None },
            if x + 1 < width { Some(idx + 1) } else { None },
            idx.checked_sub(width),
            if idx + width < self.cells() {
                Some(idx + width)
            } else {
                None
            },
        ]
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.dam.len() == self.cells()
            && !self.dam.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        let cells = self.cells();
        self.dam = vec![0; cells];
        self.leak = vec![0; cells];
        self.wetland = vec![0; cells];
        self.stump = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.dam.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn dam_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.dam.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn leak_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.leak.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn wetland_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.wetland.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn stump_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.stump.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn is_lodge(&self, point: Point) -> bool {
        self.founded && self.lodge == point
    }

    /// Stage a dam segment directly (tests,
    /// staged playtests, screenshot): height set,
    /// leak cleared, and the cell joins the plan
    /// if it was not already surveyed.
    pub fn set_dam(&mut self, point: Point, height: u8) {
        if let Some(idx) = self.index(point) {
            if let Some(cell) = self.dam.get_mut(idx) {
                *cell = height.min(BEAVER_DAM_MAX);
            }
            if let Some(cell) = self.leak.get_mut(idx) {
                *cell = 0;
            }
            if !self.plan.contains(&point) {
                self.plan.push(point);
            }
        }
    }

    /// Stage the whole plan at one height.
    pub fn stage_dam(&mut self, height: u8) {
        let plan = self.plan.clone();
        for point in plan {
            self.set_dam(point, height);
        }
    }

    /// Dam completeness as a permille of the plan.
    #[must_use]
    pub const fn completeness_permille(&self) -> u32 {
        if self.planned_segments == 0 {
            return 0;
        }
        self.complete_segments * 1_000
            / self.planned_segments
    }

    /// Mean height over planned segments, tenths.
    #[must_use]
    pub fn mean_height_tenths(&self) -> u32 {
        if self.plan.is_empty() {
            return 0;
        }
        let sum: u32 = self
            .plan
            .iter()
            .map(|&p| u32::from(self.dam_at(p)))
            .sum();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "plan length is capped at survey time"
        )]
        let planned = self.plan.len() as u32;
        sum * 10 / planned.max(1)
    }

    /// Whether the colony is currently hidden.
    #[must_use]
    pub const fn is_hidden(&self) -> bool {
        self.hidden_ticks > 0
    }

    /// Found the lodge: best-flora dry bank beside
    /// water, dam line surveyed across the reach
    /// through the nearest water cell. Returns
    /// false while the board has no usable bank.
    #[expect(
        clippy::too_many_lines,
        reason = "one founding: bank, anchor, survey"
    )]
    fn found_colony(
        &mut self,
        fields: BeaverFields<'_>,
    ) -> bool {
        let cells = self.cells();
        let mut best: Option<(i64, usize)> = None;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            let (depth, flora, flame, level) = fields.at(idx);
            if depth > 0 || flame > 0 {
                continue;
            }
            let water_neighbours = self
                .neighbours(idx)
                .into_iter()
                .flatten()
                .filter(|&n| fields.at(n).0 > 0)
                .count();
            if water_neighbours == 0 {
                continue;
            }
            #[expect(
                clippy::cast_possible_wrap,
                reason = "neighbour count is at most four"
            )]
            let score = i64::from(flora) * 10
                + water_neighbours as i64 * 3
                - i64::from(level)
                + (hash(self.seed, idx) % 5) as i64;
            if best.is_none_or(|(top, _)| score > top) {
                best = Some((score, idx));
            }
        }
        let Some((_, lodge_idx)) = best else {
            return false;
        };
        self.lodge = self.point_at(lodge_idx);
        // Anchor: the water cell beside the lodge.
        let anchor = self
            .neighbours(lodge_idx)
            .into_iter()
            .flatten()
            .filter(|&n| fields.at(n).0 > 0)
            .max_by_key(|&n| fields.at(n).0)
            .unwrap_or(lodge_idx);
        let anchor_point = self.point_at(anchor);
        // Survey both lines through the anchor and
        // keep the one with more water on it: the
        // dam crosses the reach, not along it.
        let survey = |horizontal: bool| -> Vec<Point> {
            let mut line = Vec::new();
            for step in -16i32..=16 {
                let (x, y) = if horizontal {
                    (i32::from(anchor_point.x) + step,
                     i32::from(anchor_point.y))
                } else {
                    (i32::from(anchor_point.x),
                     i32::from(anchor_point.y) + step)
                };
                if x < 1
                    || y < 1
                    || x + 1 >= i32::from(self.width)
                    || y + 1 >= i32::from(self.height)
                {
                    continue;
                }
                #[expect(
                    clippy::cast_sign_loss,
                    clippy::cast_possible_truncation,
                    reason = "bounds checked above"
                )]
                let point = Point {
                    x: x as u16,
                    y: y as u16,
                };
                if let Some(idx) = self.index(point)
                    && fields.at(idx).0 > 0
                {
                    line.push(point);
                }
            }
            line
        };
        let horizontal = survey(true);
        let vertical = survey(false);
        let mut plan = if horizontal.len() >= vertical.len() {
            horizontal
        } else {
            vertical
        };
        // Cap the line around the anchor so the
        // colony builds one reachable dam, not a
        // canal across the whole board.
        if plan.len() > BEAVER_PLAN_MAX {
            let pos = plan
                .iter()
                .position(|&p| p == anchor_point)
                .unwrap_or(0);
            let start = pos
                .saturating_sub(BEAVER_PLAN_MAX / 2)
                .min(plan.len() - BEAVER_PLAN_MAX);
            plan = plan[start..start + BEAVER_PLAN_MAX].to_vec();
        }
        if plan.is_empty() {
            return false;
        }
        self.plan = plan;
        let family = hash(self.seed, lodge_idx);
        self.adults = 2;
        self.yearlings =
            1 + u8::try_from(family % 3).unwrap_or(0);
        self.kits =
            2 + u8::try_from((family >> 8) % 3).unwrap_or(0);
        self.lodge_integrity = 9;
        self.founded = true;
        true
    }

    /// The segment the colony works next: a
    /// breached segment first, then the first
    /// incomplete segment in survey order.
    fn work_target(&self) -> Option<Point> {
        if self.breach_open
            && let Some(&point) = self
                .plan
                .iter()
                .filter(|&&p| {
                    self.dam_at(p) < BEAVER_DAM_COMPLETE
                })
                .min_by_key(|&&p| self.dam_at(p))
        {
            return Some(point);
        }
        self.plan
            .iter()
            .copied()
            .find(|&p| self.dam_at(p) < BEAVER_DAM_COMPLETE)
    }

    /// Gnaw one shore tree: the richest flora
    /// within reach of the lodge that is not
    /// already a stump. The stump stays as the
    /// receipt; the logs go to the stockpile.
    fn gnaw_tree(&mut self, fields: BeaverFields<'_>) -> bool {
        let mut best: Option<(u8, usize)> = None;
        for idx in 0..self.cells() {
            let point = self.point_at(idx);
            if manhattan(point, self.lodge) > 10
                || self.stump.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let (depth, flora, flame, _) = fields.at(idx);
            if depth > 0 || flora < 2 || flame > 0 {
                continue;
            }
            if best.is_none_or(|(top, _)| flora > top) {
                best = Some((flora, idx));
            }
        }
        let Some((_, idx)) = best else {
            return false;
        };
        if let Some(cell) = self.stump.get_mut(idx) {
            *cell = 9;
        }
        self.trees_gnawed = self.trees_gnawed.saturating_add(1);
        self.logs = self.logs.saturating_add(BEAVER_LOGS_PER_TREE);
        self.logs_hauled =
            self.logs_hauled.saturating_add(BEAVER_LOGS_PER_TREE);
        true
    }

    /// Damage one segment; a complete segment
    /// torn below complete is a breach.
    fn damage_segment(
        &mut self,
        point: Point,
        amount: u8,
        events: &mut Vec<BeaverEvent>,
    ) {
        let Some(idx) = self.index(point) else {
            return;
        };
        let before = self.dam.get(idx).copied().unwrap_or(0);
        if before == 0 {
            return;
        }
        let after = before.saturating_sub(amount);
        if let Some(cell) = self.dam.get_mut(idx) {
            *cell = after;
        }
        if let Some(cell) = self.leak.get_mut(idx) {
            *cell = 0;
        }
        if before >= BEAVER_DAM_COMPLETE
            && after < BEAVER_DAM_COMPLETE
        {
            self.breach_open = true;
            self.dam_latched = false;
            self.breaches = self.breaches.saturating_add(1);
            events.push(BeaverEvent::Breach {
                height: after,
                breaches: self.breaches,
            });
        }
    }

    /// One tick of the colony: found, alarm,
    /// gnaw/build/repair, weather and fire
    /// damage, pond and wetland, stillness and
    /// the dry crossing.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: colony, dam, pond arcs"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        front: Front,
        intensity: u8,
        tide_level_milli: i32,
        predators: &[Point],
        fields: BeaverFields<'_>,
    ) -> Vec<BeaverEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.dam.len() != cells {
            self.dam = vec![0; cells];
            self.leak = vec![0; cells];
            self.wetland = vec![0; cells];
            self.stump = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.pressure =
            beaver_pressure(front, intensity, tide_level_milli);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.still_cooldown =
            self.still_cooldown.saturating_sub(1);

        if !self.founded && self.found_colony(fields) {
            events.push(BeaverEvent::Founded {
                adults: self.adults,
                yearlings: self.yearlings,
                kits: self.kits,
            });
        }
        if !self.founded {
            self.state = BeaverState::Searching;
            self.prev_head = Some(head);
            return events;
        }

        // Tail-slap: the head or a predator too
        // close to the lodge dives the colony.
        let head_close =
            manhattan(head, self.lodge) <= BEAVER_ALARM_RADIUS;
        let predator_close = predators.iter().any(|&p| {
            manhattan(p, self.lodge) <= BEAVER_PREDATOR_RADIUS
        });
        if (head_close || predator_close)
            && self.hidden_ticks == 0
            && self.alarm_cooldown == 0
        {
            self.hidden_ticks = BEAVER_HIDE_TICKS;
            self.alarm_cooldown = BEAVER_ALARM_COOLDOWN;
            self.alarms = self.alarms.saturating_add(1);
            self.still_ticks = 0;
            events.push(BeaverEvent::Alarm {
                alarms: self.alarms,
            });
        }
        let hidden = self.hidden_ticks > 0;
        if hidden {
            self.hidden_ticks -= 1;
        }

        // Labour: gnaw when the stockpile is empty,
        // otherwise build (or repair) the target.
        // Storms halve the pace; hiding stops it.
        let workers =
            beaver_workers(self.adults, self.yearlings, hidden);
        let target = self.work_target();
        if workers > 0 {
            let pace = if self.pressure >= BEAVER_SURGE_PRESSURE {
                (workers / 2).max(1)
            } else {
                workers
            };
            self.work_credit =
                self.work_credit.saturating_add(pace);
            if target.is_some() && self.logs == 0 {
                if self.work_credit >= BEAVER_GNAW_WORK {
                    self.work_credit = 0;
                    if !self.gnaw_tree(fields) {
                        // No timber in reach: driftwood
                        // keeps the colony working.
                        self.logs = self
                            .logs
                            .saturating_add(BEAVER_LOGS_PER_TREE);
                        self.logs_hauled = self
                            .logs_hauled
                            .saturating_add(BEAVER_LOGS_PER_TREE);
                    }
                }
            } else if let Some(point) = target {
                if self.work_credit >= BEAVER_BUILD_WORK {
                    self.work_credit = 0;
                    self.logs = self.logs.saturating_sub(1);
                    if let Some(idx) = self.index(point) {
                        let before =
                            self.dam.get(idx).copied().unwrap_or(0);
                        let after =
                            (before + 1).min(BEAVER_DAM_MAX);
                        if let Some(cell) =
                            self.dam.get_mut(idx)
                        {
                            *cell = after;
                        }
                        if before < BEAVER_DAM_COMPLETE
                            && after >= BEAVER_DAM_COMPLETE
                        {
                            self.segments_completed = self
                                .segments_completed
                                .saturating_add(1);
                            let complete = self
                                .plan
                                .iter()
                                .filter(|&&p| {
                                    self.dam_at(p)
                                        >= BEAVER_DAM_COMPLETE
                                })
                                .count();
                            #[expect(
                                clippy::cast_possible_truncation,
                                reason = "plan is capped"
                            )]
                            let complete = complete as u32;
                            #[expect(
                                clippy::cast_possible_truncation,
                                reason = "plan is capped"
                            )]
                            let planned = self.plan.len() as u32;
                            let witnessed = manhattan(
                                head, point,
                            ) <= BEAVER_WITNESS_RADIUS;
                            let points = if witnessed {
                                self.witnessed = self
                                    .witnessed
                                    .saturating_add(1);
                                self.witness_points = self
                                    .witness_points
                                    .saturating_add(
                                        BEAVER_WITNESS_POINTS,
                                    );
                                BEAVER_WITNESS_POINTS
                            } else {
                                0
                            };
                            events.push(
                                BeaverEvent::SegmentComplete {
                                    points,
                                    complete,
                                    planned,
                                },
                            );
                            if self.breach_open
                                && complete >= planned
                            {
                                self.breach_open = false;
                                self.repairs = self
                                    .repairs
                                    .saturating_add(1);
                                events.push(
                                    BeaverEvent::Repaired {
                                        repairs: self.repairs,
                                    },
                                );
                            }
                        }
                    }
                }
            } else {
                // Dam complete: keep a small stockpile
                // against the next storm, then rest.
                self.work_credit = 0;
                if self.logs < BEAVER_LOGS_PER_TREE
                    && self.gnaw_tree(fields)
                {
                    // Stockpile topped up.
                }
            }
        }

        // Weather argues back: leaks in the weakest
        // segment under pressure, and a surge that
        // tears timber off it outright.
        if self.pressure >= BEAVER_LEAK_PRESSURE
            && !self.plan.is_empty()
            && (self.ticks.wrapping_add(
                hash(self.seed, 7) % 13,
            ))
            .is_multiple_of(24)
            && let Some(&weakest) = self
                .plan
                .iter()
                .filter(|&&p| self.dam_at(p) > 0)
                .min_by_key(|&&p| self.dam_at(p))
            && let Some(idx) = self.index(weakest)
        {
            let leak =
                self.leak.get(idx).copied().unwrap_or(0) + 1;
            if leak >= BEAVER_LEAK_BREAK {
                self.damage_segment(weakest, 1, &mut events);
            } else if let Some(cell) = self.leak.get_mut(idx) {
                *cell = leak;
            }
        }
        if self.pressure >= BEAVER_SURGE_PRESSURE {
            self.surge_countdown =
                self.surge_countdown.saturating_sub(1);
            if self.surge_countdown == 0 {
                self.surge_countdown = BEAVER_SURGE_TICKS;
                if let Some(&weakest) = self
                    .plan
                    .iter()
                    .filter(|&&p| {
                        self.dam_at(p) >= BEAVER_DAM_COMPLETE
                    })
                    .min_by_key(|&&p| self.dam_at(p))
                {
                    self.damage_segment(
                        weakest,
                        BEAVER_SURGE_DAMAGE,
                        &mut events,
                    );
                }
            }
        } else {
            self.surge_countdown = BEAVER_SURGE_TICKS;
        }

        // Flame on or beside the line eats timber;
        // flame at the lodge eats the lodge.
        let mut burning: Option<Point> = None;
        for &point in &self.plan {
            if let Some(idx) = self.index(point) {
                let near = fields.at(idx).2 >= 3
                    || self
                        .neighbours(idx)
                        .into_iter()
                        .flatten()
                        .any(|n| fields.at(n).2 >= 4);
                if near && self.dam_at(point) > 0 {
                    burning = Some(point);
                    break;
                }
            }
        }
        if let Some(point) = burning {
            self.burn_credit =
                self.burn_credit.saturating_add(1);
            if self.burn_credit >= BEAVER_BURN_TICKS {
                self.burn_credit = 0;
                self.damage_segment(point, 1, &mut events);
            }
        } else {
            self.burn_credit = 0;
        }
        if let Some(idx) = self.index(self.lodge)
            && fields.at(idx).2 >= 3
            && self.ticks.is_multiple_of(u64::from(BEAVER_BURN_TICKS))
        {
            self.lodge_integrity =
                self.lodge_integrity.saturating_sub(1);
        }

        // Census of the line as it now stands.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "plan is capped"
        )]
        {
            self.planned_segments = self.plan.len() as u32;
        }
        self.complete_segments = 0;
        self.leaking_segments = 0;
        for &point in &self.plan {
            if self.dam_at(point) >= BEAVER_DAM_COMPLETE {
                self.complete_segments += 1;
            }
            if self.leak_at(point) > 0 {
                self.leaking_segments += 1;
            }
        }
        if !self.dam_latched
            && self.planned_segments > 0
            && self.complete_segments
                >= self.planned_segments
        {
            self.dam_latched = true;
            self.dam_completions =
                self.dam_completions.saturating_add(1);
            events.push(BeaverEvent::DamComplete {
                segments: self.planned_segments,
            });
        }

        // The pond answers: level moves toward what
        // the dam can hold, draining faster through
        // a breach than it ever rose.
        let target_level = beaver_pond_target(
            self.completeness_permille(),
            self.mean_height_tenths(),
        );
        match self.pond_level.cmp(&target_level) {
            std::cmp::Ordering::Less => {
                self.pond_credit += 1;
                if self.pond_credit >= 40 {
                    self.pond_credit = 0;
                    self.pond_level += 1;
                    events.push(BeaverEvent::PondRose {
                        level: self.pond_level,
                        wetland: self.wetland_cells,
                    });
                }
            },
            std::cmp::Ordering::Greater => {
                self.pond_credit -=
                    if self.breach_open { 4 } else { 1 };
                if self.pond_credit <= -40 {
                    self.pond_credit = 0;
                    self.pond_level -= 1;
                }
            },
            std::cmp::Ordering::Equal => {
                self.pond_credit = 0;
            },
        }
        self.peak_pond_level =
            self.peak_pond_level.max(self.pond_level);
        if self.pond_level > 0 {
            self.pond_ticks = self.pond_ticks.saturating_add(1);
        }

        // Backwater: low dry land beside water or
        // dam floods into wetland as the pond
        // rises, and dries back when it falls.
        self.wetland_cells = 0;
        self.stump_cells = 0;
        for idx in 0..cells {
            if self.stump.get(idx).copied().unwrap_or(0) > 0 {
                self.stump_cells += 1;
            }
            let (depth, _, flame, level) = fields.at(idx);
            let beside_water = self
                .neighbours(idx)
                .into_iter()
                .flatten()
                .any(|n| {
                    fields.at(n).0 > 0
                        || self.dam.get(n).copied().unwrap_or(0)
                            >= BEAVER_DAM_COMPLETE
                });
            // Backwater belongs to the pond reach
            // around the lodge, not every bank on
            // the board's whole drainage.
            let floods = depth == 0
                && flame == 0
                && beside_water
                && manhattan(self.point_at(idx), self.lodge)
                    <= 12
                && self.pond_level >= 2
                && u32::from(level)
                    <= 3 + u32::from(self.pond_level) / 2;
            let current =
                self.wetland.get(idx).copied().unwrap_or(0);
            let next = if floods {
                if (self.ticks + idx as u64).is_multiple_of(6) {
                    (current + 1).min(9)
                } else {
                    current
                }
            } else if current > 0
                && (self.ticks + idx as u64).is_multiple_of(6)
            {
                current - 1
            } else {
                current
            };
            if let Some(cell) = self.wetland.get_mut(idx) {
                *cell = next;
            }
            if next >= 2 {
                self.wetland_cells += 1;
            }
        }
        self.peak_wetland_cells =
            self.peak_wetland_cells.max(self.wetland_cells);

        // Stillness in the ring beyond the alarm:
        // quiet, not sprinting, colony settled.
        let ring = manhattan(head, self.lodge);
        if !hidden
            && !sprinting
            && self.still_cooldown == 0
            && (BEAVER_STILL_MIN..=BEAVER_STILL_MAX)
                .contains(&ring)
        {
            self.still_ticks =
                self.still_ticks.saturating_add(1);
            if self.still_ticks >= BEAVER_STILL_TICKS {
                self.still_ticks = 0;
                self.still_cooldown = BEAVER_STILL_COOLDOWN;
                self.stillnesses =
                    self.stillnesses.saturating_add(1);
                self.stillness_points = self
                    .stillness_points
                    .saturating_add(BEAVER_STILL_POINTS);
                events.push(BeaverEvent::Stillness {
                    points: BEAVER_STILL_POINTS,
                    total: self.stillnesses,
                });
            }
        } else if ring > BEAVER_STILL_MAX || sprinting {
            self.still_ticks = 0;
        }

        // The dry crossing: complete dam under the
        // head counts; stepping off settles it.
        self.head_dam = self.dam_at(head);
        self.head_wetland = self.wetland_at(head);
        let stepped = self.prev_head != Some(head);
        if self.head_dam >= BEAVER_DAM_COMPLETE {
            if stepped {
                self.crossing_cells =
                    self.crossing_cells.saturating_add(1);
                self.crossing_peak =
                    self.crossing_peak.max(self.head_dam);
            }
        } else {
            if self.crossing_cells >= BEAVER_CROSSING_MIN {
                let points = beaver_crossing_points(
                    self.crossing_cells,
                    self.crossing_peak,
                );
                self.crossings =
                    self.crossings.saturating_add(1);
                self.crossing_points =
                    self.crossing_points.saturating_add(points);
                events.push(BeaverEvent::Crossing {
                    points,
                    cells: self.crossing_cells,
                    total: self.crossings,
                });
            }
            self.crossing_cells = 0;
            self.crossing_peak = 0;
        }

        self.state = if hidden {
            BeaverState::Hidden
        } else if self.breach_open {
            BeaverState::Repairing
        } else if target.is_none() {
            BeaverState::Settled
        } else if self.logs == 0 {
            BeaverState::Gnawing
        } else {
            BeaverState::Building
        };
        self.prev_head = Some(head);
        events
    }

    /// Board glyph at a cell: lodge first, then
    /// the dam ladder (leaking timber reads
    /// broken), stumps, and flooded wetland.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.is_lodge(point) {
            return Some('⌂');
        }
        let height = self.dam_at(point);
        if height > 0 {
            if self.leak_at(point) >= 2 {
                return Some('╳');
            }
            return Some(match height {
                1..=2 => '▂',
                3..=4 => '▅',
                5..=7 => '█',
                _ => '▓',
            });
        }
        if self.stump_at(point) > 0 {
            return Some('⊙');
        }
        match self.wetland_at(point) {
            5..=9 => Some('≋'),
            2..=4 => Some('∴'),
            _ => None,
        }
    }

    /// Whether the mark at a cell must read
    /// through flora and water glyphs (lodge and
    /// standing dam do; wetland does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.is_lodge(point)
            || self.dam_at(point) >= 3
            || self.leak_at(point) >= 2
    }

    /// Glyph colour (r, g, b) at a cell: lodge
    /// amber, timber browns deepening with
    /// height, pale leak warning, wetland teal.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.is_lodge(point) {
            return Some((232, 176, 96));
        }
        let height = self.dam_at(point);
        if height > 0 {
            if self.leak_at(point) >= 2 {
                return Some((240, 150, 110));
            }
            return Some(match height {
                1..=2 => (150, 110, 70),
                3..=4 => (128, 90, 52),
                5..=7 => (105, 72, 40),
                _ => (86, 58, 32),
            });
        }
        if self.stump_at(point) > 0 {
            return Some((170, 140, 100));
        }
        if self.wetland_at(point) >= 2 {
            return Some((90, 170, 160));
        }
        None
    }

    /// Web/screenshot wash: dam timber, wetland
    /// backwater, and a warm lodge glow. Same
    /// model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if self.is_lodge(point) {
            return Some(((232, 176, 96), 0.35));
        }
        let height = self.dam_at(point);
        if height > 0 {
            let color = self.color_at(point)?;
            return Some((
                color,
                f32::from(height).mul_add(0.05, 0.18),
            ));
        }
        let wetland = self.wetland_at(point);
        if wetland >= 2 {
            return Some((
                (90, 170, 160),
                f32::from(wetland).mul_add(0.02, 0.08),
            ));
        }
        if self.stump_at(point) > 0 {
            return Some(((170, 140, 100), 0.15));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let mean = self.mean_height_tenths();
        format!(
            "🦫 {} · colony {}A {}Y {}K · dam {}/{} complete ({}‰) mean {}.{} · pond {} wetland {} logs {} leaks {} · head dam {} wetland {} · still {}/{} · crossings {} breaches {} alarms {} [:]",
            self.state.tag(),
            self.adults,
            self.yearlings,
            self.kits,
            self.complete_segments,
            self.planned_segments,
            self.completeness_permille(),
            mean / 10,
            mean % 10,
            self.pond_level,
            self.wetland_cells,
            self.logs,
            self.leaking_segments,
            self.head_dam,
            self.head_wetland,
            self.still_ticks,
            BEAVER_STILL_TICKS,
            self.crossings,
            self.breaches,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.crossings >= 2 && self.stillnesses >= 1 {
            "Lodge Keeper"
        } else if self.crossings >= 1
            || self.witnessed >= 3
        {
            "Dam Friend"
        } else if self.stillnesses >= 1 {
            "Quiet Neighbour"
        } else if self.dam_completions >= 1 {
            "Pond Witness"
        } else if self.founded {
            "Bank Watcher"
        } else {
            "Dry-Land Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦫 Beaver: colony {}A {}Y {}K, {} tree(s) gnawed, {} log(s) hauled, {} segment(s) completed ({} witnessed +{} pts), {} dam completion(s), pond peak {} with {} wetland cell(s), {} breach(es) / {} repair(s), {} alarm(s), {} dry crossing(s) +{} pts, {} stillness(es) +{} pts — {}",
            self.adults,
            self.yearlings,
            self.kits,
            self.trees_gnawed,
            self.logs_hauled,
            self.segments_completed,
            self.witnessed,
            self.witness_points,
            self.dam_completions,
            self.peak_pond_level,
            self.peak_wetland_cells,
            self.breaches,
            self.repairs,
            self.alarms,
            self.crossings,
            self.crossing_points,
            self.stillnesses,
            self.stillness_points,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// beaver fields if they are stale.
    pub fn ensure_beaver(&mut self) {
        self.ensure_frost();
        self.beaver
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the beaver marks (`:`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_beaver_view(&mut self) -> bool {
        self.ensure_beaver();
        let view = self.beaver.toggle_view();
        self.emit_audio(AudioEvent::Beaver {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Beaver,
            if view {
                format!(
                    "Beaver view on: the colony is {}, dam {} of {} segments complete ({} permille), pond level {}, {} wetland cells; cross on completed timber to stay dry, and keep out of tail-slap range of the lodge",
                    self.beaver.state.name(),
                    self.beaver.complete_segments,
                    self.beaver.planned_segments,
                    self.beaver.completeness_permille(),
                    self.beaver.pond_level,
                    self.beaver.wetland_cells,
                )
            } else {
                "Beaver view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Beaver: dam marks {} (: toggles; the colony builds, the pond rises, completed timber is a dry bridge).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Beaver tick (see `beaver.rs`): the colony
    /// over the final water, flora, flame, and
    /// terrain of the tick, after the frost skin
    /// and before the Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_beaver(&mut self) {
        if self.state != GameState::Playing
            || !BeaverEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_beaver();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let front = self.season.front;
        let intensity = self.season.intensity;
        let tide_level_milli = self.tide.level_milli;
        let mut predators: Vec<Point> = self
            .fox
            .population
            .iter()
            .map(|fox| fox.pos)
            .collect();
        predators.extend(
            self.owl.population.iter().map(|owl| owl.pos),
        );
        let depth = self.water.depth.clone();
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let fields = BeaverFields {
            depth: &depth,
            flora: &flora,
            flame: &flame,
            level: &level,
        };
        let events = self.beaver.on_tick(
            head,
            sprinting,
            front,
            intensity,
            tide_level_milli,
            &predators,
            fields,
        );
        for event in events {
            match event {
                BeaverEvent::Founded {
                    adults,
                    yearlings,
                    kits,
                } => {
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "A beaver colony founded its lodge on the bank: {adults} adults, {yearlings} yearlings, {kits} kits; a dam line is surveyed across the water"
                        ),
                    );
                },
                BeaverEvent::SegmentComplete {
                    points,
                    complete,
                    planned,
                } => {
                    if points > 0 {
                        self.score =
                            self.score.saturating_add(points);
                        self.director
                            .award(ScoreSource::Pickup, points);
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            format!("🦫 SEGMENT +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 0,
                        detail: u8::try_from(
                            complete.min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "A dam segment stands complete: {complete} of {planned} segments{}",
                            if points > 0 {
                                format!(
                                    ", witnessed for +{points} points"
                                )
                            } else {
                                String::new()
                            }
                        ),
                    );
                },
                BeaverEvent::DamComplete { segments } => {
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 0,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦫 DAM COMPLETE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "The dam stands complete across {segments} segments; the pond will rise behind it and the timber is a dry bridge"
                        ),
                    );
                },
                BeaverEvent::PondRose { level, wetland } => {
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 1,
                        detail: level,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "The pond rose to level {level} behind the dam; {wetland} wetland cells flooded on the low banks"
                        ),
                    );
                },
                BeaverEvent::Breach { height, breaches } => {
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 2,
                        detail: height,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦫 DAM BREACH".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "The dam breached: a segment torn down to height {height} ({breaches} breaches this run); the pond drains until the colony repairs it"
                        ),
                    );
                },
                BeaverEvent::Repaired { repairs } => {
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 0,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "The breach is repaired and the line stands complete again ({repairs} repairs this run)"
                        ),
                    );
                },
                BeaverEvent::Alarm { alarms } => {
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "Tail-slap: the colony dived and hid ({alarms} alarms this run); building pauses until the bank is quiet"
                        ),
                    );
                },
                BeaverEvent::Stillness { points, total } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 1,
                        detail: 8,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦫 STILLNESS +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "Stillness beside the lodge: the colony settled around you, +{points} points ({total} stillnesses this run)"
                        ),
                    );
                },
                BeaverEvent::Crossing {
                    points,
                    cells,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Beaver {
                        moment: 0,
                        detail: u8::try_from(
                            cells.min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦫 DRY CROSSING +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Beaver,
                        format!(
                            "Dry crossing: {cells} dam cells on completed timber, +{points} points ({total} crossings this run)"
                        ),
                    );
                },
            }
        }
    }
}
