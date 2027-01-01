//! Sugar Glider Engine: the canopy finally
//! glides between its sap trees.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the canopy, cover, mob, mound,
//! thicket, and island engines hold together —
//! a koala sleeping off its leaves, a bilby
//! vanishing down its spiral, a quokka posing
//! its grin — but `sugar glider` appeared
//! nowhere in src, tests, benches, examples,
//! README, or index.html, and nothing lived
//! the way a sugar glider lives. Nothing
//! climbed a launch tree, spread a membrane,
//! and glided in a straight descending line
//! to the next sap tree; nothing licked
//! wattle gum and eucalypt sap from a tapped
//! trunk, stripped bark for insects when the
//! sap ran thin, or dropped into daily torpor
//! in a leaf nest and paid to rewarm at dusk.
//!
//! The Sugar Glider Engine puts the colony in:
//!
//! * **Sap trees are the larder.** Twelve sap
//!   trees (`♣` rich, `♠` thinning, `♥` a home
//!   tree) carry sap stock, tapped in licking
//!   bouts (`✧`). A tapped tree recovers only
//!   while rested — and the weeping (`◌`) turns
//!   it, so a rested, weeping tree flows richer
//!   than it was: its ceiling itself rises.
//! * **The glide is the spectacle.** A glider
//!   climbs a launch tree (`↟`), height building
//!   as it climbs, then spreads its membrane
//!   and glides (`⌒`) in a straight descending
//!   line — several cells a step, height traded
//!   for distance — to a target tree. Landing
//!   accuracy and colony cohesion are measured;
//!   a long, clean landing is the payoff moment.
//!   When sap is thin, bark-stripping (`▦`) for
//!   insects is the second food.
//! * **Nocturnal, with daily torpor.** Night is
//!   the peak, dusk close behind, dawn a stir;
//!   the day is spent in leaf nests in torpor —
//!   body temperature genuinely drops, and
//!   rewarming at dusk costs belly and fat
//!   before anyone glides. Heat sends the
//!   colony to nest shade (`♨`); frost drops it
//!   into torpor recovery (~540 ticks) that
//!   outlasts the front.
//! * **Witness the glide.** Watch a glide land
//!   or a licking bout finish from three to
//!   seven cells off, not sprinting, and it
//!   pays, scaled by those out, those gliding,
//!   sap richness, pouch joeys, and a night
//!   bonus — confidence-gated (≥200), one paid
//!   witnessing per 900 ticks. Sprint within
//!   five cells, or crowd within two, and every
//!   glider out freezes and scatters into its
//!   nest and vanishes from the renderers,
//!   pouch joeys hiding with their mothers;
//!   crowding pays nothing, ever. Five coats,
//!   grey to golden; joeys inherit coat and
//!   rank; ranks Canopy Stranger to Glider
//!   Keeper; gatherings of five-plus out
//!   together and cohesive are announced. F24
//!   toggles the marks (F1-F23 are all taken).
//!
//! Pure arithmetic over water depth, moisture,
//! flora density, flame, sun phase, and front:
//! the same night always raises the same
//! colony, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most sugar gliders (all stages) alive.
pub const SUGAR_GLIDER_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const SUGAR_GLIDER_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const SUGAR_GLIDER_JOEY_TICKS: u32 = 1_200;
/// Ticks a young-at-foot grows to adult.
pub const SUGAR_GLIDER_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const SUGAR_GLIDER_ADULT_TICKS: u32 = 6_000;
/// Ticks between slow climbing steps along
/// the ground and trunk.
pub const SUGAR_GLIDER_STEP_TICKS: u64 = 10;
/// Ticks climbing a launch tree before the
/// glide: height builds the whole way up.
pub const SUGAR_GLIDER_CLIMB_TICKS: u32 = 30;
/// Cells one glide step covers: a membrane
/// trades height for distance, fast.
pub const SUGAR_GLIDER_GLIDE_CELLS: u32 = 3;
/// Height a glide step spends.
pub const SUGAR_GLIDER_GLIDE_DROP: u8 = 2;
/// Launch height cap a climb builds toward.
pub const SUGAR_GLIDER_HEIGHT_MAX: u8 = 9;
/// Ticks one sap-licking bout lasts if the
/// tree holds out that long.
pub const SUGAR_GLIDER_LICK_TICKS: u32 = 72;
/// Ticks between individual licks in a bout.
pub const SUGAR_GLIDER_LICK_STEP_TICKS: u64 = 6;
/// Ticks one bark-stripping session lasts.
pub const SUGAR_GLIDER_BARK_TICKS: u32 = 48;
/// Ticks lining a leaf nest.
pub const SUGAR_GLIDER_NEST_TICKS: u32 = 24;
/// Base ticks of day torpor in a leaf nest;
/// rank stretches it so the canopy does not
/// wake all at once.
pub const SUGAR_GLIDER_TORPOR_TICKS: u32 = 160;
/// Body temperature (whole °C) awake.
pub const SUGAR_GLIDER_TEMP_AWAKE: u8 = 36;
/// Body temperature floor in daily torpor.
pub const SUGAR_GLIDER_TEMP_TORPOR: u8 = 18;
/// Body temperature a glider must rewarm to
/// before it will glide again.
pub const SUGAR_GLIDER_TEMP_READY: u8 = 34;
/// Base ticks scattered in the nest, vanished
/// after an alarm.
pub const SUGAR_GLIDER_SCATTER_TICKS: u32 = 150;
/// Witness ticks three-to-seven cells from
/// the centroid that earn payout.
pub const SUGAR_GLIDER_WITNESS_TICKS: u32 = 20;
/// Gliders out together that make a gathering.
pub const SUGAR_GLIDER_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const SUGAR_GLIDER_GATHERING_COOLDOWN: u32 = 900;
/// Ticks after an alarm before the next.
pub const SUGAR_GLIDER_ALARM_COOLDOWN: u32 = 320;
/// Weeping strength that rewards the head.
pub const SUGAR_GLIDER_WEEPING_MIN: u8 = 4;
/// Field strength cap.
pub const SUGAR_GLIDER_MAX: u8 = 9;
/// Sap stock worth gliding for.
pub const SUGAR_GLIDER_SAP_MIN: u8 = 3;
/// Sap stock that reads as rich.
pub const SUGAR_GLIDER_SAP_RICH: u8 = 5;
/// Most sap trees tapped.
pub const SUGAR_GLIDER_TREE_CAP: u32 = 12;
/// Most home trees among them: the addresses
/// the colony homes to.
pub const SUGAR_GLIDER_HOME_TREE_CAP: u32 = 3;
/// Nest strength that still reads fresh.
pub const SUGAR_GLIDER_NEST_OPEN: u8 = 5;
/// Base points a witnessed bout pays.
pub const SUGAR_GLIDER_BOUT_POINTS: u32 = 12;
/// Anti-farm gate: one paid witnessing per
/// long while.
pub const SUGAR_GLIDER_PAID_COOLDOWN: u32 = 900;
/// Ticks of frost torpor recovery after
/// frost: the colony rewarms slowly, and the
/// recovery outlasts the front.
pub const SUGAR_GLIDER_FROST_RECOVERY: u32 = 540;
/// Breeding cycle length.
pub const SUGAR_GLIDER_BREEDING_TICKS: u64 = 1_800;
/// Belly cap.
pub const SUGAR_GLIDER_BELLY_MAX: u8 = 9;
/// Territory confidence a witnessed glide or
/// bout needs before it pays.
pub const SUGAR_GLIDER_CONFIDENCE_MIN: u32 = 200;
/// Heat load cap.
pub const SUGAR_GLIDER_HEAT_MAX: u32 = 100;
/// Heat load that forces torpor rest.
pub const SUGAR_GLIDER_HEAT_FLUSH_AT: u32 = 70;
/// Heat load low enough to wake for.
pub const SUGAR_GLIDER_HEAT_COOL: u32 = 20;
/// Heat one lick of sap adds.
pub const SUGAR_GLIDER_HEAT_PER_LICK: u32 = 2;
/// Fat reserve cap: the bank a well-fed adult
/// carries against lean sap and rewarming.
pub const SUGAR_GLIDER_FAT_MAX: u8 = 9;

/// The five coats of the canopy, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SugarGliderCoat {
    #[default]
    Grey,
    SilverGrey,
    SandyGrey,
    Cream,
    Golden,
}

impl SugarGliderCoat {
    pub const ALL: [Self; 5] = [
        Self::Grey,
        Self::SilverGrey,
        Self::SandyGrey,
        Self::Cream,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grey => "grey sugar glider",
            Self::SilverGrey => "silver-grey sugar glider",
            Self::SandyGrey => "sandy-grey sugar glider",
            Self::Cream => "cream sugar glider",
            Self::Golden => "golden sugar glider",
        }
    }

    /// Coat colour (r, g, b): canopy greys
    /// through to the rare golden.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Grey => (120, 125, 135),
            Self::SilverGrey => (175, 180, 190),
            Self::SandyGrey => (145, 125, 105),
            Self::Cream => (220, 205, 180),
            Self::Golden => (238, 195, 85),
        }
    }

    /// Contact-call pitch as a MIDI-ish note:
    /// the golden calls high, the sandy-grey low.
    #[must_use]
    pub const fn call_note(self) -> u8 {
        match self {
            Self::Grey => 52,
            Self::SilverGrey => 55,
            Self::SandyGrey => 49,
            Self::Cream => 58,
            Self::Golden => 62,
        }
    }

    /// Points one witnessed bout or glide by
    /// this coat earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::Grey => 7,
            Self::SilverGrey => 10,
            Self::SandyGrey => 12,
            Self::Cream => 14,
            Self::Golden => 24,
        }
    }

    /// Bonus for witnessing this coat mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.bout_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Cream,
            4..=7 => Self::SandyGrey,
            8..=12 => Self::SilverGrey,
            _ => Self::Grey,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SugarGliderStage {
    /// In the pouch: the joey.
    #[default]
    Joey,
    /// Young at foot, climbing beside mother.
    Juvenile,
    Adult,
}

impl SugarGliderStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "sugar glider",
        }
    }
}

