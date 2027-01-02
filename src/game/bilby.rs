//! Bilby Engine: the dune finally digs its spiral burrows and vanishes
//! into them.
//!
//! Playtest evidence (2027-01-01, headless playtest): the canopy,
//! burrow, mob, and mound engines hold together — a koala sleeping off
//! its leaves, a wombat plugging its door with a rump, an echidna
//! tongue-flicking a mound dry — but `bilby` appeared nowhere in src,
//! tests, benches, examples, README, or index.html, and nothing lived
//! the way a bilby lives. Nothing dug a spiral burrow of its own,
//! pocked the night ground with conical foraging pits, flushed blood
//! through long ears to dump heat, or scatter-dashed to a burrow mouth
//! and vanished underground at a sprint.
//!
//! The Bilby Engine puts the warren in:
//!
//! * **Spiral burrows are home.** Each adult digs and owns a spiral
//!   burrow with a mouth cell (`✿` open mouth); burrow-digging deepens
//!   the corkscrew a turn at a time. Burrows are refuge and cool: the
//!   day is spent underground, frost is waited out below, and the
//!   scatter-dash ends there.
//! * **Nocturnal pit-digging.** After dark (day activity is a
//!   whisper, the peak is night) bilbies hop between seed/bulb patches
//!   (`♠` rich, `♤` thinning, `♥` a home patch) and dig in bouts (`⚒`),
//!   conical pit by conical pit, stock depleting as they go. A dug-out
//!   patch recovers only while rested — and the turned soil (`◌`)
//!   aerates it, so a rested, pitted patch sprouts richer than it was:
//!   a visible soil-turnover economy written in pits.
//! * **Long-ear heat radiation.** Digging builds a heat load; in a
//!   heatwave bilbies stop foraging, return to burrow mouths and shade,
//!   and ear-flush (`♨`) — blood through the long ears dumps heat at a
//!   visible cooling rate. Soft grunts (`♪`) carry between the patches
//!   at night.
//! * **The joey.** Mothers carry a joey in a backward-opening pouch
//!   (so digging does not fill it with soil), her belly draining while
//!   it grows; it emerges to follow at foot, matures, and inherits her
//!   coat and rank.
//! * **Witness the dig.** Stay three to seven cells off, not
//!   sprinting, while three or more are out and a digging bout
//!   completes, and it pays, scaled by those out, patch richness, pits
//!   dug, pouch joeys, open burrows, and a night bonus — confidence-
//!   gated, one paid witnessing per 900 ticks. Sprint, or crowd within
//!   two cells, and every bilby out scatter-dashes to its nearest
//!   burrow mouth and vanishes underground; crowding pays nothing,
//!   ever, and they re-emerge only after calm.
//! * **Weather.** Heat brings ear-flush at the mouths; frost sends
//!   the warren underground, burrow-insulated, with a slow recovery
//!   that outlasts the front.
//! * **Visible.** Hoppers, diggers, grunters, burrow-diggers, ear-
//!   flushers, patches, home patches, burrow mouths, and pits paint in
//!   terminal, web, and screenshot; the underground and the scattered
//!   are genuinely not shown — vanished is vanished. F22 toggles them
//!   (F1-F21 are all taken), and the HUD segment reports the warren by
//!   role, its cohesion, its confidence, and the mean heat load with
//!   its cooling rate. Five coats, grey to golden; ranks Dune Stranger
//!   to Bilby Keeper; gatherings of five-plus out together and cohesive
//!   are announced.
//!
//! Pure arithmetic over water depth, moisture, flora density, flame,
//! sun phase, and front: the same night always raises the same warren,
//! in terminal, web, screenshot, and replay. No RNG stream is consumed.
//!
//!

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most bilbies (all stages) alive at once.
pub const BILBY_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const BILBY_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const BILBY_JOEY_TICKS: u32 = 1_200;
/// Ticks a young-at-foot grows to adult.
pub const BILBY_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const BILBY_ADULT_TICKS: u32 = 6_000;
/// Ticks between slow hopping steps:
/// bilbies are in no hurry, ever.
pub const BILBY_STEP_TICKS: u64 = 10;
/// Ticks descending a burrow mouth into the burrow mouth.
pub const BILBY_DESCEND_TICKS: u32 = 20;
/// Ticks one digging bout lasts if the
/// patch holds out that long.
pub const BILBY_DIG_TICKS: u32 = 72;
/// Ticks between individual pits inside
/// a bout: chew, chew, swallow.
pub const BILBY_PIT_TICKS: u64 = 6;
/// Ticks one dusk grunt lasts.
pub const BILBY_GRUNT_TICKS: u32 = 40;
/// Ticks rubbing the spiral burrow down a
/// burrow mouth.
pub const BILBY_BURROW_TICKS: u32 = 24;
/// Base ticks of cooling rest in a burrow mouth;
/// rank stretches it so the warren does
/// not wake all at once.
pub const BILBY_UNDERGROUND_TICKS: u32 = 160;
/// Base ticks scattered underground, vanished
/// after an alarm.
pub const BILBY_SCATTER_TICKS: u32 = 150;
/// Witness ticks three-to-seven cells
/// from the centroid that earn payout.
pub const BILBY_WITNESS_TICKS: u32 = 20;
/// Bilbies out together that make a
/// gathering.
pub const BILBY_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const BILBY_GATHERING_COOLDOWN: u32 = 900;
/// Ticks after an alarm before the next.
pub const BILBY_ALARM_COOLDOWN: u32 = 320;
/// Seed-pits strength that rewards the
/// head.
pub const BILBY_PIT_MIN: u8 = 4;
/// Field strength cap.
pub const BILBY_MAX: u8 = 9;
/// Seed stock worth descending for.
pub const BILBY_PATCH_SEED_MIN: u8 = 3;
/// Seed stock that reads as rich.
pub const BILBY_PATCH_RICH: u8 = 5;
/// Most dune patches seeded.
pub const BILBY_PATCH_CAP: u32 = 12;
/// Most home patches among them: the
/// addresses the warren homes to.
pub const BILBY_HOME_PATCH_CAP: u32 = 3;
/// Burrow strength that still reads fresh.
pub const BILBY_BURROW_OPEN: u8 = 5;
/// Base points a witnessed bout pays.
pub const BILBY_BOUT_POINTS: u32 = 12;
/// Anti-farm gate: one paid witnessing
/// per long while.
pub const BILBY_PAID_COOLDOWN: u32 = 900;
/// Ticks of frost refuge recovery after frost:
/// huddled bilbies wake up slowly, and
/// the recovery outlasts the front.
pub const BILBY_FROST_RECOVERY: u32 = 540;
/// Breeding cycle length.
pub const BILBY_BREEDING_TICKS: u64 = 1_800;
/// Belly cap.
pub const BILBY_BELLY_MAX: u8 = 9;
/// Territory confidence a witnessed bout
/// needs before it pays: rich patches,
/// fresh burrow mouths, and bilbies out say
/// the warren is worth believing in.
pub const BILBY_CONFIDENCE_MIN: u32 = 200;
/// Heat load cap.
pub const BILBY_HEAT_MAX: u32 = 100;
/// Heat load that forces cooling rest.
pub const BILBY_HEAT_FLUSH_AT: u32 = 70;
/// Heat load low enough to wake for.
pub const BILBY_HEAT_COOL: u32 = 20;
/// Heat one pit of seed adds.
pub const BILBY_HEAT_PER_PIT: u32 = 2;

/// The five coats of the warren, common
/// to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BilbyCoat {
    #[default]
    Grey,
    AshGrey,
    SandyGrey,
    Cream,
    Golden,
}

impl BilbyCoat {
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
            Self::Grey => "grey bilby",
            Self::AshGrey => "ash-grey bilby",
            Self::SandyGrey => "sandy-grey bilby",
            Self::Cream => "cream bilby",
            Self::Golden => "golden bilby",
        }
    }

    /// Coat colour (r, g, b): warren greys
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

    /// Grunt pitch as a MIDI-ish note:
    /// the golden grunts high, the
    /// sandy-grey low.
    #[must_use]
    pub const fn grunt_note(self) -> u8 {
        match self {
            Self::Grey => 38,
            Self::AshGrey => 41,
            Self::SandyGrey => 35,
            Self::Cream => 44,
            Self::Golden => 48,
        }
    }

    /// Points one witnessed digging bout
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
pub enum BilbyStage {
    /// In the backward-opening pouch: the
    /// joey.
    #[default]
    Joey,
    /// Young at foot and back-riding,
    /// hopping beside mother.
    Juvenile,
    Adult,
}

impl BilbyStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "bilby",
        }
    }
}

