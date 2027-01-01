//! Quokka Engine: the island thicket finally grins back.
//!
//! Playtest evidence (2027-01-01, headless playtest): the canopy,
//! cover, mob, mound, and thicket engines hold together — a koala
//! sleeping off its leaves, a wombat plugging its door with a rump, an
//! echidna tongue-flicking a mound dry, a bilby vanishing down its
//! spiral — but `quokka` appeared nowhere in src, tests, benches,
//! examples, README, or index.html, and nothing lived the way a quokka
//! lives. Nothing browsed an island thicket shrub by shrub, banked
//! the surplus in its tail against a lean season, hopped curiously
//! toward a quiet watcher and stopped to grin, or scattered into the
//! thicket at a sprint with its joey popping out to hide beside it.
//!
//! The Quokka Engine puts the colony in:
//!
//! * **Browse shrubs are the larder.** Twelve shrubs (`♧` rich, `♤`
//!   thinning, `♥` a home shrub) carry leaf stock, cropped bite by
//!   bite in browsing bouts (`❦`). A cropped shrub recovers only while
//!   rested — and the pruning (`◌`) turns it, so a rested, pruned
//!   shrub regrows richer than it was: a visible browse economy
//!   written in cropped twigs.
//! * **Tail-fat reserves.** A well-fed adult banks surplus in its tail
//!   (the HUD reports the mean); when the belly runs low it burns tail
//!   fat instead of starving, so the colony rides out poor browsing
//!   and a lean front. Mothers pay for the pouch the same way.
//! * **Curiosity and the grin.** Calm quokkas hop toward a quiet
//!   player and stop three to five cells off, posing grin bouts (`☺`)
//!   — the famous quokka grin. Witness the grin (or a browsing bout)
//!   from three to seven cells off, not sprinting, and it pays,
//!   scaled by those out, shrub richness, grins posed, pouch joeys,
//!   tail-fat, and a dusk/night bonus — confidence-gated (≥200), one
//!   paid witnessing per 900 ticks. Sprint within five cells, or crowd
//!   within two, and every quokka out scatters into thicket cover and
//!   vanishes from the renderers; a pouch joey pops out and hides in
//!   cover with its mother, rejoining after calm. Crowding pays
//!   nothing, ever.
//! * **Crepuscular hours, weather.** Dusk is the peak, night close
//!   behind, dawn a stir, day spent resting in cover. Heat sends the
//!   colony to shade hollows to lick their forearms (`♨`) and cool;
//!   frost huddles it in cover with a slow recovery (~540 ticks) that
//!   outlasts the front.
//! * **Visible.** Hoppers, browsers, grinners, shade-resters, and
//!   forearm-lickers paint in terminal, web, and screenshot; the
//!   scattered and cover-resting are genuinely not shown — vanished is
//!   vanished. F23 toggles them (F1-F22 are all taken), and the HUD
//!   segment reports the colony by role, its cohesion, its confidence,
//!   its mean tail-fat, and the mean heat load with its cooling rate.
//!   Five coats, grey to golden; joeys inherit coat and rank; ranks
//!   Island Stranger to Quokka Keeper; gatherings of five-plus out
//!   together and cohesive are announced.
//!
//! Pure arithmetic over water depth, moisture, flora density, flame,
//! sun phase, and front: the same dusk always raises the same colony,
//! in terminal, web, screenshot, and replay. No RNG stream is consumed.
//!

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most quokkas (all stages) alive at once.
pub const QUOKKA_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const QUOKKA_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const QUOKKA_JOEY_TICKS: u32 = 1_200;
/// Ticks a young-at-foot grows to adult.
pub const QUOKKA_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const QUOKKA_ADULT_TICKS: u32 = 6_000;
/// Ticks between slow hopping steps:
/// quokkas are in no hurry, ever.
pub const QUOKKA_STEP_TICKS: u64 = 10;
/// Ticks settling into a shrub before
/// browsing it.
pub const QUOKKA_APPROACH_TICKS: u32 = 20;
/// Ticks one browsing bout lasts if the
/// shrub holds out that long.
pub const QUOKKA_BROWSE_TICKS: u32 = 72;
/// Ticks between individual pruned inside
/// a bout: chew, chew, swallow.
pub const QUOKKA_BITE_TICKS: u64 = 6;
/// Ticks one dusk grin lasts.
pub const QUOKKA_GRIN_TICKS: u32 = 40;
/// Ticks resting in a shade hollow in the.
pub const QUOKKA_SHADE_TICKS: u32 = 24;
/// Base ticks of cooling rest in a shade hollow;
/// rank stretches it so the thicket does
/// not wake all at once.
pub const QUOKKA_COVER_REST_TICKS: u32 = 160;
/// Base ticks scattered in cover, vanished
/// after an alarm.
pub const QUOKKA_SCATTER_TICKS: u32 = 150;
/// Witness ticks three-to-seven cells
/// from the centroid that earn payout.
pub const QUOKKA_WITNESS_TICKS: u32 = 20;
/// Quokkas out together that make a
/// gathering.
pub const QUOKKA_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const QUOKKA_GATHERING_COOLDOWN: u32 = 900;
/// Ticks after an alarm before the next.
pub const QUOKKA_ALARM_COOLDOWN: u32 = 320;
/// Leaf-pruned strength that rewards the
/// head.
pub const QUOKKA_PRUNED_MIN: u8 = 4;
/// Field strength cap.
pub const QUOKKA_MAX: u8 = 9;
/// Leaf stock worth hopping for.
pub const QUOKKA_SHRUB_LEAF_MIN: u8 = 3;
/// Leaf stock that reads as rich.
pub const QUOKKA_SHRUB_RICH: u8 = 5;
/// Most island shrubs leafed.
pub const QUOKKA_SHRUB_CAP: u32 = 12;
/// Most home shrubs among them: the
/// addresses the thicket homes to.
pub const QUOKKA_HOME_SHRUB_CAP: u32 = 3;
/// Cover strength that still reads fresh.
pub const QUOKKA_COVER_OPEN: u8 = 5;
/// Base points a witnessed bout pays.
pub const QUOKKA_BOUT_POINTS: u32 = 12;
/// Anti-farm gate: one paid witnessing
/// per long while.
pub const QUOKKA_PAID_COOLDOWN: u32 = 900;
/// Ticks of frost huddle recovery after frost:
/// huddled quokkas wake up slowly, and
/// the recovery outlasts the front.
pub const QUOKKA_FROST_RECOVERY: u32 = 540;
/// Breeding cycle length.
pub const QUOKKA_BREEDING_TICKS: u64 = 1_800;
/// Belly cap.
pub const QUOKKA_BELLY_MAX: u8 = 9;
/// Territory confidence a witnessed bout
/// needs before it pays: rich shrubs,
/// fresh shade hollows, and quokkas out say
/// the thicket is worth believing in.
pub const QUOKKA_CONFIDENCE_MIN: u32 = 200;
/// Heat load cap.
pub const QUOKKA_HEAT_MAX: u32 = 100;
/// Heat load that forces cooling rest.
pub const QUOKKA_HEAT_FLUSH_AT: u32 = 70;
/// Heat load low enough to wake for.
pub const QUOKKA_HEAT_COOL: u32 = 20;
/// Heat one bite of leaf adds.
pub const QUOKKA_HEAT_PER_BITE: u32 = 2;
/// Tail-fat reserve cap: the bank a
/// well-fed adult carries against lean
/// browsing.
pub const QUOKKA_TAIL_FAT_MAX: u8 = 9;

/// The five coats of the thicket, common
/// to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum QuokkaCoat {
    #[default]
    Grey,
    AshGrey,
    SandyGrey,
    Cream,
    Golden,
}

impl QuokkaCoat {
    pub const ALL: [Self; 5] = [
        Self::Grey,
        Self::AshGrey,
        Self::SandyGrey,
        Self::Cream,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grey => "grey quokka",
            Self::AshGrey => "ash-grey quokka",
            Self::SandyGrey => "sandy-grey quokka",
            Self::Cream => "cream quokka",
            Self::Golden => "golden quokka",
        }
    }

    /// Coat colour (r, g, b): thicket greys
    /// through to the rare golden.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Grey => (125, 128, 135),
            Self::AshGrey => (165, 170, 178),
            Self::SandyGrey => (140, 120, 105),
            Self::Cream => (215, 200, 175),
            Self::Golden => (232, 190, 90),
        }
    }

    /// Grin pitch as a MIDI-ish note:
    /// the golden grins high, the
    /// sandy-grey low.
    #[must_use]
    pub const fn grin_note(self) -> u8 {
        match self {
            Self::Grey => 38,
            Self::AshGrey => 41,
            Self::SandyGrey => 35,
            Self::Cream => 44,
            Self::Golden => 48,
        }
    }

    /// Points one witnessed browsing bout
    /// by this coat earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::Grey => 7,
            Self::AshGrey => 10,
            Self::SandyGrey => 12,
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
            4..=7 => Self::SandyGrey,
            8..=12 => Self::AshGrey,
            _ => Self::Grey,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum QuokkaStage {
    /// In the pouch: the
    /// joey.
    #[default]
    Joey,
    /// Young at foot,
    /// hopping beside mother.
    Juvenile,
    Adult,
}

