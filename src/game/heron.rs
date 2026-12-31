//! Heron Engine: the shallows finally have
//! a statue, and the statue a spear.
//!
//! Playtest evidence (2027-01-01, headless
//! autopilot): the board was full of resident
//! fauna — beaver, bat, otter, wolf, lynx,
//! bear, squirrel, mole, crane, weasel, boar,
//! and ant all working their grounds — but
//! "heron" appeared in no engine. Nothing
//! stood statue-still in the shallows for
//! long minutes and then struck faster than
//! the eye; nothing kept a stick nest in a
//! waterside tree, whitewashed the ground
//! below it, and flew heavy slow lanes
//! between the heronry and its feeding
//! stations; the fish and frogs had otters
//! and weather to fear, but no grey patience
//! overhead. The waterside hunter was
//! missing.
//!
//! The Heron Engine gives the shallows that
//! hunter:
//!
//! * **A nest tree and its stations.** A
//!   resident grey heron keeps a stick nest
//!   in a tall waterside tree and a roost
//!   nearby, and works six feeding stations
//!   — shallow marsh, reed edge, pond margin,
//!   stream riffle, flooded meadow, and frog
//!   pond — one of each kind, scored from the
//!   board's actual water depth, flora, ice,
//!   the Otter Engine's real fish field, and
//!   the Frog Engine's real population.
//!   Patience (the stillness a standing heron
//!   lays on a cell), strike ripples, feather
//!   sign, whitewash under the nest,
//!   fish-shadow disturbance, and worn flight
//!   lanes are real per-cell fields decaying
//!   at different rates; rain washes ripples
//!   and whitewash away.
//! * **The statue is the engine.** The heron
//!   flies slow heavy lanes to a station,
//!   then stands motionless — neck coiled,
//!   patience pooling — taking one slow step
//!   now and then, until the neck uncoils in
//!   a strike. A catch draws down the real
//!   fish field or takes a real frog; a miss
//!   scatters the fish-shadow and the station
//!   goes quiet. Dawn and dusk are the
//!   feeding peaks; midday is preening at the
//!   roost; storm and gale send it to shelter
//!   (rain it feeds through, hunched). Winter
//!   ice closes stations one by one and the
//!   bird leans on whatever open water is
//!   left. A fox or wolf near nest or station,
//!   flame at the nest tree, or a sprinting
//!   snake flushes it into slow heavy flight.
//! * **The year is the heronry's.** Spring
//!   brings the mate, the courtship stretch
//!   display, and stick-carrying nest
//!   building; summer is chick-feeding
//!   flights from the stations to the nest;
//!   autumn the fledglings disperse and the
//!   mate leaves; winter the resident stands
//!   alone over the last open water. Quiet
//!   company in the watch ring witnesses the
//!   strike catch, the courtship stretch, and
//!   the chick feeding; standing on fresh
//!   feather or whitewash sign reads it;
//!   following a worn flight lane pays by
//!   span; and touring every station in one
//!   outing latches the round.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same heronry, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Feeding stations on the heron's round.
pub const HERON_STATIONS: u32 = 6;
/// Threat distance from nest or bird that
/// flushes the heron into flight.
pub const HERON_ALARM_RADIUS: u32 = 4;
/// Ticks a flushed heron stays alarmed.
pub const HERON_ALARM_TICKS: u32 = 140;
/// Ticks between alarm announcements.
pub const HERON_ALARM_COOLDOWN: u32 = 900;
/// Watch ring: beyond flushing, within sight.
pub const HERON_WATCH_MIN: u32 = 3;
pub const HERON_WATCH_MAX: u32 = 10;
/// Points witnessing a strike catch pays.
pub const HERON_STRIKE_POINTS: u32 = 15;
/// Points witnessing the courtship stretch.
pub const HERON_COURTSHIP_POINTS: u32 = 14;
/// Points witnessing a chick feeding pays.
pub const HERON_FEEDING_POINTS: u32 = 12;
/// Fresh sign ticks reading takes.
pub const HERON_SIGN_TICKS: u32 = 25;
/// Points standing on fresh sign pays.
pub const HERON_SIGN_POINTS: u32 = 8;
/// Sign strength that counts as fresh.
pub const HERON_SIGN_FRESH: u8 = 6;
/// Ticks until a verb can be kept again.
pub const HERON_WITNESS_COOLDOWN: u32 = 600;
/// Lane wear that counts as a worn lane.
pub const HERON_LANE_MIN: u8 = 4;
/// Lane cells a followed lane must span.
pub const HERON_LANE_FOLLOW_MIN: u32 = 8;
/// Points completing the stations tour.
pub const HERON_TOUR_POINTS: u32 = 14;
/// How far from the nest stations reach.
pub const HERON_TERRITORY_RADIUS: u32 = 34;
/// Ticks of statue-still waiting before a
/// strike (the patience pool).
pub const HERON_STALK_TICKS: u32 = 90;
/// Ticks between slow steps in the shallows.
pub const HERON_STEP_EVERY: u32 = 18;
/// Ticks between heavy flight steps.
pub const HERON_FLIGHT_EVERY: u32 = 2;
/// Nest integrity that counts as sound.
pub const HERON_NEST_SOUND: u32 = 85;
/// Ice thickness that closes a station.
pub const HERON_ICE_CLOSES: u8 = 3;
/// Station kinds, one of each on the round.
pub const HERON_STATION_MARSH: u8 = 0;
pub const HERON_STATION_REED: u8 = 1;
pub const HERON_STATION_POND: u8 = 2;
pub const HERON_STATION_RIFFLE: u8 = 3;
pub const HERON_STATION_MEADOW: u8 = 4;
pub const HERON_STATION_FROG: u8 = 5;

/// What the heronry is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HeronEngineState {
    /// No heronry founded yet.
    #[default]
    Searching,
    /// Statue-still in the shallows.
    Stalking,
    /// On a slow heavy flight lane.
    Flying,
    /// Courtship stretch at the nest.
    Courting,
    /// Carrying sticks to the nest.
    NestBuilding,
    /// Feeding chicks at the nest.
    FeedingChicks,
    /// Preening at the roost.
    Preening,
    /// Roosting, neck folded.
    Roosting,
    /// Sheltering from storm or gale.
    Sheltering,
    /// Flushed and alarmed.
    Alarmed,
    /// Winter-lean over the last open water.
    Lean,
}

impl HeronEngineState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a nest tree",
            Self::Stalking => "statue-still in the shallows",
            Self::Flying => "on a slow heavy flight lane",
            Self::Courting => "stretching in courtship at the nest",
            Self::NestBuilding => "carrying sticks to the nest",
            Self::FeedingChicks => "feeding chicks at the nest",
            Self::Preening => "preening at the roost",
            Self::Roosting => "roosting, neck folded",
            Self::Sheltering => "sheltering from the weather",
            Self::Alarmed => "flushed and alarmed",
            Self::Lean => "lean over the last open water",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Stalking => "stalking",
            Self::Flying => "flying",
            Self::Courting => "courting",
            Self::NestBuilding => "nest-building",
            Self::FeedingChicks => "feeding chicks",
            Self::Preening => "preening",
            Self::Roosting => "roosting",
            Self::Sheltering => "sheltering",
            Self::Alarmed => "alarmed",
            Self::Lean => "lean",
        }
    }
}

/// A bird's place in the heronry.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HeronRole {
    /// The resident grey heron.
    #[default]
    Resident,
    /// Its mate, spring and summer only.
    Mate,
    /// A chick in the stick nest.
    Chick,
    /// A fledgling, autumn dispersal.
    Fledgling,
}

impl HeronRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Mate => "mate",
            Self::Chick => "chick",
            Self::Fledgling => "fledgling",
        }
    }
}

/// What one bird is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HeronMood {
    /// Folded at nest or roost.
    #[default]
    Roosting,
    /// Motionless, neck coiled, waiting.
    Statue,
    /// One slow step through the shallows.
    Stepping,
    /// The neck uncoiling.
    Striking,
    /// Slow heavy flight.
    Flying,
    /// Preening powder-down through feathers.
    Preening,
    /// The courtship stretch display.
    Courting,
    /// Carrying a stick home.
    CarryingStick,
    /// Carrying a fish or frog home.
    CarryingPrey,
    /// Regurgitating for the chicks.
    Feeding,
    /// In the nest, waiting to be fed.
    InNest,
    /// Sheltering from storm or gale.
    Sheltering,
    /// Flushed, alarm-calling.
    Alarmed,
    /// Dispersing to a territory of its own.
    Dispersing,
}

/// One bird: where it is, its role, and
/// whether it is out on the board at all.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Heron {
    pub role: HeronRole,
    pub mood: HeronMood,
    pub pos: Point,
    /// On the board right now.
    pub present: bool,
    /// Carrying prey or a stick home.
    pub carrying: bool,
    /// Station this bird is working.
    pub station: u8,
    /// Ticks left in the current bout.
    pub busy_ticks: u32,
    /// Trips picked this run (hash salt).
    pub picks: u32,
}

