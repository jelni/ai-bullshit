//! Koala Engine: the canopy finally
//! sleeps off its dinner, and bellows
//! about it at dusk.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the burrow, mob, and mound
//! engines hold together — a wombat
//! plugging its door with a rump, a
//! kangaroo mob hopping and boxing, an
//! echidna tongue-flicking a mound dry —
//! but `koala` appeared in no engine, and
//! nothing lived the way a koala lives.
//! Nothing sat in a eucalyptus fork
//! stripping toxic leaves it then had to
//! sleep most of the day to detoxify.
//! Nothing homed to a favourite gum tree,
//! rubbed a chest gland down the trunk to
//! say whose tree it was, or bellowed at
//! dusk like a small foghorn. And no joey
//! rode in a backward-opening pouch,
//! emerging to ride its mother's back.
//!
//! The Koala Engine puts the canopy in:
//!
//! * **Gum trees are the resource.**
//!   Eucalyptus trees (`♠` rich, `♤`
//!   thinning, `♥` a favourite) hold a
//!   stock of leaves. Koalas waddle
//!   slowly between trunks, climb (`↟`),
//!   and feed in bouts (`♧`) that strip
//!   the stock bite by bite. A stripped
//!   tree recovers only while rested and
//!   unfed-on; feeding drops leaf litter
//!   (`◌`) that softens the ground below
//!   as easy going. A few favourite trees
//!   call loudest and koalas home to
//!   them, so the canopy has addresses,
//!   not just calories.
//! * **Toxin and detox sleep.** Eucalyptus
//!   leaves are poison managed slowly:
//!   every bite builds a toxin load, and
//!   the only cure is sleep — long
//!   stretches in a fork (`☾`), most of
//!   the day, detoxing at a visible rate.
//!   Feeding is squeezed into dusk and
//!   night; a toxin load too high forces
//!   sleep mid-routine, and nobody wakes
//!   for the day shift. Sleep is not
//!   idleness here; it is digestion with
//!   the eyes shut.
//! * **Scent and bellowing.** Males rub
//!   the chest gland down trunks (`✿`),
//!   leaving scent marks that decay over
//!   time; fresh marks raise the
//!   territory confidence a witnessed
//!   bout needs before it pays. Well-fed
//!   males bellow (`♪`) at dusk and
//!   night, a sound far larger than the
//!   animal making it.
//! * **The joey.** Mothers carry a joey in
//!   a backward-opening pouch, her belly
//!   draining while it grows (through a
//!   pap stage best left to narration);
//!   it emerges to foot and back-riding,
//!   matures, and inherits her coat and
//!   rank.
//! * **Witness the bout or the bellow.**
//!   Stay three to seven cells off, not
//!   sprinting, while three or more are
//!   out feeding or bellowing and a
//!   feeding bout (or a bellow) completes,
//!   and it pays, scaled by those out,
//!   the fresh scent marks, the pouch
//!   joeys, and a dusk/night bonus. One
//!   paid witnessing per long while, and
//!   only on ground the marks still make
//!   worth believing in. Sprint within
//!   five cells or crowd within two and
//!   every koala out climbs higher and
//!   freezes in the canopy (`✦`), the
//!   bout simply lost; crowding pays
//!   nothing, ever.
//! * **Weather.** Heat sends them down to
//!   hug cool trunks (`♨`), activity
//!   dropping away; frost brings torpor
//!   and huddling with a recovery that
//!   outlasts the front.
//! * **Visible.** Waddlers, climbers,
//!   feeders, bellowers, markers,
//!   sleepers, the frozen, trunk-huggers,
//!   trees, favourites, scent, and litter
//!   paint in terminal, web, and
//!   screenshot; F21 toggles them (F1-F20
//!   are all taken), and the HUD segment
//!   reports the canopy by role, its
//!   cohesion, its confidence, and the
//!   mean toxin load with its detox rate.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same dusk
//! always raises the same canopy, in
//! terminal, web, screenshot, and replay.
//! No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most koalas (all stages) alive at once.
pub const KOALA_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const KOALA_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const KOALA_JOEY_TICKS: u32 = 1_200;
/// Ticks a young-at-foot grows to adult.
pub const KOALA_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const KOALA_ADULT_TICKS: u32 = 6_000;
/// Ticks between slow waddling steps:
/// koalas are in no hurry, ever.
pub const KOALA_STEP_TICKS: u64 = 10;
/// Ticks climbing a trunk into the fork.
pub const KOALA_CLIMB_TICKS: u32 = 20;
/// Ticks one feeding bout lasts if the
/// tree holds out that long.
pub const KOALA_FEED_TICKS: u32 = 72;
/// Ticks between individual bites inside
/// a bout: chew, chew, swallow.
pub const KOALA_BITE_TICKS: u64 = 6;
/// Ticks one dusk bellow lasts.
pub const KOALA_BELLOW_TICKS: u32 = 40;
/// Ticks rubbing the chest gland down a
/// trunk.
pub const KOALA_MARK_TICKS: u32 = 24;
/// Base ticks of detox sleep in a fork;
/// rank stretches it so the canopy does
/// not wake all at once.
pub const KOALA_SLEEP_TICKS: u32 = 160;
/// Base ticks frozen high in the canopy
/// after an alarm.
pub const KOALA_FREEZE_TICKS: u32 = 150;
/// Witness ticks three-to-seven cells
/// from the centroid that earn payout.
pub const KOALA_WITNESS_TICKS: u32 = 20;
/// Koalas out together that make a
/// gathering.
pub const KOALA_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const KOALA_GATHERING_COOLDOWN: u32 = 900;
/// Ticks after an alarm before the next.
pub const KOALA_ALARM_COOLDOWN: u32 = 320;
/// Leaf-litter strength that rewards the
/// head.
pub const KOALA_LITTER_MIN: u8 = 4;
/// Field strength cap.
pub const KOALA_MAX: u8 = 9;
/// Leaf stock worth climbing for.
pub const KOALA_TREE_LEAF_MIN: u8 = 3;
/// Leaf stock that reads as rich.
pub const KOALA_TREE_RICH: u8 = 5;
/// Most gum trees seeded.
pub const KOALA_TREE_CAP: u32 = 12;
/// Most favourite trees among them: the
/// addresses the canopy homes to.
pub const KOALA_FAVOURITE_CAP: u32 = 3;
/// Scent strength that still reads fresh.
pub const KOALA_MARK_FRESH: u8 = 5;
/// Base points a witnessed bout pays.
pub const KOALA_BOUT_POINTS: u32 = 12;
/// Anti-farm gate: one paid witnessing
/// per long while.
pub const KOALA_PAID_COOLDOWN: u32 = 900;
/// Ticks of torpor recovery after frost:
/// huddled koalas wake up slowly, and
/// the recovery outlasts the front.
pub const KOALA_TORPOR_RECOVERY: u32 = 540;
/// Breeding cycle length.
pub const KOALA_BREEDING_TICKS: u64 = 1_800;
/// Belly cap.
pub const KOALA_BELLY_MAX: u8 = 9;
/// Territory confidence a witnessed bout
/// needs before it pays: rich trees,
/// fresh scent marks, and koalas out say
/// the canopy is worth believing in.
pub const KOALA_CONFIDENCE_MIN: u32 = 200;
/// Toxin load cap.
pub const KOALA_TOXIN_MAX: u32 = 100;
/// Toxin load that forces detox sleep.
pub const KOALA_TOXIN_SLEEP: u32 = 70;
/// Toxin load low enough to wake for.
pub const KOALA_TOXIN_WAKE: u32 = 20;
/// Toxin one bite of leaf adds.
pub const KOALA_TOXIN_PER_BITE: u32 = 2;

/// The five coats of the canopy, common
/// to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum KoalaCoat {
    #[default]
    Grey,
    SilverGrey,
    BrownGrey,
    Cream,
    Golden,
}

