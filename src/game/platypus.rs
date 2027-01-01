//! Platypus Engine: the creek finally hunts
//! by electricity.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): armadillos leapt and rolled,
//! porcupines bristled, opossums played dead
//! — and `platypus` appeared in no engine.
//! Nothing hunted by electroreception with
//! its eyes, ears, and nostrils shut, nothing
//! laid eggs in a nesting burrow and raised
//! puggles, no cheek pouches filled on a dive
//! and emptied in surface chewing, and no
//! venom spur warned a crowder off a breeding
//! male.
//!
//! The Platypus Engine puts the creek in:
//!
//! * **A whole lifecycle from eggs.** A female
//!   seals eggs in a nesting burrow; one or two
//!   puggles hatch (never quadruplets), stay by
//!   the burrow, then range as juveniles and
//!   paddle as solitary adults. Five coats,
//!   from the common chestnut to the rare
//!   golden, each with its own colour and
//!   bill-splash pitch.
//! * **Crepuscular, and cold-vulnerable.**
//!   Platypuses work dusk and dawn hardest,
//!   keep going through the night, sleep the
//!   day away in a bank burrow, and frost or
//!   cold water forces torpor with a long
//!   recovery after it lifts.
//! * **Electroreception is a patience verb.**
//!   Stand quietly *still* two to five cells
//!   from a diving or chewing adult and it
//!   reads your electric field; hold still
//!   long enough and the reading pays points,
//!   one paid reading per long while so the
//!   creek cannot be farmed. Move, sprint, or
//!   crowd and the reading resets. Sprinting
//!   through pays nothing: it splash-flees,
//!   dives for its burrow, and stays hidden
//!   while crowded.
//! * **The spur is telegraphed.** Crowd a male
//!   in breeding season and he does not flee:
//!   the hind-leg spur lifts in warning. Back
//!   off and it lowers; keep crowding through
//!   the telegraph and the venom jab costs
//!   points and stamina before he splash-flees.
//! * **Cheek pouches.** Adults dive the creek
//!   bed by electricity, pouches filling as
//!   they go, then surface and chew with the
//!   bill working side to side. Bank slides
//!   and webbed tracks linger (slides and
//!   tracks give a little stamina back), and
//!   solitary burrow mouths dot the bank.
//! * **Keeping company is a verb.** Stay three
//!   to five cells from an out adult along the
//!   bank, never sprinting, and the escort
//!   pays points, one paid escort per long
//!   while. Three or more sharing the creek
//!   at once is a gathering worth announcing:
//!   platypuses are solitary, so it is rare.
//! * **Visible.** Adults, juveniles, puggles,
//!   eggs, the diving, the chewing, the
//!   splash-fleeing, burrow mouths, bank
//!   slides, and tracks paint in terminal,
//!   web, and screenshot; F12 toggles them,
//!   and the HUD segment reports the
//!   population by stage and how many are
//!   out, diving, and chewing.
//!
//! Pure arithmetic over water depth, flora
//! density and moisture, flame, sun phase, and
//! front: the same creek always paddles the
//! same platypuses, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most platypuses (all stages) alive at once.
pub const PLATYPUS_POPULATION_CAP: usize = 16;
/// Most adults on the board at once.
pub const PLATYPUS_ADULT_CAP: usize = 6;
/// Ticks eggs incubate in the nesting burrow before hatching.
pub const PLATYPUS_EGG_TICKS: u32 = 600;
/// Ticks a puggle stays by
/// the nesting burrow before it ranges.
pub const PLATYPUS_PUGGLE_TICKS: u32 = 800;
/// Ticks a juvenile grows before it is an adult.
pub const PLATYPUS_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const PLATYPUS_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell paddles: unhurried.
pub const PLATYPUS_STEP_TICKS: u64 = 2;
/// Still ticks two-to-five cells from a
/// diving or chewing adult that earn the
/// electroreception reading payout.
pub const PLATYPUS_READ_TICKS: u32 = 50;
/// Quiet ticks keeping company three-to-five
/// cells from an out adult that earn the
/// escort payout.
pub const PLATYPUS_ESCORT_TICKS: u32 = 120;
/// Platypuses out together that make a creek gathering.
pub const PLATYPUS_CREEK_MIN: u32 = 3;
/// Ticks between creek-gathering announcements.
pub const PLATYPUS_CREEK_COOLDOWN: u32 = 900;
/// Ticks a splash-fled adult stays hidden
/// in the burrow while the bank is watched.
/// Leaving altogether resurfaces it sooner.
pub const PLATYPUS_HIDDEN_TICKS: u32 = 120;
/// Threatening ticks inside the splash-flee
/// — crowding, or sprinting adjacent — that
/// make the burrow hide twice as long.
pub const PLATYPUS_FLEE_GRACE_TICKS: u32 = 12;
/// Track strength that rewards the head.
pub const PLATYPUS_TRACK_MIN: u8 = 4;
/// Flora density worth foraging the bank.
pub const PLATYPUS_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / track a cell holds.
pub const PLATYPUS_MAX: u8 = 9;
/// Ticks an adult spends diving the creek
/// bed, cheek pouches filling.
pub const PLATYPUS_DIVE_TICKS: u32 = 40;
/// Ticks after resurfacing before it can
/// splash-flee again: the warning is not a loop.
pub const PLATYPUS_FLEE_COOLDOWN: u32 = 600;
/// Bank-slide strength that counts underfoot.
pub const PLATYPUS_BURROW_MIN: u8 = 4;
/// Base points for one electroreception
/// reading, before coat and gathering
/// scaling.
pub const PLATYPUS_READ_POINTS: u32 = 8;
/// Base points for one escort kept beside an
/// out adult, before coat and gathering
/// scaling.
pub const PLATYPUS_ESCORT_POINTS: u32 = 6;
/// Ticks between paid readings, and between
/// paid escorts: manners, not farming.
pub const PLATYPUS_PAID_COOLDOWN: u32 = 900;
/// Ticks the splash-flee takes to reach the
/// burrow mouth and dive out of sight.
pub const PLATYPUS_FLEE_TICKS: u32 = 24;
/// Most burrow mouths standing on the bank
/// at once: solitary dens, not infinite.
pub const PLATYPUS_BURROW_CAP: u32 = 12;
/// Ticks of cold-water torpor recovery after
/// frost lifts before the creek works again:
/// cold is genuinely costly for a platypus.
pub const PLATYPUS_TORPOR_RECOVERY: u32 = 500;
/// Crowding ticks inside a breeding male's
/// spur telegraph before the venom jab lands:
/// the warning is real, and so is ignoring it.
pub const PLATYPUS_SPUR_TICKS: u32 = 15;
/// Points a venom spur jab costs.
pub const PLATYPUS_SPUR_PENALTY: u32 = 12;
/// Most a cheek pouch holds after one dive.
pub const PLATYPUS_POUCH_MAX: u8 = 9;
/// Pouch load worth surfacing to chew.
pub const PLATYPUS_POUCH_CHEW_MIN: u8 = 4;
/// Ticks of surface chewing per pouch unit.
pub const PLATYPUS_CHEW_TICKS: u32 = 4;
/// Ticks in one breeding season of the
/// four-season cycle (the first quarter).
pub const PLATYPUS_BREEDING_TICKS: u64 = 1_800;