impl QuokkaStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "quokka",
        }
    }
}

/// What one quokka is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum QuokkaBehavior {
    #[default]
    Resting,
    /// Hopping slowly between shade hollows on
    /// the ground.
    Hopping,
    /// Approaching a shade hollow into the shade hollow.
    Approaching,
    /// Browsing in the thicket, browsing out
    /// leaf stock bite by bite.
    Browsing,
    /// Grinning at dusk or night, well
    /// fed and unhurried.
    Grinning,
    /// Shade-resting in a hollow of
    /// shade hollow: shade hollowing.
    ShadeResting,
    /// Cooling rest in a shade hollow: most of the
    /// day, eyes shut, tail curled.
    CoverRest,
    /// Alarmed: scattered into cover
    /// in the thicket.
    Scattered,
    /// Forearm-licking in shade against the
    /// heat.
    ForearmLick,
    /// Frost huddle in cover.
    Huddle,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Quokka {
    pub pos: Point,
    pub coat: QuokkaCoat,
    pub stage: QuokkaStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male:
    /// the males shade-rest and grin, the
    /// females carry the joeys.
    pub male: bool,
    /// Thicket rank, higher leads: joeys
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: QuokkaBehavior,
    /// Belly load: browsing fills it, the
    /// pouch and the hours drain it.
    pub belly: u8,
    /// Heat load from the leaves: pruned
    /// raise it, cooling rest lowers it.
    pub heat: u32,
    /// Island shrub this quokka is in, or
    /// hopping toward.
    pub target: Point,
    /// Ticks left in a browsing bout.
    pub browse_ticks_left: u32,
    /// Pits spent in the current bout.
    pub bout_bites: u32,
    /// Leaf stock when the bout began:
    /// its richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this quokka next browses.
    pub bout_timer: u32,
    /// Ticks left approaching / grinning /
    /// shade-resting / in cover / scattered, by
    /// state.
    pub state_ticks: u32,
    /// Ticks until this male next grins.
    pub grin_timer: u32,
    /// Ticks until this male next browses its cover.
    pub shade_timer: u32,
    /// Lifetime scatters in the thicket.
    pub scatter_total: u32,
    /// Lifetime pruned of leaf.
    pub bite_total: u32,
    /// Lifetime completed browsing bouts.
    pub bout_total: u32,
    /// Lifetime grins.
    pub grin_total: u32,
    /// Lifetime cooling in cover rests.
    pub rest_total: u32,
    /// Cover cell of this adult's own
    /// thicket cover: refuge, shade, and
    /// the scatter-dash destination.
    pub cover: Point,
    /// Shade hollows worn into that cover:
    /// each completed shade-rest deepens
    /// the shade hollow by one wearing.
    pub cover_depth: u8,
    /// Tail-fat reserve: surplus browsing
    /// banked in the tail, burned when
    /// the belly runs low.
    pub tail_fat: u8,
    /// Hopping curiously toward the
    /// player to stop and grin.
    pub curious: bool,
}

impl Default for Quokka {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: QuokkaCoat::default(),
            stage: QuokkaStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: QuokkaBehavior::default(),
            belly: 5,
            heat: 15,
            target: Point::default(),
            browse_ticks_left: 0,
            bout_bites: 0,
            bout_richness: 0,
            bout_timer: 120,
            state_ticks: 0,
            grin_timer: 300,
            shade_timer: 300,
            scatter_total: 0,
            bite_total: 0,
            bout_total: 0,
            grin_total: 0,
            rest_total: 0,
            cover: Point::default(),
            cover_depth: 0,
            tail_fat: 3,
            curious: false,
        }
    }
}

/// Landscape snapshots one quokka tick
/// reads.
#[derive(Clone, Copy)]
pub struct QuokkaFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl QuokkaFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Island-ground strength of one cell.
///
/// Firm ground under some cover is home:
/// saltbush stands, shade hollows stay cool
/// enough to shade in, and the colony holds.
/// Standing water drowns a island shrub and
/// flame is nothing to a quokka.
#[must_use]
pub fn quokka_habitat_strength(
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
    u8::try_from(score.clamp(0, i32::from(QUOKKA_MAX)))
        .unwrap_or(QUOKKA_MAX)
}

/// How readily the thicket is out,
/// permille.
///
/// Quokkas browse at dusk and night first —
/// the short activity window between
/// cooling in cover rests — stir at dawn, and rest
/// most of the day away in their shade hollows,
/// unlike the day-shuffling engines.
/// Heatwave thins them toward cool
/// shade hollows; frost shuts the thicket down
/// outright into a frost huddle.
#[must_use]
pub const fn quokka_activity_permille(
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
        SunPhase::Dawn => 700,
        SunPhase::Day => 150,
    };
    front_share * phase_share / 1_000
}

/// How strongly one island shrub calls.
///
/// Leaf stock first, a home shrub's
/// familiarity second, distance last.
/// A home shrub further off out-calls
/// a stranger underfoot, which is the
/// whole point of having addresses.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock is a u8 and dist is clamped"
)]
pub const fn quokka_shrub_call(
    stock: u8,
    home_shrub: bool,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 10 + if home_shrub { 25 } else { 0 }
        - (clamped as i32)
}

/// Cooling rate while in cover, in heat
/// shed per hundred ticks: one point
/// every other tick, the forearm-licking
/// slow
/// arithmetic made visible.
#[must_use]
pub const fn quokka_cooling_rate() -> u32 {
    50
}

/// Whether the head provokes the scatter.
///
/// Sprinting past within five cells or
/// creeping within two reads as a
/// predator: every quokka out approaches
/// higher and scatters in the thicket and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can
/// witness the browsing and the grinning.
#[must_use]
pub const fn quokka_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the quokka engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuokkaEvent {
    /// A joey arrived in a pouch.
    Born { coat: QuokkaCoat },
    /// A young-at-foot matured.
    Matured {
        coat: QuokkaCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch to
    /// foot, witnessed or
    /// not.
    Emerged {
        coat: QuokkaCoat,
        witnessed: bool,
        points: u32,
    },
    /// The thicket out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// A quokka settled into a shrub and
    /// began a browsing bout.
    BrowsingStarted { coat: QuokkaCoat },
    /// A witnessed browsing bout paid.
    BoutWitnessed {
        coat: QuokkaCoat,
        out_count: u32,
        pruned: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or
    /// unpaid: the shrub is poorer, the
    /// heat load higher.
    BoutDone {
        coat: QuokkaCoat,
        pruned: u32,
        richness: u8,
    },
    /// A shrub was cropped out to nothing.
    ShrubCroppedOut { coat: QuokkaCoat },
    /// A grin finished, witnessed and
    /// paid or not.
    Grinned {
        coat: QuokkaCoat,
        witnessed: bool,
        points: u32,
    },
    /// An adult wore a fresh shade hollow
    /// into the cover.
    ShadeTaken { coat: QuokkaCoat },
    /// The alarm: everyone scatters high.
    Alarm { count: u32 },
    /// Scattered quokkas re-emerged and resumed.
    Reemerged { count: u32 },
    /// Heat sent the colony to shade and lick
    /// shade hollows.
    ForearmLick { count: u32 },
    /// Frost huddle took the colony.
    Huddle { count: u32 },
    /// The head crossed soft leaf pruned.
    PrunedHit { strength: u8 },
}

/// The thicket's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/huddle/pruned latches, like neighbouring engines"
)]
#[serde(default)]
pub struct QuokkaEngine {
    /// Quokka marks visible (F23 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Island-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Saltbush leaf stock per cell:
    /// cropped out bite by bite, recovering
    /// only while rested and unfed-on.
    pub shrubs: Vec<u8>,
    /// Leaf stock ceiling per cell: what
    /// a rested shrub recovers toward.
    pub shrub_base: Vec<u8>,
    /// Home shrub-shrub flag per cell: the
    /// addresses the thicket homes to.
    pub home_shrub: Vec<u8>,
    /// Thicket cover strength per
    /// cell: open shade hollows decay slowly.
    pub cover: Vec<u8>,
    /// Leaf pruned per cell: browsing drops
    /// it, softening the ground below,
    /// fading slowly.
    pub pruned: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Quokka>,
    /// Whether the founding thicket leafed.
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
    /// Quokkas currently out in the thicket.
    pub out_count: u32,
    /// Hopping plus approaching plus shade-resting:
    /// out and about, not yet browsing.
    pub foraging_count: u32,
    pub hopping_count: u32,
    pub approaching_count: u32,
    pub browsing_count: u32,
    pub grinning_count: u32,
    pub shade_count: u32,
    pub cover_count: u32,
    pub scattered_count: u32,
    pub licking_count: u32,
    /// Joeys currently riding in a pouch.
    pub pouch_count: u32,
    /// Quokkas scattered in the thicket.
    pub alarmed_count: u32,
    /// Thicket cohesion permille: share of
    /// the grown thicket within seven cells
    /// of the centroid.
    pub cohesion: u32,
    /// Territory confidence permille, from
    /// rich shrubs, fresh shade hollows, and
    /// those out.
    pub confidence: u32,
    /// Thicket centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Mean tail-fat reserve of adults.
    pub mean_tail_fat: u32,
    /// Mean heat load of adults.
    pub mean_heat: u32,
    /// Highest heat load among adults.
    pub max_heat: u32,
    /// Cooling rate of a in cover quokka, in
    /// heat shed per hundred ticks.
    pub cooling_rate: u32,
    /// Witness ticks kept toward a payoff.
    pub witness_ticks: u32,
    /// Ticks of frost huddle recovery left.
    pub frost_recovery: u32,
    /// Whether a bout/grin is being
    /// witnessed beside the head.
    pub watching: bool,
    /// Whether heat has sent the thicket to
    /// shade this tick.
    pub heat_shade: bool,
    /// Leaf-pruned strength under the head.
    pub head_pruned: u8,
    /// Rich-shrub cells as of last tick.
    pub rich_shrubs: u32,
    pub shrub_cells: u32,
    pub home_shrubs: u32,
    /// Fresh cover-shade-rest cells as of last
    /// tick.
    pub open_cover: u32,
    pub cover_cells: u32,
    pub pruned_cells: u32,
    pub habitat_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub gatherings: u32,
    pub approaches: u32,
    pub browse_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub bites_taken: u32,
    pub shrub_cropped_outs: u32,
    pub grins: u32,
    pub witnessed_grins: u32,
    pub shade_sessions: u32,
    pub cover_rests: u32,
    pub alarms: u32,
    pub scatters: u32,
    pub reemergences: u32,
    pub foraging_ticks: u32,
    pub browsing_ticks: u32,
    pub cover_ticks: u32,
    pub pouch_ticks: u32,
    pub lick_sessions: u32,
    pub huddles: u32,
    pub head_pruned_ticks: u32,
    pub peak_browsing: u32,
    pub peak_grinning: u32,
    pub peak_cover: u32,
    pub peak_scattered: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    /// Tail-fat banked by well-fed adults.
    pub fat_stored: u32,
    /// Tail-fat burned riding out a low
    /// belly.
    pub fat_burned: u32,
    /// Pouch joeys that popped out to hide
    /// in cover with their mother.
    pub joey_hides: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid witnessing
    /// per long while.
    paid_gate: u32,
    was_shade: bool,
    was_frost: bool,
    was_on_pruned: bool,
}

