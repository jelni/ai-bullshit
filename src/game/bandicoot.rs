//! Bandicoot Engine: the conical pits finally
//! bloom, and the soil remembers.
//!
//! Playtest evidence (2027-01-01, headless):
//! the Australian set held a quoll den-hopping
//! and pit-digging pits by night, a predator
//! screeching over fungi, and a numbat
//! digging termites by day, but `bandicoot`
//! appeared nowhere as an engine — it existed
//! only as something a quoll might eat.
//! Nothing dug the little conical foraging
//! pits a bandicoot leaves by the hundred;
//! nothing carried leaf litter home in its
//! mouth and hind feet to build a ground
//! nest; no pit matured into a spore bloom
//! that enriched the soil and called the
//! grubs and fungi back.
//!
//! The Bandicoot Engine puts the digger in:
//!
//! * **A pit field that matures.** Full-bellied
//!   bandicoots dig conical pits (`◌` fresh,
//!   `❀` blooming) nose-first into soft
//!   ground. A pit's bloom strength rises
//!   with each digging bout, fades with time
//!   and twice as fast under predator
//!   pressure, and while it blooms it throws
//!   spores (`∿`) downwind, enriches the soil
//!   beneath it, and seeds neighbouring pits
//!   — ecosystem engineering: rich soil
//!   (`BANDICOOT_SOIL_RICH_AT`) regrows grub
//!   sign faster and coaxes fungi back, so
//!   last night's digging feeds tonight's
//!   foraging. Blooming pits are what
//!   confidence is made of, and in breeding
//!   season the pit field is where the
//!   solitary diggers rendezvous.
//! * **Leaf-litter nests.** Nests (`⌂`, `⌘` a
//!   home nest) stand spaced over broken
//!   cover; a tired bandicoot carries litter
//!   (`♧`) to a different nest than the one
//!   it slept in last, each trip costing
//!   stamina, thickening the nest it builds,
//!   and widening the nest book it can
//!   flee to. Days are spent nest-hidden and
//!   vanished from every renderer.
//! * **Grubs or fungi — and the predators
//!   vote.** Grub sign (`≈`, `✜` rich) promises
//!   a snuffle (`➢`) and a nose-dig (`⧫`):
//!   cover, stamina, and rank set the chance,
//!   a find fills the belly and banks surplus
//!   as fat, an empty dig scatters the patch.
//!   Fungi (`✾`) are certain and cheap — until
//!   fox/quoll/devil pressure builds over the
//!   patch as it ripens through the night,
//!   and then the bandicoot waits at spacing
//!   (`◎`) behind a dominant or yields the
//!   patch to the bigger digger outright and
//!   goes to dig pits instead. Bold,
//!   well-rested bandicoots dig for grubs;
//!   tired ones and pouch mothers take the
//!   fungi while it is safe, and mothers feed
//!   in half-length bouts because the pouch
//!   young drain the belly every tick.
//! * **Explosive breeding, short lives.** The
//!   pouch stint is the shortest of any
//!   marsupial here and litters come in
//!   threes: young emerge at foot inheriting
//!   barred coat and rank, mature fast, and
//!   depart young — the population turns over
//!   while the pit field it dug persists.
//! * **Witness the dig.** Watch a grub find
//!   (or a fungi bout, or a pit bout in
//!   season) finish from three to seven cells
//!   off, not sprinting, and it pays, scaled
//!   by those out, snuffling, pit-digging and
//!   waiting, blooming pits, pouch young, and
//!   a night bonus — confidence-gated (≥200),
//!   one paid witnessing per 900 ticks.
//!   Sprint within five cells or crowd within
//!   two and every bandicoot flees (`»`) for
//!   its nearest nest and vanishes inside,
//!   pouch young hiding with their mothers;
//!   crowding pays nothing, ever. Five barred
//!   coats, plain brown to pale-barred; ranks
//!   run Pit Stranger to Soil Keeper. `F27`
//!   toggles the pits (every letter, symbol,
//!   and F1–F26 are taken).
//!
//! Pure arithmetic over water depth, moisture,
//! flora density, flame, sun phase, and front:
//! the same night always raises the same
//! diggers, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most bandicoots (all stages) alive.
pub const BANDICOOT_POPULATION_CAP: usize = 32;
/// Most adults kept before the lowest ranks
/// disperse to find nests of their own.
pub const BANDICOOT_ADULT_CAP: usize = 14;
/// Ticks a joey rides in the pouch.
pub const BANDICOOT_JOEY_TICKS: u32 = 700;
/// Ticks young-at-foot before maturing.
pub const BANDICOOT_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const BANDICOOT_ADULT_TICKS: u32 = 4_200;
/// Ticks between movement steps while
/// snuffling, litter-carrying, or fleeing.
pub const BANDICOOT_STEP_TICKS: u64 = 6;
/// Ticks in one fungi feeding bout.
pub const BANDICOOT_FEED_TICKS: u32 = 56;
/// Ticks between bites inside a bout.
pub const BANDICOOT_BITE_STEP_TICKS: u64 = 4;
/// Ticks spent snuffling before the dig.
pub const BANDICOOT_SNUFFLE_TICKS: u32 = 36;
/// Ticks in one pit pit-digging bout.
pub const BANDICOOT_PIT_TICKS: u32 = 40;
/// Ticks a subordinate waits at a fungi patch
/// whose predator pressure is too high, or at
/// spacing behind a feeding dominant.
pub const BANDICOOT_WAIT_TICKS: u32 = 64;
/// Ticks nest-hidden before stirring again.
pub const BANDICOOT_NEST_TICKS: u32 = 150;
/// Ticks a fleeing bandicoot stays vanished in
/// its nest after an alarm.
pub const BANDICOOT_FLEE_TICKS: u32 = 110;
/// Ticks the witness window stays warm.
pub const BANDICOOT_WITNESS_TICKS: u32 = 20;
/// Out together at a pit rendezvous.
pub const BANDICOOT_RENDEZVOUS_MIN: u32 = 4;
/// Ticks between rendezvous announcements.
pub const BANDICOOT_RENDEZVOUS_COOLDOWN: u32 = 900;
/// Ticks between alarm scatters.
pub const BANDICOOT_ALARM_COOLDOWN: u32 = 320;
/// Scent strength that reads as a plume.
pub const BANDICOOT_SPORE_MIN: u8 = 3;
/// Field strength ceiling.
pub const BANDICOOT_MAX: u8 = 9;
/// Grub sign worth snuffling.
pub const BANDICOOT_GRUB_MIN: u8 = 2;
/// Grub sign that counts as a rich run.
pub const BANDICOOT_GRUB_RICH: u8 = 5;
/// Fungi stock worth travelling for.
pub const BANDICOOT_FUNGI_MIN: u8 = 2;
/// Fungi stock that counts as rich.
pub const BANDICOOT_FUNGI_RICH: u8 = 5;
/// Predator pressure at which an average bandicoot
/// yields a fungi patch (rank shifts it).
pub const BANDICOOT_PREDATOR_YIELD_AT: u8 = 6;
/// Most grub patchs standing at once.
pub const BANDICOOT_GRUB_CAP: u32 = 10;
/// Most fungi sites standing at once.
pub const BANDICOOT_FUNGI_CAP: u32 = 6;
/// Most pits standing at once.
pub const BANDICOOT_PIT_CAP: u32 = 12;
/// Most home nests seeded.
pub const BANDICOOT_HOME_NEST_CAP: u32 = 4;
/// Nest strength that counts as open.
pub const BANDICOOT_NEST_OPEN: u8 = 5;
/// Pit bloom that counts as bloomed.
pub const BANDICOOT_BLOOM_AT: u8 = 5;
/// Base points for a witnessed dig.
pub const BANDICOOT_BOUT_POINTS: u32 = 16;
/// Anti-farm gate: one paid witnessing per
/// this many ticks.
pub const BANDICOOT_PAID_COOLDOWN: u32 = 900;
/// Frost recovery: ticks of nest-huddling
/// owed after a frost front clears.
pub const BANDICOOT_FROST_RECOVERY: u32 = 540;
/// Breeding season cycle length; one window
/// in four is pouch season.
pub const BANDICOOT_BREEDING_TICKS: u64 = 1_200;
/// Belly ceiling.
pub const BANDICOOT_BELLY_MAX: u8 = 9;
/// Confidence needed before witnessing pays.
pub const BANDICOOT_CONFIDENCE_MIN: u32 = 200;
/// Stamina ceiling.
pub const BANDICOOT_STAMINA_MAX: u32 = 100;
/// Stamina a dig costs, hit or miss.
pub const BANDICOOT_DIG_COST: u32 = 18;
/// Stamina below which no dig is risked.
pub const BANDICOOT_DIG_MIN: u32 = 24;
/// Stamina a litter trip costs per cell crossed.
pub const BANDICOOT_LITTER_COST: u32 = 2;
/// Fat reserve ceiling.
pub const BANDICOOT_FAT_MAX: u8 = 9;
/// Ticks between fresh grub patchs appearing.
pub const BANDICOOT_GRUB_EVERY: u64 = 800;
/// Ticks between fresh fungi appearing.
pub const BANDICOOT_FUNGI_EVERY: u64 = 1_100;
/// Ticks between predator-pressure updates.
pub const BANDICOOT_PRESSURE_EVERY: u64 = 40;
/// Ticks between bloom-fade steps.
pub const BANDICOOT_PIT_FADE_EVERY: u64 = 160;
/// Ticks between grubs/fungi regrowth.
pub const BANDICOOT_REGROW_EVERY: u64 = 260;
/// Soil richness that counts as rich: rich
/// soil regrows grub sign faster and coaxes
/// fungi back.
pub const BANDICOOT_SOIL_RICH_AT: u8 = 5;
/// Ticks between pit-maturation steps: a
/// blooming pit enriches its soil and seeds
/// its neighbours with spores.
pub const BANDICOOT_SOIL_EVERY: u64 = 200;
/// Young in one explosive-breeding litter.
pub const BANDICOOT_LITTER_SIZE: u32 = 3;

/// Spot pattern: fawn through to the famous
/// white-barred black of the eastern bandicoot.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BandicootCoat {
    #[default]
    PlainBrown,
    BarredRump,
    GoldenBarred,
    RufousBarred,
    PaleBarred,
}

impl BandicootCoat {
    pub const ALL: [Self; 5] = [
        Self::PlainBrown,
        Self::BarredRump,
        Self::GoldenBarred,
        Self::RufousBarred,
        Self::PaleBarred,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::PlainBrown => "plain brown bandicoot",
            Self::BarredRump => "brown bandicoot with a barred rump",
            Self::GoldenBarred => "golden bandicoot with dark bars",
            Self::RufousBarred => "rufous bandicoot with pale bars",
            Self::PaleBarred => {
                "pale bandicoot with bold bars"
            },
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::PlainBrown => (196, 158, 104),
            Self::BarredRump => (172, 106, 66),
            Self::GoldenBarred => (150, 148, 146),
            Self::RufousBarred => (96, 84, 78),
            Self::PaleBarred => (238, 236, 228),
        }
    }

    /// Snuffle pitch as a MIDI-ish note: the
    /// boldest bars call highest.
    #[must_use]
    pub const fn snuffle_note(self) -> u8 {
        match self {
            Self::PlainBrown => 66,
            Self::BarredRump => 69,
            Self::GoldenBarred => 72,
            Self::RufousBarred => 63,
            Self::PaleBarred => 77,
        }
    }

    /// Points one witnessed dig by this coat
    /// earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::PlainBrown => 8,
            Self::BarredRump => 11,
            Self::GoldenBarred => 13,
            Self::RufousBarred => 16,
            Self::PaleBarred => 28,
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
            0 => Self::PaleBarred,
            1..=3 => Self::RufousBarred,
            4..=7 => Self::GoldenBarred,
            8..=12 => Self::BarredRump,
            _ => Self::PlainBrown,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BandicootStage {
    /// In the pouch.
    #[default]
    Joey,
    /// Young at foot, shadowing mother.
    Juvenile,
    Adult,
}

impl BandicootStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "pouch joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "bandicoot",
        }
    }
}

