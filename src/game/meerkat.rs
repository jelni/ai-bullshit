//! Meerkat Engine: the dry ground finally
//! keeps a watch.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the social engines hold
//! together — a capybara herd grazing as one
//! body, an ant colony tending its mound, a
//! wolf pack on the hunt — but `meerkat`
//! appeared in no engine, and nothing in the
//! game kept watch while the others worked.
//! No sentinel stood a mound so the mob could
//! dig head-down, no alarm call said *what*
//! was coming, nobody stayed home with the
//! pups and went hungry for it, and nobody
//! taught a juvenile by dropping it a dead
//! scorpion first.
//!
//! The Meerkat Engine puts the watch in:
//!
//! * **Vigilance is a rotation, and it costs
//!   the watcher.** While the mob is out, a
//!   target number of sentinels (one, plus
//!   one per five adults) must stand the
//!   mounds. A sentinel does not dig and
//!   slowly goes hungry; fatigue builds over
//!   a shift until a relief — chosen from the
//!   best-fed foragers, as real mobs choose —
//!   takes the mound and the tired watcher
//!   drops back to digging. Coverage (how
//!   much of the target watch is actually
//!   standing) is measured every tick, and it
//!   is what the player is asked to witness.
//! * **Alarm calls are typed.** Sprint past
//!   the mob and the sentinel calls *aerial*:
//!   everyone freezes, scans, then bolts for
//!   the bolt-holes and stays under long.
//!   Creep close on the ground and the call
//!   is *terrestrial*: no freeze, an instant
//!   bolt, and the mob re-emerges sooner to
//!   bark at the hole mouths. Crowding pays
//!   nothing, ever.
//! * **Somebody stays with the pups.** When
//!   pups are in the burrow, one adult
//!   babysits — it does not forage and goes
//!   hungry — and the duty rotates to whoever
//!   has served least, so no one meerkat
//!   starves for the mob. Well-fed adults
//!   teach juveniles, dropping prey for them
//!   at a cost to their own belly.
//! * **Witness the watch.** A sentinel up,
//!   three or more digging head-down, the
//!   mob out together: stay three to seven
//!   cells from the centroid, not sprinting,
//!   while the watch holds, and it pays —
//!   scaled by sentinels standing, foragers
//!   trusting them, pups at home, and a dawn
//!   bonus while the mob suns itself in a
//!   line. One paid watch per long while.
//! * **The day has a shape.** Dawn is for
//!   sunning; heatwave noon sends the mob
//!   under for a siesta; frost huddles it
//!   down with a recovery that outlasts the
//!   front; night is underground. Grub
//!   patches thin under digging and recover
//!   rested; diggings linger as soft going.
//! * **Visible.** Sentinels on mounds,
//!   foragers, the babysitter, sunning,
//!   the freeze, the bolt, mounds, bolt-holes,
//!   grub patches, and diggings paint in
//!   terminal, web, and screenshot; F17
//!   toggles them (F1-F16 are all taken), and
//!   the HUD segment reports the mob by role
//!   and its sentinel coverage.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same dawn always
//! raises the same mob, in terminal, web,
//! screenshot, and replay. No RNG stream
//! is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most meerkats (all stages) alive at once.
pub const MEERKAT_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const MEERKAT_ADULT_CAP: usize = 12;
/// Ticks a pup stays in the burrow.
pub const MEERKAT_PUP_TICKS: u32 = 1_000;
/// Ticks a juvenile grows before it is an adult.
pub const MEERKAT_JUVENILE_TICKS: u32 = 1_400;
/// Ticks an adult lives before departing.
pub const MEERKAT_ADULT_TICKS: u32 = 5_400;
/// Ticks between one-cell mob steps.
pub const MEERKAT_STEP_TICKS: u64 = 4;
/// Ticks one sentinel shift lasts before relief.
pub const MEERKAT_SHIFT_TICKS: u32 = 220;
/// Settled-watch ticks before a watch completes.
pub const MEERKAT_WATCH_TICKS: u32 = 70;
/// Witness ticks three-to-seven cells from the
/// centroid that earn the payout.
pub const MEERKAT_WITNESS_TICKS: u32 = 40;
/// Meerkats out together that make a mob gathering.
pub const MEERKAT_GATHERING_MIN: u32 = 6;
/// Ticks between gathering announcements.
pub const MEERKAT_GATHERING_COOLDOWN: u32 = 900;
/// Ticks the mob freezes at an aerial alarm.
pub const MEERKAT_FREEZE_TICKS: u32 = 20;
/// Ticks the mob bolts after an alarm.
pub const MEERKAT_FLEE_TICKS: u32 = 45;
/// Ticks underground after an aerial alarm.
pub const MEERKAT_UNDERGROUND_AERIAL: u32 = 160;
/// Ticks underground after a terrestrial alarm.
pub const MEERKAT_UNDERGROUND_TERRESTRIAL: u32 = 70;
/// Ticks after an alarm before it can alarm again.
pub const MEERKAT_ALARM_COOLDOWN: u32 = 320;
/// Digging strength that rewards the head.
pub const MEERKAT_DIGGING_MIN: u8 = 4;
/// Field strength cap.
pub const MEERKAT_MAX: u8 = 9;
/// Grub strength a forager will dig.
pub const MEERKAT_GRUB_DIG_MIN: u8 = 4;
/// Grub strength that reads as thinned out.
pub const MEERKAT_GRUB_THIN: u8 = 2;
/// Most sentinel mounds seeded.
pub const MEERKAT_MOUND_CAP: u32 = 8;
/// Most bolt-holes seeded.
pub const MEERKAT_BOLT_HOLE_CAP: u32 = 10;
/// Most grub patches seeded.
pub const MEERKAT_GRUB_CAP: u32 = 14;
/// Mound strength that holds a sentinel.
pub const MEERKAT_MOUND_MIN: u8 = 4;
/// Base points a witnessed watch pays.
pub const MEERKAT_WATCH_POINTS: u32 = 14;
/// Anti-farm gate: one paid watch per long while.
pub const MEERKAT_PAID_COOLDOWN: u32 = 900;
/// Ticks of huddle recovery after frost.
pub const MEERKAT_HUDDLE_RECOVERY: u32 = 450;
/// Ticks of slow recovery after cold.
pub const MEERKAT_COLD_RECOVERY: u32 = 140;
/// Breeding-season cycle length.
pub const MEERKAT_BREEDING_TICKS: u64 = 1_800;
/// Belly cap: a full meerkat volunteers.
pub const MEERKAT_BELLY_MAX: u8 = 9;
/// Dawn ticks the mob spends sunning.
pub const MEERKAT_SUN_TICKS: u32 = 130;

/// The five coats of the dry ground,
/// common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MeerkatCoat {
    #[default]
    Sandy,
    Grizzled,
    Pale,
    Rusty,
    Golden,
}

impl MeerkatCoat {
    pub const ALL: [Self; 5] = [
        Self::Sandy,
        Self::Grizzled,
        Self::Pale,
        Self::Rusty,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sandy => "sandy meerkat",
            Self::Grizzled => "grizzled meerkat",
            Self::Pale => "pale meerkat",
            Self::Rusty => "rusty meerkat",
            Self::Golden => "golden meerkat",
        }
    }

    /// Coat colour (r, g, b): a sentinel in
    /// full sun reads paler, an alarmed one
    /// paler still.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Sandy => (195, 165, 115),
            Self::Grizzled => (150, 130, 105),
            Self::Pale => (220, 200, 160),
            Self::Rusty => (185, 120, 70),
            Self::Golden => (230, 185, 95),
        }
    }

    /// Alarm-call pitch as a MIDI-ish note:
    /// the golden calls high, the grizzled low.
    #[must_use]
    pub const fn call_note(self) -> u8 {
        match self {
            Self::Sandy => 74,
            Self::Grizzled => 68,
            Self::Pale => 79,
            Self::Rusty => 82,
            Self::Golden => 88,
        }
    }

    /// Points one witnessed watch led by
    /// this coat earns before scaling.
    #[must_use]
    pub const fn watch_points(self) -> u32 {
        match self {
            Self::Sandy => 7,
            Self::Grizzled => 9,
            Self::Pale => 11,
            Self::Rusty => 13,
            Self::Golden => 22,
        }
    }

    /// Bonus for witnessing this coat mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.watch_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Rusty,
            4..=7 => Self::Pale,
            8..=12 => Self::Grizzled,
            _ => Self::Sandy,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MeerkatStage {
    #[default]
    Pup,
    Juvenile,
    Adult,
}