impl Default for Heron {
    fn default() -> Self {
        Self {
            role: HeronRole::Resident,
            mood: HeronMood::Roosting,
            pos: Point::default(),
            present: false,
            carrying: false,
            station: 0,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one heron tick reads.
/// All slices are row-major board cells;
/// short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeronFields<'a> {
    /// Flora density per cell (reeds, nest tree).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (riffle, meadow).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (the shallows).
    pub depth: &'a [u8],
    /// Fish density per cell, from the Otter
    /// Engine's actual fish field (0..=255):
    /// what the strike draws down.
    pub fish: &'a [u8],
    /// Frogs per cell, counted from the Frog
    /// Engine's actual population: the frog
    /// pond the heron hunts.
    pub frogs: &'a [u8],
    /// Soil moisture per cell, from the Mole
    /// Engine: flooded meadow stays damp.
    pub moisture: &'a [u8],
}

impl HeronFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.fish.get(idx).copied().unwrap_or(0),
            self.frogs.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(4),
        )
    }

    /// Nest-tree quality of a cell: tall cover
    /// on dry ground near the water's edge —
    /// thick flora to hold a stick nest, no
    /// standing water under the trunk, flame
    /// and thick ice hold no heronry.
    fn nest_score(&self, idx: usize) -> u32 {
        let (flora, flame, level, ice, depth, ..) = self.at(idx);
        if flame > 0 || depth >= 2 || ice >= 4 {
            return 0;
        }
        let tall = u32::from(flora) * 16;
        let dry = u32::from(depth == 0) * 30;
        let raised = 36u32
            .saturating_sub(u32::from(level.abs_diff(6)) * 4);
        tall + dry + raised
    }

    /// Feeding quality of a cell for a station
    /// kind. The marsh wants ankle-deep water
    /// in cover, the reed edge thick flora
    /// standing in water, the pond margin
    /// deeper water with real fish under it,
    /// the riffle shallow water over high
    /// ground, the flooded meadow damp low
    /// ground barely awash, and the frog pond
    /// real frogs.
    fn station_score(&self, idx: usize, kind: u8) -> u32 {
        let (flora, flame, level, ice, depth, fish, frogs, moisture) =
            self.at(idx);
        if flame > 0 || ice >= 4 {
            return 0;
        }
        match kind {
            HERON_STATION_MARSH => {
                u32::from(depth == 1) * 90
                    + u32::from(flora) * 9
                    + u32::from(fish) / 4
            },
            HERON_STATION_REED => {
                u32::from(flora) * 15
                    + u32::from(depth >= 1) * 55
            },
            HERON_STATION_POND => {
                u32::from(depth >= 2) * 70
                    + u32::from(depth == 1) * 35
                    + u32::from(fish) / 2
            },
            HERON_STATION_RIFFLE => {
                u32::from(depth == 1) * 70
                    + u32::from(level) * 9
                    + u32::from(fish) / 5
            },
            HERON_STATION_MEADOW => {
                let low = 40u32
                    .saturating_sub(u32::from(level) * 4);
                u32::from(depth == 1) * 55
                    + u32::from(moisture) * 7
                    + low
                    + u32::from(flora) * 4
            },
            _ => {
                // Frog pond: real frogs first.
                u32::from(frogs) * 34
                    + u32::from(depth >= 1) * 45
                    + u32::from(flora) * 6
            },
        }
    }
}

/// Whether the heron feeds in this weather.
///
/// Storm and gale ground it — slow heavy
/// wings are no match for either — but rain
/// it hunches through and feeds, and winter
/// only narrows the round to open water.
#[must_use]
pub const fn heron_feeds(front: Front, _season: Season) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Activity permille by sun phase and season:
/// a dawn-and-dusk hunter, statue-still at
/// first and last light, preening through
/// midday, roosting at night, and lean but
/// still hunting through winter.
#[must_use]
pub const fn heron_activity(phase: SunPhase, season: Season) -> u32 {
    let base = match phase {
        SunPhase::Dawn | SunPhase::Dusk => 1000,
        SunPhase::Day => 450,
        SunPhase::Night => 120,
    };
    match season {
        Season::Spring | Season::Summer => base,
        Season::Autumn => base * 7 / 8,
        Season::Winter => base * 3 / 5,
    }
}

/// Name of a feeding station kind.
#[must_use]
pub const fn heron_station_name(kind: u8) -> &'static str {
    match kind {
        HERON_STATION_MARSH => "shallow marsh",
        HERON_STATION_REED => "reed edge",
        HERON_STATION_POND => "pond margin",
        HERON_STATION_RIFFLE => "stream riffle",
        HERON_STATION_MEADOW => "flooded meadow",
        _ => "frog pond",
    }
}

/// What a strike takes at a station kind.
#[must_use]
pub const fn heron_prey_name(kind: u8) -> &'static str {
    match kind {
        HERON_STATION_FROG => "frog",
        HERON_STATION_MEADOW => "vole",
        HERON_STATION_REED => "stickleback",
        _ => "fish",
    }
}

/// Points for following a worn flight lane:
/// span, plus deepest wear trusted, capped
/// so one lane cannot outpay a level.
#[must_use]
pub const fn heron_lane_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Heronry shape for a seed and season:
/// (chicks in the nest, mate present as 0/1,
/// fledglings dispersing, stick demand).
///
/// Spring pairs and builds, summer feeds a
/// nestful, autumn disperses the young,
/// winter the resident stands alone.
#[must_use]
pub const fn heron_family(
    seed: u64,
    season: Season,
) -> (u32, u32, u32, u32) {
    let chicks = 2 + (hash(seed, 613) % 3) as u32;
    match season {
        Season::Spring => (0, 1, 0, 12),
        Season::Summer => (chicks, 1, 0, 2),
        Season::Autumn => (0, 0, chicks, 0),
        Season::Winter => (0, 0, 0, 0),
    }
}

/// Strike success permille for one uncoiling.
///
/// Station stock and pooled patience help, a
/// scattered station hurts; the frog pond
/// pays best in summer, the riffle whenever
/// the water runs, and winter strikes are
/// leaner at the ice edge.
#[must_use]
pub const fn heron_strike_chance(
    kind: u8,
    stock: u32,
    season: Season,
) -> u32 {
    let base = match kind {
        HERON_STATION_FROG => {
            if matches!(season, Season::Summer) {
                620
            } else {
                440
            }
        },
        HERON_STATION_POND => 560,
        HERON_STATION_MARSH => 540,
        HERON_STATION_RIFFLE => 520,
        HERON_STATION_REED => 500,
        _ => 460,
    };
    let stocked = if stock > 80 { 80 } else { stock };
    let winter = if matches!(season, Season::Winter) {
        90
    } else {
        0
    };
    let chance = base + stocked * 2;
    let chance = chance.saturating_sub(winter);
    if chance > 940 { 940 } else { chance }
}

/// Patience a tick of stillness pools at a
/// station: dawn and dusk pool fastest, the
/// fish come to the statue.
#[must_use]
pub const fn heron_patience_rate(
    phase: SunPhase,
    season: Season,
    front: Front,
) -> u32 {
    if !heron_feeds(front, season) {
        return 0;
    }
    match phase {
        SunPhase::Dawn | SunPhase::Dusk => 3,
        SunPhase::Day => 2,
        SunPhase::Night => 1,
    }
}

/// The eight cells around a centre, for
/// chicks in the nest and roost perches.
const HERON_RING: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the
/// heronry's only dice: same ground, same
/// nest tree, same stations, same strike luck.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the heron engine wants
/// announced or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeronEvent {
    /// The heronry claimed its nest tree.
    Founded { stations: u32 },
    /// The mate arrived for spring.
    MateArrived { chicks: u32 },
    /// Courtship stretch at the nest.
    Courtship { displays: u32 },
    /// The nest was rebuilt sound.
    NestBuilt { integrity: u32 },
    /// Chicks hatched in the stick nest.
    Hatched { chicks: u32 },
    /// A strike caught (fish or frog).
    StrikeCaught { catches: u64 },
    /// A strike missed and scattered the fish.
    StrikeMissed { misses: u64 },
    /// Chicks were fed at the nest.
    ChicksFed { feedings: u64 },
    /// Fledglings dispersed in autumn.
    Dispersed { fledglings: u32 },
    /// Winter ice closed the round down.
    IceClosed { open: u32 },
    /// Flushed: slow heavy flight, alarm call.
    Alarm { alarms: u32 },
    /// Weather sent the heron to shelter.
    Sheltered { shelters: u32 },
    /// Quiet company witnessed a strike catch.
    StrikeWitness { points: u32, total: u32 },
    /// Quiet company witnessed the stretch.
    CourtshipWitness { points: u32, total: u32 },
    /// Quiet company witnessed chick feeding.
    FeedingWitness { points: u32, total: u32 },
    /// Standing on fresh sign, read.
    SignRead { points: u32, total: u32 },
    /// A worn flight lane followed and paid.
    LaneFollowed { points: u32, cells: u32, total: u32 },
    /// Every station toured in one outing.
    StationTour { points: u32, total: u32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/hidden/flying/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct HeronEngine {
    /// Heron marks visible (F6 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the heronry has been founded.
    pub founded: bool,
    /// The stick-nest tree cell.
    pub nest: Point,
    /// The roost perch cell.
    pub roost: Point,
    /// Feeding stations, one of each kind.
    pub stations: Vec<Point>,
    /// Station kind each station favours.
    pub station_kinds: Vec<u8>,
    /// Stock left at each station.
    pub station_stock: Vec<u32>,
    /// The birds: resident, mate, chicks.
    pub birds: Vec<Heron>,
    /// Patience/stillness 0..=9 per cell.
    pub patience: Vec<u8>,
    /// Strike ripple 0..=9 per cell.
    pub ripple: Vec<u8>,
    /// Feather sign 0..=9 per cell.
    pub feather: Vec<u8>,
    /// Whitewash 0..=9 per cell, under nest.
    pub whitewash: Vec<u8>,
    /// Fish-shadow disturbance 0..=9 per cell.
    pub shadow: Vec<u8>,
    /// Flight-lane wear 0..=9 per cell.
    pub lane: Vec<u8>,
    /// Catch cells whose fish draw the game
    /// layer has not yet applied to the Otter
    /// Engine's fish field.
    pub pending_fish_dip: Vec<Point>,
    /// Catch cells whose frog the game layer
    /// has not yet taken from the Frog
    /// Engine's population.
    pub pending_frog_catch: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The heronry's state as of last tick.
    pub state: HeronEngineState,
    /// Birds out on the board last tick.
    pub present: u32,
    /// Chicks in the nest this season.
    pub chicks: u32,
    /// Stations open (not ice-closed).
    pub open_stations: u32,
    /// Resident condition 0..=100.
    pub condition: u32,
    /// Nest stick integrity 0..=100.
    pub nest_integrity: u32,
    /// Sticks carried home this spring.
    pub sticks: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// The nest cell; the heronry's centre.
    pub center: Point,
    /// Whether the resident is folded away.
    pub hidden: bool,
    /// Whether a bird is in flight.
    pub flying: bool,
    /// Alarm level 0..=100 while flushed.
    pub alarm_level: u32,
    /// Fresh sign strength on the head cell.
    pub head_sign: u8,
    /// Fresh sign ticks kept standing.
    pub sign_ticks: u32,
    /// Lane cells spanned by the current
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Stations visited this outing.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub flights: u64,
    pub stalks: u64,
    pub strikes: u64,
    pub catches: u64,
    pub fish_catches: u64,
    pub frog_catches: u64,
    pub misses: u64,
    pub feedings: u64,
    pub courtships: u32,
    pub stick_trips: u64,
    pub dispersals: u32,
    pub alarms: u32,
    pub shelters: u32,
    pub ice_closures: u32,
    pub peak_present: u32,
    pub strike_witnesses: u32,
    pub strike_points: u32,
    pub courtship_witnesses: u32,
    pub courtship_points: u32,
    pub feeding_witnesses: u32,
    pub feeding_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub lane_follows: u32,
    pub lane_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_season: Option<Season>,
    season_ticks: u32,
    alarm_timer: u32,
    alarm_point: Point,
    witness_cooldown: u32,
    courtship_cooldown: u32,
    feeding_cooldown: u32,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    shelter_cooldown: u32,
    catch_cooldown: u32,
    courtship_timer: u32,
    last_catch_tick: u64,
    last_feeding_tick: u64,
    ice_mark: u32,
}

impl Default for HeronEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            nest: Point::default(),
            roost: Point::default(),
            stations: Vec::new(),
            station_kinds: Vec::new(),
            station_stock: Vec::new(),
            birds: Vec::new(),
            patience: Vec::new(),
            ripple: Vec::new(),
            feather: Vec::new(),
            whitewash: Vec::new(),
            shadow: Vec::new(),
            lane: Vec::new(),
            pending_fish_dip: Vec::new(),
            pending_frog_catch: Vec::new(),
            generated: false,
            head: Point::default(),
            state: HeronEngineState::Searching,
            present: 0,
            chicks: 0,
            open_stations: 0,
            condition: 65,
            nest_integrity: 80,
            sticks: 0,
            season: Season::Spring,
            center: Point::default(),
            hidden: true,
            flying: false,
            alarm_level: 0,
            head_sign: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            flights: 0,
            stalks: 0,
            strikes: 0,
            catches: 0,
            fish_catches: 0,
            frog_catches: 0,
            misses: 0,
            feedings: 0,
            courtships: 0,
            stick_trips: 0,
            dispersals: 0,
            alarms: 0,
            shelters: 0,
            ice_closures: 0,
            peak_present: 0,
            strike_witnesses: 0,
            strike_points: 0,
            courtship_witnesses: 0,
            courtship_points: 0,
            feeding_witnesses: 0,
            feeding_points: 0,
            sign_reads: 0,
            sign_points: 0,
            lane_follows: 0,
            lane_points: 0,
            tours: 0,
            tour_points: 0,
            toggles: 0,
            prev_head: None,
            prev_season: None,
            season_ticks: 0,
            alarm_timer: 0,
            alarm_point: Point::default(),
            witness_cooldown: 0,
            courtship_cooldown: 0,
            feeding_cooldown: 0,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            shelter_cooldown: 0,
            catch_cooldown: 0,
            courtship_timer: 0,
            last_catch_tick: 0,
            last_feeding_tick: 0,
            ice_mark: 6,
        }
    }
}

