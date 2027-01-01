//! Echidna Engine: the beak finally
//! tastes the electric dark, and the
//! tongue does the rest.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the burrow and mob engines
//! hold together — a wombat plugging its
//! door with a rump, a kangaroo mob
//! hopping and boxing — but `echidna`
//! appeared in no engine, and nothing in
//! the game lived the way an echidna
//! lives. Nothing shuffled slowly from
//! ant mound to termite mound, tore the
//! crust open with its claws, and
//! flicked a long sticky tongue in and
//! out faster than the eye can count.
//! Nothing found that mound in total
//! darkness by the faint electric fields
//! of the prey inside it. Nothing, when
//! startled, simply stopped being an
//! animal and became a ball of spines.
//! And no puggle rode in a temporary
//! pouch, hatched from an egg laid by a
//! mammal, because only monotremes do
//! that and the game had none foraging.
//!
//! The Echidna Engine puts the mounds in:
//!
//! * **Mounds are the resource.** Ant and
//!   termite mounds (`▲`) hold a stock of
//!   prey. Echidnas shuffle slowly
//!   between them, tear a mound open
//!   (`✚`), and tongue-flick (`≋`) in a
//!   rapid bout that drains the stock
//!   flick by flick. A drained mound is
//!   left alone and slowly rebuilds while
//!   rested; torn mounds leave dig pits
//!   (`◌`) that soften the ground as easy
//!   going. A mound worked to nothing is
//!   a lesson, not a farm.
//! * **Electroreception.** The beak is
//!   studded with electroreceptors, so an
//!   echidna homes to the *richest* mound
//!   within sense range even in darkness —
//!   and the sense reaches further at
//!   night, when the prey's fields stand
//!   out against a quiet world. Night is
//!   not a penalty here; it is the
//!   echidna's element, and a witnessed
//!   bout after dark pays a bonus.
//! * **The spine ball.** Sprint within
//!   five cells or crowd within two and
//!   every foraging echidna curls —
//!   nose tucked, spines out, anchored
//!   into the soil (`✺`) — immobile and
//!   effectively invulnerable for a long
//!   while, then uncurls (`✻`) and
//!   resumes as if nothing happened.
//!   This is not the pangolin's guarded
//!   curl and not the hedgehog's startle:
//!   nobody guards the ball, the bout it
//!   interrupted is simply lost, and
//!   crowding pays nothing, ever.
//! * **The puggle.** Mothers carry a
//!   puggle in a temporary pouch that
//!   forms for the season, her belly
//!   draining while it grows; it emerges
//!   at foot when its spines come in,
//!   matures, and inherits her coat and
//!   rank. Egg-laying mammal flavour runs
//!   through the naming: this is a
//!   monotreme, and proud of it.
//! * **Witness the tongue-flick.** Stay
//!   three to seven cells off, not
//!   sprinting, while three or more are
//!   out foraging and tongue-flicking and
//!   a flicking bout (or an uncurl)
//!   completes, and it pays, scaled by
//!   those out, the mound's richness and
//!   the flicks spent, the pouch puggles,
//!   and a night bonus. One paid
//!   witnessing per long while, and only
//!   on ground the mounds still make
//!   worth believing in.
//! * **Weather.** Heat sends them to
//!   shade and cover (`♣`) to rest the
//!   hot hours out at low activity; frost
//!   brings true hibernation torpor —
//!   echidnas are real hibernators — with
//!   a recovery that outlasts the front.
//! * **Visible.** Shufflers, tearers,
//!   tongue-flickers, the curling, the
//!   spine ball, the uncurling, mounds,
//!   dig pits, and shade cover paint in
//!   terminal, web, and screenshot; F20
//!   toggles them (F1-F19 are all taken),
//!   and the HUD segment reports the
//!   shuffle by role, its cohesion, and
//!   its confidence.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same night
//! always raises the same shuffle, in
//! terminal, web, screenshot, and replay.
//! No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most echidnas (all stages) alive at once.
pub const ECHIDNA_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const ECHIDNA_ADULT_CAP: usize = 12;
/// Ticks a puggle rides in the pouch.
pub const ECHIDNA_PUGGLE_TICKS: u32 = 1_200;
/// Ticks a young-at-foot grows to adult.
pub const ECHIDNA_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const ECHIDNA_ADULT_TICKS: u32 = 6_000;
/// Ticks between slow shuffling steps:
/// echidnas are in no hurry, ever.
pub const ECHIDNA_STEP_TICKS: u64 = 8;
/// Ticks tearing a mound crust open.
pub const ECHIDNA_TEAR_TICKS: u32 = 24;
/// Ticks one tongue-flicking bout lasts
/// if the mound holds out that long.
pub const ECHIDNA_BOUT_TICKS: u32 = 64;
/// Ticks between individual tongue
/// flicks inside a bout: rapid-fire.
pub const ECHIDNA_FLICK_TICKS: u64 = 4;
/// Witness ticks three-to-seven cells
/// from the centroid that earn payout.
pub const ECHIDNA_WITNESS_TICKS: u32 = 20;
/// Echidnas out together that make a
/// gathering.
pub const ECHIDNA_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const ECHIDNA_GATHERING_COOLDOWN: u32 = 900;
/// Ticks curling up into the spine ball.
pub const ECHIDNA_CURLING_TICKS: u32 = 12;
/// Base ticks spent curled in the spine
/// ball before uncurling begins; rank
/// stretches it so the shuffle does not
/// uncurl all at once.
pub const ECHIDNA_CURLED_TICKS: u32 = 150;
/// Ticks uncurling, spines relaxing,
/// before foraging resumes.
pub const ECHIDNA_UNCURL_TICKS: u32 = 30;
/// Ticks after an alarm before the next.
pub const ECHIDNA_ALARM_COOLDOWN: u32 = 320;
/// Dig-pit strength that rewards the head.
pub const ECHIDNA_PIT_MIN: u8 = 4;
/// Field strength cap.
pub const ECHIDNA_MAX: u8 = 9;
/// Mound stock worth tearing open.
pub const ECHIDNA_MOUND_FLICK_MIN: u8 = 3;
/// Mound stock that reads as rich.
pub const ECHIDNA_MOUND_RICH: u8 = 5;
/// Most ant/termite mounds seeded.
pub const ECHIDNA_MOUND_CAP: u32 = 12;
/// Most shade-cover cells seeded.
pub const ECHIDNA_COVER_CAP: u32 = 8;
/// Base points a witnessed bout pays.
pub const ECHIDNA_BOUT_POINTS: u32 = 12;
/// Anti-farm gate: one paid witnessing
/// per long while.
pub const ECHIDNA_PAID_COOLDOWN: u32 = 900;
/// Ticks of hibernation-torpor recovery
/// after frost: echidnas are real
/// hibernators and wake up slowly.
pub const ECHIDNA_TORPOR_RECOVERY: u32 = 600;
/// Breeding cycle length.
pub const ECHIDNA_BREEDING_TICKS: u64 = 1_800;
/// Belly cap.
pub const ECHIDNA_BELLY_MAX: u8 = 9;
/// Ground confidence a witnessed bout
/// needs before it pays: rich mounds
/// and echidnas out say the ground is
/// worth foraging.
pub const ECHIDNA_CONFIDENCE_MIN: u32 = 200;
/// Electroreception range by day.
pub const ECHIDNA_SENSE_DAY: u32 = 7;
/// Electroreception range at twilight.
pub const ECHIDNA_SENSE_TWILIGHT: u32 = 9;
/// Electroreception range at night: the
/// beak hears furthest in the dark.
pub const ECHIDNA_SENSE_NIGHT: u32 = 12;

