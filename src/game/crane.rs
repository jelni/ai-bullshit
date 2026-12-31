//! Crane Migration Engine: the year finally
//! has a departure and an arrival.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the seasons turned and the
//! board had resident fauna everywhere —
//! deer, fox, rabbit, badger, bat, otter,
//! wolf, lynx, bear, squirrel, and mole all
//! working their grounds — but "crane",
//! "goose", "migration", and "flyway"
//! appeared zero times. Nothing ever arrived
//! or left: no skein crossing the sky in a
//! V, no staging wetland filling with
//! bugling birds in autumn, no empty roost
//! holding only feathers through winter.
//! Every animal was a resident; the year had
//! no departure beat and no homecoming.
//!
//! The Crane Migration Engine gives the land
//! that arc:
//!
//! * **A staging wetland and a flyway.** A
//!   crane flock claims a shallow-water roost
//!   with a dry bank and a nest beside it,
//!   and six staging/feeding grounds — grain
//!   stubble, shallow marsh, and meadow
//!   gleaning in rotation — scored from
//!   flora, water, and terrain. Worn flyway
//!   lanes cross the board north and south
//!   of the roost and out to every ground.
//!   Feather sign, bugle-call echo, thermal
//!   lift, staging wear, and the skein's
//!   travelling shadow are real per-cell
//!   fields that rise and decay.
//! * **Migration is the year.** In spring the
//!   skein enters from the south edge in V
//!   formation, bugling, leader rotating,
//!   and lands at the roost; summer is nest,
//!   colts, and the unison dance at dawn,
//!   the colt imitating the adults; autumn
//!   gathers the flock to staging, fattening
//!   feeds on the grounds, practice flights
//!   circling up on thermals, then the
//!   departure skein leaves southbound;
//!   winter the roost stands empty except
//!   sign, bar an occasional mild-weather
//!   straggler. Storm and gale delay both
//!   crossings; a tailwind speeds the skein,
//!   a headwind slows and drifts it.
//! * **The verbs are witness, read, follow,
//!   tour.** Quiet company in the watch ring
//!   witnesses a skein crossing or the dawn
//!   dance; standing on fresh feather sign
//!   reads it; following a flyway lane pays
//!   by span; touring every staging ground
//!   in one outing latches the round.
//!   Sprinting at the roost, flame there, or
//!   a fox or wolf at the nest flushes the
//!   flock into alarm flight, and a predator
//!   working the shore raises vigilance
//!   first. Gleaning thins the flora where
//!   the flock feeds and droppings enrich
//!   the roost bank: the migration feeds
//!   back into the meadow it crosses.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same roost, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Staging/feeding grounds the lanes reach.
pub const CRANE_GROUNDS: u32 = 6;
/// Sprinting head distance that flushes.
pub const CRANE_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-nest distance that flushes.
pub const CRANE_PREDATOR_RADIUS: u32 = 3;
/// Predator distance that raises vigilance.
pub const CRANE_VIGILANCE_RADIUS: u32 = 8;
/// Ticks the flock circles post-flush.
pub const CRANE_FLUSH_TICKS: u32 = 150;
/// Ticks between flush announcements.
pub const CRANE_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const CRANE_WATCH_MIN: u32 = 4;
pub const CRANE_WATCH_MAX: u32 = 12;
/// Points witnessing a skein crossing pays.
pub const CRANE_SKEIN_POINTS: u32 = 15;
/// Points witnessing the unison dance pays.
pub const CRANE_DANCE_POINTS: u32 = 12;
/// Points witnessing a flush flight pays.
pub const CRANE_FLUSH_POINTS: u32 = 8;
/// Fresh feather ticks reading takes.
pub const CRANE_SIGN_TICKS: u32 = 25;
/// Points standing on fresh feather pays.
pub const CRANE_SIGN_POINTS: u32 = 8;
/// Feather strength that counts as fresh.
pub const CRANE_SIGN_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const CRANE_WITNESS_COOLDOWN: u32 = 600;
/// Lane strength that counts as a flyway.
pub const CRANE_LANE_MIN: u8 = 4;
/// Lane cells a followed flyway must span.
pub const CRANE_LANE_FOLLOW_MIN: u32 = 8;
/// Points completing the staging tour.
pub const CRANE_TOUR_POINTS: u32 = 14;
/// How far from the roost grounds reach.
pub const CRANE_TERRITORY_RADIUS: u32 = 30;
/// Ticks the dawn dance bout lasts.
pub const CRANE_DANCE_TICKS: u32 = 120;
/// Ticks circling on thermals lasts.
pub const CRANE_CIRCLE_TICKS: u32 = 160;
/// Ticks between leader rotations in flight.
pub const CRANE_LEADER_ROTATE: u32 = 110;
/// Ticks between bugle calls while present.
pub const CRANE_BUGLE_GAP: u32 = 180;
/// Autumn ticks before departure is due.
pub const CRANE_DEPART_TICKS: u32 = 1200;
/// Fat (0..=100) departure wants.
pub const CRANE_DEPART_FAT: u32 = 65;
/// Ground kinds: stubble, marsh, meadow.
pub const CRANE_GROUND_STUBBLE: u8 = 0;
pub const CRANE_GROUND_MARSH: u8 = 1;
pub const CRANE_GROUND_MEADOW: u8 = 2;

/// What the flock is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CraneEngineState {
    /// No roost founded yet.
    #[default]
    Searching,
    /// Winter: the roost stands empty.
    Absent,
    /// Spring: the skein is coming home.
    Arriving,
    /// Standing in the shallows, at rest.
    Roosting,
    /// Unison dance at the roost.
    Dancing,
    /// On the nest with colts.
    Nesting,
    /// Gleaning a staging ground.
    Feeding,
    /// Autumn gathering, fattening up.
    Staging,
    /// Circling up on thermals.
    Circling,
    /// Autumn: the skein leaves southbound.
    Departing,
    /// Heads up: a predator works the shore.
    Vigilant,
    /// Flushed into alarm flight.
    Scattered,
}

impl CraneEngineState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a staging wetland",
            Self::Absent => "gone south; the roost stands empty",
            Self::Arriving => "the skein is coming home",
            Self::Roosting => "roosting in the shallows",
            Self::Dancing => "dancing the unison dance",
            Self::Nesting => "on the nest with colts",
            Self::Feeding => "gleaning a staging ground",
            Self::Staging => "staging for departure",
            Self::Circling => "circling up on thermals",
            Self::Departing => "the skein leaves southbound",
            Self::Vigilant => "heads up, watching the shore",
            Self::Scattered => "flushed into alarm flight",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Absent => "absent",
            Self::Arriving => "arriving",
            Self::Roosting => "roosting",
            Self::Dancing => "dancing",
            Self::Nesting => "nesting",
            Self::Feeding => "feeding",
            Self::Staging => "staging",
            Self::Circling => "circling",
            Self::Departing => "departing",
            Self::Vigilant => "vigilant",
            Self::Scattered => "scattered",
        }
    }
}

/// A bird's place in the flock.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CraneRole {
    /// Breeding adult; leads in rotation.
    #[default]
    Adult,
    /// Last year's young, grey and lanky.
    Juvenile,
    /// This summer's colt, at the nest.
    Colt,
    /// A lone winter straggler.
    Straggler,
}

impl CraneRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Adult => "adult",
            Self::Juvenile => "juvenile",
            Self::Colt => "colt",
            Self::Straggler => "straggler",
        }
    }
}

/// What one crane is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CraneMood {
    /// Away south, off the board.
    #[default]
    Away,
    /// On the wing, in formation.
    Flying,
    /// Standing in the roost shallows.
    Roosting,
    /// Bowing and leaping in the dance.
    Dancing,
    /// Head down, gleaning.
    Feeding,
    /// On or beside the nest.
    Nesting,
    /// Head up, watching for predators.
    Vigilant,
    /// Circling in a thermal.
    Circling,
    /// Wings set, coming in to land.
    Landing,
}

/// One crane: where it is and its slot in
/// the V (slot 0 leads; the lead rotates).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct CraneBird {
    pub role: CraneRole,
    pub mood: CraneMood,
    pub pos: Point,
    /// Formation slot, 0 = leader.
    pub slot: u8,
    /// On the board right now.
    pub present: bool,
    /// Ticks left dancing, feeding, circling.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for CraneBird {
    fn default() -> Self {
        Self {
            role: CraneRole::Adult,
            mood: CraneMood::Away,
            pos: Point::default(),
            slot: 0,
            present: false,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one crane tick reads.
/// All slices are row-major board cells;
/// short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct CraneFields<'a> {
    /// Flora density per cell (gleaning).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (dry bank).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (the shallows).
    pub depth: &'a [u8],
    /// Local wind x per cell (Wind Engine).
    pub wind_x: &'a [i8],
    /// Local wind y per cell (Wind Engine).
    pub wind_y: &'a [i8],
}

impl CraneFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
        )
    }

    fn wind_at(&self, idx: usize) -> (i32, i32) {
        (
            i32::from(self.wind_x.get(idx).copied().unwrap_or(0)),
            i32::from(self.wind_y.get(idx).copied().unwrap_or(0)),
        )
    }

    /// Roost quality of a cell: shallow water
    /// to stand in, flora at the margin, low
    /// but not drowned ground; flame, ice, and
    /// deep water hold no roost.
    fn roost_score(&self, idx: usize) -> u32 {
        let (flora, flame, level, ice, depth) = self.at(idx);
        if flame > 0 || ice >= 3 || depth >= 4 {
            return 0;
        }
        let water = match depth {
            1 => 90,
            2 => 70,
            0 => 25,
            _ => 30,
        };
        let bank = 40u32.saturating_sub(
            u32::from(level.abs_diff(4)) * 5,
        );
        water + bank + u32::from(flora) * 6
    }

    /// Feeding quality of a cell for a ground
    /// kind: stubble wants thick dry flora,
    /// marsh wants shallows, meadow wants
    /// open mid-level turf.
    fn ground_score(&self, idx: usize, kind: u8) -> u32 {
        let (flora, flame, level, ice, depth) = self.at(idx);
        if flame > 0 || ice >= 3 || depth >= 4 {
            return 0;
        }
        match kind {
            CRANE_GROUND_MARSH => {
                let water = match depth {
                    1 => 80,
                    2 => 60,
                    0 => 10,
                    _ => 20,
                };
                water + u32::from(flora) * 8
            },
            CRANE_GROUND_MEADOW => {
                let turf = 40u32.saturating_sub(
                    u32::from(level.abs_diff(6)) * 5,
                );
                u32::from(flora) * 10 + turf
                    + u32::from(depth == 0) * 15
            },
            _ => {
                u32::from(flora) * 14
                    + u32::from(depth == 0) * 30
                    + u32::from(level) * 2
            },
        }
    }
}