impl Default for QuokkaEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            shrubs: Vec::new(),
            shrub_base: Vec::new(),
            home_shrub: Vec::new(),
            cover: Vec::new(),
            pruned: Vec::new(),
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
            hopping_count: 0,
            approaching_count: 0,
            browsing_count: 0,
            grinning_count: 0,
            shade_count: 0,
            cover_count: 0,
            scattered_count: 0,
            licking_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            mean_tail_fat: 0,
            mean_heat: 0,
            max_heat: 0,
            cooling_rate: quokka_cooling_rate(),
            witness_ticks: 0,
            frost_recovery: 0,
            watching: false,
            heat_shade: false,
            head_pruned: 0,
            rich_shrubs: 0,
            shrub_cells: 0,
            home_shrubs: 0,
            open_cover: 0,
            cover_cells: 0,
            pruned_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            approaches: 0,
            browse_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            bites_taken: 0,
            shrub_cropped_outs: 0,
            grins: 0,
            witnessed_grins: 0,
            shade_sessions: 0,
            cover_rests: 0,
            alarms: 0,
            scatters: 0,
            reemergences: 0,
            foraging_ticks: 0,
            browsing_ticks: 0,
            cover_ticks: 0,
            pouch_ticks: 0,
            lick_sessions: 0,
            huddles: 0,
            head_pruned_ticks: 0,
            peak_browsing: 0,
            peak_grinning: 0,
            peak_cover: 0,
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
            was_on_pruned: false,
        }
    }
}

/// Deterministic cell hash: same dusk,
/// same thicket.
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

impl QuokkaEngine {
    /// Modes where the floor is a shared
    /// arena (same set as the other
    /// landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay
    /// kept, fields re-sized and the
    /// founding thicket re-leafed on the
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
        self.shrubs = vec![0; cells];
        self.shrub_base = vec![0; cells];
        self.home_shrub = vec![0; cells];
        self.cover = vec![0; cells];
        self.pruned = vec![0; cells];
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
    pub fn shrub_at(&self, point: Point) -> u8 {
        self.field_at(&self.shrubs, point)
    }

    #[must_use]
    pub fn is_home_shrub(&self, point: Point) -> bool {
        self.field_at(&self.home_shrub, point) > 0
    }

    #[must_use]
    pub fn cover_at(&self, point: Point) -> u8 {
        self.field_at(&self.cover, point)
    }

    #[must_use]
    pub fn pruned_at(&self, point: Point) -> u8 {
        self.field_at(&self.pruned, point)
    }

