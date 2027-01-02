//! Quoll Engine: the spotted night finally
//! hops its dens and marks its latrines.
//!
//! Playtest evidence (2027-01-01, headless):
//! the Australian set held a devil screeching
//! over carrion by night and a numbat digging
//! termites by day, but `quoll` appeared
//! nowhere in src, tests, benches, examples,
//! README, or index.html. Nothing slept in a
//! different hollow log every night; nothing
//! claimed a territory at a communal latrine
//! and read the neighbours' marks there;
//! nothing weighed a live bandicoot against a
//! safe carcass and then thought better of the
//! carcass because a devil's scent was rising
//! over it; no pouch mother shortened her hunt
//! because the young were riding.
//!
//! The Quoll Engine puts the spotted hunter in:
//!
//! * **No fixed address.** A quoll keeps a
//!   string of dens — hollow logs, rock
//!   crevices, old burrows — and den-hops
//!   (`⇥`) between them, sleeping somewhere new
//!   most days. The hop is a real journey with
//!   a stamina cost, and a quoll that has used
//!   many dens holds a wider, safer territory
//!   than one that never moves. Days are spent
//!   denned (`⌂`, `⌘` a home den) and vanished
//!   from every renderer.
//! * **The latrine is the noticeboard.**
//!   Communal latrines (`✦`, `✧` freshly
//!   marked) sit on rocks and logs where trails
//!   cross. Marking bouts (`♨`) lay claim
//!   strength down; claims fade with time and
//!   fade faster under devil scent, so a
//!   territory is only as real as its last
//!   refreshing. Claimed latrines are what
//!   confidence is made of, and in breeding
//!   season the latrine is where the solitary
//!   hunters rendezvous.
//! * **Live prey or carrion — and the devil
//!   votes.** Prey runs (`≋` sign, `✚` rich)
//!   promise a stalk (`➤`) and a pounce (`ϟ`):
//!   the bigger meal, paid in stamina and in
//!   misses that scatter the run. Carrion (`☠`)
//!   is certain and cheap — until devil
//!   pressure (`∿`) builds over it as it ripens
//!   through the night, and then the quoll
//!   waits at spacing (`◎`), yields the carcass
//!   to the bigger hunter, and den-hops away.
//!   Bold, well-rested quolls hunt live; tired
//!   ones and pouch mothers take the carcass
//!   while it is still safe.
//! * **Pouch season shortens the hunt.** In
//!   season, females carry pouch young who
//!   drain the belly every tick; mothers hunt
//!   in shorter bouts, prefer carrion, and flee
//!   sooner. Young emerge at foot inheriting
//!   spot pattern and rank, then mature into
//!   hunters with dens of their own.
//! * **Witness the pounce.** Watch a kill (or a
//!   carrion bout, or a marking bout in season)
//!   finish from three to seven cells off, not
//!   sprinting, and it pays, scaled by those
//!   out, hunting, marking and waiting, claimed
//!   latrines, pouch young, and a night bonus —
//!   confidence-gated (≥200), one paid
//!   witnessing per 900 ticks. Sprint within
//!   five cells or crowd within two and every
//!   quoll flees (`»`) for its nearest den and
//!   vanishes inside, pouch young hiding with
//!   their mothers; crowding pays nothing, ever.
//!   Five spot patterns, fawn to white-spotted
//!   black; ranks run Den Stranger to Latrine
//!   Keeper. `F26` toggles the marks (every
//!   letter, symbol, and F1–F25 are taken).
//!
//! Pure arithmetic over water depth, moisture,
//! flora density, flame, sun phase, and front:
//! the same night always raises the same
//! hunters, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most quolls (all stages) alive.
pub const QUOLL_POPULATION_CAP: usize = 24;
/// Most adults kept before the lowest ranks
/// disperse to find dens of their own.
pub const QUOLL_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const QUOLL_JOEY_TICKS: u32 = 1_400;
/// Ticks young-at-foot before maturing.
pub const QUOLL_JUVENILE_TICKS: u32 = 1_800;
/// Ticks an adult lives before departing.
pub const QUOLL_ADULT_TICKS: u32 = 6_500;
/// Ticks between movement steps while
/// stalking, den-hopping, or fleeing.
pub const QUOLL_STEP_TICKS: u64 = 7;
/// Ticks in one carrion feeding bout.
pub const QUOLL_FEED_TICKS: u32 = 56;
/// Ticks between bites inside a bout.
pub const QUOLL_BITE_STEP_TICKS: u64 = 4;
/// Ticks spent stalking before the pounce.
pub const QUOLL_STALK_TICKS: u32 = 44;
/// Ticks in one latrine marking bout.
pub const QUOLL_MARK_TICKS: u32 = 48;
/// Ticks a subordinate waits at a carcass
/// whose devil pressure is too high, or at
/// spacing behind a feeding dominant.
pub const QUOLL_WAIT_TICKS: u32 = 64;
/// Ticks denned before stirring again.
pub const QUOLL_DEN_TICKS: u32 = 150;
/// Ticks a fleeing quoll stays vanished in
/// its den after an alarm.
pub const QUOLL_FLEE_TICKS: u32 = 140;
/// Ticks the witness window stays warm.
pub const QUOLL_WITNESS_TICKS: u32 = 20;
/// Out together at a latrine rendezvous.
pub const QUOLL_RENDEZVOUS_MIN: u32 = 4;
/// Ticks between rendezvous announcements.
pub const QUOLL_RENDEZVOUS_COOLDOWN: u32 = 900;
/// Ticks between alarm scatters.
pub const QUOLL_ALARM_COOLDOWN: u32 = 320;
/// Scent strength that reads as a plume.
pub const QUOLL_SCENT_MIN: u8 = 3;
/// Field strength ceiling.
pub const QUOLL_MAX: u8 = 9;
/// Prey sign worth stalking.
pub const QUOLL_PREY_MIN: u8 = 2;
/// Prey sign that counts as a rich run.
pub const QUOLL_PREY_RICH: u8 = 5;
/// Carrion stock worth travelling for.
pub const QUOLL_CARRION_MIN: u8 = 2;
/// Carrion stock that counts as rich.
pub const QUOLL_CARRION_RICH: u8 = 5;
/// Devil pressure at which an average quoll
/// yields a carcass (rank shifts it).
pub const QUOLL_DEVIL_YIELD_AT: u8 = 6;
/// Most prey runs standing at once.
pub const QUOLL_PREY_CAP: u32 = 8;
/// Most carrion sites standing at once.
pub const QUOLL_CARRION_CAP: u32 = 6;
/// Most latrines standing at once.
pub const QUOLL_LATRINE_CAP: u32 = 7;
/// Most home dens seeded.
pub const QUOLL_HOME_DEN_CAP: u32 = 3;
/// Den strength that counts as open.
pub const QUOLL_DEN_OPEN: u8 = 5;
/// Latrine claim that counts as claimed.
pub const QUOLL_CLAIM_AT: u8 = 5;
/// Base points for a witnessed hunt.
pub const QUOLL_BOUT_POINTS: u32 = 16;
/// Anti-farm gate: one paid witnessing per
/// this many ticks.
pub const QUOLL_PAID_COOLDOWN: u32 = 900;
/// Frost recovery: ticks of den-huddling
/// owed after a frost front clears.
pub const QUOLL_FROST_RECOVERY: u32 = 540;
/// Breeding season cycle length; one window
/// in four is pouch season.
pub const QUOLL_BREEDING_TICKS: u64 = 1_800;
/// Belly ceiling.
pub const QUOLL_BELLY_MAX: u8 = 9;
/// Confidence needed before witnessing pays.
pub const QUOLL_CONFIDENCE_MIN: u32 = 200;
/// Stamina ceiling.
pub const QUOLL_STAMINA_MAX: u32 = 100;
/// Stamina a pounce costs, hit or miss.
pub const QUOLL_POUNCE_COST: u32 = 18;
/// Stamina below which no pounce is risked.
pub const QUOLL_POUNCE_MIN: u32 = 24;
/// Stamina a den-hop costs per cell crossed.
pub const QUOLL_HOP_COST: u32 = 2;
/// Fat reserve ceiling.
pub const QUOLL_FAT_MAX: u8 = 9;
/// Ticks between fresh prey runs appearing.
pub const QUOLL_PREY_EVERY: u64 = 800;
/// Ticks between fresh carrion appearing.
pub const QUOLL_CARRION_EVERY: u64 = 1_100;
/// Ticks between devil-pressure updates.
pub const QUOLL_PRESSURE_EVERY: u64 = 40;
/// Ticks between claim-fade steps.
pub const QUOLL_CLAIM_FADE_EVERY: u64 = 160;
/// Ticks between prey/carrion regrowth.
pub const QUOLL_REGROW_EVERY: u64 = 260;

/// Spot pattern: fawn through to the famous
/// white-spotted black of the eastern quoll.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum QuollCoat {
    #[default]
    FawnSpots,
    RufousSpots,
    GreySpots,
    DarkSpots,
    WhiteOnBlack,
}

impl QuollCoat {
    pub const ALL: [Self; 5] = [
        Self::FawnSpots,
        Self::RufousSpots,
        Self::GreySpots,
        Self::DarkSpots,
        Self::WhiteOnBlack,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FawnSpots => "fawn-spotted quoll",
            Self::RufousSpots => "rufous quoll with cream spots",
            Self::GreySpots => "grey-spotted quoll",
            Self::DarkSpots => "dark-spotted quoll",
            Self::WhiteOnBlack => {
                "black quoll with bold white spots"
            },
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::FawnSpots => (196, 158, 104),
            Self::RufousSpots => (172, 106, 66),
            Self::GreySpots => (150, 148, 146),
            Self::DarkSpots => (96, 84, 78),
            Self::WhiteOnBlack => (238, 236, 228),
        }
    }

    /// Chuff pitch as a MIDI-ish note: the
    /// boldest spots call highest.
    #[must_use]
    pub const fn chuff_note(self) -> u8 {
        match self {
            Self::FawnSpots => 66,
            Self::RufousSpots => 69,
            Self::GreySpots => 72,
            Self::DarkSpots => 63,
            Self::WhiteOnBlack => 77,
        }
    }

    /// Points one witnessed hunt by this coat
    /// earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::FawnSpots => 8,
            Self::RufousSpots => 11,
            Self::GreySpots => 13,
            Self::DarkSpots => 16,
            Self::WhiteOnBlack => 28,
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
            0 => Self::WhiteOnBlack,
            1..=3 => Self::DarkSpots,
            4..=7 => Self::GreySpots,
            8..=12 => Self::RufousSpots,
            _ => Self::FawnSpots,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum QuollStage {
    /// In the pouch.
    #[default]
    Joey,
    /// Young at foot, shadowing mother.
    Juvenile,
    Adult,
}

impl QuollStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "pouch joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "quoll",
        }
    }
}