impl KoalaCoat {
    pub const ALL: [Self; 5] = [
        Self::Grey,
        Self::SilverGrey,
        Self::BrownGrey,
        Self::Cream,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grey => "grey koala",
            Self::SilverGrey => "silver-grey koala",
            Self::BrownGrey => "brown-grey koala",
            Self::Cream => "cream koala",
            Self::Golden => "golden koala",
        }
    }

    /// Coat colour (r, g, b): canopy greys
    /// through to the rare golden.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Grey => (125, 128, 135),
            Self::SilverGrey => (165, 170, 178),
            Self::BrownGrey => (140, 120, 105),
            Self::Cream => (215, 200, 175),
            Self::Golden => (232, 190, 90),
        }
    }

    /// Bellow pitch as a MIDI-ish note:
    /// the golden bellows high, the
    /// brown-grey low.
    #[must_use]
    pub const fn bellow_note(self) -> u8 {
        match self {
            Self::Grey => 38,
            Self::SilverGrey => 41,
            Self::BrownGrey => 35,
            Self::Cream => 44,
            Self::Golden => 48,
        }
    }

    /// Points one witnessed feeding bout
    /// by this coat earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::Grey => 7,
            Self::SilverGrey => 10,
            Self::BrownGrey => 12,
            Self::Cream => 14,
            Self::Golden => 24,
        }
    }

    /// Bonus for witnessing this coat
    /// mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.bout_points() * 2
    }

    /// Rarity roll from a deterministic
    /// hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Cream,
            4..=7 => Self::BrownGrey,
            8..=12 => Self::SilverGrey,
            _ => Self::Grey,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum KoalaStage {
    /// In the backward-opening pouch: the
    /// joey.
    #[default]
    Joey,
    /// Young at foot and back-riding,
    /// waddling beside mother.
    Juvenile,
    Adult,
}

impl KoalaStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "koala",
        }
    }
}

/// What one koala is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum KoalaBehavior {
    #[default]
    Resting,
    /// Waddling slowly between trunks on
    /// the ground.
    Waddling,
    /// Climbing a trunk into the fork.
    Climbing,
    /// Feeding in the canopy, stripping
    /// leaf stock bite by bite.
    Feeding,
    /// Bellowing at dusk or night, well
    /// fed and unhurried.
    Bellowing,
    /// Rubbing the chest gland down a
    /// trunk: scent marking.
    Marking,
    /// Detox sleep in a fork: most of the
    /// day, eyes shut, liver working.
    Sleeping,
    /// Alarmed: climbed higher and frozen
    /// in the canopy.
    Frozen,
    /// Hugging a cool trunk against the
    /// heat.
    TrunkHug,
    /// Frost torpor, huddled.
    Torpor,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Koala {
    pub pos: Point,
    pub coat: KoalaCoat,
    pub stage: KoalaStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male:
    /// the males mark and bellow, the
    /// females carry the joeys.
    pub male: bool,
    /// Canopy rank, higher leads: joeys
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: KoalaBehavior,
    /// Belly load: feeding fills it, the
    /// pouch and the hours drain it.
    pub belly: u8,
    /// Toxin load from the leaves: bites
    /// raise it, detox sleep lowers it.
    pub toxin: u32,
    /// Gum tree this koala is in, or
    /// waddling toward.
    pub target: Point,
    /// Ticks left in a feeding bout.
    pub feed_ticks_left: u32,
    /// Bites spent in the current bout.
    pub bout_bites: u32,
    /// Leaf stock when the bout began:
    /// its richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this koala next feeds.
    pub bout_timer: u32,
    /// Ticks left climbing / bellowing /
    /// marking / sleeping / frozen, by
    /// state.
    pub state_ticks: u32,
    /// Ticks until this male next bellows.
    pub bellow_timer: u32,
    /// Ticks until this male next marks.
    pub mark_timer: u32,
    /// Lifetime freezes in the canopy.
    pub freeze_total: u32,
    /// Lifetime bites of leaf.
    pub bite_total: u32,
    /// Lifetime completed feeding bouts.
    pub bout_total: u32,
    /// Lifetime bellows.
    pub bellow_total: u32,
    /// Lifetime detox sleeps.
    pub sleep_total: u32,
}

impl Default for Koala {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: KoalaCoat::default(),
            stage: KoalaStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: KoalaBehavior::default(),
            belly: 5,
            toxin: 15,
            target: Point::default(),
            feed_ticks_left: 0,
            bout_bites: 0,
            bout_richness: 0,
            bout_timer: 120,
            state_ticks: 0,
            bellow_timer: 300,
            mark_timer: 300,
            freeze_total: 0,
            bite_total: 0,
            bout_total: 0,
            bellow_total: 0,
            sleep_total: 0,
        }
    }
}

/// Landscape snapshots one koala tick
/// reads.
#[derive(Clone, Copy)]
pub struct KoalaFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl KoalaFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Gum-ground strength of one cell.
///
/// Firm ground under some cover is home:
/// eucalyptus stands, trunks stay cool
/// enough to hug, and the canopy holds.
/// Standing water drowns a gum tree and
/// flame is nothing to a koala.
#[must_use]
pub fn koala_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 1 {
        return 0;
    }
    let score = 4 + i32::from(density) / 2 - i32::from(moisture) / 3;
    u8::try_from(score.clamp(0, i32::from(KOALA_MAX)))
        .unwrap_or(KOALA_MAX)
}

/// How readily the canopy is out,
/// permille.
///
/// Koalas feed at dusk and night first —
/// the short activity window between
/// detox sleeps — stir at dawn, and sleep
/// most of the day away in their forks,
/// unlike the day-shuffling engines.
/// Heatwave thins them toward cool
/// trunks; frost shuts the canopy down
/// outright into torpor.
#[must_use]
pub const fn koala_activity_permille(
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
        SunPhase::Dusk => 1_000,
        SunPhase::Night => 900,
        SunPhase::Dawn => 650,
        SunPhase::Day => 180,
    };
    front_share * phase_share / 1_000
}

/// How strongly one gum tree calls.
///
/// Leaf stock first, a favourite's
/// familiarity second, distance last.
/// A favourite tree further off out-calls
/// a stranger underfoot, which is the
/// whole point of having addresses.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock is a u8 and dist is clamped"
)]
pub const fn koala_tree_call(
    stock: u8,
    favourite: bool,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 10 + if favourite { 25 } else { 0 }
        - (clamped as i32)
}

/// Detox rate while sleeping, in toxin
/// shed per hundred ticks: one point
/// every other tick, the liver's slow
/// arithmetic made visible.
#[must_use]
pub const fn koala_detox_rate() -> u32 {
    50
}