/// The five coats of the shuffle, common
/// to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum EchidnaCoat {
    #[default]
    ShortBeaked,
    LongBeaked,
    WesternLongBeaked,
    PaleSpined,
    Golden,
}

impl EchidnaCoat {
    pub const ALL: [Self; 5] = [
        Self::ShortBeaked,
        Self::LongBeaked,
        Self::WesternLongBeaked,
        Self::PaleSpined,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ShortBeaked => "short-beaked echidna",
            Self::LongBeaked => "long-beaked echidna",
            Self::WesternLongBeaked => {
                "western long-beaked echidna"
            },
            Self::PaleSpined => "pale-spined echidna",
            Self::Golden => "golden echidna",
        }
    }

    /// Coat colour (r, g, b): spine browns
    /// through to the rare golden.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::ShortBeaked => (120, 95, 70),
            Self::LongBeaked => (95, 75, 60),
            Self::WesternLongBeaked => (140, 110, 80),
            Self::PaleSpined => (205, 185, 150),
            Self::Golden => (232, 190, 90),
        }
    }

    /// Snuffle pitch as a MIDI-ish note:
    /// the golden snuffles high, the
    /// long-beaked low.
    #[must_use]
    pub const fn snuffle_note(self) -> u8 {
        match self {
            Self::ShortBeaked => 50,
            Self::LongBeaked => 44,
            Self::WesternLongBeaked => 47,
            Self::PaleSpined => 56,
            Self::Golden => 62,
        }
    }

    /// Points one witnessed tongue-flick
    /// bout by this coat earns before
    /// scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::ShortBeaked => 7,
            Self::LongBeaked => 10,
            Self::WesternLongBeaked => 12,
            Self::PaleSpined => 14,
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
            1..=3 => Self::PaleSpined,
            4..=7 => Self::WesternLongBeaked,
            8..=12 => Self::LongBeaked,
            _ => Self::ShortBeaked,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum EchidnaStage {
    /// In the temporary pouch, hatched
    /// from an egg: the puggle.
    #[default]
    Puggle,
    /// Young at foot, spines in, shuffling
    /// beside mother.
    Juvenile,
    Adult,
}

impl EchidnaStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Puggle => "puggle",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "echidna",
        }
    }
}

/// What one echidna is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum EchidnaBehavior {
    #[default]
    Resting,
    /// Shuffling slowly between mounds,
    /// beak sweeping the ground.
    Shuffling,
    /// Tearing a mound crust open with
    /// the claws.
    Tearing,
    /// Tongue-flicking into the torn
    /// mound, draining its stock.
    TongueFlicking,
    /// Curling up: nose tucking, spines
    /// rising.
    Curling,
    /// The spine ball: immobile, spines
    /// out, anchored into the soil.
    Curled,
    /// Uncurling: spines relaxing, beak
    /// reappearing.
    Uncurling,
    /// Resting in shade cover against
    /// the heat.
    ShadeRest,
    /// Hibernation torpor.
    Torpor,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Echidna {
    pub pos: Point,
    pub coat: EchidnaCoat,
    pub stage: EchidnaStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male:
    /// the females carry the puggles.
    pub male: bool,
    /// Shuffle rank, higher leads: puggles
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: EchidnaBehavior,
    /// Belly load: tongue-flicking fills
    /// it, the pouch drains it.
    pub belly: u8,
    /// Mound this echidna is working or
    /// shuffling toward.
    pub target: Point,
    /// Ticks left tearing the mound open.
    pub tear_ticks_left: u32,
    /// Ticks left in a tongue-flick bout.
    pub bout_ticks_left: u32,
    /// Flicks spent in the current bout.
    pub bout_flicks: u32,
    /// Mound stock when the bout began:
    /// its richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this echidna next
    /// tears a mound open.
    pub bout_timer: u32,
    /// Ticks left curling / curled /
    /// uncurling, by state.
    pub curl_ticks: u32,
    /// Lifetime curls into the spine ball.
    pub curl_total: u32,
    /// Lifetime tongue flicks.
    pub flick_total: u32,
    /// Lifetime completed bouts.
    pub bout_total: u32,
}

impl Default for Echidna {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: EchidnaCoat::default(),
            stage: EchidnaStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: EchidnaBehavior::default(),
            belly: 5,
            target: Point::default(),
            tear_ticks_left: 0,
            bout_ticks_left: 0,
            bout_flicks: 0,
            bout_richness: 0,
            bout_timer: 240,
            curl_ticks: 0,
            curl_total: 0,
            flick_total: 0,
            bout_total: 0,
        }
    }
}

/// Landscape snapshots one echidna tick
/// reads.
#[derive(Clone, Copy)]
pub struct EchidnaFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl EchidnaFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Mound-ground strength of one cell.
///
/// Dry, firm ground with some cover is
/// home: ant and termite mounds stand,
/// shade rests in the scrub, and the
/// shuffle can anchor its spines in the
/// soil. Standing water drowns a mound
/// and flame is nothing to an echidna.
#[must_use]
pub fn echidna_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 1 {
        return 0;
    }
    let score = 6 + i32::from(density) / 2 - i32::from(moisture) / 2;
    u8::try_from(score.clamp(0, i32::from(ECHIDNA_MAX)))
        .unwrap_or(ECHIDNA_MAX)
}

/// How readily the shuffle is out,
/// permille.
///
/// Echidnas forage by night and twilight
/// first — the beak's electroreception
/// needs no light at all — and still
/// shuffle out on a cool day, unlike the
/// strictly nocturnal engines. Heatwave
/// thins them toward the shade; frost
/// shuts the shuffle down outright into
/// hibernation.
#[must_use]
pub const fn echidna_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 950,
        Front::LeafFall | Front::Fog => 900,
        Front::Rain => 750,
        Front::Heatwave | Front::Gale => 450,
        Front::Storm => 300,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dawn | SunPhase::Dusk => 950,
        SunPhase::Day => 400,
    };
    front_share * phase_share / 1_000
}

/// How far the beak's electroreception
/// reaches in this light: furthest at
/// night, when the prey's faint fields
/// stand out against a quiet world.
#[must_use]
pub const fn echidna_sense_range(phase: SunPhase) -> u32 {
    match phase {
        SunPhase::Night => ECHIDNA_SENSE_NIGHT,
        SunPhase::Dawn | SunPhase::Dusk => ECHIDNA_SENSE_TWILIGHT,
        SunPhase::Day => ECHIDNA_SENSE_DAY,
    }
}

