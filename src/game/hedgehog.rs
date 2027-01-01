//! Hedgehog Engine: the meadow finally snuffles.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): snails shelter sealed by day, dragonflies
//! hawk, butterflies nectar, frogs hide, fireflies
//! sleep — and `hedgehog` appeared in no engine.
//! Nothing forages the ground at night, nothing
//! curls up when startled, and the leaf litter
//! under the flora rustles for nobody.
//!
//! The Hedgehog Engine puts the night forager in:
//!
//! * **A whole lifecycle in the leaf litter.** Nests
//!   tucked in dense brush bear hoglets, whose soft
//!   spines harden as juveniles before they ramble
//!   as adults. Five species, from the common
//!   hedgehog to the rare Brandt's, each with its
//!   own spine colour and snuffle pitch.
//! * **The dusk ramble.** Hedgehogs forage at dusk
//!   and night, leaf-fall brings the whole
//!   population out fattening, and four or more
//!   foraging together are a snuffle. Midday is for
//!   sleeping, frost sends everyone into
//!   hibernation, and sprinting past curls nearby
//!   hedgehogs into spiny balls.
//! * **Rustle trails.** Foraging hedgehogs stir the
//!   leaf litter into rustle trails that linger
//!   after they pass. Running a fresh rustle is
//!   easy, beetle-rich going that gives a little
//!   stamina back, so a ramble's route is a
//!   readable map in the litter.
//! * **Ambling along is a verb.** Linger quietly
//!   near a foraging adult while the ramble is out
//!   and you amble along with it: points scaled by
//!   how many hedgehogs are foraging, with a bonus
//!   at full dusk. Sprint past and every nearby
//!   hedgehog curls up instead.
//! * **Visible.** Adults, juveniles, hoglets,
//!   nests, and rustles paint in terminal, web, and
//!   screenshot; `!` toggles them, and the HUD
//!   segment reports the population by stage and
//!   how many are out foraging.
//!
//! The resident layer (2027-01-01): one named
//! hedgerow resident on top of the ramble — a dry
//! covered nest site and day nest, six feeding
//! grounds one of each kind scored from the real
//! board (the worm lawn from the Mole Engine's
//! actual worm field), worn runs between them,
//! scent / snuffle sign / litter disturbance /
//! droppings / shed spines as per-cell fields
//! decaying at different rates, a spring mate and
//! courtship circling, summer hoglets in a train,
//! autumn dispersal and fattening, winter
//! hibernation in the leaf nest with mild-weather
//! wakes and a lean spring emergence, curl-into-
//! ball defence against fox, badger, and owl,
//! self-anointing at novel scents, rain bringing
//! the slugs out, storm shelter, and frost closing
//! the grounds. Worm-lawn catches draw down the
//! moles' real worm field; slug catches relieve
//! the flora. **F7 toggles the hedgerow marks**
//! (`!` still works).
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, and front: the
//! same leaf litter always rambles the same
//! hedgehogs, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most hedgehogs (all stages) alive at once.
pub const HEDGEHOG_POPULATION_CAP: usize = 20;
/// Most adults on the board at once.
pub const HEDGEHOG_ADULT_CAP: usize = 9;
/// Ticks a nest gestates in dense brush.
pub const HEDGEHOG_NEST_TICKS: u32 = 500;
/// Ticks a hoglet stays near the nest before its spines harden.
pub const HEDGEHOG_HOGLET_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const HEDGEHOG_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const HEDGEHOG_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell forages: a busy snuffle.
pub const HEDGEHOG_STEP_TICKS: u64 = 3;
/// Quiet ticks near a foraging adult that complete
/// one amble kept beside it.
pub const HEDGEHOG_AMBLE_TICKS: u32 = 70;
/// Hedgehogs foraging together that make a snuffle.
pub const HEDGEHOG_SNUFFLE_MIN: u32 = 4;
/// Ticks between snuffle announcements.
pub const HEDGEHOG_SNUFFLE_COOLDOWN: u32 = 900;
/// Ticks a startled hedgehog stays curled in a ball.
pub const HEDGEHOG_CURL_TICKS: u32 = 140;
/// Rustle strength that rewards the head.
pub const HEDGEHOG_RUSTLE_MIN: u8 = 4;
/// Flora density worth foraging.
pub const HEDGEHOG_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / rustle a cell holds.
pub const HEDGEHOG_MAX: u8 = 9;
/// Feeding grounds the resident works, one of
/// each kind.
pub const HEDGEHOG_GROUNDS: u32 = 6;
/// Threat distance that curls the resident.
pub const HEDGEHOG_THREAT_RADIUS: u32 = 4;
/// Ticks the resident stays balled after a threat.
pub const HEDGEHOG_BALL_TICKS: u32 = 120;
/// Watch ring for witness verbs.
pub const HEDGEHOG_WATCH_MIN: u32 = 3;
pub const HEDGEHOG_WATCH_MAX: u32 = 10;
pub const HEDGEHOG_CURL_POINTS: u32 = 12;
pub const HEDGEHOG_ANOINT_POINTS: u32 = 14;
pub const HEDGEHOG_TRAIN_POINTS: u32 = 12;
/// Ticks standing on fresh sign to read it.
pub const HEDGEHOG_SIGN_TICKS: u32 = 25;
pub const HEDGEHOG_SIGN_POINTS: u32 = 8;
pub const HEDGEHOG_SIGN_FRESH: u8 = 6;
pub const HEDGEHOG_WITNESS_COOLDOWN: u32 = 600;
/// Worn-run strength worth following.
pub const HEDGEHOG_RUN_MIN: u8 = 4;
pub const HEDGEHOG_RUN_FOLLOW_MIN: u32 = 8;
/// Run-follow span cap: a hedgerow is not a highway.
pub const HEDGEHOG_RUN_SPAN_CAP: u32 = 30;
pub const HEDGEHOG_TOUR_POINTS: u32 = 14;
/// Ticks snuffling one ground before moving on.
pub const HEDGEHOG_SNUFFLE_TICKS: u32 = 200;
/// Ticks self-anointing takes.
pub const HEDGEHOG_ANOINT_TICKS: u32 = 90;
/// Ground kinds, one ground of each.
pub const HEDGEHOG_GROUND_SLUG: u8 = 0;
pub const HEDGEHOG_GROUND_BEETLE: u8 = 1;
pub const HEDGEHOG_GROUND_WORM: u8 = 2;
pub const HEDGEHOG_GROUND_FRUIT: u8 = 3;
pub const HEDGEHOG_GROUND_HEDGE: u8 = 4;
pub const HEDGEHOG_GROUND_COMPOST: u8 = 5;

/// The five species of the ramble, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HedgehogSpecies {
    #[default]
    Common,
    WhiteBreasted,
    LongEared,
    Desert,
    Brandts,
}

impl HedgehogSpecies {
    pub const ALL: [Self; 5] = [
        Self::Common,
        Self::WhiteBreasted,
        Self::LongEared,
        Self::Desert,
        Self::Brandts,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Common => "common hedgehog",
            Self::WhiteBreasted => "northern white-breasted hedgehog",
            Self::LongEared => "long-eared hedgehog",
            Self::Desert => "desert hedgehog",
            Self::Brandts => "Brandts hedgehog",
        }
    }

    /// Spine colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Common => (120, 85, 55),
            Self::WhiteBreasted => (185, 150, 105),
            Self::LongEared => (205, 170, 125),
            Self::Desert => (220, 190, 140),
            Self::Brandts => (95, 70, 50),
        }
    }

    /// Radula rasp pitch as a MIDI-ish note: the
    /// Brandt's snuffles low and slow, the desert hedgehog
    /// barely whispers.
    #[must_use]
    pub const fn snuffle_note(self) -> u8 {
        match self {
            Self::Common => 55,
            Self::WhiteBreasted => 59,
            Self::LongEared => 62,
            Self::Desert => 67,
            Self::Brandts => 48,
        }
    }

    /// Points one amble kept beside this species pays
    /// before the snuffle multiplier.
    #[must_use]
    pub const fn amble_points(self) -> u32 {
        match self {
            Self::Common => 4,
            Self::WhiteBreasted => 6,
            Self::LongEared => 8,
            Self::Desert => 10,
            Self::Brandts => 14,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.amble_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Brandts,
            1..=3 => Self::Desert,
            4..=7 => Self::LongEared,
            8..=12 => Self::WhiteBreasted,
            _ => Self::Common,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HedgehogStage {
    #[default]
    Nest,
    Hoglet,
    Juvenile,
    Adult,
}

impl HedgehogStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nest => "nest cluster",
            Self::Hoglet => "hoglet",
            Self::Juvenile => "juvenile",
            Self::Adult => "hedgehog",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hedgehog {
    pub pos: Point,
    pub species: HedgehogSpecies,
    pub stage: HedgehogStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left curled in a ball (startled).
    pub curled: u32,
    /// Quiet ticks the head has spent keeping amble.
    pub amble: u32,
    /// Ticks until this hedgehog can be ambled again.
    pub amble_cooldown: u32,
}

/// Landscape snapshots one hedgehog tick reads.
#[derive(Clone, Copy)]
pub struct HedgehogFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
    /// Mole worm density 0..=9 per cell: the
    /// worm lawn is scored from it.
    pub worm: &'a [u8],
}

impl HedgehogFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Foraging strength of one cell.
///
/// Dense leaf litter is home; open water and
/// flame are not, and dry bare ground is a desert
/// a hedgehog crosses only at dusk.
#[must_use]
pub fn hedgehog_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = i32::from(density)
        + i32::from(moisture) / 2
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(HEDGEHOG_MAX)))
        .unwrap_or(HEDGEHOG_MAX)
}

/// How readily the ramble comes out, permille.
///
/// Dusk and night bring everyone out, leaf-fall
/// fattens them, midday is for sleeping, and
/// frost sends them into hibernation.
#[must_use]
pub const fn hedgehog_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 1_000,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Rain => 550,
        Front::Gale => 400,
        Front::Heatwave => 350,
        Front::Storm => 250,
        Front::Snowfall => 80,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 950,
        SunPhase::Dawn => 500,
        SunPhase::Day => 120,
    };
    front_share * phase_share / 1_000
}


/// What the resident is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HedgehogResidentState {
    #[default]
    Searching,
    DaySleep,
    Snuffling,
    Running,
    Curled,
    Anointing,
    Hibernating,
    Sheltering,
    Courting,
}

impl HedgehogResidentState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a hedgerow",
            Self::DaySleep => "asleep in the day nest",
            Self::Snuffling => "snuffling a feeding ground",
            Self::Running => "running the hedgerow",
            Self::Curled => "curled into a spiny ball",
            Self::Anointing => "self-anointing, frothing",
            Self::Hibernating => "hibernating in the leaf nest",
            Self::Sheltering => "sheltering from the storm",
            Self::Courting => "circling in courtship",
        }
    }

    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::DaySleep => "day-sleep",
            Self::Snuffling => "snuffling",
            Self::Running => "running",
            Self::Curled => "curled",
            Self::Anointing => "anointing",
            Self::Hibernating => "hibernating",
            Self::Sheltering => "sheltering",
            Self::Courting => "courting",
        }
    }
}