/// What one bilby is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BilbyBehavior {
    #[default]
    Resting,
    /// Hopping slowly between burrow mouths on
    /// the ground.
    Hopping,
    /// Descending a burrow mouth into the burrow mouth.
    Descending,
    /// Digging in the warren, digging out
    /// seed stock pit by pit.
    Digging,
    /// Grunting at dusk or night, well
    /// fed and unhurried.
    Grunting,
    /// Rubbing the spiral burrow down a
    /// burrow mouth: burrow mouthing.
    BurrowDigging,
    /// Cooling rest in a burrow mouth: most of the
    /// day, eyes shut, ears working.
    Underground,
    /// Alarmed: descended higher and scattered
    /// in the warren.
    Scattered,
    /// Flushging a cool burrow mouth against the
    /// heat.
    EarFlush,
    /// Frost frost refuge, huddled.
    FrostRefuge,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bilby {
    pub pos: Point,
    pub coat: BilbyCoat,
    pub stage: BilbyStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male:
    /// the males burrow-dig and grunt, the
    /// females carry the joeys.
    pub male: bool,
    /// Warren rank, higher leads: joeys
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: BilbyBehavior,
    /// Belly load: digging fills it, the
    /// pouch and the hours drain it.
    pub belly: u8,
    /// Heat load from the seeds: pits
    /// raise it, cooling rest lowers it.
    pub heat: u32,
    /// Dune patch this bilby is in, or
    /// hopping toward.
    pub target: Point,
    /// Ticks left in a digging bout.
    pub dig_ticks_left: u32,
    /// Pits spent in the current bout.
    pub bout_pits: u32,
    /// Seed stock when the bout began:
    /// its richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this bilby next digs.
    pub bout_timer: u32,
    /// Ticks left descending / grunting /
    /// burrow-digging / underground / scattered, by
    /// state.
    pub state_ticks: u32,
    /// Ticks until this male next grunts.
    pub grunt_timer: u32,
    /// Ticks until this male next digs its burrow.
    pub burrow_timer: u32,
    /// Lifetime scatters in the warren.
    pub scatter_total: u32,
    /// Lifetime pits of seed.
    pub pit_total: u32,
    /// Lifetime completed digging bouts.
    pub bout_total: u32,
    /// Lifetime grunts.
    pub grunt_total: u32,
    /// Lifetime cooling underground rests.
    pub rest_total: u32,
    /// Mouth cell of this adult's own
    /// spiral burrow: refuge, cool, and
    /// the scatter-dash destination.
    pub burrow: Point,
    /// Spiral turns dug into that burrow:
    /// each completed burrow-dig deepens
    /// the corkscrew by one turn.
    pub spiral_turns: u8,
}

impl Default for Bilby {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: BilbyCoat::default(),
            stage: BilbyStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: BilbyBehavior::default(),
            belly: 5,
            heat: 15,
            target: Point::default(),
            dig_ticks_left: 0,
            bout_pits: 0,
            bout_richness: 0,
            bout_timer: 120,
            state_ticks: 0,
            grunt_timer: 300,
            burrow_timer: 300,
            scatter_total: 0,
            pit_total: 0,
            bout_total: 0,
            grunt_total: 0,
            rest_total: 0,
            burrow: Point::default(),
            spiral_turns: 0,
        }
    }
}

/// Landscape snapshots one bilby tick
/// reads.
#[derive(Clone, Copy)]
pub struct BilbyFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl BilbyFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Dune-ground strength of one cell.
///
/// Firm ground under some cover is home:
/// spinifex stands, burrow mouths stay cool
/// enough to flush, and the warren holds.
/// Standing water drowns a dune patch and
/// flame is nothing to a bilby.
#[must_use]
pub fn bilby_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 1 {
        return 0;
    }
    let score = 7 - i32::from(moisture) / 2 - i32::from(density) / 4;
    u8::try_from(score.clamp(0, i32::from(BILBY_MAX)))
        .unwrap_or(BILBY_MAX)
}

/// How readily the warren is out,
/// permille.
///
/// Bilbies dig at dusk and night first —
/// the short activity window between
/// cooling underground rests — stir at dawn, and rest
/// most of the day away in their burrow mouths,
/// unlike the day-shuffling engines.
/// Heatwave thins them toward cool
/// burrow mouths; frost shuts the warren down
/// outright into frost refuge.
#[must_use]
pub const fn bilby_activity_permille(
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
        SunPhase::Dawn => 400,
        SunPhase::Day => 60,
    };
    front_share * phase_share / 1_000
}

/// How strongly one dune patch calls.
///
/// Seed stock first, a home patch's
/// familiarity second, distance last.
/// A home patch further off out-calls
/// a stranger underfoot, which is the
/// whole point of having addresses.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock is a u8 and dist is clamped"
)]
pub const fn bilby_patch_call(
    stock: u8,
    home_patch: bool,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 10 + if home_patch { 25 } else { 0 }
        - (clamped as i32)
}

/// Cooling rate while underground, in heat
/// shed per hundred ticks: one point
/// every other tick, the long ears' slow
/// arithmetic made visible.
#[must_use]
pub const fn bilby_cooling_rate() -> u32 {
    50
}

/// Whether the head provokes the scatter.
///
/// Sprinting past within five cells or
/// creeping within two reads as a
/// predator: every bilby out descents
/// higher and scatters in the warren and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can
/// witness the digging and the grunting.
#[must_use]
pub const fn bilby_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Whether a real hunter scatters the warren.
///
/// Food-web coupling: a stalking quoll or
/// a scent-tracking devil out on the
/// ground, close enough to an out bilby,
/// scatters everyone. Hunters smell
/// further than the head
/// reads: the alarm radius grows with the
/// hunter's strength, so a devil (6)
/// empties the dune from eight cells and
/// a quoll (5) from seven. A scattered
/// warren is prey the quoll no longer
/// counts out tonight, so the hunters'
/// own boldness falls with the scatter —
/// the food web's feedback loop, closed.
#[must_use]
pub const fn bilby_predator_alarm(dist: u32, strength: u8) -> bool {
    strength > 0 && dist <= strength as u32 + 2
}

/// Alarm in grown cover.
///
/// The meadow the diggers enriched hides the warren, so a
/// hunter must come closer before it is smelled — radius
/// shrinks by cover/3, never below two cells. Cover 0 is
/// exactly the open-ground alarm.
#[must_use]
pub const fn bilby_predator_alarm_in_cover(
    dist: u32,
    strength: u8,
    cover_density: u8,
) -> bool {
    if strength == 0 {
        return false;
    }
    let open = strength as u32 + 2;
    let want = cover_density as u32 / 3;
    let cap = open.saturating_sub(2);
    let shrink = if want < cap { want } else { cap };
    dist <= open - shrink
}

