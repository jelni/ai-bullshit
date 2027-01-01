//! Tasmanian Devil Engine: the night finally
//! screeches over the carcass.
//!
//! Playtest evidence (2027-01-01, headless):
//! the canopy, thicket, and island engines
//! hold together — a sugar glider gliding its
//! sap trees, a quokka posing its grin — but
//! `devil` appeared nowhere in src, tests,
//! benches, examples, README, or index.html,
//! and nothing lived the way a Tasmanian devil
//! lives. Nothing scent-tracked a ripening
//! carcass downwind through the dark; nothing
//! fed communally under a hierarchy, the
//! dominant crunching bone while the rest
//! circled, yawned, and screeched around it;
//! nothing denned away the day and came out
//! screaming at night.
//!
//! The Devil Engine puts the mob in:
//!
//! * **Carcasses are the larder, and scent is
//!   the map.** Carcass sites (`✚`, `✜` ripe
//!   and rich, `☠` cleaned to bones) appear on
//!   good ground, ripen where they lie, and
//!   throw a scent plume (`∿`) downwind that
//!   strengthens as they ripen. A devil reads
//!   the plume and scent-tracks (`➤`) to the
//!   loudest call — stock, ripeness, and
//!   distance weighed together. An uneaten
//!   carcass rots down on its own; a fed-on
//!   one is crunched down to clean bones.
//! * **Communal feeding under a hierarchy.**
//!   At a carcass the dominant devil — rank
//!   first, size second — feeds first in
//!   jaw-crunch bouts (`Ψ`), bone and all,
//!   belly filling and surplus banking as fat.
//!   Everyone else circles (`◎`) and displays:
//!   the famous yawn and the screech (`≋`),
//!   teeth shown, waiting their turn. A bigger
//!   devil arriving mid-bout makes the feeder
//!   yield. When the dominant is done, the
//!   next in line crunches.
//! * **Nocturnal, denning by day.** Night is
//!   the peak, dusk close behind, dawn a stir;
//!   the day is spent denning in dens (`⌂`,
//!   `⌘` a home den), vanished from the
//!   renderers. Heat sends the mob to den
//!   shade (`☼`); frost huddles it into a long
//!   recovery that outlasts the front.
//! * **Witness the feast.** Watch a crunch
//!   bout finish from three to seven cells
//!   off, not sprinting, and it pays, scaled
//!   by those out, those displaying, carcass
//!   richness, pouch joeys, and a night bonus
//!   — confidence-gated (≥200), one paid
//!   witnessing per 900 ticks. Sprint within
//!   five cells, or crowd within two, and the
//!   mob scatters to its dens and vanishes,
//!   pouch joeys hiding with their mothers;
//!   crowding pays nothing, ever. Five coats,
//!   black with white chest-blaze variants;
//!   joeys inherit coat and rank; ranks run
//!   Den Stranger to Devil Keeper; gatherings
//!   of five-plus out together and cohesive
//!   are announced. `m` toggles the marks
//!   (F1–F24 are all taken).
//!
//! Pure arithmetic over water depth, moisture,
//! flora density, flame, sun phase, and front:
//! the same night always raises the same mob,
//! in terminal, web, screenshot, and replay.
//! No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most devils (all stages) alive.
pub const DEVIL_POPULATION_CAP: usize = 24;
/// Most adults kept before the lowest ranks
/// disperse.
pub const DEVIL_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const DEVIL_JOEY_TICKS: u32 = 1_200;
/// Ticks young-at-foot before maturing.
pub const DEVIL_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const DEVIL_ADULT_TICKS: u32 = 6_000;
/// Ticks between movement steps while
/// scent-tracking or homing to a den.
pub const DEVIL_STEP_TICKS: u64 = 8;
/// Ticks one jaw-crunch bout runs.
pub const DEVIL_CRUNCH_TICKS: u32 = 72;
/// Ticks between crunches inside a bout.
pub const DEVIL_CRUNCH_STEP_TICKS: u64 = 6;
/// Ticks a subordinate circles and displays
/// before testing the hierarchy again.
pub const DEVIL_CIRCLE_TICKS: u32 = 60;
/// Ticks between display bursts (yawn or
/// screech) while waiting at a carcass.
pub const DEVIL_DISPLAY_TICKS: u32 = 90;
/// Ticks denning before re-testing the hour.
pub const DEVIL_DEN_TICKS: u32 = 160;
/// Ticks scattered in the dens after an alarm.
pub const DEVIL_SCATTER_TICKS: u32 = 150;
/// Witness ticks needed before a bout pays.
pub const DEVIL_WITNESS_TICKS: u32 = 20;
/// Out together at or above this, cohesive,
/// is a gathering.
pub const DEVIL_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const DEVIL_GATHERING_COOLDOWN: u32 = 900;
/// Ticks between alarms.
pub const DEVIL_ALARM_COOLDOWN: u32 = 320;
/// Scent strength that reads as a plume.
pub const DEVIL_SCENT_MIN: u8 = 3;
/// Field strength ceiling.
pub const DEVIL_MAX: u8 = 9;
/// Carcass stock worth travelling for.
pub const DEVIL_CARCASS_MIN: u8 = 2;
/// Carcass stock that reads rich.
pub const DEVIL_CARCASS_RICH: u8 = 5;
/// Ripeness at which a carcass calls loudest.
pub const DEVIL_RIPE_AT: u8 = 6;
/// Most carcass sites on the ground at once.
pub const DEVIL_CARCASS_CAP: u32 = 8;
/// Most home dens seeded with the founders.
pub const DEVIL_HOME_DEN_CAP: u32 = 3;
/// Den strength that reads as an open den.
pub const DEVIL_DEN_OPEN: u8 = 5;
/// Base points for a witnessed crunch bout.
pub const DEVIL_BOUT_POINTS: u32 = 14;
/// Anti-farm gate: one paid witnessing per
/// this many ticks.
pub const DEVIL_PAID_COOLDOWN: u32 = 900;
/// Frost huddle recovery, outlasting the front.
pub const DEVIL_FROST_RECOVERY: u32 = 540;
/// Breeding season length in ticks.
pub const DEVIL_BREEDING_TICKS: u64 = 1_800;
/// Belly ceiling.
pub const DEVIL_BELLY_MAX: u8 = 9;
/// Confidence needed for a bout to pay.
pub const DEVIL_CONFIDENCE_MIN: u32 = 200;
/// Heat load ceiling.
pub const DEVIL_HEAT_MAX: u32 = 100;
/// Heat at which a devil quits for den shade.
pub const DEVIL_HEAT_FLUSH_AT: u32 = 70;
/// Heat at or below which shade rest ends.
pub const DEVIL_HEAT_COOL: u32 = 20;
/// Heat gained per crunch.
pub const DEVIL_HEAT_PER_CRUNCH: u32 = 2;
/// Fat reserve ceiling.
pub const DEVIL_FAT_MAX: u8 = 9;
/// Ticks between a new carcass appearing.
pub const DEVIL_CARCASS_EVERY: u64 = 700;
/// Ticks between ripening steps.
pub const DEVIL_RIPEN_EVERY: u64 = 45;
/// Ticks between rot steps on an uneaten,
/// fully ripe carcass.
pub const DEVIL_ROT_EVERY: u64 = 300;

/// Coat: black, with white chest-blaze
/// variants — the devil's one concession to
/// decoration.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DevilCoat {
    #[default]
    JetBlack,
    ChestBlaze,
    BlazeAndRump,
    FadedBlack,
    WhiteBlaze,
}

impl DevilCoat {
    pub const ALL: [Self; 5] = [
        Self::JetBlack,
        Self::ChestBlaze,
        Self::BlazeAndRump,
        Self::FadedBlack,
        Self::WhiteBlaze,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::JetBlack => "jet-black devil",
            Self::ChestBlaze => {
                "black devil with a white chest blaze"
            },
            Self::BlazeAndRump => {
                "black devil blazed at chest and rump"
            },
            Self::FadedBlack => "faded-black devil",
            Self::WhiteBlaze => {
                "devil with a broad white blaze"
            },
        }
    }

    /// Coat colour (r, g, b): blacks through
    /// to the pale blaze that shows at night.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::JetBlack => (38, 36, 44),
            Self::ChestBlaze => (52, 48, 58),
            Self::BlazeAndRump => (66, 60, 72),
            Self::FadedBlack => (92, 78, 70),
            Self::WhiteBlaze => (150, 142, 150),
        }
    }

    /// Screech pitch as a MIDI-ish note: the
    /// broad blaze screeches highest.
    #[must_use]
    pub const fn call_note(self) -> u8 {
        match self {
            Self::JetBlack => 40,
            Self::ChestBlaze => 43,
            Self::BlazeAndRump => 46,
            Self::FadedBlack => 37,
            Self::WhiteBlaze => 50,
        }
    }

    /// Points one witnessed bout by this coat
    /// earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::JetBlack => 8,
            Self::ChestBlaze => 11,
            Self::BlazeAndRump => 13,
            Self::FadedBlack => 15,
            Self::WhiteBlaze => 26,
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
            0 => Self::WhiteBlaze,
            1..=3 => Self::FadedBlack,
            4..=7 => Self::BlazeAndRump,
            8..=12 => Self::ChestBlaze,
            _ => Self::JetBlack,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DevilStage {
    /// In the pouch: the joey.
    #[default]
    Joey,
    /// Young at foot, shadowing mother.
    Juvenile,
    Adult,
}

