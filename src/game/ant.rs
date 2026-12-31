//! Ant Engine: the forest floor finally has
//! a colony, and the trails a traffic.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the board was full of resident
//! fauna — beaver, bat, otter, wolf, lynx,
//! bear, squirrel, mole, crane, weasel, and
//! boar all working their grounds — but "ant"
//! appeared in no engine. Nothing ran a
//! pheromone trail, nothing farmed aphids for
//! honeydew, nothing carried seeds home and
//! dropped half of them on the way, and no
//! mound warmed itself in the sun while a
//! queen laid eggs in the dark below. The
//! small end of the trophic web was missing:
//! the colony that turns the whole floor over
//! one crumb at a time.
//!
//! The Ant Engine gives the floor that colony:
//!
//! * **A mound and its stations.** A wood-ant
//!   mound of thatch sits on dry, sun-warmed
//!   ground at the cover edge, worked by a
//!   queen, nurses, soldiers, and forager
//!   columns running six foraging stations —
//!   an aphid tree and a honeydew shrub scored
//!   from flora, a seed fall scored from the
//!   Squirrel Engine's actual mast field, a
//!   prey ground scored from the Mole Engine's
//!   actual worm field, a resin pine, and a
//!   fallen-fruit windfall — one of each kind
//!   so no kind crowds out the rest. Pheromone,
//!   trail wear, seed litter, aphid herds,
//!   thatch, and alarm scent are real per-cell
//!   fields that rise and decay at different
//!   rates: pheromone is a rumour that fades
//!   in ticks, a worn trail is a road that
//!   lasts the season.
//! * **The column is the engine.** Foragers
//!   stream out along the trails, harvest at
//!   the stations, and come home laden,
//!   painting the return pheromone stronger
//!   than the outbound scent, so the road
//!   advertises itself. Seed carriers drop
//!   seeds on the way home — myrmecochory —
//!   and dropped seeds queue real Flora
//!   regrowth where they fall, while the seed
//!   fall itself is drawn down from the
//!   squirrels' mast. Aphid herds grow under
//!   tending and pay honeydew; prey pays
//!   protein for the brood; resin keeps the
//!   mound sanitised and sound. Rain washes
//!   the pheromone off the roads and sends
//!   the columns home; storm tears the thatch
//!   and the colony repairs it.
//! * **The year is the colony's.** Spring
//!   wakes the mound and the queen starts
//!   laying; summer brood ecloses, the
//!   population climbs, and on a warm calm
//!   day the alates pour out in a nuptial
//!   flight; autumn is the seed harvest,
//!   stores fattening against the cold;
//!   winter the whole colony clusters deep
//!   in the mound and the roads go quiet
//!   under the snow. A bear, a fox, or a
//!   sprinting snake at the mound raises the
//!   alarm pheromone and the soldiers swarm
//!   out over the thatch, bolting real foxes.
//!   Quiet company in the watch ring
//!   witnesses the laden column, the aphid
//!   milking, the nuptial flight, and the
//!   swarm defence; standing on fresh
//!   pheromone reads the road; following a
//!   worn trail pays by span; and touring
//!   every station in one outing latches the
//!   round.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same colony, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Foraging stations on the colony's round.
pub const ANT_STATIONS: u32 = 6;
/// Threat distance from the mound that
/// raises the alarm pheromone.
pub const ANT_ALARM_RADIUS: u32 = 4;
/// Ticks the alarm swarm stays poured out.
pub const ANT_ALARM_TICKS: u32 = 120;
/// Ticks between alarm announcements.
pub const ANT_ALARM_COOLDOWN: u32 = 900;
/// Watch ring: beyond alarm, within sight.
pub const ANT_WATCH_MIN: u32 = 3;
pub const ANT_WATCH_MAX: u32 = 10;
/// Points witnessing the laden column pays.
pub const ANT_COLUMN_POINTS: u32 = 15;
/// Points witnessing aphid milking pays.
pub const ANT_APHID_POINTS: u32 = 14;
/// Points witnessing the nuptial flight.
pub const ANT_NUPTIAL_POINTS: u32 = 18;
/// Points witnessing the swarm defence.
pub const ANT_SWARM_POINTS: u32 = 16;
/// Fresh pheromone ticks reading takes.
pub const ANT_SIGN_TICKS: u32 = 25;
/// Points standing on fresh pheromone pays.
pub const ANT_SIGN_POINTS: u32 = 8;
/// Pheromone strength that counts as fresh.
pub const ANT_SIGN_FRESH: u8 = 6;
/// Ticks until a verb can be kept again.
pub const ANT_WITNESS_COOLDOWN: u32 = 600;
/// Trail wear that counts as a worn trail.
pub const ANT_TRAIL_MIN: u8 = 4;
/// Trail cells a followed trail must span.
pub const ANT_TRAIL_FOLLOW_MIN: u32 = 8;
/// Points completing the stations tour.
pub const ANT_TOUR_POINTS: u32 = 14;
/// How far from the mound stations reach.
pub const ANT_TERRITORY_RADIUS: u32 = 30;
/// Ticks a harvest at a station lasts.
pub const ANT_HARVEST_TICKS: u32 = 40;
/// Ticks between forager steps on a trail.
pub const ANT_MOVE_EVERY: u32 = 3;
/// Ticks a nuptial flight stays in the air.
pub const ANT_FLIGHT_TICKS: u32 = 240;
/// Ticks between nuptial flights.
pub const ANT_FLIGHT_COOLDOWN: u32 = 2400;
/// Mound integrity that counts as sound.
pub const ANT_MOUND_SOUND: u32 = 85;
/// Station kinds, one of each on the round.
pub const ANT_STATION_APHID: u8 = 0;
pub const ANT_STATION_SEED: u8 = 1;
pub const ANT_STATION_PREY: u8 = 2;
pub const ANT_STATION_RESIN: u8 = 3;
pub const ANT_STATION_FRUIT: u8 = 4;
pub const ANT_STATION_HONEYDEW: u8 = 5;

/// What the colony is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AntEngineState {
    /// No colony founded yet.
    #[default]
    Searching,
    /// Clustered deep in the mound.
    Clustered,
    /// Columns out on the trails.
    Foraging,
    /// Aphid herds being milked.
    Tending,
    /// Alates in the air.
    Flying,
    /// Soldiers poured out on the thatch.
    Swarming,
    /// Sheltering from storm or rain.
    Sheltering,
    /// Thatch repair under way.
    Repairing,
}

impl AntEngineState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a mound site",
            Self::Clustered => "clustered deep in the mound",
            Self::Foraging => "columns out on the trails",
            Self::Tending => "milking the aphid herds",
            Self::Flying => "alates in nuptial flight",
            Self::Swarming => "soldiers swarming the thatch",
            Self::Sheltering => "sheltering from the weather",
            Self::Repairing => "repairing the thatch",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Clustered => "clustered",
            Self::Foraging => "foraging",
            Self::Tending => "tending",
            Self::Flying => "flying",
            Self::Swarming => "swarming",
            Self::Sheltering => "sheltering",
            Self::Repairing => "repairing",
        }
    }
}

/// An individual's place in the colony.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AntRole {
    /// The queen, below in the dark.
    #[default]
    Queen,
    /// A major: mound guard and swarm.
    Soldier,
    /// A media worker on the trails.
    Forager,
    /// A minor tending brood and aphids.
    Nurse,
    /// A winged reproductive, summer only.
    Alate,
}

impl AntRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Queen => "queen",
            Self::Soldier => "soldier",
            Self::Forager => "forager",
            Self::Nurse => "nurse",
            Self::Alate => "alate",
        }
    }
}

/// What one ant is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AntMood {
    /// In the cluster, below.
    #[default]
    Clustered,
    /// Streaming out to a station.
    Outbound,
    /// Harvesting at a station.
    Harvesting,
    /// Coming home laden.
    Laden,
    /// On guard at the mound rim.
    Guarding,
    /// Poured out in the alarm swarm.
    Swarming,
    /// In the nuptial flight.
    Flying,
    /// Hauling thatch for repair.
    Repairing,
    /// Antennating an aphid herd.
    Tending,
}

/// One ant: where it is, its caste, and
/// whether it is out on the board at all.
/// The represented ants are the visible
/// column; the colony's thousands live in
/// the population ledger.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ant {
    pub role: AntRole,
    pub mood: AntMood,
    pub pos: Point,
    /// On the board right now.
    pub present: bool,
    /// Carrying a load home.
    pub laden: bool,
    /// Station this ant is working.
    pub station: u8,
    /// Ticks left in the current bout.
    pub busy_ticks: u32,
    /// Trips picked this run (hash salt).
    pub picks: u32,
}