/// Whether cranes fly this weather: storm
/// and gale ground the skein and delay both
/// crossings; rain and fog they endure.
#[must_use]
pub const fn crane_flies(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Whether bugle calls carry and echo
/// lingers: fog, rain, and still clear air
/// hold the sound over the wetland.
#[must_use]
pub const fn crane_bugle_carries(front: Front) -> bool {
    matches!(
        front,
        Front::Fog | Front::Rain | Front::Clear | Front::Bloom
    )
}

/// Ticks between skein steps by wind along
/// the heading: a tailwind hurries the
/// crossing, a headwind labours it.
#[must_use]
pub const fn crane_flight_gap(wind_along: i32) -> u32 {
    if wind_along >= 4 {
        2
    } else if wind_along >= 1 {
        3
    } else if wind_along <= -4 {
        7
    } else if wind_along <= -1 {
        5
    } else {
        4
    }
}

/// Skein speed in cells per twelve ticks,
/// the gap read the other way for reports.
#[must_use]
pub const fn crane_flight_speed(wind_along: i32) -> u32 {
    12 / crane_flight_gap(wind_along)
}

/// Gleaning rate by season (percent): autumn
/// staging feeds hardest, winter is absence.
#[must_use]
pub const fn crane_feed_rate(season: Season) -> u32 {
    match season {
        Season::Spring => 110,
        Season::Summer => 90,
        Season::Autumn => 160,
        Season::Winter => 0,
    }
}

/// Name of a staging ground kind.
#[must_use]
pub const fn crane_ground_name(kind: u8) -> &'static str {
    match kind {
        CRANE_GROUND_MARSH => "shallow marsh",
        CRANE_GROUND_MEADOW => "meadow gleaning",
        _ => "grain stubble",
    }
}

/// Points for following a flyway lane: span,
/// plus strongest lane trusted, capped so
/// one lane cannot outpay a level.
#[must_use]
pub const fn crane_lane_points(cells: u32, peak_lane: u8) -> u32 {
    let points = cells / 2 + peak_lane as u32;
    if points > 30 { 30 } else { points }
}

/// Flock shape for a seed and season:
/// (adults, juveniles, colts).
///
/// Adults and last year's juveniles travel
/// together; colts exist only in summer, at
/// the nest; winter is absence (a straggler
/// is the engine's own mild-weather call).
#[must_use]
pub const fn crane_family(
    seed: u64,
    season: Season,
) -> (u8, u8, u8) {
    match season {
        Season::Winter => (0, 0, 0),
        Season::Summer => (
            6 + (hash(seed, 71) % 4) as u8,
            1 + (hash(seed, 73) % 3) as u8,
            1 + (hash(seed, 79) % 2) as u8,
        ),
        Season::Spring | Season::Autumn => (
            6 + (hash(seed, 71) % 4) as u8,
            2 + (hash(seed, 73) % 3) as u8,
            0,
        ),
    }
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the crane's
/// only dice: same ground, same roost, same
/// straggler winters.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the crane engine wants
/// announced or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CraneEvent {
    /// The flock claimed roost and grounds.
    Founded { adults: u8, juveniles: u8 },
    /// The spring skein entered the board.
    ArrivalBegun { birds: u32 },
    /// The skein landed at the roost.
    Arrived { arrivals: u32 },
    /// Quiet company witnessed a crossing.
    SkeinWitness { points: u32, total: u32 },
    /// A bugle call rolled over the wetland.
    Bugle { bugles: u64 },
    /// The unison dance began at dawn.
    Dance { dances: u64 },
    /// Quiet company witnessed the dance.
    DanceWitness { points: u32, total: u32 },
    /// Colts hatched / emerged at the nest.
    ColtsEmerged { colts: u32 },
    /// A colt imitated the dance.
    ColtImitates { imitations: u64 },
    /// The flock settled to glean a ground.
    FeedBout { ground: u8, feeds: u64 },
    /// Autumn staging gathering began.
    Staging { fat: u32 },
    /// Practice circling on thermals began.
    Circling { circles: u64 },
    /// The lead rotated in formation.
    LeaderRotated { rotations: u64 },
    /// Weather delayed a crossing.
    Delayed { delays: u32 },
    /// The departure skein left the board.
    Departed { departures: u32 },
    /// A winter straggler stands at the roost.
    Straggler { stragglers: u32 },
    /// Predator near: vigilance rose.
    Vigilance { raises: u32 },
    /// The flock flushed into alarm flight.
    Scattered { alarms: u32 },
    /// Quiet company witnessed the flush.
    FlushWitness { points: u32, total: u32 },
    /// Standing on fresh feather sign, read.
    SignRead { points: u32, total: u32 },
    /// A flyway lane followed and paid.
    LaneFollowed { points: u32, cells: u32, total: u32 },
    /// Every staging ground toured in an outing.
    GroundTour { points: u32, total: u32 },
    /// The flock came home to the roost.
    Returned { returns: u32 },
}

/// Flight kind codes for the skein centre.
const FLIGHT_NONE: u8 = 0;
const FLIGHT_ARRIVAL: u8 = 1;
const FLIGHT_DEPARTURE: u8 = 2;
const FLIGHT_TO_GROUND: u8 = 3;
const FLIGHT_TO_ROOST: u8 = 4;
const FLIGHT_CIRCLE: u8 = 5;
const FLIGHT_FLUSH: u8 = 6;

/// The flock's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/present/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct CraneEngine {
    /// Crane marks visible (`0` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the roost has been founded.
    pub founded: bool,
    /// The staging wetland roost cell.
    pub roost: Point,
    /// The nest cell, on the dry bank.
    pub nest: Point,
    /// Staging/feeding grounds.
    pub grounds: Vec<Point>,
    /// Ground kind each ground favours.
    pub ground_kinds: Vec<u8>,
    /// Food left at each ground.
    pub ground_food: Vec<u32>,
    /// The flock itself.
    pub flock: Vec<CraneBird>,
    /// Feather/down sign 0..=9 per cell.
    pub feather: Vec<u8>,
    /// Bugle-call echo 0..=9 per cell.
    pub echo: Vec<u8>,
    /// Thermal lift 0..=9 per cell.
    pub thermal: Vec<u8>,
    /// Staging wear 0..=9 per cell.
    pub wear: Vec<u8>,
    /// Worn flyway lane 0..=9 per cell.
    pub lane: Vec<u8>,
    /// Skein shadow 0..=9 per cell.
    pub shadow: Vec<u8>,
    /// Gleaned cells the game layer has not
    /// yet thinned in the flora.
    pub pending_glean: Vec<Point>,
    /// Dropping-enriched cells the game layer
    /// has not yet fed back into the flora.
    pub pending_droppings: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The flock's state as of the last tick.
    pub state: CraneEngineState,
    /// Birds present on the board last tick.
    pub present: u32,
    /// Birds airborne last tick.
    pub airborne: u32,
    /// Flock fat/condition 0..=100.
    pub fat: u32,
    /// Vigilance 0..=9: heads up near shore.
    pub vigilance: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// Skein centre (leader's cell).
    pub center: Point,
    /// Flight altitude 0..=9.
    pub altitude: u8,
    /// Heading of the skein, cardinal-ish.
    pub heading: (i8, i8),
    /// Next ground on the feeding circuit.
    pub ground_index: u32,
    /// Grounds visited this outing (flock).
    pub grounds_visited: u32,
    /// Whether bugles carry this weather.
    pub bugle_carries: bool,
    /// Wind along the heading last tick:
    /// positive tailwind, negative headwind.
    pub wind_along: i32,
    /// Feather freshness on the head cell.
    pub head_feather: u8,
    /// Fresh feather ticks kept standing.
    pub sign_ticks: u32,
    /// Lane cells spanned by the current
    /// following, and its peak strength.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Staging grounds visited this outing.
    pub tour_mask: u32,
    tour_done: bool,
    /// Whether the flock is on the board.
    pub here: bool,
    /// Whether a straggler winter is on.
    pub straggler: bool,
    // Run ledger.
    pub ticks: u64,
    pub arrivals: u32,
    pub departures: u32,
    pub crossings: u32,
    pub dances: u64,
    pub imitations: u64,
    pub feeds: u64,
    pub gleaned: u64,
    pub bugles: u64,
    pub circles: u64,
    pub rotations: u64,
    pub delays: u32,
    pub returns: u32,
    pub colts_raised: u32,
    pub stragglers: u32,
    pub vigilance_raises: u32,
    pub alarms: u32,
    pub peak_present: u32,
    pub peak_airborne: u32,
    pub skein_witnesses: u32,
    pub skein_points: u32,
    pub dance_witnesses: u32,
    pub dance_points: u32,
    pub flush_witnesses: u32,
    pub flush_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub lane_follows: u32,
    pub lane_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    season_ticks: u32,
    flight_kind: u8,
    flight_target: Point,
    flight_ticks: u32,
    move_timer: u32,
    activity_ticks: u32,
    migration_timer: u32,
    departure_due: bool,
    departure_after_circle: bool,
    arrival_due: bool,
    flight_witnessed: bool,
    dance_witnessed: bool,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    witness_cooldown: u32,
    vigilance_cooldown: u32,
    delay_cooldown: u32,
    bugle_timer: u32,
    feed_timer: u32,
    practice_timer: u32,
}