impl MeerkatStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pup => "pup",
            Self::Juvenile => "juvenile",
            Self::Adult => "meerkat",
        }
    }
}

/// What one meerkat is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MeerkatBehavior {
    #[default]
    Resting,
    Foraging,
    Sentinel,
    Babysitting,
    Sunning,
    Frozen,
    Fleeing,
    Underground,
}

/// The two alarm calls: the sentinel says
/// *what* is coming, and the mob answers
/// differently.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MeerkatAlarm {
    /// Something fast overhead: freeze,
    /// scan, bolt, stay under long.
    #[default]
    Aerial,
    /// Something creeping on the ground:
    /// bolt at once, re-emerge sooner.
    Terrestrial,
}

impl MeerkatAlarm {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Aerial => "aerial",
            Self::Terrestrial => "terrestrial",
        }
    }

    /// Ticks spent underground for this call.
    #[must_use]
    pub const fn underground_ticks(self) -> u32 {
        match self {
            Self::Aerial => MEERKAT_UNDERGROUND_AERIAL,
            Self::Terrestrial => MEERKAT_UNDERGROUND_TERRESTRIAL,
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Meerkat {
    pub pos: Point,
    pub coat: MeerkatCoat,
    pub stage: MeerkatStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// dominant female leads and only she
    /// pups, as in a real mob.
    pub male: bool,
    /// Dominance rank, higher leads: pups
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: MeerkatBehavior,
    /// Belly load: foraging fills it,
    /// sentinel and babysitting duty drain
    /// it, and the well-fed volunteer.
    pub belly: u8,
    /// Ticks on the current sentinel shift.
    pub shift_ticks: u32,
    /// Lifetime sentinel ticks served.
    pub sentinel_total: u32,
    /// Lifetime babysitting ticks served:
    /// duty rotates to whoever served least.
    pub babysit_total: u32,
    /// Ticks left frozen at an aerial alarm.
    pub freeze_ticks: u32,
    /// Ticks left bolting for a bolt-hole.
    pub flee_ticks: u32,
    /// Ticks left underground after an alarm.
    pub underground_ticks: u32,
    /// Which alarm sent it under.
    pub last_alarm: MeerkatAlarm,
}

impl Default for Meerkat {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: MeerkatCoat::default(),
            stage: MeerkatStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: MeerkatBehavior::default(),
            belly: 5,
            shift_ticks: 0,
            sentinel_total: 0,
            babysit_total: 0,
            freeze_ticks: 0,
            flee_ticks: 0,
            underground_ticks: 0,
            last_alarm: MeerkatAlarm::default(),
        }
    }
}

/// Landscape snapshots one meerkat tick reads.
#[derive(Clone, Copy)]
pub struct MeerkatFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl MeerkatFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Dry-ground strength of one cell.
///
/// The Kalahari in miniature: dry, open,
/// sparsely vegetated ground is home —
/// mounds to stand, sand to dig. Standing
/// water is useless, deep current and flame
/// are nothing to a meerkat.
#[must_use]
pub fn meerkat_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = match depth {
        0 => {
            6 + i32::from(density) / 3
                - i32::from(moisture) / 3
        },
        _ => 2,
    };
    u8::try_from(score.clamp(0, i32::from(MEERKAT_MAX)))
        .unwrap_or(MEERKAT_MAX)
}

/// How readily the mob is out, permille.
///
/// Meerkats are diurnal and sun-loving:
/// dawn brings the whole mob out to sun
/// and dig, day keeps it foraging, dusk
/// winds down, night is underground.
/// Clear and bloom are friends; rain is
/// endured, storm and gale drive it in,
/// frost shuts it down outright. Heatwave
/// keeps a middling share — the siesta
/// (see the tick) does the rest.
#[must_use]
pub const fn meerkat_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 950,
        Front::LeafFall => 900,
        Front::Fog => 800,
        Front::Rain => 700,
        Front::Heatwave => 600,
        Front::Gale => 450,
        Front::Storm => 300,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dawn => 1_000,
        SunPhase::Day => 950,
        SunPhase::Dusk => 650,
        SunPhase::Night => 0,
    };
    front_share * phase_share / 1_000
}

/// Which alarm call the head provokes.
///
/// Sprinting past within five cells
/// reads as something fast overhead — the
/// aerial call. Creeping within two cells
/// on the ground is the terrestrial call.
/// A quiet player three to seven cells from
/// the centroid, not sprinting, is tolerated
/// and can witness the watch.
#[must_use]
pub const fn meerkat_alarm(
    dist: u32,
    sprinting: bool,
) -> Option<MeerkatAlarm> {
    if sprinting && dist <= 5 {
        Some(MeerkatAlarm::Aerial)
    } else if dist <= 2 {
        Some(MeerkatAlarm::Terrestrial)
    } else {
        None
    }
}

/// Sentinels a mob of this many adults
/// wants standing: one, plus one per five
/// adults, never more than three.
#[must_use]
pub const fn meerkat_sentinel_target(adults: u32) -> u32 {
    if adults == 0 {
        0
    } else {
        let target = 1 + adults / 5;
        if target > 3 { 3 } else { target }
    }
}

/// Something the meerkat engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeerkatEvent {
    /// A pup was born in the burrow.
    Born { coat: MeerkatCoat },
    /// A juvenile matured into the mob.
    Matured {
        coat: MeerkatCoat,
        witnessed: bool,
        points: u32,
    },
    /// The mob out together under a sentinel.
    Gathering { out_count: u32, coverage: u32 },
    /// A witnessed watch paid.
    WatchWitnessed {
        coat: MeerkatCoat,
        sentinels: u32,
        foragers: u32,
        points: u32,
        total: u32,
    },
    /// A watch completed, unwitnessed or unpaid.
    Watch { coat: MeerkatCoat },
    /// A typed alarm call went up.
    Alarm { kind: MeerkatAlarm, count: u32 },
    /// The mob bolted for the bolt-holes.
    Bolted { kind: MeerkatAlarm, count: u32 },
    /// A meerkat re-emerged from underground.
    Emerged { coat: MeerkatCoat },
    /// A relief took the mound from a tired
    /// sentinel: the rotation turned.
    Relief { coat: MeerkatCoat },
    /// An adult dropped prey for a juvenile.
    Teaching { coat: MeerkatCoat },
    /// A grub patch thinned out under digging.
    GrubThinned { coat: MeerkatCoat },
    /// Heat sent the mob under for a siesta.
    Siesta { count: u32 },
    /// Frost huddled the mob down.
    Huddle { count: u32 },
    /// The head crossed soft diggings.
    DiggingHit { strength: u8 },
}

