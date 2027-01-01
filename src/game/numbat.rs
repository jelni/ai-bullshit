//! Numbat Engine: the striped day finally
//! digs into the termite mound.
//!
//! Playtest evidence (2027-01-01, headless):
//! the night engines hold together — a devil
//! screeching over its carcass, a sugar glider
//! gliding its sap trees — but `numbat`
//! appeared nowhere in src, tests, benches,
//! examples, README, or index.html, and
//! nothing lived the way a numbat lives.
//! Nothing followed the sun because its food
//! does; nothing dug a termite mound open
//! with its foreclaws and licked the gallery
//! clean with a ribbon tongue; nothing
//! basked the frost off its stripes at dawn
//! or dashed for a hollow log at a shadow.
//!
//! The Numbat Engine puts the drove in:
//!
//! * **Termites keep the hours, and the
//!   numbat keeps the termites'.** Mound sites
//!   (`▲`, `⬢` rich and active, `△` breached
//!   open) grow where the ground is dry and
//!   open; termite activity near the surface
//!   rises with the warm part of the day and
//!   falls away at night, in frost, and when
//!   midday heat drives the colony deep. A
//!   numbat scent-and-listen-tracks (`➤`) to
//!   the loudest mound — stock, surface
//!   activity, and distance weighed together,
//!   an active mound further off out-calling
//!   a rich but quiet one underfoot. A fed-on
//!   mound is hollowed out, reseals itself
//!   (the colony repairs the breach), and
//!   regrows its stock; a sealed mound left
//!   alone grows richer.
//! * **Dig first, then the tongue.** At a
//!   sealed mound the numbat digs (`⚒`) with
//!   its foreclaws until the breach opens,
//!   then rapid tongue-lick bouts (`ϟ`)
//!   empty the gallery, belly filling and
//!   surplus banking as fat. One feeder per
//!   mound, enforced: everyone else waits at
//!   spacing (`◎`), two cells off, sniffing
//!   and ear-flicking (`≋`) for the gallery
//!   to clear; a bigger hungry numbat makes
//!   the feeder yield. Diurnal: day is the
//!   peak, dawn and dusk the shoulders, the
//!   night spent sheltered in hollow logs
//!   (`═`, `╬` a home log), vanished from
//!   the renderers.
//! * **Sun is a resource, twice over.** A
//!   cold morning is spent basking (`☀`) in
//!   a sun patch, stripes to the light,
//!   warming up before any foraging — a cold
//!   numbat cannot forage at all, and frost
//!   stretches the bask out in a long
//!   recovery. Midday heat does the opposite:
//!   shade retreat under the logs (`☼`)
//!   until the heat load sheds.
//! * **Witness the licking.** Watch a lick
//!   bout finish from three to seven cells
//!   off, not sprinting, and it pays, scaled
//!   by those out, those digging, waiting and
//!   listening, mound richness, clinging
//!   joeys, and a day bonus —
//!   confidence-gated (≥200), one paid
//!   witnessing per 900 ticks. Sprint within
//!   five cells, or crowd within two, and the
//!   drove dashes (`»`) for the nearest
//!   hollow logs and vanishes inside,
//!   clinging joeys hiding with their
//!   mothers; crowding pays nothing, ever.
//!   Five striped coats, chestnut to a white
//!   rump stripe; joeys cling (numbats have
//!   no pouch) and inherit stripe pattern
//!   and rank; ranks run Log Stranger to
//!   Termite Keeper; gatherings of five-plus
//!   out together at a rich mound cluster,
//!   cohesive, are announced. `F25` toggles
//!   the marks (every letter, symbol, and
//!   F1–F24 are taken).
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same day always
//! raises the same drove, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most numbats (all stages) alive.
pub const NUMBAT_POPULATION_CAP: usize = 24;
/// Most adults kept before the lowest ranks
/// disperse.
pub const NUMBAT_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the clinging.
pub const NUMBAT_JOEY_TICKS: u32 = 1_200;
/// Ticks young-at-foot before maturing.
pub const NUMBAT_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const NUMBAT_ADULT_TICKS: u32 = 6_000;
/// Ticks between movement steps while
/// scent-tracking or homing to a log.
pub const NUMBAT_STEP_TICKS: u64 = 8;
/// Ticks one jaw-lick bout runs.
pub const NUMBAT_LICK_TICKS: u32 = 64;
/// Ticks between licks inside a bout.
pub const NUMBAT_LICK_STEP_TICKS: u64 = 4;
/// Ticks a subordinate circles and listens
/// before testing the hierarchy again.
pub const NUMBAT_WAIT_TICKS: u32 = 60;
/// Ticks between listen bursts (ear-flick or
/// sniff) while waiting at a mound.
pub const NUMBAT_LISTEN_TICKS: u32 = 90;
/// Ticks sheltering before re-testing the hour.
pub const NUMBAT_SHELTER_TICKS: u32 = 160;
/// Ticks dashing/hiding after an alarm.
pub const NUMBAT_DASH_TICKS: u32 = 150;
/// Witness ticks needed before a bout pays.
pub const NUMBAT_WITNESS_TICKS: u32 = 20;
/// Out together at or above this, cohesive,
/// is a gathering.
pub const NUMBAT_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const NUMBAT_GATHERING_COOLDOWN: u32 = 900;
/// Ticks between alarms.
pub const NUMBAT_ALARM_COOLDOWN: u32 = 320;
/// Scent strength that reads as a plume.
pub const NUMBAT_SCENT_MIN: u8 = 3;
/// Field strength ceiling.
pub const NUMBAT_MAX: u8 = 9;
/// Mound stock worth travelling for.
pub const NUMBAT_MOUND_MIN: u8 = 2;
/// Mound stock that reads rich.
pub const NUMBAT_MOUND_RICH: u8 = 5;
/// Termite activity at which a mound calls loudest.
pub const NUMBAT_ACTIVE_AT: u8 = 6;
/// Most mound sites on the ground at once.
pub const NUMBAT_MOUND_CAP: u32 = 8;
/// Most home logs seeded with the founders.
pub const NUMBAT_HOME_LOG_CAP: u32 = 3;
/// Den strength that reads as an open log.
pub const NUMBAT_LOG_OPEN: u8 = 5;
/// Base points for a witnessed lick bout.
pub const NUMBAT_BOUT_POINTS: u32 = 14;
/// Anti-farm gate: one paid witnessing per
/// this many ticks.
pub const NUMBAT_PAID_COOLDOWN: u32 = 900;
/// Frost bask recovery, outlasting the front.
pub const NUMBAT_BASK_RECOVERY: u32 = 540;
/// Breeding season length in ticks.
pub const NUMBAT_BREEDING_TICKS: u64 = 1_800;
/// Belly ceiling.
pub const NUMBAT_BELLY_MAX: u8 = 9;
/// Confidence needed for a bout to pay.
pub const NUMBAT_CONFIDENCE_MIN: u32 = 200;
/// Heat load ceiling.
pub const NUMBAT_HEAT_MAX: u32 = 100;
/// Heat at which a numbat quits for log shade.
pub const NUMBAT_HEAT_FLUSH_AT: u32 = 70;
/// Heat at or below which shade rest ends.
pub const NUMBAT_HEAT_COOL: u32 = 20;
/// Heat gained per lick.
pub const NUMBAT_HEAT_PER_LICK: u32 = 2;
/// Fat reserve ceiling.
pub const NUMBAT_FAT_MAX: u8 = 9;
/// Ticks between a new mound appearing.
pub const NUMBAT_MOUND_EVERY: u64 = 900;
/// Ticks between surfacing steps.
pub const NUMBAT_ACTIVITY_EVERY: u64 = 30;
/// Ticks between rot steps on an uneaten,
/// fully activity mound.
pub const NUMBAT_REGROW_EVERY: u64 = 240;
/// Ticks digging a sealed mound open with
/// the foreclaws before the tongue can work.
pub const NUMBAT_DIG_TICKS: u32 = 48;
/// Breach openness that reads as dug open:
/// licking needs at least this.
pub const NUMBAT_BREACH_OPEN: u8 = 5;
/// Ticks between breach reseal steps on a
/// mound nobody is working: the colony
/// repairs its wall.
pub const NUMBAT_RESEAL_EVERY: u64 = 180;
/// Body warmth ceiling.
pub const NUMBAT_WARMTH_MAX: u32 = 100;
/// Warmth below which a numbat cannot
/// forage and must bask first.
pub const NUMBAT_WARMTH_MIN: u32 = 40;
/// Warmth a bask must reach before foraging
/// resumes (hysteresis, so dawn does not
/// flicker).
pub const NUMBAT_WARMTH_READY: u32 = 62;
/// Termite surface activity worth travelling
/// for: below this the colony is deep and
/// the mound is quiet.
pub const NUMBAT_ACTIVITY_MIN: u8 = 3;

/// Coat: black, with white chest-blaze
/// variants — the numbat's one concession to
/// decoration.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum NumbatCoat {
    #[default]
    ChestnutStripe,
    RussetStripe,
    PaleStripe,
    DarkStripe,
    WhiteRumpStripe,
}

impl NumbatCoat {
    pub const ALL: [Self; 5] = [
        Self::ChestnutStripe,
        Self::RussetStripe,
        Self::PaleStripe,
        Self::DarkStripe,
        Self::WhiteRumpStripe,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ChestnutStripe => "chestnut-striped numbat",
            Self::RussetStripe => {
                "russet numbat with white rump stripes"
            },
            Self::PaleStripe => {
                "pale-striped numbat"
            },
            Self::DarkStripe => "dark-striped numbat",
            Self::WhiteRumpStripe => {
                "numbat with a broad white rump stripe"
            },
        }
    }

    /// Coat colour (r, g, b): blacks through
    /// to the pale blaze that shows at night.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::ChestnutStripe => (150, 92, 52),
            Self::RussetStripe => (176, 108, 58),
            Self::PaleStripe => (198, 150, 96),
            Self::DarkStripe => (110, 72, 46),
            Self::WhiteRumpStripe => (232, 214, 180),
        }
    }

    /// Chuff pitch as a MIDI-ish note: the
    /// broad blaze sniffs highest.
    #[must_use]
    pub const fn chuff_note(self) -> u8 {
        match self {
            Self::ChestnutStripe => 64,
            Self::RussetStripe => 67,
            Self::PaleStripe => 70,
            Self::DarkStripe => 61,
            Self::WhiteRumpStripe => 74,
        }
    }

    /// Points one witnessed bout by this coat
    /// earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::ChestnutStripe => 8,
            Self::RussetStripe => 11,
            Self::PaleStripe => 13,
            Self::DarkStripe => 15,
            Self::WhiteRumpStripe => 26,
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
            0 => Self::WhiteRumpStripe,
            1..=3 => Self::DarkStripe,
            4..=7 => Self::PaleStripe,
            8..=12 => Self::RussetStripe,
            _ => Self::ChestnutStripe,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum NumbatStage {
    /// In the clinging: the joey.
    #[default]
    Joey,
    /// Young at foot, shadowing mother.
    Juvenile,
    Adult,
}

impl NumbatStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "clinging joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "numbat",
        }
    }
}