/// Something the bilby engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BilbyEvent {
    /// A joey arrived in a pouch.
    Born { coat: BilbyCoat },
    /// A young-at-foot matured.
    Matured {
        coat: BilbyCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch to
    /// foot and back-riding, witnessed or
    /// not.
    Emerged {
        coat: BilbyCoat,
        witnessed: bool,
        points: u32,
    },
    /// The warren out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// A bilby descended into a patch and
    /// began a digging bout.
    DiggingStarted { coat: BilbyCoat },
    /// A witnessed digging bout paid.
    BoutWitnessed {
        coat: BilbyCoat,
        out_count: u32,
        pits: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or
    /// unpaid: the patch is poorer, the
    /// heat load higher.
    BoutDone {
        coat: BilbyCoat,
        pits: u32,
        richness: u8,
    },
    /// A patch was dug out to nothing.
    PatchDugOut { coat: BilbyCoat },
    /// A grunt finished, witnessed and
    /// paid or not.
    Grunted {
        coat: BilbyCoat,
        witnessed: bool,
        points: u32,
    },
    /// A male rubbed his spiral burrow down
    /// a burrow mouth: a fresh burrow mouth.
    BurrowDug { coat: BilbyCoat },
    /// The alarm: everyone scatters high.
    /// `predator` when a real hunter (quoll
    /// or devil) provoked it, not the head.
    Alarm { count: u32, predator: bool },
    /// Scattered bilbies reemergeed and resumed.
    Reemerged { count: u32 },
    /// Heat sent the warren to flush cool
    /// burrow mouths.
    EarFlush { count: u32 },
    /// Frost frost refuge took the warren.
    FrostRefuge { count: u32 },
    /// The head crossed soft seed pits.
    PitHit { strength: u8 },
}

/// The warren's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus flush/frost refuge/pits latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BilbyEngine {
    /// Bilby marks visible (F22 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Dune-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Spinifex seed stock per cell:
    /// dug out pit by pit, recovering
    /// only while rested and unfed-on.
    pub patches: Vec<u8>,
    /// Seed stock ceiling per cell: what
    /// a rested patch recovers toward.
    pub patch_base: Vec<u8>,
    /// Home patch-patch flag per cell: the
    /// addresses the warren homes to.
    pub home_patch: Vec<u8>,
    /// Chest-gland burrow strength per
    /// cell: open burrow mouths decay slowly.
    pub burrows: Vec<u8>,
    /// Seed pits per cell: digging drops
    /// it, softening the ground below,
    /// fading slowly.
    pub pits: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Bilby>,
    /// Whether the founding warren seeded.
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
    /// Bilbies currently out in the warren.
    pub out_count: u32,
    /// Hopping plus descending plus burrow-digging:
    /// out and about, not yet digging.
    pub foraging_count: u32,
    pub hopping_count: u32,
    pub descending_count: u32,
    pub digging_count: u32,
    pub grunting_count: u32,
    pub burrow_digging_count: u32,
    pub underground_count: u32,
    pub scattered_count: u32,
    pub ear_flush_count: u32,
    /// Joeys currently riding in a pouch.
    pub pouch_count: u32,
    /// Bilbies scattered in the warren.
    pub alarmed_count: u32,
    /// Warren cohesion permille: share of
    /// the grown warren within seven cells
    /// of the centroid.
    pub cohesion: u32,
    /// Territory confidence permille, from
    /// rich patches, fresh burrow mouths, and
    /// those out.
    pub confidence: u32,
    /// Warren centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Mean heat load of adults.
    pub mean_heat: u32,
    /// Highest heat load among adults.
    pub max_heat: u32,
    /// Cooling rate of a underground bilby, in
    /// heat shed per hundred ticks.
    pub cooling_rate: u32,
    /// Witness ticks kept toward a payoff.
    pub witness_ticks: u32,
    /// Ticks of frost refuge recovery left.
    pub frost_recovery: u32,
    /// Whether a bout/grunt is being
    /// witnessed beside the head.
    pub watching: bool,
    /// Whether heat has sent the warren to
    /// flush burrow mouths this tick.
    pub heat_flush: bool,
    /// Seed-pits strength under the head.
    pub head_pit: u8,
    /// Rich-patch cells as of last tick.
    pub rich_patches: u32,
    pub patch_cells: u32,
    pub home_patches: u32,
    /// Fresh burrow-burrow-dig cells as of last
    /// tick.
    pub open_burrows: u32,
    pub burrow_cells: u32,
    pub pit_cells: u32,
    pub habitat_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub gatherings: u32,
    pub descents: u32,
    pub dig_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub pits_dug: u32,
    pub patch_dug_outs: u32,
    pub grunts: u32,
    pub witnessed_grunts: u32,
    pub burrows_dug: u32,
    pub underground_rests: u32,
    pub alarms: u32,
    /// Hunters within alarm radius of an
    /// out bilby at the last food-web
    /// report (quolls/devils actually out).
    pub predator_near: u32,
    /// Lifetime alarms a real hunter
    /// provoked, as opposed to the head.
    pub predator_alarms: u32,
    /// Hunters grown flora cover turned away: would have
    /// alarmed the warren on open ground, did not in cover.
    pub cover_holds: u32,
    pub scatters: u32,
    pub reemergences: u32,
    pub foraging_ticks: u32,
    pub digging_ticks: u32,
    pub underground_ticks: u32,
    pub pouch_ticks: u32,
    pub ear_flushes: u32,
    pub frost_refuges: u32,
    pub head_pit_ticks: u32,
    pub peak_digging: u32,
    pub peak_grunting: u32,
    pub peak_underground: u32,
    pub peak_scattered: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// A hunter was reported within alarm
    /// radius since the last tick; the
    /// next tick scatters if it can.
    predator_alarm_pending: bool,
    /// Anti-farm gate: one paid witnessing
    /// per long while.
    paid_gate: u32,
    was_flush: bool,
    was_frost: bool,
    was_on_pit: bool,
}

impl Default for BilbyEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            patches: Vec::new(),
            patch_base: Vec::new(),
            home_patch: Vec::new(),
            burrows: Vec::new(),
            pits: Vec::new(),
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
            descending_count: 0,
            digging_count: 0,
            grunting_count: 0,
            burrow_digging_count: 0,
            underground_count: 0,
            scattered_count: 0,
            ear_flush_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            mean_heat: 0,
            max_heat: 0,
            cooling_rate: bilby_cooling_rate(),
            witness_ticks: 0,
            frost_recovery: 0,
            watching: false,
            heat_flush: false,
            head_pit: 0,
            rich_patches: 0,
            patch_cells: 0,
            home_patches: 0,
            open_burrows: 0,
            burrow_cells: 0,
            pit_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            descents: 0,
            dig_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            pits_dug: 0,
            patch_dug_outs: 0,
            grunts: 0,
            witnessed_grunts: 0,
            burrows_dug: 0,
            underground_rests: 0,
            alarms: 0,
            predator_near: 0,
            predator_alarms: 0,
            cover_holds: 0,
            scatters: 0,
            reemergences: 0,
            foraging_ticks: 0,
            digging_ticks: 0,
            underground_ticks: 0,
            pouch_ticks: 0,
            ear_flushes: 0,
            frost_refuges: 0,
            head_pit_ticks: 0,
            peak_digging: 0,
            peak_grunting: 0,
            peak_underground: 0,
            peak_scattered: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            peak_confidence: 0,
            toggles: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            predator_alarm_pending: false,
            paid_gate: 0,
            was_flush: false,
            was_frost: false,
            was_on_pit: false,
        }
    }
}

/// Deterministic cell hash: same dusk,
/// same warren.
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

impl BilbyEngine {
    /// Modes where the floor is a shared
    /// arena (same set as the other
    /// landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay
    /// kept, fields re-sized and the
    /// founding warren re-seeded on the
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
        self.patches = vec![0; cells];
        self.patch_base = vec![0; cells];
        self.home_patch = vec![0; cells];
        self.burrows = vec![0; cells];
        self.pits = vec![0; cells];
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
    pub fn patch_at(&self, point: Point) -> u8 {
        self.field_at(&self.patches, point)
    }

    #[must_use]
    pub fn is_home_patch(&self, point: Point) -> bool {
        self.field_at(&self.home_patch, point) > 0
    }

    #[must_use]
    pub fn burrow_at(&self, point: Point) -> u8 {
        self.field_at(&self.burrows, point)
    }

    #[must_use]
    pub fn pit_at(&self, point: Point) -> u8 {
        self.field_at(&self.pits, point)
    }