impl Default for Ant {
    fn default() -> Self {
        Self {
            role: AntRole::Queen,
            mood: AntMood::Clustered,
            pos: Point::default(),
            present: false,
            laden: false,
            station: 0,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one ant tick reads.
/// All slices are row-major board cells;
/// short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct AntFields<'a> {
    /// Flora density per cell (cover, aphids).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (dry ground).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (dry mound).
    pub depth: &'a [u8],
    /// Mast per cell, from the Squirrel
    /// Engine's actual mast field: the
    /// seed fall the columns harvest.
    pub mast: &'a [u8],
    /// Worms per cell, from the Mole Engine's
    /// actual worm field: prey sign.
    pub worms: &'a [u8],
    /// Soil moisture per cell, from the Mole
    /// Engine: prey ground stays damp.
    pub moisture: &'a [u8],
}

impl AntFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.mast.get(idx).copied().unwrap_or(0),
            self.worms.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(4),
        )
    }

    /// Mound quality of a cell: dry, sun-warmed
    /// ground at the cover edge — enough flora
    /// nearby for thatch and aphids, not so
    /// much the mound sits in deep shade;
    /// flame, standing water, and thick ice
    /// hold no mound.
    fn mound_score(&self, idx: usize) -> u32 {
        let (flora, flame, level, ice, depth, ..) = self.at(idx);
        if flame > 0 || depth >= 1 || ice >= 4 {
            return 0;
        }
        let dry = 50;
        let raised = 40u32
            .saturating_sub(u32::from(level.abs_diff(6)) * 5);
        let edge = 44u32
            .saturating_sub(u32::from(flora.abs_diff(5)) * 6);
        dry + raised + edge
    }

    /// Foraging quality of a cell for a station
    /// kind. The seed fall is scored from the
    /// mast the squirrels actually see, the
    /// prey ground from the moles' worms, the
    /// aphid tree wants thick flora, the resin
    /// pine tall cover on dry ground, the
    /// windfall gentle covered ground, and the
    /// honeydew shrub damp low cover.
    fn station_score(&self, idx: usize, kind: u8) -> u32 {
        let (flora, flame, level, ice, depth, mast, worms, moisture) =
            self.at(idx);
        if flame > 0 || ice >= 4 || depth >= 2 {
            return 0;
        }
        match kind {
            ANT_STATION_APHID => {
                u32::from(flora) * 15
                    + u32::from(depth == 0) * 20
            },
            ANT_STATION_SEED => {
                u32::from(mast) * 26
                    + u32::from(flora) * 6
                    + u32::from(depth == 0) * 15
            },
            ANT_STATION_PREY => {
                u32::from(worms) * 24
                    + u32::from(moisture) * 7
                    + u32::from(flora) * 5
            },
            ANT_STATION_RESIN => {
                u32::from(flora) * 12
                    + u32::from(level) * 4
                    + u32::from(depth == 0) * 20
            },
            ANT_STATION_FRUIT => {
                let gentle = 40u32.saturating_sub(
                    u32::from(level.abs_diff(4)) * 5,
                );
                u32::from(flora) * 10 + gentle
                    + u32::from(depth == 0) * 15
            },
            _ => {
                // Honeydew shrub: damp low cover.
                let low = 30u32
                    .saturating_sub(u32::from(level) * 3);
                u32::from(flora) * 11
                    + u32::from(moisture) * 6
                    + low
            },
        }
    }
}

/// Whether the columns are out in this
/// weather.
///
/// Storm, gale, and hard rain wash
/// the pheromone off the roads and send the
/// colony in; fog, frost, and snowfall it
/// works through at a trickle, and winter
/// closes the roads entirely.
#[must_use]
pub const fn ant_forages(front: Front, season: Season) -> bool {
    !matches!(season, Season::Winter)
        && !matches!(front, Front::Storm | Front::Gale | Front::Rain)
}

/// Activity permille by sun phase and season:
/// a sun-warmed, day-working colony, busiest
/// at midday when the mound is warm, a
/// trickle at dawn and dusk, clustered at
/// night, and shut down for winter.
#[must_use]
pub const fn ant_activity(phase: SunPhase, season: Season) -> u32 {
    if matches!(season, Season::Winter) {
        return 0;
    }
    let base = match phase {
        SunPhase::Day => 1000,
        SunPhase::Dawn => 450,
        SunPhase::Dusk => 550,
        SunPhase::Night => 80,
    };
    match season {
        Season::Summer => base,
        Season::Spring => base * 3 / 4,
        Season::Autumn => base * 7 / 8,
        Season::Winter => 0,
    }
}

/// Name of a foraging station kind.
#[must_use]
pub const fn ant_station_name(kind: u8) -> &'static str {
    match kind {
        ANT_STATION_APHID => "aphid tree",
        ANT_STATION_SEED => "seed fall",
        ANT_STATION_PREY => "prey ground",
        ANT_STATION_RESIN => "resin pine",
        ANT_STATION_FRUIT => "fallen fruit",
        _ => "honeydew shrub",
    }
}

/// What a laden forager carries home from
/// a station kind.
#[must_use]
pub const fn ant_food_name(kind: u8) -> &'static str {
    match kind {
        ANT_STATION_SEED => "seeds",
        ANT_STATION_PREY => "prey",
        ANT_STATION_RESIN => "resin",
        ANT_STATION_FRUIT => "fruit pulp",
        // Aphid tree and honeydew shrub.
        _ => "honeydew",
    }
}

/// Points for following a worn trail: span,
/// plus deepest wear trusted, capped so one
/// trail cannot outpay a level.
#[must_use]
pub const fn ant_trail_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Colony shape for a seed and season:
/// (population in the ledger, brood,
/// soldiers on the rim, foragers in the
/// represented column).
///
/// Spring wakes a
/// lean colony, summer peaks with brood
/// eclosing, autumn fattens stores and
/// thins the column, winter clusters what
/// is left deep in the mound.
#[must_use]
pub const fn ant_colony(
    seed: u64,
    season: Season,
) -> (u32, u32, u32, u32) {
    let base = 900 + (hash(seed, 271) % 500) as u32;
    match season {
        Season::Spring => (base, base / 4, 4, 16),
        Season::Summer => (base * 5 / 4, base / 3, 5, 20),
        Season::Autumn => (base * 9 / 8, base / 6, 5, 18),
        Season::Winter => (base * 3 / 4, base / 12, 3, 0),
    }
}

/// Harvest success permille for one bout:
/// station stock helps, a worked-out station
/// hurts; aphid herds peak in summer, the
/// seed fall in autumn when the mast drops,
/// and prey whenever the ground is damp.
#[must_use]
pub const fn ant_harvest_chance(
    kind: u8,
    stock: u32,
    season: Season,
) -> u32 {
    let base = match kind {
        ANT_STATION_APHID | ANT_STATION_HONEYDEW => {
            if matches!(season, Season::Summer) {
                640
            } else {
                440
            }
        },
        ANT_STATION_SEED => {
            if matches!(season, Season::Autumn) {
                660
            } else {
                400
            }
        },
        ANT_STATION_PREY => 520,
        ANT_STATION_RESIN => 560,
        _ => 500,
    };
    let stocked = if stock > 80 { 80 } else { stock };
    let chance = base + stocked * 3;
    if chance > 940 { 940 } else { chance }
}

/// Warmth a tick of weather puts into the
/// mound thatch: summer midday bakes it,
/// heatwaves bake it harder, and the brood
/// below develops on the stored sun.
#[must_use]
pub const fn ant_warmth_rate(
    phase: SunPhase,
    season: Season,
    front: Front,
) -> u32 {
    let mut rate = match (season, phase) {
        (Season::Summer, SunPhase::Day) => 3,
        (Season::Summer, _)
        | (Season::Spring | Season::Autumn, SunPhase::Day) => 1,
        _ => 0,
    };
    if matches!(front, Front::Heatwave) {
        rate += 3;
    }
    rate
}

