//! Squirrel Engine: the canopy finally has
//! a hoarder.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the staged board lines showed
//! otter, wolf, lynx, and bear all working
//! their grounds, dens, and rounds — but
//! "squirrel", "cache", "drey", and "canopy"
//! appeared zero times. Nothing gathers mast
//! in autumn, buries it in a hundred single
//! holes, digs it up from memory under snow,
//! or plants next year's trees by forgetting
//! where dinner went. The flora engine grows
//! the meadow, but no animal in it is a
//! gardener by accident.
//!
//! The Squirrel Engine gives the land that
//! scatter-hoard:
//!
//! * **One resident, a drey, canopy trees.**
//!   A single adult founds a drey in thick
//!   cover on raised dry ground, claims a
//!   lookout perch, and works a circuit of
//!   mast trees — oak, hazel, and pine —
//!   scored from flora, terrain, and water,
//!   connected by worn canopy routes.
//! * **Scatter-hoarding is the year.** In
//!   autumn hyper-hoarding the resident
//!   gathers nut after nut and buries each
//!   one alone, in its own hole, scattered
//!   across the board: a real cache field
//!   with per-cache state. Winter is spent
//!   mostly in the drey, venturing out to
//!   dig caches up by memory and smell —
//!   but some are forgotten, some are stolen
//!   by jays and rodents, and in spring the
//!   forgotten ones sprout as saplings that
//!   feed back into the flora itself.
//!   Spring brings kits in the drey; summer
//!   is foraging and kit play; storms and
//!   winter gales shelter the drey.
//! * **Alarm bark and tail-flag.** A fox,
//!   owl, or lynx near the resident or the
//!   drey stops the world: bark, tail
//!   flagging, freeze — then a dash for the
//!   trees. Foraging is interrupted, and
//!   quiet company in the watch ring can
//!   witness the bark itself.
//! * **The verbs are witness, read, run,
//!   tour.** Quiet company witnesses a bury
//!   or a winter dig-up; standing at fresh
//!   dig sign reads where a cache went in
//!   (or was robbed); running a canopy
//!   route pays by span; touring every mast
//!   tree in one outing latches the round.
//!   Sprinting at the drey, flame there, or
//!   a predator at the kits scatters the
//!   family in.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same drey, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Mast trees on the canopy circuit.
pub const SQUIRREL_TREES: u32 = 8;
/// Sprinting head distance that scatters kits.
pub const SQUIRREL_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-drey distance that scatters.
pub const SQUIRREL_PREDATOR_RADIUS: u32 = 3;
/// Predator distance that triggers the bark.
pub const SQUIRREL_BARK_RADIUS: u32 = 6;
/// Ticks the family stays in after a scatter.
pub const SQUIRREL_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const SQUIRREL_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const SQUIRREL_WATCH_MIN: u32 = 4;
pub const SQUIRREL_WATCH_MAX: u32 = 11;
/// Points witnessing a bury pays.
pub const SQUIRREL_BURY_POINTS: u32 = 10;
/// Points witnessing a dig-up pays.
pub const SQUIRREL_RETRIEVAL_POINTS: u32 = 12;
/// Points witnessing the alarm bark pays.
pub const SQUIRREL_BARK_POINTS: u32 = 8;
/// Fresh dig-sign ticks reading takes.
pub const SQUIRREL_SIGN_TICKS: u32 = 25;
/// Points standing at fresh dig sign pays.
pub const SQUIRREL_SIGN_POINTS: u32 = 8;
/// Dig sign strength that counts as fresh.
pub const SQUIRREL_SIGN_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const SQUIRREL_WITNESS_COOLDOWN: u32 = 600;
/// Route wear that counts as a canopy route.
pub const SQUIRREL_ROUTE_MIN: u8 = 4;
/// Worn cells a followed route must span.
pub const SQUIRREL_ROUTE_FOLLOW_MIN: u32 = 8;
/// Points completing the mast-tree tour pays.
pub const SQUIRREL_TOUR_POINTS: u32 = 12;
/// How far from the drey caches scatter.
pub const SQUIRREL_TERRITORY_RADIUS: u32 = 26;
/// Most caches the field holds at once.
pub const SQUIRREL_CACHE_CAP: u32 = 64;
/// Ticks burying one nut takes.
pub const SQUIRREL_BURY_TICKS: u32 = 14;
/// Ticks digging one cache up takes.
pub const SQUIRREL_DIG_TICKS: u32 = 16;
/// Ticks the alarm freeze / tail-flag lasts.
pub const SQUIRREL_FREEZE_TICKS: u32 = 30;
/// Ticks between winter retrieval trips.
pub const SQUIRREL_RETRIEVAL_GAP: u32 = 110;
/// Percent of buried caches winter forgets.
pub const SQUIRREL_FORGET_PERCENT: u64 = 28;
/// Frost/snow thickness that counts as deep.
pub const SQUIRREL_SNOW_MIN: u8 = 3;
/// Mast kinds: acorn, hazelnut, pinecone.
pub const SQUIRREL_MAST_ACORN: u8 = 0;
pub const SQUIRREL_MAST_HAZEL: u8 = 1;
pub const SQUIRREL_MAST_PINECONE: u8 = 2;

/// What the family is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SquirrelState {
    /// No drey founded yet.
    #[default]
    Searching,
    /// Spring: kits in the drey, short trips.
    Nursing,
    /// Travelling the canopy to a mast tree.
    Foraging,
    /// Gathering nuts at a mast tree.
    Gathering,
    /// Carrying a nut out to bury it.
    Hoarding,
    /// Digging a cache in, or up.
    Digging,
    /// Eating at a tree or a dug-up cache.
    Eating,
    /// Kits playing around the drey.
    Playing,
    /// Alarm bark: frozen, tail flagging.
    Alarmed,
    /// Dashing home to the drey.
    Returning,
    /// Scattered in after an alarm.
    Scattered,
    /// Sheltering in the drey from storm.
    Sheltering,
    /// Winter: in the drey between dig-ups.
    Wintering,
    /// Resting on the lookout perch.
    Resting,
}

impl SquirrelState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a drey",
            Self::Nursing => "nursing kits in the drey",
            Self::Foraging => "running the canopy",
            Self::Gathering => "gathering mast",
            Self::Hoarding => "carrying a nut to bury",
            Self::Digging => "digging at a cache",
            Self::Eating => "eating a nut",
            Self::Playing => "kits playing at the drey",
            Self::Alarmed => "barking, tail flagging",
            Self::Returning => "dashing home",
            Self::Scattered => "scattered into the drey",
            Self::Sheltering => "sheltering from the storm",
            Self::Wintering => "wintering in the drey",
            Self::Resting => "resting on the perch",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Nursing => "nursing",
            Self::Foraging => "foraging",
            Self::Gathering => "gathering",
            Self::Hoarding => "hoarding",
            Self::Digging => "digging",
            Self::Eating => "eating",
            Self::Playing => "playing",
            Self::Alarmed => "alarmed",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Sheltering => "sheltering",
            Self::Wintering => "wintering",
            Self::Resting => "resting",
        }
    }
}

/// A family member's place in it.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SquirrelRole {
    /// The one resident adult; owns the hoard.
    #[default]
    Resident,
    /// This spring's kit, in and around the drey.
    Kit,
    /// Grown kit of autumn; disperses by winter.
    Juvenile,
}

impl SquirrelRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Kit => "kit",
            Self::Juvenile => "juvenile",
        }
    }
}

/// What one squirrel is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SquirrelMood {
    /// In or at the drey.
    #[default]
    Home,
    /// Running the canopy to a mast tree.
    ToTree,
    /// Gathering at the tree.
    Gathering,
    /// Carrying a nut to its burying hole.
    ToCache,
    /// Digging the nut in.
    Burying,
    /// Running to a remembered cache.
    ToRetrieve,
    /// Digging the cache up.
    Digging,
    /// Eating what it gathered or dug up.
    Eating,
    /// Frozen in alarm, barking, tail up.
    AlarmFreeze,
    /// Kit play around the drey.
    Playing,
    /// Resting on the perch.
    Resting,
    /// Dashing home, or away for good.
    Returning,
}

/// One squirrel: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Squirrel {
    pub role: SquirrelRole,
    pub mood: SquirrelMood,
    pub pos: Point,
    pub target: Point,
    /// Out of the drey right now.
    pub out: bool,
    /// Ticks left gathering, burying, playing.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
    /// Mast kind being carried (`SQUIRREL_MAST_*`),
    /// or `u8::MAX` for empty paws.
    pub carrying: u8,
}

impl Default for Squirrel {
    fn default() -> Self {
        Self {
            role: SquirrelRole::Resident,
            mood: SquirrelMood::Home,
            pos: Point::default(),
            target: Point::default(),
            out: false,
            busy_ticks: 0,
            picks: 0,
            carrying: u8::MAX,
        }
    }
}

/// What became of one buried nut.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CacheState {
    /// Buried and remembered.
    #[default]
    Buried,
    /// Buried and forgotten: spring's sapling.
    Forgotten,
    /// Dug up and eaten by its owner.
    Retrieved,
    /// Robbed by a jay or rodent.
    Stolen,
    /// Forgotten, then sprouted in spring.
    Sprouted,
}

impl CacheState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Buried => "buried",
            Self::Forgotten => "forgotten",
            Self::Retrieved => "retrieved",
            Self::Stolen => "stolen",
            Self::Sprouted => "sprouted",
        }
    }
}

/// One scatter-hoarded nut in its own hole.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Cache {
    pub pos: Point,
    /// Mast kind (`SQUIRREL_MAST_*`).
    pub kind: u8,
    pub state: CacheState,
    /// Engine tick it was buried.
    pub buried_tick: u64,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            kind: SQUIRREL_MAST_ACORN,
            state: CacheState::Buried,
            buried_tick: 0,
        }
    }
}

/// The landscape fields one squirrel tick
/// reads. All slices are row-major board
/// cells; short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquirrelFields<'a> {
    /// Flora density per cell (mast cover).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (raised ground).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (caches stay dry).
    pub depth: &'a [u8],
}

impl SquirrelFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
        )
    }

    /// Mast a cell offers: flora is the crop
    /// (real flora runs 0..=9, staged fields
    /// may run higher; both read relatively),
    /// raised dry ground helps, flame and
    /// standing water hold no nuts.
    fn mast(&self, idx: usize) -> u32 {
        let (flora, flame, level, _ice, depth) = self.at(idx);
        if flame > 0 || depth >= 2 {
            return 0;
        }
        u32::from(flora) * 20 + u32::from(level) * 4
    }
}