/// The five coats of the creek, common to
/// rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum PlatypusSpecies {
    #[default]
    Chestnut,
    DarkRiver,
    Tasmanian,
    Silvered,
    Golden,
}

impl PlatypusSpecies {
    pub const ALL: [Self; 5] = [
        Self::Chestnut,
        Self::DarkRiver,
        Self::Tasmanian,
        Self::Silvered,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Chestnut => "chestnut platypus",
            Self::DarkRiver => "dark river platypus",
            Self::Tasmanian => "Tasmanian platypus",
            Self::Silvered => {
                "silvered platypus"
            },
            Self::Golden => "golden platypus",
        }
    }

    /// Coat colour (r, g, b): chestnut browns,
    /// gold for the rare golden.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Chestnut => (140, 95, 60),
            Self::DarkRiver => (95, 65, 45),
            Self::Tasmanian => (120, 80, 55),
            Self::Silvered => (170, 165, 155),
            Self::Golden => (225, 175, 80),
        }
    }

    /// Bill-splash pitch as a MIDI-ish note: the
    /// golden splashes high, the dark river low.
    #[must_use]
    pub const fn bill_note(self) -> u8 {
        match self {
            Self::Chestnut => 60,
            Self::DarkRiver => 52,
            Self::Tasmanian => 56,
            Self::Silvered => 64,
            Self::Golden => 72,
        }
    }

    /// Points one reading beside this coat
    /// earns before gathering scaling.
    #[must_use]
    pub const fn reading_points(self) -> u32 {
        match self {
            Self::Chestnut => 6,
            Self::DarkRiver => 8,
            Self::Tasmanian => 10,
            Self::Silvered => 12,
            Self::Golden => 18,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.reading_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Silvered,
            4..=7 => Self::Tasmanian,
            8..=12 => Self::DarkRiver,
            _ => Self::Chestnut,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum PlatypusStage {
    #[default]
    Eggs,
    Puggle,
    Juvenile,
    Adult,
}

impl PlatypusStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eggs => "eggs",
            Self::Puggle => "puggle",
            Self::Juvenile => "juvenile",
            Self::Adult => "platypus",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Platypus {
    pub pos: Point,
    pub species: PlatypusSpecies,
    pub stage: PlatypusStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left splash-fleeing for the
    /// burrow mouth.
    pub fleeing: u32,
    /// Ticks left hidden in the burrow;
    /// leaving runs it down faster, crowding
    /// the mouth resets it.
    pub hidden: u32,
    /// Threatening ticks counted inside this
    /// splash-flee.
    pub crowded_ticks: u32,
    /// Whether this flee has already been
    /// counted as a startle.
    pub splashed: bool,
    /// Ticks until it can splash-flee again.
    pub flee_cooldown_ind: u32,
    /// Still ticks the head has stood two to
    /// five cells away while this adult works.
    pub read_ticks: u32,
    /// Quiet ticks the head has kept company
    /// three to five cells from this out adult.
    pub escort: u32,
    /// Ticks left diving the creek bed.
    pub diving: u32,
    /// Cheek-pouch load gathered on the dive.
    pub pouch: u8,
    /// Ticks left chewing at the surface.
    pub chewing: u32,
    /// Crowding ticks inside the spur
    /// telegraph (breeding males only).
    pub spur_telegraph: u32,
    /// Whether this individual is male: only
    /// males carry the venom spur, only
    /// females lay eggs.
    pub male: bool,
    /// Ticks until the spur can jab again.
    pub jab_cooldown: u32,
}

/// Landscape snapshots one platypus tick reads.
#[derive(Clone, Copy)]
pub struct PlatypusFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl PlatypusFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Creek strength of one cell.
///
/// Shallow creek water over a moist, vegetated
/// bank is home: depth one or two is where a
/// platypus dives by electricity, the moist
/// bank beside it is where it burrows and
/// slides, deep open water is crossed but not
/// lived in, and flame or dry bare ground is
/// nothing to it.
#[must_use]
pub fn platypus_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 {
        return 0;
    }
    let score = match depth {
        1 | 2 => {
            5 + i32::from(moisture) / 3
                + i32::from(density) / 4
        },
        0 => {
            i32::from(moisture) / 2
                + i32::from(density) / 3
                - 2
        },
        3 => 2,
        _ => 0,
    };
    u8::try_from(score.clamp(0, i32::from(PLATYPUS_MAX)))
        .unwrap_or(PLATYPUS_MAX)
}

/// How readily the creek works, permille.
///
/// Dusk and dawn bring everyone out, night
/// keeps them paddling, rain raises the
/// creek, midday is for sleeping in the bank
/// burrow, and frost forces cold-water torpor
/// (with the long recovery handled in the tick).
#[must_use]
pub const fn platypus_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 920,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Rain => 950,
        Front::Gale => 450,
        Front::Heatwave => 400,
        Front::Storm => 250,
        Front::Snowfall => 220,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dusk => 1_000,
        SunPhase::Night => 750,
        SunPhase::Dawn => 950,
        SunPhase::Day => 80,
    };
    front_share * phase_share / 1_000
}