/// The mob's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gathering/watch/siesta latches, like neighbouring engines"
)]
#[serde(default)]
pub struct MeerkatEngine {
    /// Meerkat marks visible (F17 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Dry-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Sentinel-mound strength per cell.
    pub mounds: Vec<u8>,
    /// Bolt-hole strength per cell: where
    /// the mob vanishes at an alarm.
    pub bolt_holes: Vec<u8>,
    /// Grub-patch strength per cell: dug
    /// down by foragers, recovering rested.
    pub grubs: Vec<u8>,
    /// Digging strength per cell, fading
    /// only very slowly (soft going).
    pub diggings: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Meerkat>,
    /// Whether the founding mob was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub pups: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Meerkats currently out of the burrow.
    pub out_count: u32,
    /// Sentinels currently standing watch.
    pub sentinel_count: u32,
    /// Sentinels the mob wants standing.
    pub sentinel_target: u32,
    /// Sentinel coverage permille: standing
    /// over target, capped at 1000.
    pub coverage: u32,
    /// Meerkats currently digging head-down.
    pub foraging_count: u32,
    /// Adults currently babysitting pups.
    pub babysitting_count: u32,
    /// Meerkats currently sunning.
    pub sunning_count: u32,
    /// Meerkats frozen, fleeing, or under.
    pub alarmed_count: u32,
    /// Mob centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading (dominant) adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Settled-watch ticks built so far.
    pub settle_ticks: u32,
    /// Witness ticks kept this watch.
    pub watch_ticks: u32,
    /// Dawn ticks spent sunning so far.
    pub sun_ticks: u32,
    /// Ticks of huddle recovery left.
    pub huddle_recovery: u32,
    /// Whether a watch is being witnessed
    /// beside the head.
    pub watching: bool,
    /// Whether heat has sent the mob under
    /// for a siesta this tick.
    pub heat_retreat: bool,
    /// Digging strength under the head.
    pub head_digging: u8,
    /// Mound strength under the head.
    pub head_mound: u8,
    /// Bolt-hole strength under the head.
    pub head_bolt_hole: u8,
    /// Mound cells as of the last tick.
    pub mound_cells: u32,
    /// Bolt-hole cells as of the last tick.
    pub bolt_hole_cells: u32,
    /// Grub cells as of the last tick.
    pub grub_cells: u32,
    /// Dry-ground cells as of the last tick.
    pub habitat_cells: u32,
    /// Digging cells as of the last tick.
    pub digging_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub steps: u32,
    pub gatherings: u32,
    pub watches: u32,
    pub witnessed_watches: u32,
    pub watch_points: u32,
    pub alarms: u32,
    pub aerial_alarms: u32,
    pub terrestrial_alarms: u32,
    pub alarmed: u32,
    pub bolts: u32,
    pub emergences: u32,
    pub reliefs: u32,
    pub teachings: u32,
    pub digs: u32,
    pub grub_thinnings: u32,
    pub sentinel_ticks: u32,
    pub babysit_ticks: u32,
    pub sunning_ticks: u32,
    pub siestas: u32,
    pub huddles: u32,
    pub digging_ticks: u32,
    pub mound_ticks: u32,
    pub bolt_hole_ticks: u32,
    pub peak_sentinels: u32,
    pub peak_foraging: u32,
    pub peak_alarmed: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_coverage: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid watch per
    /// long while, however steady the mob.
    watch_gate: u32,
    teach_cooldown: u32,
    was_siesta: bool,
    was_huddle: bool,
    was_on_digging: bool,
}

impl Default for MeerkatEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            mounds: Vec::new(),
            bolt_holes: Vec::new(),
            grubs: Vec::new(),
            diggings: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Day,
            activity: 0,
            pups: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            sentinel_count: 0,
            sentinel_target: 0,
            coverage: 0,
            foraging_count: 0,
            babysitting_count: 0,
            sunning_count: 0,
            alarmed_count: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            settle_ticks: 0,
            watch_ticks: 0,
            sun_ticks: 0,
            huddle_recovery: 0,
            watching: false,
            heat_retreat: false,
            head_digging: 0,
            head_mound: 0,
            head_bolt_hole: 0,
            mound_cells: 0,
            bolt_hole_cells: 0,
            grub_cells: 0,
            habitat_cells: 0,
            digging_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            steps: 0,
            gatherings: 0,
            watches: 0,
            witnessed_watches: 0,
            watch_points: 0,
            alarms: 0,
            aerial_alarms: 0,
            terrestrial_alarms: 0,
            alarmed: 0,
            bolts: 0,
            emergences: 0,
            reliefs: 0,
            teachings: 0,
            digs: 0,
            grub_thinnings: 0,
            sentinel_ticks: 0,
            babysit_ticks: 0,
            sunning_ticks: 0,
            siestas: 0,
            huddles: 0,
            digging_ticks: 0,
            mound_ticks: 0,
            bolt_hole_ticks: 0,
            peak_sentinels: 0,
            peak_foraging: 0,
            peak_alarmed: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_coverage: 0,
            toggles: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            watch_gate: 0,
            teach_cooldown: 0,
            was_siesta: false,
            was_huddle: false,
            was_on_digging: false,
        }
    }
}

/// Deterministic cell hash: same dawn, same mob.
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

impl MeerkatEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding mob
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
        self.mounds = vec![0; cells];
        self.bolt_holes = vec![0; cells];
        self.grubs = vec![0; cells];
        self.diggings = vec![0; cells];
    }

    /// Whether the fields are sized yet
    /// (renderers skip the marks until the first
    /// reset/tick).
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
    pub fn mound_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.mounds.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn bolt_hole_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.bolt_holes.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn grub_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.grubs.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn digging_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.diggings.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (sentinels, adults, and any alarm
    /// flash — a digging juvenile does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == MeerkatStage::Adult
                || s.behavior == MeerkatBehavior::Sentinel
                || s.freeze_ticks > 0
                || s.flee_ticks > 0
        })
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches).
    /// Underground meerkats are not shown.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Meerkat> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != MeerkatBehavior::Underground
            })
            .max_by_key(|s| match s.stage {
                MeerkatStage::Adult => 2,
                MeerkatStage::Juvenile => 1,
                MeerkatStage::Pup => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests). A staged adult is female,
    /// so she can lead and pup; use
    /// `add_ranked` for a chosen sex/rank.
    pub fn add(
        &mut self,
        pos: Point,
        coat: MeerkatCoat,
        stage: MeerkatStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and dominance rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: MeerkatCoat,
        stage: MeerkatStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < MEERKAT_POPULATION_CAP {
            self.population.push(Meerkat {
                pos,
                coat,
                stage,
                male,
                rank,
                ..Meerkat::default()
            });
        }
        self.generated = true;
    }

    /// Stage a sentinel mound directly.
    pub fn add_mound(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.mounds.get_mut(idx))
        {
            *cell = strength.min(MEERKAT_MAX);
        }
        self.generated = true;
    }

    /// Stage a bolt-hole directly.
    pub fn add_bolt_hole(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.bolt_holes.get_mut(idx))
        {
            *cell = strength.min(MEERKAT_MAX);
        }
        self.generated = true;
    }

    /// Stage a grub patch directly.
    pub fn add_grub(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.grubs.get_mut(idx))
        {
            *cell = strength.min(MEERKAT_MAX);
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when the dominant female may pup.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / MEERKAT_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &MeerkatFields<'_>, idx: usize) -> u8 {
        meerkat_habitat_strength(
            MeerkatFields::get(fields.depth, idx),
            MeerkatFields::get(fields.moisture, idx),
            MeerkatFields::get(fields.density, idx),
            MeerkatFields::get(fields.flame, idx),
        )
    }

    /// The leading adult: highest rank,
    /// females first (the dominant female
    /// leads the mob).
    fn leader(&self) -> Option<Meerkat> {
        self.population
            .iter()
            .filter(|s| s.stage == MeerkatStage::Adult)
            .max_by_key(|s| (s.rank, !s.male))
            .copied()
    }

    /// Recompute centroid and the leader's
    /// rank from the living mob.
    fn refresh_mob_metrics(&mut self) {
        let grown: Vec<&Meerkat> = self
            .population
            .iter()
            .filter(|s| s.stage != MeerkatStage::Pup)
            .collect();
        if grown.is_empty() {
            self.leader_rank = 0;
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
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
    }

    /// Seed mounds, bolt-holes, and grub
    /// patches spaced over the best dry
    /// ground, then the founding mob around
    /// the best cell with ranks already
    /// sorted, pups at the burrow, so the
    /// watch is visible from the first
    /// minute. On a bare board the driest
    /// open ground stands in.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &MeerkatFields<'_>) {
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
                        9u8.saturating_sub(MeerkatFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x0E50),
            )
        });
        let mut mound_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if mound_points.len()
                >= usize::try_from(MEERKAT_MOUND_CAP).unwrap_or(8)
            {
                break;
            }
            let point = self.point_of(idx);
            if mound_points
                .iter()
                .any(|&m| manhattan(m, point) < 6)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0E51);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_mound(point, strength);
            mound_points.push(point);
        }
        let mut hole_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if hole_points.len()
                >= usize::try_from(MEERKAT_BOLT_HOLE_CAP)
                    .unwrap_or(10)
            {
                break;
            }
            let point = self.point_of(idx);
            if hole_points
                .iter()
                .any(|&m| manhattan(m, point) < 5)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0E52);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_bolt_hole(point, strength);
            hole_points.push(point);
        }
        let mut grub_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if grub_points.len()
                >= usize::try_from(MEERKAT_GRUB_CAP).unwrap_or(14)
            {
                break;
            }
            let point = self.point_of(idx);
            if grub_points
                .iter()
                .any(|&m| manhattan(m, point) < 4)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0E53);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_grub(point, strength);
            grub_points.push(point);
        }
        let Some(&(_, best_idx)) = ranked.first() else {
            return;
        };
        let home = self.point_of(best_idx);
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
            MeerkatStage::Adult,
            MeerkatStage::Adult,
            MeerkatStage::Adult,
            MeerkatStage::Adult,
            MeerkatStage::Adult,
            MeerkatStage::Adult,
            MeerkatStage::Juvenile,
            MeerkatStage::Juvenile,
            MeerkatStage::Pup,
            MeerkatStage::Pup,
            MeerkatStage::Pup,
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
                cell_hash(self.seed, point.x, point.y, 0x0E54);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Meerkat {
                pos: point,
                coat: MeerkatCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                belly: 4 + u8::try_from(roll % 5).unwrap_or(0),
                ..Meerkat::default()
            });
        }
        self.refresh_mob_metrics();
    }
}