/// What one bandicoot is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BandicootBehavior {
    #[default]
    Resting,
    /// Travelling to a different nest than the
    /// one it slept in last: the trip.
    LitterCarrying,
    /// At a pit, laying bloom down and
    /// reading who else has been.
    PitDigging,
    /// Low and slow toward a grub patch.
    Snuffling,
    /// The leap itself, and the find or miss.
    Digging,
    /// Feeding at fungi while it is safe.
    FungiFeeding,
    /// Waiting at spacing: a dominant feeds,
    /// or predator pressure is too high to risk.
    Waiting,
    /// Alarmed: fleeing for the nearest nest.
    Fleeing,
    /// Day-nest-hidden: asleep, vanished.
    NestHidden,
    /// Heatwave nest-shade rest.
    ShadeResting,
    /// Frost huddle inside the nest.
    Huddling,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bandicoot {
    pub pos: Point,
    pub coat: BandicootCoat,
    pub stage: BandicootStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// females carry the pouch young.
    pub male: bool,
    /// Pit field rank, higher feeds first and
    /// stands its ground against predator scent
    /// longer; joeys inherit their mother's.
    pub rank: u8,
    /// Body size: the tie-break after rank.
    pub size: u8,
    pub behavior: BandicootBehavior,
    /// Belly load: finds and fungi fill it,
    /// the pouch, nest-hidden, and the hours drain
    /// it.
    pub belly: u8,
    /// Stamina: digs and litter trips spend it,
    /// nest rest restores it. Too tired to
    /// dig below the minimum.
    pub stamina: u32,
    /// Site this bandicoot is travelling to or
    /// working at (grub patch, fungi, pit,
    /// or nest).
    pub target: Point,
    /// Whether `target` is a grub patch (true)
    /// or fungi (false) while foraging.
    pub target_is_grubs: bool,
    /// Ticks left in the current bout (snuffle,
    /// feed, or mark, by behaviour).
    pub bout_ticks_left: u32,
    /// Stock at the site when the bout began:
    /// its richness, for the payoff.
    pub bout_richness: u8,
    /// Ticks until this bandicoot next forages.
    pub bout_timer: u32,
    /// Ticks left waiting / nest-hidden / fleeing,
    /// by state.
    pub state_ticks: u32,
    /// `NestHidden` because of an alarm flight (not
    /// the day): stays vanished until the hide
    /// runs out.
    pub hiding: bool,
    /// Lifetime litter trips completed.
    pub litter_total: u32,
    /// Bitmask of nest indices ever slept in:
    /// the width of this bandicoot's nest book.
    pub nests_used: u16,
    /// Lifetime digs attempted.
    pub dig_total: u32,
    /// Lifetime finds.
    pub find_total: u32,
    /// Lifetime fungi bouts finished.
    pub fungi_total: u32,
    /// Lifetime pit-digging bouts finished.
    pub pit_total: u32,
    /// Lifetime yields to predator pressure.
    pub yield_total: u32,
    /// Lifetime nest rests.
    pub rest_total: u32,
    /// The nest this bandicoot last slept in:
    /// tonight's trip starts from here.
    pub nest: Point,
    /// Index of that nest in the nest list.
    pub nest_index: u8,
    /// Fat reserve: surplus finds banked,
    /// burned riding out a low belly.
    pub fat_reserve: u8,
}

impl Default for Bandicoot {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: BandicootCoat::default(),
            stage: BandicootStage::default(),
            age: 0,
            male: false,
            rank: 5,
            size: 5,
            behavior: BandicootBehavior::default(),
            belly: 5,
            stamina: 70,
            target: Point::default(),
            target_is_grubs: true,
            bout_ticks_left: 0,
            bout_richness: 0,
            bout_timer: 100,
            state_ticks: 0,
            hiding: false,
            litter_total: 0,
            nests_used: 0,
            dig_total: 0,
            find_total: 0,
            fungi_total: 0,
            pit_total: 0,
            yield_total: 0,
            rest_total: 0,
            nest: Point::default(),
            nest_index: 0,
            fat_reserve: 3,
        }
    }
}

/// Landscape snapshots one bandicoot tick reads.
#[derive(Clone, Copy)]
pub struct BandicootFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl BandicootFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Den-ground strength of one cell.
///
/// Broken cover near moisture is bandicoot
/// country: nests in logs and rock, grubs in
/// the undergrowth, pits where trails
/// cross. Standing water floods a nest and
/// flame is nothing to a bandicoot.
#[must_use]
pub fn bandicoot_habitat_strength(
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
    u8::try_from(score.clamp(0, i32::from(BANDICOOT_MAX)))
        .unwrap_or(BANDICOOT_MAX)
}

/// How readily the diggers are out, permille.
///
/// Bandicoots are nocturnal: night is the peak,
/// dusk the first shoulder, dawn the last,
/// the day spent nest-hidden and vanished.
/// Heatwave keeps them nest-hidden into the dusk;
/// frost sends them huddling instead.
#[must_use]
pub const fn bandicoot_activity_permille(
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

/// How strongly one grub patch calls.
///
/// Sign first, distance second: a rich run
/// further off out-calls thin sign underfoot,
/// which is why a bandicoot crosses its whole
/// pit field in a night.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "sign is a u8 and dist is clamped"
)]
pub const fn bandicoot_grub_call(sign: u8, dist: u32) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (sign as i32) * 11 - (clamped as i32) * 2
}

/// How strongly one fungi patch calls, net of the
/// predator.
///
/// Stock pulls, predator pressure pushes back
/// harder than stock pulls, distance last: a
/// rich fungi patch under a predator's nose is worth
/// less than a lean one nobody else wants.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "stock and pressure are u8s and dist is clamped"
)]
pub const fn bandicoot_fungi_call(
    stock: u8,
    predator_pressure: u8,
    dist: u32,
) -> i32 {
    let clamped = if dist > 1_000_000 { 1_000_000 } else { dist };
    (stock as i32) * 9 - (predator_pressure as i32) * 13
        - (clamped as i32) * 2
}

/// Predator pressure a fungi patch tends toward
/// under this sky, 0..=9.
///
/// The predator works the night shift too, and
/// a ripening fungi patch draws it harder the
/// longer it stands: pressure rises with
/// stock and with the dark, and falls away
/// by day when both diggers nest.
#[must_use]
pub const fn bandicoot_predator_target(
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
    if value > BANDICOOT_MAX { BANDICOOT_MAX } else { value }
}

/// Dig success chance, permille.
///
/// Cover helps the snuffle, stamina carries the
/// leap, rank is experience; thin sign means
/// the grubs is already gone. A pouch mother
/// digs worse and knows it, which is why
/// she prefers fungi.
#[must_use]
pub fn bandicoot_dig_chance(
    sign: u8,
    cover: u8,
    stamina: u32,
    rank: u8,
    pouch_mother: bool,
) -> u32 {
    let mut chance = 200
        + u32::from(sign) * 30
        + u32::from(cover) * 18
        + stamina.min(BANDICOOT_STAMINA_MAX)
        + u32::from(rank) * 12;
    if pouch_mother {
        chance = chance.saturating_sub(150);
    }
    chance.min(940)
}

/// Whether this bandicoot should forage live grubs
/// rather than take fungi.
///
/// Bold and rested forages live; tired, low-rank,
/// or carrying pouch young takes the certain
/// meal while the predators lets it.
#[must_use]
pub const fn bandicoot_prefers_grubs(
    stamina: u32,
    rank: u8,
    pouch_mother: bool,
    fungi_pressure: u8,
) -> bool {
    if stamina < BANDICOOT_DIG_MIN {
        return false;
    }
    if pouch_mother && fungi_pressure < BANDICOOT_PREDATOR_YIELD_AT {
        return false;
    }
    stamina >= 45 && rank >= 4
        || fungi_pressure >= BANDICOOT_PREDATOR_YIELD_AT
}

/// Predator pressure at which this rank yields
/// a fungi patch: dominants stand longer.
#[must_use]
pub fn bandicoot_yield_threshold(rank: u8) -> u8 {
    (BANDICOOT_PREDATOR_YIELD_AT + rank / 3).min(BANDICOOT_MAX)
}

/// Whether the head provokes the flight.
///
/// Sprinting past within five cells or
/// creeping within two reads as a threat:
/// every bandicoot flees for its nearest nest and
/// waits it out. A quiet player three to
/// seven cells from the centroid, not
/// sprinting, is tolerated and can witness
/// the forage.
#[must_use]
pub const fn bandicoot_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Stamina recovered per hundred ticks of
/// nest rest.
#[must_use]
pub const fn bandicoot_rest_rate() -> u32 {
    60
}

/// Something the bandicoot engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BandicootEvent {
    /// A joey arrived in a pouch.
    Born { coat: BandicootCoat },
    /// A young-at-foot matured.
    Matured {
        coat: BandicootCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey left the pouch to foot.
    Emerged {
        coat: BandicootCoat,
        witnessed: bool,
        points: u32,
    },
    /// Diggers rendezvoused at a pit.
    Rendezvous { out_count: u32, cohesion: u32 },
    /// A fresh grub patch appeared.
    GrubPatchFound { sign: u8 },
    /// Fresh fungi appeared.
    FungiFound { stock: u8 },
    /// A bandicoot set off for a different nest.
    LitterTripStarted { coat: BandicootCoat },
    /// A bandicoot arrived at its new nest.
    NestBuilt { coat: BandicootCoat, nests_used: u32 },
    /// A pit-digging bout began at a pit.
    PitDiggingStarted { coat: BandicootCoat },
    /// A pit-digging bout finished; bloom laid.
    PitDug { coat: BandicootCoat, bloom: u8 },
    /// A snuffle began toward a grub patch.
    SnuffleStarted { coat: BandicootCoat },
    /// The dig finded.
    GrubFound {
        coat: BandicootCoat,
        witnessed: bool,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// The dig missed; the run scattered.
    EmptyDig { coat: BandicootCoat },
    /// Settled at fungi and began feeding.
    FungiStarted { coat: BandicootCoat },
    /// A witnessed fungi/pit-digging bout paid.
    BoutWitnessed {
        coat: BandicootCoat,
        out_count: u32,
        richness: u8,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or unpaid.
    BoutDone { coat: BandicootCoat, richness: u8 },
    /// Predator pressure took the fungi patch; the
    /// bandicoot yielded and left.
    PredatorYield { coat: BandicootCoat, pressure: u8 },
    /// A subordinate waited at spacing.
    Waiting { coat: BandicootCoat },
    /// The alarm: everyone flees to nests.
    Alarm { count: u32 },
    /// Fled bandicoots re-emerged and resumed.
    Reemerged { count: u32 },
    /// Heat sent the diggers to nest shade.
    ShadeRest { count: u32 },
    /// Frost huddle took the diggers.
    Huddling { count: u32 },
    /// The head crossed strong predator scent.
    SporeDriftHit { strength: u8 },
}

/// The diggers' memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus shade/frost/spores latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BandicootEngine {
    /// Bandicoot pits visible (`F27` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Den-ground strength per cell.
    pub habitat: Vec<u8>,
    /// Nest strength per cell (0 = none).
    pub nests: Vec<u8>,
    /// Home-nest flag per cell.
    pub home_nest: Vec<u8>,
    /// Pit bloom strength per cell.
    pub pits: Vec<u8>,
    /// Live-grubs sign per cell.
    pub grubs: Vec<u8>,
    /// Fungi stock per cell.
    pub fungi: Vec<u8>,
    /// Predator pressure per cell, strongest over
    /// ripening fungi.
    pub predator_pressure: Vec<u8>,
    /// Spore strength per cell: pit bloom
    /// thrown downwind, predator scent wider.
    pub spores: Vec<u8>,
    /// Soil richness per cell, built by
    /// blooming pits and spent by regrowth.
    pub soil: Vec<u8>,
    pub population: Vec<Bandicoot>,
    pub generated: bool,
    pub head: Point,
    pub phase: SunPhase,
    pub activity: u32,
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    pub out_count: u32,
    pub foraging_count: u32,
    pub snuffling_count: u32,
    pub digging_count: u32,
    pub feeding_count: u32,
    pub pit_digging_count: u32,
    pub carrying_count: u32,
    pub waiting_count: u32,
    pub nest_hidden_count: u32,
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
    pub head_spore_strength: u8,
    pub blooming_pits: u32,
    pub pit_cells: u32,
    pub rich_grubs: u32,
    pub grub_cells: u32,
    pub rich_fungi: u32,
    pub fungi_cells: u32,
    pub open_nests: u32,
    pub home_nests: u32,
    pub nest_cells: u32,
    pub spore_cells: u32,
    pub predator_cells: u32,
    /// Cells whose predator pressure was last
    /// raised by a real predator engine (quoll
    /// or devil actually out on the ground),
    /// not by abstract fungi ripening: the
    /// food-web coupling, visible in the HUD.
    pub predator_presence_cells: u32,
    /// Lifetime real-predator visits applied.
    pub predator_visits: u32,
    pub soil_cells: u32,
    pub rich_soil: u32,
    pub mean_soil: u32,
    pub habitat_cells: u32,
    pub mean_nests_used: u32,
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub rendezvous: u32,
    pub grub_patches_found: u32,
    pub fungi_found: u32,
    pub litter_trips: u32,
    pub pit_bouts: u32,
    pub snuffles: u32,
    pub digs: u32,
    pub finds: u32,
    pub empty_digs: u32,
    pub fungi_bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub predator_yields: u32,
    pub waits: u32,
    pub nest_rests: u32,
    pub alarms: u32,
    pub flights: u32,
    pub reemergences: u32,
    pub foraging_ticks: u32,
    pub snuffling_ticks: u32,
    pub feeding_ticks: u32,
    pub pit_digging_ticks: u32,
    pub carrying_ticks: u32,
    pub waiting_ticks: u32,
    pub nest_hidden_ticks: u32,
    pub pouch_ticks: u32,
    pub shade_sessions: u32,
    pub huddle_sessions: u32,
    pub head_spore_ticks: u32,
    pub peak_snuffling: u32,
    pub peak_pit_digging: u32,
    pub peak_nest_hidden: u32,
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
    pub soil_enrichments: u32,
    pub spore_seedings: u32,
    pub litter_layers: u32,
    rendezvous_cooldown: u32,
    alarm_cooldown: u32,
    paid_gate: u32,
    was_shade: bool,
    was_frost: bool,
    was_on_spores: bool,
}

impl Default for BandicootEngine {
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
            nests: Vec::new(),
            home_nest: Vec::new(),
            pits: Vec::new(),
            grubs: Vec::new(),
            fungi: Vec::new(),
            predator_pressure: Vec::new(),
            spores: Vec::new(),
            soil: Vec::new(),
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
            snuffling_count: 0,
            digging_count: 0,
            feeding_count: 0,
            pit_digging_count: 0,
            carrying_count: 0,
            waiting_count: 0,
            nest_hidden_count: 0,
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
            rest_rate: bandicoot_rest_rate(),
            witness_ticks: 0,
            frost_recovery: 0,
            watching: false,
            heat_shade: false,
            head_spore_strength: 0,
            blooming_pits: 0,
            pit_cells: 0,
            rich_grubs: 0,
            grub_cells: 0,
            rich_fungi: 0,
            fungi_cells: 0,
            open_nests: 0,
            home_nests: 0,
            nest_cells: 0,
            spore_cells: 0,
            predator_cells: 0,
            predator_presence_cells: 0,
            predator_visits: 0,
            soil_cells: 0,
            rich_soil: 0,
            mean_soil: 0,
            habitat_cells: 0,
            mean_nests_used: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            rendezvous: 0,
            grub_patches_found: 0,
            fungi_found: 0,
            litter_trips: 0,
            pit_bouts: 0,
            snuffles: 0,
            digs: 0,
            finds: 0,
            empty_digs: 0,
            fungi_bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            predator_yields: 0,
            waits: 0,
            nest_rests: 0,
            alarms: 0,
            flights: 0,
            reemergences: 0,
            foraging_ticks: 0,
            snuffling_ticks: 0,
            feeding_ticks: 0,
            pit_digging_ticks: 0,
            carrying_ticks: 0,
            waiting_ticks: 0,
            nest_hidden_ticks: 0,
            pouch_ticks: 0,
            shade_sessions: 0,
            huddle_sessions: 0,
            head_spore_ticks: 0,
            peak_snuffling: 0,
            peak_pit_digging: 0,
            peak_nest_hidden: 0,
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
            soil_enrichments: 0,
            spore_seedings: 0,
            litter_layers: 0,
            rendezvous_cooldown: 0,
            alarm_cooldown: 0,
            paid_gate: 0,
            was_shade: false,
            was_frost: false,
            was_on_spores: false,
        }
    }
}

