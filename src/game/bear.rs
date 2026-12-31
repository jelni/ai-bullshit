//! Bear Engine: the meadow finally has a
//! seasonal apex omnivore.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the board lines showed wolf,
//! lynx, otter, badger, and bat all resting
//! or dormant in daytime, trophic diversity
//! 15/16, flora 60%, water 15%, a beaver dam
//! building, and deer, rabbit, and fox all
//! present — but "bear" and hibernation
//! appeared in zero engine files. Nothing
//! fattens in autumn, sleeps through winter
//! in a den, emerges lean in spring with
//! cubs, or is the board's apex omnivore.
//! Every other predator is present in every
//! season; none has an absence the land
//! feels and a return it notices.
//!
//! The Bear Engine gives the land that arc:
//!
//! * **One resident, a den, rub trees.** A
//!   single adult founds a den on dry,
//!   covered, raised ground, claims a shaded
//!   daybed, rubs and claw-marks a ring of
//!   rub trees, and picks feeding grounds —
//!   berry patches where flora runs thick,
//!   fishing spots in the shallows, digging
//!   grounds where roots and grubs turn up —
//!   scored from flora, water, terrain, and
//!   the rabbit and deer engines' animals.
//!   Worn foraging paths connect them all.
//! * **Fat is the year.** A condition meter
//!   (0..=100) couples feeding to survival:
//!   spring emergence is lean, summer
//!   foraging rebuilds, autumn hyperphagia
//!   lengthens feeding bouts and packs fat
//!   on fast, and winter hibernation in the
//!   den drains it slowly while the bear is
//!   mostly absent — stirring on mild days,
//!   waking in alarm if disturbed, and
//!   emerging in spring with the cubs born
//!   in the dark. A bear that enters winter
//!   thin wakes hungry and forages in snow.
//! * **Apex, not invincible.** At a feeding
//!   ground the bear displaces smaller
//!   predators (a lone wolf, the lynx) by
//!   presence alone; a whole pack close by
//!   is the one thing it yields ground to.
//!   Storm and gale shelter the den; rain
//!   is fine foraging weather and holds
//!   rub-tree sign fresh.
//! * **The verbs are witness, read, follow,
//!   tour.** Quiet company in the watch ring
//!   witnesses the spring emergence, cub
//!   play at the den mouth, or a fishing
//!   catch; standing at fresh claw sign
//!   reads the rub tree; running the worn
//!   foraging paths pays by span; touring
//!   every rub tree in one outing completes
//!   the round. Sprinting at the den, flame
//!   there, or a predator near the cubs
//!   scatters the family in — and wakes a
//!   hibernating bear with alarm.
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

/// Ambush grounds where forage runs thick.
pub const BEAR_GROUNDS: u32 = 6;
/// Rub trees around the territory round.
pub const BEAR_RUB_TREES: u32 = 6;
/// Sprinting head distance that scatters cubs.
pub const BEAR_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-den distance that scatters.
pub const BEAR_PREDATOR_RADIUS: u32 = 3;
/// Rival distance that counts as at the food.
pub const BEAR_RIVAL_RADIUS: u32 = 4;
/// Rivals close by that make even a bear yield.
pub const BEAR_PACK_YIELD: u32 = 3;
/// Ticks the family stays in after a scatter.
pub const BEAR_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const BEAR_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const BEAR_WATCH_MIN: u32 = 4;
pub const BEAR_WATCH_MAX: u32 = 10;
/// Quiet ticks witnessing cub play takes.
pub const BEAR_PLAY_TICKS: u32 = 40;
/// Points witnessing cub play pays.
pub const BEAR_PLAY_POINTS: u32 = 10;
/// Quiet ticks witnessing the emergence takes.
pub const BEAR_EMERGENCE_TICKS: u32 = 30;
/// Points witnessing the emergence pays.
pub const BEAR_EMERGENCE_POINTS: u32 = 14;
/// Ticks the spring emergence window stays open.
pub const BEAR_EMERGENCE_WINDOW: u32 = 360;
/// Ticks a mid-winter stir lasts.
pub const BEAR_STIR_TICKS: u32 = 120;
/// Ticks between mid-winter stirs.
pub const BEAR_STIR_COOLDOWN: u32 = 300;
/// Fresh-sign ticks reading the news takes.
pub const BEAR_SIGN_TICKS: u32 = 25;
/// Points standing at a fresh sign pays.
pub const BEAR_SIGN_POINTS: u32 = 8;
/// Sign strength that counts as fresh.
pub const BEAR_SIGN_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const BEAR_WITNESS_COOLDOWN: u32 = 600;
/// Path wear that counts as a worn path.
pub const BEAR_PATH_MIN: u8 = 4;
/// Worn cells a followed path must span.
pub const BEAR_PATH_FOLLOW_MIN: u32 = 8;
/// Points completing the rub-tree tour pays.
pub const BEAR_TOUR_POINTS: u32 = 12;
/// Points witnessing a fishing catch pays.
pub const BEAR_FISHING_POINTS: u32 = 14;
/// How far from the den the round reaches.
pub const BEAR_TERRITORY_RADIUS: u32 = 22;
/// Hunger (0..=100) at which the bear must forage.
pub const BEAR_HUNGER_FORAGE: u32 = 35;
/// Hunger one feeding bout takes off.
pub const BEAR_HUNGER_FEED: u32 = 30;
/// Frost/snow thickness that counts as deep snow.
pub const BEAR_SNOW_MIN: u8 = 3;
/// Ticks settling at a ground before the strike.
pub const BEAR_SETTLE_TICKS: u32 = 24;
/// Ticks one feeding bout takes (autumn: longer).
pub const BEAR_FEED_TICKS: u32 = 50;
/// Ground kinds: berry patch, fishing spot, digging.
pub const BEAR_GROUND_BERRY: u8 = 0;
pub const BEAR_GROUND_FISHING: u8 = 1;
pub const BEAR_GROUND_DIGGING: u8 = 2;

/// What the family is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BearState {
    /// No den founded yet.
    #[default]
    Searching,
    /// Spring emergence at the den mouth.
    Emerging,
    /// Midday rest in the daybed.
    Resting,
    /// Walking the rub-tree round.
    Roaming,
    /// Ambling to a feeding ground.
    Foraging,
    /// Feeding at a berry or digging ground.
    Feeding,
    /// Fishing the shallows.
    Fishing,
    /// Cubs playing at the den mouth.
    Playing,
    /// The mate is visiting and courting.
    Courting,
    /// Padding home.
    Returning,
    /// Scattered in after an alarm.
    Scattered,
    /// Sheltering in the den from storm/gale.
    Sheltering,
    /// Asleep in the den through winter.
    Hibernating,
    /// Stirred awake mid-winter, at the den mouth.
    Stirring,
}

impl BearState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a den",
            Self::Emerging => "emerging from the den",
            Self::Resting => "resting in the daybed",
            Self::Roaming => "roaming the rub-tree round",
            Self::Foraging => "ambling to a feeding ground",
            Self::Feeding => "feeding at the ground",
            Self::Fishing => "fishing the shallows",
            Self::Playing => "cubs playing at the den",
            Self::Courting => "courting along the paths",
            Self::Returning => "padding home",
            Self::Scattered => "scattered into the den",
            Self::Sheltering => "sheltering from the storm",
            Self::Hibernating => "hibernating in the den",
            Self::Stirring => "stirred awake at the den mouth",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Emerging => "emerging",
            Self::Resting => "resting",
            Self::Roaming => "roaming",
            Self::Foraging => "foraging",
            Self::Feeding => "feeding",
            Self::Fishing => "fishing",
            Self::Playing => "playing",
            Self::Courting => "courting",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Sheltering => "sheltering",
            Self::Hibernating => "hibernating",
            Self::Stirring => "stirring",
        }
    }
}

/// A family member's place in it.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BearRole {
    /// The one resident adult; owns the round.
    #[default]
    Resident,
    /// The summer visitor; courts, then leaves.
    Mate,
    /// This year's cub, born in the den.
    Cub,
    /// Last year's young; dens one winter, then leaves.
    Yearling,
}

impl BearRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Mate => "mate",
            Self::Cub => "cub",
            Self::Yearling => "yearling",
        }
    }
}

/// What one bear is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BearMood {
    /// In or at the den.
    #[default]
    Home,
    /// Walking to the next rub tree.
    Roaming,
    /// Ambling to a feeding ground.
    Foraging,
    /// Settled at the ground, about to strike.
    Waiting,
    /// Eating at the feeding ground.
    Feeding,
    /// Cub play at the den mouth.
    Playing,
    /// Resting in the daybed.
    Resting,
    /// Padding home, or away for good.
    Returning,
}

/// One bear: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bear {
    pub role: BearRole,
    pub mood: BearMood,
    pub pos: Point,
    pub target: Point,
    /// Out of the den right now.
    pub out: bool,
    /// Ticks left waiting, feeding, or playing.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for Bear {
    fn default() -> Self {
        Self {
            role: BearRole::Resident,
            mood: BearMood::Home,
            pos: Point::default(),
            target: Point::default(),
            out: false,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one bear tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct BearFields<'a> {
    /// Flora density per cell (berry cover).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (raised dry ground).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost Engine).
    pub ice: &'a [u8],
    /// Water depth per cell (fishing shallows).
    pub depth: &'a [u8],
    /// Rabbit + deer animals per cell, from
    /// those engines' own populations.
    pub forage_animals: &'a [u8],
}

impl BearFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.forage_animals.get(idx).copied().unwrap_or(0),
        )
    }

    /// Forage density a cell offers the bear:
    /// berry flora, fishing shallows, digging
    /// ground, and the rabbits and deer that
    /// mark rich land; flame holds nothing and
    /// deep water is poor fishing.
    fn forage(&self, idx: usize) -> u32 {
        let (flora, flame, level, _ice, depth, animals) =
            self.at(idx);
        if flame > 0 {
            return 0;
        }
        let shallows = match depth {
            1 | 2 => 150,
            3 => 60,
            _ => 0,
        };
        u32::from(flora)
            + u32::from(level) * 4
            + u32::from(animals) * 70
            + shallows
    }

    /// What kind of feeding ground a cell is:
    /// shallows fish, thick flora berries,
    /// everything else is digging ground.
    fn ground_kind(&self, idx: usize) -> u8 {
        let (flora, _flame, _level, _ice, depth, _a) =
            self.at(idx);
        if (1..=2).contains(&depth) {
            BEAR_GROUND_FISHING
        } else if flora >= 100 {
            BEAR_GROUND_BERRY
        } else {
            BEAR_GROUND_DIGGING
        }
    }
}