/// What one quoll is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum QuollBehavior {
    #[default]
    Resting,
    /// Travelling to a different den than the
    /// one it slept in last: the hop.
    DenHopping,
    /// At a latrine, laying claim down and
    /// reading who else has been.
    Marking,
    /// Low and slow toward a prey run.
    Stalking,
    /// The leap itself, and the kill or miss.
    Pouncing,
    /// Feeding at carrion while it is safe.
    CarrionFeeding,
    /// Waiting at spacing: a dominant feeds,
    /// or devil pressure is too high to risk.
    Waiting,
    /// Alarmed: fleeing for the nearest den.
    Fleeing,
    /// Day-denning: asleep, vanished.
    Denning,
    /// Heatwave den-shade rest.
    ShadeResting,
    /// Frost huddle inside the den.
    Huddling,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Quoll {
    pub pos: Point,
    pub coat: QuollCoat,
    pub stage: QuollStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// females carry the pouch young.
    pub male: bool,
    /// Territory rank, higher feeds first and
    /// stands its ground against devil scent
    /// longer; joeys inherit their mother's.
    pub rank: u8,
    /// Body size: the tie-break after rank.
    pub size: u8,
    pub behavior: QuollBehavior,
    /// Belly load: kills and carrion fill it,
    /// the pouch, denning, and the hours drain
    /// it.
    pub belly: u8,
    /// Stamina: pounces and den-hops spend it,
    /// den rest restores it. Too tired to
    /// pounce below the minimum.
    pub stamina: u32,
    /// Site this quoll is travelling to or
    /// working at (prey run, carrion, latrine,
    /// or den).
    pub target: Point,
    /// Whether `target` is a prey run (true)
    /// or carrion (false) while hunting.
    pub target_is_prey: bool,
    /// Ticks left in the current bout (stalk,
    /// feed, or mark, by behaviour).
    pub bout_ticks_left: u32,
    /// Stock at the site when the bout began:
    /// its richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this quoll next hunts.
    pub bout_timer: u32,
    /// Ticks left waiting / denning / fleeing,
    /// by state.
    pub state_ticks: u32,
    /// Denning because of an alarm flight (not
    /// the day): stays vanished until the hide
    /// runs out.
    pub hiding: bool,
    /// Lifetime den-hops completed.
    pub hop_total: u32,
    /// Bitmask of den indices ever slept in:
    /// the width of this quoll's address book.
    pub dens_used: u16,
    /// Lifetime pounces attempted.
    pub pounce_total: u32,
    /// Lifetime kills.
    pub kill_total: u32,
    /// Lifetime carrion bouts finished.
    pub carrion_total: u32,
    /// Lifetime marking bouts finished.
    pub mark_total: u32,
    /// Lifetime yields to devil pressure.
    pub yield_total: u32,
    /// Lifetime den rests.
    pub rest_total: u32,
    /// The den this quoll last slept in:
    /// tonight's hop starts from here.
    pub den: Point,
    /// Index of that den in the den list.
    pub den_index: u8,
    /// Fat reserve: surplus kills banked,
    /// burned riding out a low belly.
    pub fat_reserve: u8,
}

impl Default for Quoll {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: QuollCoat::default(),
            stage: QuollStage::default(),
            age: 0,
            male: false,
            rank: 5,
            size: 5,
            behavior: QuollBehavior::default(),
            belly: 5,
            stamina: 70,
            target: Point::default(),
            target_is_prey: true,
            bout_ticks_left: 0,
            bout_richness: 0,
            bout_timer: 100,
            state_ticks: 0,
            hiding: false,
            hop_total: 0,
            dens_used: 0,
            pounce_total: 0,
            kill_total: 0,
            carrion_total: 0,
            mark_total: 0,
            yield_total: 0,
            rest_total: 0,
            den: Point::default(),
            den_index: 0,
            fat_reserve: 3,
        }
    }
}

/// Landscape snapshots one quoll tick reads.
#[derive(Clone, Copy)]
pub struct QuollFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl QuollFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Den-ground strength of one cell.
///
/// Broken cover near moisture is quoll
/// country: dens in logs and rock, prey in
/// the undergrowth, latrines where trails
/// cross. Standing water floods a den and
/// flame is nothing to a quoll.
#[must_use]
pub fn quoll_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = 2 + i32::from(density) / 2
        + i32::from(moisture) / 3
        - i32::from(depth);
    u8::try_from(score.clamp(0, i32::from(QUOLL_MAX)))
        .unwrap_or(QUOLL_MAX)
}

/// How readily the hunters are out, permille.
///
/// Quolls are nocturnal: night is the peak,
/// dusk the first shoulder, dawn the last,
/// the day spent denned and vanished.
/// Heatwave keeps them denned into the dusk;
/// frost sends them huddling instead.
#[must_use]
pub const fn quoll_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 960,
        Front::LeafFall | Front::Fog => 920,
        Front::Rain => 760,
        Front::Heatwave => 380,
        Front::Gale => 480,
        Front::Storm => 320,
        Front::Snowfall => 200,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 820,
        SunPhase::Dawn => 460,
        SunPhase::Day => 50,
    };
    front_share * phase_share / 1_000
}

/// How strongly one prey run calls.
///
/// Sign first, distance second: a rich run
/// further off out-calls thin sign underfoot,
/// which is why a quoll crosses its whole
/// territory in a night.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "sign is a u8 and dist is clamped"
)]
pub const fn quoll_prey_call(sign: u8, dist: u32) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (sign as i32) * 11 - (clamped as i32) * 2
}

/// How strongly one carcass calls, net of the
/// devil.
///
/// Stock pulls, devil pressure pushes back
/// harder than stock pulls, distance last: a
/// rich carcass under a devil's nose is worth
/// less than a lean one nobody else wants.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock and pressure are u8s and dist is clamped"
)]
pub const fn quoll_carrion_call(
    stock: u8,
    devil_pressure: u8,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 9 - (devil_pressure as i32) * 13
        - (clamped as i32) * 2
}

/// Devil pressure a carcass tends toward
/// under this sky, 0..=9.
///
/// The devil works the night shift too, and
/// a ripening carcass draws it harder the
/// longer it stands: pressure rises with
/// stock and with the dark, and falls away
/// by day when both hunters den.
#[must_use]
pub const fn quoll_devil_target(
    stock: u8,
    phase: SunPhase,
    front: Front,
) -> u8 {
    if stock == 0 {
        return 0;
    }
    let base: u8 = match phase {
        SunPhase::Night => 4,
        SunPhase::Dusk => 3,
        SunPhase::Dawn => 2,
        SunPhase::Day => 0,
    };
    let ripe = stock / 2;
    let front_cut = match front {
        Front::Frost | Front::Snowfall | Front::Storm => 2,
        Front::Rain | Front::Gale => 1,
        _ => 0,
    };
    let value = base
        .saturating_add(ripe)
        .saturating_sub(front_cut);
    if value > QUOLL_MAX { QUOLL_MAX } else { value }
}

/// Pounce success chance, permille.
///
/// Cover helps the stalk, stamina carries the
/// leap, rank is experience; thin sign means
/// the prey is already gone. A pouch mother
/// pounces worse and knows it, which is why
/// she prefers carrion.
#[must_use]
pub fn quoll_pounce_chance(
    sign: u8,
    cover: u8,
    stamina: u32,
    rank: u8,
    pouch_mother: bool,
) -> u32 {
    let mut chance = 200
        + u32::from(sign) * 30
        + u32::from(cover) * 18
        + stamina.min(QUOLL_STAMINA_MAX)
        + u32::from(rank) * 12;
    if pouch_mother {
        chance = chance.saturating_sub(150);
    }
    chance.min(940)
}

/// Whether this quoll should hunt live prey
/// rather than take carrion.
///
/// Bold and rested hunts live; tired, low-rank,
/// or carrying pouch young takes the certain
/// meal while the devil lets it.
#[must_use]
pub const fn quoll_prefers_prey(
    stamina: u32,
    rank: u8,
    pouch_mother: bool,
    carrion_pressure: u8,
) -> bool {
    if stamina < QUOLL_POUNCE_MIN {
        return false;
    }
    if pouch_mother && carrion_pressure < QUOLL_DEVIL_YIELD_AT {
        return false;
    }
    stamina >= 45 && rank >= 4
        || carrion_pressure >= QUOLL_DEVIL_YIELD_AT
}

/// Devil pressure at which this rank yields
/// a carcass: dominants stand longer.
#[must_use]
pub fn quoll_yield_threshold(rank: u8) -> u8 {
    (QUOLL_DEVIL_YIELD_AT + rank / 3).min(QUOLL_MAX)
}

/// Whether the head provokes the flight.
///
/// Sprinting past within five cells or
/// creeping within two reads as a threat:
/// every quoll flees for its nearest den and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can witness
/// the hunt.
#[must_use]
pub const fn quoll_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Stamina recovered per hundred ticks of
/// den rest.
#[must_use]
pub const fn quoll_rest_rate() -> u32 {
    60
}

/// Something the quoll engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuollEvent {
    /// A joey arrived in a pouch.
    Born { coat: QuollCoat },
    /// A young-at-foot matured.
    Matured {
        coat: QuollCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey left the pouch to foot.
    Emerged {
        coat: QuollCoat,
        witnessed: bool,
        points: u32,
    },
    /// Hunters rendezvoused at a latrine.
    Rendezvous { out_count: u32, cohesion: u32 },
    /// A fresh prey run appeared.
    PreyFound { sign: u8 },
    /// Fresh carrion appeared.
    CarrionFound { stock: u8 },
    /// A quoll set off for a different den.
    DenHopStarted { coat: QuollCoat },
    /// A quoll arrived at its new den.
    DenHopDone { coat: QuollCoat, dens_used: u32 },
    /// A marking bout began at a latrine.
    MarkingStarted { coat: QuollCoat },
    /// A marking bout finished; claim laid.
    Marked { coat: QuollCoat, claim: u8 },
    /// A stalk began toward a prey run.
    StalkStarted { coat: QuollCoat },
    /// The pounce killed.
    Kill {
        coat: QuollCoat,
        witnessed: bool,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// The pounce missed; the run scattered.
    PounceMissed { coat: QuollCoat },
    /// Settled at carrion and began feeding.
    CarrionStarted { coat: QuollCoat },
    /// A witnessed carrion/marking bout paid.
    BoutWitnessed {
        coat: QuollCoat,
        out_count: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or unpaid.
    BoutDone { coat: QuollCoat, richness: u8 },
    /// Devil pressure took the carcass; the
    /// quoll yielded and left.
    DevilYield { coat: QuollCoat, pressure: u8 },
    /// A subordinate waited at spacing.
    Waiting { coat: QuollCoat },
    /// The alarm: everyone flees to dens.
    Alarm { count: u32 },
    /// Fled quolls re-emerged and resumed.
    Reemerged { count: u32 },
    /// Heat sent the hunters to den shade.
    ShadeRest { count: u32 },
    /// Frost huddle took the hunters.
    Huddling { count: u32 },
    /// The head crossed strong devil scent.
    DevilScentHit { strength: u8 },
}

/// The hunters' memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/frost/scent latches, like neighbouring engines"
)]
#[serde(default)]
pub struct QuollEngine {
    /// Quoll marks visible (`F26` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Den-ground strength per cell.
    pub habitat: Vec<u8>,
    /// Den strength per cell (0 = none).
    pub dens: Vec<u8>,
    /// Home-den flag per cell.
    pub home_den: Vec<u8>,
    /// Latrine claim strength per cell.
    pub latrines: Vec<u8>,
    /// Live-prey sign per cell.
    pub prey: Vec<u8>,
    /// Carrion stock per cell.
    pub carrion: Vec<u8>,
    /// Devil pressure per cell, strongest over
    /// ripening carrion.
    pub devil_pressure: Vec<u8>,
    /// Scent strength per cell: latrine claim
    /// and devil pressure thrown downwind.
    pub scent: Vec<u8>,
    pub population: Vec<Quoll>,
    pub generated: bool,
    pub head: Point,
    pub phase: SunPhase,
    pub activity: u32,
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    pub out_count: u32,
    pub hunting_count: u32,
    pub stalking_count: u32,
    pub pouncing_count: u32,
    pub feeding_count: u32,
    pub marking_count: u32,
    pub hopping_count: u32,
    pub waiting_count: u32,
    pub denning_count: u32,
    pub fleeing_count: u32,
    pub shade_count: u32,
    pub huddling_count: u32,
    pub pouch_count: u32,
    pub cohesion: u32,
    pub confidence: u32,
    pub centroid: Point,
    pub leader_rank: u8,
    pub mean_belly: u32,
    pub mean_fat: u32,
    pub mean_stamina: u32,
    pub min_stamina: u32,
    pub rest_rate: u32,
    pub witness_ticks: u32,
    pub frost_recovery: u32,
    pub watching: bool,
    pub heat_shade: bool,
    pub head_devil_scent: u8,
    pub claimed_latrines: u32,
    pub latrine_cells: u32,
    pub rich_prey: u32,
    pub prey_cells: u32,
    pub rich_carrion: u32,
    pub carrion_cells: u32,
    pub open_dens: u32,
    pub home_dens: u32,
    pub den_cells: u32,
    pub scent_cells: u32,
    pub devil_cells: u32,
    /// Prey actually out on the ground from the
    /// prey engines (bandicoots and bilbies),
    /// fed in by the game tick: the food-web
    /// coupling. Abundant prey sharpens the
    /// pounce and hurries the next hunt.
    pub prey_abundance: u32,
    pub habitat_cells: u32,
    pub mean_dens_used: u32,
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub rendezvous: u32,
    pub prey_found: u32,
    pub carrion_found: u32,
    pub den_hops: u32,
    pub marking_bouts: u32,
    pub stalks: u32,
    pub pounces: u32,
    pub kills: u32,
    pub misses: u32,
    pub carrion_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub devil_yields: u32,
    pub waits: u32,
    pub den_rests: u32,
    pub alarms: u32,
    pub flights: u32,
    pub reemergences: u32,
    pub hunting_ticks: u32,
    pub stalking_ticks: u32,
    pub feeding_ticks: u32,
    pub marking_ticks: u32,
    pub hopping_ticks: u32,
    pub waiting_ticks: u32,
    pub denning_ticks: u32,
    pub pouch_ticks: u32,
    pub shade_sessions: u32,
    pub huddle_sessions: u32,
    pub head_scent_ticks: u32,
    pub peak_stalking: u32,
    pub peak_marking: u32,
    pub peak_denning: u32,
    pub peak_fleeing: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    pub fat_stored: u32,
    pub fat_burned: u32,
    pub joey_hides: u32,
    rendezvous_cooldown: u32,
    alarm_cooldown: u32,
    paid_gate: u32,
    was_shade: bool,
    was_frost: bool,
    was_on_scent: bool,
}