impl DevilStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "devil",
        }
    }
}

/// What one devil is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DevilBehavior {
    #[default]
    Resting,
    /// Nose down, following the scent plume
    /// toward a carcass (or homing to a den).
    ScentTracking,
    /// The dominant at the carcass, jaw-crunch
    /// bout under way, bone and all.
    Feeding,
    /// Subordinate at the carcass: circling,
    /// waiting for the hierarchy to clear.
    Circling,
    /// Yawning and screeching at the carcass:
    /// teeth shown, turn demanded.
    Displaying,
    /// Day denning: asleep in the den,
    /// vanished from the renderers.
    Denning,
    /// Den-shade rest against a heatwave.
    ShadeResting,
    /// Alarmed: scattered into the dens.
    Scattered,
    /// Frost huddle, outlasting the front.
    Huddle,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Devil {
    pub pos: Point,
    pub coat: DevilCoat,
    pub stage: DevilStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// females carry the joeys.
    pub male: bool,
    /// Mob rank, higher feeds first: joeys
    /// inherit their mother's.
    pub rank: u8,
    /// Body size: the hierarchy's tie-break
    /// after rank.
    pub size: u8,
    pub behavior: DevilBehavior,
    /// Belly load: crunches fill it, the
    /// pouch, denning, and the hours drain it.
    pub belly: u8,
    /// Heat load from feeding: crunches raise
    /// it, shade and denning lower it.
    pub heat: u32,
    /// Carcass this devil is tracking, feeding
    /// at, or circling (or its den).
    pub target: Point,
    /// Ticks left in a crunch bout.
    pub crunch_ticks_left: u32,
    /// Crunches spent in the current bout.
    pub bout_crunches: u32,
    /// Carcass stock when the bout began: its
    /// richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this devil next feeds.
    pub bout_timer: u32,
    /// Ticks left circling / denning /
    /// scattered, by state.
    pub state_ticks: u32,
    /// Ticks until the next display burst.
    pub display_timer: u32,
    /// Whether the next display is a screech
    /// (else the yawn).
    pub screech_next: bool,
    /// Lifetime scatters into the dens.
    pub scatter_total: u32,
    /// Lifetime crunches.
    pub crunch_total: u32,
    /// Lifetime completed crunch bouts.
    pub bout_total: u32,
    /// Lifetime displays at a carcass.
    pub display_total: u32,
    /// Lifetime denning rests.
    pub rest_total: u32,
    /// Den cell of this devil's own den:
    /// refuge, shade, day bed, and the
    /// scatter destination.
    pub den: Point,
    /// Depth dug into that den.
    pub den_depth: u8,
    /// Fat reserve: surplus carcass banked,
    /// burned riding out a low belly.
    pub fat_reserve: u8,
}

impl Default for Devil {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: DevilCoat::default(),
            stage: DevilStage::default(),
            age: 0,
            male: false,
            rank: 5,
            size: 5,
            behavior: DevilBehavior::default(),
            belly: 5,
            heat: 15,
            target: Point::default(),
            crunch_ticks_left: 0,
            bout_crunches: 0,
            bout_richness: 0,
            bout_timer: 120,
            state_ticks: 0,
            display_timer: DEVIL_DISPLAY_TICKS,
            screech_next: true,
            scatter_total: 0,
            crunch_total: 0,
            bout_total: 0,
            display_total: 0,
            rest_total: 0,
            den: Point::default(),
            den_depth: 0,
            fat_reserve: 3,
        }
    }
}

/// Landscape snapshots one devil tick reads.
#[derive(Clone, Copy)]
pub struct DevilFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl DevilFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Den-ground strength of one cell.
///
/// Firm ground under some cover is home:
/// dens hold, carcasses lie undisturbed, and
/// the mob keeps its addresses. Standing
/// water drowns a den and flame is nothing
/// to a devil.
#[must_use]
pub fn devil_habitat_strength(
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
    u8::try_from(score.clamp(0, i32::from(DEVIL_MAX)))
        .unwrap_or(DEVIL_MAX)
}

/// How readily the mob is out, permille.
///
/// Devils are nocturnal: night is the peak,
/// dusk close behind, dawn a stir, and the
/// day spent denning. Heatwave thins them
/// toward den shade; frost shuts the mob
/// down outright into huddle recovery.
#[must_use]
pub const fn devil_activity_permille(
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
        SunPhase::Day => 60,
    };
    front_share * phase_share / 1_000
}

/// How strongly one carcass calls.
///
/// Stock first, ripeness second — a ripe
/// carcass is the loud one — distance last.
/// A ripe carcass further off out-calls a
/// fresh one underfoot, which is the whole
/// point of a nose.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock and ripe are u8s and dist is clamped"
)]
pub const fn devil_carcass_call(
    stock: u8,
    ripe: u8,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 12 + (ripe as i32) * 8 - (clamped as i32) * 2
}

/// Cooling rate while in den shade, in heat
/// shed per hundred ticks.
#[must_use]
pub const fn devil_cooling_rate() -> u32 {
    50
}

/// Whether the head provokes the scatter.
///
/// Sprinting past within five cells or
/// creeping within two reads as a threat:
/// the whole mob scatters into its dens and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can witness
/// the feast.
#[must_use]
pub const fn devil_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the devil engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevilEvent {
    /// A joey arrived in a pouch.
    Born { coat: DevilCoat },
    /// A young-at-foot matured.
    Matured {
        coat: DevilCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch to foot,
    /// witnessed or not.
    Emerged {
        coat: DevilCoat,
        witnessed: bool,
        points: u32,
    },
    /// The mob out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// A fresh carcass appeared on the ground.
    CarcassAppeared { stock: u8 },
    /// The dominant settled at a carcass and
    /// began a crunch bout.
    FeedingStarted { coat: DevilCoat },
    /// A witnessed crunch bout paid.
    BoutWitnessed {
        coat: DevilCoat,
        out_count: u32,
        crunches: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or unpaid.
    BoutDone {
        coat: DevilCoat,
        crunches: u32,
        richness: u8,
    },
    /// A carcass was crunched down to clean
    /// bones.
    CleanBones { coat: DevilCoat },
    /// A subordinate displayed at the carcass:
    /// the screech, or the yawn.
    Display {
        coat: DevilCoat,
        screech: bool,
    },
    /// A feeder yielded the carcass to a
    /// bigger devil.
    Yielded { coat: DevilCoat },
    /// The alarm: everyone scatters into the
    /// dens.
    Alarm { count: u32 },
    /// Scattered devils re-emerged and resumed.
    Reemerged { count: u32 },
    /// Heat sent the mob to den shade.
    ShadeRest { count: u32 },
    /// Frost huddle took the mob.
    Huddle { count: u32 },
    /// The head crossed a strong scent plume.
    ScentHit { strength: u8 },
}

/// The mob's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/frost/scent latches, like neighbouring engines"
)]
#[serde(default)]
pub struct DevilEngine {
    /// Devil marks visible (`m` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Den-ground strength per cell.
    pub habitat: Vec<u8>,
    /// Carcass stock per cell (0 = none).
    pub carcasses: Vec<u8>,
    /// Carcass ripeness per cell.
    pub ripeness: Vec<u8>,
    /// Cleaned bones per cell.
    pub bones: Vec<u8>,
    /// Scent plume strength per cell, thrown
    /// downwind of every carcass.
    pub scent: Vec<u8>,
    /// Den strength per cell.
    pub dens: Vec<u8>,
    /// Home-den flag per cell.
    pub home_den: Vec<u8>,
    pub population: Vec<Devil>,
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
    pub feeding_count: u32,
    pub circling_count: u32,
    pub displaying_count: u32,
    pub denning_count: u32,
    pub scattered_count: u32,
    pub shade_count: u32,
    pub pouch_count: u32,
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
    pub frost_recovery: u32,
    pub watching: bool,
    pub heat_shade: bool,
    pub head_scent: u8,
    pub rich_carcasses: u32,
    pub carcass_cells: u32,
    pub bone_cells: u32,
    pub scent_cells: u32,
    pub open_dens: u32,
    pub home_dens: u32,
    pub den_cells: u32,
    pub habitat_cells: u32,
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub gatherings: u32,
    pub carcasses_appeared: u32,
    pub crunch_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub crunches_taken: u32,
    pub carcasses_cleaned: u32,
    pub carcasses_rotted: u32,
    pub displays: u32,
    pub screeches: u32,
    pub yawns: u32,
    pub yields: u32,
    pub den_rests: u32,
    pub alarms: u32,
    pub scatters: u32,
    pub reemergences: u32,
    pub foraging_ticks: u32,
    pub tracking_ticks: u32,
    pub feeding_ticks: u32,
    pub circling_ticks: u32,
    pub denning_ticks: u32,
    pub pouch_ticks: u32,
    pub shade_sessions: u32,
    pub huddles: u32,
    pub head_scent_ticks: u32,
    pub peak_feeding: u32,
    pub peak_displaying: u32,
    pub peak_denning: u32,
    pub peak_scattered: u32,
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
    was_frost: bool,
    was_on_scent: bool,
}

