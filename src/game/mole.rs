//! Mole Engine: the soil finally has a digger.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the staged board lines showed
//! squirrel, bear, lynx, and wolf all working
//! their grounds above ground — but "mole",
//! "tunnel", "molehill", and "larder" appeared
//! zero times. Nothing carves the meadow from
//! underneath, pushes soil up in hills, reads
//! the weather through soil moisture, or keeps
//! a larder of living earthworms bitten just
//! enough to stay put. The flora engine grows
//! the turf, but no animal in it turns the
//! earth the turf stands in.
//!
//! The Mole Engine gives the land that digger:
//!
//! * **One resident, a nest, main runs.** A
//!   single adult founds a nest chamber in
//!   raised, moist-but-not-drowned ground,
//!   digs a larder chamber beside it, and
//!   drives permanent main runs out to six
//!   feeding grounds scored from flora, soil,
//!   and water. The runs are real cells:
//!   tunnel depth, surface heave ridges, and
//!   molehills where spoil was pushed up.
//! * **Digging is the year.** In feeding runs
//!   the resident extends shallow tunnels
//!   cell by cell, raising a heave ridge the
//!   snake's head can cross and read, and
//!   periodically erupting a molehill. Soil
//!   moisture — rain, standing water, flora,
//!   heatwave drought — governs how fast it
//!   can dig and where earthworms gather;
//!   dawn, dusk, and night are its shifts
//!   with polyphasic day bouts between nest
//!   rests, and winter drives
//!   it deep. Caught worms are eaten on the
//!   spot when hunger is high, otherwise
//!   hauled home, bitten, and stored alive
//!   in the larder against lean days; a worm
//!   bitten too lightly escapes, and a flooded
//!   larder drowns stores. Rain floods the
//!   low runs first and can collapse them.
//!   Spring brings a mate and pups in the nest
//!   chamber; autumn juveniles disperse over
//!   the surface to dig fortresses of their
//!   own. A fox or owl working the heave
//!   lines drives the resident deep: no fresh
//!   ridge, no hills, until the coast clears.
//! * **The verbs are witness, read, follow,
//!   tour.** Quiet company witnesses a
//!   molehill eruption or a larder haul;
//!   standing on a fresh heave ridge reads
//!   which way the digger went; following a
//!   main run pays by span; touring every
//!   feeding ground in one shift latches the
//!   round. Sprinting at the nest, flame
//!   there, or a predator at the pups sends
//!   the family deep. Turned soil aerates
//!   the turf: molehills feed back into flora.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same nest, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Feeding grounds the main runs reach.
pub const MOLE_GROUNDS: u32 = 6;
/// Sprinting head distance that scatters pups.
pub const MOLE_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-nest distance that scatters.
pub const MOLE_PREDATOR_RADIUS: u32 = 3;
/// Predator distance that drives the mole deep.
pub const MOLE_DEEP_RADIUS: u32 = 6;
/// Ticks the family stays deep post-scatter.
pub const MOLE_HIDE_TICKS: u32 = 90;
/// Ticks between scatter announcements.
pub const MOLE_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const MOLE_WATCH_MIN: u32 = 4;
pub const MOLE_WATCH_MAX: u32 = 11;
/// Points witnessing a molehill eruption pays.
pub const MOLE_HILL_POINTS: u32 = 10;
/// Points witnessing a larder haul pays.
pub const MOLE_HAUL_POINTS: u32 = 12;
/// Points witnessing the deep dive pays.
pub const MOLE_DEEP_POINTS: u32 = 8;
/// Fresh heave-ridge ticks reading takes.
pub const MOLE_SIGN_TICKS: u32 = 25;
/// Points standing on fresh heave pays.
pub const MOLE_SIGN_POINTS: u32 = 8;
/// Heave strength that counts as fresh.
pub const MOLE_SIGN_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const MOLE_WITNESS_COOLDOWN: u32 = 600;
/// Tunnel depth that counts as a main run.
pub const MOLE_RUN_MIN: u8 = 4;
/// Run cells a followed tunnel must span.
pub const MOLE_RUN_FOLLOW_MIN: u32 = 8;
/// Points completing the feeding-ground tour.
pub const MOLE_TOUR_POINTS: u32 = 12;
/// How far from the nest feeding runs reach.
pub const MOLE_TERRITORY_RADIUS: u32 = 26;
/// Most worms the larder holds at once.
pub const MOLE_LARDER_CAP: u32 = 48;
/// Tunnel cells dug between molehills.
pub const MOLE_HILL_EVERY: u32 = 9;
/// Ticks pushing one molehill up takes.
pub const MOLE_HILL_TICKS: u32 = 18;
/// Ticks eating one worm takes.
pub const MOLE_EAT_TICKS: u32 = 12;
/// Ticks the deep dive lasts at minimum.
pub const MOLE_DEEP_TICKS: u32 = 40;
/// Ticks between larder meals when resting.
pub const MOLE_MEAL_GAP: u32 = 130;
/// Percent of stored worms bitten too lightly.
pub const MOLE_ESCAPE_PERCENT: u64 = 18;
/// Soil moisture that counts as workable.
pub const MOLE_MOIST_MIN: u8 = 3;
/// Flood depth that collapses a tunnel cell.
pub const MOLE_FLOOD_COLLAPSE: u8 = 7;
/// Worm kinds: lob, brandling, redhead.
pub const MOLE_WORM_LOB: u8 = 0;
pub const MOLE_WORM_BRANDLING: u8 = 1;
pub const MOLE_WORM_REDHEAD: u8 = 2;

/// What the family is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MoleEngineState {
    /// No nest founded yet.
    #[default]
    Searching,
    /// Spring: pups in the nest chamber.
    Nursing,
    /// Patrolling a permanent main run.
    Patrolling,
    /// Extending a shallow feeding run.
    Digging,
    /// Pushing spoil up into a molehill.
    Heaving,
    /// Hunting worms in a feeding ground.
    Foraging,
    /// Hauling a live worm to the larder.
    Hauling,
    /// Eating a worm, caught or stored.
    Eating,
    /// Pups tumbling in the nest chamber.
    Playing,
    /// Driven deep by a predator above.
    Deep,
    /// Returning along a main run to the nest.
    Returning,
    /// Scattered deep after an alarm.
    Scattered,
    /// Evacuating flooded low runs.
    Flooded,
    /// Winter: deep runs, larder meals.
    Wintering,
    /// Resting in the nest between shifts.
    Resting,
}

impl MoleEngineState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for nest ground",
            Self::Nursing => "nursing pups in the nest",
            Self::Patrolling => "patrolling a main run",
            Self::Digging => "digging a feeding run",
            Self::Heaving => "pushing up a molehill",
            Self::Foraging => "hunting worms",
            Self::Hauling => "hauling a worm to the larder",
            Self::Eating => "eating a worm",
            Self::Playing => "pups playing in the nest",
            Self::Deep => "driven deep, heave stilled",
            Self::Returning => "running home underground",
            Self::Scattered => "scattered deep",
            Self::Flooded => "evacuating flooded runs",
            Self::Wintering => "wintering on the larder",
            Self::Resting => "resting in the nest chamber",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Nursing => "nursing",
            Self::Patrolling => "patrolling",
            Self::Digging => "digging",
            Self::Heaving => "heaving",
            Self::Foraging => "foraging",
            Self::Hauling => "hauling",
            Self::Eating => "eating",
            Self::Playing => "playing",
            Self::Deep => "deep",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Flooded => "flooded",
            Self::Wintering => "wintering",
            Self::Resting => "resting",
        }
    }
}

/// A family member's place in it.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MoleRole {
    /// The one resident adult; owns the runs.
    #[default]
    Resident,
    /// Spring mate, visiting the nest.
    Mate,
    /// This spring's pup, in the nest.
    Pup,
    /// Grown pup of autumn; disperses overland.
    Juvenile,
}

impl MoleRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Mate => "mate",
            Self::Pup => "pup",
            Self::Juvenile => "juvenile",
        }
    }
}

/// What one mole is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MoleMood {
    /// In the nest chamber.
    #[default]
    Home,
    /// Running a main run to a feeding ground.
    ToGround,
    /// Digging new tunnel cell by cell.
    Digging,
    /// Pushing a molehill up.
    Heaving,
    /// Hunting worms where it stands.
    Hunting,
    /// Carrying a live worm home.
    Hauling,
    /// Eating what it caught or stored.
    Eating,
    /// Driven deep, waiting out the predator.
    Deep,
    /// Pup play in the nest chamber.
    Playing,
    /// Resting between shifts.
    Resting,
    /// Running home, or away for good.
    Returning,
}

/// One mole: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MoleAnimal {
    pub role: MoleRole,
    pub mood: MoleMood,
    pub pos: Point,
    pub target: Point,
    /// Out of the nest, in the runs, right now.
    pub out: bool,
    /// Ticks left heaving, eating, playing.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
    /// Worm kind being hauled (`MOLE_WORM_*`),
    /// or `u8::MAX` for empty jaws.
    pub carrying: u8,
    /// Cells dug since the last molehill.
    pub since_hill: u32,
}

impl Default for MoleAnimal {
    fn default() -> Self {
        Self {
            role: MoleRole::Resident,
            mood: MoleMood::Home,
            pos: Point::default(),
            target: Point::default(),
            out: false,
            busy_ticks: 0,
            picks: 0,
            carrying: u8::MAX,
            since_hill: 0,
        }
    }
}

/// What became of one larder worm.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WormState {
    /// Bitten and stored alive in the larder.
    #[default]
    Stored,
    /// Bitten too lightly: it got away.
    Escaped,
    /// Eaten from the larder.
    Eaten,
    /// Drowned when the larder flooded.
    Drowned,
}

impl WormState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Stored => "stored",
            Self::Escaped => "escaped",
            Self::Eaten => "eaten",
            Self::Drowned => "drowned",
        }
    }
}

/// One earthworm in the larder, kept alive.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Worm {
    pub pos: Point,
    /// Worm kind (`MOLE_WORM_*`).
    pub kind: u8,
    pub state: WormState,
    /// Engine tick it was stored.
    pub stored_tick: u64,
    /// How hard it was bitten, 0..=9: too
    /// light and it wriggles free in time.
    pub bite: u8,
}

impl Default for Worm {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            kind: MOLE_WORM_LOB,
            state: WormState::Stored,
            stored_tick: 0,
            bite: 5,
        }
    }
}