impl Default for QuollEngine {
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
            dens: Vec::new(),
            home_den: Vec::new(),
            latrines: Vec::new(),
            prey: Vec::new(),
            carrion: Vec::new(),
            devil_pressure: Vec::new(),
            scent: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            joeys: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            hunting_count: 0,
            stalking_count: 0,
            pouncing_count: 0,
            feeding_count: 0,
            marking_count: 0,
            hopping_count: 0,
            waiting_count: 0,
            denning_count: 0,
            fleeing_count: 0,
            shade_count: 0,
            huddling_count: 0,
            pouch_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            mean_fat: 0,
            mean_stamina: 0,
            min_stamina: 0,
            rest_rate: quoll_rest_rate(),
            witness_ticks: 0,
            frost_recovery: 0,
            watching: false,
            heat_shade: false,
            head_devil_scent: 0,
            claimed_latrines: 0,
            latrine_cells: 0,
            rich_prey: 0,
            prey_cells: 0,
            rich_carrion: 0,
            carrion_cells: 0,
            open_dens: 0,
            home_dens: 0,
            den_cells: 0,
            scent_cells: 0,
            devil_cells: 0,
            prey_abundance: 0,
            habitat_cells: 0,
            mean_dens_used: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            rendezvous: 0,
            prey_found: 0,
            carrion_found: 0,
            den_hops: 0,
            marking_bouts: 0,
            stalks: 0,
            pounces: 0,
            kills: 0,
            misses: 0,
            carrion_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            devil_yields: 0,
            waits: 0,
            den_rests: 0,
            alarms: 0,
            flights: 0,
            reemergences: 0,
            hunting_ticks: 0,
            stalking_ticks: 0,
            feeding_ticks: 0,
            marking_ticks: 0,
            hopping_ticks: 0,
            waiting_ticks: 0,
            denning_ticks: 0,
            pouch_ticks: 0,
            shade_sessions: 0,
            huddle_sessions: 0,
            head_scent_ticks: 0,
            peak_stalking: 0,
            peak_marking: 0,
            peak_denning: 0,
            peak_fleeing: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            peak_confidence: 0,
            toggles: 0,
            fat_stored: 0,
            fat_burned: 0,
            joey_hides: 0,
            rendezvous_cooldown: 0,
            alarm_cooldown: 0,
            paid_gate: 0,
            was_shade: false,
            was_frost: false,
            was_on_scent: false,
        }
    }
}

/// Deterministic cell hash: same night, same
/// hunters.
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