/// Whether the head provokes the freeze.
///
/// Sprinting past within five cells or
/// creeping within two reads as a
/// predator: every koala out climbs
/// higher and freezes in the canopy and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can
/// witness the feeding and the bellowing.
#[must_use]
pub const fn koala_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the koala engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KoalaEvent {
    /// A joey arrived in a pouch.
    Born { coat: KoalaCoat },
    /// A young-at-foot matured.
    Matured {
        coat: KoalaCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch to
    /// foot and back-riding, witnessed or
    /// not.
    Emerged {
        coat: KoalaCoat,
        witnessed: bool,
        points: u32,
    },
    /// The canopy out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// A koala climbed into a tree and
    /// began a feeding bout.
    FeedingStarted { coat: KoalaCoat },
    /// A witnessed feeding bout paid.
    BoutWitnessed {
        coat: KoalaCoat,
        out_count: u32,
        bites: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or
    /// unpaid: the tree is poorer, the
    /// toxin load higher.
    BoutDone {
        coat: KoalaCoat,
        bites: u32,
        richness: u8,
    },
    /// A tree was stripped to nothing.
    TreeStripped { coat: KoalaCoat },
    /// A bellow finished, witnessed and
    /// paid or not.
    Bellowed {
        coat: KoalaCoat,
        witnessed: bool,
        points: u32,
    },
    /// A male rubbed his chest gland down
    /// a trunk: a fresh scent mark.
    ScentMarked { coat: KoalaCoat },
    /// The alarm: everyone freezes high.
    Alarm { count: u32 },
    /// Frozen koalas thawed and resumed.
    Thawed { count: u32 },
    /// Heat sent the canopy to hug cool
    /// trunks.
    TrunkHug { count: u32 },
    /// Frost torpor took the canopy.
    Torpor { count: u32 },
    /// The head crossed soft leaf litter.
    LitterHit { strength: u8 },
}

/// The canopy's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus hug/torpor/litter latches, like neighbouring engines"
)]
#[serde(default)]
pub struct KoalaEngine {
    /// Koala marks visible (F21 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Gum-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Eucalyptus leaf stock per cell:
    /// stripped bite by bite, recovering
    /// only while rested and unfed-on.
    pub trees: Vec<u8>,
    /// Leaf stock ceiling per cell: what
    /// a rested tree recovers toward.
    pub tree_base: Vec<u8>,
    /// Favourite-tree flag per cell: the
    /// addresses the canopy homes to.
    pub favourite: Vec<u8>,
    /// Chest-gland scent strength per
    /// cell: fresh marks decay slowly.
    pub scent: Vec<u8>,
    /// Leaf litter per cell: feeding drops
    /// it, softening the ground below,
    /// fading slowly.
    pub litter: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Koala>,
    /// Whether the founding canopy seeded.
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
    /// Koalas currently out in the canopy.
    pub out_count: u32,
    /// Waddling plus climbing plus marking:
    /// out and about, not yet feeding.
    pub foraging_count: u32,
    pub waddling_count: u32,
    pub climbing_count: u32,
    pub feeding_count: u32,
    pub bellowing_count: u32,
    pub marking_count: u32,
    pub sleeping_count: u32,
    pub frozen_count: u32,
    pub trunk_hug_count: u32,
    /// Joeys currently riding in a pouch.
    pub pouch_count: u32,
    /// Koalas frozen in the canopy.
    pub alarmed_count: u32,
    /// Canopy cohesion permille: share of
    /// the grown canopy within seven cells
    /// of the centroid.
    pub cohesion: u32,
    /// Territory confidence permille, from
    /// rich trees, fresh scent marks, and
    /// those out.
    pub confidence: u32,
    /// Canopy centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Mean toxin load of adults.
    pub mean_toxin: u32,
    /// Highest toxin load among adults.
    pub max_toxin: u32,
    /// Detox rate of a sleeping koala, in
    /// toxin shed per hundred ticks.
    pub detox_rate: u32,
    /// Witness ticks kept toward a payoff.
    pub witness_ticks: u32,
    /// Ticks of torpor recovery left.
    pub torpor_recovery: u32,
    /// Whether a bout/bellow is being
    /// witnessed beside the head.
    pub watching: bool,
    /// Whether heat has sent the canopy to
    /// hug trunks this tick.
    pub heat_hug: bool,
    /// Leaf-litter strength under the head.
    pub head_litter: u8,
    /// Rich-tree cells as of last tick.
    pub rich_trees: u32,
    pub tree_cells: u32,
    pub favourite_trees: u32,
    /// Fresh scent-mark cells as of last
    /// tick.
    pub fresh_marks: u32,
    pub scent_cells: u32,
    pub litter_cells: u32,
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
    pub feed_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub bites: u32,
    pub tree_strippings: u32,
    pub bellows: u32,
    pub witnessed_bellows: u32,
    pub marks: u32,
    pub sleeps: u32,
    pub alarms: u32,
    pub freezes: u32,
    pub thaws: u32,
    pub foraging_ticks: u32,
    pub feeding_ticks: u32,
    pub sleeping_ticks: u32,
    pub pouch_ticks: u32,
    pub trunk_hugs: u32,
    pub torpors: u32,
    pub head_litter_ticks: u32,
    pub peak_feeding: u32,
    pub peak_bellowing: u32,
    pub peak_sleeping: u32,
    pub peak_frozen: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid witnessing
    /// per long while.
    paid_gate: u32,
    was_hug: bool,
    was_torpor: bool,
    was_on_litter: bool,
}

impl Default for KoalaEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            trees: Vec::new(),
            tree_base: Vec::new(),
            favourite: Vec::new(),
            scent: Vec::new(),
            litter: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Dusk,
            activity: 0,
            joeys: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            foraging_count: 0,
            waddling_count: 0,
            climbing_count: 0,
            feeding_count: 0,
            bellowing_count: 0,
            marking_count: 0,
            sleeping_count: 0,
            frozen_count: 0,
            trunk_hug_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            mean_toxin: 0,
            max_toxin: 0,
            detox_rate: koala_detox_rate(),
            witness_ticks: 0,
            torpor_recovery: 0,
            watching: false,
            heat_hug: false,
            head_litter: 0,
            rich_trees: 0,
            tree_cells: 0,
            favourite_trees: 0,
            fresh_marks: 0,
            scent_cells: 0,
            litter_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            climbs: 0,
            feed_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            bites: 0,
            tree_strippings: 0,
            bellows: 0,
            witnessed_bellows: 0,
            marks: 0,
            sleeps: 0,
            alarms: 0,
            freezes: 0,
            thaws: 0,
            foraging_ticks: 0,
            feeding_ticks: 0,
            sleeping_ticks: 0,
            pouch_ticks: 0,
            trunk_hugs: 0,
            torpors: 0,
            head_litter_ticks: 0,
            peak_feeding: 0,
            peak_bellowing: 0,
            peak_sleeping: 0,
            peak_frozen: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            peak_confidence: 0,
            toggles: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            paid_gate: 0,
            was_hug: false,
            was_torpor: false,
            was_on_litter: false,
        }
    }
}

/// Deterministic cell hash: same dusk,
/// same canopy.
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

impl KoalaEngine {
    /// Modes where the floor is a shared
    /// arena (same set as the other
    /// landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay
    /// kept, fields re-sized and the
    /// founding canopy re-seeded on the
    /// next tick's real ground.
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
        self.trees = vec![0; cells];
        self.tree_base = vec![0; cells];
        self.favourite = vec![0; cells];
        self.scent = vec![0; cells];
        self.litter = vec![0; cells];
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
    pub fn tree_at(&self, point: Point) -> u8 {
        self.field_at(&self.trees, point)
    }

    #[must_use]
    pub fn is_favourite(&self, point: Point) -> bool {
        self.field_at(&self.favourite, point) > 0
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        self.field_at(&self.scent, point)
    }

    #[must_use]
    pub fn litter_at(&self, point: Point) -> u8 {
        self.field_at(&self.litter, point)
    }