impl Default for CraneEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            roost: Point::default(),
            nest: Point::default(),
            grounds: Vec::new(),
            ground_kinds: Vec::new(),
            ground_food: Vec::new(),
            flock: Vec::new(),
            feather: Vec::new(),
            echo: Vec::new(),
            thermal: Vec::new(),
            wear: Vec::new(),
            lane: Vec::new(),
            shadow: Vec::new(),
            pending_glean: Vec::new(),
            pending_droppings: Vec::new(),
            generated: false,
            head: Point::default(),
            state: CraneEngineState::Searching,
            present: 0,
            airborne: 0,
            fat: 50,
            vigilance: 0,
            season: Season::Spring,
            center: Point::default(),
            altitude: 0,
            heading: (0, -1),
            ground_index: 0,
            grounds_visited: 0,
            bugle_carries: true,
            wind_along: 0,
            head_feather: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            here: false,
            straggler: false,
            ticks: 0,
            arrivals: 0,
            departures: 0,
            crossings: 0,
            dances: 0,
            imitations: 0,
            feeds: 0,
            gleaned: 0,
            bugles: 0,
            circles: 0,
            rotations: 0,
            delays: 0,
            returns: 0,
            colts_raised: 0,
            stragglers: 0,
            vigilance_raises: 0,
            alarms: 0,
            peak_present: 0,
            peak_airborne: 0,
            skein_witnesses: 0,
            skein_points: 0,
            dance_witnesses: 0,
            dance_points: 0,
            flush_witnesses: 0,
            flush_points: 0,
            sign_reads: 0,
            sign_points: 0,
            lane_follows: 0,
            lane_points: 0,
            tours: 0,
            tour_points: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            season_ticks: 0,
            flight_kind: FLIGHT_NONE,
            flight_target: Point::default(),
            flight_ticks: 0,
            move_timer: 0,
            activity_ticks: 0,
            migration_timer: 0,
            departure_due: false,
            departure_after_circle: false,
            arrival_due: false,
            flight_witnessed: false,
            dance_witnessed: false,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            witness_cooldown: 0,
            vigilance_cooldown: 0,
            delay_cooldown: 0,
            bugle_timer: 0,
            feed_timer: 0,
            practice_timer: 0,
        }
    }
}