impl HeronEngine {
    /// Modes where the shallows are a shared
    /// arena (same set as the other landscape
    /// engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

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
        if point.x < self.width && point.y < self.height {
            Some(
                usize::from(point.y) * usize::from(self.width)
                    + usize::from(point.x),
            )
        } else {
            None
        }
    }

    fn point_at(&self, idx: usize) -> Point {
        let width = usize::from(self.width.max(1));
        Point {
            x: u16::try_from(idx % width).unwrap_or(0),
            y: u16::try_from(idx / width).unwrap_or(0),
        }
    }

    fn size_fields(&mut self) {
        let cells = self.cells();
        for field in [
            &mut self.patience,
            &mut self.ripple,
            &mut self.feather,
            &mut self.whitewash,
            &mut self.shadow,
            &mut self.lane,
        ] {
            field.clear();
            field.resize(cells, 0);
        }
        self.generated = cells > 0;
    }

    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed != seed
            || self.width != width
            || self.height != height
        {
            self.reset(seed, width, height);
        }
        if !self.generated {
            self.size_fields();
        }
    }

    #[must_use]
    pub const fn is_generated(&self) -> bool {
        self.generated
    }

    fn field_at(field: &[u8], idx: Option<usize>) -> u8 {
        idx.and_then(|i| field.get(i).copied()).unwrap_or(0)
    }

    #[must_use]
    pub fn patience_at(&self, point: Point) -> u8 {
        Self::field_at(&self.patience, self.index(point))
    }

    #[must_use]
    pub fn ripple_at(&self, point: Point) -> u8 {
        Self::field_at(&self.ripple, self.index(point))
    }

    #[must_use]
    pub fn feather_at(&self, point: Point) -> u8 {
        Self::field_at(&self.feather, self.index(point))
    }

    #[must_use]
    pub fn whitewash_at(&self, point: Point) -> u8 {
        Self::field_at(&self.whitewash, self.index(point))
    }

    #[must_use]
    pub fn shadow_at(&self, point: Point) -> u8 {
        Self::field_at(&self.shadow, self.index(point))
    }

    #[must_use]
    pub fn lane_at(&self, point: Point) -> u8 {
        Self::field_at(&self.lane, self.index(point))
    }

    /// Fresh sign at a cell: feather or
    /// whitewash, whichever reads stronger.
    #[must_use]
    pub fn sign_at(&self, point: Point) -> u8 {
        self.feather_at(point).max(self.whitewash_at(point))
    }

    #[must_use]
    pub fn is_nest(&self, point: Point) -> bool {
        self.founded && point == self.nest
    }

    #[must_use]
    pub fn is_roost(&self, point: Point) -> bool {
        self.founded && point == self.roost
    }

    #[must_use]
    pub fn is_station(&self, point: Point) -> bool {
        self.stations.contains(&point)
    }

    #[must_use]
    pub fn station_kind_at(&self, point: Point) -> Option<u8> {
        self.stations
            .iter()
            .position(|&station| station == point)
            .and_then(|i| self.station_kinds.get(i).copied())
    }

    #[must_use]
    pub fn stations_of_kind(&self, kind: u8) -> u32 {
        let mut count = 0u32;
        for &station_kind in &self.station_kinds {
            if station_kind == kind {
                count += 1;
            }
        }
        count
    }

    /// The role of a bird out at a cell.
    #[must_use]
    pub fn bird_at(&self, point: Point) -> Option<HeronRole> {
        self.birds
            .iter()
            .find(|bird| bird.present && bird.pos == point)
            .map(|bird| bird.role)
    }

    /// Whether a bird is carrying prey or a
    /// stick at a cell.
    #[must_use]
    pub fn carrying_at(&self, point: Point) -> bool {
        self.birds.iter().any(|bird| {
            bird.present && bird.carrying && bird.pos == point
        })
    }

    /// The resident's cell, if founded.
    #[must_use]
    pub fn resident_pos(&self) -> Point {
        self.birds.first().map_or(self.nest, |bird| bird.pos)
    }

    /// Bird counts by role, out on the board:
    /// (resident, mate, chicks, fledglings).
    #[must_use]
    pub fn bird_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0u32, 0u32, 0u32, 0u32);
        for bird in &self.birds {
            if !bird.present {
                continue;
            }
            match bird.role {
                HeronRole::Resident => counts.0 += 1,
                HeronRole::Mate => counts.1 += 1,
                HeronRole::Chick => counts.2 += 1,
                HeronRole::Fledgling => counts.3 += 1,
            }
        }
        counts
    }

    fn count_cells(field: &[u8], min: u8) -> u32 {
        u32::try_from(field.iter().filter(|&&v| v >= min).count())
            .unwrap_or(u32::MAX)
    }

    #[must_use]
    pub fn patience_cells(&self) -> u32 {
        Self::count_cells(&self.patience, 1)
    }

    #[must_use]
    pub fn ripple_cells(&self) -> u32 {
        Self::count_cells(&self.ripple, 1)
    }

    #[must_use]
    pub fn feather_cells(&self) -> u32 {
        Self::count_cells(&self.feather, 1)
    }

    #[must_use]
    pub fn whitewash_cells(&self) -> u32 {
        Self::count_cells(&self.whitewash, 1)
    }

    #[must_use]
    pub fn shadow_cells(&self) -> u32 {
        Self::count_cells(&self.shadow, 1)
    }

    #[must_use]
    pub fn lane_cells(&self) -> u32 {
        Self::count_cells(&self.lane, HERON_LANE_MIN)
    }

    /// Paint fresh sign on a cell (the sign
    /// verb's staging hook).
    pub fn set_sign(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.feather.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    /// Paint worn lane on a cell (the follow
    /// verb's staging hook).
    pub fn set_lane(&mut self, point: Point, strength: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.lane.get_mut(idx)
        {
            *cell = strength.min(9);
        }
    }

    fn clamp_interior(&self, x: i32, y: i32) -> Point {
        let max_x = i32::from(self.width.saturating_sub(2)).max(1);
        let max_y = i32::from(self.height.saturating_sub(2)).max(1);
        Point {
            x: u16::try_from(x.clamp(1, max_x)).unwrap_or(1),
            y: u16::try_from(y.clamp(1, max_y)).unwrap_or(1),
        }
    }

    fn paint(field: &mut [u8], idx: usize, strength: u8) {
        if let Some(cell) = field.get_mut(idx) {
            *cell = (*cell).max(strength.min(9));
        }
    }

    /// Paint one field by code: 0 patience,
    /// 1 ripple, 2 feather, 3 whitewash,
    /// 4 shadow, 5 lane.
    fn paint_at(&mut self, which: u8, point: Point, strength: u8) {
        let Some(idx) = self.index(point) else {
            return;
        };
        let field = match which {
            0 => &mut self.patience,
            1 => &mut self.ripple,
            2 => &mut self.feather,
            3 => &mut self.whitewash,
            4 => &mut self.shadow,
            _ => &mut self.lane,
        };
        Self::paint(field, idx, strength);
    }

    fn paint_disc(
        &mut self,
        which: u8,
        center: Point,
        radius: i32,
        strength: u8,
    ) {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs() + dy.abs() > radius {
                    continue;
                }
                let point = self.clamp_interior(
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                let fall = u8::try_from(
                    (dx.abs() + dy.abs()).unsigned_abs(),
                )
                .unwrap_or(9);
                self.paint_at(
                    which,
                    point,
                    strength.saturating_sub(fall),
                );
            }
        }
    }

    /// Drive a worn flight lane between two
    /// cells: an L-shaped lane the heavy wings
    /// have beaten into the air's memory.
    fn drive_lane(&mut self, from: Point, to: Point, strength: u8) {
        let mut x = i32::from(from.x);
        let mut y = i32::from(from.y);
        let tx = i32::from(to.x);
        let ty = i32::from(to.y);
        loop {
            let point = self.clamp_interior(x, y);
            self.paint_at(5, point, strength);
            if x == tx && y == ty {
                break;
            }
            if x == tx {
                y += (ty - y).signum();
            } else {
                x += (tx - x).signum();
            }
        }
    }

    /// Best interior cell by a score closure,
    /// with hash jitter, a minimum distance
    /// from `avoid`, and a reach cap from
    /// `near` when one is given.
    fn best_site(
        &self,
        salt: usize,
        avoid: &[Point],
        min_dist: u32,
        near: Option<Point>,
        score: impl Fn(usize) -> u32,
    ) -> Point {
        let mut best = self.clamp_interior(
            i32::from(self.width) / 2,
            i32::from(self.height) / 2,
        );
        let mut best_score = 0u64;
        for idx in 0..self.cells() {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            if avoid
                .iter()
                .any(|&other| manhattan(point, other) < min_dist)
            {
                continue;
            }
            if let Some(anchor) = near
                && manhattan(point, anchor) > HERON_TERRITORY_RADIUS
            {
                continue;
            }
            let base = u64::from(score(idx));
            if base == 0 {
                continue;
            }
            let jitter = hash(self.seed, salt * 4099 + idx) % 37;
            let total = base * 64 + jitter;
            if total > best_score {
                best_score = total;
                best = point;
            }
        }
        best
    }

    /// Found the heronry: nest tree on tall
    /// waterside cover, a roost nearby, one
    /// station of each kind within reach,
    /// worn flight lanes driven between them,
    /// whitewash under the nest, feather sign
    /// at the roost, and the birds mustered.
    fn found(&mut self, season: Season, fields: HeronFields<'_>) {
        self.nest = self.best_site(1, &[], 0, None, |idx| {
            fields.nest_score(idx)
        });
        self.center = self.nest;
        self.roost = self.best_site(
            2,
            &[self.nest],
            3,
            Some(self.nest),
            |idx| fields.nest_score(idx),
        );
        self.stations.clear();
        self.station_kinds.clear();
        self.station_stock.clear();
        for kind in 0..6u8 {
            let mut avoid = vec![self.nest, self.roost];
            avoid.extend(self.stations.iter().copied());
            let station = self.best_site(
                10 + usize::from(kind),
                &avoid,
                4,
                Some(self.nest),
                |idx| fields.station_score(idx, kind),
            );
            self.stations.push(station);
            self.station_kinds.push(kind);
            let stock = 60
                + u32::try_from(
                    hash(self.seed, 500 + usize::from(kind)) % 40,
                )
                .unwrap_or(0);
            self.station_stock.push(stock);
        }
        for &station in &self.stations.clone() {
            self.drive_lane(self.nest, station, 6);
        }
        self.drive_lane(self.nest, self.roost, 5);
        self.paint_disc(3, self.nest, 2, 9);
        self.paint_at(3, self.nest, 9);
        self.paint_disc(2, self.roost, 1, 7);
        let (chicks, _, _, _) = heron_family(self.seed, season);
        self.chicks = chicks;
        self.build_birds(season);
        self.founded = true;
        self.prev_season = Some(season);
        self.season = season;
    }

    /// Muster the birds for a season: the
    /// resident always, the mate in spring
    /// and summer, chicks in the summer nest,
    /// fledglings ready to disperse in autumn.
    fn build_birds(&mut self, season: Season) {
        let (chicks, mate, fledglings, _) =
            heron_family(self.seed, season);
        self.birds.clear();
        self.birds.push(Heron {
            role: HeronRole::Resident,
            mood: HeronMood::Roosting,
            pos: self.nest,
            present: true,
            ..Heron::default()
        });
        if mate > 0 {
            self.birds.push(Heron {
                role: HeronRole::Mate,
                mood: HeronMood::Roosting,
                pos: self.ring_pos(1, 1),
                present: true,
                picks: 1,
                ..Heron::default()
            });
        }
        for i in 0..chicks.max(fledglings) {
            let fledgling = fledglings > 0;
            self.birds.push(Heron {
                role: if fledgling {
                    HeronRole::Fledgling
                } else {
                    HeronRole::Chick
                },
                mood: if fledgling {
                    HeronMood::Roosting
                } else {
                    HeronMood::InNest
                },
                pos: self.ring_pos(
                    i32::try_from(i).unwrap_or(0) + 2,
                    1,
                ),
                present: true,
                picks: i + 2,
                ..Heron::default()
            });
        }
    }

    fn ring_pos(&self, i: i32, radius: i32) -> Point {
        let (dx, dy) = HERON_RING[usize::try_from(i.rem_euclid(8)).unwrap_or(0)];
        self.clamp_interior(
            i32::from(self.nest.x) + dx * radius,
            i32::from(self.nest.y) + dy * radius,
        )
    }

    /// One greedy step toward a target,
    /// preferring the longer axis, salted so
    /// birds do not march in lockstep.
    fn step_toward(from: Point, to: Point, salt: usize) -> Point {
        if from == to {
            return from;
        }
        let dx = i32::from(to.x) - i32::from(from.x);
        let dy = i32::from(to.y) - i32::from(from.y);
        let horizontal = match dx.abs().cmp(&dy.abs()) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => {
                hash(salt as u64, 77).is_multiple_of(2)
            },
        };
        if horizontal && dx != 0 {
            Point {
                x: u16::try_from(i32::from(from.x) + dx.signum())
                    .unwrap_or(from.x),
                y: from.y,
            }
        } else if dy != 0 {
            Point {
                x: from.x,
                y: u16::try_from(i32::from(from.y) + dy.signum())
                    .unwrap_or(from.y),
            }
        } else {
            from
        }
    }

    fn present_count(&self) -> u32 {
        u32::try_from(
            self.birds.iter().filter(|bird| bird.present).count(),
        )
        .unwrap_or(u32::MAX)
    }

    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<HeronEvent>,
    ) {
        self.season_ticks = 0;
        let (chicks, _, fledglings, _) =
            heron_family(self.seed, season);
        match season {
            Season::Spring => {
                self.chicks = 0;
                self.sticks = 0;
                self.nest_integrity =
                    self.nest_integrity.min(70);
                self.build_birds(season);
                events.push(HeronEvent::MateArrived {
                    chicks: heron_family(self.seed, Season::Summer).0,
                });
            },
            Season::Summer => {
                self.chicks = chicks;
                self.build_birds(season);
                events.push(HeronEvent::Hatched { chicks });
            },
            Season::Autumn => {
                self.chicks = 0;
                self.build_birds(season);
                if fledglings > 0 {
                    self.dispersals =
                        self.dispersals.saturating_add(fledglings);
                    events.push(HeronEvent::Dispersed {
                        fledglings,
                    });
                }
            },
            Season::Winter => {
                self.chicks = 0;
                self.build_birds(season);
                self.ice_mark = 6;
            },
        }
    }

    fn decay_fields(&mut self, front: Front) {
        let tick = self.ticks;
        let wash = matches!(
            front,
            Front::Rain | Front::Storm | Front::Gale
        );
        // Ripples die first; rain kills them
        // outright and washes whitewash.
        if wash || tick.is_multiple_of(2) {
            let amount = if wash { 3 } else { 1 };
            for cell in &mut self.ripple {
                *cell = cell.saturating_sub(amount);
            }
        }
        if wash && tick.is_multiple_of(4) {
            for cell in &mut self.whitewash {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(3) {
            for cell in &mut self.patience {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(6) {
            for cell in &mut self.shadow {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(36) {
            for cell in &mut self.feather {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(48) {
            for cell in &mut self.whitewash {
                *cell = cell.saturating_sub(1);
            }
            // The nest is re-whitewashed as fast
            // as weather washes it.
            let nest = self.nest;
            self.paint_disc(3, nest, 2, 8);
            self.paint_at(3, nest, 9);
        }
        if tick.is_multiple_of(72) {
            for cell in &mut self.lane {
                *cell = cell.saturating_sub(1);
            }
        }
    }

    fn in_watch_ring(&self, head: Point, sprinting: bool) -> bool {
        if sprinting {
            return false;
        }
        let dist = manhattan(head, self.resident_pos());
        (HERON_WATCH_MIN..=HERON_WATCH_MAX).contains(&dist)
    }

    /// One heronry tick. `threats` are fox and
    /// wolf positions out on the board; the
    /// sprinting head counts as a threat too.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: head, weather, threats, fields"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        intensity: u8,
        threats: &[Point],
        fields: HeronFields<'_>,
    ) -> Vec<HeronEvent> {
        let mut events = Vec::new();
        if !self.generated {
            self.size_fields();
            if !self.generated {
                return events;
            }
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.season = season;
        self.season_ticks = self.season_ticks.saturating_add(1);
        for cooldown in [
            &mut self.witness_cooldown,
            &mut self.courtship_cooldown,
            &mut self.feeding_cooldown,
            &mut self.sign_cooldown,
            &mut self.alarm_cooldown,
            &mut self.shelter_cooldown,
            &mut self.catch_cooldown,
        ] {
            *cooldown = cooldown.saturating_sub(1);
        }
        if !self.founded {
            self.found(season, fields);
            events.push(HeronEvent::Founded {
                stations: u32::try_from(self.stations.len())
                    .unwrap_or(0),
            });
        }
        if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, &mut events);
        }
        // Winter ice closes stations one by one.
        let open = self
            .stations
            .iter()
            .filter(|&&station| {
                self.index(station).is_some_and(|idx| {
                    fields.ice.get(idx).copied().unwrap_or(0)
                        < HERON_ICE_CLOSES
                })
            })
            .count();
        self.open_stations =
            u32::try_from(open).unwrap_or(0);
        if matches!(season, Season::Winter)
            && self.open_stations < self.ice_mark
        {
            self.ice_mark = self.open_stations;
            self.ice_closures =
                self.ice_closures.saturating_add(1);
            events.push(HeronEvent::IceClosed {
                open: self.open_stations,
            });
        }
        self.decay_fields(front);
        self.answer_threats(head, sprinting, threats, fields, &mut events);
        self.weather_work(season, front, intensity, &mut events);
        self.bird_work(phase, season, front, fields, &mut events);
        self.stores_work(season, &mut events);
        self.player_verbs(head, sprinting, &mut events);
        self.state = self.derive_state(phase, season, front);
        self.present = self.present_count();
        self.peak_present = self.peak_present.max(self.present);
        self.flying = self.birds.iter().any(|bird| {
            bird.present && bird.mood == HeronMood::Flying
        });
        self.hidden = !self
            .birds
            .first()
            .is_some_and(|bird| bird.present);
        self.center = self.nest;
        self.head_sign = self.sign_at(head);
        self.prev_head = Some(head);
        events
    }

    fn derive_state(
        &self,
        phase: SunPhase,
        season: Season,
        front: Front,
    ) -> HeronEngineState {
        if !self.founded {
            return HeronEngineState::Searching;
        }
        if self.alarm_timer > 0 {
            return HeronEngineState::Alarmed;
        }
        if !heron_feeds(front, season) {
            return HeronEngineState::Sheltering;
        }
        let mood = self
            .birds
            .first()
            .map_or(HeronMood::Roosting, |bird| bird.mood);
        let mate_courting = self.birds.iter().any(|bird| {
            bird.present && bird.mood == HeronMood::Courting
        });
        if mate_courting
            || mood == HeronMood::Courting
        {
            return HeronEngineState::Courting;
        }
        match mood {
            HeronMood::Feeding => HeronEngineState::FeedingChicks,
            HeronMood::CarryingStick => {
                HeronEngineState::NestBuilding
            },
            HeronMood::Flying | HeronMood::CarryingPrey => {
                HeronEngineState::Flying
            },
            HeronMood::Statue
            | HeronMood::Stepping
            | HeronMood::Striking => HeronEngineState::Stalking,
            HeronMood::Preening => HeronEngineState::Preening,
            HeronMood::Sheltering => HeronEngineState::Sheltering,
            HeronMood::Alarmed => HeronEngineState::Alarmed,
            _ => {
                if matches!(season, Season::Winter)
                    && self.open_stations <= 2
                {
                    HeronEngineState::Lean
                } else if matches!(phase, SunPhase::Day) {
                    HeronEngineState::Preening
                } else {
                    HeronEngineState::Roosting
                }
            },
        }
    }

    fn answer_threats(
        &mut self,
        head: Point,
        sprinting: bool,
        threats: &[Point],
        fields: HeronFields<'_>,
        events: &mut Vec<HeronEvent>,
    ) {
        if self.alarm_timer > 0 {
            self.alarm_timer -= 1;
            self.alarm_level = (self.alarm_timer * 100
                / HERON_ALARM_TICKS)
                .min(100);
        } else {
            self.alarm_level = 0;
        }
        let resident = self.resident_pos();
        let mut threat_point = None;
        for &threat in threats {
            if manhattan(threat, self.nest) <= HERON_ALARM_RADIUS
                || manhattan(threat, resident)
                    <= HERON_ALARM_RADIUS
            {
                threat_point = Some(threat);
                break;
            }
        }
        if threat_point.is_none()
            && sprinting
            && (manhattan(head, self.nest) <= HERON_ALARM_RADIUS
                || manhattan(head, resident) <= HERON_ALARM_RADIUS)
        {
            threat_point = Some(head);
        }
        // Flame at the nest tree flushes it too.
        if threat_point.is_none()
            && self.index(self.nest).is_some_and(|idx| {
                fields.flame.get(idx).copied().unwrap_or(0) > 0
            })
        {
            threat_point = Some(self.nest);
        }
        let Some(point) = threat_point else {
            return;
        };
        // One flush per cooldown: a loitering
        // fox must not keep the heron airborne
        // forever.
        if self.alarm_cooldown > 0 {
            return;
        }
        self.alarm_point = point;
        self.alarm_timer = HERON_ALARM_TICKS;
        self.alarm_level = 100;
        self.alarm_cooldown = HERON_ALARM_COOLDOWN;
        self.alarms = self.alarms.saturating_add(1);
        // Flush: resident and mate take to the
        // roost on slow heavy wings, dropping
        // whatever they carried.
        let roost = self.roost;
        for bird in &mut self.birds {
            if matches!(
                bird.role,
                HeronRole::Resident | HeronRole::Mate
            ) && bird.present
            {
                bird.mood = HeronMood::Alarmed;
                bird.carrying = false;
                bird.busy_ticks = 0;
                if bird.pos == roost {
                    bird.pos = self.nest;
                }
            }
        }
        self.paint_disc(2, resident, 1, 8);
        events.push(HeronEvent::Alarm {
            alarms: self.alarms,
        });
    }

    fn weather_work(
        &mut self,
        season: Season,
        front: Front,
        intensity: u8,
        events: &mut Vec<HeronEvent>,
    ) {
        // Storm tears at the stick nest; gale
        // worries it.
        let tear_every = match front {
            Front::Storm => 30,
            Front::Gale => 60,
            _ => 0,
        };
        if tear_every > 0
            && self.ticks.is_multiple_of(tear_every)
            && self.nest_integrity > 35
        {
            let tear = if intensity >= 3 { 2 } else { 1 };
            self.nest_integrity =
                self.nest_integrity.saturating_sub(tear).max(35);
        }
        if !heron_feeds(front, season)
            && self.shelter_cooldown == 0
        {
            self.shelter_cooldown = HERON_ALARM_COOLDOWN;
            self.shelters = self.shelters.saturating_add(1);
            events.push(HeronEvent::Sheltered {
                shelters: self.shelters,
            });
        }
    }

    fn station_open(
        &self,
        idx: usize,
        fields: HeronFields<'_>,
    ) -> bool {
        self.stations.get(idx).is_some_and(|&station| {
            self.index(station).is_some_and(|cell| {
                fields.ice.get(cell).copied().unwrap_or(0)
                    < HERON_ICE_CLOSES
            })
        })
    }

    /// Next open station on the round from
    /// `from`, skipping ice-closed and
    /// worked-out ones.
    fn next_station(
        &self,
        from: usize,
        fields: HeronFields<'_>,
    ) -> Option<usize> {
        let len = self.stations.len();
        if len == 0 {
            return None;
        }
        for step in 1..=len {
            let idx = (from + step) % len;
            if self.station_open(idx, fields)
                && self.station_stock.get(idx).copied().unwrap_or(0)
                    > 0
            {
                return Some(idx);
            }
        }
        // All worked out or frozen: any open.
        (0..len).find(|&idx| self.station_open(idx, fields))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "every bird's tick in one place"
    )]
    fn bird_work(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        fields: HeronFields<'_>,
        events: &mut Vec<HeronEvent>,
    ) {
        let activity = heron_activity(phase, season);
        let feeds = heron_feeds(front, season);
        let nest = self.nest;
        let roost = self.roost;
        let tick = usize::try_from(self.ticks).unwrap_or(0);
        // Courtship display window: spring dawn
        // and dusk, in bouts.
        self.courtship_timer =
            self.courtship_timer.saturating_sub(1);
        let courting_now = matches!(season, Season::Spring)
            && matches!(phase, SunPhase::Dawn | SunPhase::Dusk)
            && feeds
            && self.alarm_timer == 0;
        if courting_now && self.courtship_timer == 0 {
            self.courtship_timer = 240;
            // Display bouts fill the first half
            // of the timer; between bouts the
            // pair carries sticks.
            self.courtships = self.courtships.saturating_add(1);
            events.push(HeronEvent::Courtship {
                displays: self.courtships,
            });
        }
        let next_for: Vec<Option<usize>> = (0..6)
            .map(|from| self.next_station(from, fields))
            .collect();
        let display_now = courting_now && self.courtship_timer > 120;
        let mut paints: Vec<(u8, Point, u8)> = Vec::new();
        let mut strike: Option<usize> = None;
        let mut fed = false;
        let mut stick_home = false;
        for (index, bird) in self.birds.iter_mut().enumerate() {
            if !bird.present {
                continue;
            }
            match bird.role {
                HeronRole::Chick => {
                    bird.mood = HeronMood::InNest;
                    if tick.is_multiple_of(90) {
                        paints.push((2, bird.pos, 6));
                        paints.push((3, bird.pos, 7));
                    }
                },
                HeronRole::Fledgling => {
                    // Disperse: heavy young wings
                    // toward the board's edge, then
                    // gone to a territory of its own.
                    bird.mood = HeronMood::Dispersing;
                    let corner = Point {
                        x: if bird.pos.x < self.width / 2 {
                            1
                        } else {
                            self.width.saturating_sub(2)
                        },
                        y: 1,
                    };
                    if tick.is_multiple_of(
                        usize::try_from(HERON_FLIGHT_EVERY)
                            .unwrap_or(2),
                    ) {
                        bird.pos = Self::step_toward(
                            bird.pos, corner, index,
                        );
                        paints.push((5, bird.pos, 5));
                    }
                    if manhattan(bird.pos, nest) > 20
                        || bird.pos == corner
                    {
                        bird.present = false;
                    }
                },
                HeronRole::Mate => {
                    if self.alarm_timer > 0 {
                        bird.mood = HeronMood::Alarmed;
                        if tick.is_multiple_of(2) {
                            bird.pos = Self::step_toward(
                                bird.pos, roost, index,
                            );
                        }
                    } else if !feeds {
                        bird.mood = HeronMood::Sheltering;
                        if tick.is_multiple_of(2) {
                            bird.pos = Self::step_toward(
                                bird.pos, roost, index,
                            );
                        }
                    } else if display_now {
                        bird.mood = HeronMood::Courting;
                        bird.pos = nest;
                        bird.carrying = false;
                    } else if matches!(season, Season::Spring) {
                        // Stick-carrying: roost woods
                        // to nest and back.
                        if bird.carrying {
                            bird.mood = HeronMood::CarryingStick;
                            if tick.is_multiple_of(2) {
                                bird.pos = Self::step_toward(
                                    bird.pos, nest, index,
                                );
                                paints.push((5, bird.pos, 5));
                            }
                            if bird.pos == nest {
                                bird.carrying = false;
                                stick_home = true;
                            }
                        } else {
                            bird.mood = HeronMood::Flying;
                            if tick.is_multiple_of(2) {
                                bird.pos = Self::step_toward(
                                    bird.pos, roost, index,
                                );
                                paints.push((5, bird.pos, 5));
                            }
                            if bird.pos == roost {
                                bird.carrying = true;
                            }
                        }
                    } else {
                        // Summer: on the nest with
                        // the chicks, preening.
                        bird.mood = HeronMood::Preening;
                        bird.pos = nest;
                    }
                },
                HeronRole::Resident => {
                    if self.alarm_timer > 0 {
                        bird.mood = HeronMood::Alarmed;
                        if tick.is_multiple_of(2) {
                            bird.pos = Self::step_toward(
                                bird.pos, roost, index,
                            );
                            paints.push((5, bird.pos, 6));
                        }
                        continue;
                    }
                    if !feeds {
                        bird.mood = HeronMood::Sheltering;
                        bird.carrying = false;
                        if tick.is_multiple_of(2) {
                            bird.pos = Self::step_toward(
                                bird.pos, roost, index,
                            );
                        }
                        continue;
                    }
                    match bird.mood {
                        HeronMood::Flying
                        | HeronMood::CarryingPrey
                        | HeronMood::CarryingStick => {
                            let target = if bird.carrying {
                                nest
                            } else {
                                self.stations
                                    .get(usize::from(bird.station))
                                    .copied()
                                    .unwrap_or(nest)
                            };
                            if tick.is_multiple_of(
                                usize::try_from(
                                    HERON_FLIGHT_EVERY,
                                )
                                .unwrap_or(2),
                            ) {
                                bird.pos = Self::step_toward(
                                    bird.pos, target, index,
                                );
                                paints.push((5, bird.pos, 6));
                            }
                            if bird.pos == target {
                                if bird.carrying
                                    && matches!(
                                        season,
                                        Season::Spring
                                    )
                                {
                                    bird.carrying = false;
                                    stick_home = true;
                                    bird.mood = HeronMood::Roosting;
                                    bird.busy_ticks = 20;
                                } else if bird.carrying {
                                    bird.mood = HeronMood::Feeding;
                                    bird.busy_ticks = 30;
                                } else {
                                    bird.mood = HeronMood::Statue;
                                    bird.busy_ticks =
                                        HERON_STALK_TICKS;
                                    self.stalks = self
                                        .stalks
                                        .saturating_add(1);
                                }
                            }
                        },
                        HeronMood::Statue
                        | HeronMood::Stepping => {
                            bird.busy_ticks =
                                bird.busy_ticks.saturating_sub(1);
                            // Patience pools where the
                            // statue stands.
                            paints.push((0, bird.pos, 7));
                            if tick.is_multiple_of(
                                usize::try_from(
                                    HERON_STEP_EVERY,
                                )
                                .unwrap_or(18),
                            ) {
                                // One slow step, neck
                                // still coiled.
                                bird.mood = HeronMood::Stepping;
                                let station = self
                                    .stations
                                    .get(usize::from(
                                        bird.station,
                                    ))
                                    .copied()
                                    .unwrap_or(nest);
                                let (dx, dy) = HERON_RING
                                    [(tick / 18 + index) % 8];
                                let want = Point {
                                    x: u16::try_from(
                                        (i32::from(station.x)
                                            + dx)
                                            .max(1),
                                    )
                                    .unwrap_or(station.x),
                                    y: u16::try_from(
                                        (i32::from(station.y)
                                            + dy)
                                            .max(1),
                                    )
                                    .unwrap_or(station.y),
                                };
                                bird.pos = Self::step_toward(
                                    bird.pos, want, index,
                                );
                            } else {
                                bird.mood = HeronMood::Statue;
                            }
                            if bird.busy_ticks == 0 {
                                bird.mood = HeronMood::Striking;
                                strike = Some(index);
                            }
                        },
                        HeronMood::Feeding => {
                            bird.busy_ticks =
                                bird.busy_ticks.saturating_sub(1);
                            paints.push((3, bird.pos, 8));
                            if bird.busy_ticks == 0 {
                                bird.carrying = false;
                                fed = true;
                                bird.mood = HeronMood::Roosting;
                                bird.busy_ticks = 15;
                            }
                        },
                        _ => {
                            // Roosting / preening /
                            // courting at the nest:
                            // wait out the bout, then
                            // choose the next move.
                            if display_now {
                                bird.mood = HeronMood::Courting;
                                bird.pos = nest;
                                continue;
                            }
                            bird.busy_ticks =
                                bird.busy_ticks.saturating_sub(1);
                            if bird.busy_ticks > 0 {
                                continue;
                            }
                            if activity < 300 {
                                // Night: fold at roost.
                                bird.mood = HeronMood::Roosting;
                                if tick.is_multiple_of(2) {
                                    bird.pos =
                                        Self::step_toward(
                                            bird.pos, roost,
                                            index,
                                        );
                                }
                                bird.busy_ticks = 60;
                                continue;
                            }
                            if matches!(phase, SunPhase::Day)
                                && bird.pos != roost
                                && hash(
                                    self.seed ^ self.ticks,
                                    index * 13 + 5,
                                )
                                .is_multiple_of(3)
                            {
                                // Midday preen at roost.
                                bird.mood = HeronMood::Preening;
                                bird.pos = roost;
                                bird.busy_ticks = 90;
                                paints.push((2, roost, 7));
                                continue;
                            }
                            if matches!(season, Season::Spring)
                                && self.nest_integrity
                                    < HERON_NEST_SOUND
                                && hash(
                                    self.seed ^ self.ticks,
                                    index * 7 + 3,
                                )
                                .is_multiple_of(2)
                            {
                                // Fetch a stick.
                                bird.pos = roost;
                                bird.carrying = true;
                                bird.mood =
                                    HeronMood::CarryingStick;
                                self.flights = self
                                    .flights
                                    .saturating_add(1);
                                continue;
                            }
                            let from =
                                usize::from(bird.station);
                            if let Some(chosen) =
                                next_for.get(from).copied().flatten()
                            {
                                    bird.station = u8::try_from(
                                        chosen,
                                    )
                                    .unwrap_or(0);
                                    bird.mood = HeronMood::Flying;
                                    bird.picks = bird
                                        .picks
                                        .saturating_add(1);
                                    self.flights = self
                                        .flights
                                        .saturating_add(1);
                            } else {
                                    // Every station frozen:
                                    // lean at the roost.
                                    bird.mood =
                                        HeronMood::Roosting;
                                    bird.pos = roost;
                                    bird.busy_ticks = 120;
                            }
                        },
                    }
                },
            }
        }
        for (which, point, strength) in paints {
            self.paint_at(which, point, strength);
        }
        if stick_home {
            self.stick_trips = self.stick_trips.saturating_add(1);
            self.sticks = self.sticks.saturating_add(1);
            let before = self.nest_integrity;
            self.nest_integrity =
                (self.nest_integrity + 3).min(100);
            if before < HERON_NEST_SOUND
                && self.nest_integrity >= HERON_NEST_SOUND
            {
                events.push(HeronEvent::NestBuilt {
                    integrity: self.nest_integrity,
                });
            }
        }
        if fed {
            self.feedings = self.feedings.saturating_add(1);
            self.last_feeding_tick = self.ticks;
            events.push(HeronEvent::ChicksFed {
                feedings: self.feedings,
            });
        }
        if let Some(index) = strike {
            self.resolve_strike(index, season, events);
        }
    }

    /// The neck uncoils: catch draws down the
    /// real fish field or takes a real frog;
    /// a miss scatters the fish-shadow and
    /// the station goes quiet.
    fn resolve_strike(
        &mut self,
        index: usize,
        season: Season,
        events: &mut Vec<HeronEvent>,
    ) {
        let Some(bird) = self.birds.get(index).copied() else {
            return;
        };
        let station_idx = usize::from(bird.station)
            % self.stations.len().max(1);
        let kind = self
            .station_kinds
            .get(station_idx)
            .copied()
            .unwrap_or(0);
        let stock = self
            .station_stock
            .get(station_idx)
            .copied()
            .unwrap_or(0);
        let patience = self.patience_at(bird.pos);
        let chance = (heron_strike_chance(kind, stock, season)
            + u32::from(patience) * 6)
            .min(960);
        let luck = hash(
            self.seed ^ self.ticks.wrapping_mul(31),
            index * 17 + 3,
        ) % 1000;
        self.strikes = self.strikes.saturating_add(1);
        self.paint_disc(1, bird.pos, 1, 9);
        if stock > 0 && luck < u64::from(chance) {
            self.catches = self.catches.saturating_add(1);
            self.last_catch_tick = self.ticks;
            self.condition = (self.condition + 2).min(100);
            if let Some(cell) =
                self.station_stock.get_mut(station_idx)
            {
                *cell = cell.saturating_sub(6);
            }
            if kind == HERON_STATION_FROG {
                self.frog_catches =
                    self.frog_catches.saturating_add(1);
                self.pending_frog_catch.push(bird.pos);
            } else {
                self.fish_catches =
                    self.fish_catches.saturating_add(1);
                self.pending_fish_dip.push(bird.pos);
            }
            if let Some(bird) = self.birds.get_mut(index) {
                if self.chicks > 0 {
                    // Carry it home to the nest.
                    bird.carrying = true;
                    bird.mood = HeronMood::CarryingPrey;
                    self.flights =
                        self.flights.saturating_add(1);
                } else {
                    // Swallowed on the spot, head
                    // back, then statue again.
                    bird.carrying = false;
                    bird.mood = HeronMood::Statue;
                    bird.busy_ticks = HERON_STALK_TICKS / 2;
                }
            }
            if self.catch_cooldown == 0 {
                self.catch_cooldown = 300;
                events.push(HeronEvent::StrikeCaught {
                    catches: self.catches,
                });
            }
        } else {
            self.misses = self.misses.saturating_add(1);
            // Scattered fish: shadow everywhere,
            // station stock dips as they flee.
            self.paint_disc(4, bird.pos, 2, 9);
            if let Some(cell) =
                self.station_stock.get_mut(station_idx)
            {
                *cell = cell.saturating_sub(3);
            }
            if let Some(bird) = self.birds.get_mut(index) {
                bird.mood = HeronMood::Statue;
                bird.busy_ticks = HERON_STALK_TICKS;
            }
            if self.catch_cooldown == 0 {
                self.catch_cooldown = 300;
                events.push(HeronEvent::StrikeMissed {
                    misses: self.misses,
                });
            }
        }
    }

    /// Station regrowth and condition: the
    /// shallows refill at their own rates,
    /// and a winter with no open water leans
    /// the bird down.
    fn stores_work(
        &mut self,
        season: Season,
        _events: &mut Vec<HeronEvent>,
    ) {
        if self.ticks.is_multiple_of(30) {
            for (i, &kind) in self.station_kinds.iter().enumerate()
            {
                let regrow = match kind {
                    HERON_STATION_FROG => {
                        if matches!(
                            season,
                            Season::Spring | Season::Summer
                        ) {
                            3
                        } else {
                            1
                        }
                    },
                    HERON_STATION_POND | HERON_STATION_RIFFLE => 3,
                    HERON_STATION_MARSH => 2,
                    _ => {
                        if matches!(season, Season::Winter) {
                            1
                        } else {
                            2
                        }
                    },
                };
                if let Some(stock) = self.station_stock.get_mut(i) {
                    *stock = (*stock + regrow).min(140);
                }
            }
        }
        if self.ticks.is_multiple_of(60) {
            if matches!(season, Season::Winter)
                && self.open_stations == 0
            {
                self.condition = self.condition.saturating_sub(2);
            } else if self.catches > 0 && self.condition < 85 {
                self.condition += 1;
            }
        }
    }

    fn ring_of(head: Point, center: Point, sprinting: bool) -> bool {
        if sprinting {
            return false;
        }
        let dist = manhattan(head, center);
        (HERON_WATCH_MIN..=HERON_WATCH_MAX).contains(&dist)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "every witness/sign/lane/tour verb in one place"
    )]
    fn player_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<HeronEvent>,
    ) {
        // Strike catch witness: quiet company
        // near the resident just after a catch.
        if self.in_watch_ring(head, sprinting)
            && self.last_catch_tick > 0
            && self.ticks - self.last_catch_tick <= 12
            && self.witness_cooldown == 0
        {
            self.witness_cooldown = HERON_WITNESS_COOLDOWN;
            self.strike_witnesses =
                self.strike_witnesses.saturating_add(1);
            self.strike_points = self
                .strike_points
                .saturating_add(HERON_STRIKE_POINTS);
            events.push(HeronEvent::StrikeWitness {
                points: HERON_STRIKE_POINTS,
                total: self.strike_witnesses,
            });
        }
        // Courtship stretch witness at the nest.
        let courting = self.birds.iter().any(|bird| {
            bird.present && bird.mood == HeronMood::Courting
        });
        if Self::ring_of(head, self.nest, sprinting)
            && courting
            && self.courtship_cooldown == 0
        {
            self.courtship_cooldown = HERON_WITNESS_COOLDOWN;
            self.courtship_witnesses =
                self.courtship_witnesses.saturating_add(1);
            self.courtship_points = self
                .courtship_points
                .saturating_add(HERON_COURTSHIP_POINTS);
            events.push(HeronEvent::CourtshipWitness {
                points: HERON_COURTSHIP_POINTS,
                total: self.courtship_witnesses,
            });
        }
        // Chick feeding witness at the nest.
        if Self::ring_of(head, self.nest, sprinting)
            && self.last_feeding_tick > 0
            && self.ticks - self.last_feeding_tick <= 12
            && self.feeding_cooldown == 0
        {
            self.feeding_cooldown = HERON_WITNESS_COOLDOWN;
            self.feeding_witnesses =
                self.feeding_witnesses.saturating_add(1);
            self.feeding_points = self
                .feeding_points
                .saturating_add(HERON_FEEDING_POINTS);
            events.push(HeronEvent::FeedingWitness {
                points: HERON_FEEDING_POINTS,
                total: self.feeding_witnesses,
            });
        }
        // Tour: head at each station.
        for (i, &station) in self.stations.clone().iter().enumerate()
        {
            if manhattan(head, station) <= 1 {
                self.tour_mask |= 1u32 << i;
            }
        }
        let full = if self.stations.is_empty() {
            0
        } else {
            (1u32 << self.stations.len()) - 1
        };
        if full > 0 && self.tour_mask & full == full && !self.tour_done
        {
            self.tour_done = true;
            self.tours = self.tours.saturating_add(1);
            self.tour_points =
                self.tour_points.saturating_add(HERON_TOUR_POINTS);
            events.push(HeronEvent::StationTour {
                points: HERON_TOUR_POINTS,
                total: self.tours,
            });
        }
        // Sign: stand on fresh feather/whitewash.
        let sign = self.sign_at(head);
        if sign >= HERON_SIGN_FRESH && !sprinting {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= HERON_SIGN_TICKS
                && self.sign_cooldown == 0
            {
                self.sign_cooldown = HERON_WITNESS_COOLDOWN;
                self.sign_ticks = 0;
                self.sign_reads = self.sign_reads.saturating_add(1);
                self.sign_points =
                    self.sign_points.saturating_add(HERON_SIGN_POINTS);
                events.push(HeronEvent::SignRead {
                    points: HERON_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else {
            self.sign_ticks = self.sign_ticks.saturating_sub(2);
        }
        // Follow: run the worn flight lane.
        let lane = self.lane_at(head);
        let moved = self.prev_head.is_some_and(|prev| prev != head);
        if lane >= HERON_LANE_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
                self.follow_peak = self.follow_peak.max(lane);
            }
        } else {
            if self.follow_cells >= HERON_LANE_FOLLOW_MIN {
                let points = heron_lane_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                let cells = self.follow_cells;
                self.lane_follows =
                    self.lane_follows.saturating_add(1);
                self.lane_points =
                    self.lane_points.saturating_add(points);
                events.push(HeronEvent::LaneFollowed {
                    points,
                    cells,
                    total: self.lane_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
    }

    /// Terminal mark at a cell: the birds by
    /// role, nest, roost, stations, ripple,
    /// whitewash, feather, shadow, lane, and
    /// pooled patience.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.bird_at(point) {
            return Some(match role {
                HeronRole::Resident => {
                    if self.carrying_at(point) {
                        'Ĥ'
                    } else {
                        'H'
                    }
                },
                HeronRole::Mate => 'h',
                HeronRole::Chick => 'c',
                HeronRole::Fledgling => 'f',
            });
        }
        if self.is_nest(point) {
            return Some('Y');
        }
        if self.is_roost(point) {
            return Some('y');
        }
        if let Some(kind) = self.station_kind_at(point) {
            return Some(match kind {
                HERON_STATION_MARSH => 'ᵐ',
                HERON_STATION_REED => 'ʳ',
                HERON_STATION_POND => 'ᵖ',
                HERON_STATION_RIFFLE => 'ᶠ',
                HERON_STATION_MEADOW => 'ʷ',
                _ => 'ᵍ',
            });
        }
        if self.ripple_at(point) >= 5 {
            return Some('◎');
        }
        if self.whitewash_at(point) >= 5 {
            return Some('∴');
        }
        if self.feather_at(point) >= 5 {
            return Some(',');
        }
        if self.shadow_at(point) >= 5 {
            return Some('◌');
        }
        if self.lane_at(point) >= 6 {
            return Some('≡');
        }
        if self.patience_at(point) >= HERON_SIGN_FRESH {
            return Some(':');
        }
        None
    }

    /// Marks that read through cover: birds
    /// out, the nest, stations, strong ripple.
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.bird_at(point).is_some()
            || self.is_nest(point)
            || self.is_station(point)
            || self.ripple_at(point) >= 7
    }

    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(role) = self.bird_at(point) {
            return Some(match role {
                HeronRole::Resident => (165, 175, 190),
                HeronRole::Mate => (150, 162, 180),
                HeronRole::Chick => (195, 195, 185),
                HeronRole::Fledgling => (175, 180, 175),
            });
        }
        if self.is_nest(point) {
            return Some((140, 110, 75));
        }
        if self.is_station(point) {
            return Some((95, 150, 160));
        }
        if self.ripple_at(point) >= 5 {
            return Some((120, 190, 210));
        }
        if self.whitewash_at(point) >= 5 {
            return Some((225, 228, 220));
        }
        if self.feather_at(point) >= 5 {
            return Some((185, 190, 200));
        }
        if self.shadow_at(point) >= 5 {
            return Some((70, 95, 110));
        }
        if self.lane_at(point) >= 6 {
            return Some((150, 160, 175));
        }
        if self.patience_at(point) >= HERON_SIGN_FRESH {
            return Some((140, 165, 180));
        }
        None
    }

    /// Web/screenshot wash: nest, birds,
    /// ripple, whitewash, feather, shadow,
    /// lane, and patience over the board.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.is_nest(point) {
            return Some(((140, 110, 75), 0.55));
        }
        if self.bird_at(point).is_some() {
            return Some(((165, 175, 190), 0.65));
        }
        let ripple = self.ripple_at(point);
        if ripple >= 3 {
            return Some(((120, 190, 210), f32::from(ripple) * 0.05));
        }
        let whitewash = self.whitewash_at(point);
        if whitewash >= 3 {
            return Some((
                (225, 228, 220),
                f32::from(whitewash) * 0.045,
            ));
        }
        let feather = self.feather_at(point);
        if feather >= 3 {
            return Some(((185, 190, 200), f32::from(feather) * 0.04));
        }
        let shadow = self.shadow_at(point);
        if shadow >= 3 {
            return Some(((70, 95, 110), f32::from(shadow) * 0.045));
        }
        let lane = self.lane_at(point);
        if lane >= HERON_LANE_MIN {
            return Some(((150, 160, 175), f32::from(lane) * 0.035));
        }
        let patience = self.patience_at(point);
        if patience >= 4 {
            return Some((
                (140, 165, 180),
                f32::from(patience) * 0.03,
            ));
        }
        None
    }

    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.founded {
            return "🪶 heron: searching".to_string();
        }
        format!(
            "🪶 {} · catches {} (fish {} frog {}) · nest {}% · chicks {} · open {}/6",
            self.state.tag(),
            self.catches,
            self.fish_catches,
            self.frog_catches,
            self.nest_integrity,
            self.chicks,
            self.open_stations,
        )
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        let kept = self.strike_witnesses
            + self.courtship_witnesses
            + self.feeding_witnesses
            + self.sign_reads
            + self.lane_follows
            + self.tours;
        match kept {
            0 => "Marsh Stranger",
            1..=2 => "Sign Reader",
            3..=5 => "Shallows Watcher",
            6..=9 => "Lane Follower",
            _ => "Heronry Keeper",
        }
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if !self.founded {
            return vec!["🪶 Heron: no heronry founded yet".to_string()];
        }
        vec![
            format!(
                "🪶 Heron: {} — condition {}, chicks {}, open stations {}/6",
                self.state.name(),
                self.condition,
                self.chicks,
                self.open_stations,
            ),
            format!(
                "   nest ({}, {}) integrity {}% sticks {} · roost ({}, {})",
                self.nest.x,
                self.nest.y,
                self.nest_integrity,
                self.sticks,
                self.roost.x,
                self.roost.y,
            ),
            format!(
                "   stalks {} strikes {} catches {} (fish {} frog {}) misses {} · feedings {} courtships {} dispersals {}",
                self.stalks,
                self.strikes,
                self.catches,
                self.fish_catches,
                self.frog_catches,
                self.misses,
                self.feedings,
                self.courtships,
                self.dispersals,
            ),
            format!(
                "   flights {} alarms {} shelters {} ice closures {} · witnesses strike {} courtship {} feeding {} · sign {} lane {} tours {} · rank {}",
                self.flights,
                self.alarms,
                self.shelters,
                self.ice_closures,
                self.strike_witnesses,
                self.courtship_witnesses,
                self.feeding_witnesses,
                self.sign_reads,
                self.lane_follows,
                self.tours,
                self.rank(),
            ),
        ]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// heron fields if they are stale.
    pub fn ensure_heron(&mut self) {
        self.ensure_ant();
        self.heron.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the heron marks (F6), with audio,
    /// narration, and chat confirmation like
    /// every view verb.
    pub fn toggle_heron_view(&mut self) -> bool {
        self.ensure_heron();
        let view = self.heron.toggle_view();
        self.emit_audio(AudioEvent::Heron {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Heron,
            if view {
                format!(
                    "Heron view on: the heronry is {}, nest at ({}, {}) with {} feeding stations; witness the strike catch, the courtship stretch, and the chick feeding quietly, read fresh feather and whitewash sign, follow the worn flight lanes, and tour the stations in one outing",
                    self.heron.state.name(),
                    self.heron.nest.x,
                    self.heron.nest.y,
                    self.heron.stations.len(),
                )
            } else {
                "Heron view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Heron: heronry marks {} (F6 toggles; witness strike/courtship/feeding, read sign, tour the stations).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    fn heron_award(
        &mut self,
        head: Point,
        points: u32,
        detail: u8,
        label: String,
        narration: String,
    ) {
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.emit_audio(AudioEvent::Heron { moment: 2, detail });
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            label,
            crate::color::Color::Magenta,
        );
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Heron,
            narration,
        );
    }

    fn heron_note(
        &mut self,
        moment: u8,
        detail: u8,
        narration: String,
    ) {
        self.emit_audio(AudioEvent::Heron { moment, detail });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Heron,
            narration,
        );
    }

    /// Heron tick (see `heron.rs`): the
    /// heronry under the final flora, flame,
    /// terrain, frost, water, otter fish, and
    /// frog fields of the tick, wary of foxes
    /// and wolves at nest and station, after
    /// the ant and before the Chronicle.
    /// Catches draw down real otter fish and
    /// take real frogs.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_heron(&mut self) {
        if self.state != GameState::Playing
            || !HeronEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_heron();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Foxes and wolves at nest or station
        // flush the heron.
        let mut threats: Vec<Point> = self
            .fox
            .population
            .iter()
            .map(|fox| fox.pos)
            .collect();
        threats.extend(
            self.wolf.pack.iter().map(|wolf| wolf.pos),
        );
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let fish = self.otter.fish.clone();
        // Frogs per cell from the real
        // population, scaled to read as sign.
        let mut frogs =
            vec![0u8; usize::from(self.width) * usize::from(self.height)];
        for frog in &self.frog.population {
            let idx = usize::from(frog.pos.y)
                * usize::from(self.width)
                + usize::from(frog.pos.x);
            if let Some(cell) = frogs.get_mut(idx) {
                *cell = cell.saturating_add(3).min(9);
            }
        }
        let moisture = self.mole.moisture.clone();
        let fields = HeronFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            fish: &fish,
            frogs: &frogs,
            moisture: &moisture,
        };
        let events = self.heron.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &threats,
            fields,
        );
        // Catches draw down the fish the
        // otters actually see.
        let dips: Vec<Point> =
            std::mem::take(&mut self.heron.pending_fish_dip);
        for pos in dips {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.otter.fish.get_mut(idx) {
                *cell = cell.saturating_sub(40);
            }
        }
        // Frog-pond catches take a real frog
        // near the strike.
        let frog_catches: Vec<Point> =
            std::mem::take(&mut self.heron.pending_frog_catch);
        for pos in frog_catches {
            if let Some(idx) = self
                .frog
                .population
                .iter()
                .position(|frog| manhattan(frog.pos, pos) <= 2)
            {
                self.frog.population.remove(idx);
            }
        }
        for event in events {
            match event {
                HeronEvent::Founded { stations } => {
                    self.heron_note(
                        0,
                        4,
                        format!(
                            "A grey heron claimed a stick nest in a waterside tree and {stations} feeding stations on its flight lanes"
                        ),
                    );
                },
                HeronEvent::MateArrived { chicks } => {
                    self.heron_note(
                        1,
                        6,
                        format!(
                            "The mate arrived at the heronry for spring; {chicks} chicks are expected if the season holds"
                        ),
                    );
                },
                HeronEvent::Courtship { displays } => {
                    self.heron_note(
                        1,
                        8,
                        format!(
                            "The herons stretched in courtship at the nest, necks up and bills skyward ({displays} display(s) this run)"
                        ),
                    );
                },
                HeronEvent::NestBuilt { integrity } => {
                    self.heron_note(
                        1,
                        4,
                        format!(
                            "Stick by stick the nest was rebuilt sound at {integrity}%"
                        ),
                    );
                },
                HeronEvent::Hatched { chicks } => {
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 CHICKS HATCHED".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.heron_note(
                        2,
                        10,
                        format!(
                            "{chicks} chicks hatched in the stick nest, all bill and appetite"
                        ),
                    );
                },
                HeronEvent::StrikeCaught { catches } => {
                    self.heron_note(
                        2,
                        11,
                        format!(
                            "The statue struck: neck uncoiled, prey taken ({catches} catch(es) this run)"
                        ),
                    );
                },
                HeronEvent::StrikeMissed { misses } => {
                    self.heron_note(
                        0,
                        3,
                        format!(
                            "The strike missed and the fish-shadow scattered ({misses} miss(es) this run)"
                        ),
                    );
                },
                HeronEvent::ChicksFed { feedings } => {
                    self.heron_note(
                        1,
                        9,
                        format!(
                            "The chicks were fed at the nest ({feedings} feeding(s) this run)"
                        ),
                    );
                },
                HeronEvent::Dispersed { fledglings } => {
                    self.heron_note(
                        1,
                        7,
                        format!(
                            "{fledglings} fledgling(s) dispersed on heavy young wings to shallows of their own"
                        ),
                    );
                },
                HeronEvent::IceClosed { open } => {
                    self.heron_note(
                        0,
                        2,
                        format!(
                            "Winter ice closed the feeding round down to {open} open station(s)"
                        ),
                    );
                },
                HeronEvent::Alarm { alarms } => {
                    self.heron_note(
                        2,
                        12,
                        format!(
                            "The heron flushed with a harsh alarm call into slow heavy flight ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                HeronEvent::Sheltered { shelters } => {
                    self.heron_note(
                        0,
                        3,
                        format!(
                            "Storm grounded the heron at its roost ({shelters} sheltering(s) this run)"
                        ),
                    );
                },
                HeronEvent::StrikeWitness { points, total } => {
                    self.heron_award(
                        head,
                        points,
                        11,
                        format!("🪶 WITNESSED THE STRIKE +{points}"),
                        format!(
                            "Witnessed the statue strike and catch from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                HeronEvent::CourtshipWitness { points, total } => {
                    self.heron_award(
                        head,
                        points,
                        10,
                        format!("🪶 WITNESSED THE STRETCH +{points}"),
                        format!(
                            "Witnessed the courtship stretch at the nest: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                HeronEvent::FeedingWitness { points, total } => {
                    self.heron_award(
                        head,
                        points,
                        13,
                        format!("🪶 WITNESSED THE FEEDING +{points}"),
                        format!(
                            "Witnessed the chicks being fed at the nest: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                HeronEvent::SignRead { points, total } => {
                    self.heron_award(
                        head,
                        points,
                        6,
                        format!("🪶 READ THE SIGN +{points}"),
                        format!(
                            "Stood on fresh feather and whitewash sign and read the heronry: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                HeronEvent::LaneFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.heron_award(
                        head,
                        points,
                        7,
                        format!("🪶 FOLLOWED THE LANE +{points}"),
                        format!(
                            "Followed a worn flight lane for {cells} cells: +{points} points ({total} following(s) this run)"
                        ),
                    );
                },
                HeronEvent::StationTour { points, total } => {
                    self.heron_award(
                        head,
                        points,
                        14,
                        format!("🪶 STATIONS TOUR +{points}"),
                        format!(
                            "Toured every feeding station in one outing: +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
            }
        }
    }
}