/// Whether the squirrel runs in this weather:
/// storm and gale shelter the drey; rain is
/// fine hoarding weather.
#[must_use]
pub const fn squirrel_comes_out(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Whether dig sign stays fresh: fog, rain,
/// and snowfall hold the turned earth dark.
#[must_use]
pub const fn squirrel_dig_holds(front: Front) -> bool {
    matches!(front, Front::Fog | Front::Rain | Front::Snowfall)
}

/// Cells a squirrel covers in one tick: quick
/// in the canopy, slower wallowing in snow.
#[must_use]
pub const fn squirrel_speed(ice: u8, front: Front) -> u32 {
    if ice >= SQUIRREL_SNOW_MIN
        || matches!(front, Front::Snowfall | Front::Frost)
    {
        1
    } else {
        2
    }
}

/// Ticks gathering one nut takes, by season:
/// autumn mast falls fast and the hoarding
/// is frantic; spring pickings are lean.
#[must_use]
pub const fn squirrel_gather_ticks(season: Season) -> u32 {
    match season {
        Season::Spring => 34,
        Season::Summer => 26,
        Season::Autumn => 16,
        Season::Winter => 40,
    }
}

/// Mast crop multiplier by season (percent):
/// autumn is the glut the year turns on.
#[must_use]
pub const fn squirrel_mast_rate(season: Season) -> u32 {
    match season {
        Season::Spring => 25,
        Season::Summer => 60,
        Season::Autumn => 160,
        Season::Winter => 5,
    }
}

/// Name of a mast kind.
#[must_use]
pub const fn squirrel_mast_name(kind: u8) -> &'static str {
    match kind {
        SQUIRREL_MAST_HAZEL => "hazelnut",
        SQUIRREL_MAST_PINECONE => "pinecone",
        _ => "acorn",
    }
}

/// Points for running a canopy route: span,
/// plus deepest wear trusted, capped so one
/// route cannot outpay a level.
#[must_use]
pub const fn squirrel_route_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Family shape for a seed and season.
///
/// The resident always; kits from spring
/// through summer; grown juveniles in
/// autumn, dispersed before winter.
#[must_use]
pub const fn squirrel_family(
    seed: u64,
    season: Season,
) -> (u8, u8, u8) {
    let resident = 1;
    let kits = match season {
        Season::Spring | Season::Summer => {
            2 + (hash(seed, 53) % 3) as u8
        },
        _ => 0,
    };
    let juveniles = match season {
        Season::Autumn => 1 + (hash(seed, 59) % 3) as u8,
        _ => 0,
    };
    (resident, kits, juveniles)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the
/// squirrel's only dice: same ground, same
/// drey, same forgotten caches.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the squirrel engine wants
/// announced or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SquirrelEvent {
    /// The resident founded drey and circuit.
    Founded { kits: u8, juveniles: u8 },
    /// An outing from the drey began.
    Outing { out: u32 },
    /// A nut gathered at a mast tree.
    Gathered { gathered: u32, kind: u8 },
    /// A nut buried in its own hole.
    Buried { caches: u32, kind: u8 },
    /// Quiet company witnessed a bury.
    BuryWitness { points: u32, total: u32 },
    /// A cache dug up and eaten.
    Retrieved { retrieved: u32, left: u32 },
    /// Quiet company witnessed a dig-up.
    RetrievalWitness { points: u32, total: u32 },
    /// Caches slipped from memory.
    Forgotten { forgotten: u32 },
    /// A cache robbed by jay or rodent.
    Stolen { stolen: u32 },
    /// Forgotten caches sprouted saplings.
    Sprouted { sprouted: u32, saplings: u32 },
    /// Kits born / emerged at the drey.
    KitsEmerged { kits: u32 },
    /// Juveniles dispersed off the board.
    Dispersed { dispersals: u32 },
    /// Alarm bark at a predator, tail up.
    AlarmBark { barks: u32 },
    /// Quiet company witnessed the bark.
    BarkWitness { points: u32, total: u32 },
    /// The family scattered into the drey.
    Scattered { alarms: u32 },
    /// Standing at fresh dig sign, read.
    SignRead { points: u32, total: u32 },
    /// A canopy route run and paid.
    RouteRun { points: u32, cells: u32, total: u32 },
    /// Every mast tree toured in one outing.
    DreyTour { points: u32, total: u32 },
    /// The resident dashed home to rest.
    Returned { outings: u32 },
}

/// The family's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/outing/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct SquirrelEngine {
    /// Squirrel marks visible (`8` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the drey has been founded.
    pub founded: bool,
    /// The drey cell, in thick cover.
    pub drey: Point,
    /// Lookout perch near the drey.
    pub perch: Point,
    /// Mast trees on the canopy circuit.
    pub trees: Vec<Point>,
    /// Mast kind of each tree.
    pub tree_kinds: Vec<u8>,
    /// Nuts left on each tree.
    pub tree_mast: Vec<u32>,
    /// The family itself.
    pub family: Vec<Squirrel>,
    /// The scatter-hoard: one nut per hole.
    pub caches: Vec<Cache>,
    /// Canopy-route wear 0..=9 per cell.
    pub routes: Vec<u8>,
    /// Fresh dig sign 0..=9 per cell.
    pub dig: Vec<u8>,
    /// Mast density 0..=255 per cell.
    pub mast: Vec<u8>,
    /// Sapling growth 0..=9 per cell.
    pub saplings: Vec<u8>,
    /// Sprouted cells the game layer has not
    /// yet fed back into the flora.
    pub pending_sprouts: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The family's state as of the last tick.
    pub state: SquirrelState,
    /// Squirrels out of the drey last tick.
    pub out: u32,
    /// Resident hunger 0..=100.
    pub hunger: u32,
    /// Resident condition 0..=100: the hoard
    /// made flesh, drained by a hard winter.
    pub condition: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// Next tree on the circuit schedule.
    pub tree_index: u32,
    /// Trees visited this outing (resident).
    pub trees_visited: u32,
    /// Whether weather holds dig sign fresh.
    pub dig_holds: bool,
    /// Whether the resident is in deep snow.
    pub in_snow: bool,
    /// Ticks the family stays in post-scatter.
    pub hide_ticks: u32,
    /// Ticks until the next winter dig-up.
    pub retrieval_timer: u32,
    /// Dig sign freshness on the head.
    pub head_dig: u8,
    /// Fresh dig-sign ticks kept standing.
    pub sign_ticks: u32,
    /// Worn cells spanned by the current
    /// route running, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Mast trees visited this outing, mask.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub gathered: u64,
    pub buried: u64,
    pub retrieved: u64,
    pub forgotten: u64,
    pub stolen: u64,
    pub sprouted: u64,
    pub eaten: u64,
    pub kit_plays: u64,
    pub litters: u32,
    pub dispersals: u32,
    pub barks: u32,
    pub alarms: u32,
    pub peak_caches: u32,
    pub bury_witnesses: u32,
    pub bury_points: u32,
    pub retrieval_witnesses: u32,
    pub retrieval_points: u32,
    pub bark_witnesses: u32,
    pub bark_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub route_runs: u32,
    pub route_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_out: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    outing_latched: bool,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    bark_cooldown: u32,
    witness_cooldown: u32,
}

impl Default for SquirrelEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            drey: Point::default(),
            perch: Point::default(),
            trees: Vec::new(),
            tree_kinds: Vec::new(),
            tree_mast: Vec::new(),
            family: Vec::new(),
            caches: Vec::new(),
            routes: Vec::new(),
            dig: Vec::new(),
            mast: Vec::new(),
            saplings: Vec::new(),
            pending_sprouts: Vec::new(),
            generated: false,
            head: Point::default(),
            state: SquirrelState::Searching,
            out: 0,
            hunger: 55,
            condition: 50,
            season: Season::Spring,
            tree_index: 0,
            trees_visited: 0,
            dig_holds: false,
            in_snow: false,
            hide_ticks: 0,
            retrieval_timer: 0,
            head_dig: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            outings: 0,
            gathered: 0,
            buried: 0,
            retrieved: 0,
            forgotten: 0,
            stolen: 0,
            sprouted: 0,
            eaten: 0,
            kit_plays: 0,
            litters: 0,
            dispersals: 0,
            barks: 0,
            alarms: 0,
            peak_caches: 0,
            bury_witnesses: 0,
            bury_points: 0,
            retrieval_witnesses: 0,
            retrieval_points: 0,
            bark_witnesses: 0,
            bark_points: 0,
            sign_reads: 0,
            sign_points: 0,
            route_runs: 0,
            route_points: 0,
            tours: 0,
            tour_points: 0,
            peak_out: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            outing_latched: false,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            bark_cooldown: 0,
            witness_cooldown: 0,
        }
    }
}

impl SquirrelEngine {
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
        Point {
            x: u16::try_from(idx % width).unwrap_or(0),
            y: u16::try_from(idx / width).unwrap_or(0),
        }
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.routes.len() == self.cells()
            && !self.routes.is_empty()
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
        self.routes = vec![0; cells];
        self.dig = vec![0; cells];
        self.mast = vec![0; cells];
        self.saplings = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet.
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.routes.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn route_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.routes.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn dig_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.dig.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn mast_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.mast.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn sapling_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.saplings.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_drey(&self, point: Point) -> bool {
        self.founded
            && point.x == self.drey.x
            && point.y == self.drey.y
    }

    #[must_use]
    pub const fn is_perch(&self, point: Point) -> bool {
        self.founded
            && point.x == self.perch.x
            && point.y == self.perch.y
    }

    #[must_use]
    pub fn is_tree(&self, point: Point) -> bool {
        self.trees.contains(&point)
    }

    /// Mast kind of the tree on a cell.
    #[must_use]
    pub fn tree_kind_at(&self, point: Point) -> Option<u8> {
        self.trees
            .iter()
            .position(|&tree| tree == point)
            .and_then(|i| self.tree_kinds.get(i).copied())
    }