impl CraneEngine {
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
        self.feather = vec![0; cells];
        self.echo = vec![0; cells];
        self.thermal = vec![0; cells];
        self.wear = vec![0; cells];
        self.lane = vec![0; cells];
        self.shadow = vec![0; cells];
        self.generated = true;
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.lane.len() == self.cells()
            && !self.lane.is_empty()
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
        !self.lane.is_empty() && self.width > 0
    }

    fn field_at(field: &[u8], idx: Option<usize>) -> u8 {
        idx.and_then(|i| field.get(i).copied()).unwrap_or(0)
    }

    #[must_use]
    pub fn feather_at(&self, point: Point) -> u8 {
        Self::field_at(&self.feather, self.index(point))
    }

    #[must_use]
    pub fn echo_at(&self, point: Point) -> u8 {
        Self::field_at(&self.echo, self.index(point))
    }

    #[must_use]
    pub fn thermal_at(&self, point: Point) -> u8 {
        Self::field_at(&self.thermal, self.index(point))
    }

    #[must_use]
    pub fn wear_at(&self, point: Point) -> u8 {
        Self::field_at(&self.wear, self.index(point))
    }

    #[must_use]
    pub fn lane_at(&self, point: Point) -> u8 {
        Self::field_at(&self.lane, self.index(point))
    }

    #[must_use]
    pub fn shadow_at(&self, point: Point) -> u8 {
        Self::field_at(&self.shadow, self.index(point))
    }

    #[must_use]
    pub fn is_roost(&self, point: Point) -> bool {
        self.founded && point == self.roost
    }

    #[must_use]
    pub fn is_nest(&self, point: Point) -> bool {
        self.founded && point == self.nest
    }

    #[must_use]
    pub fn is_ground(&self, point: Point) -> bool {
        self.grounds.contains(&point)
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

    /// The bird standing/flying on a cell.
    #[must_use]
    pub fn bird_at(&self, point: Point) -> Option<CraneRole> {
        self.flock
            .iter()
            .find(|bird| bird.present && bird.pos == point)
            .map(|bird| bird.role)
    }

    /// (adults, juveniles, colts, stragglers)
    /// present on the board.
    #[must_use]
    pub fn flock_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0, 0, 0, 0);
        for bird in &self.flock {
            if !bird.present {
                continue;
            }
            match bird.role {
                CraneRole::Adult => counts.0 += 1,
                CraneRole::Juvenile => counts.1 += 1,
                CraneRole::Colt => counts.2 += 1,
                CraneRole::Straggler => counts.3 += 1,
            }
        }
        counts
    }

    fn count_cells(field: &[u8], min: u8) -> u32 {
        u32::try_from(field.iter().filter(|&&v| v >= min).count())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn feather_cells(&self) -> u32 {
        Self::count_cells(&self.feather, 1)
    }

    #[must_use]
    pub fn echo_cells(&self) -> u32 {
        Self::count_cells(&self.echo, 1)
    }

    #[must_use]
    pub fn thermal_cells(&self) -> u32 {
        Self::count_cells(&self.thermal, 4)
    }

    #[must_use]
    pub fn wear_cells(&self) -> u32 {
        Self::count_cells(&self.wear, 1)
    }

    #[must_use]
    pub fn lane_cells(&self) -> u32 {
        Self::count_cells(&self.lane, CRANE_LANE_MIN)
    }

    #[must_use]
    pub fn shadow_cells(&self) -> u32 {
        Self::count_cells(&self.shadow, 1)
    }

    /// Test/staging hooks: paint sign directly.
    pub fn set_feather(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.feather.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    pub fn set_lane(&mut self, point: Point, strength: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.lane.get_mut(idx)
        {
            *cell = strength.min(9);
        }
    }

    pub fn set_thermal(&mut self, point: Point, lift: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.thermal.get_mut(idx)
        {
            *cell = lift.min(9);
        }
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
            0 => Self::paint(&mut self.feather, idx, strength),
            1 => Self::paint(&mut self.echo, idx, strength),
            2 => Self::paint(&mut self.thermal, idx, strength),
            3 => Self::paint(&mut self.wear, idx, strength),
            4 => Self::paint(&mut self.lane, idx, strength),
            _ => Self::paint(&mut self.shadow, idx, strength),
        }
    }

    /// Paint a soft disc of a field: sign
    /// spreads wider than the bird that made it.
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

    /// Wear a flyway lane between two cells,
    /// cell by cell: the route the skein
    /// trusts, readable on the ground.
    fn drive_lane(&mut self, from: Point, to: Point, strength: u8) {
        let mut pos = from;
        for _ in 0..512 {
            self.paint_at(4, pos, strength);
            if pos == to {
                break;
            }
            pos = step_toward(pos, to);
        }
        self.paint_at(4, to, strength);
    }

    /// Found the roost in the best shallow
    /// wetland the board offers, set the nest
    /// on its dry bank, pick six staging
    /// grounds (stubble, marsh, meadow in
    /// rotation) scored from flora, water, and
    /// terrain, wear the flyway lanes north,
    /// south, and out to every ground, seed
    /// thermal lift over open ground, and
    /// shape the flock for the season: spring
    /// arrives on the wing, summer nests with
    /// colts, autumn stages fat, winter is
    /// absence bar a mild-weather straggler.
    /// Best-site fallback keeps any board
    /// habitable, wetland or no wetland.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: roost, nest, grounds, lanes, flock"
    )]
    fn found(&mut self, season: Season, fields: CraneFields<'_>) {
        self.founded = true;
        self.season = season;
        let width = i32::from(self.width);
        let height = i32::from(self.height);
        // Roost: shallow water, flora margin,
        // away from the walls.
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
            let score = fields.roost_score(idx);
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
        self.roost = best.map_or_else(
            || self.clamp_interior(width / 2, height / 2),
            |(_, point)| point,
        );
        // Nest: on the dry bank beside the
        // roost, toward the board's heart.
        let toward_x = if i32::from(self.roost.x) < width / 2 {
            2
        } else {
            -2
        };
        self.nest = self.clamp_interior(
            i32::from(self.roost.x) + toward_x,
            i32::from(self.roost.y) - 1,
        );
        // Staging grounds: best score per kind
        // in rotation, kept apart, in range.
        self.grounds.clear();
        self.ground_kinds.clear();
        self.ground_food.clear();
        for slot in 0..CRANE_GROUNDS {
            let kind = u8::try_from(slot % 3).unwrap_or(0);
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
                let dist = manhattan(point, self.roost);
                if !(5..=CRANE_TERRITORY_RADIUS).contains(&dist) {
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
                    .any(|&ground| manhattan(ground, point) < 6)
                {
                    continue;
                }
                self.grounds.push(point);
                self.ground_kinds.push(kind);
                self.ground_food.push(60);
                break;
            }
        }
        // Sparse boards still get grounds: ring
        // the roost at fixed bearings.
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
        while self.grounds.len() < CRANE_GROUNDS as usize {
            let (dx, dy) = bearings[bearing % bearings.len()];
            bearing += 1;
            let point = self.clamp_interior(
                i32::from(self.roost.x) + dx,
                i32::from(self.roost.y) + dy,
            );
            if self.grounds.contains(&point) {
                continue;
            }
            let kind =
                u8::try_from(self.grounds.len() % 3).unwrap_or(0);
            self.grounds.push(point);
            self.ground_kinds.push(kind);
            self.ground_food.push(60);
        }
        // Thermal lift seeds over open, sunlit
        // ground: high flora, low water.
        for idx in 0..self.cells() {
            let (flora, _flame, level, _ice, depth) =
                fields.at(idx);
            if depth == 0
                && flora >= 5
                && hash(self.seed, idx + 8192).is_multiple_of(3)
            {
                let lift = (2 + u32::from(level) / 3).min(6);
                if let Some(cell) = self.thermal.get_mut(idx) {
                    *cell = u8::try_from(lift).unwrap_or(2);
                }
            }
        }
        // Flyway lanes: north and south through
        // the roost, and out to every ground.
        let north = self.clamp_interior(
            i32::from(self.roost.x),
            1,
        );
        let south = self.clamp_interior(
            i32::from(self.roost.x),
            height - 2,
        );
        self.drive_lane(north, self.roost, 6);
        self.drive_lane(self.roost, south, 7);
        let grounds = self.grounds.clone();
        for ground in grounds {
            self.drive_lane(self.roost, ground, 5);
            self.paint_disc(3, ground, 5);
        }
        self.paint_disc(3, self.roost, 7);
        self.paint_disc(0, self.roost, 6);
        // The flock for the season.
        let (adults, juveniles, colts) =
            crane_family(self.seed, season);
        self.build_flock(adults, juveniles, colts);
        self.fat = match season {
            Season::Spring => 45,
            Season::Summer => 55,
            Season::Autumn => 58,
            Season::Winter => 40,
        };
        self.center = self.roost;
        match season {
            Season::Spring => {
                // Homecoming: the skein enters
                // from the south edge at once.
                self.here = true;
                self.begin_arrival();
            },
            Season::Summer | Season::Autumn => {
                self.here = true;
                self.place_grounded(self.roost);
                if colts > 0 {
                    self.colts_raised =
                        self.colts_raised.saturating_add(1);
                }
            },
            Season::Winter => {
                self.here = false;
                self.maybe_straggler(Front::Clear);
            },
        }
        self.peak_present = self.present_count();
    }

    fn build_flock(&mut self, adults: u8, juveniles: u8, colts: u8) {
        self.flock.clear();
        let mut slot = 0u8;
        for _ in 0..adults {
            self.flock.push(CraneBird {
                role: CraneRole::Adult,
                slot,
                present: true,
                pos: self.roost,
                ..CraneBird::default()
            });
            slot = slot.saturating_add(1);
        }
        for _ in 0..juveniles {
            self.flock.push(CraneBird {
                role: CraneRole::Juvenile,
                slot,
                present: true,
                pos: self.roost,
                ..CraneBird::default()
            });
            slot = slot.saturating_add(1);
        }
        for _ in 0..colts {
            self.flock.push(CraneBird {
                role: CraneRole::Colt,
                slot,
                present: true,
                pos: self.nest,
                ..CraneBird::default()
            });
            slot = slot.saturating_add(1);
        }
    }

    fn present_count(&self) -> u32 {
        u32::try_from(
            self.flock.iter().filter(|bird| bird.present).count(),
        )
        .unwrap_or(0)
    }

    /// A mild winter may keep one straggler
    /// standing in the empty roost.
    fn maybe_straggler(&mut self, front: Front) {
        if self.straggler || self.here {
            return;
        }
        let mild = matches!(
            front,
            Front::Clear | Front::Bloom | Front::Rain
        );
        if mild && hash(self.seed ^ self.ticks, 31337).is_multiple_of(3) {
            self.straggler = true;
            self.stragglers = self.stragglers.saturating_add(1);
            self.flock.clear();
            self.flock.push(CraneBird {
                role: CraneRole::Straggler,
                mood: CraneMood::Roosting,
                pos: self.roost,
                slot: 0,
                present: true,
                ..CraneBird::default()
            });
            self.center = self.roost;
        }
    }

    /// The season turned: spring calls the
    /// skein home, summer hatches colts,
    /// autumn gathers the staging flock and
    /// grows colts into juveniles, winter is
    /// absence — a late flock departs, a mild
    /// one may leave a straggler.
    fn season_turn(
        &mut self,
        season: Season,
        front: Front,
        events: &mut Vec<CraneEvent>,
    ) {
        self.season = season;
        self.season_ticks = 0;
        match season {
            Season::Spring => {
                self.straggler = false;
                if !self.here {
                    self.arrival_due = true;
                    self.migration_timer = 60;
                }
            },
            Season::Summer => {
                if self.here {
                    let colts = crane_family(
                        self.seed ^ self.ticks,
                        Season::Summer,
                    )
                    .2;
                    let have = self
                        .flock
                        .iter()
                        .filter(|bird| bird.role == CraneRole::Colt)
                        .count();
                    if have == 0 && colts > 0 {
                        let mut slot = u8::try_from(
                            self.flock.len().min(250),
                        )
                        .unwrap_or(0);
                        for _ in 0..colts {
                            self.flock.push(CraneBird {
                                role: CraneRole::Colt,
                                mood: CraneMood::Nesting,
                                pos: self.nest,
                                slot,
                                present: true,
                                ..CraneBird::default()
                            });
                            slot = slot.saturating_add(1);
                        }
                        self.colts_raised =
                            self.colts_raised.saturating_add(1);
                        events.push(CraneEvent::ColtsEmerged {
                            colts: u32::from(colts),
                        });
                    }
                }
            },
            Season::Autumn => {
                // Colts grow into juveniles; the
                // flock gathers to staging.
                for bird in &mut self.flock {
                    if bird.role == CraneRole::Colt {
                        bird.role = CraneRole::Juvenile;
                    }
                }
                if self.here {
                    events.push(CraneEvent::Staging {
                        fat: self.fat,
                    });
                }
                for food in &mut self.ground_food {
                    *food = (*food).max(50);
                }
            },
            Season::Winter => {
                if self.here
                    && self.flight_kind != FLIGHT_DEPARTURE
                {
                    // Late: departure is due at
                    // once, weather permitting.
                    self.departure_due = true;
                    self.migration_timer = 0;
                } else if !self.here {
                    self.maybe_straggler(front);
                    if self.straggler {
                        events.push(CraneEvent::Straggler {
                            stragglers: self.stragglers,
                        });
                    }
                }
            },
        }
    }

    /// Formation offset for a slot behind the
    /// leader: pairs trail on both arms of
    /// the V, colts tucked inside.
    fn formation_offset(&self, slot: u8) -> (i32, i32) {
        if slot == 0 {
            return (0, 0);
        }
        let rank = i32::from(slot.div_ceil(2));
        let side = if slot % 2 == 1 { 1 } else { -1 };
        let (hx, hy) = (i32::from(self.heading.0), i32::from(self.heading.1));
        // Behind the leader, out on the arm.
        let back_x = -hx * rank;
        let back_y = -hy * rank;
        let perp_x = -hy * side * rank;
        let perp_y = hx * side * rank;
        (back_x + perp_x, back_y + perp_y)
    }

    /// Lay the flock out in V formation
    /// around the skein centre.
    fn place_formation(&mut self) {
        let center = self.center;
        let offsets: Vec<(i32, i32)> = self
            .flock
            .iter()
            .map(|bird| self.formation_offset(bird.slot))
            .collect();
        let (width, height) = (self.width, self.height);
        for (bird, (dx, dy)) in
            self.flock.iter_mut().zip(offsets)
        {
            if bird.present {
                bird.pos = clamp_point(
                    width,
                    height,
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                bird.mood = if self.altitude <= 2 {
                    CraneMood::Landing
                } else if self.flight_kind == FLIGHT_CIRCLE
                    || self.flight_kind == FLIGHT_FLUSH
                {
                    CraneMood::Circling
                } else {
                    CraneMood::Flying
                };
            }
        }
    }

    /// Lay the flock out grounded around a
    /// centre: a loose standing ring, colts
    /// at the nest, sentinels on the edge.
    fn place_grounded(&mut self, center: Point) {
        self.center = center;
        self.altitude = 0;
        let ring = [
            (0, 0),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (2, 1),
            (-2, 1),
            (2, -1),
            (-2, -1),
            (1, 2),
            (-1, 2),
            (3, 0),
            (-3, 0),
            (0, 3),
        ];
        let nest = self.nest;
        let roost = self.roost;
        let (width, height) = (self.width, self.height);
        for (i, bird) in self.flock.iter_mut().enumerate() {
            if !bird.present {
                continue;
            }
            if bird.role == CraneRole::Colt
                && center == roost
            {
                bird.pos = nest;
                bird.mood = CraneMood::Nesting;
                continue;
            }
            let (dx, dy) = ring[i % ring.len()];
            bird.pos = clamp_point(
                width,
                height,
                i32::from(center.x) + dx,
                i32::from(center.y) + dy,
            );
            if bird.mood == CraneMood::Flying
                || bird.mood == CraneMood::Circling
                || bird.mood == CraneMood::Landing
                || bird.mood == CraneMood::Away
            {
                bird.mood = CraneMood::Roosting;
            }
        }
    }

    fn set_mood(&mut self, mood: CraneMood) {
        for bird in &mut self.flock {
            if bird.present && bird.role != CraneRole::Colt {
                bird.mood = mood;
            }
        }
    }

    /// Take off toward a target in formation.
    fn takeoff(&mut self, kind: u8, target: Point) {
        self.flight_kind = kind;
        self.flight_target = target;
        self.flight_ticks = 0;
        self.move_timer = 0;
        self.activity_ticks = 0;
        self.flight_witnessed = false;
        self.altitude = self.altitude.max(2);
        self.update_heading(target);
        self.place_formation();
    }

    fn update_heading(&mut self, target: Point) {
        let dx = i32::from(target.x) - i32::from(self.center.x);
        let dy = i32::from(target.y) - i32::from(self.center.y);
        self.heading = if dx.abs() >= dy.abs() && dx != 0 {
            (if dx > 0 { 1 } else { -1 }, 0)
        } else if dy != 0 {
            (0, if dy > 0 { 1 } else { -1 })
        } else {
            self.heading
        };
    }

    /// Begin the spring homecoming: the skein
    /// enters from the south edge, bugling.
    fn begin_arrival(&mut self) {
        let (adults, juveniles, _colts) =
            crane_family(self.seed ^ self.ticks, Season::Spring);
        if self.flock.is_empty()
            || self
                .flock
                .iter()
                .all(|bird| bird.role == CraneRole::Straggler)
        {
            self.build_flock(adults, juveniles, 0);
        }
        self.straggler = false;
        self.here = true;
        self.arrival_due = false;
        self.center = self.clamp_interior(
            i32::from(self.roost.x),
            i32::from(self.height) - 2,
        );
        self.altitude = 7;
        self.crossings = self.crossings.saturating_add(1);
        self.takeoff(FLIGHT_ARRIVAL, self.roost);
    }

    /// Begin departure: circle up on thermals
    /// first, then leave southbound.
    fn begin_departure(&mut self, events: &mut Vec<CraneEvent>) {
        self.departure_due = false;
        self.departure_after_circle = true;
        self.crossings = self.crossings.saturating_add(1);
        self.circles = self.circles.saturating_add(1);
        events.push(CraneEvent::Circling {
            circles: self.circles,
        });
        self.takeoff(FLIGHT_CIRCLE, self.roost);
        // Mark the circle as pre-departure by
        // aiming the eventual exit south.
        self.flight_target = self.clamp_interior(
            i32::from(self.roost.x),
            i32::from(self.height) - 2,
        );
    }

    fn in_watch_ring(&self, head: Point, sprinting: bool) -> bool {
        if sprinting {
            return false;
        }
        let dist = manhattan(head, self.center);
        (CRANE_WATCH_MIN..=CRANE_WATCH_MAX).contains(&dist)
    }

    fn witnessed(&self, head: Point, sprinting: bool) -> bool {
        self.witness_cooldown == 0
            && self.in_watch_ring(head, sprinting)
    }

    /// One tick of the migration: found or
    /// turn the season, decay sign, answer
    /// weather, predators, and the player's
    /// verbs, and fly/feed/dance the flock.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: flock, weather, verbs, ledger"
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
        fields: CraneFields<'_>,
    ) -> Vec<CraneEvent> {
        let mut events = Vec::new();
        if self.lane.len() != self.cells() {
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
        self.vigilance_cooldown =
            self.vigilance_cooldown.saturating_sub(1);
        self.delay_cooldown =
            self.delay_cooldown.saturating_sub(1);
        self.bugle_carries = crane_bugle_carries(front);
        let _ = front_intensity;

        if !self.founded {
            self.found(season, fields);
            let (adults, juveniles, _colts, _strag) =
                self.flock_counts();
            events.push(CraneEvent::Founded {
                adults: u8::try_from(adults).unwrap_or(0),
                juveniles: u8::try_from(juveniles).unwrap_or(0),
            });
            if season == Season::Spring && self.here {
                events.push(CraneEvent::ArrivalBegun {
                    birds: self.present_count(),
                });
            }
            if self.straggler {
                events.push(CraneEvent::Straggler {
                    stragglers: self.stragglers,
                });
            }
            self.prev_season = Some(season);
        } else if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, front, &mut events);
        }
        self.season = season;

        // Phase turns reset the outing tour at
        // dawn and start the dance in season.
        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            if phase == SunPhase::Dawn {
                self.tour_mask = 0;
                self.tour_done = false;
                self.grounds_visited = 0;
                if self.here
                    && self.flight_kind == FLIGHT_NONE
                    && matches!(
                        season,
                        Season::Spring | Season::Summer
                    )
                    && crane_flies(front)
                {
                    self.activity_ticks = CRANE_DANCE_TICKS;
                    self.dance_witnessed = false;
                    self.dances = self.dances.saturating_add(1);
                    self.set_mood(CraneMood::Dancing);
                    events.push(CraneEvent::Dance {
                        dances: self.dances,
                    });
                    // Droppings enrich the bank.
                    if !self.pending_droppings.contains(&self.roost)
                    {
                        self.pending_droppings.push(self.roost);
                    }
                }
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        self.decay_fields(phase, front);
        self.update_thermals(phase, season, fields);

        // Wind along the heading, from the
        // Wind Engine's local field.
        if let Some(idx) = self.index(self.center) {
            let (wx, wy) = fields.wind_at(idx);
            self.wind_along = wx * i32::from(self.heading.0)
                + wy * i32::from(self.heading.1);
        }

        // Migration scheduling and weather
        // delays: storm/gale hold both crossings.
        if self.arrival_due {
            if self.migration_timer > 0 {
                self.migration_timer -= 1;
            } else if crane_flies(front) {
                self.begin_arrival();
                events.push(CraneEvent::ArrivalBegun {
                    birds: self.present_count(),
                });
            } else {
                self.note_delay(&mut events);
            }
        }
        // Autumn departure becomes due on fat
        // and season age; winter forces it.
        if self.here
            && self.flight_kind == FLIGHT_NONE
            && season == Season::Autumn
            && self.season_ticks >= CRANE_DEPART_TICKS
            && (self.fat >= CRANE_DEPART_FAT
                || self.season_ticks >= CRANE_DEPART_TICKS * 2)
        {
            self.departure_due = true;
        }
        if self.departure_due && self.here {
            if self.flight_kind != FLIGHT_NONE {
                // Wait for the current flight.
            } else if crane_flies(front)
                && phase != SunPhase::Night
            {
                self.begin_departure(&mut events);
            } else if !crane_flies(front) {
                self.note_delay(&mut events);
            }
        }

        // Vigilance and flush: fox/wolf on the
        // shore, sprinting head, flame at the
        // roost or nest.
        self.answer_threats(
            head,
            sprinting,
            front,
            predators,
            fields,
            &mut events,
        );

        // The flock at work.
        if self.here || self.straggler {
            if self.flight_kind == FLIGHT_NONE {
                self.grounded(
                    phase, season, front, &mut events,
                );
            } else {
                self.fly(head, sprinting, front, &mut events);
            }
        } else if season == Season::Winter
            && self.ticks.is_multiple_of(600)
        {
            self.maybe_straggler(front);
            if self.straggler
                && self.vigilance_cooldown == 0
            {
                self.vigilance_cooldown = 600;
                events.push(CraneEvent::Straggler {
                    stragglers: self.stragglers,
                });
            }
        }

        // Bugle calls roll over the wetland
        // while the flock is present.
        if (self.here || self.straggler)
            && self.bugle_carries
        {
            self.bugle_timer = self.bugle_timer.saturating_add(1);
            if self.bugle_timer >= CRANE_BUGLE_GAP {
                self.bugle_timer = 0;
                self.bugles = self.bugles.saturating_add(1);
                let center = self.center;
                self.paint_disc(1, center, 9);
                events.push(CraneEvent::Bugle {
                    bugles: self.bugles,
                });
            }
        }

        // Player verbs.
        self.player_verbs(head, sprinting, &mut events);

        // State and ledger for HUD and summary.
        self.present = self.present_count();
        self.airborne = if self.flight_kind == FLIGHT_NONE {
            0
        } else {
            self.present
        };
        self.peak_present = self.peak_present.max(self.present);
        self.peak_airborne =
            self.peak_airborne.max(self.airborne);
        self.head_feather = self.feather_at(head);
        self.state = self.derive_state(season);
        self.prev_head = Some(head);
        events
    }

    fn note_delay(&mut self, events: &mut Vec<CraneEvent>) {
        if self.delay_cooldown == 0 {
            self.delay_cooldown = 300;
            self.delays = self.delays.saturating_add(1);
            events.push(CraneEvent::Delayed {
                delays: self.delays,
            });
        }
    }

    fn derive_state(&self, season: Season) -> CraneEngineState {
        if !self.founded {
            return CraneEngineState::Searching;
        }
        if !self.here && !self.straggler {
            return CraneEngineState::Absent;
        }
        match self.flight_kind {
            FLIGHT_ARRIVAL => return CraneEngineState::Arriving,
            FLIGHT_DEPARTURE => {
                return CraneEngineState::Departing;
            },
            FLIGHT_CIRCLE => return CraneEngineState::Circling,
            FLIGHT_FLUSH => return CraneEngineState::Scattered,
            FLIGHT_TO_GROUND => {
                return CraneEngineState::Feeding;
            },
            FLIGHT_TO_ROOST => {
                return CraneEngineState::Roosting;
            },
            _ => {},
        }
        if self.vigilance >= 5 {
            return CraneEngineState::Vigilant;
        }
        if self.activity_ticks > 0
            && self
                .flock
                .iter()
                .any(|bird| bird.mood == CraneMood::Dancing)
        {
            return CraneEngineState::Dancing;
        }
        if season == Season::Autumn && self.here {
            return CraneEngineState::Staging;
        }
        if self.center != self.roost
            && self.is_ground(self.center)
        {
            return CraneEngineState::Feeding;
        }
        if season == Season::Summer
            && self.flock_counts().2 > 0
            && self.center == self.roost
        {
            return CraneEngineState::Nesting;
        }
        CraneEngineState::Roosting
    }

    /// Sign decays: echo and shadow fast,
    /// feather slower, wear and lane slowest;
    /// rain washes feather, fog holds echo.
    fn decay_fields(&mut self, phase: SunPhase, front: Front) {
        let echo_gap = if self.bugle_carries { 18 } else { 8 };
        if self.ticks.is_multiple_of(echo_gap) {
            for cell in &mut self.echo {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(6) {
            for cell in &mut self.shadow {
                *cell = cell.saturating_sub(1);
            }
        }
        let feather_gap = if front == Front::Rain {
            40
        } else {
            90
        };
        if self.ticks.is_multiple_of(feather_gap) {
            for cell in &mut self.feather {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(240) {
            for cell in &mut self.wear {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(480) {
            for cell in &mut self.lane {
                if *cell > 4 {
                    *cell -= 1;
                }
            }
        }
        if phase == SunPhase::Night
            && self.ticks.is_multiple_of(30)
        {
            for cell in &mut self.thermal {
                *cell = cell.saturating_sub(1);
            }
        }
    }

    /// Thermals build over open ground by day,
    /// strongest in summer, and feed circling.
    fn update_thermals(
        &mut self,
        phase: SunPhase,
        season: Season,
        fields: CraneFields<'_>,
    ) {
        if phase != SunPhase::Day
            || !self.ticks.is_multiple_of(60)
        {
            return;
        }
        let cap = match season {
            Season::Summer => 9,
            Season::Spring | Season::Autumn => 7,
            Season::Winter => 3,
        };
        for idx in 0..self.cells() {
            let (flora, flame, _level, _ice, depth) =
                fields.at(idx);
            if flame == 0
                && depth == 0
                && flora >= 5
                && let Some(cell) = self.thermal.get_mut(idx)
            {
                *cell = (*cell).saturating_add(1).min(cap);
            }
        }
    }

    /// Predators, sprint, and flame: vigilance
    /// first, then the flush into alarm flight.
    fn answer_threats(
        &mut self,
        head: Point,
        sprinting: bool,
        front: Front,
        predators: &[Point],
        fields: CraneFields<'_>,
        events: &mut Vec<CraneEvent>,
    ) {
        if !self.here && !self.straggler {
            self.vigilance = 0;
            return;
        }
        let center = self.center;
        let nearest = predators
            .iter()
            .map(|&predator| manhattan(predator, center))
            .min();
        let nest_threat = predators.iter().any(|&predator| {
            manhattan(predator, self.nest)
                <= CRANE_PREDATOR_RADIUS
        });
        // Vigilance rises with a shore predator.
        if let Some(dist) = nearest {
            if dist <= CRANE_VIGILANCE_RADIUS
                && self.flight_kind == FLIGHT_NONE
            {
                let level = 9u32.saturating_sub(dist);
                if level > self.vigilance {
                    self.vigilance = level;
                    if self.vigilance_cooldown == 0 {
                        self.vigilance_cooldown = 240;
                        self.vigilance_raises = self
                            .vigilance_raises
                            .saturating_add(1);
                        events.push(CraneEvent::Vigilance {
                            raises: self.vigilance_raises,
                        });
                    }
                }
                if dist <= 6 {
                    self.set_mood(CraneMood::Vigilant);
                }
            } else if self.ticks.is_multiple_of(10) {
                self.vigilance = self.vigilance.saturating_sub(1);
            }
        } else if self.ticks.is_multiple_of(10) {
            self.vigilance = self.vigilance.saturating_sub(1);
        }
        // Flush: grounded flock, close threat.
        if self.flight_kind != FLIGHT_NONE || !self.here {
            return;
        }
        let flame_near = [self.roost, self.nest, center]
            .iter()
            .any(|&point| {
                self.index(point)
                    .map_or(0, |idx| fields.at(idx).1)
                    > 0
            });
        let sprint_near = sprinting
            && (manhattan(head, center) <= CRANE_ALARM_RADIUS
                || manhattan(head, self.roost)
                    <= CRANE_ALARM_RADIUS
                || manhattan(head, self.nest)
                    <= CRANE_ALARM_RADIUS);
        let predator_close = nest_threat
            || nearest.is_some_and(|dist| {
                dist <= CRANE_PREDATOR_RADIUS
            });
        if (flame_near || sprint_near || predator_close)
            && crane_flies(front)
        {
            self.activity_ticks = 0;
            self.takeoff(FLIGHT_FLUSH, self.roost);
            self.altitude = 5;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = CRANE_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(CraneEvent::Scattered {
                    alarms: self.alarms,
                });
                if self.in_watch_ring(head, sprinting) {
                    self.flush_witnesses =
                        self.flush_witnesses.saturating_add(1);
                    self.flush_points = self
                        .flush_points
                        .saturating_add(CRANE_FLUSH_POINTS);
                    events.push(CraneEvent::FlushWitness {
                        points: CRANE_FLUSH_POINTS,
                        total: self.flush_witnesses,
                    });
                }
            }
        }
    }

    /// Fly the skein: V formation, leader
    /// rotation, wind along the heading,
    /// altitude, shadow, echo, feather drop,
    /// circling on thermals, landing.
    #[expect(
        clippy::too_many_lines,
        reason = "the flight state machine in one place"
    )]
    fn fly(
        &mut self,
        head: Point,
        sprinting: bool,
        front: Front,
        events: &mut Vec<CraneEvent>,
    ) {
        self.flight_ticks = self.flight_ticks.saturating_add(1);
        // Leader rotation: the lead bird drops
        // back, the next takes the point.
        if self.flight_ticks.is_multiple_of(CRANE_LEADER_ROTATE)
            && self.flock.len() > 2
        {
            let last_slot = u8::try_from(
                self.flock.len().saturating_sub(1).min(250),
            )
            .unwrap_or(0);
            for bird in &mut self.flock {
                if bird.present {
                    bird.slot = if bird.slot == 0 {
                        last_slot
                    } else {
                        bird.slot - 1
                    };
                }
            }
            self.rotations = self.rotations.saturating_add(1);
            events.push(CraneEvent::LeaderRotated {
                rotations: self.rotations,
            });
        }
        // Witness a crossing from the watch ring.
        if matches!(
            self.flight_kind,
            FLIGHT_ARRIVAL | FLIGHT_DEPARTURE | FLIGHT_CIRCLE
        ) && !self.flight_witnessed
            && self.witnessed(head, sprinting)
        {
            self.flight_witnessed = true;
            self.witness_cooldown = CRANE_WITNESS_COOLDOWN;
            self.skein_witnesses =
                self.skein_witnesses.saturating_add(1);
            self.skein_points = self
                .skein_points
                .saturating_add(CRANE_SKEIN_POINTS);
            events.push(CraneEvent::SkeinWitness {
                points: CRANE_SKEIN_POINTS,
                total: self.skein_witnesses,
            });
        }
        // Shadow and sign under the skein.
        let shadow_point = self.clamp_interior(
            i32::from(self.center.x) + 1,
            i32::from(self.center.y) + 1,
        );
        self.paint_disc(
            5,
            shadow_point,
            self.altitude.clamp(3, 9),
        );
        if self.flight_ticks.is_multiple_of(50) {
            let center = self.center;
            self.paint_at(0, center, 8);
        }
        if self.flight_ticks.is_multiple_of(40)
            && self.bugle_carries
        {
            let center = self.center;
            self.paint_disc(1, center, 7);
        }

        // Circling / flush: orbit the roost,
        // climbing on thermal lift.
        if matches!(self.flight_kind, FLIGHT_CIRCLE | FLIGHT_FLUSH)
        {
            let orbit = [
                (4, 0),
                (3, 3),
                (0, 4),
                (-3, 3),
                (-4, 0),
                (-3, -3),
                (0, -4),
                (3, -3),
            ];
            let step =
                usize::try_from(self.flight_ticks / 18)
                    .unwrap_or(0)
                    % orbit.len();
            let (dx, dy) = orbit[step];
            let anchor = self.roost;
            let target = self.clamp_interior(
                i32::from(anchor.x) + dx,
                i32::from(anchor.y) + dy,
            );
            if self.flight_ticks.is_multiple_of(3) {
                self.update_heading(target);
                self.center = step_toward(self.center, target);
            }
            // Thermal lift climbs the circle.
            let lift = self.thermal_at(self.center);
            if self.flight_ticks.is_multiple_of(20) {
                let gain = if lift >= 5 { 2 } else { 1 };
                self.altitude =
                    self.altitude.saturating_add(gain).min(9);
            }
            self.place_formation();
            let total = if self.flight_kind == FLIGHT_FLUSH {
                CRANE_FLUSH_TICKS
            } else {
                CRANE_CIRCLE_TICKS
            };
            if self.flight_ticks >= total {
                if self.departure_after_circle {
                    self.departure_after_circle = false;
                    let south = self.flight_target;
                    self.takeoff(FLIGHT_DEPARTURE, south);
                } else {
                    self.land(self.roost, events);
                }
            }
            return;
        }

        // Travelling flight: arrival, departure,
        // ground circuit, home to roost.
        let target = self.flight_target;
        self.update_heading(target);
        let dist = manhattan(self.center, target);
        // Altitude: climb out, cruise, descend
        // on approach (landing flare).
        if self.flight_ticks.is_multiple_of(12) {
            if dist <= 3 {
                self.altitude =
                    self.altitude.saturating_sub(2).max(1);
            } else if self.altitude < 8 {
                self.altitude =
                    self.altitude.saturating_add(1).min(8);
            }
        }
        let mut gap = crane_flight_gap(self.wind_along);
        if !crane_flies(front) {
            gap += 3;
        }
        self.move_timer = self.move_timer.saturating_add(1);
        if self.move_timer >= gap {
            self.move_timer = 0;
            self.center = step_toward(self.center, target);
            // Headwind drifts the skein sideways.
            if self.wind_along <= -4
                && self.flight_ticks.is_multiple_of(21)
            {
                let drift = self.clamp_interior(
                    i32::from(self.center.x)
                        + i32::from(self.heading.1),
                    i32::from(self.center.y)
                        - i32::from(self.heading.0),
                );
                self.center = drift;
            }
            // The lane wears under the route.
            let center = self.center;
            self.paint_at(4, center, 6);
        }
        self.place_formation();
        if self.center == target {
            match self.flight_kind {
                FLIGHT_ARRIVAL => {
                    self.arrivals =
                        self.arrivals.saturating_add(1);
                    self.land(self.roost, events);
                    events.push(CraneEvent::Arrived {
                        arrivals: self.arrivals,
                    });
                },
                FLIGHT_DEPARTURE => {
                    self.departures =
                        self.departures.saturating_add(1);
                    self.here = false;
                    self.flight_kind = FLIGHT_NONE;
                    self.altitude = 0;
                    for bird in &mut self.flock {
                        bird.present = false;
                        bird.mood = CraneMood::Away;
                    }
                    self.paint_disc(0, self.roost, 8);
                    events.push(CraneEvent::Departed {
                        departures: self.departures,
                    });
                },
                FLIGHT_TO_GROUND => {
                    self.land(target, events);
                    let kind = self
                        .ground_kind_at(target)
                        .unwrap_or(0);
                    events.push(CraneEvent::FeedBout {
                        ground: kind,
                        feeds: self.feeds,
                    });
                },
                _ => {
                    self.returns =
                        self.returns.saturating_add(1);
                    self.land(self.roost, events);
                    events.push(CraneEvent::Returned {
                        returns: self.returns,
                    });
                },
            }
        }
    }

    fn land(&mut self, center: Point, _events: &mut Vec<CraneEvent>) {
        self.flight_kind = FLIGHT_NONE;
        self.flight_ticks = 0;
        self.place_grounded(center);
        self.paint_disc(3, center, 7);
        self.paint_disc(0, center, 7);
        if center == self.roost {
            self.set_mood(CraneMood::Roosting);
        } else {
            self.set_mood(CraneMood::Feeding);
        }
    }

    /// Grounded life: dawn dance, day feeding
    /// circuit, dusk return, night roost,
    /// autumn staging and practice flights.
    fn grounded(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        events: &mut Vec<CraneEvent>,
    ) {
        // Feather sign and wear where they stand.
        if self.ticks.is_multiple_of(45) {
            let center = self.center;
            self.paint_disc(0, center, 8);
            self.paint_disc(3, center, 6);
        }
        // Dance bout in progress.
        if self.activity_ticks > 0
            && self
                .flock
                .iter()
                .any(|bird| bird.mood == CraneMood::Dancing)
        {
            self.activity_ticks -= 1;
            // The colt imitates the adults.
            if self.activity_ticks.is_multiple_of(40)
                && self.flock_counts().2 > 0
            {
                self.imitations =
                    self.imitations.saturating_add(1);
                events.push(CraneEvent::ColtImitates {
                    imitations: self.imitations,
                });
            }
            if self.activity_ticks == 0 {
                self.set_mood(CraneMood::Roosting);
            }
            return;
        }
        if !self.here {
            // Straggler: stands, occasionally
            // shifts along the bank.
            if self.ticks.is_multiple_of(300) {
                let center = self.center;
                self.paint_disc(0, center, 7);
            }
            return;
        }
        let at_roost = self.center == self.roost;
        let at_ground = self.is_ground(self.center);
        // Night and dusk: home to the roost.
        if matches!(phase, SunPhase::Dusk | SunPhase::Night)
            && at_ground
            && crane_flies(front)
        {
            self.takeoff(FLIGHT_TO_ROOST, self.roost);
            return;
        }
        // Day: out to the feeding circuit,
        // once settled after landing/dawn.
        if phase == SunPhase::Day
            && self.phase_ticks > 30
            && at_roost
            && crane_flies(front)
            && self.vigilance < 7
        {
            let ground = self.pick_ground();
            self.takeoff(FLIGHT_TO_GROUND, ground);
            return;
        }
        // Dawn after the dance: feed.
        if phase == SunPhase::Dawn
            && at_roost
            && self.phase_ticks > CRANE_DANCE_TICKS + 30
            && crane_flies(front)
            && matches!(season, Season::Autumn | Season::Winter)
        {
            let ground = self.pick_ground();
            self.takeoff(FLIGHT_TO_GROUND, ground);
            return;
        }
        // Autumn practice flights: circle the
        // roost on thermals, then land again.
        if season == Season::Autumn && at_roost {
            self.practice_timer =
                self.practice_timer.saturating_add(1);
            if self.practice_timer >= 700
                && phase == SunPhase::Day
                && crane_flies(front)
                && !self.departure_due
            {
                self.practice_timer = 0;
                self.circles = self.circles.saturating_add(1);
                events.push(CraneEvent::Circling {
                    circles: self.circles,
                });
                self.takeoff(FLIGHT_CIRCLE, self.roost);
                return;
            }
        }
        // Feeding at a ground.
        if at_ground {
            self.feed(season, events);
        }
        // Roost rest slowly restores condition;
        // winter absence is handled elsewhere.
        if at_roost && self.ticks.is_multiple_of(120) {
            self.fat = self.fat.saturating_sub(1).max(20);
        }
    }

    fn pick_ground(&mut self) -> Point {
        if self.grounds.is_empty() {
            return self.roost;
        }
        // Richest food, rotating for variety.
        let mut best = 0usize;
        let mut best_food = 0u32;
        for (i, food) in self.ground_food.iter().enumerate() {
            let score = *food
                + u32::try_from(
                    (i + self.ground_index as usize)
                        % self.grounds.len().max(1),
                )
                .unwrap_or(0);
            if score > best_food {
                best_food = score;
                best = i;
            }
        }
        self.ground_index =
            u32::try_from(best).unwrap_or(0).saturating_add(1);
        self.grounds_visited =
            self.grounds_visited.saturating_add(1);
        self.grounds[best]
    }

    /// Glean a staging ground: food thins,
    /// fat rises (fastest in autumn), flora
    /// is thinned by gleaning and the ground
    /// wears; move on when the ground is bare.
    fn feed(&mut self, season: Season, events: &mut Vec<CraneEvent>) {
        if self.vigilance >= 5 {
            return;
        }
        self.set_mood(CraneMood::Feeding);
        self.feed_timer = self.feed_timer.saturating_add(1);
        let rate = crane_feed_rate(season);
        if rate == 0 {
            return;
        }
        if self.feed_timer.is_multiple_of(12) {
            self.feeds = self.feeds.saturating_add(1);
            if let Some(i) = self
                .grounds
                .iter()
                .position(|&g| g == self.center)
                && let Some(food) = self.ground_food.get_mut(i)
            {
                *food = food.saturating_sub(1);
            }
        }
        if self.feed_timer.is_multiple_of(36) {
            self.fat = self.fat.saturating_add(1).min(100);
        }
        if self.feed_timer.is_multiple_of(120) {
            // Gleaning thins the flora here.
            self.gleaned = self.gleaned.saturating_add(1);
            if !self.pending_glean.contains(&self.center) {
                self.pending_glean.push(self.center);
            }
            let center = self.center;
            self.paint_disc(3, center, 8);
            self.paint_disc(0, center, 7);
        }
        // Ground bare: circuit to the next, or
        // home if the day is ending.
        let food_left = self
            .grounds
            .iter()
            .position(|&g| g == self.center)
            .and_then(|i| self.ground_food.get(i).copied())
            .unwrap_or(0);
        if food_left == 0 {
            // Regrow slowly behind the flock.
            for food in &mut self.ground_food {
                *food = (*food).saturating_add(20).min(80);
            }
            let ground = self.pick_ground();
            if ground != self.center {
                self.feed_timer = 0;
                self.takeoff(FLIGHT_TO_GROUND, ground);
                let kind =
                    self.ground_kind_at(ground).unwrap_or(0);
                events.push(CraneEvent::FeedBout {
                    ground: kind,
                    feeds: self.feeds,
                });
            }
        }
    }

    /// The player's verbs: witness the dance,
    /// read feather sign, follow a flyway
    /// lane, tour the staging grounds.
    fn player_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<CraneEvent>,
    ) {
        // Dance witness from the watch ring.
        if self.activity_ticks > 0
            && self
                .flock
                .iter()
                .any(|bird| bird.mood == CraneMood::Dancing)
            && !self.dance_witnessed
            && self.in_watch_ring(head, sprinting)
        {
            self.dance_witnessed = true;
            self.dance_witnesses =
                self.dance_witnesses.saturating_add(1);
            self.dance_points = self
                .dance_points
                .saturating_add(CRANE_DANCE_POINTS);
            events.push(CraneEvent::DanceWitness {
                points: CRANE_DANCE_POINTS,
                total: self.dance_witnesses,
            });
        }
        // Tour: head at each staging ground.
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
                self.tour_points.saturating_add(CRANE_TOUR_POINTS);
            events.push(CraneEvent::GroundTour {
                points: CRANE_TOUR_POINTS,
                total: self.tours,
            });
        }
        // Sign: stand on fresh feather, quietly.
        let feather = self.feather_at(head);
        if feather >= CRANE_SIGN_FRESH && !sprinting {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= CRANE_SIGN_TICKS
                && self.sign_cooldown == 0
            {
                self.sign_cooldown = CRANE_WITNESS_COOLDOWN;
                self.sign_ticks = 0;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(CRANE_SIGN_POINTS);
                events.push(CraneEvent::SignRead {
                    points: CRANE_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else {
            self.sign_ticks = self.sign_ticks.saturating_sub(2);
        }
        // Follow: run the flyway lane.
        let lane = self.lane_at(head);
        let moved = self.prev_head.is_some_and(|prev| prev != head);
        if lane >= CRANE_LANE_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
                self.follow_peak = self.follow_peak.max(lane);
            }
        } else {
            if self.follow_cells >= CRANE_LANE_FOLLOW_MIN {
                let points = crane_lane_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                let cells = self.follow_cells;
                self.lane_follows =
                    self.lane_follows.saturating_add(1);
                self.lane_points =
                    self.lane_points.saturating_add(points);
                events.push(CraneEvent::LaneFollowed {
                    points,
                    cells,
                    total: self.lane_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
    }

    /// Terminal mark at a cell: the skein in
    /// its V, roost, nest, grounds, feather
    /// sign, echo, thermal, shadow, lanes.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.bird_at(point) {
            let leader = self.flock.iter().any(|bird| {
                bird.present
                    && bird.pos == point
                    && bird.slot == 0
            });
            return Some(if leader {
                'V'
            } else {
                match role {
                    CraneRole::Adult => 'v',
                    CraneRole::Juvenile => '˅',
                    CraneRole::Colt => '˄',
                    CraneRole::Straggler => 'ʌ',
                }
            });
        }
        if self.is_roost(point) {
            return Some('≈');
        }
        if self.is_nest(point) {
            return Some('◎');
        }
        if self.shadow_at(point) >= 5 {
            return Some('▓');
        }
        if let Some(kind) = self.ground_kind_at(point) {
            return Some(match kind {
                CRANE_GROUND_MARSH => '♧',
                CRANE_GROUND_MEADOW => '❧',
                _ => '♣',
            });
        }
        if self.feather_at(point) >= CRANE_SIGN_FRESH {
            return Some('∿');
        }
        if self.echo_at(point) >= 7 {
            return Some('♪');
        }
        if self.thermal_at(point) >= 7 {
            return Some('↑');
        }
        match self.lane_at(point) {
            7..=9 => Some('╎'),
            4..=6 => Some('┊'),
            1..=3 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (birds, roost, and nest do;
    /// lanes and sign do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.bird_at(point).is_some()
            || self.is_roost(point)
            || self.is_nest(point)
    }

    /// Glyph colour at a cell: slate grey for
    /// the birds, wetland blues below.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.bird_at(point).is_some() {
            return Some((210, 215, 225));
        }
        if self.is_roost(point) {
            return Some((90, 160, 200));
        }
        if self.is_nest(point) {
            return Some((200, 170, 110));
        }
        if self.shadow_at(point) >= 5 {
            return Some((70, 80, 100));
        }
        if self.is_ground(point) {
            return Some((220, 195, 110));
        }
        if self.feather_at(point) >= CRANE_SIGN_FRESH {
            return Some((235, 230, 220));
        }
        if self.echo_at(point) >= 7 {
            return Some((170, 190, 235));
        }
        if self.thermal_at(point) >= 7 {
            return Some((245, 180, 110));
        }
        if self.lane_at(point) >= CRANE_LANE_MIN {
            return Some((160, 180, 210));
        }
        if self.lane_at(point) > 0 {
            return Some((140, 155, 180));
        }
        None
    }

    /// Web/screenshot wash: shadow, roost,
    /// grounds, sign, and lanes over the
    /// board. Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.bird_at(point).is_some() {
            return Some(((210, 215, 225), 0.55));
        }
        if self.is_roost(point) {
            return Some(((90, 160, 200), 0.45));
        }
        if self.is_nest(point) {
            return Some(((200, 170, 110), 0.4));
        }
        let shadow = self.shadow_at(point);
        if shadow >= 4 {
            return Some((
                (70, 80, 100),
                f32::from(shadow).mul_add(0.03, 0.1),
            ));
        }
        if self.is_ground(point) {
            return Some(((220, 195, 110), 0.28));
        }
        let feather = self.feather_at(point);
        if feather >= CRANE_SIGN_FRESH {
            return Some((
                (235, 230, 220),
                f32::from(feather).mul_add(0.015, 0.05),
            ));
        }
        let echo = self.echo_at(point);
        if echo >= 7 {
            return Some(((170, 190, 235), 0.18));
        }
        let lane = self.lane_at(point);
        if lane >= CRANE_LANE_MIN {
            return Some((
                (160, 180, 210),
                f32::from(lane).mul_add(0.02, 0.04),
            ));
        }
        if lane > 0 {
            return Some(((140, 155, 180), 0.1));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (adults, juveniles, colts, stragglers) =
            self.flock_counts();
        format!(
            "🪶 {} · flock {}A {}J {}C {}S present {} air {} · roost ({},{}) nest ({},{}) grounds {}/{} ({} stubble {} marsh {} meadow) · fat {} vigilance {} altitude {} wind {:+} · lanes {} feather {} echo {} thermal {} wear {} shadow {} head-feather {} · arrivals {} departures {} dances {} feeds {} bugles {} circles {} rotations {} delays {} alarms {} · sign {}/{} follow {} tour {:b} [0]",
            self.state.tag(),
            adults,
            juveniles,
            colts,
            stragglers,
            self.present,
            self.airborne,
            self.roost.x,
            self.roost.y,
            self.nest.x,
            self.nest.y,
            self.tour_mask.count_ones(),
            self.grounds.len(),
            self.grounds_of_kind(CRANE_GROUND_STUBBLE),
            self.grounds_of_kind(CRANE_GROUND_MARSH),
            self.grounds_of_kind(CRANE_GROUND_MEADOW),
            self.fat,
            self.vigilance,
            self.altitude,
            self.wind_along,
            self.lane_cells(),
            self.feather_cells(),
            self.echo_cells(),
            self.thermal_cells(),
            self.wear_cells(),
            self.shadow_cells(),
            self.head_feather,
            self.arrivals,
            self.departures,
            self.dances,
            self.feeds,
            self.bugles,
            self.circles,
            self.rotations,
            self.delays,
            self.alarms,
            self.sign_ticks,
            CRANE_SIGN_TICKS,
            self.follow_cells,
            self.tour_mask,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.skein_witnesses >= 1 {
            "Flyway Keeper"
        } else if self.skein_witnesses >= 1 {
            "Skein Witness"
        } else if self.dance_witnesses >= 1 {
            "Dance Witness"
        } else if self.flush_witnesses >= 1 {
            "Flush Witness"
        } else if self.sign_reads >= 1 {
            "Feather Reader"
        } else if self.lane_follows >= 2 {
            "Lane Follower"
        } else if self.departures >= 1 {
            "Departure Watcher"
        } else {
            "Wetland Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🪶 Crane: {} arrival(s), {} departure(s), {} crossing(s), {} dance(s), {} colt imitation(s), {} feed(s), {} gleaned, {} bugle(s), {} circle(s), {} leader rotation(s), {} weather delay(s), {} return(s), {} colt brood(s), {} straggler(s), {} vigilance raise(s), {} flush(es), fat {}, {} skein witnessing(s) +{} pts, {} dance witnessing(s) +{} pts, {} flush witnessing(s) +{} pts, {} feather reading(s) +{} pts, {} lane(s) followed +{} pts, {} ground tour(s) +{} pts, peak {} present / {} airborne — {}",
            self.arrivals,
            self.departures,
            self.crossings,
            self.dances,
            self.imitations,
            self.feeds,
            self.gleaned,
            self.bugles,
            self.circles,
            self.rotations,
            self.delays,
            self.returns,
            self.colts_raised,
            self.stragglers,
            self.vigilance_raises,
            self.alarms,
            self.fat,
            self.skein_witnesses,
            self.skein_points,
            self.dance_witnesses,
            self.dance_points,
            self.flush_witnesses,
            self.flush_points,
            self.sign_reads,
            self.sign_points,
            self.lane_follows,
            self.lane_points,
            self.tours,
            self.tour_points,
            self.peak_present,
            self.peak_airborne,
            self.rank(),
        )]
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
/// by parity so lanes read as flown routes.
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
    /// crane fields if they are stale.
    pub fn ensure_crane(&mut self) {
        self.ensure_mole();
        self.crane.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the crane marks (`0`), with audio,
    /// narration, and chat confirmation like
    /// every view verb.
    pub fn toggle_crane_view(&mut self) -> bool {
        self.ensure_crane();
        let view = self.crane.toggle_view();
        self.emit_audio(AudioEvent::Crane {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Crane,
            if view {
                format!(
                    "Crane view on: the flock is {}, {} present, roost at ({}, {}) with {} staging grounds; witness a skein crossing and the dawn dance quietly, read fresh feather sign, follow the flyway lanes, and tour the staging grounds in one outing",
                    self.crane.state.name(),
                    self.crane.present,
                    self.crane.roost.x,
                    self.crane.roost.y,
                    self.crane.grounds.len(),
                )
            } else {
                "Crane view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Crane: flyway marks {} (0 toggles; witness skein/dance, read feather, tour the grounds).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Crane tick (see `crane.rs`): the flock
    /// under the final flora, flame, terrain,
    /// frost, water, and wind of the tick,
    /// vigilant for fox and wolf, after the
    /// mole and before the Chronicle. Gleaning
    /// thins flora; droppings enrich the bank.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_crane(&mut self) {
        if self.state != GameState::Playing
            || !CraneEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_crane();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Predators the vigilance answers:
        // foxes and wolves working the shore.
        let mut predators: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        predators.extend(self.wolf.pack.iter().map(|wolf| wolf.pos));
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let wind_x = self.wind.vx.clone();
        let wind_y = self.wind.vy.clone();
        let fields = CraneFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            wind_x: &wind_x,
            wind_y: &wind_y,
        };
        let events = self.crane.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            fields,
        );
        // Gleaning thins the flora where the
        // flock fed; droppings enrich the bank.
        let gleaned: Vec<Point> =
            std::mem::take(&mut self.crane.pending_glean);
        for pos in gleaned {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = cell.saturating_sub(1);
            }
        }
        let droppings: Vec<Point> =
            std::mem::take(&mut self.crane.pending_droppings);
        for pos in droppings {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = (*cell).saturating_add(1).min(9);
            }
        }
        for event in events {
            match event {
                CraneEvent::Founded { adults, juveniles } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "A crane flock claimed the staging wetland: {adults} adults, {juveniles} juveniles; flyway lanes cross the board to the feeding grounds"
                        ),
                    );
                },
                CraneEvent::ArrivalBegun { birds } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 THE SKEIN RETURNS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Bugling from the south: {birds} cranes are coming home in a V"
                        ),
                    );
                },
                CraneEvent::Arrived { arrivals } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 LANDED AT THE ROOST".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The skein landed in the shallows ({arrivals} arrival(s) this run)"
                        ),
                    );
                },
                CraneEvent::SkeinWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🪶 WITNESSED THE SKEIN +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Witnessed the skein crossing from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                CraneEvent::Bugle { bugles } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "A crane bugled over the wetland ({bugles} call(s) this run)"
                        ),
                    );
                },
                CraneEvent::Dance { dances } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The unison dance began at the roost: bowing, leaping, calling together ({dances} dance(s) this run)"
                        ),
                    );
                },
                CraneEvent::DanceWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🪶 WITNESSED THE DANCE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Witnessed the unison dance from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                CraneEvent::ColtsEmerged { colts } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "{colts} colt(s) at the nest this summer"
                        ),
                    );
                },
                CraneEvent::ColtImitates { imitations } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The colt imitated the dance, all legs ({imitations} imitation(s) this run)"
                        ),
                    );
                },
                CraneEvent::FeedBout { ground, feeds } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The flock settled to glean the {} ({feeds} feed(s) this run)",
                            crane_ground_name(ground)
                        ),
                    );
                },
                CraneEvent::Staging { fat } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 STAGING FOR DEPARTURE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Autumn staging: the flock gathers and fattens (fat {fat})"
                        ),
                    );
                },
                CraneEvent::Circling { circles } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The flock circled up on thermals over the roost ({circles} circling(s) this run)"
                        ),
                    );
                },
                CraneEvent::LeaderRotated { rotations } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The lead rotated in the V ({rotations} rotation(s) this run)"
                        ),
                    );
                },
                CraneEvent::Delayed { delays } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 5,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 WEATHER HOLDS THE SKEIN".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Storm weather delayed the crossing ({delays} delay(s) this run)"
                        ),
                    );
                },
                CraneEvent::Departed { departures } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 GONE SOUTH".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The skein left southbound; the roost stands empty but for feathers ({departures} departure(s) this run)"
                        ),
                    );
                },
                CraneEvent::Straggler { stragglers } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "A lone straggler stands in the empty roost ({stragglers} straggler(s) this run)"
                        ),
                    );
                },
                CraneEvent::Vigilance { raises } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Heads up: a predator works the shore ({raises} vigilance raise(s) this run)"
                        ),
                    );
                },
                CraneEvent::Scattered { alarms } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 7,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪶 FLUSHED!".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The flock flushed into alarm flight ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                CraneEvent::FlushWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 8,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🪶 SAW THE FLUSH +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Saw the flock flush from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                CraneEvent::SignRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🪶 FRESH FEATHER +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Stood on fresh feather sign and read the staging: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                CraneEvent::LaneFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Crane {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🪶 RAN THE FLYWAY +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Followed a flyway lane under the skein's route: {cells} cells, +{points} points ({total} lane(s) this run)"
                        ),
                    );
                },
                CraneEvent::GroundTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Crane {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🪶 GROUNDS COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "Toured every staging ground in one outing: the round is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                CraneEvent::Returned { returns } => {
                    self.emit_audio(AudioEvent::Crane {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Crane,
                        format!(
                            "The flock came home to the roost shallows ({returns} return(s) this run)"
                        ),
                    );
                },
            }
        }
    }
}