/// Deterministic cell hash: same night, same
/// diggers.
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

impl BandicootEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape
    /// engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding diggers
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
        self.nests = vec![0; cells];
        self.home_nest = vec![0; cells];
        self.pits = vec![0; cells];
        self.grubs = vec![0; cells];
        self.fungi = vec![0; cells];
        self.predator_pressure = vec![0; cells];
        self.spores = vec![0; cells];
        self.soil = vec![0; cells];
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
    pub fn nest_at(&self, point: Point) -> u8 {
        self.field_at(&self.nests, point)
    }

    #[must_use]
    pub fn is_home_nest(&self, point: Point) -> bool {
        self.field_at(&self.home_nest, point) > 0
    }

    #[must_use]
    pub fn pit_at(&self, point: Point) -> u8 {
        self.field_at(&self.pits, point)
    }

    #[must_use]
    pub fn grub_at(&self, point: Point) -> u8 {
        self.field_at(&self.grubs, point)
    }

    #[must_use]
    pub fn fungi_at(&self, point: Point) -> u8 {
        self.field_at(&self.fungi, point)
    }

    #[must_use]
    pub fn predator_pressure_at(&self, point: Point) -> u8 {
        self.field_at(&self.predator_pressure, point)
    }

    #[must_use]
    pub fn spore_at(&self, point: Point) -> u8 {
        self.field_at(&self.spores, point)
    }

    #[must_use]
    pub fn soil_at(&self, point: Point) -> u8 {
        self.field_at(&self.soil, point)
    }

    /// Whether the bandicoot at a cell reads
    /// through flora (adults, and any foraging,
    /// pit-digging, carrying, or fleeing).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|d| {
            d.stage == BandicootStage::Adult
                || matches!(
                    d.behavior,
                    BandicootBehavior::Snuffling
                        | BandicootBehavior::Digging
                        | BandicootBehavior::FungiFeeding
                        | BandicootBehavior::PitDigging
                        | BandicootBehavior::LitterCarrying
                        | BandicootBehavior::Fleeing
                        | BandicootBehavior::Waiting
                )
        })
    }

    /// The individual at a cell, adults first.
    /// A pouch joey rides at its mother's cell
    /// and is not shown separately; a nest-hidden
    /// or huddling bandicoot is not shown either —
    /// vanished into the nest is vanished.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Bandicoot> {
        self.population
            .iter()
            .filter(|d| {
                d.pos == point
                    && d.behavior != BandicootBehavior::Pouch
                    && d.behavior != BandicootBehavior::NestHidden
                    && d.behavior != BandicootBehavior::Huddling
            })
            .max_by_key(|d| match d.stage {
                BandicootStage::Adult => 2,
                BandicootStage::Juvenile => 1,
                BandicootStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: BandicootCoat,
        stage: BandicootStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex and
    /// pit field rank. Higher ranks feed sooner
    /// and stand against predator scent longer;
    /// size follows rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: BandicootCoat,
        stage: BandicootStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < BANDICOOT_POPULATION_CAP {
            self.population.push(Bandicoot {
                pos,
                coat,
                stage,
                male,
                rank,
                size: rank.clamp(1, 9),
                target: pos,
                bout_timer: 20
                    + u32::from(9u8.saturating_sub(rank)) * 16,
                nest: pos,
                ..Bandicoot::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(&mut self, which: u8, pos: Point, strength: u8) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let strength = strength.min(BANDICOOT_MAX);
        let field = match which {
            0 => &mut self.nests,
            1 => &mut self.home_nest,
            2 => &mut self.pits,
            3 => &mut self.grubs,
            4 => &mut self.fungi,
            5 => &mut self.predator_pressure,
            6 => &mut self.spores,
            _ => &mut self.soil,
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

    /// Stage a nest directly.
    pub fn add_nest(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a home nest directly: nest strength
    /// plus the address flag.
    pub fn add_home_nest(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
        self.stage_field(1, pos, 1);
    }

    /// Stage a pit bloom directly.
    pub fn add_pit(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage grubs sign directly.
    pub fn add_grubs(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Stage fungi directly.
    pub fn add_fungi(&mut self, pos: Point, strength: u8) {
        self.stage_field(4, pos, strength);
    }

    /// Stage predator pressure directly.
    pub fn add_predator_pressure(&mut self, pos: Point, strength: u8) {
        self.stage_field(5, pos, strength);
    }

    /// Stage spores directly.
    /// Food-web coupling: real predators out on
    /// the ground (quolls stalking, devils
    /// scent-tracking) lay predator pressure
    /// over the ground around them, strongest
    /// underfoot and fading over three cells.
    /// The abstract fungi-ripening pressure in
    /// `on_tick` then drains it back toward
    /// its target a step at a time, so a
    /// predator that leaves leaves scent that
    /// fades, and a predator that stays keeps
    /// the fungi patch dangerous. Returns the
    /// cells raised.
    pub fn apply_predator_presence(
        &mut self,
        predators: &[(Point, u8)],
    ) -> u32 {
        if !self.generated
            || self.predator_pressure.len() != self.cells()
        {
            self.predator_presence_cells = 0;
            return 0;
        }
        let mut raised = 0u32;
        for &(pos, strength) in predators {
            self.predator_visits =
                self.predator_visits.saturating_add(1);
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    let dist = dx.unsigned_abs() + dy.unsigned_abs();
                    if dist > 3 {
                        continue;
                    }
                    let x = i32::from(pos.x) + dx;
                    let y = i32::from(pos.y) + dy;
                    if x < 0
                        || y < 0
                        || x >= i32::from(self.width)
                        || y >= i32::from(self.height)
                    {
                        continue;
                    }
                    let idx = usize::try_from(y).unwrap_or(0)
                        * usize::from(self.width)
                        + usize::try_from(x).unwrap_or(0);
                    let add = u32::from(strength)
                        .saturating_sub(dist)
                        .min(u32::from(BANDICOOT_MAX));
                    if add == 0 {
                        continue;
                    }
                    let before = self.predator_pressure[idx];
                    let after = before
                        .saturating_add(u8::try_from(add).unwrap_or(BANDICOOT_MAX))
                        .min(BANDICOOT_MAX);
                    if after > before {
                        self.predator_pressure[idx] = after;
                        raised += 1;
                    }
                }
            }
        }
        self.predator_presence_cells = raised;
        raised
    }

    pub fn add_spores(&mut self, pos: Point, strength: u8) {
        self.stage_field(6, pos, strength);
    }

    /// Stage soil richness directly.
    pub fn add_soil(&mut self, pos: Point, strength: u8) {
        self.stage_field(7, pos, strength);
    }

    /// Whether it is pouch season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / BANDICOOT_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &BandicootFields<'_>, idx: usize) -> u8 {
        bandicoot_habitat_strength(
            BandicootFields::get(fields.depth, idx),
            BandicootFields::get(fields.moisture, idx),
            BandicootFields::get(fields.density, idx),
            BandicootFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Bandicoot> {
        self.population
            .iter()
            .filter(|d| d.stage == BandicootStage::Adult)
            .max_by_key(|d| (d.rank, d.size))
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the grown diggers.
    /// Cohesion here is pit field cohesion: how
    /// much of the grown population is working
    /// inside the bloomed ground around the
    /// centroid, solitary diggers included.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Bandicoot> = self
            .population
            .iter()
            .filter(|d| d.stage != BandicootStage::Joey)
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

    /// All standing nest points, in field order:
    /// a bandicoot's nest book.
    fn nest_points(&self) -> Vec<Point> {
        self.nests
            .iter()
            .enumerate()
            .filter(|&(_, &s)| s >= BANDICOOT_NEST_OPEN)
            .map(|(idx, _)| self.point_of(idx))
            .collect()
    }

    /// Throw spores downwind: pit bloom
    /// east and a little south, predator pressure
    /// wider and stronger, so the head can
    /// smell whose ground it is crossing.
    fn refresh_spores(&mut self) {
        self.spores.fill(0);
        let mut sources: Vec<(Point, u32)> = Vec::new();
        for (idx, &bloom) in self.pits.iter().enumerate() {
            if bloom > 0 {
                sources.push((self.point_of(idx), u32::from(bloom)));
            }
        }
        for (idx, &pressure) in
            self.predator_pressure.iter().enumerate()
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
                        .min(u32::from(BANDICOOT_MAX));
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
                        && let Some(cell) = self.spores.get_mut(idx)
                    {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "value capped at BANDICOOT_MAX"
                        )]
                        {
                            *cell = (*cell).max(value as u8);
                        }
                    }
                }
            }
        }
    }

    /// Seed the nests spaced over the best
    /// ground — the first few of them home
    /// nests — then pits where trails cross
    /// near the nests, grub patchs and fungi
    /// out in the pit field, and the founding
    /// diggers around the home nest, joeys in
    /// pouches, so the night is alive from the
    /// first dusk.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &BandicootFields<'_>) {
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
                        9u8.saturating_sub(BandicootFields::get(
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
        let mut nest_points = vec![home];
        self.add_home_nest(home, 8);
        // A rich grub patch and a fungi patch near the
        // home nest, so the first night already
        // poses the choice.
        let first_grubs = Point {
            x: (home.x + 4).min(self.width.saturating_sub(2)),
            y: home.y,
        };
        self.add_grubs(first_grubs, 8);
        let first_fungi = Point {
            x: home.x,
            y: (home.y + 4).min(self.height.saturating_sub(2)),
        };
        self.add_fungi(first_fungi, 7);
        let mut grubs_points = vec![first_grubs];
        let mut fungi_points = vec![first_fungi];
        let mut pit_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if nest_points.len() >= 6
                && grubs_points.len()
                    >= usize::try_from(BANDICOOT_GRUB_CAP).unwrap_or(8)
                && fungi_points.len() >= 4
                && pit_points.len() >= 5
            {
                break;
            }
            let point = self.point_of(idx);
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x9C2);
            if nest_points.len() < 6
                && nest_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 4)
            {
                if nest_points.len()
                    < usize::try_from(BANDICOOT_HOME_NEST_CAP)
                        .unwrap_or(3)
                {
                    self.add_home_nest(point, 7);
                } else {
                    self.add_nest(point, 6);
                }
                nest_points.push(point);
                continue;
            }
            if pit_points.len() < 5
                && nest_points
                    .iter()
                    .any(|&m| manhattan(m, point) <= 3)
                && pit_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 4)
            {
                let bloom =
                    5 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_pit(point, bloom);
                pit_points.push(point);
                continue;
            }
            if grubs_points.len()
                < usize::try_from(BANDICOOT_GRUB_CAP).unwrap_or(8)
                && grubs_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 5)
                && nest_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 2)
            {
                let sign =
                    6 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_grubs(point, sign);
                grubs_points.push(point);
                continue;
            }
            if fungi_points.len() < 4
                && fungi_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 6)
                && grubs_points
                    .iter()
                    .all(|&m| manhattan(m, point) >= 3)
            {
                let stock =
                    6 + u8::try_from(roll % 4).unwrap_or(0);
                self.add_fungi(point, stock);
                fungi_points.push(point);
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
            BandicootStage::Adult,
            BandicootStage::Adult,
            BandicootStage::Adult,
            BandicootStage::Adult,
            BandicootStage::Adult,
            BandicootStage::Adult,
            BandicootStage::Juvenile,
            BandicootStage::Juvenile,
            BandicootStage::Joey,
            BandicootStage::Joey,
            BandicootStage::Joey,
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
            self.population.push(Bandicoot {
                pos: point,
                coat: BandicootCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                size: rank.clamp(1, 9),
                target: first_grubs,
                belly: 4 + u8::try_from(roll % 4).unwrap_or(0),
                stamina: 55
                    + u32::try_from(roll % 40).unwrap_or(0),
                behavior: if *stage == BandicootStage::Joey {
                    BandicootBehavior::Pouch
                } else {
                    BandicootBehavior::Resting
                },
                bout_timer: 16
                    + u32::try_from(i.min(9)).unwrap_or(9) * 14,
                nest: home,
                nest_index: 0,
                nests_used: 1,
                fat_reserve: 2
                    + u8::try_from(roll % 5).unwrap_or(0),
                ..Bandicoot::default()
            });
        }
        self.refresh_spores();
        self.refresh_metrics();
    }
}