    /// How many trees bear one mast kind.
    #[must_use]
    pub fn trees_of_kind(&self, kind: u8) -> u32 {
        let mut count = 0u32;
        for &tree_kind in &self.tree_kinds {
            if tree_kind == kind {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// The cache on a cell, if one lies there.
    #[must_use]
    pub fn cache_at(&self, point: Point) -> Option<Cache> {
        self.caches
            .iter()
            .find(|cache| cache.pos == point)
            .copied()
    }

    /// Caches in one state right now.
    #[must_use]
    pub fn caches_in(&self, state: CacheState) -> u32 {
        u32::try_from(
            self.caches
                .iter()
                .filter(|cache| cache.state == state)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Remembered stores: buried caches the
    /// resident can still dig up.
    #[must_use]
    pub fn stores(&self) -> u32 {
        self.caches_in(CacheState::Buried)
    }

    /// The resident's cell, out or in.
    #[must_use]
    pub fn resident_pos(&self) -> Point {
        self.family
            .iter()
            .find(|sq| sq.role == SquirrelRole::Resident)
            .map_or(self.drey, |sq| sq.pos)
    }

    /// Whether the resident is out right now.
    #[must_use]
    pub fn resident_out(&self) -> bool {
        self.family.iter().any(|sq| {
            sq.role == SquirrelRole::Resident && sq.out
        })
    }

    /// The squirrel on a cell, if any is out.
    #[must_use]
    pub fn squirrel_at(&self, point: Point) -> Option<SquirrelRole> {
        self.family
            .iter()
            .find(|sq| sq.out && sq.pos == point)
            .map(|sq| sq.role)
    }

    /// Resident / kits / juveniles.
    #[must_use]
    pub fn family_counts(&self) -> (u32, u32, u32) {
        let mut counts = (0, 0, 0);
        for sq in &self.family {
            match sq.role {
                SquirrelRole::Resident => counts.0 += 1,
                SquirrelRole::Kit => counts.1 += 1,
                SquirrelRole::Juvenile => counts.2 += 1,
            }
        }
        counts
    }

    /// Worn canopy-route cells across the board.
    #[must_use]
    pub fn route_cells(&self) -> u32 {
        u32::try_from(
            self.routes
                .iter()
                .filter(|&&wear| wear >= SQUIRREL_ROUTE_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells currently fresh with dig sign.
    #[must_use]
    pub fn dig_cells(&self) -> u32 {
        u32::try_from(
            self.dig
                .iter()
                .filter(|&&fresh| fresh >= SQUIRREL_SIGN_FRESH)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Sapling cells standing right now.
    #[must_use]
    pub fn sapling_cells(&self) -> u32 {
        u32::try_from(
            self.saplings.iter().filter(|&&g| g > 0).count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage route wear directly (tests,
    /// staged playtests, screenshot).
    pub fn set_route(&mut self, point: Point, wear: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.routes.get_mut(idx)
        {
            *cell = wear.min(9);
        }
    }

    /// Stage dig sign directly (tests).
    pub fn set_dig(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.dig.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    /// Stage a cache directly (tests, staged
    /// playtests): one nut, one hole, one state.
    pub fn plant_cache(
        &mut self,
        pos: Point,
        kind: u8,
        state: CacheState,
    ) {
        self.caches.push(Cache {
            pos,
            kind,
            state,
            buried_tick: self.ticks,
        });
        self.paint_dig(pos, 9);
    }

    fn clamp_interior(&self, x: i32, y: i32) -> Point {
        let max_x = i32::from(self.width).saturating_sub(2).max(1);
        let max_y = i32::from(self.height).saturating_sub(2).max(1);
        Point {
            x: u16::try_from(x.clamp(1, max_x)).unwrap_or(1),
            y: u16::try_from(y.clamp(1, max_y)).unwrap_or(1),
        }
    }

    /// Found the drey in the thickest cover on
    /// raised dry ground, claim a lookout
    /// perch, pick the mast-tree circuit where
    /// flora runs richest (oak, hazel, pine in
    /// rotation so the crop is never one kind),
    /// wear the canopy routes between them,
    /// and seed the season's starting hoard:
    /// autumn begins with a few caches in,
    /// winter with a remembered store and some
    /// already forgotten, spring with saplings
    /// where last year's forgetting sprouted.
    /// Best-site fallback keeps any board
    /// habitable, meadow or no meadow.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: drey, perch, trees, routes, mast, family, hoard"
    )]
    fn found(&mut self, season: Season, fields: SquirrelFields<'_>) {
        let cells = self.cells();
        let mut best_idx = cells / 2;
        let mut best_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            let (flora, flame, level, _ice, depth) =
                fields.at(idx);
            let margin = point
                .x
                .min(point.y)
                .min(self.width - 1 - point.x)
                .min(self.height - 1 - point.y);
            let edge = if margin < 5 {
                i64::from(5 - margin) * 25
            } else {
                0
            };
            // Thick cover, raised, dry: flora and
            // level weigh most; water in the drey
            // is the one true failure.
            let score = i64::from(flora) * 16
                + i64::from(level) * 12
                - edge
                - i64::from(depth) * 220
                - i64::from(flame) * 200
                + i64::try_from(hash(self.seed, idx) % 17)
                    .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best_idx = idx;
            }
        }
        self.drey = self.point_at(best_idx);
        self.founded = true;
        self.prev_season = Some(season);
        // Mast field from the land itself.
        for idx in 0..cells.min(self.mast.len()) {
            let mast = fields.mast(idx);
            self.mast[idx] =
                u8::try_from(mast.min(255)).unwrap_or(255);
        }
        // Perch: raised cover within sight.
        let mut perch = self.clamp_interior(
            i32::from(self.drey.x) + 3,
            i32::from(self.drey.y) - 2,
        );
        let mut perch_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || manhattan(point, self.drey) < 3
                || manhattan(point, self.drey) > 9
            {
                continue;
            }
            let (flora, flame, level, _ice, depth) =
                fields.at(idx);
            if flame > 0 || depth >= 2 {
                continue;
            }
            let score = i64::from(level) * 14
                + i64::from(flora) * 6
                - i64::from(manhattan(point, self.drey)) * 3
                + i64::try_from(hash(self.seed, idx) % 11)
                    .unwrap_or(0);
            if score > perch_score {
                perch_score = score;
                perch = point;
            }
        }
        self.perch = perch;
        // Mast trees: richest flora, spread apart
        // inside the territory reach; a ring
        // around the drey on a bare board.
        let mut ranked: Vec<(i64, Point)> = Vec::new();
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || manhattan(point, self.drey) < 4
                || manhattan(point, self.drey)
                    > SQUIRREL_TERRITORY_RADIUS
            {
                continue;
            }
            let (_flora, flame, _level, _ice, depth) =
                fields.at(idx);
            if flame > 0 || depth >= 2 {
                continue;
            }
            let score = i64::from(fields.mast(idx))
                - i64::from(manhattan(point, self.drey)) * 2
                + i64::try_from(hash(self.seed, idx) % 29)
                    .unwrap_or(0);
            ranked.push((score, point));
        }
        ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        for &(_score, point) in &ranked {
            if self.trees.len() >= SQUIRREL_TREES as usize {
                break;
            }
            if self
                .trees
                .iter()
                .all(|&tree| manhattan(tree, point) >= 5)
            {
                self.trees.push(point);
            }
        }
        let radius = i32::try_from(
            (u32::from(self.width.min(self.height)) / 3).max(4),
        )
        .unwrap_or(6);
        let ring = [
            (radius, 0),
            (radius / 2, radius),
            (-radius / 2, radius),
            (-radius, 0),
            (-radius / 2, -radius),
            (radius / 2, -radius),
            (radius, radius / 2),
            (-radius, -radius / 2),
        ];
        for &(dx, dy) in &ring {
            if self.trees.len() >= SQUIRREL_TREES as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.drey.x) + dx,
                i32::from(self.drey.y) + dy,
            );
            if !self.trees.contains(&spot) {
                self.trees.push(spot);
            }
        }
        // Kinds in rotation from a seed offset:
        // the circuit always bears acorn, hazel,
        // and pinecone, so the hoard mixes.
        let offset = (hash(self.seed, 61) % 3) as u8;
        self.tree_kinds = (0..self.trees.len())
            .map(|i| {
                (offset + u8::try_from(i).unwrap_or(0)) % 3
            })
            .collect();
        self.tree_mast = self
            .trees
            .iter()
            .map(|&tree| {
                6 + u32::from(self.mast_at(tree)) / 16
            })
            .collect();
        // Generations-old canopy routes wear
        // faintly tree to tree, drey to perch,
        // and drey to every mast tree.
        let trees = self.trees.clone();
        for pair in trees.windows(2) {
            self.wear_line(pair[0], pair[1], SQUIRREL_ROUTE_MIN);
        }
        if trees.len() > 2 {
            self.wear_line(
                *trees.last().unwrap_or(&self.drey),
                trees[0],
                SQUIRREL_ROUTE_MIN,
            );
        }
        self.wear_line(self.drey, self.perch, SQUIRREL_ROUTE_MIN);
        for tree in trees {
            self.wear_line(self.drey, tree, SQUIRREL_ROUTE_MIN);
        }
        self.paint_dig(self.drey, 7);
        let (_resident, kits, juveniles) =
            squirrel_family(self.seed, season);
        let mut roles = vec![SquirrelRole::Resident];
        roles.extend(std::iter::repeat_n(
            SquirrelRole::Kit,
            usize::from(kits),
        ));
        roles.extend(std::iter::repeat_n(
            SquirrelRole::Juvenile,
            usize::from(juveniles),
        ));
        self.family = roles
            .into_iter()
            .map(|role| Squirrel {
                role,
                mood: SquirrelMood::Home,
                pos: self.drey,
                target: self.drey,
                out: false,
                busy_ticks: 0,
                picks: 0,
                carrying: u8::MAX,
            })
            .collect();
        if kits > 0 {
            self.litters = self.litters.saturating_add(1);
        }
        self.season = season;
        self.hunger = match season {
            Season::Winter => 65,
            Season::Autumn => 45,
            _ => 55,
        };
        self.condition = match season {
            Season::Spring => 45,
            Season::Summer => 60,
            Season::Autumn => 75,
            Season::Winter => 70,
        };
        // The season's starting hoard, buried by
        // the resident before we arrived.
        let seed_caches = match season {
            Season::Autumn => 6,
            Season::Winter => 12,
            _ => 0,
        };
        for n in 0..seed_caches {
            if let Some(site) =
                self.pick_cache_site(n, fields)
            {
                let kind = u8::try_from(n % 3).unwrap_or(0);
                let state = if season == Season::Winter
                    && hash(self.seed ^ 0xF09, n as usize) % 100
                        < SQUIRREL_FORGET_PERCENT
                {
                    CacheState::Forgotten
                } else {
                    CacheState::Buried
                };
                if state == CacheState::Forgotten {
                    self.forgotten =
                        self.forgotten.saturating_add(1);
                }
                self.caches.push(Cache {
                    pos: site,
                    kind,
                    state,
                    buried_tick: 0,
                });
                self.buried = self.buried.saturating_add(1);
                self.paint_dig(site, 6);
            }
        }
        if season == Season::Spring {
            // Last year's forgetting, already up:
            // a few saplings near the circuit.
            for n in 0..4u32 {
                if let Some(site) =
                    self.pick_cache_site(100 + n, fields)
                    && let Some(idx) = self.index(site)
                    && let Some(cell) = self.saplings.get_mut(idx)
                {
                    *cell = 5;
                    self.sprouted =
                        self.sprouted.saturating_add(1);
                    self.pending_sprouts.push(site);
                }
            }
        }
        self.peak_caches = self.stores();
        if season == Season::Winter {
            self.state = SquirrelState::Wintering;
            self.retrieval_timer = 30;
        }
    }

    /// Wear a straight-ish canopy route between
    /// two cells up to at least `wear`.
    fn wear_line(&mut self, from: Point, to: Point, wear: u8) {
        let mut pos = from;
        for _ in 0..256 {
            if let Some(idx) = self.index(pos)
                && let Some(cell) = self.routes.get_mut(idx)
            {
                *cell = (*cell).max(wear.min(9));
            }
            if pos == to {
                break;
            }
            pos = step_toward(pos, to);
        }
    }

    /// Paint dig sign: fresh on the hole
    /// itself, weaker on the ring around it.
    fn paint_dig(&mut self, center: Point, strength: u8) {
        for (dx, dy, level) in [
            (0, 0, strength),
            (1, 0, strength.saturating_sub(2)),
            (-1, 0, strength.saturating_sub(2)),
            (0, 1, strength.saturating_sub(2)),
            (0, -1, strength.saturating_sub(2)),
            (1, 1, strength.saturating_sub(4)),
            (-1, 1, strength.saturating_sub(4)),
            (1, -1, strength.saturating_sub(4)),
            (-1, -1, strength.saturating_sub(4)),
        ] {
            let cell = self.clamp_interior(
                i32::from(center.x) + dx,
                i32::from(center.y) + dy,
            );
            if let Some(idx) = self.index(cell)
                && let Some(dig) = self.dig.get_mut(idx)
            {
                *dig = (*dig).max(level);
            }
        }
    }

    /// Pick the next mast tree: crop left,
    /// rotation by picks, distance, and a
    /// seasonal appetite. A tree picked bare
    /// is skipped until mast regrows.
    fn pick_tree(
        &self,
        sq: &Squirrel,
        fields: SquirrelFields<'_>,
    ) -> Point {
        if self.trees.is_empty() {
            return self.drey;
        }
        let mut best = self.trees[0];
        let mut best_score = i64::MIN;
        for (i, &tree) in self.trees.iter().enumerate() {
            let flame = self
                .index(tree)
                .map_or(0, |idx| fields.at(idx).1);
            if flame > 0 {
                continue;
            }
            let crop = i64::from(
                self.tree_mast.get(i).copied().unwrap_or(0),
            );
            let rotation = if usize::try_from(sq.picks)
                .unwrap_or(0)
                % self.trees.len()
                == i
            {
                60
            } else {
                0
            };
            let score = crop * 10 + rotation
                - i64::from(manhattan(tree, sq.pos)) * 2
                + i64::try_from(
                    hash(
                        self.seed
                            ^ u64::from(sq.picks)
                                .wrapping_mul(131),
                        i,
                    ) % 17,
                )
                .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = tree;
            }
        }
        best
    }

    /// Pick a burying hole: dry, covered,
    /// scattered — far from the drey, far from
    /// every other cache, in a rotating sector
    /// of the territory so the hoard spreads
    /// across the whole board instead of
    /// clustering under one tree.
    fn pick_cache_site(
        &self,
        salt: u32,
        fields: SquirrelFields<'_>,
    ) -> Option<Point> {
        let cells = self.cells();
        let sector = salt % 4;
        let mut best: Option<Point> = None;
        let mut best_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            let dist_drey = manhattan(point, self.drey);
            if !(4..=SQUIRREL_TERRITORY_RADIUS).contains(&dist_drey)
            {
                continue;
            }
            let (flora, flame, _level, _ice, depth) =
                fields.at(idx);
            if flame > 0 || depth >= 1 {
                continue;
            }
            if self.trees.contains(&point)
                || point == self.drey
                || point == self.perch
            {
                continue;
            }
            // Scatter: no two holes close, and
            // the farther from the nearest cache
            // the better, up to a cap.
            let mut nearest = u32::MAX;
            for cache in &self.caches {
                if matches!(
                    cache.state,
                    CacheState::Buried | CacheState::Forgotten
                ) {
                    nearest =
                        nearest.min(manhattan(point, cache.pos));
                }
            }
            if nearest < 3 {
                continue;
            }
            // Rotating quadrant preference.
            let east = point.x >= self.drey.x;
            let south = point.y >= self.drey.y;
            let quadrant = match (east, south) {
                (true, true) => 0,
                (false, true) => 1,
                (false, false) => 2,
                (true, false) => 3,
            };
            let sector_bonus = if quadrant == sector {
                90
            } else {
                0
            };
            let score = sector_bonus
                + i64::from(nearest.min(12)) * 14
                + i64::from(flora) * 4
                - i64::from(dist_drey) * 2
                + i64::try_from(
                    hash(
                        self.seed
                            ^ u64::from(salt).wrapping_mul(977),
                        idx,
                    ) % 61,
                )
                .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = Some(point);
            }
        }
        best
    }

    /// Move one family member toward its
    /// target, wearing the canopy routes.
    /// Returns arrival.
    fn dash_toward(&mut self, i: usize, steps: u32) -> bool {
        for _ in 0..steps {
            let pos = self.family[i].pos;
            let target = self.family[i].target;
            if pos == target {
                return true;
            }
            let next = step_toward(pos, target);
            self.family[i].pos = next;
            if let Some(idx) = self.index(next)
                && let Some(cell) = self.routes.get_mut(idx)
                && (*cell > 0 || self.ticks.is_multiple_of(4))
            {
                *cell = cell.saturating_add(1).min(9);
            }
        }
        self.family[i].pos == self.family[i].target
    }

    /// Seasonal family turns, the year's arc:
    /// spring kits and sprouting, summer kit
    /// play, autumn juveniles and the glut,
    /// winter dispersal, forgetting, and the
    /// long drey season on stored nuts.
    #[expect(
        clippy::too_many_lines,
        reason = "one turn: sprouting, kits, juveniles, forgetting"
    )]
    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<SquirrelEvent>,
    ) {
        self.season = season;
        match season {
            Season::Spring => {
                // Juveniles disperse; forgotten
                // caches sprout into saplings the
                // flora will feel; kits are born.
                let leaving = self.family_counts().2;
                self.dispersals =
                    self.dispersals.saturating_add(leaving);
                self.family.retain(|sq| {
                    sq.role == SquirrelRole::Resident
                });
                let mut sprouted_now = 0u32;
                for cache in &mut self.caches {
                    if cache.state == CacheState::Forgotten {
                        cache.state = CacheState::Sprouted;
                        sprouted_now += 1;
                        self.pending_sprouts.push(cache.pos);
                    }
                }
                if sprouted_now > 0 {
                    self.sprouted = self
                        .sprouted
                        .saturating_add(u64::from(sprouted_now));
                    let positions: Vec<Point> = self
                        .caches
                        .iter()
                        .filter(|cache| {
                            cache.state == CacheState::Sprouted
                        })
                        .map(|cache| cache.pos)
                        .collect();
                    for pos in positions {
                        if let Some(idx) = self.index(pos)
                            && let Some(cell) =
                                self.saplings.get_mut(idx)
                        {
                            *cell = (*cell).max(6);
                        }
                    }
                    events.push(SquirrelEvent::Sprouted {
                        sprouted: sprouted_now,
                        saplings: self.sapling_cells(),
                    });
                }
                let kits =
                    2 + (hash(self.seed, 53) % 3) as u32;
                for _ in 0..kits {
                    self.family.push(Squirrel {
                        role: SquirrelRole::Kit,
                        mood: SquirrelMood::Home,
                        pos: self.drey,
                        target: self.drey,
                        out: false,
                        busy_ticks: 0,
                        picks: 0,
                        carrying: u8::MAX,
                    });
                }
                self.litters = self.litters.saturating_add(1);
                self.hunger = self.hunger.max(60);
                if leaving > 0 {
                    events.push(SquirrelEvent::Dispersed {
                        dispersals: self.dispersals,
                    });
                }
                events.push(SquirrelEvent::KitsEmerged { kits });
            },
            Season::Summer => {
                self.family.retain(|sq| {
                    sq.role != SquirrelRole::Juvenile
                });
                if self.family_counts().1 == 0 {
                    let kits =
                        2 + (hash(self.seed, 53) % 3) as u32;
                    for _ in 0..kits {
                        self.family.push(Squirrel {
                            role: SquirrelRole::Kit,
                            mood: SquirrelMood::Home,
                            pos: self.drey,
                            target: self.drey,
                            out: false,
                            busy_ticks: 0,
                            picks: 0,
                            carrying: u8::MAX,
                        });
                    }
                    self.litters =
                        self.litters.saturating_add(1);
                    events.push(SquirrelEvent::KitsEmerged {
                        kits,
                    });
                }
            },
            Season::Autumn => {
                // Kits are juveniles now; the mast
                // glut begins and hunger rides low
                // while the hoard rides high.
                let mut young = 0u32;
                for sq in &mut self.family {
                    if sq.role == SquirrelRole::Kit {
                        sq.role = SquirrelRole::Juvenile;
                        young += 1;
                    }
                }
                if young == 0 && self.family_counts().2 == 0 {
                    let juveniles =
                        1 + (hash(self.seed, 59) % 3) as u32;
                    for _ in 0..juveniles {
                        self.family.push(Squirrel {
                            role: SquirrelRole::Juvenile,
                            mood: SquirrelMood::Home,
                            pos: self.drey,
                            target: self.drey,
                            out: false,
                            busy_ticks: 0,
                            picks: 0,
                            carrying: u8::MAX,
                        });
                    }
                }
                for mast in &mut self.tree_mast {
                    *mast = (*mast + 10).min(24);
                }
            },
            Season::Winter => {
                // Juveniles disperse to dreys of
                // their own; memory starts to
                // leak: a share of the hoard is
                // forgotten before the snow.
                let leaving = self.family_counts().2;
                self.dispersals =
                    self.dispersals.saturating_add(leaving);
                self.family.retain(|sq| {
                    sq.role == SquirrelRole::Resident
                });
                for sq in &mut self.family {
                    sq.out = false;
                    sq.mood = SquirrelMood::Home;
                    sq.pos = self.drey;
                    sq.target = self.drey;
                    sq.busy_ticks = 0;
                    sq.carrying = u8::MAX;
                }
                let mut forgotten_now = 0u32;
                for (i, cache) in
                    self.caches.iter_mut().enumerate()
                {
                    if cache.state == CacheState::Buried
                        && hash(self.seed ^ 0xF09, i) % 100
                            < SQUIRREL_FORGET_PERCENT
                    {
                        cache.state = CacheState::Forgotten;
                        forgotten_now += 1;
                    }
                }
                if forgotten_now > 0 {
                    self.forgotten = self
                        .forgotten
                        .saturating_add(u64::from(forgotten_now));
                    events.push(SquirrelEvent::Forgotten {
                        forgotten: forgotten_now,
                    });
                }
                self.retrieval_timer = 40;
                self.state = SquirrelState::Wintering;
                if leaving > 0 {
                    events.push(SquirrelEvent::Dispersed {
                        dispersals: self.dispersals,
                    });
                }
            },
        }
        // Prune long-resolved caches so the
        // field stays the living hoard.
        self.caches.retain(|cache| {
            matches!(
                cache.state,
                CacheState::Buried
                    | CacheState::Forgotten
                    | CacheState::Sprouted
            )
        });
    }