/// What one sugar glider is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SugarGliderBehavior {
    #[default]
    Resting,
    /// Climbing a launch tree, height building,
    /// or climbing toward the next sap tree.
    Climbing,
    /// Membrane spread, gliding in a straight
    /// descending line to the target tree.
    Gliding,
    /// Licking sap at a tapped tree.
    Licking,
    /// Stripping bark for insects when the sap
    /// runs thin.
    BarkStripping,
    /// Lining a leaf nest.
    NestLining,
    /// Daily torpor in a leaf nest: body
    /// temperature dropped, rewarming owed.
    Torpor,
    /// Nest-shade rest against a heatwave.
    ShadeResting,
    /// Alarmed: frozen, scattered into the nest.
    Scattered,
    /// Frost torpor, outlasting the front.
    Huddle,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SugarGlider {
    pub pos: Point,
    pub coat: SugarGliderCoat,
    pub stage: SugarGliderStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// females carry the joeys.
    pub male: bool,
    /// Canopy rank, higher leads: joeys inherit
    /// their mother's.
    pub rank: u8,
    pub behavior: SugarGliderBehavior,
    /// Belly load: sap and insects fill it, the
    /// pouch, torpor rewarming, and the hours
    /// drain it.
    pub belly: u8,
    /// Heat load from the sap: licks raise it,
    /// torpor and shade lower it.
    pub heat: u32,
    /// Body temperature in whole °C: drops in
    /// daily torpor, rewarmed at dusk at a cost.
    pub body_temp: u8,
    /// Height in the canopy: builds while
    /// climbing a launch tree, spent gliding.
    pub height: u8,
    /// Sap tree this glider is at, climbing
    /// toward, or gliding to.
    pub target: Point,
    /// Tree the current glide launched from.
    pub launch_from: Point,
    /// Distance the current/last glide set out
    /// to cover, in cells.
    pub glide_distance: u32,
    /// Steps the current glide has taken.
    pub glide_steps: u32,
    /// Cells short of the target tree the last
    /// landing fell: zero is a clean landing.
    pub landing_error: u32,
    /// Ticks left in a licking bout.
    pub lick_ticks_left: u32,
    /// Licks spent in the current bout.
    pub bout_licks: u32,
    /// Sap stock when the bout began: its
    /// richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this glider next feeds.
    pub bout_timer: u32,
    /// Ticks left climbing / bark-stripping /
    /// nest-lining / in torpor / scattered, by
    /// state.
    pub state_ticks: u32,
    /// Ticks until this glider next glides.
    pub glide_timer: u32,
    /// Ticks until this glider next lines its
    /// nest.
    pub nest_timer: u32,
    /// Lifetime scatters into the nest.
    pub scatter_total: u32,
    /// Lifetime licks of sap.
    pub lick_total: u32,
    /// Lifetime completed licking bouts.
    pub bout_total: u32,
    /// Lifetime completed glides.
    pub glide_total: u32,
    /// Lifetime insects taken stripping bark.
    pub insect_total: u32,
    /// Lifetime torpor rests.
    pub rest_total: u32,
    /// Nest cell of this adult's own leaf nest:
    /// refuge, shade, torpor bed, and the
    /// scatter destination.
    pub nest: Point,
    /// Leaf layers lined into that nest: each
    /// completed lining deepens it by one.
    pub nest_depth: u8,
    /// Fat reserve: surplus sap banked, burned
    /// rewarming from torpor and riding out a
    /// low belly.
    pub fat_reserve: u8,
}

impl Default for SugarGlider {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: SugarGliderCoat::default(),
            stage: SugarGliderStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: SugarGliderBehavior::default(),
            belly: 5,
            heat: 15,
            body_temp: SUGAR_GLIDER_TEMP_AWAKE,
            height: 0,
            target: Point::default(),
            launch_from: Point::default(),
            glide_distance: 0,
            glide_steps: 0,
            landing_error: 0,
            lick_ticks_left: 0,
            bout_licks: 0,
            bout_richness: 0,
            bout_timer: 120,
            state_ticks: 0,
            glide_timer: 300,
            nest_timer: 300,
            scatter_total: 0,
            lick_total: 0,
            bout_total: 0,
            glide_total: 0,
            insect_total: 0,
            rest_total: 0,
            nest: Point::default(),
            nest_depth: 0,
            fat_reserve: 3,
        }
    }
}

/// Landscape snapshots one sugar glider tick
/// reads.
#[derive(Clone, Copy)]
pub struct SugarGliderFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl SugarGliderFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Canopy strength of one cell.
///
/// Firm ground under some cover is home:
/// wattle and eucalypt stand, leaf nests stay
/// cool enough for torpor, and the colony
/// holds. Standing water drowns a sap tree
/// and flame is nothing to a glider.
#[must_use]
pub fn sugar_glider_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = 2 + i32::from(density) / 2
        + i32::from(moisture) / 2
        - i32::from(depth);
    u8::try_from(score.clamp(0, i32::from(SUGAR_GLIDER_MAX)))
        .unwrap_or(SUGAR_GLIDER_MAX)
}

/// How readily the canopy is out, permille.
///
/// Sugar gliders are nocturnal: night is the
/// peak, dusk close behind, dawn a stir, and
/// the day spent in daily torpor in leaf
/// nests. Heatwave thins them toward nest
/// shade; frost shuts the canopy down outright
/// into torpor recovery.
#[must_use]
pub const fn sugar_glider_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 950,
        Front::LeafFall | Front::Fog => 900,
        Front::Rain => 700,
        Front::Heatwave => 350,
        Front::Gale => 450,
        Front::Storm => 300,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 850,
        SunPhase::Dawn => 450,
        SunPhase::Day => 80,
    };
    front_share * phase_share / 1_000
}

/// How strongly one sap tree calls.
///
/// Sap stock first, a home tree's familiarity
/// second, distance last. A home tree further
/// off out-calls a stranger underfoot, which
/// is the whole point of having addresses —
/// and a glider can simply glide the gap.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock is a u8 and dist is clamped"
)]
pub const fn sugar_glider_sap_tree_call(
    stock: u8,
    home_tree: bool,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 10 + if home_tree { 25 } else { 0 }
        - (clamped as i32)
}

/// Cooling rate while in torpor or shade, in
/// heat shed per hundred ticks.
#[must_use]
pub const fn sugar_glider_cooling_rate() -> u32 {
    50
}

/// Whether the head provokes the scatter.
///
/// Sprinting past within five cells or
/// creeping within two reads as a predator:
/// every glider out freezes and scatters into
/// its nest and waits it out. A quiet player
/// three to seven cells from the centroid, not
/// sprinting, is tolerated and can witness the
/// gliding and the licking.
#[must_use]
pub const fn sugar_glider_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the sugar glider engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SugarGliderEvent {
    /// A joey arrived in a pouch.
    Born { coat: SugarGliderCoat },
    /// A young-at-foot matured.
    Matured {
        coat: SugarGliderCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch to foot,
    /// witnessed or not.
    Emerged {
        coat: SugarGliderCoat,
        witnessed: bool,
        points: u32,
    },
    /// The colony out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// A glider settled at a sap tree and began
    /// a licking bout.
    LickingStarted { coat: SugarGliderCoat },
    /// A witnessed licking bout paid.
    BoutWitnessed {
        coat: SugarGliderCoat,
        out_count: u32,
        licks: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or unpaid.
    BoutDone {
        coat: SugarGliderCoat,
        licks: u32,
        richness: u8,
    },
    /// A sap tree was tapped out to nothing.
    SapTreeTappedOut { coat: SugarGliderCoat },
    /// A glide landed, witnessed and paid or
    /// not: distance covered and landing error.
    Glided {
        coat: SugarGliderCoat,
        witnessed: bool,
        points: u32,
        distance: u32,
        landing_error: u32,
    },
    /// A bark-stripping session finished.
    BarkStripped {
        coat: SugarGliderCoat,
        insects: u32,
    },
    /// An adult lined a fresh leaf nest.
    NestLined { coat: SugarGliderCoat },
    /// The alarm: everyone freezes and scatters
    /// into the nests.
    Alarm { count: u32 },
    /// Scattered gliders re-emerged and resumed.
    Reemerged { count: u32 },
    /// Heat sent the colony to nest shade.
    ShadeRest { count: u32 },
    /// Frost torpor took the colony.
    Huddle { count: u32 },
    /// The head crossed weeping sap.
    WeepingHit { strength: u8 },
}

/// The canopy's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/frost/weeping latches, like neighbouring engines"
)]
#[serde(default)]
pub struct SugarGliderEngine {
    /// Sugar glider marks visible (F24 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Canopy strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Sap stock per cell: tapped lick by lick,
    /// recovering only while rested.
    pub sap_trees: Vec<u8>,
    /// Sap stock ceiling per cell: what a rested
    /// tree recovers toward; weeping raises it.
    pub sap_base: Vec<u8>,
    /// Home-tree flag per cell.
    pub home_tree: Vec<u8>,
    /// Leaf nest strength per cell.
    pub nests: Vec<u8>,
    /// Weeping sap per cell: tapping drops it,
    /// and a rested weeping tree flows richer.
    pub weeping: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<SugarGlider>,
    /// Whether the founding colony seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Gliders currently out in the canopy.
    pub out_count: u32,
    /// Climbing plus nest-lining: out and about,
    /// not yet feeding or gliding.
    pub foraging_count: u32,
    pub climbing_count: u32,
    pub gliding_count: u32,
    pub licking_count: u32,
    pub barking_count: u32,
    pub nest_lining_count: u32,
    pub torpor_count: u32,
    pub scattered_count: u32,
    pub shade_count: u32,
    /// Joeys currently riding in a pouch.
    pub pouch_count: u32,
    /// Gliders scattered into the nests.
    pub alarmed_count: u32,
    /// Colony cohesion permille: share of the
    /// grown colony within seven cells of the
    /// centroid.
    pub cohesion: u32,
    /// Territory confidence permille, from rich
    /// sap trees, fresh nests, and those out.
    pub confidence: u32,
    /// Colony centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Mean fat reserve of adults.
    pub mean_fat: u32,
    /// Mean body temperature of adults (°C):
    /// the torpor dial, visible in the HUD.
    pub mean_body_temp: u32,
    /// Mean heat load of adults.
    pub mean_heat: u32,
    /// Highest heat load among adults.
    pub max_heat: u32,
    /// Cooling rate in torpor/shade, heat shed
    /// per hundred ticks.
    pub cooling_rate: u32,
    /// Witness ticks kept toward a payoff.
    pub witness_ticks: u32,
    /// Ticks of frost torpor recovery left.
    pub frost_recovery: u32,
    /// Whether a glide/bout is being witnessed
    /// beside the head.
    pub watching: bool,
    /// Whether heat has sent the colony to nest
    /// shade this tick.
    pub heat_shade: bool,
    /// Weeping strength under the head.
    pub head_weeping: u8,
    /// Rich sap-tree cells as of last tick.
    pub rich_trees: u32,
    pub tree_cells: u32,
    pub home_trees: u32,
    /// Fresh nest cells as of last tick.
    pub open_nests: u32,
    pub nest_cells: u32,
    pub weeping_cells: u32,
    pub habitat_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub gatherings: u32,
    pub climbs: u32,
    pub glides: u32,
    pub witnessed_glides: u32,
    pub glide_distance_total: u32,
    pub clean_landings: u32,
    pub lick_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub licks_taken: u32,
    pub trees_tapped_out: u32,
    pub bark_sessions: u32,
    pub insects_taken: u32,
    pub nest_linings: u32,
    pub torpor_rests: u32,
    pub rewarm_ticks: u32,
    pub alarms: u32,
    pub scatters: u32,
    pub reemergences: u32,
    pub foraging_ticks: u32,
    pub gliding_ticks: u32,
    pub licking_ticks: u32,
    pub torpor_ticks: u32,
    pub pouch_ticks: u32,
    pub shade_sessions: u32,
    pub huddles: u32,
    pub head_weeping_ticks: u32,
    pub peak_gliding: u32,
    pub peak_licking: u32,
    pub peak_torpor: u32,
    pub peak_scattered: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    /// Fat banked by well-fed adults.
    pub fat_stored: u32,
    /// Fat burned rewarming / riding out a low
    /// belly.
    pub fat_burned: u32,
    /// Pouch joeys that hid in the nest with
    /// their mother under alarm.
    pub joey_hides: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid witnessing per
    /// long while.
    paid_gate: u32,
    was_shade: bool,
    was_frost: bool,
    was_on_weeping: bool,
}