impl MeerkatEngine {
    fn lay_digging(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.diggings.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(MEERKAT_MAX));
        }
    }

    /// Whether this meerkat is out right now:
    /// not frozen, fleeing, or underground,
    /// and the hour is kind.
    const fn is_out(&self, meerkat: &Meerkat) -> bool {
        meerkat.freeze_ticks == 0
            && meerkat.flee_ticks == 0
            && meerkat.underground_ticks == 0
            && self.activity >= 300
    }

    /// Best grub strength within digging
    /// range (one cell) of a meerkat.
    fn grub_near(&self, pos: Point) -> Option<(Point, u8)> {
        let mut best: Option<(Point, u8)> = None;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let (Ok(nx), Ok(ny)) = (
                    u16::try_from(i32::from(pos.x) + dx),
                    u16::try_from(i32::from(pos.y) + dy),
                ) else {
                    continue;
                };
                let point = Point { x: nx, y: ny };
                let strength = self.grub_at(point);
                if strength >= MEERKAT_GRUB_DIG_MIN
                    && best.is_none_or(|(_, s)| strength > s)
                {
                    best = Some((point, strength));
                }
            }
        }
        best
    }

    /// Nearest strong cell of a field to a
    /// point (mounds and bolt-holes).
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

    /// One step toward a target, preferring
    /// the axis with more ground to cover.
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

    /// Assign today's roles: babysitter first
    /// (least-served adult, when pups are in
    /// the burrow), then the sentinel watch
    /// (current sentinels keep the mound
    /// until their shift runs out or their
    /// belly empties; vacancies go to the
    /// best-fed foragers — the well-fed
    /// volunteer), everyone else forages, or
    /// suns at dawn. Returns relief coats:
    /// tired sentinels relieved this tick.
    #[expect(
        clippy::too_many_lines,
        reason = "one assignment: babysitter, sentinel watch, sunning"
    )]
    fn assign_roles(&mut self) -> Vec<MeerkatCoat> {
        let mut reliefs = Vec::new();
        let adults: Vec<usize> = self
            .population
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.stage == MeerkatStage::Adult
                    && s.freeze_ticks == 0
                    && s.flee_ticks == 0
                    && s.underground_ticks == 0
            })
            .map(|(i, _)| i)
            .collect();
        if adults.is_empty() || self.activity < 300 {
            return reliefs;
        }
        let pups = self
            .population
            .iter()
            .filter(|s| s.stage == MeerkatStage::Pup)
            .count();
        // Babysitter: least lifetime duty,
        // keeping the current sitter while
        // their shift is young so the duty
        // reads as a shift, not a flicker.
        let babysitter: Option<usize> = if pups > 0
            && adults.len() > 1
        {
            let current = adults.iter().copied().find(|&i| {
                self.population[i].behavior
                    == MeerkatBehavior::Babysitting
                    && !self.population[i]
                        .babysit_total
                        .is_multiple_of(MEERKAT_SHIFT_TICKS)
            });
            current.or_else(|| {
                adults.iter().copied().min_by_key(|&i| {
                    (
                        self.population[i].babysit_total,
                        std::cmp::Reverse(
                            self.population[i].rank,
                        ),
                    )
                })
            })
        } else {
            None
        };
        // Sentinels: keep the standing watch
        // while fresh and fed; relieve the
        // tired, fill from the best-fed.
        let target = meerkat_sentinel_target(
            u32::try_from(adults.len()).unwrap_or(0),
        ) as usize;
        let mut sentinels: Vec<usize> = Vec::new();
        let mut relieved: Vec<usize> = Vec::new();
        for &i in &adults {
            if Some(i) == babysitter {
                continue;
            }
            let s = self.population[i];
            if s.behavior == MeerkatBehavior::Sentinel {
                // A hungry sentinel still stands
                // until the shift ends: relief is
                // a rotation, not a churn.
                if s.shift_ticks < MEERKAT_SHIFT_TICKS {
                    sentinels.push(i);
                } else {
                    reliefs.push(s.coat);
                    relieved.push(i);
                }
            }
        }
        if sentinels.len() > target {
            sentinels.truncate(target);
        }
        if sentinels.len() < target {
            let mut candidates: Vec<usize> = adults
                .iter()
                .copied()
                .filter(|&i| {
                    Some(i) != babysitter
                        && !sentinels.contains(&i)
                        && !relieved.contains(&i)
                })
                .collect();
            // The well-fed volunteer first;
            // ties go to whoever has served
            // least, then to rank.
            candidates.sort_by_key(|&i| {
                let s = self.population[i];
                (
                    std::cmp::Reverse(s.belly),
                    s.sentinel_total,
                    std::cmp::Reverse(s.rank),
                )
            });
            for i in candidates {
                if sentinels.len() >= target {
                    break;
                }
                sentinels.push(i);
            }
        }
        let sunning = self.phase == SunPhase::Dawn
            && self.sun_ticks <= MEERKAT_SUN_TICKS;
        for (i, meerkat) in self.population.iter_mut().enumerate()
        {
            if meerkat.freeze_ticks > 0
                || meerkat.flee_ticks > 0
                || meerkat.underground_ticks > 0
            {
                continue;
            }
            meerkat.behavior = if Some(i) == babysitter {
                MeerkatBehavior::Babysitting
            } else if sentinels.contains(&i) {
                if meerkat.behavior != MeerkatBehavior::Sentinel
                {
                    meerkat.shift_ticks = 0;
                }
                MeerkatBehavior::Sentinel
            } else if meerkat.stage == MeerkatStage::Pup {
                MeerkatBehavior::Resting
            } else if sunning {
                MeerkatBehavior::Sunning
            } else {
                MeerkatBehavior::Foraging
            };
        }
        reliefs
    }

    /// One meerkat tick: refresh the ground,
    /// age every stage, assign the watch,
    /// dig / sun / babysit / alarm / bolt /
    /// hide as a mob, fade the fields.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, roles, watch, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &MeerkatFields<'_>,
    ) -> Vec<MeerkatEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.mounds = vec![0; cells];
            self.bolt_holes = vec![0; cells];
            self.grubs = vec![0; cells];
            self.diggings = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity =
            meerkat_activity_permille(phase, front);
        self.heat_retreat = front == Front::Heatwave
            && phase == SunPhase::Day;
        if phase == SunPhase::Dawn {
            self.sun_ticks = self.sun_ticks.saturating_add(1);
        } else {
            self.sun_ticks = 0;
        }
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
        self.watch_gate = self.watch_gate.saturating_sub(1);
        self.teach_cooldown =
            self.teach_cooldown.saturating_sub(1);
        self.huddle_recovery =
            self.huddle_recovery.saturating_sub(1);

        // Lifecycle: age, mature, depart, pup.
        let mut matured_now: Vec<MeerkatCoat> = Vec::new();
        for meerkat in &mut self.population {
            meerkat.age = meerkat.age.saturating_add(1);
            match meerkat.stage {
                MeerkatStage::Pup
                    if meerkat.age >= MEERKAT_PUP_TICKS =>
                {
                    meerkat.stage = MeerkatStage::Juvenile;
                    meerkat.age = 0;
                },
                MeerkatStage::Juvenile
                    if meerkat.age >= MEERKAT_JUVENILE_TICKS =>
                {
                    meerkat.stage = MeerkatStage::Adult;
                    meerkat.age = 0;
                    matured_now.push(meerkat.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == MeerkatStage::Adult
                && s.age >= MEERKAT_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == MeerkatStage::Adult)
            .count();
        if adults_now > MEERKAT_ADULT_CAP {
            // The lowest-rank adults disperse,
            // as subordinate meerkats do.
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    s.stage == MeerkatStage::Adult
                })
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - MEERKAT_ADULT_CAP;
            let mut drop: Vec<usize> =
                order.into_iter().take(excess).collect();
            drop.sort_unstable_by(|a, b| b.cmp(a));
            for i in drop {
                self.population.remove(i);
            }
        }
        self.refresh_mob_metrics();
        for coat in matured_now {
            self.matured = self.matured.saturating_add(1);
            let witnessed =
                manhattan(head, self.centroid) <= 7;
            let points = if witnessed {
                self.witnessed =
                    self.witnessed.saturating_add(1);
                coat.mature_points()
            } else {
                0
            };
            events.push(MeerkatEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // The dominant female pups in season.
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < MEERKAT_POPULATION_CAP
            && self.activity >= 300
            && let Some(leader) =
                self.leader().filter(|leader| !leader.male)
        {
                    let roll = cell_hash(
                        self.seed,
                        leader.pos.x,
                        leader.pos.y,
                        self.ticks,
                    );
                    self.population.push(Meerkat {
                        pos: leader.pos,
                        coat: leader.coat,
                        stage: MeerkatStage::Pup,
                        rank: leader.rank,
                        belly: 4,
                        male: roll.is_multiple_of(2),
                        ..Meerkat::default()
                    });
                    self.births =
                        self.births.saturating_add(1);
            events.push(MeerkatEvent::Born {
                coat: leader.coat,
            });
        }

        // Frost huddle and heat siesta: the
        // mob goes under and stays under.
        let huddling = self.activity == 0
            && front == Front::Frost;
        if huddling && !self.was_huddle {
            let count = u32::try_from(self.population.len())
                .unwrap_or(0);
            if count > 0 {
                self.huddles = self.huddles.saturating_add(1);
                self.huddle_recovery = MEERKAT_HUDDLE_RECOVERY;
                events.push(MeerkatEvent::Huddle { count });
            }
        }
        self.was_huddle = huddling;
        if self.heat_retreat && !self.was_siesta {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| self.is_out(s))
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.siestas = self.siestas.saturating_add(1);
                events.push(MeerkatEvent::Siesta { count });
            }
        }
        self.was_siesta = self.heat_retreat;

        // Typed alarm: the nearest out meerkat
        // decides what the sentinel calls.
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && let Some(kind) = meerkat_alarm(dist, sprinting)
        {
                    let mut count = 0u32;
                    for meerkat in &mut self.population {
                        if meerkat.underground_ticks == 0
                            && meerkat.stage
                                != MeerkatStage::Pup
                        {
                            count += 1;
                            meerkat.last_alarm = kind;
                            meerkat.freeze_ticks = match kind {
                                MeerkatAlarm::Aerial => {
                                    MEERKAT_FREEZE_TICKS
                                },
                                MeerkatAlarm::Terrestrial => 0,
                            };
                            meerkat.flee_ticks =
                                MEERKAT_FLEE_TICKS;
                            meerkat.behavior = match kind {
                                MeerkatAlarm::Aerial => {
                                    MeerkatBehavior::Frozen
                                },
                                MeerkatAlarm::Terrestrial => {
                                    MeerkatBehavior::Fleeing
                                },
                            };
                        }
                    }
                    if count > 0 {
                        self.alarms =
                            self.alarms.saturating_add(1);
                        match kind {
                            MeerkatAlarm::Aerial => {
                                self.aerial_alarms = self
                                    .aerial_alarms
                                    .saturating_add(1);
                            },
                            MeerkatAlarm::Terrestrial => {
                                self.terrestrial_alarms = self
                                    .terrestrial_alarms
                                    .saturating_add(1);
                            },
                        }
                        self.alarmed =
                            self.alarmed.saturating_add(count);
                        self.alarm_cooldown =
                            MEERKAT_ALARM_COOLDOWN;
                        self.settle_ticks = 0;
                        self.watch_ticks = 0;
                        self.watching = false;
                        events.push(MeerkatEvent::Alarm {
                            kind,
                            count,
                        });
                    if kind == MeerkatAlarm::Terrestrial {
                        self.bolts =
                            self.bolts.saturating_add(1);
                        events.push(MeerkatEvent::Bolted {
                            kind,
                            count,
                        });
                    }
                }
        }

        // Roles, unless the mob is under,
        // huddled, or siesta-ing.
        let mob_out = self.activity >= 300
            && !self.heat_retreat
            && self.huddle_recovery == 0;
        if mob_out {
            for coat in self.assign_roles() {
                self.reliefs = self.reliefs.saturating_add(1);
                events.push(MeerkatEvent::Relief { coat });
            }
        }

        // Movement and work, on step ticks.
        let stepping =
            self.ticks.is_multiple_of(MEERKAT_STEP_TICKS);
        let mounds = self.mounds.clone();
        let holes = self.bolt_holes.clone();
        let centroid = self.centroid;
        let mut grub_digs: Vec<Point> = Vec::new();
        let mut thinned: Vec<MeerkatCoat> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // Alarm states run down first.
            if s.freeze_ticks > 0 {
                let meerkat = &mut self.population[i];
                meerkat.freeze_ticks -= 1;
                if meerkat.freeze_ticks == 0 {
                    meerkat.behavior =
                        MeerkatBehavior::Fleeing;
                    self.bolts = self.bolts.saturating_add(1);
                    events.push(MeerkatEvent::Bolted {
                        kind: MeerkatAlarm::Aerial,
                        count: 1,
                    });
                }
                continue;
            }
            if s.flee_ticks > 0 {
                if stepping
                    && let Some(hole) = self.nearest_field(
                        &holes,
                        s.pos,
                        MEERKAT_MOUND_MIN,
                    )
                {
                        let next =
                            self.step_toward(s.pos, hole);
                    if next != s.pos {
                        self.population[i].pos = next;
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                }
                let meerkat = &mut self.population[i];
                meerkat.flee_ticks -= 1;
                if meerkat.flee_ticks == 0 {
                    meerkat.underground_ticks =
                        meerkat.last_alarm.underground_ticks();
                    meerkat.behavior =
                        MeerkatBehavior::Underground;
                }
                continue;
            }
            if s.underground_ticks > 0 {
                let meerkat = &mut self.population[i];
                meerkat.underground_ticks -= 1;
                if meerkat.underground_ticks == 0
                    && mob_out
                {
                    meerkat.behavior =
                        MeerkatBehavior::Resting;
                    self.emergences =
                        self.emergences.saturating_add(1);
                    events.push(MeerkatEvent::Emerged {
                        coat: meerkat.coat,
                    });
                }
                continue;
            }
            if !mob_out {
                self.population[i].behavior =
                    if self.activity == 0 || self.heat_retreat
                    {
                        MeerkatBehavior::Underground
                    } else {
                        MeerkatBehavior::Resting
                    };
                continue;
            }
            match s.behavior {
                MeerkatBehavior::Sentinel => {
                    self.sentinel_ticks =
                        self.sentinel_ticks.saturating_add(1);
                    let meerkat = &mut self.population[i];
                    meerkat.shift_ticks =
                        meerkat.shift_ticks.saturating_add(1);
                    meerkat.sentinel_total =
                        meerkat.sentinel_total.saturating_add(1);
                    // Watching costs: no digging,
                    // and the belly slowly empties.
                    if self.ticks.is_multiple_of(60) {
                        meerkat.belly =
                            meerkat.belly.saturating_sub(1);
                    }
                    if stepping
                        && let Some(mound) = self.nearest_field(
                            &mounds,
                            s.pos,
                            MEERKAT_MOUND_MIN,
                        )
                    {
                        let next =
                            self.step_toward(s.pos, mound);
                        if next != s.pos {
                            self.population[i].pos = next;
                            self.steps =
                                self.steps.saturating_add(1);
                        }
                    }
                },
                MeerkatBehavior::Babysitting => {
                    self.babysit_ticks =
                        self.babysit_ticks.saturating_add(1);
                    let meerkat = &mut self.population[i];
                    meerkat.babysit_total =
                        meerkat.babysit_total.saturating_add(1);
                    if self.ticks.is_multiple_of(60) {
                        meerkat.belly =
                            meerkat.belly.saturating_sub(1);
                    }
                    if stepping
                        && manhattan(s.pos, centroid) > 2
                    {
                        let next =
                            self.step_toward(s.pos, centroid);
                        if next != s.pos {
                            self.population[i].pos = next;
                            self.steps =
                                self.steps.saturating_add(1);
                        }
                    }
                },
                MeerkatBehavior::Sunning => {
                    self.sunning_ticks =
                        self.sunning_ticks.saturating_add(1);
                },
                MeerkatBehavior::Foraging => {
                    if let Some((patch, _)) =
                        self.grub_near(s.pos)
                    {
                        if self.ticks.is_multiple_of(6) {
                            grub_digs.push(patch);
                            self.digs =
                                self.digs.saturating_add(1);
                            let meerkat =
                                &mut self.population[i];
                            if meerkat.belly < MEERKAT_BELLY_MAX
                                && self.ticks.is_multiple_of(18)
                            {
                                meerkat.belly += 1;
                            }
                        }
                        self.lay_digging(s.pos, 6);
                    } else if stepping {
                        // Head for the best grub
                        // patch near the mob, else
                        // drift with the centroid.
                        let target = self
                            .nearest_field(
                                &self.grubs.clone(),
                                s.pos,
                                MEERKAT_GRUB_DIG_MIN,
                            )
                            .filter(|&patch| {
                                manhattan(patch, centroid)
                                    <= 14
                            })
                            .unwrap_or(centroid);
                        let next =
                            self.step_toward(s.pos, target);
                        if next != s.pos {
                            self.population[i].pos = next;
                            self.steps =
                                self.steps.saturating_add(1);
                        }
                    }
                },
                _ => {
                    // Pups stay at the burrow,
                    // near the centroid.
                    if stepping
                        && s.stage == MeerkatStage::Pup
                        && manhattan(s.pos, centroid) > 3
                    {
                        let next =
                            self.step_toward(s.pos, centroid);
                        if next != s.pos {
                            self.population[i].pos = next;
                            self.steps =
                                self.steps.saturating_add(1);
                        }
                    }
                },
            }
        }
        // Digging thins grub patches; rested
        // patches recover (below).
        for patch in grub_digs {
            if let Some(idx) = self.index(patch)
                && let Some(cell) = self.grubs.get_mut(idx)
            {
                    let before = *cell;
                    *cell = cell.saturating_sub(1);
                    if before > MEERKAT_GRUB_THIN
                        && *cell <= MEERKAT_GRUB_THIN
                    {
                        self.grub_thinnings =
                            self.grub_thinnings.saturating_add(1);
                    if let Some(leader) = self.leader() {
                        thinned.push(leader.coat);
                    }
                }
            }
        }
        for coat in thinned {
            events.push(MeerkatEvent::GrubThinned { coat });
        }

        // Teaching: a well-fed forager drops
        // prey for a juvenile, at belly cost.
        if mob_out && self.teach_cooldown == 0 {
            let teacher = self.population.iter().position(|s| {
                s.stage == MeerkatStage::Adult
                    && s.behavior == MeerkatBehavior::Foraging
                    && s.belly >= 6
            });
            let pupil = self.population.iter().position(|s| {
                s.stage == MeerkatStage::Juvenile
                    && s.underground_ticks == 0
            });
            if let (Some(t), Some(p)) = (teacher, pupil) {
                self.population[t].belly -= 1;
                let pupil_belly = &mut self.population[p].belly;
                *pupil_belly =
                    (*pupil_belly + 2).min(MEERKAT_BELLY_MAX);
                self.teachings =
                    self.teachings.saturating_add(1);
                self.teach_cooldown = 240;
                events.push(MeerkatEvent::Teaching {
                    coat: self.population[t].coat,
                });
            }
        }

        // Counts, coverage, and peaks.
        self.refresh_mob_metrics();
        self.pups = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.sentinel_count = 0;
        self.foraging_count = 0;
        self.babysitting_count = 0;
        self.sunning_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        for s in &self.population {
            match s.stage {
                MeerkatStage::Pup => self.pups += 1,
                MeerkatStage::Juvenile => self.juveniles += 1,
                MeerkatStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                MeerkatBehavior::Sentinel => {
                    self.sentinel_count += 1;
                },
                MeerkatBehavior::Foraging => {
                    self.foraging_count += 1;
                },
                MeerkatBehavior::Babysitting => {
                    self.babysitting_count += 1;
                },
                MeerkatBehavior::Sunning => {
                    self.sunning_count += 1;
                },
                MeerkatBehavior::Frozen
                | MeerkatBehavior::Fleeing
                | MeerkatBehavior::Underground => {
                    self.alarmed_count += 1;
                },
                MeerkatBehavior::Resting => {},
            }
        }
        self.sentinel_target =
            meerkat_sentinel_target(self.adults);
        self.coverage = (self.sentinel_count * 1_000)
            .checked_div(self.sentinel_target)
            .unwrap_or(0)
            .min(1_000);
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.peak_sentinels =
            self.peak_sentinels.max(self.sentinel_count);
        self.peak_foraging =
            self.peak_foraging.max(self.foraging_count);
        self.peak_alarmed =
            self.peak_alarmed.max(self.alarmed_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_coverage =
            self.peak_coverage.max(self.coverage);

        // Gathering: the mob out together
        // under a standing sentinel.
        if self.out_count >= MEERKAT_GATHERING_MIN
            && self.sentinel_count >= 1
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown =
                MEERKAT_GATHERING_COOLDOWN;
            events.push(MeerkatEvent::Gathering {
                out_count: self.out_count,
                coverage: self.coverage,
            });
        }

        // Witness the watch: sentinel up,
        // foragers trusting it head-down.
        let settled = mob_out
            && self.sentinel_count >= 1
            && self.foraging_count >= 3
            && self.out_count >= 5
            && self.alarmed_count == 0;
        let head_dist = manhattan(head, self.centroid);
        self.watching = settled
            && (3..=7).contains(&head_dist)
            && !sprinting;
        if settled {
            self.settle_ticks =
                self.settle_ticks.saturating_add(1);
            if self.watching {
                self.watch_ticks =
                    self.watch_ticks.saturating_add(1);
            }
            if self.settle_ticks >= MEERKAT_WATCH_TICKS {
                self.watches = self.watches.saturating_add(1);
                let coat = self
                    .leader()
                    .map_or(MeerkatCoat::Sandy, |l| l.coat);
                if self.watch_ticks >= MEERKAT_WITNESS_TICKS
                    && self.watch_gate == 0
                {
                    let dawn_bonus = if phase
                        == SunPhase::Dawn
                    {
                        6
                    } else {
                        0
                    };
                    let points = MEERKAT_WATCH_POINTS
                        + coat.watch_points()
                        + self.sentinel_count * 2
                        + self.foraging_count
                        + self.pups * 2
                        + dawn_bonus;
                    self.witnessed_watches =
                        self.witnessed_watches.saturating_add(1);
                    self.watch_points =
                        self.watch_points.saturating_add(points);
                    self.watch_gate = MEERKAT_PAID_COOLDOWN;
                    events.push(MeerkatEvent::WatchWitnessed {
                        coat,
                        sentinels: self.sentinel_count,
                        foragers: self.foraging_count,
                        points,
                        total: self.witnessed_watches,
                    });
                } else {
                    events.push(MeerkatEvent::Watch { coat });
                }
                self.settle_ticks = 0;
                self.watch_ticks = 0;
            }
        } else {
            self.settle_ticks = 0;
            self.watch_ticks = 0;
            self.watching = false;
        }

        // Fields: diggings fade slowly, grub
        // patches recover rested.
        if self.ticks.is_multiple_of(30) {
            for cell in &mut self.diggings {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(45) {
            for (idx, cell) in self.grubs.iter_mut().enumerate()
            {
                if *cell > 0
                    && *cell < MEERKAT_MAX
                    && self.habitat.get(idx).copied().unwrap_or(0)
                        >= 4
                {
                    *cell += 1;
                }
            }
        }
        self.mound_cells = u32::try_from(
            self.mounds.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.bolt_hole_cells = u32::try_from(
            self.bolt_holes
                .iter()
                .filter(|&&c| c >= 4)
                .count(),
        )
        .unwrap_or(0);
        self.grub_cells = u32::try_from(
            self.grubs.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.digging_cells = u32::try_from(
            self.diggings.iter().filter(|&&c| c >= 3).count(),
        )
        .unwrap_or(0);

        // Head over the fields.
        self.head_digging = self.digging_at(head);
        self.head_mound = self.mound_at(head);
        self.head_bolt_hole = self.bolt_hole_at(head);
        if self.head_digging >= MEERKAT_DIGGING_MIN {
            self.digging_ticks =
                self.digging_ticks.saturating_add(1);
            if !self.was_on_digging {
                events.push(MeerkatEvent::DiggingHit {
                    strength: self.head_digging,
                });
            }
            self.was_on_digging = true;
        } else {
            self.was_on_digging = false;
        }
        if self.head_mound >= MEERKAT_MOUND_MIN {
            self.mound_ticks =
                self.mound_ticks.saturating_add(1);
        }
        if self.head_bolt_hole >= MEERKAT_MOUND_MIN {
            self.bolt_hole_ticks =
                self.bolt_hole_ticks.saturating_add(1);
        }
        events
    }
}

impl MeerkatEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "underground for the night";
        }
        if self.huddle_recovery > 0 && self.activity <= 150 {
            return "huddle recovery";
        }
        if self.heat_retreat {
            return "siesta underground";
        }
        if self.activity < 300 {
            return "waiting out the weather";
        }
        if self.alarmed_count > 0 && self.out_count == 0 {
            return "alarm called, mob underground";
        }
        if self.watching && self.settle_ticks > 0 {
            return "watch under your witness";
        }
        if self.sunning_count >= 3 {
            return "sunning in a line";
        }
        if self.sentinel_count >= 1
            && self.foraging_count >= 3
        {
            return "sentinel up, mob digging";
        }
        if self.out_count >= MEERKAT_GATHERING_MIN {
            return "mob together on the dry ground";
        }
        if self.out_count > 0 {
            return "out on the dry ground";
        }
        "waiting for dawn"
    }

    /// Board glyph at a cell: alarm freeze
    /// (`!`) over bolt (`»`) over sentinel
    /// (`▲`) over babysitter (`⌂`) over
    /// sunning (`◐`) over adult (`▰`) over
    /// juvenile (`▱`) over pup (`▪`) over
    /// mound (`△`) over bolt-hole (`○`) over
    /// grub patch (`∴`) over diggings (`∿`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.freeze_ticks > 0 {
                return Some('!');
            }
            if s.flee_ticks > 0 {
                return Some('»');
            }
            return Some(match s.behavior {
                MeerkatBehavior::Sentinel => '▲',
                MeerkatBehavior::Babysitting => '⌂',
                MeerkatBehavior::Sunning => '◐',
                _ => match s.stage {
                    MeerkatStage::Adult => '▰',
                    MeerkatStage::Juvenile => '▱',
                    MeerkatStage::Pup => '▪',
                },
            });
        }
        if self.mound_at(point) >= MEERKAT_MOUND_MIN {
            return Some('△');
        }
        if self.bolt_hole_at(point) >= MEERKAT_MOUND_MIN {
            return Some('○');
        }
        if self.grub_at(point) >= MEERKAT_GRUB_DIG_MIN {
            return Some('∴');
        }
        if self.digging_at(point) >= MEERKAT_DIGGING_MIN {
            return Some('∿');
        }
        None
    }

    /// The colour a meerkat actually shows:
    /// sun-pale on sentinel duty, paler with
    /// alarm while frozen.
    fn shown_color(meerkat: &Meerkat) -> (u8, u8, u8) {
        let (r, g, b) = meerkat.coat.color();
        if meerkat.freeze_ticks > 0 {
            return (
                r.saturating_add(55),
                g.saturating_add(50),
                b.saturating_add(45),
            );
        }
        if meerkat.behavior == MeerkatBehavior::Sentinel
            || meerkat.behavior == MeerkatBehavior::Sunning
        {
            return (
                r.saturating_add(25),
                g.saturating_add(22),
                b.saturating_add(15),
            );
        }
        (r, g, b)
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(Self::shown_color(&s));
        }
        if self.mound_at(point) >= MEERKAT_MOUND_MIN {
            return Some((205, 180, 130));
        }
        if self.bolt_hole_at(point) >= MEERKAT_MOUND_MIN {
            return Some((120, 95, 65));
        }
        if self.grub_at(point) >= MEERKAT_GRUB_DIG_MIN {
            return Some((170, 150, 90));
        }
        if self.digging_at(point) >= MEERKAT_DIGGING_MIN {
            return Some((190, 160, 110));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a meerkat (sun-pale sentinel,
    /// paler alarmed), mound sand, bolt-hole
    /// shadow. Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.freeze_ticks > 0 || s.flee_ticks > 0 {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                MeerkatStage::Adult => 0.42,
                MeerkatStage::Juvenile => 0.32,
                MeerkatStage::Pup => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let mound = self.mound_at(point);
        if mound >= 3 {
            return Some((
                (205, 180, 130),
                f32::from(mound).mul_add(0.04, 0.04),
            ));
        }
        let hole = self.bolt_hole_at(point);
        if hole >= 3 {
            return Some((
                (120, 95, 65),
                f32::from(hole).mul_add(0.04, 0.04),
            ));
        }
        let grub = self.grub_at(point);
        if grub >= 3 {
            return Some((
                (170, 150, 90),
                f32::from(grub).mul_add(0.03, 0.04),
            ));
        }
        let digging = self.digging_at(point);
        if digging >= 3 {
            return Some((
                (190, 160, 110),
                f32::from(digging).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "meerkat {} · {} adult · {} out · {} sentinel/{} · {} digging · {} babysitting · {} sunning · {} alarmed · {} juvenile · {} pup · coverage {} [F17]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.sentinel_count,
            self.sentinel_target,
            self.foraging_count,
            self.babysitting_count,
            self.sunning_count,
            self.alarmed_count,
            self.juveniles,
            self.pups,
            self.coverage,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_watches >= 2 && self.gatherings >= 1 {
            "Mob Keeper"
        } else if self.witnessed_watches >= 2 {
            "Watch Witness"
        } else if self.witnessed_watches >= 1
            || self.reliefs >= 2
        {
            "Sentinel Watcher"
        } else if self.gatherings >= 1 || self.matured >= 2 {
            "Mob Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Burrow Spotter"
        } else {
            "Dune Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "meerkat: {} matured ({} witnessed), {} birth(s), {} step(s), {} gathering(s), {} watch(es) ({} witnessed +{} pts), {} alarm(s) ({} aerial, {} terrestrial, {} alarmed, {} bolt(s), {} emergence(s)), {} relief(s), {} teaching(s), {} dig(s), {} grub thinning(s), {} sentinel tick(s), {} babysit tick(s), {} sunning tick(s), {} siesta(s), {} huddle(s), {} digging tick(s), peak {} adult / {} out / {} sentinel / {} digging / {} alarmed, peak coverage {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.steps,
            self.gatherings,
            self.watches,
            self.witnessed_watches,
            self.watch_points,
            self.alarms,
            self.aerial_alarms,
            self.terrestrial_alarms,
            self.alarmed,
            self.bolts,
            self.emergences,
            self.reliefs,
            self.teachings,
            self.digs,
            self.grub_thinnings,
            self.sentinel_ticks,
            self.babysit_ticks,
            self.sunning_ticks,
            self.siestas,
            self.huddles,
            self.digging_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_sentinels,
            self.peak_foraging,
            self.peak_alarmed,
            self.peak_coverage,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// meerkat fields if they are stale.
    pub fn ensure_meerkat(&mut self) {
        self.ensure_capybara();
        self.meerkat
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the meerkat marks (F17), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_meerkat_view(&mut self) -> bool {
        self.ensure_meerkat();
        let view = self.meerkat.toggle_view();
        self.emit_audio(AudioEvent::Meerkat {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Meerkat,
            if view {
                format!(
                    "Meerkat view on: {}, {} adult(s) ({} out, {} sentinel(s) of {} wanted, {} digging, {} babysitting, {} sunning, {} alarmed), {} juvenile(s), {} pup(s), coverage {}; witness the watch from three to seven cells off and it pays, crowding the mob raises a typed alarm call and pays nothing",
                    self.meerkat.display_state(),
                    self.meerkat.adults,
                    self.meerkat.out_count,
                    self.meerkat.sentinel_count,
                    self.meerkat.sentinel_target,
                    self.meerkat.foraging_count,
                    self.meerkat.babysitting_count,
                    self.meerkat.sunning_count,
                    self.meerkat.alarmed_count,
                    self.meerkat.juveniles,
                    self.meerkat.pups,
                    self.meerkat.coverage,
                )
            } else {
                "Meerkat view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Meerkat: mob marks {} (F17 toggles; a sentinel stands the mound while the mob digs head-down and a babysitter stays with the pups — witness the watch from three to seven cells off, never crowd the mob).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Meerkat tick (see `meerkat.rs`): the
    /// mob over the final flora and water.
    /// Runs after capybara, before the
    /// Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every meerkat event narrated"
    )]
    pub fn update_meerkat(&mut self) {
        if self.state != GameState::Playing
            || !MeerkatEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_meerkat();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = MeerkatFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.meerkat.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Diggings under the head are soft
        // going: a little stamina back.
        if self.meerkat.head_digging >= MEERKAT_DIGGING_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                MeerkatEvent::Matured {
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
                            format!("meerkat +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the mob",
                                coat.name()
                            )
                        },
                    );
                },
                MeerkatEvent::Gathering {
                    out_count,
                    coverage,
                } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "meerkat MOB GATHERING".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "{out_count} meerkats are out together under a sentinel, coverage {coverage}"
                        ),
                    );
                },
                MeerkatEvent::WatchWitnessed {
                    coat,
                    sentinels,
                    foragers,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("meerkat WATCH +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "You witnessed the {}'s mob keep watch and it paid, +{points} points ({sentinels} sentinel(s) standing, {foragers} digging head-down, {total} witnessed watch(es) this run)",
                            coat.name()
                        ),
                    );
                },
                MeerkatEvent::Watch { coat } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 4,
                        detail: coat.call_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "The {}'s mob finished a steady watch on the dry ground",
                            coat.name()
                        ),
                    );
                },
                MeerkatEvent::Alarm { kind, count } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!(
                            "meerkat {} ALARM",
                            kind.name().to_uppercase()
                        ),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "The sentinel called {} and {count} meerkat(s) answered; crowding pays nothing — witness the watch from three to seven cells off",
                            kind.name()
                        ),
                    );
                },
                MeerkatEvent::Bolted { kind, count } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 2,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "{count} meerkat(s) bolted for the bolt-holes on the {} call",
                            kind.name()
                        ),
                    );
                },
                MeerkatEvent::Emerged { coat } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "The {} re-emerged and scanned the sky before the mob followed",
                            coat.name()
                        ),
                    );
                },
                MeerkatEvent::Relief { coat } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 5,
                        detail: 10,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "A relief took the mound; the tired {} dropped back to digging",
                            coat.name()
                        ),
                    );
                },
                MeerkatEvent::Teaching { coat } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 4,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "The {} dropped prey for a juvenile to learn on",
                            coat.name()
                        ),
                    );
                },
                MeerkatEvent::GrubThinned { coat } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "A grub patch thinned out under the {}'s mob; it moves on while the patch recovers",
                            coat.name()
                        ),
                    );
                },
                MeerkatEvent::DiggingHit { strength } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        "You crossed soft meerkat diggings; the turned sand is easy going"
                            .to_string(),
                    );
                },
                MeerkatEvent::Siesta { count } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "{count} meerkat(s) went under for the heat siesta"
                        ),
                    );
                },
                MeerkatEvent::Huddle { count } => {
                    self.emit_audio(AudioEvent::Meerkat {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Meerkat,
                        format!(
                            "{count} meerkat(s) huddled down; frost shuts the mob down and recovery is long"
                        ),
                    );
                },
                MeerkatEvent::Born { .. } => {},
            }
        }
    }
}