    /// Whether the mark at a cell reads
    /// through flora (adults, and any
    /// feeding, bellowing, or freeze).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == KoalaStage::Adult
                || matches!(
                    s.behavior,
                    KoalaBehavior::Feeding
                        | KoalaBehavior::Bellowing
                        | KoalaBehavior::Frozen
                )
        })
    }

    /// The individual at a cell, adults
    /// first. A joey in the pouch rides at
    /// its mother's cell and is not shown
    /// separately; a torpid koala is not
    /// shown either — its tree is.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Koala> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != KoalaBehavior::Pouch
                    && s.behavior != KoalaBehavior::Torpor
            })
            .max_by_key(|s| match s.stage {
                KoalaStage::Adult => 2,
                KoalaStage::Juvenile => 1,
                KoalaStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: KoalaCoat,
        stage: KoalaStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and canopy rank. Higher ranks feed
    /// sooner and sleep and freeze longer.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: KoalaCoat,
        stage: KoalaStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < KOALA_POPULATION_CAP {
            self.population.push(Koala {
                pos,
                coat,
                stage,
                male,
                rank,
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 18,
                bellow_timer: 160
                    + u32::from(9u8.saturating_sub(rank)) * 60,
                mark_timer: 60
                    + u32::from(9u8.saturating_sub(rank)) * 40,
                ..Koala::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(
        &mut self,
        which: u8,
        pos: Point,
        strength: u8,
    ) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let strength = strength.min(KOALA_MAX);
        match which {
            0 => {
                if let Some(cell) = self.trees.get_mut(idx) {
                    *cell = strength;
                }
                if let Some(cell) = self.tree_base.get_mut(idx) {
                    *cell = (*cell).max(strength);
                }
            },
            1 => {
                if let Some(cell) = self.favourite.get_mut(idx) {
                    *cell = u8::from(strength > 0);
                }
            },
            2 => {
                if let Some(cell) = self.scent.get_mut(idx) {
                    *cell = strength;
                }
            },
            _ => {
                if let Some(cell) = self.litter.get_mut(idx) {
                    *cell = strength;
                }
            },
        }
        self.generated = true;
    }

    /// Stage a gum tree directly.
    pub fn add_tree(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a favourite gum tree directly:
    /// leaf stock plus the address flag.
    pub fn add_favourite_tree(
        &mut self,
        pos: Point,
        strength: u8,
    ) {
        self.stage_field(0, pos, strength);
        self.stage_field(1, pos, 1);
    }

    /// Stage a scent mark directly.
    pub fn add_scent(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage leaf litter directly.
    pub fn add_litter(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / KOALA_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &KoalaFields<'_>, idx: usize) -> u8 {
        koala_habitat_strength(
            KoalaFields::get(fields.depth, idx),
            KoalaFields::get(fields.moisture, idx),
            KoalaFields::get(fields.density, idx),
            KoalaFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Koala> {
        self.population
            .iter()
            .filter(|s| s.stage == KoalaStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and
    /// the leader's rank from the grown
    /// canopy.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Koala> = self
            .population
            .iter()
            .filter(|s| s.stage != KoalaStage::Joey)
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

    /// Seed the gum trees spaced over the
    /// best ground — the first few of them
    /// favourites, scent-marked already —
    /// then the founding canopy around the
    /// home tree, joeys in pouches, so the
    /// canopy is visible from the first
    /// dusk.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &KoalaFields<'_>) {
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
                        9u8.saturating_sub(KoalaFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x0C0A),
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
        // The home tree first, rich and a
        // favourite, then the rest spaced
        // over the ground; the first few
        // trees are favourites, already
        // carrying a resident male's scent.
        let mut tree_points = vec![home];
        self.add_favourite_tree(home, 9);
        self.add_scent(home, 6);
        self.add_litter(home, 4);
        for &(_, idx) in &ranked {
            if tree_points.len()
                >= usize::try_from(KOALA_TREE_CAP).unwrap_or(12)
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
                cell_hash(self.seed, point.x, point.y, 0x0C0B);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            if tree_points.len()
                < usize::try_from(KOALA_FAVOURITE_CAP)
                    .unwrap_or(3)
            {
                self.add_favourite_tree(point, stock);
                self.add_scent(point, 6);
            } else {
                self.add_tree(point, stock);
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
            KoalaStage::Adult,
            KoalaStage::Adult,
            KoalaStage::Adult,
            KoalaStage::Adult,
            KoalaStage::Adult,
            KoalaStage::Adult,
            KoalaStage::Juvenile,
            KoalaStage::Juvenile,
            KoalaStage::Joey,
            KoalaStage::Joey,
            KoalaStage::Joey,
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
                cell_hash(self.seed, point.x, point.y, 0x0C0C);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Koala {
                pos: point,
                coat: KoalaCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                target: home,
                belly: 5 + u8::try_from(roll % 4).unwrap_or(0),
                toxin: 10
                    + u32::try_from(roll % 20).unwrap_or(0),
                behavior: if *stage == KoalaStage::Joey {
                    KoalaBehavior::Pouch
                } else {
                    KoalaBehavior::Resting
                },
                bout_timer: 20
                    + u32::try_from(i.min(9)).unwrap_or(9) * 18,
                bellow_timer: 200
                    + u32::try_from(i.min(9)).unwrap_or(9) * 90,
                mark_timer: 60
                    + u32::try_from(i.min(9)).unwrap_or(9) * 40,
                ..Koala::default()
            });
        }
        self.refresh_metrics();
    }
}

impl KoalaEngine {
    /// Whether this koala is out right
    /// now: grown, awake, and the hour is
    /// kind. Sleeping is most of a koala's
    /// day and never counts as out.
    fn is_out(&self, koala: &Koala) -> bool {
        koala.stage != KoalaStage::Joey
            && self.activity >= 300
            && matches!(
                koala.behavior,
                KoalaBehavior::Waddling
                    | KoalaBehavior::Climbing
                    | KoalaBehavior::Feeding
                    | KoalaBehavior::Bellowing
                    | KoalaBehavior::Marking
                    | KoalaBehavior::Resting
            )
    }

    /// The gum tree this koala homes to:
    /// the strongest call — leaf stock and
    /// a favourite's familiarity over
    /// distance — among trees with stock
    /// worth climbing for, within reach of
    /// the canopy's centre.
    fn preferred_tree(&self, from: Point) -> Option<(Point, u8)> {
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.trees.iter().enumerate() {
            if stock < KOALA_TREE_LEAF_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 12 {
                continue;
            }
            let dist = manhattan(point, from);
            let favourite =
                self.favourite.get(idx).copied().unwrap_or(0) > 0;
            let call = koala_tree_call(stock, favourite, dist);
            if best.is_none_or(|(c, _, _)| call > c) {
                best = Some((call, point, stock));
            }
        }
        best.map(|(_, point, stock)| (point, stock))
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

    /// One slow waddle step toward a
    /// target.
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

    /// Territory confidence from rich
    /// trees, fresh scent marks, and those
    /// out: a stocked, marked canopy says
    /// the ground is worth feeding in the
    /// open. Marks decay, so confidence
    /// must be re-rubbed onto the trunks.
    fn refresh_confidence(&mut self) {
        self.rich_trees = u32::try_from(
            self.trees
                .iter()
                .filter(|&&c| c >= KOALA_TREE_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.fresh_marks = u32::try_from(
            self.scent
                .iter()
                .filter(|&&c| c >= KOALA_MARK_FRESH)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_trees * 50
            + self.fresh_marks * 30
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one koala into detox sleep in
    /// its fork.
    fn start_sleep(&mut self, i: usize) {
        let koala = &mut self.population[i];
        koala.behavior = KoalaBehavior::Sleeping;
        koala.feed_ticks_left = 0;
        koala.state_ticks =
            KOALA_SLEEP_TICKS + u32::from(koala.rank) * 12;
        koala.sleep_total = koala.sleep_total.saturating_add(1);
        self.sleeps = self.sleeps.saturating_add(1);
    }

    /// One koala tick: refresh the ground,
    /// age every stage, waddle / climb /
    /// feed / bellow / mark / sleep /
    /// freeze as a canopy, recover the
    /// rested trees, decay the scent.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, canopy, toxin, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &KoalaFields<'_>,
    ) -> Vec<KoalaEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.trees = vec![0; cells];
            self.tree_base = vec![0; cells];
            self.favourite = vec![0; cells];
            self.scent = vec![0; cells];
            self.litter = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = koala_activity_permille(phase, front);
        self.detox_rate = koala_detox_rate();
        self.heat_hug =
            front == Front::Heatwave && phase == SunPhase::Day;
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
        self.torpor_recovery =
            self.torpor_recovery.saturating_sub(1);

        // Witness candidate from last tick's
        // counts: three to seven cells off,
        // not sprinting, three-plus out
        // feeding or bellowing. Territory
        // confidence gates the payoff
        // itself, below.
        let head_dist = manhattan(head, self.centroid);
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && self.feeding_count + self.bellowing_count >= 3
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature,
        // depart, take a joey.
        let mut matured_now: Vec<KoalaCoat> = Vec::new();
        let mut emerged_now: Vec<KoalaCoat> = Vec::new();
        for koala in &mut self.population {
            koala.age = koala.age.saturating_add(1);
            match koala.stage {
                KoalaStage::Joey
                    if koala.age >= KOALA_JOEY_TICKS =>
                {
                    koala.stage = KoalaStage::Juvenile;
                    koala.age = 0;
                    koala.behavior = KoalaBehavior::Resting;
                    emerged_now.push(koala.coat);
                },
                KoalaStage::Juvenile
                    if koala.age >= KOALA_JUVENILE_TICKS =>
                {
                    koala.stage = KoalaStage::Adult;
                    koala.age = 0;
                    matured_now.push(koala.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == KoalaStage::Adult
                && s.age >= KOALA_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == KoalaStage::Adult)
            .count();
        if adults_now > KOALA_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| s.stage == KoalaStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - KOALA_ADULT_CAP;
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
            // A witnessed emergence pays only
            // on ground the marks still make
            // believable, and only through
            // the gate.
            let witnessed = self.watching
                && self.witness_ticks >= 10
                && self.fresh_marks >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.fresh_marks * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = KOALA_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(KoalaEvent::Emerged {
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
            events.push(KoalaEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a joey in season:
        // into the backward-opening pouch,
        // coat and rank inherited.
        let females = self
            .population
            .iter()
            .filter(|s| s.stage == KoalaStage::Adult && !s.male)
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|s| s.stage == KoalaStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < KOALA_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == KoalaStage::Adult && !s.male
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
            self.population.push(Koala {
                pos: mother.pos,
                coat: mother.coat,
                stage: KoalaStage::Joey,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: KoalaBehavior::Pouch,
                ..Koala::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(KoalaEvent::Born { coat: mother.coat });
        }

        // Frost torpor and heat trunk-hug:
        // the canopy goes quiet and stays
        // quiet.
        let torpor = self.activity == 0 && front == Front::Frost;
        if torpor && !self.was_torpor {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.torpors = self.torpors.saturating_add(1);
                self.torpor_recovery = KOALA_TORPOR_RECOVERY;
                events.push(KoalaEvent::Torpor { count });
            }
        }
        self.was_torpor = torpor;
        if self.heat_hug && !self.was_hug {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != KoalaStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.trunk_hugs =
                    self.trunk_hugs.saturating_add(1);
                events.push(KoalaEvent::TrunkHug { count });
            }
        }
        self.was_hug = self.heat_hug;

        // The alarm: the nearest koala out
        // decides whether everyone climbs
        // higher and freezes. The bout in
        // progress is lost; stillness is the
        // whole answer, and it pays nothing.
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && koala_alarm(dist, sprinting)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let s = self.population[i];
                if s.stage != KoalaStage::Joey
                    && !matches!(
                        s.behavior,
                        KoalaBehavior::Torpor
                            | KoalaBehavior::Frozen
                            | KoalaBehavior::Sleeping
                            | KoalaBehavior::TrunkHug
                    )
                {
                    count += 1;
                    let koala = &mut self.population[i];
                    koala.behavior = KoalaBehavior::Frozen;
                    koala.state_ticks = KOALA_FREEZE_TICKS
                        + u32::from(koala.rank) * 12;
                    koala.feed_ticks_left = 0;
                    koala.freeze_total =
                        koala.freeze_total.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.freezes = self.freezes.saturating_add(count);
                self.alarm_cooldown = KOALA_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(KoalaEvent::Alarm { count });
            }
        }

        let canopy_out = self.activity >= 300
            && !self.heat_hug
            && self.torpor_recovery == 0;
        let stepping = self.ticks.is_multiple_of(KOALA_STEP_TICKS);
        let centroid = self.centroid;
        let trees_field = self.trees.clone();
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == KoalaStage::Adult && !s.male)
            .map(|s| s.pos)
            .collect();
        let mut thawed_now = 0u32;
        let mut bouts_done: Vec<(KoalaCoat, u32, u8)> = Vec::new();
        let mut bellows_done: Vec<KoalaCoat> = Vec::new();
        let mut stripped_now: Vec<KoalaCoat> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // The freeze runs first: high in
            // the canopy, immobile, then a
            // thaw and a resume. Nothing
            // interrupts it but time.
            if s.behavior == KoalaBehavior::Frozen {
                let koala = &mut self.population[i];
                koala.state_ticks =
                    koala.state_ticks.saturating_sub(1);
                if koala.state_ticks == 0 {
                    koala.behavior = KoalaBehavior::Resting;
                    self.thaws = self.thaws.saturating_add(1);
                    thawed_now += 1;
                }
                continue;
            }
            // Joeys ride in the pouch: pouch
            // cell is the nearest mother's
            // cell, belly growing on hers.
            if s.stage == KoalaStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let koala = &mut self.population[i];
                koala.behavior = KoalaBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, s.pos))
                {
                    koala.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && koala.belly < KOALA_BELLY_MAX
                {
                    koala.belly += 1;
                }
                continue;
            }
            if torpor || self.torpor_recovery > 0 {
                // Frost, or the long recovery
                // after it: huddled torpor.
                self.population[i].behavior =
                    KoalaBehavior::Torpor;
                continue;
            }
            if self.heat_hug {
                // Heat: down to the cool trunk,
                // belly against the bark,
                // activity gone.
                if let Some(trunk) =
                    self.nearest_field(&trees_field, s.pos, 1)
                {
                    if s.pos == trunk {
                        self.population[i].behavior =
                            KoalaBehavior::TrunkHug;
                    } else {
                        self.population[i].behavior =
                            KoalaBehavior::Waddling;
                        if stepping {
                            let next =
                                self.step_toward(s.pos, trunk);
                            self.population[i].pos = next;
                        }
                    }
                } else {
                    self.population[i].behavior =
                        KoalaBehavior::TrunkHug;
                }
                continue;
            }
            // Detox sleep: toxin sheds at the
            // visible rate, and nobody wakes
            // for the day shift — sleep is
            // most of a koala's day.
            if s.behavior == KoalaBehavior::Sleeping {
                self.sleeping_ticks =
                    self.sleeping_ticks.saturating_add(1);
                let koala = &mut self.population[i];
                if self.ticks.is_multiple_of(2) {
                    koala.toxin = koala.toxin.saturating_sub(1);
                }
                koala.state_ticks =
                    koala.state_ticks.saturating_sub(1);
                if koala.state_ticks == 0 {
                    if canopy_out
                        && koala.toxin <= KOALA_TOXIN_WAKE
                    {
                        koala.behavior = KoalaBehavior::Resting;
                    } else {
                        // Still loaded, or still
                        // day: another stretch in
                        // the fork.
                        koala.state_ticks = 60;
                    }
                }
                continue;
            }
            if !canopy_out {
                // The day shift, or weather
                // too poor to feed in: sleep it
                // off in the fork.
                self.start_sleep(i);
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            // The toxin economy, enforced: a
            // load too high forces sleep
            // whatever the plan was.
            if s.toxin >= KOALA_TOXIN_SLEEP {
                self.start_sleep(i);
                continue;
            }
            // Feeding bout in progress: bite
            // after bite strips the tree,
            // fills the belly, raises the
            // toxin load, drops litter below.
            if s.feed_ticks_left > 0 {
                self.feeding_ticks =
                    self.feeding_ticks.saturating_add(1);
                self.population[i].behavior =
                    KoalaBehavior::Feeding;
                let stock = self.tree_at(s.target);
                if self.ticks.is_multiple_of(KOALA_BITE_TICKS)
                    && stock > 0
                {
                    self.bites = self.bites.saturating_add(1);
                    let koala = &mut self.population[i];
                    koala.bout_bites =
                        koala.bout_bites.saturating_add(1);
                    koala.bite_total =
                        koala.bite_total.saturating_add(1);
                    koala.toxin = (koala.toxin
                        + KOALA_TOXIN_PER_BITE)
                        .min(KOALA_TOXIN_MAX);
                    if koala.belly < KOALA_BELLY_MAX
                        && koala.bout_bites.is_multiple_of(3)
                    {
                        koala.belly += 1;
                    }
                    // Every third bite takes a
                    // whole leaf cluster off the
                    // tree's stock.
                    if koala.bout_bites.is_multiple_of(3)
                        && let Some(idx) = self.index(s.target)
                    {
                        if let Some(cell) =
                            self.trees.get_mut(idx)
                        {
                            *cell = cell.saturating_sub(1);
                            if *cell == 0 {
                                self.tree_strippings = self
                                    .tree_strippings
                                    .saturating_add(1);
                                stripped_now.push(s.coat);
                            }
                        }
                        if let Some(cell) =
                            self.litter.get_mut(idx)
                        {
                            *cell = (*cell).max(8);
                        }
                    }
                }
                let stock_left = self.tree_at(s.target);
                let koala = &mut self.population[i];
                koala.feed_ticks_left -= 1;
                if koala.feed_ticks_left == 0 || stock_left == 0 {
                    koala.feed_ticks_left = 0;
                    koala.bout_timer =
                        420 + u32::from(koala.rank) * 40;
                    koala.bout_total =
                        koala.bout_total.saturating_add(1);
                    bouts_done.push((
                        s.coat,
                        koala.bout_bites,
                        s.bout_richness,
                    ));
                    koala.bout_bites = 0;
                    koala.behavior = KoalaBehavior::Resting;
                }
                continue;
            }
            // Climbing in progress: up the
            // trunk, then feed if the hour
            // and the timer say so.
            if s.behavior == KoalaBehavior::Climbing {
                let stock = self.tree_at(s.target);
                let koala = &mut self.population[i];
                koala.state_ticks =
                    koala.state_ticks.saturating_sub(1);
                if koala.state_ticks == 0 {
                    if koala.bout_timer == 0
                        && stock >= KOALA_TREE_LEAF_MIN
                    {
                        koala.behavior = KoalaBehavior::Feeding;
                        koala.feed_ticks_left = KOALA_FEED_TICKS;
                        koala.bout_bites = 0;
                        koala.bout_richness = stock;
                        events.push(
                            KoalaEvent::FeedingStarted {
                                coat: s.coat,
                            },
                        );
                    } else {
                        koala.behavior = KoalaBehavior::Resting;
                    }
                }
                continue;
            }
            // Bellowing in progress: a sound
            // far larger than the animal.
            if s.behavior == KoalaBehavior::Bellowing {
                let koala = &mut self.population[i];
                koala.state_ticks =
                    koala.state_ticks.saturating_sub(1);
                if koala.state_ticks == 0 {
                    koala.behavior = KoalaBehavior::Resting;
                    koala.bellow_timer =
                        700 + u32::from(koala.rank) * 50;
                    koala.bellow_total =
                        koala.bellow_total.saturating_add(1);
                    self.bellows = self.bellows.saturating_add(1);
                    bellows_done.push(s.coat);
                }
                continue;
            }
            // Scent marking in progress: chest
            // gland down the trunk.
            if s.behavior == KoalaBehavior::Marking {
                let koala = &mut self.population[i];
                koala.state_ticks =
                    koala.state_ticks.saturating_sub(1);
                if koala.state_ticks == 0 {
                    koala.behavior = KoalaBehavior::Resting;
                    koala.mark_timer =
                        600 + u32::from(koala.rank) * 40;
                    if let Some(idx) = self.index(s.target)
                        && let Some(cell) =
                            self.scent.get_mut(idx)
                    {
                        *cell = KOALA_MAX;
                    }
                    self.marks = self.marks.saturating_add(1);
                    events.push(KoalaEvent::ScentMarked {
                        coat: s.coat,
                    });
                }
                continue;
            }
            // Awake in the canopy: timers run,
            // then the fork decides — mark,
            // bellow, feed, sleep, or waddle
            // to a better tree.
            {
                let koala = &mut self.population[i];
                koala.bout_timer =
                    koala.bout_timer.saturating_sub(1);
                koala.bellow_timer =
                    koala.bellow_timer.saturating_sub(1);
                koala.mark_timer =
                    koala.mark_timer.saturating_sub(1);
            }
            let in_tree = s.pos == s.target
                && self.tree_at(s.target) >= KOALA_TREE_LEAF_MIN;
            if in_tree && s.behavior == KoalaBehavior::Waddling {
                // Just arrived at the trunk from
                // the ground: up into the fork.
                let koala = &mut self.population[i];
                koala.behavior = KoalaBehavior::Climbing;
                koala.state_ticks = KOALA_CLIMB_TICKS;
                self.climbs = self.climbs.saturating_add(1);
                continue;
            }
            if in_tree {
                self.population[i].behavior =
                    KoalaBehavior::Resting;
                let koala = self.population[i];
                if koala.male
                    && koala.stage == KoalaStage::Adult
                    && koala.mark_timer == 0
                {
                    let k = &mut self.population[i];
                    k.behavior = KoalaBehavior::Marking;
                    k.state_ticks = KOALA_MARK_TICKS;
                } else if koala.male
                    && koala.stage == KoalaStage::Adult
                    && koala.belly >= 6
                    && koala.bellow_timer == 0
                    && matches!(
                        phase,
                        SunPhase::Dusk | SunPhase::Night
                    )
                {
                    let k = &mut self.population[i];
                    k.behavior = KoalaBehavior::Bellowing;
                    k.state_ticks = KOALA_BELLOW_TICKS;
                } else if koala.bout_timer == 0 {
                    let richness = self.tree_at(s.target);
                    let k = &mut self.population[i];
                    k.behavior = KoalaBehavior::Feeding;
                    k.feed_ticks_left = KOALA_FEED_TICKS;
                    k.bout_bites = 0;
                    k.bout_richness = richness;
                    events.push(KoalaEvent::FeedingStarted {
                        coat: s.coat,
                    });
                } else if koala.toxin >= 50 {
                    // Fed, loaded, timer running:
                    // sleep the toxin off.
                    self.start_sleep(i);
                }
                continue;
            }
            // Not in a worthwhile tree: home
            // to the tree that calls loudest
            // — a favourite further off beats
            // a stranger underfoot — waddle
            // there slowly, and climb.
            let anchored = manhattan(s.pos, centroid) <= 10;
            let chosen = if anchored {
                self.preferred_tree(s.pos)
            } else {
                None
            };
            if let Some((tree, _stock)) = chosen {
                self.population[i].target = tree;
                if s.pos == tree {
                    let koala = &mut self.population[i];
                    koala.behavior = KoalaBehavior::Climbing;
                    koala.state_ticks = KOALA_CLIMB_TICKS;
                    self.climbs = self.climbs.saturating_add(1);
                } else {
                    self.population[i].behavior =
                        KoalaBehavior::Waddling;
                    if stepping {
                        let next = self.step_toward(s.pos, tree);
                        self.population[i].pos = next;
                    }
                }
            } else if stepping && manhattan(s.pos, centroid) > 2 {
                self.population[i].behavior =
                    KoalaBehavior::Waddling;
                let next = self.step_toward(s.pos, centroid);
                self.population[i].pos = next;
            } else {
                self.population[i].behavior =
                    KoalaBehavior::Resting;
            }
        }
        if thawed_now > 0 {
            events.push(KoalaEvent::Thawed {
                count: thawed_now,
            });
        }
        for coat in stripped_now {
            events.push(KoalaEvent::TreeStripped { coat });
        }
        // Mothers carrying joeys pay for the
        // pouch out of their own belly, and
        // every belly slowly empties.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == KoalaStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == KoalaStage::Adult && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                mother.belly = mother.belly.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(180) {
            for koala in &mut self.population {
                if koala.stage == KoalaStage::Adult {
                    koala.belly = koala.belly.saturating_sub(1);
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
        self.waddling_count = 0;
        self.climbing_count = 0;
        self.feeding_count = 0;
        self.bellowing_count = 0;
        self.marking_count = 0;
        self.sleeping_count = 0;
        self.frozen_count = 0;
        self.trunk_hug_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        let mut toxin_sum = 0u32;
        self.max_toxin = 0;
        for s in &self.population {
            match s.stage {
                KoalaStage::Joey => self.joeys += 1,
                KoalaStage::Juvenile => self.juveniles += 1,
                KoalaStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                    toxin_sum += s.toxin;
                    self.max_toxin = self.max_toxin.max(s.toxin);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                KoalaBehavior::Waddling => {
                    self.waddling_count += 1;
                    self.foraging_count += 1;
                },
                KoalaBehavior::Climbing => {
                    self.climbing_count += 1;
                    self.foraging_count += 1;
                },
                KoalaBehavior::Marking => {
                    self.marking_count += 1;
                    self.foraging_count += 1;
                },
                KoalaBehavior::Feeding => {
                    self.feeding_count += 1;
                },
                KoalaBehavior::Bellowing => {
                    self.bellowing_count += 1;
                },
                KoalaBehavior::Sleeping => {
                    self.sleeping_count += 1;
                },
                KoalaBehavior::Frozen => {
                    self.frozen_count += 1;
                    self.alarmed_count += 1;
                },
                KoalaBehavior::TrunkHug => {
                    self.trunk_hug_count += 1;
                },
                KoalaBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                KoalaBehavior::Resting
                | KoalaBehavior::Torpor => {},
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_toxin =
            toxin_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_feeding =
            self.peak_feeding.max(self.feeding_count);
        self.peak_bellowing =
            self.peak_bellowing.max(self.bellowing_count);
        self.peak_sleeping =
            self.peak_sleeping.max(self.sleeping_count);
        self.peak_frozen = self.peak_frozen.max(self.frozen_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Bouts complete: the tree is poorer,
        // the toxin load higher, and the
        // witness payoff if it was earned —
        // scaled by those out, the fresh
        // scent marks, the pouch joeys, and
        // the dusk/night bonus.
        for (coat, bites, richness) in bouts_done {
            self.feed_bouts = self.feed_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= KOALA_WITNESS_TICKS
                && self.confidence >= KOALA_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let phase_bonus = match phase {
                    SunPhase::Dusk | SunPhase::Night => 8,
                    SunPhase::Dawn => 4,
                    SunPhase::Day => 0,
                };
                let points = KOALA_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + u32::from(richness) * 2
                    + bites / 2
                    + self.fresh_marks * 2
                    + self.pouch_count * 2
                    + phase_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = KOALA_PAID_COOLDOWN;
                events.push(KoalaEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    bites,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(KoalaEvent::BoutDone {
                    coat,
                    bites,
                    richness,
                });
            }
        }

        // Bellows complete: a witnessed
        // bellow pays like a bout — never
        // for the crowding that froze the
        // canopy, only for the patience
        // beside it.
        for coat in bellows_done {
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= KOALA_WITNESS_TICKS
                && self.confidence >= KOALA_CONFIDENCE_MIN
                && self.paid_gate == 0;
            let points = if paid {
                let phase_bonus = match phase {
                    SunPhase::Dusk | SunPhase::Night => 8,
                    SunPhase::Dawn => 4,
                    SunPhase::Day => 0,
                };
                let pts = KOALA_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.fresh_marks * 2
                    + self.pouch_count * 2
                    + phase_bonus;
                self.witnessed_bellows =
                    self.witnessed_bellows.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = KOALA_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(KoalaEvent::Bellowed {
                coat,
                witnessed: paid,
                points,
            });
        }

        // Gathering: the canopy out together
        // and cohesive over its gum trees.
        if self.out_count >= KOALA_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = KOALA_GATHERING_COOLDOWN;
            events.push(KoalaEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: rested trees recover toward
        // their ceiling — a tree being fed
        // on is not rested — scent marks
        // decay, leaf litter fades slowly.
        if self.ticks.is_multiple_of(60) {
            let fed_on: Vec<Point> = self
                .population
                .iter()
                .filter(|s| {
                    s.behavior == KoalaBehavior::Feeding
                })
                .map(|s| s.target)
                .collect();
            for idx in 0..self.trees.len() {
                let base =
                    self.tree_base.get(idx).copied().unwrap_or(0);
                if base == 0
                    || self.trees[idx] >= base
                    || fed_on.contains(&self.point_of(idx))
                    || self.habitat.get(idx).copied().unwrap_or(0)
                        < 4
                {
                    continue;
                }
                self.trees[idx] += 1;
            }
        }
        if self.ticks.is_multiple_of(180) {
            for cell in &mut self.scent {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.litter {
                *cell = cell.saturating_sub(1);
            }
        }
        self.refresh_confidence();
        self.tree_cells = u32::try_from(
            self.trees
                .iter()
                .filter(|&&c| c >= KOALA_TREE_LEAF_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.favourite_trees = u32::try_from(
            self.favourite.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.scent_cells = u32::try_from(
            self.scent
                .iter()
                .filter(|&&c| c >= KOALA_MARK_FRESH)
                .count(),
        )
        .unwrap_or(0);
        self.litter_cells = u32::try_from(
            self.litter
                .iter()
                .filter(|&&c| c >= KOALA_LITTER_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over the leaf litter.
        self.head_litter = self.litter_at(head);
        if self.head_litter >= KOALA_LITTER_MIN {
            self.head_litter_ticks =
                self.head_litter_ticks.saturating_add(1);
            if !self.was_on_litter {
                events.push(KoalaEvent::LitterHit {
                    strength: self.head_litter,
                });
            }
            self.was_on_litter = true;
        } else {
            self.was_on_litter = false;
        }
        events
    }
}

impl KoalaEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "frost torpor, huddled";
        }
        if self.torpor_recovery > 0 && self.activity <= 150 {
            return "torpor recovery";
        }
        if self.heat_hug {
            return "hugging cool trunks";
        }
        if self.frozen_count > 0 {
            return "frozen high in the canopy";
        }
        if self.watching && self.bellowing_count > 0 {
            return "bellowing under your witness";
        }
        if self.watching && self.feeding_count > 0 {
            return "feeding under your witness";
        }
        if self.bellowing_count > 0 {
            return "bellowing at the dusk";
        }
        if self.feeding_count > 0 {
            return "stripping the gum leaves";
        }
        if self.activity < 300 {
            return "detox sleep in the forks";
        }
        if self.sleeping_count > 0
            && self.sleeping_count >= self.out_count
        {
            return "sleeping off the toxin";
        }
        if self.out_count >= KOALA_GATHERING_MIN {
            return "canopy out over its gum trees";
        }
        if self.out_count > 0 {
            return "waddling trunk to trunk";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: frozen (`✦`)
    /// over bellowing (`♪`) over feeding
    /// (`♧`) over marking (`✿`) over
    /// sleeping (`☾`) over trunk-hugging
    /// (`♨`) over climbing (`↟`) over adult
    /// (`♜`) over young-at-foot (`♟`) over
    /// joey (`▪`) over favourite tree (`♥`)
    /// over rich tree (`♠`) over tree (`♤`)
    /// over fresh scent (`✿`) over leaf
    /// litter (`◌`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.behavior {
                KoalaBehavior::Frozen => '✦',
                KoalaBehavior::Bellowing => '♪',
                KoalaBehavior::Feeding => '♧',
                KoalaBehavior::Marking => '✿',
                KoalaBehavior::Sleeping => '☾',
                KoalaBehavior::TrunkHug => '♨',
                KoalaBehavior::Climbing => '↟',
                _ => match s.stage {
                    KoalaStage::Adult => '♜',
                    KoalaStage::Juvenile => '♟',
                    KoalaStage::Joey => '▪',
                },
            });
        }
        let stock = self.tree_at(point);
        if stock >= KOALA_TREE_LEAF_MIN && self.is_favourite(point)
        {
            return Some('♥');
        }
        if stock >= KOALA_TREE_RICH {
            return Some('♠');
        }
        if stock >= KOALA_TREE_LEAF_MIN {
            return Some('♤');
        }
        if self.scent_at(point) >= KOALA_MARK_FRESH {
            return Some('✿');
        }
        if self.litter_at(point) >= KOALA_LITTER_MIN {
            return Some('◌');
        }
        None
    }

    /// The colour a koala actually shows:
    /// paler asleep or frozen, deeper at
    /// the leaves.
    const fn shown_color(koala: &Koala) -> (u8, u8, u8) {
        let (r, g, b) = koala.coat.color();
        match koala.behavior {
            KoalaBehavior::Sleeping | KoalaBehavior::Frozen => (
                r.saturating_add(35),
                g.saturating_add(38),
                b.saturating_add(48),
            ),
            KoalaBehavior::Feeding
            | KoalaBehavior::Bellowing
            | KoalaBehavior::Marking => (
                r.saturating_add(20),
                g.saturating_sub(5),
                b.saturating_sub(18),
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
        if self.tree_at(point) >= KOALA_TREE_LEAF_MIN {
            return Some(if self.is_favourite(point) {
                (70, 150, 95)
            } else {
                (85, 140, 90)
            });
        }
        if self.scent_at(point) >= KOALA_MARK_FRESH {
            return Some((150, 110, 70));
        }
        if self.litter_at(point) >= KOALA_LITTER_MIN {
            return Some((175, 160, 110));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a koala, gum green over trees
    /// (deeper for favourites), scent
    /// brown, litter straw. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if matches!(
                s.behavior,
                KoalaBehavior::Frozen
                    | KoalaBehavior::Bellowing
                    | KoalaBehavior::Feeding
            ) {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                KoalaStage::Adult => 0.42,
                KoalaStage::Juvenile => 0.32,
                KoalaStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let stock = self.tree_at(point);
        if stock >= 2 {
            let color = if self.is_favourite(point) {
                (70, 150, 95)
            } else {
                (85, 140, 90)
            };
            return Some((
                color,
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let scent = self.scent_at(point);
        if scent >= 3 {
            return Some((
                (150, 110, 70),
                f32::from(scent).mul_add(0.03, 0.04),
            ));
        }
        let litter = self.litter_at(point);
        if litter >= 3 {
            return Some((
                (175, 160, 110),
                f32::from(litter).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "koala {} · {} adult · {} out · {} feeding · {} bellowing · {} marking · {} sleeping · {} frozen · {} trunk-hugging · {} young-at-foot · {} joey ({} in pouch) · {} rich tree(s) ({} favourite) · {} fresh mark(s) · toxin {} (detox {}/100t) · confidence {} · cohesion {} [F21]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.feeding_count,
            self.bellowing_count,
            self.marking_count,
            self.sleeping_count,
            self.frozen_count,
            self.trunk_hug_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.rich_trees,
            self.favourite_trees,
            self.fresh_marks,
            self.mean_toxin,
            self.detox_rate,
            self.confidence,
            self.cohesion,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts + self.witnessed_bellows >= 2
            && self.gatherings >= 1
        {
            "Koala Keeper"
        } else if self.witnessed_bellows >= 1
            || self.witnessed_bouts >= 2
        {
            "Bellow Witness"
        } else if self.witnessed_bouts >= 1
            || self.witnessed_emergences >= 1
        {
            "Joey Watcher"
        } else if self.gatherings >= 1 || self.feed_bouts >= 3 {
            "Canopy Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Leaf Spotter"
        } else {
            "Gum Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "koala: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} climb(s), {} feeding bout(s) ({} witnessed +{} pts), {} bite(s), {} tree stripping(s), {} bellow(s) ({} witnessed), {} scent mark(s), {} detox sleep(s), {} alarm(s) ({} freeze(s), {} thaw(s)), {} foraging tick(s), {} feeding tick(s), {} sleeping tick(s), {} pouch tick(s), {} trunk hug(s), {} torpor(s), {} litter tick(s) under head, peak {} adult / {} out / {} feeding / {} bellowing / {} sleeping / {} frozen, peak cohesion {}, peak confidence {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.climbs,
            self.feed_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.bites,
            self.tree_strippings,
            self.bellows,
            self.witnessed_bellows,
            self.marks,
            self.sleeps,
            self.alarms,
            self.freezes,
            self.thaws,
            self.foraging_ticks,
            self.feeding_ticks,
            self.sleeping_ticks,
            self.pouch_ticks,
            self.trunk_hugs,
            self.torpors,
            self.head_litter_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_feeding,
            self.peak_bellowing,
            self.peak_sleeping,
            self.peak_frozen,
            self.peak_cohesion,
            self.peak_confidence,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size
    /// the koala fields if they are stale.
    pub fn ensure_koala(&mut self) {
        self.ensure_echidna();
        self.koala
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the koala marks (F21), with
    /// audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_koala_view(&mut self) -> bool {
        self.ensure_koala();
        let view = self.koala.toggle_view();
        self.emit_audio(AudioEvent::Koala {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Koala,
            if view {
                format!(
                    "Koala view on: {}, {} adult(s) ({} out, {} feeding, {} bellowing, {} marking, {} sleeping, {} frozen, {} trunk-hugging), {} young-at-foot, {} joey(s) ({} in pouch), {} rich tree(s) ({} favourite), {} fresh scent mark(s), mean toxin {} detoxing at {}/100t, confidence {}, cohesion {}; witness a feeding bout or a bellow from three to seven cells off and it pays, crowding the canopy freezes everyone high and pays nothing",
                    self.koala.display_state(),
                    self.koala.adults,
                    self.koala.out_count,
                    self.koala.feeding_count,
                    self.koala.bellowing_count,
                    self.koala.marking_count,
                    self.koala.sleeping_count,
                    self.koala.frozen_count,
                    self.koala.trunk_hug_count,
                    self.koala.juveniles,
                    self.koala.joeys,
                    self.koala.pouch_count,
                    self.koala.rich_trees,
                    self.koala.favourite_trees,
                    self.koala.fresh_marks,
                    self.koala.mean_toxin,
                    self.koala.detox_rate,
                    self.koala.confidence,
                    self.koala.cohesion,
                )
            } else {
                "Koala view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Koala: canopy marks {} (F21 toggles; the canopy homes to its favourite gum trees, feeds at dusk, and sleeps the toxin off — witness the feeding or the bellowing from three to seven cells off, never crowd the canopy).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Koala tick (see `koala.rs`): the
    /// canopy over the final flora and
    /// water. Runs after echidna, before
    /// the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every koala event narrated"
    )]
    pub fn update_koala(&mut self) {
        if self.state != GameState::Playing
            || !KoalaEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_koala();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = KoalaFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.koala.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Soft leaf litter under the head is
        // easy going: stamina back.
        if self.koala.head_litter >= KOALA_LITTER_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                KoalaEvent::Matured {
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
                            format!("koala +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Koala {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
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
                KoalaEvent::Emerged {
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
                            format!("koala EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Koala {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        if witnessed {
                            format!(
                                "A {} joey came out of the pouch under your witness, pap stage behind it, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey came out of the pouch to ride its mother's back",
                                coat.name()
                            )
                        },
                    );
                },
                KoalaEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "koala CANOPY OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "{out_count} koalas are out together over their gum trees, cohesion {cohesion}"
                        ),
                    );
                },
                KoalaEvent::FeedingStarted { coat } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 4,
                        detail: coat.bellow_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "A {} settled into a gum tree to feed; witness the bout from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                KoalaEvent::BoutWitnessed {
                    coat,
                    out_count,
                    bites,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Koala {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("koala BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "You witnessed the {} strip a gum tree of richness {richness} in {bites} bite(s) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                KoalaEvent::BoutDone {
                    coat,
                    bites,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 4,
                        detail: coat.bellow_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "The {} finished a feeding bout, {bites} bite(s) into a tree of richness {richness}; the toxin load says sleep soon",
                            coat.name()
                        ),
                    );
                },
                KoalaEvent::TreeStripped { coat } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "A gum tree stripped to nothing under the {}; it recovers while rested",
                            coat.name()
                        ),
                    );
                },
                KoalaEvent::Bellowed {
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
                            format!("koala BELLOW +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Koala {
                        moment: 0,
                        detail: coat.bellow_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        if witnessed {
                            format!(
                                "The {} bellowed under your witness and it paid, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} bellowed across the canopy, far larger than the animal making it",
                                coat.name()
                            )
                        },
                    );
                },
                KoalaEvent::ScentMarked { coat } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 4,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "A {} rubbed his chest gland down a trunk; the fresh mark raises the canopy's confidence",
                            coat.name()
                        ),
                    );
                },
                KoalaEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "koala FREEZE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "{count} koala(s) climbed higher and froze in the canopy; crowding pays nothing — witness the feeding from three to seven cells off"
                        ),
                    );
                },
                KoalaEvent::Thawed { count } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "{count} koala(s) thawed and resumed as if nothing happened"
                        ),
                    );
                },
                KoalaEvent::LitterHit { strength } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        "You crossed soft koala leaf litter; the fallen leaves are easy going"
                            .to_string(),
                    );
                },
                KoalaEvent::TrunkHug { count } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "{count} koala(s) settled against cool trunks against the heat"
                        ),
                    );
                },
                KoalaEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Koala {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Koala,
                        format!(
                            "{count} koala(s) sank into frost torpor, huddled; recovery is long"
                        ),
                    );
                },
                KoalaEvent::Born { .. } => {},
            }
        }
    }
}