/// Something the platypus engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatypusEvent {
    /// One or two puggles hatched in a nesting
    /// burrow (never quadruplets).
    Hatched { species: PlatypusSpecies, count: u32 },
    /// A puggle left the nesting burrow.
    Emerged { species: PlatypusSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: PlatypusSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Three or more solitary platypuses
    /// sharing the creek at once.
    Creek { foraging: u32 },
    /// Electroreception reading paid for
    /// standing quietly still.
    Reading {
        species: PlatypusSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// An escort kept beside an out adult paid.
    Escort {
        species: PlatypusSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// A sprinter or crowder made adults
    /// splash-flee for the burrow.
    SplashFlee { count: u32 },
    /// Frost sent the creek into torpor.
    Torpor { count: u32 },
    /// An adult started diving the creek bed.
    Diving { species: PlatypusSpecies },
    /// A full cheek pouch surfaced to chew.
    Chewing { species: PlatypusSpecies, pouch: u8 },
    /// A crowded breeding male lifted the
    /// venom spur in warning.
    SpurTelegraph { species: PlatypusSpecies },
    /// Crowding through the telegraph: the
    /// venom jab landed.
    SpurJab { species: PlatypusSpecies, penalty: u32 },
    /// A hidden adult resurfaced.
    Resurfaced { species: PlatypusSpecies },
    /// The splash-flee reached the burrow:
    /// hidden until the bank is quiet.
    Burrowed { species: PlatypusSpecies },
    /// The head crossed a bank slide.
    SlideHit { strength: u8 },
}

/// The creek's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus roll/respect/escort latches, like neighbouring engines"
)]
#[serde(default)]
pub struct PlatypusEngine {
    /// Platypus marks visible (F12 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Creek strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Track strength per cell, laid by
    /// paddling platypuses and fading very
    /// slowly.
    pub track: Vec<u8>,
    /// Bank-slide strength per cell, laid
    /// where adults dive and haul out.
    pub slides: Vec<u8>,
    /// Burrow-mouth strength per cell, kept by
    /// solitary adults and decaying only very
    /// slowly.
    pub burrows: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Platypus>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub nests: u32,
    pub puggles: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Platypuses currently out paddling.
    pub foraging: u32,
    /// Adults currently hidden in a burrow.
    pub hidden_count: u32,
    /// Adults currently splash-fleeing.
    pub fleeing_count: u32,
    /// Ticks of post-frost recovery left: the
    /// creek stays in torpor until it runs
    /// out, however kind the dusk turns.
    pub torpor_recovery: u32,
    /// Adults currently forage-digging.
    pub diving_count: u32,
    /// Adults currently chewing at the surface.
    pub chewing_count: u32,
    /// Breeding males currently telegraphing
    /// the spur.
    pub telegraphing_count: u32,
    /// Head cell the tick before last tick's,
    /// so stillness can be read.
    pub prev_head: Point,
    /// Whether the head stood still last tick.
    pub head_still: bool,
    /// Whether a reading is building beside the head.
    pub sensing: bool,
    /// Whether an escort is building beside the head.
    pub escorting: bool,
    /// Track strength under the head.
    pub head_track: u8,
    /// Bank-slide strength under the head.
    pub head_slide: u8,
    /// Burrow-mouth strength under the head.
    pub head_burrow: u8,
    /// Burrow-mouth cells as of the last tick.
    pub burrow_cells: u32,
    /// Creek cells as of the last tick.
    pub habitat_cells: u32,
    /// Tracked cells as of the last tick.
    pub track_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub hatched: u32,
    pub emerged: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub clutches: u32,
    pub forages: u32,
    pub steps: u32,
    pub creek_calls: u32,
    pub readings: u32,
    pub reading_points: u32,
    pub escorts: u32,
    pub escort_points: u32,
    pub splash_flees: u32,
    pub startled: u32,
    pub torpors: u32,
    pub track_ticks: u32,
    pub slide_ticks: u32,
    pub burrow_ticks: u32,
    pub dives: u32,
    pub resurfacings: u32,
    pub burrowed: u32,
    pub peak_diving: u32,
    pub peak_chewing: u32,
    pub chews: u32,
    pub jabs: u32,
    pub telegraphs: u32,
    pub peak_hidden: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    creek_cooldown: u32,
    was_out: bool,
    flee_cooldown: u32,
    /// Anti-farm gates: one paid reading and
    /// one paid escort per long while, however
    /// many bills are sweeping at once.
    reading_gate: u32,
    escort_gate: u32,
    was_on_slide: bool,
}

impl Default for PlatypusEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            track: Vec::new(),
            slides: Vec::new(),
            burrows: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            nests: 0,
            puggles: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            hidden_count: 0,
            fleeing_count: 0,
            torpor_recovery: 0,
            diving_count: 0,
            chewing_count: 0,
            telegraphing_count: 0,
            prev_head: Point::default(),
            head_still: false,
            sensing: false,
            escorting: false,
            head_track: 0,
            head_slide: 0,
            head_burrow: 0,
            burrow_cells: 0,
            habitat_cells: 0,
            track_cells: 0,
            ticks: 0,
            hatched: 0,
            emerged: 0,
            matured: 0,
            witnessed: 0,
            clutches: 0,
            forages: 0,
            steps: 0,
            creek_calls: 0,
            readings: 0,
            reading_points: 0,
            escorts: 0,
            escort_points: 0,
            splash_flees: 0,
            startled: 0,
            torpors: 0,
            track_ticks: 0,
            slide_ticks: 0,
            burrow_ticks: 0,
            dives: 0,
            resurfacings: 0,
            burrowed: 0,
            peak_diving: 0,
            peak_chewing: 0,
            chews: 0,
            jabs: 0,
            telegraphs: 0,
            peak_hidden: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            creek_cooldown: 0,
            was_out: false,
            flee_cooldown: 0,
            reading_gate: 0,
            escort_gate: 0,
            was_on_slide: false,
        }
    }
}

/// Deterministic cell hash: same creek,
/// same platypuses.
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

impl PlatypusEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding
    /// population re-seeded on the next tick's
    /// real creek ground.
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
        self.track = vec![0; cells];
        self.slides = vec![0; cells];
        self.burrows = vec![0; cells];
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
    pub fn track_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.track.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn slide_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.slides.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn burrow_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.burrows.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point)
            .is_some_and(|s| s.stage == PlatypusStage::Adult)
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Platypus> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                PlatypusStage::Adult => 3,
                PlatypusStage::Juvenile => 2,
                PlatypusStage::Puggle => 1,
                PlatypusStage::Eggs => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests). A staged adult is male, so
    /// the spur can be staged; use `add_sexed`
    /// for a female.
    pub fn add(
        &mut self,
        pos: Point,
        species: PlatypusSpecies,
        stage: PlatypusStage,
    ) {
        self.add_sexed(pos, species, stage, true);
    }

    /// Stage an individual of a chosen sex.
    pub fn add_sexed(
        &mut self,
        pos: Point,
        species: PlatypusSpecies,
        stage: PlatypusStage,
        male: bool,
    ) {
        if self.population.len() < PLATYPUS_POPULATION_CAP {
            self.population.push(Platypus {
                pos,
                species,
                stage,
                male,
                ..Platypus::default()
            });
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when a crowded male telegraphs the spur
    /// instead of fleeing.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / PLATYPUS_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &PlatypusFields<'_>, idx: usize) -> u8 {
        platypus_habitat_strength(
            PlatypusFields::get(fields.depth, idx),
            PlatypusFields::get(fields.moisture, idx),
            PlatypusFields::get(fields.density, idx),
            PlatypusFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the
    /// real creek ground: adults and juveniles
    /// along the water, puggles and eggs in the
    /// bank cover — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the
    /// densest flora stands in for the creek.
    fn seed_population(&mut self, fields: &PlatypusFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the creek.
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        PlatypusFields::get(fields.density, idx)
                            .saturating_add(
                                PlatypusFields::get(
                                    fields.moisture,
                                    idx,
                                ) / 2,
                            ),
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
                cell_hash(self.seed, point.x, point.y, 0x09B0),
            )
        });
        let stages = [
            (PlatypusStage::Adult, 4usize),
            (PlatypusStage::Juvenile, 2),
            (PlatypusStage::Puggle, 2),
            (PlatypusStage::Eggs, 1),
        ];
        let mut cursor = 0usize;
        for (stage, want) in stages {
            let mut placed = 0usize;
            while placed < want && cursor < ranked.len() {
                let idx = ranked[cursor].1;
                cursor += 7; // stride: spread the founders
                let point = self.point_of(idx);
                if self
                    .population
                    .iter()
                    .any(|s| manhattan(s.pos, point) < 5)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x09B1);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Platypus {
                    pos: point,
                    species: PlatypusSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    male: roll & 1 == 0,
                    ..Platypus::default()
                });
                placed += 1;
            }
        }
    }
}