impl QuollEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape
    /// engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding hunters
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
        self.dens = vec![0; cells];
        self.home_den = vec![0; cells];
        self.latrines = vec![0; cells];
        self.prey = vec![0; cells];
        self.carrion = vec![0; cells];
        self.devil_pressure = vec![0; cells];
        self.scent = vec![0; cells];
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
    pub fn den_at(&self, point: Point) -> u8 {
        self.field_at(&self.dens, point)
    }

    #[must_use]
    pub fn is_home_den(&self, point: Point) -> bool {
        self.field_at(&self.home_den, point) > 0
    }

    #[must_use]
    pub fn latrine_at(&self, point: Point) -> u8 {
        self.field_at(&self.latrines, point)
    }

    #[must_use]
    pub fn prey_at(&self, point: Point) -> u8 {
        self.field_at(&self.prey, point)
    }

    #[must_use]
    pub fn carrion_at(&self, point: Point) -> u8 {
        self.field_at(&self.carrion, point)
    }

    #[must_use]
    pub fn devil_pressure_at(&self, point: Point) -> u8 {
        self.field_at(&self.devil_pressure, point)
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        self.field_at(&self.scent, point)
    }

    /// Whether the quoll at a cell reads
    /// through flora (adults, and any hunting,
    /// marking, hopping, or fleeing).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|d| {
            d.stage == QuollStage::Adult
                || matches!(
                    d.behavior,
                    QuollBehavior::Stalking
                        | QuollBehavior::Pouncing
                        | QuollBehavior::CarrionFeeding
                        | QuollBehavior::Marking
                        | QuollBehavior::DenHopping
                        | QuollBehavior::Fleeing
                        | QuollBehavior::Waiting
                )
        })
    }

    /// The individual at a cell, adults first.
    /// A pouch joey rides at its mother's cell
    /// and is not shown separately; a denning
    /// or huddling quoll is not shown either —
    /// vanished into the den is vanished.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Quoll> {
        self.population
            .iter()
            .filter(|d| {
                d.pos == point
                    && d.behavior != QuollBehavior::Pouch
                    && d.behavior != QuollBehavior::Denning
                    && d.behavior != QuollBehavior::Huddling
            })
            .max_by_key(|d| match d.stage {
                QuollStage::Adult => 2,
                QuollStage::Juvenile => 1,
                QuollStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: QuollCoat,
        stage: QuollStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex and
    /// territory rank. Higher ranks feed sooner
    /// and stand against devil scent longer;
    /// size follows rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: QuollCoat,
        stage: QuollStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < QUOLL_POPULATION_CAP {
            self.population.push(Quoll {
                pos,
                coat,
                stage,
                male,
                rank,
                size: rank.clamp(1, 9),
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 16,
                den: pos,
                ..Quoll::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(&mut self, which: u8, pos: Point, strength: u8) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let strength = strength.min(QUOLL_MAX);
        let field = match which {
            0 => &mut self.dens,
            1 => &mut self.home_den,
            2 => &mut self.latrines,
            3 => &mut self.prey,
            4 => &mut self.carrion,
            5 => &mut self.devil_pressure,
            _ => &mut self.scent,
        };
        if let Some(cell) = field.get_mut(idx) {
            *cell = if which == 1 {
                u8::from(strength > 0)
            } else {
                strength
            };
        }
        self.generated = true;
    }

    /// Stage a den directly.
    pub fn add_den(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a home den directly: den strength
    /// plus the address flag.
    pub fn add_home_den(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
        self.stage_field(1, pos, 1);
    }

    /// Stage a latrine claim directly.
    pub fn add_latrine(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage prey sign directly.
    pub fn add_prey(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Stage carrion directly.
    pub fn add_carrion(&mut self, pos: Point, strength: u8) {
        self.stage_field(4, pos, strength);
    }

    /// Stage devil pressure directly.
    pub fn add_devil_pressure(&mut self, pos: Point, strength: u8) {
        self.stage_field(5, pos, strength);
    }

    /// Stage scent directly.
    pub fn add_scent(&mut self, pos: Point, strength: u8) {
        self.stage_field(6, pos, strength);
    }

    /// Whether it is pouch season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / QUOLL_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &QuollFields<'_>, idx: usize) -> u8 {
        quoll_habitat_strength(
            QuollFields::get(fields.depth, idx),
            QuollFields::get(fields.moisture, idx),
            QuollFields::get(fields.density, idx),
            QuollFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Quoll> {
        self.population
            .iter()
            .filter(|d| d.stage == QuollStage::Adult)
            .max_by_key(|d| (d.rank, d.size))
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the grown hunters.
    /// Cohesion here is territory cohesion: how
    /// much of the grown population is working
    /// inside the claimed ground around the
    /// centroid, solitary hunters included.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Quoll> = self
            .population
            .iter()
            .filter(|d| d.stage != QuollStage::Joey)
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
            .filter(|d| manhattan(d.pos, self.centroid) <= 8)
            .count();
        self.cohesion =
            u32::try_from(near).unwrap_or(0) * 1_000 / n;
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
    }

    /// All standing den points, in field order:
    /// a quoll's address book.
    fn den_points(&self) -> Vec<Point> {
        self.dens
            .iter()
            .enumerate()
            .filter(|&(_, &s)| s >= QUOLL_DEN_OPEN)
            .map(|(idx, _)| self.point_of(idx))
            .collect()
    }

    /// Throw scent downwind: latrine claim
    /// east and a little south, devil pressure
    /// wider and stronger, so the head can
    /// smell whose ground it is crossing.
    fn refresh_scent(&mut self) {
        self.scent.fill(0);
        let mut sources: Vec<(Point, u32)> = Vec::new();
        for (idx, &claim) in self.latrines.iter().enumerate() {
            if claim > 0 {
                sources.push((self.point_of(idx), u32::from(claim)));
            }
        }
        for (idx, &pressure) in
            self.devil_pressure.iter().enumerate()
        {
            if pressure > 0 {
                sources.push((
                    self.point_of(idx),
                    u32::from(pressure) * 2,
                ));
            }
        }
        for (site, strength) in sources {
            for dx in 0..=5i32 {
                for dy in -2..=3i32 {
                    let fall = u32::try_from(dx.abs() + dy.abs())
                        .unwrap_or(0);
                    let value = strength
                        .saturating_sub(fall * 2)
                        .min(u32::from(QUOLL_MAX));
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
                            reason = "value capped at QUOLL_MAX"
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
    /// dens — then latrines where trails cross
    /// near the dens, prey runs and carrion
    /// out in the territory, and the founding
    /// hunters around the home den, joeys in
    /// pouches, so the night is alive from the
    /// first dusk.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &QuollFields<'_>) {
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
                        9u8.saturating_sub(QuollFields::get(
                            fields.depth,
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
                cell_hash(self.seed, point.x, point.y, 0x9C1),
            )
        });
        let home_idx = ranked
            .iter()
            .find(|&&(_, idx)| {
                let point = self.point_of(idx);
                point.x >= 4
                    && point.y >= 4
                    && point.x + 4 < self.width
                    && point.y + 4 < self.height
            })
            .or_else(|| ranked.first())
            .map(|&(_, idx)| idx);
        let Some(home_idx) = home_idx else {
            return;
        };
        let home = self.point_of(home_idx);
        let mut den_points = vec![home];
        self.add_home_den(home, 8);
        // A rich prey run and a carcass near the
        // home den, so the first night already
        // poses the choice.
        let first_prey = Point {
            x: (home.x + 4).min(self.width.saturating_sub(2)),
            y: home.y,
        };
        self.add_prey(first_prey, 8);
        let first_carrion = Point {
            x: home.x,
            y: (home.y + 4).min(self.height.saturating_sub(2)),
        };
        self.add_carrion(first_carrion, 7);
        let mut prey_points = vec![first_prey];
        let mut carrion_points = vec![first_carrion];
        let mut latrine_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if den_points.len() >= 6
                && prey_points.len()
                    >= usize::try_from(QUOLL_PREY_CAP).unwrap_or(8)
                && carrion_points.len() >= 4
                && latrine_points.len() >= 5
            {
                break;
            }
            let point = self.point_of(idx);
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x9C2);
            if den_points.len() < 6
                && den_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 4)
            {
                if den_points.len()
                    < usize::try_from(QUOLL_HOME_DEN_CAP)
                        .unwrap_or(3)
                {
                    self.add_home_den(point, 7);
                } else {
                    self.add_den(point, 6);
                }
                den_points.push(point);
                continue;
            }
            if latrine_points.len() < 5
                && den_points
                    .iter()
                    .any(|&m| manhattan(m, point) <= 3)
                && latrine_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 4)
            {
                let claim =
                    5 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_latrine(point, claim);
                latrine_points.push(point);
                continue;
            }
            if prey_points.len()
                < usize::try_from(QUOLL_PREY_CAP).unwrap_or(8)
                && prey_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 5)
                && den_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 2)
            {
                let sign =
                    6 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_prey(point, sign);
                prey_points.push(point);
                continue;
            }
            if carrion_points.len() < 4
                && carrion_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 6)
                && prey_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 3)
            {
                let stock =
                    6 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_carrion(point, stock);
                carrion_points.push(point);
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
            QuollStage::Adult,
            QuollStage::Adult,
            QuollStage::Adult,
            QuollStage::Adult,
            QuollStage::Adult,
            QuollStage::Adult,
            QuollStage::Juvenile,
            QuollStage::Juvenile,
            QuollStage::Joey,
            QuollStage::Joey,
            QuollStage::Joey,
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
                cell_hash(self.seed, point.x, point.y, 0x9C3);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Quoll {
                pos: point,
                coat: QuollCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                size: rank.clamp(1, 9),
                target: first_prey,
                belly: 4 + u8::try_from(roll % 4).unwrap_or(0),
                stamina: 55
                    + u32::try_from(roll % 40).unwrap_or(0),
                behavior: if *stage == QuollStage::Joey {
                    QuollBehavior::Pouch
                } else {
                    QuollBehavior::Resting
                },
                bout_timer: 16
                    + u32::try_from(i.min(9)).unwrap_or(9) * 14,
                den: home,
                den_index: 0,
                dens_used: 1,
                fat_reserve: 2
                    + u8::try_from(roll % 5).unwrap_or(0),
                ..Quoll::default()
            });
        }
        self.refresh_scent();
        self.refresh_metrics();
    }
}

impl QuollEngine {
    /// Whether this quoll is out right now:
    /// grown, the hour kind, and above ground.
    /// `Denning` is most of a quoll's day and
    /// never counts as out.
    fn is_out(&self, quoll: &Quoll) -> bool {
        quoll.stage != QuollStage::Joey
            && self.activity >= 300
            && matches!(
                quoll.behavior,
                QuollBehavior::Stalking
                    | QuollBehavior::Pouncing
                    | QuollBehavior::CarrionFeeding
                    | QuollBehavior::Marking
                    | QuollBehavior::DenHopping
                    | QuollBehavior::Waiting
                    | QuollBehavior::Resting
            )
    }

    /// Whether a pouch mother is carrying:
    /// any joey in the population rides with
    /// the adult females.
    fn pouch_mother(&self, quoll: &Quoll) -> bool {
        !quoll.male
            && quoll.stage == QuollStage::Adult
            && self
                .population
                .iter()
                .any(|d| d.stage == QuollStage::Joey)
    }

    /// The prey run this quoll stalks: the
    /// loudest sign within reach of the
    /// territory centre.
    fn preferred_prey(&self, from: Point) -> Option<(Point, u8)> {
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &sign) in self.prey.iter().enumerate() {
            if sign < QUOLL_PREY_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 14 {
                continue;
            }
            let call =
                quoll_prey_call(sign, manhattan(point, from));
            if best.is_none_or(|(c, _, _)| call > c) {
                best = Some((call, point, sign));
            }
        }
        best.map(|(_, point, sign)| (point, sign))
    }

    /// The carcass this quoll would take: the
    /// best stock net of devil pressure within
    /// reach. Returns point, stock, pressure.
    fn preferred_carrion(
        &self,
        from: Point,
    ) -> Option<(Point, u8, u8)> {
        let mut best: Option<(i32, Point, u8, u8)> = None;
        for (idx, &stock) in self.carrion.iter().enumerate() {
            if stock < QUOLL_CARRION_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 14 {
                continue;
            }
            let pressure =
                self.devil_pressure.get(idx).copied().unwrap_or(0);
            let call = quoll_carrion_call(
                stock,
                pressure,
                manhattan(point, from),
            );
            if best.is_none_or(|(c, _, _, _)| call > c) {
                best = Some((call, point, stock, pressure));
            }
        }
        best.map(|(_, point, stock, pressure)| {
            (point, stock, pressure)
        })
    }

    /// The latrine most in need of refreshing
    /// within reach: weakest claim first, so
    /// the territory's fading edges get marked.
    fn preferred_latrine(&self, from: Point) -> Option<Point> {
        let mut best: Option<(i32, Point)> = None;
        for (idx, &claim) in self.latrines.iter().enumerate() {
            if claim == 0 {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 14 {
                continue;
            }
            let score = i32::from(claim) * 6
                + i32::try_from(manhattan(point, from))
                    .unwrap_or(0);
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// A den to hop to: not the one slept in
    /// last, preferring dens this quoll has
    /// never used, then nearer ones. This is
    /// the no-fixed-address rule in one place.
    fn hop_den(&self, quoll: &Quoll) -> Option<(Point, u8)> {
        let dens = self.den_points();
        let mut best: Option<(i32, Point, u8)> = None;
        for (i, point) in dens.iter().enumerate() {
            if *point == quoll.den {
                continue;
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "den count is small"
            )]
            let idx = i as u8;
            let used = quoll.dens_used & (1u16 << (idx % 16)) != 0;
            let score = i32::try_from(manhattan(*point, quoll.pos))
                .unwrap_or(0)
                + if used { 24 } else { 0 };
            if best.is_none_or(|(s, _, _)| score < s) {
                best = Some((score, *point, idx));
            }
        }
        best.map(|(_, point, idx)| (point, idx))
    }

    /// Nearest standing den (the flight
    /// destination).
    fn nearest_den(&self, from: Point) -> Option<Point> {
        self.den_points()
            .into_iter()
            .min_by_key(|&point| manhattan(point, from))
    }

    /// The grown quoll that blocks `i` from
    /// feeding at `target`, if any: a dominant
    /// at the carcass, rank first, size second,
    /// feeding now or hungry enough to feed
    /// next. A sated dominant guards nothing.
    fn spacing_blocker(
        &self,
        i: usize,
        target: Point,
    ) -> Option<usize> {
        let me = self.population.get(i)?;
        let mut best: Option<usize> = None;
        for (j, other) in self.population.iter().enumerate() {
            if j == i
                || other.stage == QuollStage::Joey
                || manhattan(other.pos, target) > 1
                || (other.rank, other.size) <= (me.rank, me.size)
                || !matches!(
                    other.behavior,
                    QuollBehavior::CarrionFeeding
                        | QuollBehavior::Waiting
                        | QuollBehavior::Resting
                        | QuollBehavior::Stalking
                )
                || (other.behavior
                    != QuollBehavior::CarrionFeeding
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

    /// One step toward a target, larger axis
    /// first: a stalk is a straight low line,
    /// not a wander.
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

    /// Territory confidence from claimed
    /// latrines, open dens, and those out.
    fn refresh_confidence(&mut self) {
        self.claimed_latrines = u32::try_from(
            self.latrines
                .iter()
                .filter(|&&c| c >= QUOLL_CLAIM_AT)
                .count(),
        )
        .unwrap_or(0);
        self.open_dens = u32::try_from(
            self.dens
                .iter()
                .filter(|&&c| c >= QUOLL_DEN_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.claimed_latrines * 60
            + self.open_dens * 25
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one quoll into its den.
    fn start_denning(&mut self, i: usize, hiding: bool) {
        let quoll = &mut self.population[i];
        quoll.pos = quoll.den;
        quoll.behavior = QuollBehavior::Denning;
        quoll.bout_ticks_left = 0;
        quoll.hiding = hiding;
        quoll.state_ticks = if hiding {
            QUOLL_FLEE_TICKS + u32::from(quoll.rank) * 10
        } else {
            QUOLL_DEN_TICKS + u32::from(quoll.rank) * 12
        };
        quoll.rest_total = quoll.rest_total.saturating_add(1);
        self.den_rests = self.den_rests.saturating_add(1);
    }

    /// A fresh prey run appears on good ground
    /// away from the others.
    fn maybe_new_prey(&mut self, events: &mut Vec<QuollEvent>) {
        let sites =
            self.prey.iter().filter(|&&c| c > 0).count();
        if sites
            >= usize::try_from(QUOLL_PREY_CAP).unwrap_or(8)
            || self.cells() == 0
        {
            return;
        }
        let start = usize::try_from(cell_hash(
            self.seed,
            self.centroid.x,
            self.centroid.y,
            self.ticks ^ 0x9C4,
        ) % u64::try_from(self.cells()).unwrap_or(1))
        .unwrap_or(0);
        for step in 0..self.cells() {
            let idx = (start + step) % self.cells();
            let point = self.point_of(idx);
            if !self.interior(point)
                || self.habitat.get(idx).copied().unwrap_or(0) < 4
                || self.prey.get(idx).copied().unwrap_or(0) > 0
                || self.dens.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let spaced = self
                .prey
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
                cell_hash(self.seed, point.x, point.y, 0x9C5);
            let sign = 6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_prey(point, sign);
            self.prey_found = self.prey_found.saturating_add(1);
            events.push(QuollEvent::PreyFound { sign });
            return;
        }
    }

    /// Fresh carrion appears: something else
    /// died in the territory tonight.
    fn maybe_new_carrion(&mut self, events: &mut Vec<QuollEvent>) {
        let sites =
            self.carrion.iter().filter(|&&c| c > 0).count();
        if sites
            >= usize::try_from(QUOLL_CARRION_CAP).unwrap_or(6)
            || self.cells() == 0
        {
            return;
        }
        let start = usize::try_from(cell_hash(
            self.seed,
            self.centroid.x,
            self.centroid.y,
            self.ticks ^ 0x9C6,
        ) % u64::try_from(self.cells()).unwrap_or(1))
        .unwrap_or(0);
        for step in 0..self.cells() {
            let idx = (start + step) % self.cells();
            let point = self.point_of(idx);
            if !self.interior(point)
                || self.habitat.get(idx).copied().unwrap_or(0) < 3
                || self.carrion.get(idx).copied().unwrap_or(0) > 0
                || self.dens.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let spaced = self
                .carrion
                .iter()
                .enumerate()
                .filter(|&(_, &c)| c > 0)
                .all(|(other, _)| {
                    manhattan(self.point_of(other), point) >= 5
                });
            if !spaced {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x9C7);
            let stock = 6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_carrion(point, stock);
            self.carrion_found =
                self.carrion_found.saturating_add(1);
            events.push(QuollEvent::CarrionFound { stock });
            return;
        }
    }

    /// Witness payout for a finished hunt or
    /// bout, if the player is watching from
    /// the tolerated ring and the gate is open.
    /// Returns points paid (0 = unpaid).
    fn witness_pay(
        &mut self,
        coat: QuollCoat,
        richness: u8,
        kill: bool,
    ) -> u32 {
        if !self.watching
            || self.confidence < QUOLL_CONFIDENCE_MIN
            || self.paid_gate > 0
        {
            return 0;
        }
        let mut points = coat.bout_points()
            + u32::from(richness) * 3
            + self.out_count * 2
            + self.stalking_count * 2
            + self.marking_count * 2
            + self.waiting_count
            + self.claimed_latrines * 3
            + self.pouch_count * 4;
        if kill {
            points += QUOLL_BOUT_POINTS;
        }
        if self.phase == SunPhase::Night {
            points += 12;
        }
        self.paid_gate = QUOLL_PAID_COOLDOWN;
        self.witnessed_bouts =
            self.witnessed_bouts.saturating_add(1);
        self.bout_points = self.bout_points.saturating_add(points);
        points
    }

    /// Choose the next act for a resting grown
    /// quoll: tired hops dens to rest, full
    /// marks the latrine, hungry hunts — live
    /// prey or carrion by the boldness rule.
    fn choose_action(
        &mut self,
        i: usize,
        events: &mut Vec<QuollEvent>,
    ) {
        let quoll = self.population[i];
        if quoll.stamina < 32
            && let Some((den, idx)) = self.hop_den(&quoll)
        {
            let q = &mut self.population[i];
            q.behavior = QuollBehavior::DenHopping;
            q.target = den;
            q.den_index = idx;
            events.push(QuollEvent::DenHopStarted {
                coat: quoll.coat,
            });
            return;
        }
        if quoll.belly >= 7
            && let Some(latrine) =
                self.preferred_latrine(quoll.pos)
        {
            let claim = self.latrine_at(latrine);
            let q = &mut self.population[i];
            q.behavior = QuollBehavior::Marking;
            q.target = latrine;
            q.bout_ticks_left = QUOLL_MARK_TICKS;
            q.bout_richness = claim;
            events.push(QuollEvent::MarkingStarted {
                coat: quoll.coat,
            });
            return;
        }
        let prey = self.preferred_prey(quoll.pos);
        let carrion = self.preferred_carrion(quoll.pos);
        let mother = self.pouch_mother(&quoll);
        let pressure = carrion.map_or(0, |(_, _, p)| p);
        let want_prey = quoll_prefers_prey(
            quoll.stamina,
            quoll.rank,
            mother,
            pressure,
        );
        let hunt = if want_prey {
            prey.map(|(p, s)| (p, s, true))
                .or_else(|| carrion.map(|(p, s, _)| (p, s, false)))
        } else {
            carrion
                .map(|(p, s, _)| (p, s, false))
                .or_else(|| prey.map(|(p, s)| (p, s, true)))
        };
        if let Some((site, richness, is_prey)) = hunt {
            let q = &mut self.population[i];
            q.behavior = QuollBehavior::Stalking;
            q.target = site;
            q.target_is_prey = is_prey;
            q.bout_richness = richness;
            q.bout_ticks_left = if is_prey {
                QUOLL_STALK_TICKS
            } else {
                0
            };
            self.stalks = self.stalks.saturating_add(1);
            events.push(QuollEvent::StalkStarted {
                coat: quoll.coat,
            });
            return;
        }
        // Nothing to hunt and nowhere to mark:
        // hop dens and look from a new address.
        if let Some((den, idx)) = self.hop_den(&quoll) {
            let q = &mut self.population[i];
            q.behavior = QuollBehavior::DenHopping;
            q.target = den;
            q.den_index = idx;
            events.push(QuollEvent::DenHopStarted {
                coat: quoll.coat,
            });
        }
    }

    /// One quoll tick: refresh the ground, age
    /// every stage, build devil pressure over
    /// the carrion, fade the latrine claims,
    /// then hunt / mark / hop / den as the
    /// night dictates. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, hunt, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &QuollFields<'_>,
    ) -> Vec<QuollEvent> {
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
        self.activity = quoll_activity_permille(phase, front);
        self.rest_rate = quoll_rest_rate();
        self.heat_shade =
            front == Front::Heatwave && phase != SunPhase::Night;
        for idx in 0..self.cells() {
            self.habitat[idx] = Self::habitat_of(fields, idx);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        self.rendezvous_cooldown =
            self.rendezvous_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.paid_gate = self.paid_gate.saturating_sub(1);
        self.frost_recovery =
            self.frost_recovery.saturating_sub(1);
        self.refresh_metrics();
        self.refresh_confidence();

        // Watching: the tolerated ring, three to
        // seven cells from the centroid, quiet.
        let head_dist = manhattan(head, self.centroid);
        self.watching = self.activity >= 300
            && !sprinting
            && (3..=7).contains(&head_dist);
        if self.watching {
            self.witness_ticks = QUOLL_WITNESS_TICKS;
        } else {
            self.witness_ticks =
                self.witness_ticks.saturating_sub(1);
        }

        // Devil pressure builds over ripening
        // carrion through the night and drains
        // away from cleaned ground.
        if self.ticks.is_multiple_of(QUOLL_PRESSURE_EVERY) {
            for idx in 0..self.cells() {
                let stock = self.carrion[idx];
                let target =
                    quoll_devil_target(stock, phase, front);
                let pressure = self.devil_pressure[idx];
                self.devil_pressure[idx] =
                    match pressure.cmp(&target) {
                        std::cmp::Ordering::Less => pressure + 1,
                        std::cmp::Ordering::Greater => {
                            pressure - 1
                        },
                        std::cmp::Ordering::Equal => pressure,
                    };
                // A devil at full pressure takes
                // its share of the carcass.
                if self.devil_pressure[idx] >= QUOLL_MAX
                    && stock >= 2
                {
                    self.carrion[idx] = stock - 2;
                }
            }
            self.refresh_scent();
        }
        // Latrine claims fade; devil scent over
        // a latrine fades them twice as fast.
        if self.ticks.is_multiple_of(QUOLL_CLAIM_FADE_EVERY) {
            for idx in 0..self.cells() {
                let claim = self.latrines[idx];
                if claim > 1 {
                    let fade =
                        if self.devil_pressure[idx] >= 5 {
                            2
                        } else {
                            1
                        };
                    self.latrines[idx] =
                        claim.saturating_sub(fade).max(1);
                }
            }
            self.refresh_scent();
        }
        // Prey runs recover rested; fresh sign
        // and fresh carrion appear over time.
        if self.ticks.is_multiple_of(QUOLL_REGROW_EVERY) {
            for idx in 0..self.cells() {
                let sign = self.prey[idx];
                if (1..QUOLL_MAX).contains(&sign) {
                    self.prey[idx] = sign + 1;
                }
            }
        }
        if self.ticks.is_multiple_of(QUOLL_PREY_EVERY) {
            self.maybe_new_prey(&mut events);
        }
        if self.ticks.is_multiple_of(QUOLL_CARRION_EVERY) {
            self.maybe_new_carrion(&mut events);
        }

        // Frost and heat transitions.
        let frost_front = front == Front::Frost;
        if frost_front && !self.was_frost {
            self.huddle_sessions =
                self.huddle_sessions.saturating_add(1);
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != QuollStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                events.push(QuollEvent::Huddling { count });
            }
        }
        if !frost_front && self.was_frost {
            self.frost_recovery = QUOLL_FROST_RECOVERY;
        }
        self.was_frost = frost_front;
        if self.heat_shade && !self.was_shade {
            self.shade_sessions =
                self.shade_sessions.saturating_add(1);
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != QuollStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                events.push(QuollEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_shade;

        // Alarm: sprinting close or crowding
        // sends every grown quoll fleeing for
        // its nearest den; pouch young hide
        // with their mothers. Pays nothing.
        let mut reemerged = 0u32;
        if self.activity >= 300
            && self.alarm_cooldown == 0
            && quoll_alarm(head_dist, sprinting)
            && self
                .population
                .iter()
                .any(|d| self.is_out(d))
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let quoll = self.population[i];
                if !self.is_out(&quoll) {
                    continue;
                }
                if let Some(den) = self.nearest_den(quoll.pos) {
                    let q = &mut self.population[i];
                    q.behavior = QuollBehavior::Fleeing;
                    q.target = den;
                    q.bout_ticks_left = 0;
                    count += 1;
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.flights = self.flights.saturating_add(count);
                self.joey_hides = self
                    .joey_hides
                    .saturating_add(self.pouch_count.max(
                        u32::try_from(
                            self.population
                                .iter()
                                .filter(|d| {
                                    d.stage == QuollStage::Joey
                                })
                                .count(),
                        )
                        .unwrap_or(0),
                    ));
                self.alarm_cooldown = QUOLL_ALARM_COOLDOWN;
                events.push(QuollEvent::Alarm { count });
            }
        }

        // Lifecycle: pouch, foot, adult, depart;
        // births in pouch season.
        let mut born: Vec<Quoll> = Vec::new();
        for i in 0..self.population.len() {
            let quoll = &mut self.population[i];
            quoll.age = quoll.age.saturating_add(1);
            match quoll.stage {
                QuollStage::Joey
                    if quoll.age >= QUOLL_JOEY_TICKS =>
                {
                    quoll.stage = QuollStage::Juvenile;
                    quoll.age = 0;
                    quoll.behavior = QuollBehavior::Resting;
                    quoll.bout_timer = 60;
                    self.emergences =
                        self.emergences.saturating_add(1);
                    let witnessed = self.watching;
                    let points = if witnessed {
                        self.witnessed_emergences = self
                            .witnessed_emergences
                            .saturating_add(1);
                        quoll.coat.mature_points() / 2
                    } else {
                        0
                    };
                    events.push(QuollEvent::Emerged {
                        coat: quoll.coat,
                        witnessed,
                        points,
                    });
                },
                QuollStage::Juvenile
                    if quoll.age >= QUOLL_JUVENILE_TICKS =>
                {
                    quoll.stage = QuollStage::Adult;
                    quoll.age = 0;
                    self.matured = self.matured.saturating_add(1);
                    let witnessed = self.watching;
                    let points = if witnessed {
                        self.witnessed =
                            self.witnessed.saturating_add(1);
                        quoll.coat.mature_points()
                    } else {
                        0
                    };
                    events.push(QuollEvent::Matured {
                        coat: quoll.coat,
                        witnessed,
                        points,
                    });
                },
                _ => {},
            }
        }
        self.population.retain(|d| {
            !(d.stage == QuollStage::Adult
                && d.age >= QUOLL_ADULT_TICKS)
        });
        if self.breeding_season()
            && self.ticks.is_multiple_of(700)
            && self.population.len() < QUOLL_POPULATION_CAP
        {
            let joeys = self
                .population
                .iter()
                .filter(|d| d.stage == QuollStage::Joey)
                .count();
            if joeys < 4
                && let Some(mother) = self
                    .population
                    .iter()
                    .find(|d| {
                        d.stage == QuollStage::Adult && !d.male
                    })
                    .copied()
            {
                born.push(Quoll {
                    pos: mother.pos,
                    coat: mother.coat,
                    stage: QuollStage::Joey,
                    rank: mother.rank,
                    size: mother.size,
                    behavior: QuollBehavior::Pouch,
                    den: mother.den,
                    den_index: mother.den_index,
                    dens_used: mother.dens_used,
                    ..Quoll::default()
                });
                self.births = self.births.saturating_add(1);
                events.push(QuollEvent::Born {
                    coat: mother.coat,
                });
            }
        }
        self.population.extend(born);

        // Belly and pouch drain; fat burns
        // before starvation does.
        if self.ticks.is_multiple_of(300) {
            let joeys_present = self
                .population
                .iter()
                .any(|d| d.stage == QuollStage::Joey);
            for i in 0..self.population.len() {
                let quoll = &mut self.population[i];
                if quoll.stage == QuollStage::Joey {
                    continue;
                }
                let drain = if joeys_present
                    && !quoll.male
                    && quoll.stage == QuollStage::Adult
                {
                    2
                } else {
                    1
                };
                if quoll.belly <= drain
                    && quoll.fat_reserve > 0
                {
                    quoll.fat_reserve -= 1;
                    quoll.belly = (quoll.belly + 3)
                        .min(QUOLL_BELLY_MAX);
                    self.fat_burned =
                        self.fat_burned.saturating_add(1);
                } else {
                    quoll.belly =
                        quoll.belly.saturating_sub(drain);
                }
            }
        }

        // Behaviour, one grown quoll at a time.
        let cover_of = |engine: &Self, point: Point| -> u8 {
            engine.habitat_at(point)
        };
        for i in 0..self.population.len() {
            let quoll = self.population[i];
            if quoll.stage == QuollStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                continue;
            }
            // The day, frost, and heatwave den
            // everyone, vanished, whatever they
            // were doing — unless already fleeing
            // home.
            if quoll.behavior != QuollBehavior::Fleeing
                && (frost_front
                    || self.frost_recovery > 0
                    || self.activity < 300
                    || self.heat_shade)
            {
                if frost_front || self.frost_recovery > 0 {
                    let q = &mut self.population[i];
                    q.pos = q.den;
                    q.behavior = QuollBehavior::Huddling;
                    q.bout_ticks_left = 0;
                    q.stamina = (q.stamina + 1)
                        .min(QUOLL_STAMINA_MAX);
                } else if self.heat_shade {
                    let q = &mut self.population[i];
                    q.pos = q.den;
                    q.behavior = QuollBehavior::ShadeResting;
                    q.bout_ticks_left = 0;
                    q.stamina = (q.stamina + 1)
                        .min(QUOLL_STAMINA_MAX);
                } else if quoll.behavior
                    != QuollBehavior::Denning
                {
                    self.start_denning(i, false);
                } else {
                    let q = &mut self.population[i];
                    q.stamina = (q.stamina + 1)
                        .min(QUOLL_STAMINA_MAX);
                }
                continue;
            }
            match quoll.behavior {
                QuollBehavior::Denning
                | QuollBehavior::Huddling
                | QuollBehavior::ShadeResting => {
                    // Night again: stir, unless this
                    // was an alarm hide still running.
                    if quoll.hiding && quoll.state_ticks > 0 {
                        self.population[i].state_ticks -= 1;
                        continue;
                    }
                    let was_hiding = quoll.hiding;
                    let q = &mut self.population[i];
                    q.behavior = QuollBehavior::Resting;
                    q.hiding = false;
                    q.bout_timer = q.bout_timer.min(30);
                    if was_hiding {
                        reemerged += 1;
                        self.reemergences =
                            self.reemergences.saturating_add(1);
                    }
                },
                QuollBehavior::Fleeing => {
                    if manhattan(quoll.pos, quoll.target) <= 1
                    {
                        let den = quoll.target;
                        self.population[i].den = den;
                        self.start_denning(i, true);
                    } else if (self.ticks
                        + u64::try_from(i).unwrap_or(0))
                        .is_multiple_of(4)
                    {
                        let next =
                            self.step_toward(quoll.pos, quoll.target);
                        self.population[i].pos = next;
                    }
                },
                QuollBehavior::Pouncing => {
                    if quoll.state_ticks > 0 {
                        self.population[i].state_ticks -= 1;
                    } else {
                        let q = &mut self.population[i];
                        q.behavior = QuollBehavior::Resting;
                        q.bout_timer = 70;
                    }
                },
                QuollBehavior::Resting => {
                    if quoll.pos == quoll.den {
                        let q = &mut self.population[i];
                        q.stamina = (q.stamina + 1)
                            .min(QUOLL_STAMINA_MAX);
                    }
                    if quoll.bout_timer > 0 {
                        self.population[i].bout_timer -= 1;
                    } else {
                        self.choose_action(i, &mut events);
                    }
                },
                QuollBehavior::DenHopping => {
                    self.hopping_ticks =
                        self.hopping_ticks.saturating_add(1);
                    if manhattan(quoll.pos, quoll.target) <= 1 {
                        let den = quoll.target;
                        let idx = quoll.den_index;
                        let q = &mut self.population[i];
                        q.pos = den;
                        q.den = den;
                        q.dens_used |= 1u16 << (idx % 16);
                        q.hop_total =
                            q.hop_total.saturating_add(1);
                        q.behavior = QuollBehavior::Resting;
                        q.bout_timer = 90;
                        let dens_used =
                            q.dens_used.count_ones();
                        self.den_hops =
                            self.den_hops.saturating_add(1);
                        events.push(QuollEvent::DenHopDone {
                            coat: quoll.coat,
                            dens_used,
                        });
                    } else if (self.ticks
                        + u64::try_from(i).unwrap_or(0))
                        .is_multiple_of(QUOLL_STEP_TICKS)
                    {
                        let next =
                            self.step_toward(quoll.pos, quoll.target);
                        let q = &mut self.population[i];
                        q.pos = next;
                        q.stamina = q
                            .stamina
                            .saturating_sub(QUOLL_HOP_COST);
                    }
                },
                QuollBehavior::Marking => {
                    self.marking_ticks =
                        self.marking_ticks.saturating_add(1);
                    if manhattan(quoll.pos, quoll.target) > 1 {
                        if (self.ticks
                            + u64::try_from(i).unwrap_or(0))
                            .is_multiple_of(QUOLL_STEP_TICKS)
                        {
                            let next = self.step_toward(
                                quoll.pos,
                                quoll.target,
                            );
                            self.population[i].pos = next;
                        }
                    } else if quoll.bout_ticks_left > 0 {
                        self.population[i].bout_ticks_left -= 1;
                    } else {
                        let target = quoll.target;
                        let claim = (self.latrine_at(target) + 3)
                            .min(QUOLL_MAX);
                        self.add_latrine(target, claim);
                        self.refresh_scent();
                        self.marking_bouts =
                            self.marking_bouts.saturating_add(1);
                        let q = &mut self.population[i];
                        q.mark_total =
                            q.mark_total.saturating_add(1);
                        q.behavior = QuollBehavior::Resting;
                        q.bout_timer = 80;
                        events.push(QuollEvent::Marked {
                            coat: quoll.coat,
                            claim,
                        });
                        // In pouch season the latrine
                        // is the rendezvous: a marking
                        // bout witnessed there pays.
                        if self.breeding_season() {
                            let points = self.witness_pay(
                                quoll.coat,
                                claim,
                                false,
                            );
                            if points > 0 {
                                events.push(
                                    QuollEvent::BoutWitnessed {
                                        coat: quoll.coat,
                                        out_count: self.out_count,
                                        richness: claim,
                                        points,
                                        total: self
                                            .witnessed_bouts,
                                    },
                                );
                            }
                        }
                    }
                },
                QuollBehavior::Stalking => {
                    self.stalking_ticks =
                        self.stalking_ticks.saturating_add(1);
                    self.hunting_ticks =
                        self.hunting_ticks.saturating_add(1);
                    if manhattan(quoll.pos, quoll.target) > 1 {
                        if (self.ticks
                            + u64::try_from(i).unwrap_or(0))
                            .is_multiple_of(QUOLL_STEP_TICKS)
                        {
                            let next = self.step_toward(
                                quoll.pos,
                                quoll.target,
                            );
                            self.population[i].pos = next;
                        }
                    } else if quoll.target_is_prey {
                        if quoll.bout_ticks_left > 0 {
                            self.population[i].bout_ticks_left -=
                                1;
                        } else {
                            // The pounce.
                            let sign =
                                self.prey_at(quoll.target);
                            let cover =
                                cover_of(self, quoll.target);
                            let mother =
                                self.pouch_mother(&quoll);
                            // Real prey out tonight
                            // (bandicoots, bilbies)
                            // sharpens the pounce:
                            // the food web, not just
                            // sign on the ground.
                            let chance = (quoll_pounce_chance(
                                sign,
                                cover,
                                quoll.stamina,
                                quoll.rank,
                                mother,
                            ) + self.prey_abundance.min(12) * 6)
                                .min(940);
                            let roll = cell_hash(
                                self.seed,
                                quoll.target.x,
                                quoll.target.y,
                                self.ticks ^ 0x9C8,
                            ) % 1_000;
                            self.pounces =
                                self.pounces.saturating_add(1);
                            let richness = quoll.bout_richness;
                            {
                                let q = &mut self.population[i];
                                q.stamina = q.stamina
                                    .saturating_sub(
                                        QUOLL_POUNCE_COST,
                                    );
                                q.pounce_total = q
                                    .pounce_total
                                    .saturating_add(1);
                                q.behavior =
                                    QuollBehavior::Pouncing;
                                q.state_ticks = 12;
                            }
                            if u32::try_from(roll).unwrap_or(0)
                                < chance
                                && sign >= QUOLL_PREY_MIN
                            {
                                self.kills =
                                    self.kills.saturating_add(1);
                                let left =
                                    sign.saturating_sub(3);
                                self.add_prey(
                                    quoll.target,
                                    left,
                                );
                                {
                                    let q =
                                        &mut self.population[i];
                                    q.kill_total = q
                                        .kill_total
                                        .saturating_add(1);
                                    if q.belly
                                        >= QUOLL_BELLY_MAX - 2
                                        && q.fat_reserve
                                            < QUOLL_FAT_MAX
                                    {
                                        q.fat_reserve += 1;
                                        self.fat_stored = self
                                            .fat_stored
                                            .saturating_add(1);
                                    }
                                    q.belly = (q.belly + 4)
                                        .min(QUOLL_BELLY_MAX);
                                }
                                let points = self.witness_pay(
                                    quoll.coat,
                                    richness,
                                    true,
                                );
                                events.push(QuollEvent::Kill {
                                    coat: quoll.coat,
                                    witnessed: points > 0,
                                    richness,
                                    points,
                                    total: self.witnessed_bouts,
                                });
                            } else {
                                self.misses =
                                    self.misses.saturating_add(1);
                                // A miss scatters the run.
                                self.add_prey(
                                    quoll.target,
                                    sign.saturating_sub(2),
                                );
                                events.push(
                                    QuollEvent::PounceMissed {
                                        coat: quoll.coat,
                                    },
                                );
                            }
                        }
                    } else {
                        // At the carcass: devil first,
                        // hierarchy second, feeding
                        // third.
                        let pressure = self
                            .devil_pressure_at(quoll.target);
                        if pressure
                            >= quoll_yield_threshold(quoll.rank)
                        {
                            self.devil_yields = self
                                .devil_yields
                                .saturating_add(1);
                            {
                                let q = &mut self.population[i];
                                q.yield_total = q
                                    .yield_total
                                    .saturating_add(1);
                                q.behavior =
                                    QuollBehavior::Resting;
                                q.bout_timer = 40;
                                // A yielded carcass means
                                // a new address tonight:
                                // force the hop by
                                // spending stamina down
                                // is wrong; instead mark
                                // belly full enough to
                                // choose the latrine.
                                q.belly = q.belly.max(7);
                            }
                            events.push(QuollEvent::DevilYield {
                                coat: quoll.coat,
                                pressure,
                            });
                        } else if self
                            .spacing_blocker(i, quoll.target)
                            .is_some()
                        {
                            let q = &mut self.population[i];
                            q.behavior = QuollBehavior::Waiting;
                            q.state_ticks = QUOLL_WAIT_TICKS;
                            self.waits =
                                self.waits.saturating_add(1);
                            events.push(QuollEvent::Waiting {
                                coat: quoll.coat,
                            });
                        } else if self.carrion_at(quoll.target)
                            >= QUOLL_CARRION_MIN
                        {
                            let mother =
                                self.pouch_mother(&quoll);
                            let q = &mut self.population[i];
                            q.behavior =
                                QuollBehavior::CarrionFeeding;
                            q.bout_ticks_left = if mother {
                                QUOLL_FEED_TICKS / 2
                            } else {
                                QUOLL_FEED_TICKS
                            };
                            events.push(
                                QuollEvent::CarrionStarted {
                                    coat: quoll.coat,
                                },
                            );
                        } else {
                            let q = &mut self.population[i];
                            q.behavior = QuollBehavior::Resting;
                            q.bout_timer = 30;
                        }
                    }
                },
                QuollBehavior::CarrionFeeding => {
                    self.feeding_ticks =
                        self.feeding_ticks.saturating_add(1);
                    self.hunting_ticks =
                        self.hunting_ticks.saturating_add(1);
                    let pressure =
                        self.devil_pressure_at(quoll.target);
                    if pressure
                        >= quoll_yield_threshold(quoll.rank)
                    {
                        // The devil arrived mid-bout.
                        self.devil_yields =
                            self.devil_yields.saturating_add(1);
                        let q = &mut self.population[i];
                        q.yield_total =
                            q.yield_total.saturating_add(1);
                        q.behavior = QuollBehavior::Resting;
                        q.bout_timer = 40;
                        q.belly = q.belly.max(7);
                        events.push(QuollEvent::DevilYield {
                            coat: quoll.coat,
                            pressure,
                        });
                    } else if quoll.bout_ticks_left > 0 {
                        self.population[i].bout_ticks_left -= 1;
                        if self.ticks.is_multiple_of(
                            QUOLL_BITE_STEP_TICKS,
                        ) {
                            let stock =
                                self.carrion_at(quoll.target);
                            if stock > 0 {
                                self.add_carrion(
                                    quoll.target,
                                    stock - 1,
                                );
                                let q = &mut self.population[i];
                                if q.belly >= QUOLL_BELLY_MAX
                                    && q.fat_reserve
                                        < QUOLL_FAT_MAX
                                {
                                    q.fat_reserve += 1;
                                    self.fat_stored = self
                                        .fat_stored
                                        .saturating_add(1);
                                } else {
                                    q.belly = (q.belly + 1)
                                        .min(QUOLL_BELLY_MAX);
                                }
                            }
                        }
                    } else {
                        self.carrion_bouts =
                            self.carrion_bouts.saturating_add(1);
                        let richness = quoll.bout_richness;
                        {
                            let q = &mut self.population[i];
                            q.carrion_total =
                                q.carrion_total.saturating_add(1);
                            q.behavior = QuollBehavior::Resting;
                            q.bout_timer = 60;
                        }
                        let points = self.witness_pay(
                            quoll.coat,
                            richness,
                            false,
                        );
                        if points > 0 {
                            events.push(
                                QuollEvent::BoutWitnessed {
                                    coat: quoll.coat,
                                    out_count: self.out_count,
                                    richness,
                                    points,
                                    total: self.witnessed_bouts,
                                },
                            );
                        } else {
                            events.push(QuollEvent::BoutDone {
                                coat: quoll.coat,
                                richness,
                            });
                        }
                    }
                },
                QuollBehavior::Waiting => {
                    self.waiting_ticks =
                        self.waiting_ticks.saturating_add(1);
                    if quoll.state_ticks > 0 {
                        self.population[i].state_ticks -= 1;
                    } else {
                        let q = &mut self.population[i];
                        q.behavior = QuollBehavior::Resting;
                        q.bout_timer = 10;
                    }
                },
                QuollBehavior::Pouch => {},
            }
        }
        if reemerged > 0 {
            events.push(QuollEvent::Reemerged {
                count: reemerged,
            });
        }

        // Head on devil scent.
        self.head_devil_scent = self.scent_at(head);
        let on_scent = self.head_devil_scent >= 5;
        if on_scent {
            self.head_scent_ticks =
                self.head_scent_ticks.saturating_add(1);
            if !self.was_on_scent {
                events.push(QuollEvent::DevilScentHit {
                    strength: self.head_devil_scent,
                });
            }
        }
        self.was_on_scent = on_scent;

        self.denning_ticks = self.denning_ticks.saturating_add(u32::try_from(self.population.iter().filter(|d| d.behavior == QuollBehavior::Denning).count()).unwrap_or(0));
        self.refresh_counts();
        // Latrine rendezvous: solitary hunters,
        // one noticeboard, breeding season or a
        // rich claim drawing them in.
        if self.out_count >= QUOLL_RENDEZVOUS_MIN
            && self.marking_count >= 1
            && self.cohesion >= 600
            && self.rendezvous_cooldown == 0
        {
            self.rendezvous = self.rendezvous.saturating_add(1);
            self.rendezvous_cooldown =
                QUOLL_RENDEZVOUS_COOLDOWN;
            events.push(QuollEvent::Rendezvous {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }
        events
    }

    /// Recompute every count, mean, and peak
    /// from the population and fields.
    #[expect(
        clippy::too_many_lines,
        reason = "ledger refresh, like neighbouring engines"
    )]
    fn refresh_counts(&mut self) {
        self.refresh_metrics();
        let count = |pred: &dyn Fn(&Quoll) -> bool| -> u32 {
            u32::try_from(
                self.population.iter().filter(|d| pred(d)).count(),
            )
            .unwrap_or(0)
        };
        self.joeys = count(&|d| d.stage == QuollStage::Joey);
        self.juveniles =
            count(&|d| d.stage == QuollStage::Juvenile);
        self.adults = count(&|d| d.stage == QuollStage::Adult);
        self.pouch_count = count(&|d| {
            d.behavior == QuollBehavior::Pouch
        });
        self.stalking_count = count(&|d| {
            d.behavior == QuollBehavior::Stalking
        });
        self.pouncing_count = count(&|d| {
            d.behavior == QuollBehavior::Pouncing
        });
        self.feeding_count = count(&|d| {
            d.behavior == QuollBehavior::CarrionFeeding
        });
        self.marking_count = count(&|d| {
            d.behavior == QuollBehavior::Marking
        });
        self.hopping_count = count(&|d| {
            d.behavior == QuollBehavior::DenHopping
        });
        self.waiting_count = count(&|d| {
            d.behavior == QuollBehavior::Waiting
        });
        self.denning_count = count(&|d| {
            d.behavior == QuollBehavior::Denning
        });
        self.fleeing_count = count(&|d| {
            d.behavior == QuollBehavior::Fleeing
        });
        self.shade_count = count(&|d| {
            d.behavior == QuollBehavior::ShadeResting
        });
        self.huddling_count = count(&|d| {
            d.behavior == QuollBehavior::Huddling
        });
        self.hunting_count = self.stalking_count
            + self.pouncing_count
            + self.feeding_count;
        self.out_count = u32::try_from(
            self.population
                .iter()
                .filter(|d| self.is_out(d))
                .count(),
        )
        .unwrap_or(0);
        let grown: Vec<&Quoll> = self
            .population
            .iter()
            .filter(|d| d.stage != QuollStage::Joey)
            .collect();
        let n = u32::try_from(grown.len()).unwrap_or(1).max(1);
        self.mean_belly =
            grown.iter().map(|d| u32::from(d.belly)).sum::<u32>()
                / n;
        self.mean_fat = grown
            .iter()
            .map(|d| u32::from(d.fat_reserve))
            .sum::<u32>()
            / n;
        self.mean_stamina =
            grown.iter().map(|d| d.stamina).sum::<u32>() / n;
        self.min_stamina =
            grown.iter().map(|d| d.stamina).min().unwrap_or(0);
        self.mean_dens_used = grown
            .iter()
            .map(|d| d.dens_used.count_ones())
            .sum::<u32>()
            * 10
            / n;
        let cells_over = |field: &[u8], min: u8| -> u32 {
            u32::try_from(
                field.iter().filter(|&&c| c >= min).count(),
            )
            .unwrap_or(0)
        };
        self.latrine_cells = cells_over(&self.latrines, 1);
        self.rich_prey = cells_over(&self.prey, QUOLL_PREY_RICH);
        self.prey_cells = cells_over(&self.prey, 1);
        self.rich_carrion =
            cells_over(&self.carrion, QUOLL_CARRION_RICH);
        self.carrion_cells = cells_over(&self.carrion, 1);
        self.home_dens = cells_over(&self.home_den, 1);
        self.den_cells = cells_over(&self.dens, 1);
        self.scent_cells =
            cells_over(&self.scent, QUOLL_SCENT_MIN);
        self.devil_cells =
            cells_over(&self.devil_pressure, QUOLL_SCENT_MIN);
        self.habitat_cells = cells_over(&self.habitat, 4);
        self.refresh_confidence();
        self.peak_stalking =
            self.peak_stalking.max(self.stalking_count);
        self.peak_marking =
            self.peak_marking.max(self.marking_count);
        self.peak_denning =
            self.peak_denning.max(self.denning_count);
        self.peak_fleeing =
            self.peak_fleeing.max(self.fleeing_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);
    }
}

impl QuollEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.huddling_count > 0
            && self.stalking_count == 0
            && self.feeding_count == 0
        {
            return "huddling in the dens against the frost";
        }
        if self.heat_shade {
            return "resting in den shade";
        }
        if self.fleeing_count > 0 {
            return "fleeing for the dens";
        }
        if self.watching && self.pouncing_count > 0 {
            return "pouncing under your witness";
        }
        if self.pouncing_count > 0 {
            return "pouncing on live prey";
        }
        if self.feeding_count > 0 && self.waiting_count > 0 {
            return "feeding at carrion, others waiting on the devil";
        }
        if self.feeding_count > 0 {
            return "feeding at carrion while it is safe";
        }
        if self.marking_count > 0 {
            return "marking the latrine, reading the neighbours";
        }
        if self.stalking_count > 0 {
            return "stalking a prey run";
        }
        if self.hopping_count > 0 {
            return "den-hopping to a new address";
        }
        if self.waiting_count > 0 {
            return "waiting at spacing for the devil to pass";
        }
        if self.activity < 300 {
            return "denned away the day, vanished";
        }
        if self.out_count >= QUOLL_RENDEZVOUS_MIN {
            return "hunters out over the claimed ground";
        }
        if self.out_count > 0 {
            return "stirring toward the night hunt";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: pouncing (`ϟ`)
    /// over feeding (`Ψ`) over marking (`♨`)
    /// over stalking (`➤`) over hopping (`⇥`)
    /// over waiting (`◎`) over fleeing (`»`)
    /// over shade (`☼`) over adult (`♞`) over
    /// young-at-foot (`♙`) over joey (`▪`) over
    /// claimed latrine (`✦`) over latrine
    /// (`✧`) over rich prey (`✚`) over prey
    /// sign (`≋`) over carrion (`☠`) over home
    /// den (`⌘`) over open den (`⌂`) over devil
    /// scent (`∿`). The denning and huddling
    /// are not drawn.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(d) = self.at(point) {
            return Some(match d.behavior {
                QuollBehavior::Pouncing => 'ϟ',
                QuollBehavior::CarrionFeeding => 'Ψ',
                QuollBehavior::Marking => '♨',
                QuollBehavior::Stalking => '➤',
                QuollBehavior::DenHopping => '⇥',
                QuollBehavior::Waiting => '◎',
                QuollBehavior::Fleeing => '»',
                QuollBehavior::ShadeResting => '☼',
                _ => match d.stage {
                    QuollStage::Adult => '♞',
                    QuollStage::Juvenile => '♙',
                    QuollStage::Joey => '▪',
                },
            });
        }
        let claim = self.latrine_at(point);
        if claim >= QUOLL_CLAIM_AT {
            return Some('✦');
        }
        if claim >= 1 {
            return Some('✧');
        }
        if self.prey_at(point) >= QUOLL_PREY_RICH {
            return Some('✚');
        }
        if self.prey_at(point) >= QUOLL_PREY_MIN {
            return Some('≋');
        }
        if self.carrion_at(point) >= QUOLL_CARRION_MIN {
            return Some('☠');
        }
        if self.is_home_den(point)
            && self.den_at(point) >= QUOLL_DEN_OPEN
        {
            return Some('⌘');
        }
        if self.den_at(point) >= QUOLL_DEN_OPEN {
            return Some('⌂');
        }
        if self.scent_at(point) >= QUOLL_SCENT_MIN + 2 {
            return Some('∿');
        }
        None
    }

    /// The colour a quoll actually shows: spots
    /// flare mid-pounce and at the latrine,
    /// paler in den shade.
    const fn shown_color(quoll: &Quoll) -> (u8, u8, u8) {
        let (r, g, b) = quoll.coat.color();
        match quoll.behavior {
            QuollBehavior::Pouncing
            | QuollBehavior::Stalking
            | QuollBehavior::Marking => (
                r.saturating_add(40),
                g.saturating_add(30),
                b.saturating_add(20),
            ),
            QuollBehavior::CarrionFeeding => (
                r.saturating_add(30),
                g.saturating_add(22),
                b.saturating_add(28),
            ),
            QuollBehavior::ShadeResting => (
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
        if self.latrine_at(point) >= 1 {
            return Some((216, 184, 96));
        }
        if self.prey_at(point) >= QUOLL_PREY_MIN {
            return Some((140, 190, 110));
        }
        if self.carrion_at(point) >= QUOLL_CARRION_MIN {
            return Some((196, 120, 92));
        }
        if self.den_at(point) >= QUOLL_DEN_OPEN {
            return Some(if self.is_home_den(point) {
                (150, 112, 70)
            } else {
                (122, 94, 62)
            });
        }
        if self.scent_at(point) >= QUOLL_SCENT_MIN + 2 {
            return Some((188, 150, 104));
        }
        None
    }

    /// Web/screenshot wash: shown colour over a
    /// quoll (deepest mid-pounce), gold over
    /// claimed latrines, green over prey sign,
    /// rust over carrion (deeper as devil
    /// pressure rises), earth over dens, a
    /// faint trail over scent. Same model both
    /// renderers; the denning wash nothing —
    /// vanished.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(d) = self.at(point) {
            if matches!(
                d.behavior,
                QuollBehavior::Pouncing
                    | QuollBehavior::Stalking
                    | QuollBehavior::Marking
                    | QuollBehavior::CarrionFeeding
            ) {
                return Some((Self::shown_color(&d), 0.55));
            }
            let alpha = match d.stage {
                QuollStage::Adult => 0.42,
                QuollStage::Juvenile => 0.32,
                QuollStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&d), alpha));
        }
        let claim = self.latrine_at(point);
        if claim >= 1 {
            return Some((
                (216, 184, 96),
                f32::from(claim).mul_add(0.04, 0.04),
            ));
        }
        let sign = self.prey_at(point);
        if sign >= QUOLL_PREY_MIN {
            return Some((
                (140, 190, 110),
                f32::from(sign).mul_add(0.035, 0.04),
            ));
        }
        let stock = self.carrion_at(point);
        if stock >= QUOLL_CARRION_MIN {
            let pressure = self.devil_pressure_at(point);
            return Some((
                (196, 120, 92),
                f32::from(stock + pressure).mul_add(0.03, 0.04),
            ));
        }
        let den = self.den_at(point);
        if den >= 3 {
            let color = if self.is_home_den(point) {
                (150, 112, 70)
            } else {
                (122, 94, 62)
            };
            return Some((
                color,
                f32::from(den).mul_add(0.03, 0.04),
            ));
        }
        let scent = self.scent_at(point);
        if scent >= QUOLL_SCENT_MIN {
            return Some((
                (188, 150, 104),
                f32::from(scent).mul_add(0.02, 0.02),
            ));
        }
        None
    }

    /// Food-web coupling: prey engines report
    /// how many of their animals are actually
    /// out tonight. Abundant prey (eight or
    /// more out) hurries every waiting hunter's
    /// next bout; the pounce itself reads
    /// `prey_abundance` for its bonus. Scarce
    /// prey leaves the hunters to carrion and
    /// patience.
    pub fn apply_prey_abundance(&mut self, prey_out: u32) {
        self.prey_abundance = prey_out;
        if prey_out >= 8 {
            for q in &mut self.population {
                if q.stage == QuollStage::Adult
                    && q.bout_timer > 30
                {
                    q.bout_timer = 30;
                }
            }
        }
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "quoll {} · {} adult · {} out · {} stalking · {} pouncing · {} feeding · {} marking · {} den-hopping · {} waiting · {} denning · {} fleeing · {} shade-resting · {} young-at-foot · {} joey ({} in pouch) · {} claimed latrine(s) ({} site(s)) · {} rich prey run(s) ({} site(s)) · {} rich carrion ({} site(s), devil {} cell(s)) · {} open den(s) ({} home, {}.{} dens used) · scent {} cell(s) · stamina {} (rest {}/100t) · fat {} · confidence {} · cohesion {} · prey {} out [F26]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.stalking_count,
            self.pouncing_count,
            self.feeding_count,
            self.marking_count,
            self.hopping_count,
            self.waiting_count,
            self.denning_count,
            self.fleeing_count,
            self.shade_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.claimed_latrines,
            self.latrine_cells,
            self.rich_prey,
            self.prey_cells,
            self.rich_carrion,
            self.carrion_cells,
            self.devil_cells,
            self.open_dens,
            self.home_dens,
            self.mean_dens_used / 10,
            self.mean_dens_used % 10,
            self.scent_cells,
            self.mean_stamina,
            self.rest_rate,
            self.mean_fat,
            self.confidence,
            self.cohesion,
            self.prey_abundance,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts >= 2 && self.rendezvous >= 1 {
            "Latrine Keeper"
        } else if self.witnessed_bouts >= 1 {
            "Pounce Witness"
        } else if self.witnessed_emergences >= 1
            || self.kills >= 3
        {
            "Spot Watcher"
        } else if self.rendezvous >= 1 || self.den_hops >= 5 {
            "Den Hopper"
        } else if self.matured >= 1 || self.births >= 1 {
            "Spot Spotter"
        } else {
            "Den Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "quoll: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} rendezvous, {} prey run(s) found, {} carrion found, {} den-hop(s), {} marking bout(s), {} stalk(s), {} pounce(s) ({} kill(s), {} miss(es)), {} carrion bout(s), {} witnessed bout(s) (+{} pts), {} devil yield(s), {} wait(s), {} den rest(s), {} alarm(s) ({} flight(s), {} re-emerge(s)), {} hunting tick(s), {} stalking tick(s), {} feeding tick(s), {} marking tick(s), {} hopping tick(s), {} waiting tick(s), {} denning tick(s), {} pouch tick(s), {} shade session(s), {} huddle session(s), {} scent tick(s) under head, peak {} adult / {} out / {} stalking / {} marking / {} denning / {} fleeing, peak cohesion {}, peak confidence {}, stamina {}, fat {} stored / {} burned, {} joey hide(s) — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.rendezvous,
            self.prey_found,
            self.carrion_found,
            self.den_hops,
            self.marking_bouts,
            self.stalks,
            self.pounces,
            self.kills,
            self.misses,
            self.carrion_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.devil_yields,
            self.waits,
            self.den_rests,
            self.alarms,
            self.flights,
            self.reemergences,
            self.hunting_ticks,
            self.stalking_ticks,
            self.feeding_ticks,
            self.marking_ticks,
            self.hopping_ticks,
            self.waiting_ticks,
            self.denning_ticks,
            self.pouch_ticks,
            self.shade_sessions,
            self.huddle_sessions,
            self.head_scent_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_stalking,
            self.peak_marking,
            self.peak_denning,
            self.peak_fleeing,
            self.peak_cohesion,
            self.peak_confidence,
            self.mean_stamina,
            self.fat_stored,
            self.fat_burned,
            self.joey_hides,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// quoll fields if they are stale.
    pub fn ensure_quoll(&mut self) {
        self.ensure_numbat();
        self.quoll
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the quoll marks (`F26`; every
    /// letter, symbol, and F1–F25 are taken),
    /// with audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_quoll_view(&mut self) -> bool {
        self.ensure_quoll();
        let view = self.quoll.toggle_view();
        self.emit_audio(AudioEvent::Quoll {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Quoll,
            if view {
                format!(
                    "Quoll view on: {}, {} adult(s) ({} out, {} stalking, {} pouncing, {} feeding, {} marking, {} den-hopping, {} waiting, {} denning, {} fleeing, {} shade-resting), {} young-at-foot, {} joey(s) ({} in pouch), {} claimed latrine(s), {} rich prey run(s), {} rich carrion, {} open den(s) ({} home), stamina {}, confidence {}, cohesion {}; witness a pounce from three to seven cells off and it pays, crowding the hunters flees everyone into the dens and pays nothing",
                    self.quoll.display_state(),
                    self.quoll.adults,
                    self.quoll.out_count,
                    self.quoll.stalking_count,
                    self.quoll.pouncing_count,
                    self.quoll.feeding_count,
                    self.quoll.marking_count,
                    self.quoll.hopping_count,
                    self.quoll.waiting_count,
                    self.quoll.denning_count,
                    self.quoll.fleeing_count,
                    self.quoll.shade_count,
                    self.quoll.juveniles,
                    self.quoll.joeys,
                    self.quoll.pouch_count,
                    self.quoll.claimed_latrines,
                    self.quoll.rich_prey,
                    self.quoll.rich_carrion,
                    self.quoll.open_dens,
                    self.quoll.home_dens,
                    self.quoll.mean_stamina,
                    self.quoll.confidence,
                    self.quoll.cohesion,
                )
            } else {
                "Quoll view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Quoll: hunter marks {} (F26 toggles; the spotted hunters den-hop between hollow logs, claim the latrines, stalk live prey or take carrion until devil scent rises over it — witness the pounce from three to seven cells off, never crowd the hunters).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Quoll tick (see `quoll.rs`): the spotted
    /// hunters over the final flora and water.
    /// Runs after numbat, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every quoll event narrated"
    )]
    pub fn update_quoll(&mut self) {
        if self.state != GameState::Playing
            || !QuollEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_quoll();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = QuollFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.quoll.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        for event in events {
            match event {
                QuollEvent::Matured {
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
                            format!("quoll +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the night",
                                coat.name()
                            )
                        },
                    );
                },
                QuollEvent::Emerged {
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
                            format!("quoll EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        if witnessed {
                            format!(
                                "A {} joey left the pouch and came to foot under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey left the pouch to shadow its mother",
                                coat.name()
                            )
                        },
                    );
                },
                QuollEvent::Rendezvous {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "quoll RENDEZVOUS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "{out_count} quolls rendezvoused at the latrine, cohesion {cohesion}"
                        ),
                    );
                },
                QuollEvent::PreyFound { sign } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 4,
                        detail: sign.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "Fresh prey sign of strength {sign} crosses the territory; something small is running tonight"
                        ),
                    );
                },
                QuollEvent::CarrionFound { stock } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 4,
                        detail: stock.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "Carrion of stock {stock} lies somewhere in the territory; the devil will smell it too"
                        ),
                    );
                },
                QuollEvent::DenHopStarted { coat } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 5,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} set off for a different den; no fixed address",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::DenHopDone { coat, dens_used } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 5,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} settled into a new den, {dens_used} den(s) in its address book now",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::MarkingStarted { coat } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 0,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} went to the latrine to read the neighbours and lay its claim",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::Marked { coat, claim } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 0,
                        detail: claim.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} marked the latrine; claim strength {claim} on the noticeboard",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::StalkStarted { coat } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 4,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} dropped low and began its stalk; witness the pounce from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::Kill {
                    coat,
                    witnessed,
                    richness,
                    points,
                    total,
                } => {
                    if points > 0 {
                        self.score =
                            self.score.saturating_add(points);
                        self.director
                            .award(ScoreSource::Pickup, points);
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            format!("quoll KILL +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        if witnessed {
                            format!(
                                "You witnessed the {} pounce and kill on a run of richness {richness}, +{points} points ({total} witnessed bout(s) this run)",
                                coat.name()
                            )
                        } else {
                            format!(
                                "The {} pounced and killed somewhere in the dark",
                                coat.name()
                            )
                        },
                    );
                },
                QuollEvent::PounceMissed { coat } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 2,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} pounced and missed; the prey run scattered",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::CarrionStarted { coat } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 4,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} settled at the carrion while the devil still lets it",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::BoutWitnessed {
                    coat,
                    out_count,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("quoll BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "You witnessed the {} finish a bout of richness {richness} and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::BoutDone { coat, richness } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 4,
                        detail: coat.chuff_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} finished feeding on carrion of richness {richness}; the latrine is next",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::DevilYield { coat, pressure } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 2,
                        detail: pressure.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "Devil pressure {pressure} took the carcass; the {} yielded and left it to the bigger hunter",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::Waiting { coat } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 0,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "The {} waited at spacing; the hierarchy feeds first",
                            coat.name()
                        ),
                    );
                },
                QuollEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "quoll FLIGHT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "{count} quoll(s) fled for the dens and vanished inside; crowding pays nothing — witness the pounce from three to seven cells off"
                        ),
                    );
                },
                QuollEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "{count} quoll(s) re-emerged and resumed the night"
                        ),
                    );
                },
                QuollEvent::DevilScentHit { strength } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        "You crossed strong scent; a claimed latrine or a devil-watched carcass lies upwind"
                            .to_string(),
                    );
                },
                QuollEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "{count} quoll(s) settled into den shade against the heat"
                        ),
                    );
                },
                QuollEvent::Huddling { count } => {
                    self.emit_audio(AudioEvent::Quoll {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Quoll,
                        format!(
                            "{count} quoll(s) huddling in the dens against the frost"
                        ),
                    );
                },
                QuollEvent::Born { .. } => {},
            }
        }
    }
}