/// The landscape fields one mole tick reads.
/// All slices are row-major board cells;
/// short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct MoleFields<'a> {
    /// Flora density per cell (worm pasture).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (flood line).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (soil moisture).
    pub depth: &'a [u8],
}

impl MoleFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
        )
    }

    /// Worm pasture a cell offers: rich flora
    /// over moist mid-level soil; flame and
    /// deep standing water hold no worms a
    /// mole can reach.
    fn pasture(&self, idx: usize) -> u32 {
        let (flora, flame, level, _ice, depth) = self.at(idx);
        if flame > 0 || depth >= 3 {
            return 0;
        }
        let moisture_bonus = match depth {
            0 => 0,
            1 => 30,
            _ => 18,
        };
        let level_bonus = 40u32.saturating_sub(
            u32::from(level.abs_diff(6)) * 6,
        );
        u32::from(flora) * 18 + moisture_bonus + level_bonus
    }
}

/// Whether the mole works this weather:
/// storms flood and shake the runs shut;
/// rain is prime digging weather, worms up.
#[must_use]
pub const fn mole_digs(front: Front) -> bool {
    !matches!(front, Front::Storm)
}

/// Whether heave ridges stay fresh: fog,
/// rain, and snowfall hold turned soil dark.
#[must_use]
pub const fn mole_heave_holds(front: Front) -> bool {
    matches!(front, Front::Fog | Front::Rain | Front::Snowfall)
}

/// Cells a mole covers in one tick along a
/// main run: fast in its own tunnels, slow
/// breaking new ground in dry or frozen soil.
#[must_use]
pub const fn mole_speed(moisture: u8, ice: u8) -> u32 {
    if ice >= 3 || moisture == 0 {
        1
    } else {
        2
    }
}

/// Ticks extending one tunnel cell takes, by
/// soil moisture: moist loam parts easily,
/// baked clay and flooded silt fight back.
#[must_use]
pub const fn mole_dig_ticks(moisture: u8) -> u32 {
    match moisture {
        0 => 9,
        1 | 2 => 6,
        3..=6 => 3,
        7 | 8 => 5,
        _ => 8,
    }
}

/// Worm crop multiplier by season (percent):
/// spring and autumn worms ride high in the
/// soil; winter drives them below reach.
#[must_use]
pub const fn mole_worm_rate(season: Season) -> u32 {
    match season {
        Season::Spring => 150,
        Season::Summer => 80,
        Season::Autumn => 140,
        Season::Winter => 20,
    }
}

/// Name of a worm kind.
#[must_use]
pub const fn mole_worm_name(kind: u8) -> &'static str {
    match kind {
        MOLE_WORM_BRANDLING => "brandling",
        MOLE_WORM_REDHEAD => "redhead",
        _ => "lob worm",
    }
}

/// Points for following a main run: span,
/// plus deepest tunnel trusted, capped so
/// one run cannot outpay a level.
#[must_use]
pub const fn mole_run_points(cells: u32, peak_depth: u8) -> u32 {
    let points = cells / 2 + peak_depth as u32;
    if points > 30 { 30 } else { points }
}

/// Family shape for a seed and season:
/// (resident, mate, pups, juveniles).
///
/// The resident always; a mate and pups in
/// spring, pups through summer, grown
/// juveniles in autumn, dispersed by winter.
#[must_use]
pub const fn mole_family(
    seed: u64,
    season: Season,
) -> (u8, u8, u8, u8) {
    let mate = match season {
        Season::Spring => 1,
        _ => 0,
    };
    let pups = match season {
        Season::Spring | Season::Summer => {
            2 + (hash(seed, 61) % 3) as u8
        },
        _ => 0,
    };
    let juveniles = match season {
        Season::Autumn => 1 + (hash(seed, 67) % 3) as u8,
        _ => 0,
    };
    (1, mate, pups, juveniles)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the mole's
/// only dice: same ground, same nest, same
/// escaped worms.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the mole engine wants announced
/// or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoleEvent {
    /// The resident founded nest and runs.
    Founded { pups: u8, juveniles: u8 },
    /// A shift in the runs began.
    Shift { out: u32 },
    /// A worm caught in a feeding run.
    Caught { caught: u32, kind: u8 },
    /// A worm bitten and stored in the larder.
    Stored { stored: u32, kind: u8 },
    /// Quiet company witnessed a haul home.
    HaulWitness { points: u32, total: u32 },
    /// A molehill erupted on the meadow.
    Hill { hills: u32 },
    /// Quiet company witnessed the eruption.
    HillWitness { points: u32, total: u32 },
    /// A stored worm eaten from the larder.
    LarderMeal { meals: u32, left: u32 },
    /// A lightly bitten worm escaped.
    Escaped { escaped: u32 },
    /// Floodwater drowned larder stores.
    Drowned { drowned: u32 },
    /// Low runs flooded; tunnels collapsed.
    Flooded { collapsed: u32 },
    /// Pups born / emerged in the nest.
    PupsEmerged { pups: u32 },
    /// Juveniles dispersed over the surface.
    Dispersed { dispersals: u32 },
    /// Predator above: the mole dove deep.
    DeepDive { dives: u32 },
    /// Quiet company witnessed the deep dive.
    DeepWitness { points: u32, total: u32 },
    /// The family scattered deep.
    Scattered { alarms: u32 },
    /// Standing on fresh heave, read.
    SignRead { points: u32, total: u32 },
    /// A main run followed and paid.
    RunFollowed { points: u32, cells: u32, total: u32 },
    /// Every feeding ground toured in a shift.
    GroundTour { points: u32, total: u32 },
    /// The resident ran home to rest.
    Returned { shifts: u32 },
}

/// The family's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/shift/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct MoleEngine {
    /// Mole marks visible (`9` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the nest has been founded.
    pub founded: bool,
    /// The nest chamber cell.
    pub nest: Point,
    /// The larder chamber cell, beside the nest.
    pub larder: Point,
    /// Feeding grounds the main runs reach.
    pub grounds: Vec<Point>,
    /// Worm kind each ground favours.
    pub ground_kinds: Vec<u8>,
    /// Worms left near each ground.
    pub ground_worms: Vec<u32>,
    /// The family itself.
    pub family: Vec<MoleAnimal>,
    /// The larder: worms kept alive, bitten.
    pub worms: Vec<Worm>,
    /// Tunnel depth 0..=9 per cell: 0 solid
    /// soil, shallow feeding runs low, deep
    /// main runs and the nest high.
    pub tunnels: Vec<u8>,
    /// Fresh surface heave ridge 0..=9.
    pub heave: Vec<u8>,
    /// Molehill height/freshness 0..=9.
    pub hills: Vec<u8>,
    /// Soil moisture 0..=9 per cell, updated
    /// from weather, water, and flora.
    pub moisture: Vec<u8>,
    /// Floodwater standing in tunnels 0..=9.
    pub flood: Vec<u8>,
    /// Worm density 0..=9 per cell.
    pub worm_field: Vec<u8>,
    /// Aerated cells the game layer has not
    /// yet fed back into the flora.
    pub pending_aeration: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The family's state as of the last tick.
    pub state: MoleEngineState,
    /// Moles out in the runs last tick.
    pub out: u32,
    /// Resident hunger 0..=100.
    pub hunger: u32,
    /// Resident condition 0..=100: the larder
    /// made flesh, drawn down by winter.
    pub condition: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// Next ground on the patrol schedule.
    pub ground_index: u32,
    /// Grounds visited this shift (resident).
    pub grounds_visited: u32,
    /// Whether weather holds heave fresh.
    pub heave_holds: bool,
    /// Whether the resident is working deep.
    pub working_deep: bool,
    /// Ticks the family stays deep post-scatter.
    pub hide_ticks: u32,
    /// Ticks until the next larder meal.
    pub meal_timer: u32,
    /// Heave freshness on the head cell.
    pub head_heave: u8,
    /// Fresh heave ticks kept standing.
    pub sign_ticks: u32,
    /// Run cells spanned by the current
    /// following, and its peak depth.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Feeding grounds visited this shift.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub shifts: u32,
    pub dug_cells: u64,
    pub hills_raised: u64,
    pub caught: u64,
    pub stored: u64,
    pub eaten: u64,
    pub larder_meals: u64,
    pub escaped: u64,
    pub drowned: u64,
    pub collapsed: u64,
    pub pup_plays: u64,
    pub litters: u32,
    pub dispersals: u32,
    pub dives: u32,
    pub alarms: u32,
    pub peak_larder: u32,
    pub peak_tunnels: u32,
    pub hill_witnesses: u32,
    pub hill_points: u32,
    pub haul_witnesses: u32,
    pub haul_points: u32,
    pub deep_witnesses: u32,
    pub deep_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub run_follows: u32,
    pub run_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_out: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    shift_latched: bool,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    deep_cooldown: u32,
    witness_cooldown: u32,
    deep_ticks: u32,
}

impl Default for MoleEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            nest: Point::default(),
            larder: Point::default(),
            grounds: Vec::new(),
            ground_kinds: Vec::new(),
            ground_worms: Vec::new(),
            family: Vec::new(),
            worms: Vec::new(),
            tunnels: Vec::new(),
            heave: Vec::new(),
            hills: Vec::new(),
            moisture: Vec::new(),
            flood: Vec::new(),
            worm_field: Vec::new(),
            pending_aeration: Vec::new(),
            generated: false,
            head: Point::default(),
            state: MoleEngineState::Searching,
            out: 0,
            hunger: 55,
            condition: 50,
            season: Season::Spring,
            ground_index: 0,
            grounds_visited: 0,
            heave_holds: false,
            working_deep: false,
            hide_ticks: 0,
            meal_timer: 0,
            head_heave: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            shifts: 0,
            dug_cells: 0,
            hills_raised: 0,
            caught: 0,
            stored: 0,
            eaten: 0,
            larder_meals: 0,
            escaped: 0,
            drowned: 0,
            collapsed: 0,
            pup_plays: 0,
            litters: 0,
            dispersals: 0,
            dives: 0,
            alarms: 0,
            peak_larder: 0,
            peak_tunnels: 0,
            hill_witnesses: 0,
            hill_points: 0,
            haul_witnesses: 0,
            haul_points: 0,
            deep_witnesses: 0,
            deep_points: 0,
            sign_reads: 0,
            sign_points: 0,
            run_follows: 0,
            run_points: 0,
            tours: 0,
            tour_points: 0,
            peak_out: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            shift_latched: false,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            deep_cooldown: 0,
            witness_cooldown: 0,
            deep_ticks: 0,
        }
    }
}