    /// Whether the shade-rest at a cell reads
    /// through flora (adults, and any
    /// browsing, grinning, or scatter).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == QuokkaStage::Adult
                || matches!(
                    s.behavior,
                    QuokkaBehavior::Browsing
                        | QuokkaBehavior::Grinning
                        | QuokkaBehavior::Scattered
                )
        })
    }

    /// The individual at a cell, adults
    /// first. A joey in the pouch rides at
    /// its mother's cell and is not shown
    /// separately; a frost-sheltering quokka is not
    /// shown either — its shrub is.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Quokka> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != QuokkaBehavior::Pouch
                    && s.behavior != QuokkaBehavior::Huddle
                    && s.behavior != QuokkaBehavior::Scattered
                    && s.behavior != QuokkaBehavior::CoverRest
            })
            .max_by_key(|s| match s.stage {
                QuokkaStage::Adult => 2,
                QuokkaStage::Juvenile => 1,
                QuokkaStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: QuokkaCoat,
        stage: QuokkaStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and thicket rank. Higher ranks browse
    /// sooner and rest and scatter longer.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: QuokkaCoat,
        stage: QuokkaStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < QUOKKA_POPULATION_CAP {
            self.population.push(Quokka {
                pos,
                coat,
                stage,
                male,
                rank,
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 18,
                grin_timer: 160
                    + u32::from(9u8.saturating_sub(rank)) * 60,
                shade_timer: 60
                    + u32::from(9u8.saturating_sub(rank)) * 40,
                cover: pos,
                cover_depth: rank % 4,
                ..Quokka::default()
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
        let strength = strength.min(QUOKKA_MAX);
        match which {
            0 => {
                if let Some(cell) = self.shrubs.get_mut(idx) {
                    *cell = strength;
                }
                if let Some(cell) = self.shrub_base.get_mut(idx) {
                    *cell = (*cell).max(strength);
                }
            },
            1 => {
                if let Some(cell) = self.home_shrub.get_mut(idx) {
                    *cell = u8::from(strength > 0);
                }
            },
            2 => {
                if let Some(cell) = self.cover.get_mut(idx) {
                    *cell = strength;
                }
            },
            _ => {
                if let Some(cell) = self.pruned.get_mut(idx) {
                    *cell = strength;
                }
            },
        }
        self.generated = true;
    }

    /// Stage a island shrub directly.
    pub fn add_shrub(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a home island shrub directly:
    /// leaf stock plus the address flag.
    pub fn add_home_shrub(
        &mut self,
        pos: Point,
        strength: u8,
    ) {
        self.stage_field(0, pos, strength);
        self.stage_field(1, pos, 1);
    }

    /// Stage a shade hollow directly.
    pub fn add_cover(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage leaf pruned directly.
    pub fn add_pruned(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / QUOKKA_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &QuokkaFields<'_>, idx: usize) -> u8 {
        quokka_habitat_strength(
            QuokkaFields::get(fields.depth, idx),
            QuokkaFields::get(fields.moisture, idx),
            QuokkaFields::get(fields.density, idx),
            QuokkaFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Quokka> {
        self.population
            .iter()
            .filter(|s| s.stage == QuokkaStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and
    /// the leader's rank from the grown
    /// thicket.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Quokka> = self
            .population
            .iter()
            .filter(|s| s.stage != QuokkaStage::Joey)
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

    /// Leaf the island shrubs spaced over the
    /// best ground — the first few of them
    /// home shrubs, cover-cropped already —
    /// then the founding thicket around the
    /// home shrub, joeys in pouches, so the
    /// thicket is visible from the first
    /// dusk.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &QuokkaFields<'_>) {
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
                        9u8.saturating_sub(QuokkaFields::get(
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
        // The home shrub first, rich and a
        // home_shrub, then the rest spaced
        // over the ground; the first few
        // shrubs are home shrubs, already
        // carrying a resident male's cover.
        let mut shrub_points = vec![home];
        self.add_home_shrub(home, 9);
        self.add_cover(home, 6);
        self.add_pruned(home, 4);
        for &(_, idx) in &ranked {
            if shrub_points.len()
                >= usize::try_from(QUOKKA_SHRUB_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if shrub_points
                .iter()
                .any(|&m| manhattan(m, point) < 3)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C0B);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            if shrub_points.len()
                < usize::try_from(QUOKKA_HOME_SHRUB_CAP)
                    .unwrap_or(3)
            {
                self.add_home_shrub(point, stock);
                self.add_cover(point, 6);
            } else {
                self.add_shrub(point, stock);
            }
            shrub_points.push(point);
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
            QuokkaStage::Adult,
            QuokkaStage::Adult,
            QuokkaStage::Adult,
            QuokkaStage::Adult,
            QuokkaStage::Adult,
            QuokkaStage::Adult,
            QuokkaStage::Juvenile,
            QuokkaStage::Juvenile,
            QuokkaStage::Joey,
            QuokkaStage::Joey,
            QuokkaStage::Joey,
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
            self.population.push(Quokka {
                pos: point,
                coat: QuokkaCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                target: home,
                belly: 5 + u8::try_from(roll % 4).unwrap_or(0),
                heat: 10
                    + u32::try_from(roll % 20).unwrap_or(0),
                behavior: if *stage == QuokkaStage::Joey {
                    QuokkaBehavior::Pouch
                } else {
                    QuokkaBehavior::Resting
                },
                bout_timer: 20
                    + u32::try_from(i.min(9)).unwrap_or(9) * 18,
                grin_timer: 200
                    + u32::try_from(i.min(9)).unwrap_or(9) * 90,
                shade_timer: 60
                    + u32::try_from(i.min(9)).unwrap_or(9) * 40,
                cover: point,
                cover_depth: 2,
                tail_fat: 2 + u8::try_from(roll % 5).unwrap_or(0),
                ..Quokka::default()
            });
        }
        self.refresh_metrics();
    }
}

impl QuokkaEngine {
    /// Whether this quokka is out right
    /// now: grown, awake, and the hour is
    /// kind. `CoverRest` is most of a quokka's
    /// day and never counts as out.
    fn is_out(&self, quokka: &Quokka) -> bool {
        quokka.stage != QuokkaStage::Joey
            && self.activity >= 300
            && matches!(
                quokka.behavior,
                QuokkaBehavior::Hopping
                    | QuokkaBehavior::Approaching
                    | QuokkaBehavior::Browsing
                    | QuokkaBehavior::Grinning
                    | QuokkaBehavior::ShadeResting
                    | QuokkaBehavior::Resting
            )
    }

    /// The island shrub this quokka homes to:
    /// the strongest call — leaf stock and
    /// a home shrub's familiarity over
    /// distance — among shrubs with stock
    /// worth hopping for, within reach of
    /// the thicket's centre.
    fn preferred_shrub(&self, from: Point) -> Option<(Point, u8)> {
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.shrubs.iter().enumerate() {
            if stock < QUOKKA_SHRUB_LEAF_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 12 {
                continue;
            }
            let dist = manhattan(point, from);
            let home_shrub =
                self.home_shrub.get(idx).copied().unwrap_or(0) > 0;
            let call = quokka_shrub_call(stock, home_shrub, dist);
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

    /// One slow hop step toward a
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
    /// shrubs, fresh shade hollows, and those
    /// out: a stocked, shade-rested thicket says
    /// the ground is worth browsing in the
    /// open. Marks decay, so confidence
    /// must be re-rubbed onto the shade hollows.
    fn refresh_confidence(&mut self) {
        self.rich_shrubs = u32::try_from(
            self.shrubs
                .iter()
                .filter(|&&c| c >= QUOKKA_SHRUB_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.open_cover = u32::try_from(
            self.cover
                .iter()
                .filter(|&&c| c >= QUOKKA_COVER_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_shrubs * 50
            + self.open_cover * 30
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one quokka into cooling rest in
    /// its shade hollow.
    fn start_cover_rest(&mut self, i: usize) {
        let quokka = &mut self.population[i];
        quokka.behavior = QuokkaBehavior::CoverRest;
        quokka.browse_ticks_left = 0;
        quokka.state_ticks =
            QUOKKA_COVER_REST_TICKS + u32::from(quokka.rank) * 12;
        quokka.rest_total = quokka.rest_total.saturating_add(1);
        self.cover_rests = self.cover_rests.saturating_add(1);
    }

    /// One quokka tick: refresh the ground,
    /// age every stage, hop / approach /
    /// browse / grin / shade-rest / rest /
    /// scatter as a thicket, recover the
    /// rested shrubs, decay the cover.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, thicket, heat, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &QuokkaFields<'_>,
    ) -> Vec<QuokkaEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.shrubs = vec![0; cells];
            self.shrub_base = vec![0; cells];
            self.home_shrub = vec![0; cells];
            self.cover = vec![0; cells];
            self.pruned = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = quokka_activity_permille(phase, front);
        self.cooling_rate = quokka_cooling_rate();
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
        // counts: three to seven cells off,
        // not sprinting, three-plus out
        // browsing or grinning. Territory
        // confidence gates the payoff
        // itself, below.
        let head_dist = manhattan(head, self.centroid);
        // A posing grin counts on its own:
        // witness-the-grin is the headline,
        // and three simultaneous grins are
        // not the price of seeing one.
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && (self.browsing_count >= 3
                || self.grinning_count >= 1)
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature,
        // depart, take a joey.
        let mut matured_now: Vec<QuokkaCoat> = Vec::new();
        let mut emerged_now: Vec<QuokkaCoat> = Vec::new();
        for quokka in &mut self.population {
            quokka.age = quokka.age.saturating_add(1);
            match quokka.stage {
                QuokkaStage::Joey
                    if quokka.age >= QUOKKA_JOEY_TICKS =>
                {
                    quokka.stage = QuokkaStage::Juvenile;
                    quokka.age = 0;
                    quokka.behavior = QuokkaBehavior::Resting;
                    emerged_now.push(quokka.coat);
                },
                QuokkaStage::Juvenile
                    if quokka.age >= QUOKKA_JUVENILE_TICKS =>
                {
                    quokka.stage = QuokkaStage::Adult;
                    quokka.age = 0;
                    matured_now.push(quokka.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == QuokkaStage::Adult
                && s.age >= QUOKKA_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == QuokkaStage::Adult)
            .count();
        if adults_now > QUOKKA_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| s.stage == QuokkaStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - QUOKKA_ADULT_CAP;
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
            // on ground the shade_sessions still make
            // believable, and only through
            // the gate.
            let witnessed = self.watching
                && self.witness_ticks >= 10
                && self.open_cover >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.open_cover * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = QUOKKA_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(QuokkaEvent::Emerged {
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
            events.push(QuokkaEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a joey in season:
        // into the pouch,
        // coat and rank inherited.
        let females = self
            .population
            .iter()
            .filter(|s| s.stage == QuokkaStage::Adult && !s.male)
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|s| s.stage == QuokkaStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < QUOKKA_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == QuokkaStage::Adult && !s.male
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
            self.population.push(Quokka {
                pos: mother.pos,
                coat: mother.coat,
                stage: QuokkaStage::Joey,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: QuokkaBehavior::Pouch,
                ..Quokka::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(QuokkaEvent::Born { coat: mother.coat });
        }

        // Frost huddle and heat shade:
        // the thicket goes quiet and stays
        // quiet.
        let frost_refuge = self.activity == 0 && front == Front::Frost;
        if frost_refuge && !self.was_frost {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.huddles = self.huddles.saturating_add(1);
                self.frost_recovery = QUOKKA_FROST_RECOVERY;
                events.push(QuokkaEvent::Huddle { count });
            }
        }
        self.was_frost = frost_refuge;
        if self.heat_shade && !self.was_shade {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != QuokkaStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.lick_sessions =
                    self.lick_sessions.saturating_add(1);
                events.push(QuokkaEvent::ForearmLick { count });
            }
        }
        self.was_shade = self.heat_shade;

        // The alarm: the nearest quokka out
        // decides whether everyone approaches
        // higher and scatters. The bout in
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
            && quokka_alarm(dist, sprinting)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let s = self.population[i];
                if s.stage != QuokkaStage::Joey
                    && !matches!(
                        s.behavior,
                        QuokkaBehavior::Huddle
                            | QuokkaBehavior::Scattered
                            | QuokkaBehavior::CoverRest
                            | QuokkaBehavior::ForearmLick
                    )
                {
                    count += 1;
                    // Scatter-dash: to the
                    // nearest shade hollow —
                    // its own cover hollow if
                    // that is closest — then
                    // vanish in cover.
                    let mouth = self
                        .nearest_field(&self.cover.clone(), s.pos, 1)
                        .filter(|&m| {
                            manhattan(m, s.pos)
                                < manhattan(s.cover, s.pos)
                        })
                        .unwrap_or(s.cover);
                    let quokka = &mut self.population[i];
                    quokka.pos = mouth;
                    quokka.behavior = QuokkaBehavior::Scattered;
                    quokka.state_ticks = QUOKKA_SCATTER_TICKS
                        + u32::from(quokka.rank) * 12;
                    quokka.browse_ticks_left = 0;
                    quokka.scatter_total =
                        quokka.scatter_total.saturating_add(1);
                }
            }
            // A pouch joey pops out under
            // threat and hides in cover with
            // its mother, rejoining the pouch
            // after calm.
            for i in 0..self.population.len() {
                if self.population[i].stage
                    == QuokkaStage::Joey
                    && self.population[i].behavior
                        != QuokkaBehavior::Scattered
                {
                    let mother = self
                        .population
                        .iter()
                        .filter(|m| {
                            m.stage == QuokkaStage::Adult
                                && !m.male
                        })
                        .min_by_key(|m| {
                            manhattan(
                                m.pos,
                                self.population[i].pos,
                            )
                        })
                        .map(|m| m.pos);
                    let joey = &mut self.population[i];
                    if let Some(pos) = mother {
                        joey.pos = pos;
                    }
                    joey.behavior = QuokkaBehavior::Scattered;
                    joey.state_ticks = QUOKKA_SCATTER_TICKS
                        + u32::from(joey.rank) * 12;
                    self.joey_hides =
                        self.joey_hides.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.scatters = self.scatters.saturating_add(count);
                self.alarm_cooldown = QUOKKA_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(QuokkaEvent::Alarm { count });
            }
        }

        let thicket_out = self.activity >= 300
            && !self.heat_shade
            && self.frost_recovery == 0;
        let stepping = self.ticks.is_multiple_of(QUOKKA_STEP_TICKS);
        let centroid = self.centroid;
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == QuokkaStage::Adult && !s.male)
            .map(|s| s.pos)
            .collect();
        let mut reemerged_now = 0u32;
        let mut bouts_done: Vec<(QuokkaCoat, u32, u8)> = Vec::new();
        let mut grins_done: Vec<QuokkaCoat> = Vec::new();
        let mut cropped_out_now: Vec<QuokkaCoat> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // The scatter runs first: high in
            // the thicket, immobile, then a
            // re-emerge and a resume. Nothing
            // interrupts it but time.
            if s.behavior == QuokkaBehavior::Scattered {
                let quokka = &mut self.population[i];
                quokka.state_ticks =
                    quokka.state_ticks.saturating_sub(1);
                if quokka.state_ticks == 0 {
                    quokka.behavior = QuokkaBehavior::Resting;
                    self.reemergences = self.reemergences.saturating_add(1);
                    reemerged_now += 1;
                }
                continue;
            }
            // Joeys ride in the pouch: pouch
            // cell is the nearest mother's
            // cell, belly growing on hers.
            if s.stage == QuokkaStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let quokka = &mut self.population[i];
                quokka.behavior = QuokkaBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, s.pos))
                {
                    quokka.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && quokka.belly < QUOKKA_BELLY_MAX
                {
                    quokka.belly += 1;
                }
                continue;
            }
            if frost_refuge || self.frost_recovery > 0 {
                // Frost, or the long recovery
                // after it: huddled in cover.
                self.population[i].behavior =
                    QuokkaBehavior::Huddle;
                continue;
            }
            if self.heat_shade {
                // Heat: back to the cover
                // mouth or shade and forearm-lick
                // — long ears flushed with
                // blood dump heat instead of
                // foraging. Nobody browses now.
                let mouth = self
                    .nearest_field(&self.cover.clone(), s.pos, 1)
                    .unwrap_or(s.cover);
                if s.pos == mouth {
                    self.population[i].behavior =
                        QuokkaBehavior::ForearmLick;
                    if self.ticks.is_multiple_of(2) {
                        self.population[i].heat =
                            self.population[i]
                                .heat
                                .saturating_sub(2);
                    }
                } else {
                    self.population[i].behavior =
                        QuokkaBehavior::Hopping;
                    if stepping {
                        let next =
                            self.step_toward(s.pos, mouth);
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            // Cooling rest: heat sheds at the
            // visible rate, and nobody wakes
            // for the day shift — rest is
            // most of a quokka's day.
            if s.behavior == QuokkaBehavior::CoverRest {
                self.cover_ticks =
                    self.cover_ticks.saturating_add(1);
                let quokka = &mut self.population[i];
                if self.ticks.is_multiple_of(2) {
                    quokka.heat = quokka.heat.saturating_sub(1);
                }
                quokka.state_ticks =
                    quokka.state_ticks.saturating_sub(1);
                if quokka.state_ticks == 0 {
                    if thicket_out
                        && quokka.heat <= QUOKKA_HEAT_COOL
                    {
                        quokka.behavior = QuokkaBehavior::Resting;
                    } else {
                        // Still loaded, or still
                        // day: another stretch in
                        // the shade hollow.
                        quokka.state_ticks = 60;
                    }
                }
                continue;
            }
            if !thicket_out {
                // The day shift, or weather
                // too poor to browse in: rest it
                // off in the shade hollow.
                self.start_cover_rest(i);
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            // The heat economy, enforced: a
            // load too high forces rest
            // whatever the plan was.
            if s.heat >= QUOKKA_HEAT_FLUSH_AT {
                self.start_cover_rest(i);
                continue;
            }
            // Browsing bout in progress: bite
            // after bite browse outs the shrub,
            // fills the belly, raises the
            // heat load, drops pruned below.
            if s.browse_ticks_left > 0 {
                self.browsing_ticks =
                    self.browsing_ticks.saturating_add(1);
                self.population[i].behavior =
                    QuokkaBehavior::Browsing;
                let stock = self.shrub_at(s.target);
                if self.ticks.is_multiple_of(QUOKKA_BITE_TICKS)
                    && stock > 0
                {
                    self.bites_taken = self.bites_taken.saturating_add(1);
                    let quokka = &mut self.population[i];
                    quokka.bout_bites =
                        quokka.bout_bites.saturating_add(1);
                    quokka.bite_total =
                        quokka.bite_total.saturating_add(1);
                    quokka.heat = (quokka.heat
                        + QUOKKA_HEAT_PER_BITE)
                        .min(QUOKKA_HEAT_MAX);
                    if quokka.bout_bites.is_multiple_of(3) {
                        if quokka.belly < QUOKKA_BELLY_MAX {
                            quokka.belly += 1;
                        } else if quokka.tail_fat
                            < QUOKKA_TAIL_FAT_MAX
                        {
                            // Well fed: bank the
                            // surplus in the tail.
                            quokka.tail_fat += 1;
                            self.fat_stored = self
                                .fat_stored
                                .saturating_add(1);
                        }
                    }
                    // Every third bite takes a
                    // whole leaf cluster off the
                    // shrub's stock.
                    if quokka.bout_bites.is_multiple_of(3)
                        && let Some(idx) = self.index(s.target)
                    {
                        if let Some(cell) =
                            self.shrubs.get_mut(idx)
                        {
                            *cell = cell.saturating_sub(1);
                            if *cell == 0 {
                                self.shrub_cropped_outs = self
                                    .shrub_cropped_outs
                                    .saturating_add(1);
                                cropped_out_now.push(s.coat);
                            }
                        }
                        if let Some(cell) =
                            self.pruned.get_mut(idx)
                        {
                            *cell = (*cell).max(8);
                        }
                    }
                }
                let stock_left = self.shrub_at(s.target);
                let quokka = &mut self.population[i];
                quokka.browse_ticks_left -= 1;
                if quokka.browse_ticks_left == 0 || stock_left == 0 {
                    quokka.browse_ticks_left = 0;
                    quokka.bout_timer =
                        420 + u32::from(quokka.rank) * 40;
                    quokka.bout_total =
                        quokka.bout_total.saturating_add(1);
                    bouts_done.push((
                        s.coat,
                        quokka.bout_bites,
                        s.bout_richness,
                    ));
                    quokka.bout_bites = 0;
                    quokka.behavior = QuokkaBehavior::Resting;
                }
                continue;
            }
            // Approaching in progress: up the
            // shade hollow, then browse if the hour
            // and the timer say so.
            if s.behavior == QuokkaBehavior::Approaching
                && s.curious
            {
                // Curiosity: hop toward the
                // quiet player, stop three to
                // five cells off, and pose the
                // grin. Sprinting or crowding
                // is the alarm's business, above.
                let dist = manhattan(s.pos, head);
                if (3..=5).contains(&dist) {
                    let quokka = &mut self.population[i];
                    quokka.curious = false;
                    quokka.behavior = QuokkaBehavior::Grinning;
                    quokka.state_ticks = QUOKKA_GRIN_TICKS;
                } else if dist > 5 && stepping {
                    let next = self.step_toward(s.pos, head);
                    self.population[i].pos = next;
                } else if dist < 3 {
                    let quokka = &mut self.population[i];
                    quokka.curious = false;
                    quokka.behavior = QuokkaBehavior::Resting;
                }
                continue;
            }
            if s.behavior == QuokkaBehavior::Approaching {
                let stock = self.shrub_at(s.target);
                let quokka = &mut self.population[i];
                quokka.state_ticks =
                    quokka.state_ticks.saturating_sub(1);
                if quokka.state_ticks == 0 {
                    if quokka.bout_timer == 0
                        && stock >= QUOKKA_SHRUB_LEAF_MIN
                    {
                        quokka.behavior = QuokkaBehavior::Browsing;
                        quokka.browse_ticks_left = QUOKKA_BROWSE_TICKS;
                        quokka.bout_bites = 0;
                        quokka.bout_richness = stock;
                        events.push(
                            QuokkaEvent::BrowsingStarted {
                                coat: s.coat,
                            },
                        );
                    } else {
                        quokka.behavior = QuokkaBehavior::Resting;
                    }
                }
                continue;
            }
            // Grinning in progress: a sound
            // far larger than the animal.
            if s.behavior == QuokkaBehavior::Grinning {
                let quokka = &mut self.population[i];
                quokka.state_ticks =
                    quokka.state_ticks.saturating_sub(1);
                if quokka.state_ticks == 0 {
                    quokka.behavior = QuokkaBehavior::Resting;
                    quokka.grin_timer =
                        700 + u32::from(quokka.rank) * 50;
                    quokka.grin_total =
                        quokka.grin_total.saturating_add(1);
                    self.grins = self.grins.saturating_add(1);
                    grins_done.push(s.coat);
                }
                continue;
            }
            // Cover shade-resting in progress: chest
            // gland down the shade hollow.
            if s.behavior == QuokkaBehavior::ShadeResting {
                let quokka = &mut self.population[i];
                quokka.state_ticks =
                    quokka.state_ticks.saturating_sub(1);
                if quokka.state_ticks == 0 {
                    quokka.behavior = QuokkaBehavior::Resting;
                    quokka.shade_timer =
                        600 + u32::from(quokka.rank) * 40;
                    if let Some(idx) = self.index(s.target)
                        && let Some(cell) =
                            self.cover.get_mut(idx)
                    {
                        *cell = QUOKKA_MAX;
                    }
                    // The worn shade hollow is
                    // this adult's own cover
                    // now, one hollow deeper.
                    let owner = &mut self.population[i];
                    owner.cover = s.target;
                    owner.cover_depth =
                        owner.cover_depth.saturating_add(1).min(9);
                    self.shade_sessions = self.shade_sessions.saturating_add(1);
                    events.push(QuokkaEvent::ShadeTaken {
                        coat: s.coat,
                    });
                }
                continue;
            }
            // Awake in the thicket: timers run,
            // then the shade hollow decides — shade-rest,
            // grin, browse, rest, or hop
            // to a better shrub.
            {
                let quokka = &mut self.population[i];
                quokka.bout_timer =
                    quokka.bout_timer.saturating_sub(1);
                quokka.grin_timer =
                    quokka.grin_timer.saturating_sub(1);
                quokka.shade_timer =
                    quokka.shade_timer.saturating_sub(1);
            }
            // Curiosity: a calm, fed adult
            // with the player six to twelve
            // cells off hops over to grin.
            let head_gap = manhattan(s.pos, head);
            if !sprinting
                && s.stage == QuokkaStage::Adult
                && s.belly >= 5
                && (6..=12).contains(&head_gap)
                && s.grin_timer <= 240
            {
                let quokka = &mut self.population[i];
                quokka.curious = true;
                quokka.behavior = QuokkaBehavior::Approaching;
                quokka.grin_timer =
                    700 + u32::from(quokka.rank) * 50;
                self.approaches =
                    self.approaches.saturating_add(1);
                continue;
            }
            let in_shrub = s.pos == s.target
                && self.shrub_at(s.target) >= QUOKKA_SHRUB_LEAF_MIN;
            if in_shrub && s.behavior == QuokkaBehavior::Hopping {
                // Just arrived at the shade hollow from
                // the ground: up into the shade hollow.
                let quokka = &mut self.population[i];
                quokka.behavior = QuokkaBehavior::Approaching;
                quokka.state_ticks = QUOKKA_APPROACH_TICKS;
                self.approaches = self.approaches.saturating_add(1);
                continue;
            }
            if in_shrub {
                self.population[i].behavior =
                    QuokkaBehavior::Resting;
                let quokka = self.population[i];
                if quokka.stage == QuokkaStage::Adult
                    && quokka.shade_timer == 0
                {
                    let k = &mut self.population[i];
                    k.behavior = QuokkaBehavior::ShadeResting;
                    k.state_ticks = QUOKKA_SHADE_TICKS;
                } else if quokka.stage == QuokkaStage::Adult
                    && quokka.belly >= 6
                    && quokka.grin_timer == 0
                    && matches!(
                        phase,
                        SunPhase::Dusk | SunPhase::Night
                    )
                {
                    let k = &mut self.population[i];
                    k.behavior = QuokkaBehavior::Grinning;
                    k.state_ticks = QUOKKA_GRIN_TICKS;
                } else if quokka.bout_timer == 0 {
                    let richness = self.shrub_at(s.target);
                    let k = &mut self.population[i];
                    k.behavior = QuokkaBehavior::Browsing;
                    k.browse_ticks_left = QUOKKA_BROWSE_TICKS;
                    k.bout_bites = 0;
                    k.bout_richness = richness;
                    events.push(QuokkaEvent::BrowsingStarted {
                        coat: s.coat,
                    });
                } else if quokka.heat >= 50 {
                    // Fed, loaded, timer running:
                    // rest the heat off.
                    self.start_cover_rest(i);
                }
                continue;
            }
            // Not in a worthwhile shrub: home
            // to the shrub that calls loudest
            // — a home_shrub further off beats
            // a stranger underfoot — hop
            // there slowly, and settle in.
            let anchored = manhattan(s.pos, centroid) <= 10;
            let chosen = if anchored {
                self.preferred_shrub(s.pos)
            } else {
                None
            };
            if let Some((shrub, _stock)) = chosen {
                self.population[i].target = shrub;
                if s.pos == shrub {
                    let quokka = &mut self.population[i];
                    quokka.behavior = QuokkaBehavior::Approaching;
                    quokka.state_ticks = QUOKKA_APPROACH_TICKS;
                    self.approaches = self.approaches.saturating_add(1);
                } else {
                    self.population[i].behavior =
                        QuokkaBehavior::Hopping;
                    if stepping {
                        let next = self.step_toward(s.pos, shrub);
                        self.population[i].pos = next;
                    }
                }
            } else if stepping && manhattan(s.pos, centroid) > 2 {
                self.population[i].behavior =
                    QuokkaBehavior::Hopping;
                let next = self.step_toward(s.pos, centroid);
                self.population[i].pos = next;
            } else {
                self.population[i].behavior =
                    QuokkaBehavior::Resting;
            }
        }
        if reemerged_now > 0 {
            events.push(QuokkaEvent::Reemerged {
                count: reemerged_now,
            });
        }
        for coat in cropped_out_now {
            events.push(QuokkaEvent::ShrubCroppedOut { coat });
        }
        // Mothers carrying joeys pay for the
        // pouch out of their own belly, and
        // every belly slowly empties.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == QuokkaStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == QuokkaStage::Adult && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                if mother.belly <= 1 && mother.tail_fat > 0 {
                    mother.tail_fat -= 1;
                    mother.belly =
                        (mother.belly + 2).min(QUOKKA_BELLY_MAX);
                    self.fat_burned =
                        self.fat_burned.saturating_add(1);
                } else {
                    mother.belly =
                        mother.belly.saturating_sub(1);
                }
            }
        }
        if self.ticks.is_multiple_of(180) {
            for quokka in &mut self.population {
                if quokka.stage == QuokkaStage::Adult {
                    if quokka.belly <= 2 && quokka.tail_fat > 0
                    {
                        // Ride out poor browsing
                        // on the tail's bank.
                        quokka.tail_fat -= 1;
                        quokka.belly = (quokka.belly + 2)
                            .min(QUOKKA_BELLY_MAX);
                        self.fat_burned = self
                            .fat_burned
                            .saturating_add(1);
                    } else {
                        quokka.belly =
                            quokka.belly.saturating_sub(1);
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
        self.hopping_count = 0;
        self.approaching_count = 0;
        self.browsing_count = 0;
        self.grinning_count = 0;
        self.shade_count = 0;
        self.cover_count = 0;
        self.scattered_count = 0;
        self.licking_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        let mut fat_sum = 0u32;
        let mut heat_sum = 0u32;
        self.max_heat = 0;
        for s in &self.population {
            match s.stage {
                QuokkaStage::Joey => self.joeys += 1,
                QuokkaStage::Juvenile => self.juveniles += 1,
                QuokkaStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                    fat_sum += u32::from(s.tail_fat);
                    heat_sum += s.heat;
                    self.max_heat = self.max_heat.max(s.heat);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                QuokkaBehavior::Hopping => {
                    self.hopping_count += 1;
                    self.foraging_count += 1;
                },
                QuokkaBehavior::Approaching => {
                    self.approaching_count += 1;
                    self.foraging_count += 1;
                },
                QuokkaBehavior::ShadeResting => {
                    self.shade_count += 1;
                    self.foraging_count += 1;
                },
                QuokkaBehavior::Browsing => {
                    self.browsing_count += 1;
                },
                QuokkaBehavior::Grinning => {
                    self.grinning_count += 1;
                },
                QuokkaBehavior::CoverRest => {
                    self.cover_count += 1;
                },
                QuokkaBehavior::Scattered => {
                    self.scattered_count += 1;
                    self.alarmed_count += 1;
                },
                QuokkaBehavior::ForearmLick => {
                    self.licking_count += 1;
                },
                QuokkaBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                QuokkaBehavior::Resting
                | QuokkaBehavior::Huddle => {},
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_tail_fat =
            fat_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_heat =
            heat_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_browsing =
            self.peak_browsing.max(self.browsing_count);
        self.peak_grinning =
            self.peak_grinning.max(self.grinning_count);
        self.peak_cover =
            self.peak_cover.max(self.cover_count);
        self.peak_scattered = self.peak_scattered.max(self.scattered_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Bouts complete: the shrub is poorer,
        // the heat load higher, and the
        // witness payoff if it was earned —
        // scaled by those out, the fresh
        // shade hollows, the pouch joeys, and
        // the dusk/night bonus.
        for (coat, pruned, richness) in bouts_done {
            self.browse_bouts = self.browse_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= QUOKKA_WITNESS_TICKS
                && self.confidence >= QUOKKA_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let phase_bonus = match phase {
                    SunPhase::Night => 10,
                    SunPhase::Dusk => 6,
                    SunPhase::Dawn => 3,
                    SunPhase::Day => 0,
                };
                let points = QUOKKA_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + u32::from(richness) * 2
                    + pruned / 2
                    + self.open_cover * 2
                    + self.pouch_count * 2
                    + self.grinning_count * 3
                    + self.mean_tail_fat
                    + phase_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = QUOKKA_PAID_COOLDOWN;
                events.push(QuokkaEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    pruned,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(QuokkaEvent::BoutDone {
                    coat,
                    pruned,
                    richness,
                });
            }
        }

        // Grins complete: a witnessed
        // grin pays like a bout — never
        // for the crowding that froze the
        // thicket, only for the patience
        // beside it.
        for coat in grins_done {
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= QUOKKA_WITNESS_TICKS
                && self.confidence >= QUOKKA_CONFIDENCE_MIN
                && self.paid_gate == 0;
            let points = if paid {
                let phase_bonus = match phase {
                    SunPhase::Night => 10,
                    SunPhase::Dusk => 6,
                    SunPhase::Dawn => 3,
                    SunPhase::Day => 0,
                };
                let pts = QUOKKA_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.open_cover * 2
                    + self.pouch_count * 2
                    + self.rich_shrubs
                    + self.mean_tail_fat
                    + phase_bonus;
                self.witnessed_grins =
                    self.witnessed_grins.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = QUOKKA_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(QuokkaEvent::Grinned {
                coat,
                witnessed: paid,
                points,
            });
        }

        // Gathering: the thicket out together
        // and cohesive over its island shrubs.
        if self.out_count >= QUOKKA_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = QUOKKA_GATHERING_COOLDOWN;
            events.push(QuokkaEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: rested shrubs recover toward
        // their ceiling — a shrub being fed
        // on is not rested — shade hollows
        // decay, leaf pruned fades slowly.
        if self.ticks.is_multiple_of(60) {
            let fed_on: Vec<Point> = self
                .population
                .iter()
                .filter(|s| {
                    s.behavior == QuokkaBehavior::Browsing
                })
                .map(|s| s.target)
                .collect();
            for idx in 0..self.shrubs.len() {
                // Soil turnover: conical pruned
                // aerate a rested shrub, so it
                // sprouts richer than it was —
                // the ceiling itself rises
                // while turned soil lasts.
                if self.pruned.get(idx).copied().unwrap_or(0)
                    >= QUOKKA_PRUNED_MIN
                    && !fed_on.contains(&self.point_of(idx))
                    && let Some(base) =
                        self.shrub_base.get_mut(idx)
                    && *base > 0
                    && *base < QUOKKA_MAX
                {
                    *base += 1;
                }
                let base =
                    self.shrub_base.get(idx).copied().unwrap_or(0);
                if base == 0
                    || self.shrubs[idx] >= base
                    || fed_on.contains(&self.point_of(idx))
                    || self.habitat.get(idx).copied().unwrap_or(0)
                        < 4
                {
                    continue;
                }
                self.shrubs[idx] += 1;
            }
        }
        if self.ticks.is_multiple_of(180) {
            for cell in &mut self.cover {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.pruned {
                *cell = cell.saturating_sub(1);
            }
        }
        self.refresh_confidence();
        self.shrub_cells = u32::try_from(
            self.shrubs
                .iter()
                .filter(|&&c| c >= QUOKKA_SHRUB_LEAF_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.home_shrubs = u32::try_from(
            self.home_shrub.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.cover_cells = u32::try_from(
            self.cover
                .iter()
                .filter(|&&c| c >= QUOKKA_COVER_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.pruned_cells = u32::try_from(
            self.pruned
                .iter()
                .filter(|&&c| c >= QUOKKA_PRUNED_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over the leaf pruned.
        self.head_pruned = self.pruned_at(head);
        if self.head_pruned >= QUOKKA_PRUNED_MIN {
            self.head_pruned_ticks =
                self.head_pruned_ticks.saturating_add(1);
            if !self.was_on_pruned {
                events.push(QuokkaEvent::PrunedHit {
                    strength: self.head_pruned,
                });
            }
            self.was_on_pruned = true;
        } else {
            self.was_on_pruned = false;
        }
        events
    }
}

impl QuokkaEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "huddled in cover against frost";
        }
        if self.frost_recovery > 0 && self.activity <= 150 {
            return "frost huddle recovery";
        }
        if self.heat_shade {
            return "shade-resting, forearm-licking";
        }
        if self.scattered_count > 0 {
            return "scattered into cover, vanished";
        }
        if self.watching && self.grinning_count > 0 {
            return "grinning under your witness";
        }
        if self.watching && self.browsing_count > 0 {
            return "browsing under your witness";
        }
        if self.grinning_count > 0 {
            return "grinning in the dusk";
        }
        if self.browsing_count > 0 {
            return "browsing the island shrubs";
        }
        if self.activity < 300 {
            return "resting in cover for the day";
        }
        if self.cover_count > 0
            && self.cover_count >= self.out_count
        {
            return "in cover off the heat";
        }
        if self.out_count >= QUOKKA_GATHERING_MIN {
            return "colony out over its island shrubs";
        }
        if self.out_count > 0 {
            return "hopping shrub to shrub";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: scattered (`✦`)
    /// over grinning (`☺`) over browsing
    /// (`❦`) over shade-resting (`✿`) over
    /// in cover (`☾`) over forearm-licking
    /// (`♨`) over approaching (`↟`) over adult
    /// (`♚`) over young-at-foot (`♟`) over
    /// joey (`▪`) over home shrub (`♥`)
    /// over rich shrub (`♧`) over shrub (`♤`)
    /// over fresh cover (`✿`) over leaf
    /// pruned (`◌`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.behavior {
                QuokkaBehavior::Scattered => '✦',
                QuokkaBehavior::Grinning => '☺',
                QuokkaBehavior::Browsing => '❦',
                QuokkaBehavior::ShadeResting => '☘',
                QuokkaBehavior::CoverRest => '☾',
                QuokkaBehavior::ForearmLick => '♨',
                QuokkaBehavior::Approaching => '↟',
                _ => match s.stage {
                    QuokkaStage::Adult => '♚',
                    QuokkaStage::Juvenile => '♟',
                    QuokkaStage::Joey => '▪',
                },
            });
        }
        let stock = self.shrub_at(point);
        if stock >= QUOKKA_SHRUB_LEAF_MIN && self.is_home_shrub(point)
        {
            return Some('♥');
        }
        if stock >= QUOKKA_SHRUB_RICH {
            return Some('♧');
        }
        if stock >= QUOKKA_SHRUB_LEAF_MIN {
            return Some('♤');
        }
        if self.cover_at(point) >= QUOKKA_COVER_OPEN {
            return Some('✿');
        }
        if self.pruned_at(point) >= QUOKKA_PRUNED_MIN {
            return Some('◌');
        }
        None
    }

    /// The colour a quokka actually shows:
    /// paler in cover or scattered, deeper at
    /// the leaves.
    const fn shown_color(quokka: &Quokka) -> (u8, u8, u8) {
        let (r, g, b) = quokka.coat.color();
        match quokka.behavior {
            QuokkaBehavior::CoverRest | QuokkaBehavior::Scattered => (
                r.saturating_add(35),
                g.saturating_add(38),
                b.saturating_add(48),
            ),
            QuokkaBehavior::Browsing
            | QuokkaBehavior::Grinning
            | QuokkaBehavior::ShadeResting => (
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
        if self.shrub_at(point) >= QUOKKA_SHRUB_LEAF_MIN {
            return Some(if self.is_home_shrub(point) {
                (215, 150, 75)
            } else {
                (195, 165, 95)
            });
        }
        if self.cover_at(point) >= QUOKKA_COVER_OPEN {
            return Some((150, 110, 70));
        }
        if self.pruned_at(point) >= QUOKKA_PRUNED_MIN {
            return Some((175, 160, 110));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a quokka, island green over shrubs
    /// (deeper for home shrubs), cover
    /// brown, pruned straw. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if matches!(
                s.behavior,
                QuokkaBehavior::Scattered
                    | QuokkaBehavior::Grinning
                    | QuokkaBehavior::Browsing
            ) {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                QuokkaStage::Adult => 0.42,
                QuokkaStage::Juvenile => 0.32,
                QuokkaStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let stock = self.shrub_at(point);
        if stock >= 2 {
            let color = if self.is_home_shrub(point) {
                (215, 150, 75)
            } else {
                (195, 165, 95)
            };
            return Some((
                color,
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let cover = self.cover_at(point);
        if cover >= 3 {
            return Some((
                (150, 110, 70),
                f32::from(cover).mul_add(0.03, 0.04),
            ));
        }
        let pruned = self.pruned_at(point);
        if pruned >= 3 {
            return Some((
                (175, 160, 110),
                f32::from(pruned).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "quokka {} · {} adult · {} out · {} browsing · {} grinning · {} shade-resting · {} in cover · {} scattered · {} forearm-licking · {} young-at-foot · {} joey ({} in pouch) · {} rich shrub(s) ({} home) · {} open cover · tail-fat {} · heat {} (cooling {}/100t) · confidence {} · cohesion {} [F23]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.browsing_count,
            self.grinning_count,
            self.shade_count,
            self.cover_count,
            self.scattered_count,
            self.licking_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.rich_shrubs,
            self.home_shrubs,
            self.open_cover,
            self.mean_tail_fat,
            self.mean_heat,
            self.cooling_rate,
            self.confidence,
            self.cohesion,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts + self.witnessed_grins >= 2
            && self.gatherings >= 1
        {
            "Quokka Keeper"
        } else if self.witnessed_grins >= 1
            || self.witnessed_bouts >= 2
        {
            "Grin Witness"
        } else if self.witnessed_bouts >= 1
            || self.witnessed_emergences >= 1
        {
            "Joey Watcher"
        } else if self.gatherings >= 1 || self.browse_bouts >= 3 {
            "Cover Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Shrub Spotter"
        } else {
            "Island Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "quokka: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} approach(es), {} browsing bout(s) ({} witnessed +{} pts), {} bite(s), {} shrub cropped out(s), {} grin(s) ({} witnessed), {} shade hollow(s), {} cooling rest(s), {} alarm(s) ({} scatter(s), {} re-emerge(s)), {} foraging tick(s), {} browsing tick(s), {} in cover tick(s), {} pouch tick(s), {} forearm-lick session(s), {} frost huddle(s), {} pruned tick(s) under head, peak {} adult / {} out / {} browsing / {} grinning / {} in cover / {} scattered, peak cohesion {}, peak confidence {}, tail-fat {} stored / {} burned, {} joey hide(s) — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.approaches,
            self.browse_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.bites_taken,
            self.shrub_cropped_outs,
            self.grins,
            self.witnessed_grins,
            self.shade_sessions,
            self.cover_rests,
            self.alarms,
            self.scatters,
            self.reemergences,
            self.foraging_ticks,
            self.browsing_ticks,
            self.cover_ticks,
            self.pouch_ticks,
            self.lick_sessions,
            self.huddles,
            self.head_pruned_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_browsing,
            self.peak_grinning,
            self.peak_cover,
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
    /// Grow the landscape stack and size
    /// the quokka fields if they are stale.
    pub fn ensure_quokka(&mut self) {
        self.ensure_bilby();
        self.quokka
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the quokka marks (F23), with
    /// audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_quokka_view(&mut self) -> bool {
        self.ensure_quokka();
        let view = self.quokka.toggle_view();
        self.emit_audio(AudioEvent::Quokka {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Quokka,
            if view {
                format!(
                    "Quokka view on: {}, {} adult(s) ({} out, {} browsing, {} grinning, {} shade-resting, {} in cover, {} scattered, {} forearm-licking), {} young-at-foot, {} joey(s) ({} in pouch), {} rich shrub(s) ({} home), {} open cover(s), mean heat {} cooling at {}/100t, confidence {}, cohesion {}; witness a browsing bout or a grin from three to seven cells off and it pays, crowding the thicket scatters everyone in cover and pays nothing",
                    self.quokka.display_state(),
                    self.quokka.adults,
                    self.quokka.out_count,
                    self.quokka.browsing_count,
                    self.quokka.grinning_count,
                    self.quokka.shade_count,
                    self.quokka.cover_count,
                    self.quokka.scattered_count,
                    self.quokka.licking_count,
                    self.quokka.juveniles,
                    self.quokka.joeys,
                    self.quokka.pouch_count,
                    self.quokka.rich_shrubs,
                    self.quokka.home_shrubs,
                    self.quokka.open_cover,
                    self.quokka.mean_heat,
                    self.quokka.cooling_rate,
                    self.quokka.confidence,
                    self.quokka.cohesion,
                )
            } else {
                "Quokka view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Quokka: thicket shade_sessions {} (F23 toggles; the thicket homes to its home_shrub island shrubs, browses at dusk, and in cover rests the heat off — witness the browsing or the grinning from three to seven cells off, never crowd the thicket).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Quokka tick (see `quokka.rs`): the
    /// thicket over the final flora and
    /// water. Runs after bilby, before
    /// the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every quokka event narrated"
    )]
    pub fn update_quokka(&mut self) {
        if self.state != GameState::Playing
            || !QuokkaEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_quokka();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = QuokkaFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.quokka.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Soft leaf pruned under the head is
        // easy going: stamina back.
        if self.quokka.head_pruned >= QUOKKA_PRUNED_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                QuokkaEvent::Matured {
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
                            format!("quokka +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the thicket",
                                coat.name()
                            )
                        },
                    );
                },
                QuokkaEvent::Emerged {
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
                            format!("quokka EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        if witnessed {
                            format!(
                                "A {} joey came out of the pouch under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey came out of the pouch to follow at her foot",
                                coat.name()
                            )
                        },
                    );
                },
                QuokkaEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "quokka WARREN OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "{out_count} quokkas are out together over their island shrubs, cohesion {cohesion}"
                        ),
                    );
                },
                QuokkaEvent::BrowsingStarted { coat } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 4,
                        detail: coat.grin_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "A {} settled into a island shrub to browse; witness the bout from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                QuokkaEvent::BoutWitnessed {
                    coat,
                    out_count,
                    pruned,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("quokka BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "You witnessed the {} browse out a island shrub of richness {richness} in {pruned} bite(s) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                QuokkaEvent::BoutDone {
                    coat,
                    pruned,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 4,
                        detail: coat.grin_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "The {} finished a browsing bout, {pruned} bite(s) into a shrub of richness {richness}; the heat load says rest soon",
                            coat.name()
                        ),
                    );
                },
                QuokkaEvent::ShrubCroppedOut { coat } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "A island shrub cropped out to nothing under the {}; it recovers while rested",
                            coat.name()
                        ),
                    );
                },
                QuokkaEvent::Grinned {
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
                            format!("quokka GRUNT +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 0,
                        detail: coat.grin_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        if witnessed {
                            format!(
                                "The {} grined under your witness and it paid, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} grined across the thicket, far larger than the animal making it",
                                coat.name()
                            )
                        },
                    );
                },
                QuokkaEvent::ShadeTaken { coat } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 4,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "A {} wore a fresh shade hollow into the cover; it raises the colony's confidence",
                            coat.name()
                        ),
                    );
                },
                QuokkaEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "quokka SCATTER".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "{count} quokka(s) scattered into cover and vanished; crowding pays nothing — witness the grin from three to seven cells off"
                        ),
                    );
                },
                QuokkaEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "{count} quokka(s) re-emerged and resumed as if nothing happened"
                        ),
                    );
                },
                QuokkaEvent::PrunedHit { strength } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        "You crossed soft quokka leaf pruned; the fallen leaves are easy going"
                            .to_string(),
                    );
                },
                QuokkaEvent::ForearmLick { count } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "{count} quokka(s) settled against cool shade hollows against the heat"
                        ),
                    );
                },
                QuokkaEvent::Huddle { count } => {
                    self.emit_audio(AudioEvent::Quokka {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quokka,
                        format!(
                            "{count} quokka(s) huddled in cover against the frost; recovery is long"
                        ),
                    );
                },
                QuokkaEvent::Born { .. } => {},
            }
        }
    }
}