/// What one numbat is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum NumbatBehavior {
    #[default]
    Resting,
    /// Nose down, ears up, following scent
    /// and sound toward a mound (or homing to
    /// a hollow log).
    Tracking,
    /// Foreclaws at a sealed mound, digging
    /// the breach open.
    Digging,
    /// The dominant at the mound, jaw-lick
    /// bout under way, breach and all.
    Licking,
    /// Subordinate at the mound: waiting,
    /// waiting for the hierarchy to clear.
    Waiting,
    /// Sniffing and ear-flicking at the mound:
    /// teeth shown, turn demanded.
    Listening,
    /// Day sheltering: asleep in the log,
    /// vanished from the renderers.
    Sheltering,
    /// Den-shade rest against a heatwave.
    ShadeResting,
    /// Alarmed: dashing for the logs.
    Dashing,
    /// Frost bask, outlasting the front.
    Basking,
    /// In the clinging.
    Clinging,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Numbat {
    pub pos: Point,
    pub coat: NumbatCoat,
    pub stage: NumbatStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// females carry the joeys.
    pub male: bool,
    /// Drove rank, higher feeds first: joeys
    /// inherit their mother's.
    pub rank: u8,
    /// Body size: the hierarchy's tie-break
    /// after rank.
    pub size: u8,
    pub behavior: NumbatBehavior,
    /// Belly load: licks fill it, the
    /// clinging, sheltering, and the hours drain it.
    pub belly: u8,
    /// Heat load from licking: licks raise
    /// it, shade and sheltering lower it.
    pub heat: u32,
    /// Mound this numbat is tracking, licking
    /// at, or waiting (or its log).
    pub target: Point,
    /// Ticks left in a lick bout.
    pub lick_ticks_left: u32,
    /// Ticks left digging a breach open.
    pub dig_ticks_left: u32,
    /// Body warmth: the night and frost drain
    /// it, basking and the day refill it; too
    /// cold to forage below the minimum.
    pub warmth: u32,
    /// Sheltering because of an alarm dash
    /// (not the night): stays hidden until
    /// the hide runs out.
    pub hiding: bool,
    /// Licks spent in the current bout.
    pub bout_licks: u32,
    /// Mound stock when the bout began: its
    /// richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this numbat next feeds.
    pub bout_timer: u32,
    /// Ticks left waiting / sheltering /
    /// dashing, by state.
    pub state_ticks: u32,
    /// Ticks until the next listen burst.
    pub listen_timer: u32,
    /// Whether the next listen is a sniff
    /// (else the ear-flick).
    pub sniff_next: bool,
    /// Lifetime dashes into the logs.
    pub dash_total: u32,
    /// Lifetime licks.
    pub lick_total: u32,
    /// Lifetime digs that opened a breach.
    pub dig_total: u32,
    /// Lifetime basking sessions.
    pub bask_total: u32,
    /// Lifetime completed lick bouts.
    pub bout_total: u32,
    /// Lifetime listens at a mound.
    pub listen_total: u32,
    /// Lifetime sheltering rests.
    pub rest_total: u32,
    /// Den cell of this numbat's own log:
    /// refuge, shade, day bed, and the
    /// dash destination.
    pub log: Point,
    /// Depth dug into that log.
    pub log_depth: u8,
    /// Fat reserve: surplus mound banked,
    /// burned riding out a low belly.
    pub fat_reserve: u8,
}

impl Default for Numbat {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: NumbatCoat::default(),
            stage: NumbatStage::default(),
            age: 0,
            male: false,
            rank: 5,
            size: 5,
            behavior: NumbatBehavior::default(),
            belly: 5,
            heat: 15,
            target: Point::default(),
            lick_ticks_left: 0,
            dig_ticks_left: 0,
            warmth: 70,
            hiding: false,
            bout_licks: 0,
            bout_richness: 0,
            bout_timer: 120,
            state_ticks: 0,
            listen_timer: NUMBAT_LISTEN_TICKS,
            sniff_next: true,
            dash_total: 0,
            lick_total: 0,
            dig_total: 0,
            bask_total: 0,
            bout_total: 0,
            listen_total: 0,
            rest_total: 0,
            log: Point::default(),
            log_depth: 0,
            fat_reserve: 3,
        }
    }
}

/// Landscape snapshots one numbat tick reads.
#[derive(Clone, Copy)]
pub struct NumbatFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl NumbatFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Den-ground strength of one cell.
///
/// Firm ground under some cover is home:
/// logs hold, mounds lie undisturbed, and
/// the drove keeps its addresses. Standing
/// water drowns a log and flame is nothing
/// to a numbat.
#[must_use]
pub fn numbat_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    // Dry, open woodland: some cover to dash
    // between, ground dry enough for mounds
    // and hollow logs, no standing water.
    let score = 3 + i32::from(density) / 3
        - i32::from(moisture) / 2
        - i32::from(depth);
    u8::try_from(score.clamp(0, i32::from(NUMBAT_MAX)))
        .unwrap_or(NUMBAT_MAX)
}

/// How readily the drove is out, permille.
///
/// Numbats are diurnal, following the
/// termites: day is the peak, dawn and dusk
/// the shoulders, night sheltered in logs.
/// Heatwave thins them toward log shade;
/// frost sends them basking instead.
#[must_use]
pub const fn numbat_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 950,
        Front::LeafFall | Front::Fog => 900,
        Front::Rain => 700,
        Front::Heatwave => 320,
        Front::Gale => 450,
        Front::Storm => 300,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    // Diurnal, following the termites: day is
    // the peak, dawn and dusk the shoulders,
    // the night sheltered in hollow logs.
    let phase_share = match phase {
        SunPhase::Day => 1_000,
        SunPhase::Dawn => 650,
        SunPhase::Dusk => 400,
        SunPhase::Night => 40,
    };
    front_share * phase_share / 1_000
}

/// How strongly one mound calls.
///
/// Surface activity first, stock second — an
/// active mound is the loud one — distance
/// last. An active mound further off
/// out-calls a rich but quiet one underfoot,
/// which is the whole point of a nose.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock and activity are u8s and dist is clamped"
)]
pub const fn numbat_mound_call(
    stock: u8,
    activity: u8,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 8 + (activity as i32) * 10 - (clamped as i32) * 2
}

/// Cooling rate while in log shade, in heat
/// shed per hundred ticks.
#[must_use]
pub const fn numbat_cooling_rate() -> u32 {
    55
}

/// Whether the head provokes the dash.
///
/// Sprinting past within five cells or
/// creeping within two reads as a threat:
/// the whole drove dashes into its logs and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can witness
/// the licking.
#[must_use]
pub const fn numbat_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Termite surface activity a mound tends
/// toward under this sky, 0..=9.
///
/// The colony works near the surface in the
/// warm part of the day, retreats deep at
/// night and in frost, and — the numbat's
/// midday problem — retreats deep again when
/// heat drives it down. This one number is
/// why the numbat is diurnal.
#[must_use]
pub const fn numbat_termite_target(
    phase: SunPhase,
    front: Front,
) -> u8 {
    let base = match phase {
        SunPhase::Day => 8,
        SunPhase::Dawn => 5,
        SunPhase::Dusk => 4,
        SunPhase::Night => 1,
    };
    match front {
        Front::Frost | Front::Snowfall => 1,
        Front::Storm => 2,
        Front::Heatwave => {
            if matches!(phase, SunPhase::Day) {
                3
            } else {
                base
            }
        },
        Front::Rain | Front::Gale => base.saturating_sub(2),
        Front::Fog | Front::LeafFall => base.saturating_sub(1),
        Front::Clear | Front::Bloom => base,
    }
}

/// Something the numbat engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumbatEvent {
    /// A joey arrived in a clinging.
    Born { coat: NumbatCoat },
    /// A young-at-foot matured.
    Matured {
        coat: NumbatCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the clinging to foot,
    /// witnessed or not.
    Emerged {
        coat: NumbatCoat,
        witnessed: bool,
        points: u32,
    },
    /// The drove out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// A fresh mound appeared on the ground.
    MoundFound { stock: u8 },
    /// Foreclaws at a sealed mound: digging
    /// the breach open.
    DiggingStarted { coat: NumbatCoat },
    /// The breach opened; the tongue can work.
    MoundBreached { coat: NumbatCoat },
    /// Settled at an open mound and began a
    /// tongue-lick bout.
    LickingStarted { coat: NumbatCoat },
    /// A witnessed lick bout paid.
    BoutWitnessed {
        coat: NumbatCoat,
        out_count: u32,
        licks: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or unpaid.
    BoutDone {
        coat: NumbatCoat,
        licks: u32,
        richness: u8,
    },
    /// A mound was licked down to clean
    /// breaches.
    MoundHollowed { coat: NumbatCoat },
    /// A subordinate listened at the mound:
    /// the sniff, or the ear-flick.
    Listen {
        coat: NumbatCoat,
        sniff: bool,
    },
    /// A feeder yielded the mound to a
    /// bigger numbat.
    Yielded { coat: NumbatCoat },
    /// The alarm: everyone dashes into the
    /// logs.
    Alarm { count: u32 },
    /// Dashing numbats re-emerged and resumed.
    Reemerged { count: u32 },
    /// Heat sent the drove to log shade.
    ShadeRest { count: u32 },
    /// Frost bask took the drove.
    Basking { count: u32 },
    /// The head crossed a strong scent plume.
    ScentHit { strength: u8 },
}

/// The drove's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/frost/scent latches, like neighbouring engines"
)]
#[serde(default)]
pub struct NumbatEngine {
    /// Numbat marks visible (`m` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Den-ground strength per cell.
    pub habitat: Vec<u8>,
    /// Mound stock per cell (0 = none).
    pub mounds: Vec<u8>,
    /// Termite surface activity per cell.
    pub termite_activity: Vec<u8>,
    /// Cleaned breaches per cell.
    pub breaches: Vec<u8>,
    /// Scent plume strength per cell, thrown
    /// downwind of every mound.
    pub scent: Vec<u8>,
    /// Den strength per cell.
    pub logs: Vec<u8>,
    /// Home-log flag per cell.
    pub home_log: Vec<u8>,
    pub population: Vec<Numbat>,
    pub generated: bool,
    pub head: Point,
    pub phase: SunPhase,
    pub activity: u32,
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    pub out_count: u32,
    pub foraging_count: u32,
    pub tracking_count: u32,
    pub licking_count: u32,
    pub digging_count: u32,
    pub basking_count: u32,
    pub waiting_count: u32,
    pub listening_count: u32,
    pub sheltering_count: u32,
    pub dashing_count: u32,
    pub shade_count: u32,
    pub clinging_count: u32,
    pub alarmed_count: u32,
    pub cohesion: u32,
    pub confidence: u32,
    pub centroid: Point,
    pub leader_rank: u8,
    pub mean_belly: u32,
    pub mean_fat: u32,
    pub mean_heat: u32,
    pub max_heat: u32,
    pub cooling_rate: u32,
    pub witness_ticks: u32,
    pub cold_recovery: u32,
    pub watching: bool,
    pub heat_shade: bool,
    pub head_scent: u8,
    pub rich_mounds: u32,
    pub mound_cells: u32,
    pub breach_cells: u32,
    pub scent_cells: u32,
    pub open_logs: u32,
    pub home_logs: u32,
    pub log_cells: u32,
    pub habitat_cells: u32,
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub gatherings: u32,
    pub mounds_found: u32,
    pub lick_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub licks_taken: u32,
    pub dig_bouts: u32,
    pub breaches_opened: u32,
    pub basking_ticks: u32,
    pub digging_ticks: u32,
    pub mean_warmth: u32,
    pub peak_digging: u32,
    pub peak_basking: u32,
    pub mounds_hollowed: u32,
    pub mounds_regrown: u32,
    pub listens: u32,
    pub sniffs: u32,
    pub ear_flicks: u32,
    pub yields: u32,
    pub shelter_rests: u32,
    pub alarms: u32,
    pub dashes: u32,
    pub reemergences: u32,
    pub foraging_ticks: u32,
    pub tracking_ticks: u32,
    pub licking_ticks: u32,
    pub waiting_ticks: u32,
    pub sheltering_ticks: u32,
    pub clinging_ticks: u32,
    pub shade_sessions: u32,
    pub bask_sessions: u32,
    pub head_scent_ticks: u32,
    pub peak_licking: u32,
    pub peak_listening: u32,
    pub peak_sheltering: u32,
    pub peak_dashing: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    pub fat_stored: u32,
    pub fat_burned: u32,
    pub joey_hides: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid witnessing per
    /// long while.
    paid_gate: u32,
    was_shade: bool,
    was_cold: bool,
    was_on_scent: bool,
}