/// How strongly one mound calls to the
/// beak: stock first, distance second.
/// A rich mound further off out-calls a
/// poor one underfoot, which is the
/// whole point of tasting electricity.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock is a u8 and dist is clamped"
)]
pub const fn echidna_mound_call(stock: u8, dist: u32) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 10 - (clamped as i32)
}

/// Whether the head provokes the curl.
///
/// Sprinting past within five cells or
/// creeping within two reads as a
/// predator: every foraging echidna
/// curls into its spine ball and waits
/// it out. A quiet player three to seven
/// cells from the centroid, not
/// sprinting, is tolerated and can
/// witness the tongue-flicking.
#[must_use]
pub const fn echidna_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the echidna engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EchidnaEvent {
    /// A puggle hatched into a pouch.
    Born { coat: EchidnaCoat },
    /// A young-at-foot matured.
    Matured {
        coat: EchidnaCoat,
        witnessed: bool,
        points: u32,
    },
    /// A puggle came out of the pouch at
    /// foot, witnessed or not.
    Emerged {
        coat: EchidnaCoat,
        witnessed: bool,
        points: u32,
    },
    /// The shuffle out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// An echidna tore a mound open.
    TearingStarted { coat: EchidnaCoat },
    /// A witnessed tongue-flick bout paid.
    BoutWitnessed {
        coat: EchidnaCoat,
        out_count: u32,
        flicks: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or
    /// unpaid: the mound is poorer.
    BoutDone {
        coat: EchidnaCoat,
        flicks: u32,
        richness: u8,
    },
    /// A mound was flicked to nothing.
    MoundDepleted { coat: EchidnaCoat },
    /// The alarm: everyone curls.
    Alarm { count: u32 },
    /// Spine balls formed, spines out.
    Curled { count: u32 },
    /// An echidna uncurled and resumed,
    /// witnessed or not.
    Uncurled {
        coat: EchidnaCoat,
        witnessed: bool,
        points: u32,
    },
    /// Heat sent the shuffle to shade.
    ShadeRest { count: u32 },
    /// Frost hibernation took the shuffle.
    Torpor { count: u32 },
    /// The head crossed soft dig pits.
    PitHit { strength: u8 },
}

/// The shuffle's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/torpor/pit latches, like neighbouring engines"
)]
#[serde(default)]
pub struct EchidnaEngine {
    /// Echidna marks visible (F20
    /// toggles). Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Mound-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Ant/termite mound stock per cell:
    /// drained flick by flick, rebuilding
    /// while rested.
    pub mounds: Vec<u8>,
    /// Mound stock ceiling per cell: what
    /// a rested mound rebuilds toward.
    pub mound_base: Vec<u8>,
    /// Shade-cover strength per cell:
    /// scrub and hollow logs.
    pub cover: Vec<u8>,
    /// Dig pits per cell: torn mounds
    /// soften the ground, fading slowly.
    pub pits: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Echidna>,
    /// Whether the founding shuffle seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub puggles: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Echidnas currently out foraging.
    pub out_count: u32,
    /// Shuffling plus tearing: foraging
    /// that is not yet tongue-flicking.
    pub foraging_count: u32,
    pub shuffling_count: u32,
    pub tearing_count: u32,
    pub flicking_count: u32,
    pub curling_count: u32,
    pub curled_count: u32,
    pub uncurling_count: u32,
    pub shade_count: u32,
    /// Puggles currently riding in a pouch.
    pub pouch_count: u32,
    /// Echidnas curling or curled.
    pub alarmed_count: u32,
    /// Shuffle cohesion permille: share of
    /// the grown shuffle within seven
    /// cells of the centroid.
    pub cohesion: u32,
    /// Ground confidence permille, from
    /// rich mounds and those out.
    pub confidence: u32,
    /// Shuffle centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Witness ticks kept toward a payoff.
    pub witness_ticks: u32,
    /// Ticks of hibernation recovery left.
    pub torpor_recovery: u32,
    /// Whether a bout/uncurl is being
    /// witnessed beside the head.
    pub watching: bool,
    /// Whether heat has sent the shuffle
    /// to shade this tick.
    pub heat_shade: bool,
    /// Dig-pit strength under the head.
    pub head_pit: u8,
    /// Rich-mound cells as of last tick.
    pub rich_mounds: u32,
    pub mound_cells: u32,
    pub cover_cells: u32,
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
    pub tears: u32,
    pub tongue_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub flicks: u32,
    pub mound_depletions: u32,
    pub alarms: u32,
    pub curls: u32,
    pub uncurls: u32,
    pub witnessed_uncurls: u32,
    pub foraging_ticks: u32,
    pub flicking_ticks: u32,
    pub pouch_ticks: u32,
    pub shade_rests: u32,
    pub torpors: u32,
    pub head_pit_ticks: u32,
    pub peak_flicking: u32,
    pub peak_foraging: u32,
    pub peak_curled: u32,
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
    was_shade: bool,
    was_torpor: bool,
    was_on_pits: bool,
}

impl Default for EchidnaEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            mounds: Vec::new(),
            mound_base: Vec::new(),
            cover: Vec::new(),
            pits: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            puggles: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            foraging_count: 0,
            shuffling_count: 0,
            tearing_count: 0,
            flicking_count: 0,
            curling_count: 0,
            curled_count: 0,
            uncurling_count: 0,
            shade_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            witness_ticks: 0,
            torpor_recovery: 0,
            watching: false,
            heat_shade: false,
            head_pit: 0,
            rich_mounds: 0,
            mound_cells: 0,
            cover_cells: 0,
            pit_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            tears: 0,
            tongue_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            flicks: 0,
            mound_depletions: 0,
            alarms: 0,
            curls: 0,
            uncurls: 0,
            witnessed_uncurls: 0,
            foraging_ticks: 0,
            flicking_ticks: 0,
            pouch_ticks: 0,
            shade_rests: 0,
            torpors: 0,
            head_pit_ticks: 0,
            peak_flicking: 0,
            peak_foraging: 0,
            peak_curled: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            peak_confidence: 0,
            toggles: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            paid_gate: 0,
            was_shade: false,
            was_torpor: false,
            was_on_pits: false,
        }
    }
}

/// Deterministic cell hash: same night,
/// same shuffle.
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

impl EchidnaEngine {
    /// Modes where the floor is a shared
    /// arena (same set as the other
    /// landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay
    /// kept, fields re-sized and the
    /// founding shuffle re-seeded on the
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
        self.mounds = vec![0; cells];
        self.mound_base = vec![0; cells];
        self.cover = vec![0; cells];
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
    pub fn mound_at(&self, point: Point) -> u8 {
        self.field_at(&self.mounds, point)
    }

    #[must_use]
    pub fn cover_at(&self, point: Point) -> u8 {
        self.field_at(&self.cover, point)
    }

    #[must_use]
    pub fn pit_at(&self, point: Point) -> u8 {
        self.field_at(&self.pits, point)
    }