impl Default for DevilEngine {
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
            carcasses: Vec::new(),
            ripeness: Vec::new(),
            bones: Vec::new(),
            scent: Vec::new(),
            dens: Vec::new(),
            home_den: Vec::new(),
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
            feeding_count: 0,
            circling_count: 0,
            displaying_count: 0,
            denning_count: 0,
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
            mean_heat: 0,
            max_heat: 0,
            cooling_rate: devil_cooling_rate(),
            witness_ticks: 0,
            frost_recovery: 0,
            watching: false,
            heat_shade: false,
            head_scent: 0,
            rich_carcasses: 0,
            carcass_cells: 0,
            bone_cells: 0,
            scent_cells: 0,
            open_dens: 0,
            home_dens: 0,
            den_cells: 0,
            habitat_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            carcasses_appeared: 0,
            crunch_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            crunches_taken: 0,
            carcasses_cleaned: 0,
            carcasses_rotted: 0,
            displays: 0,
            screeches: 0,
            yawns: 0,
            yields: 0,
            den_rests: 0,
            alarms: 0,
            scatters: 0,
            reemergences: 0,
            foraging_ticks: 0,
            tracking_ticks: 0,
            feeding_ticks: 0,
            circling_ticks: 0,
            denning_ticks: 0,
            pouch_ticks: 0,
            shade_sessions: 0,
            huddles: 0,
            head_scent_ticks: 0,
            peak_feeding: 0,
            peak_displaying: 0,
            peak_denning: 0,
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
            was_on_scent: false,
        }
    }
}

/// Deterministic cell hash: same night, same
/// mob.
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