impl BandicootEngine {
    /// Whether this bandicoot is out right now:
    /// grown, the hour kind, and above ground.
    /// `NestHidden` is most of a bandicoot's day and
    /// never counts as out.
    fn is_out(&self, bandicoot: &Bandicoot) -> bool {
        bandicoot.stage != BandicootStage::Joey
            && self.activity >= 300
            && matches!(
                bandicoot.behavior,
                BandicootBehavior::Snuffling
                    | BandicootBehavior::Digging
                    | BandicootBehavior::FungiFeeding
                    | BandicootBehavior::PitDigging
                    | BandicootBehavior::LitterCarrying
                    | BandicootBehavior::Waiting
                    | BandicootBehavior::Resting
            )
    }

    /// Whether a pouch mother is carrying:
    /// any joey in the population rides with
    /// the adult females.
    fn pouch_mother(&self, bandicoot: &Bandicoot) -> bool {
        !bandicoot.male
            && bandicoot.stage == BandicootStage::Adult
            && self
                .population
                .iter()
                .any(|d| d.stage == BandicootStage::Joey)
    }

    /// The grub patch this bandicoot snuffles: the
    /// loudest sign within reach of the
    /// pit field centre.
    fn preferred_grubs(&self, from: Point) -> Option<(Point, u8)> {
        let mut best: Option<(i32, Point, u8)> = None;
        for (idx, &sign) in self.grubs.iter().enumerate() {
            if sign < BANDICOOT_GRUB_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 14 {
                continue;
            }
            let call =
                bandicoot_grub_call(sign, manhattan(point, from));
            if best.is_none_or(|(c, _, _)| call > c) {
                best = Some((call, point, sign));
            }
        }
        best.map(|(_, point, sign)| (point, sign))
    }