impl MoleEngine {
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

    fn size_fields(&mut self) {
        let cells = self.cells();
        self.tunnels = vec![0; cells];
        self.heave = vec![0; cells];
        self.hills = vec![0; cells];
        self.moisture = vec![4; cells];
        self.flood = vec![0; cells];
        self.worm_field = vec![0; cells];
        self.generated = true;
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.tunnels.len() == self.cells()
            && !self.tunnels.is_empty()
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
        self.size_fields();
    }

    /// Whether the fields are sized yet.
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.tunnels.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn tunnel_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.tunnels.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn heave_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.heave.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn hill_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.hills.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn moisture_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.moisture.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn flood_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.flood.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn worm_density_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.worm_field.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_nest(&self, point: Point) -> bool {
        self.founded
            && point.x == self.nest.x
            && point.y == self.nest.y
    }

    #[must_use]
    pub const fn is_larder(&self, point: Point) -> bool {
        self.founded
            && point.x == self.larder.x
            && point.y == self.larder.y
    }

    #[must_use]
    pub fn is_ground(&self, point: Point) -> bool {
        self.grounds.contains(&point)
    }

    /// Worm kind a feeding ground favours.
    #[must_use]
    pub fn ground_kind_at(&self, point: Point) -> Option<u8> {
        self.grounds
            .iter()
            .position(|&ground| ground == point)
            .and_then(|i| self.ground_kinds.get(i).copied())
    }