/// Who a member of the resident's household is.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HedgehogRole {
    #[default]
    Resident,
    Mate,
    Hoglet,
    Disperser,
}

impl HedgehogRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Mate => "mate",
            Self::Hoglet => "hoglet",
            Self::Disperser => "disperser",
        }
    }
}

/// One member of the resident household.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HedgehogKin {
    pub pos: Point,
    pub role: HedgehogRole,
    /// Ticks left in the current errand (dispersal).
    pub timer: u32,
}

/// Name of a feeding-ground kind.
#[must_use]
pub const fn hedgehog_ground_name(kind: u8) -> &'static str {
    match kind {
        HEDGEHOG_GROUND_SLUG => "slug patch",
        HEDGEHOG_GROUND_BEETLE => "beetle bank",
        HEDGEHOG_GROUND_WORM => "worm lawn",
        HEDGEHOG_GROUND_FRUIT => "fallen fruit",
        HEDGEHOG_GROUND_HEDGE => "hedgerow run",
        _ => "compost heap",
    }
}

/// What the resident eats at a ground kind.
#[must_use]
pub const fn hedgehog_prey_name(kind: u8) -> &'static str {
    match kind {
        HEDGEHOG_GROUND_SLUG => "slugs and snails",
        HEDGEHOG_GROUND_BEETLE => "beetles",
        HEDGEHOG_GROUND_WORM => "earthworms",
        HEDGEHOG_GROUND_FRUIT => "windfall fruit",
        HEDGEHOG_GROUND_HEDGE => "hedgerow grubs",
        _ => "compost invertebrates",
    }
}

/// Points for following a worn run: by span
/// (capped) and peak wear.
#[must_use]
pub const fn hedgehog_run_points(cells: u32, peak_wear: u8) -> u32 {
    let span = if cells > HEDGEHOG_RUN_SPAN_CAP {
        HEDGEHOG_RUN_SPAN_CAP
    } else {
        cells
    };
    span / 2 + peak_wear.saturating_sub(3) as u32
}

/// Household by season: (mate present, hoglets).
/// Spring brings the mate, summer the train,
/// autumn sends them off, winter is alone.
#[must_use]
pub const fn hedgehog_family(season: Season) -> (bool, u32) {
    match season {
        Season::Spring => (true, 0),
        Season::Summer => (false, 3),
        Season::Autumn | Season::Winter => (false, 0),
    }
}

/// Catch chance permille at a ground: rain brings
/// the slugs out, leaf-fall drops the windfalls,
/// autumn fattens, a thin stock pays thinly.
#[must_use]
pub const fn hedgehog_catch_chance(
    kind: u8,
    front: Front,
    season: Season,
    stock: u32,
) -> u32 {
    let base = match kind {
        HEDGEHOG_GROUND_SLUG => 420,
        HEDGEHOG_GROUND_BEETLE => 370,
        HEDGEHOG_GROUND_WORM => 400,
        HEDGEHOG_GROUND_FRUIT => 300,
        HEDGEHOG_GROUND_HEDGE => 340,
        _ => 380,
    };
    let mut chance = base;
    match front {
        Front::Rain => {
            chance += if kind == HEDGEHOG_GROUND_SLUG {
                320
            } else {
                60
            };
        },
        Front::LeafFall => {
            if kind == HEDGEHOG_GROUND_FRUIT {
                chance += 220;
            }
        },
        Front::Frost | Front::Snowfall => chance /= 4,
        _ => {},
    }
    if matches!(season, Season::Autumn) {
        chance += 80;
    }
    if stock < 10 {
        chance /= 2;
    }
    if chance > 900 {
        900
    } else {
        chance
    }
}

/// Whether a ground kind is open under a front:
/// frost closes everything, snow leaves the
/// beetle bank and the warm compost.
#[must_use]
pub const fn hedgehog_ground_open(kind: u8, front: Front) -> bool {
    match front {
        Front::Frost => false,
        Front::Snowfall => matches!(
            kind,
            HEDGEHOG_GROUND_BEETLE | HEDGEHOG_GROUND_COMPOST
        ),
        _ => true,
    }
}

/// Something the hedgehog engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HedgehogEvent {
    /// An nest cluster born.
    Born { species: HedgehogSpecies },
    /// A hoglet grew its spine.
    Spined { species: HedgehogSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: HedgehogSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough hedgehogs foraging to make a snuffle.
    Snuffle { foraging: u32 },
    /// A quiet amble kept beside a foraging adult.
    Amble {
        species: HedgehogSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting curled nearby hedgehogs into balls.
    Curl { count: u32 },
    /// Heat, drought, or frost curled the ramble.
    Hibernating { count: u32 },
    /// The resident claimed its hedgerow.
    Founded { grounds: u32 },
    /// The spring mate arrived.
    MateArrived,
    /// Courtship circling at the nest.
    Courtship { displays: u32 },
    /// Summer hoglets out in a train.
    HogletTrain { hoglets: u32 },
    /// Autumn dispersal.
    Dispersed { dispersers: u32 },
    /// Lean spring emergence from the leaf nest.
    Emerged { fat: u32 },
    /// A mild-weather winter wake.
    HibernationWake { wakes: u32 },
    /// The resident caught something.
    Caught { kind: u8, catches: u64 },
    /// Self-anointing at a novel scent.
    Anointing { kind: u8, total: u32 },
    /// Curled into a ball against a threat.
    CurlDefence { total: u32 },
    /// Weather sent the resident to shelter.
    Sheltered { shelters: u32 },
    /// Quiet company witnessed the ball defence.
    CurlWitness { points: u32, total: u32 },
    /// Quiet company witnessed the anointing.
    AnointWitness { points: u32, total: u32 },
    /// Quiet company witnessed the hoglet train.
    TrainWitness { points: u32, total: u32 },
    /// Standing on fresh snuffle sign, read.
    SignRead { points: u32, total: u32 },
    /// A worn run followed and paid.
    RunFollowed { points: u32, cells: u32, total: u32 },
    /// Every ground toured in one outing.
    GroundTour { points: u32, total: u32 },
}

/// The ramble's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus snuffle/sealing latches, like neighbouring engines"
)]
#[serde(default)]
pub struct HedgehogEngine {
    /// Hedgehog marks visible (F7 / `!` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Foraging strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Rustle strength per cell, laid by
    /// foraging hedgehogs and fading very slowly.
    pub rustle: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Hedgehog>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub nests: u32,
    pub hoglets: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Hedgehogs currently out foraging.
    pub foraging: u32,
    /// Hedgehogs currently curled in balls.
    pub curled_count: u32,
    /// Whether a amble is building beside the head.
    pub ambling: bool,
    /// Rustle strength under the head.
    pub head_rustle: u8,
    /// Foraging cells as of the last tick.
    pub habitat_cells: u32,
    /// Rustleed cells as of the last tick.
    pub rustle_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub spined: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub forages: u32,
    pub steps: u32,
    pub snuffles: u32,
    pub ambles: u32,
    pub amble_points: u32,
    pub curls: u32,
    pub curled_up: u32,
    pub hibernations: u32,
    pub rustle_ticks: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    // Resident layer: the hedgerow household.
    /// Whether the resident has claimed a hedgerow.
    pub founded: bool,
    /// The dry covered leaf-nest site.
    pub nest_site: Point,
    /// The day nest, near the nest site.
    pub day_nest: Point,
    /// Feeding grounds, one of each kind.
    pub grounds: Vec<Point>,
    pub ground_kinds: Vec<u8>,
    /// Stock left at each ground.
    pub ground_stock: Vec<u32>,
    /// Resident, spring mate, summer hoglets.
    pub kin: Vec<HedgehogKin>,
    /// Scent trail 0..=9 per cell.
    pub scent: Vec<u8>,
    /// Snuffle sign 0..=9 per cell.
    pub sign: Vec<u8>,
    /// Leaf-litter disturbance 0..=9 per cell.
    pub litter: Vec<u8>,
    /// Droppings 0..=9 per cell.
    pub droppings: Vec<u8>,
    /// Worn-run wear 0..=9 per cell.
    pub run_wear: Vec<u8>,
    /// Shed spines 0..=9 per cell.
    pub spine: Vec<u8>,
    /// Worm-lawn catch cells the game layer has
    /// not yet drawn down in the Mole Engine.
    pub pending_worm_dip: Vec<Point>,
    /// Slug catch cells whose flora relief the
    /// game layer has not yet applied.
    pub pending_flora_boost: Vec<Point>,
    /// The resident's state as of the last tick.
    pub resident_state: HedgehogResidentState,
    /// Season as of the last tick.
    pub season: Season,
    /// Fat reserve 0..=100: the hibernation arc.
    pub fat: u32,
    /// Grounds open under the current front.
    pub open_grounds: u32,
    /// Fresh sign strength on the head cell.
    pub head_sign: u8,
    pub sign_ticks: u32,
    /// Worn-run cells spanned by the current
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Grounds visited this outing (player).
    pub tour_mask: u32,
    // Resident ledger.
    pub resident_catches: u64,
    pub slug_catches: u64,
    pub beetle_catches: u64,
    pub worm_catches: u64,
    pub fruit_catches: u64,
    pub anointings: u32,
    pub curl_defences: u32,
    pub hibernation_wakes: u32,
    pub emergences: u32,
    pub courtships: u32,
    pub hoglet_trains: u32,
    pub dispersals: u32,
    pub shelters: u32,
    pub ground_visits: u64,
    pub curl_witnesses: u32,
    pub curl_points: u32,
    pub anoint_witnesses: u32,
    pub anoint_points: u32,
    pub train_witnesses: u32,
    pub train_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub run_follows: u32,
    pub run_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    prev_head: Option<Point>,
    prev_phase: Option<SunPhase>,
    prev_season: Option<Season>,
    season_ticks: u32,
    state_timer: u32,
    ground_index: usize,
    recent_kinds: u32,
    curl_timer: u32,
    wake_timer: u32,
    witness_cooldown: u32,
    anoint_witness_cooldown: u32,
    train_witness_cooldown: u32,
    sign_cooldown: u32,
    anoint_cooldown: u32,
    shelter_cooldown: u32,
    courtship_timer: u32,
    courtship_cooldown: u32,
    tour_done: bool,
    train_latched: bool,
    snuffle_cooldown: u32,
    was_out: bool,
    curl_cooldown: u32,
    amble_gate: u32,
}