impl Default for NumbatEngine {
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
            mounds: Vec::new(),
            termite_activity: Vec::new(),
            breaches: Vec::new(),
            scent: Vec::new(),
            logs: Vec::new(),
            home_log: Vec::new(),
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
            tracking_count: 0,
            licking_count: 0,
            digging_count: 0,
            basking_count: 0,
            waiting_count: 0,
            listening_count: 0,
            sheltering_count: 0,
            dashing_count: 0,
            shade_count: 0,
            clinging_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            mean_fat: 0,
            mean_heat: 0,
            max_heat: 0,
            cooling_rate: numbat_cooling_rate(),
            witness_ticks: 0,
            cold_recovery: 0,
            watching: false,
            heat_shade: false,
            head_scent: 0,
            rich_mounds: 0,
            mound_cells: 0,
            breach_cells: 0,
            scent_cells: 0,
            open_logs: 0,
            home_logs: 0,
            log_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            mounds_found: 0,
            lick_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            licks_taken: 0,
            dig_bouts: 0,
            breaches_opened: 0,
            basking_ticks: 0,
            digging_ticks: 0,
            mean_warmth: 0,
            peak_digging: 0,
            peak_basking: 0,
            mounds_hollowed: 0,
            mounds_regrown: 0,
            listens: 0,
            sniffs: 0,
            ear_flicks: 0,
            yields: 0,
            shelter_rests: 0,
            alarms: 0,
            dashes: 0,
            reemergences: 0,
            foraging_ticks: 0,
            tracking_ticks: 0,
            licking_ticks: 0,
            waiting_ticks: 0,
            sheltering_ticks: 0,
            clinging_ticks: 0,
            shade_sessions: 0,
            bask_sessions: 0,
            head_scent_ticks: 0,
            peak_licking: 0,
            peak_listening: 0,
            peak_sheltering: 0,
            peak_dashing: 0,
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
            was_cold: false,
            was_on_scent: false,
        }
    }
}

/// Deterministic cell hash: same day, same
/// drove.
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

impl NumbatEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape
    /// engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding drove
    /// re-seeded on the next tick's real
    /// ground.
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

    fn size_fields(&mut self) {
        let cells = self.cells();
        self.habitat = vec![0; cells];
        self.mounds = vec![0; cells];
        self.termite_activity = vec![0; cells];
        self.breaches = vec![0; cells];
        self.scent = vec![0; cells];
        self.logs = vec![0; cells];
        self.home_log = vec![0; cells];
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
        self.size_fields();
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
    pub fn mound_at(&self, point: Point) -> u8 {
        self.field_at(&self.mounds, point)
    }

    #[must_use]
    pub fn termite_activity_at(&self, point: Point) -> u8 {
        self.field_at(&self.termite_activity, point)
    }

    #[must_use]
    pub fn breach_at(&self, point: Point) -> u8 {
        self.field_at(&self.breaches, point)
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        self.field_at(&self.scent, point)
    }

    #[must_use]
    pub fn log_at(&self, point: Point) -> u8 {
        self.field_at(&self.logs, point)
    }

    #[must_use]
    pub fn is_home_log(&self, point: Point) -> bool {
        self.field_at(&self.home_log, point) > 0
    }

    /// Whether the numbat at a cell reads
    /// through flora (adults, and any licking,
    /// listening, or waiting).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|d| {
            d.stage == NumbatStage::Adult
                || matches!(
                    d.behavior,
                    NumbatBehavior::Licking
                        | NumbatBehavior::Digging
                        | NumbatBehavior::Basking
                        | NumbatBehavior::Dashing
                        | NumbatBehavior::Listening
                        | NumbatBehavior::Waiting
                )
        })
    }

    /// The individual at a cell, adults first.
    /// A joey in the clinging rides at its
    /// mother's cell and is not shown
    /// separately; a sheltering, dashed, or
    /// frost-basking numbat is not shown either
    /// — vanished into the log is vanished.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Numbat> {
        self.population
            .iter()
            .filter(|d| {
                d.pos == point
                    && d.behavior != NumbatBehavior::Clinging
                    && d.behavior != NumbatBehavior::Sheltering
            })
            .max_by_key(|d| match d.stage {
                NumbatStage::Adult => 2,
                NumbatStage::Juvenile => 1,
                NumbatStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: NumbatCoat,
        stage: NumbatStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex and
    /// drove rank. Higher ranks feed sooner and
    /// dash longer; size follows rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: NumbatCoat,
        stage: NumbatStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < NUMBAT_POPULATION_CAP {
            self.population.push(Numbat {
                pos,
                coat,
                stage,
                male,
                rank,
                size: rank.clamp(1, 9),
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 18,
                listen_timer: 30
                    + u32::from(9u8.saturating_sub(rank)) * 10,
                log: pos,
                log_depth: rank % 4,
                ..Numbat::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(&mut self, which: u8, pos: Point, strength: u8) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let strength = strength.min(NUMBAT_MAX);
        match which {
            0 => {
                if let Some(cell) = self.mounds.get_mut(idx) {
                    *cell = strength;
                }
                if strength > 0
                    && let Some(cell) = self.termite_activity.get_mut(idx)
                    && *cell == 0
                {
                    *cell = 6;
                }
            },
            1 => {
                if let Some(cell) = self.termite_activity.get_mut(idx) {
                    *cell = strength;
                }
            },
            2 => {
                if let Some(cell) = self.logs.get_mut(idx) {
                    *cell = strength;
                }
            },
            3 => {
                if let Some(cell) = self.home_log.get_mut(idx) {
                    *cell = u8::from(strength > 0);
                }
            },
            4 => {
                if let Some(cell) = self.breaches.get_mut(idx) {
                    *cell = strength;
                }
            },
            _ => {
                if let Some(cell) = self.scent.get_mut(idx) {
                    *cell = strength;
                }
            },
        }
        self.generated = true;
    }

    /// Stage a mound directly (surface activity
    /// defaults to half-activity).
    pub fn add_mound(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage mound surface activity directly.
    pub fn add_termite_activity(&mut self, pos: Point, strength: u8) {
        self.stage_field(1, pos, strength);
    }

    /// Stage a log directly.
    pub fn add_log(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage a home log directly: log strength
    /// plus the address flag.
    pub fn add_home_log(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
        self.stage_field(3, pos, 1);
    }

    /// Stage cleaned breaches directly.
    pub fn add_breach(&mut self, pos: Point, strength: u8) {
        self.stage_field(4, pos, strength);
    }

    /// Stage scent directly.
    pub fn add_scent(&mut self, pos: Point, strength: u8) {
        self.stage_field(5, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / NUMBAT_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &NumbatFields<'_>, idx: usize) -> u8 {
        numbat_habitat_strength(
            NumbatFields::get(fields.depth, idx),
            NumbatFields::get(fields.moisture, idx),
            NumbatFields::get(fields.density, idx),
            NumbatFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Numbat> {
        self.population
            .iter()
            .filter(|d| d.stage == NumbatStage::Adult)
            .max_by_key(|d| (d.rank, d.size))
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the grown drove.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Numbat> = self
            .population
            .iter()
            .filter(|d| d.stage != NumbatStage::Joey)
            .collect();
        if grown.is_empty() {
            self.leader_rank = 0;
            self.cohesion = 0;
            return;
        }
        let n = u32::try_from(grown.len()).unwrap_or(1).max(1);
        let sum_x: u32 =
            grown.iter().map(|d| u32::from(d.pos.x)).sum();
        let sum_y: u32 =
            grown.iter().map(|d| u32::from(d.pos.y)).sum();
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
            .filter(|d| manhattan(d.pos, self.centroid) <= 7)
            .count();
        self.cohesion =
            u32::try_from(near).unwrap_or(0) * 1_000 / n;
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
    }

    /// Throw every mound's scent plume
    /// downwind: east and a little south,
    /// strongest at the mound and fading with
    /// distance, louder as the mound surfaces.
    /// Deterministic arithmetic only.
    fn refresh_scent(&mut self) {
        self.scent.fill(0);
        let sites: Vec<(Point, u8, u8)> = self
            .mounds
            .iter()
            .enumerate()
            .filter(|&(_, &stock)| stock > 0)
            .map(|(idx, &stock)| {
                (
                    self.point_of(idx),
                    stock,
                    self.termite_activity.get(idx).copied().unwrap_or(0),
                )
            })
            .collect();
        for (site, stock, activity) in sites {
            let strength =
                u32::from(stock) + u32::from(activity) * 2;
            for dx in 0..=5i32 {
                for dy in -2..=3i32 {
                    let fall = u32::try_from(dx.abs() + dy.abs())
                        .unwrap_or(0);
                    let value = strength
                        .saturating_sub(fall * 2)
                        .min(u32::from(NUMBAT_MAX));
                    if value == 0 {
                        continue;
                    }
                    let (Ok(nx), Ok(ny)) = (
                        u16::try_from(i32::from(site.x) + dx),
                        u16::try_from(i32::from(site.y) + dy),
                    ) else {
                        continue;
                    };
                    if let Some(idx) =
                        self.index(Point { x: nx, y: ny })
                        && let Some(cell) = self.scent.get_mut(idx)
                    {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "value capped at NUMBAT_MAX"
                        )]
                        {
                            *cell = (*cell).max(value as u8);
                        }
                    }
                }
            }
        }
    }

    /// Seed the logs spaced over the best
    /// ground — the first few of them home
    /// logs — dash the first mounds, then
    /// the founding drove around the home log,
    /// joeys in clinging, so the drove is visible
    /// from the first day.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &NumbatFields<'_>) {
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
                        9u8.saturating_sub(NumbatFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x9B7),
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
        let mut log_points = vec![home];
        self.add_home_log(home, 8);
        // A activity mound near the home log, so
        // the first day already has a gallery to
        // scent-track and fight over.
        let first_mound = Point {
            x: (home.x + 3).min(self.width.saturating_sub(2)),
            y: home.y,
        };
        self.add_mound(first_mound, 9);
        self.add_termite_activity(first_mound, 7);
        let mut mound_points = vec![first_mound];
        for &(_, idx) in &ranked {
            if log_points.len()
                >= usize::try_from(NUMBAT_HOME_LOG_CAP + 3)
                    .unwrap_or(6)
                && mound_points.len()
                    >= usize::try_from(NUMBAT_MOUND_CAP)
                        .unwrap_or(8)
            {
                break;
            }
            let point = self.point_of(idx);
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x9B8);
            if log_points.len()
                < usize::try_from(NUMBAT_HOME_LOG_CAP + 3)
                    .unwrap_or(6)
                && log_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 4)
            {
                if log_points.len()
                    < usize::try_from(NUMBAT_HOME_LOG_CAP)
                        .unwrap_or(3)
                {
                    self.add_home_log(point, 7);
                } else {
                    self.add_log(point, 6);
                }
                log_points.push(point);
                continue;
            }
            if mound_points.len()
                < usize::try_from(NUMBAT_MOUND_CAP)
                    .unwrap_or(8)
                && mound_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 5)
                && log_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 2)
            {
                let stock =
                    6 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_mound(point, stock);
                self.add_termite_activity(
                    point,
                    2 + u8::try_from(roll % 6).unwrap_or(0),
                );
                mound_points.push(point);
            }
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
            NumbatStage::Adult,
            NumbatStage::Adult,
            NumbatStage::Adult,
            NumbatStage::Adult,
            NumbatStage::Adult,
            NumbatStage::Adult,
            NumbatStage::Juvenile,
            NumbatStage::Juvenile,
            NumbatStage::Joey,
            NumbatStage::Joey,
            NumbatStage::Joey,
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
                cell_hash(self.seed, point.x, point.y, 0x9B9);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Numbat {
                pos: point,
                coat: NumbatCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                size: rank.clamp(1, 9),
                target: first_mound,
                belly: 5 + u8::try_from(roll % 4).unwrap_or(0),
                heat: 10
                    + u32::try_from(roll % 20).unwrap_or(0),
                warmth: 55
                    + u32::try_from(roll % 30).unwrap_or(0),
                behavior: if *stage == NumbatStage::Joey {
                    NumbatBehavior::Clinging
                } else {
                    NumbatBehavior::Resting
                },
                bout_timer: 20
                    + u32::try_from(i.min(9)).unwrap_or(9) * 18,
                listen_timer: 30
                    + u32::try_from(i.min(9)).unwrap_or(9) * 10,
                log: home,
                log_depth: 2,
                fat_reserve: 2
                    + u8::try_from(roll % 5).unwrap_or(0),
                ..Numbat::default()
            });
        }
        self.refresh_scent();
        self.refresh_metrics();
    }
}