/// Whether the bear walks in this weather:
/// storm and gale send it into the den;
/// rain is fine foraging weather.
#[must_use]
pub const fn bear_comes_out(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Whether claw sign stays fresh: fog, rain,
/// and snowfall hold the scent on the bark.
#[must_use]
pub const fn bear_sign_holds(front: Front) -> bool {
    matches!(front, Front::Fog | Front::Rain | Front::Snowfall)
}

/// Cells the bear covers in one tick.
///
/// A bear is never hurried, and deep snow
/// slows it to a wallow — the opposite of
/// the lynx's snowshoe paws. (Movement code
/// halves the pace on deep snow; this is
/// the base pace.)
#[must_use]
pub const fn bear_snow_speed(ice: u8, front: Front) -> u32 {
    let _ = (ice, front);
    1
}

/// Fat one feeding bout packs on, by season:
/// spring rebuilds slowly, summer steadily,
/// autumn hyperphagia fast. Winter feeding
/// (a lean wake) barely holds condition.
#[must_use]
pub const fn bear_fat_gain(season: Season) -> u32 {
    match season {
        Season::Spring => 3,
        Season::Summer => 4,
        Season::Autumn => 8,
        Season::Winter => 1,
    }
}

/// Ticks one feeding bout lasts: autumn
/// hyperphagia lengthens every bout.
#[must_use]
pub const fn bear_feed_ticks(season: Season) -> u32 {
    match season {
        Season::Autumn => BEAR_FEED_TICKS + 20,
        _ => BEAR_FEED_TICKS,
    }
}

/// Fat the bear carries into a season it is
/// founded in: lean at spring emergence,
/// loaded by winter denning.
#[must_use]
pub const fn bear_starting_fat(season: Season) -> u32 {
    match season {
        Season::Spring => 25,
        Season::Summer => 45,
        Season::Autumn => 60,
        Season::Winter => 85,
    }
}

/// Whether the weather is mild enough for a
/// mid-winter stir at the den mouth.
#[must_use]
pub const fn bear_mild(front: Front) -> bool {
    matches!(front, Front::Clear | Front::Bloom | Front::Fog)
}

/// Points for running a worn foraging path:
/// span, plus deepest wear trusted, capped so
/// one path cannot outpay a level.
#[must_use]
pub const fn bear_path_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Family shape for a seed and season.
///
/// The resident always, a visiting mate in
/// summer, cubs of the year from spring
/// emergence through summer, and yearlings
/// from autumn through their last winter
/// in the den.
#[must_use]
pub const fn bear_family(
    seed: u64,
    season: Season,
) -> (u8, u8, u8, u8) {
    let resident = 1;
    let mate = match season {
        Season::Summer => 1,
        _ => 0,
    };
    let cubs = match season {
        Season::Spring | Season::Summer => {
            1 + (hash(seed, 37) % 3) as u8
        },
        _ => 0,
    };
    let yearlings = match season {
        Season::Autumn | Season::Winter => {
            1 + (hash(seed, 41) % 2) as u8
        },
        _ => 0,
    };
    (resident, mate, cubs, yearlings)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the bear's
/// only dice: same ground, same den.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the bear engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BearEvent {
    /// The resident founded its den and round.
    Founded {
        mate: u8,
        cubs: u8,
        yearlings: u8,
    },
    /// An outing from the den began.
    Outing { out: u32 },
    /// The resident completed the rub-tree round.
    RoundsComplete { rounds: u32 },
    /// A strike landed at a feeding ground
    /// (`kind` is a `BEAR_GROUND_*` value).
    Catch { catches: u32, patch: u32, kind: u8 },
    /// Quiet company witnessed a fishing catch.
    FishingWitness { points: u32, total: u32 },
    /// A feeding bout finished; fat moved.
    Fed { feedings: u32, left: u32, fat: u32 },
    /// Quiet company witnessed the emergence.
    EmergenceWitness { points: u32, total: u32 },
    /// Spring: the family emerged from the den.
    Emerged { cubs: u32, fat: u32 },
    /// Winter: the family settled to sleep.
    HibernationBegan { fat: u32 },
    /// A mild mid-winter stir at the den mouth.
    Stirred { stirs: u32, fat: u32 },
    /// Smaller predators displaced at the food.
    Displaced { displacements: u32 },
    /// The mate arrived for the summer visit.
    MateVisit { courtships: u32 },
    /// The pair courted along the round.
    Courtship { courtships: u32 },
    /// Cubs emerged from the den with mother.
    CubsEmerged { cubs: u32 },
    /// Quiet company witnessed cub play.
    PlayWitness { points: u32, total: u32 },
    /// A young bear dispersed off the board.
    Dispersed { dispersals: u32 },
    /// The family scattered into the den
    /// (`woke` = a hibernating bear disturbed).
    Alarm { alarms: u32, woke: bool },
    /// A whole pack close by; the bear yielded.
    YieldedToPack { yields: u32 },
    /// Standing at fresh claw sign, read.
    SignRead { points: u32, total: u32 },
    /// A worn foraging path run and paid.
    PathRun {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// Every rub tree toured in one outing.
    RubTour { points: u32, total: u32 },
    /// The bear ambled home to rest.
    Returned { outings: u32 },
}

/// The family's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/outing/tour/court latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BearEngine {
    /// Bear marks visible (`7` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the den has been founded.
    pub founded: bool,
    /// The den cell, dry and raised.
    pub den: Point,
    /// Shaded daybed for midday rest.
    pub daybed: Point,
    /// Feeding grounds, forage-rich cells.
    pub grounds: Vec<Point>,
    /// Kind of each ground (`BEAR_GROUND_*`).
    pub ground_kinds: Vec<u8>,
    /// Rub trees on the territory round.
    pub rub_trees: Vec<Point>,
    /// The family itself.
    pub family: Vec<Bear>,
    /// Foraging-path wear 0..=9 per cell.
    pub paths: Vec<u8>,
    /// Claw-sign freshness 0..=9 per cell.
    pub sign: Vec<u8>,
    /// Forage density 0..=255 per cell.
    pub forage: Vec<u8>,
    /// Paw tracks in mud/snow 0..=9 per cell.
    pub tracks: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The family's state as of the last tick.
    pub state: BearState,
    /// Bears out of the den as of the last tick.
    pub out: u32,
    /// Resident hunger 0..=100; drives foraging.
    pub hunger: u32,
    /// Resident fat/condition 0..=100: packed
    /// on by feeding, drained by hibernation.
    pub fat: u32,
    /// Feeding patch: where it lies, its kind,
    /// and how many bouts remain in it.
    pub patch_pos: Point,
    pub patch_amount: u32,
    pub patch_kind: u8,
    /// Season as of the last tick.
    pub season: Season,
    /// Ticks left in the spring emergence window.
    pub emergence_window: u32,
    /// Ticks left in a mid-winter stir / wake.
    pub stir_ticks: u32,
    pub stir_cooldown: u32,
    /// Next rub tree on the round schedule.
    pub round_index: u32,
    /// Rub trees visited this outing (resident).
    pub trees_visited: u32,
    /// Whether weather is holding sign scent.
    pub sign_holds: bool,
    /// Whether the resident is on deep snow.
    pub in_snow: bool,
    /// Ticks the family stays in after a scatter.
    pub hide_ticks: u32,
    /// Sign freshness on the head last tick.
    pub head_sign: u8,
    /// Quiet cub-play ticks kept in the ring.
    pub play_ticks: u32,
    /// Quiet emergence ticks kept in the ring.
    pub emergence_ticks_kept: u32,
    /// Fresh-sign ticks kept standing.
    pub sign_ticks: u32,
    /// Worn cells spanned by the current path
    /// running, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Rub trees visited this outing, bitmask.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub rounds: u32,
    pub rubs: u64,
    pub forage_trips: u64,
    pub strikes: u64,
    pub snow_strikes: u64,
    pub catches: u64,
    pub misses: u64,
    pub feedings: u64,
    pub cub_feedings: u64,
    pub displacements: u32,
    pub cub_plays: u64,
    pub courtships: u32,
    pub mate_visits: u32,
    pub litters: u32,
    pub dispersals: u32,
    pub pack_yields: u32,
    pub driven_off: u32,
    pub alarms: u32,
    pub fishing_catches: u64,
    pub berry_bouts: u64,
    pub digging_bouts: u64,
    pub emergences: u32,
    pub hibernations: u32,
    pub stirs: u32,
    pub wake_alarms: u32,
    pub fat_peak: u32,
    pub emergence_fat: u32,
    pub hibernation_ticks: u64,
    pub fishing_witnesses: u32,
    pub fishing_points: u32,
    pub play_witnesses: u32,
    pub play_points: u32,
    pub emergence_witnesses: u32,
    pub emergence_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub path_runs: u32,
    pub path_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_out: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    outing_latched: bool,
    court_ticks: u32,
    court_latched: bool,
    play_cooldown: u32,
    emergence_cooldown: u32,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    displace_cooldown: u32,
    rival_cooldown: u32,
}

impl Default for BearEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            den: Point::default(),
            daybed: Point::default(),
            grounds: Vec::new(),
            ground_kinds: Vec::new(),
            rub_trees: Vec::new(),
            family: Vec::new(),
            paths: Vec::new(),
            sign: Vec::new(),
            forage: Vec::new(),
            tracks: Vec::new(),
            generated: false,
            head: Point::default(),
            state: BearState::Searching,
            out: 0,
            hunger: 55,
            fat: 45,
            patch_pos: Point::default(),
            patch_amount: 0,
            patch_kind: BEAR_GROUND_BERRY,
            season: Season::Spring,
            emergence_window: 0,
            stir_ticks: 0,
            stir_cooldown: BEAR_STIR_COOLDOWN,
            round_index: 0,
            trees_visited: 0,
            sign_holds: false,
            in_snow: false,
            hide_ticks: 0,
            head_sign: 0,
            play_ticks: 0,
            emergence_ticks_kept: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            outings: 0,
            rounds: 0,
            rubs: 0,
            forage_trips: 0,
            strikes: 0,
            snow_strikes: 0,
            catches: 0,
            misses: 0,
            feedings: 0,
            cub_feedings: 0,
            displacements: 0,
            cub_plays: 0,
            courtships: 0,
            mate_visits: 0,
            litters: 0,
            dispersals: 0,
            pack_yields: 0,
            driven_off: 0,
            alarms: 0,
            fishing_catches: 0,
            berry_bouts: 0,
            digging_bouts: 0,
            emergences: 0,
            hibernations: 0,
            stirs: 0,
            wake_alarms: 0,
            fat_peak: 0,
            emergence_fat: 0,
            hibernation_ticks: 0,
            fishing_witnesses: 0,
            fishing_points: 0,
            play_witnesses: 0,
            play_points: 0,
            emergence_witnesses: 0,
            emergence_points: 0,
            sign_reads: 0,
            sign_points: 0,
            path_runs: 0,
            path_points: 0,
            tours: 0,
            tour_points: 0,
            peak_out: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            outing_latched: false,
            court_ticks: 0,
            court_latched: false,
            play_cooldown: 0,
            emergence_cooldown: 0,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            displace_cooldown: 0,
            rival_cooldown: 0,
        }
    }
}

impl BearEngine {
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
            && self.paths.len() == self.cells()
            && !self.paths.is_empty()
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
        self.paths = vec![0; cells];
        self.sign = vec![0; cells];
        self.forage = vec![0; cells];
        self.tracks = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.paths.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn path_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.paths.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn sign_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.sign.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn forage_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.forage.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn tracks_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.tracks.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_den(&self, point: Point) -> bool {
        self.founded
            && point.x == self.den.x
            && point.y == self.den.y
    }

    #[must_use]
    pub const fn is_daybed(&self, point: Point) -> bool {
        self.founded
            && point.x == self.daybed.x
            && point.y == self.daybed.y
    }

