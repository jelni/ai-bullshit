//! Weasel Engine: the burrow finally has a
//! hunter small enough to enter it.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the board was full of working
//! animals — deer, fox, rabbit, badger, bat,
//! otter, wolf, lynx, bear, squirrel, mole,
//! and crane all working their grounds —
//! but "weasel" appeared zero times. Nothing
//! hunted inside the rabbit burrows, no coat
//! turned ermine-white for winter, no animal
//! moved in the bounding leap-pause-leap gait
//! or danced the frenzied war-dance, and no
//! scent-marked hunting circuit threaded the
//! stone walls and hedgerows. Every predator
//! was too big for the warren it watched.
//!
//! The Weasel Engine gives the land that
//! small mustelid:
//!
//! * **A den and a hunting circuit.** A
//!   resident weasel dens in a stone wall,
//!   hollow log, or old burrow on dry covered
//!   ground, with a larder niche beside it,
//!   and works six hunting grounds — rabbit
//!   warren, vole meadow, hedgerow, stone
//!   wall, marsh edge, and woodpile — scored
//!   from the actual rabbit population, flora,
//!   terrain, and water. Worn hunting runs
//!   connect den to grounds; run wear, scent
//!   marks, coat-sign hair, prey alarm, and
//!   snow tracks are real per-cell fields that
//!   rise and decay at different rates.
//! * **The coat is the season.** Brown in
//!   summer, white ermine in winter, moulting
//!   at the season turns. Camouflage is the
//!   match between coat whiteness and the
//!   snow/frost cover on the ground: a matched
//!   weasel hunts better and is seen later by
//!   fox, owl, and lynx; a mismatched one —
//!   white on bare earth, brown on snow —
//!   pays for it both ways.
//! * **Bounding, diving, dancing.** The
//!   weasel travels leap-pause-leap, dives
//!   into the warren and vanishes underground
//!   while rabbits bolt and thump, pounces on
//!   voles in the meadow, caches surplus kills
//!   in the larder when prey is plentiful, and
//!   after a kill (or in courtship) performs
//!   the war-dance: frenzied twisting leaps
//!   that mesmerise nearby prey. A mate joins
//!   in spring, kits are born in the den for
//!   summer, and autumn disperses them.
//!   Storm and gale send it to shelter;
//!   dawn and dusk are its hunting hours.
//! * **The verbs are witness, read, follow,
//!   tour.** Quiet company in the watch ring
//!   witnesses a burrow-dive kill, the
//!   war-dance, or the ermine in snow;
//!   standing on fresh scent sign reads the
//!   circuit; following a hunting run pays by
//!   span; touring every ground in one outing
//!   latches the round. Sprinting at the den,
//!   flame there, or a predator close scatters
//!   it to cover. Burrow dives bolt real
//!   rabbits in the Rabbit Engine.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same den, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Hunting grounds on the circuit.
pub const WEASEL_GROUNDS: u32 = 6;
/// Sprinting head distance that scatters.
pub const WEASEL_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-den distance that scatters.
pub const WEASEL_PREDATOR_RADIUS: u32 = 3;
/// Predator distance that freezes it (before
/// camouflage shrinks the radius).
pub const WEASEL_VIGILANCE_RADIUS: u32 = 8;
/// Ticks hidden in cover post-scatter.
pub const WEASEL_HIDE_TICKS: u32 = 70;
/// Ticks between scatter announcements.
pub const WEASEL_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const WEASEL_WATCH_MIN: u32 = 3;
pub const WEASEL_WATCH_MAX: u32 = 10;
/// Points witnessing a burrow-dive kill pays.
pub const WEASEL_DIVE_POINTS: u32 = 15;
/// Points witnessing the war-dance pays.
pub const WEASEL_DANCE_POINTS: u32 = 12;
/// Points witnessing the ermine in snow pays.
pub const WEASEL_ERMINE_POINTS: u32 = 14;
/// Fresh scent ticks reading takes.
pub const WEASEL_SIGN_TICKS: u32 = 25;
/// Points standing on fresh scent pays.
pub const WEASEL_SIGN_POINTS: u32 = 8;
/// Scent strength that counts as fresh.
pub const WEASEL_SIGN_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const WEASEL_WITNESS_COOLDOWN: u32 = 600;
/// Run wear that counts as a hunting run.
pub const WEASEL_RUN_MIN: u8 = 4;
/// Run cells a followed run must span.
pub const WEASEL_RUN_FOLLOW_MIN: u32 = 8;
/// Points completing the circuit tour.
pub const WEASEL_TOUR_POINTS: u32 = 14;
/// How far from the den grounds reach.
pub const WEASEL_TERRITORY_RADIUS: u32 = 30;
/// Ticks a war-dance bout lasts.
pub const WEASEL_DANCE_TICKS: u32 = 90;
/// Ticks a burrow dive stays underground.
pub const WEASEL_DIVE_TICKS: u32 = 55;
/// Larder capacity, in cached prey.
pub const WEASEL_LARDER_MAX: u32 = 12;
/// Coat whiteness that counts as ermine.
pub const WEASEL_ERMINE_WHITE: u32 = 90;
/// Ground kinds, one of each on the circuit.
pub const WEASEL_GROUND_WARREN: u8 = 0;
pub const WEASEL_GROUND_MEADOW: u8 = 1;
pub const WEASEL_GROUND_HEDGEROW: u8 = 2;
pub const WEASEL_GROUND_WALL: u8 = 3;
pub const WEASEL_GROUND_MARSH: u8 = 4;
pub const WEASEL_GROUND_WOODPILE: u8 = 5;

/// What the resident is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WeaselEngineState {
    /// No den founded yet.
    #[default]
    Searching,
    /// Curled in the den, resting.
    Denning,
    /// Bounding the circuit, leap-pause-leap.
    Bounding,
    /// Hunting a ground above ground.
    Hunting,
    /// Underground in the warren.
    BurrowDiving,
    /// Pouncing in the vole meadow.
    Pouncing,
    /// The frenzied war-dance.
    WarDancing,
    /// Rubbing scent onto a circuit post.
    ScentMarking,
    /// Carrying a kill home to the larder.
    Caching,
    /// Eating, at the kill or the larder.
    Feeding,
    /// Frozen still: a predator is near.
    Frozen,
    /// Sheltering from storm or gale.
    Sheltering,
    /// Scattered to cover by alarm.
    Scattered,
    /// Courting the mate on the circuit.
    Courting,
}

impl WeaselEngineState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a den",
            Self::Denning => "curled in the den",
            Self::Bounding => "bounding the hunting circuit",
            Self::Hunting => "hunting a ground",
            Self::BurrowDiving => "underground in the warren",
            Self::Pouncing => "pouncing in the vole meadow",
            Self::WarDancing => "dancing the war-dance",
            Self::ScentMarking => "scent-marking a post",
            Self::Caching => "carrying a kill to the larder",
            Self::Feeding => "feeding",
            Self::Frozen => "frozen still, predator near",
            Self::Sheltering => "sheltering from the weather",
            Self::Scattered => "scattered to cover",
            Self::Courting => "courting on the circuit",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Denning => "denning",
            Self::Bounding => "bounding",
            Self::Hunting => "hunting",
            Self::BurrowDiving => "burrow-diving",
            Self::Pouncing => "pouncing",
            Self::WarDancing => "war-dancing",
            Self::ScentMarking => "scent-marking",
            Self::Caching => "caching",
            Self::Feeding => "feeding",
            Self::Frozen => "frozen",
            Self::Sheltering => "sheltering",
            Self::Scattered => "scattered",
            Self::Courting => "courting",
        }
    }
}

/// An individual's place in the household.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WeaselRole {
    /// The resident adult; the circuit is hers.
    #[default]
    Resident,
    /// The mate, here for the breeding season.
    Mate,
    /// This summer's kit, in and around the den.
    Kit,
}

impl WeaselRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Mate => "mate",
            Self::Kit => "kit",
        }
    }
}

/// What one weasel is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WeaselMood {
    /// In the den, out of sight.
    #[default]
    Denning,
    /// Mid-bound or paused between leaps.
    Bounding,
    /// Head down, working a ground.
    Hunting,
    /// Underground; not on the surface at all.
    Underground,
    /// Twisting in the war-dance.
    Dancing,
    /// Rubbing a scent post.
    Marking,
    /// Carrying prey.
    Carrying,
    /// Eating.
    Feeding,
    /// Frozen still.
    Frozen,
    /// Hidden in cover.
    Hidden,
    /// Kits tumbling at the den mouth.
    Playing,
}

/// The seasonal coat, read off whiteness.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WeaselCoat {
    /// Summer brown, cream belly.
    #[default]
    Brown,
    /// Patchy, halfway through the moult.
    Moulting,
    /// Winter white but for the tail tip.
    Ermine,
}

impl WeaselCoat {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Brown => "brown",
            Self::Moulting => "moulting",
            Self::Ermine => "ermine",
        }
    }

    /// Coat for a whiteness 0..=100.
    #[must_use]
    pub const fn of_white(white: u32) -> Self {
        if white >= WEASEL_ERMINE_WHITE {
            Self::Ermine
        } else if white <= 10 {
            Self::Brown
        } else {
            Self::Moulting
        }
    }
}

/// One weasel: where it is, its role, and
/// whether it is on the surface at all.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Weasel {
    pub role: WeaselRole,
    pub mood: WeaselMood,
    pub pos: Point,
    /// On the board right now.
    pub present: bool,
    /// Below ground (warren dive, den).
    pub underground: bool,
    /// Ticks left in the current bout.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for Weasel {
    fn default() -> Self {
        Self {
            role: WeaselRole::Resident,
            mood: WeaselMood::Denning,
            pos: Point::default(),
            present: false,
            underground: true,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one weasel tick reads.
/// All slices are row-major board cells;
/// short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeaselFields<'a> {
    /// Flora density per cell (cover, voles).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (dry ground).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (marsh edge).
    pub depth: &'a [u8],
    /// Rabbit density per cell, from the
    /// Rabbit Engine's actual population.
    pub rabbits: &'a [u8],
}

impl WeaselFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.rabbits.get(idx).copied().unwrap_or(0),
        )
    }

    /// Den quality of a cell: dry, covered,
    /// mid-to-high ground for a stone wall,
    /// hollow log, or old burrow; flame, deep
    /// water, and thick ice hold no den.
    fn den_score(&self, idx: usize) -> u32 {
        let (flora, flame, level, ice, depth, _rabbits) =
            self.at(idx);
        if flame > 0 || depth >= 2 || ice >= 4 {
            return 0;
        }
        let dry = u32::from(depth == 0) * 40;
        let bank = 40u32.saturating_sub(
            u32::from(level.abs_diff(7)) * 5,
        );
        dry + bank + u32::from(flora) * 9
    }

    /// Hunting quality of a cell for a ground
    /// kind. The warren is scored from the
    /// rabbits actually living there; the
    /// meadow wants vole cover, the hedgerow
    /// and wall want linear cover on dry
    /// ground, the marsh edge wants shallows,
    /// the woodpile wants cover on a rise.
    fn ground_score(&self, idx: usize, kind: u8) -> u32 {
        let (flora, flame, level, ice, depth, rabbits) =
            self.at(idx);
        if flame > 0 || ice >= 4 || depth >= 4 {
            return 0;
        }
        match kind {
            WEASEL_GROUND_WARREN => {
                u32::from(rabbits) * 30
                    + u32::from(flora) * 5
                    + u32::from(depth == 0) * 20
            },
            WEASEL_GROUND_MEADOW => {
                let turf = 40u32.saturating_sub(
                    u32::from(level.abs_diff(5)) * 5,
                );
                u32::from(flora) * 12 + turf
                    + u32::from(depth == 0) * 15
            },
            WEASEL_GROUND_HEDGEROW => {
                u32::from(flora) * 14
                    + u32::from(depth == 0) * 25
                    + u32::from(level) * 2
            },
            WEASEL_GROUND_WALL => {
                u32::from(level) * 8
                    + u32::from(flora) * 6
                    + u32::from(depth == 0) * 30
            },
            WEASEL_GROUND_MARSH => {
                let water = match depth {
                    1 => 80,
                    2 => 55,
                    0 => 25,
                    _ => 15,
                };
                water + u32::from(flora) * 8
            },
            _ => {
                // Woodpile: cover on a dry rise.
                u32::from(flora) * 10
                    + u32::from(level) * 5
                    + u32::from(depth == 0) * 35
            },
        }
    }
}