    /// One tick of the family: found the drey,
    /// nurse in spring, forage through summer,
    /// hyper-hoard in autumn, dig up stores
    /// through winter, bark at predators, and
    /// advance the verbs. `predators` are the
    /// fox, owl, and lynx engines' animals.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: family, cache field, verbs"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        front_intensity: u8,
        predators: &[Point],
        fields: SquirrelFields<'_>,
    ) -> Vec<SquirrelEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.routes.len() != cells {
            self.routes = vec![0; cells];
            self.dig = vec![0; cells];
            self.mast = vec![0; cells];
            self.saplings = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.sign_cooldown = self.sign_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.bark_cooldown = self.bark_cooldown.saturating_sub(1);
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        self.retrieval_timer =
            self.retrieval_timer.saturating_sub(1);
        let _ = front_intensity;
        // Hunger climbs while awake; eating and
        // dig-ups bring it down. Condition rides
        // the hoard: stores in autumn, drawn
        // down through winter.
        if self.ticks.is_multiple_of(24) {
            self.hunger = (self.hunger + 1).min(100);
        }
        if self.ticks.is_multiple_of(48) {
            let target = (self.stores() * 3).min(100);
            if self.condition < target {
                self.condition =
                    (self.condition + 1).min(target);
            } else if season == Season::Winter
                && self.condition > target
            {
                self.condition = self.condition.saturating_sub(1);
            }
        }
        self.peak_caches = self.peak_caches.max(self.stores());

        if !self.founded {
            self.found(season, fields);
            let (_resident, kits, juveniles) =
                self.family_counts();
            events.push(SquirrelEvent::Founded {
                kits: u8::try_from(kits).unwrap_or(0),
                juveniles: u8::try_from(juveniles).unwrap_or(0),
            });
        } else if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, &mut events);
        }

        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            match phase {
                SunPhase::Dawn | SunPhase::Dusk => {
                    self.tour_mask = 0;
                    self.tour_done = false;
                    self.trees_visited = 0;
                },
                SunPhase::Day => {
                    if self.outing_latched {
                        self.outings =
                            self.outings.saturating_add(1);
                        events.push(SquirrelEvent::Returned {
                            outings: self.outings,
                        });
                        self.outing_latched = false;
                    }
                    self.tour_mask = 0;
                },
                SunPhase::Night => {},
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        let fair = squirrel_comes_out(front);
        self.dig_holds = squirrel_dig_holds(front);
        // Diurnal, like a real squirrel: dawn to
        // dusk, hardest in autumn; winter only
        // for dig-up trips; night is the drey.
        let daylight = matches!(
            phase,
            SunPhase::Dawn | SunPhase::Day | SunPhase::Dusk
        );
        let winter_trip = season == Season::Winter
            && daylight
            && (self.retrieval_timer == 0
                || self.family.iter().any(|sq| {
                    sq.out
                        && matches!(
                            sq.mood,
                            SquirrelMood::ToRetrieve
                                | SquirrelMood::Digging
                                | SquirrelMood::Eating
                                | SquirrelMood::Returning
                        )
                }));
        let active = fair
            && self.hide_ticks == 0
            && daylight
            && (season != Season::Winter || winter_trip);
        let kit_play = fair
            && self.hide_ticks == 0
            && matches!(season, Season::Spring | Season::Summer)
            && daylight;
        let drey = self.drey;
        let perch = self.perch;

        // Coming out.
        if fair && self.hide_ticks == 0 {
            let mut newly = 0u32;
            for sq in &mut self.family {
                if sq.out {
                    continue;
                }
                let due = match sq.role {
                    SquirrelRole::Resident
                    | SquirrelRole::Juvenile => active,
                    SquirrelRole::Kit => kit_play,
                };
                if due {
                    sq.out = true;
                    sq.pos = drey;
                    sq.busy_ticks = 0;
                    sq.mood = match sq.role {
                        SquirrelRole::Kit => {
                            SquirrelMood::Playing
                        },
                        _ => SquirrelMood::Resting,
                    };
                    sq.target = drey;
                    newly += 1;
                }
            }
            if newly > 0 && active && !self.outing_latched {
                self.outing_latched = true;
                events.push(SquirrelEvent::Outing { out: newly });
            }
        }

        // Scatter: sprinting head at the drey,
        // flame there, or a predator at the
        // kits sends everyone in.
        let any_out = self.family.iter().any(|sq| sq.out);
        let flame_near = self
            .index(drey)
            .map_or(0, |idx| fields.at(idx).1)
            > 0;
        let player_disturbed = flame_near
            || (sprinting
                && manhattan(head, drey) <= SQUIRREL_ALARM_RADIUS);
        // A predator camped at the drey (a
        // roosting owl, a fox earth on the same
        // best cover) scatters the family once,
        // not forever: after the hide, the
        // resident works around it, barking.
        // Sprint and flame always scatter.
        let disturbed = player_disturbed
            || (self.alarm_cooldown == 0
                && predators.iter().any(|&predator| {
                    manhattan(predator, drey)
                        <= SQUIRREL_PREDATOR_RADIUS
                }));
        if disturbed && any_out {
            for sq in &mut self.family {
                sq.out = false;
                sq.mood = SquirrelMood::Home;
                sq.pos = drey;
                sq.busy_ticks = 0;
                sq.carrying = u8::MAX;
            }
            self.hide_ticks = SQUIRREL_HIDE_TICKS;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = SQUIRREL_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(SquirrelEvent::Scattered {
                    alarms: self.alarms,
                });
            }
        }

        // Alarm bark: a predator inside bark
        // range of the out resident freezes it,
        // tail flagging, interrupting whatever
        // it was doing; then it dashes home.
        let resident_pos = self.resident_pos();
        let predator_close = predators.iter().any(|&predator| {
            manhattan(predator, resident_pos)
                <= SQUIRREL_BARK_RADIUS
        });
        let resident_frozen = self.family.iter().any(|sq| {
            sq.role == SquirrelRole::Resident
                && sq.out
                && sq.mood == SquirrelMood::AlarmFreeze
        });
        if predator_close
            && self.resident_out()
            && !resident_frozen
            && self.bark_cooldown == 0
            && self.hide_ticks == 0
        {
            self.bark_cooldown = SQUIRREL_ALARM_COOLDOWN;
            self.barks = self.barks.saturating_add(1);
            for sq in &mut self.family {
                if sq.role == SquirrelRole::Resident && sq.out {
                    sq.mood = SquirrelMood::AlarmFreeze;
                    sq.busy_ticks = SQUIRREL_FREEZE_TICKS;
                }
            }
            events.push(SquirrelEvent::AlarmBark {
                barks: self.barks,
            });
            // Quiet company in the watch ring
            // witnesses the bark itself.
            if !sprinting
                && self.witness_cooldown == 0
                && (SQUIRREL_WATCH_MIN..=SQUIRREL_WATCH_MAX)
                    .contains(&manhattan(head, resident_pos))
            {
                self.witness_cooldown =
                    SQUIRREL_WITNESS_COOLDOWN;
                self.bark_witnesses =
                    self.bark_witnesses.saturating_add(1);
                self.bark_points = self
                    .bark_points
                    .saturating_add(SQUIRREL_BARK_POINTS);
                events.push(SquirrelEvent::BarkWitness {
                    points: SQUIRREL_BARK_POINTS,
                    total: self.bark_witnesses,
                });
            }
        }

        // Theft: jays and rodents rob the hoard
        // a hole at a time through autumn and
        // winter, leaving fresh dig sign.
        if matches!(season, Season::Autumn | Season::Winter)
            && self.ticks.is_multiple_of(240)
            && hash(
                self.seed ^ 0x7A1,
                usize::try_from(self.ticks).unwrap_or(0),
            ) % 100
                < 65
        {
            let candidates: Vec<usize> = self
                .caches
                .iter()
                .enumerate()
                .filter(|(_, cache)| {
                    matches!(
                        cache.state,
                        CacheState::Buried
                            | CacheState::Forgotten
                    )
                })
                .map(|(i, _)| i)
                .collect();
            if !candidates.is_empty() {
                let pick = candidates[usize::try_from(
                    hash(
                        self.seed ^ 0x7A2,
                        usize::try_from(self.ticks)
                            .unwrap_or(0),
                    )
                        % candidates.len() as u64,
                )
                .unwrap_or(0)];
                let pos = self.caches[pick].pos;
                self.caches[pick].state = CacheState::Stolen;
                self.stolen = self.stolen.saturating_add(1);
                self.paint_dig(pos, 9);
                events.push(SquirrelEvent::Stolen {
                    stolen: u32::try_from(
                        self.stolen.min(u64::from(u32::MAX)),
                    )
                    .unwrap_or(u32::MAX),
                });
            }
        }
        // Memory leak: deep winter forgets one
        // more hole now and then.
        if season == Season::Winter
            && self.ticks.is_multiple_of(360)
            && self.stores() > 2
            && let Some(cache) = self
                .caches
                .iter_mut()
                .find(|cache| cache.state == CacheState::Buried)
        {
            cache.state = CacheState::Forgotten;
            self.forgotten = self.forgotten.saturating_add(1);
            events.push(SquirrelEvent::Forgotten { forgotten: 1 });
        }

        // Family life.
        for i in 0..self.family.len() {
            if !self.family[i].out {
                continue;
            }
            let role = self.family[i].role;
            if !fair
                || (phase == SunPhase::Night
                    && self.family[i].mood
                        != SquirrelMood::AlarmFreeze)
            {
                self.family[i].mood = SquirrelMood::Returning;
                self.family[i].target = drey;
            }
            let ice_here = self
                .index(self.family[i].pos)
                .map_or(0, |idx| fields.at(idx).3);
            let speed = squirrel_speed(ice_here, front);
            if role == SquirrelRole::Resident {
                self.in_snow = ice_here >= SQUIRREL_SNOW_MIN
                    || matches!(
                        front,
                        Front::Snowfall | Front::Frost
                    );
            }
            match self.family[i].mood {
                SquirrelMood::Home => {},
                SquirrelMood::AlarmFreeze => {
                    self.family[i].busy_ticks = self.family[i]
                        .busy_ticks
                        .saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        // Bark done: dash for the drey.
                        self.family[i].mood =
                            SquirrelMood::Returning;
                        self.family[i].target = drey;
                        self.family[i].carrying = u8::MAX;
                        self.hide_ticks =
                            self.hide_ticks.max(45);
                    }
                },
                SquirrelMood::Returning => {
                    let arrived =
                        self.dash_toward(i, speed + 1);
                    if arrived {
                        self.family[i].out = false;
                        self.family[i].mood = SquirrelMood::Home;
                    }
                },
                SquirrelMood::Playing => {
                    let pos = self.family[i].pos;
                    if manhattan(pos, drey) > 3 {
                        self.family[i].target = drey;
                        self.dash_toward(i, 1);
                    } else {
                        if self.family[i].busy_ticks == 0 {
                            self.family[i].busy_ticks = 70;
                            let offsets = [
                                (3, 0),
                                (-3, 1),
                                (1, -3),
                                (0, 3),
                                (2, 2),
                                (-2, -2),
                            ];
                            let (dx, dy) = offsets[usize::try_from(
                                self.family[i].picks,
                            )
                            .unwrap_or(0)
                                % offsets.len()];
                            self.family[i].target = self
                                .clamp_interior(
                                    i32::from(drey.x) + dx,
                                    i32::from(drey.y) + dy,
                                );
                        }
                        self.family[i].busy_ticks = self.family[i]
                            .busy_ticks
                            .saturating_sub(1);
                        if self.ticks.is_multiple_of(3) {
                            self.dash_toward(i, 1);
                        }
                        if self.family[i].busy_ticks == 0 {
                            self.kit_plays =
                                self.kit_plays.saturating_add(1);
                            self.family[i].picks = self.family[i]
                                .picks
                                .saturating_add(1);
                        }
                    }
                    if !kit_play && !active {
                        self.family[i].mood =
                            SquirrelMood::Returning;
                        self.family[i].target = drey;
                    }
                },
                SquirrelMood::Resting => {
                    if role != SquirrelRole::Resident {
                        // Juveniles shadow the resident
                        // and learn the circuit.
                        let resident = self.resident_pos();
                        self.family[i].target =
                            self.clamp_interior(
                                i32::from(resident.x) + 2,
                                i32::from(resident.y) + 1,
                            );
                        if manhattan(self.family[i].pos, resident)
                            > 2
                        {
                            self.dash_toward(i, speed);
                        }
                        continue;
                    }
                    // Resident deciding the next trip.
                    if !active {
                        self.family[i].mood =
                            SquirrelMood::Returning;
                        self.family[i].target = drey;
                        continue;
                    }
                    if season == Season::Winter {
                        // Dig up a remembered cache,
                        // else stay in the drey.
                        if let Some(cache) = self
                            .caches
                            .iter()
                            .find(|cache| {
                                cache.state == CacheState::Buried
                            })
                            .copied()
                        {
                            self.family[i].mood =
                                SquirrelMood::ToRetrieve;
                            self.family[i].target = cache.pos;
                            self.family[i].busy_ticks = 0;
                        } else {
                            self.family[i].mood =
                                SquirrelMood::Returning;
                            self.family[i].target = drey;
                        }
                        continue;
                    }
                    let sq = self.family[i];
                    self.family[i].target =
                        self.pick_tree(&sq, fields);
                    self.family[i].mood = SquirrelMood::ToTree;
                    self.family[i].busy_ticks = 0;
                },
                SquirrelMood::ToTree => {
                    let arrived = self.dash_toward(i, speed);
                    if arrived {
                        self.family[i].mood =
                            SquirrelMood::Gathering;
                        self.family[i].busy_ticks =
                            squirrel_gather_ticks(season);
                        self.trees_visited =
                            self.trees_visited.saturating_add(1);
                    }
                },
                SquirrelMood::Gathering => {
                    self.family[i].busy_ticks = self.family[i]
                        .busy_ticks
                        .saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        let tree = self.family[i].pos;
                        let kind = self
                            .tree_kind_at(tree)
                            .unwrap_or(SQUIRREL_MAST_ACORN);
                        if let Some(idx) = self
                            .trees
                            .iter()
                            .position(|&t| t == tree)
                            && let Some(mast) =
                                self.tree_mast.get_mut(idx)
                        {
                            *mast = mast.saturating_sub(1);
                        }
                        self.gathered =
                            self.gathered.saturating_add(1);
                        self.family[i].carrying = kind;
                        self.family[i].picks = self.family[i]
                            .picks
                            .saturating_add(1);
                        events.push(SquirrelEvent::Gathered {
                            gathered: u32::try_from(
                                self.gathered
                                    .min(u64::from(u32::MAX)),
                            )
                            .unwrap_or(u32::MAX),
                            kind,
                        });
                        // Bury or eat? Autumn buries
                        // nearly everything; summer
                        // every third nut; spring eats
                        // and hurries back to the kits.
                        let bury = match season {
                            Season::Autumn => {
                                // Nine nuts buried, the
                                // tenth eaten on the spot.
                                !self.gathered.is_multiple_of(10)
                                    && self.stores()
                                        < SQUIRREL_CACHE_CAP
                            },
                            Season::Summer => {
                                self.gathered
                                    .is_multiple_of(3)
                                    && self.stores()
                                        < SQUIRREL_CACHE_CAP
                            },
                            _ => false,
                        };
                        if bury {
                            let salt = u32::try_from(
                                self.buried
                                    .min(u64::from(u32::MAX)),
                            )
                            .unwrap_or(0);
                            if let Some(site) =
                                self.pick_cache_site(salt, fields)
                            {
                                self.family[i].mood =
                                    SquirrelMood::ToCache;
                                self.family[i].target = site;
                                self.family[i].busy_ticks = 0;
                                continue;
                            }
                        }
                        self.family[i].mood =
                            SquirrelMood::Eating;
                        self.family[i].busy_ticks = 20;
                    }
                },
                SquirrelMood::ToCache => {
                    let arrived = self.dash_toward(i, speed);
                    if arrived {
                        self.family[i].mood =
                            SquirrelMood::Burying;
                        self.family[i].busy_ticks =
                            SQUIRREL_BURY_TICKS;
                    }
                },
                SquirrelMood::Burying => {
                    self.family[i].busy_ticks = self.family[i]
                        .busy_ticks
                        .saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        let pos = self.family[i].pos;
                        let kind = if self.family[i].carrying
                            == u8::MAX
                        {
                            SQUIRREL_MAST_ACORN
                        } else {
                            self.family[i].carrying
                        };
                        self.family[i].carrying = u8::MAX;
                        self.caches.push(Cache {
                            pos,
                            kind,
                            state: CacheState::Buried,
                            buried_tick: self.ticks,
                        });
                        self.buried =
                            self.buried.saturating_add(1);
                        self.paint_dig(pos, 9);
                        events.push(SquirrelEvent::Buried {
                            caches: self.stores(),
                            kind,
                        });
                        // Quiet company in the watch
                        // ring witnesses the bury.
                        if !sprinting
                            && self.witness_cooldown == 0
                            && (SQUIRREL_WATCH_MIN
                                ..=SQUIRREL_WATCH_MAX)
                                .contains(&manhattan(head, pos))
                        {
                            self.witness_cooldown =
                                SQUIRREL_WITNESS_COOLDOWN;
                            self.bury_witnesses = self
                                .bury_witnesses
                                .saturating_add(1);
                            self.bury_points = self
                                .bury_points
                                .saturating_add(
                                    SQUIRREL_BURY_POINTS,
                                );
                            events.push(
                                SquirrelEvent::BuryWitness {
                                    points: SQUIRREL_BURY_POINTS,
                                    total: self.bury_witnesses,
                                },
                            );
                        }
                        // Straight back for the next
                        // nut while the glut lasts.
                        self.family[i].mood =
                            SquirrelMood::Resting;
                        self.family[i].target = perch;
                        self.family[i].busy_ticks = 0;
                    }
                },
                SquirrelMood::ToRetrieve => {
                    let arrived = self.dash_toward(i, speed);
                    if arrived {
                        self.family[i].mood =
                            SquirrelMood::Digging;
                        self.family[i].busy_ticks =
                            SQUIRREL_DIG_TICKS;
                    }
                },
                SquirrelMood::Digging => {
                    self.family[i].busy_ticks = self.family[i]
                        .busy_ticks
                        .saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        let pos = self.family[i].pos;
                        let mut found = false;
                        for cache in &mut self.caches {
                            if cache.pos == pos
                                && cache.state
                                    == CacheState::Buried
                            {
                                cache.state =
                                    CacheState::Retrieved;
                                found = true;
                                break;
                            }
                        }
                        self.paint_dig(pos, 9);
                        if found {
                            self.retrieved =
                                self.retrieved.saturating_add(1);
                            events.push(
                                SquirrelEvent::Retrieved {
                                    retrieved: u32::try_from(
                                        self.retrieved.min(
                                            u64::from(u32::MAX),
                                        ),
                                    )
                                    .unwrap_or(u32::MAX),
                                    left: self.stores(),
                                },
                            );
                            if !sprinting
                                && self.witness_cooldown == 0
                                && (SQUIRREL_WATCH_MIN
                                    ..=SQUIRREL_WATCH_MAX)
                                    .contains(
                                        &manhattan(head, pos),
                                    )
                            {
                                self.witness_cooldown =
                                    SQUIRREL_WITNESS_COOLDOWN;
                                self.retrieval_witnesses = self
                                    .retrieval_witnesses
                                    .saturating_add(1);
                                self.retrieval_points = self
                                    .retrieval_points
                                    .saturating_add(
                                        SQUIRREL_RETRIEVAL_POINTS,
                                    );
                                events.push(
                                    SquirrelEvent::RetrievalWitness {
                                        points:
                                            SQUIRREL_RETRIEVAL_POINTS,
                                        total: self
                                            .retrieval_witnesses,
                                    },
                                );
                            }
                        }
                        self.family[i].mood =
                            SquirrelMood::Eating;
                        self.family[i].busy_ticks = 24;
                    }
                },
                SquirrelMood::Eating => {
                    self.family[i].busy_ticks = self.family[i]
                        .busy_ticks
                        .saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        self.eaten =
                            self.eaten.saturating_add(1);
                        self.hunger =
                            self.hunger.saturating_sub(30);
                        self.family[i].carrying = u8::MAX;
                        if season == Season::Winter {
                            // One dig-up, then the drey
                            // until the next trip timer.
                            self.retrieval_timer =
                                SQUIRREL_RETRIEVAL_GAP;
                            self.family[i].mood =
                                SquirrelMood::Returning;
                            self.family[i].target = drey;
                        } else if season == Season::Spring
                            && self.family_counts().1 > 0
                        {
                            // Back to the kits.
                            self.family[i].mood =
                                SquirrelMood::Returning;
                            self.family[i].target = drey;
                        } else {
                            self.family[i].mood =
                                SquirrelMood::Resting;
                            self.family[i].target = perch;
                        }
                        self.family[i].busy_ticks = 0;
                    }
                },
            }
        }

        // Field upkeep: dig sign fades (slower
        // when earth holds), mast regrows by
        // season, routes grass over slowly,
        // saplings grow toward trees.
        if self.ticks.is_multiple_of(if self.dig_holds {
            96
        } else {
            48
        }) {
            for cell in &mut self.dig {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(90) {
            let rate = squirrel_mast_rate(season);
            for mast in &mut self.tree_mast {
                if *mast < 24
                    && hash(
                        self.seed ^ u64::from(rate),
                        usize::try_from(self.ticks).unwrap_or(0),
                    ) % 100
                        < u64::from(rate.min(100))
                {
                    *mast = mast.saturating_add(1);
                }
            }
            for idx in 0..self.mast.len() {
                let target = u8::try_from(
                    fields.mast(idx).min(255),
                )
                .unwrap_or(255);
                if let Some(cell) = self.mast.get_mut(idx)
                    && *cell < target
                {
                    *cell = cell.saturating_add(8).min(target);
                }
            }
        }
        if self.ticks.is_multiple_of(512) {
            for cell in &mut self.routes {
                if *cell > SQUIRREL_ROUTE_MIN {
                    *cell -= 1;
                }
            }
        }
        if self.ticks.is_multiple_of(240) {
            for cell in &mut self.saplings {
                if *cell > 0 && *cell < 9 {
                    *cell += 1;
                }
            }
        }
        // Cap the resolved-cache ledger.
        if self.caches.len() > 160 {
            self.caches.retain(|cache| {
                matches!(
                    cache.state,
                    CacheState::Buried
                        | CacheState::Forgotten
                        | CacheState::Sprouted
                )
            });
        }

        self.out = u32::try_from(
            self.family.iter().filter(|sq| sq.out).count(),
        )
        .unwrap_or(0);
        self.peak_out = self.peak_out.max(self.out);
        self.head_dig = self.dig_at(head);
        let resident_mood = self
            .family
            .iter()
            .find(|sq| sq.role == SquirrelRole::Resident)
            .map_or(SquirrelMood::Home, |sq| sq.mood);
        let kits_playing = self.family.iter().any(|sq| {
            sq.role == SquirrelRole::Kit
                && sq.out
                && sq.mood == SquirrelMood::Playing
        });
        self.state = if !self.founded {
            SquirrelState::Searching
        } else if self.hide_ticks > 0 && self.out == 0 {
            SquirrelState::Scattered
        } else if resident_mood == SquirrelMood::AlarmFreeze
            && self.resident_out()
        {
            SquirrelState::Alarmed
        } else if !fair && daylight {
            SquirrelState::Sheltering
        } else if season == Season::Winter && self.out == 0 {
            SquirrelState::Wintering
        } else if season == Season::Spring
            && self.family_counts().1 > 0
            && !self.resident_out()
        {
            SquirrelState::Nursing
        } else if matches!(
            resident_mood,
            SquirrelMood::Burying | SquirrelMood::Digging
        ) && self.resident_out()
        {
            SquirrelState::Digging
        } else if resident_mood == SquirrelMood::ToCache
            && self.resident_out()
        {
            SquirrelState::Hoarding
        } else if resident_mood == SquirrelMood::Gathering
            && self.resident_out()
        {
            SquirrelState::Gathering
        } else if resident_mood == SquirrelMood::Eating
            && self.resident_out()
        {
            SquirrelState::Eating
        } else if matches!(
            resident_mood,
            SquirrelMood::ToTree | SquirrelMood::ToRetrieve
        ) && self.resident_out()
        {
            SquirrelState::Foraging
        } else if kits_playing {
            SquirrelState::Playing
        } else if resident_mood == SquirrelMood::Returning
            && self.resident_out()
        {
            SquirrelState::Returning
        } else {
            SquirrelState::Resting
        };

        // Fresh dig sign: quiet standing at a
        // freshly turned hole reads the news —
        // a bury, a dig-up, or a robbery.
        let at_sign = !sprinting
            && self.head_dig >= SQUIRREL_SIGN_FRESH
            && self.sign_cooldown == 0;
        if at_sign {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= SQUIRREL_SIGN_TICKS {
                self.sign_ticks = 0;
                self.sign_cooldown = SQUIRREL_WITNESS_COOLDOWN;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(SQUIRREL_SIGN_POINTS);
                events.push(SquirrelEvent::SignRead {
                    points: SQUIRREL_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else if sprinting {
            self.sign_ticks = 0;
        }

        // Route running: a worn canopy-route
        // streak under the head, paid when the
        // head leaves it.
        let moved = self.prev_head != Some(head);
        let wear = self.route_at(head);
        if wear >= SQUIRREL_ROUTE_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= SQUIRREL_ROUTE_FOLLOW_MIN {
                let points = squirrel_route_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                self.route_runs =
                    self.route_runs.saturating_add(1);
                self.route_points =
                    self.route_points.saturating_add(points);
                events.push(SquirrelEvent::RouteRun {
                    points,
                    cells: self.follow_cells,
                    total: self.route_runs,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Drey tour: every mast tree visited in
        // one outing latches the circuit.
        if daylight && !self.trees.is_empty() && !self.tour_done
        {
            for (i, tree) in self.trees.iter().enumerate() {
                if manhattan(head, *tree) <= 1 {
                    self.tour_mask |= 1 << i;
                }
            }
            let full = (1u32 << self.trees.len()) - 1;
            if self.tour_mask == full && full > 0 {
                self.tour_mask = 0;
                self.tour_done = true;
                self.tours = self.tours.saturating_add(1);
                self.tour_points = self
                    .tour_points
                    .saturating_add(SQUIRREL_TOUR_POINTS);
                events.push(SquirrelEvent::DreyTour {
                    points: SQUIRREL_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Family glyph at a cell: the squirrel
    /// itself (tail-curve ʃ), then drey, perch,
    /// mast trees by kind, saplings, caches,
    /// fresh dig sign, and canopy routes.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.squirrel_at(point) {
            return Some(match role {
                SquirrelRole::Resident => 'ʃ',
                SquirrelRole::Juvenile => 'ʄ',
                SquirrelRole::Kit => 'ʅ',
            });
        }
        if self.is_drey(point) {
            return Some('⌂');
        }
        if self.is_perch(point) {
            return Some('⌒');
        }
        if let Some(kind) = self.tree_kind_at(point) {
            return Some(match kind {
                SQUIRREL_MAST_HAZEL => '♧',
                SQUIRREL_MAST_PINECONE => '▲',
                _ => '♣',
            });
        }
        if self.sapling_at(point) > 0 {
            return Some('⚘');
        }
        if let Some(cache) = self.cache_at(point) {
            return Some(match cache.state {
                CacheState::Sprouted => '⚘',
                CacheState::Forgotten => '◌',
                CacheState::Buried => '•',
                CacheState::Stolen | CacheState::Retrieved => {
                    '∴'
                },
            });
        }
        if self.dig_at(point) >= SQUIRREL_SIGN_FRESH {
            return Some('∴');
        }
        match self.route_at(point) {
            7..=9 => Some('∿'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (the squirrel and its drey do;
    /// routes and dig sign do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.squirrel_at(point).is_some() || self.is_drey(point)
    }

    /// Glyph colour at a cell: russet for the
    /// squirrel, amber caches, green saplings.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.squirrel_at(point).is_some() {
            return Some((205, 125, 60));
        }
        if self.is_drey(point) {
            return Some((170, 130, 90));
        }
        if self.is_perch(point) {
            return Some((200, 170, 130));
        }
        if self.is_tree(point) {
            return Some((120, 190, 110));
        }
        if self.sapling_at(point) > 0 {
            return Some((110, 230, 130));
        }
        if self.cache_at(point).is_some() {
            return Some((235, 180, 80));
        }
        if self.dig_at(point) >= SQUIRREL_SIGN_FRESH {
            return Some((225, 200, 140));
        }
        if self.route_at(point) >= SQUIRREL_ROUTE_MIN {
            return Some((195, 180, 155));
        }
        None
    }

    /// Web/screenshot wash: dig sign, caches,
    /// saplings, and canopy routes over the
    /// board. Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.squirrel_at(point).is_some() {
            return Some(((205, 125, 60), 0.55));
        }
        if self.is_drey(point) {
            return Some(((170, 130, 90), 0.45));
        }
        if self.is_tree(point) {
            return Some(((110, 185, 105), 0.3));
        }
        if self.sapling_at(point) > 0 {
            return Some(((110, 230, 130), 0.4));
        }
        if let Some(cache) = self.cache_at(point) {
            return Some(match cache.state {
                CacheState::Forgotten => ((200, 200, 210), 0.3),
                CacheState::Sprouted => ((110, 230, 130), 0.4),
                _ => ((235, 180, 80), 0.35),
            });
        }
        let dig = self.dig_at(point);
        if dig >= SQUIRREL_SIGN_FRESH {
            return Some((
                (225, 200, 140),
                f32::from(dig).mul_add(0.015, 0.05),
            ));
        }
        let wear = self.route_at(point);
        if wear >= SQUIRREL_ROUTE_MIN {
            return Some((
                (195, 180, 155),
                f32::from(wear).mul_add(0.015, 0.05),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (resident, kits, juveniles) = self.family_counts();
        format!(
            "🐿 {} · family {}R {}K {}J out {} · drey ({},{}) perch ({},{}) trees {}/{} ({} acorn {} hazel {} pine) · caches {} buried {} forgotten {} stolen {} sprouted {} saplings {} · condition {} hunger {} routes {} dig {} head-dig {} snow {} · gathered {} buried {} retrieved {} eaten {} barks {} alarms {} · sign {}/{} follow {} tour {:b} · outings {} litters {} dispersals {} [8]",
            self.state.tag(),
            resident,
            kits,
            juveniles,
            self.out,
            self.drey.x,
            self.drey.y,
            self.perch.x,
            self.perch.y,
            self.tour_mask.count_ones(),
            self.trees.len(),
            self.trees_of_kind(SQUIRREL_MAST_ACORN),
            self.trees_of_kind(SQUIRREL_MAST_HAZEL),
            self.trees_of_kind(SQUIRREL_MAST_PINECONE),
            self.caches.len(),
            self.stores(),
            self.caches_in(CacheState::Forgotten),
            self.caches_in(CacheState::Stolen),
            self.caches_in(CacheState::Sprouted),
            self.sapling_cells(),
            self.condition,
            self.hunger,
            self.route_cells(),
            self.dig_cells(),
            self.head_dig,
            u8::from(self.in_snow),
            self.gathered,
            self.buried,
            self.retrieved,
            self.eaten,
            self.barks,
            self.alarms,
            self.sign_ticks,
            SQUIRREL_SIGN_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.outings,
            self.litters,
            self.dispersals,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.retrieval_witnesses >= 1 {
            "Cache Keeper"
        } else if self.retrieval_witnesses >= 1 {
            "Dig-Up Witness"
        } else if self.bury_witnesses >= 1 {
            "Bury Witness"
        } else if self.bark_witnesses >= 1 {
            "Bark Listener"
        } else if self.sign_reads >= 1 {
            "Dig-Sign Reader"
        } else if self.route_runs >= 2 {
            "Canopy Runner"
        } else if self.buried >= 10 {
            "Hoard Watcher"
        } else {
            "Cache Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐿 Squirrel: {} outing(s), {} gathered, {} buried (peak {} stores), {} retrieved, {} forgotten, {} stolen, {} sprouted into {} sapling(s), {} eaten, {} kit play(s), {} litter(s), {} dispersal(s), {} alarm bark(s), {} scatter(s), condition {}, {} bury witnessing(s) +{} pts, {} dig-up witnessing(s) +{} pts, {} bark witnessing(s) +{} pts, {} dig-sign reading(s) +{} pts, {} route(s) run +{} pts, {} drey tour(s) +{} pts, peak {} out — {}",
            self.outings,
            self.gathered,
            self.buried,
            self.peak_caches,
            self.retrieved,
            self.forgotten,
            self.stolen,
            self.sprouted,
            self.sapling_cells(),
            self.eaten,
            self.kit_plays,
            self.litters,
            self.dispersals,
            self.barks,
            self.alarms,
            self.condition,
            self.bury_witnesses,
            self.bury_points,
            self.retrieval_witnesses,
            self.retrieval_points,
            self.bark_witnesses,
            self.bark_points,
            self.sign_reads,
            self.sign_points,
            self.route_runs,
            self.route_points,
            self.tours,
            self.tour_points,
            self.peak_out,
            self.rank(),
        )]
    }
}

/// One cell toward `target`, alternating axes
/// by parity so routes read as animal paths.
const fn step_toward(pos: Point, target: Point) -> Point {
    let mut next = pos;
    if pos.x != target.x
        && (pos.y == target.y || (pos.x + pos.y).is_multiple_of(2))
    {
        next.x = if target.x > pos.x {
            pos.x + 1
        } else {
            pos.x - 1
        };
    } else if pos.y != target.y {
        next.y = if target.y > pos.y {
            pos.y + 1
        } else {
            pos.y - 1
        };
    } else if pos.x != target.x {
        next.x = if target.x > pos.x {
            pos.x + 1
        } else {
            pos.x - 1
        };
    }
    next
}

impl Game {
    /// Grow the landscape stack and size the
    /// squirrel fields if they are stale.
    pub fn ensure_squirrel(&mut self) {
        self.ensure_bear();
        self.squirrel
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the squirrel marks (`8`), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_squirrel_view(&mut self) -> bool {
        self.ensure_squirrel();
        let view = self.squirrel.toggle_view();
        self.emit_audio(AudioEvent::Squirrel {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Squirrel,
            if view {
                format!(
                    "Squirrel view on: the squirrel is {}, {} out, {} caches buried and {} forgotten, drey at ({}, {}) with {} mast trees; witness a bury and a winter dig-up quietly, read fresh dig sign, run the canopy routes, and tour the mast trees in one outing",
                    self.squirrel.state.name(),
                    self.squirrel.out,
                    self.squirrel.stores(),
                    self.squirrel
                        .caches_in(CacheState::Forgotten),
                    self.squirrel.drey.x,
                    self.squirrel.drey.y,
                    self.squirrel.trees.len(),
                )
            } else {
                "Squirrel view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Squirrel: drey marks {} (8 toggles; witness bury/dig-up, read dig sign, tour the mast trees).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Squirrel tick (see `squirrel.rs`): the
    /// hoarder over the final flora, flame,
    /// terrain, frost, and water of the tick,
    /// barking at fox, owl, and lynx, after
    /// the bear and before the Chronicle.
    /// Sprouted caches feed back into flora.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_squirrel(&mut self) {
        if self.state != GameState::Playing
            || !SquirrelEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_squirrel();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Predators the bark answers: foxes,
        // owls, and the lynx household.
        let mut predators: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        predators.extend(self.owl.population.iter().map(|owl| owl.pos));
        predators.extend(
            self.lynx
                .household
                .iter()
                .filter(|lynx| lynx.out)
                .map(|lynx| lynx.pos),
        );
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let fields = SquirrelFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
        };
        let events = self.squirrel.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            fields,
        );
        // Forgotten caches that sprouted plant
        // real flora: density up, kind seeded
        // by the growth system from there.
        let sprouts: Vec<Point> =
            std::mem::take(&mut self.squirrel.pending_sprouts);
        for pos in sprouts {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = (*cell).saturating_add(3).min(9);
            }
        }
        for event in events {
            match event {
                SquirrelEvent::Founded { kits, juveniles } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "A squirrel founded its drey in thick cover: one resident, {kits} kits, {juveniles} juveniles; mast trees ring the canopy circuit"
                        ),
                    );
                },
                SquirrelEvent::Outing { out } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 0,
                        detail: u8::try_from(out.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐿 THE SQUIRREL RUNS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "The squirrel is out on the canopy: {out} out so far; quiet company may witness a bury"
                        ),
                    );
                },
                SquirrelEvent::Gathered { gathered, kind } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 0,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Gathered a {} at the mast tree ({gathered} gathered this run)",
                            squirrel_mast_name(kind)
                        ),
                    );
                },
                SquirrelEvent::Buried { caches, kind } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Buried a {} in its own hole; {caches} cache(s) in the scatter-hoard",
                            squirrel_mast_name(kind)
                        ),
                    );
                },
                SquirrelEvent::BuryWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐿 WITNESSED A BURY +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Witnessed the squirrel bury a nut from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::Retrieved { retrieved, left } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Dug a cache up by memory and ate it ({retrieved} retrieved, {left} left in the ground)"
                        ),
                    );
                },
                SquirrelEvent::RetrievalWitness {
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐿 WITNESSED A DIG-UP +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Witnessed the squirrel dig up a winter cache: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::Forgotten { forgotten } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "{forgotten} cache(s) slipped from the squirrel's memory; spring may sprout them"
                        ),
                    );
                },
                SquirrelEvent::Stolen { stolen } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "A jay or rodent robbed a cache ({stolen} stolen this run); fresh dig sign marks the hole"
                        ),
                    );
                },
                SquirrelEvent::Sprouted { sprouted, saplings } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌱 FORGOTTEN CACHES SPROUT".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "{sprouted} forgotten cache(s) sprouted; {saplings} sapling(s) now grow where dinner was buried"
                        ),
                    );
                },
                SquirrelEvent::KitsEmerged { kits } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "{kits} kit(s) in the drey this spring"
                        ),
                    );
                },
                SquirrelEvent::Dispersed { dispersals } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Juveniles dispersed to dreys of their own ({dispersals} dispersal(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::AlarmBark { barks } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 7,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐿 ALARM BARK".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Alarm bark, tail flagging: a predator is near ({barks} bark(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::BarkWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐿 HEARD THE BARK +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Heard the alarm bark from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::Scattered { alarms } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐿 SCATTERED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "The family scattered into the drey; the circuit resumes when it is quiet ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::SignRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐿 FRESH DIG SIGN +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Stood at fresh dig sign and read the hole: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::RouteRun {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐿 RAN THE CANOPY +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Ran a worn canopy route behind the squirrel: {cells} cells, +{points} points ({total} run(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::DreyTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐿 CIRCUIT COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "Toured every mast tree in one outing: the circuit is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                SquirrelEvent::Returned { outings } => {
                    self.emit_audio(AudioEvent::Squirrel {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Squirrel,
                        format!(
                            "The squirrel dashed home to the drey: {outings} outing(s) this run"
                        ),
                    );
                },
            }
        }
    }
}