impl NumbatEngine {
    /// Whether this numbat is out right now:
    /// grown, the hour kind, and above ground.
    /// `Sheltering` is most of a numbat's day and
    /// never counts as out.
    fn is_out(&self, numbat: &Numbat) -> bool {
        numbat.stage != NumbatStage::Joey
            && self.activity >= 300
            && matches!(
                numbat.behavior,
                NumbatBehavior::Tracking
                    | NumbatBehavior::Digging
                    | NumbatBehavior::Basking
                    | NumbatBehavior::Licking
                    | NumbatBehavior::Waiting
                    | NumbatBehavior::Listening
                    | NumbatBehavior::Resting
            )
    }

    /// The mound this numbat scent-tracks to:
    /// the loudest call among mounds worth
    /// travelling for, within reach of the
    /// drove's centre — or further, if the scent
    /// plume already reaches this numbat's nose.
    fn preferred_mound(
        &self,
        from: Point,
    ) -> Option<(Point, u8)> {
        let nose = self.scent_at(from);
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.mounds.iter().enumerate() {
            if stock < NUMBAT_MOUND_MIN {
                continue;
            }
            // A quiet mound is no meal: the colony
            // must be near the surface.
            if self
                .termite_activity
                .get(idx)
                .copied()
                .unwrap_or(0)
                < NUMBAT_ACTIVITY_MIN
            {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if manhattan(point, self.centroid) > 12
                && nose < NUMBAT_SCENT_MIN
            {
                continue;
            }
            let activity =
                self.termite_activity.get(idx).copied().unwrap_or(0);
            let call = numbat_mound_call(stock, activity, dist);
            if best.is_none_or(|(c, _, _)| call > c) {
                best = Some((call, point, stock));
            }
        }
        best.map(|(_, point, stock)| (point, stock))
    }

    /// The numbat that blocks `i` from licking
    /// at `target`, if any: a grown contender
    /// at the mound outranking it — rank
    /// first, size second — who is licking now
    /// or hungry enough to feed next. A sated
    /// dominant guards nothing; the next in
    /// line licks.
    fn spacing_blocker(
        &self,
        i: usize,
        target: Point,
    ) -> Option<usize> {
        let me = self.population.get(i)?;
        let mut best: Option<usize> = None;
        for (j, other) in self.population.iter().enumerate() {
            if j == i
                || other.stage == NumbatStage::Joey
                || manhattan(other.pos, target) > 1
                || (other.rank, other.size) <= (me.rank, me.size)
                || !matches!(
                    other.behavior,
                    NumbatBehavior::Licking
                        | NumbatBehavior::Digging
                        | NumbatBehavior::Waiting
                        | NumbatBehavior::Listening
                        | NumbatBehavior::Resting
                        | NumbatBehavior::Tracking
                )
                || (other.behavior != NumbatBehavior::Licking
                    && other.bout_timer > 0)
            {
                continue;
            }
            if best.is_none_or(|b| {
                let cur = &self.population[b];
                (other.rank, other.size) > (cur.rank, cur.size)
            }) {
                best = Some(j);
            }
        }
        best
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
    /// first: a scent-track is a straight line
    /// up the plume, not a wander.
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
    /// mounds, open logs, and those out.
    fn refresh_confidence(&mut self) {
        self.rich_mounds = u32::try_from(
            self.mounds
                .iter()
                .filter(|&&c| c >= NUMBAT_MOUND_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.open_logs = u32::try_from(
            self.logs
                .iter()
                .filter(|&&c| c >= NUMBAT_LOG_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_mounds * 50
            + self.open_logs * 30
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one numbat down into its log for
    /// the day.
    fn start_sheltering(&mut self, i: usize) {
        let numbat = &mut self.population[i];
        numbat.behavior = NumbatBehavior::Sheltering;
        numbat.lick_ticks_left = 0;
        numbat.state_ticks =
            NUMBAT_SHELTER_TICKS + u32::from(numbat.rank) * 12;
        numbat.rest_total = numbat.rest_total.saturating_add(1);
        self.shelter_rests = self.shelter_rests.saturating_add(1);
    }

    /// A fresh mound appears on good ground
    /// away from the others, if the ground is
    /// not already littered with them.
    fn maybe_new_mound(
        &mut self,
        events: &mut Vec<NumbatEvent>,
    ) {
        let sites = self
            .mounds
            .iter()
            .filter(|&&c| c > 0)
            .count();
        if sites
            >= usize::try_from(NUMBAT_MOUND_CAP).unwrap_or(8)
            || self.cells() == 0
        {
            return;
        }
        let start = usize::try_from(cell_hash(
            self.seed,
            self.centroid.x,
            self.centroid.y,
            self.ticks,
        ) % u64::try_from(self.cells()).unwrap_or(1))
        .unwrap_or(0);
        for step in 0..self.cells() {
            let idx = (start + step) % self.cells();
            let point = self.point_of(idx);
            if !self.interior(point)
                || self.habitat.get(idx).copied().unwrap_or(0) < 4
                || self.mounds.get(idx).copied().unwrap_or(0)
                    > 0
                || self.logs.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let spaced = self
                .mounds
                .iter()
                .enumerate()
                .filter(|&(_, &c)| c > 0)
                .all(|(other, _)| {
                    manhattan(self.point_of(other), point) >= 4
                });
            if !spaced {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x9BA);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_mound(point, stock);
            self.add_termite_activity(point, 2);
            self.mounds_found =
                self.mounds_found.saturating_add(1);
            events.push(NumbatEvent::MoundFound { stock });
            return;
        }
    }

    /// One numbat tick: refresh the ground,
    /// surface and regrow the mounds, throw the
    /// scent plumes, age every stage, track /
    /// feed / circle / listen / log / dash
    /// as a drove. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, drove, sheltering, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &NumbatFields<'_>,
    ) -> Vec<NumbatEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            self.size_fields();
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = numbat_activity_permille(phase, front);
        self.cooling_rate = numbat_cooling_rate();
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
        self.cold_recovery =
            self.cold_recovery.saturating_sub(1);

        // Termite activity follows the sky:
        // every mound's colony rises toward the
        // surface in the warm day and sinks deep
        // at night, in frost, and in midday
        // heat. A hollowed mound's colony is
        // quiet until it regrows.
        if self.ticks.is_multiple_of(NUMBAT_ACTIVITY_EVERY) {
            let target = numbat_termite_target(phase, front);
            for idx in 0..self.mounds.len() {
                if self.mounds[idx] == 0 {
                    self.termite_activity[idx] =
                        self.termite_activity[idx]
                            .saturating_sub(1);
                } else if self.termite_activity[idx] < target {
                    self.termite_activity[idx] += 1;
                } else if self.termite_activity[idx] > target {
                    self.termite_activity[idx] -= 1;
                }
            }
        }
        // Breaches reseal: a mound nobody is
        // digging or licking gets its wall
        // repaired by the colony, one step at a
        // time, until the tongue is shut out
        // and foreclaws are needed again.
        if self.ticks.is_multiple_of(NUMBAT_RESEAL_EVERY) {
            let worked: Vec<Point> = self
                .population
                .iter()
                .filter(|d| {
                    matches!(
                        d.behavior,
                        NumbatBehavior::Digging
                            | NumbatBehavior::Licking
                    )
                })
                .map(|d| d.target)
                .collect();
            for idx in 0..self.breaches.len() {
                if self.breaches[idx] > 0
                    && !worked.contains(&self.point_of(idx))
                {
                    self.breaches[idx] -= 1;
                }
            }
        }
        // Mounds grow and regrow: a sealed or
        // resting mound gains stock; a hollowed
        // mound whose breach has resealed comes
        // back from nothing as the colony
        // rebuilds. An open, worked mound does
        // not grow — it is being eaten.
        if self.ticks.is_multiple_of(NUMBAT_REGROW_EVERY) {
            for idx in 0..self.mounds.len() {
                let known_site = self.mounds[idx] > 0
                    || self.breaches[idx] > 0
                    || self.termite_activity[idx] > 0;
                if !known_site
                    || self.breaches[idx] >= NUMBAT_BREACH_OPEN
                {
                    continue;
                }
                if self.mounds[idx] == 0 {
                    self.mounds[idx] = 2;
                    self.mounds_regrown =
                        self.mounds_regrown.saturating_add(1);
                } else if self.mounds[idx] < NUMBAT_MAX {
                    self.mounds[idx] += 1;
                }
            }
        }
        if self.ticks.is_multiple_of(NUMBAT_MOUND_EVERY) {
            self.maybe_new_mound(&mut events);
        }
        self.refresh_scent();

        // Witness candidate from last tick's
        // counts: three to seven cells off, not
        // sprinting, three-plus out with a
        // feeder licking or a listen under
        // way.
        let head_dist = manhattan(head, self.centroid);
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && (self.licking_count >= 1
                || self.digging_count >= 1)
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature, depart,
        // take a joey.
        let mut matured_now: Vec<NumbatCoat> = Vec::new();
        let mut emerged_now: Vec<NumbatCoat> = Vec::new();
        for numbat in &mut self.population {
            numbat.age = numbat.age.saturating_add(1);
            match numbat.stage {
                NumbatStage::Joey
                    if numbat.age >= NUMBAT_JOEY_TICKS =>
                {
                    numbat.stage = NumbatStage::Juvenile;
                    numbat.age = 0;
                    numbat.behavior = NumbatBehavior::Resting;
                    emerged_now.push(numbat.coat);
                },
                NumbatStage::Juvenile
                    if numbat.age >= NUMBAT_JUVENILE_TICKS =>
                {
                    numbat.stage = NumbatStage::Adult;
                    numbat.age = 0;
                    matured_now.push(numbat.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|d| {
            !(d.stage == NumbatStage::Adult
                && d.age >= NUMBAT_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|d| d.stage == NumbatStage::Adult)
            .count();
        if adults_now > NUMBAT_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, d)| d.stage == NumbatStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - NUMBAT_ADULT_CAP;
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
                && self.open_logs >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.open_logs * 2
                    + self.clinging_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = NUMBAT_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(NumbatEvent::Emerged {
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
            events.push(NumbatEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a joey in season: into
        // the clinging, coat and rank inherited.
        let females = self
            .population
            .iter()
            .filter(|d| {
                d.stage == NumbatStage::Adult && !d.male
            })
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|d| d.stage == NumbatStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < NUMBAT_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|d| {
                    d.stage == NumbatStage::Adult && !d.male
                })
                .max_by_key(|d| d.rank)
                .copied()
        {
            let roll = cell_hash(
                self.seed,
                mother.pos.x,
                mother.pos.y,
                self.ticks,
            );
            self.population.push(Numbat {
                pos: mother.pos,
                coat: mother.coat,
                stage: NumbatStage::Joey,
                rank: mother.rank,
                size: mother.size,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: NumbatBehavior::Clinging,
                log: mother.log,
                ..Numbat::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(NumbatEvent::Born {
                coat: mother.coat,
            });
        }

        // Frost bask and heat shade: the drove
        // goes quiet and stays quiet.
        // Cold morning / frost: the drove basks
        // in the sun, stripes to the light, and
        // the recovery outlasts the front.
        let cold_refuge = front == Front::Frost
            && phase != SunPhase::Night;
        if cold_refuge && !self.was_cold {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != NumbatStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.bask_sessions =
                    self.bask_sessions.saturating_add(1);
                self.cold_recovery = NUMBAT_BASK_RECOVERY;
                events.push(NumbatEvent::Basking { count });
            }
        }
        self.was_cold = cold_refuge;
        if self.heat_shade && !self.was_shade {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != NumbatStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.shade_sessions =
                    self.shade_sessions.saturating_add(1);
                events.push(NumbatEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_shade;

        // The alarm: the nearest numbat out
        // decides whether the whole drove
        // dashes for its hollow logs. The licking
        // in progress is lost; it pays nothing.
        let nearest_out = self
            .population
            .iter()
            .filter(|d| self.is_out(d))
            .map(|d| manhattan(d.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && numbat_alarm(dist, sprinting)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let d = self.population[i];
                if d.stage != NumbatStage::Joey
                    && !matches!(
                        d.behavior,
                        NumbatBehavior::Dashing
                            | NumbatBehavior::Sheltering
                            | NumbatBehavior::ShadeResting
                    )
                {
                    count += 1;
                    // Dash for the nearest hollow
                    // log: visible, flat out, stripes
                    // streaming — the vanish happens
                    // at the log mouth, not here.
                    let mouth = self
                        .nearest_field(&self.logs.clone(), d.pos, 1)
                        .filter(|&m| {
                            manhattan(m, d.pos)
                                < manhattan(d.log, d.pos)
                        })
                        .unwrap_or(d.log);
                    let numbat = &mut self.population[i];
                    numbat.target = mouth;
                    numbat.behavior = NumbatBehavior::Dashing;
                    numbat.state_ticks = NUMBAT_DASH_TICKS
                        + u32::from(numbat.rank) * 12;
                    numbat.lick_ticks_left = 0;
                    numbat.dig_ticks_left = 0;
                    numbat.hiding = true;
                    numbat.dash_total =
                        numbat.dash_total.saturating_add(1);
                }
            }
            // A clinging joey hides with its
            // mother, rejoining her flank after
            // calm.
            for i in 0..self.population.len() {
                if self.population[i].stage == NumbatStage::Joey
                    && self.population[i].behavior
                        != NumbatBehavior::Dashing
                {
                    let joey = &mut self.population[i];
                    joey.behavior = NumbatBehavior::Dashing;
                    joey.state_ticks = NUMBAT_DASH_TICKS
                        + u32::from(joey.rank) * 12;
                    joey.hiding = true;
                    self.joey_hides =
                        self.joey_hides.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.dashes = self.dashes.saturating_add(count);
                self.alarm_cooldown = NUMBAT_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(NumbatEvent::Alarm { count });
            }
        }

        let drove_out =
            self.activity >= 300 && !self.heat_shade;
        let stepping = self.ticks.is_multiple_of(NUMBAT_STEP_TICKS);
        let centroid = self.centroid;
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|d| {
                d.stage == NumbatStage::Adult && !d.male
            })
            .map(|d| d.pos)
            .collect();
        let mut reemerged_now = 0u32;
        let mut bouts_done: Vec<(NumbatCoat, u32, u8)> =
            Vec::new();
        let mut cleaned_now: Vec<NumbatCoat> = Vec::new();
        for i in 0..self.population.len() {
            let d = self.population[i];
            // The dash runs first: flat out for
            // the hollow log, visible all the way,
            // then inside and vanished for the
            // hide. A clinging joey rides its
            // mother through the dash.
            if d.behavior == NumbatBehavior::Dashing {
                if d.stage == NumbatStage::Joey {
                    if let Some(&mother) = mothers
                        .iter()
                        .min_by_key(|&&m| manhattan(m, d.pos))
                    {
                        self.population[i].pos = mother;
                    }
                    let numbat = &mut self.population[i];
                    numbat.state_ticks =
                        numbat.state_ticks.saturating_sub(1);
                    if numbat.state_ticks == 0 {
                        numbat.behavior =
                            NumbatBehavior::Clinging;
                        numbat.hiding = false;
                        self.reemergences =
                            self.reemergences.saturating_add(1);
                        reemerged_now += 1;
                    }
                    continue;
                }
                if self.ticks.is_multiple_of(2)
                    && d.pos != d.target
                {
                    let next = self.step_toward(d.pos, d.target);
                    self.population[i].pos = next;
                }
                let arrived =
                    self.population[i].pos == d.target;
                let numbat = &mut self.population[i];
                numbat.state_ticks =
                    numbat.state_ticks.saturating_sub(1);
                if arrived || numbat.state_ticks == 0 {
                    // Inside the log: vanished.
                    numbat.pos = d.target;
                    numbat.behavior =
                        NumbatBehavior::Sheltering;
                    numbat.state_ticks = 120
                        + u32::from(numbat.rank) * 10;
                }
                continue;
            }
            // Joeys ride in the clinging: clinging cell
            // is the nearest mother's cell, belly
            // growing on hers.
            if d.stage == NumbatStage::Joey {
                self.clinging_ticks =
                    self.clinging_ticks.saturating_add(1);
                let numbat = &mut self.population[i];
                numbat.behavior = NumbatBehavior::Clinging;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, d.pos))
                {
                    numbat.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && numbat.belly < NUMBAT_BELLY_MAX
                {
                    numbat.belly += 1;
                }
                continue;
            }
            // Frost chills fast, even through a
            // bask: the sun only holds the line
            // until the front passes.
            if front == Front::Frost
                && self.ticks.is_multiple_of(2)
            {
                let numbat = &mut self.population[i];
                numbat.warmth = numbat.warmth.saturating_sub(1);
            }
            // Cold: bask before anything else. A
            // numbat below the warmth minimum
            // cannot forage; it sits in a sun
            // patch, stripes to the light, until
            // it is ready. Frost stretches the
            // bask through the recovery even once
            // the front has passed. At night there
            // is no sun to bask in — shelter
            // instead (below).
            if phase != SunPhase::Night
                && (d.warmth < NUMBAT_WARMTH_MIN
                    || (d.behavior == NumbatBehavior::Basking
                        && d.warmth < NUMBAT_WARMTH_READY)
                    || (cold_refuge
                        && d.warmth < NUMBAT_WARMTH_READY))
            {
                self.basking_ticks =
                    self.basking_ticks.saturating_add(1);
                let numbat = &mut self.population[i];
                if numbat.behavior != NumbatBehavior::Basking {
                    numbat.bask_total =
                        numbat.bask_total.saturating_add(1);
                }
                numbat.behavior = NumbatBehavior::Basking;
                if self.ticks.is_multiple_of(2) {
                    numbat.warmth = (numbat.warmth + 1)
                        .min(NUMBAT_WARMTH_MAX);
                }
                continue;
            }
            // Warmth drifts with the sky: the day
            // tops it up, the night drains it.
            if self.ticks.is_multiple_of(20) {
                let numbat = &mut self.population[i];
                numbat.warmth = match phase {
                    SunPhase::Day => (numbat.warmth + 1)
                        .min(NUMBAT_WARMTH_MAX),
                    SunPhase::Night => {
                        numbat.warmth.saturating_sub(2)
                    },
                    SunPhase::Dawn | SunPhase::Dusk => {
                        numbat.warmth
                    },
                };
            }
            if self.heat_shade
                || d.heat >= NUMBAT_HEAT_FLUSH_AT
            {
                // Heat: back to the log shade and
                // rest it off. Nobody feeds now.
                let mouth = self
                    .nearest_field(&self.logs.clone(), d.pos, 1)
                    .unwrap_or(d.log);
                if d.pos == mouth {
                    self.population[i].behavior =
                        NumbatBehavior::ShadeResting;
                    if self.ticks.is_multiple_of(2) {
                        self.population[i].heat =
                            self.population[i]
                                .heat
                                .saturating_sub(2);
                    }
                } else {
                    self.population[i].behavior =
                        NumbatBehavior::Tracking;
                    self.population[i].target = mouth;
                    if stepping {
                        let next =
                            self.step_toward(d.pos, mouth);
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            // Sheltering in the hollow log:
            // vanished, heat shedding, warmth
            // slowly draining with the night. An
            // alarm hide runs its full course even
            // in daylight; a night shelter wakes
            // when the day turns kind — and then
            // likely basks.
            if d.behavior == NumbatBehavior::Sheltering {
                self.sheltering_ticks =
                    self.sheltering_ticks.saturating_add(1);
                let numbat = &mut self.population[i];
                if self.ticks.is_multiple_of(2) {
                    numbat.heat = numbat.heat.saturating_sub(1);
                }
                if phase == SunPhase::Night
                    && self.ticks.is_multiple_of(10)
                {
                    numbat.warmth =
                        numbat.warmth.saturating_sub(1);
                }
                numbat.state_ticks =
                    numbat.state_ticks.saturating_sub(1);
                if numbat.hiding && numbat.state_ticks == 0 {
                    numbat.hiding = false;
                    numbat.behavior = NumbatBehavior::Resting;
                    self.reemergences =
                        self.reemergences.saturating_add(1);
                    reemerged_now += 1;
                } else if !numbat.hiding && drove_out {
                    numbat.behavior = NumbatBehavior::Resting;
                } else if numbat.state_ticks == 0
                    && !numbat.hiding
                {
                    numbat.state_ticks = 60;
                }
                continue;
            }
            if !drove_out {
                // Night, or weather too poor to
                // forage in: home to the hollow
                // log and inside it.
                if d.pos == d.log
                    || manhattan(d.pos, d.log) <= 1
                {
                    self.start_sheltering(i);
                } else {
                    self.population[i].behavior =
                        NumbatBehavior::Tracking;
                    self.population[i].target = d.log;
                    if stepping {
                        let next =
                            self.step_toward(d.pos, d.log);
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            // Digging in progress: foreclaws
            // opening the breach. When it opens,
            // the tongue takes over at once if
            // the gallery is still stocked.
            if d.dig_ticks_left > 0 {
                self.digging_ticks =
                    self.digging_ticks.saturating_add(1);
                self.population[i].behavior =
                    NumbatBehavior::Digging;
                let numbat = &mut self.population[i];
                numbat.dig_ticks_left -= 1;
                if numbat.dig_ticks_left == 0 {
                    if let Some(idx) = self.index(d.target)
                        && let Some(cell) =
                            self.breaches.get_mut(idx)
                    {
                        *cell = NUMBAT_MAX;
                    }
                    self.breaches_opened =
                        self.breaches_opened.saturating_add(1);
                    let numbat = &mut self.population[i];
                    numbat.dig_total =
                        numbat.dig_total.saturating_add(1);
                    events.push(NumbatEvent::MoundBreached {
                        coat: d.coat,
                    });
                    let stock = self.mound_at(d.target);
                    if stock >= NUMBAT_MOUND_MIN
                        && self.termite_activity_at(d.target)
                            >= NUMBAT_ACTIVITY_MIN
                    {
                        let numbat = &mut self.population[i];
                        numbat.behavior =
                            NumbatBehavior::Licking;
                        numbat.lick_ticks_left =
                            NUMBAT_LICK_TICKS;
                        numbat.bout_licks = 0;
                        numbat.bout_richness = stock;
                        events.push(
                            NumbatEvent::LickingStarted {
                                coat: d.coat,
                            },
                        );
                    } else {
                        self.population[i].behavior =
                            NumbatBehavior::Resting;
                    }
                }
                continue;
            }
            // Lick bout in progress: the
            // dominant feeds, breach and all —
            // unless a bigger numbat has arrived
            // hungry, and then it yields.
            if d.lick_ticks_left > 0 {
                if self.spacing_blocker(i, d.target).is_some()
                {
                    let numbat = &mut self.population[i];
                    numbat.lick_ticks_left = 0;
                    numbat.bout_licks = 0;
                    numbat.behavior = NumbatBehavior::Waiting;
                    numbat.state_ticks = NUMBAT_WAIT_TICKS;
                    self.yields = self.yields.saturating_add(1);
                    events.push(NumbatEvent::Yielded {
                        coat: d.coat,
                    });
                    continue;
                }
                self.licking_ticks =
                    self.licking_ticks.saturating_add(1);
                self.population[i].behavior =
                    NumbatBehavior::Licking;
                let stock = self.mound_at(d.target);
                if self
                    .ticks
                    .is_multiple_of(NUMBAT_LICK_STEP_TICKS)
                    && stock > 0
                {
                    self.licks_taken =
                        self.licks_taken.saturating_add(1);
                    let numbat = &mut self.population[i];
                    numbat.bout_licks =
                        numbat.bout_licks.saturating_add(1);
                    numbat.lick_total =
                        numbat.lick_total.saturating_add(1);
                    numbat.heat = (numbat.heat
                        + NUMBAT_HEAT_PER_LICK)
                        .min(NUMBAT_HEAT_MAX);
                    if numbat.bout_licks.is_multiple_of(4) {
                        if numbat.belly < NUMBAT_BELLY_MAX {
                            numbat.belly += 1;
                        } else if numbat.fat_reserve
                            < NUMBAT_FAT_MAX
                        {
                            numbat.fat_reserve += 1;
                            self.fat_stored = self
                                .fat_stored
                                .saturating_add(1);
                        }
                    }
                    if numbat.bout_licks.is_multiple_of(4)
                        && let Some(idx) = self.index(d.target)
                        && let Some(cell) =
                            self.mounds.get_mut(idx)
                    {
                        *cell = cell.saturating_sub(1);
                        if *cell == 0 {
                            self.mounds_hollowed = self
                                .mounds_hollowed
                                .saturating_add(1);
                            cleaned_now.push(d.coat);
                            if let Some(breach) =
                                self.breaches.get_mut(idx)
                            {
                                // Hollowed: the open
                                // breach reseals, then
                                // the mound regrows.
                                *breach = 6;
                            }
                            if let Some(activity) =
                                self.termite_activity.get_mut(idx)
                            {
                                *activity = 0;
                            }
                        }
                    }
                }
                let stock_left = self.mound_at(d.target);
                let numbat = &mut self.population[i];
                numbat.lick_ticks_left -= 1;
                if numbat.lick_ticks_left == 0
                    || stock_left == 0
                {
                    numbat.lick_ticks_left = 0;
                    numbat.bout_timer =
                        420 + u32::from(numbat.rank) * 40;
                    numbat.bout_total =
                        numbat.bout_total.saturating_add(1);
                    bouts_done.push((
                        d.coat,
                        numbat.bout_licks,
                        d.bout_richness,
                    ));
                    numbat.bout_licks = 0;
                    numbat.behavior = NumbatBehavior::Resting;
                }
                continue;
            }
            // Waiting and listening at the
            // mound: the subordinates wait,
            // teeth shown, for the hierarchy to
            // clear.
            if matches!(
                d.behavior,
                NumbatBehavior::Waiting
                    | NumbatBehavior::Listening
            ) {
                self.waiting_ticks =
                    self.waiting_ticks.saturating_add(1);
                let numbat = &mut self.population[i];
                numbat.bout_timer =
                    numbat.bout_timer.saturating_sub(1);
                numbat.state_ticks =
                    numbat.state_ticks.saturating_sub(1);
                numbat.listen_timer =
                    numbat.listen_timer.saturating_sub(1);
                if d.behavior == NumbatBehavior::Listening {
                    if numbat.listen_timer == 0 {
                        numbat.behavior = NumbatBehavior::Waiting;
                        numbat.listen_timer =
                            NUMBAT_LISTEN_TICKS;
                    }
                } else if numbat.listen_timer == 0 {
                    let sniff = numbat.sniff_next;
                    numbat.sniff_next = !sniff;
                    numbat.behavior = NumbatBehavior::Listening;
                    numbat.listen_timer = 20;
                    numbat.listen_total =
                        numbat.listen_total.saturating_add(1);
                    self.listens =
                        self.listens.saturating_add(1);
                    if sniff {
                        self.sniffs =
                            self.sniffs.saturating_add(1);
                    } else {
                        self.ear_flicks =
                            self.ear_flicks.saturating_add(1);
                    }
                    events.push(NumbatEvent::Listen {
                        coat: d.coat,
                        sniff,
                    });
                }
                // Pace the ring around the mound.
                if self.ticks.is_multiple_of(NUMBAT_STEP_TICKS * 2)
                {
                    // Spacing: waiters keep two
                    // cells off the mound — one
                    // feeder, no crowding the
                    // gallery.
                    let ring: [(i32, i32); 8] = [
                        (2, 0),
                        (2, 2),
                        (0, 2),
                        (-2, 2),
                        (-2, 0),
                        (-2, -2),
                        (0, -2),
                        (2, -2),
                    ];
                    let slot = usize::try_from(
                        (self.ticks / (NUMBAT_STEP_TICKS * 2)
                            + i as u64)
                            % 8,
                    )
                    .unwrap_or(0);
                    let (dx, dy) = ring[slot];
                    if let (Ok(nx), Ok(ny)) = (
                        u16::try_from(
                            i32::from(d.target.x) + dx,
                        ),
                        u16::try_from(
                            i32::from(d.target.y) + dy,
                        ),
                    ) {
                        let next = Point { x: nx, y: ny };
                        if self.interior(next) {
                            self.population[i].pos = next;
                        }
                    }
                }
                if self.population[i].state_ticks == 0
                    || self.mound_at(d.target)
                        < NUMBAT_MOUND_MIN
                {
                    self.population[i].behavior =
                        NumbatBehavior::Resting;
                }
                continue;
            }
            // Awake in the daylight: nose and ears decide
            // — scent-track to the loudest
            // mound, feed if the hierarchy
            // allows, circle and listen if it
            // does not, or rest sated.
            {
                let numbat = &mut self.population[i];
                numbat.bout_timer =
                    numbat.bout_timer.saturating_sub(1);
            }
            let chosen = self.preferred_mound(d.pos);
            if let Some((site, stock)) = chosen {
                self.population[i].target = site;
                if manhattan(d.pos, site) <= 1 {
                    // One feeder per mound: a
                    // bout already under way here
                    // sends everyone else to the
                    // circle, whatever their rank
                    // (the yield rule then hands it
                    // over if a bigger numbat is
                    // waiting hungry).
                    let occupied = self
                        .population
                        .iter()
                        .enumerate()
                        .any(|(j, other)| {
                            j != i
                                && matches!(
                                    other.behavior,
                                    NumbatBehavior::Licking
                                        | NumbatBehavior::Digging
                                )
                                && other.target == site
                        });
                    if occupied
                        || self.spacing_blocker(i, site).is_some()
                    {
                        let numbat = &mut self.population[i];
                        numbat.behavior = NumbatBehavior::Waiting;
                        numbat.state_ticks = NUMBAT_WAIT_TICKS;
                        if numbat.listen_timer == 0 {
                            numbat.listen_timer = 30;
                        }
                    } else if self.population[i].bout_timer == 0
                    {
                        if self.breach_at(site)
                            >= NUMBAT_BREACH_OPEN
                        {
                            // Already open: tongue
                            // straight in.
                            let numbat =
                                &mut self.population[i];
                            numbat.behavior =
                                NumbatBehavior::Licking;
                            numbat.lick_ticks_left =
                                NUMBAT_LICK_TICKS;
                            numbat.bout_licks = 0;
                            numbat.bout_richness = stock;
                            events.push(
                                NumbatEvent::LickingStarted {
                                    coat: d.coat,
                                },
                            );
                        } else {
                            // Sealed: foreclaws first.
                            let numbat =
                                &mut self.population[i];
                            numbat.behavior =
                                NumbatBehavior::Digging;
                            numbat.dig_ticks_left =
                                NUMBAT_DIG_TICKS;
                            self.dig_bouts = self
                                .dig_bouts
                                .saturating_add(1);
                            events.push(
                                NumbatEvent::DiggingStarted {
                                    coat: d.coat,
                                },
                            );
                        }
                    } else {
                        self.population[i].behavior =
                            NumbatBehavior::Resting;
                    }
                } else {
                    self.population[i].behavior =
                        NumbatBehavior::Tracking;
                    self.tracking_ticks =
                        self.tracking_ticks.saturating_add(1);
                    if stepping {
                        let next =
                            self.step_toward(d.pos, site);
                        self.population[i].pos = next;
                    }
                }
            } else if stepping && manhattan(d.pos, centroid) > 2
            {
                self.population[i].behavior =
                    NumbatBehavior::Tracking;
                self.population[i].target = centroid;
                let next = self.step_toward(d.pos, centroid);
                self.population[i].pos = next;
            } else {
                self.population[i].behavior =
                    NumbatBehavior::Resting;
            }
        }
        if reemerged_now > 0 {
            events.push(NumbatEvent::Reemerged {
                count: reemerged_now,
            });
        }
        for coat in cleaned_now {
            events.push(NumbatEvent::MoundHollowed { coat });
        }
        // Mothers carrying joeys pay for the
        // clinging out of their own belly, and
        // every belly slowly empties; fat covers
        // the shortfall.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|d| d.stage == NumbatStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|d| {
                        d.stage == NumbatStage::Adult && !d.male
                    })
                    .max_by_key(|d| d.rank)
            {
                if mother.belly <= 1 && mother.fat_reserve > 0 {
                    mother.fat_reserve -= 1;
                    mother.belly =
                        (mother.belly + 2).min(NUMBAT_BELLY_MAX);
                    self.fat_burned =
                        self.fat_burned.saturating_add(1);
                } else {
                    mother.belly =
                        mother.belly.saturating_sub(1);
                }
            }
        }
        if self.ticks.is_multiple_of(180) {
            for numbat in &mut self.population {
                if numbat.stage == NumbatStage::Adult {
                    if numbat.belly <= 2 && numbat.fat_reserve > 0 {
                        numbat.fat_reserve -= 1;
                        numbat.belly =
                            (numbat.belly + 2).min(NUMBAT_BELLY_MAX);
                        self.fat_burned =
                            self.fat_burned.saturating_add(1);
                    } else {
                        numbat.belly =
                            numbat.belly.saturating_sub(1);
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
        self.tracking_count = 0;
        self.licking_count = 0;
        self.digging_count = 0;
        self.basking_count = 0;
        self.waiting_count = 0;
        self.listening_count = 0;
        self.sheltering_count = 0;
        self.dashing_count = 0;
        self.shade_count = 0;
        self.clinging_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        let mut fat_sum = 0u32;
        let mut heat_sum = 0u32;
        let mut warmth_sum = 0u32;
        self.max_heat = 0;
        for d in &self.population {
            match d.stage {
                NumbatStage::Joey => self.joeys += 1,
                NumbatStage::Juvenile => self.juveniles += 1,
                NumbatStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(d.belly);
                    fat_sum += u32::from(d.fat_reserve);
                    heat_sum += d.heat;
                    warmth_sum += d.warmth;
                    self.max_heat = self.max_heat.max(d.heat);
                },
            }
            if self.is_out(d) {
                self.out_count += 1;
            }
            match d.behavior {
                NumbatBehavior::Tracking => {
                    self.tracking_count += 1;
                    self.foraging_count += 1;
                },
                NumbatBehavior::Licking => {
                    self.licking_count += 1;
                    self.foraging_count += 1;
                },
                NumbatBehavior::Digging => {
                    self.digging_count += 1;
                    self.foraging_count += 1;
                },
                NumbatBehavior::Basking => {
                    self.basking_count += 1;
                },
                NumbatBehavior::Waiting => {
                    self.waiting_count += 1;
                    self.foraging_count += 1;
                },
                NumbatBehavior::Listening => {
                    self.listening_count += 1;
                    self.foraging_count += 1;
                },
                NumbatBehavior::Sheltering => {
                    self.sheltering_count += 1;
                },
                NumbatBehavior::Dashing => {
                    self.dashing_count += 1;
                    self.alarmed_count += 1;
                },
                NumbatBehavior::ShadeResting => {
                    self.shade_count += 1;
                },
                NumbatBehavior::Clinging => {
                    self.clinging_count += 1;
                },
                NumbatBehavior::Resting => {},

            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_fat =
            fat_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_heat =
            heat_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_warmth =
            warmth_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_licking =
            self.peak_licking.max(self.licking_count);
        self.peak_digging =
            self.peak_digging.max(self.digging_count);
        self.peak_basking =
            self.peak_basking.max(self.basking_count);
        self.peak_listening =
            self.peak_listening.max(self.listening_count);
        self.peak_sheltering =
            self.peak_sheltering.max(self.sheltering_count);
        self.peak_dashing =
            self.peak_dashing.max(self.dashing_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Phase bonus for the payoff: day is
        // the numbat's hour.
        let phase_bonus = match phase {
            SunPhase::Day => 10,
            SunPhase::Dawn => 6,
            SunPhase::Dusk => 3,
            SunPhase::Night => 0,
        };
        // Bouts complete: the mound is poorer,
        // the heat load higher, and the witness
        // payoff if it was earned — never for
        // the crowding that dashed the drove.
        for (coat, licks, richness) in bouts_done {
            self.lick_bouts =
                self.lick_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= NUMBAT_WITNESS_TICKS
                && self.confidence >= NUMBAT_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let points = NUMBAT_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.digging_count * 3
                    + self.listening_count * 2
                    + self.waiting_count * 2
                    + u32::from(richness) * 2
                    + licks / 2
                    + self.open_logs * 2
                    + self.clinging_count * 2
                    + self.mean_fat
                    + phase_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = NUMBAT_PAID_COOLDOWN;
                events.push(NumbatEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    licks,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(NumbatEvent::BoutDone {
                    coat,
                    licks,
                    richness,
                });
            }
        }

        // Gathering: the drove out together and
        // cohesive over its mounds.
        if self.out_count >= NUMBAT_GATHERING_MIN
            && self.cohesion >= 700
            && self.licking_count
                + self.digging_count
                + self.waiting_count
                >= 3
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = NUMBAT_GATHERING_COOLDOWN;
            events.push(NumbatEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: hollow logs slump unless they
        // are home logs, which the drove keeps
        // clear. Breaches reseal above.
        if self.ticks.is_multiple_of(900) {
            for idx in 0..self.logs.len() {
                if self.home_log.get(idx).copied().unwrap_or(0)
                    > 0
                {
                    self.logs[idx] =
                        self.logs[idx].saturating_sub(1).max(5);
                } else {
                    self.logs[idx] =
                        self.logs[idx].saturating_sub(1);
                }
            }
        }
        self.refresh_confidence();
        self.mound_cells = u32::try_from(
            self.mounds.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.breach_cells = u32::try_from(
            self.breaches
                .iter()
                .filter(|&&c| c >= NUMBAT_BREACH_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.scent_cells = u32::try_from(
            self.scent
                .iter()
                .filter(|&&c| c >= NUMBAT_SCENT_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.home_logs = u32::try_from(
            self.home_log.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.log_cells = u32::try_from(
            self.logs
                .iter()
                .filter(|&&c| c >= NUMBAT_LOG_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over a strong scent plume.
        self.head_scent = self.scent_at(head);
        if self.head_scent >= NUMBAT_SCENT_MIN {
            self.head_scent_ticks =
                self.head_scent_ticks.saturating_add(1);
            if !self.was_on_scent {
                events.push(NumbatEvent::ScentHit {
                    strength: self.head_scent,
                });
            }
            self.was_on_scent = true;
        } else {
            self.was_on_scent = false;
        }
        events
    }
}

impl NumbatEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.basking_count > 0
            && self.licking_count == 0
            && self.digging_count == 0
        {
            return "basking the cold off its stripes";
        }
        if self.heat_shade {
            return "shade-resting under the hollow logs";
        }
        if self.dashing_count > 0 {
            return "dashing for the hollow logs";
        }
        if self.watching && self.licking_count > 0 {
            return "licking under your witness";
        }
        if self.digging_count > 0 {
            return "digging a mound breach open";
        }
        if self.licking_count > 0
            && self.waiting_count > 0
        {
            return "licking, others waiting at spacing";
        }
        if self.licking_count > 0 {
            return "tongue-licking a termite gallery";
        }
        if self.listening_count > 0 {
            return "sniffing and ear-flicking at a mound";
        }
        if self.waiting_count > 0 {
            return "waiting at spacing for a gallery";
        }
        if self.tracking_count > 0 {
            return "scent-and-listen-tracking a mound";
        }
        if self.activity < 300 {
            return "sheltered in hollow logs for the night";
        }
        if self.out_count >= NUMBAT_GATHERING_MIN {
            return "drove out over its mound cluster";
        }
        if self.out_count > 0 {
            return "stirring toward the termites";
        }
        "waiting for the warm part of the day"
    }

    /// Board glyph at a cell: licking (`Ψ`)
    /// over listening (`≋`) over waiting
    /// (`◎`) over scent-tracking (`➤`) over
    /// shade-resting (`☼`) over adult (`♞`)
    /// over young-at-foot (`♙`) over joey
    /// (`▪`) over activity rich mound (`✜`) over
    /// mound (`✚`) over clean breaches (`☠`)
    /// over home log (`⌘`) over open log
    /// (`⌂`) over strong scent (`∿`). The
    /// sheltering are not drawn.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(d) = self.at(point) {
            return Some(match d.behavior {
                NumbatBehavior::Digging => '⚒',
                NumbatBehavior::Licking => 'ϟ',
                NumbatBehavior::Listening => '≋',
                NumbatBehavior::Waiting => '◎',
                NumbatBehavior::Tracking => '➤',
                NumbatBehavior::Dashing => '»',
                NumbatBehavior::Basking => '☀',
                NumbatBehavior::ShadeResting => '☼',
                _ => match d.stage {
                    NumbatStage::Adult => '♜',
                    NumbatStage::Juvenile => '♟',
                    NumbatStage::Joey => '▪',
                },
            });
        }
        let stock = self.mound_at(point);
        if stock >= NUMBAT_MOUND_RICH
            && self.termite_activity_at(point)
                >= NUMBAT_ACTIVE_AT
        {
            return Some('⬢');
        }
        if stock >= NUMBAT_MOUND_MIN {
            return Some('▲');
        }
        if self.breach_at(point) >= NUMBAT_BREACH_OPEN {
            return Some('△');
        }
        if self.is_home_log(point)
            && self.log_at(point) >= NUMBAT_LOG_OPEN
        {
            return Some('╬');
        }
        if self.log_at(point) >= NUMBAT_LOG_OPEN {
            return Some('═');
        }
        if self.scent_at(point) >= NUMBAT_SCENT_MIN + 2 {
            return Some('∿');
        }
        None
    }

    /// The colour a numbat actually shows: the
    /// blaze flares while licking and
    /// listening, paler in shade.
    const fn shown_color(numbat: &Numbat) -> (u8, u8, u8) {
        let (r, g, b) = numbat.coat.color();
        match numbat.behavior {
            NumbatBehavior::Licking
            | NumbatBehavior::Digging
            | NumbatBehavior::Basking => (
                r.saturating_add(45),
                g.saturating_add(32),
                b.saturating_add(18),
            ),
            NumbatBehavior::Waiting => (
                r.saturating_add(35),
                g.saturating_add(28),
                b.saturating_add(32),
            ),
            NumbatBehavior::ShadeResting => (
                r.saturating_add(45),
                g.saturating_add(42),
                b.saturating_add(40),
            ),
            _ => (r, g, b),
        }
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(d) = self.at(point) {
            return Some(Self::shown_color(&d));
        }
        let stock = self.mound_at(point);
        if stock >= NUMBAT_MOUND_MIN {
            return Some(if self.termite_activity_at(point) >= NUMBAT_ACTIVE_AT
            {
                (196, 116, 52)
            } else {
                (168, 124, 78)
            });
        }
        if self.breach_at(point) >= NUMBAT_LOG_OPEN {
            return Some((214, 196, 164));
        }
        if self.log_at(point) >= NUMBAT_LOG_OPEN {
            return Some(if self.is_home_log(point) {
                (146, 104, 64)
            } else {
                (118, 88, 58)
            });
        }
        if self.scent_at(point) >= NUMBAT_SCENT_MIN + 2 {
            return Some((186, 152, 96));
        }
        None
    }

    /// Web/screenshot wash: shown colour over a
    /// numbat (deepest mid-lick), rust over
    /// mounds (deeper as they surface), breach
    /// white over cleaned breaches, earth over
    /// logs, a faint trail over the scent
    /// plume. Same model both renderers; the
    /// sheltering wash nothing —
    /// vanished.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(d) = self.at(point) {
            if matches!(
                d.behavior,
                NumbatBehavior::Licking
                    | NumbatBehavior::Digging
                    | NumbatBehavior::Basking
                    | NumbatBehavior::Listening
                    | NumbatBehavior::Waiting
            ) {
                return Some((Self::shown_color(&d), 0.55));
            }
            let alpha = match d.stage {
                NumbatStage::Adult => 0.42,
                NumbatStage::Juvenile => 0.32,
                NumbatStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&d), alpha));
        }
        let stock = self.mound_at(point);
        if stock >= 2 {
            let activity = self.termite_activity_at(point);
            let color = if activity >= NUMBAT_ACTIVE_AT {
                (196, 116, 52)
            } else {
                (168, 124, 78)
            };
            return Some((
                color,
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let breaches = self.breach_at(point);
        if breaches >= NUMBAT_BREACH_OPEN {
            return Some((
                (214, 196, 164),
                f32::from(breaches).mul_add(0.03, 0.04),
            ));
        }
        let log = self.log_at(point);
        if log >= 3 {
            let color = if self.is_home_log(point) {
                (146, 104, 64)
            } else {
                (118, 88, 58)
            };
            return Some((
                color,
                f32::from(log).mul_add(0.03, 0.04),
            ));
        }
        let scent = self.scent_at(point);
        if scent >= NUMBAT_SCENT_MIN {
            return Some((
                (186, 152, 96),
                f32::from(scent).mul_add(0.02, 0.02),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "numbat {} · {} adult · {} out · {} digging · {} licking · {} waiting · {} listening · {} tracking · {} basking · {} sheltering · {} dashing · {} shade-resting · {} young-at-foot · {} joey ({} clinging) · {} rich mound(s) ({} site(s), {} breach(es) open) · {} open log(s) ({} home) · scent {} cell(s) · warmth {} · fat {} · heat {} (cooling {}/100t) · confidence {} · cohesion {} [F25]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.digging_count,
            self.licking_count,
            self.waiting_count,
            self.listening_count,
            self.tracking_count,
            self.basking_count,
            self.sheltering_count,
            self.dashing_count,
            self.shade_count,
            self.juveniles,
            self.joeys,
            self.clinging_count,
            self.rich_mounds,
            self.mound_cells,
            self.breach_cells,
            self.open_logs,
            self.home_logs,
            self.scent_cells,
            self.mean_warmth,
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
        if self.witnessed_bouts >= 2 && self.gatherings >= 1 {
            "Termite Keeper"
        } else if self.witnessed_bouts >= 1 {
            "Gallery Witness"
        } else if self.witnessed_emergences >= 1
            || self.breaches_opened >= 3
        {
            "Breach Watcher"
        } else if self.gatherings >= 1 || self.lick_bouts >= 3
        {
            "Mound Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Stripe Spotter"
        } else {
            "Log Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "numbat: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} mound(s) found, {} dig(s) ({} breach(es) opened), {} lick bout(s) ({} witnessed +{} pts), {} lick(s), {} mound(s) hollowed, {} regrown, {} listen(s) ({} sniff(s), {} ear-flick(s)), {} yield(s), {} shelter rest(s), {} alarm(s) ({} dash(es), {} re-emerge(s)), {} foraging tick(s), {} tracking tick(s), {} digging tick(s), {} licking tick(s), {} waiting tick(s), {} basking tick(s), {} sheltering tick(s), {} clinging tick(s), {} shade session(s), {} bask session(s), {} scent tick(s) under head, peak {} adult / {} out / {} digging / {} licking / {} basking / {} sheltering / {} dashing, peak cohesion {}, peak confidence {}, warmth {}, fat {} stored / {} burned, {} joey hide(s) — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.mounds_found,
            self.dig_bouts,
            self.breaches_opened,
            self.lick_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.licks_taken,
            self.mounds_hollowed,
            self.mounds_regrown,
            self.listens,
            self.sniffs,
            self.ear_flicks,
            self.yields,
            self.shelter_rests,
            self.alarms,
            self.dashes,
            self.reemergences,
            self.foraging_ticks,
            self.tracking_ticks,
            self.digging_ticks,
            self.licking_ticks,
            self.waiting_ticks,
            self.basking_ticks,
            self.sheltering_ticks,
            self.clinging_ticks,
            self.shade_sessions,
            self.bask_sessions,
            self.head_scent_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_digging,
            self.peak_licking,
            self.peak_basking,
            self.peak_sheltering,
            self.peak_dashing,
            self.peak_cohesion,
            self.peak_confidence,
            self.mean_warmth,
            self.fat_stored,
            self.fat_burned,
            self.joey_hides,
            self.rank(),
        )]
    }

}

impl Game {
    /// Grow the landscape stack and size the
    /// numbat fields if they are stale.
    pub fn ensure_numbat(&mut self) {
        self.ensure_devil();
        self.numbat
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the numbat marks (`F25`; every
    /// letter, symbol, and F1–F24 are taken),
    /// with audio, narration,
    /// and chat confirmation like every view
    /// verb.
    pub fn toggle_numbat_view(&mut self) -> bool {
        self.ensure_numbat();
        let view = self.numbat.toggle_view();
        self.emit_audio(AudioEvent::Numbat {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Numbat,
            if view {
                format!(
                    "Numbat view on: {}, {} adult(s) ({} out, {} digging, {} licking, {} waiting, {} listening, {} tracking, {} basking, {} sheltering, {} dashing, {} shade-resting), {} young-at-foot, {} joey(s) ({} clinging), {} rich mound(s), {} open log(s) ({} home), warmth {}, confidence {}, cohesion {}; witness a lick bout from three to seven cells off and it pays, crowding the drove dashes everyone into the hollow logs and pays nothing",
                    self.numbat.display_state(),
                    self.numbat.adults,
                    self.numbat.out_count,
                    self.numbat.digging_count,
                    self.numbat.licking_count,
                    self.numbat.listening_count,
                    self.numbat.waiting_count,
                    self.numbat.tracking_count,
                    self.numbat.basking_count,
                    self.numbat.sheltering_count,
                    self.numbat.dashing_count,
                    self.numbat.shade_count,
                    self.numbat.juveniles,
                    self.numbat.joeys,
                    self.numbat.clinging_count,
                    self.numbat.rich_mounds,
                    self.numbat.open_logs,
                    self.numbat.home_logs,
                    self.numbat.mean_warmth,
                    self.numbat.confidence,
                    self.numbat.cohesion,
                )
            } else {
                "Numbat view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Numbat: drove marks {} (F25 toggles; the drove follows the termites through the warm day, digging mounds open and licking galleries while others wait at spacing, basking off cold mornings and sheltering in hollow logs at night — witness the licking from three to seven cells off, never crowd the drove).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Numbat tick (see `numbat.rs`): the drove
    /// over the final flora and water. Runs
    /// after devil, before the
    /// Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every numbat event narrated"
    )]
    pub fn update_numbat(&mut self) {
        if self.state != GameState::Playing
            || !NumbatEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_numbat();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = NumbatFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.numbat.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        for event in events {
            match event {
                NumbatEvent::Matured {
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
                            format!("numbat +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the daylight",
                                coat.name()
                            )
                        },
                    );
                },
                NumbatEvent::Emerged {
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
                            format!("numbat EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        if witnessed {
                            format!(
                                "A {} joey let go of its mother and came to foot under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey let go and came to foot to shadow her",
                                coat.name()
                            )
                        },
                    );
                },
                NumbatEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "numbat DROVE OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "{out_count} numbats are out together over their mound cluster, cohesion {cohesion}"
                        ),
                    );
                },
                NumbatEvent::MoundFound { stock } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 4,
                        detail: stock.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "A fresh termite mound of stock {stock} stands somewhere on the dry ground; its colony is already rising toward the surface"
                        ),
                    );
                },
                NumbatEvent::DiggingStarted { coat } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 4,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "The {} set its foreclaws to a sealed mound, digging the breach open",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::MoundBreached { coat } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 4,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "The breach opened under the {}; the tongue can work the gallery now",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::LickingStarted { coat } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 4,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "The {}, tongue in the gallery, settled to lick; witness the bout from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::BoutWitnessed {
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
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("numbat GALLERY +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "You witnessed the {} lick a mound of richness {richness} in {licks} lick(es) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::BoutDone {
                    coat,
                    licks,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 4,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "The {} finished a lick bout, {licks} lick(es) into a mound of richness {richness}; the next in line waits at spacing",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::MoundHollowed { coat } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "A mound hollowed out under the {}; the breach will reseal and the colony regrow",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::Listen { coat, sniff } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 0,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        if sniff {
                            format!(
                                "A {} sniffed at the mound, reading the colony",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} ear-flicked at the mound, listening to the gallery",
                                coat.name()
                            )
                        },
                    );
                },
                NumbatEvent::Yielded { coat } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 2,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "The {} yielded the mound to a bigger numbat and fell back to spacing",
                            coat.name()
                        ),
                    );
                },
                NumbatEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "numbat DASH".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "{count} numbat(s) dashed for the hollow logs and vanished inside; crowding pays nothing — witness the licking from three to seven cells off"
                        ),
                    );
                },
                NumbatEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "{count} numbat(s) re-emerged and resumed as if nothing happened"
                        ),
                    );
                },
                NumbatEvent::ScentHit { strength } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        "You crossed a termite scent plume; an active mound lies upwind"
                            .to_string(),
                    );
                },
                NumbatEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "{count} numbat(s) settled into hollow-log shade against the midday heat"
                        ),
                    );
                },
                NumbatEvent::Basking { count } => {
                    self.emit_audio(AudioEvent::Numbat {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Numbat,
                        format!(
                            "{count} numbat(s) basking in the sun against the frost; warming up is slow"
                        ),
                    );
                },
                NumbatEvent::Born { .. } => {},
            }
        }
    }
}