impl DevilEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape
    /// engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding mob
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
        self.carcasses = vec![0; cells];
        self.ripeness = vec![0; cells];
        self.bones = vec![0; cells];
        self.scent = vec![0; cells];
        self.dens = vec![0; cells];
        self.home_den = vec![0; cells];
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
    pub fn carcass_at(&self, point: Point) -> u8 {
        self.field_at(&self.carcasses, point)
    }

    #[must_use]
    pub fn ripeness_at(&self, point: Point) -> u8 {
        self.field_at(&self.ripeness, point)
    }

    #[must_use]
    pub fn bones_at(&self, point: Point) -> u8 {
        self.field_at(&self.bones, point)
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        self.field_at(&self.scent, point)
    }

    #[must_use]
    pub fn den_at(&self, point: Point) -> u8 {
        self.field_at(&self.dens, point)
    }

    #[must_use]
    pub fn is_home_den(&self, point: Point) -> bool {
        self.field_at(&self.home_den, point) > 0
    }

    /// Whether the devil at a cell reads
    /// through flora (adults, and any feeding,
    /// displaying, or circling).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|d| {
            d.stage == DevilStage::Adult
                || matches!(
                    d.behavior,
                    DevilBehavior::Feeding
                        | DevilBehavior::Displaying
                        | DevilBehavior::Circling
                )
        })
    }

    /// The individual at a cell, adults first.
    /// A joey in the pouch rides at its
    /// mother's cell and is not shown
    /// separately; a denning, scattered, or
    /// frost-huddled devil is not shown either
    /// — vanished into the den is vanished.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Devil> {
        self.population
            .iter()
            .filter(|d| {
                d.pos == point
                    && d.behavior != DevilBehavior::Pouch
                    && d.behavior != DevilBehavior::Huddle
                    && d.behavior != DevilBehavior::Scattered
                    && d.behavior != DevilBehavior::Denning
            })
            .max_by_key(|d| match d.stage {
                DevilStage::Adult => 2,
                DevilStage::Juvenile => 1,
                DevilStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: DevilCoat,
        stage: DevilStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex and
    /// mob rank. Higher ranks feed sooner and
    /// scatter longer; size follows rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: DevilCoat,
        stage: DevilStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < DEVIL_POPULATION_CAP {
            self.population.push(Devil {
                pos,
                coat,
                stage,
                male,
                rank,
                size: rank.clamp(1, 9),
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 18,
                display_timer: 30
                    + u32::from(9u8.saturating_sub(rank)) * 10,
                den: pos,
                den_depth: rank % 4,
                ..Devil::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(&mut self, which: u8, pos: Point, strength: u8) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let strength = strength.min(DEVIL_MAX);
        match which {
            0 => {
                if let Some(cell) = self.carcasses.get_mut(idx) {
                    *cell = strength;
                }
                if strength > 0
                    && let Some(cell) = self.ripeness.get_mut(idx)
                    && *cell == 0
                {
                    *cell = 4;
                }
            },
            1 => {
                if let Some(cell) = self.ripeness.get_mut(idx) {
                    *cell = strength;
                }
            },
            2 => {
                if let Some(cell) = self.dens.get_mut(idx) {
                    *cell = strength;
                }
            },
            3 => {
                if let Some(cell) = self.home_den.get_mut(idx) {
                    *cell = u8::from(strength > 0);
                }
            },
            4 => {
                if let Some(cell) = self.bones.get_mut(idx) {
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

    /// Stage a carcass directly (ripeness
    /// defaults to half-ripe).
    pub fn add_carcass(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage carcass ripeness directly.
    pub fn add_ripeness(&mut self, pos: Point, strength: u8) {
        self.stage_field(1, pos, strength);
    }

    /// Stage a den directly.
    pub fn add_den(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage a home den directly: den strength
    /// plus the address flag.
    pub fn add_home_den(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
        self.stage_field(3, pos, 1);
    }

    /// Stage cleaned bones directly.
    pub fn add_bones(&mut self, pos: Point, strength: u8) {
        self.stage_field(4, pos, strength);
    }

    /// Stage scent directly.
    pub fn add_scent(&mut self, pos: Point, strength: u8) {
        self.stage_field(5, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / DEVIL_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &DevilFields<'_>, idx: usize) -> u8 {
        devil_habitat_strength(
            DevilFields::get(fields.depth, idx),
            DevilFields::get(fields.moisture, idx),
            DevilFields::get(fields.density, idx),
            DevilFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Devil> {
        self.population
            .iter()
            .filter(|d| d.stage == DevilStage::Adult)
            .max_by_key(|d| (d.rank, d.size))
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the grown mob.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Devil> = self
            .population
            .iter()
            .filter(|d| d.stage != DevilStage::Joey)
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

    /// Throw every carcass's scent plume
    /// downwind: east and a little south,
    /// strongest at the carcass and fading with
    /// distance, louder as the carcass ripens.
    /// Deterministic arithmetic only.
    fn refresh_scent(&mut self) {
        self.scent.fill(0);
        let sites: Vec<(Point, u8, u8)> = self
            .carcasses
            .iter()
            .enumerate()
            .filter(|&(_, &stock)| stock > 0)
            .map(|(idx, &stock)| {
                (
                    self.point_of(idx),
                    stock,
                    self.ripeness.get(idx).copied().unwrap_or(0),
                )
            })
            .collect();
        for (site, stock, ripe) in sites {
            let strength =
                u32::from(stock) + u32::from(ripe) * 2;
            for dx in 0..=8i32 {
                for dy in -2..=3i32 {
                    let fall = u32::try_from(dx.abs() + dy.abs())
                        .unwrap_or(0);
                    let value = strength
                        .saturating_sub(fall * 2)
                        .min(u32::from(DEVIL_MAX));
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
                            reason = "value capped at DEVIL_MAX"
                        )]
                        {
                            *cell = (*cell).max(value as u8);
                        }
                    }
                }
            }
        }
    }

    /// Seed the dens spaced over the best
    /// ground — the first few of them home
    /// dens — scatter the first carcasses, then
    /// the founding mob around the home den,
    /// joeys in pouches, so the mob is visible
    /// from the first night.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &DevilFields<'_>) {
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
                        9u8.saturating_sub(DevilFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0xDE7),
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
        let mut den_points = vec![home];
        self.add_home_den(home, 8);
        // A ripe carcass near the home den, so
        // the first night already has a feast to
        // scent-track and fight over.
        let first_carcass = Point {
            x: (home.x + 3).min(self.width.saturating_sub(2)),
            y: home.y,
        };
        self.add_carcass(first_carcass, 9);
        self.add_ripeness(first_carcass, 7);
        let mut carcass_points = vec![first_carcass];
        for &(_, idx) in &ranked {
            if den_points.len()
                >= usize::try_from(DEVIL_HOME_DEN_CAP + 3)
                    .unwrap_or(6)
                && carcass_points.len()
                    >= usize::try_from(DEVIL_CARCASS_CAP)
                        .unwrap_or(8)
            {
                break;
            }
            let point = self.point_of(idx);
            let roll =
                cell_hash(self.seed, point.x, point.y, 0xDE8);
            if den_points.len()
                < usize::try_from(DEVIL_HOME_DEN_CAP + 3)
                    .unwrap_or(6)
                && den_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 4)
            {
                if den_points.len()
                    < usize::try_from(DEVIL_HOME_DEN_CAP)
                        .unwrap_or(3)
                {
                    self.add_home_den(point, 7);
                } else {
                    self.add_den(point, 6);
                }
                den_points.push(point);
                continue;
            }
            if carcass_points.len()
                < usize::try_from(DEVIL_CARCASS_CAP)
                    .unwrap_or(8)
                && carcass_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 5)
                && den_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 2)
            {
                let stock =
                    6 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_carcass(point, stock);
                self.add_ripeness(
                    point,
                    2 + u8::try_from(roll % 6).unwrap_or(0),
                );
                carcass_points.push(point);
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
            DevilStage::Adult,
            DevilStage::Adult,
            DevilStage::Adult,
            DevilStage::Adult,
            DevilStage::Adult,
            DevilStage::Adult,
            DevilStage::Juvenile,
            DevilStage::Juvenile,
            DevilStage::Joey,
            DevilStage::Joey,
            DevilStage::Joey,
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
                cell_hash(self.seed, point.x, point.y, 0xDE9);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Devil {
                pos: point,
                coat: DevilCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                size: rank.clamp(1, 9),
                target: first_carcass,
                belly: 5 + u8::try_from(roll % 4).unwrap_or(0),
                heat: 10
                    + u32::try_from(roll % 20).unwrap_or(0),
                behavior: if *stage == DevilStage::Joey {
                    DevilBehavior::Pouch
                } else {
                    DevilBehavior::Resting
                },
                bout_timer: 20
                    + u32::try_from(i.min(9)).unwrap_or(9) * 18,
                display_timer: 30
                    + u32::try_from(i.min(9)).unwrap_or(9) * 10,
                den: home,
                den_depth: 2,
                fat_reserve: 2
                    + u8::try_from(roll % 5).unwrap_or(0),
                ..Devil::default()
            });
        }
        self.refresh_scent();
        self.refresh_metrics();
    }
}

impl DevilEngine {
    /// Whether this devil is out right now:
    /// grown, the hour kind, and above ground.
    /// `Denning` is most of a devil's day and
    /// never counts as out.
    fn is_out(&self, devil: &Devil) -> bool {
        devil.stage != DevilStage::Joey
            && self.activity >= 300
            && matches!(
                devil.behavior,
                DevilBehavior::ScentTracking
                    | DevilBehavior::Feeding
                    | DevilBehavior::Circling
                    | DevilBehavior::Displaying
                    | DevilBehavior::Resting
            )
    }

    /// The carcass this devil scent-tracks to:
    /// the loudest call among carcasses worth
    /// travelling for, within reach of the
    /// mob's centre — or further, if the scent
    /// plume already reaches this devil's nose.
    fn preferred_carcass(
        &self,
        from: Point,
    ) -> Option<(Point, u8)> {
        let nose = self.scent_at(from);
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &stock) in self.carcasses.iter().enumerate() {
            if stock < DEVIL_CARCASS_MIN {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if manhattan(point, self.centroid) > 12
                && nose < DEVIL_SCENT_MIN
            {
                continue;
            }
            let ripe =
                self.ripeness.get(idx).copied().unwrap_or(0);
            let call = devil_carcass_call(stock, ripe, dist);
            if best.is_none_or(|(c, _, _)| call > c) {
                best = Some((call, point, stock));
            }
        }
        best.map(|(_, point, stock)| (point, stock))
    }

    /// The devil that blocks `i` from feeding
    /// at `target`, if any: a grown contender
    /// at the carcass outranking it — rank
    /// first, size second — who is feeding now
    /// or hungry enough to feed next. A sated
    /// dominant guards nothing; the next in
    /// line crunches.
    fn blocking_dominant(
        &self,
        i: usize,
        target: Point,
    ) -> Option<usize> {
        let me = self.population.get(i)?;
        let mut best: Option<usize> = None;
        for (j, other) in self.population.iter().enumerate() {
            if j == i
                || other.stage == DevilStage::Joey
                || manhattan(other.pos, target) > 1
                || (other.rank, other.size) <= (me.rank, me.size)
                || !matches!(
                    other.behavior,
                    DevilBehavior::Feeding
                        | DevilBehavior::Circling
                        | DevilBehavior::Displaying
                        | DevilBehavior::Resting
                        | DevilBehavior::ScentTracking
                )
                || (other.behavior != DevilBehavior::Feeding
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
    /// carcasses, open dens, and those out.
    fn refresh_confidence(&mut self) {
        self.rich_carcasses = u32::try_from(
            self.carcasses
                .iter()
                .filter(|&&c| c >= DEVIL_CARCASS_RICH)
                .count(),
        )
        .unwrap_or(0);
        self.open_dens = u32::try_from(
            self.dens
                .iter()
                .filter(|&&c| c >= DEVIL_DEN_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.rich_carcasses * 50
            + self.open_dens * 30
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one devil down into its den for
    /// the day.
    fn start_denning(&mut self, i: usize) {
        let devil = &mut self.population[i];
        devil.behavior = DevilBehavior::Denning;
        devil.crunch_ticks_left = 0;
        devil.state_ticks =
            DEVIL_DEN_TICKS + u32::from(devil.rank) * 12;
        devil.rest_total = devil.rest_total.saturating_add(1);
        self.den_rests = self.den_rests.saturating_add(1);
    }

    /// A fresh carcass appears on good ground
    /// away from the others, if the ground is
    /// not already littered with them.
    fn maybe_new_carcass(
        &mut self,
        events: &mut Vec<DevilEvent>,
    ) {
        let sites = self
            .carcasses
            .iter()
            .filter(|&&c| c > 0)
            .count();
        if sites
            >= usize::try_from(DEVIL_CARCASS_CAP).unwrap_or(8)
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
                || self.carcasses.get(idx).copied().unwrap_or(0)
                    > 0
                || self.dens.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let spaced = self
                .carcasses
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
                cell_hash(self.seed, point.x, point.y, 0xDEA);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_carcass(point, stock);
            self.add_ripeness(point, 2);
            self.carcasses_appeared =
                self.carcasses_appeared.saturating_add(1);
            events.push(DevilEvent::CarcassAppeared { stock });
            return;
        }
    }

    /// One devil tick: refresh the ground,
    /// ripen and rot the carcasses, throw the
    /// scent plumes, age every stage, track /
    /// feed / circle / display / den / scatter
    /// as a mob. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, mob, denning, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &DevilFields<'_>,
    ) -> Vec<DevilEvent> {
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
        self.activity = devil_activity_permille(phase, front);
        self.cooling_rate = devil_cooling_rate();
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

        // Carcasses ripen where they lie; a
        // fully ripe carcass nobody is feeding
        // on rots down, and fresh ones appear.
        if self.ticks.is_multiple_of(DEVIL_RIPEN_EVERY) {
            for idx in 0..self.carcasses.len() {
                if self.carcasses[idx] > 0
                    && self.ripeness[idx] < DEVIL_MAX
                {
                    self.ripeness[idx] += 1;
                }
            }
        }
        if self.ticks.is_multiple_of(DEVIL_ROT_EVERY) {
            let fed_on: Vec<Point> = self
                .population
                .iter()
                .filter(|d| {
                    d.behavior == DevilBehavior::Feeding
                })
                .map(|d| d.target)
                .collect();
            for idx in 0..self.carcasses.len() {
                if self.carcasses[idx] == 0
                    || self.ripeness[idx] < DEVIL_MAX
                    || fed_on.contains(&self.point_of(idx))
                {
                    continue;
                }
                self.carcasses[idx] -= 1;
                if self.carcasses[idx] == 0 {
                    self.bones[idx] = self.bones[idx].max(3);
                    self.carcasses_rotted =
                        self.carcasses_rotted.saturating_add(1);
                }
            }
        }
        if self.ticks.is_multiple_of(DEVIL_CARCASS_EVERY) {
            self.maybe_new_carcass(&mut events);
        }
        self.refresh_scent();

        // Witness candidate from last tick's
        // counts: three to seven cells off, not
        // sprinting, three-plus out with a
        // feeder crunching or a display under
        // way.
        let head_dist = manhattan(head, self.centroid);
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && (self.feeding_count >= 1
                || self.displaying_count >= 2)
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature, depart,
        // take a joey.
        let mut matured_now: Vec<DevilCoat> = Vec::new();
        let mut emerged_now: Vec<DevilCoat> = Vec::new();
        for devil in &mut self.population {
            devil.age = devil.age.saturating_add(1);
            match devil.stage {
                DevilStage::Joey
                    if devil.age >= DEVIL_JOEY_TICKS =>
                {
                    devil.stage = DevilStage::Juvenile;
                    devil.age = 0;
                    devil.behavior = DevilBehavior::Resting;
                    emerged_now.push(devil.coat);
                },
                DevilStage::Juvenile
                    if devil.age >= DEVIL_JUVENILE_TICKS =>
                {
                    devil.stage = DevilStage::Adult;
                    devil.age = 0;
                    matured_now.push(devil.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|d| {
            !(d.stage == DevilStage::Adult
                && d.age >= DEVIL_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|d| d.stage == DevilStage::Adult)
            .count();
        if adults_now > DEVIL_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, d)| d.stage == DevilStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - DEVIL_ADULT_CAP;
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
                && self.open_dens >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.bout_points() / 2
                    + self.open_dens * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(pts);
                self.paid_gate = DEVIL_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(DevilEvent::Emerged {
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
            events.push(DevilEvent::Matured {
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
            .filter(|d| {
                d.stage == DevilStage::Adult && !d.male
            })
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|d| d.stage == DevilStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < DEVIL_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|d| {
                    d.stage == DevilStage::Adult && !d.male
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
            self.population.push(Devil {
                pos: mother.pos,
                coat: mother.coat,
                stage: DevilStage::Joey,
                rank: mother.rank,
                size: mother.size,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: DevilBehavior::Pouch,
                den: mother.den,
                ..Devil::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(DevilEvent::Born {
                coat: mother.coat,
            });
        }

        // Frost huddle and heat shade: the mob
        // goes quiet and stays quiet.
        let frost_refuge =
            self.activity == 0 && front == Front::Frost;
        if frost_refuge && !self.was_frost {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.huddles = self.huddles.saturating_add(1);
                self.frost_recovery = DEVIL_FROST_RECOVERY;
                events.push(DevilEvent::Huddle { count });
            }
        }
        self.was_frost = frost_refuge;
        if self.heat_shade && !self.was_shade {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != DevilStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.shade_sessions =
                    self.shade_sessions.saturating_add(1);
                events.push(DevilEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_shade;

        // The alarm: the nearest devil out
        // decides whether the whole mob
        // scatters into its dens. The feast in
        // progress is lost; it pays nothing.
        let nearest_out = self
            .population
            .iter()
            .filter(|d| self.is_out(d))
            .map(|d| manhattan(d.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && devil_alarm(dist, sprinting)
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let d = self.population[i];
                if d.stage != DevilStage::Joey
                    && !matches!(
                        d.behavior,
                        DevilBehavior::Huddle
                            | DevilBehavior::Scattered
                            | DevilBehavior::Denning
                            | DevilBehavior::ShadeResting
                    )
                {
                    count += 1;
                    let mouth = self
                        .nearest_field(&self.dens.clone(), d.pos, 1)
                        .filter(|&m| {
                            manhattan(m, d.pos)
                                < manhattan(d.den, d.pos)
                        })
                        .unwrap_or(d.den);
                    let devil = &mut self.population[i];
                    devil.pos = mouth;
                    devil.behavior = DevilBehavior::Scattered;
                    devil.state_ticks = DEVIL_SCATTER_TICKS
                        + u32::from(devil.rank) * 12;
                    devil.crunch_ticks_left = 0;
                    devil.scatter_total =
                        devil.scatter_total.saturating_add(1);
                }
            }
            // A pouch joey hides in the den with
            // its mother, rejoining the pouch
            // after calm.
            for i in 0..self.population.len() {
                if self.population[i].stage == DevilStage::Joey
                    && self.population[i].behavior
                        != DevilBehavior::Scattered
                {
                    let mother = self
                        .population
                        .iter()
                        .filter(|m| {
                            m.stage == DevilStage::Adult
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
                    joey.behavior = DevilBehavior::Scattered;
                    joey.state_ticks = DEVIL_SCATTER_TICKS
                        + u32::from(joey.rank) * 12;
                    self.joey_hides =
                        self.joey_hides.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.scatters = self.scatters.saturating_add(count);
                self.alarm_cooldown = DEVIL_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(DevilEvent::Alarm { count });
            }
        }

        let mob_out = self.activity >= 300
            && !self.heat_shade
            && self.frost_recovery == 0;
        let stepping = self.ticks.is_multiple_of(DEVIL_STEP_TICKS);
        let centroid = self.centroid;
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|d| {
                d.stage == DevilStage::Adult && !d.male
            })
            .map(|d| d.pos)
            .collect();
        let mut reemerged_now = 0u32;
        let mut bouts_done: Vec<(DevilCoat, u32, u8)> =
            Vec::new();
        let mut cleaned_now: Vec<DevilCoat> = Vec::new();
        for i in 0..self.population.len() {
            let d = self.population[i];
            // The scatter runs first: hidden in
            // the den, immobile, then a re-emerge.
            if d.behavior == DevilBehavior::Scattered {
                let devil = &mut self.population[i];
                devil.state_ticks =
                    devil.state_ticks.saturating_sub(1);
                if devil.state_ticks == 0 {
                    devil.behavior =
                        if devil.stage == DevilStage::Joey {
                            DevilBehavior::Pouch
                        } else {
                            DevilBehavior::Resting
                        };
                    self.reemergences =
                        self.reemergences.saturating_add(1);
                    reemerged_now += 1;
                }
                continue;
            }
            // Joeys ride in the pouch: pouch cell
            // is the nearest mother's cell, belly
            // growing on hers.
            if d.stage == DevilStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let devil = &mut self.population[i];
                devil.behavior = DevilBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, d.pos))
                {
                    devil.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && devil.belly < DEVIL_BELLY_MAX
                {
                    devil.belly += 1;
                }
                continue;
            }
            if frost_refuge || self.frost_recovery > 0 {
                // Frost, or the long huddle
                // recovery after it: cold and still
                // in the den.
                self.population[i].behavior =
                    DevilBehavior::Huddle;
                continue;
            }
            if self.heat_shade
                || d.heat >= DEVIL_HEAT_FLUSH_AT
            {
                // Heat: back to the den shade and
                // rest it off. Nobody feeds now.
                let mouth = self
                    .nearest_field(&self.dens.clone(), d.pos, 1)
                    .unwrap_or(d.den);
                if d.pos == mouth {
                    self.population[i].behavior =
                        DevilBehavior::ShadeResting;
                    if self.ticks.is_multiple_of(2) {
                        self.population[i].heat =
                            self.population[i]
                                .heat
                                .saturating_sub(2);
                    }
                } else {
                    self.population[i].behavior =
                        DevilBehavior::ScentTracking;
                    self.population[i].target = mouth;
                    if stepping {
                        let next =
                            self.step_toward(d.pos, mouth);
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            // Day denning: asleep in the den,
            // vanished, heat shedding; the mob
            // wakes when the hour turns kind.
            if d.behavior == DevilBehavior::Denning {
                self.denning_ticks =
                    self.denning_ticks.saturating_add(1);
                let devil = &mut self.population[i];
                if self.ticks.is_multiple_of(2) {
                    devil.heat = devil.heat.saturating_sub(1);
                }
                devil.state_ticks =
                    devil.state_ticks.saturating_sub(1);
                if mob_out {
                    devil.behavior = DevilBehavior::Resting;
                } else if devil.state_ticks == 0 {
                    devil.state_ticks = 60;
                }
                continue;
            }
            if !mob_out {
                // The day shift, or weather too
                // poor to hunt in: home to the den
                // and down into it.
                if d.pos == d.den
                    || manhattan(d.pos, d.den) <= 1
                {
                    self.start_denning(i);
                } else {
                    self.population[i].behavior =
                        DevilBehavior::ScentTracking;
                    self.population[i].target = d.den;
                    if stepping {
                        let next =
                            self.step_toward(d.pos, d.den);
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            self.foraging_ticks =
                self.foraging_ticks.saturating_add(1);
            // Crunch bout in progress: the
            // dominant feeds, bone and all —
            // unless a bigger devil has arrived
            // hungry, and then it yields.
            if d.crunch_ticks_left > 0 {
                if self.blocking_dominant(i, d.target).is_some()
                {
                    let devil = &mut self.population[i];
                    devil.crunch_ticks_left = 0;
                    devil.bout_crunches = 0;
                    devil.behavior = DevilBehavior::Circling;
                    devil.state_ticks = DEVIL_CIRCLE_TICKS;
                    self.yields = self.yields.saturating_add(1);
                    events.push(DevilEvent::Yielded {
                        coat: d.coat,
                    });
                    continue;
                }
                self.feeding_ticks =
                    self.feeding_ticks.saturating_add(1);
                self.population[i].behavior =
                    DevilBehavior::Feeding;
                let stock = self.carcass_at(d.target);
                if self
                    .ticks
                    .is_multiple_of(DEVIL_CRUNCH_STEP_TICKS)
                    && stock > 0
                {
                    self.crunches_taken =
                        self.crunches_taken.saturating_add(1);
                    let devil = &mut self.population[i];
                    devil.bout_crunches =
                        devil.bout_crunches.saturating_add(1);
                    devil.crunch_total =
                        devil.crunch_total.saturating_add(1);
                    devil.heat = (devil.heat
                        + DEVIL_HEAT_PER_CRUNCH)
                        .min(DEVIL_HEAT_MAX);
                    if devil.bout_crunches.is_multiple_of(3) {
                        if devil.belly < DEVIL_BELLY_MAX {
                            devil.belly += 1;
                        } else if devil.fat_reserve
                            < DEVIL_FAT_MAX
                        {
                            devil.fat_reserve += 1;
                            self.fat_stored = self
                                .fat_stored
                                .saturating_add(1);
                        }
                    }
                    if devil.bout_crunches.is_multiple_of(3)
                        && let Some(idx) = self.index(d.target)
                        && let Some(cell) =
                            self.carcasses.get_mut(idx)
                    {
                        *cell = cell.saturating_sub(1);
                        if *cell == 0 {
                            self.carcasses_cleaned = self
                                .carcasses_cleaned
                                .saturating_add(1);
                            cleaned_now.push(d.coat);
                            if let Some(bone) =
                                self.bones.get_mut(idx)
                            {
                                *bone = DEVIL_MAX;
                            }
                            if let Some(ripe) =
                                self.ripeness.get_mut(idx)
                            {
                                *ripe = 0;
                            }
                        }
                    }
                }
                let stock_left = self.carcass_at(d.target);
                let devil = &mut self.population[i];
                devil.crunch_ticks_left -= 1;
                if devil.crunch_ticks_left == 0
                    || stock_left == 0
                {
                    devil.crunch_ticks_left = 0;
                    devil.bout_timer =
                        420 + u32::from(devil.rank) * 40;
                    devil.bout_total =
                        devil.bout_total.saturating_add(1);
                    bouts_done.push((
                        d.coat,
                        devil.bout_crunches,
                        d.bout_richness,
                    ));
                    devil.bout_crunches = 0;
                    devil.behavior = DevilBehavior::Resting;
                }
                continue;
            }
            // Circling and displaying at the
            // carcass: the subordinates wait,
            // teeth shown, for the hierarchy to
            // clear.
            if matches!(
                d.behavior,
                DevilBehavior::Circling
                    | DevilBehavior::Displaying
            ) {
                self.circling_ticks =
                    self.circling_ticks.saturating_add(1);
                let devil = &mut self.population[i];
                devil.bout_timer =
                    devil.bout_timer.saturating_sub(1);
                devil.state_ticks =
                    devil.state_ticks.saturating_sub(1);
                devil.display_timer =
                    devil.display_timer.saturating_sub(1);
                if d.behavior == DevilBehavior::Displaying {
                    if devil.display_timer == 0 {
                        devil.behavior = DevilBehavior::Circling;
                        devil.display_timer =
                            DEVIL_DISPLAY_TICKS;
                    }
                } else if devil.display_timer == 0 {
                    let screech = devil.screech_next;
                    devil.screech_next = !screech;
                    devil.behavior = DevilBehavior::Displaying;
                    devil.display_timer = 20;
                    devil.display_total =
                        devil.display_total.saturating_add(1);
                    self.displays =
                        self.displays.saturating_add(1);
                    if screech {
                        self.screeches =
                            self.screeches.saturating_add(1);
                    } else {
                        self.yawns =
                            self.yawns.saturating_add(1);
                    }
                    events.push(DevilEvent::Display {
                        coat: d.coat,
                        screech,
                    });
                }
                // Pace the ring around the carcass.
                if self.ticks.is_multiple_of(DEVIL_STEP_TICKS * 2)
                {
                    let ring: [(i32, i32); 8] = [
                        (1, 0),
                        (1, 1),
                        (0, 1),
                        (-1, 1),
                        (-1, 0),
                        (-1, -1),
                        (0, -1),
                        (1, -1),
                    ];
                    let slot = usize::try_from(
                        (self.ticks / (DEVIL_STEP_TICKS * 2)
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
                    || self.carcass_at(d.target)
                        < DEVIL_CARCASS_MIN
                {
                    self.population[i].behavior =
                        DevilBehavior::Resting;
                }
                continue;
            }
            // Awake in the dark: the nose decides
            // — scent-track to the loudest
            // carcass, feed if the hierarchy
            // allows, circle and display if it
            // does not, or rest sated.
            {
                let devil = &mut self.population[i];
                devil.bout_timer =
                    devil.bout_timer.saturating_sub(1);
            }
            let chosen = self.preferred_carcass(d.pos);
            if let Some((site, stock)) = chosen {
                self.population[i].target = site;
                if manhattan(d.pos, site) <= 1 {
                    // One feeder per carcass: a
                    // bout already under way here
                    // sends everyone else to the
                    // circle, whatever their rank
                    // (the yield rule then hands it
                    // over if a bigger devil is
                    // waiting hungry).
                    let occupied = self
                        .population
                        .iter()
                        .enumerate()
                        .any(|(j, other)| {
                            j != i
                                && other.behavior
                                    == DevilBehavior::Feeding
                                && other.target == site
                        });
                    if occupied
                        || self.blocking_dominant(i, site).is_some()
                    {
                        let devil = &mut self.population[i];
                        devil.behavior = DevilBehavior::Circling;
                        devil.state_ticks = DEVIL_CIRCLE_TICKS;
                        if devil.display_timer == 0 {
                            devil.display_timer = 30;
                        }
                    } else if self.population[i].bout_timer == 0
                    {
                        let devil = &mut self.population[i];
                        devil.behavior = DevilBehavior::Feeding;
                        devil.crunch_ticks_left =
                            DEVIL_CRUNCH_TICKS;
                        devil.bout_crunches = 0;
                        devil.bout_richness = stock;
                        events.push(
                            DevilEvent::FeedingStarted {
                                coat: d.coat,
                            },
                        );
                    } else {
                        self.population[i].behavior =
                            DevilBehavior::Resting;
                    }
                } else {
                    self.population[i].behavior =
                        DevilBehavior::ScentTracking;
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
                    DevilBehavior::ScentTracking;
                self.population[i].target = centroid;
                let next = self.step_toward(d.pos, centroid);
                self.population[i].pos = next;
            } else {
                self.population[i].behavior =
                    DevilBehavior::Resting;
            }
        }
        if reemerged_now > 0 {
            events.push(DevilEvent::Reemerged {
                count: reemerged_now,
            });
        }
        for coat in cleaned_now {
            events.push(DevilEvent::CleanBones { coat });
        }
        // Mothers carrying joeys pay for the
        // pouch out of their own belly, and
        // every belly slowly empties; fat covers
        // the shortfall.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|d| d.stage == DevilStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|d| {
                        d.stage == DevilStage::Adult && !d.male
                    })
                    .max_by_key(|d| d.rank)
            {
                if mother.belly <= 1 && mother.fat_reserve > 0 {
                    mother.fat_reserve -= 1;
                    mother.belly =
                        (mother.belly + 2).min(DEVIL_BELLY_MAX);
                    self.fat_burned =
                        self.fat_burned.saturating_add(1);
                } else {
                    mother.belly =
                        mother.belly.saturating_sub(1);
                }
            }
        }
        if self.ticks.is_multiple_of(180) {
            for devil in &mut self.population {
                if devil.stage == DevilStage::Adult {
                    if devil.belly <= 2 && devil.fat_reserve > 0 {
                        devil.fat_reserve -= 1;
                        devil.belly =
                            (devil.belly + 2).min(DEVIL_BELLY_MAX);
                        self.fat_burned =
                            self.fat_burned.saturating_add(1);
                    } else {
                        devil.belly =
                            devil.belly.saturating_sub(1);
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
        self.feeding_count = 0;
        self.circling_count = 0;
        self.displaying_count = 0;
        self.denning_count = 0;
        self.scattered_count = 0;
        self.shade_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        let mut fat_sum = 0u32;
        let mut heat_sum = 0u32;
        self.max_heat = 0;
        for d in &self.population {
            match d.stage {
                DevilStage::Joey => self.joeys += 1,
                DevilStage::Juvenile => self.juveniles += 1,
                DevilStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(d.belly);
                    fat_sum += u32::from(d.fat_reserve);
                    heat_sum += d.heat;
                    self.max_heat = self.max_heat.max(d.heat);
                },
            }
            if self.is_out(d) {
                self.out_count += 1;
            }
            match d.behavior {
                DevilBehavior::ScentTracking => {
                    self.tracking_count += 1;
                    self.foraging_count += 1;
                },
                DevilBehavior::Feeding => {
                    self.feeding_count += 1;
                },
                DevilBehavior::Circling => {
                    self.circling_count += 1;
                    self.foraging_count += 1;
                },
                DevilBehavior::Displaying => {
                    self.displaying_count += 1;
                    self.foraging_count += 1;
                },
                DevilBehavior::Denning => {
                    self.denning_count += 1;
                },
                DevilBehavior::Scattered => {
                    self.scattered_count += 1;
                    self.alarmed_count += 1;
                },
                DevilBehavior::ShadeResting => {
                    self.shade_count += 1;
                },
                DevilBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                DevilBehavior::Resting | DevilBehavior::Huddle => {
                },
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_fat =
            fat_sum.checked_div(self.adults).unwrap_or(0);
        self.mean_heat =
            heat_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_feeding =
            self.peak_feeding.max(self.feeding_count);
        self.peak_displaying =
            self.peak_displaying.max(self.displaying_count);
        self.peak_denning =
            self.peak_denning.max(self.denning_count);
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

        // Phase bonus for the payoff: night is
        // the devil's hour.
        let phase_bonus = match phase {
            SunPhase::Night => 10,
            SunPhase::Dusk => 6,
            SunPhase::Dawn => 3,
            SunPhase::Day => 0,
        };
        // Bouts complete: the carcass is poorer,
        // the heat load higher, and the witness
        // payoff if it was earned — never for
        // the crowding that scattered the mob.
        for (coat, crunches, richness) in bouts_done {
            self.crunch_bouts =
                self.crunch_bouts.saturating_add(1);
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= DEVIL_WITNESS_TICKS
                && self.confidence >= DEVIL_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let points = DEVIL_BOUT_POINTS
                    + coat.bout_points()
                    + self.out_count * 2
                    + self.displaying_count * 3
                    + self.circling_count * 2
                    + u32::from(richness) * 2
                    + crunches / 2
                    + self.open_dens * 2
                    + self.pouch_count * 2
                    + self.mean_fat
                    + phase_bonus;
                self.witnessed_bouts =
                    self.witnessed_bouts.saturating_add(1);
                self.bout_points =
                    self.bout_points.saturating_add(points);
                self.paid_gate = DEVIL_PAID_COOLDOWN;
                events.push(DevilEvent::BoutWitnessed {
                    coat,
                    out_count: self.out_count,
                    crunches,
                    richness,
                    points,
                    total: self.witnessed_bouts,
                });
            } else {
                events.push(DevilEvent::BoutDone {
                    coat,
                    crunches,
                    richness,
                });
            }
        }

        // Gathering: the mob out together and
        // cohesive over its carcasses.
        if self.out_count >= DEVIL_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = DEVIL_GATHERING_COOLDOWN;
            events.push(DevilEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: bones weather away, dens slump
        // unless they are home dens, which the
        // mob keeps dug.
        if self.ticks.is_multiple_of(600) {
            for cell in &mut self.bones {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(900) {
            for idx in 0..self.dens.len() {
                if self.home_den.get(idx).copied().unwrap_or(0)
                    > 0
                {
                    self.dens[idx] =
                        self.dens[idx].saturating_sub(1).max(5);
                } else {
                    self.dens[idx] =
                        self.dens[idx].saturating_sub(1);
                }
            }
        }
        self.refresh_confidence();
        self.carcass_cells = u32::try_from(
            self.carcasses.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.bone_cells = u32::try_from(
            self.bones.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.scent_cells = u32::try_from(
            self.scent
                .iter()
                .filter(|&&c| c >= DEVIL_SCENT_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.home_dens = u32::try_from(
            self.home_den.iter().filter(|&&c| c > 0).count(),
        )
        .unwrap_or(0);
        self.den_cells = u32::try_from(
            self.dens
                .iter()
                .filter(|&&c| c >= DEVIL_DEN_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);

        // Head over a strong scent plume.
        self.head_scent = self.scent_at(head);
        if self.head_scent >= DEVIL_SCENT_MIN {
            self.head_scent_ticks =
                self.head_scent_ticks.saturating_add(1);
            if !self.was_on_scent {
                events.push(DevilEvent::ScentHit {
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

impl DevilEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "huddled in the dens against the frost";
        }
        if self.frost_recovery > 0 && self.activity <= 150 {
            return "frost huddle recovery";
        }
        if self.heat_shade {
            return "resting in den shade";
        }
        if self.scattered_count > 0 {
            return "scattered into the dens, vanished";
        }
        if self.watching && self.feeding_count > 0 {
            return "crunching under your witness";
        }
        if self.feeding_count > 0
            && self.displaying_count > 0
        {
            return "feasting and screeching over a carcass";
        }
        if self.feeding_count > 0 {
            return "crunching a carcass, bone and all";
        }
        if self.displaying_count > 0 {
            return "yawning and screeching for a turn";
        }
        if self.circling_count > 0 {
            return "circling the carcass, waiting";
        }
        if self.tracking_count > 0 {
            return "scent-tracking through the dark";
        }
        if self.activity < 300 {
            return "denning away the day";
        }
        if self.out_count >= DEVIL_GATHERING_MIN {
            return "mob out over its carcasses";
        }
        if self.out_count > 0 {
            return "stirring toward the scent";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: feeding (`Ψ`)
    /// over displaying (`≋`) over circling
    /// (`◎`) over scent-tracking (`➤`) over
    /// shade-resting (`☼`) over adult (`♞`)
    /// over young-at-foot (`♙`) over joey
    /// (`▪`) over ripe rich carcass (`✜`) over
    /// carcass (`✚`) over clean bones (`☠`)
    /// over home den (`⌘`) over open den
    /// (`⌂`) over strong scent (`∿`). The
    /// denning and scattered are not drawn.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(d) = self.at(point) {
            return Some(match d.behavior {
                DevilBehavior::Feeding => 'Ψ',
                DevilBehavior::Displaying => '≋',
                DevilBehavior::Circling => '◎',
                DevilBehavior::ScentTracking => '➤',
                DevilBehavior::ShadeResting => '☼',
                _ => match d.stage {
                    DevilStage::Adult => '♞',
                    DevilStage::Juvenile => '♙',
                    DevilStage::Joey => '▪',
                },
            });
        }
        let stock = self.carcass_at(point);
        if stock >= DEVIL_CARCASS_RICH
            && self.ripeness_at(point) >= DEVIL_RIPE_AT
        {
            return Some('✜');
        }
        if stock >= DEVIL_CARCASS_MIN {
            return Some('✚');
        }
        if self.bones_at(point) >= DEVIL_DEN_OPEN {
            return Some('☠');
        }
        if self.is_home_den(point)
            && self.den_at(point) >= DEVIL_DEN_OPEN
        {
            return Some('⌘');
        }
        if self.den_at(point) >= DEVIL_DEN_OPEN {
            return Some('⌂');
        }
        if self.scent_at(point) >= DEVIL_SCENT_MIN + 2 {
            return Some('∿');
        }
        None
    }

    /// The colour a devil actually shows: the
    /// blaze flares while feeding and
    /// displaying, paler in shade.
    const fn shown_color(devil: &Devil) -> (u8, u8, u8) {
        let (r, g, b) = devil.coat.color();
        match devil.behavior {
            DevilBehavior::Feeding
            | DevilBehavior::Displaying => (
                r.saturating_add(70),
                g.saturating_add(55),
                b.saturating_add(60),
            ),
            DevilBehavior::Circling => (
                r.saturating_add(35),
                g.saturating_add(28),
                b.saturating_add(32),
            ),
            DevilBehavior::ShadeResting => (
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
        let stock = self.carcass_at(point);
        if stock >= DEVIL_CARCASS_MIN {
            return Some(if self.ripeness_at(point) >= DEVIL_RIPE_AT
            {
                (200, 90, 70)
            } else {
                (170, 110, 85)
            });
        }
        if self.bones_at(point) >= DEVIL_DEN_OPEN {
            return Some((215, 210, 195));
        }
        if self.den_at(point) >= DEVIL_DEN_OPEN {
            return Some(if self.is_home_den(point) {
                (150, 115, 80)
            } else {
                (125, 100, 75)
            });
        }
        if self.scent_at(point) >= DEVIL_SCENT_MIN + 2 {
            return Some((160, 140, 110));
        }
        None
    }

    /// Web/screenshot wash: shown colour over a
    /// devil (deepest mid-feast), rust over
    /// carcasses (deeper as they ripen), bone
    /// white over cleaned bones, earth over
    /// dens, a faint trail over the scent
    /// plume. Same model both renderers; the
    /// denning and scattered wash nothing —
    /// vanished.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(d) = self.at(point) {
            if matches!(
                d.behavior,
                DevilBehavior::Feeding
                    | DevilBehavior::Displaying
                    | DevilBehavior::Circling
            ) {
                return Some((Self::shown_color(&d), 0.55));
            }
            let alpha = match d.stage {
                DevilStage::Adult => 0.42,
                DevilStage::Juvenile => 0.32,
                DevilStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&d), alpha));
        }
        let stock = self.carcass_at(point);
        if stock >= 2 {
            let ripe = self.ripeness_at(point);
            let color = if ripe >= DEVIL_RIPE_AT {
                (200, 90, 70)
            } else {
                (170, 110, 85)
            };
            return Some((
                color,
                f32::from(stock).mul_add(0.04, 0.04),
            ));
        }
        let bones = self.bones_at(point);
        if bones >= 3 {
            return Some((
                (215, 210, 195),
                f32::from(bones).mul_add(0.03, 0.04),
            ));
        }
        let den = self.den_at(point);
        if den >= 3 {
            let color = if self.is_home_den(point) {
                (150, 115, 80)
            } else {
                (125, 100, 75)
            };
            return Some((
                color,
                f32::from(den).mul_add(0.03, 0.04),
            ));
        }
        let scent = self.scent_at(point);
        if scent >= DEVIL_SCENT_MIN {
            return Some((
                (160, 140, 110),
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
            "devil {} · {} adult · {} out · {} feeding · {} displaying · {} circling · {} scent-tracking · {} denning · {} scattered · {} shade-resting · {} young-at-foot · {} joey ({} in pouch) · {} rich carcass(es) ({} site(s), {} bone(s)) · {} open den(s) ({} home) · scent {} cell(s) · fat {} · heat {} (cooling {}/100t) · confidence {} · cohesion {} [m]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.feeding_count,
            self.displaying_count,
            self.circling_count,
            self.tracking_count,
            self.denning_count,
            self.scattered_count,
            self.shade_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.rich_carcasses,
            self.carcass_cells,
            self.bone_cells,
            self.open_dens,
            self.home_dens,
            self.scent_cells,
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
            "Devil Keeper"
        } else if self.witnessed_bouts >= 1 {
            "Feast Witness"
        } else if self.witnessed_emergences >= 1
            || self.displays >= 3
        {
            "Screech Listener"
        } else if self.gatherings >= 1 || self.crunch_bouts >= 3
        {
            "Carcass Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Scent Spotter"
        } else {
            "Den Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "devil: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} carcass(es) appeared, {} crunch bout(s) ({} witnessed +{} pts), {} crunch(es), {} carcass(es) cleaned to bones, {} rotted away, {} display(s) ({} screech(es), {} yawn(s)), {} yield(s), {} den rest(s), {} alarm(s) ({} scatter(s), {} re-emerge(s)), {} foraging tick(s), {} tracking tick(s), {} feeding tick(s), {} circling tick(s), {} denning tick(s), {} pouch tick(s), {} shade session(s), {} frost huddle(s), {} scent tick(s) under head, peak {} adult / {} out / {} feeding / {} displaying / {} denning / {} scattered, peak cohesion {}, peak confidence {}, fat {} stored / {} burned, {} joey hide(s) — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.carcasses_appeared,
            self.crunch_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.crunches_taken,
            self.carcasses_cleaned,
            self.carcasses_rotted,
            self.displays,
            self.screeches,
            self.yawns,
            self.yields,
            self.den_rests,
            self.alarms,
            self.scatters,
            self.reemergences,
            self.foraging_ticks,
            self.tracking_ticks,
            self.feeding_ticks,
            self.circling_ticks,
            self.denning_ticks,
            self.pouch_ticks,
            self.shade_sessions,
            self.huddles,
            self.head_scent_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_feeding,
            self.peak_displaying,
            self.peak_denning,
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
    /// devil fields if they are stale.
    pub fn ensure_devil(&mut self) {
        self.ensure_sugar_glider();
        self.devil
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the devil marks (`m`; F1–F24
    /// are all taken), with audio, narration,
    /// and chat confirmation like every view
    /// verb.
    pub fn toggle_devil_view(&mut self) -> bool {
        self.ensure_devil();
        let view = self.devil.toggle_view();
        self.emit_audio(AudioEvent::Devil {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Devil,
            if view {
                format!(
                    "Devil view on: {}, {} adult(s) ({} out, {} feeding, {} displaying, {} circling, {} scent-tracking, {} denning, {} scattered, {} shade-resting), {} young-at-foot, {} joey(s) ({} in pouch), {} rich carcass(es), {} open den(s) ({} home), confidence {}, cohesion {}; witness a crunch bout from three to seven cells off and it pays, crowding the mob scatters everyone into the dens and pays nothing",
                    self.devil.display_state(),
                    self.devil.adults,
                    self.devil.out_count,
                    self.devil.feeding_count,
                    self.devil.displaying_count,
                    self.devil.circling_count,
                    self.devil.tracking_count,
                    self.devil.denning_count,
                    self.devil.scattered_count,
                    self.devil.shade_count,
                    self.devil.juveniles,
                    self.devil.joeys,
                    self.devil.pouch_count,
                    self.devil.rich_carcasses,
                    self.devil.open_dens,
                    self.devil.home_dens,
                    self.devil.confidence,
                    self.devil.cohesion,
                )
            } else {
                "Devil view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Devil: mob marks {} (m toggles; the mob scent-tracks ripening carcasses at night, the dominant crunches while the rest circle and screech, and the day is spent denning — witness the feast from three to seven cells off, never crowd the mob).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Devil tick (see `devil.rs`): the mob
    /// over the final flora and water. Runs
    /// after sugar glider, before the
    /// Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every devil event narrated"
    )]
    pub fn update_devil(&mut self) {
        if self.state != GameState::Playing
            || !DevilEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_devil();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = DevilFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.devil.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        for event in events {
            match event {
                DevilEvent::Matured {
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
                            format!("devil +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Devil {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the dark",
                                coat.name()
                            )
                        },
                    );
                },
                DevilEvent::Emerged {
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
                            format!("devil EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Devil {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        if witnessed {
                            format!(
                                "A {} joey came out of the pouch under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey came out of the pouch to shadow her",
                                coat.name()
                            )
                        },
                    );
                },
                DevilEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "devil MOB OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "{out_count} devils are out together over their carcasses, cohesion {cohesion}"
                        ),
                    );
                },
                DevilEvent::CarcassAppeared { stock } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 4,
                        detail: stock.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "A fresh carcass of stock {stock} lies somewhere on the ground; its scent plume is already spreading downwind"
                        ),
                    );
                },
                DevilEvent::FeedingStarted { coat } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 4,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "The dominant {}, settled at a carcass to crunch; witness the bout from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                DevilEvent::BoutWitnessed {
                    coat,
                    out_count,
                    crunches,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Devil {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("devil FEAST +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "You witnessed the {} crunch a carcass of richness {richness} in {crunches} crunch(es) and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                DevilEvent::BoutDone {
                    coat,
                    crunches,
                    richness,
                } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 4,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "The {} finished a crunch bout, {crunches} crunch(es) into a carcass of richness {richness}; the next in line circles closer",
                            coat.name()
                        ),
                    );
                },
                DevilEvent::CleanBones { coat } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "A carcass crunched down to clean bones under the {}; nothing wasted, bone and all",
                            coat.name()
                        ),
                    );
                },
                DevilEvent::Display { coat, screech } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 0,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        if screech {
                            format!(
                                "A {} screeched at the carcass, demanding its turn",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} yawned wide at the carcass, teeth shown",
                                coat.name()
                            )
                        },
                    );
                },
                DevilEvent::Yielded { coat } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 2,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "The {} yielded the carcass to a bigger devil and fell back to circling",
                            coat.name()
                        ),
                    );
                },
                DevilEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "devil SCATTER".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "{count} devil(s) scattered into the dens and vanished; crowding pays nothing — witness the feast from three to seven cells off"
                        ),
                    );
                },
                DevilEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "{count} devil(s) re-emerged and resumed as if nothing happened"
                        ),
                    );
                },
                DevilEvent::ScentHit { strength } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        "You crossed a devil scent plume; a ripening carcass lies upwind"
                            .to_string(),
                    );
                },
                DevilEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "{count} devil(s) settled into den shade against the heat"
                        ),
                    );
                },
                DevilEvent::Huddle { count } => {
                    self.emit_audio(AudioEvent::Devil {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Devil,
                        format!(
                            "{count} devil(s) huddled in the dens against the frost; recovery is long"
                        ),
                    );
                },
                DevilEvent::Born { .. } => {},
            }
        }
    }
}