    /// The fungi patch this bandicoot would take: the
    /// best stock net of predator pressure within
    /// reach. Returns point, stock, pressure.
    fn preferred_fungi(
        &self,
        from: Point,
    ) -> Option<(Point, u8, u8)> {
        let mut best: Option<(i32, Point, u8, u8)> = None;
        for (idx, &stock) in self.fungi.iter().enumerate() {
            if stock < BANDICOOT_FUNGI_MIN {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 14 {
                continue;
            }
            let pressure =
                self.predator_pressure.get(idx).copied().unwrap_or(0);
            let call = bandicoot_fungi_call(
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

    /// The pit most in need of refreshing
    /// within reach: weakest bloom first, so
    /// the pit field's fading edges get dug.
    fn preferred_pit(&self, from: Point) -> Option<Point> {
        let mut best: Option<(i32, Point)> = None;
        for (idx, &bloom) in self.pits.iter().enumerate() {
            if bloom == 0 {
                continue;
            }
            let point = self.point_of(idx);
            if manhattan(point, self.centroid) > 14 {
                continue;
            }
            let score = i32::from(bloom) * 6
                + i32::try_from(manhattan(point, from))
                    .unwrap_or(0);
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// A nest to trip to: not the one slept in
    /// last, preferring nests this bandicoot has
    /// never used, then nearer ones. This is
    /// the no-fixed-address rule in one place.
    fn litter_nest(&self, bandicoot: &Bandicoot) -> Option<(Point, u8)> {
        let nests = self.nest_points();
        let mut best: Option<(i32, Point, u8)> = None;
        for (i, point) in nests.iter().enumerate() {
            if *point == bandicoot.nest {
                continue;
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "nest count is small"
            )]
            let idx = i as u8;
            let used = bandicoot.nests_used & (1u16 << (idx % 16)) != 0;
            let score = i32::try_from(manhattan(*point, bandicoot.pos))
                .unwrap_or(0)
                + if used { 24 } else { 0 };
            if best.is_none_or(|(s, _, _)| score < s) {
                best = Some((score, *point, idx));
            }
        }
        best.map(|(_, point, idx)| (point, idx))
    }

    /// Nearest standing nest (the flight
    /// destination).
    fn nearest_nest(&self, from: Point) -> Option<Point> {
        self.nest_points()
            .into_iter()
            .min_by_key(|&point| manhattan(point, from))
    }

    /// The grown bandicoot that blocks `i` from
    /// feeding at `target`, if any: a dominant
    /// at the fungi patch, rank first, size second,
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
                || other.stage == BandicootStage::Joey
                || manhattan(other.pos, target) > 1
                || (other.rank, other.size) <= (me.rank, me.size)
                || !matches!(
                    other.behavior,
                    BandicootBehavior::FungiFeeding
                        | BandicootBehavior::Waiting
                        | BandicootBehavior::Resting
                        | BandicootBehavior::Snuffling
                )
                || (other.behavior
                    != BandicootBehavior::FungiFeeding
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
    /// first: a snuffle is a straight low line,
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

    /// Pit field confidence from bloomed
    /// pits, open nests, and those out.
    fn refresh_confidence(&mut self) {
        self.blooming_pits = u32::try_from(
            self.pits
                .iter()
                .filter(|&&c| c >= BANDICOOT_BLOOM_AT)
                .count(),
        )
        .unwrap_or(0);
        self.open_nests = u32::try_from(
            self.nests
                .iter()
                .filter(|&&c| c >= BANDICOOT_NEST_OPEN)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.blooming_pits * 60
            + self.open_nests * 25
            + self.rich_soil * 10
            + self.out_count * 15)
            .min(1_000);
    }

    /// Send one bandicoot into its nest.
    fn start_nest_hidden(&mut self, i: usize, hiding: bool) {
        let bandicoot = &mut self.population[i];
        bandicoot.pos = bandicoot.nest;
        bandicoot.behavior = BandicootBehavior::NestHidden;
        bandicoot.bout_ticks_left = 0;
        bandicoot.hiding = hiding;
        bandicoot.state_ticks = if hiding {
            BANDICOOT_FLEE_TICKS + u32::from(bandicoot.rank) * 10
        } else {
            BANDICOOT_NEST_TICKS + u32::from(bandicoot.rank) * 12
        };
        bandicoot.rest_total = bandicoot.rest_total.saturating_add(1);
        self.nest_rests = self.nest_rests.saturating_add(1);
    }

    /// A fresh grub patch appears on good ground
    /// away from the others.
    fn maybe_new_grubs(&mut self, events: &mut Vec<BandicootEvent>) {
        let sites =
            self.grubs.iter().filter(|&&c| c > 0).count();
        if sites
            >= usize::try_from(BANDICOOT_GRUB_CAP).unwrap_or(8)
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
                || self.grubs.get(idx).copied().unwrap_or(0) > 0
                || self.nests.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let spaced = self
                .grubs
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
            self.add_grubs(point, sign);
            self.grub_patches_found = self.grub_patches_found.saturating_add(1);
            events.push(BandicootEvent::GrubPatchFound { sign });
            return;
        }
    }

    /// Fresh fungi appears: something else
    /// died in the pit field tonight.
    fn maybe_new_fungi(&mut self, events: &mut Vec<BandicootEvent>) {
        let sites =
            self.fungi.iter().filter(|&&c| c > 0).count();
        if sites
            >= usize::try_from(BANDICOOT_FUNGI_CAP).unwrap_or(6)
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
                || self.fungi.get(idx).copied().unwrap_or(0) > 0
                || self.nests.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let spaced = self
                .fungi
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
            self.add_fungi(point, stock);
            self.fungi_found =
                self.fungi_found.saturating_add(1);
            events.push(BandicootEvent::FungiFound { stock });
            return;
        }
    }

    /// Witness payout for a finished forage or
    /// bout, if the player is watching from
    /// the tolerated ring and the gate is open.
    /// Returns points paid (0 = unpaid).
    fn witness_pay(
        &mut self,
        coat: BandicootCoat,
        richness: u8,
        find: bool,
    ) -> u32 {
        if !self.watching
            || self.confidence < BANDICOOT_CONFIDENCE_MIN
            || self.paid_gate > 0
        {
            return 0;
        }
        let mut points = coat.bout_points()
            + u32::from(richness) * 3
            + self.out_count * 2
            + self.snuffling_count * 2
            + self.pit_digging_count * 2
            + self.waiting_count
            + self.blooming_pits * 3
            + self.pouch_count * 4;
        if find {
            points += BANDICOOT_BOUT_POINTS;
        }
        if self.phase == SunPhase::Night {
            points += 12;
        }
        self.paid_gate = BANDICOOT_PAID_COOLDOWN;
        self.witnessed_bouts =
            self.witnessed_bouts.saturating_add(1);
        self.bout_points = self.bout_points.saturating_add(points);
        points
    }

    /// Choose the next act for a resting grown
    /// bandicoot: tired trips nests to rest, full
    /// pits the pit, hungry forages — live
    /// grubs or fungi by the boldness rule.
    fn choose_action(
        &mut self,
        i: usize,
        events: &mut Vec<BandicootEvent>,
    ) {
        let bandicoot = self.population[i];
        if bandicoot.stamina < 32
            && let Some((nest, idx)) = self.litter_nest(&bandicoot)
        {
            let q = &mut self.population[i];
            q.behavior = BandicootBehavior::LitterCarrying;
            q.target = nest;
            q.nest_index = idx;
            events.push(BandicootEvent::LitterTripStarted {
                coat: bandicoot.coat,
            });
            return;
        }
        if bandicoot.belly >= 7
            && let Some(pit) =
                self.preferred_pit(bandicoot.pos)
        {
            let bloom = self.pit_at(pit);
            let q = &mut self.population[i];
            q.behavior = BandicootBehavior::PitDigging;
            q.target = pit;
            q.bout_ticks_left = BANDICOOT_PIT_TICKS;
            q.bout_richness = bloom;
            events.push(BandicootEvent::PitDiggingStarted {
                coat: bandicoot.coat,
            });
            return;
        }
        let grubs = self.preferred_grubs(bandicoot.pos);
        let fungi = self.preferred_fungi(bandicoot.pos);
        let mother = self.pouch_mother(&bandicoot);
        let pressure = fungi.map_or(0, |(_, _, p)| p);
        let want_grubs = bandicoot_prefers_grubs(
            bandicoot.stamina,
            bandicoot.rank,
            mother,
            pressure,
        );
        let forage = if want_grubs {
            grubs.map(|(p, s)| (p, s, true))
                .or_else(|| fungi.map(|(p, s, _)| (p, s, false)))
        } else {
            fungi
                .map(|(p, s, _)| (p, s, false))
                .or_else(|| grubs.map(|(p, s)| (p, s, true)))
        };
        if let Some((site, richness, is_grubs)) = forage {
            let q = &mut self.population[i];
            q.behavior = BandicootBehavior::Snuffling;
            q.target = site;
            q.target_is_grubs = is_grubs;
            q.bout_richness = richness;
            q.bout_ticks_left = if is_grubs {
                BANDICOOT_SNUFFLE_TICKS
            } else {
                0
            };
            self.snuffles = self.snuffles.saturating_add(1);
            events.push(BandicootEvent::SnuffleStarted {
                coat: bandicoot.coat,
            });
            return;
        }
        // Nothing to forage and nowhere to mark:
        // trip nests and look from a new nest.
        if let Some((nest, idx)) = self.litter_nest(&bandicoot) {
            let q = &mut self.population[i];
            q.behavior = BandicootBehavior::LitterCarrying;
            q.target = nest;
            q.nest_index = idx;
            events.push(BandicootEvent::LitterTripStarted {
                coat: bandicoot.coat,
            });
        }
    }

    /// One bandicoot tick: refresh the ground, age
    /// every stage, build predator pressure over
    /// the fungi, fade the pit blooms,
    /// then forage / mark / trip / nest as the
    /// night dictates. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, forage, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &BandicootFields<'_>,
    ) -> Vec<BandicootEvent> {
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
        self.activity = bandicoot_activity_permille(phase, front);
        self.rest_rate = bandicoot_rest_rate();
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
            self.witness_ticks = BANDICOOT_WITNESS_TICKS;
        } else {
            self.witness_ticks =
                self.witness_ticks.saturating_sub(1);
        }

        // Predator pressure builds over ripening
        // fungi through the night and drains
        // away from cleaned ground.
        if self.ticks.is_multiple_of(BANDICOOT_PRESSURE_EVERY) {
            for idx in 0..self.cells() {
                let stock = self.fungi[idx];
                let target =
                    bandicoot_predator_target(stock, phase, front);
                let pressure = self.predator_pressure[idx];
                self.predator_pressure[idx] =
                    match pressure.cmp(&target) {
                        std::cmp::Ordering::Less => pressure + 1,
                        std::cmp::Ordering::Greater => {
                            pressure - 1
                        },
                        std::cmp::Ordering::Equal => pressure,
                    };
                // A predator at full pressure takes
                // its share of the fungi patch.
                if self.predator_pressure[idx] >= BANDICOOT_MAX
                    && stock >= 2
                {
                    self.fungi[idx] = stock - 2;
                }
            }
            self.refresh_spores();
        }
        // Pit maturation: a blooming pit is an
        // ecosystem engineer. Each step it
        // enriches the soil beneath it and its
        // spores seed neighbouring pits, so the
        // field spreads and the ground itself
        // gets richer the longer it is worked.
        if self.ticks.is_multiple_of(BANDICOOT_SOIL_EVERY) {
            let mut seedings: Vec<usize> = Vec::new();
            for idx in 0..self.cells() {
                if self.pits[idx] < BANDICOOT_BLOOM_AT {
                    continue;
                }
                if self.soil[idx] < BANDICOOT_MAX {
                    self.soil[idx] += 1;
                    if self.soil[idx]
                        == BANDICOOT_SOIL_RICH_AT
                    {
                        self.soil_enrichments = self
                            .soil_enrichments
                            .saturating_add(1);
                    }
                }
                let point = self.point_of(idx);
                for (dx, dy) in
                    [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
                {
                    let (Ok(nx), Ok(ny)) = (
                        u16::try_from(i32::from(point.x) + dx),
                        u16::try_from(i32::from(point.y) + dy),
                    ) else {
                        continue;
                    };
                    if let Some(nidx) =
                        self.index(Point { x: nx, y: ny })
                        && self.pits[nidx] > 0
                        && self.pits[nidx] < self.pits[idx]
                    {
                        seedings.push(nidx);
                    }
                }
            }
            for nidx in seedings {
                if self.pits[nidx] < BANDICOOT_MAX {
                    self.pits[nidx] += 1;
                    self.spore_seedings =
                        self.spore_seedings.saturating_add(1);
                }
            }
            self.refresh_spores();
        }
        // Pit blooms fade; predator scent over
        // a pit fades them twice as fast.
        if self.ticks.is_multiple_of(BANDICOOT_PIT_FADE_EVERY) {
            for idx in 0..self.cells() {
                let bloom = self.pits[idx];
                if bloom > 1 {
                    let fade =
                        if self.predator_pressure[idx] >= 5 {
                            2
                        } else {
                            1
                        };
                    self.pits[idx] =
                        bloom.saturating_sub(fade).max(1);
                }
            }
            self.refresh_spores();
        }
        // Grub sign recovers rested, faster on
        // rich soil the pits built; fungi creep
        // back where the soil is at least fair,
        // because the spores were carried there.
        // Fresh sign and fresh fungi also appear
        // over time.
        if self.ticks.is_multiple_of(BANDICOOT_REGROW_EVERY) {
            for idx in 0..self.cells() {
                let sign = self.grubs[idx];
                if (1..BANDICOOT_MAX).contains(&sign) {
                    let gain = if self.soil[idx]
                        >= BANDICOOT_SOIL_RICH_AT
                    {
                        2
                    } else {
                        1
                    };
                    self.grubs[idx] =
                        (sign + gain).min(BANDICOOT_MAX);
                }
                let stock = self.fungi[idx];
                if (1..BANDICOOT_MAX).contains(&stock)
                    && self.soil[idx] >= 3
                {
                    self.fungi[idx] = stock + 1;
                }
            }
        }
        if self.ticks.is_multiple_of(BANDICOOT_GRUB_EVERY) {
            self.maybe_new_grubs(&mut events);
        }
        if self.ticks.is_multiple_of(BANDICOOT_FUNGI_EVERY) {
            self.maybe_new_fungi(&mut events);
        }

        // Frost and heat transitions.
        let frost_front = front == Front::Frost;
        if frost_front && !self.was_frost {
            self.huddle_sessions =
                self.huddle_sessions.saturating_add(1);
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != BandicootStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                events.push(BandicootEvent::Huddling { count });
            }
        }
        if !frost_front && self.was_frost {
            self.frost_recovery = BANDICOOT_FROST_RECOVERY;
        }
        self.was_frost = frost_front;
        if self.heat_shade && !self.was_shade {
            self.shade_sessions =
                self.shade_sessions.saturating_add(1);
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|d| d.stage != BandicootStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                events.push(BandicootEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_shade;

        // Alarm: sprinting close or crowding
        // sends every grown bandicoot fleeing for
        // its nearest nest; pouch young hide
        // with their mothers. Pays nothing.
        let mut reemerged = 0u32;
        if self.activity >= 300
            && self.alarm_cooldown == 0
            && bandicoot_alarm(head_dist, sprinting)
            && self
                .population
                .iter()
                .any(|d| self.is_out(d))
        {
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let bandicoot = self.population[i];
                if !self.is_out(&bandicoot) {
                    continue;
                }
                if let Some(nest) = self.nearest_nest(bandicoot.pos) {
                    let q = &mut self.population[i];
                    q.behavior = BandicootBehavior::Fleeing;
                    q.target = nest;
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
                                    d.stage == BandicootStage::Joey
                                })
                                .count(),
                        )
                        .unwrap_or(0),
                    ));
                self.alarm_cooldown = BANDICOOT_ALARM_COOLDOWN;
                events.push(BandicootEvent::Alarm { count });
            }
        }

        // Lifecycle: pouch, foot, adult, depart;
        // births in pouch season.
        let mut born: Vec<Bandicoot> = Vec::new();
        for i in 0..self.population.len() {
            let bandicoot = &mut self.population[i];
            bandicoot.age = bandicoot.age.saturating_add(1);
            match bandicoot.stage {
                BandicootStage::Joey
                    if bandicoot.age >= BANDICOOT_JOEY_TICKS =>
                {
                    bandicoot.stage = BandicootStage::Juvenile;
                    bandicoot.age = 0;
                    bandicoot.behavior = BandicootBehavior::Resting;
                    bandicoot.bout_timer = 60;
                    self.emergences =
                        self.emergences.saturating_add(1);
                    let witnessed = self.watching;
                    let points = if witnessed {
                        self.witnessed_emergences = self
                            .witnessed_emergences
                            .saturating_add(1);
                        bandicoot.coat.mature_points() / 2
                    } else {
                        0
                    };
                    events.push(BandicootEvent::Emerged {
                        coat: bandicoot.coat,
                        witnessed,
                        points,
                    });
                },
                BandicootStage::Juvenile
                    if bandicoot.age >= BANDICOOT_JUVENILE_TICKS =>
                {
                    bandicoot.stage = BandicootStage::Adult;
                    bandicoot.age = 0;
                    self.matured = self.matured.saturating_add(1);
                    let witnessed = self.watching;
                    let points = if witnessed {
                        self.witnessed =
                            self.witnessed.saturating_add(1);
                        bandicoot.coat.mature_points()
                    } else {
                        0
                    };
                    events.push(BandicootEvent::Matured {
                        coat: bandicoot.coat,
                        witnessed,
                        points,
                    });
                },
                _ => {},
            }
        }
        self.population.retain(|d| {
            !(d.stage == BandicootStage::Adult
                && d.age >= BANDICOOT_ADULT_TICKS)
        });
        if self.breeding_season()
            && self.ticks.is_multiple_of(350)
            && self.population.len() < BANDICOOT_POPULATION_CAP
        {
            let joeys = self
                .population
                .iter()
                .filter(|d| d.stage == BandicootStage::Joey)
                .count();
            if joeys < 9
                && let Some(mother) = self
                    .population
                    .iter()
                    .find(|d| {
                        d.stage == BandicootStage::Adult && !d.male
                    })
                    .copied()
            {
                // Explosive breeding: a litter
                // of three, the shortest pouch
                // stint here, coats and rank
                // inherited from the mother.
                for _ in 0..BANDICOOT_LITTER_SIZE {
                    born.push(Bandicoot {
                        pos: mother.pos,
                        coat: mother.coat,
                        stage: BandicootStage::Joey,
                        rank: mother.rank,
                        size: mother.size,
                        behavior: BandicootBehavior::Pouch,
                        nest: mother.nest,
                        nest_index: mother.nest_index,
                        nests_used: mother.nests_used,
                        ..Bandicoot::default()
                    });
                    self.births =
                        self.births.saturating_add(1);
                    events.push(BandicootEvent::Born {
                        coat: mother.coat,
                    });
                }
            }
        }
        self.population.extend(born);

        // Belly and pouch drain; fat burns
        // before starvation does.
        if self.ticks.is_multiple_of(300) {
            let joeys_present = self
                .population
                .iter()
                .any(|d| d.stage == BandicootStage::Joey);
            for i in 0..self.population.len() {
                let bandicoot = &mut self.population[i];
                if bandicoot.stage == BandicootStage::Joey {
                    continue;
                }
                let drain = if joeys_present
                    && !bandicoot.male
                    && bandicoot.stage == BandicootStage::Adult
                {
                    2
                } else {
                    1
                };
                if bandicoot.belly <= drain
                    && bandicoot.fat_reserve > 0
                {
                    bandicoot.fat_reserve -= 1;
                    bandicoot.belly = (bandicoot.belly + 3)
                        .min(BANDICOOT_BELLY_MAX);
                    self.fat_burned =
                        self.fat_burned.saturating_add(1);
                } else {
                    bandicoot.belly =
                        bandicoot.belly.saturating_sub(drain);
                }
            }
        }