/// Whether the weasel hunts this weather:
/// storm and gale send it to shelter; rain,
/// fog, frost, and snowfall it hunts through.
#[must_use]
pub const fn weasel_hunts(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Activity permille by sun phase: a
/// crepuscular hunter, busiest at dawn and
/// dusk, working some of the night, mostly
/// denned through the bright day.
#[must_use]
pub const fn weasel_activity(phase: SunPhase) -> u32 {
    match phase {
        SunPhase::Dawn => 1000,
        SunPhase::Dusk => 950,
        SunPhase::Night => 550,
        SunPhase::Day => 250,
    }
}

/// Coat whiteness the season asks for:
/// ermine in winter, brown in summer, the
/// moult already turning in autumn and
/// spring (the engine walks toward it).
#[must_use]
pub const fn weasel_coat_target(season: Season) -> u32 {
    match season {
        Season::Winter => 100,
        Season::Autumn => 65,
        Season::Spring => 25,
        Season::Summer => 0,
    }
}

/// Camouflage 0..=100: the match between
/// coat whiteness and snow cover. A white
/// weasel on snow and a brown weasel on bare
/// earth both vanish; either mismatch shows.
#[must_use]
pub const fn weasel_camo(white: u32, snow: u32) -> u32 {
    let snow = if snow > 100 { 100 } else { snow };
    let gap = white.abs_diff(snow);
    100u32.saturating_sub(gap)
}

/// Ticks between bounds by phase: quick
/// leaps in the hunting hours, a slower
/// lope when it is out at midday.
#[must_use]
pub const fn weasel_bound_gap(phase: SunPhase) -> u32 {
    match phase {
        SunPhase::Dawn | SunPhase::Dusk => 3,
        SunPhase::Night => 4,
        SunPhase::Day => 5,
    }
}

/// Name of a hunting ground kind.
#[must_use]
pub const fn weasel_ground_name(kind: u8) -> &'static str {
    match kind {
        WEASEL_GROUND_WARREN => "rabbit warren",
        WEASEL_GROUND_MEADOW => "vole meadow",
        WEASEL_GROUND_HEDGEROW => "hedgerow",
        WEASEL_GROUND_WALL => "stone wall",
        WEASEL_GROUND_MARSH => "marsh edge",
        _ => "woodpile",
    }
}

/// What a kill at a ground kind is called.
#[must_use]
pub const fn weasel_prey_name(kind: u8) -> &'static str {
    match kind {
        WEASEL_GROUND_WARREN => "rabbit",
        WEASEL_GROUND_MEADOW => "vole",
        WEASEL_GROUND_HEDGEROW => "field mouse",
        WEASEL_GROUND_WALL => "rat",
        WEASEL_GROUND_MARSH => "water vole",
        _ => "wood mouse",
    }
}

/// Points for following a hunting run: span,
/// plus strongest wear trusted, capped so
/// one run cannot outpay a level.
#[must_use]
pub const fn weasel_run_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Household shape for a seed and season:
/// (residents, mates, kits).
///
/// The resident is year-round; the mate joins
/// for spring and summer; kits exist in
/// summer and disperse through autumn;
/// winter is the resident alone in ermine.
#[must_use]
pub const fn weasel_family(
    seed: u64,
    season: Season,
) -> (u8, u8, u8) {
    match season {
        Season::Spring => (1, 1, 0),
        Season::Summer => {
            (1, 1, 3 + (hash(seed, 97) % 3) as u8)
        },
        Season::Autumn => {
            (1, 0, 2 + (hash(seed, 97) % 3) as u8)
        },
        Season::Winter => (1, 0, 0),
    }
}

/// Hunt success permille for one bout: prey
/// stock and camouflage help, prey alarm
/// (and, at the warren, the colony's own
/// alarm) hurt; the warren dive is the
/// hardest hunt and the richest.
#[must_use]
pub const fn weasel_hunt_chance(
    kind: u8,
    prey_stock: u32,
    camo: u32,
    alarm: u32,
) -> u32 {
    let base = match kind {
        WEASEL_GROUND_WARREN => 260,
        WEASEL_GROUND_MEADOW => 340,
        WEASEL_GROUND_MARSH => 320,
        _ => 330,
    };
    let prey = if prey_stock > 80 { 80 } else { prey_stock };
    let alarm = if alarm > 400 { 400 } else { alarm };
    let chance = (base + prey * 3 + camo).saturating_sub(alarm);
    if chance > 920 { 920 } else { chance }
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the
/// weasel's only dice: same ground, same
/// den, same litter size, same hunt luck.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the weasel engine wants
/// announced or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaselEvent {
    /// The resident claimed den and circuit.
    Founded { grounds: u32 },
    /// The mate arrived for the season.
    MateArrived { courtships: u32 },
    /// The mate left after breeding.
    MateLeft { departures: u32 },
    /// Courtship on the circuit began.
    Courtship { courtships: u32 },
    /// Kits were born in the den.
    KitsBorn { kits: u32 },
    /// A kit dispersed in autumn.
    Dispersed { dispersals: u32 },
    /// The moult toward the new coat began.
    MoultBegun { white: u32 },
    /// The coat reached full ermine white.
    ErmineComplete { white: u32 },
    /// The coat came back to summer brown.
    BrownComplete { white: u32 },
    /// A hunting bout began at a ground.
    HuntBout { ground: u8, hunts: u64 },
    /// The resident dived into the warren.
    BurrowDive { dives: u64 },
    /// It emerged from the warren, with prey
    /// or without.
    Emerged { kills: u64, caught: bool },
    /// A kill above ground.
    Kill { ground: u8, kills: u64 },
    /// Quiet company witnessed a dive kill.
    DiveWitness { points: u32, total: u32 },
    /// The war-dance began.
    WarDance { dances: u64 },
    /// Quiet company witnessed the dance.
    DanceWitness { points: u32, total: u32 },
    /// Quiet company witnessed the ermine.
    ErmineWitness { points: u32, total: u32 },
    /// A kill was cached in the larder.
    Cached { larder: u32, caches: u64 },
    /// A cached meal was eaten from the larder.
    LarderMeal { larder: u32, meals: u64 },
    /// A scent post was freshly marked.
    ScentMarked { marks: u64 },
    /// Weather sent it to shelter.
    Sheltered { shelters: u32 },
    /// A predator froze it in place.
    Frozen { freezes: u32 },
    /// Alarm scattered it to cover.
    Scattered { alarms: u32 },
    /// Standing on fresh scent sign, read.
    SignRead { points: u32, total: u32 },
    /// A hunting run followed and paid.
    RunFollowed { points: u32, cells: u32, total: u32 },
    /// Every ground toured in one outing.
    GroundTour { points: u32, total: u32 },
    /// The resident came home to the den.
    Returned { returns: u32 },
}

/// Activity codes for the resident.
const ACT_REST: u8 = 0;
const ACT_TO_GROUND: u8 = 1;
const ACT_HUNT: u8 = 2;
const ACT_DIVE: u8 = 3;
const ACT_DANCE: u8 = 4;
const ACT_MARK: u8 = 5;
const ACT_HOME: u8 = 6;
const ACT_EAT: u8 = 7;
const ACT_FROZEN: u8 = 8;
const ACT_HIDDEN: u8 = 9;
const ACT_COURT: u8 = 10;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/underground/carrying/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct WeaselEngine {
    /// Weasel marks visible (F3 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the den has been founded.
    pub founded: bool,
    /// The den cell (stone wall / log / burrow).
    pub den: Point,
    /// The larder niche beside the den.
    pub larder_pos: Point,
    /// Hunting grounds, one of each kind.
    pub grounds: Vec<Point>,
    /// Ground kind each ground favours.
    pub ground_kinds: Vec<u8>,
    /// Prey stock left at each ground.
    pub ground_prey: Vec<u32>,
    /// Scent posts on the circuit.
    pub posts: Vec<Point>,
    /// The household itself.
    pub household: Vec<Weasel>,
    /// Hunting-run wear 0..=9 per cell.
    pub run_wear: Vec<u8>,
    /// Scent-mark freshness 0..=9 per cell.
    pub scent: Vec<u8>,
    /// Coat-sign hair 0..=9 per cell.
    pub coat_sign: Vec<u8>,
    /// Prey alarm 0..=9 per cell.
    pub prey_alarm: Vec<u8>,
    /// Snow tracks 0..=9 per cell.
    pub snow_tracks: Vec<u8>,
    /// Warren cells whose rabbits the game
    /// layer has not yet bolted.
    pub pending_rabbit_alarm: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The resident's state as of the last tick.
    pub state: WeaselEngineState,
    /// Household present on the board last tick.
    pub present: u32,
    /// Resident hunger 0..=100; drives hunting.
    pub hunger: u32,
    /// Resident condition 0..=100.
    pub condition: u32,
    /// Cached prey in the larder.
    pub larder: u32,
    /// Coat whiteness 0..=100.
    pub coat_white: u32,
    /// Snow/frost cover 0..=100 last tick.
    pub snow_cover: u32,
    /// Camouflage 0..=100 last tick.
    pub camo: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// Resident's cell (den when underground
    /// in the warren, the ground is `target`).
    pub center: Point,
    /// Whether the resident is underground.
    pub underground: bool,
    /// Whether it is carrying a kill home.
    pub carrying: bool,
    /// Next ground on the hunting circuit.
    pub ground_index: u32,
    /// Grounds visited this outing (resident).
    pub grounds_visited: u32,
    /// Scent freshness on the head cell.
    pub head_scent: u8,
    /// Fresh scent ticks kept standing.
    pub sign_ticks: u32,
    /// Run cells spanned by the current
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Hunting grounds visited this outing.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub bounds: u64,
    pub hunts: u64,
    pub dives: u64,
    pub pounces: u64,
    pub kills: u64,
    pub escapes: u64,
    pub caches: u64,
    pub larder_meals: u64,
    pub dances: u64,
    pub marks: u64,
    pub courtships: u32,
    pub kits_raised: u32,
    pub dispersals: u32,
    pub mate_departures: u32,
    pub moults: u32,
    pub shelters: u32,
    pub freezes: u32,
    pub alarms: u32,
    pub returns: u32,
    pub peak_present: u32,
    pub dive_witnesses: u32,
    pub dive_points: u32,
    pub dance_witnesses: u32,
    pub dance_points: u32,
    pub ermine_witnesses: u32,
    pub ermine_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub run_follows: u32,
    pub run_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    season_ticks: u32,
    activity: u8,
    activity_ticks: u32,
    target: Point,
    target_ground: usize,
    move_timer: u32,
    bound_pause: bool,
    hunt_bouts: u32,
    rest_timer: u32,
    mesmerised: u32,
    dance_witnessed: bool,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    witness_cooldown: u32,
    ermine_cooldown: u32,
    freeze_cooldown: u32,
    shelter_cooldown: u32,
    mark_cooldown: u32,
    moult_announced: bool,
    bold_ticks: u32,
}