impl PlatypusEngine {
    fn lay_track(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.track.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PLATYPUS_MAX));
        }
    }

    fn lay_slide(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.slides.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PLATYPUS_MAX));
        }
    }

    fn lay_burrow(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.burrows.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PLATYPUS_MAX));
        }
    }

    /// Whether this platypus is out paddling
    /// right now: grown past the nest, not
    /// fleeing or hidden, and the weather kind.
    /// A puggle stays by the burrow instead of
    /// ranging.
    const fn is_foraging(&self, platypus: &Platypus) -> bool {
        matches!(
            platypus.stage,
            PlatypusStage::Juvenile | PlatypusStage::Adult
        ) && platypus.hidden == 0
            && platypus.fleeing == 0
            && self.activity >= 300
    }

    /// Platypuses out together right now:
    /// paddling plus fleeing and hidden where
    /// they are.
    const fn out_together(&self) -> u32 {
        self.foraging + self.hidden_count + self.fleeing_count
    }

    /// One step that reduces the distance to a
    /// target cell (a puggle returning to its
    /// anchor). Never into deep water or flame.
    fn step_toward_cell(
        &self,
        from: Point,
        target: Point,
        fields: &PlatypusFields<'_>,
    ) -> Point {
        let mut best = from;
        let mut best_dist = manhattan(from, target);
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = i32::from(from.x) + dx;
            let ny = i32::from(from.y) + dy;
            let (Ok(nx), Ok(ny)) =
                (u16::try_from(nx), u16::try_from(ny))
            else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let Some(idx) = self.index(point) else {
                continue;
            };
            if PlatypusFields::get(fields.flame, idx) > 0
                || PlatypusFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let dist = manhattan(point, target);
            if dist < best_dist {
                best_dist = dist;
                best = point;
            }
        }
        best
    }

    /// One platypus tick: refresh the creek
    /// ground, age every stage, paddle / dive /
    /// chew / lay eggs, settle readings, escorts
    /// and the spur, fade the fields.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: creek, lifecycle, flee, spur, reading, escort"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &PlatypusFields<'_>,
    ) -> Vec<PlatypusEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head_still = head == self.prev_head;
        self.prev_head = head;
        self.head = head;
        self.phase = phase;
        self.activity = platypus_activity_permille(phase, front);
        // Cold water: frost forces torpor, and
        // the recovery outlasts the frost by a
        // long while — the creek does not bounce
        // back the tick the front lifts.
        if front == Front::Frost {
            self.torpor_recovery = PLATYPUS_TORPOR_RECOVERY;
        } else if self.torpor_recovery > 0 {
            self.torpor_recovery =
                self.torpor_recovery.saturating_sub(1);
            self.activity = self.activity.min(100);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the creek ground.
        self.habitat_cells = 0;
        for idx in 0..self.cells() {
            let habitat = Self::habitat_of(fields, idx);
            if habitat >= 4 {
                self.habitat_cells =
                    self.habitat_cells.saturating_add(1);
            }
            if let Some(cell) = self.habitat.get_mut(idx) {
                *cell = habitat;
            }
        }
        self.creek_cooldown =
            self.creek_cooldown.saturating_sub(1);
        self.flee_cooldown =
            self.flee_cooldown.saturating_sub(1);
        self.reading_gate = self.reading_gate.saturating_sub(1);
        self.escort_gate = self.escort_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Splash-flee: sprinting within two
        // cells of an adult, or crowding it,
        // makes it dive for its burrow — except
        // a crowded breeding male, who stands
        // and telegraphs the spur instead. One
        // still recovering cannot flee yet, and
        // a sleeping platypus does not perform
        // for a daytime sprinter.
        let mut leaping_now = 0u32;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut platypus = self.population[i];
                if platypus.stage != PlatypusStage::Adult
                    || platypus.hidden > 0
                    || platypus.fleeing > 0
                    || platypus.flee_cooldown_ind > 0
                {
                    continue;
                }
                let dist = manhattan(platypus.pos, head);
                // A crowded breeding male stands
                // his ground and telegraphs the
                // spur instead of fleeing (the
                // telegraph runs in the main loop);
                // sprinting still splash-flees him.
                let spur_stand = dist <= 1
                    && !sprinting
                    && platypus.male
                    && platypus.jab_cooldown == 0
                    && self.breeding_season();
                if !spur_stand
                    && (dist <= 1 || (sprinting && dist <= 2))
                {
                    platypus.fleeing = PLATYPUS_FLEE_TICKS;
                    platypus.crowded_ticks = 0;
                    platypus.read_ticks = 0;
                    platypus.escort = 0;
                    platypus.diving = 0;
                    platypus.chewing = 0;
                    platypus.pouch = 0;
                    platypus.spur_telegraph = 0;
                    platypus.splashed = true;
                    leaping_now = leaping_now.saturating_add(1);
                }
                self.population[i] = platypus;
            }
            if leaping_now > 0 {
                self.startled =
                    self.startled.saturating_add(leaping_now);
                if self.flee_cooldown == 0 {
                    self.splash_flees = self.splash_flees.saturating_add(1);
                    self.flee_cooldown = 240;
                    events.push(PlatypusEvent::SplashFlee {
                        count: leaping_now,
                    });
                }
            }
        }

        // Lifecycle and paddling behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == PlatypusStage::Adult)
            .count();
        let mut newborns: Vec<Platypus> = Vec::new();
        // Where the nests and adults are, so
        // puggles can stay by the burrow or
        // their mother.
        let anchors: Vec<Point> = self
            .population
            .iter()
            .filter(|s| {
                matches!(
                    s.stage,
                    PlatypusStage::Eggs | PlatypusStage::Adult
                )
            })
            .map(|s| s.pos)
            .collect();
        for i in 0..self.population.len() {
            let mut platypus = self.population[i];
            platypus.age = platypus.age.saturating_add(1);
            platypus.flee_cooldown_ind =
                platypus.flee_cooldown_ind.saturating_sub(1);
            // The leap resolves two ways. Threaten
            // it through the grace window —
            // crowding, or sprinting adjacent — and
            // it lands already rolling into a
            // closed ball. Back off and it lands,
            // shakes itself, and shuffles on.
            if platypus.fleeing > 0 {
                let dist = manhattan(platypus.pos, head);
                let threatening =
                    dist <= 1 || (sprinting && dist <= 2);
                if threatening {
                    platypus.crowded_ticks =
                        platypus.crowded_ticks.saturating_add(1);
                }
                // Splash-flee: paddle for the
                // burrow mouth, one cell a tick
                // away from the threat, then dive
                // out of sight. It pays nothing,
                // however it was provoked.
                if self.ticks.is_multiple_of(2) {
                    let away = Point {
                        x: if head.x > platypus.pos.x {
                            platypus.pos.x.saturating_sub(1)
                        } else {
                            platypus.pos.x.saturating_add(1)
                        },
                        y: platypus.pos.y,
                    };
                    if self.interior(away) {
                        platypus.pos = away;
                    }
                }
                self.lay_track(platypus.pos, 9);
                platypus.fleeing =
                    platypus.fleeing.saturating_sub(1);
                if platypus.fleeing == 0 {
                    platypus.splashed = false;
                    let long_hide = platypus.crowded_ticks
                        >= PLATYPUS_FLEE_GRACE_TICKS;
                    platypus.hidden = if long_hide {
                        PLATYPUS_HIDDEN_TICKS * 2
                    } else {
                        PLATYPUS_HIDDEN_TICKS
                    };
                    platypus.read_ticks = 0;
                    self.burrowed =
                        self.burrowed.saturating_add(1);
                    events.push(PlatypusEvent::Burrowed {
                        species: platypus.species,
                    });
                    platypus.crowded_ticks = 0;
                }
            }
            // A hidden platypus stays in the burrow
            if platypus.hidden > 0 {
                let dist = manhattan(platypus.pos, head);
                if dist <= 2 {
                    // Crowding the burrow mouth
                    // keeps it hidden and wipes any
                    // reading: patience at the
                    // burrow pays nothing.
                    platypus.hidden = PLATYPUS_HIDDEN_TICKS;
                    platypus.read_ticks = 0;
                } else {
                    let step = if dist > 5 { 3 } else { 1 };
                    platypus.hidden =
                        platypus.hidden.saturating_sub(step);
                    if platypus.hidden == 0 {
                        platypus.crowded_ticks = 0;
                        platypus.flee_cooldown_ind =
                            PLATYPUS_FLEE_COOLDOWN;
                        self.resurfacings =
                            self.resurfacings.saturating_add(1);
                        events.push(
                            PlatypusEvent::Resurfaced {
                                species: platypus.species,
                            },
                        );
                    }
                }
            }
            // The spur telegraph: a crowded
            // breeding male lifts the hind-leg
            // spur. Back off beyond two cells
            // and it lowers; keep crowding
            // through the warning and the venom
            // jab lands, then he splash-flees.
            platypus.jab_cooldown =
                platypus.jab_cooldown.saturating_sub(1);
            if platypus.stage == PlatypusStage::Adult
                && platypus.male
                && platypus.fleeing == 0
                && platypus.hidden == 0
                && self.breeding_season()
            {
                let dist = manhattan(platypus.pos, head);
                if dist <= 1
                    && !sprinting
                    && platypus.jab_cooldown == 0
                {
                    if platypus.spur_telegraph == 0 {
                        self.telegraphs =
                            self.telegraphs.saturating_add(1);
                        events.push(
                            PlatypusEvent::SpurTelegraph {
                                species: platypus.species,
                            },
                        );
                    }
                    platypus.spur_telegraph = platypus
                        .spur_telegraph
                        .saturating_add(1);
                    if platypus.spur_telegraph
                        >= PLATYPUS_SPUR_TICKS
                    {
                        platypus.spur_telegraph = 0;
                        platypus.jab_cooldown =
                            PLATYPUS_PAID_COOLDOWN;
                        platypus.fleeing = PLATYPUS_FLEE_TICKS;
                        platypus.diving = 0;
                        platypus.chewing = 0;
                        platypus.pouch = 0;
                        self.jabs =
                            self.jabs.saturating_add(1);
                        events.push(PlatypusEvent::SpurJab {
                            species: platypus.species,
                            penalty: PLATYPUS_SPUR_PENALTY,
                        });
                    }
                } else if dist > 2 {
                    platypus.spur_telegraph = 0;
                }
            } else if platypus.spur_telegraph > 0
                && manhattan(platypus.pos, head) > 2
            {
                platypus.spur_telegraph = 0;
            }
            let idx = self.index(platypus.pos).unwrap_or(0);
            let depth = PlatypusFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                platypus.pos.x,
                platypus.pos.y,
                0x09B0 + u64::try_from(i).unwrap_or(0),
            );
            match platypus.stage {
                PlatypusStage::Eggs => {
                    if platypus.age >= PLATYPUS_EGG_TICKS {
                        platypus.stage = PlatypusStage::Puggle;
                        platypus.age = 0;
                        platypus.male = roll & 1 == 0;
                        // One or two puggles hatch in
                        // the nesting burrow — never
                        // quadruplets — as far as the
                        // population cap allows.
                        let mut clutch = 1u32;
                        if (roll >> 16).is_multiple_of(2)
                            && self.population.len()
                                + newborns.len()
                                < PLATYPUS_POPULATION_CAP
                        {
                            newborns.push(Platypus {
                                pos: platypus.pos,
                                species: platypus.species,
                                stage: PlatypusStage::Puggle,
                                male: (roll >> 17) & 1 == 0,
                                ..Platypus::default()
                            });
                            clutch += 1;
                        }
                        self.hatched =
                            self.hatched.saturating_add(clutch);
                        events.push(PlatypusEvent::Hatched {
                            species: platypus.species,
                            count: clutch,
                        });
                    }
                },
                PlatypusStage::Puggle => {
                    if platypus.age >= PLATYPUS_PUGGLE_TICKS {
                        platypus.stage = PlatypusStage::Juvenile;
                        platypus.age = 0;
                        self.emerged = self.emerged.saturating_add(1);
                        events.push(PlatypusEvent::Emerged {
                            species: platypus.species,
                        });
                    }
                },
                PlatypusStage::Juvenile => {
                    if platypus.age >= PLATYPUS_JUVENILE_TICKS
                        && adults_now < PLATYPUS_ADULT_CAP
                    {
                        platypus.stage = PlatypusStage::Adult;
                        platypus.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(platypus.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            platypus.species.mature_points()
                        } else {
                            0
                        };
                        events.push(PlatypusEvent::Matured {
                            species: platypus.species,
                            witnessed,
                            points,
                        });
                    }
                },
                PlatypusStage::Adult => {},
            }
            // The puggle stays by the burrow: if
            // it has wandered more than two cells
            // from the nearest nest or mother, it
            // paddles back toward her. Puggles
            // do not range.
            if platypus.stage == PlatypusStage::Puggle
                && let Some(&anchor) = anchors
                    .iter()
                    .min_by_key(|&&pos| {
                        manhattan(pos, platypus.pos)
                    })
                && manhattan(anchor, platypus.pos) > 2
                && self.ticks.is_multiple_of(PLATYPUS_STEP_TICKS)
            {
                platypus.pos = self.step_toward_cell(
                    platypus.pos,
                    anchor,
                    fields,
                );
            }
            // Diving by electricity: in creek
            // water an adult dives the bed with
            // eyes, ears, and nostrils shut, the
            // cheek pouches filling as it goes;
            // a full pouch surfaces into chewing,
            // bill working side to side. On the
            // moist bank it forages more rarely.
            if platypus.stage == PlatypusStage::Adult
                && self.is_foraging(&platypus)
            {
                if platypus.chewing > 0 {
                    platypus.chewing -= 1;
                    self.lay_track(platypus.pos, 5);
                    if platypus.chewing == 0 {
                        platypus.pouch = 0;
                        self.chews =
                            self.chews.saturating_add(1);
                    }
                } else if platypus.diving > 0 {
                    platypus.diving -= 1;
                    if platypus.diving.is_multiple_of(5) {
                        platypus.pouch = platypus
                            .pouch
                            .saturating_add(1)
                            .min(PLATYPUS_POUCH_MAX);
                    }
                    self.lay_slide(platypus.pos, 9);
                    self.lay_track(platypus.pos, 5);
                    if platypus.diving == 0 {
                        if platypus.pouch
                            >= PLATYPUS_POUCH_CHEW_MIN
                        {
                            platypus.chewing =
                                u32::from(platypus.pouch)
                                    * PLATYPUS_CHEW_TICKS;
                            events.push(
                                PlatypusEvent::Chewing {
                                    species: platypus.species,
                                    pouch: platypus.pouch,
                                },
                            );
                        } else {
                            platypus.pouch = 0;
                        }
                        if self.burrow_cells
                            < PLATYPUS_BURROW_CAP
                        {
                            self.lay_burrow(platypus.pos, 9);
                        }
                    }
                } else if ((1..=3).contains(&depth)
                    && roll.is_multiple_of(90))
                    || (depth == 0
                        && PlatypusFields::get(
                            fields.moisture,
                            idx,
                        ) >= 5
                        && PlatypusFields::get(
                            fields.density,
                            idx,
                        ) >= 3
                        && roll.is_multiple_of(300))
                {
                    platypus.diving = PLATYPUS_DIVE_TICKS;
                    platypus.pouch = 0;
                    self.dives = self.dives.saturating_add(1);
                    events.push(PlatypusEvent::Diving {
                        species: platypus.species,
                    });
                }
            }
            // Paddling: one slow cell every few
            // ticks toward better creek ground,
            // laying a track behind. Puggles stay
            // by the burrow; the hidden hold still.
            if self.is_foraging(&platypus)
                && platypus.diving == 0
                && platypus.chewing == 0
                && platypus.spur_telegraph == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % PLATYPUS_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(PLATYPUS_STEP_TICKS)
                {
                    let from = platypus.pos;
                    platypus.pos =
                        self.step_toward(platypus.pos, fields, roll);
                    if platypus.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(platypus.pos).unwrap_or(0);
                    if PlatypusFields::get(fields.density, here)
                        >= PLATYPUS_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_track(platypus.pos, 9);
                // A female seals eggs in a fresh
                // nesting burrow on the moist
                // bank, well away from any other
                // nest: platypuses are solitary.
                if platypus.stage == PlatypusStage::Adult
                    && !platypus.male
                    && self.breeding_season()
                    && depth <= 1
                    && PlatypusFields::get(fields.density, idx) >= 3
                    && PlatypusFields::get(fields.moisture, idx) >= 3
                    && roll.is_multiple_of(700)
                    && self.population.len() + newborns.len()
                        < PLATYPUS_POPULATION_CAP
                    && !self.population.iter().any(|other| {
                        other.stage == PlatypusStage::Eggs
                            && manhattan(other.pos, platypus.pos) < 6
                    })
                {
                    newborns.push(Platypus {
                        pos: platypus.pos,
                        species: platypus.species,
                        stage: PlatypusStage::Eggs,
                        ..Platypus::default()
                    });
                    self.clutches =
                        self.clutches.saturating_add(1);
                }
            }
            self.population[i] = platypus;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the creek.
        self.population.retain(|s| {
            s.stage != PlatypusStage::Adult
                || s.age < PLATYPUS_ADULT_TICKS
        });

        // Counts and the creek gathering.
        self.nests = 0;
        self.puggles = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.hidden_count = 0;
        self.fleeing_count = 0;
        self.diving_count = 0;
        self.chewing_count = 0;
        self.telegraphing_count = 0;
        for platypus in &self.population {
            match platypus.stage {
                PlatypusStage::Eggs => self.nests += 1,
                PlatypusStage::Puggle => {
                    self.puggles += 1;
                },
                PlatypusStage::Juvenile => self.juveniles += 1,
                PlatypusStage::Adult => self.adults += 1,
            }
            if platypus.stage != PlatypusStage::Eggs {
                if self.is_foraging(platypus) {
                    self.foraging += 1;
                }
                if platypus.hidden > 0 {
                    self.hidden_count += 1;
                }
                if platypus.fleeing > 0 {
                    self.fleeing_count += 1;
                }
                if platypus.diving > 0 {
                    self.diving_count += 1;
                }
                if platypus.chewing > 0 {
                    self.chewing_count += 1;
                }
                if platypus.spur_telegraph > 0 {
                    self.telegraphing_count += 1;
                }
            }
        }
        if self.out_together() >= PLATYPUS_CREEK_MIN
            && self.creek_cooldown == 0
        {
            self.creek_calls = self.creek_calls.saturating_add(1);
            self.creek_cooldown = PLATYPUS_CREEK_COOLDOWN;
            events.push(PlatypusEvent::Creek {
                foraging: self.out_together(),
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(PlatypusEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping company: quiet company three
        // to five cells from an out adult along
        // the bank, never sprinting, builds the
        // escort. Sprinting, crowding, or
        // wandering off resets it — company is
        // kept, not passed through.
        self.escorting = false;
        for i in 0..self.population.len() {
            let mut platypus = self.population[i];
            if platypus.stage != PlatypusStage::Adult
                || platypus.hidden > 0
                || platypus.fleeing > 0
            {
                continue;
            }
            let dist = manhattan(platypus.pos, head);
            if !sprinting
                && self.activity >= 300
                && (3..=5).contains(&dist)
            {
                platypus.escort =
                    platypus.escort.saturating_add(1);
                self.escorting = true;
                if platypus.escort >= PLATYPUS_ESCORT_TICKS {
                    platypus.escort = 0;
                    if self.escort_gate == 0 {
                        self.escort_gate = PLATYPUS_PAID_COOLDOWN;
                        let night_bonus = u32::from(
                            self.phase == SunPhase::Night
                                && self.activity >= 850,
                        ) * 4;
                        let points = PLATYPUS_ESCORT_POINTS
                            + platypus.species.reading_points()
                            + self
                                .out_together()
                                .min(6)
                                .saturating_sub(1)
                            + night_bonus;
                        self.escorts =
                            self.escorts.saturating_add(1);
                        self.escort_points = self
                            .escort_points
                            .saturating_add(points);
                        events.push(PlatypusEvent::Escort {
                            species: platypus.species,
                            foraging: self.out_together(),
                            points,
                            total: self.escorts,
                        });
                    }
                }
            } else if sprinting || !(3..=5).contains(&dist) {
                platypus.escort = 0;
            }
            self.population[i] = platypus;
        }

        // Electroreception: stand quietly
        // still two to five cells from a diving
        // or chewing adult and it reads your
        // field. Moving, sprinting, or crowding
        // resets the reading; one paid reading
        // per long while, however many bills
        // are sweeping at once.
        self.sensing = false;
        for i in 0..self.population.len() {
            let mut platypus = self.population[i];
            if platypus.stage != PlatypusStage::Adult
                || platypus.hidden > 0
                || platypus.fleeing > 0
            {
                continue;
            }
            let dist = manhattan(platypus.pos, head);
            let working = platypus.diving > 0
                || platypus.chewing > 0
                || self.is_foraging(&platypus);
            if working
                && self.head_still
                && !sprinting
                && self.activity >= 300
                && (2..=5).contains(&dist)
            {
                platypus.read_ticks =
                    platypus.read_ticks.saturating_add(1);
                self.sensing = true;
                if platypus.read_ticks >= PLATYPUS_READ_TICKS {
                    platypus.read_ticks = 0;
                    if self.reading_gate == 0 {
                        self.reading_gate =
                            PLATYPUS_PAID_COOLDOWN;
                        let dusk_bonus = u32::from(
                            matches!(
                                self.phase,
                                SunPhase::Dusk
                                    | SunPhase::Dawn
                            ) && self.activity >= 850,
                        ) * 4;
                        let points = PLATYPUS_READ_POINTS
                            + platypus.species.reading_points()
                            + self
                                .out_together()
                                .min(6)
                                .saturating_sub(1)
                            + dusk_bonus;
                        self.readings =
                            self.readings.saturating_add(1);
                        self.reading_points = self
                            .reading_points
                            .saturating_add(points);
                        events.push(PlatypusEvent::Reading {
                            species: platypus.species,
                            foraging: self.out_together(),
                            points,
                            total: self.readings,
                        });
                    }
                }
            } else if sprinting
                || !self.head_still
                || dist < 2
            {
                platypus.read_ticks = 0;
            }
            self.population[i] = platypus;
        }

        // Tracks and bank slides linger long
        // after the platypus has passed; burrow
        // mouths decay slowest of all. None of
        // them spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.track {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.slides {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(256) {
            for cell in &mut self.burrows {
                *cell = cell.saturating_sub(1);
            }
        }
        self.burrow_cells = 0;
        for &cell in &self.burrows {
            if cell >= 3 {
                self.burrow_cells =
                    self.burrow_cells.saturating_add(1);
            }
        }
        self.head_slide = self.slide_at(head);
        self.head_burrow = self.burrow_at(head);
        if self.head_slide >= PLATYPUS_BURROW_MIN {
            self.burrow_ticks = self.burrow_ticks.saturating_add(1);
            if !self.was_on_slide {
                events.push(PlatypusEvent::SlideHit {
                    strength: self.head_slide,
                });
            }
            self.was_on_slide = true;
        } else {
            self.was_on_slide = false;
        }
        self.track_cells = 0;
        for &cell in &self.track {
            if cell >= 3 {
                self.track_cells =
                    self.track_cells.saturating_add(1);
            }
        }
        self.head_track = self.track_at(head);
        if self.head_track >= PLATYPUS_TRACK_MIN {
            self.track_ticks = self.track_ticks.saturating_add(1);
        }
        if self.head_slide >= PLATYPUS_TRACK_MIN {
            self.slide_ticks =
                self.slide_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_diving =
            self.peak_diving.max(self.diving_count);
        self.peak_chewing =
            self.peak_chewing.max(self.chewing_count);
        self.peak_hidden =
            self.peak_hidden.max(self.hidden_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward better creek
    /// ground, hash-jittered so the creek
    /// does not move in lockstep. Never into
    /// deep water or flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &PlatypusFields<'_>,
        roll: u64,
    ) -> Point {
        let mut best = from;
        let mut best_score = i64::MIN;
        for (step, (dx, dy)) in [
            (0i32, 0i32),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
        ]
        .iter()
        .enumerate()
        {
            let nx = i32::from(from.x) + dx;
            let ny = i32::from(from.y) + dy;
            if nx < 1 || ny < 1 {
                continue;
            }
            let (Ok(nx), Ok(ny)) =
                (u16::try_from(nx), u16::try_from(ny))
            else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let Some(idx) = self.index(point) else {
                continue;
            };
            if PlatypusFields::get(fields.flame, idx) > 0
                || PlatypusFields::get(fields.depth, idx) >= 4
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx)) * 3
                + i64::from(PlatypusFields::get(fields.density, idx))
                + jitter;
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One-line state for HUD/narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "cold-water torpor";
        }
        if self.activity < 150 {
            return "asleep in the burrow";
        }
        if self.telegraphing_count > 0 {
            return "spur telegraphed";
        }
        if self.fleeing_count > 0 {
            return "splash-fleeing";
        }
        if self.sensing {
            return "reading your field";
        }
        if self.chewing_count > 0 {
            return "chewing at the surface";
        }
        if self.diving_count > 0 {
            return "diving by electricity";
        }
        if self.hidden_count > 0 {
            return "hidden in the burrow";
        }
        if self.escorting {
            return "keeping company";
        }
        if self.out_together() >= PLATYPUS_CREEK_MIN {
            return "sharing the creek";
        }
        if self.foraging > 0 {
            return "paddling the creek";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: leaping (`⇈`,
    /// straight up) over rolled (`⊚`, closed
    /// ball) over digging over adult over
    /// juvenile over pup over den over burrow
    /// mouth over dug ground over track.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.fleeing > 0 {
                return Some('≋');
            }
            if s.hidden > 0 {
                return Some('⌂');
            }
            if s.diving > 0 {
                return Some('◍');
            }
            if s.spur_telegraph > 0 {
                return Some('⚠');
            }
            if s.chewing > 0 {
                return Some('◎');
            }
            return Some(match s.stage {
                PlatypusStage::Adult => 'P',
                PlatypusStage::Juvenile => 'p',
                PlatypusStage::Puggle => '∴',
                PlatypusStage::Eggs => '○',
            });
        }
        if self.burrow_at(point) >= PLATYPUS_BURROW_MIN {
            return Some('◌');
        }
        if self.slide_at(point) >= PLATYPUS_TRACK_MIN {
            return Some('∶');
        }
        if self.track_at(point) >= PLATYPUS_TRACK_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            if s.fleeing > 0 {
                return Some((250, 240, 210));
            }
            if s.hidden > 0 {
                return Some((215, 195, 165));
            }
            return Some(match s.stage {
                PlatypusStage::Adult => s.species.color(),
                PlatypusStage::Juvenile => (150, 110, 80),
                PlatypusStage::Puggle => (190, 150, 115),
                PlatypusStage::Eggs => (120, 95, 65),
            });
        }
        if self.burrow_at(point) >= PLATYPUS_BURROW_MIN {
            return Some((85, 65, 45));
        }
        if self.slide_at(point) >= PLATYPUS_TRACK_MIN {
            return Some((175, 145, 100));
        }
        if self.track_at(point) >= PLATYPUS_TRACK_MIN {
            return Some((140, 115, 85));
        }
        None
    }

    /// Web/screenshot wash: coat colour over
    /// an adult, dark burrow mouths, pale bank
    /// slides where it hauled out. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.fleeing > 0 {
                return Some(((250, 240, 210), 0.55));
            }
            if s.hidden > 0 {
                return Some(((215, 195, 165), 0.5));
            }
            return Some(match s.stage {
                PlatypusStage::Adult => (s.species.color(), 0.4),
                PlatypusStage::Juvenile => ((150, 110, 80), 0.28),
                PlatypusStage::Puggle => {
                    ((190, 150, 115), 0.22)
                },
                PlatypusStage::Eggs => ((120, 95, 65), 0.2),
            });
        }
        let burrows = self.burrow_at(point);
        if burrows >= 3 {
            return Some((
                (85, 65, 45),
                f32::from(burrows).mul_add(0.045, 0.05),
            ));
        }
        let dug = self.slide_at(point);
        if dug >= 3 {
            return Some((
                (175, 145, 100),
                f32::from(dug).mul_add(0.03, 0.04),
            ));
        }
        let track = self.track_at(point);
        if track >= 3 {
            return Some((
                (140, 115, 85),
                f32::from(track).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "platypus {} · {} adult · {} out · {} diving · {} chewing · {} juvenile · {} puggle · {} nest [F12]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.diving_count,
            self.chewing_count,
            self.juveniles,
            self.puggles,
            self.nests,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.readings >= 2
            && self.escorts >= 1
            && self.creek_calls >= 1
        {
            "Bill Keeper"
        } else if self.readings >= 2 || self.escorts >= 2 {
            "Billwise"
        } else if self.readings >= 1 {
            "Field Reader"
        } else if self.escorts >= 1 {
            "Bank Companion"
        } else if self.creek_calls >= 1 || self.matured >= 2 {
            "Creek Watcher"
        } else if self.matured >= 1 || self.hatched >= 1 {
            "Burrow Spotter"
        } else {
            "Creek Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "platypus: {} matured ({} witnessed), {} hatched, {} emerged, {} clutch(es), {} forage(s), {} step(s), {} creek gathering(s), {} reading(s) +{} pts, {} escort(s) +{} pts, {} dive(s), {} chew(s), {} splash-flee(s) ({} startled, {} resurfacing(s), {} burrowed), {} spur telegraph(s), {} jab(s), {} torpor(s), {} track tick(s), {} slide tick(s), {} burrow tick(s), peak {} adult / {} out / {} diving / {} chewing / {} hidden — {}",
            self.matured,
            self.witnessed,
            self.hatched,
            self.emerged,
            self.clutches,
            self.forages,
            self.steps,
            self.creek_calls,
            self.readings,
            self.reading_points,
            self.escorts,
            self.escort_points,
            self.dives,
            self.chews,
            self.splash_flees,
            self.startled,
            self.resurfacings,
            self.burrowed,
            self.telegraphs,
            self.jabs,
            self.torpors,
            self.track_ticks,
            self.slide_ticks,
            self.burrow_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_diving,
            self.peak_chewing,
            self.peak_hidden,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// platypus fields if they are stale.
    pub fn ensure_platypus(&mut self) {
        self.ensure_armadillo();
        self.platypus
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the platypus marks (F1), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_platypus_view(&mut self) -> bool {
        self.ensure_platypus();
        let view = self.platypus.toggle_view();
        self.emit_audio(AudioEvent::Platypus {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Platypus,
            if view {
                format!(
                    "Platypus view on: {}, {} adult(s) ({} out, {} diving, {} chewing), {} juvenile(s), {} puggle(s), {} nest(s); stand quietly still near a diving platypus and it reads your field — sprinting splash-flees it, and a crowded breeding male telegraphs his venom spur",
                    self.platypus.display_state(),
                    self.platypus.adults,
                    self.platypus.foraging,
                    self.platypus.diving_count,
                    self.platypus.chewing_count,
                    self.platypus.juveniles,
                    self.platypus.puggles,
                    self.platypus.nests,
                )
            } else {
                "Platypus view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Platypus: creek marks {} (F12 toggles; eggs hatch one or two puggles in the nesting burrow, adults dive by electricity and chew at the surface, stillness earns a reading, crowding a breeding male earns the spur).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Platypus tick (see `platypus.rs`): the
    /// lifecycle and creek over the final
    /// flora and water. Runs after armadillo,
    /// before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every platypus event narrated"
    )]
    pub fn update_platypus(&mut self) {
        if self.state != GameState::Playing
            || !PlatypusEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_platypus();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = PlatypusFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.platypus.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Bank slides and tracks under the head
        // are soft going: a little stamina back.
        if self.platypus.head_slide >= PLATYPUS_TRACK_MIN
            || self.platypus.head_track >= PLATYPUS_TRACK_MIN
        {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                PlatypusEvent::Matured {
                    species,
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
                            format!("platypus +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew up somewhere in the cover",
                                species.name()
                            )
                        },
                    );
                },
                PlatypusEvent::Creek { foraging } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "platypus CREEK".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "{foraging} solitary platypuses share the creek at once"
                        ),
                    );
                },
                PlatypusEvent::Reading {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("platypus READING +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "You stood quietly still and the {} read your electric field, +{points} points ({foraging} out, {total} reading(s) this run)",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::Escort {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("platypus ESCORT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "You kept company with the {} along the bank, +{points} points ({foraging} out, {total} escort(s) this run)",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::SplashFlee { count } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "platypus SPLASH-FLED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "{count} platypus(es) splash-fled for the burrow; sprinting through pays nothing — stand still next time and let it read your field"
                        ),
                    );
                },
                PlatypusEvent::Burrowed { species } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "platypus BURROWED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "The {} reached its burrow and vanished; crowding the mouth keeps it hidden",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::Resurfaced { species } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "The {} resurfaced and paddles on",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::Diving { species } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 4,
                        detail: species.bill_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "A {} dives the creek bed by electricity, eyes and ears shut",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::SlideHit { strength } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        "You crossed an platypus burrow mouth; the dug field is soft going"
                            .to_string(),
                    );
                },
                PlatypusEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "{count} platypus(es) sink into cold-water torpor; frost is dangerous for them and recovery is long"
                        ),
                    );
                },
                PlatypusEvent::Chewing { species, pouch } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 4,
                        detail: pouch.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "The {} surfaces with a full cheek pouch ({pouch}) and chews, bill sweeping side to side; stand still and it may read your field",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::SpurTelegraph { species } => {
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 2,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "SPUR TELEGRAPHED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "The breeding {} lifts his venom spur in warning; back off now",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::SpurJab { species, penalty } => {
                    self.score =
                        self.score.saturating_sub(penalty);
                    self.momentum.stamina =
                        (self.momentum.stamina - 15.0).max(0.0);
                    self.emit_audio(AudioEvent::Platypus {
                        moment: 2,
                        detail: 14,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("SPUR JAB -{penalty}"),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Platypus,
                        format!(
                            "You crowded through the telegraph and the {} jabbed you with his venom spur, -{penalty} points",
                            species.name()
                        ),
                    );
                },
                PlatypusEvent::Hatched { .. }
                | PlatypusEvent::Emerged { .. } => {},
            }
        }
    }
}