        // Behaviour, one grown bandicoot at a time.
        let cover_of = |engine: &Self, point: Point| -> u8 {
            engine.habitat_at(point)
        };
        for i in 0..self.population.len() {
            let bandicoot = self.population[i];
            if bandicoot.stage == BandicootStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                continue;
            }
            // The day, frost, and heatwave nest
            // everyone, vanished, whatever they
            // were doing — unless already fleeing
            // home.
            if bandicoot.behavior != BandicootBehavior::Fleeing
                && (frost_front
                    || self.frost_recovery > 0
                    || self.activity < 300
                    || self.heat_shade)
            {
                if frost_front || self.frost_recovery > 0 {
                    let q = &mut self.population[i];
                    q.pos = q.nest;
                    q.behavior = BandicootBehavior::Huddling;
                    q.bout_ticks_left = 0;
                    q.stamina = (q.stamina + 1)
                        .min(BANDICOOT_STAMINA_MAX);
                } else if self.heat_shade {
                    let q = &mut self.population[i];
                    q.pos = q.nest;
                    q.behavior = BandicootBehavior::ShadeResting;
                    q.bout_ticks_left = 0;
                    q.stamina = (q.stamina + 1)
                        .min(BANDICOOT_STAMINA_MAX);
                } else if bandicoot.behavior
                    != BandicootBehavior::NestHidden
                {
                    self.start_nest_hidden(i, false);
                } else {
                    let q = &mut self.population[i];
                    q.stamina = (q.stamina + 1)
                        .min(BANDICOOT_STAMINA_MAX);
                }
                continue;
            }
            match bandicoot.behavior {
                BandicootBehavior::NestHidden
                | BandicootBehavior::Huddling
                | BandicootBehavior::ShadeResting => {
                    // Night again: stir, unless this
                    // was an alarm hide still running.
                    if bandicoot.hiding && bandicoot.state_ticks > 0 {
                        self.population[i].state_ticks -= 1;
                        continue;
                    }
                    let was_hiding = bandicoot.hiding;
                    let q = &mut self.population[i];
                    q.behavior = BandicootBehavior::Resting;
                    q.hiding = false;
                    q.bout_timer = q.bout_timer.min(30);
                    if was_hiding {
                        reemerged += 1;
                        self.reemergences =
                            self.reemergences.saturating_add(1);
                    }
                },
                BandicootBehavior::Fleeing => {
                    if manhattan(bandicoot.pos, bandicoot.target) <= 1
                    {
                        let nest = bandicoot.target;
                        self.population[i].nest = nest;
                        self.start_nest_hidden(i, true);
                    } else if (self.ticks
                        + u64::try_from(i).unwrap_or(0))
                        .is_multiple_of(4)
                    {
                        let next =
                            self.step_toward(bandicoot.pos, bandicoot.target);
                        self.population[i].pos = next;
                    }
                },
                BandicootBehavior::Digging => {
                    if bandicoot.state_ticks > 0 {
                        self.population[i].state_ticks -= 1;
                    } else {
                        let q = &mut self.population[i];
                        q.behavior = BandicootBehavior::Resting;
                        q.bout_timer = 70;
                    }
                },
                BandicootBehavior::Resting => {
                    if bandicoot.pos == bandicoot.nest {
                        let q = &mut self.population[i];
                        q.stamina = (q.stamina + 1)
                            .min(BANDICOOT_STAMINA_MAX);
                    }
                    if bandicoot.bout_timer > 0 {
                        self.population[i].bout_timer -= 1;
                    } else {
                        self.choose_action(i, &mut events);
                    }
                },
                BandicootBehavior::LitterCarrying => {
                    self.carrying_ticks =
                        self.carrying_ticks.saturating_add(1);
                    if manhattan(bandicoot.pos, bandicoot.target) <= 1 {
                        let nest = bandicoot.target;
                        let idx = bandicoot.nest_index;
                        let q = &mut self.population[i];
                        q.pos = nest;
                        q.nest = nest;
                        q.nests_used |= 1u16 << (idx % 16);
                        q.litter_total =
                            q.litter_total.saturating_add(1);
                        q.behavior = BandicootBehavior::Resting;
                        q.bout_timer = 90;
                        let nests_used =
                            q.nests_used.count_ones();
                        self.litter_trips =
                            self.litter_trips.saturating_add(1);
                        // The carried litter thickens
                        // the nest it was brought to.
                        let thickened =
                            (self.nest_at(nest) + 1)
                                .min(BANDICOOT_MAX);
                        self.add_nest(nest, thickened);
                        self.litter_layers = self
                            .litter_layers
                            .saturating_add(1);
                        events.push(BandicootEvent::NestBuilt {
                            coat: bandicoot.coat,
                            nests_used,
                        });
                    } else if (self.ticks
                        + u64::try_from(i).unwrap_or(0))
                        .is_multiple_of(BANDICOOT_STEP_TICKS)
                    {
                        let next =
                            self.step_toward(bandicoot.pos, bandicoot.target);
                        let q = &mut self.population[i];
                        q.pos = next;
                        q.stamina = q
                            .stamina
                            .saturating_sub(BANDICOOT_LITTER_COST);
                    }
                },
                BandicootBehavior::PitDigging => {
                    self.pit_digging_ticks =
                        self.pit_digging_ticks.saturating_add(1);
                    if manhattan(bandicoot.pos, bandicoot.target) > 1 {
                        if (self.ticks
                            + u64::try_from(i).unwrap_or(0))
                            .is_multiple_of(BANDICOOT_STEP_TICKS)
                        {
                            let next = self.step_toward(
                                bandicoot.pos,
                                bandicoot.target,
                            );
                            self.population[i].pos = next;
                        }
                    } else if bandicoot.bout_ticks_left > 0 {
                        self.population[i].bout_ticks_left -= 1;
                    } else {
                        let target = bandicoot.target;
                        let bloom = (self.pit_at(target) + 3)
                            .min(BANDICOOT_MAX);
                        self.add_pit(target, bloom);
                        self.refresh_spores();
                        self.pit_bouts =
                            self.pit_bouts.saturating_add(1);
                        let q = &mut self.population[i];
                        q.pit_total =
                            q.pit_total.saturating_add(1);
                        q.behavior = BandicootBehavior::Resting;
                        q.bout_timer = 80;
                        events.push(BandicootEvent::PitDug {
                            coat: bandicoot.coat,
                            bloom,
                        });
                        // In pouch season the pit
                        // is the rendezvous: a pit-digging
                        // bout witnessed there pays.
                        if self.breeding_season() {
                            let points = self.witness_pay(
                                bandicoot.coat,
                                bloom,
                                false,
                            );
                            if points > 0 {
                                events.push(
                                    BandicootEvent::BoutWitnessed {
                                        coat: bandicoot.coat,
                                        out_count: self.out_count,
                                        richness: bloom,
                                        points,
                                        total: self
                                            .witnessed_bouts,
                                    },
                                );
                            }
                        }
                    }
                },
                BandicootBehavior::Snuffling => {
                    self.snuffling_ticks =
                        self.snuffling_ticks.saturating_add(1);
                    self.foraging_ticks =
                        self.foraging_ticks.saturating_add(1);
                    if manhattan(bandicoot.pos, bandicoot.target) > 1 {
                        if (self.ticks
                            + u64::try_from(i).unwrap_or(0))
                            .is_multiple_of(BANDICOOT_STEP_TICKS)
                        {
                            let next = self.step_toward(
                                bandicoot.pos,
                                bandicoot.target,
                            );
                            self.population[i].pos = next;
                        }
                    } else if bandicoot.target_is_grubs {
                        if bandicoot.bout_ticks_left > 0 {
                            self.population[i].bout_ticks_left -=
                                1;
                        } else {
                            // The dig.
                            let sign =
                                self.grub_at(bandicoot.target);
                            let cover =
                                cover_of(self, bandicoot.target);
                            let mother =
                                self.pouch_mother(&bandicoot);
                            let chance = bandicoot_dig_chance(
                                sign,
                                cover,
                                bandicoot.stamina,
                                bandicoot.rank,
                                mother,
                            );
                            let roll = cell_hash(
                                self.seed,
                                bandicoot.target.x,
                                bandicoot.target.y,
                                self.ticks ^ 0x9C8,
                            ) % 1_000;
                            self.digs =
                                self.digs.saturating_add(1);
                            let richness = bandicoot.bout_richness;
                            {
                                let q = &mut self.population[i];
                                q.stamina = q.stamina
                                    .saturating_sub(
                                        BANDICOOT_DIG_COST,
                                    );
                                q.dig_total = q
                                    .dig_total
                                    .saturating_add(1);
                                q.behavior =
                                    BandicootBehavior::Digging;
                                q.state_ticks = 12;
                            }
                            if u32::try_from(roll).unwrap_or(0)
                                < chance
                                && sign >= BANDICOOT_GRUB_MIN
                            {
                                self.finds =
                                    self.finds.saturating_add(1);
                                let left =
                                    sign.saturating_sub(3);
                                self.add_grubs(
                                    bandicoot.target,
                                    left,
                                );
                                {
                                    let q =
                                        &mut self.population[i];
                                    q.find_total = q
                                        .find_total
                                        .saturating_add(1);
                                    if q.belly
                                        >= BANDICOOT_BELLY_MAX - 2
                                        && q.fat_reserve
                                            < BANDICOOT_FAT_MAX
                                    {
                                        q.fat_reserve += 1;
                                        self.fat_stored = self
                                            .fat_stored
                                            .saturating_add(1);
                                    }
                                    q.belly = (q.belly + 4)
                                        .min(BANDICOOT_BELLY_MAX);
                                }
                                let points = self.witness_pay(
                                    bandicoot.coat,
                                    richness,
                                    true,
                                );
                                events.push(BandicootEvent::GrubFound {
                                    coat: bandicoot.coat,
                                    witnessed: points > 0,
                                    richness,
                                    points,
                                    total: self.witnessed_bouts,
                                });
                            } else {
                                self.empty_digs =
                                    self.empty_digs.saturating_add(1);
                                // A miss scatters the run.
                                self.add_grubs(
                                    bandicoot.target,
                                    sign.saturating_sub(2),
                                );
                                events.push(
                                    BandicootEvent::EmptyDig {
                                        coat: bandicoot.coat,
                                    },
                                );
                            }
                        }
                    } else {
                        // At the fungi patch: predator first,
                        // hierarchy second, feeding
                        // third.
                        let pressure = self
                            .predator_pressure_at(bandicoot.target);
                        if pressure
                            >= bandicoot_yield_threshold(bandicoot.rank)
                        {
                            self.predator_yields = self
                                .predator_yields
                                .saturating_add(1);
                            {
                                let q = &mut self.population[i];
                                q.yield_total = q
                                    .yield_total
                                    .saturating_add(1);
                                q.behavior =
                                    BandicootBehavior::Resting;
                                q.bout_timer = 40;
                                // A yielded fungi patch means
                                // a new nest tonight:
                                // force the trip by
                                // spending stamina down
                                // is wrong; instead mark
                                // belly full enough to
                                // choose the pit.
                                q.belly = q.belly.max(7);
                            }
                            events.push(BandicootEvent::PredatorYield {
                                coat: bandicoot.coat,
                                pressure,
                            });
                        } else if self
                            .spacing_blocker(i, bandicoot.target)
                            .is_some()
                        {
                            let q = &mut self.population[i];
                            q.behavior = BandicootBehavior::Waiting;
                            q.state_ticks = BANDICOOT_WAIT_TICKS;
                            self.waits =
                                self.waits.saturating_add(1);
                            events.push(BandicootEvent::Waiting {
                                coat: bandicoot.coat,
                            });
                        } else if self.fungi_at(bandicoot.target)
                            >= BANDICOOT_FUNGI_MIN
                        {
                            let mother =
                                self.pouch_mother(&bandicoot);
                            let q = &mut self.population[i];
                            q.behavior =
                                BandicootBehavior::FungiFeeding;
                            q.bout_ticks_left = if mother {
                                BANDICOOT_FEED_TICKS / 2
                            } else {
                                BANDICOOT_FEED_TICKS
                            };
                            events.push(
                                BandicootEvent::FungiStarted {
                                    coat: bandicoot.coat,
                                },
                            );
                        } else {
                            let q = &mut self.population[i];
                            q.behavior = BandicootBehavior::Resting;
                            q.bout_timer = 30;
                        }
                    }
                },
                BandicootBehavior::FungiFeeding => {
                    self.feeding_ticks =
                        self.feeding_ticks.saturating_add(1);
                    self.foraging_ticks =
                        self.foraging_ticks.saturating_add(1);
                    let pressure =
                        self.predator_pressure_at(bandicoot.target);
                    if pressure
                        >= bandicoot_yield_threshold(bandicoot.rank)
                    {
                        // The predator arrived mid-bout.
                        self.predator_yields =
                            self.predator_yields.saturating_add(1);
                        let q = &mut self.population[i];
                        q.yield_total =
                            q.yield_total.saturating_add(1);
                        q.behavior = BandicootBehavior::Resting;
                        q.bout_timer = 40;
                        q.belly = q.belly.max(7);
                        events.push(BandicootEvent::PredatorYield {
                            coat: bandicoot.coat,
                            pressure,
                        });
                    } else if bandicoot.bout_ticks_left > 0 {
                        self.population[i].bout_ticks_left -= 1;
                        if self.ticks.is_multiple_of(
                            BANDICOOT_BITE_STEP_TICKS,
                        ) {
                            let stock =
                                self.fungi_at(bandicoot.target);
                            if stock > 0 {
                                self.add_fungi(
                                    bandicoot.target,
                                    stock - 1,
                                );
                                let q = &mut self.population[i];
                                if q.belly >= BANDICOOT_BELLY_MAX
                                    && q.fat_reserve
                                        < BANDICOOT_FAT_MAX
                                {
                                    q.fat_reserve += 1;
                                    self.fat_stored = self
                                        .fat_stored
                                        .saturating_add(1);
                                } else {
                                    q.belly = (q.belly + 1)
                                        .min(BANDICOOT_BELLY_MAX);
                                }
                            }
                        }
                    } else {
                        self.fungi_bouts =
                            self.fungi_bouts.saturating_add(1);
                        let richness = bandicoot.bout_richness;
                        {
                            let q = &mut self.population[i];
                            q.fungi_total =
                                q.fungi_total.saturating_add(1);
                            q.behavior = BandicootBehavior::Resting;
                            q.bout_timer = 60;
                        }
                        let points = self.witness_pay(
                            bandicoot.coat,
                            richness,
                            false,
                        );
                        if points > 0 {
                            events.push(
                                BandicootEvent::BoutWitnessed {
                                    coat: bandicoot.coat,
                                    out_count: self.out_count,
                                    richness,
                                    points,
                                    total: self.witnessed_bouts,
                                },
                            );
                        } else {
                            events.push(BandicootEvent::BoutDone {
                                coat: bandicoot.coat,
                                richness,
                            });
                        }
                    }
                },
                BandicootBehavior::Waiting => {
                    self.waiting_ticks =
                        self.waiting_ticks.saturating_add(1);
                    if bandicoot.state_ticks > 0 {
                        self.population[i].state_ticks -= 1;
                    } else {
                        let q = &mut self.population[i];
                        q.behavior = BandicootBehavior::Resting;
                        q.bout_timer = 10;
                    }
                },
                BandicootBehavior::Pouch => {},
            }
        }
        if reemerged > 0 {
            events.push(BandicootEvent::Reemerged {
                count: reemerged,
            });
        }

        // Head on predator scent.
        self.head_spore_strength = self.spore_at(head);
        let on_spores = self.head_spore_strength >= 5;
        if on_spores {
            self.head_spore_ticks =
                self.head_spore_ticks.saturating_add(1);
            if !self.was_on_spores {
                events.push(BandicootEvent::SporeDriftHit {
                    strength: self.head_spore_strength,
                });
            }
        }
        self.was_on_spores = on_spores;

        self.nest_hidden_ticks = self.nest_hidden_ticks.saturating_add(u32::try_from(self.population.iter().filter(|d| d.behavior == BandicootBehavior::NestHidden).count()).unwrap_or(0));
        self.refresh_counts();
        // Pit rendezvous: solitary diggers,
        // one pit field, breeding season or a
        // rich bloom drawing them in.
        if self.out_count >= BANDICOOT_RENDEZVOUS_MIN
            && self.pit_digging_count >= 1
            && self.cohesion >= 600
            && self.rendezvous_cooldown == 0
        {
            self.rendezvous = self.rendezvous.saturating_add(1);
            self.rendezvous_cooldown =
                BANDICOOT_RENDEZVOUS_COOLDOWN;
            events.push(BandicootEvent::Rendezvous {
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
        let count = |pred: &dyn Fn(&Bandicoot) -> bool| -> u32 {
            u32::try_from(
                self.population.iter().filter(|d| pred(d)).count(),
            )
            .unwrap_or(0)
        };
        self.joeys = count(&|d| d.stage == BandicootStage::Joey);
        self.juveniles =
            count(&|d| d.stage == BandicootStage::Juvenile);
        self.adults = count(&|d| d.stage == BandicootStage::Adult);
        self.pouch_count = count(&|d| {
            d.behavior == BandicootBehavior::Pouch
        });
        self.snuffling_count = count(&|d| {
            d.behavior == BandicootBehavior::Snuffling
        });
        self.digging_count = count(&|d| {
            d.behavior == BandicootBehavior::Digging
        });
        self.feeding_count = count(&|d| {
            d.behavior == BandicootBehavior::FungiFeeding
        });
        self.pit_digging_count = count(&|d| {
            d.behavior == BandicootBehavior::PitDigging
        });
        self.carrying_count = count(&|d| {
            d.behavior == BandicootBehavior::LitterCarrying
        });
        self.waiting_count = count(&|d| {
            d.behavior == BandicootBehavior::Waiting
        });
        self.nest_hidden_count = count(&|d| {
            d.behavior == BandicootBehavior::NestHidden
        });
        self.fleeing_count = count(&|d| {
            d.behavior == BandicootBehavior::Fleeing
        });
        self.shade_count = count(&|d| {
            d.behavior == BandicootBehavior::ShadeResting
        });
        self.huddling_count = count(&|d| {
            d.behavior == BandicootBehavior::Huddling
        });
        self.foraging_count = self.snuffling_count
            + self.digging_count
            + self.feeding_count;
        self.out_count = u32::try_from(
            self.population
                .iter()
                .filter(|d| self.is_out(d))
                .count(),
        )
        .unwrap_or(0);
        let grown: Vec<&Bandicoot> = self
            .population
            .iter()
            .filter(|d| d.stage != BandicootStage::Joey)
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
        self.mean_nests_used = grown
            .iter()
            .map(|d| d.nests_used.count_ones())
            .sum::<u32>()
            * 10
            / n;
        let cells_over = |field: &[u8], min: u8| -> u32 {
            u32::try_from(
                field.iter().filter(|&&c| c >= min).count(),
            )
            .unwrap_or(0)
        };
        self.pit_cells = cells_over(&self.pits, 1);
        self.rich_grubs = cells_over(&self.grubs, BANDICOOT_GRUB_RICH);
        self.grub_cells = cells_over(&self.grubs, 1);
        self.rich_fungi =
            cells_over(&self.fungi, BANDICOOT_FUNGI_RICH);
        self.fungi_cells = cells_over(&self.fungi, 1);
        self.home_nests = cells_over(&self.home_nest, 1);
        self.nest_cells = cells_over(&self.nests, 1);
        self.spore_cells =
            cells_over(&self.spores, BANDICOOT_SPORE_MIN);
        self.predator_cells =
            cells_over(&self.predator_pressure, BANDICOOT_SPORE_MIN);
        self.habitat_cells = cells_over(&self.habitat, 4);
        self.soil_cells = cells_over(&self.soil, 1);
        self.rich_soil =
            cells_over(&self.soil, BANDICOOT_SOIL_RICH_AT);
        self.mean_soil = (self
            .soil
            .iter()
            .map(|&c| u32::from(c))
            .sum::<u32>()
            * 10)
            .checked_div(self.soil_cells)
            .unwrap_or(0);
        self.refresh_confidence();
        self.peak_snuffling =
            self.peak_snuffling.max(self.snuffling_count);
        self.peak_pit_digging =
            self.peak_pit_digging.max(self.pit_digging_count);
        self.peak_nest_hidden =
            self.peak_nest_hidden.max(self.nest_hidden_count);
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

impl BandicootEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.huddling_count > 0
            && self.snuffling_count == 0
            && self.feeding_count == 0
        {
            return "huddling in the nests against the frost";
        }
        if self.heat_shade {
            return "resting in nest shade";
        }
        if self.fleeing_count > 0 {
            return "fleeing for the nests";
        }
        if self.watching && self.digging_count > 0 {
            return "digging under your witness";
        }
        if self.digging_count > 0 {
            return "digging for live grubs";
        }
        if self.feeding_count > 0 && self.waiting_count > 0 {
            return "feeding at fungi, others waiting on the predators";
        }
        if self.feeding_count > 0 {
            return "feeding at fungi while it is safe";
        }
        if self.pit_digging_count > 0 {
            return "digging pits in the field";
        }
        if self.snuffling_count > 0 {
            return "snuffling a grub patch";
        }
        if self.carrying_count > 0 {
            return "carrying litter to a new nest";
        }
        if self.waiting_count > 0 {
            return "waiting at spacing for the predators to pass";
        }
        if self.activity < 300 {
            return "nest-hidden away the day, vanished";
        }
        if self.out_count >= BANDICOOT_RENDEZVOUS_MIN {
            return "diggers out over the bloomed ground";
        }
        if self.out_count > 0 {
            return "stirring toward the night dig";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: digging (`ϟ`)
    /// over feeding (`Ψ`) over pit-digging (`♨`)
    /// over snuffling (`➤`) over carrying (`⇥`)
    /// over waiting (`◎`) over fleeing (`»`)
    /// over shade (`☼`) over adult (`♞`) over
    /// young-at-foot (`♙`) over joey (`▪`) over
    /// blooming pit (`✦`) over pit
    /// (`✧`) over rich grubs (`✚`) over grubs
    /// sign (`≋`) over fungi (`☠`) over home
    /// nest (`⌘`) over open nest (`⌂`) over predator
    /// spores (`∿`). The nest-hidden and huddling
    /// are not drawn.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(d) = self.at(point) {
            return Some(match d.behavior {
                BandicootBehavior::Digging => '⧫',
                BandicootBehavior::FungiFeeding => '♣',
                BandicootBehavior::PitDigging => '◍',
                BandicootBehavior::Snuffling => '➢',
                BandicootBehavior::LitterCarrying => '♧',
                BandicootBehavior::Waiting => '◎',
                BandicootBehavior::Fleeing => '»',
                BandicootBehavior::ShadeResting => '☼',
                _ => match d.stage {
                    BandicootStage::Adult => '♝',
                    BandicootStage::Juvenile => '♙',
                    BandicootStage::Joey => '▪',
                },
            });
        }
        let bloom = self.pit_at(point);
        if bloom >= BANDICOOT_BLOOM_AT {
            return Some('❀');
        }
        if bloom >= 1 {
            return Some('◌');
        }
        if self.grub_at(point) >= BANDICOOT_GRUB_RICH {
            return Some('✜');
        }
        if self.grub_at(point) >= BANDICOOT_GRUB_MIN {
            return Some('≈');
        }
        if self.fungi_at(point) >= BANDICOOT_FUNGI_MIN {
            return Some('✾');
        }
        if self.is_home_nest(point)
            && self.nest_at(point) >= BANDICOOT_NEST_OPEN
        {
            return Some('⌘');
        }
        if self.nest_at(point) >= BANDICOOT_NEST_OPEN {
            return Some('⌂');
        }
        if self.soil_at(point) >= BANDICOOT_SOIL_RICH_AT {
            return Some('❧');
        }
        if self.spore_at(point) >= BANDICOOT_SPORE_MIN + 2 {
            return Some('∿');
        }
        None
    }

    /// The colour a bandicoot actually shows: bars
    /// flare mid-dig and at the pit,
    /// paler in nest shade.
    const fn shown_color(bandicoot: &Bandicoot) -> (u8, u8, u8) {
        let (r, g, b) = bandicoot.coat.color();
        match bandicoot.behavior {
            BandicootBehavior::Digging
            | BandicootBehavior::Snuffling
            | BandicootBehavior::PitDigging => (
                r.saturating_add(40),
                g.saturating_add(30),
                b.saturating_add(20),
            ),
            BandicootBehavior::FungiFeeding => (
                r.saturating_add(30),
                g.saturating_add(22),
                b.saturating_add(28),
            ),
            BandicootBehavior::ShadeResting => (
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
        if self.pit_at(point) >= 1 {
            return Some((232, 214, 160));
        }
        if self.grub_at(point) >= BANDICOOT_GRUB_MIN {
            return Some((150, 200, 110));
        }
        if self.fungi_at(point) >= BANDICOOT_FUNGI_MIN {
            return Some((170, 120, 150));
        }
        if self.nest_at(point) >= BANDICOOT_NEST_OPEN {
            return Some(if self.is_home_nest(point) {
                (150, 112, 70)
            } else {
                (122, 94, 62)
            });
        }
        if self.soil_at(point) >= BANDICOOT_SOIL_RICH_AT {
            return Some((120, 150, 80));
        }
        if self.spore_at(point) >= BANDICOOT_SPORE_MIN + 2 {
            return Some((200, 180, 140));
        }
        None
    }

    /// Web/screenshot wash: shown colour over a
    /// bandicoot (deepest mid-dig), gold over
    /// blooming pits, green over grubs sign,
    /// rust over fungi (deeper as predator
    /// pressure rises), earth over nests, a
    /// faint trail over spores. Same model both
    /// renderers; the nest-hidden wash nothing —
    /// vanished.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(d) = self.at(point) {
            if matches!(
                d.behavior,
                BandicootBehavior::Digging
                    | BandicootBehavior::Snuffling
                    | BandicootBehavior::PitDigging
                    | BandicootBehavior::FungiFeeding
            ) {
                return Some((Self::shown_color(&d), 0.55));
            }
            let alpha = match d.stage {
                BandicootStage::Adult => 0.42,
                BandicootStage::Juvenile => 0.32,
                BandicootStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&d), alpha));
        }
        let bloom = self.pit_at(point);
        if bloom >= 1 {
            return Some((
                (232, 214, 160),
                f32::from(bloom).mul_add(0.04, 0.04),
            ));
        }
        let sign = self.grub_at(point);
        if sign >= BANDICOOT_GRUB_MIN {
            return Some((
                (150, 200, 110),
                f32::from(sign).mul_add(0.035, 0.04),
            ));
        }
        let stock = self.fungi_at(point);
        if stock >= BANDICOOT_FUNGI_MIN {
            let pressure = self.predator_pressure_at(point);
            return Some((
                (170, 120, 150),
                f32::from(stock + pressure).mul_add(0.03, 0.04),
            ));
        }
        let nest = self.nest_at(point);
        if nest >= 3 {
            let color = if self.is_home_nest(point) {
                (150, 112, 70)
            } else {
                (122, 94, 62)
            };
            return Some((
                color,
                f32::from(nest).mul_add(0.03, 0.04),
            ));
        }
        let soil = self.soil_at(point);
        if soil >= BANDICOOT_SOIL_RICH_AT {
            return Some((
                (120, 150, 80),
                f32::from(soil).mul_add(0.025, 0.03),
            ));
        }
        let spores = self.spore_at(point);
        if spores >= BANDICOOT_SPORE_MIN {
            return Some((
                (200, 180, 140),
                f32::from(spores).mul_add(0.02, 0.02),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "bandicoot {} · {} adult · {} out · {} snuffling · {} digging · {} feeding · {} pit-digging · {} litter-carrying · {} waiting · {} nest-hidden · {} fleeing · {} shade-resting · {} young-at-foot · {} joey ({} in pouch) · {} blooming pit(s) ({} site(s)) · {} rich grub patch(s) ({} site(s)) · {} rich fungi ({} site(s), predator {} cell(s)) · {} open nest(s) ({} home, {}.{} nests used) · spores {} cell(s) · rich soil {} cell(s) · stamina {} (rest {}/100t) · fat {} · confidence {} · cohesion {} · predator scent {} cell(s) [F27]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.snuffling_count,
            self.digging_count,
            self.feeding_count,
            self.pit_digging_count,
            self.carrying_count,
            self.waiting_count,
            self.nest_hidden_count,
            self.fleeing_count,
            self.shade_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.blooming_pits,
            self.pit_cells,
            self.rich_grubs,
            self.grub_cells,
            self.rich_fungi,
            self.fungi_cells,
            self.predator_cells,
            self.open_nests,
            self.home_nests,
            self.mean_nests_used / 10,
            self.mean_nests_used % 10,
            self.spore_cells,
            self.rich_soil,
            self.mean_stamina,
            self.rest_rate,
            self.mean_fat,
            self.confidence,
            self.cohesion,
            self.predator_presence_cells,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts >= 2 && self.rendezvous >= 1 {
            "Soil Keeper"
        } else if self.witnessed_bouts >= 1 {
            "Dig Witness"
        } else if self.witnessed_emergences >= 1
            || self.finds >= 3
        {
            "Bloom Watcher"
        } else if self.rendezvous >= 1 || self.litter_trips >= 5 {
            "Litter Carrier"
        } else if self.matured >= 1 || self.births >= 1 {
            "Pit Spotter"
        } else {
            "Pit Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "bandicoot: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} rendezvous, {} grub patch(s) found, {} fungi found, {} litter trip(s), {} pit-digging bout(s), {} snuffle(s), {} dig(s) ({} find(s), {} empty dig(s)), {} fungi bout(s), {} witnessed bout(s) (+{} pts), {} predator yield(s), {} wait(s), {} nest rest(s), {} alarm(s) ({} flight(s), {} re-emerge(s)), {} foraging tick(s), {} snuffling tick(s), {} feeding tick(s), {} pit-digging tick(s), {} carrying tick(s), {} waiting tick(s), {} nest-hidden tick(s), {} pouch tick(s), {} shade session(s), {} huddle session(s), {} spores tick(s) under head, peak {} adult / {} out / {} snuffling / {} pit-digging / {} nest-hidden / {} fleeing, peak cohesion {}, peak confidence {}, stamina {}, fat {} stored / {} burned, {} joey hide(s), {} soil enrichment(s), {} spore seeding(s), {} litter layer(s) — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.rendezvous,
            self.grub_patches_found,
            self.fungi_found,
            self.litter_trips,
            self.pit_bouts,
            self.snuffles,
            self.digs,
            self.finds,
            self.empty_digs,
            self.fungi_bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.predator_yields,
            self.waits,
            self.nest_rests,
            self.alarms,
            self.flights,
            self.reemergences,
            self.foraging_ticks,
            self.snuffling_ticks,
            self.feeding_ticks,
            self.pit_digging_ticks,
            self.carrying_ticks,
            self.waiting_ticks,
            self.nest_hidden_ticks,
            self.pouch_ticks,
            self.shade_sessions,
            self.huddle_sessions,
            self.head_spore_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_snuffling,
            self.peak_pit_digging,
            self.peak_nest_hidden,
            self.peak_fleeing,
            self.peak_cohesion,
            self.peak_confidence,
            self.mean_stamina,
            self.fat_stored,
            self.fat_burned,
            self.joey_hides,
            self.soil_enrichments,
            self.spore_seedings,
            self.litter_layers,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// bandicoot fields if they are stale.
    pub fn ensure_bandicoot(&mut self) {
        self.ensure_quoll();
        self.bandicoot
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the bandicoot pits (`F27`; every
    /// letter, symbol, and F1–F26 are taken),
    /// with audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_bandicoot_view(&mut self) -> bool {
        self.ensure_bandicoot();
        let view = self.bandicoot.toggle_view();
        self.emit_audio(AudioEvent::Bandicoot {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Bandicoot,
            if view {
                format!(
                    "Bandicoot view on: {}, {} adult(s) ({} out, {} snuffling, {} digging, {} feeding, {} pit-digging, {} litter-carrying, {} waiting, {} nest-hidden, {} fleeing, {} shade-resting), {} young-at-foot, {} joey(s) ({} in pouch), {} blooming pit(s), {} rich grub patch(s), {} rich fungi, {} open nest(s) ({} home), stamina {}, confidence {}, cohesion {}; witness a dig from three to seven cells off and it pays, crowding the diggers flees everyone into the nests and pays nothing",
                    self.bandicoot.display_state(),
                    self.bandicoot.adults,
                    self.bandicoot.out_count,
                    self.bandicoot.snuffling_count,
                    self.bandicoot.digging_count,
                    self.bandicoot.feeding_count,
                    self.bandicoot.pit_digging_count,
                    self.bandicoot.carrying_count,
                    self.bandicoot.waiting_count,
                    self.bandicoot.nest_hidden_count,
                    self.bandicoot.fleeing_count,
                    self.bandicoot.shade_count,
                    self.bandicoot.juveniles,
                    self.bandicoot.joeys,
                    self.bandicoot.pouch_count,
                    self.bandicoot.blooming_pits,
                    self.bandicoot.rich_grubs,
                    self.bandicoot.rich_fungi,
                    self.bandicoot.open_nests,
                    self.bandicoot.home_nests,
                    self.bandicoot.mean_stamina,
                    self.bandicoot.confidence,
                    self.bandicoot.cohesion,
                )
            } else {
                "Bandicoot view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Bandicoot: digger pits {} (F27 toggles; the barred diggers carry litter between leaf-litter nests, dig conical pits that bloom and enrich the soil, snuffle for grubs or take fungi until predator scent rises over it — witness the dig from three to seven cells off, never crowd the diggers).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Bandicoot tick (see `bandicoot.rs`): the barred
    /// diggers over the final flora and water.
    /// Runs after numbat, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every bandicoot event narrated"
    )]
    pub fn update_bandicoot(&mut self) {
        if self.state != GameState::Playing
            || !BandicootEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_bandicoot();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = BandicootFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.bandicoot.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        for event in events {
            match event {
                BandicootEvent::Matured {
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
                            format!("bandicoot +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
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
                BandicootEvent::Emerged {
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
                            format!("bandicoot EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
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
                BandicootEvent::Rendezvous {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "bandicoot RENDEZVOUS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "{out_count} bandicoots rendezvoused at the pit field, cohesion {cohesion}"
                        ),
                    );
                },
                BandicootEvent::GrubPatchFound { sign } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 4,
                        detail: sign.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "Fresh grub sign of strength {sign} crosses the pit field; something small is burrowing tonight"
                        ),
                    );
                },
                BandicootEvent::FungiFound { stock } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 4,
                        detail: stock.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "Fungi of stock {stock} ripen somewhere in the pit field; the predators will smell them too"
                        ),
                    );
                },
                BandicootEvent::LitterTripStarted { coat } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 5,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} set off for a different nest, litter in mouth",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::NestBuilt { coat, nests_used } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 5,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} settled into a new nest, {nests_used} nest(s) in its nest book now",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::PitDiggingStarted { coat } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 0,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} went to the pit field to dig a conical pit",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::PitDug { coat, bloom } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 0,
                        detail: bloom.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} dug its conical pit; bloom strength {bloom}, spores on the wind",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::SnuffleStarted { coat } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 4,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} put its nose down and began to snuffle; witness the dig from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::GrubFound {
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
                            format!("bandicoot FIND +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        if witnessed {
                            format!(
                                "You witnessed the {} dig nose-first and find grubs on a patch of richness {richness}, +{points} points ({total} witnessed bout(s) this run)",
                                coat.name()
                            )
                        } else {
                            format!(
                                "The {} dug and found grubs somewhere in the dark",
                                coat.name()
                            )
                        },
                    );
                },
                BandicootEvent::EmptyDig { coat } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 2,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} dug an empty pit; the grub patch scattered",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::FungiStarted { coat } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 4,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} settled at the fungi while the predators still allow it",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::BoutWitnessed {
                    coat,
                    out_count,
                    richness,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("bandicoot BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "You witnessed the {} finish a bout of richness {richness} and it paid, +{points} points ({out_count} out, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::BoutDone { coat, richness } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 4,
                        detail: coat.snuffle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} finished feeding on fungi of richness {richness}; a pit is next",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::PredatorYield { coat, pressure } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 2,
                        detail: pressure.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "Predator pressure {pressure} took the fungi patch; the {} yielded and left it to the bigger hunter",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::Waiting { coat } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 0,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "The {} waited at spacing; the hierarchy feeds first",
                            coat.name()
                        ),
                    );
                },
                BandicootEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "bandicoot FLIGHT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "{count} bandicoot(s) fled for the nests and vanished inside; crowding pays nothing — witness the dig from three to seven cells off"
                        ),
                    );
                },
                BandicootEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "{count} bandicoot(s) re-emerged and resumed the night"
                        ),
                    );
                },
                BandicootEvent::SporeDriftHit { strength } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        "You crossed strong spores; a blooming pit or a predator-watched fungi patch lies upwind"
                            .to_string(),
                    );
                },
                BandicootEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "{count} bandicoot(s) settled into nest shade against the heat"
                        ),
                    );
                },
                BandicootEvent::Huddling { count } => {
                    self.emit_audio(AudioEvent::Bandicoot {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bandicoot,
                        format!(
                            "{count} bandicoot(s) huddling in the nests against the frost"
                        ),
                    );
                },
                BandicootEvent::Born { .. } => {},
            }
        }
    }
}