    /// How many grounds favour one worm kind.
    #[must_use]
    pub fn grounds_of_kind(&self, kind: u8) -> u32 {
        let mut count = 0u32;
        for &ground_kind in &self.ground_kinds {
            if ground_kind == kind {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Larder worms in one state right now.
    #[must_use]
    pub fn worms_in(&self, state: WormState) -> u32 {
        u32::try_from(
            self.worms
                .iter()
                .filter(|worm| worm.state == state)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Living stores: worms still in the larder.
    #[must_use]
    pub fn stores(&self) -> u32 {
        self.worms_in(WormState::Stored)
    }

    /// The resident's cell, out or in.
    #[must_use]
    pub fn resident_pos(&self) -> Point {
        self.family
            .iter()
            .find(|mole| mole.role == MoleRole::Resident)
            .map_or(self.nest, |mole| mole.pos)
    }

    /// Whether the resident is in the runs.
    #[must_use]
    pub fn resident_out(&self) -> bool {
        self.family.iter().any(|mole| {
            mole.role == MoleRole::Resident && mole.out
        })
    }

    /// The mole under a cell, if one is out.
    /// Only shallow work shows: a deep mole
    /// leaves no readable mark.
    #[must_use]
    pub fn mole_at(&self, point: Point) -> Option<MoleRole> {
        self.family
            .iter()
            .find(|mole| {
                mole.out
                    && mole.pos == point
                    && mole.mood != MoleMood::Deep
            })
            .map(|mole| mole.role)
    }

    /// Resident / mate / pups / juveniles.
    #[must_use]
    pub fn family_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0, 0, 0, 0);
        for mole in &self.family {
            match mole.role {
                MoleRole::Resident => counts.0 += 1,
                MoleRole::Mate => counts.1 += 1,
                MoleRole::Pup => counts.2 += 1,
                MoleRole::Juvenile => counts.3 += 1,
            }
        }
        counts
    }

    /// Tunnel cells across the board.
    #[must_use]
    pub fn tunnel_cells(&self) -> u32 {
        u32::try_from(
            self.tunnels.iter().filter(|&&depth| depth > 0).count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Main-run cells (deep permanent tunnels).
    #[must_use]
    pub fn run_cells(&self) -> u32 {
        u32::try_from(
            self.tunnels
                .iter()
                .filter(|&&depth| depth >= MOLE_RUN_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells fresh with heave ridge right now.
    #[must_use]
    pub fn heave_cells(&self) -> u32 {
        u32::try_from(
            self.heave
                .iter()
                .filter(|&&fresh| fresh >= MOLE_SIGN_FRESH)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Standing molehills right now.
    #[must_use]
    pub fn hill_cells(&self) -> u32 {
        u32::try_from(
            self.hills.iter().filter(|&&hill| hill > 0).count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Flooded tunnel cells right now.
    #[must_use]
    pub fn flooded_cells(&self) -> u32 {
        u32::try_from(
            self.flood.iter().filter(|&&water| water > 0).count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage tunnel depth directly (tests,
    /// staged playtests, screenshot).
    pub fn set_tunnel(&mut self, point: Point, depth: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.tunnels.get_mut(idx)
        {
            *cell = depth.min(9);
        }
    }

    /// Stage heave freshness directly (tests).
    pub fn set_heave(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.heave.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    /// Stage a molehill directly (tests).
    pub fn set_hill(&mut self, point: Point, height: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.hills.get_mut(idx)
        {
            *cell = height.min(9);
        }
    }

    /// Stage soil moisture directly (tests).
    pub fn set_moisture(&mut self, point: Point, moisture: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.moisture.get_mut(idx)
        {
            *cell = moisture.min(9);
        }
    }

    /// Stage a larder worm directly (tests,
    /// staged playtests): one worm, one bite.
    pub fn stock_worm(
        &mut self,
        kind: u8,
        state: WormState,
        bite: u8,
    ) {
        self.worms.push(Worm {
            pos: self.larder,
            kind,
            state,
            stored_tick: self.ticks,
            bite: bite.min(9),
        });
    }

    fn clamp_interior(&self, x: i32, y: i32) -> Point {
        let max_x = i32::from(self.width).saturating_sub(2).max(1);
        let max_y = i32::from(self.height).saturating_sub(2).max(1);
        Point {
            x: u16::try_from(x.clamp(1, max_x)).unwrap_or(1),
            y: u16::try_from(y.clamp(1, max_y)).unwrap_or(1),
        }
    }

    /// Carve one tunnel cell: depth only ever
    /// deepens, fresh digging raises heave
    /// unless the mole is working deep, and
    /// spoil aerates the turf above.
    fn carve(&mut self, point: Point, depth: u8, ridge: bool) {
        let Some(idx) = self.index(point) else {
            return;
        };
        let was = self.tunnels.get(idx).copied().unwrap_or(0);
        if let Some(cell) = self.tunnels.get_mut(idx) {
            *cell = (*cell).max(depth.min(9));
        }
        if ridge
            && !self.working_deep
            && let Some(cell) = self.heave.get_mut(idx)
        {
            *cell = 9;
        }
        if was == 0 {
            self.dug_cells = self.dug_cells.saturating_add(1);
        }
    }

    /// Drive a straight-ish run between two
    /// cells, carving every step: the main
    /// runs are worn deep, feeding spurs
    /// shallow with a heave ridge over them.
    fn drive_run(&mut self, from: Point, to: Point, depth: u8) {
        let mut pos = from;
        for _ in 0..512 {
            self.carve(pos, depth, depth < MOLE_RUN_MIN);
            if pos == to {
                break;
            }
            pos = step_toward(pos, to);
        }
        self.carve(to, depth, depth < MOLE_RUN_MIN);
    }

    /// Push a molehill up at a cell: spoil
    /// mound, fresh heave ring, aerated turf
    /// queued for the flora engine.
    fn raise_hill(&mut self, point: Point) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.hills.get_mut(idx)
        {
            *cell = 9;
        }
        self.paint_heave(point, 9);
        self.hills_raised = self.hills_raised.saturating_add(1);
        if !self.pending_aeration.contains(&point) {
            self.pending_aeration.push(point);
        }
    }

    fn paint_heave(&mut self, center: Point, strength: u8) {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let point = self.clamp_interior(
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                if let Some(idx) = self.index(point)
                    && let Some(cell) = self.heave.get_mut(idx)
                {
                    let falloff = if dx == 0 && dy == 0 {
                        strength
                    } else {
                        strength.saturating_sub(2)
                    };
                    *cell = (*cell).max(falloff);
                }
            }
        }
    }

    /// Found the nest in raised, moist ground
    /// under rich flora, dig the larder beside
    /// it, pick six feeding grounds where worm
    /// pasture runs richest (lob, brandling,
    /// redhead in rotation), drive permanent
    /// main runs out to them with molehills
    /// along the way, seed the worm field from
    /// pasture, and stock the larder for the
    /// season: autumn begins laden, winter
    /// already drawing down, spring lean.
    /// Best-site fallback keeps any board
    /// habitable, meadow or no meadow.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: nest, larder, grounds, runs, hills, family, stores"
    )]
    fn found(&mut self, season: Season, fields: MoleFields<'_>) {
        self.founded = true;
        self.season = season;
        let width = i32::from(self.width);
        let height = i32::from(self.height);
        // Nest: raised, dry-ish, under flora —
        // a fortress that floods last.
        let mut best: Option<(u32, Point)> = None;
        for idx in 0..self.cells() {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || i32::from(point.x) >= width - 1
                || i32::from(point.y) >= height - 1
            {
                continue;
            }
            let (flora, flame, level, _ice, depth) =
                fields.at(idx);
            if flame > 0 || depth >= 2 {
                continue;
            }
            let edge = u32::from(point.x)
                .min(u32::from(point.y))
                .min(
                    u32::try_from(width - 1 - i32::from(point.x))
                        .unwrap_or(0),
                )
                .min(
                    u32::try_from(height - 1 - i32::from(point.y))
                        .unwrap_or(0),
                );
            let score = u32::from(flora) * 16
                + u32::from(level) * 10
                + edge.min(6) * 8
                + u32::from(depth == 1) * 12
                + (hash(self.seed, idx) % 17) as u32;
            if best.is_none_or(|(top, _)| score > top) {
                best = Some((score, point));
            }
        }
        self.nest = best.map_or_else(
            || self.clamp_interior(width / 2, height / 2),
            |(_, point)| point,
        );
        // Larder chamber: two cells off the nest
        // toward the board's heart, deep and dry.
        let toward_x = if i32::from(self.nest.x) < width / 2 {
            2
        } else {
            -2
        };
        self.larder = self.clamp_interior(
            i32::from(self.nest.x) + toward_x,
            i32::from(self.nest.y) + 1,
        );
        // Feeding grounds: richest pasture, kept
        // apart, within territory of the nest.
        let mut candidates: Vec<(u32, Point)> = Vec::new();
        for idx in 0..self.cells() {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || i32::from(point.x) >= width - 1
                || i32::from(point.y) >= height - 1
            {
                continue;
            }
            let dist = manhattan(point, self.nest);
            if !(5..=MOLE_TERRITORY_RADIUS).contains(&dist) {
                continue;
            }
            let pasture = fields.pasture(idx);
            if pasture == 0 {
                continue;
            }
            candidates.push((
                pasture + (hash(self.seed, idx + 4096) % 23) as u32,
                point,
            ));
        }
        candidates.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
        self.grounds.clear();
        self.ground_kinds.clear();
        self.ground_worms.clear();
        for &(_score, point) in &candidates {
            if self.grounds.len() >= MOLE_GROUNDS as usize {
                break;
            }
            if self
                .grounds
                .iter()
                .any(|&ground| manhattan(ground, point) < 6)
            {
                continue;
            }
            let kind = u8::try_from(self.grounds.len() % 3)
                .unwrap_or(0);
            self.grounds.push(point);
            self.ground_kinds.push(kind);
            self.ground_worms.push(24);
        }
        // Sparse boards still get grounds: ring
        // the nest at fixed bearings.
        let bearings = [
            (8, 0),
            (-8, 0),
            (0, 6),
            (0, -6),
            (6, 5),
            (-6, -5),
        ];
        let mut bearing = 0usize;
        while self.grounds.len() < MOLE_GROUNDS as usize {
            let (dx, dy) = bearings[bearing % bearings.len()];
            bearing += 1;
            let point = self.clamp_interior(
                i32::from(self.nest.x) + dx,
                i32::from(self.nest.y) + dy,
            );
            if self.grounds.contains(&point) {
                continue;
            }
            let kind = u8::try_from(self.grounds.len() % 3)
                .unwrap_or(0);
            self.grounds.push(point);
            self.ground_kinds.push(kind);
            self.ground_worms.push(24);
        }
        // Soil and worms from the fields: moisture
        // rides water and flora, worms gather
        // where pasture is rich.
        for idx in 0..self.cells() {
            let (flora, _flame, _level, _ice, depth) =
                fields.at(idx);
            let moisture = (3 + u32::from(depth) * 2
                + u32::from(flora) / 3)
                .min(9);
            if let Some(cell) = self.moisture.get_mut(idx) {
                *cell = u8::try_from(moisture).unwrap_or(4);
            }
            let pasture = fields.pasture(idx);
            if let Some(cell) = self.worm_field.get_mut(idx) {
                *cell = u8::try_from((pasture / 30).min(9))
                    .unwrap_or(0);
            }
        }
        // Nest and larder chambers, deep.
        self.carve(self.nest, 9, false);
        self.carve(self.larder, 8, false);
        self.drive_run(self.nest, self.larder, 8);
        // Main runs out to every ground, with a
        // molehill where each run surfaces spoil.
        let grounds = self.grounds.clone();
        for ground in grounds {
            self.drive_run(self.nest, ground, 6);
            let mid = self.clamp_interior(
                i32::midpoint(i32::from(self.nest.x), i32::from(ground.x)),
                i32::midpoint(i32::from(self.nest.y), i32::from(ground.y)),
            );
            self.raise_hill(mid);
            self.raise_hill(ground);
        }
        // Family for the season.
        let (_resident, mate, pups, juveniles) =
            mole_family(self.seed, season);
        self.family.clear();
        self.family.push(MoleAnimal {
            role: MoleRole::Resident,
            pos: self.nest,
            target: self.nest,
            ..MoleAnimal::default()
        });
        for _ in 0..mate {
            self.family.push(MoleAnimal {
                role: MoleRole::Mate,
                pos: self.nest,
                target: self.nest,
                ..MoleAnimal::default()
            });
        }
        for _ in 0..pups {
            self.family.push(MoleAnimal {
                role: MoleRole::Pup,
                pos: self.nest,
                target: self.nest,
                ..MoleAnimal::default()
            });
        }
        for _ in 0..juveniles {
            self.family.push(MoleAnimal {
                role: MoleRole::Juvenile,
                pos: self.nest,
                target: self.nest,
                ..MoleAnimal::default()
            });
        }
        if pups > 0 {
            self.litters = self.litters.saturating_add(1);
        }
        // Starting larder by season.
        let stock = match season {
            Season::Spring => 4,
            Season::Summer => 10,
            Season::Autumn => 26,
            Season::Winter => 18,
        };
        self.worms.clear();
        for i in 0..stock {
            let kind = u8::try_from(i % 3).unwrap_or(0);
            let bite = 4 + (hash(self.seed, 900 + i) % 6) as u8;
            self.stock_worm(kind, WormState::Stored, bite);
        }
        // Founding spoil is the territory, not
        // this run's ledger.
        self.dug_cells = 0;
        self.hills_raised = 0;
        self.peak_larder = self.stores();
        self.peak_tunnels = self.tunnel_cells();
    }

    /// The season turned: family reshapes,
    /// juveniles disperse, the larder is
    /// audited — lightly bitten worms slip
    /// away while nobody watches.
    #[expect(
        clippy::too_many_lines,
        reason = "season turn: escapes, family, grounds"
    )]
    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<MoleEvent>,
    ) {
        self.season = season;
        // Escape audit: stored worms bitten too
        // lightly wriggle free over a season.
        let mut escaped_now = 0u32;
        for (i, worm) in self.worms.iter_mut().enumerate() {
            if worm.state != WormState::Stored {
                continue;
            }
            let roll = hash(
                self.seed ^ self.ticks,
                7000 + i,
            ) % 100;
            if worm.bite <= 3 && roll < MOLE_ESCAPE_PERCENT * 2 {
                worm.state = WormState::Escaped;
                escaped_now += 1;
            }
        }
        if escaped_now > 0 {
            self.escaped =
                self.escaped.saturating_add(u64::from(escaped_now));
            events.push(MoleEvent::Escaped {
                escaped: u32::try_from(
                    self.escaped.min(u64::from(u32::MAX)),
                )
                .unwrap_or(u32::MAX),
            });
        }
        let (_resident, mate, pups, juveniles) =
            mole_family(self.seed ^ self.ticks, season);
        // Juveniles of autumn leave overland.
        let leaving = self
            .family
            .iter()
            .filter(|mole| mole.role == MoleRole::Juvenile)
            .count();
        if season == Season::Winter && leaving > 0 {
            self.family
                .retain(|mole| mole.role != MoleRole::Juvenile);
            self.dispersals = self
                .dispersals
                .saturating_add(u32::try_from(leaving).unwrap_or(0));
            events.push(MoleEvent::Dispersed {
                dispersals: self.dispersals,
            });
        }
        // Pups grow into autumn juveniles.
        if season == Season::Autumn {
            let mut grown = 0u32;
            for mole in &mut self.family {
                if mole.role == MoleRole::Pup {
                    mole.role = MoleRole::Juvenile;
                    grown += 1;
                }
            }
            if grown == 0 {
                for _ in 0..juveniles {
                    self.family.push(MoleAnimal {
                        role: MoleRole::Juvenile,
                        pos: self.nest,
                        target: self.nest,
                        ..MoleAnimal::default()
                    });
                }
            }
            self.family
                .retain(|mole| mole.role != MoleRole::Mate);
        }
        if season == Season::Spring {
            if !self
                .family
                .iter()
                .any(|mole| mole.role == MoleRole::Mate)
                && mate > 0
            {
                self.family.push(MoleAnimal {
                    role: MoleRole::Mate,
                    pos: self.nest,
                    target: self.nest,
                    ..MoleAnimal::default()
                });
            }
            let have_pups = self
                .family
                .iter()
                .filter(|mole| mole.role == MoleRole::Pup)
                .count();
            if have_pups == 0 && pups > 0 {
                for _ in 0..pups {
                    self.family.push(MoleAnimal {
                        role: MoleRole::Pup,
                        pos: self.nest,
                        target: self.nest,
                        ..MoleAnimal::default()
                    });
                }
                self.litters = self.litters.saturating_add(1);
                events.push(MoleEvent::PupsEmerged {
                    pups: u32::from(pups),
                });
            }
        }
        // Grounds restock with the season's worms.
        let rate = mole_worm_rate(season);
        for worms in &mut self.ground_worms {
            *worms = (24 * rate / 100).max(2);
        }
    }

    /// Soil breathes with the weather: rain
    /// and standing water wet it, heatwave and
    /// gale bake it, flora holds moisture.
    /// Worms ride the moisture up and down.
    fn update_soil(
        &mut self,
        front: Front,
        intensity: u8,
        fields: MoleFields<'_>,
    ) {
        if !self.ticks.is_multiple_of(16) {
            return;
        }
        let wet = matches!(
            front,
            Front::Rain | Front::Storm | Front::Fog
        );
        let dry = matches!(
            front,
            Front::Heatwave | Front::Gale | Front::Frost
        );
        for idx in 0..self.cells() {
            let (flora, flame, _level, ice, depth) =
                fields.at(idx);
            let mut target = 3i32
                + i32::from(depth) * 2
                + i32::from(flora) / 3;
            if wet {
                target += 2 + i32::from(intensity.min(3));
            }
            if dry {
                target -= 3;
            }
            if flame > 0 {
                target = 0;
            }
            if ice >= 3 {
                target = target.min(2);
            }
            if let Some(cell) = self.moisture.get_mut(idx) {
                let now = i32::from(*cell);
                let next = match now.cmp(&target) {
                    std::cmp::Ordering::Less => now + 1,
                    std::cmp::Ordering::Greater => now - 1,
                    std::cmp::Ordering::Equal => now,
                };
                *cell = u8::try_from(next.clamp(0, 9)).unwrap_or(4);
            }
            // Worms gather in moist rich soil and
            // retreat from baked or flooded cells.
            let moisture =
                self.moisture.get(idx).copied().unwrap_or(4);
            let pasture = fields.pasture(idx);
            let want = if (3..=7).contains(&moisture) {
                (pasture / 30).min(9)
            } else if moisture > 7 {
                (pasture / 80).min(4)
            } else {
                0
            };
            if let Some(cell) = self.worm_field.get_mut(idx) {
                let now = u32::from(*cell);
                let next = match now.cmp(&want) {
                    std::cmp::Ordering::Less => now + 1,
                    std::cmp::Ordering::Greater => now - 1,
                    std::cmp::Ordering::Equal => now,
                };
                *cell = u8::try_from(next.min(9)).unwrap_or(0);
            }
        }
    }

    /// Rain finds the low runs: tunnel cells
    /// on low ground under wet weather take
    /// floodwater; standing flood collapses
    /// shallow feeding runs and, at the larder,
    /// drowns stored worms. Dry ticks drain.
    fn update_flood(
        &mut self,
        front: Front,
        fields: MoleFields<'_>,
        events: &mut Vec<MoleEvent>,
    ) {
        if !self.ticks.is_multiple_of(12) {
            return;
        }
        let soaking = matches!(front, Front::Rain | Front::Storm);
        let mut collapsed_now = 0u32;
        for idx in 0..self.cells() {
            let tunnel = self.tunnels.get(idx).copied().unwrap_or(0);
            if tunnel == 0 {
                continue;
            }
            let (_flora, _flame, level, _ice, depth) =
                fields.at(idx);
            let moisture =
                self.moisture.get(idx).copied().unwrap_or(4);
            let mut water =
                self.flood.get(idx).copied().unwrap_or(0);
            if soaking && level <= 4 && moisture >= 7 {
                water = (water + 2).min(9);
            } else if depth >= 2 && level <= 3 {
                water = (water + 1).min(9);
            } else if water > 0 && !soaking {
                water -= 1;
            }
            if let Some(cell) = self.flood.get_mut(idx) {
                *cell = water;
            }
            // Deep main runs and chambers hold;
            // shallow feeding runs slump in.
            if water >= MOLE_FLOOD_COLLAPSE
                && tunnel < MOLE_RUN_MIN
                && hash(self.seed ^ self.ticks, idx).is_multiple_of(3)
            {
                if let Some(cell) = self.tunnels.get_mut(idx) {
                    *cell = 0;
                }
                if let Some(cell) = self.heave.get_mut(idx) {
                    *cell = 0;
                }
                collapsed_now += 1;
            }
        }
        if collapsed_now > 0 {
            self.collapsed = self
                .collapsed
                .saturating_add(u64::from(collapsed_now));
            events.push(MoleEvent::Flooded {
                collapsed: collapsed_now,
            });
        }
        // A flooded larder drowns its stores.
        if self.flood_at(self.larder) >= 6 {
            let mut drowned_now = 0u32;
            for worm in &mut self.worms {
                if worm.state == WormState::Stored
                    && drowned_now < 4
                {
                    worm.state = WormState::Drowned;
                    drowned_now += 1;
                }
            }
            if drowned_now > 0 {
                self.drowned = self
                    .drowned
                    .saturating_add(u64::from(drowned_now));
                events.push(MoleEvent::Drowned {
                    drowned: u32::try_from(
                        self.drowned.min(u64::from(u32::MAX)),
                    )
                    .unwrap_or(u32::MAX),
                });
            }
        }
    }

    /// Heave and hills weather down; fresh
    /// sign lasts longer under fog and rain.
    fn weather_sign(&mut self) {
        let period = if self.heave_holds { 90 } else { 45 };
        if self.ticks.is_multiple_of(period) {
            for cell in &mut self.heave {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(240) {
            for cell in &mut self.hills {
                *cell = cell.saturating_sub(1);
            }
        }
    }

    /// Next feeding ground for the resident:
    /// rotation, skipping flooded or emptied
    /// grounds when a better one exists.
    fn pick_ground(&mut self) -> Point {
        if self.grounds.is_empty() {
            return self.nest;
        }
        let start = self.ground_index as usize;
        for step in 0..self.grounds.len() {
            let i = (start + step) % self.grounds.len();
            let ground = self.grounds[i];
            let worms =
                self.ground_worms.get(i).copied().unwrap_or(0);
            if worms > 0 && self.flood_at(ground) < 6 {
                self.ground_index =
                    u32::try_from(i + 1).unwrap_or(0);
                return ground;
            }
        }
        let ground = self.grounds[start % self.grounds.len()];
        self.ground_index = self.ground_index.saturating_add(1);
        ground
    }

    /// A digging target near a feeding ground:
    /// offset by hash so feeding runs spider
    /// outward instead of retracing the main.
    fn dig_target(&self, ground: Point, picks: u32) -> Point {
        let roll = hash(
            self.seed,
            12000 + picks as usize * 7 + ground.x as usize,
        );
        let dx = i32::try_from(roll % 11).unwrap_or(0) - 5;
        let dy =
            i32::try_from((roll >> 8) % 9).unwrap_or(0) - 4;
        let point = self.clamp_interior(
            i32::from(ground.x) + dx,
            i32::from(ground.y) + dy,
        );
        if manhattan(point, self.nest) > MOLE_TERRITORY_RADIUS {
            ground
        } else {
            point
        }
    }

    /// Try to catch a worm where the resident
    /// digs: density, moisture, season, and
    /// shift decide; the ground's stock pays.
    fn try_catch(
        &mut self,
        pos: Point,
        season: Season,
        phase: SunPhase,
    ) -> Option<u8> {
        let density = self.worm_density_at(pos);
        let moisture = self.moisture_at(pos);
        if density == 0 || moisture < MOLE_MOIST_MIN {
            return None;
        }
        // Worms ride high at dawn, dusk, night.
        let shift_bonus = match phase {
            SunPhase::Dawn | SunPhase::Dusk => 30,
            SunPhase::Night => 22,
            SunPhase::Day => 0,
        };
        let chance = (u32::from(density) * 6 + shift_bonus / 2)
            * mole_worm_rate(season)
            / 100;
        let roll = hash(
            self.seed ^ self.ticks,
            20000 + pos.x as usize * 131 + pos.y as usize,
        ) % 100;
        if roll >= u64::from(chance.min(85)) {
            return None;
        }
        // Nearest ground pays from its stock.
        let mut nearest: Option<usize> = None;
        let mut best = u32::MAX;
        for (i, &ground) in self.grounds.iter().enumerate() {
            let dist = manhattan(ground, pos);
            if dist < best {
                best = dist;
                nearest = Some(i);
            }
        }
        let kind = nearest.map_or(MOLE_WORM_LOB, |i| {
            if let Some(stock) = self.ground_worms.get_mut(i) {
                *stock = stock.saturating_sub(1);
            }
            self.ground_kinds
                .get(i)
                .copied()
                .unwrap_or(MOLE_WORM_LOB)
        });
        if let Some(idx) = self.index(pos)
            && let Some(cell) = self.worm_field.get_mut(idx)
        {
            *cell = cell.saturating_sub(1);
        }
        Some(kind)
    }

    /// Witness check shared by the verbs:
    /// quiet company in the watch ring, not
    /// sprinting, cooldown respected.
    fn witnessed(&self, head: Point, sprinting: bool) -> bool {
        if sprinting || self.witness_cooldown > 0 {
            return false;
        }
        let dist = manhattan(head, self.resident_pos());
        (MOLE_WATCH_MIN..=MOLE_WATCH_MAX).contains(&dist)
    }

    /// One tick of the soil: found or turn the
    /// season, breathe moisture, flood the low
    /// runs, work the shifts, answer predators
    /// and the player's verbs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        clippy::if_not_else,
        reason = "one tick: soil, family, verbs, ledger"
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
        fields: MoleFields<'_>,
    ) -> Vec<MoleEvent> {
        let mut events = Vec::new();
        if self.tunnels.len() != self.cells() {
            self.size_fields();
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.sign_cooldown = self.sign_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.deep_cooldown = self.deep_cooldown.saturating_sub(1);
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        self.meal_timer = self.meal_timer.saturating_sub(1);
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
        self.peak_larder = self.peak_larder.max(self.stores());

        if !self.founded {
            self.found(season, fields);
            let (_resident, _mate, pups, juveniles) =
                self.family_counts();
            events.push(MoleEvent::Founded {
                pups: u8::try_from(pups).unwrap_or(0),
                juveniles: u8::try_from(juveniles).unwrap_or(0),
            });
            self.prev_season = Some(season);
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
                    self.grounds_visited = 0;
                },
                SunPhase::Day => {
                    if self.shift_latched {
                        self.shifts =
                            self.shifts.saturating_add(1);
                        events.push(MoleEvent::Returned {
                            shifts: self.shifts,
                        });
                        self.shift_latched = false;
                    }
                    self.tour_mask = 0;
                },
                SunPhase::Night => {},
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        self.heave_holds = mole_heave_holds(front);
        self.update_soil(front, front_intensity, fields);
        self.update_flood(front, fields, &mut events);
        self.weather_sign();
        self.peak_tunnels =
            self.peak_tunnels.max(self.tunnel_cells());

        // Polyphasic shifts: dawn, dusk, and
        // night are work, and the day breaks
        // into alternating work and rest bouts
        // like a real mole's clock. Winter
        // works dawn and dusk only, deep.
        let day_bout = phase == SunPhase::Day
            && (self.phase_ticks / 240) % 2 == 1;
        let shift = match season {
            Season::Winter => {
                matches!(phase, SunPhase::Dawn | SunPhase::Dusk)
            },
            _ => phase != SunPhase::Day || day_bout,
        };
        let active = mole_digs(front)
            && self.hide_ticks == 0
            && shift;
        let pup_play = mole_digs(front)
            && self.hide_ticks == 0
            && matches!(season, Season::Spring | Season::Summer)
            && matches!(phase, SunPhase::Dawn | SunPhase::Dusk);
        let nest = self.nest;
        self.working_deep = season == Season::Winter
            || self.deep_ticks > 0;

        // Coming out into the runs. A starving
        // resident stays in for a larder meal.
        let hungry_stay = self.hunger >= 85 && self.stores() > 0;
        if mole_digs(front) && self.hide_ticks == 0 {
            let mut newly = 0u32;
            for mole in &mut self.family {
                if mole.out {
                    continue;
                }
                let due = match mole.role {
                    MoleRole::Resident => {
                        active && !hungry_stay
                    },
                    MoleRole::Juvenile => active,
                    MoleRole::Mate => {
                        active && phase == SunPhase::Dawn
                    },
                    MoleRole::Pup => pup_play,
                };
                if due {
                    mole.out = true;
                    mole.pos = nest;
                    mole.busy_ticks = 0;
                    mole.mood = if mole.role == MoleRole::Pup {
                        MoleMood::Playing
                    } else {
                        MoleMood::Resting
                    };
                    mole.target = nest;
                    newly += 1;
                }
            }
            if newly > 0 && active && !self.shift_latched {
                self.shift_latched = true;
                events.push(MoleEvent::Shift { out: newly });
            }
        }

        // Scatter: sprinting head at the nest,
        // flame there, or a predator at the pups
        // sends everyone deep. A camped predator
        // scatters once, not forever.
        let any_out = self.family.iter().any(|mole| mole.out);
        let flame_near = self
            .index(nest)
            .map_or(0, |idx| fields.at(idx).1)
            > 0;
        let player_disturbed = flame_near
            || (sprinting
                && manhattan(head, nest) <= MOLE_ALARM_RADIUS);
        let disturbed = player_disturbed
            || (self.alarm_cooldown == 0
                && predators.iter().any(|&predator| {
                    manhattan(predator, nest)
                        <= MOLE_PREDATOR_RADIUS
                }));
        if disturbed && any_out {
            for mole in &mut self.family {
                mole.out = false;
                mole.mood = MoleMood::Home;
                mole.pos = nest;
                mole.busy_ticks = 0;
                mole.carrying = u8::MAX;
            }
            self.hide_ticks = MOLE_HIDE_TICKS;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = MOLE_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(MoleEvent::Scattered {
                    alarms: self.alarms,
                });
            }
        }

        // Deep dive: a fox or owl working the
        // heave lines over the resident drives
        // it deep — no fresh ridge until clear.
        let resident = self.resident_pos();
        if self.resident_out()
            && self.deep_ticks == 0
            && self.deep_cooldown == 0
            && season != Season::Winter
            && predators.iter().any(|&predator| {
                manhattan(predator, resident) <= MOLE_DEEP_RADIUS
            })
        {
            self.deep_ticks = MOLE_DEEP_TICKS;
            self.deep_cooldown = MOLE_ALARM_COOLDOWN;
            self.dives = self.dives.saturating_add(1);
            self.working_deep = true;
            if let Some(mole) = self
                .family
                .iter_mut()
                .find(|mole| mole.role == MoleRole::Resident)
            {
                mole.mood = MoleMood::Deep;
                mole.target = nest;
                mole.busy_ticks = 0;
            }
            events.push(MoleEvent::DeepDive {
                dives: self.dives,
            });
            if self.witnessed(head, sprinting) {
                self.witness_cooldown = MOLE_WITNESS_COOLDOWN;
                self.deep_witnesses =
                    self.deep_witnesses.saturating_add(1);
                self.deep_points = self
                    .deep_points
                    .saturating_add(MOLE_DEEP_POINTS);
                events.push(MoleEvent::DeepWitness {
                    points: MOLE_DEEP_POINTS,
                    total: self.deep_witnesses,
                });
            }
        }
        if self.deep_ticks > 0 {
            self.deep_ticks = self.deep_ticks.saturating_sub(1);
            self.working_deep = true;
        }

        // Flood evacuation: water in the run
        // under the resident sends it home high.
        let flooded_here = self.flood_at(self.resident_pos()) >= 6
            || self.flood_at(nest) >= 7;
        if flooded_here
            && self.resident_out()
            && let Some(mole) = self
                .family
                .iter_mut()
                .find(|mole| mole.role == MoleRole::Resident)
            && mole.mood != MoleMood::Deep
        {
            mole.mood = MoleMood::Returning;
            mole.target = nest;
        }

        // The family at work, one mole at a time.
        for i in 0..self.family.len() {
            let mut mole = self.family[i];
            match mole.role {
                MoleRole::Pup => {
                    if mole.out && mole.mood == MoleMood::Playing {
                        mole.busy_ticks =
                            mole.busy_ticks.saturating_add(1);
                        if mole.busy_ticks.is_multiple_of(60) {
                            self.pup_plays = self
                                .pup_plays
                                .saturating_add(1);
                        }
                        if !pup_play {
                            mole.out = false;
                            mole.mood = MoleMood::Home;
                            mole.pos = nest;
                        }
                    }
                },
                MoleRole::Mate => {
                    if mole.out && !active {
                        mole.out = false;
                        mole.mood = MoleMood::Home;
                        mole.pos = nest;
                    }
                },
                MoleRole::Juvenile => {
                    if mole.out {
                        if !active {
                            mole.out = false;
                            mole.mood = MoleMood::Home;
                            mole.pos = nest;
                        } else {
                            if mole.pos == mole.target
                                || mole.mood == MoleMood::Resting
                            {
                                mole.picks =
                                    mole.picks.saturating_add(1);
                                let ground = self.pick_ground();
                                mole.target =
                                    self.dig_target(ground, mole.picks);
                                mole.mood = MoleMood::Digging;
                            }
                            if self.ticks.is_multiple_of(10) {
                                mole.pos =
                                    step_toward(mole.pos, mole.target);
                                if self.tunnel_cells() * 2
                                    < u32::try_from(self.cells())
                                        .unwrap_or(u32::MAX)
                                {
                                    self.carve(mole.pos, 3, true);
                                }
                            }
                        }
                    }
                },
                MoleRole::Resident => {
                    self.work_resident(
                        &mut mole,
                        active,
                        season,
                        phase,
                        head,
                        sprinting,
                        &mut events,
                    );
                },
            }
            self.family[i] = mole;
        }

        // Player verbs.
        self.player_verbs(head, sprinting, &mut events);

        // State and ledger for HUD and summary.
        self.out = u32::try_from(
            self.family.iter().filter(|mole| mole.out).count(),
        )
        .unwrap_or(0);
        self.peak_out = self.peak_out.max(self.out);
        self.head_heave = self.heave_at(head);
        self.state = self.derive_state(season, flooded_here);
        self.prev_head = Some(head);
        events
    }

    fn derive_state(
        &self,
        season: Season,
        flooded_here: bool,
    ) -> MoleEngineState {
        if !self.founded {
            return MoleEngineState::Searching;
        }
        if self.hide_ticks > 0 {
            return MoleEngineState::Scattered;
        }
        if flooded_here && self.resident_out() {
            return MoleEngineState::Flooded;
        }
        let resident_mood = self
            .family
            .iter()
            .find(|mole| mole.role == MoleRole::Resident)
            .map_or(MoleMood::Home, |mole| mole.mood);
        let pups = self.family_counts().2;
        match resident_mood {
            MoleMood::Digging => MoleEngineState::Digging,
            MoleMood::Heaving => MoleEngineState::Heaving,
            MoleMood::Hunting => MoleEngineState::Foraging,
            MoleMood::Hauling => MoleEngineState::Hauling,
            MoleMood::Eating => MoleEngineState::Eating,
            MoleMood::Deep => MoleEngineState::Deep,
            MoleMood::ToGround => MoleEngineState::Patrolling,
            MoleMood::Returning => MoleEngineState::Returning,
            MoleMood::Playing => MoleEngineState::Playing,
            MoleMood::Home | MoleMood::Resting => {
                if season == Season::Winter {
                    MoleEngineState::Wintering
                } else if pups > 0
                    && matches!(
                        season,
                        Season::Spring | Season::Summer
                    )
                {
                    if self
                        .family
                        .iter()
                        .any(|mole| mole.mood == MoleMood::Playing)
                    {
                        MoleEngineState::Playing
                    } else {
                        MoleEngineState::Nursing
                    }
                } else {
                    MoleEngineState::Resting
                }
            },
        }
    }

    /// The resident's shift: patrol a main run,
    /// dig a feeding run cell by cell, erupt
    /// hills, catch worms, haul or eat them,
    /// rest and take larder meals off shift.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        clippy::if_not_else,
        reason = "the resident state machine in one place"
    )]
    fn work_resident(
        &mut self,
        mole: &mut MoleAnimal,
        active: bool,
        season: Season,
        phase: SunPhase,
        head: Point,
        sprinting: bool,
        events: &mut Vec<MoleEvent>,
    ) {
        let nest = self.nest;
        if !mole.out {
            // Off shift in the nest: larder meals
            // when hunger and stores allow.
            if self.meal_timer == 0
                && self.hunger >= 35
                && self.stores() > 0
            {
                if let Some(worm) = self
                    .worms
                    .iter_mut()
                    .find(|worm| worm.state == WormState::Stored)
                {
                    worm.state = WormState::Eaten;
                }
                self.meal_timer = MOLE_MEAL_GAP;
                self.larder_meals =
                    self.larder_meals.saturating_add(1);
                self.eaten = self.eaten.saturating_add(1);
                self.hunger = self.hunger.saturating_sub(32);
                events.push(MoleEvent::LarderMeal {
                    meals: u32::try_from(
                        self.larder_meals
                            .min(u64::from(u32::MAX)),
                    )
                    .unwrap_or(u32::MAX),
                    left: self.stores(),
                });
            }
            return;
        }
        if (!active
            || (self.hunger >= 92 && self.stores() > 0))
            && mole.mood != MoleMood::Returning
            && mole.mood != MoleMood::Deep
            && mole.mood != MoleMood::Hauling
        {
            mole.mood = MoleMood::Returning;
            mole.target = nest;
            mole.carrying = u8::MAX;
        }
        match mole.mood {
            MoleMood::Home | MoleMood::Resting => {
                if active {
                    let ground = self.pick_ground();
                    mole.target = ground;
                    mole.mood = MoleMood::ToGround;
                }
            },
            MoleMood::ToGround => {
                let speed = mole_speed(
                    self.moisture_at(mole.pos),
                    0,
                );
                for _ in 0..speed {
                    if mole.pos == mole.target {
                        break;
                    }
                    mole.pos = step_toward(mole.pos, mole.target);
                    self.carve(mole.pos, 6, false);
                }
                if mole.pos == mole.target {
                    self.grounds_visited =
                        self.grounds_visited.saturating_add(1);
                    mole.picks = mole.picks.saturating_add(1);
                    mole.target =
                        self.dig_target(mole.target, mole.picks);
                    mole.mood = MoleMood::Digging;
                    mole.busy_ticks =
                        mole_dig_ticks(self.moisture_at(mole.pos));
                }
            },
            MoleMood::Digging | MoleMood::Hunting => {
                if mole.busy_ticks > 0 {
                    mole.busy_ticks -= 1;
                    return;
                }
                if mole.pos != mole.target {
                    mole.pos = step_toward(mole.pos, mole.target);
                    let depth = if self.working_deep { 5 } else { 3 };
                    let fresh_ground =
                        self.tunnel_at(mole.pos) == 0;
                    self.carve(mole.pos, depth, true);
                    mole.since_hill =
                        mole.since_hill.saturating_add(1);
                    mole.busy_ticks =
                        mole_dig_ticks(self.moisture_at(mole.pos));
                    // Worms fall into newly broken
                    // feeding runs, not old tunnels.
                    if fresh_ground
                        && let Some(kind) =
                            self.try_catch(mole.pos, season, phase)
                    {
                        self.caught =
                            self.caught.saturating_add(1);
                        events.push(MoleEvent::Caught {
                            caught: u32::try_from(
                                self.caught
                                    .min(u64::from(u32::MAX)),
                            )
                            .unwrap_or(u32::MAX),
                            kind,
                        });
                        if self.hunger >= 55
                            || self.stores() >= MOLE_LARDER_CAP
                        {
                            mole.mood = MoleMood::Eating;
                            mole.busy_ticks = MOLE_EAT_TICKS;
                            mole.carrying = kind;
                        } else {
                            mole.carrying = kind;
                            mole.mood = MoleMood::Hauling;
                            mole.target = self.larder;
                        }
                        return;
                    }
                    if mole.since_hill >= MOLE_HILL_EVERY
                        && !self.working_deep
                    {
                        mole.mood = MoleMood::Heaving;
                        mole.busy_ticks = MOLE_HILL_TICKS;
                    }
                } else {
                    // Feeding run spent: next ground,
                    // or home if the shift is ending.
                    mole.picks = mole.picks.saturating_add(1);
                    if mole.picks.is_multiple_of(3) {
                        let ground = self.pick_ground();
                        mole.target = ground;
                        mole.mood = MoleMood::ToGround;
                    } else {
                        let ground = mole.target;
                        mole.target =
                            self.dig_target(ground, mole.picks);
                        mole.busy_ticks = mole_dig_ticks(
                            self.moisture_at(mole.pos),
                        );
                    }
                }
            },
            MoleMood::Heaving => {
                if mole.busy_ticks > 0 {
                    mole.busy_ticks -= 1;
                    return;
                }
                self.raise_hill(mole.pos);
                mole.since_hill = 0;
                mole.mood = MoleMood::Digging;
                mole.busy_ticks =
                    mole_dig_ticks(self.moisture_at(mole.pos));
                events.push(MoleEvent::Hill {
                    hills: u32::try_from(
                        self.hills_raised
                            .min(u64::from(u32::MAX)),
                    )
                    .unwrap_or(u32::MAX),
                });
                if self.witnessed(head, sprinting) {
                    self.witness_cooldown =
                        MOLE_WITNESS_COOLDOWN;
                    self.hill_witnesses =
                        self.hill_witnesses.saturating_add(1);
                    self.hill_points = self
                        .hill_points
                        .saturating_add(MOLE_HILL_POINTS);
                    events.push(MoleEvent::HillWitness {
                        points: MOLE_HILL_POINTS,
                        total: self.hill_witnesses,
                    });
                }
            },
            MoleMood::Hauling => {
                for _ in 0..2 {
                    if mole.pos == mole.target {
                        break;
                    }
                    mole.pos = step_toward(mole.pos, mole.target);
                    self.carve(mole.pos, 6, false);
                }
                if mole.pos == mole.target {
                    let kind = if mole.carrying == u8::MAX {
                        MOLE_WORM_LOB
                    } else {
                        mole.carrying
                    };
                    // The bite: mostly firm, sometimes
                    // too light to hold the worm.
                    let bite = 3
                        + (hash(
                            self.seed ^ self.ticks,
                            31000 + mole.picks as usize,
                        ) % 7) as u8;
                    self.stock_worm(kind, WormState::Stored, bite);
                    self.stored = self.stored.saturating_add(1);
                    mole.carrying = u8::MAX;
                    events.push(MoleEvent::Stored {
                        stored: self.stores(),
                        kind,
                    });
                    if self.witnessed(head, sprinting) {
                        self.witness_cooldown =
                            MOLE_WITNESS_COOLDOWN;
                        self.haul_witnesses =
                            self.haul_witnesses.saturating_add(1);
                        self.haul_points = self
                            .haul_points
                            .saturating_add(MOLE_HAUL_POINTS);
                        events.push(MoleEvent::HaulWitness {
                            points: MOLE_HAUL_POINTS,
                            total: self.haul_witnesses,
                        });
                    }
                    if active {
                        let ground = self.pick_ground();
                        mole.target = ground;
                        mole.mood = MoleMood::ToGround;
                    } else {
                        mole.mood = MoleMood::Returning;
                        mole.target = nest;
                    }
                }
            },
            MoleMood::Eating => {
                if mole.busy_ticks > 0 {
                    mole.busy_ticks -= 1;
                    return;
                }
                self.eaten = self.eaten.saturating_add(1);
                self.hunger = self.hunger.saturating_sub(38);
                mole.carrying = u8::MAX;
                if active {
                    mole.mood = MoleMood::Digging;
                    mole.busy_ticks =
                        mole_dig_ticks(self.moisture_at(mole.pos));
                } else {
                    mole.mood = MoleMood::Returning;
                    mole.target = nest;
                }
            },
            MoleMood::Deep => {
                for _ in 0..2 {
                    if mole.pos == nest {
                        break;
                    }
                    mole.pos = step_toward(mole.pos, nest);
                    self.carve(mole.pos, 7, false);
                }
                if self.deep_ticks == 0 {
                    mole.mood = if active {
                        MoleMood::Resting
                    } else {
                        MoleMood::Returning
                    };
                    mole.target = nest;
                }
            },
            MoleMood::Returning => {
                for _ in 0..2 {
                    if mole.pos == nest {
                        break;
                    }
                    mole.pos = step_toward(mole.pos, nest);
                    self.carve(mole.pos, 6, false);
                }
                if mole.pos == nest {
                    mole.out = false;
                    mole.mood = MoleMood::Home;
                    mole.carrying = u8::MAX;
                }
            },
            MoleMood::Playing => {
                mole.mood = MoleMood::Resting;
            },
        }
    }

    /// The player's verbs: read fresh heave,
    /// follow a main run, tour the grounds.
    fn player_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<MoleEvent>,
    ) {
        // Tour: head at each feeding ground.
        for (i, &ground) in self.grounds.clone().iter().enumerate()
        {
            if manhattan(head, ground) <= 1 {
                self.tour_mask |= 1u32 << i;
            }
        }
        let full = if self.grounds.is_empty() {
            0
        } else {
            (1u32 << self.grounds.len()) - 1
        };
        if full > 0
            && self.tour_mask & full == full
            && !self.tour_done
        {
            self.tour_done = true;
            self.tours = self.tours.saturating_add(1);
            self.tour_points =
                self.tour_points.saturating_add(MOLE_TOUR_POINTS);
            events.push(MoleEvent::GroundTour {
                points: MOLE_TOUR_POINTS,
                total: self.tours,
            });
        }
        // Sign: stand on fresh heave, quietly.
        let heave = self.heave_at(head);
        if heave >= MOLE_SIGN_FRESH && !sprinting {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= MOLE_SIGN_TICKS
                && self.sign_cooldown == 0
            {
                self.sign_cooldown = MOLE_WITNESS_COOLDOWN;
                self.sign_ticks = 0;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(MOLE_SIGN_POINTS);
                events.push(MoleEvent::SignRead {
                    points: MOLE_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else {
            self.sign_ticks = self.sign_ticks.saturating_sub(2);
        }
        // Follow: run the main tunnels.
        let depth = self.tunnel_at(head);
        let moved = self.prev_head.is_some_and(|prev| prev != head);
        if depth >= MOLE_RUN_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
                self.follow_peak = self.follow_peak.max(depth);
            }
        } else {
            if self.follow_cells >= MOLE_RUN_FOLLOW_MIN {
                let points = mole_run_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                let cells = self.follow_cells;
                self.run_follows =
                    self.run_follows.saturating_add(1);
                self.run_points =
                    self.run_points.saturating_add(points);
                events.push(MoleEvent::RunFollowed {
                    points,
                    cells,
                    total: self.run_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
    }

    /// Terminal mark at a cell: the mole under
    /// shallow soil, nest, larder, grounds,
    /// hills, heave ridges, tunnel lines.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.mole_at(point) {
            return Some(match role {
                MoleRole::Resident => 'ʍ',
                MoleRole::Mate => 'ɱ',
                MoleRole::Juvenile => 'ɯ',
                MoleRole::Pup => 'ɰ',
            });
        }
        if self.is_nest(point) {
            return Some('⌂');
        }
        if self.is_larder(point) {
            return Some('≋');
        }
        if self.flood_at(point) >= 4
            && self.tunnel_at(point) > 0
        {
            return Some('≈');
        }
        if self.hill_at(point) >= 5 {
            return Some('▲');
        }
        if let Some(kind) = self.ground_kind_at(point) {
            return Some(match kind {
                MOLE_WORM_BRANDLING => '♧',
                MOLE_WORM_REDHEAD => '♣',
                _ => '❧',
            });
        }
        if self.hill_at(point) > 0 {
            return Some('△');
        }
        if self.heave_at(point) >= MOLE_SIGN_FRESH {
            return Some('∿');
        }
        match self.tunnel_at(point) {
            7..=9 => Some('═'),
            4..=6 => Some('─'),
            1..=3 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (the mole and its nest do; runs
    /// and heave do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.mole_at(point).is_some()
            || self.is_nest(point)
            || self.is_larder(point)
    }

    /// Glyph colour at a cell: velvet brown for
    /// the mole, turned-earth browns below.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.mole_at(point).is_some() {
            return Some((120, 92, 78));
        }
        if self.is_nest(point) {
            return Some((165, 125, 85));
        }
        if self.is_larder(point) {
            return Some((215, 150, 150));
        }
        if self.flood_at(point) >= 4
            && self.tunnel_at(point) > 0
        {
            return Some((90, 140, 210));
        }
        if self.hill_at(point) > 0 {
            return Some((185, 145, 100));
        }
        if self.is_ground(point) {
            return Some((130, 195, 110));
        }
        if self.heave_at(point) >= MOLE_SIGN_FRESH {
            return Some((205, 170, 125));
        }
        if self.tunnel_at(point) >= MOLE_RUN_MIN {
            return Some((170, 140, 110));
        }
        if self.tunnel_at(point) > 0 {
            return Some((150, 125, 100));
        }
        None
    }

    /// Web/screenshot wash: hills, heave,
    /// tunnels, and flood over the board.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.mole_at(point).is_some() {
            return Some(((120, 92, 78), 0.55));
        }
        if self.is_nest(point) {
            return Some(((165, 125, 85), 0.45));
        }
        if self.is_larder(point) {
            return Some(((215, 150, 150), 0.4));
        }
        if self.flood_at(point) >= 4
            && self.tunnel_at(point) > 0
        {
            return Some(((90, 140, 210), 0.4));
        }
        let hill = self.hill_at(point);
        if hill > 0 {
            return Some((
                (185, 145, 100),
                f32::from(hill).mul_add(0.03, 0.12),
            ));
        }
        if self.is_ground(point) {
            return Some(((130, 195, 110), 0.28));
        }
        let heave = self.heave_at(point);
        if heave >= MOLE_SIGN_FRESH {
            return Some((
                (205, 170, 125),
                f32::from(heave).mul_add(0.015, 0.05),
            ));
        }
        let depth = self.tunnel_at(point);
        if depth >= MOLE_RUN_MIN {
            return Some((
                (170, 140, 110),
                f32::from(depth).mul_add(0.02, 0.04),
            ));
        }
        if depth > 0 {
            return Some(((150, 125, 100), 0.1));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (resident, mate, pups, juveniles) =
            self.family_counts();
        format!(
            "⛏ {} · family {}R {}M {}P {}J out {} · nest ({},{}) larder ({},{}) grounds {}/{} ({} lob {} brand {} red) · larder {} stored {} escaped {} drowned {} · condition {} hunger {} tunnels {} runs {} heave {} hills {} flooded {} head-heave {} deep {} · dug {} raised {} caught {} stored {} meals {} eaten {} dives {} alarms {} · sign {}/{} follow {} tour {:b} · shifts {} litters {} dispersals {} [9]",
            self.state.tag(),
            resident,
            mate,
            pups,
            juveniles,
            self.out,
            self.nest.x,
            self.nest.y,
            self.larder.x,
            self.larder.y,
            self.tour_mask.count_ones(),
            self.grounds.len(),
            self.grounds_of_kind(MOLE_WORM_LOB),
            self.grounds_of_kind(MOLE_WORM_BRANDLING),
            self.grounds_of_kind(MOLE_WORM_REDHEAD),
            self.worms.len(),
            self.stores(),
            self.worms_in(WormState::Escaped),
            self.worms_in(WormState::Drowned),
            self.condition,
            self.hunger,
            self.tunnel_cells(),
            self.run_cells(),
            self.heave_cells(),
            self.hill_cells(),
            self.flooded_cells(),
            self.head_heave,
            u8::from(self.working_deep),
            self.dug_cells,
            self.hills_raised,
            self.caught,
            self.stored,
            self.larder_meals,
            self.eaten,
            self.dives,
            self.alarms,
            self.sign_ticks,
            MOLE_SIGN_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.shifts,
            self.litters,
            self.dispersals,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.haul_witnesses >= 1 {
            "Larder Keeper"
        } else if self.haul_witnesses >= 1 {
            "Haul Witness"
        } else if self.hill_witnesses >= 1 {
            "Hill Witness"
        } else if self.deep_witnesses >= 1 {
            "Deep-Dive Listener"
        } else if self.sign_reads >= 1 {
            "Heave Reader"
        } else if self.run_follows >= 2 {
            "Run Follower"
        } else if self.hills_raised >= 10 {
            "Hill Watcher"
        } else {
            "Soil Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "⛏ Mole: {} shift(s), {} tunnel cell(s) dug (peak {}), {} molehill(s) raised, {} worm(s) caught, {} stored (peak {} in larder), {} larder meal(s), {} eaten, {} escaped, {} drowned, {} run cell(s) collapsed, {} pup play(s), {} litter(s), {} dispersal(s), {} deep dive(s), {} scatter(s), condition {}, {} hill witnessing(s) +{} pts, {} haul witnessing(s) +{} pts, {} deep-dive witnessing(s) +{} pts, {} heave reading(s) +{} pts, {} run(s) followed +{} pts, {} ground tour(s) +{} pts, peak {} out — {}",
            self.shifts,
            self.dug_cells,
            self.peak_tunnels,
            self.hills_raised,
            self.caught,
            self.stored,
            self.peak_larder,
            self.larder_meals,
            self.eaten,
            self.escaped,
            self.drowned,
            self.collapsed,
            self.pup_plays,
            self.litters,
            self.dispersals,
            self.dives,
            self.alarms,
            self.condition,
            self.hill_witnesses,
            self.hill_points,
            self.haul_witnesses,
            self.haul_points,
            self.deep_witnesses,
            self.deep_points,
            self.sign_reads,
            self.sign_points,
            self.run_follows,
            self.run_points,
            self.tours,
            self.tour_points,
            self.peak_out,
            self.rank(),
        )]
    }
}

/// One cell toward `target`, alternating axes
/// by parity so runs read as animal paths.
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
    /// mole fields if they are stale.
    pub fn ensure_mole(&mut self) {
        self.ensure_squirrel();
        self.mole.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the mole marks (`9`), with audio,
    /// narration, and chat confirmation like
    /// every view verb.
    pub fn toggle_mole_view(&mut self) -> bool {
        self.ensure_mole();
        let view = self.mole.toggle_view();
        self.emit_audio(AudioEvent::Mole {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Mole,
            if view {
                format!(
                    "Mole view on: the mole is {}, {} out, {} worms stored alive in the larder, nest at ({}, {}) with {} feeding grounds; witness a molehill and a larder haul quietly, read fresh heave, follow the main runs, and tour the feeding grounds in one shift",
                    self.mole.state.name(),
                    self.mole.out,
                    self.mole.stores(),
                    self.mole.nest.x,
                    self.mole.nest.y,
                    self.mole.grounds.len(),
                )
            } else {
                "Mole view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Mole: tunnel marks {} (9 toggles; witness hill/haul, read heave, tour the grounds).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Mole tick (see `mole.rs`): the digger
    /// under the final flora, flame, terrain,
    /// frost, and water of the tick, diving
    /// deep from fox and owl, after the
    /// squirrel and before the Chronicle.
    /// Turned soil aerates the flora.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_mole(&mut self) {
        if self.state != GameState::Playing
            || !MoleEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_mole();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Predators the deep dive answers:
        // foxes and owls working the surface.
        let mut predators: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        predators.extend(self.owl.population.iter().map(|owl| owl.pos));
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let fields = MoleFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
        };
        let events = self.mole.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            fields,
        );
        // Molehill spoil aerates the turf:
        // density up where soil was turned.
        let aerated: Vec<Point> =
            std::mem::take(&mut self.mole.pending_aeration);
        for pos in aerated {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = (*cell).saturating_add(2).min(9);
            }
        }
        for event in events {
            match event {
                MoleEvent::Founded { pups, juveniles } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "A mole founded its nest chamber in raised moist ground: one resident, {pups} pups, {juveniles} juveniles; main runs reach the feeding grounds"
                        ),
                    );
                },
                MoleEvent::Shift { out } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 0,
                        detail: u8::try_from(out.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "⛏ THE MOLE DIGS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "The mole is out in the runs: {out} out so far; quiet company may witness a molehill"
                        ),
                    );
                },
                MoleEvent::Caught { caught, kind } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 0,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Caught a {} in the feeding run ({caught} caught this run)",
                            mole_worm_name(kind)
                        ),
                    );
                },
                MoleEvent::Stored { stored, kind } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Bitten and stored alive: a {} in the larder; {stored} worm(s) kept",
                            mole_worm_name(kind)
                        ),
                    );
                },
                MoleEvent::HaulWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛏ WITNESSED A HAUL +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Witnessed the mole haul a live worm home from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                MoleEvent::Hill { hills } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "A molehill erupted on the meadow ({hills} raised this run); turned soil aerates the turf"
                        ),
                    );
                },
                MoleEvent::HillWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛏ MOLEHILL ERUPTS +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Witnessed a molehill erupt from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                MoleEvent::LarderMeal { meals, left } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Ate a stored worm in the nest ({meals} larder meal(s), {left} left alive)"
                        ),
                    );
                },
                MoleEvent::Escaped { escaped } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "A lightly bitten worm wriggled free of the larder ({escaped} escaped this run)"
                        ),
                    );
                },
                MoleEvent::Drowned { drowned } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Floodwater reached the larder and drowned its stores ({drowned} drowned this run)"
                        ),
                    );
                },
                MoleEvent::Flooded { collapsed } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "⛏ LOW RUNS FLOOD".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Rain flooded the low runs; {collapsed} shallow tunnel(s) collapsed"
                        ),
                    );
                },
                MoleEvent::PupsEmerged { pups } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "{pups} pup(s) in the nest chamber this spring"
                        ),
                    );
                },
                MoleEvent::Dispersed { dispersals } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Juveniles dispersed over the surface to dig fortresses of their own ({dispersals} dispersal(s) this run)"
                        ),
                    );
                },
                MoleEvent::DeepDive { dives } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 7,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "⛏ DRIVEN DEEP".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "A predator worked the heave lines: the mole dove deep and the ridge stilled ({dives} dive(s) this run)"
                        ),
                    );
                },
                MoleEvent::DeepWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛏ SAW IT DIVE DEEP +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Saw the heave still as the mole dove deep: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                MoleEvent::Scattered { alarms } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "⛏ SCATTERED DEEP".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "The family scattered deep; the runs resume when it is quiet ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                MoleEvent::SignRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛏ FRESH HEAVE +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Stood on a fresh heave ridge and read the digger's line: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                MoleEvent::RunFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Mole {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛏ RAN THE MAIN RUN +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Followed a main run over the mole's tunnels: {cells} cells, +{points} points ({total} run(s) this run)"
                        ),
                    );
                },
                MoleEvent::GroundTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Mole {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛏ GROUNDS COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "Toured every feeding ground in one shift: the round is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                MoleEvent::Returned { shifts } => {
                    self.emit_audio(AudioEvent::Mole {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mole,
                        format!(
                            "The mole ran home underground to rest: {shifts} shift(s) this run"
                        ),
                    );
                },
            }
        }
    }
}