impl Default for SugarGliderEngine {
    #[expect(
        clippy::too_many_lines,
        reason = "ledger defaults, like neighbouring engines"
    )]
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            sap_trees: Vec::new(),
            sap_base: Vec::new(),
            home_tree: Vec::new(),
            nests: Vec::new(),
            weeping: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            joeys: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            foraging_count: 0,
            climbing_count: 0,
            gliding_count: 0,
            licking_count: 0,
            barking_count: 0,
            nest_lining_count: 0,
            torpor_count: 0,
            scattered_count: 0,
            shade_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            mean_fat: 0,
            mean_body_temp: u32::from(SUGAR_GLIDER_TEMP_AWAKE),
            mean_heat: 0,
            max_heat: 0,
            cooling_rate: sugar_glider_cooling_rate(),
            witness_ticks: 0,
            frost_recovery: 0,
            watching: false,
            heat_shade: false,
            head_weeping: 0,
            rich_trees: 0,
            tree_cells: 0,
            home_trees: 0,
            open_nests: 0,
            nest_cells: 0,
            weeping_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            climbs: 0,
            glides: 0,
            witnessed_glides: 0,
            glide_distance_total: 0,
            clean_landings: 0,
            lick_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            licks_taken: 0,
            trees_tapped_out: 0,
            bark_sessions: 0,
            insects_taken: 0,
            nest_linings: 0,
            torpor_rests: 0,
            rewarm_ticks: 0,
            alarms: 0,
            scatters: 0,
            reemergences: 0,
            foraging_ticks: 0,
            gliding_ticks: 0,
            licking_ticks: 0,
            torpor_ticks: 0,
            pouch_ticks: 0,
            shade_sessions: 0,
            huddles: 0,
            head_weeping_ticks: 0,
            peak_gliding: 0,
            peak_licking: 0,
            peak_torpor: 0,
            peak_scattered: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            peak_confidence: 0,
            toggles: 0,
            fat_stored: 0,
            fat_burned: 0,
            joey_hides: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            paid_gate: 0,
            was_shade: false,
            was_frost: false,
            was_on_weeping: false,
        }
    }
}

/// Deterministic cell hash: same night, same
/// colony.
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