    #[must_use]
    pub fn is_ground(&self, point: Point) -> bool {
        self.grounds.contains(&point)
    }

    #[must_use]
    pub fn is_rub_tree(&self, point: Point) -> bool {
        self.rub_trees.contains(&point)
    }

    /// Whether a feeding patch still lies here.
    #[must_use]
    pub const fn is_patch(&self, point: Point) -> bool {
        self.patch_amount > 0
            && point.x == self.patch_pos.x
            && point.y == self.patch_pos.y
    }

    /// Kind of the feeding ground on a cell.
    #[must_use]
    pub fn ground_kind_at(&self, point: Point) -> Option<u8> {
        self.grounds
            .iter()
            .position(|&ground| ground == point)
            .and_then(|i| self.ground_kinds.get(i).copied())
    }

    /// How many grounds of one kind were founded.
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

    /// Whether the bear is asleep for winter.
    #[must_use]
    pub const fn is_hibernating(&self) -> bool {
        matches!(self.state, BearState::Hibernating)
    }

    /// The resident's cell, out or in.
    #[must_use]
    pub fn resident_pos(&self) -> Point {
        self.family
            .iter()
            .find(|bear| bear.role == BearRole::Resident)
            .map_or(self.den, |bear| bear.pos)
    }

    /// Whether the resident is out right now.
    #[must_use]
    pub fn resident_out(&self) -> bool {
        self.family
            .iter()
            .any(|bear| bear.role == BearRole::Resident && bear.out)
    }

    /// The bear on a cell, if any is out there.
    #[must_use]
    pub fn bear_at(&self, point: Point) -> Option<BearRole> {
        self.family
            .iter()
            .find(|bear| bear.out && bear.pos == point)
            .map(|bear| bear.role)
    }