impl Default for HedgehogEngine {
    #[expect(
        clippy::too_many_lines,
        reason = "one literal: the whole engine ledger"
    )]
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            rustle: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            nests: 0,
            hoglets: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            curled_count: 0,
            ambling: false,
            head_rustle: 0,
            habitat_cells: 0,
            rustle_cells: 0,
            ticks: 0,
            born: 0,
            spined: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            forages: 0,
            steps: 0,
            snuffles: 0,
            ambles: 0,
            amble_points: 0,
            curls: 0,
            curled_up: 0,
            hibernations: 0,
            rustle_ticks: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            founded: false,
            nest_site: Point::default(),
            day_nest: Point::default(),
            grounds: Vec::new(),
            ground_kinds: Vec::new(),
            ground_stock: Vec::new(),
            kin: Vec::new(),
            scent: Vec::new(),
            sign: Vec::new(),
            litter: Vec::new(),
            droppings: Vec::new(),
            run_wear: Vec::new(),
            spine: Vec::new(),
            pending_worm_dip: Vec::new(),
            pending_flora_boost: Vec::new(),
            resident_state: HedgehogResidentState::Searching,
            season: Season::Spring,
            fat: 55,
            open_grounds: 0,
            head_sign: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            resident_catches: 0,
            slug_catches: 0,
            beetle_catches: 0,
            worm_catches: 0,
            fruit_catches: 0,
            anointings: 0,
            curl_defences: 0,
            hibernation_wakes: 0,
            emergences: 0,
            courtships: 0,
            hoglet_trains: 0,
            dispersals: 0,
            shelters: 0,
            ground_visits: 0,
            curl_witnesses: 0,
            curl_points: 0,
            anoint_witnesses: 0,
            anoint_points: 0,
            train_witnesses: 0,
            train_points: 0,
            sign_reads: 0,
            sign_points: 0,
            run_follows: 0,
            run_points: 0,
            tours: 0,
            tour_points: 0,
            prev_head: None,
            prev_phase: None,
            prev_season: None,
            season_ticks: 0,
            state_timer: 0,
            ground_index: 0,
            recent_kinds: 0,
            curl_timer: 0,
            wake_timer: 0,
            witness_cooldown: 0,
            anoint_witness_cooldown: 0,
            train_witness_cooldown: 0,
            sign_cooldown: 0,
            anoint_cooldown: 0,
            shelter_cooldown: 0,
            courtship_timer: 0,
            courtship_cooldown: 0,
            tour_done: false,
            train_latched: false,
            snuffle_cooldown: 0,
            was_out: false,
            curl_cooldown: 0,
            amble_gate: 0,
        }
    }
}

/// Deterministic cell hash: same leaf litter,
/// same ramble.
fn cell_hash(seed: u64, x: u16, y: u16, salt: u64) -> u64 {
    let mut h = seed
        ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (u64::from(x) << 32)
        ^ u64::from(y);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

impl HedgehogEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real foraging ground.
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

    fn point_of(&self, idx: usize) -> Point {
        let width = usize::from(self.width).max(1);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board coords fit u16"
        )]
        Point {
            x: (idx % width) as u16,
            y: (idx / width) as u16,
        }
    }

    const fn interior(&self, point: Point) -> bool {
        point.x >= 1
            && point.y >= 1
            && point.x + 1 < self.width
            && point.y + 1 < self.height
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.habitat.len() == self.cells()
            && !self.habitat.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        let keep = self.seed == seed;
        let population = if keep {
            std::mem::take(&mut self.population)
        } else {
            Vec::new()
        };
        let generated = keep && self.generated;
        let founded = keep && self.founded;
        let nest_site = self.nest_site;
        let day_nest = self.day_nest;
        let grounds = if keep {
            std::mem::take(&mut self.grounds)
        } else {
            Vec::new()
        };
        let ground_kinds = if keep {
            std::mem::take(&mut self.ground_kinds)
        } else {
            Vec::new()
        };
        let ground_stock = if keep {
            std::mem::take(&mut self.ground_stock)
        } else {
            Vec::new()
        };
        let kin = if keep {
            std::mem::take(&mut self.kin)
        } else {
            Vec::new()
        };
        let fat = self.fat;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.population = population;
        self.generated = generated;
        self.founded = founded;
        self.nest_site = nest_site;
        self.day_nest = day_nest;
        self.grounds = grounds;
        self.ground_kinds = ground_kinds;
        self.ground_stock = ground_stock;
        self.kin = kin;
        self.fat = fat;
        let cells = self.cells();
        self.habitat = vec![0; cells];
        self.rustle = vec![0; cells];
        self.scent = vec![0; cells];
        self.sign = vec![0; cells];
        self.litter = vec![0; cells];
        self.droppings = vec![0; cells];
        self.run_wear = vec![0; cells];
        self.spine = vec![0; cells];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.habitat.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn habitat_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.habitat.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn rustle_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.rustle.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Hedgehog> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                HedgehogStage::Adult => 3,
                HedgehogStage::Juvenile => 2,
                HedgehogStage::Hoglet => 1,
                HedgehogStage::Nest => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: HedgehogSpecies,
        stage: HedgehogStage,
    ) {
        if self.population.len() < HEDGEHOG_POPULATION_CAP {
            self.population.push(Hedgehog {
                pos,
                species,
                stage,
                ..Hedgehog::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &HedgehogFields<'_>, idx: usize) -> u8 {
        hedgehog_habitat_strength(
            HedgehogFields::get(fields.depth, idx),
            HedgehogFields::get(fields.moisture, idx),
            HedgehogFields::get(fields.density, idx),
            HedgehogFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// foraging ground: adults and juveniles under
    /// the leaf litter, hoglets and nests
    /// in the dense brush — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the densest
    /// flora stands in for the ramble ground.
    fn seed_population(&mut self, fields: &HedgehogFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the ramble.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        HedgehogFields::get(fields.moisture, idx)
                            .saturating_add(
                                HedgehogFields::get(
                                    fields.density,
                                    idx,
                                ) / 2,
                            ),
                        idx,
                    )
                })
                .filter(|&(score, _)| score >= 4)
                .collect();
        }
        ranked.sort_by_key(|&(habitat, idx)| {
            let point = self.point_of(idx);
            (
                std::cmp::Reverse(habitat),
                cell_hash(self.seed, point.x, point.y, 0x59A1),
            )
        });
        let stages = [
            (HedgehogStage::Adult, 5usize),
            (HedgehogStage::Juvenile, 2),
            (HedgehogStage::Hoglet, 2),
            (HedgehogStage::Nest, 1),
        ];
        let mut cursor = 0usize;
        for (stage, want) in stages {
            let mut placed = 0usize;
            while placed < want && cursor < ranked.len() {
                let idx = ranked[cursor].1;
                cursor += 5; // stride: spread the founders
                let point = self.point_of(idx);
                if self
                    .population
                    .iter()
                    .any(|s| manhattan(s.pos, point) < 3)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x59EC);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Hedgehog {
                    pos: point,
                    species: HedgehogSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Hedgehog::default()
                });
                placed += 1;
            }
        }
    }
}