impl SugarGliderEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding colony
    /// re-seeded on the next tick's real ground.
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
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.population = population;
        self.generated = generated;
        let cells = self.cells();
        self.habitat = vec![0; cells];
        self.sap_trees = vec![0; cells];
        self.sap_base = vec![0; cells];
        self.home_tree = vec![0; cells];
        self.nests = vec![0; cells];
        self.weeping = vec![0; cells];
    }

    /// Whether the fields are sized yet.
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.habitat.is_empty() && self.width > 0
    }

    fn field_at(&self, field: &[u8], point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| field.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn habitat_at(&self, point: Point) -> u8 {
        self.field_at(&self.habitat, point)
    }

    #[must_use]
    pub fn sap_at(&self, point: Point) -> u8 {
        self.field_at(&self.sap_trees, point)
    }

    #[must_use]
    pub fn is_home_tree(&self, point: Point) -> bool {
        self.field_at(&self.home_tree, point) > 0
    }

    #[must_use]
    pub fn nest_at(&self, point: Point) -> u8 {
        self.field_at(&self.nests, point)
    }

    #[must_use]
    pub fn weeping_at(&self, point: Point) -> u8 {
        self.field_at(&self.weeping, point)
    }

    /// Whether the glider at a cell reads
    /// through flora (adults, and any gliding,
    /// licking, or bark-stripping).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == SugarGliderStage::Adult
                || matches!(
                    s.behavior,
                    SugarGliderBehavior::Gliding
                        | SugarGliderBehavior::Licking
                        | SugarGliderBehavior::BarkStripping
                )
        })
    }

    /// The individual at a cell, adults first. A
    /// joey in the pouch rides at its mother's
    /// cell and is not shown separately; a
    /// torpid, scattered, or frost-huddled
    /// glider is not shown either — vanished
    /// into the nest is vanished.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<SugarGlider> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != SugarGliderBehavior::Pouch
                    && s.behavior != SugarGliderBehavior::Huddle
                    && s.behavior != SugarGliderBehavior::Scattered
                    && s.behavior != SugarGliderBehavior::Torpor
            })
            .max_by_key(|s| match s.stage {
                SugarGliderStage::Adult => 2,
                SugarGliderStage::Juvenile => 1,
                SugarGliderStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: SugarGliderCoat,
        stage: SugarGliderStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex and
    /// canopy rank. Higher ranks feed and glide
    /// sooner and scatter longer.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: SugarGliderCoat,
        stage: SugarGliderStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < SUGAR_GLIDER_POPULATION_CAP {
            self.population.push(SugarGlider {
                pos,
                coat,
                stage,
                male,
                rank,
                target: pos,
                launch_from: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 18,
                glide_timer: 160
                    + u32::from(9u8.saturating_sub(rank)) * 60,
                nest_timer: 60
                    + u32::from(9u8.saturating_sub(rank)) * 40,
                nest: pos,
                nest_depth: rank % 4,
                ..SugarGlider::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(&mut self, which: u8, pos: Point, strength: u8) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let strength = strength.min(SUGAR_GLIDER_MAX);
        match which {
            0 => {
                if let Some(cell) = self.sap_trees.get_mut(idx) {
                    *cell = strength;
                }
                if let Some(cell) = self.sap_base.get_mut(idx) {
                    *cell = (*cell).max(strength);
                }
            },
            1 => {
                if let Some(cell) = self.home_tree.get_mut(idx) {
                    *cell = u8::from(strength > 0);
                }
            },
            2 => {
                if let Some(cell) = self.nests.get_mut(idx) {
                    *cell = strength;
                }
            },
            _ => {
                if let Some(cell) = self.weeping.get_mut(idx) {
                    *cell = strength;
                }
            },
        }
        self.generated = true;
    }

    /// Stage a sap tree directly.
    pub fn add_sap_tree(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a home sap tree directly: sap stock
    /// plus the address flag.
    pub fn add_home_tree(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
        self.stage_field(1, pos, 1);
    }

    /// Stage a leaf nest directly.
    pub fn add_nest(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage weeping sap directly.
    pub fn add_weeping(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / SUGAR_GLIDER_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &SugarGliderFields<'_>, idx: usize) -> u8 {
        sugar_glider_habitat_strength(
            SugarGliderFields::get(fields.depth, idx),
            SugarGliderFields::get(fields.moisture, idx),
            SugarGliderFields::get(fields.density, idx),
            SugarGliderFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<SugarGlider> {
        self.population
            .iter()
            .filter(|s| s.stage == SugarGliderStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the grown colony.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&SugarGlider> = self
            .population
            .iter()
            .filter(|s| s.stage != SugarGliderStage::Joey)
            .collect();
        if grown.is_empty() {
            self.leader_rank = 0;
            self.cohesion = 0;
            return;
        }
        let n = u32::try_from(grown.len()).unwrap_or(1).max(1);
        let sum_x: u32 =
            grown.iter().map(|s| u32::from(s.pos.x)).sum();
        let sum_y: u32 =
            grown.iter().map(|s| u32::from(s.pos.y)).sum();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board coords fit u16"
        )]
        {
            self.centroid = Point {
                x: (sum_x / n) as u16,
                y: (sum_y / n) as u16,
            };
        }
        let near = grown
            .iter()
            .filter(|s| manhattan(s.pos, self.centroid) <= 7)
            .count();
        self.cohesion =
            u32::try_from(near).unwrap_or(0) * 1_000 / n;
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
    }

    /// Tap the sap trees spaced over the best
    /// ground — the first few of them home
    /// trees with leaf nests already lined —
    /// then the founding colony around the home
    /// tree, joeys in pouches, so the canopy is
    /// visible from the first night.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &SugarGliderFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 4)
            .collect();
        if ranked.is_empty() {
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        9u8.saturating_sub(SugarGliderFields::get(
                            fields.moisture,
                            idx,
                        )),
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
                cell_hash(self.seed, point.x, point.y, 0x5A9),
            )
        });
        let home_idx = ranked
            .iter()
            .find(|&&(_, idx)| {
                let point = self.point_of(idx);
                point.x >= 3
                    && point.y >= 3
                    && point.x + 3 < self.width
                    && point.y + 3 < self.height
            })
            .or_else(|| ranked.first())
            .map(|&(_, idx)| idx);
        let Some(home_idx) = home_idx else {
            return;
        };
        let home = self.point_of(home_idx);
        let mut tree_points = vec![home];
        self.add_home_tree(home, 9);
        self.add_nest(home, 6);
        self.add_weeping(home, 4);
        for &(_, idx) in &ranked {
            if tree_points.len()
                >= usize::try_from(SUGAR_GLIDER_TREE_CAP)
                    .unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if tree_points
                .iter()
                .any(|&m| manhattan(m, point) < 3)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x5AA);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            if tree_points.len()
                < usize::try_from(SUGAR_GLIDER_HOME_TREE_CAP)
                    .unwrap_or(3)
            {
                self.add_home_tree(point, stock);
                self.add_nest(point, 6);
            } else {
                self.add_sap_tree(point, stock);
            }
            tree_points.push(point);
        }
        let offsets: [(i32, i32); 11] = [
            (0, 0),
            (1, 0),
            (-1, 1),
            (2, 1),
            (-2, -1),
            (1, -2),
            (-1, -2),
            (0, 2),
            (2, -1),
            (-2, 2),
            (3, 0),
        ];
        let stages = [
            SugarGliderStage::Adult,
            SugarGliderStage::Adult,
            SugarGliderStage::Adult,
            SugarGliderStage::Adult,
            SugarGliderStage::Adult,
            SugarGliderStage::Adult,
            SugarGliderStage::Juvenile,
            SugarGliderStage::Juvenile,
            SugarGliderStage::Joey,
            SugarGliderStage::Joey,
            SugarGliderStage::Joey,
        ];
        for (i, stage) in stages.iter().enumerate() {
            let (dx, dy) = offsets[i];
            let (Ok(nx), Ok(ny)) = (
                u16::try_from(i32::from(home.x) + dx),
                u16::try_from(i32::from(home.y) + dy),
            ) else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x5AB);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(SugarGlider {
                pos: point,
                coat: SugarGliderCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                target: home,
                launch_from: point,
                belly: 5 + u8::try_from(roll % 4).unwrap_or(0),
                heat: 10
                    + u32::try_from(roll % 20).unwrap_or(0),
                behavior: if *stage == SugarGliderStage::Joey {
                    SugarGliderBehavior::Pouch
                } else {
                    SugarGliderBehavior::Resting
                },
                bout_timer: 20
                    + u32::try_from(i.min(9)).unwrap_or(9) * 18,
                glide_timer: 160
                    + u32::try_from(i.min(9)).unwrap_or(9) * 60,
                nest_timer: 60
                    + u32::try_from(i.min(9)).unwrap_or(9) * 40,
                nest: point,
                nest_depth: 2,
                fat_reserve: 2
                    + u8::try_from(roll % 5).unwrap_or(0),
                ..SugarGlider::default()
            });
        }
        self.refresh_metrics();
    }
}

impl SugarGliderEngine {
    /// Whether this glider is out right now:
    /// grown, warm, awake, and the hour is kind.
    /// `Torpor` is most of a glider's day and
    /// never counts as out.
    fn is_out(&self, glider: &SugarGlider) -> bool {
        glider.stage != SugarGliderStage::Joey
            && self.activity >= 300
            && glider.body_temp >= SUGAR_GLIDER_TEMP_READY
            && matches!(
                glider.behavior,
                SugarGliderBehavior::Climbing
                    | SugarGliderBehavior::Gliding
                    | SugarGliderBehavior::Licking
                    | SugarGliderBehavior::BarkStripping
                    | SugarGliderBehavior::NestLining
                    | SugarGliderBehavior::Resting
            )
    }

    /// The sap tree this glider homes to: the
    /// strongest call among trees with stock
    /// worth gliding for, within reach of the
    /// colony's centre, and not the tree it is
    /// already standing in when `exclude` is set
    /// (a glide needs somewhere to go).
    fn preferred_tree(
        &self,
        from: Point,
        exclude: Option<Point>,
    ) -> Option<(Point, u8)> {
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.sap_trees.iter().enumerate() {
            if stock < SUGAR_GLIDER_SAP_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if exclude == Some(point)
                || manhattan(point, self.centroid) > 12
            {
                continue;
            }
            let dist = manhattan(point, from);
            let home_tree =
                self.home_tree.get(idx).copied().unwrap_or(0) > 0;
            let call =
                sugar_glider_sap_tree_call(stock, home_tree, dist);
            if best.is_none_or(|(c, _, _)| call > c) {
                best = Some((call, point, stock));
            }
        }
        best.map(|(_, point, stock)| (point, stock))
    }

    /// The tree a glide aims for: a glider
    /// climbs for distance, so among worthwhile
    /// trees within one glide's reach it prefers
    /// the far rich one over the stranger
    /// underfoot — height is only worth building
    /// if the membrane gets to spend it. Falls
    /// back to the ordinary call when nothing is
    /// far enough to glide to.
    fn glide_target(&self, from: Point) -> Option<Point> {
        let mut best: Option<(i32, Point)> = None;
        for (idx, &stock) in self.sap_trees.iter().enumerate() {
            if stock < SUGAR_GLIDER_SAP_MIN {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if !(6..=12).contains(&dist)
                || manhattan(point, self.centroid) > 12
            {
                continue;
            }
            let home_tree =
                self.home_tree.get(idx).copied().unwrap_or(0) > 0;
            #[expect(
                clippy::cast_possible_wrap,
                reason = "dist is capped at 12 above"
            )]
            let score = i32::from(stock) * 10
                + if home_tree { 25 } else { 0 }
                + dist as i32 * 4;
            if best.is_none_or(|(c, _)| score > c) {
                best = Some((score, point));
            }
        }
        best.map(|(_, point)| point).or_else(|| {
            self.preferred_tree(from, Some(from))
                .map(|(point, _)| point)
        })
    }

    /// Nearest strong cell of a field.
    fn nearest_field(
        &self,
        field: &[u8],
        from: Point,
        min: u8,
    ) -> Option<Point> {
        let mut best: Option<(u32, Point)> = None;
        for (idx, &strength) in field.iter().enumerate() {
            if strength < min {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// One step toward a target, larger axis
    /// first: a glide is a straight descending
    /// line, not a wander.
    fn step_toward(&self, from: Point, to: Point) -> Point {
        if from == to {
            return from;
        }
        let dx = i32::from(to.x) - i32::from(from.x);
        let dy = i32::from(to.y) - i32::from(from.y);
        let (sx, sy) = if dx.abs() >= dy.abs() && dx != 0 {
            (dx.signum(), 0)
        } else {
            (0, dy.signum())
        };
        let (Ok(nx), Ok(ny)) = (
            u16::try_from(i32::from(from.x) + sx),
            u16::try_from(i32::from(from.y) + sy),
        ) else {
            return from;
        };
        let next = Point { x: nx, y: ny };
        if self.interior(next) { next } else { from }
    }

    /// Territory confidence from rich sap trees,
    /// fresh nests, and those out.
    fn refresh_confidence(&mut self) {
        self.rich_trees = u32::try_from(
            self.sap_trees
                .iter()
                .filter(|&&c| c >= SUGAR_GLIDER_SAP_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.open_nests = u32::try_from(
            self.nests
                .iter()
                .filter(|&&c| c >= SUGAR_GLIDER_NEST_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_trees * 50
            + self.open_nests * 30
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one glider into daily torpor in its
    /// leaf nest.
    fn start_torpor(&mut self, i: usize) {
        let glider = &mut self.population[i];
        glider.behavior = SugarGliderBehavior::Torpor;
        glider.lick_ticks_left = 0;
        glider.height = 0;
        glider.state_ticks =
            SUGAR_GLIDER_TORPOR_TICKS + u32::from(glider.rank) * 12;
        glider.rest_total = glider.rest_total.saturating_add(1);
        self.torpor_rests = self.torpor_rests.saturating_add(1);
    }

    /// One sugar glider tick: refresh the
    /// ground, age every stage, climb / glide /
    /// lick / strip bark / line nests / torpor /
    /// scatter as a colony, recover the rested
    /// sap trees, decay the nests. Deterministic
    /// throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, colony, torpor, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &SugarGliderFields<'_>,
    ) -> Vec<SugarGliderEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.sap_trees = vec![0; cells];
            self.sap_base = vec![0; cells];
            self.home_tree = vec![0; cells];
            self.nests = vec![0; cells];
            self.weeping = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity =
            sugar_glider_activity_permille(phase, front);
        self.cooling_rate = sugar_glider_cooling_rate();
        self.heat_shade =
            front == Front::Heatwave && phase != SunPhase::Night;
        for idx in 0..self.cells() {
            self.habitat[idx] = Self::habitat_of(fields, idx);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        self.gathering_cooldown =
            self.gathering_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.paid_gate = self.paid_gate.saturating_sub(1);
        self.frost_recovery =
            self.frost_recovery.saturating_sub(1);

        // Witness candidate from last tick's
        // counts: three to seven cells off, not
        // sprinting, three-plus out with a glide
        // in the air or licking under way.
        let head_dist = manhattan(head, self.centroid);
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && (self.gliding_count >= 1
                || self.licking_count >= 2)
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature, depart,
        // take a joey.
        let mut matured_now: Vec<SugarGliderCoat> = Vec::new();
        let mut emerged_now: Vec<SugarGliderCoat> = Vec::new();
        for glider in &mut self.population {
            glider.age = glider.age.saturating_add(1);
            match glider.stage {
                SugarGliderStage::Joey
                    if glider.age >= SUGAR_GLIDER_JOEY_TICKS =>
                {
                    glider.stage = SugarGliderStage::Juvenile;
                    glider.age = 0;
                    glider.behavior =
                        SugarGliderBehavior::Resting;
                    emerged_now.push(glider.coat);
                },
                SugarGliderStage::Juvenile
                    if glider.age
                        >= SUGAR_GLIDER_JUVENILE_TICKS =>
                {
                    glider.stage = SugarGliderStage::Adult;
                    glider.age = 0;
                    matured_now.push(glider.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == SugarGliderStage::Adult
                && s.age >= SUGAR_GLIDER_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == SugarGliderStage::Adult)
            .count();
        if adults_now > SUGAR_GLIDER_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    s.stage == SugarGliderStage::Adult
                })
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - SUGAR_GLIDER_ADULT_CAP;
            let mut drop: Vec<usize> =
                order.into_iter().take(excess).collect();
            drop.sort_unstable_by(|a, b| b.cmp(a));
            for i in drop {
                self.population.remove(i);
            }
        }
        self.refresh_metrics();
        self.refresh_confidence();
        for coat in emerged_now {
            self.emergences = self.emergences.saturating_add(1);
            let witnessed = self.watching
                && self.witness_ticks >= 10
                && self.open_nests >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.open_nests * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = SUGAR_GLIDER_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(SugarGliderEvent::Emerged {
                coat,
                witnessed,
                points,
            });
        }
        for coat in matured_now {
            self.matured = self.matured.saturating_add(1);
            let witnessed = manhattan(head, self.centroid) <= 8;
            let points = if witnessed {
                self.witnessed = self.witnessed.saturating_add(1);
                coat.mature_points()
            } else {
                0
            };
            events.push(SugarGliderEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a joey in season: into
        // the pouch, coat and rank inherited.
        let females = self
            .population
            .iter()
            .filter(|s| {
                s.stage == SugarGliderStage::Adult && !s.male
            })
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|s| s.stage == SugarGliderStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len()
                < SUGAR_GLIDER_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == SugarGliderStage::Adult && !s.male
                })
                .max_by_key(|s| s.rank)
                .copied()
        {
            let roll = cell_hash(
                self.seed,
                mother.pos.x,
                mother.pos.y,
                self.ticks,
            );
            self.population.push(SugarGlider {
                pos: mother.pos,
                coat: mother.coat,
                stage: SugarGliderStage::Joey,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: SugarGliderBehavior::Pouch,
                ..SugarGlider::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(SugarGliderEvent::Born {
                coat: mother.coat,
            });
        }

        // Frost torpor and heat shade: the canopy
        // goes quiet and stays quiet.
        let frost_refuge =
            self.activity == 0 && front == Front::Frost;
        if frost_refuge && !self.was_frost {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.huddles = self.huddles.saturating_add(1);
                self.frost_recovery =
                    SUGAR_GLIDER_FROST_RECOVERY;
                events.push(SugarGliderEvent::Huddle { count });
            }
        }
        self.was_frost = frost_refuge;
        if self.heat_shade && !self.was_shade {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != SugarGliderStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.shade_sessions =
                    self.shade_sessions.saturating_add(1);
                events.push(SugarGliderEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_shade;

        // The alarm: the nearest glider out
        // decides whether everyone freezes and
        // scatters into the nests. The glide or
        // bout in progress is lost; stillness is
        // the whole answer, and it pays nothing.
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && sugar_glider_alarm(dist, sprinting)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let s = self.population[i];
                if s.stage != SugarGliderStage::Joey
                    && !matches!(
                        s.behavior,
                        SugarGliderBehavior::Huddle
                            | SugarGliderBehavior::Scattered
                            | SugarGliderBehavior::Torpor
                            | SugarGliderBehavior::ShadeResting
                    )
                {
                    count += 1;
                    let mouth = self
                        .nearest_field(&self.nests.clone(), s.pos, 1)
                        .filter(|&m| {
                            manhattan(m, s.pos)
                                < manhattan(s.nest, s.pos)
                        })
                        .unwrap_or(s.nest);
                    let glider = &mut self.population[i];
                    glider.pos = mouth;
                    glider.behavior =
                        SugarGliderBehavior::Scattered;
                    glider.state_ticks =
                        SUGAR_GLIDER_SCATTER_TICKS
                            + u32::from(glider.rank) * 12;
                    glider.lick_ticks_left = 0;
                    glider.height = 0;
                    glider.scatter_total =
                        glider.scatter_total.saturating_add(1);
                }
            }
            // A pouch joey hides in the nest with
            // its mother, rejoining the pouch after
            // calm.
            for i in 0..self.population.len() {
                if self.population[i].stage
                    == SugarGliderStage::Joey
                    && self.population[i].behavior
                        != SugarGliderBehavior::Scattered
                {
                    let mother = self
                        .population
                        .iter()
                        .filter(|m| {
                            m.stage == SugarGliderStage::Adult
                                && !m.male
                        })
                        .min_by_key(|m| {
                            manhattan(m.pos, self.population[i].pos)
                        })
                        .map(|m| m.pos);
                    let joey = &mut self.population[i];
                    if let Some(pos) = mother {
                        joey.pos = pos;
                    }
                    joey.behavior =
                        SugarGliderBehavior::Scattered;
                    joey.state_ticks =
                        SUGAR_GLIDER_SCATTER_TICKS
                            + u32::from(joey.rank) * 12;
                    self.joey_hides =
                        self.joey_hides.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.scatters = self.scatters.saturating_add(count);
                self.alarm_cooldown =
                    SUGAR_GLIDER_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(SugarGliderEvent::Alarm { count });
            }
        }

        let canopy_out = self.activity >= 300
            && !self.heat_shade
            && self.frost_recovery == 0;
        let stepping =
            self.ticks.is_multiple_of(SUGAR_GLIDER_STEP_TICKS);
        let centroid = self.centroid;
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| {
                s.stage == SugarGliderStage::Adult && !s.male
            })
            .map(|s| s.pos)
            .collect();
        let mut reemerged_now = 0u32;
        let mut bouts_done: Vec<(SugarGliderCoat, u32, u8)> =
            Vec::new();
        let mut glides_done: Vec<(
            SugarGliderCoat,
            u32,
            u32,
            u8,
        )> = Vec::new();
        let mut tapped_out_now: Vec<SugarGliderCoat> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // The scatter runs first: frozen in the
            // nest, immobile, then a re-emerge.
            if s.behavior == SugarGliderBehavior::Scattered {
                let glider = &mut self.population[i];
                glider.state_ticks =
                    glider.state_ticks.saturating_sub(1);
                if glider.state_ticks == 0 {
                    glider.behavior =
                        if glider.stage == SugarGliderStage::Joey {
                            SugarGliderBehavior::Pouch
                        } else {
                            SugarGliderBehavior::Resting
                        };
                    self.reemergences =
                        self.reemergences.saturating_add(1);
                    reemerged_now += 1;
                }
                continue;
            }
            // Joeys ride in the pouch: pouch cell is
            // the nearest mother's cell, belly
            // growing on hers.
            if s.stage == SugarGliderStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let glider = &mut self.population[i];
                glider.behavior = SugarGliderBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, s.pos))
                {
                    glider.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && glider.belly < SUGAR_GLIDER_BELLY_MAX
                {
                    glider.belly += 1;
                }
                continue;
            }
            if frost_refuge || self.frost_recovery > 0 {
                // Frost, or the long torpor recovery
                // after it: cold and still in the
                // nest, body temperature falling.
                self.population[i].behavior =
                    SugarGliderBehavior::Huddle;
                if self.ticks.is_multiple_of(8) {
                    let glider = &mut self.population[i];
                    glider.body_temp = glider
                        .body_temp
                        .saturating_sub(1)
                        .max(SUGAR_GLIDER_TEMP_TORPOR);
                }
                continue;
            }
            if self.heat_shade {
                // Heat: back to the nest shade and
                // rest it off. Nobody glides now.
                let mouth = self
                    .nearest_field(&self.nests.clone(), s.pos, 1)
                    .unwrap_or(s.nest);
                if s.pos == mouth {
                    self.population[i].behavior =
                        SugarGliderBehavior::ShadeResting;
                    if self.ticks.is_multiple_of(2) {
                        self.population[i].heat =
                            self.population[i]
                                .heat
                                .saturating_sub(2);
                    }
                } else {
                    self.population[i].behavior =
                        SugarGliderBehavior::Climbing;
                    if stepping {
                        let next =
                            self.step_toward(s.pos, mouth);
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            // Daily torpor: body temperature drops
            // toward the floor and heat sheds; at
            // dusk the glider rewarms — paying belly
            // and fat for every degree — before it
            // will glide again. Torpor is not sleep:
            // the rewarm is real work.
            if s.behavior == SugarGliderBehavior::Torpor {
                self.torpor_ticks =
                    self.torpor_ticks.saturating_add(1);
                let glider = &mut self.population[i];
                if self.ticks.is_multiple_of(2) {
                    glider.heat = glider.heat.saturating_sub(1);
                }
                if canopy_out
                    && glider.body_temp < SUGAR_GLIDER_TEMP_AWAKE
                {
                    // Rewarming: a degree every few
                    // ticks, paid out of belly, then
                    // fat.
                    self.rewarm_ticks =
                        self.rewarm_ticks.saturating_add(1);
                    if self.ticks.is_multiple_of(4) {
                        glider.body_temp += 1;
                        if glider.body_temp.is_multiple_of(4) {
                            if glider.belly > 1 {
                                glider.belly -= 1;
                            } else if glider.fat_reserve > 0 {
                                glider.fat_reserve -= 1;
                                glider.belly = (glider.belly + 2)
                                    .min(SUGAR_GLIDER_BELLY_MAX);
                                self.fat_burned = self
                                    .fat_burned
                                    .saturating_add(1);
                            }
                        }
                    }
                    if glider.body_temp
                        >= SUGAR_GLIDER_TEMP_READY
                        && glider.heat <= SUGAR_GLIDER_HEAT_COOL
                    {
                        glider.behavior =
                            SugarGliderBehavior::Resting;
                    }
                } else {
                    if self.ticks.is_multiple_of(8) {
                        glider.body_temp = glider
                            .body_temp
                            .saturating_sub(1)
                            .max(SUGAR_GLIDER_TEMP_TORPOR);
                    }
                    glider.state_ticks =
                        glider.state_ticks.saturating_sub(1);
                    if glider.state_ticks == 0 {
                        if canopy_out
                            && glider.heat
                                <= SUGAR_GLIDER_HEAT_COOL
                        {
                            glider.behavior =
                                SugarGliderBehavior::Resting;
                        } else {
                            glider.state_ticks = 60;
                        }
                    }
                }
                continue;
            }
            if !canopy_out {
                // The day shift, or weather too poor
                // to glide in: torpor in the nest.
                self.start_torpor(i);
                continue;
            }
            if s.body_temp < SUGAR_GLIDER_TEMP_READY {
                // Cold from torpor or frost: rewarm
                // in the nest before anything else.
                self.start_torpor(i);
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            if s.heat >= SUGAR_GLIDER_HEAT_FLUSH_AT {
                self.start_torpor(i);
                continue;
            }
            // Gliding in progress: membrane spread,
            // straight descending line, several
            // cells a step, height spent for
            // distance. Land on the target tree if
            // the height holds; fall short if not.
            if s.behavior == SugarGliderBehavior::Gliding {
                self.gliding_ticks =
                    self.gliding_ticks.saturating_add(1);
                let mut pos = s.pos;
                for _ in 0..SUGAR_GLIDER_GLIDE_CELLS {
                    if pos == s.target {
                        break;
                    }
                    pos = self.step_toward(pos, s.target);
                }
                let glider = &mut self.population[i];
                glider.pos = pos;
                glider.height = glider
                    .height
                    .saturating_sub(SUGAR_GLIDER_GLIDE_DROP);
                glider.glide_steps =
                    glider.glide_steps.saturating_add(1);
                if pos == s.target || glider.height == 0 {
                    let error = manhattan(pos, s.target);
                    glider.landing_error = error;
                    glider.behavior =
                        SugarGliderBehavior::Resting;
                    glider.glide_timer =
                        700 + u32::from(glider.rank) * 50;
                    glider.glide_total =
                        glider.glide_total.saturating_add(1);
                    self.glides = self.glides.saturating_add(1);
                    self.glide_distance_total = self
                        .glide_distance_total
                        .saturating_add(s.glide_distance);
                    if error == 0 {
                        self.clean_landings =
                            self.clean_landings.saturating_add(1);
                    }
                    let richness = self.sap_at(s.target);
                    glides_done.push((
                        s.coat,
                        s.glide_distance,
                        error,
                        richness,
                    ));
                }
                continue;
            }
            // Climbing a launch tree: height builds
            // the whole way up, then the membrane
            // spreads. (Climbing toward a tree has
            // state_ticks 0 and is handled below.)
            if s.behavior == SugarGliderBehavior::Climbing
                && s.state_ticks > 0
            {
                let glider = &mut self.population[i];
                glider.height = (glider.height + 1)
                    .min(SUGAR_GLIDER_HEIGHT_MAX);
                glider.state_ticks -= 1;
                if glider.state_ticks == 0 {
                    if glider.target != glider.pos
                        && glider.height >= 4
                    {
                        glider.behavior =
                            SugarGliderBehavior::Gliding;
                        glider.launch_from = glider.pos;
                        glider.glide_distance =
                            manhattan(glider.pos, glider.target);
                        glider.glide_steps = 0;
                    } else {
                        glider.behavior =
                            SugarGliderBehavior::Resting;
                        glider.height = 0;
                    }
                }
                continue;
            }
            // Licking bout in progress: lick after
            // lick taps the tree, fills the belly,
            // raises the heat load, sets it weeping.
            if s.lick_ticks_left > 0 {
                self.licking_ticks =
                    self.licking_ticks.saturating_add(1);
                self.population[i].behavior =
                    SugarGliderBehavior::Licking;
                let stock = self.sap_at(s.target);
                if self
                    .ticks
                    .is_multiple_of(SUGAR_GLIDER_LICK_STEP_TICKS)
                    && stock > 0
                {
                    self.licks_taken =
                        self.licks_taken.saturating_add(1);
                    let glider = &mut self.population[i];
                    glider.bout_licks =
                        glider.bout_licks.saturating_add(1);
                    glider.lick_total =
                        glider.lick_total.saturating_add(1);
                    glider.heat = (glider.heat
                        + SUGAR_GLIDER_HEAT_PER_LICK)
                        .min(SUGAR_GLIDER_HEAT_MAX);
                    if glider.bout_licks.is_multiple_of(3) {
                        if glider.belly < SUGAR_GLIDER_BELLY_MAX
                        {
                            glider.belly += 1;
                        } else if glider.fat_reserve
                            < SUGAR_GLIDER_FAT_MAX
                        {
                            glider.fat_reserve += 1;
                            self.fat_stored = self
                                .fat_stored
                                .saturating_add(1);
                        }
                    }
                    if glider.bout_licks.is_multiple_of(3)
                        && let Some(idx) = self.index(s.target)
                    {
                        if let Some(cell) =
                            self.sap_trees.get_mut(idx)
                        {
                            *cell = cell.saturating_sub(1);
                            if *cell == 0 {
                                self.trees_tapped_out = self
                                    .trees_tapped_out
                                    .saturating_add(1);
                                tapped_out_now.push(s.coat);
                            }
                        }
                        if let Some(cell) =
                            self.weeping.get_mut(idx)
                        {
                            *cell = (*cell).max(8);
                        }
                    }
                }
                let stock_left = self.sap_at(s.target);
                let glider = &mut self.population[i];
                glider.lick_ticks_left -= 1;
                if glider.lick_ticks_left == 0 || stock_left == 0
                {
                    glider.lick_ticks_left = 0;
                    glider.bout_timer =
                        420 + u32::from(glider.rank) * 40;
                    glider.bout_total =
                        glider.bout_total.saturating_add(1);
                    bouts_done.push((
                        s.coat,
                        glider.bout_licks,
                        s.bout_richness,
                    ));
                    glider.bout_licks = 0;
                    glider.behavior =
                        SugarGliderBehavior::Resting;
                }
                continue;
            }
            // Bark-stripping in progress: insects
            // are the second food when sap is thin.
            if s.behavior == SugarGliderBehavior::BarkStripping {
                let glider = &mut self.population[i];
                if self.ticks.is_multiple_of(12)
                    && glider.belly < SUGAR_GLIDER_BELLY_MAX
                {
                    glider.belly += 1;
                    glider.insect_total =
                        glider.insect_total.saturating_add(1);
                    self.insects_taken =
                        self.insects_taken.saturating_add(1);
                }
                glider.state_ticks =
                    glider.state_ticks.saturating_sub(1);
                if glider.state_ticks == 0 {
                    glider.behavior =
                        SugarGliderBehavior::Resting;
                    glider.bout_timer =
                        420 + u32::from(glider.rank) * 40;
                    self.bark_sessions =
                        self.bark_sessions.saturating_add(1);
                    events.push(SugarGliderEvent::BarkStripped {
                        coat: s.coat,
                        insects: glider.insect_total,
                    });
                }
                continue;
            }
            // Nest-lining in progress.
            if s.behavior == SugarGliderBehavior::NestLining {
                let glider = &mut self.population[i];
                glider.state_ticks =
                    glider.state_ticks.saturating_sub(1);
                if glider.state_ticks == 0 {
                    glider.behavior =
                        SugarGliderBehavior::Resting;
                    glider.nest_timer =
                        600 + u32::from(glider.rank) * 40;
                    if let Some(idx) = self.index(s.target)
                        && let Some(cell) =
                            self.nests.get_mut(idx)
                    {
                        *cell = SUGAR_GLIDER_MAX;
                    }
                    let owner = &mut self.population[i];
                    owner.nest = s.target;
                    owner.nest_depth =
                        owner.nest_depth.saturating_add(1).min(9);
                    self.nest_linings =
                        self.nest_linings.saturating_add(1);
                    events.push(SugarGliderEvent::NestLined {
                        coat: s.coat,
                    });
                }
                continue;
            }
            // Awake in the canopy: timers run, then
            // the tree decides — lick, strip bark,
            // climb and glide, line the nest, rest,
            // or climb to a better tree.
            {
                let glider = &mut self.population[i];
                glider.bout_timer =
                    glider.bout_timer.saturating_sub(1);
                glider.glide_timer =
                    glider.glide_timer.saturating_sub(1);
                glider.nest_timer =
                    glider.nest_timer.saturating_sub(1);
            }
            let at_tree = self.sap_base_at(s.pos) > 0;
            if at_tree && s.pos == s.target {
                self.population[i].behavior =
                    SugarGliderBehavior::Resting;
                let glider = self.population[i];
                let stock = self.sap_at(s.pos);
                if glider.bout_timer == 0
                    && stock >= SUGAR_GLIDER_SAP_MIN
                {
                    let k = &mut self.population[i];
                    k.behavior = SugarGliderBehavior::Licking;
                    k.lick_ticks_left = SUGAR_GLIDER_LICK_TICKS;
                    k.bout_licks = 0;
                    k.bout_richness = stock;
                    events.push(
                        SugarGliderEvent::LickingStarted {
                            coat: s.coat,
                        },
                    );
                } else if glider.bout_timer == 0
                    && stock < SUGAR_GLIDER_SAP_MIN
                    && glider.belly < 7
                {
                    // Sap thin: strip bark for insects.
                    let k = &mut self.population[i];
                    k.behavior =
                        SugarGliderBehavior::BarkStripping;
                    k.state_ticks = SUGAR_GLIDER_BARK_TICKS;
                } else if glider.glide_timer == 0
                    && glider.stage == SugarGliderStage::Adult
                    && let Some(tree) = self.glide_target(s.pos)
                {
                    // Climb the launch tree, height
                    // building, then glide to `tree`.
                    let k = &mut self.population[i];
                    k.target = tree;
                    k.behavior = SugarGliderBehavior::Climbing;
                    k.state_ticks = SUGAR_GLIDER_CLIMB_TICKS;
                    k.height = 1;
                    self.climbs = self.climbs.saturating_add(1);
                } else if glider.stage == SugarGliderStage::Adult
                    && glider.nest_timer == 0
                {
                    let k = &mut self.population[i];
                    k.behavior =
                        SugarGliderBehavior::NestLining;
                    k.state_ticks = SUGAR_GLIDER_NEST_TICKS;
                } else if glider.heat >= 50 {
                    self.start_torpor(i);
                }
                continue;
            }
            // Not at a worthwhile tree: home to the
            // tree that calls loudest and climb
            // there slowly.
            let anchored = manhattan(s.pos, centroid) <= 10;
            let chosen = if anchored {
                self.preferred_tree(s.pos, None)
            } else {
                None
            };
            if let Some((tree, _stock)) = chosen {
                self.population[i].target = tree;
                if s.pos == tree {
                    self.population[i].behavior =
                        SugarGliderBehavior::Resting;
                } else {
                    self.population[i].behavior =
                        SugarGliderBehavior::Climbing;
                    self.population[i].state_ticks = 0;
                    if stepping {
                        let next =
                            self.step_toward(s.pos, tree);
                        self.population[i].pos = next;
                    }
                }
            } else if stepping && manhattan(s.pos, centroid) > 2 {
                self.population[i].behavior =
                    SugarGliderBehavior::Climbing;
                self.population[i].state_ticks = 0;
                let next = self.step_toward(s.pos, centroid);
                self.population[i].pos = next;
            } else {
                self.population[i].behavior =
                    SugarGliderBehavior::Resting;
            }
        }
        if reemerged_now > 0 {
            events.push(SugarGliderEvent::Reemerged {
                count: reemerged_now,
            });
        }
        for coat in tapped_out_now {
            events.push(SugarGliderEvent::SapTreeTappedOut {
                coat,
            });
        }
        // Mothers carrying joeys pay for the pouch
        // out of their own belly, and every belly
        // slowly empties; fat covers the shortfall.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == SugarGliderStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == SugarGliderStage::Adult
                            && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                if mother.belly <= 1 && mother.fat_reserve > 0 {
                    mother.fat_reserve -= 1;
                    mother.belly =
                        (mother.belly + 2).min(SUGAR_GLIDER_BELLY_MAX);
                    self.fat_burned =
                        self.fat_burned.saturating_add(1);
                } else {
                    mother.belly =
                        mother.belly.saturating_sub(1);
                }
            }
        }
        if self.ticks.is_multiple_of(180) {
            for glider in &mut self.population {
                if glider.stage == SugarGliderStage::Adult {
                    if glider.belly <= 2 && glider.fat_reserve > 0 {
                        glider.fat_reserve -= 1;
                        glider.belly = (glider.belly + 2)
                            .min(SUGAR_GLIDER_BELLY_MAX);
                        self.fat_burned =
                            self.fat_burned.saturating_add(1);
                    } else {
                        glider.belly =
                            glider.belly.saturating_sub(1);
                    }
                }
            }
        }

        // Counts, cohesion, confidence, peaks.
        self.refresh_metrics();
        self.joeys = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.foraging_count = 0;
        self.climbing_count = 0;
        self.gliding_count = 0;
        self.licking_count = 0;
        self.barking_count = 0;
        self.nest_lining_count = 0;
        self.torpor_count = 0;
        self.scattered_count = 0;
        self.shade_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        let mut fat_sum = 0u32;
        let mut temp_sum = 0u32;
        let mut heat_sum = 0u32;
        self.max_heat = 0;
        for s in &self.population {
            match s.stage {
                SugarGliderStage::Joey => self.joeys += 1,
                SugarGliderStage::Juvenile => self.juveniles += 1,
                SugarGliderStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                    fat_sum += u32::from(s.fat_reserve);
                    temp_sum += u32::from(s.body_temp);
                    heat_sum += s.heat;
                    self.max_heat = self.max_heat.max(s.heat);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                SugarGliderBehavior::Climbing => {
                    self.climbing_count += 1;
                    self.foraging_count += 1;
                },
                SugarGliderBehavior::NestLining => {
                    self.nest_lining_count += 1;
                    self.foraging_count += 1;
                },
                SugarGliderBehavior::Gliding => {
                    self.gliding_count += 1;
                },
                SugarGliderBehavior::Licking => {
                    self.licking_count += 1;
                },
                SugarGliderBehavior::BarkStripping => {
                    self.barking_count += 1;
                },
                SugarGliderBehavior::Torpor => {
                    self.torpor_count += 1;
                },
                SugarGliderBehavior::Scattered => {
                    self.scattered_count += 1;
                    self.alarmed_count += 1;
                },
                SugarGliderBehavior::ShadeResting => {
                    self.shade_count += 1;
                },
                SugarGliderBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                SugarGliderBehavior::Resting
                | SugarGliderBehavior::Huddle => {},
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_fat =
            fat_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_body_temp = temp_sum
            .checked_div(self.adults)
            .unwrap_or_else(|| u32::from(SUGAR_GLIDER_TEMP_AWAKE));
        self.mean_heat =
            heat_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_gliding =
            self.peak_gliding.max(self.gliding_count);
        self.peak_licking =
            self.peak_licking.max(self.licking_count);
        self.peak_torpor =
            self.peak_torpor.max(self.torpor_count);
        self.peak_scattered =
            self.peak_scattered.max(self.scattered_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Phase bonus shared by both payoffs:
        // night is the glider's hour.
        let phase_bonus = match phase {
            SunPhase::Night => 10,
            SunPhase::Dusk => 6,
            SunPhase::Dawn => 3,
            SunPhase::Day => 0,
        };
        // Bouts complete: the tree is poorer, the
        // heat load higher, and the witness payoff
        // if it was earned.
        for (coat, licks, richness) in bouts_done {
            self.lick_bouts = self.lick_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= SUGAR_GLIDER_WITNESS_TICKS
                && self.confidence >= SUGAR_GLIDER_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let points = SUGAR_GLIDER_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.gliding_count * 3
                    + u32::from(richness) * 2
                    + licks / 2
                    + self.open_nests * 2
                    + self.pouch_count * 2
                    + self.mean_fat
                    + phase_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = SUGAR_GLIDER_PAID_COOLDOWN;
                events.push(SugarGliderEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    licks,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(SugarGliderEvent::BoutDone {
                    coat,
                    licks,
                    richness,
                });
            }
        }
        // Glides land: a witnessed landing pays
        // like a bout, scaled by distance flown
        // and landing accuracy — never for the
        // crowding that froze the canopy.
        for (coat, distance, error, richness) in glides_done {
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= SUGAR_GLIDER_WITNESS_TICKS
                && self.confidence >= SUGAR_GLIDER_CONFIDENCE_MIN
                && self.paid_gate == 0;
            let points = if paid {
                let accuracy = if error == 0 {
                    8
                } else if error <= 2 {
                    3
                } else {
                    0
                };
                let pts = SUGAR_GLIDER_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.gliding_count * 3
                    + distance
                    + accuracy
                    + u32::from(richness)
                    + self.pouch_count * 2
                    + phase_bonus;
                self.witnessed_glides =
                    self.witnessed_glides.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = SUGAR_GLIDER_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(SugarGliderEvent::Glided {
                coat,
                witnessed: paid,
                points,
                distance,
                landing_error: error,
            });
        }

        // Gathering: the colony out together and
        // cohesive over its sap trees.
        if self.out_count >= SUGAR_GLIDER_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown =
                SUGAR_GLIDER_GATHERING_COOLDOWN;
            events.push(SugarGliderEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: rested sap trees recover toward
        // their ceiling — a tree being licked is
        // not rested — and a rested weeping tree
        // flows richer: its ceiling rises while
        // the weeping lasts. Nests and weeping
        // fade slowly.
        if self.ticks.is_multiple_of(60) {
            let fed_on: Vec<Point> = self
                .population
                .iter()
                .filter(|s| {
                    s.behavior == SugarGliderBehavior::Licking
                })
                .map(|s| s.target)
                .collect();
            for idx in 0..self.sap_trees.len() {
                if self.weeping.get(idx).copied().unwrap_or(0)
                    >= SUGAR_GLIDER_WEEPING_MIN
                    && !fed_on.contains(&self.point_of(idx))
                    && let Some(base) = self.sap_base.get_mut(idx)
                    && *base > 0
                    && *base < SUGAR_GLIDER_MAX
                {
                    *base += 1;
                }
                let base =
                    self.sap_base.get(idx).copied().unwrap_or(0);
                if base == 0
                    || self.sap_trees[idx] >= base
                    || fed_on.contains(&self.point_of(idx))
                    || self.habitat.get(idx).copied().unwrap_or(0)
                        < 4
                {
                    continue;
                }
                self.sap_trees[idx] += 1;
            }
        }
        if self.ticks.is_multiple_of(180) {
            for cell in &mut self.nests {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.weeping {
                *cell = cell.saturating_sub(1);
            }
        }
        self.refresh_confidence();
        self.tree_cells = u32::try_from(
            self.sap_trees
                .iter()
                .filter(|&&c| c >= SUGAR_GLIDER_SAP_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.home_trees = u32::try_from(
            self.home_tree.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.nest_cells = u32::try_from(
            self.nests
                .iter()
                .filter(|&&c| c >= SUGAR_GLIDER_NEST_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.weeping_cells = u32::try_from(
            self.weeping
                .iter()
                .filter(|&&c| c >= SUGAR_GLIDER_WEEPING_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over weeping sap.
        self.head_weeping = self.weeping_at(head);
        if self.head_weeping >= SUGAR_GLIDER_WEEPING_MIN {
            self.head_weeping_ticks =
                self.head_weeping_ticks.saturating_add(1);
            if !self.was_on_weeping {
                events.push(SugarGliderEvent::WeepingHit {
                    strength: self.head_weeping,
                });
            }
            self.was_on_weeping = true;
        } else {
            self.was_on_weeping = false;
        }
        events
    }

    fn sap_base_at(&self, point: Point) -> u8 {
        self.field_at(&self.sap_base, point)
    }
}

impl SugarGliderEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "in frost torpor in the nests";
        }
        if self.frost_recovery > 0 && self.activity <= 150 {
            return "frost torpor recovery";
        }
        if self.heat_shade {
            return "resting in nest shade";
        }
        if self.scattered_count > 0 {
            return "frozen in the nests, vanished";
        }
        if self.watching && self.gliding_count > 0 {
            return "gliding under your witness";
        }
        if self.watching && self.licking_count > 0 {
            return "licking sap under your witness";
        }
        if self.gliding_count > 0 {
            return "gliding tree to tree";
        }
        if self.licking_count > 0 {
            return "licking the sap trees";
        }
        if self.barking_count > 0 {
            return "stripping bark for insects";
        }
        if self.activity < 300 {
            return "in daily torpor in leaf nests";
        }
        if self.torpor_count > 0
            && self.torpor_count >= self.out_count
        {
            return "rewarming from torpor";
        }
        if self.out_count >= SUGAR_GLIDER_GATHERING_MIN {
            return "colony out over its sap trees";
        }
        if self.out_count > 0 {
            return "climbing toward the sap";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: gliding (`⌒`) over
    /// licking (`✧`) over bark-stripping (`▦`)
    /// over climbing (`↟`) over nest-lining
    /// (`☘`) over shade-resting (`♨`) over adult
    /// (`♚`) over young-at-foot (`♟`) over joey
    /// (`▪`) over home tree (`♥`) over rich sap
    /// tree (`♣`) over sap tree (`♠`) over fresh
    /// nest (`✿`) over weeping sap (`◌`). The
    /// torpid and scattered are not drawn.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.behavior {
                SugarGliderBehavior::Gliding => '⌒',
                SugarGliderBehavior::Licking => '✧',
                SugarGliderBehavior::BarkStripping => '▦',
                SugarGliderBehavior::Climbing => '↟',
                SugarGliderBehavior::NestLining => '☘',
                SugarGliderBehavior::ShadeResting => '♨',
                _ => match s.stage {
                    SugarGliderStage::Adult => '♚',
                    SugarGliderStage::Juvenile => '♟',
                    SugarGliderStage::Joey => '▪',
                },
            });
        }
        let stock = self.sap_at(point);
        if stock >= SUGAR_GLIDER_SAP_MIN && self.is_home_tree(point)
        {
            return Some('♥');
        }
        if stock >= SUGAR_GLIDER_SAP_RICH {
            return Some('♣');
        }
        if stock >= SUGAR_GLIDER_SAP_MIN {
            return Some('♠');
        }
        if self.nest_at(point) >= SUGAR_GLIDER_NEST_OPEN {
            return Some('✿');
        }
        if self.weeping_at(point) >= SUGAR_GLIDER_WEEPING_MIN {
            return Some('◌');
        }
        None
    }

    /// The colour a glider actually shows: deeper
    /// mid-glide and at the sap, paler resting.
    const fn shown_color(glider: &SugarGlider) -> (u8, u8, u8) {
        let (r, g, b) = glider.coat.color();
        match glider.behavior {
            SugarGliderBehavior::Gliding
            | SugarGliderBehavior::Licking
            | SugarGliderBehavior::BarkStripping => (
                r.saturating_add(20),
                g.saturating_sub(5),
                b.saturating_sub(18),
            ),
            SugarGliderBehavior::ShadeResting => (
                r.saturating_add(35),
                g.saturating_add(38),
                b.saturating_add(48),
            ),
            _ => (r, g, b),
        }
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(Self::shown_color(&s));
        }
        if self.sap_at(point) >= SUGAR_GLIDER_SAP_MIN {
            return Some(if self.is_home_tree(point) {
                (215, 160, 70)
            } else {
                (190, 170, 90)
            });
        }
        if self.nest_at(point) >= SUGAR_GLIDER_NEST_OPEN {
            return Some((140, 160, 90));
        }
        if self.weeping_at(point) >= SUGAR_GLIDER_WEEPING_MIN {
            return Some((200, 175, 110));
        }
        None
    }

    /// Web/screenshot wash: shown colour over a
    /// glider (deepest mid-glide), amber over sap
    /// trees (deeper for home trees), leaf green
    /// over nests, pale gold over weeping sap.
    /// Same model both renderers; the torpid and
    /// scattered wash nothing — vanished.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if matches!(
                s.behavior,
                SugarGliderBehavior::Gliding
                    | SugarGliderBehavior::Licking
                    | SugarGliderBehavior::BarkStripping
            ) {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                SugarGliderStage::Adult => 0.42,
                SugarGliderStage::Juvenile => 0.32,
                SugarGliderStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let stock = self.sap_at(point);
        if stock >= 2 {
            let color = if self.is_home_tree(point) {
                (215, 160, 70)
            } else {
                (190, 170, 90)
            };
            return Some((
                color,
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let nest = self.nest_at(point);
        if nest >= 3 {
            return Some((
                (140, 160, 90),
                f32::from(nest).mul_add(0.03, 0.04),
            ));
        }
        let weeping = self.weeping_at(point);
        if weeping >= 3 {
            return Some((
                (200, 175, 110),
                f32::from(weeping).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "sugar glider {} · {} adult · {} out · {} gliding · {} licking · {} bark-stripping · {} climbing · {} in torpor · {} scattered · {} shade-resting · {} young-at-foot · {} joey ({} in pouch) · {} rich sap tree(s) ({} home) · {} open nest(s) · body {}°C · fat {} · heat {} (cooling {}/100t) · confidence {} · cohesion {} [F24]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.gliding_count,
            self.licking_count,
            self.barking_count,
            self.climbing_count,
            self.torpor_count,
            self.scattered_count,
            self.shade_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.rich_trees,
            self.home_trees,
            self.open_nests,
            self.mean_body_temp,
            self.mean_fat,
            self.mean_heat,
            self.cooling_rate,
            self.confidence,
            self.cohesion,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_glides + self.witnessed_bouts >= 2
            && self.gatherings >= 1
        {
            "Glider Keeper"
        } else if self.witnessed_glides >= 1
            || self.witnessed_bouts >= 2
        {
            "Glide Witness"
        } else if self.witnessed_bouts >= 1
            || self.witnessed_emergences >= 1
        {
            "Joey Watcher"
        } else if self.gatherings >= 1 || self.glides >= 3 {
            "Canopy Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Sap Spotter"
        } else {
            "Canopy Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "sugar glider: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} climb(s), {} glide(s) ({} witnessed, {} cell(s), {} clean landing(s)), {} licking bout(s) ({} witnessed +{} pts), {} lick(s), {} sap tree(s) tapped out, {} bark session(s) ({} insect(s)), {} nest lining(s), {} torpor rest(s) ({} rewarm tick(s)), {} alarm(s) ({} scatter(s), {} re-emerge(s)), {} foraging tick(s), {} gliding tick(s), {} licking tick(s), {} torpor tick(s), {} pouch tick(s), {} shade session(s), {} frost huddle(s), {} weeping tick(s) under head, peak {} adult / {} out / {} gliding / {} licking / {} in torpor / {} scattered, peak cohesion {}, peak confidence {}, fat {} stored / {} burned, {} joey hide(s) — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.climbs,
            self.glides,
            self.witnessed_glides,
            self.glide_distance_total,
            self.clean_landings,
            self.lick_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.licks_taken,
            self.trees_tapped_out,
            self.bark_sessions,
            self.insects_taken,
            self.nest_linings,
            self.torpor_rests,
            self.rewarm_ticks,
            self.alarms,
            self.scatters,
            self.reemergences,
            self.foraging_ticks,
            self.gliding_ticks,
            self.licking_ticks,
            self.torpor_ticks,
            self.pouch_ticks,
            self.shade_sessions,
            self.huddles,
            self.head_weeping_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_gliding,
            self.peak_licking,
            self.peak_torpor,
            self.peak_scattered,
            self.peak_cohesion,
            self.peak_confidence,
            self.fat_stored,
            self.fat_burned,
            self.joey_hides,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// sugar glider fields if they are stale.
    pub fn ensure_sugar_glider(&mut self) {
        self.ensure_quokka();
        self.sugar_glider
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the sugar glider marks (F24), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_sugar_glider_view(&mut self) -> bool {
        self.ensure_sugar_glider();
        let view = self.sugar_glider.toggle_view();
        self.emit_audio(AudioEvent::SugarGlider {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::SugarGlider,
            if view {
                format!(
                    "Sugar glider view on: {}, {} adult(s) ({} out, {} gliding, {} licking, {} bark-stripping, {} climbing, {} in torpor, {} scattered, {} shade-resting), {} young-at-foot, {} joey(s) ({} in pouch), {} rich sap tree(s) ({} home), {} open nest(s), mean body temperature {} degrees, confidence {}, cohesion {}; witness a glide or a licking bout from three to seven cells off and it pays, crowding the canopy scatters everyone into the nests and pays nothing",
                    self.sugar_glider.display_state(),
                    self.sugar_glider.adults,
                    self.sugar_glider.out_count,
                    self.sugar_glider.gliding_count,
                    self.sugar_glider.licking_count,
                    self.sugar_glider.barking_count,
                    self.sugar_glider.climbing_count,
                    self.sugar_glider.torpor_count,
                    self.sugar_glider.scattered_count,
                    self.sugar_glider.shade_count,
                    self.sugar_glider.juveniles,
                    self.sugar_glider.joeys,
                    self.sugar_glider.pouch_count,
                    self.sugar_glider.rich_trees,
                    self.sugar_glider.home_trees,
                    self.sugar_glider.open_nests,
                    self.sugar_glider.mean_body_temp,
                    self.sugar_glider.confidence,
                    self.sugar_glider.cohesion,
                )
            } else {
                "Sugar glider view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Sugar glider: canopy marks {} (F24 toggles; the colony glides between its sap trees at night and spends the day in torpor — witness the glide from three to seven cells off, never crowd the canopy).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Sugar glider tick (see `sugar_glider.rs`):
    /// the canopy over the final flora and water.
    /// Runs after quokka, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every sugar glider event narrated"
    )]
    pub fn update_sugar_glider(&mut self) {
        if self.state != GameState::Playing
            || !SugarGliderEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_sugar_glider();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = SugarGliderFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.sugar_glider.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Weeping sap under the head is sweet
        // going: stamina back.
        if self.sugar_glider.head_weeping
            >= SUGAR_GLIDER_WEEPING_MIN
        {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                SugarGliderEvent::Matured {
                    coat,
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
                            format!("sugar glider +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the canopy",
                                coat.name()
                            )
                        },
                    );
                },
                SugarGliderEvent::Emerged {
                    coat,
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
                            format!(
                                "sugar glider EMERGED +{points}"
                            ),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        if witnessed {
                            format!(
                                "A {} joey came out of the pouch under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey came out of the pouch to climb at her foot",
                                coat.name()
                            )
                        },
                    );
                },
                SugarGliderEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "sugar glider COLONY OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "{out_count} sugar gliders are out together over their sap trees, cohesion {cohesion}"
                        ),
                    );
                },
                SugarGliderEvent::LickingStarted { coat } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 4,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "A {} settled at a sap tree to lick; witness the bout from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                SugarGliderEvent::BoutWitnessed {
                    coat,
                    out_count,
                    licks,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("sugar glider BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "You witnessed the {} lick a sap tree of richness {richness} in {licks} lick(s) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                SugarGliderEvent::BoutDone {
                    coat,
                    licks,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 4,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "The {} finished a licking bout, {licks} lick(s) into a tree of richness {richness}; the heat load says torpor soon",
                            coat.name()
                        ),
                    );
                },
                SugarGliderEvent::SapTreeTappedOut { coat } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "A sap tree tapped out to nothing under the {}; it recovers while rested, and weeping makes it flow richer",
                            coat.name()
                        ),
                    );
                },
                SugarGliderEvent::Glided {
                    coat,
                    witnessed,
                    points,
                    distance,
                    landing_error,
                } => {
                    if points > 0 {
                        self.score =
                            self.score.saturating_add(points);
                        self.director
                            .award(ScoreSource::Pickup, points);
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            format!(
                                "sugar glider GLIDE +{points}"
                            ),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 0,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        if witnessed {
                            format!(
                                "The {} glided {distance} cells and landed {} under your witness, +{points} points",
                                coat.name(),
                                if landing_error == 0 {
                                    "clean on the tree"
                                        .to_string()
                                } else {
                                    format!(
                                        "{landing_error} cell(s) short"
                                    )
                                }
                            )
                        } else {
                            format!(
                                "A {} glided {distance} cells across the canopy",
                                coat.name()
                            )
                        },
                    );
                },
                SugarGliderEvent::BarkStripped {
                    coat,
                    insects,
                } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 4,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "The {} stripped bark for insects while the sap ran thin ({insects} taken so far)",
                            coat.name()
                        ),
                    );
                },
                SugarGliderEvent::NestLined { coat } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 4,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "A {} lined a fresh leaf nest; it raises the colony's confidence",
                            coat.name()
                        ),
                    );
                },
                SugarGliderEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "sugar glider SCATTER".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "{count} sugar glider(s) froze and scattered into the nests and vanished; crowding pays nothing — witness the glide from three to seven cells off"
                        ),
                    );
                },
                SugarGliderEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "{count} sugar glider(s) re-emerged and resumed as if nothing happened"
                        ),
                    );
                },
                SugarGliderEvent::WeepingHit { strength } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        "You crossed weeping sugar glider sap; the sweet going gives stamina back"
                            .to_string(),
                    );
                },
                SugarGliderEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "{count} sugar glider(s) settled into nest shade against the heat"
                        ),
                    );
                },
                SugarGliderEvent::Huddle { count } => {
                    self.emit_audio(AudioEvent::SugarGlider {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::SugarGlider,
                        format!(
                            "{count} sugar glider(s) dropped into frost torpor in the nests; recovery is long"
                        ),
                    );
                },
                SugarGliderEvent::Born { .. } => {},
            }
        }
    }
}