    /// Resident / mate / cubs / yearlings.
    #[must_use]
    pub fn family_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0, 0, 0, 0);
        for bear in &self.family {
            match bear.role {
                BearRole::Resident => counts.0 += 1,
                BearRole::Mate => counts.1 += 1,
                BearRole::Cub => counts.2 += 1,
                BearRole::Yearling => counts.3 += 1,
            }
        }
        counts
    }

    /// Worn foraging-path cells across the board.
    #[must_use]
    pub fn path_cells(&self) -> u32 {
        u32::try_from(
            self.paths
                .iter()
                .filter(|&&wear| wear >= BEAR_PATH_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells currently fresh with sign scent.
    #[must_use]
    pub fn sign_cells(&self) -> u32 {
        u32::try_from(
            self.sign
                .iter()
                .filter(|&&fresh| fresh >= BEAR_SIGN_FRESH)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage path wear directly (tests, staged
    /// playtests, screenshot).
    pub fn set_path(&mut self, point: Point, wear: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.paths.get_mut(idx)
        {
            *cell = wear.min(9);
        }
    }

    /// Stage sign freshness directly (tests).
    pub fn set_sign(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.sign.get_mut(idx)
        {
            *cell = fresh.min(9);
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

    /// Found the den on the best dry, covered,
    /// raised ground: flora cover, no flame,
    /// no water in the bedding, forage within
    /// reach. The daybed is shaded cover
    /// nearby, grounds go where berries,
    /// shallows, and digging run richest, rub
    /// trees ring the territory already fresh
    /// with claw sign, and generations of
    /// worn foraging paths connect them all.
    /// Best-site fallback keeps any board
    /// habitable, meadow or no meadow.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: den, daybed, grounds, rub_trees, paths, forage, family"
    )]
    fn found(&mut self, season: Season, fields: BearFields<'_>) {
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
            let (flora, flame, level, _ice, depth, _animals) =
                fields.at(idx);
            let cover = if flora >= 80 { 40 } else { 0 };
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
            // Dry, covered, raised: level and
            // flora cover weigh most; water in
            // the den is the one true failure.
            let score = i64::from(flora)
                + cover
                + i64::from(level) * 14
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
        self.den = self.point_at(best_idx);
        self.founded = true;
        self.prev_season = Some(season);
        // Forage field from the land itself.
        for idx in 0..cells.min(self.forage.len()) {
            let forage = fields.forage(idx);
            self.forage[idx] =
                u8::try_from(forage.min(255)).unwrap_or(255);
        }
        // Daybed: shaded, covered, dry ground
        // within reach of the den.
        let mut daybed = self.clamp_interior(
            i32::from(self.den.x) + 3,
            i32::from(self.den.y) - 2,
        );
        let mut daybed_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || manhattan(point, self.den) < 3
                || manhattan(point, self.den) > 10
            {
                continue;
            }
            let (flora, flame, level, _ice, depth, _a) =
                fields.at(idx);
            if flame > 0 || depth >= 2 {
                continue;
            }
            let score = i64::from(flora)
                + i64::from(level) * 8
                - i64::from(manhattan(point, self.den)) * 3
                + i64::try_from(hash(self.seed, idx) % 11)
                    .unwrap_or(0);
            if score > daybed_score {
                daybed_score = score;
                daybed = point;
            }
        }
        self.daybed = daybed;
        // Grounds: richest forage — berry flora,
        // fishing shallows, digging ground —
        // spread apart inside the territory
        // reach; a ring around the den on a
        // bare board.
        let mut ranked: Vec<(i64, Point)> = Vec::new();
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || manhattan(point, self.den) < 4
                || manhattan(point, self.den)
                    > BEAR_TERRITORY_RADIUS
            {
                continue;
            }
            let (_flora, flame, _level, _ice, depth, _a) =
                fields.at(idx);
            if flame > 0 || depth > 3 {
                continue;
            }
            let score = i64::from(fields.forage(idx))
                - i64::from(manhattan(point, self.den)) * 2
                + i64::try_from(hash(self.seed, idx) % 23)
                    .unwrap_or(0);
            ranked.push((score, point));
        }
        ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        // Variety first: at most three grounds of
        // one kind, so a wet board still gets
        // berry and digging grounds beside its
        // fishing spots; a second pass fills any
        // remainder on a one-kind board.
        for pass in 0..2 {
            for &(_score, point) in &ranked {
                if self.grounds.len() >= BEAR_GROUNDS as usize {
                    break;
                }
                if pass == 0 {
                    let kind = self.index(point).map_or(
                        BEAR_GROUND_DIGGING,
                        |idx| fields.ground_kind(idx),
                    );
                    let same = self
                        .grounds
                        .iter()
                        .filter(|&&ground| {
                            self.index(ground).is_some_and(
                                |idx| {
                                    fields.ground_kind(idx)
                                        == kind
                                },
                            )
                        })
                        .count();
                    if same >= 3 {
                        continue;
                    }
                }
                if self
                    .grounds
                    .iter()
                    .all(|&ground| {
                        manhattan(ground, point) >= 5
                    })
                {
                    self.grounds.push(point);
                }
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
        ];
        for &(dx, dy) in &ring {
            if self.grounds.len() >= BEAR_GROUNDS as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.den.x) + dx,
                i32::from(self.den.y) + dy,
            );
            if !self.grounds.contains(&spot) {
                self.grounds.push(spot);
            }
        }
        // Kinds from the land itself; if the
        // board has shallows but no fishing
        // spot made the cut, the richest
        // shallow replaces the last ground —
        // a bear with water nearby fishes.
        self.ground_kinds = self
            .grounds
            .iter()
            .map(|&ground| {
                self.index(ground)
                    .map_or(BEAR_GROUND_DIGGING, |idx| {
                        fields.ground_kind(idx)
                    })
            })
            .collect();
        if !self
            .ground_kinds
            .contains(&BEAR_GROUND_FISHING)
            && let Some(&(_score, shallow)) = ranked
                .iter()
                .find(|&&(_score, point)| {
                    self.index(point).is_some_and(|idx| {
                        fields.ground_kind(idx)
                            == BEAR_GROUND_FISHING
                    })
                })
            && !self.grounds.contains(&shallow)
            && let Some(last) = self.grounds.last_mut()
        {
            *last = shallow;
            if let Some(kind) = self.ground_kinds.last_mut() {
                *kind = BEAR_GROUND_FISHING;
            }
        }
        // Rub trees: the round itself, fresh
        // claw sign from the first day.
        for &(dx, dy) in &ring {
            if self.rub_trees.len() >= BEAR_RUB_TREES as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.den.x) + dx * 3 / 2,
                i32::from(self.den.y) + dy * 3 / 2,
            );
            if !self.rub_trees.contains(&spot) {
                self.rub_trees.push(spot);
            }
        }
        // Generations-old foraging paths wear
        // faintly tree to tree, den to daybed,
        // and den to grounds; claw sign is
        // already fresh on the ring.
        let rub_trees = self.rub_trees.clone();
        for pair in rub_trees.windows(2) {
            self.wear_line(pair[0], pair[1], BEAR_PATH_MIN);
        }
        if rub_trees.len() > 2 {
            self.wear_line(
                *rub_trees.last().unwrap_or(&self.den),
                rub_trees[0],
                BEAR_PATH_MIN,
            );
        }
        self.wear_line(self.den, self.daybed, BEAR_PATH_MIN);
        let grounds = self.grounds.clone();
        for ground in grounds {
            self.wear_line(self.den, ground, BEAR_PATH_MIN);
        }
        for rub_tree in &rub_trees {
            self.paint_sign(*rub_tree, 9);
        }
        self.paint_sign(self.den, 7);
        self.paint_sign(self.daybed, 7);
        let (resident, mate, cubs, yearlings) =
            bear_family(self.seed, season);
        let mut roles = Vec::new();
        roles.extend(std::iter::repeat_n(
            BearRole::Resident,
            usize::from(resident),
        ));
        roles.extend(std::iter::repeat_n(
            BearRole::Mate,
            usize::from(mate),
        ));
        roles.extend(std::iter::repeat_n(
            BearRole::Cub,
            usize::from(cubs),
        ));
        roles.extend(std::iter::repeat_n(
            BearRole::Yearling,
            usize::from(yearlings),
        ));
        self.family = roles
            .into_iter()
            .map(|role| Bear {
                role,
                mood: BearMood::Home,
                pos: self.den,
                target: self.den,
                out: false,
                busy_ticks: 0,
                picks: 0,
            })
            .collect();
        if mate > 0 {
            self.mate_visits = self.mate_visits.saturating_add(1);
        }
        if cubs > 0 {
            self.litters = self.litters.saturating_add(1);
        }
        // The year's starting condition: lean
        // at emergence, loaded at denning. A
        // spring founding is mid-emergence; a
        // winter founding is already asleep.
        self.season = season;
        self.fat = bear_starting_fat(season);
        self.fat_peak = self.fat;
        self.hunger = match season {
            Season::Spring => 80,
            Season::Autumn => 70,
            _ => 55,
        };
        if season == Season::Spring {
            self.emergence_window = BEAR_EMERGENCE_WINDOW;
            self.emergences = 1;
            self.emergence_fat = self.fat;
        }
        if season == Season::Winter {
            self.hibernations = 1;
            self.state = BearState::Hibernating;
        }
    }

    /// Wear a straight-ish foraging path between
    /// two cells up to at least `wear`.
    fn wear_line(&mut self, from: Point, to: Point, wear: u8) {
        let mut pos = from;
        for _ in 0..256 {
            if let Some(idx) = self.index(pos)
                && let Some(cell) = self.paths.get_mut(idx)
            {
                *cell = (*cell).max(wear.min(9));
            }
            if pos == to {
                break;
            }
            if pos.x != to.x
                && (pos.y == to.y || (pos.x + pos.y).is_multiple_of(2))
            {
                pos.x = if to.x > pos.x {
                    pos.x + 1
                } else {
                    pos.x - 1
                };
            } else if pos.y != to.y {
                pos.y = if to.y > pos.y {
                    pos.y + 1
                } else {
                    pos.y - 1
                };
            }
        }
    }

    /// Paint claw sign: fresh on the tree
    /// itself, weaker on the ring it drifts over.
    fn paint_sign(&mut self, center: Point, strength: u8) {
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
                && let Some(sign) = self.sign.get_mut(idx)
            {
                *sign = (*sign).max(level);
            }
        }
    }

    /// Pick a feeding ground: richest forage,
    /// rotating by picks, with a seasonal
    /// appetite (spring digging, summer
    /// fishing, autumn berries and fish for
    /// fat). A lone rival never closes a
    /// ground — the bear displaces it — but
    /// a whole pack standing there does.
    fn pick_ground(
        &self,
        bear: &Bear,
        season: Season,
        rivals: &[Point],
        fields: BearFields<'_>,
    ) -> Point {
        if self.grounds.is_empty() {
            return self.den;
        }
        let mut best = self.grounds[0];
        let mut best_score = i64::MIN;
        for (i, &ground) in self.grounds.iter().enumerate() {
            let forage = i64::from(self.forage_at(ground));
            let rotation = if usize::try_from(bear.picks)
                .unwrap_or(0)
                % self.grounds.len()
                == i
            {
                40
            } else {
                0
            };
            let flame = self
                .index(ground)
                .map_or(0, |idx| fields.at(idx).1);
            if flame > 0 {
                continue;
            }
            let pack_near = rivals
                .iter()
                .filter(|&&rival| {
                    manhattan(rival, ground) <= 8
                })
                .count()
                >= BEAR_PACK_YIELD as usize;
            let kind = self
                .ground_kinds
                .get(i)
                .copied()
                .unwrap_or(BEAR_GROUND_DIGGING);
            let appetite = match (season, kind) {
                (Season::Spring, BEAR_GROUND_DIGGING)
                | (Season::Summer, BEAR_GROUND_FISHING) => 50,
                (Season::Autumn, BEAR_GROUND_BERRY) => 60,
                (Season::Autumn, BEAR_GROUND_FISHING) => 40,
                _ => 0,
            };
            let score = forage + rotation + appetite
                - i64::from(manhattan(ground, bear.pos)) * 2
                - if pack_near { 500 } else { 0 }
                + i64::try_from(
                    hash(
                        self.seed
                            ^ u64::from(bear.picks).wrapping_mul(131),
                        i,
                    ) % 13,
                )
                .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = ground;
            }
        }
        best
    }

    /// Move one family member toward its
    /// target, wearing the paths and leaving
    /// paw tracks in mud and snow. Arrival.
    fn pad_toward(
        &mut self,
        i: usize,
        steps: u32,
        front: Front,
        fields: BearFields<'_>,
    ) -> bool {
        for _ in 0..steps {
            let pos = self.family[i].pos;
            let target = self.family[i].target;
            if pos == target {
                return true;
            }
            let next = step_toward(pos, target);
            self.family[i].pos = next;
            if let Some(idx) = self.index(next) {
                if let Some(cell) = self.paths.get_mut(idx)
                    && (*cell > 0 || self.ticks.is_multiple_of(4))
                {
                    *cell = cell.saturating_add(1).min(9);
                }
                let ice = fields.at(idx).3;
                if (ice >= BEAR_SNOW_MIN
                    || matches!(
                        front,
                        Front::Snowfall
                            | Front::Frost
                            | Front::Rain
                    ))
                    && let Some(track) = self.tracks.get_mut(idx)
                {
                    *track = track.saturating_add(3).min(9);
                }
            }
            if self.is_rub_tree(next) {
                self.paint_sign(next, 9);
            }
        }
        self.family[i].pos == self.family[i].target
    }

    /// Seasonal family turns, the year's arc:
    /// spring emergence (yearlings leave, new
    /// cubs come out of the den lean), summer
    /// mate and courtship, autumn cubs become
    /// yearlings and hyperphagia begins, and
    /// winter the family dens and sleeps on
    /// the fat autumn bought.
    #[expect(
        clippy::too_many_lines,
        reason = "one turn: emergence, mate, yearlings, denning"
    )]
    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<BearEvent>,
    ) {
        self.season = season;
        match season {
            Season::Spring => {
                // Yearlings disperse; the new cubs,
                // born in the winter dark, emerge.
                let leaving = self.family_counts().3;
                self.dispersals =
                    self.dispersals.saturating_add(leaving);
                self.family.retain(|bear| {
                    bear.role == BearRole::Resident
                });
                let cubs =
                    1 + (hash(self.seed, 37) % 3) as u32;
                for _ in 0..cubs {
                    self.family.push(Bear {
                        role: BearRole::Cub,
                        mood: BearMood::Home,
                        pos: self.den,
                        target: self.den,
                        out: false,
                        busy_ticks: 0,
                        picks: 0,
                    });
                }
                self.litters = self.litters.saturating_add(1);
                self.emergences =
                    self.emergences.saturating_add(1);
                self.emergence_window = BEAR_EMERGENCE_WINDOW;
                self.emergence_fat = self.fat;
                self.hunger = self.hunger.max(80);
                self.stir_ticks = 0;
                if leaving > 0 {
                    events.push(BearEvent::Dispersed {
                        dispersals: self.dispersals,
                    });
                }
                events.push(BearEvent::CubsEmerged { cubs });
                events.push(BearEvent::Emerged {
                    cubs,
                    fat: self.fat,
                });
            },
            Season::Summer => {
                // The mate arrives to court; cubs
                // of the year stay at the den.
                self.family.retain(|bear| {
                    bear.role != BearRole::Yearling
                });
                if self.family_counts().2 == 0 {
                    let cubs =
                        1 + (hash(self.seed, 37) % 3) as u32;
                    for _ in 0..cubs {
                        self.family.push(Bear {
                            role: BearRole::Cub,
                            mood: BearMood::Home,
                            pos: self.den,
                            target: self.den,
                            out: false,
                            busy_ticks: 0,
                            picks: 0,
                        });
                    }
                    self.litters =
                        self.litters.saturating_add(1);
                    events.push(BearEvent::CubsEmerged {
                        cubs,
                    });
                }
                if self.family_counts().1 == 0 {
                    self.family.push(Bear {
                        role: BearRole::Mate,
                        mood: BearMood::Home,
                        pos: self.den,
                        target: self.den,
                        out: false,
                        busy_ticks: 0,
                        picks: 0,
                    });
                    self.mate_visits =
                        self.mate_visits.saturating_add(1);
                    self.court_latched = false;
                    events.push(BearEvent::MateVisit {
                        courtships: self.courtships,
                    });
                }
            },
            Season::Autumn => {
                // Mate gone; cubs are yearlings
                // now and will den one last winter.
                // Hyperphagia: hunger rides high.
                self.family
                    .retain(|bear| bear.role != BearRole::Mate);
                let mut young = 0u32;
                for bear in &mut self.family {
                    if bear.role == BearRole::Cub {
                        bear.role = BearRole::Yearling;
                        young += 1;
                    }
                }
                if young == 0 && self.family_counts().3 == 0 {
                    let yearlings =
                        1 + (hash(self.seed, 41) % 2) as u32;
                    for _ in 0..yearlings {
                        self.family.push(Bear {
                            role: BearRole::Yearling,
                            mood: BearMood::Home,
                            pos: self.den,
                            target: self.den,
                            out: false,
                            busy_ticks: 0,
                            picks: 0,
                        });
                    }
                }
                self.hunger = self.hunger.max(70);
            },
            Season::Winter => {
                // Denning: everyone home, asleep on
                // autumn's fat. The board loses its
                // apex until spring.
                self.family
                    .retain(|bear| bear.role != BearRole::Mate);
                if self.family_counts().3 == 0
                    && self.family_counts().2 == 0
                {
                    let yearlings =
                        1 + (hash(self.seed, 41) % 2) as u32;
                    for _ in 0..yearlings {
                        self.family.push(Bear {
                            role: BearRole::Yearling,
                            mood: BearMood::Home,
                            pos: self.den,
                            target: self.den,
                            out: false,
                            busy_ticks: 0,
                            picks: 0,
                        });
                    }
                }
                for bear in &mut self.family {
                    bear.out = false;
                    bear.mood = BearMood::Home;
                    bear.pos = self.den;
                    bear.target = self.den;
                    bear.busy_ticks = 0;
                }
                self.hibernations =
                    self.hibernations.saturating_add(1);
                self.stir_cooldown = BEAR_STIR_COOLDOWN;
                self.stir_ticks = 0;
                self.state = BearState::Hibernating;
                events.push(BearEvent::HibernationBegan {
                    fat: self.fat,
                });
            },
        }
    }

    /// One tick of the family: found the den,
    /// emerge in spring, forage and fish
    /// through summer, fatten in autumn,
    /// sleep through winter, and advance
    /// the verbs. `predators` threaten cubs
    /// at the den; `rivals` (wolves, lynx)
    /// contest feeding grounds.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: family, patch, verbs"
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
        rivals: &[Point],
        fields: BearFields<'_>,
    ) -> Vec<BearEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.paths.len() != cells {
            self.paths = vec![0; cells];
            self.sign = vec![0; cells];
            self.forage = vec![0; cells];
            self.tracks = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.play_cooldown = self.play_cooldown.saturating_sub(1);
        self.emergence_cooldown = self.emergence_cooldown.saturating_sub(1);
        self.sign_cooldown =
            self.sign_cooldown.saturating_sub(1);
        self.alarm_cooldown = self.alarm_cooldown.saturating_sub(1);
        self.displace_cooldown = self.displace_cooldown.saturating_sub(1);
        self.rival_cooldown = self.rival_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        self.emergence_window =
            self.emergence_window.saturating_sub(1);
        self.stir_cooldown = self.stir_cooldown.saturating_sub(1);
        self.stir_ticks = self.stir_ticks.saturating_sub(1);
        let _ = front_intensity;
        // Hunger climbs while awake (faster in
        // autumn hyperphagia); feeding bouts
        // bring it down and pack fat on. In
        // hibernation fat drains instead: one
        // point per 12 ticks, so a loaded bear
        // (85) emerges lean (~25) after a
        // 720-tick winter, and a thin bear
        // wakes hungry before spring.
        if season == Season::Winter && self.founded {
            self.hibernation_ticks =
                self.hibernation_ticks.saturating_add(1);
            if self.ticks.is_multiple_of(12) {
                self.fat = self.fat.saturating_sub(1);
            }
        } else if self.ticks.is_multiple_of(
            if season == Season::Autumn { 12 } else { 24 },
        ) {
            self.hunger = (self.hunger + 1).min(100);
        }
        self.fat_peak = self.fat_peak.max(self.fat);

        if !self.founded {
            self.found(season, fields);
            let (_resident, mate, cubs, yearlings) =
                self.family_counts();
            events.push(BearEvent::Founded {
                mate: u8::try_from(mate).unwrap_or(0),
                cubs: u8::try_from(cubs).unwrap_or(0),
                yearlings: u8::try_from(yearlings)
                    .unwrap_or(0),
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
                    // A new outing: fresh tour
                    // latch, fresh round walk.
                    self.tour_mask = 0;
                    self.tour_done = false;
                    self.trees_visited = 0;
                    self.court_latched = false;
                },
                SunPhase::Day => {
                    if self.outing_latched {
                        self.outings =
                            self.outings.saturating_add(1);
                        events.push(BearEvent::Returned {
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

        let fair = bear_comes_out(front);
        self.sign_holds = bear_sign_holds(front);
        // Seasonal hours: spring days at the
        // den mouth, summer dawn/dusk (night
        // when hungry), autumn hyperphagia at
        // nearly all hours, winter asleep —
        // unless fat ran out (lean wake) or a
        // mild day stirs the bear.
        let crepuscular =
            matches!(phase, SunPhase::Dawn | SunPhase::Dusk);
        let hungry = self.hunger >= BEAR_HUNGER_FORAGE
            || season == Season::Autumn;
        let emerging = season == Season::Spring
            && self.emergence_window > 0;
        let lean_wake =
            season == Season::Winter && self.fat == 0;
        // Mid-winter stir: mild weather, fat to
        // spare, cooldown spent.
        if season == Season::Winter
            && fair
            && self.hide_ticks == 0
            && !lean_wake
            && self.stir_ticks == 0
            && self.stir_cooldown == 0
            && self.fat > 10
            && bear_mild(front)
        {
            self.stir_ticks = BEAR_STIR_TICKS;
            self.stir_cooldown =
                BEAR_STIR_COOLDOWN + BEAR_STIR_TICKS;
            self.stirs = self.stirs.saturating_add(1);
            events.push(BearEvent::Stirred {
                stirs: self.stirs,
                fat: self.fat,
            });
        }
        let stirring =
            season == Season::Winter && self.stir_ticks > 0;
        let hours = match season {
            Season::Spring => matches!(
                phase,
                SunPhase::Day | SunPhase::Dawn | SunPhase::Dusk
            ),
            Season::Summer => {
                crepuscular
                    || (phase == SunPhase::Night && hungry)
            },
            Season::Autumn => true,
            Season::Winter => lean_wake,
        };
        let active =
            fair && self.hide_ticks == 0 && hours;
        let cub_play = fair
            && self.hide_ticks == 0
            && matches!(season, Season::Spring | Season::Summer)
            && matches!(
                phase,
                SunPhase::Day | SunPhase::Dawn | SunPhase::Dusk
            );
        let den = self.den;
        let daybed = self.daybed;

        // Coming out: the resident for the
        // outing (or emergence, stir, lean
        // wake), the mate in summer, cubs to
        // the den mouth to play, yearlings
        // roaming with mother in autumn.
        if fair && self.hide_ticks == 0 {
            let mut newly = 0u32;
            for bear in &mut self.family {
                if bear.out {
                    continue;
                }
                let due = match bear.role {
                    BearRole::Resident => {
                        active || emerging || stirring
                    },
                    BearRole::Mate => active,
                    BearRole::Cub => cub_play || emerging,
                    BearRole::Yearling => {
                        season == Season::Autumn && active
                    },
                };
                if due {
                    bear.out = true;
                    bear.pos = den;
                    bear.busy_ticks = 0;
                    bear.mood = match bear.role {
                        BearRole::Cub => BearMood::Playing,
                        _ => BearMood::Roaming,
                    };
                    bear.target = den;
                    newly += 1;
                }
            }
            if newly > 0 && (active || emerging) && !self.outing_latched {
                self.outing_latched = true;
                events.push(BearEvent::Outing { out: newly });
            }
        }

        // Alarm: a sprinting head at the den, a
        // predator near the cubs, or flame at
        // the den scatters the family in and
        // drives the bear off its food. In
        // winter the same disturbance wakes a
        // hibernating bear, which comes out to
        // the den mouth in alarm.
        let any_out = self.family.iter().any(|bear| bear.out);
        let flame_near = self
            .index(den)
            .map_or(0, |idx| fields.at(idx).1)
            > 0;
        let resident_feeding = self.family.iter().any(|bear| {
            bear.role == BearRole::Resident
                && bear.out
                && bear.mood == BearMood::Feeding
        });
        let disturbed = flame_near
            || (sprinting
                && manhattan(head, den) <= BEAR_ALARM_RADIUS)
            || predators.iter().any(|&predator| {
                manhattan(predator, den)
                    <= BEAR_PREDATOR_RADIUS
            })
            || (sprinting
                && resident_feeding
                && self.patch_amount > 0
                && manhattan(head, self.patch_pos)
                    <= BEAR_ALARM_RADIUS);
        let woke = season == Season::Winter && !any_out;
        let scatter = disturbed
            && (any_out
                || (woke && self.alarm_cooldown == 0));
        if scatter {
            if resident_feeding {
                self.driven_off =
                    self.driven_off.saturating_add(1);
            }
            if woke {
                // Woken: the resident alone comes
                // out to the den mouth; the young
                // stay in the dark behind it.
                self.wake_alarms =
                    self.wake_alarms.saturating_add(1);
                self.stir_ticks = BEAR_STIR_TICKS;
                for bear in &mut self.family {
                    if bear.role == BearRole::Resident {
                        bear.out = true;
                        bear.mood = BearMood::Resting;
                        bear.pos = den;
                        bear.target = den;
                        bear.busy_ticks = 0;
                    }
                }
            } else {
                for bear in &mut self.family {
                    bear.out = false;
                    bear.mood = BearMood::Home;
                    bear.pos = den;
                    bear.busy_ticks = 0;
                }
                self.hide_ticks = BEAR_HIDE_TICKS;
            }
            self.play_ticks = 0;
            self.emergence_ticks_kept = 0;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = BEAR_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(BearEvent::Alarm {
                    alarms: self.alarms,
                    woke,
                });
            }
        }

        // Dominance at the food: the bear
        // displaces smaller predators by
        // presence alone — a lone wolf or the
        // lynx gives way and the bear keeps
        // feeding. A whole pack close by is
        // the one thing it yields ground to.
        let resident_pos = self.resident_pos();
        let rivals_close = rivals
            .iter()
            .filter(|&&rival| {
                manhattan(rival, resident_pos)
                    <= BEAR_RIVAL_RADIUS
            })
            .count();
        if self.resident_out()
            && rivals_close >= BEAR_PACK_YIELD as usize
            && self.rival_cooldown == 0
        {
            self.rival_cooldown = BEAR_WITNESS_COOLDOWN;
            self.pack_yields =
                self.pack_yields.saturating_add(1);
            for bear in &mut self.family {
                if bear.role == BearRole::Resident {
                    bear.mood = BearMood::Returning;
                    bear.target = den;
                    bear.busy_ticks = 0;
                }
            }
            events.push(BearEvent::YieldedToPack {
                yields: self.pack_yields,
            });
        } else if self.resident_out()
            && resident_feeding
            && rivals_close >= 1
            && self.displace_cooldown == 0
        {
            self.displace_cooldown = 300;
            self.displacements =
                self.displacements.saturating_add(1);
            events.push(BearEvent::Displaced {
                displacements: self.displacements,
            });
        }

        // Family life.
        for i in 0..self.family.len() {
            if !self.family[i].out {
                continue;
            }
            let role = self.family[i].role;
            // Emergence and mid-winter stirs keep
            // the resident at the den mouth;
            // storm and gale call everyone in;
            // midday rests in the daybed except
            // in autumn hyperphagia, when the
            // bear feeds through the day.
            if role == BearRole::Resident
                && (emerging || self.stir_ticks > 0)
            {
                self.family[i].mood = BearMood::Resting;
                self.family[i].target = den;
            } else if season == Season::Winter
                && role == BearRole::Resident
                && !lean_wake
                && self.stir_ticks == 0
            {
                // Stir over: back into the dark.
                self.family[i].mood = BearMood::Returning;
                self.family[i].target = den;
            } else if !fair {
                self.family[i].mood = BearMood::Returning;
                self.family[i].target = den;
            } else if phase == SunPhase::Day
                && season != Season::Autumn
                && role == BearRole::Resident
                && self.family[i].mood != BearMood::Resting
                && self.family[i].mood != BearMood::Feeding
            {
                // Midday: rest in the daybed.
                self.family[i].mood = BearMood::Resting;
                self.family[i].target = daybed;
            } else if phase == SunPhase::Day
                && role == BearRole::Mate
            {
                self.family[i].mood = BearMood::Returning;
                self.family[i].target = den;
            }
            let ice_here = self
                .index(self.family[i].pos)
                .map_or(0, |idx| fields.at(idx).3);
            let speed = bear_snow_speed(ice_here, front);
            if role == BearRole::Resident {
                self.in_snow = ice_here >= BEAR_SNOW_MIN
                    || matches!(
                        front,
                        Front::Snowfall | Front::Frost
                    );
            }
            match self.family[i].mood {
                BearMood::Home => {},
                BearMood::Resting => {
                    if self.family[i].pos
                        != self.family[i].target
                    {
                        self.pad_toward(i, speed, front, fields);
                    } else if active
                        && !emerging
                        && !stirring
                        && self.fat < 100
                    {
                        // Hours again: back to the round.
                        self.family[i].mood =
                            BearMood::Roaming;
                        self.family[i].target = den;
                    }
                },
                BearMood::Returning => {
                    let arrived =
                        self.pad_toward(i, speed, front, fields);
                    if arrived {
                        self.family[i].out = false;
                        self.family[i].mood = BearMood::Home;
                    }
                },
                BearMood::Playing => {
                    // Cubs wrestle at the den
                    // mouth, tumbling a cell or two
                    // out and back, then queue for
                    // another round.
                    let pos = self.family[i].pos;
                    if manhattan(pos, den) > 2 {
                        self.family[i].target = den;
                        self.pad_toward(i, 1, front, fields);
                    } else {
                        if self.family[i].busy_ticks == 0 {
                            self.family[i].busy_ticks = 90;
                            let offsets =
                                [(2, 0), (-2, 1), (1, -2), (0, 2)];
                            let (dx, dy) = offsets[usize::try_from(
                                self.family[i].picks,
                            )
                            .unwrap_or(0)
                                % offsets.len()];
                            self.family[i].target = self
                                .clamp_interior(
                                    i32::from(den.x) + dx,
                                    i32::from(den.y) + dy,
                                );
                        }
                        self.family[i].busy_ticks = self
                            .family[i]
                            .busy_ticks
                            .saturating_sub(1);
                        if self.ticks.is_multiple_of(6) {
                            self.pad_toward(i, 1, front, fields);
                        }
                        if self.family[i].busy_ticks == 0 {
                            self.cub_plays =
                                self.cub_plays.saturating_add(1);
                            self.family[i].picks = self
                                .family[i]
                                .picks
                                .saturating_add(1);
                        }
                    }
                    if !cub_play && !active {
                        self.family[i].mood =
                            BearMood::Returning;
                        self.family[i].target = den;
                    }
                },
                BearMood::Roaming => {
                    if matches!(
                        role,
                        BearRole::Mate | BearRole::Yearling
                    ) {
                        // Mate and yearlings shadow the
                        // resident a few cells off,
                        // courting / learning the round.
                        let resident = self.resident_pos();
                        self.family[i].target = self
                            .clamp_interior(
                                i32::from(resident.x) + 2,
                                i32::from(resident.y) + 1,
                            );
                        if manhattan(
                            self.family[i].pos,
                            resident,
                        ) > 2
                        {
                            self.pad_toward(
                                i, speed, front, fields,
                            );
                        }
                        continue;
                    }
                    // Resident: the scheduled round.
                    // Hunger breaks the round for a
                    // ground or the patch; a fed
                    // bear walks it whole, rubbing
                    // each tree as it passes.
                    if self.patch_amount > 0
                        && hungry
                        && self.family[i].pos != self.patch_pos
                        && self.trees_visited
                            >= u32::try_from(self.rub_trees.len())
                                .unwrap_or(0)
                    {
                        self.family[i].mood = BearMood::Feeding;
                        self.family[i].target = self.patch_pos;
                        self.family[i].busy_ticks = 0;
                        continue;
                    }
                    if hungry
                        && self.patch_amount == 0
                        && self.trees_visited >= 2
                    {
                        let bear = self.family[i];
                        self.family[i].target =
                            self.pick_ground(&bear, season, rivals, fields);
                        self.family[i].mood = BearMood::Foraging;
                        self.family[i].busy_ticks = 0;
                        self.forage_trips = self.forage_trips.saturating_add(1);
                        continue;
                    }
                    if self.rub_trees.is_empty() {
                        self.family[i].target = daybed;
                        self.pad_toward(i, speed, front, fields);
                        continue;
                    }
                    let rub_tree = self.rub_trees[usize::try_from(
                        self.round_index,
                    )
                    .unwrap_or(0)
                        % self.rub_trees.len()];
                    self.family[i].target = rub_tree;
                    if self.family[i].pos == rub_tree {
                        // Rub and claw-mark the tree
                        // fresh, walk on to the next.
                        self.paint_sign(rub_tree, 9);
                        self.rubs =
                            self.rubs.saturating_add(1);
                        self.trees_visited =
                            self.trees_visited.saturating_add(1);
                        self.round_index =
                            self.round_index.saturating_add(1);
                        if self.trees_visited
                            >= u32::try_from(self.rub_trees.len())
                                .unwrap_or(0)
                        {
                            self.rounds =
                                self.rounds.saturating_add(1);
                            events.push(
                                BearEvent::RoundsComplete {
                                    rounds: self.rounds,
                                },
                            );
                            self.trees_visited = 0;
                            // Round walked: feed, forage,
                            // or rest, by hunger.
                            if self.patch_amount > 0 {
                                self.family[i].mood =
                                    BearMood::Feeding;
                                self.family[i].target =
                                    self.patch_pos;
                                self.family[i].busy_ticks = 0;
                            } else if hungry
                                || self.hunger >= 20
                            {
                                let bear = self.family[i];
                                self.family[i].target = self
                                    .pick_ground(
                                        &bear, season, rivals,
                                        fields,
                                    );
                                self.family[i].mood =
                                    BearMood::Foraging;
                                self.family[i].busy_ticks = 0;
                                self.forage_trips =
                                    self.forage_trips.saturating_add(1);
                            } else {
                                self.family[i].mood =
                                    BearMood::Resting;
                                self.family[i].target = daybed;
                            }
                        }
                    } else {
                        self.pad_toward(i, speed, front, fields);
                    }
                },
                BearMood::Foraging => {
                    // Amble to the ground at a bear's
                    // unhurried pace; deep snow
                    // halves it to a wallow.
                    let ground = self.family[i].target;
                    if self.family[i].pos == ground {
                        self.family[i].mood = BearMood::Waiting;
                        self.family[i].busy_ticks =
                            BEAR_SETTLE_TICKS;
                    } else if ice_here < BEAR_SNOW_MIN
                        || self.ticks.is_multiple_of(2)
                    {
                        self.pad_toward(i, speed, front, fields);
                    }
                },
                BearMood::Waiting => {
                    self.family[i].busy_ticks =
                        self.family[i].busy_ticks.saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        // The strike: a paw in the
                        // shallows, a branch pulled
                        // down, a log rolled — decided
                        // by forage, cover, and kind.
                        let ground = self.family[i].pos;
                        let density =
                            u64::from(self.forage_at(ground));
                        let cover = self
                            .index(ground)
                            .map_or(0, |idx| fields.at(idx).0);
                        let ice = self
                            .index(ground)
                            .map_or(0, |idx| fields.at(idx).3);
                        let snow = ice >= BEAR_SNOW_MIN
                            || matches!(
                                front,
                                Front::Snowfall | Front::Frost
                            );
                        self.strikes =
                            self.strikes.saturating_add(1);
                        if snow {
                            self.snow_strikes =
                                self.snow_strikes.saturating_add(1);
                        }
                        let luck = hash(
                            self.seed
                                ^ u64::from(
                                    self.family[i].picks,
                                )
                                .wrapping_mul(271),
                            usize::try_from(self.ticks / 16)
                                .unwrap_or(0)
                                + i,
                        ) % 100;
                        let kind = self
                            .ground_kind_at(ground)
                            .unwrap_or(BEAR_GROUND_DIGGING);
                        // Fishing is the hard art;
                        // berries rarely fail a bear
                        // that found the patch.
                        let base = match kind {
                            BEAR_GROUND_FISHING => 22,
                            BEAR_GROUND_BERRY => 45,
                            _ => 35,
                        };
                        let chance = base
                            + density / 8
                            + u64::from(cover) / 16
                            + if hungry { 5 } else { 0 }
                            + if season == Season::Autumn {
                                5
                            } else {
                                0
                            };
                        if luck < chance.min(88) {
                            // Catch: the patch is rich
                            // here, bouts for a while.
                            self.catches =
                                self.catches.saturating_add(1);
                            if kind == BEAR_GROUND_FISHING {
                                self.fishing_catches = self
                                    .fishing_catches
                                    .saturating_add(1);
                            }
                            self.patch_pos = ground;
                            self.patch_kind = kind;
                            self.patch_amount =
                                3 + u32::try_from(density / 96)
                                    .unwrap_or(0);
                            if let Some(idx) = self.index(ground)
                                && let Some(cell) =
                                    self.forage.get_mut(idx)
                            {
                                *cell = cell.saturating_sub(80);
                            }
                            events.push(BearEvent::Catch {
                                catches: u32::try_from(
                                    self.catches
                                        .min(u64::from(u32::MAX)),
                                )
                                .unwrap_or(u32::MAX),
                                patch: self.patch_amount,
                                kind,
                            });
                            // A fishing catch witnessed
                            // from the ring pays.
                            if kind == BEAR_GROUND_FISHING
                                && !sprinting
                                && (BEAR_WATCH_MIN
                                    ..=BEAR_WATCH_MAX)
                                    .contains(&manhattan(
                                        head, ground,
                                    ))
                            {
                                self.fishing_witnesses = self
                                    .fishing_witnesses
                                    .saturating_add(1);
                                self.fishing_points = self
                                    .fishing_points
                                    .saturating_add(
                                        BEAR_FISHING_POINTS,
                                    );
                                events.push(
                                    BearEvent::FishingWitness {
                                        points: BEAR_FISHING_POINTS,
                                        total:
                                            self.fishing_witnesses,
                                    },
                                );
                            }
                            self.family[i].mood =
                                BearMood::Feeding;
                            self.family[i].target = ground;
                            self.family[i].busy_ticks = 0;
                        } else {
                            self.misses =
                                self.misses.saturating_add(1);
                            self.family[i].picks = self
                                .family[i]
                                .picks
                                .saturating_add(1);
                            // Amble on: another ground
                            // if still hungry, else the
                            // round resumes.
                            if hungry {
                                let bear = self.family[i];
                                self.family[i].target = self
                                    .pick_ground(
                                        &bear, season, rivals,
                                        fields,
                                    );
                                self.family[i].mood =
                                    BearMood::Foraging;
                                self.forage_trips =
                                    self.forage_trips.saturating_add(1);
                            } else {
                                self.family[i].mood =
                                    BearMood::Roaming;
                            }
                        }
                    }
                },
                BearMood::Feeding => {
                    if self.patch_amount == 0 {
                        self.family[i].mood =
                            BearMood::Roaming;
                        self.family[i].busy_ticks = 0;
                        continue;
                    }
                    if self.family[i].pos == self.patch_pos {
                        if self.family[i].busy_ticks == 0 {
                            self.family[i].busy_ticks =
                                bear_feed_ticks(season);
                        }
                        self.family[i].busy_ticks = self
                            .family[i]
                            .busy_ticks
                            .saturating_sub(1);
                        if self.family[i].busy_ticks == 0 {
                            // One bout at the patch: hunger
                            // down, fat up by the season's
                            // rate. Cubs share the bounty.
                            self.patch_amount = self
                                .patch_amount
                                .saturating_sub(1);
                            self.feedings = self
                                .feedings
                                .saturating_add(1);
                            match self.patch_kind {
                                BEAR_GROUND_BERRY => {
                                    self.berry_bouts = self
                                        .berry_bouts
                                        .saturating_add(1);
                                },
                                BEAR_GROUND_DIGGING => {
                                    self.digging_bouts = self
                                        .digging_bouts
                                        .saturating_add(1);
                                },
                                _ => {},
                            }
                            self.hunger = self
                                .hunger
                                .saturating_sub(BEAR_HUNGER_FEED);
                            self.fat = (self.fat
                                + bear_fat_gain(season))
                            .min(100);
                            self.fat_peak =
                                self.fat_peak.max(self.fat);
                            if self.family_counts().2 > 0 {
                                self.cub_feedings = self
                                    .cub_feedings
                                    .saturating_add(1);
                            }
                            events.push(BearEvent::Fed {
                                feedings: u32::try_from(
                                    self.feedings
                                        .min(u64::from(u32::MAX)),
                                )
                                .unwrap_or(u32::MAX),
                                left: self.patch_amount,
                                fat: self.fat,
                            });
                            // Fed: in autumn hyperphagia
                            // the bear stays for another
                            // bout while the patch lasts
                            // and fat has room; a full
                            // bear rests, else the round.
                            if season == Season::Autumn
                                && self.patch_amount > 0
                                && self.fat < 100
                            {
                                self.family[i].mood =
                                    BearMood::Feeding;
                                self.family[i].busy_ticks = 0;
                            } else if self.fat >= 100
                                || (self.hunger < 20
                                    && season != Season::Autumn)
                            {
                                self.family[i].mood =
                                    BearMood::Resting;
                                self.family[i].target = daybed;
                            } else {
                                self.family[i].mood =
                                    BearMood::Roaming;
                            }
                        }
                    } else {
                        self.family[i].target = self.patch_pos;
                        self.pad_toward(i, speed, front, fields);
                    }
                },
            }
        }
        // Courtship: the summer mate close
        // along the round is a courtship.
        let mate_close = self.family.iter().any(|bear| {
            bear.role == BearRole::Mate
                && bear.out
                && manhattan(bear.pos, self.resident_pos()) <= 3
        });
        if mate_close && self.resident_out() {
            self.court_ticks = self.court_ticks.saturating_add(1);
            if self.court_ticks >= 60 && !self.court_latched {
                self.court_latched = true;
                self.court_ticks = 0;
                self.courtships =
                    self.courtships.saturating_add(1);
                events.push(BearEvent::Courtship {
                    courtships: self.courtships,
                });
            }
        } else {
            self.court_ticks = 0;
        }

        // Field upkeep: claw sign fades (slower
        // when scent holds), forage regrows
        // toward the land, paths grass over
        // slowly, paw tracks melt/wash out.
        if self.ticks.is_multiple_of(if self.sign_holds {
            96
        } else {
            48
        }) {
            for cell in &mut self.sign {
                *cell = cell.saturating_sub(1);
            }
            // Rub trees keep their sign; the
            // round never fully fades.
            let rub_trees = self.rub_trees.clone();
            for rub_tree in rub_trees {
                if self.sign_at(rub_tree) < BEAR_SIGN_FRESH {
                    self.paint_sign(rub_tree, BEAR_SIGN_FRESH);
                }
            }
        }
        if self.ticks.is_multiple_of(64) {
            for idx in 0..self.forage.len() {
                let target =
                    u8::try_from(fields.forage(idx).min(255))
                        .unwrap_or(255);
                if let Some(cell) = self.forage.get_mut(idx)
                    && *cell < target
                {
                    *cell = cell.saturating_add(8).min(target);
                }
            }
        }
        if self.ticks.is_multiple_of(512) {
            for cell in &mut self.paths {
                if *cell > BEAR_PATH_MIN {
                    *cell -= 1;
                }
            }
        }
        if self.ticks.is_multiple_of(32) {
            for cell in &mut self.tracks {
                *cell = cell.saturating_sub(1);
            }
        }

        self.out = u32::try_from(
            self.family.iter().filter(|bear| bear.out).count(),
        )
        .unwrap_or(0);
        self.peak_out = self.peak_out.max(self.out);
        self.head_sign = self.sign_at(head);
        let resident_mood = self
            .family
            .iter()
            .find(|bear| bear.role == BearRole::Resident)
            .map_or(BearMood::Home, |bear| bear.mood);
        let cubs_playing = self.family.iter().any(|bear| {
            bear.role == BearRole::Cub
                && bear.out
                && bear.mood == BearMood::Playing
        });
        let mate_out = self.family.iter().any(|bear| {
            bear.role == BearRole::Mate && bear.out
        });
        self.state = if !self.founded {
            BearState::Searching
        } else if season == Season::Winter
            && !lean_wake
            && !stirring
            && self.out == 0
        {
            BearState::Hibernating
        } else if season == Season::Winter
            && self.stir_ticks > 0
            && self.resident_out()
        {
            BearState::Stirring
        } else if emerging && self.resident_out() {
            BearState::Emerging
        } else if self.hide_ticks > 0 {
            BearState::Scattered
        } else if !fair && hours {
            BearState::Sheltering
        } else if resident_mood == BearMood::Feeding
            && self.resident_out()
            && self.patch_kind == BEAR_GROUND_FISHING
        {
            BearState::Fishing
        } else if resident_mood == BearMood::Feeding
            && self.resident_out()
        {
            BearState::Feeding
        } else if matches!(
            resident_mood,
            BearMood::Foraging | BearMood::Waiting
        ) && self.resident_out()
        {
            BearState::Foraging
        } else if mate_out && self.resident_out() {
            BearState::Courting
        } else if resident_mood == BearMood::Roaming
            && self.resident_out()
        {
            BearState::Roaming
        } else if cubs_playing {
            BearState::Playing
        } else if resident_mood == BearMood::Returning
            && self.resident_out()
        {
            BearState::Returning
        } else {
            BearState::Resting
        };

        // Cub-play witness: quiet company in
        // the watch ring while cubs tumble.
        let head_den = manhattan(head, den);
        let watching_play = !sprinting
            && cubs_playing
            && (BEAR_WATCH_MIN..=BEAR_WATCH_MAX).contains(&head_den)
            && self.play_cooldown == 0;
        if watching_play {
            self.play_ticks = self.play_ticks.saturating_add(1);
            if self.play_ticks >= BEAR_PLAY_TICKS {
                self.play_ticks = 0;
                self.play_cooldown = BEAR_WITNESS_COOLDOWN;
                self.play_witnesses =
                    self.play_witnesses.saturating_add(1);
                self.play_points = self
                    .play_points
                    .saturating_add(BEAR_PLAY_POINTS);
                events.push(BearEvent::PlayWitness {
                    points: BEAR_PLAY_POINTS,
                    total: self.play_witnesses,
                });
            }
        } else if sprinting {
            self.play_ticks = 0;
        }

        // Emergence witness: quiet company in
        // the watch ring of the den while the
        // family is out at the den mouth in
        // the spring emergence window.
        let watching_emergence = !sprinting
            && emerging
            && self.resident_out()
            && (BEAR_WATCH_MIN..=BEAR_WATCH_MAX).contains(&head_den)
            && self.emergence_cooldown == 0;
        if watching_emergence {
            self.emergence_ticks_kept =
                self.emergence_ticks_kept.saturating_add(1);
            if self.emergence_ticks_kept >= BEAR_EMERGENCE_TICKS {
                self.emergence_ticks_kept = 0;
                self.emergence_cooldown = BEAR_WITNESS_COOLDOWN;
                self.emergence_witnesses =
                    self.emergence_witnesses.saturating_add(1);
                self.emergence_points = self
                    .emergence_points
                    .saturating_add(BEAR_EMERGENCE_POINTS);
                events.push(BearEvent::EmergenceWitness {
                    points: BEAR_EMERGENCE_POINTS,
                    total: self.emergence_witnesses,
                });
            }
        } else if sprinting {
            self.emergence_ticks_kept = 0;
        }

        // Fresh claw sign: quiet standing at a
        // freshly rubbed tree reads the news.
        let at_sign = !sprinting
            && self.head_sign >= BEAR_SIGN_FRESH
            && self.sign_cooldown == 0;
        if at_sign {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= BEAR_SIGN_TICKS {
                self.sign_ticks = 0;
                self.sign_cooldown = BEAR_WITNESS_COOLDOWN;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(BEAR_SIGN_POINTS);
                events.push(BearEvent::SignRead {
                    points: BEAR_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else if sprinting {
            self.sign_ticks = 0;
        }

        // Path running: a worn-path streak
        // under the head, paid when the head
        // leaves it — following the round.
        let moved = self.prev_head != Some(head);
        let wear = self.path_at(head);
        if wear >= BEAR_PATH_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= BEAR_PATH_FOLLOW_MIN {
                let points = bear_path_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                self.path_runs =
                    self.path_runs.saturating_add(1);
                self.path_points =
                    self.path_points.saturating_add(points);
                events.push(BearEvent::PathRun {
                    points,
                    cells: self.follow_cells,
                    total: self.path_runs,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Rub-tree tour: every tree visited in
        // one outing completes the round.
        if (crepuscular
            || phase == SunPhase::Night
            || season == Season::Autumn)
            && !self.rub_trees.is_empty()
            && !self.tour_done
        {
            for (i, rub_tree) in self.rub_trees.iter().enumerate() {
                if manhattan(head, *rub_tree) <= 1 {
                    self.tour_mask |= 1 << i;
                }
            }
            let full = (1u32 << self.rub_trees.len()) - 1;
            if self.tour_mask == full && full > 0 {
                self.tour_mask = 0;
                self.tour_done = true;
                self.tours = self.tours.saturating_add(1);
                self.tour_points =
                    self.tour_points.saturating_add(BEAR_TOUR_POINTS);
                events.push(BearEvent::RubTour {
                    points: BEAR_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Family glyph at a cell: the broad bear
    /// itself, then den, daybed, patch, rub
    /// trees, grounds (by kind), fresh sign,
    /// paw tracks, and worn foraging paths.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.bear_at(point) {
            return Some(match role {
                // Broad shoulders: the resident
                // reads as a heavy silhouette, the
                // mate its echo, cubs small marks.
                BearRole::Resident => 'Ω',
                BearRole::Mate => 'ω',
                BearRole::Cub => 'ο',
                BearRole::Yearling => 'υ',
            });
        }
        if self.is_den(point) {
            return Some('⌂');
        }
        if self.is_daybed(point) {
            return Some('◠');
        }
        if self.is_patch(point) {
            return Some('❖');
        }
        if self.is_rub_tree(point) {
            return Some('†');
        }
        if let Some(kind) = self.ground_kind_at(point) {
            return Some(match kind {
                BEAR_GROUND_FISHING => '≈',
                BEAR_GROUND_BERRY => '●',
                _ => '◉',
            });
        }
        if self.sign_at(point) >= BEAR_SIGN_FRESH {
            return Some('∿');
        }
        if self.tracks_at(point) >= 5 {
            return Some('∴');
        }
        match self.path_at(point) {
            7..=9 => Some('∴'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (the bear and its den do; paths
    /// and sign do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.bear_at(point).is_some() || self.is_den(point)
    }

    /// Glyph colour at a cell: brown for the
    /// bear, earth for the den, amber sign,
    /// pale snow for paw tracks.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.bear_at(point).is_some() {
            return Some((165, 115, 75));
        }
        if self.is_den(point) {
            return Some((150, 150, 160));
        }
        if self.is_daybed(point) {
            return Some((190, 190, 200));
        }
        if self.is_patch(point) {
            return Some((220, 130, 110));
        }
        if self.is_rub_tree(point) {
            return Some((235, 190, 100));
        }
        if self.is_ground(point) {
            return Some((150, 205, 150));
        }
        if self.sign_at(point) >= BEAR_SIGN_FRESH {
            return Some((225, 200, 140));
        }
        if self.tracks_at(point) >= 5 {
            return Some((230, 240, 255));
        }
        if self.path_at(point) >= BEAR_PATH_MIN {
            return Some((195, 180, 155));
        }
        None
    }

    /// Web/screenshot wash: claw sign, paw
    /// tracks, and foraging paths over the
    /// board. Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.bear_at(point).is_some() {
            return Some(((165, 115, 75), 0.55));
        }
        if self.is_den(point) {
            return Some(((140, 140, 155), 0.45));
        }
        if self.is_daybed(point) {
            return Some(((190, 190, 200), 0.35));
        }
        if self.is_patch(point) {
            return Some(((220, 130, 110), 0.4));
        }
        if self.is_rub_tree(point) {
            return Some(((235, 190, 100), 0.4));
        }
        if self.is_ground(point) {
            return Some(((140, 195, 140), 0.25));
        }
        let sign = self.sign_at(point);
        if sign >= BEAR_SIGN_FRESH {
            return Some((
                (225, 200, 140),
                f32::from(sign).mul_add(0.015, 0.05),
            ));
        }
        let tracks = self.tracks_at(point);
        if tracks >= 5 {
            return Some((
                (230, 240, 255),
                f32::from(tracks).mul_add(0.015, 0.05),
            ));
        }
        let wear = self.path_at(point);
        if wear >= BEAR_PATH_MIN {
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
        let (resident, mate, cubs, yearlings) =
            self.family_counts();
        format!(
            "🐻 {} · family {}R {}M {}C {}Y out {} · den ({},{}) daybed ({},{}) trees {}/{} grounds {} ({} fish) · fat {} hunger {} patch {}@{:?} paths {} sign {} head-sign {} snow {} · rounds {} strikes {} catches {} fish {} misses {} bouts {} displaced {} yields {} · emerge {}/{} play {}/{} sign {}/{} follow {} tour {:b} · outings {} emergences {} hibernations {} stirs {} wakes {} alarms {} [7]",
            self.state.tag(),
            resident,
            mate,
            cubs,
            yearlings,
            self.out,
            self.den.x,
            self.den.y,
            self.daybed.x,
            self.daybed.y,
            self.tour_mask.count_ones(),
            self.rub_trees.len(),
            self.grounds.len(),
            self.grounds_of_kind(BEAR_GROUND_FISHING),
            self.fat,
            self.hunger,
            self.patch_amount,
            (self.patch_pos.x, self.patch_pos.y),
            self.path_cells(),
            self.sign_cells(),
            self.head_sign,
            u8::from(self.in_snow),
            self.rounds,
            self.strikes,
            self.catches,
            self.fishing_catches,
            self.misses,
            self.feedings,
            self.displacements,
            self.pack_yields,
            self.emergence_ticks_kept,
            BEAR_EMERGENCE_TICKS,
            self.play_ticks,
            BEAR_PLAY_TICKS,
            self.sign_ticks,
            BEAR_SIGN_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.outings,
            self.emergences,
            self.hibernations,
            self.stirs,
            self.wake_alarms,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.emergence_witnesses >= 1 {
            "Den Keeper"
        } else if self.emergence_witnesses >= 1 {
            "Emergence Witness"
        } else if self.fishing_witnesses >= 1 {
            "Fishing Witness"
        } else if self.play_witnesses >= 1 {
            "Cub Watcher"
        } else if self.sign_reads >= 1 {
            "Sign Reader"
        } else if self.path_runs >= 2 {
            "Path Runner"
        } else if self.rounds >= 1 {
            "Round Watcher"
        } else {
            "Den Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐻 Bear: {} outing(s), {} round(s), {} rub(s), {} forage trip(s), {} strike(s) ({} in snow), {} catch(s) ({} fishing), {} miss(s), {} feeding bout(s) ({} berry, {} digging), {} cub feeding(s), {} displacement(s), {} pack yield(s), {} cub play(s), {} courtship(s), {} mate visit(s), {} litter(s), {} dispersal(s), {} emergence(s) at fat {}, {} hibernation(s) ({} ticks), {} stir(s), {} wake alarm(s), {} driven off food, {} alarm(s), fat peak {}, {} emergence witnessing(s) +{} pts, {} fishing witnessing(s) +{} pts, {} play witnessing(s) +{} pts, {} sign reading(s) +{} pts, {} path(s) run +{} pts, {} rub-tree tour(s) +{} pts, peak {} out — {}",
            self.outings,
            self.rounds,
            self.rubs,
            self.forage_trips,
            self.strikes,
            self.snow_strikes,
            self.catches,
            self.fishing_catches,
            self.misses,
            self.feedings,
            self.berry_bouts,
            self.digging_bouts,
            self.cub_feedings,
            self.displacements,
            self.pack_yields,
            self.cub_plays,
            self.courtships,
            self.mate_visits,
            self.litters,
            self.dispersals,
            self.emergences,
            self.emergence_fat,
            self.hibernations,
            self.hibernation_ticks,
            self.stirs,
            self.wake_alarms,
            self.driven_off,
            self.alarms,
            self.fat_peak,
            self.emergence_witnesses,
            self.emergence_points,
            self.fishing_witnesses,
            self.fishing_points,
            self.play_witnesses,
            self.play_points,
            self.sign_reads,
            self.sign_points,
            self.path_runs,
            self.path_points,
            self.tours,
            self.tour_points,
            self.peak_out,
            self.rank(),
        )]
    }
}

/// One cell toward `target`, alternating axes
/// by parity so paths read as animal paths.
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
    /// bear fields if they are stale.
    pub fn ensure_bear(&mut self) {
        self.ensure_lynx();
        self.bear.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the bear marks (`7`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_bear_view(&mut self) -> bool {
        self.ensure_bear();
        let view = self.bear.toggle_view();
        self.emit_audio(AudioEvent::Bear {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Bear,
            if view {
                format!(
                    "Bear view on: the bear is {}, {} out, fat {}, den at ({}, {}) with {} rub trees and {} feeding grounds; witness the emergence and a fishing catch quietly, read fresh claw sign, follow the foraging paths, and tour the rub trees in one outing",
                    self.bear.state.name(),
                    self.bear.out,
                    self.bear.fat,
                    self.bear.den.x,
                    self.bear.den.y,
                    self.bear.rub_trees.len(),
                    self.bear.grounds.len(),
                )
            } else {
                "Bear view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Bear: den marks {} (7 toggles; witness emergence/fishing, read claw sign, tour the rub trees).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Bear tick (see `bear.rs`): the apex
    /// over the final flora, flame, terrain,
    /// frost, water, rabbits, deer, wolves,
    /// and lynx of the tick, after the lynx
    /// and before the Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_bear(&mut self) {
        if self.state != GameState::Playing
            || !BearEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_bear();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Rivals at the food: the wolf pack and
        // the lynx, whom the bear displaces
        // singly and yields to only as a pack.
        let mut rivals: Vec<Point> = self
            .wolf
            .pack
            .iter()
            .filter(|wolf| wolf.out)
            .map(|wolf| wolf.pos)
            .collect();
        rivals.extend(
            self.lynx
                .household
                .iter()
                .filter(|lynx| lynx.out)
                .map(|lynx| lynx.pos),
        );
        // Predators at the den threaten cubs:
        // foxes and owls. Wolves are handled by
        // dominance, not the den alarm — the
        // pack may den on the same best ground
        // and would scatter the family forever.
        let mut predators: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        predators.extend(self.owl.population.iter().map(|owl| owl.pos));
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let mut forage_animals = vec![0u8; flora.len()];
        for rabbit in &self.rabbit.population {
            let idx = usize::from(rabbit.pos.y)
                * usize::from(self.width)
                + usize::from(rabbit.pos.x);
            if let Some(cell) = forage_animals.get_mut(idx) {
                *cell = cell.saturating_add(2);
            }
        }
        for deer in &self.deer.population {
            let idx = usize::from(deer.pos.y) * usize::from(self.width)
                + usize::from(deer.pos.x);
            if let Some(cell) = forage_animals.get_mut(idx) {
                *cell = cell.saturating_add(1);
            }
        }
        let fields = BearFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            forage_animals: &forage_animals,
        };
        let events = self.bear.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            &rivals,
            fields,
        );
        for event in events {
            match event {
                BearEvent::Founded {
                    mate,
                    cubs,
                    yearlings,
                } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "A bear founded its den on dry covered ground: one resident, {mate} visiting mate, {cubs} cubs, {yearlings} yearlings; rub trees ring the round and feeding grounds wait"
                        ),
                    );
                },
                BearEvent::Outing { out } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 0,
                        detail: u8::try_from(out.min(15)).unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐻 THE BEAR WALKS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The bear is out on its round: {out} out so far; quiet company may witness a fishing catch"
                        ),
                    );
                },
                BearEvent::RoundsComplete { rounds } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The bear completed its rub-tree round ({rounds} round(s) this run)"
                        ),
                    );
                },
                BearEvent::Catch { catches, patch, kind } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 0,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The strike landed at a {} ground; {patch} bout(s) in the patch ({catches} catch(s) this run)",
                            match kind {
                                BEAR_GROUND_FISHING => "fishing",
                                BEAR_GROUND_BERRY => "berry",
                                _ => "digging",
                            }
                        ),
                    );
                },
                BearEvent::FishingWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bear {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐻 FISHING CATCH +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Witnessed the bear catch a fish from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BearEvent::Fed { feedings, left, fat } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The bear fed at the patch ({feedings} bout(s) this run, {left} left, fat now {fat})"
                        ),
                    );
                },
                BearEvent::EmergenceWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐻 EMERGENCE +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Witnessed the spring emergence at the den mouth in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BearEvent::Emerged { cubs, fat } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 0,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐻 EMERGENCE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The bear emerged from winter sleep, lean at fat {fat}, with {cubs} cub(s) at the den mouth"
                        ),
                    );
                },
                BearEvent::HibernationBegan { fat } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The bear denned for winter at fat {fat}; the meadow loses its apex until spring"
                        ),
                    );
                },
                BearEvent::Stirred { stirs, fat } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Mild weather stirred the hibernating bear to the den mouth ({stirs} stir(s), fat {fat})"
                        ),
                    );
                },
                BearEvent::Displaced { displacements } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 2,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Smaller predators gave way at the bear's food ({displacements} displacement(s) this run)"
                        ),
                    );
                },
                BearEvent::MateVisit { courtships } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "A mate arrived for the summer visit ({courtships} courtship(s) this run)"
                        ),
                    );
                },
                BearEvent::Courtship { courtships } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐻 COURTING".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The pair courted along the round ({courtships} courtship(s) this run)"
                        ),
                    );
                },
                BearEvent::CubsEmerged { cubs } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "{cubs} cub(s) emerged from the den with their mother"
                        ),
                    );
                },
                BearEvent::PlayWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐻 CUB PLAY +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Watched the cubs play at the den mouth: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BearEvent::Dispersed { dispersals } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Yearlings dispersed to find dens of their own ({dispersals} dispersal(s) this run)"
                        ),
                    );
                },
                BearEvent::Alarm { alarms, woke } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        if woke {
                            "🐻 WOKEN".to_string()
                        } else {
                            "🐻 SCATTERED".to_string()
                        },
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "{} ({alarms} alarm(s) this run)", if woke { "The hibernating bear was woken and came out in alarm" } else { "The family scattered into the den; the round resumes when it is quiet" }
                        ),
                    );
                },
                BearEvent::YieldedToPack { yields } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 2,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "A whole pack close by: even the bear yielded the ground ({yields} yield(s) this run)"
                        ),
                    );
                },
                BearEvent::SignRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐻 FRESH CLAW SIGN +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Stood at fresh claw sign and read the rub tree: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                BearEvent::PathRun {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bear {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐻 FOLLOWED THE PATH +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Ran a worn foraging path behind the bear: {cells} cells, +{points} points ({total} run(s) this run)"
                        ),
                    );
                },
                BearEvent::RubTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bear {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐻 ROUND COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "Toured every rub tree in one outing: the round is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                BearEvent::Returned { outings } => {
                    self.emit_audio(AudioEvent::Bear {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bear,
                        format!(
                            "The bear ambled home to rest: {outings} outing(s) this run"
                        ),
                    );
                },
            }
        }
    }
}