    /// Whether the mark at a cell reads
    /// through flora (adults, and any
    /// tearing, tongue-flick, or spine
    /// display).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == EchidnaStage::Adult
                || matches!(
                    s.behavior,
                    EchidnaBehavior::Tearing
                        | EchidnaBehavior::TongueFlicking
                        | EchidnaBehavior::Curling
                        | EchidnaBehavior::Curled
                        | EchidnaBehavior::Uncurling
                )
        })
    }

    /// The individual at a cell, adults
    /// first. A puggle in the pouch rides
    /// at its mother's cell and is not
    /// shown separately; a hibernating
    /// echidna is not shown either — its
    /// shade cover is.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Echidna> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != EchidnaBehavior::Pouch
                    && s.behavior != EchidnaBehavior::Torpor
            })
            .max_by_key(|s| match s.stage {
                EchidnaStage::Adult => 2,
                EchidnaStage::Juvenile => 1,
                EchidnaStage::Puggle => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: EchidnaCoat,
        stage: EchidnaStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and shuffle rank. Higher ranks work
    /// a mound sooner and stay curled
    /// longer.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: EchidnaCoat,
        stage: EchidnaStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < ECHIDNA_POPULATION_CAP {
            self.population.push(Echidna {
                pos,
                coat,
                stage,
                male,
                rank,
                target: pos,
                bout_timer: 60
                    + u32::from(9u8.saturating_sub(rank)) * 35,
                ..Echidna::default()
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
        let strength = strength.min(ECHIDNA_MAX);
        match which {
            0 => {
                if let Some(cell) = self.mounds.get_mut(idx) {
                    *cell = strength;
                }
                if let Some(cell) = self.mound_base.get_mut(idx) {
                    *cell = (*cell).max(strength);
                }
            },
            1 => {
                if let Some(cell) = self.cover.get_mut(idx) {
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

    /// Stage an ant/termite mound directly.
    pub fn add_mound(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage shade cover directly.
    pub fn add_cover(&mut self, pos: Point, strength: u8) {
        self.stage_field(1, pos, strength);
    }

    /// Stage a dig pit directly.
    pub fn add_pit(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / ECHIDNA_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &EchidnaFields<'_>, idx: usize) -> u8 {
        echidna_habitat_strength(
            EchidnaFields::get(fields.depth, idx),
            EchidnaFields::get(fields.moisture, idx),
            EchidnaFields::get(fields.density, idx),
            EchidnaFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Echidna> {
        self.population
            .iter()
            .filter(|s| s.stage == EchidnaStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and
    /// the leader's rank from the grown
    /// shuffle.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Echidna> = self
            .population
            .iter()
            .filter(|s| s.stage != EchidnaStage::Puggle)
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

    /// Seed the mounds and shade cover
    /// spaced over the best dry ground,
    /// then the founding shuffle around
    /// the home mound, puggles in pouches,
    /// so the shuffle is visible from the
    /// first minute.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &EchidnaFields<'_>) {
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
                        9u8.saturating_sub(EchidnaFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x0EC1),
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
        // The home mound first, rich, then
        // the rest spaced over the ground
        // the shuffle can taste.
        let mut mound_points = vec![home];
        self.add_mound(home, 9);
        for &(_, idx) in &ranked {
            if mound_points.len()
                >= usize::try_from(ECHIDNA_MOUND_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if mound_points
                .iter()
                .any(|&m| manhattan(m, point) < 3)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0EC2);
            self.add_mound(
                point,
                5 + u8::try_from(roll % 5).unwrap_or(0),
            );
            mound_points.push(point);
        }
        let mut cover_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if cover_points.len()
                >= usize::try_from(ECHIDNA_COVER_CAP).unwrap_or(8)
            {
                break;
            }
            let point = self.point_of(idx);
            if mound_points.contains(&point)
                || cover_points
                    .iter()
                    .any(|&m| manhattan(m, point) < 4)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0EC3);
            self.add_cover(
                point,
                6 + u8::try_from(roll % 4).unwrap_or(0),
            );
            cover_points.push(point);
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
            EchidnaStage::Adult,
            EchidnaStage::Adult,
            EchidnaStage::Adult,
            EchidnaStage::Adult,
            EchidnaStage::Adult,
            EchidnaStage::Adult,
            EchidnaStage::Juvenile,
            EchidnaStage::Juvenile,
            EchidnaStage::Puggle,
            EchidnaStage::Puggle,
            EchidnaStage::Puggle,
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
                cell_hash(self.seed, point.x, point.y, 0x0EC4);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Echidna {
                pos: point,
                coat: EchidnaCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                target: home,
                belly: 4 + u8::try_from(roll % 5).unwrap_or(0),
                behavior: if *stage == EchidnaStage::Puggle {
                    EchidnaBehavior::Pouch
                } else {
                    EchidnaBehavior::Shuffling
                },
                bout_timer: 30
                    + u32::try_from(i.min(9)).unwrap_or(9) * 35,
                ..Echidna::default()
            });
        }
        self.refresh_metrics();
    }
}

impl EchidnaEngine {
    /// Whether this echidna is out right
    /// now: grown, uncurled, and the hour
    /// is kind.
    fn is_out(&self, echidna: &Echidna) -> bool {
        echidna.stage != EchidnaStage::Puggle
            && self.activity >= 300
            && matches!(
                echidna.behavior,
                EchidnaBehavior::Shuffling
                    | EchidnaBehavior::Tearing
                    | EchidnaBehavior::TongueFlicking
                    | EchidnaBehavior::Uncurling
                    | EchidnaBehavior::Resting
            )
    }

    /// The mound the beak homes to: the
    /// strongest call — stock over
    /// distance — among mounds with stock
    /// worth tearing, within the sense
    /// range of this light. Darkness does
    /// not blind it; night extends it.
    fn sensed_mound(
        &self,
        from: Point,
        phase: SunPhase,
    ) -> Option<(Point, u8)> {
        let range = echidna_sense_range(phase);
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.mounds.iter().enumerate() {
            if stock < ECHIDNA_MOUND_FLICK_MIN {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if dist > range {
                continue;
            }
            let call = echidna_mound_call(stock, dist);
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

    /// One slow shuffle step toward a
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

    /// Ground confidence from rich mounds
    /// and those out: a stocked mound
    /// field says the ground is worth
    /// foraging in the open.
    fn refresh_confidence(&mut self) {
        self.rich_mounds = u32::try_from(
            self.mounds
                .iter()
                .filter(|&&c| c >= ECHIDNA_MOUND_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_mounds * 90
            + self.out_count * 30)
            .min(1_000);
    }

    /// One echidna tick: refresh the
    /// ground, age every stage, shuffle /
    /// tear / tongue-flick / curl /
    /// uncurl as a shuffle, rebuild the
    /// rested mounds. Deterministic
    /// throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, mounds, curl, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &EchidnaFields<'_>,
    ) -> Vec<EchidnaEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.mounds = vec![0; cells];
            self.mound_base = vec![0; cells];
            self.cover = vec![0; cells];
            self.pits = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = echidna_activity_permille(phase, front);
        self.heat_shade =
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
        // foraging/tongue-flicking (or an
        // uncurl under way among those out).
        // Ground confidence gates the payoff
        // itself, below.
        let head_dist = manhattan(head, self.centroid);
        let foraging_flicking =
            self.foraging_count + self.flicking_count;
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && (foraging_flicking >= 3
                || self.uncurling_count >= 1)
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature,
        // depart, take a puggle.
        let mut matured_now: Vec<EchidnaCoat> = Vec::new();
        let mut emerged_now: Vec<EchidnaCoat> = Vec::new();
        for echidna in &mut self.population {
            echidna.age = echidna.age.saturating_add(1);
            match echidna.stage {
                EchidnaStage::Puggle
                    if echidna.age >= ECHIDNA_PUGGLE_TICKS =>
                {
                    echidna.stage = EchidnaStage::Juvenile;
                    echidna.age = 0;
                    echidna.behavior = EchidnaBehavior::Shuffling;
                    emerged_now.push(echidna.coat);
                },
                EchidnaStage::Juvenile
                    if echidna.age >= ECHIDNA_JUVENILE_TICKS =>
                {
                    echidna.stage = EchidnaStage::Adult;
                    echidna.age = 0;
                    matured_now.push(echidna.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == EchidnaStage::Adult
                && s.age >= ECHIDNA_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == EchidnaStage::Adult)
            .count();
        if adults_now > ECHIDNA_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| s.stage == EchidnaStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - ECHIDNA_ADULT_CAP;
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
            // on ground the mounds still make
            // rich, and only through the gate.
            let witnessed = self.watching
                && self.witness_ticks >= 10
                && self.rich_mounds >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.rich_mounds * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = ECHIDNA_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(EchidnaEvent::Emerged {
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
            events.push(EchidnaEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a puggle in season:
        // an egg laid, hatched into the
        // temporary pouch, monotreme-style.
        let females = self
            .population
            .iter()
            .filter(|s| s.stage == EchidnaStage::Adult && !s.male)
            .count();
        let puggles_now = self
            .population
            .iter()
            .filter(|s| s.stage == EchidnaStage::Puggle)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < ECHIDNA_POPULATION_CAP
            && puggles_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == EchidnaStage::Adult && !s.male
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
            self.population.push(Echidna {
                pos: mother.pos,
                coat: mother.coat,
                stage: EchidnaStage::Puggle,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: EchidnaBehavior::Pouch,
                ..Echidna::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(EchidnaEvent::Born { coat: mother.coat });
        }

        // Frost hibernation and heat shade:
        // the shuffle goes quiet and stays
        // quiet.
        let torpor = self.activity == 0 && front == Front::Frost;
        if torpor && !self.was_torpor {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.torpors = self.torpors.saturating_add(1);
                self.torpor_recovery = ECHIDNA_TORPOR_RECOVERY;
                events.push(EchidnaEvent::Torpor { count });
            }
        }
        self.was_torpor = torpor;
        if self.heat_shade && !self.was_shade {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != EchidnaStage::Puggle)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.shade_rests =
                    self.shade_rests.saturating_add(1);
                events.push(EchidnaEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_shade;

        // The alarm: the nearest out echidna
        // decides whether everyone curls.
        // The bout in progress is lost; the
        // spine ball is the whole answer.
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && echidna_alarm(dist, sprinting)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let s = self.population[i];
                if s.stage != EchidnaStage::Puggle
                    && !matches!(
                        s.behavior,
                        EchidnaBehavior::Torpor
                            | EchidnaBehavior::Curling
                            | EchidnaBehavior::Curled
                            | EchidnaBehavior::ShadeRest
                    )
                {
                    count += 1;
                    let echidna = &mut self.population[i];
                    echidna.behavior = EchidnaBehavior::Curling;
                    echidna.curl_ticks = ECHIDNA_CURLING_TICKS;
                    echidna.tear_ticks_left = 0;
                    echidna.bout_ticks_left = 0;
                    echidna.curl_total =
                        echidna.curl_total.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.curls = self.curls.saturating_add(count);
                self.alarm_cooldown = ECHIDNA_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(EchidnaEvent::Alarm { count });
            }
        }

        let shuffle_out = self.activity >= 300
            && !self.heat_shade
            && self.torpor_recovery == 0;
        let stepping = self.ticks.is_multiple_of(ECHIDNA_STEP_TICKS);
        let centroid = self.centroid;
        let cover = self.cover.clone();
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == EchidnaStage::Adult && !s.male)
            .map(|s| s.pos)
            .collect();
        let mut curled_now = 0u32;
        let mut uncurled_now: Vec<EchidnaCoat> = Vec::new();
        let mut bouts_done: Vec<(EchidnaCoat, u32, u8)> =
            Vec::new();
        let mut depleted_now: Vec<EchidnaCoat> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // The spine-ball state machine runs
            // first: curling, curled with
            // spines out, uncurling, resume.
            // Immobile throughout; nothing
            // interrupts it but time.
            if s.behavior == EchidnaBehavior::Curling {
                let echidna = &mut self.population[i];
                echidna.curl_ticks =
                    echidna.curl_ticks.saturating_sub(1);
                if echidna.curl_ticks == 0 {
                    echidna.behavior = EchidnaBehavior::Curled;
                    // Rank stretches the ball so
                    // the shuffle uncurls in a
                    // stagger, not a chorus.
                    echidna.curl_ticks = ECHIDNA_CURLED_TICKS
                        + u32::from(echidna.rank) * 12;
                    curled_now += 1;
                }
                continue;
            }
            if s.behavior == EchidnaBehavior::Curled {
                let echidna = &mut self.population[i];
                echidna.curl_ticks =
                    echidna.curl_ticks.saturating_sub(1);
                if echidna.curl_ticks == 0 {
                    echidna.behavior = EchidnaBehavior::Uncurling;
                    echidna.curl_ticks = ECHIDNA_UNCURL_TICKS;
                }
                continue;
            }
            if s.behavior == EchidnaBehavior::Uncurling {
                let echidna = &mut self.population[i];
                echidna.curl_ticks =
                    echidna.curl_ticks.saturating_sub(1);
                if echidna.curl_ticks == 0 {
                    echidna.behavior = EchidnaBehavior::Shuffling;
                    self.uncurls =
                        self.uncurls.saturating_add(1);
                    uncurled_now.push(s.coat);
                }
                continue;
            }
            // Puggles ride in the pouch: pouch
            // cell is the nearest mother's
            // cell, belly growing on hers.
            if s.stage == EchidnaStage::Puggle {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let echidna = &mut self.population[i];
                echidna.behavior = EchidnaBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, s.pos))
                {
                    echidna.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && echidna.belly < ECHIDNA_BELLY_MAX
                {
                    echidna.belly += 1;
                }
                continue;
            }
            if !shuffle_out {
                // Heat, frost, or recovery: shade
                // rest in cover, hibernation in
                // frost, quiet rest otherwise.
                if torpor || self.torpor_recovery > 0 {
                    self.population[i].behavior =
                        EchidnaBehavior::Torpor;
                    continue;
                }
                if let Some(shade) =
                    self.nearest_field(&cover, s.pos, 4)
                {
                    if s.pos == shade {
                        self.population[i].behavior =
                            EchidnaBehavior::ShadeRest;
                    } else {
                        self.population[i].behavior =
                            EchidnaBehavior::Resting;
                        if stepping {
                            let next =
                                self.step_toward(s.pos, shade);
                            self.population[i].pos = next;
                        }
                    }
                } else {
                    self.population[i].behavior =
                        EchidnaBehavior::ShadeRest;
                }
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            // Tongue-flick bout in progress:
            // flick after flick drains the
            // mound, belly fills, the torn
            // pit deepens underfoot.
            if s.bout_ticks_left > 0 {
                self.flicking_ticks =
                    self.flicking_ticks.saturating_add(1);
                self.population[i].behavior =
                    EchidnaBehavior::TongueFlicking;
                let stock = self.mound_at(s.target);
                if self.ticks.is_multiple_of(ECHIDNA_FLICK_TICKS)
                    && stock > 0
                {
                    if let Some(idx) = self.index(s.target)
                        && let Some(cell) =
                            self.mounds.get_mut(idx)
                    {
                        *cell = cell.saturating_sub(1);
                        if *cell == 0 {
                            self.mound_depletions = self
                                .mound_depletions
                                .saturating_add(1);
                            depleted_now.push(s.coat);
                        }
                    }
                    if let Some(idx) = self.index(s.target)
                        && let Some(cell) = self.pits.get_mut(idx)
                    {
                        *cell = (*cell).max(6);
                    }
                    self.flicks = self.flicks.saturating_add(1);
                    let echidna = &mut self.population[i];
                    echidna.bout_flicks =
                        echidna.bout_flicks.saturating_add(1);
                    echidna.flick_total =
                        echidna.flick_total.saturating_add(1);
                    if echidna.belly < ECHIDNA_BELLY_MAX
                        && echidna.bout_flicks.is_multiple_of(3)
                    {
                        echidna.belly += 1;
                    }
                }
                let stock_left = self.mound_at(s.target);
                let echidna = &mut self.population[i];
                echidna.bout_ticks_left -= 1;
                if echidna.bout_ticks_left == 0 || stock_left == 0 {
                    echidna.bout_ticks_left = 0;
                    echidna.bout_timer =
                        500 + u32::from(echidna.rank) * 40;
                    echidna.bout_total =
                        echidna.bout_total.saturating_add(1);
                    bouts_done.push((
                        s.coat,
                        echidna.bout_flicks,
                        s.bout_richness,
                    ));
                    echidna.bout_flicks = 0;
                    echidna.behavior = EchidnaBehavior::Shuffling;
                }
                continue;
            }
            // Tearing in progress: claws in
            // the crust, then the tongue.
            if s.tear_ticks_left > 0 {
                self.population[i].behavior =
                    EchidnaBehavior::Tearing;
                let stock = self.mound_at(s.target);
                let echidna = &mut self.population[i];
                echidna.tear_ticks_left -= 1;
                if echidna.tear_ticks_left == 0 {
                    if stock >= ECHIDNA_MOUND_FLICK_MIN {
                        echidna.bout_ticks_left =
                            ECHIDNA_BOUT_TICKS;
                        echidna.bout_flicks = 0;
                        echidna.bout_richness = stock;
                        echidna.behavior =
                            EchidnaBehavior::TongueFlicking;
                    } else {
                        echidna.behavior =
                            EchidnaBehavior::Shuffling;
                    }
                }
                continue;
            }
            // Foraging: the beak tastes the
            // richest mound in sense range —
            // night extends the range, never
            // blinds it — and the shuffle
            // homes to it. Beside it, with
            // the bout timer spent, tear it
            // open.
            if self.population[i].bout_timer > 0 {
                self.population[i].bout_timer -= 1;
            }
            self.population[i].behavior =
                EchidnaBehavior::Shuffling;
            let anchored = manhattan(s.pos, centroid) <= 10;
            let sensed = if anchored {
                self.sensed_mound(s.pos, phase)
                    .filter(|&(m, _)| manhattan(m, centroid) <= 12)
            } else {
                None
            };
            if let Some((mound, _stock)) = sensed {
                self.population[i].target = mound;
                if manhattan(s.pos, mound) <= 1 {
                    if self.population[i].bout_timer == 0 {
                        let echidna = &mut self.population[i];
                        echidna.behavior =
                            EchidnaBehavior::Tearing;
                        echidna.tear_ticks_left =
                            ECHIDNA_TEAR_TICKS;
                        self.tears = self.tears.saturating_add(1);
                        events.push(
                            EchidnaEvent::TearingStarted {
                                coat: s.coat,
                            },
                        );
                    }
                } else if stepping {
                    let next = self.step_toward(s.pos, mound);
                    self.population[i].pos = next;
                }
            } else if stepping && manhattan(s.pos, centroid) > 2 {
                // Nothing in sense range worth
                // tearing: drift back toward the
                // shuffle and taste again.
                let next = self.step_toward(s.pos, centroid);
                self.population[i].pos = next;
            }
        }
        if curled_now > 0 {
            events.push(EchidnaEvent::Curled {
                count: curled_now,
            });
        }
        for coat in depleted_now {
            events.push(EchidnaEvent::MoundDepleted { coat });
        }
        // Mothers carrying puggles pay for
        // the pouch out of their own belly.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == EchidnaStage::Puggle)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == EchidnaStage::Adult && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                mother.belly = mother.belly.saturating_sub(1);
            }
        }

        // Counts, cohesion, confidence, peaks.
        self.refresh_metrics();
        self.puggles = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.foraging_count = 0;
        self.shuffling_count = 0;
        self.tearing_count = 0;
        self.flicking_count = 0;
        self.curling_count = 0;
        self.curled_count = 0;
        self.uncurling_count = 0;
        self.shade_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        for s in &self.population {
            match s.stage {
                EchidnaStage::Puggle => self.puggles += 1,
                EchidnaStage::Juvenile => self.juveniles += 1,
                EchidnaStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                EchidnaBehavior::Shuffling => {
                    self.shuffling_count += 1;
                    self.foraging_count += 1;
                },
                EchidnaBehavior::Tearing => {
                    self.tearing_count += 1;
                    self.foraging_count += 1;
                },
                EchidnaBehavior::TongueFlicking => {
                    self.flicking_count += 1;
                },
                EchidnaBehavior::Curling => {
                    self.curling_count += 1;
                    self.alarmed_count += 1;
                },
                EchidnaBehavior::Curled => {
                    self.curled_count += 1;
                    self.alarmed_count += 1;
                },
                EchidnaBehavior::Uncurling => {
                    self.uncurling_count += 1;
                },
                EchidnaBehavior::ShadeRest => {
                    self.shade_count += 1;
                },
                EchidnaBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                EchidnaBehavior::Resting
                | EchidnaBehavior::Torpor => {},
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_flicking =
            self.peak_flicking.max(self.flicking_count);
        self.peak_foraging =
            self.peak_foraging.max(self.foraging_count);
        self.peak_curled = self.peak_curled.max(self.curled_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Bouts complete: the mound is
        // poorer, and the witness payoff if
        // it was earned — scaled by those
        // out, the mound's richness, the
        // flicks spent, the pouch puggles,
        // and the night.
        for (coat, flicks, richness) in bouts_done {
            self.tongue_bouts =
                self.tongue_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= ECHIDNA_WITNESS_TICKS
                && self.confidence >= ECHIDNA_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let night_bonus = match phase {
                    SunPhase::Night => 8,
                    SunPhase::Dusk | SunPhase::Dawn => 4,
                    SunPhase::Day => 0,
                };
                let points = ECHIDNA_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + u32::from(richness) * 2
                    + flicks / 2
                    + self.pouch_count * 2
                    + night_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = ECHIDNA_PAID_COOLDOWN;
                events.push(EchidnaEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    flicks,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(EchidnaEvent::BoutDone {
                    coat,
                    flicks,
                    richness,
                });
            }
        }

        // Uncurls complete: resuming under
        // a quiet witness pays a little —
        // never for the crowding that
        // caused the curl, only for the
        // patience after it.
        for coat in uncurled_now {
            let paid = self.watching
                && self.witness_ticks >= ECHIDNA_WITNESS_TICKS
                && self.confidence >= ECHIDNA_CONFIDENCE_MIN
                && self.paid_gate == 0;
            let points = if paid {
                let pts = 6
                    + coat.bout_points() / 2
                    + self.out_count
                    + self.pouch_count;
                self.witnessed_uncurls =
                    self.witnessed_uncurls.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = ECHIDNA_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(EchidnaEvent::Uncurled {
                coat,
                witnessed: paid,
                points,
            });
        }

        // Gathering: the shuffle out together
        // and cohesive over its mounds.
        if self.out_count >= ECHIDNA_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = ECHIDNA_GATHERING_COOLDOWN;
            events.push(EchidnaEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: rested mounds rebuild
        // toward their ceiling, dig pits
        // fade only very slowly. A mound
        // with a tongue in it is not rested.
        if self.ticks.is_multiple_of(60) {
            let worked: Vec<Point> = self
                .population
                .iter()
                .filter(|s| {
                    s.behavior == EchidnaBehavior::TongueFlicking
                        || s.behavior == EchidnaBehavior::Tearing
                })
                .map(|s| s.target)
                .collect();
            for idx in 0..self.mounds.len() {
                let base =
                    self.mound_base.get(idx).copied().unwrap_or(0);
                if base == 0
                    || self.mounds[idx] >= base
                    || worked.contains(&self.point_of(idx))
                    || self.habitat.get(idx).copied().unwrap_or(0)
                        < 4
                {
                    continue;
                }
                self.mounds[idx] += 1;
            }
        }
        if self.ticks.is_multiple_of(90) {
            for cell in &mut self.pits {
                *cell = cell.saturating_sub(1);
            }
        }
        self.refresh_confidence();
        self.mound_cells = u32::try_from(
            self.mounds
                .iter()
                .filter(|&&c| c >= ECHIDNA_MOUND_FLICK_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.cover_cells = u32::try_from(
            self.cover.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.pit_cells = u32::try_from(
            self.pits
                .iter()
                .filter(|&&c| c >= ECHIDNA_PIT_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over the dig pits.
        self.head_pit = self.pit_at(head);
        if self.head_pit >= ECHIDNA_PIT_MIN {
            self.head_pit_ticks =
                self.head_pit_ticks.saturating_add(1);
            if !self.was_on_pits {
                events.push(EchidnaEvent::PitHit {
                    strength: self.head_pit,
                });
            }
            self.was_on_pits = true;
        } else {
            self.was_on_pits = false;
        }
        events
    }
}

impl EchidnaEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "hibernation torpor";
        }
        if self.torpor_recovery > 0 && self.activity <= 150 {
            return "torpor recovery";
        }
        if self.heat_shade {
            return "resting in the shade";
        }
        if self.activity < 300 {
            return "waiting out the weather in cover";
        }
        if self.curled_count > 0 {
            return "spine balls, spines out";
        }
        if self.curling_count > 0 {
            return "curling into spine balls";
        }
        if self.watching && self.flicking_count > 0 {
            return "tongue-flicking under your witness";
        }
        if self.flicking_count > 0 {
            return "tongues in the torn mounds";
        }
        if self.uncurling_count > 0 {
            return "uncurling, beaks reappearing";
        }
        if self.out_count >= ECHIDNA_GATHERING_MIN {
            return "shuffle out over its mounds";
        }
        if self.out_count > 0 {
            return "shuffling mound to mound";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: spine ball
    /// (`✺`) over curling (`✹`) over
    /// uncurling (`✻`) over tongue-flick
    /// (`≋`) over tearing (`✚`) over adult
    /// (`♞`) over young-at-foot (`♙`) over
    /// puggle (`▪`) over rich mound (`▲`)
    /// over mound (`△`) over shade cover
    /// (`♣`) over dig pit (`◌`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.behavior {
                EchidnaBehavior::Curled => '✺',
                EchidnaBehavior::Curling => '✹',
                EchidnaBehavior::Uncurling => '✻',
                EchidnaBehavior::TongueFlicking => '≋',
                EchidnaBehavior::Tearing => '✚',
                _ => match s.stage {
                    EchidnaStage::Adult => '♞',
                    EchidnaStage::Juvenile => '♙',
                    EchidnaStage::Puggle => '▪',
                },
            });
        }
        let stock = self.mound_at(point);
        if stock >= ECHIDNA_MOUND_RICH {
            return Some('▲');
        }
        if stock >= ECHIDNA_MOUND_FLICK_MIN {
            return Some('△');
        }
        if self.cover_at(point) >= 4 {
            return Some('♣');
        }
        if self.pit_at(point) >= ECHIDNA_PIT_MIN {
            return Some('◌');
        }
        None
    }

    /// The colour an echidna actually
    /// shows: paler with spines out,
    /// deeper at the torn mound.
    const fn shown_color(echidna: &Echidna) -> (u8, u8, u8) {
        let (r, g, b) = echidna.coat.color();
        match echidna.behavior {
            EchidnaBehavior::Curling
            | EchidnaBehavior::Curled
            | EchidnaBehavior::Uncurling => (
                r.saturating_add(50),
                g.saturating_add(45),
                b.saturating_add(35),
            ),
            EchidnaBehavior::Tearing
            | EchidnaBehavior::TongueFlicking => (
                r.saturating_add(25),
                g.saturating_sub(5),
                b.saturating_sub(15),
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
        if self.mound_at(point) >= ECHIDNA_MOUND_FLICK_MIN {
            return Some((170, 120, 75));
        }
        if self.cover_at(point) >= 4 {
            return Some((95, 130, 80));
        }
        if self.pit_at(point) >= ECHIDNA_PIT_MIN {
            return Some((200, 170, 125));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over an echidna, mound ochre, cover
    /// green, pit dust. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if matches!(
                s.behavior,
                EchidnaBehavior::Curling
                    | EchidnaBehavior::Curled
                    | EchidnaBehavior::Uncurling
            ) {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                EchidnaStage::Adult => 0.42,
                EchidnaStage::Juvenile => 0.32,
                EchidnaStage::Puggle => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let stock = self.mound_at(point);
        if stock >= 2 {
            return Some((
                (170, 120, 75),
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let cover = self.cover_at(point);
        if cover >= 3 {
            return Some((
                (95, 130, 80),
                f32::from(cover).mul_add(0.03, 0.04),
            ));
        }
        let pit = self.pit_at(point);
        if pit >= 3 {
            return Some((
                (200, 170, 125),
                f32::from(pit).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "echidna {} · {} adult · {} out · {} foraging · {} tearing · {} tongue-flicking · {} curled · {} uncurling · {} in shade · {} young-at-foot · {} puggle ({} in pouch) · {} rich mound(s) · confidence {} · cohesion {} [F20]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.foraging_count,
            self.tearing_count,
            self.flicking_count,
            self.curled_count,
            self.uncurling_count,
            self.shade_count,
            self.juveniles,
            self.puggles,
            self.pouch_count,
            self.rich_mounds,
            self.confidence,
            self.cohesion,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts >= 2 && self.gatherings >= 1 {
            "Echidna Keeper"
        } else if self.witnessed_bouts >= 2 {
            "Tongue Witness"
        } else if self.witnessed_bouts >= 1
            || self.witnessed_uncurls >= 1
            || self.witnessed_emergences >= 1
        {
            "Puggle Watcher"
        } else if self.gatherings >= 1 || self.tongue_bouts >= 3 {
            "Shuffle Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Mound Spotter"
        } else {
            "Spine Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "echidna: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} tear(s), {} tongue bout(s) ({} witnessed +{} pts), {} flick(s), {} mound depletion(s), {} alarm(s) ({} curl(s), {} uncurl(s), {} witnessed), {} foraging tick(s), {} flicking tick(s), {} pouch tick(s), {} shade rest(s), {} torpor(s), {} pit tick(s) under head, peak {} adult / {} out / {} flicking / {} foraging / {} curled, peak cohesion {}, peak confidence {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.tears,
            self.tongue_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.flicks,
            self.mound_depletions,
            self.alarms,
            self.curls,
            self.uncurls,
            self.witnessed_uncurls,
            self.foraging_ticks,
            self.flicking_ticks,
            self.pouch_ticks,
            self.shade_rests,
            self.torpors,
            self.head_pit_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_flicking,
            self.peak_foraging,
            self.peak_curled,
            self.peak_cohesion,
            self.peak_confidence,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size
    /// the echidna fields if they are stale.
    pub fn ensure_echidna(&mut self) {
        self.ensure_wombat();
        self.echidna
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the echidna marks (F20), with
    /// audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_echidna_view(&mut self) -> bool {
        self.ensure_echidna();
        let view = self.echidna.toggle_view();
        self.emit_audio(AudioEvent::Echidna {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Echidna,
            if view {
                format!(
                    "Echidna view on: {}, {} adult(s) ({} out, {} foraging, {} tearing, {} tongue-flicking, {} curled, {} uncurling, {} in shade), {} young-at-foot, {} puggle(s) ({} in pouch), {} rich mound(s), confidence {}, cohesion {}; witness a tongue-flick bout from three to seven cells off and it pays, crowding the shuffle curls everyone into spine balls and pays nothing",
                    self.echidna.display_state(),
                    self.echidna.adults,
                    self.echidna.out_count,
                    self.echidna.foraging_count,
                    self.echidna.tearing_count,
                    self.echidna.flicking_count,
                    self.echidna.curled_count,
                    self.echidna.uncurling_count,
                    self.echidna.shade_count,
                    self.echidna.juveniles,
                    self.echidna.puggles,
                    self.echidna.pouch_count,
                    self.echidna.rich_mounds,
                    self.echidna.confidence,
                    self.echidna.cohesion,
                )
            } else {
                "Echidna view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Echidna: mound marks {} (F20 toggles; the beak tastes the richest mound even in darkness and the tongue drains it flick by flick, the alarmed curl into spine balls — witness the tongue-flicking from three to seven cells off, never crowd the shuffle).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Echidna tick (see `echidna.rs`): the
    /// shuffle over the final flora and
    /// water. Runs after wombat, before
    /// the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every echidna event narrated"
    )]
    pub fn update_echidna(&mut self) {
        if self.state != GameState::Playing
            || !EchidnaEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_echidna();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = EchidnaFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.echidna.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Soft dig pits under the head are
        // easy going: stamina back.
        if self.echidna.head_pit >= ECHIDNA_PIT_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                EchidnaEvent::Matured {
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
                            format!("echidna +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the shuffle",
                                coat.name()
                            )
                        },
                    );
                },
                EchidnaEvent::Emerged {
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
                            format!("echidna EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        if witnessed {
                            format!(
                                "A {} puggle came out of the pouch under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} puggle came out of the pouch to shuffle at foot",
                                coat.name()
                            )
                        },
                    );
                },
                EchidnaEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "echidna SHUFFLE OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "{out_count} echidnas are out together over their mounds, cohesion {cohesion}"
                        ),
                    );
                },
                EchidnaEvent::TearingStarted { coat } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 4,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "A {} tore a mound open; witness the tongue-flicking from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                EchidnaEvent::BoutWitnessed {
                    coat,
                    out_count,
                    flicks,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("echidna TONGUE +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "You witnessed the {} tongue-flick a mound of richness {richness} dry-ish in {flicks} flick(s) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                EchidnaEvent::BoutDone {
                    coat,
                    flicks,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 4,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "The {} finished a tongue-flick bout, {flicks} flick(s) into a mound of richness {richness}",
                            coat.name()
                        ),
                    );
                },
                EchidnaEvent::MoundDepleted { coat } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "A mound flicked to nothing under the {}; it rebuilds while rested",
                            coat.name()
                        ),
                    );
                },
                EchidnaEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "echidna CURL".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "{count} echidna(s) curled into spine balls; crowding pays nothing — witness the tongue-flicking from three to seven cells off"
                        ),
                    );
                },
                EchidnaEvent::Curled { count } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 2,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "{count} spine ball(s) formed, spines out and anchored; nothing gets through"
                        ),
                    );
                },
                EchidnaEvent::Uncurled {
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
                            format!("echidna UNCURLED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        if witnessed {
                            format!(
                                "A {} uncurled and resumed under your quiet witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} uncurled and shuffled on as if nothing happened",
                                coat.name()
                            )
                        },
                    );
                },
                EchidnaEvent::PitHit { strength } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        "You crossed soft echidna dig pits; the loosened ground is easy going"
                            .to_string(),
                    );
                },
                EchidnaEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "{count} echidna(s) settled into shade cover against the heat"
                        ),
                    );
                },
                EchidnaEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Echidna {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echidna,
                        format!(
                            "{count} echidna(s) sank into hibernation torpor; recovery is long"
                        ),
                    );
                },
                EchidnaEvent::Born { .. } => {},
            }
        }
    }
}