/// The eight cells around a centre, for
/// rim guards, nurses, and alate spirals.
const ANT_RING: [(i32, i32); 8] = [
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
/// colony's only dice: same ground, same
/// mound, same column, same harvest luck.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the ant engine wants
/// announced or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntEvent {
    /// The colony claimed its mound.
    Founded { stations: u32 },
    /// The colony woke for spring.
    Woke { population: u32 },
    /// The colony clustered for winter.
    Clustered { population: u32 },
    /// Brood eclosed into new workers.
    Eclosed { eclosions: u64, population: u32 },
    /// Alates poured out in nuptial flight.
    NuptialFlight { alates: u32 },
    /// The flight ended; queens dispersed.
    FlightEnded { flights: u32 },
    /// A seed dropped on the road home sowed
    /// real flora where it fell.
    SeedSown { drops: u64 },
    /// The aphid herd was milked dry-ish and
    /// the honeydew store crossed a mark.
    HoneydewStored { stores: u32 },
    /// Alarm pheromone: soldiers swarming.
    Alarm { alarms: u32 },
    /// Weather sent the columns in.
    Sheltered { shelters: u32 },
    /// Thatch repair restored the mound.
    Repaired { integrity: u32 },
    /// Quiet company witnessed the column.
    ColumnWitness { points: u32, total: u32 },
    /// Quiet company witnessed the milking.
    AphidWitness { points: u32, total: u32 },
    /// Quiet company witnessed the flight.
    NuptialWitness { points: u32, total: u32 },
    /// Quiet company witnessed the swarm.
    SwarmWitness { points: u32, total: u32 },
    /// Standing on fresh pheromone, read.
    SignRead { points: u32, total: u32 },
    /// A worn trail followed and paid.
    TrailFollowed { points: u32, cells: u32, total: u32 },
    /// Every station toured in one outing.
    StationTour { points: u32, total: u32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/hidden/flying/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct AntEngine {
    /// Ant marks visible (F5 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the colony has been founded.
    pub founded: bool,
    /// The thatch mound cell.
    pub mound: Point,
    /// Foraging stations, one of each kind.
    pub stations: Vec<Point>,
    /// Station kind each station favours.
    pub station_kinds: Vec<u8>,
    /// Stock left at each station.
    pub station_stock: Vec<u32>,
    /// The represented colony: queen,
    /// soldiers, nurses, the column, alates.
    pub colony: Vec<Ant>,
    /// Pheromone freshness 0..=9 per cell.
    pub pheromone: Vec<u8>,
    /// Trail wear 0..=9 per cell.
    pub trail: Vec<u8>,
    /// Seed litter 0..=9 per cell.
    pub seeds: Vec<u8>,
    /// Aphid herd density 0..=9 per cell.
    pub aphids: Vec<u8>,
    /// Thatch litter 0..=9 per cell.
    pub thatch: Vec<u8>,
    /// Alarm scent 0..=9 per cell.
    pub alarm: Vec<u8>,
    /// Dropped seeds whose flora regrowth the
    /// game layer has not yet applied.
    pub pending_flora_boost: Vec<Point>,
    /// Seed-fall cells whose mast draw the
    /// game layer has not yet applied to the
    /// Squirrel Engine's mast field.
    pub pending_mast_dip: Vec<Point>,
    /// Cells a swarm rushed, whose foxes the
    /// game layer has not yet bolted.
    pub pending_predator_scatter: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The colony's state as of the last tick.
    pub state: AntEngineState,
    /// Ants out on the board last tick.
    pub present: u32,
    /// Colony population in the ledger.
    pub population: u32,
    /// Brood being reared below.
    pub brood: u32,
    /// Honeydew store 0..=200.
    pub honeydew: u32,
    /// Seed store 0..=200.
    pub seed_store: u32,
    /// Protein (prey) store 0..=200.
    pub protein: u32,
    /// Resin store 0..=200.
    pub resin: u32,
    /// Colony condition 0..=100.
    pub condition: u32,
    /// Mound thatch integrity 0..=100.
    pub mound_integrity: u32,
    /// Mound warmth 0..=100; stored sun.
    pub mound_warmth: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// The mound cell; the colony's centre.
    pub center: Point,
    /// Whether the colony is clustered in.
    pub hidden: bool,
    /// Whether alates are in the air.
    pub flying: bool,
    /// Alarm level 0..=100 while swarming.
    pub alarm_level: u32,
    /// Pheromone freshness on the head cell.
    pub head_pheromone: u8,
    /// Fresh pheromone ticks kept standing.
    pub sign_ticks: u32,
    /// Trail cells spanned by the current
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Stations visited this outing.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub trips: u64,
    pub laden_returns: u64,
    pub harvests: u64,
    pub honeydew_harvests: u64,
    pub seed_harvests: u64,
    pub prey_harvests: u64,
    pub resin_harvests: u64,
    pub fruit_harvests: u64,
    pub seed_drops: u64,
    pub flora_boosts: u64,
    pub mast_dips: u64,
    pub eggs: u64,
    pub eclosions: u64,
    pub nuptial_flights: u32,
    pub alates_launched: u32,
    pub alarms: u32,
    pub swarms: u32,
    pub shelters: u32,
    pub repairs: u64,
    pub wakes: u32,
    pub clusterings: u32,
    pub peak_present: u32,
    pub column_witnesses: u32,
    pub column_points: u32,
    pub aphid_witnesses: u32,
    pub aphid_points: u32,
    pub nuptial_witnesses: u32,
    pub nuptial_points: u32,
    pub swarm_witnesses: u32,
    pub swarm_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub trail_follows: u32,
    pub trail_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_season: Option<Season>,
    season_ticks: u32,
    alarm_timer: u32,
    alarm_point: Point,
    flight_timer: u32,
    flight_cooldown: u32,
    witness_cooldown: u32,
    aphid_cooldown: u32,
    nuptial_cooldown: u32,
    swarm_cooldown: u32,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    shelter_cooldown: u32,
    sown_cooldown: u32,
    honeydew_mark: u32,
    egg_timer: u32,
    repair_timer: u32,
}

impl Default for AntEngine {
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
            mound: Point::default(),
            stations: Vec::new(),
            station_kinds: Vec::new(),
            station_stock: Vec::new(),
            colony: Vec::new(),
            pheromone: Vec::new(),
            trail: Vec::new(),
            seeds: Vec::new(),
            aphids: Vec::new(),
            thatch: Vec::new(),
            alarm: Vec::new(),
            pending_flora_boost: Vec::new(),
            pending_mast_dip: Vec::new(),
            pending_predator_scatter: Vec::new(),
            generated: false,
            head: Point::default(),
            state: AntEngineState::Searching,
            present: 0,
            population: 0,
            brood: 0,
            honeydew: 40,
            seed_store: 30,
            protein: 25,
            resin: 10,
            condition: 60,
            mound_integrity: 90,
            mound_warmth: 40,
            season: Season::Spring,
            center: Point::default(),
            hidden: true,
            flying: false,
            alarm_level: 0,
            head_pheromone: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            trips: 0,
            laden_returns: 0,
            harvests: 0,
            honeydew_harvests: 0,
            seed_harvests: 0,
            prey_harvests: 0,
            resin_harvests: 0,
            fruit_harvests: 0,
            seed_drops: 0,
            flora_boosts: 0,
            mast_dips: 0,
            eggs: 0,
            eclosions: 0,
            nuptial_flights: 0,
            alates_launched: 0,
            alarms: 0,
            swarms: 0,
            shelters: 0,
            repairs: 0,
            wakes: 0,
            clusterings: 0,
            peak_present: 0,
            column_witnesses: 0,
            column_points: 0,
            aphid_witnesses: 0,
            aphid_points: 0,
            nuptial_witnesses: 0,
            nuptial_points: 0,
            swarm_witnesses: 0,
            swarm_points: 0,
            sign_reads: 0,
            sign_points: 0,
            trail_follows: 0,
            trail_points: 0,
            tours: 0,
            tour_points: 0,
            toggles: 0,
            prev_head: None,
            prev_season: None,
            season_ticks: 0,
            alarm_timer: 0,
            alarm_point: Point::default(),
            flight_timer: 0,
            flight_cooldown: 0,
            witness_cooldown: 0,
            aphid_cooldown: 0,
            nuptial_cooldown: 0,
            swarm_cooldown: 0,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            shelter_cooldown: 0,
            sown_cooldown: 0,
            honeydew_mark: 0,
            egg_timer: 0,
            repair_timer: 0,
        }
    }
}