impl Default for WeaselEngine {
    #[expect(
        clippy::too_many_lines,
        reason = "the whole ledger, zeroed in one place"
    )]
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            den: Point::default(),
            larder_pos: Point::default(),
            grounds: Vec::new(),
            ground_kinds: Vec::new(),
            ground_prey: Vec::new(),
            posts: Vec::new(),
            household: Vec::new(),
            run_wear: Vec::new(),
            scent: Vec::new(),
            coat_sign: Vec::new(),
            prey_alarm: Vec::new(),
            snow_tracks: Vec::new(),
            pending_rabbit_alarm: Vec::new(),
            generated: false,
            head: Point::default(),
            state: WeaselEngineState::Searching,
            present: 0,
            hunger: 45,
            condition: 60,
            larder: 0,
            coat_white: 0,
            snow_cover: 0,
            camo: 100,
            season: Season::Spring,
            center: Point::default(),
            underground: true,
            carrying: false,
            ground_index: 0,
            grounds_visited: 0,
            head_scent: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            outings: 0,
            bounds: 0,
            hunts: 0,
            dives: 0,
            pounces: 0,
            kills: 0,
            escapes: 0,
            caches: 0,
            larder_meals: 0,
            dances: 0,
            marks: 0,
            courtships: 0,
            kits_raised: 0,
            dispersals: 0,
            mate_departures: 0,
            moults: 0,
            shelters: 0,
            freezes: 0,
            alarms: 0,
            returns: 0,
            peak_present: 0,
            dive_witnesses: 0,
            dive_points: 0,
            dance_witnesses: 0,
            dance_points: 0,
            ermine_witnesses: 0,
            ermine_points: 0,
            sign_reads: 0,
            sign_points: 0,
            run_follows: 0,
            run_points: 0,
            tours: 0,
            tour_points: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            season_ticks: 0,
            activity: ACT_REST,
            activity_ticks: 0,
            target: Point::default(),
            target_ground: 0,
            move_timer: 0,
            bound_pause: false,
            hunt_bouts: 0,
            rest_timer: 0,
            mesmerised: 0,
            dance_witnessed: false,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            witness_cooldown: 0,
            ermine_cooldown: 0,
            freeze_cooldown: 0,
            shelter_cooldown: 0,
            mark_cooldown: 0,
            moult_announced: false,
            bold_ticks: 0,
        }
    }
}