impl HedgehogEngine {
    fn lay_rustle(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.rustle.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(HEDGEHOG_MAX));
        }
    }

    /// Whether this hedgehog is out foraging right now:
    /// old enough, uncurled, and the weather kind.
    fn is_foraging(&self, hedgehog: &Hedgehog) -> bool {
        hedgehog.stage != HedgehogStage::Nest
            && hedgehog.curled == 0
            && self.activity >= 300
    }

    /// One hedgehog tick: refresh the foraging ground,
    /// age every stage, forage / lay rustles / lay
    /// nests, settle the amble, fade the rustles.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        clippy::too_many_arguments,
        reason = "one tick: ramble, lifecycle, snuffle, amble, resident"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        threats: &[Point],
        fields: &HedgehogFields<'_>,
    ) -> Vec<HedgehogEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = hedgehog_activity_permille(phase, front);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the foraging ground.
        self.habitat_cells = 0;
        for idx in 0..self.cells() {
            let habitat = Self::habitat_of(fields, idx);
            if habitat >= 4 {
                self.habitat_cells =
                    self.habitat_cells.saturating_add(1);
            }
            if let Some(cell) = self.habitat.get_mut(idx) {
                *cell = habitat;
            }
        }
        self.snuffle_cooldown =
            self.snuffle_cooldown.saturating_sub(1);
        self.curl_cooldown =
            self.curl_cooldown.saturating_sub(1);
        self.amble_gate = self.amble_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the ramble: every nearby
        // hedgehog curls into a ball.
        let mut curled_up_now = 0u32;
        if sprinting {
            for hedgehog in &mut self.population {
                if hedgehog.stage != HedgehogStage::Nest
                    && hedgehog.curled == 0
                    && manhattan(hedgehog.pos, head) <= 3
                {
                    hedgehog.curled = HEDGEHOG_CURL_TICKS;
                    hedgehog.amble = 0;
                    curled_up_now =
                        curled_up_now.saturating_add(1);
                }
            }
            if curled_up_now > 0 {
                self.curled_up =
                    self.curled_up.saturating_add(curled_up_now);
                if self.curl_cooldown == 0 {
                    self.curls =
                        self.curls.saturating_add(1);
                    self.curl_cooldown = 240;
                    events.push(HedgehogEvent::Curl {
                        count: curled_up_now,
                    });
                }
            }
        }

        // Lifecycle and foraging behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == HedgehogStage::Adult)
            .count();
        let mut newborns: Vec<Hedgehog> = Vec::new();
        for i in 0..self.population.len() {
            let mut hedgehog = self.population[i];
            hedgehog.age = hedgehog.age.saturating_add(1);
            hedgehog.curled = hedgehog.curled.saturating_sub(1);
            hedgehog.amble_cooldown =
                hedgehog.amble_cooldown.saturating_sub(1);
            let idx = self.index(hedgehog.pos).unwrap_or(0);
            let depth = HedgehogFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                hedgehog.pos.x,
                hedgehog.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match hedgehog.stage {
                HedgehogStage::Nest => {
                    if hedgehog.age >= HEDGEHOG_NEST_TICKS {
                        hedgehog.stage = HedgehogStage::Hoglet;
                        hedgehog.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(HedgehogEvent::Born {
                            species: hedgehog.species,
                        });
                    }
                },
                HedgehogStage::Hoglet => {
                    if hedgehog.age >= HEDGEHOG_HOGLET_TICKS {
                        hedgehog.stage = HedgehogStage::Juvenile;
                        hedgehog.age = 0;
                        self.spined =
                            self.spined.saturating_add(1);
                        events.push(HedgehogEvent::Spined {
                            species: hedgehog.species,
                        });
                    }
                },
                HedgehogStage::Juvenile => {
                    if hedgehog.age >= HEDGEHOG_JUVENILE_TICKS
                        && adults_now < HEDGEHOG_ADULT_CAP
                    {
                        hedgehog.stage = HedgehogStage::Adult;
                        hedgehog.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(hedgehog.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            hedgehog.species.mature_points()
                        } else {
                            0
                        };
                        events.push(HedgehogEvent::Matured {
                            species: hedgehog.species,
                            witnessed,
                            points,
                        });
                    }
                },
                HedgehogStage::Adult => {},
            }
            // Foraging: one slow cell every few ticks
            // toward damper, greener ground, laying
            // a leaf-litter rustle behind. Hoglets are
            // slower still.
            if self.is_foraging(&hedgehog) {
                let step_every = if hedgehog.stage
                    == HedgehogStage::Hoglet
                {
                    HEDGEHOG_STEP_TICKS + 3
                } else {
                    HEDGEHOG_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = hedgehog.pos;
                    hedgehog.pos =
                        self.step_toward(hedgehog.pos, fields, roll);
                    if hedgehog.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(hedgehog.pos).unwrap_or(0);
                    if HedgehogFields::get(fields.density, here)
                        >= HEDGEHOG_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_rustle(hedgehog.pos, 9);
                // Tuck a nest into dense brush.
                if hedgehog.stage == HedgehogStage::Adult
                    && depth == 0
                    && HedgehogFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < HEDGEHOG_POPULATION_CAP
                {
                    newborns.push(Hedgehog {
                        pos: hedgehog.pos,
                        species: hedgehog.species,
                        stage: HedgehogStage::Nest,
                        ..Hedgehog::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = hedgehog;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the ramble.
        self.population.retain(|s| {
            s.stage != HedgehogStage::Adult
                || s.age < HEDGEHOG_ADULT_TICKS
        });

        // Counts, snuffle, sealing.
        self.nests = 0;
        self.hoglets = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.curled_count = 0;
        for hedgehog in &self.population {
            match hedgehog.stage {
                HedgehogStage::Nest => self.nests += 1,
                HedgehogStage::Hoglet => self.hoglets += 1,
                HedgehogStage::Juvenile => self.juveniles += 1,
                HedgehogStage::Adult => self.adults += 1,
            }
            if hedgehog.stage != HedgehogStage::Nest {
                if self.is_foraging(hedgehog) {
                    self.foraging += 1;
                }
                if hedgehog.curled > 0 || self.activity < 150 {
                    self.curled_count += 1;
                }
            }
        }
        if self.foraging >= HEDGEHOG_SNUFFLE_MIN
            && self.snuffle_cooldown == 0
        {
            self.snuffles =
                self.snuffles.saturating_add(1);
            self.snuffle_cooldown =
                HEDGEHOG_SNUFFLE_COOLDOWN;
            events.push(HedgehogEvent::Snuffle {
                foraging: self.foraging,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0
        {
            self.hibernations = self.hibernations.saturating_add(1);
            events.push(HedgehogEvent::Hibernating {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping amble: quiet company beside a
        // foraging adult completes the amble.
        self.ambling = false;
        if !sprinting && self.foraging > 0 && self.amble_gate == 0 {
            let foraging = self.foraging;
            let dusk_bonus = u32::from(self.activity >= 850) * 4;
            for hedgehog in &mut self.population {
                if hedgehog.stage != HedgehogStage::Adult
                    || hedgehog.curled > 0
                {
                    continue;
                }
                if hedgehog.amble_cooldown == 0
                    && manhattan(hedgehog.pos, head) <= 3
                {
                    hedgehog.amble = hedgehog.amble.saturating_add(1);
                    self.ambling = true;
                    if hedgehog.amble >= HEDGEHOG_AMBLE_TICKS {
                        hedgehog.amble = 0;
                        hedgehog.amble_cooldown = 600;
                        // One amble at a time: the
                        // ramble rests before the next.
                        self.amble_gate = 600;
                        let points = hedgehog.species.amble_points()
                            + foraging.min(6).saturating_sub(1) * 2
                            + dusk_bonus;
                        self.ambles =
                            self.ambles.saturating_add(1);
                        self.amble_points = self
                            .amble_points
                            .saturating_add(points);
                        events.push(HedgehogEvent::Amble {
                            species: hedgehog.species,
                            foraging,
                            points,
                            total: self.ambles,
                        });
                    }
                } else if hedgehog.amble > 0
                    && self.ticks.is_multiple_of(4)
                {
                    hedgehog.amble = hedgehog.amble.saturating_sub(1);
                }
            }
        }

        // Rustles linger long after the ramble has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.rustle {
                *cell = cell.saturating_sub(1);
            }
        }
        self.rustle_cells = 0;
        for &cell in &self.rustle {
            if cell >= 3 {
                self.rustle_cells =
                    self.rustle_cells.saturating_add(1);
            }
        }
        self.head_rustle = self.rustle_at(head);
        if self.head_rustle >= HEDGEHOG_RUSTLE_MIN {
            self.rustle_ticks =
                self.rustle_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.resident_tick(
            head, sprinting, phase, season, front, threats,
            fields, &mut events,
        );
        events
    }

    /// One greedy step toward denser, litter-rich
    /// ground, hash-jittered so the ramble does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &HedgehogFields<'_>,
        roll: u64,
    ) -> Point {
        let mut best = from;
        let mut best_score = i64::MIN;
        for (step, (dx, dy)) in [
            (0i32, 0i32),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
        ]
        .iter()
        .enumerate()
        {
            let nx = i32::from(from.x) + dx;
            let ny = i32::from(from.y) + dy;
            if nx < 1 || ny < 1 {
                continue;
            }
            let (Ok(nx), Ok(ny)) =
                (u16::try_from(nx), u16::try_from(ny))
            else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let Some(idx) = self.index(point) else {
                continue;
            };
            if HedgehogFields::get(fields.flame, idx) > 0
                || HedgehogFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(HedgehogFields::get(
                    fields.density,
                    idx,
                ))
                + jitter;
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    // ---- Resident layer: the hedgerow household ----

    fn field_at(field: &[u8], idx: Option<usize>) -> u8 {
        idx.and_then(|i| field.get(i).copied()).unwrap_or(0)
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        Self::field_at(&self.scent, self.index(point))
    }

    #[must_use]
    pub fn sign_at(&self, point: Point) -> u8 {
        Self::field_at(&self.sign, self.index(point))
    }

    #[must_use]
    pub fn litter_at(&self, point: Point) -> u8 {
        Self::field_at(&self.litter, self.index(point))
    }

    #[must_use]
    pub fn droppings_at(&self, point: Point) -> u8 {
        Self::field_at(&self.droppings, self.index(point))
    }

    #[must_use]
    pub fn run_at(&self, point: Point) -> u8 {
        Self::field_at(&self.run_wear, self.index(point))
    }

    #[must_use]
    pub fn spine_at(&self, point: Point) -> u8 {
        Self::field_at(&self.spine, self.index(point))
    }

    /// Freshest sign on a cell: snuffle sign or
    /// droppings, whichever reads stronger.
    #[must_use]
    pub fn fresh_sign_at(&self, point: Point) -> u8 {
        self.sign_at(point).max(self.droppings_at(point))
    }

    #[must_use]
    pub const fn is_nest_site(&self, point: Point) -> bool {
        self.founded
            && point.x == self.nest_site.x
            && point.y == self.nest_site.y
    }

    #[must_use]
    pub const fn is_day_nest(&self, point: Point) -> bool {
        self.founded
            && point.x == self.day_nest.x
            && point.y == self.day_nest.y
    }

    #[must_use]
    pub fn ground_kind_at(&self, point: Point) -> Option<u8> {
        self.grounds
            .iter()
            .position(|&g| g == point)
            .and_then(|i| self.ground_kinds.get(i).copied())
    }

    #[must_use]
    pub fn grounds_of_kind(&self, kind: u8) -> u32 {
        let mut count = 0u32;
        for &k in &self.ground_kinds {
            if k == kind {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Household member at a cell, resident first.
    #[must_use]
    pub fn kin_at(&self, point: Point) -> Option<HedgehogRole> {
        self.kin
            .iter()
            .filter(|k| k.pos == point)
            .map(|k| k.role)
            .min_by_key(|role| match role {
                HedgehogRole::Resident => 0,
                HedgehogRole::Mate => 1,
                HedgehogRole::Hoglet => 2,
                HedgehogRole::Disperser => 3,
            })
    }

    #[must_use]
    pub fn resident_pos(&self) -> Point {
        self.kin
            .iter()
            .find(|k| k.role == HedgehogRole::Resident)
            .map_or(self.nest_site, |k| k.pos)
    }

    #[must_use]
    pub fn hoglet_count(&self) -> u32 {
        u32::try_from(
            self.kin
                .iter()
                .filter(|k| k.role == HedgehogRole::Hoglet)
                .count(),
        )
        .unwrap_or(0)
    }

    /// Stage fresh sign directly (staged playtests).
    pub fn set_sign(&mut self, point: Point, fresh: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.sign.get_mut(idx))
        {
            *cell = fresh.min(HEDGEHOG_MAX);
        }
    }

    /// Stage worn-run wear directly (staged playtests).
    pub fn set_run(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.run_wear.get_mut(idx))
        {
            *cell = strength.min(HEDGEHOG_MAX);
        }
    }

    fn lay(field: &mut [u8], idx: Option<usize>, strength: u8) {
        if let Some(cell) = idx.and_then(|i| field.get_mut(i)) {
            *cell = (*cell).max(strength.min(HEDGEHOG_MAX));
        }
    }

    fn ground_score(
        &self,
        kind: u8,
        point: Point,
        fields: &HedgehogFields<'_>,
    ) -> i64 {
        let Some(idx) = self.index(point) else {
            return i64::MIN;
        };
        let depth = i64::from(HedgehogFields::get(fields.depth, idx));
        let density =
            i64::from(HedgehogFields::get(fields.density, idx));
        let moisture =
            i64::from(HedgehogFields::get(fields.moisture, idx));
        let worm = i64::from(HedgehogFields::get(fields.worm, idx));
        if depth >= 2
            || HedgehogFields::get(fields.flame, idx) > 0
        {
            return i64::MIN;
        }
        let edge = i64::from(
            point
                .x
                .min(point.y)
                .min(self.width.saturating_sub(1 + point.x))
                .min(self.height.saturating_sub(1 + point.y)),
        );
        let jitter = i64::try_from(
            cell_hash(self.seed, point.x, point.y, 0x11E0 + u64::from(kind))
                % 12,
        )
        .unwrap_or(0);
        let score = match kind {
            HEDGEHOG_GROUND_SLUG => {
                density * 2 + moisture * 3 - depth * 5
            },
            HEDGEHOG_GROUND_BEETLE => {
                density * 3 + (9 - moisture) - depth * 4
            },
            HEDGEHOG_GROUND_WORM => {
                worm * 4 + moisture + density - depth * 4
            },
            HEDGEHOG_GROUND_FRUIT => {
                density * 4 + moisture / 2 - depth * 4
            },
            HEDGEHOG_GROUND_HEDGE => {
                density * 3 + (8 - edge.min(8)) * 2 - depth * 4
            },
            _ => moisture * 2 + density * 2 - depth * 4,
        };
        score + jitter
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one founding: nest, day nest, six grounds"
    )]
    /// Claim the hedgerow: a dry covered nest site,
    /// a day nest beside it, and six feeding
    /// grounds one of each kind scored from the
    /// real board, spread around the nest.
    fn found_resident(
        &mut self,
        season: Season,
        fields: &HedgehogFields<'_>,
        events: &mut Vec<HedgehogEvent>,
    ) {
        let cells = self.cells();
        for field in [
            &mut self.scent,
            &mut self.sign,
            &mut self.litter,
            &mut self.droppings,
            &mut self.run_wear,
            &mut self.spine,
        ] {
            if field.len() != cells {
                *field = vec![0; cells];
            }
        }
        // Nest: dense cover, dry-ish, no standing water.
        let mut best_nest: Option<(i64, Point)> = None;
        for idx in 0..cells {
            let point = self.point_of(idx);
            if !self.interior(point) {
                continue;
            }
            let depth = HedgehogFields::get(fields.depth, idx);
            if depth > 0
                || HedgehogFields::get(fields.flame, idx) > 0
            {
                continue;
            }
            let density =
                i64::from(HedgehogFields::get(fields.density, idx));
            let moisture =
                i64::from(HedgehogFields::get(fields.moisture, idx));
            let dry = 6 - (moisture - 4).abs();
            let jitter = i64::try_from(
                cell_hash(self.seed, point.x, point.y, 0x11E5) % 5,
            )
            .unwrap_or(0);
            let score = density * 3 + dry + jitter;
            if best_nest.is_none_or(|(b, _)| score > b) {
                best_nest = Some((score, point));
            }
        }
        let Some((_, nest)) = best_nest else {
            return;
        };
        self.nest_site = nest;
        // Day nest: dense cover a short run away.
        let mut best_day: Option<(i64, Point)> = None;
        for idx in 0..cells {
            let point = self.point_of(idx);
            if !self.interior(point) || point == nest {
                continue;
            }
            let dist = manhattan(point, nest);
            if !(2..=7).contains(&dist) {
                continue;
            }
            if HedgehogFields::get(fields.depth, idx) > 0 {
                continue;
            }
            let score = i64::from(HedgehogFields::get(
                fields.density,
                idx,
            )) * 3
                - i64::from(dist);
            if best_day.is_none_or(|(b, _)| score > b) {
                best_day = Some((score, point));
            }
        }
        self.day_nest = best_day.map_or(nest, |(_, p)| p);
        // Grounds: best cell of each kind, spread out.
        self.grounds.clear();
        self.ground_kinds.clear();
        self.ground_stock.clear();
        for kind in 0..6u8 {
            let mut best: Option<(i64, Point)> = None;
            for idx in 0..cells {
                let point = self.point_of(idx);
                if !self.interior(point) {
                    continue;
                }
                if manhattan(point, nest) < 3
                    || self
                        .grounds
                        .iter()
                        .any(|&g| manhattan(g, point) < 5)
                {
                    continue;
                }
                let score = self.ground_score(kind, point, fields)
                    + i64::from(manhattan(point, nest).min(15)) / 3;
                if score == i64::MIN {
                    continue;
                }
                if best.is_none_or(|(b, _)| score > b) {
                    best = Some((score, point));
                }
            }
            if let Some((_, point)) = best {
                self.grounds.push(point);
                self.ground_kinds.push(kind);
                self.ground_stock.push(40);
            }
        }
        self.kin.clear();
        self.kin.push(HedgehogKin {
            pos: nest,
            role: HedgehogRole::Resident,
            timer: 0,
        });
        self.founded = true;
        self.season = season;
        self.prev_season = Some(season);
        self.sync_family(season, events, true);
        events.push(HedgehogEvent::Founded {
            grounds: u32::try_from(self.grounds.len())
                .unwrap_or(0),
        });
    }

    /// Bring the household in line with the season.
    fn sync_family(
        &mut self,
        season: Season,
        events: &mut Vec<HedgehogEvent>,
        founding: bool,
    ) {
        let (mate, hoglets) = hedgehog_family(season);
        let has_mate = self
            .kin
            .iter()
            .any(|k| k.role == HedgehogRole::Mate);
        if mate && !has_mate {
            let nest = self.nest_site;
            self.kin.push(HedgehogKin {
                pos: nest,
                role: HedgehogRole::Mate,
                timer: 0,
            });
            if !founding {
                events.push(HedgehogEvent::MateArrived);
            }
        }
        if !mate {
            self.kin.retain(|k| k.role != HedgehogRole::Mate);
        }
        let have = self.hoglet_count();
        if hoglets > have {
            for _ in have..hoglets {
                let nest = self.nest_site;
                self.kin.push(HedgehogKin {
                    pos: nest,
                    role: HedgehogRole::Hoglet,
                    timer: 0,
                });
            }
            self.train_latched = false;
        }
        if matches!(season, Season::Autumn) && have > 0 {
            let mut count = 0u32;
            for kin in &mut self.kin {
                if kin.role == HedgehogRole::Hoglet {
                    kin.role = HedgehogRole::Disperser;
                    kin.timer = 900;
                    count = count.saturating_add(1);
                }
            }
            if count > 0 {
                self.dispersals =
                    self.dispersals.saturating_add(count);
                events.push(HedgehogEvent::Dispersed {
                    dispersers: count,
                });
            }
        }
        if matches!(season, Season::Winter) {
            self.kin.retain(|k| {
                matches!(k.role, HedgehogRole::Resident)
            });
        }
    }

    /// One step toward a target along a real path
    /// (breadth-first, never into deep water or
    /// flame): a hedgerow resident detours around
    /// the pond instead of pressing against it.
    fn step_resident(
        &self,
        from: Point,
        target: Point,
        fields: &HedgehogFields<'_>,
    ) -> Point {
        if from == target {
            return from;
        }
        let cells = self.cells();
        let (Some(start), Some(goal)) =
            (self.index(from), self.index(target))
        else {
            return from;
        };
        let mut prev = vec![usize::MAX; cells];
        let mut queue = std::collections::VecDeque::new();
        prev[start] = start;
        queue.push_back(start);
        while let Some(idx) = queue.pop_front() {
            if idx == goal {
                break;
            }
            let point = self.point_of(idx);
            for (dx, dy) in
                [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
            {
                let nx = i32::from(point.x) + dx;
                let ny = i32::from(point.y) + dy;
                let (Ok(nx), Ok(ny)) =
                    (u16::try_from(nx), u16::try_from(ny))
                else {
                    continue;
                };
                let next = Point { x: nx, y: ny };
                if !self.interior(next) && next != target {
                    continue;
                }
                let Some(nidx) = self.index(next) else {
                    continue;
                };
                if prev[nidx] != usize::MAX {
                    continue;
                }
                if HedgehogFields::get(fields.flame, nidx) > 0
                    || HedgehogFields::get(fields.depth, nidx) >= 2
                {
                    continue;
                }
                prev[nidx] = idx;
                queue.push_back(nidx);
            }
        }
        if prev[goal] == usize::MAX {
            return from;
        }
        let mut step = goal;
        while prev[step] != start {
            step = prev[step];
        }
        self.point_of(step)
    }

    fn set_resident_pos(&mut self, pos: Point) {
        for kin in &mut self.kin {
            if kin.role == HedgehogRole::Resident {
                kin.pos = pos;
            }
        }
    }

    fn watching(&self, head: Point, sprinting: bool) -> bool {
        let dist = manhattan(head, self.resident_pos());
        !sprinting
            && (HEDGEHOG_WATCH_MIN..=HEDGEHOG_WATCH_MAX)
                .contains(&dist)
    }

    /// The resident tick: season, family, defence,
    /// foraging round, fields, and player verbs.
    #[expect(
        clippy::too_many_lines,
        clippy::too_many_arguments,
        reason = "one tick: the whole hedgerow household"
    )]
    fn resident_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        threats: &[Point],
        fields: &HedgehogFields<'_>,
        events: &mut Vec<HedgehogEvent>,
    ) {
        if !self.founded {
            self.found_resident(season, fields, events);
            if !self.founded {
                return;
            }
        }
        self.season = season;
        let phase_now = phase;
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.anoint_witness_cooldown =
            self.anoint_witness_cooldown.saturating_sub(1);
        self.train_witness_cooldown =
            self.train_witness_cooldown.saturating_sub(1);
        self.sign_cooldown = self.sign_cooldown.saturating_sub(1);
        self.anoint_cooldown =
            self.anoint_cooldown.saturating_sub(1);
        self.shelter_cooldown =
            self.shelter_cooldown.saturating_sub(1);
        self.courtship_cooldown =
            self.courtship_cooldown.saturating_sub(1);
        self.open_grounds = u32::try_from(
            self.ground_kinds
                .iter()
                .filter(|&&kind| {
                    hedgehog_ground_open(kind, front)
                })
                .count(),
        )
        .unwrap_or(0);
        // Season turn.
        if self.prev_season.is_none_or(|prev| prev != season) {
            let was = self.prev_season;
            self.prev_season = Some(season);
            self.season_ticks = 0;
            if matches!(season, Season::Spring)
                && matches!(was, Some(Season::Winter))
            {
                self.fat = self.fat.min(38);
                self.emergences =
                    self.emergences.saturating_add(1);
                events.push(HedgehogEvent::Emerged {
                    fat: self.fat,
                });
            }
            self.sync_family(season, events, false);
        } else {
            self.season_ticks =
                self.season_ticks.saturating_add(1);
        }
        // Ground stock slowly regrows.
        if self.ticks.is_multiple_of(150) {
            for stock in &mut self.ground_stock {
                *stock = (*stock + 1).min(60);
            }
        }
        let resident = self.resident_pos();
        let night = matches!(
            phase,
            SunPhase::Dusk | SunPhase::Night
        );
        // Defence: predator, sprint, or flame near
        // the resident or the nest curls the ball.
        let flame_near = [resident, self.nest_site]
            .iter()
            .any(|&p| {
                self.index(p).is_some_and(|idx| {
                    HedgehogFields::get(fields.flame, idx) > 0
                })
            });
        let threat_near = threats.iter().any(|&t| {
            manhattan(t, resident) <= HEDGEHOG_THREAT_RADIUS
                || manhattan(t, self.nest_site)
                    <= HEDGEHOG_THREAT_RADIUS
        });
        let sprint_near =
            sprinting && manhattan(head, resident) <= 3;
        if (threat_near || sprint_near || flame_near)
            && self.curl_timer == 0
            && !matches!(
                self.resident_state,
                HedgehogResidentState::Hibernating
            )
        {
            self.curl_timer = HEDGEHOG_BALL_TICKS;
            self.curl_defences =
                self.curl_defences.saturating_add(1);
            events.push(HedgehogEvent::CurlDefence {
                total: self.curl_defences,
            });
            if !sprint_near
                && self.watching(head, sprinting)
                && self.witness_cooldown == 0
            {
                self.witness_cooldown = HEDGEHOG_WITNESS_COOLDOWN;
                self.curl_witnesses =
                    self.curl_witnesses.saturating_add(1);
                self.curl_points = self
                    .curl_points
                    .saturating_add(HEDGEHOG_CURL_POINTS);
                events.push(HedgehogEvent::CurlWitness {
                    points: HEDGEHOG_CURL_POINTS,
                    total: self.curl_witnesses,
                });
            }
        }
        if self.curl_timer > 0 {
            self.curl_timer = self.curl_timer.saturating_sub(1);
            self.resident_state = HedgehogResidentState::Curled;
            self.decay_resident_fields(front);
            self.resident_verbs(head, sprinting, events);
            self.prev_phase = Some(phase_now);
            return;
        }
        // Winter: hibernate in the leaf nest, wake
        // briefly in mild weather to snuffle.
        if matches!(season, Season::Winter) {
            let mild = matches!(
                front,
                Front::Clear | Front::Bloom | Front::Fog
            );
            if self.wake_timer == 0
                && mild
                && night
                && self.ticks.is_multiple_of(700)
            {
                self.wake_timer = 420;
                self.hibernation_wakes =
                    self.hibernation_wakes.saturating_add(1);
                events.push(HedgehogEvent::HibernationWake {
                    wakes: self.hibernation_wakes,
                });
            }
            if self.wake_timer > 0 {
                self.wake_timer =
                    self.wake_timer.saturating_sub(1);
                self.forage_round(
                    head, sprinting, front, season, fields, events,
                );
            } else {
                self.resident_state =
                    HedgehogResidentState::Hibernating;
                let nest = self.nest_site;
                if resident != nest
                    && self.ticks.is_multiple_of(2)
                {
                    let step =
                        self.step_resident(resident, nest, fields);
                    self.set_resident_pos(step);
                }
                if self.ticks.is_multiple_of(90) {
                    self.fat = self.fat.saturating_sub(1).max(12);
                }
            }
            self.move_kin(fields);
            self.decay_resident_fields(front);
            self.resident_verbs(head, sprinting, events);
            self.prev_phase = Some(phase_now);
            return;
        }
        // Storm: shelter in the nest.
        if matches!(front, Front::Storm) {
            self.resident_state =
                HedgehogResidentState::Sheltering;
            let nest = self.nest_site;
            if resident != nest && self.ticks.is_multiple_of(2) {
                let step =
                    self.step_resident(resident, nest, fields);
                self.set_resident_pos(step);
            }
            if self.shelter_cooldown == 0 {
                self.shelter_cooldown = 900;
                self.shelters = self.shelters.saturating_add(1);
                events.push(HedgehogEvent::Sheltered {
                    shelters: self.shelters,
                });
            }
            self.move_kin(fields);
            self.decay_resident_fields(front);
            self.resident_verbs(head, sprinting, events);
            self.prev_phase = Some(phase_now);
            return;
        }
        // Frost closes the grounds: stay in.
        if matches!(front, Front::Frost) {
            self.resident_state =
                HedgehogResidentState::Hibernating;
            let nest = self.nest_site;
            if resident != nest && self.ticks.is_multiple_of(2) {
                let step =
                    self.step_resident(resident, nest, fields);
                self.set_resident_pos(step);
            }
            self.move_kin(fields);
            self.decay_resident_fields(front);
            self.resident_verbs(head, sprinting, events);
            self.prev_phase = Some(phase_now);
            return;
        }
        // Spring courtship circling at dusk.
        if matches!(season, Season::Spring)
            && night
            && self.kin.iter().any(|k| k.role == HedgehogRole::Mate)
            && self.courtship_timer > 0
        {
            self.courtship_timer =
                self.courtship_timer.saturating_sub(1);
            self.resident_state =
                HedgehogResidentState::Courting;
            self.move_kin(fields);
            self.decay_resident_fields(front);
            self.resident_verbs(head, sprinting, events);
            self.prev_phase = Some(phase_now);
            return;
        }
        if night {
            self.forage_round(
                head, sprinting, front, season, fields, events,
            );
            // Hoglet train witness.
            if self.hoglet_count() > 0
                && matches!(
                    self.resident_state,
                    HedgehogResidentState::Snuffling
                        | HedgehogResidentState::Running
                )
            {
                if !self.train_latched {
                    self.train_latched = true;
                    self.hoglet_trains =
                        self.hoglet_trains.saturating_add(1);
                    events.push(HedgehogEvent::HogletTrain {
                        hoglets: self.hoglet_count(),
                    });
                }
                if self.watching(head, sprinting)
                    && self.train_witness_cooldown == 0
                {
                    self.train_witness_cooldown =
                        HEDGEHOG_WITNESS_COOLDOWN;
                    self.train_witnesses =
                        self.train_witnesses.saturating_add(1);
                    self.train_points = self
                        .train_points
                        .saturating_add(HEDGEHOG_TRAIN_POINTS);
                    events.push(HedgehogEvent::TrainWitness {
                        points: HEDGEHOG_TRAIN_POINTS,
                        total: self.train_witnesses,
                    });
                }
            }
        } else {
            // Dawn ends the night's round: rotate to
            // the next ground so an interrupted
            // snuffle does not pin the resident to
            // one patch forever, and spring dawn is
            // courtship time.
            let was_night = matches!(
                self.prev_phase,
                Some(SunPhase::Dusk | SunPhase::Night)
            );
            if was_night && !self.grounds.is_empty() {
                self.ground_index =
                    (self.ground_index + 1) % self.grounds.len();
                if matches!(season, Season::Spring)
                    && self
                        .kin
                        .iter()
                        .any(|k| k.role == HedgehogRole::Mate)
                    && self.courtship_timer == 0
                    && self.courtship_cooldown == 0
                {
                    self.courtship_timer = 80;
                    self.courtship_cooldown = 2_400;
                    self.courtships =
                        self.courtships.saturating_add(1);
                    events.push(HedgehogEvent::Courtship {
                        displays: self.courtships,
                    });
                }
            }
            // Day: back to the day nest to sleep.
            self.resident_state =
                HedgehogResidentState::DaySleep;
            self.state_timer = 0;
            let day = self.day_nest;
            if resident != day && self.ticks.is_multiple_of(2) {
                let next =
                    self.step_resident(resident, day, fields);
                self.set_resident_pos(next);
                self.lay_trail(next);
            }
        }
        self.move_kin(fields);
        self.decay_resident_fields(front);
        self.resident_verbs(head, sprinting, events);
        self.prev_phase = Some(phase_now);
    }

    fn lay_trail(&mut self, pos: Point) {
        let idx = self.index(pos);
        Self::lay(&mut self.scent, idx, 7);
        Self::lay(&mut self.litter, idx, 5);
        if let Some(cell) =
            idx.and_then(|i| self.run_wear.get_mut(i))
        {
            *cell = (*cell + 3).min(HEDGEHOG_MAX);
        }
    }

    /// Travel the worn runs to the next open
    /// ground and snuffle it: catches, anointing
    /// at novel scents, sign left behind.
    #[expect(
        clippy::too_many_lines,
        reason = "one forage round: run, snuffle, anoint"
    )]
    fn forage_round(
        &mut self,
        head: Point,
        sprinting: bool,
        front: Front,
        season: Season,
        fields: &HedgehogFields<'_>,
        events: &mut Vec<HedgehogEvent>,
    ) {
        if self.grounds.is_empty() {
            self.resident_state =
                HedgehogResidentState::Searching;
            return;
        }
        // Anointing runs its course first.
        if matches!(
            self.resident_state,
            HedgehogResidentState::Anointing
        ) && self.state_timer > 0
        {
            self.state_timer = self.state_timer.saturating_sub(1);
            if self.state_timer == 0 {
                self.resident_state =
                    HedgehogResidentState::Snuffling;
                self.state_timer = HEDGEHOG_SNUFFLE_TICKS;
            }
            return;
        }
        // Pick the next open ground in rotation.
        let mut target_idx = None;
        for step in 0..self.grounds.len() {
            let i = (self.ground_index + step)
                % self.grounds.len();
            let kind = self.ground_kinds.get(i).copied().unwrap_or(0);
            if hedgehog_ground_open(kind, front)
                && self.ground_stock.get(i).copied().unwrap_or(0) > 0
            {
                target_idx = Some(i);
                break;
            }
        }
        let Some(gi) = target_idx else {
            self.resident_state =
                HedgehogResidentState::DaySleep;
            return;
        };
        let target = self.grounds[gi];
        let kind = self.ground_kinds.get(gi).copied().unwrap_or(0);
        let resident = self.resident_pos();
        if resident != target {
            self.resident_state =
                HedgehogResidentState::Running;
            self.state_timer = 0;
            if self.ticks.is_multiple_of(2) {
                let next =
                    self.step_resident(resident, target, fields);
                self.set_resident_pos(next);
                self.lay_trail(next);
            }
            return;
        }
        // At the ground.
        if !matches!(
            self.resident_state,
            HedgehogResidentState::Snuffling
                | HedgehogResidentState::Anointing
        ) {
            self.ground_visits =
                self.ground_visits.saturating_add(1);
            // Novel scent: self-anoint before feeding.
            let novel = self.recent_kinds & (1u32 << kind) == 0;
            if novel && self.anoint_cooldown == 0 {
                self.anoint_cooldown = 700;
                self.anointings =
                    self.anointings.saturating_add(1);
                self.resident_state =
                    HedgehogResidentState::Anointing;
                self.state_timer = HEDGEHOG_ANOINT_TICKS;
                events.push(HedgehogEvent::Anointing {
                    kind,
                    total: self.anointings,
                });
                if self.watching(head, sprinting)
                    && self.anoint_witness_cooldown == 0
                {
                    self.anoint_witness_cooldown =
                        HEDGEHOG_WITNESS_COOLDOWN;
                    self.anoint_witnesses =
                        self.anoint_witnesses.saturating_add(1);
                    self.anoint_points = self
                        .anoint_points
                        .saturating_add(HEDGEHOG_ANOINT_POINTS);
                    events.push(HedgehogEvent::AnointWitness {
                        points: HEDGEHOG_ANOINT_POINTS,
                        total: self.anoint_witnesses,
                    });
                }
                return;
            }
            self.resident_state =
                HedgehogResidentState::Snuffling;
            self.state_timer = HEDGEHOG_SNUFFLE_TICKS;
        }
        self.recent_kinds |= 1u32 << kind;
        if self.recent_kinds.count_ones() >= HEDGEHOG_GROUNDS {
            self.recent_kinds = 0;
        }
        self.state_timer = self.state_timer.saturating_sub(1);
        let idx = self.index(resident);
        Self::lay(&mut self.sign, idx, 9);
        Self::lay(&mut self.litter, idx, 7);
        Self::lay(&mut self.scent, idx, 6);
        if self.ticks.is_multiple_of(37) {
            Self::lay(&mut self.droppings, idx, 8);
        }
        if self.ticks.is_multiple_of(211) {
            Self::lay(&mut self.spine, idx, 7);
        }
        // Catch check.
        if self.ticks.is_multiple_of(36) {
            let stock =
                self.ground_stock.get(gi).copied().unwrap_or(0);
            let chance =
                hedgehog_catch_chance(kind, front, season, stock);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                resident.x,
                resident.y,
                0xCA7C,
            ) % 1_000;
            if roll < u64::from(chance) && stock > 0 {
                if let Some(s) = self.ground_stock.get_mut(gi) {
                    *s = s.saturating_sub(1);
                }
                self.resident_catches =
                    self.resident_catches.saturating_add(1);
                match kind {
                    HEDGEHOG_GROUND_SLUG => {
                        self.slug_catches =
                            self.slug_catches.saturating_add(1);
                        self.pending_flora_boost.push(resident);
                    },
                    HEDGEHOG_GROUND_BEETLE => {
                        self.beetle_catches =
                            self.beetle_catches.saturating_add(1);
                    },
                    HEDGEHOG_GROUND_WORM => {
                        self.worm_catches =
                            self.worm_catches.saturating_add(1);
                        self.pending_worm_dip.push(resident);
                    },
                    HEDGEHOG_GROUND_FRUIT => {
                        self.fruit_catches =
                            self.fruit_catches.saturating_add(1);
                    },
                    _ => {},
                }
                let per = if matches!(season, Season::Autumn) {
                    2
                } else {
                    3
                };
                if self.resident_catches.is_multiple_of(per) {
                    self.fat = (self.fat + 1).min(100);
                }
                events.push(HedgehogEvent::Caught {
                    kind,
                    catches: self.resident_catches,
                });
            }
        }
        if self.state_timer == 0 {
            self.ground_index =
                (gi + 1) % self.grounds.len().max(1);
            self.resident_state =
                HedgehogResidentState::Running;
        }
    }

    /// Mate circles the nest; hoglets train behind
    /// the resident; dispersers wander off.
    fn move_kin(&mut self, fields: &HedgehogFields<'_>) {
        let resident = self.resident_pos();
        let nest = self.nest_site;
        let mut remove = Vec::new();
        for i in 0..self.kin.len() {
            let kin = self.kin[i];
            match kin.role {
                HedgehogRole::Resident => {},
                HedgehogRole::Mate => {
                    if self.ticks.is_multiple_of(3) {
                        let target = if manhattan(kin.pos, nest) > 2 {
                            nest
                        } else if kin.pos.x <= nest.x {
                            Point {
                                x: nest.x.saturating_add(2),
                                y: kin.pos.y,
                            }
                        } else {
                            Point {
                                x: nest.x.saturating_sub(2),
                                y: kin.pos.y,
                            }
                        };
                        self.kin[i].pos =
                            self.step_resident(kin.pos, target, fields);
                    }
                },
                HedgehogRole::Hoglet => {
                    if self.ticks.is_multiple_of(3)
                        && manhattan(kin.pos, resident) > 2
                    {
                        self.kin[i].pos = self
                            .step_resident(kin.pos, resident, fields);
                    }
                },
                HedgehogRole::Disperser => {
                    self.kin[i].timer =
                        self.kin[i].timer.saturating_sub(1);
                    if self.ticks.is_multiple_of(3) {
                        let target = Point {
                            x: 1,
                            y: kin.pos.y,
                        };
                        self.kin[i].pos =
                            self.step_resident(kin.pos, target, fields);
                    }
                    if self.kin[i].timer == 0 {
                        remove.push(i);
                    }
                },
            }
        }
        for &i in remove.iter().rev() {
            self.kin.remove(i);
        }
    }

    /// Fields fade at their own rates; rain washes
    /// scent, sign, and droppings faster.
    fn decay_resident_fields(&mut self, front: Front) {
        let rain = matches!(front, Front::Rain | Front::Storm);
        let rates: [(&mut Vec<u8>, u64); 6] = [
            (&mut self.scent, if rain { 2 } else { 6 }),
            (&mut self.sign, if rain { 4 } else { 10 }),
            (&mut self.litter, 14),
            (&mut self.droppings, if rain { 8 } else { 20 }),
            (&mut self.run_wear, 400),
            (&mut self.spine, 30),
        ];
        for (field, every) in rates {
            if self.ticks.is_multiple_of(every) {
                for cell in field.iter_mut() {
                    *cell = cell.saturating_sub(1);
                }
            }
        }
    }

    /// Player verbs: read fresh sign, follow a
    /// worn run, tour every ground.
    fn resident_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<HedgehogEvent>,
    ) {
        // Sign reading: stand still on fresh sign.
        self.head_sign = self.fresh_sign_at(head);
        let still = self.prev_head == Some(head);
        if self.head_sign >= HEDGEHOG_SIGN_FRESH
            && still
            && !sprinting
            && self.sign_cooldown == 0
        {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= HEDGEHOG_SIGN_TICKS {
                self.sign_ticks = 0;
                self.sign_cooldown = HEDGEHOG_WITNESS_COOLDOWN;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(HEDGEHOG_SIGN_POINTS);
                events.push(HedgehogEvent::SignRead {
                    points: HEDGEHOG_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else if self.head_sign < HEDGEHOG_SIGN_FRESH {
            self.sign_ticks = 0;
        }
        // Run following: span worn cells, paid on
        // leaving the run.
        let wear = self.run_at(head);
        let moved = self.prev_head != Some(head);
        if wear >= HEDGEHOG_RUN_MIN {
            if moved {
                self.follow_cells = (self.follow_cells + 1)
                    .min(HEDGEHOG_RUN_SPAN_CAP);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= HEDGEHOG_RUN_FOLLOW_MIN {
                let points = hedgehog_run_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                self.run_follows =
                    self.run_follows.saturating_add(1);
                self.run_points =
                    self.run_points.saturating_add(points);
                events.push(HedgehogEvent::RunFollowed {
                    points,
                    cells: self.follow_cells,
                    total: self.run_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
        // Ground tour, latched until the nest is
        // revisited.
        if self.tour_done
            && manhattan(head, self.nest_site) <= 2
        {
            self.tour_done = false;
            self.tour_mask = 0;
        }
        if !self.tour_done {
            for (i, &ground) in self.grounds.iter().enumerate() {
                if manhattan(head, ground) <= 2 {
                    self.tour_mask |= 1u32 << i;
                }
            }
            let full = (1u32 << self.grounds.len()) - 1;
            if !self.grounds.is_empty()
                && self.tour_mask & full == full
            {
                self.tour_done = true;
                self.tours = self.tours.saturating_add(1);
                self.tour_points = self
                    .tour_points
                    .saturating_add(HEDGEHOG_TOUR_POINTS);
                events.push(HedgehogEvent::GroundTour {
                    points: HEDGEHOG_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }
        self.prev_head = Some(head);
    }

    /// One-line state for HUD/narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "hibernating";
        }
        if self.activity < 150 {
            return "asleep";
        }
        if self.foraging >= HEDGEHOG_SNUFFLE_MIN {
            return "snuffle";
        }
        if self.ambling {
            return "ambling along";
        }
        if self.foraging > 0 {
            return "foraging";
        }
        if self.curled_count > 0 {
            return "curled up";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: adult over juvenile
    /// over hoglet over nest over rustle.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.kin_at(point) {
            return Some(match role {
                HedgehogRole::Resident => {
                    if matches!(
                        self.resident_state,
                        HedgehogResidentState::Curled
                    ) {
                        '◉'
                    } else {
                        'H'
                    }
                },
                HedgehogRole::Mate => 'm',
                HedgehogRole::Hoglet => '·',
                HedgehogRole::Disperser => 'd',
            });
        }
        if self.is_nest_site(point) {
            return Some('⌂');
        }
        if self.is_day_nest(point) {
            return Some('⌒');
        }
        if let Some(kind) = self.ground_kind_at(point) {
            return Some(match kind {
                HEDGEHOG_GROUND_SLUG => 'ˢ',
                HEDGEHOG_GROUND_BEETLE => 'ᵇ',
                HEDGEHOG_GROUND_WORM => 'ʷ',
                HEDGEHOG_GROUND_FRUIT => 'ᶠ',
                HEDGEHOG_GROUND_HEDGE => 'ʰ',
                _ => 'ᶜ',
            });
        }
        if self.fresh_sign_at(point) >= 5 {
            return Some('∴');
        }
        if self.spine_at(point) >= 5 {
            return Some(',');
        }
        if self.run_at(point) >= 6 {
            return Some('≡');
        }
        if self.scent_at(point) >= 6 {
            return Some(':');
        }
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                HedgehogStage::Adult => 'ʰ',
                HedgehogStage::Juvenile => 'h',
                HedgehogStage::Hoglet => '·',
                HedgehogStage::Nest => '◌',
            });
        }
        if self.rustle_at(point) >= HEDGEHOG_RUSTLE_MIN {
            return Some('…');
        }
        None
    }

    /// Marks that read through cover: the
    /// household, the nests, the grounds.
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.kin_at(point).is_some()
            || self.is_nest_site(point)
            || self.ground_kind_at(point).is_some()
            || self
                .at(point)
                .is_some_and(|s| s.stage == HedgehogStage::Adult)
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(role) = self.kin_at(point) {
            return Some(match role {
                HedgehogRole::Resident => (150, 105, 65),
                HedgehogRole::Mate => (175, 135, 90),
                HedgehogRole::Hoglet => (225, 200, 160),
                HedgehogRole::Disperser => (195, 160, 115),
            });
        }
        if self.is_nest_site(point) || self.is_day_nest(point) {
            return Some((120, 95, 60));
        }
        if self.ground_kind_at(point).is_some() {
            return Some((140, 170, 110));
        }
        if self.fresh_sign_at(point) >= 5 {
            return Some((190, 175, 140));
        }
        if self.run_at(point) >= 6 {
            return Some((160, 140, 105));
        }
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                HedgehogStage::Adult => s.species.color(),
                HedgehogStage::Juvenile => (205, 185, 150),
                HedgehogStage::Hoglet => (225, 215, 190),
                HedgehogStage::Nest => (240, 235, 215),
            });
        }
        if self.rustle_at(point) >= HEDGEHOG_RUSTLE_MIN {
            return Some((215, 225, 235));
        }
        None
    }

    /// Web/screenshot wash: spine colour over an
    /// adult, leaf-litter where the ramble has passed.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if self.is_nest_site(point) {
            return Some(((120, 95, 60), 0.55));
        }
        if self.kin_at(point).is_some() {
            return Some(((150, 105, 65), 0.6));
        }
        let sign = self.fresh_sign_at(point);
        if sign >= 3 {
            return Some((
                (190, 175, 140),
                f32::from(sign) * 0.04,
            ));
        }
        let run = self.run_at(point);
        if run >= HEDGEHOG_RUN_MIN {
            return Some((
                (160, 140, 105),
                f32::from(run) * 0.035,
            ));
        }
        let scent = self.scent_at(point);
        if scent >= 4 {
            return Some((
                (175, 155, 115),
                f32::from(scent) * 0.03,
            ));
        }
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                HedgehogStage::Adult => (s.species.color(), 0.4),
                HedgehogStage::Juvenile => ((205, 185, 150), 0.28),
                HedgehogStage::Hoglet => ((225, 215, 190), 0.22),
                HedgehogStage::Nest => ((240, 235, 215), 0.2),
            });
        }
        let rustle = self.rustle_at(point);
        if rustle >= 3 {
            return Some((
                (215, 225, 235),
                f32::from(rustle).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.founded {
            return format!(
                "🦔 {} · {} adult · {} foraging [F7]",
                self.display_state(),
                self.adults,
                self.foraging,
            );
        }
        format!(
            "🦔 {} · fat {}% · catches {} · open {}/6 · {} adult · {} foraging [F7]",
            self.resident_state.tag(),
            self.fat,
            self.resident_catches,
            self.open_grounds,
            self.adults,
            self.foraging,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        let kept = self.curl_witnesses
            + self.anoint_witnesses
            + self.train_witnesses
            + self.sign_reads
            + self.run_follows
            + self.tours
            + self.ambles;
        match kept {
            0 => "Hedge Stranger",
            1..=2 => "Sign Reader",
            3..=5 => "Dusk Watcher",
            6..=9 => "Run Follower",
            _ => "Hedge Keeper",
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![
        format!(
            "🦔 Hedgehog: {} matured ({} witnessed), {} born, {} spined, {} litter(s), {} forage(s), {} step(s), {} snuffle(s), {} amble(s) +{} pts, {} curl(s) ({} curled), {} hibernation(s), {} rustle tick(s), peak {} adult / {} foraging — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.spined,
            self.litters,
            self.forages,
            self.steps,
            self.snuffles,
            self.ambles,
            self.amble_points,
            self.curls,
            self.curled_up,
            self.hibernations,
            self.rustle_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.rank(),
        ),
        format!(
            "   resident: {} — fat {}%, nest ({}, {}) day nest ({}, {}), open grounds {}/6, catches {} (slug {} beetle {} worm {} fruit {}), anointings {}, curl defences {}, wakes {}, emergences {}, courtships {}, trains {}, dispersals {}, shelters {}",
            self.resident_state.name(),
            self.fat,
            self.nest_site.x,
            self.nest_site.y,
            self.day_nest.x,
            self.day_nest.y,
            self.open_grounds,
            self.resident_catches,
            self.slug_catches,
            self.beetle_catches,
            self.worm_catches,
            self.fruit_catches,
            self.anointings,
            self.curl_defences,
            self.hibernation_wakes,
            self.emergences,
            self.courtships,
            self.hoglet_trains,
            self.dispersals,
            self.shelters,
        ),
        format!(
            "   verbs: curl witness {} +{} · anoint witness {} +{} · train witness {} +{} · sign reads {} +{} · run follows {} +{} · tours {} +{}",
            self.curl_witnesses,
            self.curl_points,
            self.anoint_witnesses,
            self.anoint_points,
            self.train_witnesses,
            self.train_points,
            self.sign_reads,
            self.sign_points,
            self.run_follows,
            self.run_points,
            self.tours,
            self.tour_points,
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the hedgehog
    /// fields if they are stale.
    pub fn ensure_hedgehog(&mut self) {
        self.ensure_snail();
        self.hedgehog.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the hedgehog marks (F7 / `!`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_hedgehog_view(&mut self) -> bool {
        self.ensure_hedgehog();
        let view = self.hedgehog.toggle_view();
        self.emit_audio(AudioEvent::Hedgehog {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Hedgehog,
            if view {
                format!(
                    "Hedgehog view on: resident {}, fat {}%, {} ground(s) open, {} adult(s) ({} foraging, {} curled), {} juvenile(s), {} hoglet(s), {} nest(s); witness the ball defence, the anointing, and the hoglet train, read fresh sign, follow worn runs, tour the grounds",
                    self.hedgehog.resident_state.name(),
                    self.hedgehog.fat,
                    self.hedgehog.open_grounds,
                    self.hedgehog.adults,
                    self.hedgehog.foraging,
                    self.hedgehog.curled_count,
                    self.hedgehog.juveniles,
                    self.hedgehog.hoglets,
                    self.hedgehog.nests,
                )
            } else {
                "Hedgehog view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Hedgehog: hedgerow marks {} (F7 toggles; resident snuffles six grounds, curls against fox/badger/owl, anoints at novel scents, hibernates in the leaf nest).",
                if view { "shown" } else { "curled" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    fn hedgehog_note(
        &mut self,
        moment: u8,
        detail: u8,
        narration: String,
    ) {
        self.emit_audio(AudioEvent::Hedgehog { moment, detail });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Hedgehog,
            narration,
        );
    }

    fn hedgehog_award(&mut self, points: u32, label: &str) {
        let head = self.snake.head();
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            format!("🦔 {label} +{points}"),
            crate::color::Color::Green,
        );
    }

    /// Hedgehog tick (see `hedgehog.rs`): the lifecycle
    /// and ramble over the final flora and water.
    /// Runs after dragonfly, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every hedgehog event narrated"
    )]
    pub fn update_hedgehog(&mut self) {
        if self.state != GameState::Playing
            || !HedgehogEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_hedgehog();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let worm = self.mole.worm_field.clone();
        // Foxes, badgers, and owls near the resident
        // or its nest curl it into a ball.
        let mut threats: Vec<Point> = self
            .fox
            .population
            .iter()
            .map(|fox| fox.pos)
            .collect();
        threats.extend(self.badger.clan.iter().map(|b| b.pos));
        threats.extend(
            self.owl.population.iter().map(|owl| owl.pos),
        );
        let fields = HedgehogFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
            worm: &worm,
        };
        let events = self.hedgehog.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.season,
            self.season.front,
            &threats,
            &fields,
        );
        // Worm-lawn catches draw down the moles'
        // real worm field.
        let dips: Vec<Point> =
            std::mem::take(&mut self.hedgehog.pending_worm_dip);
        for pos in dips {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.mole.worm_field.get_mut(idx) {
                *cell = cell.saturating_sub(1);
            }
        }
        // Slug catches relieve the flora: density
        // recovers a step where slugs were taken.
        let boosts: Vec<Point> =
            std::mem::take(&mut self.hedgehog.pending_flora_boost);
        for pos in boosts {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = (*cell + 1).min(9);
            }
        }
        // A fresh leaf-litter rustle under the head is
        // slick, easy going.
        if self.hedgehog.head_rustle >= HEDGEHOG_RUSTLE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                HedgehogEvent::Matured {
                    species,
                    witnessed,
                    points,
                } => {
                    if points > 0 {
                        self.score =
                            self.score.saturating_add(points);
                        self.director
                            .award(ScoreSource::Pickup, points);
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            format!("🦔 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        if witnessed {
                            format!(
                                "A {} grew into its spines beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew into its spines somewhere in the leaf litter",
                                species.name()
                            )
                        },
                    );
                },
                HedgehogEvent::Snuffle { foraging } => {
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦔 SNUFFLE".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "A snuffle of {foraging} hedgehogs forages the leaf litter; linger quietly near one to amble along"
                        ),
                    );
                },
                HedgehogEvent::Amble {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦔 AMBLE +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "You kept amble with the {}, +{points} points ({foraging} foraging, {total} amble(s) this run)",
                            species.name()
                        ),
                    );
                },
                HedgehogEvent::Curl { count } => {
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "Sprinting curled {count} hedgehog(s) into spiny balls; the ramble stops"
                        ),
                    );
                },
                HedgehogEvent::Hibernating { count } => {
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "{count} hedgehog(s) settle into hibernation as the frost takes the meadow"
                        ),
                    );
                },
                HedgehogEvent::Founded { grounds } => {
                    self.hedgehog_note(
                        6,
                        4,
                        format!(
                            "A hedgehog claimed a hedgerow: a leaf nest, a day nest, and {grounds} feeding grounds on its worn runs"
                        ),
                    );
                },
                HedgehogEvent::MateArrived => {
                    self.hedgehog_note(
                        6,
                        6,
                        "A mate arrived at the hedgerow for spring courtship".to_string(),
                    );
                },
                HedgehogEvent::Courtship { displays } => {
                    self.hedgehog_note(
                        4,
                        3,
                        format!(
                            "The hedgehogs circle each other at the nest, snorting ({displays} display(s))"
                        ),
                    );
                },
                HedgehogEvent::HogletTrain { hoglets } => {
                    self.hedgehog_note(
                        6,
                        8,
                        format!(
                            "{hoglets} hoglet(s) follow the resident in a train along the hedgerow"
                        ),
                    );
                },
                HedgehogEvent::Dispersed { dispersers } => {
                    self.hedgehog_note(
                        2,
                        5,
                        format!(
                            "{dispersers} young hedgehog(s) disperse from the hedgerow for autumn"
                        ),
                    );
                },
                HedgehogEvent::Emerged { fat } => {
                    self.hedgehog_note(
                        6,
                        10,
                        format!(
                            "The resident emerges lean from the leaf nest, fat {fat}% after winter"
                        ),
                    );
                },
                HedgehogEvent::HibernationWake { wakes } => {
                    self.hedgehog_note(
                        4,
                        6,
                        format!(
                            "Mild weather wakes the resident from hibernation to snuffle ({wakes} wake(s))"
                        ),
                    );
                },
                HedgehogEvent::Anointing { kind, total } => {
                    self.hedgehog_note(
                        4,
                        9,
                        format!(
                            "The resident self-anoints at the {}, frothing the novel scent onto its spines ({total} anointing(s))",
                            hedgehog_ground_name(kind)
                        ),
                    );
                },
                HedgehogEvent::CurlDefence { total } => {
                    self.hedgehog_note(
                        2,
                        9,
                        format!(
                            "The resident curls into a spiny ball against the threat ({total} defence(s))"
                        ),
                    );
                },
                HedgehogEvent::Sheltered { shelters } => {
                    self.hedgehog_note(
                        2,
                        3,
                        format!(
                            "The storm sends the resident into the leaf nest ({shelters} shelter(s))"
                        ),
                    );
                },
                HedgehogEvent::CurlWitness { points, total } => {
                    self.hedgehog_award(points, "BALL");
                    self.hedgehog_note(
                        5,
                        8,
                        format!(
                            "You witnessed the ball defence, +{points} points ({total} witness(es))"
                        ),
                    );
                },
                HedgehogEvent::AnointWitness { points, total } => {
                    self.hedgehog_award(points, "ANOINT");
                    self.hedgehog_note(
                        5,
                        10,
                        format!(
                            "You witnessed the self-anointing, +{points} points ({total} witness(es))"
                        ),
                    );
                },
                HedgehogEvent::TrainWitness { points, total } => {
                    self.hedgehog_award(points, "TRAIN");
                    self.hedgehog_note(
                        5,
                        12,
                        format!(
                            "You watched the hoglet train pass, +{points} points ({total} witness(es))"
                        ),
                    );
                },
                HedgehogEvent::SignRead { points, total } => {
                    self.hedgehog_award(points, "SIGN");
                    self.hedgehog_note(
                        5,
                        5,
                        format!(
                            "Fresh snuffle sign read, +{points} points ({total} read(s))"
                        ),
                    );
                },
                HedgehogEvent::RunFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.hedgehog_award(points, "RUN");
                    self.hedgehog_note(
                        5,
                        7,
                        format!(
                            "You followed a worn hedgerow run for {cells} cells, +{points} points ({total} follow(s))"
                        ),
                    );
                },
                HedgehogEvent::GroundTour { points, total } => {
                    self.hedgehog_award(points, "TOUR");
                    self.hedgehog_note(
                        5,
                        14,
                        format!(
                            "Every feeding ground toured in one outing, +{points} points ({total} tour(s))"
                        ),
                    );
                },
                HedgehogEvent::Born { .. }
                | HedgehogEvent::Caught { .. }
                | HedgehogEvent::Spined { .. } => {},
            }
        }
    }
}