impl AntEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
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
            &mut self.pheromone,
            &mut self.trail,
            &mut self.seeds,
            &mut self.aphids,
            &mut self.thatch,
            &mut self.alarm,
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
    pub fn pheromone_at(&self, point: Point) -> u8 {
        Self::field_at(&self.pheromone, self.index(point))
    }

    #[must_use]
    pub fn trail_at(&self, point: Point) -> u8 {
        Self::field_at(&self.trail, self.index(point))
    }

    #[must_use]
    pub fn seeds_at(&self, point: Point) -> u8 {
        Self::field_at(&self.seeds, self.index(point))
    }

    #[must_use]
    pub fn aphids_at(&self, point: Point) -> u8 {
        Self::field_at(&self.aphids, self.index(point))
    }

    #[must_use]
    pub fn thatch_at(&self, point: Point) -> u8 {
        Self::field_at(&self.thatch, self.index(point))
    }

    #[must_use]
    pub fn alarm_at(&self, point: Point) -> u8 {
        Self::field_at(&self.alarm, self.index(point))
    }

    #[must_use]
    pub fn is_mound(&self, point: Point) -> bool {
        self.founded && point == self.mound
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

    /// The caste of an ant out at a cell, if
    /// any; laden foragers read as foragers
    /// here and carry their load in `laden`.
    #[must_use]
    pub fn ant_at(&self, point: Point) -> Option<AntRole> {
        self.colony
            .iter()
            .find(|ant| ant.present && ant.pos == point)
            .map(|ant| ant.role)
    }

    /// Whether a laden forager is at a cell.
    #[must_use]
    pub fn laden_at(&self, point: Point) -> bool {
        self.colony.iter().any(|ant| {
            ant.present && ant.laden && ant.pos == point
        })
    }

    /// Colony counts by caste, out on the
    /// board: (soldiers, foragers, nurses,
    /// alates). The queen stays below.
    #[must_use]
    pub fn colony_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0u32, 0u32, 0u32, 0u32);
        for ant in &self.colony {
            if !ant.present {
                continue;
            }
            match ant.role {
                AntRole::Soldier => counts.0 += 1,
                AntRole::Forager => counts.1 += 1,
                AntRole::Nurse => counts.2 += 1,
                AntRole::Alate => counts.3 += 1,
                AntRole::Queen => {},
            }
        }
        counts
    }

    /// Laden foragers currently on the road.
    #[must_use]
    pub fn laden_count(&self) -> u32 {
        u32::try_from(
            self.colony
                .iter()
                .filter(|ant| ant.present && ant.laden)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    fn count_cells(field: &[u8], min: u8) -> u32 {
        u32::try_from(field.iter().filter(|&&v| v >= min).count())
            .unwrap_or(u32::MAX)
    }

    #[must_use]
    pub fn pheromone_cells(&self) -> u32 {
        Self::count_cells(&self.pheromone, 1)
    }

    #[must_use]
    pub fn fresh_pheromone_cells(&self) -> u32 {
        Self::count_cells(&self.pheromone, ANT_SIGN_FRESH)
    }

    #[must_use]
    pub fn trail_cells(&self) -> u32 {
        Self::count_cells(&self.trail, ANT_TRAIL_MIN)
    }

    #[must_use]
    pub fn seed_cells(&self) -> u32 {
        Self::count_cells(&self.seeds, 1)
    }

    #[must_use]
    pub fn aphid_cells(&self) -> u32 {
        Self::count_cells(&self.aphids, 1)
    }

    #[must_use]
    pub fn thatch_cells(&self) -> u32 {
        Self::count_cells(&self.thatch, 1)
    }

    #[must_use]
    pub fn alarm_cells(&self) -> u32 {
        Self::count_cells(&self.alarm, 1)
    }

    /// Paint fresh pheromone on a cell (the
    /// sign verb's staging hook).
    pub fn set_pheromone(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.pheromone.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    /// Paint worn trail on a cell (the follow
    /// verb's staging hook).
    pub fn set_trail(&mut self, point: Point, strength: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.trail.get_mut(idx)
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

    /// Paint one field by code: 0 pheromone,
    /// 1 trail, 2 seeds, 3 aphids, 4 thatch,
    /// 5 alarm.
    fn paint_at(&mut self, which: u8, point: Point, strength: u8) {
        let Some(idx) = self.index(point) else {
            return;
        };
        let field = match which {
            0 => &mut self.pheromone,
            1 => &mut self.trail,
            2 => &mut self.seeds,
            3 => &mut self.aphids,
            4 => &mut self.thatch,
            _ => &mut self.alarm,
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

    /// Drive a worn, scented road between two
    /// cells: an L-shaped trail with pheromone
    /// laid over it, the way a column's first
    /// scouts found it.
    fn drive_trail(&mut self, from: Point, to: Point, strength: u8) {
        let mut x = i32::from(from.x);
        let mut y = i32::from(from.y);
        let tx = i32::from(to.x);
        let ty = i32::from(to.y);
        loop {
            let point = self.clamp_interior(x, y);
            self.paint_at(1, point, strength);
            self.paint_at(0, point, strength.saturating_sub(1));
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
    /// with hash jitter so equal ground breaks
    /// differently per seed, a minimum distance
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
                && manhattan(point, anchor) > ANT_TERRITORY_RADIUS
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

    /// Found the colony: mound on dry sun-warmed
    /// cover-edge ground, one station of each
    /// kind within reach, worn scented roads
    /// driven between them, thatch heaped on
    /// the mound, aphid herds and seed litter
    /// seeded at their stations, and the
    /// represented colony mustered.
    fn found(&mut self, season: Season, fields: AntFields<'_>) {
        self.mound = self.best_site(1, &[], 0, None, |idx| {
            fields.mound_score(idx)
        });
        self.center = self.mound;
        self.stations.clear();
        self.station_kinds.clear();
        self.station_stock.clear();
        for kind in 0..6u8 {
            let mut avoid = vec![self.mound];
            avoid.extend(self.stations.iter().copied());
            let station = self.best_site(
                10 + usize::from(kind),
                &avoid,
                4,
                Some(self.mound),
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
            self.drive_trail(self.mound, station, 6);
        }
        self.paint_disc(4, self.mound, 2, 9);
        self.paint_at(4, self.mound, 9);
        for (i, &station) in self.stations.clone().iter().enumerate() {
            match self.station_kinds[i] {
                ANT_STATION_APHID | ANT_STATION_HONEYDEW => {
                    self.paint_disc(3, station, 1, 8);
                },
                ANT_STATION_SEED => {
                    self.paint_disc(2, station, 1, 7);
                },
                _ => {},
            }
        }
        let (population, brood, _, _) =
            ant_colony(self.seed, season);
        self.population = population;
        self.brood = brood;
        self.build_colony();
        self.founded = true;
        self.prev_season = Some(season);
        self.season = season;
    }

    /// Muster the represented colony: queen
    /// below, soldiers on the rim, nurses at
    /// the mound, foragers already strung out
    /// along the roads, alates waiting for
    /// summer below.
    fn build_colony(&mut self) {
        self.colony.clear();
        self.colony.push(Ant {
            role: AntRole::Queen,
            mood: AntMood::Clustered,
            pos: self.mound,
            present: false,
            ..Ant::default()
        });
        for i in 0..5i32 {
            let pos = self.ring_pos(i, 1);
            self.colony.push(Ant {
                role: AntRole::Soldier,
                mood: AntMood::Guarding,
                pos,
                present: true,
                picks: u32::try_from(i).unwrap_or(0),
                ..Ant::default()
            });
        }
        for i in 0..4i32 {
            let pos = self.ring_pos(i + 2, 1);
            self.colony.push(Ant {
                role: AntRole::Nurse,
                mood: AntMood::Tending,
                pos,
                present: true,
                station: ANT_STATION_APHID,
                picks: u32::try_from(i).unwrap_or(0),
                ..Ant::default()
            });
        }
        for i in 0..20usize {
            let station = i % self.stations.len().max(1);
            let target = self
                .stations
                .get(station)
                .copied()
                .unwrap_or(self.mound);
            // String the column out along its road
            // so the first frame already traffics.
            let span = manhattan(self.mound, target).max(1);
            let along = u32::try_from(i).unwrap_or(0) * 3 % span;
            let mut pos = self.mound;
            for _ in 0..along {
                pos = Self::step_toward(pos, target, i);
            }
            self.colony.push(Ant {
                role: AntRole::Forager,
                mood: AntMood::Outbound,
                pos,
                present: true,
                station: u8::try_from(station).unwrap_or(0),
                picks: u32::try_from(i).unwrap_or(0),
                ..Ant::default()
            });
        }
        for i in 0..6usize {
            self.colony.push(Ant {
                role: AntRole::Alate,
                mood: AntMood::Clustered,
                pos: self.mound,
                present: false,
                picks: u32::try_from(i).unwrap_or(0),
                ..Ant::default()
            });
        }
    }

    fn ring_pos(&self, i: i32, radius: i32) -> Point {
        let (dx, dy) = ANT_RING[usize::try_from(i.rem_euclid(8)).unwrap_or(0)];
        self.clamp_interior(
            i32::from(self.mound.x) + dx * radius,
            i32::from(self.mound.y) + dy * radius,
        )
    }

    /// One greedy step toward a target,
    /// preferring the longer axis, salted so
    /// the column does not march in lockstep.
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
            self.colony.iter().filter(|ant| ant.present).count(),
        )
        .unwrap_or(u32::MAX)
    }

    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<AntEvent>,
    ) {
        self.season_ticks = 0;
        match season {
            Season::Spring => {
                self.wakes = self.wakes.saturating_add(1);
                self.brood = self.brood.max(self.population / 4);
                events.push(AntEvent::Woke {
                    population: self.population,
                });
            },
            Season::Summer => {
                self.brood = self.brood.max(self.population / 3);
                self.flight_cooldown = self.flight_cooldown.min(300);
            },
            Season::Autumn => {
                // Mast fall: the seed station
                // refills for the harvest.
                for (i, &kind) in self.station_kinds.iter().enumerate()
                {
                    if kind == ANT_STATION_SEED
                        && let Some(stock) =
                            self.station_stock.get_mut(i)
                    {
                        *stock = (*stock + 40).min(140);
                    }
                }
            },
            Season::Winter => {
                self.clusterings =
                    self.clusterings.saturating_add(1);
                self.population = self.population * 3 / 4;
                self.flying = false;
                self.flight_timer = 0;
                // The column comes in ahead of the
                // frost and clusters below.
                let mound = self.mound;
                for ant in &mut self.colony {
                    if ant.role != AntRole::Soldier {
                        ant.present = false;
                        ant.laden = false;
                        ant.mood = AntMood::Clustered;
                        ant.pos = mound;
                    }
                }
                events.push(AntEvent::Clustered {
                    population: self.population,
                });
            },
        }
    }

    fn decay_fields(&mut self, front: Front) {
        let tick = self.ticks;
        let wash = matches!(
            front,
            Front::Rain | Front::Storm | Front::Gale
        );
        if wash || tick.is_multiple_of(2) {
            let amount = if wash { 2 } else { 1 };
            for cell in &mut self.pheromone {
                *cell = cell.saturating_sub(amount);
            }
        }
        if tick.is_multiple_of(3) {
            for cell in &mut self.alarm {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(24) {
            for cell in &mut self.trail {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(36) {
            for cell in &mut self.aphids {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(48) {
            for cell in &mut self.seeds {
                *cell = cell.saturating_sub(1);
            }
        }
        if tick.is_multiple_of(72) {
            for cell in &mut self.thatch {
                *cell = cell.saturating_sub(1);
            }
            // The mound itself is re-heaped as
            // fast as weather flattens it.
            let mound = self.mound;
            self.paint_disc(4, mound, 2, 8);
            self.paint_at(4, mound, 9);
        }
    }

    fn in_watch_ring(&self, head: Point, sprinting: bool) -> bool {
        if sprinting {
            return false;
        }
        let dist = manhattan(head, self.mound);
        (ANT_WATCH_MIN..=ANT_WATCH_MAX).contains(&dist)
    }

    /// One colony tick. `threats` are bear and
    /// fox positions out on the board; the
    /// sprinting head counts as a threat at
    /// the mound too.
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
        fields: AntFields<'_>,
    ) -> Vec<AntEvent> {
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
            &mut self.flight_cooldown,
            &mut self.witness_cooldown,
            &mut self.aphid_cooldown,
            &mut self.nuptial_cooldown,
            &mut self.swarm_cooldown,
            &mut self.sign_cooldown,
            &mut self.alarm_cooldown,
            &mut self.shelter_cooldown,
            &mut self.sown_cooldown,
        ] {
            *cooldown = cooldown.saturating_sub(1);
        }
        if !self.founded {
            self.found(season, fields);
            events.push(AntEvent::Founded {
                stations: u32::try_from(self.stations.len())
                    .unwrap_or(0),
            });
        }
        if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, &mut events);
        }
        self.decay_fields(front);
        self.answer_threats(head, sprinting, threats, &mut events);
        self.weather_work(phase, season, front, intensity, &mut events);
        self.flight_work(phase, season, front, &mut events);
        self.column_work(phase, season, front, &mut events);
        self.stores_work(season, &mut events);
        self.player_verbs(head, sprinting, &mut events);
        self.state = self.derive_state(phase, season, front);
        self.present = self.present_count();
        self.peak_present = self.peak_present.max(self.present);
        self.hidden = self.colony_counts().1 == 0;
        self.center = self.mound;
        self.head_pheromone = self.pheromone_at(head);
        self.prev_head = Some(head);
        events
    }

    fn derive_state(
        &self,
        phase: SunPhase,
        season: Season,
        front: Front,
    ) -> AntEngineState {
        if !self.founded {
            return AntEngineState::Searching;
        }
        if self.alarm_timer > 0 {
            return AntEngineState::Swarming;
        }
        if self.flying {
            return AntEngineState::Flying;
        }
        if matches!(season, Season::Winter) {
            return AntEngineState::Clustered;
        }
        if !ant_forages(front, season) {
            return AntEngineState::Sheltering;
        }
        if self.mound_integrity < ANT_MOUND_SOUND
            && ant_activity(phase, season) > 0
        {
            return AntEngineState::Repairing;
        }
        let tending = self.colony.iter().any(|ant| {
            ant.present
                && ant.mood == AntMood::Harvesting
                && matches!(
                    self.station_kinds
                        .get(usize::from(ant.station))
                        .copied(),
                    Some(ANT_STATION_APHID | ANT_STATION_HONEYDEW)
                )
        });
        if tending {
            return AntEngineState::Tending;
        }
        if self.colony_counts().1 > 0 {
            AntEngineState::Foraging
        } else {
            AntEngineState::Clustered
        }
    }

    fn answer_threats(
        &mut self,
        head: Point,
        sprinting: bool,
        threats: &[Point],
        events: &mut Vec<AntEvent>,
    ) {
        if self.alarm_timer > 0 {
            self.alarm_timer -= 1;
            self.alarm_level = (self.alarm_timer * 100
                / ANT_ALARM_TICKS)
                .min(100);
        } else {
            self.alarm_level = 0;
        }
        let mut threat_point = None;
        for &threat in threats {
            if manhattan(threat, self.mound) <= ANT_ALARM_RADIUS {
                threat_point = Some(threat);
                break;
            }
        }
        if threat_point.is_none()
            && sprinting
            && manhattan(head, self.mound) <= ANT_ALARM_RADIUS
        {
            threat_point = Some(head);
        }
        let Some(point) = threat_point else {
            return;
        };
        // The swarm pours out once per alarm
        // cooldown: a loitering fox must not
        // keep the whole column home forever —
        // after the first pour-out the soldiers
        // hold the rim and the roads reopen.
        if self.alarm_cooldown > 0 {
            return;
        }
        self.alarm_point = point;
        self.alarm_timer = ANT_ALARM_TICKS;
        self.alarm_level = 100;
        let mound = self.mound;
        self.paint_disc(5, mound, 3, 9);
        self.paint_disc(5, point, 2, 9);
        self.alarm_cooldown = ANT_ALARM_COOLDOWN;
        self.alarms = self.alarms.saturating_add(1);
        self.swarms = self.swarms.saturating_add(1);
        self.pending_predator_scatter.push(point);
        events.push(AntEvent::Alarm {
            alarms: self.alarms,
        });
    }

    fn weather_work(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        intensity: u8,
        events: &mut Vec<AntEvent>,
    ) {
        // Stored sun: the thatch bakes by day
        // and gives the warmth back slowly.
        if self.ticks.is_multiple_of(10) {
            let rate = ant_warmth_rate(phase, season, front);
            if rate > 0 {
                self.mound_warmth =
                    (self.mound_warmth + rate).min(100);
            } else if matches!(season, Season::Winter) {
                self.mound_warmth =
                    self.mound_warmth.saturating_sub(2);
            } else if matches!(phase, SunPhase::Night) {
                self.mound_warmth =
                    self.mound_warmth.saturating_sub(1);
            }
            if matches!(front, Front::Rain | Front::Storm) {
                self.mound_warmth =
                    self.mound_warmth.saturating_sub(2);
            }
        }
        // Storm tears the thatch; gale worries it.
        let tear_every = match front {
            Front::Storm => 30,
            Front::Gale => 60,
            _ => 0,
        };
        if tear_every > 0
            && self.ticks.is_multiple_of(tear_every)
            && self.mound_integrity > 35
        {
            let tear = if intensity >= 3 { 2 } else { 1 };
            self.mound_integrity =
                self.mound_integrity.saturating_sub(tear).max(35);
        }
        // Bad weather sends the columns in.
        if !ant_forages(front, season)
            && !matches!(season, Season::Winter)
            && self.shelter_cooldown == 0
            && self.colony_counts().1 > 0
        {
            self.shelter_cooldown = ANT_ALARM_COOLDOWN;
            self.shelters = self.shelters.saturating_add(1);
            events.push(AntEvent::Sheltered {
                shelters: self.shelters,
            });
        }
        // Repair: in fair weather the colony
        // re-heaps what the storm tore.
        if self.mound_integrity < ANT_MOUND_SOUND
            && ant_forages(front, season)
            && ant_activity(phase, season) >= 400
        {
            self.repair_timer = self.repair_timer.saturating_add(1);
            if self.repair_timer >= 20 {
                self.repair_timer = 0;
                self.mound_integrity =
                    (self.mound_integrity + 1).min(100);
                self.repairs = self.repairs.saturating_add(1);
                let mound = self.mound;
                self.paint_disc(4, mound, 2, 9);
                if self.mound_integrity >= ANT_MOUND_SOUND {
                    events.push(AntEvent::Repaired {
                        integrity: self.mound_integrity,
                    });
                }
            }
        }
    }

    fn flight_work(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        events: &mut Vec<AntEvent>,
    ) {
        if self.flying {
            self.flight_timer = self.flight_timer.saturating_sub(1);
            // Alates spiral over the mound.
            let tick =
                usize::try_from(self.ticks).unwrap_or(0);
            let mound = self.mound;
            for (i, ant) in self.colony.iter_mut().enumerate() {
                if ant.role != AntRole::Alate {
                    continue;
                }
                ant.present = true;
                ant.mood = AntMood::Flying;
                let radius =
                    2 + i32::try_from((tick / 12 + i) % 3).unwrap_or(0);
                let step = i32::try_from(tick / 6 + i * 2)
                    .unwrap_or(0);
                let (dx, dy) = ANT_RING[usize::try_from(
                    step.rem_euclid(8),
                )
                .unwrap_or(0)];
                ant.pos = Point {
                    x: u16::try_from(
                        (i32::from(mound.x) + dx * radius).max(1),
                    )
                    .unwrap_or(mound.x),
                    y: u16::try_from(
                        (i32::from(mound.y) + dy * radius).max(1),
                    )
                    .unwrap_or(mound.y),
                };
            }
            if self.flight_timer == 0 {
                self.flying = false;
                self.flight_cooldown = ANT_FLIGHT_COOLDOWN;
                for ant in &mut self.colony {
                    if ant.role == AntRole::Alate {
                        ant.present = false;
                        ant.mood = AntMood::Clustered;
                        ant.pos = mound;
                    }
                }
                events.push(AntEvent::FlightEnded {
                    flights: self.nuptial_flights,
                });
            }
            return;
        }
        // A warm calm summer midday launches the
        // alates: the colony's one loud day.
        if matches!(season, Season::Summer)
            && matches!(phase, SunPhase::Day)
            && matches!(
                front,
                Front::Clear | Front::Bloom | Front::Heatwave
            )
            && self.flight_cooldown == 0
            && self.season_ticks > 300
            && self.population > 700
            && self.alarm_timer == 0
        {
            self.flying = true;
            self.flight_timer = ANT_FLIGHT_TICKS;
            self.nuptial_flights =
                self.nuptial_flights.saturating_add(1);
            let alates = u32::try_from(
                self.colony
                    .iter()
                    .filter(|ant| ant.role == AntRole::Alate)
                    .count(),
            )
            .unwrap_or(0);
            self.alates_launched =
                self.alates_launched.saturating_add(alates);
            events.push(AntEvent::NuptialFlight { alates });
        }
    }

    /// The column itself: foragers stream out,
    /// harvest, and come home laden, painting
    /// the road as they go; soldiers hold the
    /// rim or pour out in the swarm; nurses
    /// tend the mound and the aphid herds.
    #[expect(
        clippy::too_many_lines,
        reason = "one column: every caste's tick in one place"
    )]
    fn column_work(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        events: &mut Vec<AntEvent>,
    ) {
        let activity = ant_activity(phase, season);
        let out_conditions =
            ant_forages(front, season) && activity > 0;
        let foragers_total = self
            .colony
            .iter()
            .filter(|ant| ant.role == AntRole::Forager)
            .count();
        let active_foragers = if out_conditions {
            foragers_total * usize::try_from(activity).unwrap_or(0)
                / 1000
        } else {
            0
        };
        let mound = self.mound;
        let alarm = self.alarm_timer > 0;
        let alarm_point = self.alarm_point;
        let tick = usize::try_from(self.ticks).unwrap_or(0);
        let mut forager_index = 0usize;
        let mut soldier_index = 0i32;
        // Paint and pending work collected while
        // the colony is borrowed, applied after.
        let mut paints: Vec<(u8, Point, u8)> = Vec::new();
        let mut deposits: Vec<u8> = Vec::new();
        let mut harvest_done: Vec<(usize, u8)> = Vec::new();
        let mut seed_drops_here: Vec<Point> = Vec::new();
        for (index, ant) in self.colony.iter_mut().enumerate() {
            match ant.role {
                AntRole::Queen | AntRole::Alate => {},
                AntRole::Soldier => {
                    soldier_index += 1;
                    if alarm {
                        ant.present = true;
                        ant.mood = AntMood::Swarming;
                        if tick.is_multiple_of(2) {
                            ant.pos = Self::step_toward(
                                ant.pos,
                                alarm_point,
                                index,
                            );
                        }
                        paints.push((5, ant.pos, 7));
                    } else if matches!(season, Season::Winter) {
                        ant.present = false;
                        ant.mood = AntMood::Clustered;
                        ant.pos = mound;
                    } else {
                        ant.present = true;
                        ant.mood = AntMood::Guarding;
                        // The rim guard rotates slowly.
                        let slot = soldier_index
                            + i32::try_from(tick / 90).unwrap_or(0);
                        let (dx, dy) = ANT_RING[usize::try_from(
                            slot.rem_euclid(8),
                        )
                        .unwrap_or(0)];
                        ant.pos = Point {
                            x: u16::try_from(
                                (i32::from(mound.x) + dx).max(1),
                            )
                            .unwrap_or(mound.x),
                            y: u16::try_from(
                                (i32::from(mound.y) + dy).max(1),
                            )
                            .unwrap_or(mound.y),
                        };
                    }
                },
                AntRole::Nurse => {
                    if out_conditions {
                        ant.present = true;
                        ant.mood = AntMood::Tending;
                        // Nurses work the mound rim and
                        // the nearest aphid herd edge.
                        let slot = i32::try_from(index).unwrap_or(0)
                            + i32::try_from(tick / 120).unwrap_or(0);
                        let (dx, dy) = ANT_RING[usize::try_from(
                            slot.rem_euclid(8),
                        )
                        .unwrap_or(0)];
                        ant.pos = Point {
                            x: u16::try_from(
                                (i32::from(mound.x) + dx).max(1),
                            )
                            .unwrap_or(mound.x),
                            y: u16::try_from(
                                (i32::from(mound.y) + dy).max(1),
                            )
                            .unwrap_or(mound.y),
                        };
                    } else {
                        ant.present = false;
                        ant.mood = AntMood::Clustered;
                        ant.pos = mound;
                    }
                },
                AntRole::Forager => {
                    let my_index = forager_index;
                    forager_index += 1;
                    let active = my_index < active_foragers;
                    if !active && !alarm {
                        // Walk home and cluster.
                        if ant.pos == mound {
                            ant.present = false;
                            ant.laden = false;
                            ant.mood = AntMood::Clustered;
                        } else {
                            ant.present = true;
                            ant.mood = AntMood::Laden;
                            if (tick + index)
                                .is_multiple_of(
                                    usize::try_from(ANT_MOVE_EVERY)
                                        .unwrap_or(3),
                                )
                            {
                                ant.pos = Self::step_toward(
                                    ant.pos, mound, index,
                                );
                                paints.push((0, ant.pos, 3));
                            }
                        }
                        continue;
                    }
                    ant.present = true;
                    if alarm {
                        // The column retreats on the
                        // mound while soldiers swarm.
                        ant.mood = AntMood::Laden;
                        if tick.is_multiple_of(2) {
                            ant.pos = Self::step_toward(
                                ant.pos, mound, index,
                            );
                        }
                        paints.push((5, ant.pos, 5));
                        continue;
                    }
                    let station_idx =
                        usize::from(ant.station)
                            % self.stations.len().max(1);
                    let station = self
                        .stations
                        .get(station_idx)
                        .copied()
                        .unwrap_or(mound);
                    match ant.mood {
                        AntMood::Harvesting => {
                            ant.busy_ticks =
                                ant.busy_ticks.saturating_sub(1);
                            paints.push((0, ant.pos, 4));
                            if ant.busy_ticks == 0 {
                                harvest_done
                                    .push((index, ant.station));
                                ant.mood = AntMood::Laden;
                            }
                        },
                        AntMood::Laden => {
                            if (tick + index).is_multiple_of(
                                usize::try_from(ANT_MOVE_EVERY)
                                    .unwrap_or(3),
                            ) {
                                ant.pos = Self::step_toward(
                                    ant.pos, mound, index,
                                );
                                // Laden ants advertise
                                // the road home.
                                paints.push((
                                    0,
                                    ant.pos,
                                    if ant.laden { 7 } else { 3 },
                                ));
                                paints.push((1, ant.pos, 5));
                                // Seed carriers drop
                                // seeds on the road:
                                // myrmecochory, once a
                                // trip (busy_ticks is
                                // the dropped flag here).
                                let kind = self
                                    .station_kinds
                                    .get(station_idx)
                                    .copied()
                                    .unwrap_or(0);
                                if ant.laden
                                    && kind == ANT_STATION_SEED
                                    && ant.busy_ticks == 0
                                    && manhattan(ant.pos, mound)
                                        > 2
                                    && hash(
                                        self.seed
                                            ^ self.ticks,
                                        index * 31 + 7,
                                    )
                                    .is_multiple_of(36)
                                {
                                    ant.busy_ticks = 1;
                                    seed_drops_here.push(ant.pos);
                                }
                            }
                            if ant.pos == mound {
                                if ant.laden {
                                    deposits.push(ant.station);
                                }
                                ant.laden = false;
                                ant.busy_ticks = 0;
                                ant.picks =
                                    ant.picks.saturating_add(1);
                                // Next station on the
                                // round, skipping
                                // worked-out ones.
                                let mut next = (station_idx + 1)
                                    % self.stations.len().max(1);
                                for _ in 0..self.stations.len() {
                                    if self
                                        .station_stock
                                        .get(next)
                                        .copied()
                                        .unwrap_or(0)
                                        > 0
                                    {
                                        break;
                                    }
                                    next = (next + 1)
                                        % self.stations.len().max(1);
                                }
                                ant.station =
                                    u8::try_from(next).unwrap_or(0);
                                ant.mood = AntMood::Outbound;
                            }
                        },
                        _ => {
                            ant.mood = AntMood::Outbound;
                            if (tick + index).is_multiple_of(
                                usize::try_from(ANT_MOVE_EVERY)
                                    .unwrap_or(3),
                            ) {
                                ant.pos = Self::step_toward(
                                    ant.pos, station, index,
                                );
                                paints.push((0, ant.pos, 4));
                                paints.push((1, ant.pos, 5));
                            }
                            if ant.pos == station {
                                ant.mood = AntMood::Harvesting;
                                ant.busy_ticks = ANT_HARVEST_TICKS;
                            }
                        },
                    }
                },
            }
        }
        for (which, point, strength) in paints {
            self.paint_at(which, point, strength);
        }
        for point in seed_drops_here {
            self.paint_disc(2, point, 1, 6);
            self.pending_flora_boost.push(point);
            self.seed_drops = self.seed_drops.saturating_add(1);
            self.flora_boosts = self.flora_boosts.saturating_add(1);
            if self.sown_cooldown == 0 {
                self.sown_cooldown = ANT_ALARM_COOLDOWN;
                events.push(AntEvent::SeedSown {
                    drops: self.seed_drops,
                });
            }
        }
        // Harvests completing this tick: stock
        // drawn down, loads picked up, aphid
        // herds tended, mast drawn for seeds.
        for (index, station) in harvest_done {
            let station_idx =
                usize::from(station) % self.stations.len().max(1);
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
            let chance = ant_harvest_chance(kind, stock, season);
            let luck = hash(
                self.seed ^ self.ticks.wrapping_mul(31),
                index * 17 + 3,
            ) % 1000;
            let success = stock > 0 && luck < u64::from(chance);
            if let Some(ant) = self.colony.get_mut(index) {
                ant.laden = success;
                ant.busy_ticks = 0;
            }
            if !success {
                continue;
            }
            if let Some(cell) = self.station_stock.get_mut(station_idx)
            {
                *cell = cell.saturating_sub(4);
            }
            self.harvests = self.harvests.saturating_add(1);
            let station_pos = self
                .stations
                .get(station_idx)
                .copied()
                .unwrap_or(mound);
            match kind {
                ANT_STATION_APHID | ANT_STATION_HONEYDEW => {
                    self.honeydew_harvests =
                        self.honeydew_harvests.saturating_add(1);
                    // Tending grows the herd.
                    self.paint_disc(3, station_pos, 1, 8);
                },
                ANT_STATION_SEED => {
                    self.seed_harvests =
                        self.seed_harvests.saturating_add(1);
                    // Drawn from the squirrels' mast.
                    self.pending_mast_dip.push(station_pos);
                    self.mast_dips =
                        self.mast_dips.saturating_add(1);
                },
                ANT_STATION_PREY => {
                    self.prey_harvests =
                        self.prey_harvests.saturating_add(1);
                },
                ANT_STATION_RESIN => {
                    self.resin_harvests =
                        self.resin_harvests.saturating_add(1);
                },
                _ => {
                    self.fruit_harvests =
                        self.fruit_harvests.saturating_add(1);
                },
            }
        }
        // Loads arriving home fill the stores.
        for station in deposits {
            let station_idx =
                usize::from(station) % self.stations.len().max(1);
            let kind = self
                .station_kinds
                .get(station_idx)
                .copied()
                .unwrap_or(0);
            self.trips = self.trips.saturating_add(1);
            self.laden_returns =
                self.laden_returns.saturating_add(1);
            match kind {
                ANT_STATION_APHID | ANT_STATION_HONEYDEW => {
                    self.honeydew = (self.honeydew + 7).min(200);
                },
                ANT_STATION_SEED => {
                    self.seed_store = (self.seed_store + 6).min(200);
                },
                ANT_STATION_PREY => {
                    self.protein = (self.protein + 6).min(200);
                },
                ANT_STATION_RESIN => {
                    self.resin = (self.resin + 5).min(200);
                },
                _ => {
                    self.honeydew = (self.honeydew + 4).min(200);
                    self.protein = (self.protein + 2).min(200);
                },
            }
        }
        let mark = self.honeydew / 50;
        if mark > self.honeydew_mark {
            self.honeydew_mark = mark;
            events.push(AntEvent::HoneydewStored {
                stores: self.honeydew,
            });
        }
    }

    /// Stores, brood, and station regrowth:
    /// the colony eats, the queen lays in the
    /// warm seasons, brood ecloses, and the
    /// stations refill at their own rates.
    fn stores_work(
        &mut self,
        season: Season,
        events: &mut Vec<AntEvent>,
    ) {
        if self.ticks.is_multiple_of(30) {
            for (i, &kind) in self.station_kinds.iter().enumerate() {
                let station = self
                    .stations
                    .get(i)
                    .copied()
                    .unwrap_or(self.mound);
                let regrow = match kind {
                    ANT_STATION_APHID | ANT_STATION_HONEYDEW => {
                        if self.aphids_at(station) > 0 {
                            3
                        } else {
                            1
                        }
                    },
                    ANT_STATION_SEED => {
                        if matches!(season, Season::Autumn) {
                            5
                        } else {
                            2
                        }
                    },
                    ANT_STATION_PREY => 2,
                    ANT_STATION_RESIN => 1,
                    _ => {
                        if matches!(
                            season,
                            Season::Summer | Season::Autumn
                        ) {
                            3
                        } else {
                            1
                        }
                    },
                };
                if let Some(stock) = self.station_stock.get_mut(i) {
                    *stock = (*stock + regrow).min(140);
                }
            }
        }
        if self.ticks.is_multiple_of(60) {
            let winter = matches!(season, Season::Winter);
            self.honeydew =
                self.honeydew.saturating_sub(if winter { 1 } else { 2 });
            self.seed_store = self.seed_store.saturating_sub(1);
            self.protein = self.protein.saturating_sub(1);
            let stores = self.honeydew
                + self.seed_store
                + self.protein
                + self.resin;
            let target = (25 + stores / 4).min(95);
            if self.condition < target {
                self.condition += 1;
            } else if self.condition > target {
                self.condition -= 1;
            }
        }
        // The queen lays while it is warm and
        // protein lasts; brood develops on
        // stored sun.
        self.egg_timer = self.egg_timer.saturating_add(1);
        if self.egg_timer >= 90 {
            self.egg_timer = 0;
            if matches!(season, Season::Spring | Season::Summer)
                && self.protein >= 5
            {
                self.protein -= 2;
                let laid = 8 + self.mound_warmth / 10;
                self.brood = self.brood.saturating_add(laid);
                self.eggs = self.eggs.saturating_add(u64::from(laid));
            }
            if self.brood > 0
                && !matches!(season, Season::Winter)
                && self.ticks.is_multiple_of(270)
            {
                let eclosed =
                    self.brood.min(20 + self.mound_warmth / 5);
                self.brood -= eclosed;
                self.population =
                    self.population.saturating_add(eclosed);
                self.eclosions = self
                    .eclosions
                    .saturating_add(u64::from(eclosed));
                events.push(AntEvent::Eclosed {
                    eclosions: self.eclosions,
                    population: self.population,
                });
            }
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "every witness/sign/trail/tour verb in one place"
    )]
    fn player_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<AntEvent>,
    ) {
        let ring = self.in_watch_ring(head, sprinting);
        // Laden column witness.
        if ring
            && self.laden_count() >= 3
            && self.witness_cooldown == 0
        {
            self.witness_cooldown = ANT_WITNESS_COOLDOWN;
            self.column_witnesses =
                self.column_witnesses.saturating_add(1);
            self.column_points = self
                .column_points
                .saturating_add(ANT_COLUMN_POINTS);
            events.push(AntEvent::ColumnWitness {
                points: ANT_COLUMN_POINTS,
                total: self.column_witnesses,
            });
        }
        // Aphid milking witness.
        let milking = self.colony.iter().any(|ant| {
            ant.present
                && ant.mood == AntMood::Harvesting
                && matches!(
                    self.station_kinds
                        .get(usize::from(ant.station))
                        .copied(),
                    Some(ANT_STATION_APHID | ANT_STATION_HONEYDEW)
                )
        });
        if ring && milking && self.aphid_cooldown == 0 {
            self.aphid_cooldown = ANT_WITNESS_COOLDOWN;
            self.aphid_witnesses =
                self.aphid_witnesses.saturating_add(1);
            self.aphid_points =
                self.aphid_points.saturating_add(ANT_APHID_POINTS);
            events.push(AntEvent::AphidWitness {
                points: ANT_APHID_POINTS,
                total: self.aphid_witnesses,
            });
        }
        // Nuptial flight witness.
        if ring && self.flying && self.nuptial_cooldown == 0 {
            self.nuptial_cooldown = ANT_WITNESS_COOLDOWN;
            self.nuptial_witnesses =
                self.nuptial_witnesses.saturating_add(1);
            self.nuptial_points = self
                .nuptial_points
                .saturating_add(ANT_NUPTIAL_POINTS);
            events.push(AntEvent::NuptialWitness {
                points: ANT_NUPTIAL_POINTS,
                total: self.nuptial_witnesses,
            });
        }
        // Swarm defence witness.
        if ring
            && self.alarm_timer > 0
            && self.swarm_cooldown == 0
        {
            self.swarm_cooldown = ANT_WITNESS_COOLDOWN;
            self.swarm_witnesses =
                self.swarm_witnesses.saturating_add(1);
            self.swarm_points =
                self.swarm_points.saturating_add(ANT_SWARM_POINTS);
            events.push(AntEvent::SwarmWitness {
                points: ANT_SWARM_POINTS,
                total: self.swarm_witnesses,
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
                self.tour_points.saturating_add(ANT_TOUR_POINTS);
            events.push(AntEvent::StationTour {
                points: ANT_TOUR_POINTS,
                total: self.tours,
            });
        }
        // Sign: stand on fresh pheromone, quietly.
        let pheromone = self.pheromone_at(head);
        if pheromone >= ANT_SIGN_FRESH && !sprinting {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= ANT_SIGN_TICKS
                && self.sign_cooldown == 0
            {
                self.sign_cooldown = ANT_WITNESS_COOLDOWN;
                self.sign_ticks = 0;
                self.sign_reads = self.sign_reads.saturating_add(1);
                self.sign_points =
                    self.sign_points.saturating_add(ANT_SIGN_POINTS);
                events.push(AntEvent::SignRead {
                    points: ANT_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else {
            self.sign_ticks = self.sign_ticks.saturating_sub(2);
        }
        // Follow: run the worn trail.
        let trail = self.trail_at(head);
        let moved = self.prev_head.is_some_and(|prev| prev != head);
        if trail >= ANT_TRAIL_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
                self.follow_peak = self.follow_peak.max(trail);
            }
        } else {
            if self.follow_cells >= ANT_TRAIL_FOLLOW_MIN {
                let points = ant_trail_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                let cells = self.follow_cells;
                self.trail_follows =
                    self.trail_follows.saturating_add(1);
                self.trail_points =
                    self.trail_points.saturating_add(points);
                events.push(AntEvent::TrailFollowed {
                    points,
                    cells,
                    total: self.trail_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
    }

    /// Terminal mark at a cell: the colony by
    /// caste, mound, stations, alarm, seed
    /// litter, aphid herds, thatch, pheromone,
    /// and the worn trails.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.ant_at(point) {
            return Some(match role {
                AntRole::Queen => '♛',
                AntRole::Soldier => 'A',
                AntRole::Forager => {
                    if self.laden_at(point) {
                        '•'
                    } else {
                        '·'
                    }
                },
                AntRole::Nurse => 'n',
                AntRole::Alate => '✦',
            });
        }
        if self.is_mound(point) {
            return Some('▲');
        }
        if let Some(kind) = self.station_kind_at(point) {
            return Some(match kind {
                ANT_STATION_APHID => 'ᵃ',
                ANT_STATION_SEED => 'ˢ',
                ANT_STATION_PREY => 'ᵖ',
                ANT_STATION_RESIN => 'ʳ',
                ANT_STATION_FRUIT => 'ᶠ',
                _ => 'ʰ',
            });
        }
        if self.alarm_at(point) >= 5 {
            return Some('!');
        }
        if self.seeds_at(point) >= 5 {
            return Some('∴');
        }
        if self.aphids_at(point) >= 5 {
            return Some('ᵃ');
        }
        if self.thatch_at(point) >= 6 {
            return Some('≋');
        }
        if self.trail_at(point) >= 6 {
            return Some('≡');
        }
        if self.pheromone_at(point) >= ANT_SIGN_FRESH {
            return Some(':');
        }
        None
    }

    /// Marks that read through cover: ants
    /// out, the mound, stations, strong alarm.
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.ant_at(point).is_some()
            || self.is_mound(point)
            || self.is_station(point)
            || self.alarm_at(point) >= 7
    }

    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(role) = self.ant_at(point) {
            return Some(match role {
                AntRole::Queen => (220, 180, 90),
                AntRole::Soldier => (190, 70, 45),
                AntRole::Forager => {
                    if self.laden_at(point) {
                        (215, 150, 70)
                    } else {
                        (150, 95, 55)
                    }
                },
                AntRole::Nurse => (175, 120, 75),
                AntRole::Alate => (235, 220, 170),
            });
        }
        if self.is_mound(point) {
            return Some((165, 105, 60));
        }
        if self.is_station(point) {
            return Some((140, 165, 80));
        }
        if self.alarm_at(point) >= 5 {
            return Some((205, 80, 55));
        }
        if self.seeds_at(point) >= 5 {
            return Some((205, 175, 95));
        }
        if self.aphids_at(point) >= 5 {
            return Some((120, 180, 90));
        }
        if self.thatch_at(point) >= 6 {
            return Some((150, 115, 70));
        }
        if self.trail_at(point) >= 6 {
            return Some((170, 140, 95));
        }
        if self.pheromone_at(point) >= ANT_SIGN_FRESH {
            return Some((200, 160, 90));
        }
        None
    }

    /// Web/screenshot wash: mound, alarm,
    /// aphid herds, seed litter, thatch, worn
    /// trails, and pheromone over the board.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.is_mound(point) {
            return Some(((165, 105, 60), 0.55));
        }
        if let Some(role) = self.ant_at(point) {
            let color = match role {
                AntRole::Soldier => (190, 70, 45),
                AntRole::Alate => (235, 220, 170),
                _ if self.laden_at(point) => (215, 150, 70),
                _ => (150, 95, 55),
            };
            return Some((color, 0.6));
        }
        let alarm = self.alarm_at(point);
        if alarm >= 3 {
            return Some(((205, 80, 55), f32::from(alarm) * 0.05));
        }
        let aphids = self.aphids_at(point);
        if aphids >= 3 {
            return Some(((120, 180, 90), f32::from(aphids) * 0.045));
        }
        let seeds = self.seeds_at(point);
        if seeds >= 3 {
            return Some(((205, 175, 95), f32::from(seeds) * 0.045));
        }
        let thatch = self.thatch_at(point);
        if thatch >= 4 {
            return Some(((150, 115, 70), f32::from(thatch) * 0.04));
        }
        let trail = self.trail_at(point);
        if trail >= ANT_TRAIL_MIN {
            return Some(((170, 140, 95), f32::from(trail) * 0.035));
        }
        let pheromone = self.pheromone_at(point);
        if pheromone >= 4 {
            return Some((
                (200, 160, 90),
                f32::from(pheromone) * 0.03,
            ));
        }
        None
    }

    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.founded {
            return "🐜 ant: searching".to_string();
        }
        let (soldiers, foragers, _nurses, alates) =
            self.colony_counts();
        format!(
            "🐜 {} · pop {} · {} out ({} laden) · stores h{}/s{}/p{} · mound {}%",
            self.state.tag(),
            self.population,
            foragers + soldiers + alates,
            self.laden_count(),
            self.honeydew,
            self.seed_store,
            self.protein,
            self.mound_integrity,
        )
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        let kept = self.column_witnesses
            + self.aphid_witnesses
            + self.nuptial_witnesses
            + self.swarm_witnesses
            + self.sign_reads
            + self.trail_follows
            + self.tours;
        match kept {
            0 => "Mound Stranger",
            1..=2 => "Trail Reader",
            3..=5 => "Column Watcher",
            6..=9 => "Aphid Shepherd",
            _ => "Colony Keeper",
        }
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if !self.founded {
            return vec!["🐜 Ant: no colony founded yet".to_string()];
        }
        vec![
            format!(
                "🐜 Ant: {} — population {}, brood {}, condition {}",
                self.state.name(),
                self.population,
                self.brood,
                self.condition,
            ),
            format!(
                "   mound ({}, {}) integrity {}% warmth {} · stores honeydew {} seeds {} protein {} resin {}",
                self.mound.x,
                self.mound.y,
                self.mound_integrity,
                self.mound_warmth,
                self.honeydew,
                self.seed_store,
                self.protein,
                self.resin,
            ),
            format!(
                "   trips {} laden home {} harvests {} · seeds dropped {} sowing flora {} · mast drawn {}",
                self.trips,
                self.laden_returns,
                self.harvests,
                self.seed_drops,
                self.flora_boosts,
                self.mast_dips,
            ),
            format!(
                "   flights {} alarms {} shelters {} repairs {} · witnesses column {} aphid {} nuptial {} swarm {} · sign {} trail {} tours {} · rank {}",
                self.nuptial_flights,
                self.alarms,
                self.shelters,
                self.repairs,
                self.column_witnesses,
                self.aphid_witnesses,
                self.nuptial_witnesses,
                self.swarm_witnesses,
                self.sign_reads,
                self.trail_follows,
                self.tours,
                self.rank(),
            ),
        ]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// ant fields if they are stale.
    pub fn ensure_ant(&mut self) {
        self.ensure_boar();
        self.ant.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the ant marks (F5), with audio,
    /// narration, and chat confirmation like
    /// every view verb.
    pub fn toggle_ant_view(&mut self) -> bool {
        self.ensure_ant();
        let view = self.ant.toggle_view();
        self.emit_audio(AudioEvent::Ant {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Ant,
            if view {
                format!(
                    "Ant view on: the colony is {}, mound at ({}, {}) with {} foraging stations; witness the laden column, the aphid milking, the nuptial flight, and the swarm defence quietly, read fresh pheromone, follow the worn trails, and tour the stations in one outing",
                    self.ant.state.name(),
                    self.ant.mound.x,
                    self.ant.mound.y,
                    self.ant.stations.len(),
                )
            } else {
                "Ant view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Ant: colony marks {} (F5 toggles; witness column/aphids/flight/swarm, read pheromone, tour the stations).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    fn ant_award(
        &mut self,
        head: Point,
        points: u32,
        detail: u8,
        label: String,
        narration: String,
    ) {
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.emit_audio(AudioEvent::Ant { moment: 2, detail });
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            label,
            crate::color::Color::Magenta,
        );
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Ant,
            narration,
        );
    }

    fn ant_note(
        &mut self,
        moment: u8,
        detail: u8,
        narration: String,
    ) {
        self.emit_audio(AudioEvent::Ant { moment, detail });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Ant,
            narration,
        );
    }

    /// Ant tick (see `ant.rs`): the colony
    /// under the final flora, flame, terrain,
    /// frost, water, squirrel mast, and mole
    /// worm/moisture fields of the tick, wary
    /// of bears and foxes at the mound, after
    /// the boar and before the Chronicle.
    /// Dropped seeds sow real flora; the seed
    /// fall draws down real squirrel mast;
    /// swarms bolt real foxes.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_ant(&mut self) {
        if self.state != GameState::Playing
            || !AntEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_ant();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Bears and foxes at the mound raise
        // the alarm pheromone.
        let mut threats: Vec<Point> = self
            .bear
            .family
            .iter()
            .filter(|bear| bear.out)
            .map(|bear| bear.pos)
            .collect();
        threats.extend(
            self.fox.population.iter().map(|fox| fox.pos),
        );
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let mast = self.squirrel.mast.clone();
        let worms = self.mole.worm_field.clone();
        let moisture = self.mole.moisture.clone();
        let fields = AntFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            mast: &mast,
            worms: &worms,
            moisture: &moisture,
        };
        let events = self.ant.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &threats,
            fields,
        );
        // Myrmecochory into Flora: dropped seeds
        // regrow where they fell on the road.
        let boosts: Vec<Point> =
            std::mem::take(&mut self.ant.pending_flora_boost);
        for pos in boosts {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = cell.saturating_add(2).min(9);
            }
            if let Some(cell) = self.flora.capacity.get_mut(idx) {
                *cell = cell.saturating_add(1).min(9);
            }
        }
        // The seed fall draws down the mast the
        // squirrels actually see.
        let dips: Vec<Point> =
            std::mem::take(&mut self.ant.pending_mast_dip);
        for pos in dips {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.squirrel.mast.get_mut(idx) {
                *cell = cell.saturating_sub(1);
            }
        }
        // Swarms bolt real foxes at the mound.
        let scatters: Vec<Point> =
            std::mem::take(&mut self.ant.pending_predator_scatter);
        for pos in scatters {
            for fox in &mut self.fox.population {
                if manhattan(fox.pos, pos) <= 3 {
                    fox.bolted = fox.bolted.max(80);
                }
            }
        }
        for event in events {
            match event {
                AntEvent::Founded { stations } => {
                    self.ant_note(
                        0,
                        4,
                        format!(
                            "An ant colony claimed a thatch mound and {stations} foraging stations on its pheromone roads"
                        ),
                    );
                },
                AntEvent::Woke { population } => {
                    self.ant_note(
                        1,
                        6,
                        format!(
                            "The colony woke for spring: {population} workers stirring in the warming mound"
                        ),
                    );
                },
                AntEvent::Clustered { population } => {
                    self.ant_note(
                        0,
                        2,
                        format!(
                            "The colony clustered deep in the mound for winter: {population} workers below the frost"
                        ),
                    );
                },
                AntEvent::Eclosed {
                    eclosions,
                    population,
                } => {
                    self.ant_note(
                        1,
                        8,
                        format!(
                            "Brood eclosed into new workers ({eclosions} this run); the colony stands at {population}"
                        ),
                    );
                },
                AntEvent::NuptialFlight { alates } => {
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐜 NUPTIAL FLIGHT".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.ant_note(
                        2,
                        10,
                        format!(
                            "{alates} winged alates poured out of the mound in nuptial flight"
                        ),
                    );
                },
                AntEvent::FlightEnded { flights } => {
                    self.ant_note(
                        1,
                        9,
                        format!(
                            "The nuptial flight ended; new queens dispersed to found colonies of their own ({flights} flight(s) this run)"
                        ),
                    );
                },
                AntEvent::SeedSown { drops } => {
                    self.ant_note(
                        1,
                        7,
                        format!(
                            "A seed carrier dropped its load on the road home and sowed the flora where it fell ({drops} dropped this run)"
                        ),
                    );
                },
                AntEvent::HoneydewStored { stores } => {
                    self.ant_note(
                        1,
                        5,
                        format!(
                            "The aphid herds paid: honeydew stores crossed {stores}"
                        ),
                    );
                },
                AntEvent::Alarm { alarms } => {
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐜 ALARM — SOLDIERS SWARMING".to_string(),
                        crate::color::Color::Red,
                    );
                    self.ant_note(
                        2,
                        12,
                        format!(
                            "Alarm pheromone at the mound: soldiers poured out over the thatch ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                AntEvent::Sheltered { shelters } => {
                    self.ant_note(
                        0,
                        3,
                        format!(
                            "Rain washed the pheromone off the roads and the columns came home ({shelters} sheltering(s) this run)"
                        ),
                    );
                },
                AntEvent::Repaired { integrity } => {
                    self.ant_note(
                        1,
                        4,
                        format!(
                            "The colony re-heaped the mound thatch to {integrity}%"
                        ),
                    );
                },
                AntEvent::ColumnWitness { points, total } => {
                    self.ant_award(
                        head,
                        points,
                        11,
                        format!("🐜 WITNESSED THE LADEN COLUMN +{points}"),
                        format!(
                            "Witnessed the laden column streaming home from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                AntEvent::AphidWitness { points, total } => {
                    self.ant_award(
                        head,
                        points,
                        10,
                        format!("🐜 WITNESSED THE MILKING +{points}"),
                        format!(
                            "Witnessed the aphid herds being milked for honeydew: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                AntEvent::NuptialWitness { points, total } => {
                    self.ant_award(
                        head,
                        points,
                        13,
                        format!("🐜 WITNESSED THE FLIGHT +{points}"),
                        format!(
                            "Witnessed the nuptial flight over the mound: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                AntEvent::SwarmWitness { points, total } => {
                    self.ant_award(
                        head,
                        points,
                        12,
                        format!("🐜 WITNESSED THE SWARM +{points}"),
                        format!(
                            "Witnessed the soldier swarm defend the mound: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                AntEvent::SignRead { points, total } => {
                    self.ant_award(
                        head,
                        points,
                        6,
                        format!("🐜 READ THE PHEROMONE +{points}"),
                        format!(
                            "Stood on fresh pheromone and read the road: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                AntEvent::TrailFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.ant_award(
                        head,
                        points,
                        7,
                        format!("🐜 FOLLOWED THE TRAIL +{points}"),
                        format!(
                            "Followed a worn ant trail for {cells} cells: +{points} points ({total} following(s) this run)"
                        ),
                    );
                },
                AntEvent::StationTour { points, total } => {
                    self.ant_award(
                        head,
                        points,
                        14,
                        format!("🐜 STATIONS TOUR +{points}"),
                        format!(
                            "Toured every foraging station in one outing: +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
            }
        }
    }
}