impl WeaselEngine {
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
        self.run_wear = vec![0; cells];
        self.scent = vec![0; cells];
        self.coat_sign = vec![0; cells];
        self.prey_alarm = vec![0; cells];
        self.snow_tracks = vec![0; cells];
        self.generated = true;
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.run_wear.len() == self.cells()
            && !self.run_wear.is_empty()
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
        !self.run_wear.is_empty() && self.width > 0
    }

    fn field_at(field: &[u8], idx: Option<usize>) -> u8 {
        idx.and_then(|i| field.get(i).copied()).unwrap_or(0)
    }

    #[must_use]
    pub fn run_at(&self, point: Point) -> u8 {
        Self::field_at(&self.run_wear, self.index(point))
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        Self::field_at(&self.scent, self.index(point))
    }

    #[must_use]
    pub fn coat_sign_at(&self, point: Point) -> u8 {
        Self::field_at(&self.coat_sign, self.index(point))
    }

    #[must_use]
    pub fn prey_alarm_at(&self, point: Point) -> u8 {
        Self::field_at(&self.prey_alarm, self.index(point))
    }

    #[must_use]
    pub fn snow_tracks_at(&self, point: Point) -> u8 {
        Self::field_at(&self.snow_tracks, self.index(point))
    }

    #[must_use]
    pub fn is_den(&self, point: Point) -> bool {
        self.founded && point == self.den
    }

    #[must_use]
    pub fn is_larder(&self, point: Point) -> bool {
        self.founded && point == self.larder_pos
    }

    #[must_use]
    pub fn is_ground(&self, point: Point) -> bool {
        self.grounds.contains(&point)
    }

    #[must_use]
    pub fn is_post(&self, point: Point) -> bool {
        self.posts.contains(&point)
    }

    #[must_use]
    pub fn ground_kind_at(&self, point: Point) -> Option<u8> {
        self.grounds
            .iter()
            .position(|&ground| ground == point)
            .and_then(|i| self.ground_kinds.get(i).copied())
    }

    #[must_use]
    pub fn grounds_of_kind(&self, kind: u8) -> u32 {
        self.ground_kinds
            .iter()
            .fold(0u32, |acc, &k| acc + u32::from(k == kind))
    }

    /// The weasel on a cell, if it is above
    /// ground there (underground is invisible).
    #[must_use]
    pub fn weasel_at(&self, point: Point) -> Option<WeaselRole> {
        self.household
            .iter()
            .find(|weasel| {
                weasel.present
                    && !weasel.underground
                    && weasel.pos == point
            })
            .map(|weasel| weasel.role)
    }

    /// (residents, mates, kits) present.
    #[must_use]
    pub fn household_counts(&self) -> (u32, u32, u32) {
        let mut counts = (0, 0, 0);
        for weasel in &self.household {
            if !weasel.present {
                continue;
            }
            match weasel.role {
                WeaselRole::Resident => counts.0 += 1,
                WeaselRole::Mate => counts.1 += 1,
                WeaselRole::Kit => counts.2 += 1,
            }
        }
        counts
    }

    /// The coat as it reads right now.
    #[must_use]
    pub const fn coat(&self) -> WeaselCoat {
        WeaselCoat::of_white(self.coat_white)
    }

    fn count_cells(field: &[u8], min: u8) -> u32 {
        u32::try_from(field.iter().filter(|&&v| v >= min).count())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn run_cells(&self) -> u32 {
        Self::count_cells(&self.run_wear, WEASEL_RUN_MIN)
    }

    #[must_use]
    pub fn scent_cells(&self) -> u32 {
        Self::count_cells(&self.scent, 1)
    }

    #[must_use]
    pub fn coat_sign_cells(&self) -> u32 {
        Self::count_cells(&self.coat_sign, 1)
    }

    #[must_use]
    pub fn prey_alarm_cells(&self) -> u32 {
        Self::count_cells(&self.prey_alarm, 1)
    }

    #[must_use]
    pub fn snow_track_cells(&self) -> u32 {
        Self::count_cells(&self.snow_tracks, 1)
    }

    /// Test/staging hooks: paint sign directly.
    pub fn set_scent(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.scent.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    pub fn set_run(&mut self, point: Point, strength: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.run_wear.get_mut(idx)
        {
            *cell = strength.min(9);
        }
    }

    pub fn set_coat_white(&mut self, white: u32) {
        self.coat_white = white.min(100);
    }

    fn clamp_interior(&self, x: i32, y: i32) -> Point {
        let max_x = i32::from(self.width).saturating_sub(2).max(1);
        let max_y = i32::from(self.height).saturating_sub(2).max(1);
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

    fn paint_at(&mut self, which: u8, point: Point, strength: u8) {
        let Some(idx) = self.index(point) else {
            return;
        };
        match which {
            0 => Self::paint(&mut self.run_wear, idx, strength),
            1 => Self::paint(&mut self.scent, idx, strength),
            2 => Self::paint(&mut self.coat_sign, idx, strength),
            3 => Self::paint(&mut self.prey_alarm, idx, strength),
            _ => Self::paint(&mut self.snow_tracks, idx, strength),
        }
    }

    /// Paint a soft disc of a field: sign
    /// spreads wider than the animal that
    /// made it.
    fn paint_disc(
        &mut self,
        which: u8,
        center: Point,
        strength: u8,
    ) {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let point = self.clamp_interior(
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                let falloff = if dx == 0 && dy == 0 {
                    strength
                } else {
                    strength.saturating_sub(2)
                };
                self.paint_at(which, point, falloff);
            }
        }
    }

    /// Wear a hunting run between two cells,
    /// cell by cell: the route the weasel
    /// trusts, readable on the ground.
    fn drive_run(&mut self, from: Point, to: Point, strength: u8) {
        let mut pos = from;
        for _ in 0..512 {
            self.paint_at(0, pos, strength);
            if pos == to {
                break;
            }
            pos = step_toward(pos, to);
        }
        self.paint_at(0, to, strength);
    }

    /// Found the den on the best dry covered
    /// ground the board offers, set the larder
    /// niche beside it, pick six hunting
    /// grounds (one of each kind, the warren
    /// scored from the rabbits actually living
    /// there), wear the hunting runs out to
    /// every ground, set scent posts along the
    /// circuit, and shape the household and
    /// coat for the season. Best-site fallback
    /// keeps any board habitable.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: den, larder, grounds, runs, posts, household"
    )]
    fn found(&mut self, season: Season, fields: WeaselFields<'_>) {
        self.founded = true;
        self.season = season;
        let width = i32::from(self.width);
        let height = i32::from(self.height);
        // Den: dry cover, away from the walls.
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
            let score = fields.den_score(idx);
            if score == 0 {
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
            let total = score + edge.min(6) * 6
                + (hash(self.seed, idx) % 17) as u32;
            if best.is_none_or(|(top, _)| total > top) {
                best = Some((total, point));
            }
        }
        self.den = best.map_or_else(
            || self.clamp_interior(width / 2, height / 2),
            |(_, point)| point,
        );
        // Larder niche: beside the den, toward
        // the board's heart.
        let toward_x = if i32::from(self.den.x) < width / 2 {
            1
        } else {
            -1
        };
        self.larder_pos = self.clamp_interior(
            i32::from(self.den.x) + toward_x,
            i32::from(self.den.y),
        );
        // Hunting grounds: best score per kind,
        // kept apart, within circuit range.
        self.grounds.clear();
        self.ground_kinds.clear();
        self.ground_prey.clear();
        for kind in 0..6u8 {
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
                let dist = manhattan(point, self.den);
                if !(5..=WEASEL_TERRITORY_RADIUS).contains(&dist) {
                    continue;
                }
                let score = fields.ground_score(idx, kind);
                if score == 0 {
                    continue;
                }
                candidates.push((
                    score
                        + (hash(self.seed, idx + 4096) % 23)
                            as u32,
                    point,
                ));
            }
            candidates
                .sort_by_key(|&(score, _)| std::cmp::Reverse(score));
            for &(_score, point) in &candidates {
                if self
                    .grounds
                    .iter()
                    .any(|&ground| manhattan(ground, point) < 5)
                {
                    continue;
                }
                self.grounds.push(point);
                self.ground_kinds.push(kind);
                self.ground_prey.push(prey_seed(kind));
                break;
            }
        }
        // Sparse boards still get grounds: ring
        // the den at fixed bearings, kinds in
        // order so the circuit is always whole.
        let bearings = [
            (9, 0),
            (-9, 0),
            (0, 6),
            (0, -6),
            (7, 5),
            (-7, -5),
            (11, -4),
            (-11, 4),
        ];
        let mut bearing = 0usize;
        while self.grounds.len() < WEASEL_GROUNDS as usize {
            let (dx, dy) = bearings[bearing % bearings.len()];
            bearing += 1;
            let point = self.clamp_interior(
                i32::from(self.den.x) + dx,
                i32::from(self.den.y) + dy,
            );
            if self.grounds.contains(&point) {
                continue;
            }
            let kind =
                u8::try_from(self.grounds.len()).unwrap_or(0);
            self.grounds.push(point);
            self.ground_kinds.push(kind);
            self.ground_prey.push(prey_seed(kind));
        }
        // Hunting runs out to every ground, and
        // scent posts at the den, each ground,
        // and each run's midpoint.
        self.posts.clear();
        self.posts.push(self.den);
        let grounds = self.grounds.clone();
        for ground in grounds {
            self.drive_run(self.den, ground, 6);
            self.paint_disc(3, ground, 3);
            let mid = self.clamp_interior(
                i32::midpoint(i32::from(self.den.x), i32::from(ground.x)),
                i32::midpoint(i32::from(self.den.y), i32::from(ground.y)),
            );
            if !self.posts.contains(&mid) {
                self.posts.push(mid);
            }
            if !self.posts.contains(&ground) {
                self.posts.push(ground);
            }
        }
        let posts = self.posts.clone();
        for post in posts {
            self.paint_disc(1, post, 7);
        }
        self.paint_disc(2, self.den, 7);
        self.paint_disc(1, self.den, 8);
        // Household and coat for the season.
        let (_residents, mates, kits) =
            weasel_family(self.seed, season);
        self.build_household(mates, kits);
        self.coat_white = match season {
            Season::Winter => 100,
            Season::Autumn => 45,
            Season::Spring => 35,
            Season::Summer => 0,
        };
        self.hunger = match season {
            Season::Spring => 50,
            Season::Summer => 45,
            Season::Autumn => 55,
            Season::Winter => 65,
        };
        self.condition = 60;
        self.larder = match season {
            Season::Winter => 3,
            Season::Autumn => 2,
            _ => 0,
        };
        self.center = self.den;
        self.target = self.den;
        self.underground = true;
        self.activity = ACT_REST;
        self.rest_timer = 20;
        self.peak_present = self.present_count();
    }

    fn build_household(&mut self, mates: u8, kits: u8) {
        self.household.clear();
        self.household.push(Weasel {
            role: WeaselRole::Resident,
            mood: WeaselMood::Denning,
            pos: self.den,
            present: true,
            underground: true,
            ..Weasel::default()
        });
        for _ in 0..mates {
            self.household.push(Weasel {
                role: WeaselRole::Mate,
                mood: WeaselMood::Denning,
                pos: self.den,
                present: true,
                underground: true,
                ..Weasel::default()
            });
        }
        for _ in 0..kits {
            self.household.push(Weasel {
                role: WeaselRole::Kit,
                mood: WeaselMood::Denning,
                pos: self.den,
                present: true,
                underground: true,
                ..Weasel::default()
            });
        }
        if kits > 0 {
            self.kits_raised =
                self.kits_raised.saturating_add(1);
        }
    }

    fn present_count(&self) -> u32 {
        u32::try_from(
            self.household
                .iter()
                .filter(|weasel| weasel.present)
                .count(),
        )
        .unwrap_or(0)
    }

    /// The season turned: spring brings the
    /// mate and starts the moult to brown,
    /// summer births kits in the den, autumn
    /// disperses the kits, sends the mate off,
    /// and starts the moult to ermine, winter
    /// is the resident alone, white, living
    /// partly off the larder.
    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<WeaselEvent>,
    ) {
        self.season = season;
        self.season_ticks = 0;
        self.moult_announced = false;
        match season {
            Season::Spring => {
                if self.household_counts().1 == 0 {
                    self.household.push(Weasel {
                        role: WeaselRole::Mate,
                        mood: WeaselMood::Bounding,
                        pos: self.den,
                        present: true,
                        underground: false,
                        ..Weasel::default()
                    });
                    self.courtships =
                        self.courtships.saturating_add(1);
                    events.push(WeaselEvent::MateArrived {
                        courtships: self.courtships,
                    });
                    self.begin_courtship(events);
                }
            },
            Season::Summer => {
                let kits = weasel_family(
                    self.seed ^ self.ticks,
                    Season::Summer,
                )
                .2;
                if self.household_counts().2 == 0 && kits > 0 {
                    for _ in 0..kits {
                        self.household.push(Weasel {
                            role: WeaselRole::Kit,
                            mood: WeaselMood::Denning,
                            pos: self.den,
                            present: true,
                            underground: true,
                            ..Weasel::default()
                        });
                    }
                    self.kits_raised =
                        self.kits_raised.saturating_add(1);
                    events.push(WeaselEvent::KitsBorn {
                        kits: u32::from(kits),
                    });
                }
            },
            Season::Autumn => {
                // The mate leaves; kits will
                // disperse one by one (see tick).
                let had_mate = self.household_counts().1 > 0;
                for weasel in &mut self.household {
                    if weasel.role == WeaselRole::Mate {
                        weasel.present = false;
                        weasel.underground = true;
                    }
                }
                if had_mate {
                    self.mate_departures =
                        self.mate_departures.saturating_add(1);
                    events.push(WeaselEvent::MateLeft {
                        departures: self.mate_departures,
                    });
                }
                for prey in &mut self.ground_prey {
                    *prey = (*prey).max(45);
                }
            },
            Season::Winter => {
                // Any kit still home disperses
                // before the hard weather.
                let mut dispersed = 0u32;
                for weasel in &mut self.household {
                    if weasel.role == WeaselRole::Kit
                        && weasel.present
                    {
                        weasel.present = false;
                        weasel.underground = true;
                        dispersed += 1;
                    }
                }
                if dispersed > 0 {
                    self.dispersals = self
                        .dispersals
                        .saturating_add(dispersed);
                    events.push(WeaselEvent::Dispersed {
                        dispersals: self.dispersals,
                    });
                }
            },
        }
    }

    fn begin_courtship(&mut self, events: &mut Vec<WeaselEvent>) {
        if self.activity == ACT_DIVE || self.activity == ACT_HIDDEN {
            return;
        }
        self.activity = ACT_COURT;
        self.activity_ticks = WEASEL_DANCE_TICKS;
        self.dance_witnessed = false;
        self.underground = false;
        self.center = self.den;
        events.push(WeaselEvent::Courtship {
            courtships: self.courtships,
        });
    }

    /// Lay the household out around the
    /// resident: mate shadowing in season,
    /// kits tumbling at the den mouth in
    /// summer, everyone else in the den.
    fn place_household(&mut self) {
        let center = self.center;
        let den = self.den;
        let underground = self.underground;
        let season = self.season;
        let ticks = self.ticks;
        let (width, height) = (self.width, self.height);
        let mut kit_slot = 0usize;
        for weasel in &mut self.household {
            if !weasel.present {
                continue;
            }
            match weasel.role {
                WeaselRole::Resident => {
                    weasel.pos = center;
                    weasel.underground = underground;
                },
                WeaselRole::Mate => {
                    // Shadows the resident a bound
                    // behind during courtship season.
                    weasel.pos = clamp_point(
                        width,
                        height,
                        i32::from(center.x) + 1,
                        i32::from(center.y) + 1,
                    );
                    weasel.underground = underground;
                    if weasel.mood == WeaselMood::Denning
                        && !underground
                    {
                        weasel.mood = WeaselMood::Bounding;
                    }
                },
                WeaselRole::Kit => {
                    if season == Season::Summer {
                        // Out at the den mouth,
                        // tumbling in a loose ring
                        // that shifts as they play.
                        let ring = [
                            (1, 0),
                            (-1, 1),
                            (0, -1),
                            (2, 1),
                            (-2, 0),
                        ];
                        let shift =
                            usize::try_from(ticks / 45)
                                .unwrap_or(0);
                        let (dx, dy) = ring[(kit_slot
                            + shift)
                            % ring.len()];
                        weasel.pos = clamp_point(
                            width,
                            height,
                            i32::from(den.x) + dx,
                            i32::from(den.y) + dy,
                        );
                        weasel.underground = false;
                        weasel.mood = WeaselMood::Playing;
                    } else {
                        weasel.pos = den;
                        weasel.underground =
                            season != Season::Autumn;
                        weasel.mood = WeaselMood::Denning;
                    }
                    kit_slot += 1;
                },
            }
        }
    }

    fn set_resident_mood(&mut self, mood: WeaselMood) {
        for weasel in &mut self.household {
            if weasel.present
                && weasel.role == WeaselRole::Resident
            {
                weasel.mood = mood;
            }
        }
    }

    fn in_watch_ring(&self, head: Point, sprinting: bool) -> bool {
        if sprinting {
            return false;
        }
        let dist = manhattan(head, self.center);
        (WEASEL_WATCH_MIN..=WEASEL_WATCH_MAX).contains(&dist)
    }

    /// One tick of the circuit: found or turn
    /// the season, decay sign, walk the coat
    /// toward its season, answer weather,
    /// predators, and the player's verbs, and
    /// bound/hunt/dive/dance the resident.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: household, weather, verbs, ledger"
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
        rabbit_alarm: u32,
        fields: WeaselFields<'_>,
    ) -> Vec<WeaselEvent> {
        let mut events = Vec::new();
        if self.run_wear.len() != self.cells() {
            self.size_fields();
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.season_ticks = self.season_ticks.saturating_add(1);
        self.head = head;
        self.sign_cooldown = self.sign_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.ermine_cooldown =
            self.ermine_cooldown.saturating_sub(1);
        self.freeze_cooldown =
            self.freeze_cooldown.saturating_sub(1);
        self.shelter_cooldown =
            self.shelter_cooldown.saturating_sub(1);
        self.mark_cooldown = self.mark_cooldown.saturating_sub(1);
        self.mesmerised = self.mesmerised.saturating_sub(1);
        self.bold_ticks = self.bold_ticks.saturating_sub(1);
        let _ = front_intensity;

        if !self.founded {
            self.found(season, fields);
            events.push(WeaselEvent::Founded {
                grounds: u32::try_from(self.grounds.len())
                    .unwrap_or(0),
            });
            if self.household_counts().1 > 0 {
                self.courtships =
                    self.courtships.saturating_add(1);
                events.push(WeaselEvent::MateArrived {
                    courtships: self.courtships,
                });
            }
            if self.household_counts().2 > 0 {
                events.push(WeaselEvent::KitsBorn {
                    kits: self.household_counts().2,
                });
            }
            self.prev_season = Some(season);
        } else if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, &mut events);
        }
        self.season = season;

        // Phase turns reset the outing tour at
        // dawn; hunger grows through the day.
        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            if phase == SunPhase::Dawn {
                self.tour_mask = 0;
                self.tour_done = false;
                self.grounds_visited = 0;
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);
        if self.ticks.is_multiple_of(30) {
            self.hunger = self.hunger.saturating_add(1).min(100);
        }
        if self.hunger >= 90
            && self.ticks.is_multiple_of(60)
        {
            self.condition =
                self.condition.saturating_sub(1).max(5);
        }

        self.update_snow(front, fields);
        self.camo = weasel_camo(self.coat_white, self.snow_cover);
        self.update_coat(season, &mut events);
        self.decay_fields(front);
        self.regrow_prey();

        // Autumn kits disperse one by one.
        if season == Season::Autumn
            && self.season_ticks > 300
            && self.ticks.is_multiple_of(400)
        {
            for weasel in &mut self.household {
                if weasel.role == WeaselRole::Kit
                    && weasel.present
                {
                    weasel.present = false;
                    weasel.underground = true;
                    self.dispersals =
                        self.dispersals.saturating_add(1);
                    events.push(WeaselEvent::Dispersed {
                        dispersals: self.dispersals,
                    });
                    break;
                }
            }
        }

        // Weather, predators, sprint, flame.
        self.answer_threats(
            head,
            sprinting,
            front,
            predators,
            fields,
            &mut events,
        );

        // The resident at work.
        self.act(phase, season, front, rabbit_alarm, &mut events);

        // Player verbs.
        self.player_verbs(head, sprinting, &mut events);

        // State and ledger for HUD and summary.
        self.place_household();
        self.present = self.present_count();
        self.peak_present = self.peak_present.max(self.present);
        self.head_scent = self.scent_at(head);
        self.state = self.derive_state(front);
        self.prev_head = Some(head);
        events
    }

    /// Snow cover from the Frost Engine's ice
    /// field, lifted by snowfall/frost fronts:
    /// the ground the coat is matched against.
    fn update_snow(&mut self, front: Front, fields: WeaselFields<'_>) {
        if !self.ticks.is_multiple_of(20) && self.ticks > 1 {
            return;
        }
        let cells = self.cells().max(1);
        let mut total = 0u64;
        let mut sampled = 0u64;
        let mut idx = 0usize;
        while idx < cells {
            total += u64::from(
                fields.ice.get(idx).copied().unwrap_or(0),
            );
            sampled += 1;
            idx += 7;
        }
        let mean_ice = total / sampled.max(1);
        let mut cover = u32::try_from(mean_ice * 22).unwrap_or(0);
        cover += match front {
            Front::Snowfall => 45,
            Front::Frost => 25,
            _ => 0,
        };
        if self.season == Season::Winter {
            cover = cover.max(35);
        }
        self.snow_cover = cover.min(100);
    }

    /// Walk the coat toward the season's
    /// target, a point every few ticks: the
    /// moult is a process, not a switch, and
    /// hair sign sheds where it travels.
    fn update_coat(
        &mut self,
        season: Season,
        events: &mut Vec<WeaselEvent>,
    ) {
        let target = weasel_coat_target(season);
        if self.coat_white == target {
            return;
        }
        if !self.moult_announced
            && self.coat_white.abs_diff(target) >= 20
        {
            self.moult_announced = true;
            self.moults = self.moults.saturating_add(1);
            events.push(WeaselEvent::MoultBegun {
                white: self.coat_white,
            });
        }
        if self.ticks.is_multiple_of(6) {
            if self.coat_white < target {
                self.coat_white += 1;
            } else {
                self.coat_white -= 1;
            }
            if self.ticks.is_multiple_of(60) {
                let center = self.center;
                self.paint_disc(2, center, 8);
            }
            if self.coat_white >= WEASEL_ERMINE_WHITE
                && target >= WEASEL_ERMINE_WHITE
                && self.coat_white == WEASEL_ERMINE_WHITE
            {
                events.push(WeaselEvent::ErmineComplete {
                    white: self.coat_white,
                });
            }
            if self.coat_white <= 10 && target <= 25
                && self.coat_white == 10
            {
                events.push(WeaselEvent::BrownComplete {
                    white: self.coat_white,
                });
            }
        }
    }

    fn derive_state(&self, front: Front) -> WeaselEngineState {
        if !self.founded {
            return WeaselEngineState::Searching;
        }
        if !weasel_hunts(front) && self.center == self.den {
            return WeaselEngineState::Sheltering;
        }
        match self.activity {
            ACT_TO_GROUND | ACT_HOME => {
                if self.carrying {
                    WeaselEngineState::Caching
                } else {
                    WeaselEngineState::Bounding
                }
            },
            ACT_HUNT => {
                let kind = self
                    .ground_kinds
                    .get(self.target_ground)
                    .copied()
                    .unwrap_or(0);
                if kind == WEASEL_GROUND_MEADOW {
                    WeaselEngineState::Pouncing
                } else {
                    WeaselEngineState::Hunting
                }
            },
            ACT_DIVE => WeaselEngineState::BurrowDiving,
            ACT_DANCE => WeaselEngineState::WarDancing,
            ACT_MARK => WeaselEngineState::ScentMarking,
            ACT_EAT => WeaselEngineState::Feeding,
            ACT_FROZEN => WeaselEngineState::Frozen,
            ACT_HIDDEN => WeaselEngineState::Scattered,
            ACT_COURT => WeaselEngineState::Courting,
            _ => WeaselEngineState::Denning,
        }
    }

    /// Sign decays: prey alarm fast, snow
    /// tracks and scent middling, coat-sign
    /// slower, run wear slowest; rain washes
    /// scent, snowfall buries tracks.
    fn decay_fields(&mut self, front: Front) {
        if self.ticks.is_multiple_of(25) {
            for cell in &mut self.prey_alarm {
                *cell = cell.saturating_sub(1);
            }
        }
        let track_gap = if front == Front::Snowfall {
            30
        } else {
            70
        };
        if self.ticks.is_multiple_of(track_gap) {
            for cell in &mut self.snow_tracks {
                *cell = cell.saturating_sub(1);
            }
        }
        let scent_gap = if front == Front::Rain {
            45
        } else {
            110
        };
        if self.ticks.is_multiple_of(scent_gap) {
            for cell in &mut self.scent {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(160) {
            for cell in &mut self.coat_sign {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(480) {
            for cell in &mut self.run_wear {
                if *cell > 4 {
                    *cell -= 1;
                }
            }
        }
    }

    /// Prey stocks recover behind the hunter:
    /// voles breed fast, rabbits slower.
    fn regrow_prey(&mut self) {
        if !self.ticks.is_multiple_of(90) {
            return;
        }
        for (i, prey) in self.ground_prey.iter_mut().enumerate() {
            let kind = self.ground_kinds.get(i).copied().unwrap_or(0);
            let cap = prey_seed(kind) + 20;
            *prey = (*prey).saturating_add(1).min(cap);
        }
    }

    /// Predators, sprint, flame, and weather:
    /// freeze first at a distance (camouflage
    /// shrinks the radius at which it is
    /// seen), scatter to cover when close,
    /// shelter in storm and gale.
    fn answer_threats(
        &mut self,
        head: Point,
        sprinting: bool,
        front: Front,
        predators: &[Point],
        fields: WeaselFields<'_>,
        events: &mut Vec<WeaselEvent>,
    ) {
        // Storm/gale: shelter in the den. If it
        // is out, it hurries home (see act).
        if !weasel_hunts(front) {
            if self.center == self.den
                && self.shelter_cooldown == 0
                && self.activity != ACT_DIVE
            {
                self.shelter_cooldown = 600;
                self.shelters = self.shelters.saturating_add(1);
                events.push(WeaselEvent::Sheltered {
                    shelters: self.shelters,
                });
            }
            return;
        }
        if self.activity == ACT_DIVE
            || self.activity == ACT_HIDDEN
        {
            return;
        }
        let center = self.center;
        let nearest = predators
            .iter()
            .map(|&predator| manhattan(predator, center))
            .min();
        let den_threat = manhattan(center, self.den) <= 4
            && predators.iter().any(|&predator| {
                manhattan(predator, self.den)
                    <= WEASEL_PREDATOR_RADIUS
            });
        let flame_near = [self.den, self.larder_pos, center]
            .iter()
            .any(|&point| {
                self.index(point)
                    .map_or(0, |idx| fields.at(idx).1)
                    > 0
            });
        let sprint_near = sprinting
            && (manhattan(head, center) <= WEASEL_ALARM_RADIUS
                || (manhattan(center, self.den) <= 4
                    && manhattan(head, self.den)
                        <= WEASEL_ALARM_RADIUS));
        let predator_close = !self.underground
            && self.bold_ticks == 0
            && (den_threat
                || nearest.is_some_and(|dist| {
                    dist <= WEASEL_PREDATOR_RADIUS
                }));
        if flame_near || sprint_near || predator_close {
            // Scatter to cover: dive for the den
            // (or the nearest ground's cover) and
            // stay hidden a while.
            self.activity = ACT_HIDDEN;
            self.activity_ticks = WEASEL_HIDE_TICKS;
            self.carrying = false;
            self.underground = true;
            self.center = self.den;
            self.set_resident_mood(WeaselMood::Hidden);
            let den = self.den;
            self.paint_disc(3, den, 8);
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = WEASEL_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(WeaselEvent::Scattered {
                    alarms: self.alarms,
                });
            }
            return;
        }
        // Freeze: a predator in the vigilance
        // ring, shrunk by camouflage — a matched
        // coat is seen later, or not at all.
        let radius = WEASEL_VIGILANCE_RADIUS
            .saturating_sub(self.camo / 20)
            .max(4);
        if let Some(dist) = nearest
            && dist <= radius
            && self.activity != ACT_FROZEN
            && !self.underground
            && self.bold_ticks == 0
        {
                self.activity = ACT_FROZEN;
                self.activity_ticks = 45;
                self.set_resident_mood(WeaselMood::Frozen);
                if self.freeze_cooldown == 0 {
                    self.freeze_cooldown = 300;
                    self.freezes =
                        self.freezes.saturating_add(1);
                    events.push(WeaselEvent::Frozen {
                        freezes: self.freezes,
                    });
                }
        }
    }

    /// The resident at work: rest in the den
    /// through the bright hours, bound the
    /// circuit at dawn and dusk, hunt each
    /// ground in its own way, dance, mark,
    /// cache, and come home.
    fn act(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        rabbit_alarm: u32,
        events: &mut Vec<WeaselEvent>,
    ) {
        // Storm/gale: hurry home, then shelter.
        if !weasel_hunts(front)
            && self.activity != ACT_DIVE
            && self.activity != ACT_HIDDEN
        {
            if self.center == self.den {
                self.activity = ACT_REST;
                self.underground = true;
                self.set_resident_mood(WeaselMood::Denning);
            } else {
                self.activity = ACT_HOME;
                self.target = self.den;
                self.travel(phase);
            }
            return;
        }
        match self.activity {
            ACT_HIDDEN | ACT_FROZEN => {
                if self.activity_ticks > 0 {
                    self.activity_ticks -= 1;
                }
                if self.activity_ticks == 0 {
                    self.activity = ACT_REST;
                    self.rest_timer = 40;
                    self.underground = self.center == self.den;
                    // It slips out the back entrance:
                    // a perched predator cannot pin it
                    // in the den forever.
                    self.bold_ticks = 300;
                }
            },
            ACT_DIVE => {
                self.dive(rabbit_alarm, events);
            },
            ACT_DANCE | ACT_COURT => {
                self.dance(phase, events);
            },
            ACT_MARK => {
                if self.activity_ticks > 0 {
                    self.activity_ticks -= 1;
                }
                if self.activity_ticks == 0 {
                    self.finish_mark(events);
                }
            },
            ACT_EAT => {
                if self.activity_ticks > 0 {
                    self.activity_ticks -= 1;
                }
                if self.activity_ticks == 0 {
                    self.after_meal(phase);
                }
            },
            ACT_TO_GROUND => {
                if self.travel(phase) {
                    self.arrive_ground(events);
                }
            },
            ACT_HOME => {
                if self.travel(phase) {
                    self.arrive_home(events);
                }
            },
            ACT_HUNT => {
                self.hunt(phase, season, rabbit_alarm, events);
            },
            _ => {
                self.rest(phase, season, events);
            },
        }
    }

    /// Den rest: eat from the larder when
    /// hungry and prey is cached, then set
    /// out when the hunting hours (or hunger)
    /// call. Kits and mate keep the den.
    fn rest(
        &mut self,
        phase: SunPhase,
        season: Season,
        events: &mut Vec<WeaselEvent>,
    ) {
        self.center = self.den;
        self.underground = true;
        self.set_resident_mood(WeaselMood::Denning);
        if self.rest_timer > 0 {
            self.rest_timer -= 1;
            return;
        }
        // A larder meal beats a hungry hunt,
        // above all in winter.
        if self.hunger >= 55 && self.larder > 0 {
            self.larder -= 1;
            self.larder_meals =
                self.larder_meals.saturating_add(1);
            self.hunger = self.hunger.saturating_sub(45);
            self.condition =
                self.condition.saturating_add(4).min(100);
            self.activity = ACT_EAT;
            self.activity_ticks = 35;
            self.underground = false;
            self.center = self.larder_pos;
            self.set_resident_mood(WeaselMood::Feeding);
            events.push(WeaselEvent::LarderMeal {
                larder: self.larder,
                meals: self.larder_meals,
            });
            return;
        }
        let activity = weasel_activity(phase);
        let eager = activity >= 550 || self.hunger >= 70;
        if !eager {
            // Bright day, belly content: sleep
            // on in the den.
            self.rest_timer = 90;
            return;
        }
        // Set out on the circuit. In courtship
        // season the first outing dances.
        self.outings = self.outings.saturating_add(1);
        self.underground = false;
        self.center = self.den;
        if season == Season::Spring
            && self.household_counts().1 > 0
            && self.outings % 3 == 1
        {
            self.courtships = self.courtships.saturating_add(1);
            self.begin_courtship(events);
            return;
        }
        self.set_out();
    }

    fn set_out(&mut self) {
        let ground = self.pick_ground();
        self.target_ground = ground;
        self.target = self.grounds[ground];
        self.activity = ACT_TO_GROUND;
        self.hunt_bouts = 0;
        self.move_timer = 0;
        self.bound_pause = false;
        self.set_resident_mood(WeaselMood::Bounding);
    }

    /// Pick the next ground: richest prey,
    /// rotating for variety, wary grounds
    /// (high prey alarm) skipped while others
    /// feed.
    fn pick_ground(&mut self) -> usize {
        if self.grounds.is_empty() {
            return 0;
        }
        // Work the circuit in order, skipping
        // grounds hunted bare or too alarmed
        // while others feed: every ground,
        // warren included, gets its turn.
        let len = self.grounds.len();
        let start = self.ground_index as usize % len;
        let mut best = start;
        let mut best_prey = 0u32;
        for step in 0..len {
            let i = (start + step) % len;
            let prey = self.ground_prey.get(i).copied().unwrap_or(0);
            if prey > best_prey {
                best_prey = prey;
                best = i;
            }
            let alarm =
                u32::from(self.prey_alarm_at(self.grounds[i]));
            if prey >= 15 && alarm < 8 {
                self.ground_index =
                    u32::try_from(i).unwrap_or(0).saturating_add(1);
                return i;
            }
        }
        self.ground_index =
            u32::try_from(best).unwrap_or(0).saturating_add(1);
        best
    }

    /// Bounding travel: leap up to two cells,
    /// pause, leap again — the mustelid gait.
    /// Runs wear, snow takes tracks, coat-sign
    /// sheds, and scent posts on the way get
    /// marked. Returns true on arrival.
    fn travel(&mut self, phase: SunPhase) -> bool {
        if self.center == self.target {
            return true;
        }
        self.underground = false;
        self.set_resident_mood(if self.carrying {
            WeaselMood::Carrying
        } else {
            WeaselMood::Bounding
        });
        self.move_timer = self.move_timer.saturating_add(1);
        let gap = weasel_bound_gap(phase);
        if self.move_timer < gap {
            return false;
        }
        self.move_timer = 0;
        if self.bound_pause {
            // The pause between leaps: head up,
            // reading the ground.
            self.bound_pause = false;
            return false;
        }
        self.bound_pause = true;
        self.bounds = self.bounds.saturating_add(1);
        for _ in 0..2 {
            if self.center == self.target {
                break;
            }
            self.center = step_toward(self.center, self.target);
            let center = self.center;
            self.paint_at(0, center, 7);
            if self.snow_cover >= 30 {
                self.paint_at(4, center, 8);
            }
            if self.bounds.is_multiple_of(9) {
                self.paint_at(2, center, 6);
            }
        }
        // Mark a scent post passed on the way.
        if self.mark_cooldown == 0
            && self.posts.contains(&self.center)
            && self.center != self.den
        {
            self.mark_cooldown = 500;
            self.activity_ticks = 18;
            let saved = self.activity;
            self.activity = ACT_MARK;
            // Remember where we were headed by
            // leaving target untouched; finish
            // returns to the saved activity.
            self.hunt_bouts = u32::from(saved);
        }
        self.center == self.target
    }

    fn finish_mark(&mut self, events: &mut Vec<WeaselEvent>) {
        let center = self.center;
        self.paint_disc(1, center, 9);
        self.marks = self.marks.saturating_add(1);
        events.push(WeaselEvent::ScentMarked {
            marks: self.marks,
        });
        // Resume the interrupted journey.
        self.activity = if self.hunt_bouts == u32::from(ACT_HOME) {
            ACT_HOME
        } else {
            ACT_TO_GROUND
        };
        self.hunt_bouts = 0;
    }

    fn arrive_ground(&mut self, events: &mut Vec<WeaselEvent>) {
        self.grounds_visited =
            self.grounds_visited.saturating_add(1);
        let kind = self
            .ground_kinds
            .get(self.target_ground)
            .copied()
            .unwrap_or(0);
        self.hunts = self.hunts.saturating_add(1);
        events.push(WeaselEvent::HuntBout {
            ground: kind,
            hunts: self.hunts,
        });
        if kind == WEASEL_GROUND_WARREN {
            // Down the burrow: vanish underground
            // while the colony bolts and thumps.
            self.activity = ACT_DIVE;
            self.activity_ticks = WEASEL_DIVE_TICKS;
            self.underground = true;
            self.dives = self.dives.saturating_add(1);
            let center = self.center;
            self.paint_disc(3, center, 9);
            if !self.pending_rabbit_alarm.contains(&center) {
                self.pending_rabbit_alarm.push(center);
            }
            self.set_resident_mood(WeaselMood::Underground);
            events.push(WeaselEvent::BurrowDive {
                dives: self.dives,
            });
        } else {
            self.activity = ACT_HUNT;
            self.activity_ticks = if kind == WEASEL_GROUND_MEADOW {
                40
            } else {
                55
            };
            if kind == WEASEL_GROUND_MEADOW {
                self.pounces = self.pounces.saturating_add(1);
            }
            self.set_resident_mood(WeaselMood::Hunting);
        }
    }

    /// Underground in the warren: the colony
    /// bolts above, prey alarm spreads, and
    /// the resident emerges with a rabbit or
    /// with nothing but earth on its whiskers.
    fn dive(
        &mut self,
        rabbit_alarm: u32,
        events: &mut Vec<WeaselEvent>,
    ) {
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            if self.activity_ticks.is_multiple_of(14) {
                let center = self.center;
                self.paint_disc(3, center, 8);
                if !self.pending_rabbit_alarm.contains(&center) {
                    self.pending_rabbit_alarm.push(center);
                }
            }
            return;
        }
        self.underground = false;
        let caught = self.roll_hunt(
            WEASEL_GROUND_WARREN,
            rabbit_alarm,
        );
        events.push(WeaselEvent::Emerged {
            kills: self.kills,
            caught,
        });
        if caught {
            self.on_kill(WEASEL_GROUND_WARREN, events);
        } else {
            self.on_escape(events);
        }
    }

    /// An above-ground hunt bout: stalk and
    /// pounce at the ground, then kill or
    /// escape, then dance, cache, eat, or
    /// move on around the circuit.
    fn hunt(
        &mut self,
        _phase: SunPhase,
        _season: Season,
        rabbit_alarm: u32,
        events: &mut Vec<WeaselEvent>,
    ) {
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            // Working the ground wears it and
            // raises a little prey alarm.
            if self.activity_ticks.is_multiple_of(18) {
                let center = self.center;
                self.paint_disc(3, center, 5);
                self.paint_at(0, center, 7);
            }
            return;
        }
        let kind = self
            .ground_kinds
            .get(self.target_ground)
            .copied()
            .unwrap_or(0);
        if self.roll_hunt(kind, rabbit_alarm) {
            events.push(WeaselEvent::Kill {
                ground: kind,
                kills: self.kills.saturating_add(1),
            });
            self.on_kill(kind, events);
        } else {
            self.on_escape(events);
        }
    }

    /// Deterministic hunt roll against prey
    /// stock, camouflage, prey alarm, and the
    /// war-dance's mesmerising afterglow.
    fn roll_hunt(&self, kind: u8, rabbit_alarm: u32) -> bool {
        let prey = self
            .ground_prey
            .get(self.target_ground)
            .copied()
            .unwrap_or(0);
        let mut alarm =
            u32::from(self.prey_alarm_at(self.center)) * 18;
        if kind == WEASEL_GROUND_WARREN {
            alarm += rabbit_alarm / 4;
        }
        let mut chance =
            weasel_hunt_chance(kind, prey, self.camo, alarm);
        if self.mesmerised > 0 {
            chance = chance.saturating_add(120).min(950);
        }
        let roll = hash(
            self.seed ^ self.ticks,
            50_000 + usize::try_from(self.hunts).unwrap_or(0),
        ) % 1000;
        roll < u64::from(chance)
    }

    /// A kill: prey stock thins, hunger eases,
    /// and then — surplus permitting — the
    /// war-dance, the carry home to cache, or
    /// eating on the spot.
    fn on_kill(&mut self, kind: u8, events: &mut Vec<WeaselEvent>) {
        self.kills = self.kills.saturating_add(1);
        if let Some(prey) =
            self.ground_prey.get_mut(self.target_ground)
        {
            *prey = prey.saturating_sub(6);
        }
        let center = self.center;
        self.paint_disc(3, center, 9);
        self.paint_disc(2, center, 6);
        self.condition = self.condition.saturating_add(3).min(100);
        // Witness a burrow-dive kill from the
        // watch ring (head/sprinting read from
        // the last tick's stored head).
        if kind == WEASEL_GROUND_WARREN
            && self.witness_cooldown == 0
            && self.in_watch_ring(self.head, false)
        {
            self.witness_cooldown = WEASEL_WITNESS_COOLDOWN;
            self.dive_witnesses =
                self.dive_witnesses.saturating_add(1);
            self.dive_points =
                self.dive_points.saturating_add(WEASEL_DIVE_POINTS);
            events.push(WeaselEvent::DiveWitness {
                points: WEASEL_DIVE_POINTS,
                total: self.dive_witnesses,
            });
        }
        let prey_left = self
            .ground_prey
            .get(self.target_ground)
            .copied()
            .unwrap_or(0);
        let surplus = prey_left >= 35
            && (matches!(self.season, Season::Autumn | Season::Winter)
                || self.hunger <= 25);
        let dance_first =
            hash(self.seed ^ self.kills, 777).is_multiple_of(4);
        if dance_first {
            self.begin_dance(events);
            // After the dance it will cache or
            // eat (carrying flag remembers).
            self.carrying = surplus
                && self.larder < WEASEL_LARDER_MAX;
            if !self.carrying {
                self.hunger = self.hunger.saturating_sub(40);
            }
            return;
        }
        if surplus && self.larder < WEASEL_LARDER_MAX {
            // Carry it home to the larder.
            self.carrying = true;
            self.activity = ACT_HOME;
            self.target = self.den;
            self.set_resident_mood(WeaselMood::Carrying);
        } else {
            self.hunger = self.hunger.saturating_sub(45);
            self.activity = ACT_EAT;
            self.activity_ticks = 40;
            self.set_resident_mood(WeaselMood::Feeding);
        }
    }

    fn on_escape(&mut self, events: &mut Vec<WeaselEvent>) {
        self.escapes = self.escapes.saturating_add(1);
        if let Some(prey) =
            self.ground_prey.get_mut(self.target_ground)
        {
            *prey = prey.saturating_sub(1);
        }
        self.hunt_bouts = self.hunt_bouts.saturating_add(1);
        // A few bouts per ground, then on
        // around the circuit or home.
        if self.hunt_bouts < 3 && self.hunger >= 25 {
            
            let kind = self
                .ground_kinds
                .get(self.target_ground)
                .copied()
                .unwrap_or(0);
            self.hunts = self.hunts.saturating_add(1);
            events.push(WeaselEvent::HuntBout {
                ground: kind,
                hunts: self.hunts,
            });
            if kind == WEASEL_GROUND_WARREN {
                self.activity = ACT_DIVE;
                self.activity_ticks = WEASEL_DIVE_TICKS;
                self.underground = true;
                self.dives = self.dives.saturating_add(1);
                self.set_resident_mood(WeaselMood::Underground);
                events.push(WeaselEvent::BurrowDive {
                    dives: self.dives,
                });
            } else {
                self.activity = ACT_HUNT;
                self.activity_ticks = 45;
                if kind == WEASEL_GROUND_MEADOW {
                    self.pounces =
                        self.pounces.saturating_add(1);
                }
                self.set_resident_mood(WeaselMood::Hunting);
            }
        } else {
            self.move_on();
        }
    }

    /// After eating (kill or larder): hunt on
    /// if still hungry and the hours allow,
    /// else rest or head home.
    fn after_meal(&mut self, phase: SunPhase) {
        if self.center == self.larder_pos
            || self.center == self.den
        {
            self.activity = ACT_REST;
            self.rest_timer = 30;
            self.center = self.den;
            return;
        }
        if self.hunger >= 40
            && weasel_activity(phase) >= 550
        {
            self.move_on();
        } else {
            self.activity = ACT_HOME;
            self.target = self.den;
            self.carrying = false;
        }
    }

    /// Next ground on the circuit, or home
    /// when the outing has run its course.
    fn move_on(&mut self) {
        if self.grounds_visited >= 4 || self.hunger <= 15 {
            self.activity = ACT_HOME;
            self.target = self.den;
            self.carrying = false;
            return;
        }
        self.set_out();
    }

    fn arrive_home(&mut self, events: &mut Vec<WeaselEvent>) {
        self.returns = self.returns.saturating_add(1);
        if self.carrying {
            self.carrying = false;
            self.larder =
                self.larder.saturating_add(1).min(WEASEL_LARDER_MAX);
            self.caches = self.caches.saturating_add(1);
            self.hunger = self.hunger.saturating_sub(10);
            events.push(WeaselEvent::Cached {
                larder: self.larder,
                caches: self.caches,
            });
        }
        events.push(WeaselEvent::Returned {
            returns: self.returns,
        });
        self.activity = ACT_REST;
        self.rest_timer = 60;
        self.underground = true;
        self.center = self.den;
        self.grounds_visited = 0;
        self.set_resident_mood(WeaselMood::Denning);
    }

    fn begin_dance(&mut self, events: &mut Vec<WeaselEvent>) {
        self.activity = ACT_DANCE;
        self.activity_ticks = WEASEL_DANCE_TICKS;
        self.dance_witnessed = false;
        self.underground = false;
        self.dances = self.dances.saturating_add(1);
        self.set_resident_mood(WeaselMood::Dancing);
        events.push(WeaselEvent::WarDance {
            dances: self.dances,
        });
    }

    /// The war-dance (and courtship dance):
    /// frenzied twisting leaps around the
    /// spot, coat-sign and scent flung wide,
    /// nearby prey mesmerised for the next
    /// hunt. Witnessed from the watch ring.
    fn dance(
        &mut self,
        phase: SunPhase,
        events: &mut Vec<WeaselEvent>,
    ) {
        let courtship = self.activity == ACT_COURT;
        if !self.dance_witnessed
            && self.in_watch_ring(self.head, false)
        {
            self.dance_witnessed = true;
            self.dance_witnesses =
                self.dance_witnesses.saturating_add(1);
            self.dance_points = self
                .dance_points
                .saturating_add(WEASEL_DANCE_POINTS);
            events.push(WeaselEvent::DanceWitness {
                points: WEASEL_DANCE_POINTS,
                total: self.dance_witnesses,
            });
        }
        // Twist around the dance floor.
        if self.ticks.is_multiple_of(6) {
            let ring = [
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
            ];
            let step =
                usize::try_from(self.ticks / 6).unwrap_or(0)
                    % ring.len();
            let (dx, dy) = ring[step];
            let anchor = if courtship {
                self.den
            } else {
                self.target
            };
            self.center = self.clamp_interior(
                i32::from(anchor.x) + dx,
                i32::from(anchor.y) + dy,
            );
            let center = self.center;
            self.paint_at(2, center, 7);
            self.paint_at(1, center, 6);
            if self.snow_cover >= 30 {
                self.paint_at(4, center, 8);
            }
        }
        self.set_resident_mood(WeaselMood::Dancing);
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            return;
        }
        // Mesmerised prey, then cache/eat/on.
        self.mesmerised = 400;
        if courtship {
            self.set_out();
        } else if self.carrying {
            self.activity = ACT_HOME;
            self.target = self.den;
        } else {
            self.activity = ACT_EAT;
            self.activity_ticks = 35;
            self.center = self.target;
            let _ = phase;
        }
    }

    /// The player's verbs: witness the ermine,
    /// read scent sign, follow a hunting run,
    /// tour the hunting grounds. (Dive-kill
    /// and dance witnesses fire in `on_kill`
    /// and `dance`, where the moment happens.)
    fn player_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<WeaselEvent>,
    ) {
        // Ermine witness: white coat, snow on
        // the ground, quiet company in the ring.
        if self.coat_white >= WEASEL_ERMINE_WHITE
            && self.snow_cover >= 40
            && !self.underground
            && self.ermine_cooldown == 0
            && self.in_watch_ring(head, sprinting)
        {
            self.ermine_cooldown = WEASEL_WITNESS_COOLDOWN;
            self.ermine_witnesses =
                self.ermine_witnesses.saturating_add(1);
            self.ermine_points = self
                .ermine_points
                .saturating_add(WEASEL_ERMINE_POINTS);
            events.push(WeaselEvent::ErmineWitness {
                points: WEASEL_ERMINE_POINTS,
                total: self.ermine_witnesses,
            });
        }
        // Tour: head at each hunting ground.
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
                self.tour_points.saturating_add(WEASEL_TOUR_POINTS);
            events.push(WeaselEvent::GroundTour {
                points: WEASEL_TOUR_POINTS,
                total: self.tours,
            });
        }
        // Sign: stand on fresh scent, quietly.
        let scent = self.scent_at(head);
        if scent >= WEASEL_SIGN_FRESH && !sprinting {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= WEASEL_SIGN_TICKS
                && self.sign_cooldown == 0
            {
                self.sign_cooldown = WEASEL_WITNESS_COOLDOWN;
                self.sign_ticks = 0;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(WEASEL_SIGN_POINTS);
                events.push(WeaselEvent::SignRead {
                    points: WEASEL_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else {
            self.sign_ticks = self.sign_ticks.saturating_sub(2);
        }
        // Follow: run the hunting run.
        let run = self.run_at(head);
        let moved = self.prev_head.is_some_and(|prev| prev != head);
        if run >= WEASEL_RUN_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
                self.follow_peak = self.follow_peak.max(run);
            }
        } else {
            if self.follow_cells >= WEASEL_RUN_FOLLOW_MIN {
                let points = weasel_run_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                let cells = self.follow_cells;
                self.run_follows =
                    self.run_follows.saturating_add(1);
                self.run_points =
                    self.run_points.saturating_add(points);
                events.push(WeaselEvent::RunFollowed {
                    points,
                    cells,
                    total: self.run_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
    }

    /// Terminal mark at a cell: the household
    /// by coat, den, larder, grounds, posts,
    /// scent, coat-sign, prey alarm, snow
    /// tracks, and the worn runs.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.weasel_at(point) {
            return Some(match role {
                WeaselRole::Resident => match self.coat() {
                    WeaselCoat::Ermine => 'ẅ',
                    WeaselCoat::Moulting => 'ŵ',
                    WeaselCoat::Brown => 'w',
                },
                WeaselRole::Mate => 'µ',
                WeaselRole::Kit => '¸',
            });
        }
        if self.is_den(point) {
            return Some('⌂');
        }
        if self.is_larder(point) {
            return Some('▣');
        }
        if let Some(kind) = self.ground_kind_at(point) {
            return Some(match kind {
                WEASEL_GROUND_WARREN => '◍',
                WEASEL_GROUND_MEADOW => '❧',
                WEASEL_GROUND_HEDGEROW => '♧',
                WEASEL_GROUND_WALL => '▦',
                WEASEL_GROUND_MARSH => '≈',
                _ => '♣',
            });
        }
        if self.prey_alarm_at(point) >= 8 {
            return Some('!');
        }
        if self.scent_at(point) >= WEASEL_SIGN_FRESH {
            return Some('§');
        }
        if self.is_post(point) {
            return Some('†');
        }
        if self.snow_tracks_at(point) >= 6 {
            return Some('∴');
        }
        if self.coat_sign_at(point) >= 7 {
            return Some('∿');
        }
        match self.run_at(point) {
            7..=9 => Some('╎'),
            4..=6 => Some('┊'),
            1..=3 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (household, den, and larder do;
    /// runs and sign do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.weasel_at(point).is_some()
            || self.is_den(point)
            || self.is_larder(point)
    }

    /// Glyph colour at a cell: chestnut brown
    /// or ermine white for the resident,
    /// hedgerow browns and greens below.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(role) = self.weasel_at(point) {
            return Some(match role {
                WeaselRole::Resident => match self.coat() {
                    WeaselCoat::Ermine => (242, 242, 246),
                    WeaselCoat::Moulting => (196, 160, 128),
                    WeaselCoat::Brown => (150, 95, 55),
                },
                WeaselRole::Mate => (170, 115, 70),
                WeaselRole::Kit => (205, 165, 120),
            });
        }
        if self.is_den(point) {
            return Some((140, 110, 80));
        }
        if self.is_larder(point) {
            return Some((190, 150, 90));
        }
        if self.is_ground(point) {
            return Some((150, 185, 105));
        }
        if self.prey_alarm_at(point) >= 8 {
            return Some((225, 120, 90));
        }
        if self.scent_at(point) >= WEASEL_SIGN_FRESH {
            return Some((215, 180, 120));
        }
        if self.snow_tracks_at(point) >= 6 {
            return Some((225, 232, 242));
        }
        if self.coat_sign_at(point) >= 7 {
            return Some((230, 220, 205));
        }
        if self.run_at(point) >= WEASEL_RUN_MIN {
            return Some((175, 150, 105));
        }
        if self.run_at(point) > 0 {
            return Some((150, 135, 105));
        }
        None
    }

    /// Web/screenshot wash: resident, den,
    /// grounds, sign, and runs over the board.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.weasel_at(point).is_some() {
            let color = self.color_at(point).unwrap_or((150, 95, 55));
            return Some((color, 0.55));
        }
        if self.is_den(point) {
            return Some(((140, 110, 80), 0.45));
        }
        if self.is_larder(point) {
            return Some(((190, 150, 90), 0.4));
        }
        if self.is_ground(point) {
            return Some(((150, 185, 105), 0.28));
        }
        let alarm = self.prey_alarm_at(point);
        if alarm >= 8 {
            return Some((
                (225, 120, 90),
                f32::from(alarm).mul_add(0.02, 0.08),
            ));
        }
        let scent = self.scent_at(point);
        if scent >= WEASEL_SIGN_FRESH {
            return Some((
                (215, 180, 120),
                f32::from(scent).mul_add(0.015, 0.05),
            ));
        }
        let tracks = self.snow_tracks_at(point);
        if tracks >= 6 {
            return Some(((225, 232, 242), 0.2));
        }
        let run = self.run_at(point);
        if run >= WEASEL_RUN_MIN {
            return Some((
                (175, 150, 105),
                f32::from(run).mul_add(0.02, 0.04),
            ));
        }
        if run > 0 {
            return Some(((150, 135, 105), 0.1));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (residents, mates, kits) = self.household_counts();
        format!(
            "🐾 {} · household {}R {}M {}K present {} · den ({},{}) larder ({},{}) {} prey · grounds {}/{} ({} warren {} meadow {} hedge {} wall {} marsh {} wood) · coat {} {}% snow {}% camo {} hunger {} condition {} · runs {} scent {} hair {} alarm {} tracks {} head-scent {} · hunts {} dives {} kills {} escapes {} dances {} marks {} caches {} meals {} shelters {} freezes {} alarms {} · sign {}/{} follow {} tour {:b} [F3]",
            self.state.tag(),
            residents,
            mates,
            kits,
            self.present,
            self.den.x,
            self.den.y,
            self.larder_pos.x,
            self.larder_pos.y,
            self.larder,
            self.tour_mask.count_ones(),
            self.grounds.len(),
            self.grounds_of_kind(WEASEL_GROUND_WARREN),
            self.grounds_of_kind(WEASEL_GROUND_MEADOW),
            self.grounds_of_kind(WEASEL_GROUND_HEDGEROW),
            self.grounds_of_kind(WEASEL_GROUND_WALL),
            self.grounds_of_kind(WEASEL_GROUND_MARSH),
            self.grounds_of_kind(WEASEL_GROUND_WOODPILE),
            self.coat().name(),
            self.coat_white,
            self.snow_cover,
            self.camo,
            self.hunger,
            self.condition,
            self.run_cells(),
            self.scent_cells(),
            self.coat_sign_cells(),
            self.prey_alarm_cells(),
            self.snow_track_cells(),
            self.head_scent,
            self.hunts,
            self.dives,
            self.kills,
            self.escapes,
            self.dances,
            self.marks,
            self.caches,
            self.larder_meals,
            self.shelters,
            self.freezes,
            self.alarms,
            self.sign_ticks,
            WEASEL_SIGN_TICKS,
            self.follow_cells,
            self.tour_mask,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.dive_witnesses >= 1 {
            "Circuit Keeper"
        } else if self.ermine_witnesses >= 1 {
            "Ermine Witness"
        } else if self.dive_witnesses >= 1 {
            "Warren Witness"
        } else if self.dance_witnesses >= 1 {
            "Dance Witness"
        } else if self.sign_reads >= 1 {
            "Scent Reader"
        } else if self.run_follows >= 2 {
            "Run Follower"
        } else if self.kills >= 1 {
            "Circuit Watcher"
        } else {
            "Hedgerow Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐾 Weasel: {} outing(s), {} bound(s), {} hunt(s), {} burrow dive(s), {} pounce(s), {} kill(s), {} escape(s), {} war-dance(s), {} scent mark(s), {} cache(s), {} larder meal(s), {} courtship(s), {} kit litter(s), {} dispersal(s), {} mate departure(s), {} moult(s), {} shelter(s), {} freeze(s), {} scatter(s), {} return(s), coat {} {}%, larder {}, {} dive witnessing(s) +{} pts, {} dance witnessing(s) +{} pts, {} ermine witnessing(s) +{} pts, {} scent reading(s) +{} pts, {} run(s) followed +{} pts, {} ground tour(s) +{} pts, peak {} present — {}",
            self.outings,
            self.bounds,
            self.hunts,
            self.dives,
            self.pounces,
            self.kills,
            self.escapes,
            self.dances,
            self.marks,
            self.caches,
            self.larder_meals,
            self.courtships,
            self.kits_raised,
            self.dispersals,
            self.mate_departures,
            self.moults,
            self.shelters,
            self.freezes,
            self.alarms,
            self.returns,
            self.coat().name(),
            self.coat_white,
            self.larder,
            self.dive_witnesses,
            self.dive_points,
            self.dance_witnesses,
            self.dance_points,
            self.ermine_witnesses,
            self.ermine_points,
            self.sign_reads,
            self.sign_points,
            self.run_follows,
            self.run_points,
            self.tours,
            self.tour_points,
            self.peak_present,
            self.rank(),
        )]
    }
}

/// Starting prey stock by ground kind: voles
/// plentiful, rabbits fewer and warier.
const fn prey_seed(kind: u8) -> u32 {
    match kind {
        WEASEL_GROUND_WARREN => 45,
        WEASEL_GROUND_MEADOW => 65,
        WEASEL_GROUND_MARSH => 55,
        _ => 50,
    }
}

fn clamp_point(width: u16, height: u16, x: i32, y: i32) -> Point {
    let max_x = i32::from(width).saturating_sub(2).max(1);
    let max_y = i32::from(height).saturating_sub(2).max(1);
    Point {
        x: u16::try_from(x.clamp(1, max_x)).unwrap_or(1),
        y: u16::try_from(y.clamp(1, max_y)).unwrap_or(1),
    }
}

/// One cell toward `target`, alternating axes
/// by parity so runs read as travelled routes.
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
    /// weasel fields if they are stale.
    pub fn ensure_weasel(&mut self) {
        self.ensure_crane();
        self.weasel.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the weasel marks (F3), with audio,
    /// narration, and chat confirmation like
    /// every view verb.
    pub fn toggle_weasel_view(&mut self) -> bool {
        self.ensure_weasel();
        let view = self.weasel.toggle_view();
        self.emit_audio(AudioEvent::Weasel {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Weasel,
            if view {
                format!(
                    "Weasel view on: the resident is {}, coat {} at {} percent white, den at ({}, {}) with {} hunting grounds and {} prey in the larder; witness a burrow-dive kill, the war-dance, and the ermine in snow quietly, read fresh scent sign, follow the hunting runs, and tour the grounds in one outing",
                    self.weasel.state.name(),
                    self.weasel.coat().name(),
                    self.weasel.coat_white,
                    self.weasel.den.x,
                    self.weasel.den.y,
                    self.weasel.grounds.len(),
                    self.weasel.larder,
                )
            } else {
                "Weasel view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Weasel: circuit marks {} (F3 toggles; witness dive/dance/ermine, read scent, tour the grounds).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Weasel tick (see `weasel.rs`): the
    /// resident under the final flora, flame,
    /// terrain, frost, water, and rabbit
    /// population of the tick, wary of fox,
    /// owl, and lynx, after the crane and
    /// before the Chronicle. Burrow dives bolt
    /// real rabbits in the Rabbit Engine.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_weasel(&mut self) {
        if self.state != GameState::Playing
            || !WeaselEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_weasel();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Predators the resident answers: foxes
        // on the ground, owls overhead, the lynx
        // in the cover.
        let mut predators: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        predators
            .extend(self.owl.population.iter().map(|owl| owl.pos));
        predators.extend(
            self.lynx
                .household
                .iter()
                .filter(|lynx| lynx.out)
                .map(|lynx| lynx.pos),
        );
        // Rabbit density per cell from the actual
        // population, so the warren ground is
        // founded where rabbits really live.
        let cells =
            usize::from(self.width) * usize::from(self.height);
        let mut rabbits = vec![0u8; cells];
        for rabbit in &self.rabbit.population {
            let idx = usize::from(rabbit.pos.y)
                * usize::from(self.width)
                + usize::from(rabbit.pos.x);
            if let Some(cell) = rabbits.get_mut(idx) {
                *cell = cell.saturating_add(1).min(9);
            }
        }
        let rabbit_alarm = self.rabbit.alarm_permille;
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let fields = WeaselFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            rabbits: &rabbits,
        };
        let events = self.weasel.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            rabbit_alarm,
            fields,
        );
        // Burrow dives bolt the colony: rabbits
        // near a dived warren bolt for cover.
        let alarms: Vec<Point> =
            std::mem::take(&mut self.weasel.pending_rabbit_alarm);
        for pos in alarms {
            for rabbit in &mut self.rabbit.population {
                if manhattan(rabbit.pos, pos) <= 4 {
                    rabbit.bolted = rabbit.bolted.max(60);
                }
            }
        }
        for event in events {
            match event {
                WeaselEvent::Founded { grounds } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "A weasel claimed a den on dry covered ground, with a larder niche and {grounds} hunting grounds on its scent-marked circuit"
                        ),
                    );
                },
                WeaselEvent::MateArrived { courtships } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The mate arrived on the circuit for the breeding season ({courtships} courtship(s) this run)"
                        ),
                    );
                },
                WeaselEvent::MateLeft { departures } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The mate left the circuit after breeding ({departures} departure(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Courtship { courtships } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐾 COURTSHIP DANCE".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The pair danced the courtship dance around the den ({courtships} courtship(s) this run)"
                        ),
                    );
                },
                WeaselEvent::KitsBorn { kits } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "{kits} kit(s) in the den this summer"
                        ),
                    );
                },
                WeaselEvent::Dispersed { dispersals } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "A young weasel dispersed off the circuit to find its own ground ({dispersals} dispersal(s) this run)"
                        ),
                    );
                },
                WeaselEvent::MoultBegun { white } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The moult began: the coat is turning, {white} percent white"
                        ),
                    );
                },
                WeaselEvent::ErmineComplete { white } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐾 ERMINE".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The coat is ermine-white but for the tail tip ({white} percent white)"
                        ),
                    );
                },
                WeaselEvent::BrownComplete { white } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The coat came back to summer brown ({white} percent white)"
                        ),
                    );
                },
                WeaselEvent::HuntBout { ground, hunts } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The weasel settled to hunt the {} ({hunts} hunt(s) this run)",
                            weasel_ground_name(ground)
                        ),
                    );
                },
                WeaselEvent::BurrowDive { dives } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐾 DOWN THE BURROW".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The weasel dived into the warren and vanished underground; rabbits bolted and thumped ({dives} dive(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Emerged { kills, caught } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: if caught { 11 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        if caught {
                            format!(
                                "It emerged from the warren with a rabbit ({kills} kill(s) this run)"
                            )
                        } else {
                            format!(
                                "It emerged from the warren empty-mouthed, earth on its whiskers ({kills} kill(s) this run)"
                            )
                        },
                    );
                },
                WeaselEvent::Kill { ground, kills } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "A kill at the {}: a {} taken ({kills} kill(s) this run)",
                            weasel_ground_name(ground),
                            weasel_prey_name(ground)
                        ),
                    );
                },
                WeaselEvent::DiveWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐾 WITNESSED THE DIVE KILL +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Witnessed the burrow-dive kill from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                WeaselEvent::WarDance { dances } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐾 WAR-DANCE".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The war-dance: frenzied twisting leaps that mesmerise nearby prey ({dances} dance(s) this run)"
                        ),
                    );
                },
                WeaselEvent::DanceWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐾 WITNESSED THE WAR-DANCE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Witnessed the war-dance from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                WeaselEvent::ErmineWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐾 ERMINE IN SNOW +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Witnessed the ermine against the snow from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Cached { larder, caches } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "A surplus kill was cached in the larder niche ({larder} prey stored, {caches} cache(s) this run)"
                        ),
                    );
                },
                WeaselEvent::LarderMeal { larder, meals } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "A cached meal eaten from the larder ({larder} prey left, {meals} meal(s) this run)"
                        ),
                    );
                },
                WeaselEvent::ScentMarked { marks } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "A circuit post was freshly scent-marked ({marks} mark(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Sheltered { shelters } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: 2,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐾 SHELTERING".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Storm weather sent the weasel to shelter in the den ({shelters} shelter(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Frozen { freezes } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Frozen still: a predator works the circuit ({freezes} freeze(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Scattered { alarms } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 7,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐾 SCATTERED TO COVER".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The weasel scattered to cover ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                WeaselEvent::SignRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐾 FRESH SCENT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Stood on fresh scent sign and read the circuit: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                WeaselEvent::RunFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐾 RAN THE HUNTING RUN +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Followed a hunting run along the circuit: {cells} cells, +{points} points ({total} run(s) this run)"
                        ),
                    );
                },
                WeaselEvent::GroundTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐾 CIRCUIT COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "Toured every hunting ground in one outing: the circuit is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                WeaselEvent::Returned { returns } => {
                    self.emit_audio(AudioEvent::Weasel {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Weasel,
                        format!(
                            "The weasel came home to the den ({returns} return(s) this run)"
                        ),
                    );
                },
            }
        }
    }
}