    /// Whether the burrow-dig at a cell reads
    /// through flora (adults, and any
    /// digging, grunting, or scatter).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == BilbyStage::Adult
                || matches!(
                    s.behavior,
                    BilbyBehavior::Digging
                        | BilbyBehavior::Grunting
                        | BilbyBehavior::Scattered
                )
        })
    }

    /// The individual at a cell, adults
    /// first. A joey in the pouch rides at
    /// its mother's cell and is not shown
    /// separately; a frost-sheltering bilby is not
    /// shown either — its patch is.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Bilby> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != BilbyBehavior::Pouch
                    && s.behavior != BilbyBehavior::FrostRefuge
                    && s.behavior != BilbyBehavior::Scattered
                    && s.behavior != BilbyBehavior::Underground
            })
            .max_by_key(|s| match s.stage {
                BilbyStage::Adult => 2,
                BilbyStage::Juvenile => 1,
                BilbyStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: BilbyCoat,
        stage: BilbyStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and warren rank. Higher ranks dig
    /// sooner and rest and scatter longer.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: BilbyCoat,
        stage: BilbyStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < BILBY_POPULATION_CAP {
            self.population.push(Bilby {
                pos,
                coat,
                stage,
                male,
                rank,
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 18,
                grunt_timer: 160
                    + u32::from(9u8.saturating_sub(rank)) * 60,
                burrow_timer: 60
                    + u32::from(9u8.saturating_sub(rank)) * 40,
                burrow: pos,
                spiral_turns: rank % 4,
                ..Bilby::default()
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
        let strength = strength.min(BILBY_MAX);
        match which {
            0 => {
                if let Some(cell) = self.patches.get_mut(idx) {
                    *cell = strength;
                }
                if let Some(cell) = self.patch_base.get_mut(idx) {
                    *cell = (*cell).max(strength);
                }
            },
            1 => {
                if let Some(cell) = self.home_patch.get_mut(idx) {
                    *cell = u8::from(strength > 0);
                }
            },
            2 => {
                if let Some(cell) = self.burrows.get_mut(idx) {
                    *cell = strength;
                }
            },
            _ => {
                if let Some(cell) = self.pits.get_mut(idx) {
                    *cell = strength;
                }
            },
        }
        self.generated = true;
    }

    /// Stage a dune patch directly.
    pub fn add_patch(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a home dune patch directly:
    /// seed stock plus the address flag.
    pub fn add_home_patch(
        &mut self,
        pos: Point,
        strength: u8,
    ) {
        self.stage_field(0, pos, strength);
        self.stage_field(1, pos, 1);
    }

    /// Stage a burrow mouth directly.
    pub fn add_burrow(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage seed pits directly.
    pub fn add_pit(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / BILBY_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &BilbyFields<'_>, idx: usize) -> u8 {
        bilby_habitat_strength(
            BilbyFields::get(fields.depth, idx),
            BilbyFields::get(fields.moisture, idx),
            BilbyFields::get(fields.density, idx),
            BilbyFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Bilby> {
        self.population
            .iter()
            .filter(|s| s.stage == BilbyStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and
    /// the leader's rank from the grown
    /// warren.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Bilby> = self
            .population
            .iter()
            .filter(|s| s.stage != BilbyStage::Joey)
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

    /// Seed the dune patches spaced over the
    /// best ground — the first few of them
    /// home patches, burrow-dug already —
    /// then the founding warren around the
    /// home patch, joeys in pouches, so the
    /// warren is visible from the first
    /// dusk.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &BilbyFields<'_>) {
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
                        9u8.saturating_sub(BilbyFields::get(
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
        // The home patch first, rich and a
        // home_patch, then the rest spaced
        // over the ground; the first few
        // patches are home patches, already
        // carrying a resident male's burrow.
        let mut patch_points = vec![home];
        self.add_home_patch(home, 9);
        self.add_burrow(home, 6);
        self.add_pit(home, 4);
        for &(_, idx) in &ranked {
            if patch_points.len()
                >= usize::try_from(BILBY_PATCH_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if patch_points
                .iter()
                .any(|&m| manhattan(m, point) < 3)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C0B);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            if patch_points.len()
                < usize::try_from(BILBY_HOME_PATCH_CAP)
                    .unwrap_or(3)
            {
                self.add_home_patch(point, stock);
                self.add_burrow(point, 6);
            } else {
                self.add_patch(point, stock);
            }
            patch_points.push(point);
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
            BilbyStage::Adult,
            BilbyStage::Adult,
            BilbyStage::Adult,
            BilbyStage::Adult,
            BilbyStage::Adult,
            BilbyStage::Adult,
            BilbyStage::Juvenile,
            BilbyStage::Juvenile,
            BilbyStage::Joey,
            BilbyStage::Joey,
            BilbyStage::Joey,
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
            self.population.push(Bilby {
                pos: point,
                coat: BilbyCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                target: home,
                belly: 5 + u8::try_from(roll % 4).unwrap_or(0),
                heat: 10
                    + u32::try_from(roll % 20).unwrap_or(0),
                behavior: if *stage == BilbyStage::Joey {
                    BilbyBehavior::Pouch
                } else {
                    BilbyBehavior::Resting
                },
                bout_timer: 20
                    + u32::try_from(i.min(9)).unwrap_or(9) * 18,
                grunt_timer: 200
                    + u32::try_from(i.min(9)).unwrap_or(9) * 90,
                burrow_timer: 60
                    + u32::try_from(i.min(9)).unwrap_or(9) * 40,
                burrow: point,
                spiral_turns: 2,
                ..Bilby::default()
            });
        }
        self.refresh_metrics();
    }
}

impl BilbyEngine {
    /// Whether this bilby is out right
    /// now: grown, awake, and the hour is
    /// kind. Underground is most of a bilby's
    /// day and never counts as out.
    fn is_out(&self, bilby: &Bilby) -> bool {
        bilby.stage != BilbyStage::Joey
            && self.activity >= 300
            && matches!(
                bilby.behavior,
                BilbyBehavior::Hopping
                    | BilbyBehavior::Descending
                    | BilbyBehavior::Digging
                    | BilbyBehavior::Grunting
                    | BilbyBehavior::BurrowDigging
                    | BilbyBehavior::Resting
            )
    }

    /// The dune patch this bilby homes to:
    /// the strongest call — seed stock and
    /// a home patch's familiarity over
    /// distance — among patches with stock
    /// worth descending for, within reach of
    /// the warren's centre.
    fn preferred_patch(&self, from: Point) -> Option<(Point, u8)> {
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.patches.iter().enumerate() {
            if stock < BILBY_PATCH_SEED_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 12 {
                continue;
            }
            let dist = manhattan(point, from);
            let home_patch =
                self.home_patch.get(idx).copied().unwrap_or(0) > 0;
            let call = bilby_patch_call(stock, home_patch, dist);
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
    /// patches, fresh burrow mouths, and those
    /// out: a stocked, burrow-diged warren says
    /// the ground is worth digging in the
    /// open. Marks decay, so confidence
    /// must be re-rubbed onto the burrow mouths.
    fn refresh_confidence(&mut self) {
        self.rich_patches = u32::try_from(
            self.patches
                .iter()
                .filter(|&&c| c >= BILBY_PATCH_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.open_burrows = u32::try_from(
            self.burrows
                .iter()
                .filter(|&&c| c >= BILBY_BURROW_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_patches * 50
            + self.open_burrows * 30
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one bilby into cooling rest in
    /// its burrow mouth.
    fn start_underground(&mut self, i: usize) {
        let bilby = &mut self.population[i];
        bilby.behavior = BilbyBehavior::Underground;
        bilby.dig_ticks_left = 0;
        bilby.state_ticks =
            BILBY_UNDERGROUND_TICKS + u32::from(bilby.rank) * 12;
        bilby.rest_total = bilby.rest_total.saturating_add(1);
        self.underground_rests = self.underground_rests.saturating_add(1);
    }

    /// Food-web coupling: real hunters out
    /// on the ground (quolls stalking,
    /// devils scent-tracking, reported by
    /// the game tick with their strength)
    /// are smelled by the warren. Any
    /// hunter within its alarm radius of
    /// an out bilby pends the scatter for
    /// the next tick — the same scatter
    /// the crowding head provokes, through
    /// the same cooldown — and the count
    /// of hunters near is kept for the
    /// HUD. Nobody out (day, frost, heat)
    /// means nobody to scatter. Returns
    /// the hunters near.
    pub fn apply_predator_presence(
        &mut self,
        predators: &[(Point, u8)],
    ) -> u32 {
        self.apply_predator_presence_in_cover(predators, 0)
    }

    /// As `apply_predator_presence`, but the warren stands
    /// in flora of `cover_density` (density at its
    /// centroid): grown cover shrinks the alarm radius,
    /// and hunters the cover turned away are counted in
    /// `cover_holds` so the loop is visible in the ledger.
    pub fn apply_predator_presence_in_cover(
        &mut self,
        predators: &[(Point, u8)],
        cover_density: u8,
    ) -> u32 {
        let mut near = 0u32;
        for &(pos, strength) in predators {
            let closest = self
                .population
                .iter()
                .filter(|s| self.is_out(s))
                .map(|s| manhattan(s.pos, pos))
                .min();
            if let Some(dist) = closest {
                if bilby_predator_alarm_in_cover(
                    dist,
                    strength,
                    cover_density,
                ) {
                    near += 1;
                } else if bilby_predator_alarm(dist, strength) {
                    self.cover_holds =
                        self.cover_holds.saturating_add(1);
                }
            }
        }
        self.predator_near = near;
        if near > 0 {
            self.predator_alarm_pending = true;
        }
        near
    }

    /// One bilby tick: refresh the ground,
    /// age every stage, hop / descend /
    /// dig / grunt / burrow-dig / rest /
    /// scatter as a warren, recover the
    /// rested patches, decay the burrow.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, warren, heat, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &BilbyFields<'_>,
    ) -> Vec<BilbyEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.patches = vec![0; cells];
            self.patch_base = vec![0; cells];
            self.home_patch = vec![0; cells];
            self.burrows = vec![0; cells];
            self.pits = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = bilby_activity_permille(phase, front);
        self.cooling_rate = bilby_cooling_rate();
        self.heat_flush =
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
        // digging or grunting. Territory
        // confidence gates the payoff
        // itself, below.
        let head_dist = manhattan(head, self.centroid);
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && self.digging_count + self.grunting_count >= 3
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature,
        // depart, take a joey.
        let mut matured_now: Vec<BilbyCoat> = Vec::new();
        let mut emerged_now: Vec<BilbyCoat> = Vec::new();
        for bilby in &mut self.population {
            bilby.age = bilby.age.saturating_add(1);
            match bilby.stage {
                BilbyStage::Joey
                    if bilby.age >= BILBY_JOEY_TICKS =>
                {
                    bilby.stage = BilbyStage::Juvenile;
                    bilby.age = 0;
                    bilby.behavior = BilbyBehavior::Resting;
                    emerged_now.push(bilby.coat);
                },
                BilbyStage::Juvenile
                    if bilby.age >= BILBY_JUVENILE_TICKS =>
                {
                    bilby.stage = BilbyStage::Adult;
                    bilby.age = 0;
                    matured_now.push(bilby.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == BilbyStage::Adult
                && s.age >= BILBY_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == BilbyStage::Adult)
            .count();
        if adults_now > BILBY_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| s.stage == BilbyStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - BILBY_ADULT_CAP;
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
            // on ground the burrows_dug still make
            // believable, and only through
            // the gate.
            let witnessed = self.watching
                && self.witness_ticks >= 10
                && self.open_burrows >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.open_burrows * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = BILBY_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(BilbyEvent::Emerged {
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
            events.push(BilbyEvent::Matured {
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
            .filter(|s| s.stage == BilbyStage::Adult && !s.male)
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|s| s.stage == BilbyStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < BILBY_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == BilbyStage::Adult && !s.male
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
            self.population.push(Bilby {
                pos: mother.pos,
                coat: mother.coat,
                stage: BilbyStage::Joey,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: BilbyBehavior::Pouch,
                ..Bilby::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(BilbyEvent::Born { coat: mother.coat });
        }

        // Frost frost refuge and heat burrow mouth-flush:
        // the warren goes quiet and stays
        // quiet.
        let frost_refuge = self.activity == 0 && front == Front::Frost;
        if frost_refuge && !self.was_frost {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.frost_refuges = self.frost_refuges.saturating_add(1);
                self.frost_recovery = BILBY_FROST_RECOVERY;
                events.push(BilbyEvent::FrostRefuge { count });
            }
        }
        self.was_frost = frost_refuge;
        if self.heat_flush && !self.was_flush {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != BilbyStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.ear_flushes =
                    self.ear_flushes.saturating_add(1);
                events.push(BilbyEvent::EarFlush { count });
            }
        }
        self.was_flush = self.heat_flush;

        // The alarm: the nearest bilby out
        // decides whether everyone descents
        // higher and scatters. The bout in
        // progress is lost; stillness is the
        // whole answer, and it pays nothing.
        // A real hunter reported within
        // alarm radius (food web) provokes
        // the same scatter; the pending flag
        // is spent either way, and a hunter
        // that stays near re-pends it every
        // tick until the cooldown lets the
        // warren scatter again.
        let predator_alarm =
            std::mem::take(&mut self.predator_alarm_pending);
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        let head_alarm = nearest_out
            .is_some_and(|dist| bilby_alarm(dist, sprinting));
        if self.alarm_cooldown == 0 && (head_alarm || predator_alarm)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let s = self.population[i];
                if s.stage != BilbyStage::Joey
                    && !matches!(
                        s.behavior,
                        BilbyBehavior::FrostRefuge
                            | BilbyBehavior::Scattered
                            | BilbyBehavior::Underground
                            | BilbyBehavior::EarFlush
                    )
                {
                    count += 1;
                    // Scatter-dash: to the
                    // nearest burrow mouth —
                    // its own spiral burrow if
                    // that is closest — then
                    // vanish underground.
                    let mouth = self
                        .nearest_field(&self.burrows.clone(), s.pos, 1)
                        .filter(|&m| {
                            manhattan(m, s.pos)
                                < manhattan(s.burrow, s.pos)
                        })
                        .unwrap_or(s.burrow);
                    let bilby = &mut self.population[i];
                    bilby.pos = mouth;
                    bilby.behavior = BilbyBehavior::Scattered;
                    bilby.state_ticks = BILBY_SCATTER_TICKS
                        + u32::from(bilby.rank) * 12;
                    bilby.dig_ticks_left = 0;
                    bilby.scatter_total =
                        bilby.scatter_total.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                if predator_alarm && !head_alarm {
                    self.predator_alarms =
                        self.predator_alarms.saturating_add(1);
                }
                self.scatters = self.scatters.saturating_add(count);
                self.alarm_cooldown = BILBY_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(BilbyEvent::Alarm {
                    count,
                    predator: predator_alarm && !head_alarm,
                });
            }
        }

        let warren_out = self.activity >= 300
            && !self.heat_flush
            && self.frost_recovery == 0;
        let stepping = self.ticks.is_multiple_of(BILBY_STEP_TICKS);
        let centroid = self.centroid;
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == BilbyStage::Adult && !s.male)
            .map(|s| s.pos)
            .collect();
        let mut reemergeed_now = 0u32;
        let mut bouts_done: Vec<(BilbyCoat, u32, u8)> = Vec::new();
        let mut grunts_done: Vec<BilbyCoat> = Vec::new();
        let mut dug_out_now: Vec<BilbyCoat> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // The scatter runs first: high in
            // the warren, immobile, then a
            // reemerge and a resume. Nothing
            // interrupts it but time.
            if s.behavior == BilbyBehavior::Scattered {
                let bilby = &mut self.population[i];
                bilby.state_ticks =
                    bilby.state_ticks.saturating_sub(1);
                if bilby.state_ticks == 0 {
                    bilby.behavior = BilbyBehavior::Resting;
                    self.reemergences = self.reemergences.saturating_add(1);
                    reemergeed_now += 1;
                }
                continue;
            }
            // Joeys ride in the pouch: pouch
            // cell is the nearest mother's
            // cell, belly growing on hers.
            if s.stage == BilbyStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let bilby = &mut self.population[i];
                bilby.behavior = BilbyBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, s.pos))
                {
                    bilby.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && bilby.belly < BILBY_BELLY_MAX
                {
                    bilby.belly += 1;
                }
                continue;
            }
            if frost_refuge || self.frost_recovery > 0 {
                // Frost, or the long recovery
                // after it: huddled frost refuge.
                self.population[i].behavior =
                    BilbyBehavior::FrostRefuge;
                continue;
            }
            if self.heat_flush {
                // Heat: back to the burrow
                // mouth or shade and ear-flush
                // — long ears flushed with
                // blood dump heat instead of
                // foraging. Nobody digs now.
                let mouth = self
                    .nearest_field(&self.burrows.clone(), s.pos, 1)
                    .unwrap_or(s.burrow);
                if s.pos == mouth {
                    self.population[i].behavior =
                        BilbyBehavior::EarFlush;
                    if self.ticks.is_multiple_of(2) {
                        self.population[i].heat =
                            self.population[i]
                                .heat
                                .saturating_sub(2);
                    }
                } else {
                    self.population[i].behavior =
                        BilbyBehavior::Hopping;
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
            // most of a bilby's day.
            if s.behavior == BilbyBehavior::Underground {
                self.underground_ticks =
                    self.underground_ticks.saturating_add(1);
                let bilby = &mut self.population[i];
                if self.ticks.is_multiple_of(2) {
                    bilby.heat = bilby.heat.saturating_sub(1);
                }
                bilby.state_ticks =
                    bilby.state_ticks.saturating_sub(1);
                if bilby.state_ticks == 0 {
                    if warren_out
                        && bilby.heat <= BILBY_HEAT_COOL
                    {
                        bilby.behavior = BilbyBehavior::Resting;
                    } else {
                        // Still loaded, or still
                        // day: another stretch in
                        // the burrow mouth.
                        bilby.state_ticks = 60;
                    }
                }
                continue;
            }
            if !warren_out {
                // The day shift, or weather
                // too poor to dig in: rest it
                // off in the burrow mouth.
                self.start_underground(i);
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            // The heat economy, enforced: a
            // load too high forces rest
            // whatever the plan was.
            if s.heat >= BILBY_HEAT_FLUSH_AT {
                self.start_underground(i);
                continue;
            }
            // Digging bout in progress: pit
            // after pit dig outs the patch,
            // fills the belly, raises the
            // heat load, drops pits below.
            if s.dig_ticks_left > 0 {
                self.digging_ticks =
                    self.digging_ticks.saturating_add(1);
                self.population[i].behavior =
                    BilbyBehavior::Digging;
                let stock = self.patch_at(s.target);
                if self.ticks.is_multiple_of(BILBY_PIT_TICKS)
                    && stock > 0
                {
                    self.pits_dug = self.pits_dug.saturating_add(1);
                    let bilby = &mut self.population[i];
                    bilby.bout_pits =
                        bilby.bout_pits.saturating_add(1);
                    bilby.pit_total =
                        bilby.pit_total.saturating_add(1);
                    bilby.heat = (bilby.heat
                        + BILBY_HEAT_PER_PIT)
                        .min(BILBY_HEAT_MAX);
                    if bilby.belly < BILBY_BELLY_MAX
                        && bilby.bout_pits.is_multiple_of(3)
                    {
                        bilby.belly += 1;
                    }
                    // Every third pit takes a
                    // whole seed cluster off the
                    // patch's stock.
                    if bilby.bout_pits.is_multiple_of(3)
                        && let Some(idx) = self.index(s.target)
                    {
                        if let Some(cell) =
                            self.patches.get_mut(idx)
                        {
                            *cell = cell.saturating_sub(1);
                            if *cell == 0 {
                                self.patch_dug_outs = self
                                    .patch_dug_outs
                                    .saturating_add(1);
                                dug_out_now.push(s.coat);
                            }
                        }
                        if let Some(cell) =
                            self.pits.get_mut(idx)
                        {
                            *cell = (*cell).max(8);
                        }
                    }
                }
                let stock_left = self.patch_at(s.target);
                let bilby = &mut self.population[i];
                bilby.dig_ticks_left -= 1;
                if bilby.dig_ticks_left == 0 || stock_left == 0 {
                    bilby.dig_ticks_left = 0;
                    bilby.bout_timer =
                        420 + u32::from(bilby.rank) * 40;
                    bilby.bout_total =
                        bilby.bout_total.saturating_add(1);
                    bouts_done.push((
                        s.coat,
                        bilby.bout_pits,
                        s.bout_richness,
                    ));
                    bilby.bout_pits = 0;
                    bilby.behavior = BilbyBehavior::Resting;
                }
                continue;
            }
            // Descending in progress: up the
            // burrow mouth, then dig if the hour
            // and the timer say so.
            if s.behavior == BilbyBehavior::Descending {
                let stock = self.patch_at(s.target);
                let bilby = &mut self.population[i];
                bilby.state_ticks =
                    bilby.state_ticks.saturating_sub(1);
                if bilby.state_ticks == 0 {
                    if bilby.bout_timer == 0
                        && stock >= BILBY_PATCH_SEED_MIN
                    {
                        bilby.behavior = BilbyBehavior::Digging;
                        bilby.dig_ticks_left = BILBY_DIG_TICKS;
                        bilby.bout_pits = 0;
                        bilby.bout_richness = stock;
                        events.push(
                            BilbyEvent::DiggingStarted {
                                coat: s.coat,
                            },
                        );
                    } else {
                        bilby.behavior = BilbyBehavior::Resting;
                    }
                }
                continue;
            }
            // Grunting in progress: a sound
            // far larger than the animal.
            if s.behavior == BilbyBehavior::Grunting {
                let bilby = &mut self.population[i];
                bilby.state_ticks =
                    bilby.state_ticks.saturating_sub(1);
                if bilby.state_ticks == 0 {
                    bilby.behavior = BilbyBehavior::Resting;
                    bilby.grunt_timer =
                        700 + u32::from(bilby.rank) * 50;
                    bilby.grunt_total =
                        bilby.grunt_total.saturating_add(1);
                    self.grunts = self.grunts.saturating_add(1);
                    grunts_done.push(s.coat);
                }
                continue;
            }
            // Burrow burrow-digging in progress: chest
            // gland down the burrow mouth.
            if s.behavior == BilbyBehavior::BurrowDigging {
                let bilby = &mut self.population[i];
                bilby.state_ticks =
                    bilby.state_ticks.saturating_sub(1);
                if bilby.state_ticks == 0 {
                    bilby.behavior = BilbyBehavior::Resting;
                    bilby.burrow_timer =
                        600 + u32::from(bilby.rank) * 40;
                    if let Some(idx) = self.index(s.target)
                        && let Some(cell) =
                            self.burrows.get_mut(idx)
                    {
                        *cell = BILBY_MAX;
                    }
                    // The finished spiral is
                    // this adult's own burrow
                    // now, one turn deeper.
                    let owner = &mut self.population[i];
                    owner.burrow = s.target;
                    owner.spiral_turns =
                        owner.spiral_turns.saturating_add(1).min(9);
                    self.burrows_dug = self.burrows_dug.saturating_add(1);
                    events.push(BilbyEvent::BurrowDug {
                        coat: s.coat,
                    });
                }
                continue;
            }
            // Awake in the warren: timers run,
            // then the burrow mouth decides — burrow-dig,
            // grunt, dig, rest, or hop
            // to a better patch.
            {
                let bilby = &mut self.population[i];
                bilby.bout_timer =
                    bilby.bout_timer.saturating_sub(1);
                bilby.grunt_timer =
                    bilby.grunt_timer.saturating_sub(1);
                bilby.burrow_timer =
                    bilby.burrow_timer.saturating_sub(1);
            }
            let in_patch = s.pos == s.target
                && self.patch_at(s.target) >= BILBY_PATCH_SEED_MIN;
            if in_patch && s.behavior == BilbyBehavior::Hopping {
                // Just arrived at the burrow mouth from
                // the ground: up into the burrow mouth.
                let bilby = &mut self.population[i];
                bilby.behavior = BilbyBehavior::Descending;
                bilby.state_ticks = BILBY_DESCEND_TICKS;
                self.descents = self.descents.saturating_add(1);
                continue;
            }
            if in_patch {
                self.population[i].behavior =
                    BilbyBehavior::Resting;
                let bilby = self.population[i];
                if bilby.stage == BilbyStage::Adult
                    && bilby.burrow_timer == 0
                {
                    let k = &mut self.population[i];
                    k.behavior = BilbyBehavior::BurrowDigging;
                    k.state_ticks = BILBY_BURROW_TICKS;
                } else if bilby.stage == BilbyStage::Adult
                    && bilby.belly >= 6
                    && bilby.grunt_timer == 0
                    && matches!(
                        phase,
                        SunPhase::Dusk | SunPhase::Night
                    )
                {
                    let k = &mut self.population[i];
                    k.behavior = BilbyBehavior::Grunting;
                    k.state_ticks = BILBY_GRUNT_TICKS;
                } else if bilby.bout_timer == 0 {
                    let richness = self.patch_at(s.target);
                    let k = &mut self.population[i];
                    k.behavior = BilbyBehavior::Digging;
                    k.dig_ticks_left = BILBY_DIG_TICKS;
                    k.bout_pits = 0;
                    k.bout_richness = richness;
                    events.push(BilbyEvent::DiggingStarted {
                        coat: s.coat,
                    });
                } else if bilby.heat >= 50 {
                    // Fed, loaded, timer running:
                    // rest the heat off.
                    self.start_underground(i);
                }
                continue;
            }
            // Not in a worthwhile patch: home
            // to the patch that calls loudest
            // — a home_patch further off beats
            // a stranger underfoot — hop
            // there slowly, and descend.
            let anchored = manhattan(s.pos, centroid) <= 10;
            let chosen = if anchored {
                self.preferred_patch(s.pos)
            } else {
                None
            };
            if let Some((patch, _stock)) = chosen {
                self.population[i].target = patch;
                if s.pos == patch {
                    let bilby = &mut self.population[i];
                    bilby.behavior = BilbyBehavior::Descending;
                    bilby.state_ticks = BILBY_DESCEND_TICKS;
                    self.descents = self.descents.saturating_add(1);
                } else {
                    self.population[i].behavior =
                        BilbyBehavior::Hopping;
                    if stepping {
                        let next = self.step_toward(s.pos, patch);
                        self.population[i].pos = next;
                    }
                }
            } else if stepping && manhattan(s.pos, centroid) > 2 {
                self.population[i].behavior =
                    BilbyBehavior::Hopping;
                let next = self.step_toward(s.pos, centroid);
                self.population[i].pos = next;
            } else {
                self.population[i].behavior =
                    BilbyBehavior::Resting;
            }
        }
        if reemergeed_now > 0 {
            events.push(BilbyEvent::Reemerged {
                count: reemergeed_now,
            });
        }
        for coat in dug_out_now {
            events.push(BilbyEvent::PatchDugOut { coat });
        }
        // Mothers carrying joeys pay for the
        // pouch out of their own belly, and
        // every belly slowly empties.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == BilbyStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == BilbyStage::Adult && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                mother.belly = mother.belly.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(180) {
            for bilby in &mut self.population {
                if bilby.stage == BilbyStage::Adult {
                    bilby.belly = bilby.belly.saturating_sub(1);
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
        self.descending_count = 0;
        self.digging_count = 0;
        self.grunting_count = 0;
        self.burrow_digging_count = 0;
        self.underground_count = 0;
        self.scattered_count = 0;
        self.ear_flush_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        let mut heat_sum = 0u32;
        self.max_heat = 0;
        for s in &self.population {
            match s.stage {
                BilbyStage::Joey => self.joeys += 1,
                BilbyStage::Juvenile => self.juveniles += 1,
                BilbyStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                    heat_sum += s.heat;
                    self.max_heat = self.max_heat.max(s.heat);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                BilbyBehavior::Hopping => {
                    self.hopping_count += 1;
                    self.foraging_count += 1;
                },
                BilbyBehavior::Descending => {
                    self.descending_count += 1;
                    self.foraging_count += 1;
                },
                BilbyBehavior::BurrowDigging => {
                    self.burrow_digging_count += 1;
                    self.foraging_count += 1;
                },
                BilbyBehavior::Digging => {
                    self.digging_count += 1;
                },
                BilbyBehavior::Grunting => {
                    self.grunting_count += 1;
                },
                BilbyBehavior::Underground => {
                    self.underground_count += 1;
                },
                BilbyBehavior::Scattered => {
                    self.scattered_count += 1;
                    self.alarmed_count += 1;
                },
                BilbyBehavior::EarFlush => {
                    self.ear_flush_count += 1;
                },
                BilbyBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                BilbyBehavior::Resting
                | BilbyBehavior::FrostRefuge => {},
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_heat =
            heat_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_digging =
            self.peak_digging.max(self.digging_count);
        self.peak_grunting =
            self.peak_grunting.max(self.grunting_count);
        self.peak_underground =
            self.peak_underground.max(self.underground_count);
        self.peak_scattered = self.peak_scattered.max(self.scattered_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Bouts complete: the patch is poorer,
        // the heat load higher, and the
        // witness payoff if it was earned —
        // scaled by those out, the fresh
        // burrow mouths, the pouch joeys, and
        // the dusk/night bonus.
        for (coat, pits, richness) in bouts_done {
            self.dig_bouts = self.dig_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= BILBY_WITNESS_TICKS
                && self.confidence >= BILBY_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let phase_bonus = match phase {
                    SunPhase::Night => 10,
                    SunPhase::Dusk => 6,
                    SunPhase::Dawn => 3,
                    SunPhase::Day => 0,
                };
                let points = BILBY_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + u32::from(richness) * 2
                    + pits / 2
                    + self.open_burrows * 2
                    + self.pouch_count * 2
                    + phase_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = BILBY_PAID_COOLDOWN;
                events.push(BilbyEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    pits,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(BilbyEvent::BoutDone {
                    coat,
                    pits,
                    richness,
                });
            }
        }

        // Grunts complete: a witnessed
        // grunt pays like a bout — never
        // for the crowding that froze the
        // warren, only for the patience
        // beside it.
        for coat in grunts_done {
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= BILBY_WITNESS_TICKS
                && self.confidence >= BILBY_CONFIDENCE_MIN
                && self.paid_gate == 0;
            let points = if paid {
                let phase_bonus = match phase {
                    SunPhase::Night => 10,
                    SunPhase::Dusk => 6,
                    SunPhase::Dawn => 3,
                    SunPhase::Day => 0,
                };
                let pts = BILBY_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.open_burrows * 2
                    + self.pouch_count * 2
                    + phase_bonus;
                self.witnessed_grunts =
                    self.witnessed_grunts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = BILBY_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(BilbyEvent::Grunted {
                coat,
                witnessed: paid,
                points,
            });
        }

        // Gathering: the warren out together
        // and cohesive over its dune patches.
        if self.out_count >= BILBY_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = BILBY_GATHERING_COOLDOWN;
            events.push(BilbyEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: rested patches recover toward
        // their ceiling — a patch being fed
        // on is not rested — burrow mouths
        // decay, seed pits fades slowly.
        if self.ticks.is_multiple_of(60) {
            let fed_on: Vec<Point> = self
                .population
                .iter()
                .filter(|s| {
                    s.behavior == BilbyBehavior::Digging
                })
                .map(|s| s.target)
                .collect();
            for idx in 0..self.patches.len() {
                // Soil turnover: conical pits
                // aerate a rested patch, so it
                // sprouts richer than it was —
                // the ceiling itself rises
                // while turned soil lasts.
                if self.pits.get(idx).copied().unwrap_or(0)
                    >= BILBY_PIT_MIN
                    && !fed_on.contains(&self.point_of(idx))
                    && let Some(base) =
                        self.patch_base.get_mut(idx)
                    && *base > 0
                    && *base < BILBY_MAX
                {
                    *base += 1;
                }
                let base =
                    self.patch_base.get(idx).copied().unwrap_or(0);
                if base == 0
                    || self.patches[idx] >= base
                    || fed_on.contains(&self.point_of(idx))
                    || self.habitat.get(idx).copied().unwrap_or(0)
                        < 4
                {
                    continue;
                }
                self.patches[idx] += 1;
            }
        }
        if self.ticks.is_multiple_of(180) {
            for cell in &mut self.burrows {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.pits {
                *cell = cell.saturating_sub(1);
            }
        }
        self.refresh_confidence();
        self.patch_cells = u32::try_from(
            self.patches
                .iter()
                .filter(|&&c| c >= BILBY_PATCH_SEED_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.home_patches = u32::try_from(
            self.home_patch.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.burrow_cells = u32::try_from(
            self.burrows
                .iter()
                .filter(|&&c| c >= BILBY_BURROW_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.pit_cells = u32::try_from(
            self.pits
                .iter()
                .filter(|&&c| c >= BILBY_PIT_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over the seed pits.
        self.head_pit = self.pit_at(head);
        if self.head_pit >= BILBY_PIT_MIN {
            self.head_pit_ticks =
                self.head_pit_ticks.saturating_add(1);
            if !self.was_on_pit {
                events.push(BilbyEvent::PitHit {
                    strength: self.head_pit,
                });
            }
            self.was_on_pit = true;
        } else {
            self.was_on_pit = false;
        }
        events
    }
}

impl BilbyEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "frost refuge underground, huddled";
        }
        if self.frost_recovery > 0 && self.activity <= 150 {
            return "frost refuge recovery";
        }
        if self.heat_flush {
            return "ear-flushing at the burrow mouths";
        }
        if self.scattered_count > 0 {
            return "scattered underground, vanished";
        }
        if self.watching && self.grunting_count > 0 {
            return "grunting under your witness";
        }
        if self.watching && self.digging_count > 0 {
            return "digging under your witness";
        }
        if self.grunting_count > 0 {
            return "soft-grunting in the dark";
        }
        if self.digging_count > 0 {
            return "digging out the dune seeds";
        }
        if self.activity < 300 {
            return "underground for the day";
        }
        if self.underground_count > 0
            && self.underground_count >= self.out_count
        {
            return "underground off the heat";
        }
        if self.out_count >= BILBY_GATHERING_MIN {
            return "warren out over its dune patches";
        }
        if self.out_count > 0 {
            return "hopping burrow mouth to burrow mouth";
        }
        "waiting for dark"
    }

    /// Board glyph at a cell: scattered (`✦`)
    /// over grunting (`♪`) over digging
    /// (`⚒`) over burrow-digging (`✿`) over
    /// underground (`☾`) over ear-flushing
    /// (`♨`) over descending (`↟`) over adult
    /// (`♝`) over young-at-foot (`♟`) over
    /// joey (`▪`) over home patch (`♥`)
    /// over rich patch (`♠`) over patch (`♤`)
    /// over fresh burrow (`✿`) over seed
    /// pits (`◌`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.behavior {
                BilbyBehavior::Scattered => '✦',
                BilbyBehavior::Grunting => '♪',
                BilbyBehavior::Digging => '⚒',
                BilbyBehavior::BurrowDigging => '✿',
                BilbyBehavior::Underground => '☾',
                BilbyBehavior::EarFlush => '♨',
                BilbyBehavior::Descending => '↟',
                _ => match s.stage {
                    BilbyStage::Adult => '♝',
                    BilbyStage::Juvenile => '♟',
                    BilbyStage::Joey => '▪',
                },
            });
        }
        let stock = self.patch_at(point);
        if stock >= BILBY_PATCH_SEED_MIN && self.is_home_patch(point)
        {
            return Some('♥');
        }
        if stock >= BILBY_PATCH_RICH {
            return Some('♠');
        }
        if stock >= BILBY_PATCH_SEED_MIN {
            return Some('♤');
        }
        if self.burrow_at(point) >= BILBY_BURROW_OPEN {
            return Some('✿');
        }
        if self.pit_at(point) >= BILBY_PIT_MIN {
            return Some('◌');
        }
        None
    }

    /// The colour a bilby actually shows:
    /// paler underground or scattered, deeper at
    /// the seeds.
    const fn shown_color(bilby: &Bilby) -> (u8, u8, u8) {
        let (r, g, b) = bilby.coat.color();
        match bilby.behavior {
            BilbyBehavior::Underground | BilbyBehavior::Scattered => (
                r.saturating_add(35),
                g.saturating_add(38),
                b.saturating_add(48),
            ),
            BilbyBehavior::Digging
            | BilbyBehavior::Grunting
            | BilbyBehavior::BurrowDigging => (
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
        if self.patch_at(point) >= BILBY_PATCH_SEED_MIN {
            return Some(if self.is_home_patch(point) {
                (215, 150, 75)
            } else {
                (195, 165, 95)
            });
        }
        if self.burrow_at(point) >= BILBY_BURROW_OPEN {
            return Some((150, 110, 70));
        }
        if self.pit_at(point) >= BILBY_PIT_MIN {
            return Some((175, 160, 110));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a bilby, dune green over patches
    /// (deeper for home patches), burrow
    /// brown, pits straw. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if matches!(
                s.behavior,
                BilbyBehavior::Scattered
                    | BilbyBehavior::Grunting
                    | BilbyBehavior::Digging
            ) {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                BilbyStage::Adult => 0.42,
                BilbyStage::Juvenile => 0.32,
                BilbyStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let stock = self.patch_at(point);
        if stock >= 2 {
            let color = if self.is_home_patch(point) {
                (215, 150, 75)
            } else {
                (195, 165, 95)
            };
            return Some((
                color,
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let burrow = self.burrow_at(point);
        if burrow >= 3 {
            return Some((
                (150, 110, 70),
                f32::from(burrow).mul_add(0.03, 0.04),
            ));
        }
        let pits = self.pit_at(point);
        if pits >= 3 {
            return Some((
                (175, 160, 110),
                f32::from(pits).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "bilby {} · {} adult · {} out · {} digging · {} grunting · {} burrow-digging · {} underground · {} scattered · {} ear-flushing · {} young-at-foot · {} joey ({} in pouch) · {} rich patch(s) ({} home) · {} open burrow(s) · heat {} (cooling {}/100t) · confidence {} · cohesion {} · hunters near {} [F22]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.digging_count,
            self.grunting_count,
            self.burrow_digging_count,
            self.underground_count,
            self.scattered_count,
            self.ear_flush_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.rich_patches,
            self.home_patches,
            self.open_burrows,
            self.mean_heat,
            self.cooling_rate,
            self.confidence,
            self.cohesion,
            self.predator_near,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts + self.witnessed_grunts >= 2
            && self.gatherings >= 1
        {
            "Bilby Keeper"
        } else if self.witnessed_grunts >= 1
            || self.witnessed_bouts >= 2
        {
            "Grunt Witness"
        } else if self.witnessed_bouts >= 1
            || self.witnessed_emergences >= 1
        {
            "Joey Watcher"
        } else if self.gatherings >= 1 || self.dig_bouts >= 3 {
            "Burrow Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Pit Spotter"
        } else {
            "Dune Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "bilby: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} descend(s), {} digging bout(s) ({} witnessed +{} pts), {} pit(s), {} patch digging out(s), {} grunt(s) ({} witnessed), {} burrow mouth(s), {} cooling rest(s), {} alarm(s) ({} hunter-provoked, {} scatter(s), {} reemerge(s)), {} foraging tick(s), {} digging tick(s), {} underground tick(s), {} pouch tick(s), {} ear flush(s), {} frost refuge(s), {} pits tick(s) under head, peak {} adult / {} out / {} digging / {} grunting / {} underground / {} scattered, peak cohesion {}, peak confidence {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.descents,
            self.dig_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.pits_dug,
            self.patch_dug_outs,
            self.grunts,
            self.witnessed_grunts,
            self.burrows_dug,
            self.underground_rests,
            self.alarms,
            self.predator_alarms,
            self.scatters,
            self.reemergences,
            self.foraging_ticks,
            self.digging_ticks,
            self.underground_ticks,
            self.pouch_ticks,
            self.ear_flushes,
            self.frost_refuges,
            self.head_pit_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_digging,
            self.peak_grunting,
            self.peak_underground,
            self.peak_scattered,
            self.peak_cohesion,
            self.peak_confidence,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size
    /// the bilby fields if they are stale.
    pub fn ensure_bilby(&mut self) {
        self.ensure_koala();
        self.bilby
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the bilby marks (F22), with
    /// audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_bilby_view(&mut self) -> bool {
        self.ensure_bilby();
        let view = self.bilby.toggle_view();
        self.emit_audio(AudioEvent::Bilby {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Bilby,
            if view {
                format!(
                    "Bilby view on: {}, {} adult(s) ({} out, {} digging, {} grunting, {} burrow-digging, {} underground, {} scattered, {} ear-flushing), {} young-at-foot, {} joey(s) ({} in pouch), {} rich patch(s) ({} home), {} open burrow(s), mean heat {} cooling at {}/100t, confidence {}, cohesion {}; witness a digging bout or a grunt from three to seven cells off and it pays, crowding the warren scatters everyone underground and pays nothing",
                    self.bilby.display_state(),
                    self.bilby.adults,
                    self.bilby.out_count,
                    self.bilby.digging_count,
                    self.bilby.grunting_count,
                    self.bilby.burrow_digging_count,
                    self.bilby.underground_count,
                    self.bilby.scattered_count,
                    self.bilby.ear_flush_count,
                    self.bilby.juveniles,
                    self.bilby.joeys,
                    self.bilby.pouch_count,
                    self.bilby.rich_patches,
                    self.bilby.home_patches,
                    self.bilby.open_burrows,
                    self.bilby.mean_heat,
                    self.bilby.cooling_rate,
                    self.bilby.confidence,
                    self.bilby.cohesion,
                )
            } else {
                "Bilby view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Bilby: warren burrows_dug {} (F22 toggles; the warren homes to its home_patch dune patches, digs at dusk, and underground rests the heat off — witness the digging or the grunting from three to seven cells off, never crowd the warren).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Bilby tick (see `bilby.rs`): the
    /// warren over the final flora and
    /// water. Runs after echidna, before
    /// the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every bilby event narrated"
    )]
    pub fn update_bilby(&mut self) {
        if self.state != GameState::Playing
            || !BilbyEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_bilby();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = BilbyFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.bilby.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Soft seed pits under the head is
        // easy going: stamina back.
        if self.bilby.head_pit >= BILBY_PIT_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                BilbyEvent::Matured {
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
                            format!("bilby +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the warren",
                                coat.name()
                            )
                        },
                    );
                },
                BilbyEvent::Emerged {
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
                            format!("bilby EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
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
                BilbyEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "bilby WARREN OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "{out_count} bilbies are out together over their dune patches, cohesion {cohesion}"
                        ),
                    );
                },
                BilbyEvent::DiggingStarted { coat } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 4,
                        detail: coat.grunt_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "A {} settled into a dune patch to dig; witness the bout from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                BilbyEvent::BoutWitnessed {
                    coat,
                    out_count,
                    pits,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("bilby BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "You witnessed the {} dig out a dune patch of richness {richness} in {pits} pit(s) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                BilbyEvent::BoutDone {
                    coat,
                    pits,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 4,
                        detail: coat.grunt_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "The {} finished a digging bout, {pits} pit(s) into a patch of richness {richness}; the heat load says rest soon",
                            coat.name()
                        ),
                    );
                },
                BilbyEvent::PatchDugOut { coat } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "A dune patch dug out to nothing under the {}; it recovers while rested",
                            coat.name()
                        ),
                    );
                },
                BilbyEvent::Grunted {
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
                            format!("bilby GRUNT +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 0,
                        detail: coat.grunt_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        if witnessed {
                            format!(
                                "The {} grunted under your witness and it paid, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} grunted across the warren, far larger than the animal making it",
                                coat.name()
                            )
                        },
                    );
                },
                BilbyEvent::BurrowDug { coat } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 4,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "A {} rubbed his spiral burrow down a burrow mouth; the fresh burrow-dig raises the warren's confidence",
                            coat.name()
                        ),
                    );
                },
                BilbyEvent::Alarm { count, predator } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        if predator {
                            "hunter! bilby scatter".to_string()
                        } else {
                            "bilby FREEZE".to_string()
                        },
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        if predator {
                            format!(
                                "{count} bilby(s) smelled a hunter close — a quoll or devil out on the ground — and scatter-dashed to their burrow mouths; the warren stays vanished until the night is safe, and the hunters count fewer prey out for it"
                            )
                        } else {
                            format!(
                                "{count} bilby(s) descended higher and froze in the warren; crowding pays nothing — witness the digging from three to seven cells off"
                            )
                        },
                    );
                },
                BilbyEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "{count} bilby(s) reemergeed and resumed as if nothing happened"
                        ),
                    );
                },
                BilbyEvent::PitHit { strength } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        "You crossed soft bilby seed pits; the fallen seeds are easy going"
                            .to_string(),
                    );
                },
                BilbyEvent::EarFlush { count } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "{count} bilby(s) settled against cool burrow mouths against the heat"
                        ),
                    );
                },
                BilbyEvent::FrostRefuge { count } => {
                    self.emit_audio(AudioEvent::Bilby {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bilby,
                        format!(
                            "{count} bilby(s) sank into frost refuge underground, huddled; recovery is long"
                        ),
                    );
                },
                BilbyEvent::Born { .. } => {},
            }
        }
    }
}
