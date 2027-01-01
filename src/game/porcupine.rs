//! Porcupine Engine: the hollow log finally
//! bristles.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): opossums played dead, skunks
//! stamped, hedgehogs curled — and `porcupine`
//! appeared in no engine. Nothing raised a
//! crest of quills and backed tail-first toward
//! a sprinter, no porcupette stayed soft-quilled
//! beside its hollow log, nothing gnawed bark
//! and cambium off the dense flora, and no
//! prickle rattled through the night woods.
//!
//! The Porcupine Engine puts the warning in:
//!
//! * **A whole lifecycle in hollow-log dens.**
//!   Dens bear porcupettes, soft-quilled and
//!   staying within a couple of cells of the den
//!   or their mother, who harden into juveniles
//!   and lumber as adults. Five species, from
//!   the North American porcupine to the rare
//!   Philippine porcupine, each with its own
//!   coat and quill-rattle pitch.
//! * **Nocturnal, and torpid in frost.**
//!   Porcupines come out at dusk, night, and
//!   dawn (four or more out together are a
//!   prickle — the real collective noun), sleep
//!   by day in the log, and sink into frost
//!   torpor.
//! * **Quill defence, not flight.** Sprint
//!   within two cells of an adult, or crowd it,
//!   and it does not run: it **bristles**,
//!   crest up, and backs **tail-first** toward
//!   the threat, presenting the quilled end.
//!   Keep crowding or sprinting adjacent through
//!   the grace window and quills **shed** into
//!   the surrounding cells — a decaying quill
//!   field that drains stamina underfoot — and
//!   the porcupine cannot bristle again until
//!   the quills regrow. Back off, or wait
//!   quietly three to five cells away until the
//!   quills lower, and the **respect** pays
//!   manners points, one paid respect per long
//!   while so the warning cannot be farmed.
//! * **Keeping company is a verb.** Stay three
//!   to five cells from an out adult, never
//!   sprinting, and the **escort** pays points
//!   scaled by the prickle, with a bonus at
//!   full night. Sprinting through pays
//!   nothing and resets the company; one paid
//!   escort per long while.
//! * **Bark gnawing.** Adults gnaw bark and
//!   cambium in dense flora, leaving **gnawed
//!   cells**, shed-quill litter, and track
//!   trails (gnawed ground gives a little
//!   stamina back; fresh quills do the
//!   opposite).
//! * **Visible.** Adults, juveniles,
//!   porcupettes, dens, the bristled, gnawing,
//!   quills, gnawed bark, and tracks paint in
//!   terminal, web, and screenshot; F11 toggles
//!   them, and the HUD segment reports the
//!   population by stage and how many are out,
//!   bristled, and gnawing.
//!
//! Pure arithmetic over water depth, flora
//! density and moisture, flame, sun phase, and
//! front: the same woods always lumber the
//! same porcupines, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most porcupines (all stages) alive at once.
pub const PORCUPINE_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const PORCUPINE_ADULT_CAP: usize = 8;
/// Ticks a den gestates in the hollow log.
pub const PORCUPINE_DEN_TICKS: u32 = 500;
/// Ticks a porcupette stays soft-quilled by
/// the den before it ranges as a juvenile.
pub const PORCUPINE_PORCUPETTE_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const PORCUPINE_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const PORCUPINE_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell lumbers: unhurried.
pub const PORCUPINE_STEP_TICKS: u64 = 2;
/// Quiet ticks three-to-five cells from a
/// bristled adult that earn the respect payout
/// when its quills lower.
pub const PORCUPINE_RESPECT_TICKS: u32 = 50;
/// Quiet ticks keeping company three-to-five
/// cells from an out adult that earn the
/// escort payout.
pub const PORCUPINE_ESCORT_TICKS: u32 = 120;
/// Porcupines out together that make a prickle.
pub const PORCUPINE_PRICKLE_MIN: u32 = 4;
/// Ticks between prickle announcements.
pub const PORCUPINE_PRICKLE_COOLDOWN: u32 = 900;
/// Ticks a bristled adult holds its crest up
/// while the snake waits at a respectful
/// distance. Leaving altogether lowers the
/// quills sooner.
pub const PORCUPINE_BRISTLE_TICKS: u32 = 90;
/// Threatening ticks inside the bristle grace
/// window — crowding, or sprinting adjacent —
/// before quills shed into the ground.
pub const PORCUPINE_BRISTLE_GRACE_TICKS: u32 = 25;
/// Track strength that rewards the head.
pub const PORCUPINE_TRACK_MIN: u8 = 4;
/// Flora density worth gnawing.
pub const PORCUPINE_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / track a cell holds.
pub const PORCUPINE_MAX: u8 = 9;
/// Ticks an adult spends gnawing bark and
/// cambium in dense flora.
pub const PORCUPINE_GNAW_TICKS: u32 = 45;
/// Ticks until shed quills regrow enough to
/// bristle again: the warning is not a loop.
pub const PORCUPINE_REGROW_COOLDOWN: u32 = 600;
/// Quill strength that drains the head.
pub const PORCUPINE_QUILL_MIN: u8 = 4;
/// Base points for one respect paid when the
/// quills lower, before species and prickle
/// scaling.
pub const PORCUPINE_RESPECT_POINTS: u32 = 8;
/// Base points for one escort kept beside an
/// out adult, before species and prickle
/// scaling.
pub const PORCUPINE_ESCORT_POINTS: u32 = 6;
/// Ticks between paid respects, and between
/// paid escorts: manners, not farming.
pub const PORCUPINE_PAID_COOLDOWN: u32 = 900;

/// The five species of the prickle, common to
/// rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum PorcupineSpecies {
    #[default]
    NorthAmerican,
    Crested,
    IndianCrested,
    PrehensileTailed,
    Philippine,
}

impl PorcupineSpecies {
    pub const ALL: [Self; 5] = [
        Self::NorthAmerican,
        Self::Crested,
        Self::IndianCrested,
        Self::PrehensileTailed,
        Self::Philippine,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NorthAmerican => "North American porcupine",
            Self::Crested => "crested porcupine",
            Self::IndianCrested => "Indian crested porcupine",
            Self::PrehensileTailed => {
                "prehensile-tailed porcupine"
            },
            Self::Philippine => "Philippine porcupine",
        }
    }

    /// Coat colour (r, g, b): dark browns and
    /// black, pale quill tips on the crested
    /// kinds.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::NorthAmerican => (105, 82, 58),
            Self::Crested => (70, 58, 48),
            Self::IndianCrested => (88, 70, 52),
            Self::PrehensileTailed => (130, 102, 72),
            Self::Philippine => (58, 48, 42),
        }
    }

    /// Quill-rattle pitch as a MIDI-ish note: the
    /// Philippine rattles high, the crested low.
    #[must_use]
    pub const fn rattle_note(self) -> u8 {
        match self {
            Self::NorthAmerican => 60,
            Self::Crested => 52,
            Self::IndianCrested => 56,
            Self::PrehensileTailed => 64,
            Self::Philippine => 72,
        }
    }

    /// Points one respect paid beside this
    /// species earns before prickle scaling.
    #[must_use]
    pub const fn respect_points(self) -> u32 {
        match self {
            Self::NorthAmerican => 6,
            Self::Crested => 8,
            Self::IndianCrested => 10,
            Self::PrehensileTailed => 12,
            Self::Philippine => 18,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.respect_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Philippine,
            1..=3 => Self::PrehensileTailed,
            4..=7 => Self::IndianCrested,
            8..=12 => Self::Crested,
            _ => Self::NorthAmerican,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum PorcupineStage {
    #[default]
    Den,
    Porcupette,
    Juvenile,
    Adult,
}

impl PorcupineStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Den => "den",
            Self::Porcupette => "porcupette",
            Self::Juvenile => "juvenile",
            Self::Adult => "porcupine",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Porcupine {
    pub pos: Point,
    pub species: PorcupineSpecies,
    pub stage: PorcupineStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left with quills raised; respectful
    /// distance runs it down, leaving runs it
    /// down faster, threatening holds it up
    /// until quills shed.
    pub bristled: u32,
    /// Threatening ticks counted inside this
    /// bristle's grace window.
    pub provoked: u32,
    /// Whether it has already backed tail-first
    /// toward the threat in this bristle.
    pub presented: bool,
    /// Ticks until the quills regrow enough to
    /// bristle again.
    pub regrow_cooldown: u32,
    /// Quiet ticks the head has waited three to
    /// five cells away while this adult bristles.
    pub respect: u32,
    /// Quiet ticks the head has kept company
    /// three to five cells from this out adult.
    pub escort: u32,
    /// Ticks left gnawing bark and cambium.
    pub gnawing: u32,
}

/// Landscape snapshots one porcupine tick reads.
#[derive(Clone, Copy)]
pub struct PorcupineFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl PorcupineFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Gnawing strength of one cell.
///
/// Dense flora is home — bark and cambium
/// country with hollow logs to den in. Open
/// water and flame are not, the shallow shore
/// is crossed but not lived in, and dry bare
/// ground is a desert a porcupine crosses only
/// at night. Bark matters more than wetness,
/// so moisture counts for less than it does
/// for the fruit-snufflers.
#[must_use]
pub fn porcupine_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge_bonus = if depth == 1 { -1 } else { 0 };
    let score = i32::from(density)
        + i32::from(moisture) / 3
        + edge_bonus
        - 1;
    u8::try_from(score.clamp(0, i32::from(PORCUPINE_MAX)))
        .unwrap_or(PORCUPINE_MAX)
}

/// How readily the prickle comes out, permille.
///
/// Night brings everyone out, dusk and dawn
/// keep them lumbering, leaf-fall fattens
/// them, midday is for sleeping in the log,
/// and frost sends them into torpor.
#[must_use]
pub const fn porcupine_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 1_000,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Rain => 750,
        Front::Gale => 450,
        Front::Heatwave => 400,
        Front::Storm => 250,
        Front::Snowfall => 200,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dusk => 900,
        SunPhase::Night => 1_000,
        SunPhase::Dawn => 700,
        SunPhase::Day => 60,
    };
    front_share * phase_share / 1_000
}

/// Something the porcupine engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PorcupineEvent {
    /// A den litter born.
    Born { species: PorcupineSpecies },
    /// A porcupette ranged out of the den.
    Weaned { species: PorcupineSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: PorcupineSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough porcupines out to make a prickle.
    Prickle { foraging: u32 },
    /// Respect paid when the quills lowered.
    Respect {
        species: PorcupineSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// An escort kept beside an out adult paid.
    Escort {
        species: PorcupineSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// A sprinter or crowder raised quills.
    Bristle { count: u32 },
    /// Frost sent the prickle into torpor.
    Torpor { count: u32 },
    /// An adult started gnawing bark.
    Gnawing { species: PorcupineSpecies },
    /// Raised quills lowered again (`points` is
    /// the respect payout, 0 when no respect was
    /// kept or the gate was shut).
    Lowered {
        species: PorcupineSpecies,
        points: u32,
    },
    /// Provoked past the grace window: quills
    /// shed into the surrounding cells.
    QuillsShed { species: PorcupineSpecies },
    /// The head crossed fresh shed quills.
    QuillHit { strength: u8 },
}

/// The prickle's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus prickle/respect/escort latches, like neighbouring engines"
)]
#[serde(default)]
pub struct PorcupineEngine {
    /// Porcupine marks visible (F11 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Gnawing strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Track strength per cell, laid by
    /// lumbering porcupines and fading very
    /// slowly.
    pub track: Vec<u8>,
    /// Gnawed strength per cell, laid where
    /// adults stripped bark and fading slowly.
    pub gnawed: Vec<u8>,
    /// Shed-quill strength per cell, scattered
    /// when a bristle is provoked past its grace
    /// window (weak litter where adults gnaw)
    /// and decaying where it fell.
    pub quills: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Porcupine>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub dens: u32,
    pub porcupettes: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Porcupines currently out lumbering.
    pub foraging: u32,
    /// Adults currently bristled, quills up.
    pub bristled_count: u32,
    /// Adults currently gnawing bark.
    pub gnawing_count: u32,
    /// Whether respect is building beside the head.
    pub respecting: bool,
    /// Whether an escort is building beside the head.
    pub escorting: bool,
    /// Track strength under the head.
    pub head_track: u8,
    /// Gnawed strength under the head.
    pub head_gnawed: u8,
    /// Shed-quill strength under the head.
    pub head_quills: u8,
    /// Quilled cells as of the last tick.
    pub quill_cells: u32,
    /// Gnawing cells as of the last tick.
    pub habitat_cells: u32,
    /// Tracked cells as of the last tick.
    pub track_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub weaned: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub forages: u32,
    pub steps: u32,
    pub prickles: u32,
    pub respects: u32,
    pub respect_points: u32,
    pub escorts: u32,
    pub escort_points: u32,
    pub bristles: u32,
    pub startled: u32,
    pub torpors: u32,
    pub track_ticks: u32,
    pub gnawed_ticks: u32,
    pub quill_ticks: u32,
    pub gnaws: u32,
    pub lowerings: u32,
    pub sheds: u32,
    pub peak_gnawing: u32,
    pub peak_bristled: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    prickle_cooldown: u32,
    was_out: bool,
    bristle_cooldown: u32,
    /// Anti-farm gates: one paid respect and one
    /// paid escort per long while, however many
    /// bristle or lumber at once.
    respect_gate: u32,
    escort_gate: u32,
    was_quilled: bool,
}

impl Default for PorcupineEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            track: Vec::new(),
            gnawed: Vec::new(),
            quills: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            dens: 0,
            porcupettes: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            bristled_count: 0,
            gnawing_count: 0,
            respecting: false,
            escorting: false,
            head_track: 0,
            head_gnawed: 0,
            head_quills: 0,
            quill_cells: 0,
            habitat_cells: 0,
            track_cells: 0,
            ticks: 0,
            born: 0,
            weaned: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            forages: 0,
            steps: 0,
            prickles: 0,
            respects: 0,
            respect_points: 0,
            escorts: 0,
            escort_points: 0,
            bristles: 0,
            startled: 0,
            torpors: 0,
            track_ticks: 0,
            gnawed_ticks: 0,
            quill_ticks: 0,
            gnaws: 0,
            lowerings: 0,
            sheds: 0,
            peak_gnawing: 0,
            peak_bristled: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            prickle_cooldown: 0,
            was_out: false,
            bristle_cooldown: 0,
            respect_gate: 0,
            escort_gate: 0,
            was_quilled: false,
        }
    }
}

/// Deterministic cell hash: same woods,
/// same prickle.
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

impl PorcupineEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding
    /// population re-seeded on the next tick's
    /// real gnawing ground.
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
        self.gnawed = vec![0; cells];
        self.quills = vec![0; cells];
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
    pub fn gnawed_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.gnawed.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn quills_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.quills.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, bristled or gnawing).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point)
            .is_some_and(|s| s.stage == PorcupineStage::Adult)
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Porcupine> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                PorcupineStage::Adult => 3,
                PorcupineStage::Juvenile => 2,
                PorcupineStage::Porcupette => 1,
                PorcupineStage::Den => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: PorcupineSpecies,
        stage: PorcupineStage,
    ) {
        if self.population.len() < PORCUPINE_POPULATION_CAP {
            self.population.push(Porcupine {
                pos,
                species,
                stage,
                ..Porcupine::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &PorcupineFields<'_>, idx: usize) -> u8 {
        porcupine_habitat_strength(
            PorcupineFields::get(fields.depth, idx),
            PorcupineFields::get(fields.moisture, idx),
            PorcupineFields::get(fields.density, idx),
            PorcupineFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the
    /// real gnawing ground: adults and juveniles
    /// under the flora, porcupettes and dens in
    /// the dense flora — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the
    /// densest flora stands in for the woods.
    fn seed_population(&mut self, fields: &PorcupineFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the woods.
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        PorcupineFields::get(fields.density, idx)
                            .saturating_add(
                                PorcupineFields::get(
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
            (PorcupineStage::Adult, 5usize),
            (PorcupineStage::Juvenile, 2),
            (PorcupineStage::Porcupette, 2),
            (PorcupineStage::Den, 1),
        ];
        let mut cursor = 0usize;
        for (stage, want) in stages {
            let mut placed = 0usize;
            while placed < want && cursor < ranked.len() {
                let idx = ranked[cursor].1;
                cursor += 5; // stride: spread the founders
                let point = self.point_of(idx);
                if self
                    .population
                    .iter()
                    .any(|s| manhattan(s.pos, point) < 3)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x09B1);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Porcupine {
                    pos: point,
                    species: PorcupineSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Porcupine::default()
                });
                placed += 1;
            }
        }
    }
}

impl PorcupineEngine {
    fn lay_track(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.track.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PORCUPINE_MAX));
        }
    }

    fn lay_gnawed(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.gnawed.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PORCUPINE_MAX));
        }
    }

    fn lay_quills(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.quills.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PORCUPINE_MAX));
        }
    }

    /// Quills shed when a bristle is provoked
    /// past its grace window: a small diamond,
    /// strongest at the body, decaying where
    /// they fell. Fresh quills underfoot drain
    /// stamina until they weather away.
    fn quill_patch(&mut self, from: Point) {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let dist = dx.unsigned_abs() + dy.unsigned_abs();
                if dist > 1 {
                    continue;
                }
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
                let strength = if dist == 0 { 9 } else { 5 };
                self.lay_quills(point, strength);
            }
        }
    }

    /// Whether this porcupine is out lumbering
    /// right now: grown past the den, not
    /// bristled, and the weather kind. A bristled
    /// porcupine holds its ground; a porcupette
    /// stays by the log instead of ranging.
    const fn is_foraging(&self, porcupine: &Porcupine) -> bool {
        matches!(
            porcupine.stage,
            PorcupineStage::Juvenile | PorcupineStage::Adult
        ) && porcupine.bristled == 0
            && self.activity >= 300
    }

    /// Porcupines out together right now:
    /// lumbering plus bristled where they stand.
    const fn out_together(&self) -> u32 {
        self.foraging + self.bristled_count
    }

    /// One step that reduces the distance to a
    /// target cell (tail-first backing toward a
    /// threat, a porcupette returning to its
    /// anchor). Never into open water or flame.
    fn step_toward_cell(
        &self,
        from: Point,
        target: Point,
        fields: &PorcupineFields<'_>,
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
            if PorcupineFields::get(fields.flame, idx) > 0
                || PorcupineFields::get(fields.depth, idx) >= 2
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

    /// One porcupine tick: refresh the gnawing
    /// ground, raise and lower quills, age every
    /// stage, lumber / gnaw / lay dens, settle
    /// respect and escort, fade the fields.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: prickle, lifecycle, bristle, respect, escort"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &PorcupineFields<'_>,
    ) -> Vec<PorcupineEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = porcupine_activity_permille(phase, front);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the gnawing ground.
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
        self.prickle_cooldown =
            self.prickle_cooldown.saturating_sub(1);
        self.bristle_cooldown =
            self.bristle_cooldown.saturating_sub(1);
        self.respect_gate = self.respect_gate.saturating_sub(1);
        self.escort_gate = self.escort_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Quill defence: sprinting within two
        // cells of an adult, or crowding it, does
        // not scatter it — it bristles and backs
        // tail-first toward the threat, presenting
        // the quilled end. One whose quills are
        // still regrowing cannot bristle yet, and
        // a sleeping porcupine in the log does not
        // perform for a daytime sprinter.
        let mut bristling_now = 0u32;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut porcupine = self.population[i];
                if porcupine.stage != PorcupineStage::Adult
                    || porcupine.bristled > 0
                    || porcupine.regrow_cooldown > 0
                {
                    continue;
                }
                let dist = manhattan(porcupine.pos, head);
                if dist <= 1 || (sprinting && dist <= 2) {
                    porcupine.bristled = PORCUPINE_BRISTLE_TICKS;
                    porcupine.provoked = 0;
                    porcupine.respect = 0;
                    porcupine.escort = 0;
                    porcupine.gnawing = 0;
                    porcupine.presented = true;
                    if dist > 1 {
                        // Back tail-first toward the
                        // threat: the quilled end
                        // leads, the head stays away.
                        porcupine.pos = self.step_toward_cell(
                            porcupine.pos,
                            head,
                            fields,
                        );
                    }
                    bristling_now = bristling_now.saturating_add(1);
                }
                self.population[i] = porcupine;
            }
            if bristling_now > 0 {
                self.startled =
                    self.startled.saturating_add(bristling_now);
                if self.bristle_cooldown == 0 {
                    self.bristles = self.bristles.saturating_add(1);
                    self.bristle_cooldown = 240;
                    events.push(PorcupineEvent::Bristle {
                        count: bristling_now,
                    });
                }
            }
        }

        // Lifecycle and lumbering behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == PorcupineStage::Adult)
            .count();
        let mut newborns: Vec<Porcupine> = Vec::new();
        // Where the dens and adults are, so
        // porcupettes can stay by the log or
        // their mother.
        let anchors: Vec<Point> = self
            .population
            .iter()
            .filter(|s| {
                matches!(
                    s.stage,
                    PorcupineStage::Den | PorcupineStage::Adult
                )
            })
            .map(|s| s.pos)
            .collect();
        self.respecting = false;
        for i in 0..self.population.len() {
            let mut porcupine = self.population[i];
            porcupine.age = porcupine.age.saturating_add(1);
            porcupine.regrow_cooldown =
                porcupine.regrow_cooldown.saturating_sub(1);
            // A bristle resolves two ways. Threaten
            // it through the grace window —
            // crowding, or sprinting adjacent — and
            // quills shed into the ground, respect
            // wiped, regrowth owed. Wait quietly
            // three to five cells away and the
            // crest runs down until the quills
            // lower, paying respect; leave
            // altogether and they lower sooner,
            // unpaid.
            if porcupine.bristled > 0 {
                let dist = manhattan(porcupine.pos, head);
                let threatening =
                    dist <= 1 || (sprinting && dist <= 2);
                if threatening {
                    porcupine.provoked =
                        porcupine.provoked.saturating_add(1);
                    porcupine.respect = 0;
                    if porcupine.provoked
                        >= PORCUPINE_BRISTLE_GRACE_TICKS
                    {
                        porcupine.bristled = 0;
                        porcupine.provoked = 0;
                        porcupine.presented = false;
                        porcupine.regrow_cooldown =
                            PORCUPINE_REGROW_COOLDOWN;
                        self.sheds = self.sheds.saturating_add(1);
                        self.quill_patch(porcupine.pos);
                        events.push(PorcupineEvent::QuillsShed {
                            species: porcupine.species,
                        });
                    }
                } else {
                    if !sprinting && (3..=5).contains(&dist) {
                        porcupine.respect =
                            porcupine.respect.saturating_add(1);
                        self.respecting = true;
                    }
                    let step = if dist > 5 { 3 } else { 1 };
                    porcupine.bristled =
                        porcupine.bristled.saturating_sub(step);
                    if porcupine.bristled == 0 {
                        porcupine.presented = false;
                        porcupine.provoked = 0;
                        porcupine.regrow_cooldown =
                            PORCUPINE_REGROW_COOLDOWN / 2;
                        self.lowerings =
                            self.lowerings.saturating_add(1);
                        let mut points = 0;
                        if porcupine.respect
                            >= PORCUPINE_RESPECT_TICKS
                            && self.respect_gate == 0
                        {
                            self.respect_gate =
                                PORCUPINE_PAID_COOLDOWN;
                            let night_bonus = u32::from(
                                self.phase == SunPhase::Night
                                    && self.activity >= 850,
                            ) * 4;
                            points = PORCUPINE_RESPECT_POINTS
                                + porcupine.species.respect_points()
                                + self
                                    .out_together()
                                    .min(6)
                                    .saturating_sub(1)
                                + night_bonus;
                            self.respects =
                                self.respects.saturating_add(1);
                            self.respect_points = self
                                .respect_points
                                .saturating_add(points);
                            events.push(PorcupineEvent::Respect {
                                species: porcupine.species,
                                foraging: self.out_together(),
                                points,
                                total: self.respects,
                            });
                        }
                        porcupine.respect = 0;
                        events.push(PorcupineEvent::Lowered {
                            species: porcupine.species,
                            points,
                        });
                    }
                }
            }
            let idx = self.index(porcupine.pos).unwrap_or(0);
            let depth = PorcupineFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                porcupine.pos.x,
                porcupine.pos.y,
                0x09B0 + u64::try_from(i).unwrap_or(0),
            );
            match porcupine.stage {
                PorcupineStage::Den => {
                    if porcupine.age >= PORCUPINE_DEN_TICKS {
                        porcupine.stage = PorcupineStage::Porcupette;
                        porcupine.age = 0;
                        self.born = self.born.saturating_add(1);
                        events.push(PorcupineEvent::Born {
                            species: porcupine.species,
                        });
                    }
                },
                PorcupineStage::Porcupette => {
                    if porcupine.age >= PORCUPINE_PORCUPETTE_TICKS {
                        porcupine.stage = PorcupineStage::Juvenile;
                        porcupine.age = 0;
                        self.weaned = self.weaned.saturating_add(1);
                        events.push(PorcupineEvent::Weaned {
                            species: porcupine.species,
                        });
                    }
                },
                PorcupineStage::Juvenile => {
                    if porcupine.age >= PORCUPINE_JUVENILE_TICKS
                        && adults_now < PORCUPINE_ADULT_CAP
                    {
                        porcupine.stage = PorcupineStage::Adult;
                        porcupine.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(porcupine.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            porcupine.species.mature_points()
                        } else {
                            0
                        };
                        events.push(PorcupineEvent::Matured {
                            species: porcupine.species,
                            witnessed,
                            points,
                        });
                    }
                },
                PorcupineStage::Adult => {},
            }
            // The porcupette stays by the log: if
            // it has wandered more than two cells
            // from the nearest den or mother, it
            // shuffles back toward her. Soft
            // quills do not range.
            if porcupine.stage == PorcupineStage::Porcupette
                && let Some(&anchor) = anchors
                    .iter()
                    .min_by_key(|&&pos| {
                        manhattan(pos, porcupine.pos)
                    })
                && manhattan(anchor, porcupine.pos) > 2
                && self.ticks.is_multiple_of(PORCUPINE_STEP_TICKS)
            {
                porcupine.pos = self.step_toward_cell(
                    porcupine.pos,
                    anchor,
                    fields,
                );
            }
            // Bark gnawing: in dense flora an adult
            // strips bark and cambium, leaving
            // gnawed cells, weak shed-quill litter,
            // and a track trail.
            if porcupine.stage == PorcupineStage::Adult
                && self.is_foraging(&porcupine)
            {
                if porcupine.gnawing > 0 {
                    porcupine.gnawing -= 1;
                    self.lay_gnawed(porcupine.pos, 9);
                    self.lay_track(porcupine.pos, 5);
                    if roll.is_multiple_of(90) {
                        // A loose quill or two in the
                        // litter: below the strength
                        // that drains underfoot.
                        self.lay_quills(porcupine.pos, 2);
                    }
                } else if depth == 0
                    && PorcupineFields::get(fields.density, idx)
                        >= 4
                    && PorcupineFields::get(fields.moisture, idx)
                        >= 1
                    && roll.is_multiple_of(220)
                {
                    porcupine.gnawing = PORCUPINE_GNAW_TICKS;
                    self.gnaws = self.gnaws.saturating_add(1);
                    events.push(PorcupineEvent::Gnawing {
                        species: porcupine.species,
                    });
                }
            }
            // Lumbering: one slow cell every few
            // ticks toward denser bark country,
            // laying a track behind. Porcupettes
            // stay by the log; the bristled hold
            // their ground.
            if self.is_foraging(&porcupine)
                && porcupine.gnawing == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % PORCUPINE_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(PORCUPINE_STEP_TICKS)
                {
                    let from = porcupine.pos;
                    porcupine.pos =
                        self.step_toward(porcupine.pos, fields, roll);
                    if porcupine.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(porcupine.pos).unwrap_or(0);
                    if PorcupineFields::get(fields.density, here)
                        >= PORCUPINE_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_track(porcupine.pos, 9);
                // Tuck a den into a hollow log in
                // dense flora.
                if porcupine.stage == PorcupineStage::Adult
                    && depth == 0
                    && PorcupineFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < PORCUPINE_POPULATION_CAP
                {
                    newborns.push(Porcupine {
                        pos: porcupine.pos,
                        species: porcupine.species,
                        stage: PorcupineStage::Den,
                        ..Porcupine::default()
                    });
                    self.litters = self.litters.saturating_add(1);
                }
            }
            self.population[i] = porcupine;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the prickle.
        self.population.retain(|s| {
            s.stage != PorcupineStage::Adult
                || s.age < PORCUPINE_ADULT_TICKS
        });

        // Counts and the prickle.
        self.dens = 0;
        self.porcupettes = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.bristled_count = 0;
        self.gnawing_count = 0;
        for porcupine in &self.population {
            match porcupine.stage {
                PorcupineStage::Den => self.dens += 1,
                PorcupineStage::Porcupette => {
                    self.porcupettes += 1;
                },
                PorcupineStage::Juvenile => self.juveniles += 1,
                PorcupineStage::Adult => self.adults += 1,
            }
            if porcupine.stage != PorcupineStage::Den {
                if self.is_foraging(porcupine) {
                    self.foraging += 1;
                }
                if porcupine.bristled > 0 {
                    self.bristled_count += 1;
                }
                if porcupine.gnawing > 0 {
                    self.gnawing_count += 1;
                }
            }
        }
        if self.out_together() >= PORCUPINE_PRICKLE_MIN
            && self.prickle_cooldown == 0
        {
            self.prickles = self.prickles.saturating_add(1);
            self.prickle_cooldown = PORCUPINE_PRICKLE_COOLDOWN;
            events.push(PorcupineEvent::Prickle {
                foraging: self.out_together(),
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(PorcupineEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping company: respectful company
        // three to five cells from an out adult,
        // never sprinting, builds the escort that
        // pays scaled by the prickle. Sprinting,
        // crowding, or wandering off resets it —
        // company is kept, not passed through.
        self.escorting = false;
        for i in 0..self.population.len() {
            let mut porcupine = self.population[i];
            if porcupine.stage != PorcupineStage::Adult
                || porcupine.bristled > 0
            {
                continue;
            }
            let dist = manhattan(porcupine.pos, head);
            if !sprinting
                && self.activity >= 300
                && (3..=5).contains(&dist)
            {
                porcupine.escort =
                    porcupine.escort.saturating_add(1);
                self.escorting = true;
                if porcupine.escort >= PORCUPINE_ESCORT_TICKS {
                    porcupine.escort = 0;
                    if self.escort_gate == 0 {
                        self.escort_gate = PORCUPINE_PAID_COOLDOWN;
                        let night_bonus = u32::from(
                            self.phase == SunPhase::Night
                                && self.activity >= 850,
                        ) * 4;
                        let points = PORCUPINE_ESCORT_POINTS
                            + porcupine.species.respect_points()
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
                        events.push(PorcupineEvent::Escort {
                            species: porcupine.species,
                            foraging: self.out_together(),
                            points,
                            total: self.escorts,
                        });
                    }
                }
            } else if sprinting || !(3..=5).contains(&dist) {
                porcupine.escort = 0;
            }
            self.population[i] = porcupine;
        }

        // Tracks and gnawed bark linger long
        // after the prickle has passed; shed
        // quills weather away faster. None of
        // them spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.track {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.gnawed {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(6) {
            for cell in &mut self.quills {
                *cell = cell.saturating_sub(1);
            }
        }
        self.quill_cells = 0;
        for &cell in &self.quills {
            if cell >= 3 {
                self.quill_cells =
                    self.quill_cells.saturating_add(1);
            }
        }
        self.head_quills = self.quills_at(head);
        if self.head_quills >= PORCUPINE_QUILL_MIN {
            self.quill_ticks = self.quill_ticks.saturating_add(1);
            if !self.was_quilled {
                events.push(PorcupineEvent::QuillHit {
                    strength: self.head_quills,
                });
            }
            self.was_quilled = true;
        } else {
            self.was_quilled = false;
        }
        self.track_cells = 0;
        for &cell in &self.track {
            if cell >= 3 {
                self.track_cells =
                    self.track_cells.saturating_add(1);
            }
        }
        self.head_track = self.track_at(head);
        if self.head_track >= PORCUPINE_TRACK_MIN {
            self.track_ticks = self.track_ticks.saturating_add(1);
        }
        self.head_gnawed = self.gnawed_at(head);
        if self.head_gnawed >= PORCUPINE_TRACK_MIN {
            self.gnawed_ticks =
                self.gnawed_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_gnawing =
            self.peak_gnawing.max(self.gnawing_count);
        self.peak_bristled =
            self.peak_bristled.max(self.bristled_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward denser bark
    /// country, hash-jittered so the prickle
    /// does not move in lockstep. Never into
    /// open water or flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &PorcupineFields<'_>,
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
            if PorcupineFields::get(fields.flame, idx) > 0
                || PorcupineFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx)) * 3
                + i64::from(PorcupineFields::get(fields.density, idx))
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
            return "torpor";
        }
        if self.activity < 150 {
            return "asleep";
        }
        if self.respecting {
            return "respecting the quills";
        }
        if self.bristled_count > 0 {
            return "bristled";
        }
        if self.escorting {
            return "keeping company";
        }
        if self.gnawing_count > 0 {
            return "gnawing bark";
        }
        if self.out_together() >= PORCUPINE_PRICKLE_MIN {
            return "prickle";
        }
        if self.foraging > 0 {
            return "lumbering";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: bristled (`✳`,
    /// quills up) over gnawing over adult over
    /// juvenile over porcupette over den over
    /// shed quills over gnawed bark over track.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.bristled > 0 {
                return Some('✳');
            }
            if s.gnawing > 0 {
                return Some('∵');
            }
            return Some(match s.stage {
                PorcupineStage::Adult => 'P',
                PorcupineStage::Juvenile => 'p',
                PorcupineStage::Porcupette => '∴',
                PorcupineStage::Den => '⌂',
            });
        }
        if self.quills_at(point) >= PORCUPINE_QUILL_MIN {
            return Some('⁚');
        }
        if self.gnawed_at(point) >= PORCUPINE_TRACK_MIN {
            return Some('∵');
        }
        if self.track_at(point) >= PORCUPINE_TRACK_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            if s.bristled > 0 {
                return Some((235, 225, 200));
            }
            return Some(match s.stage {
                PorcupineStage::Adult => s.species.color(),
                PorcupineStage::Juvenile => (140, 115, 88),
                PorcupineStage::Porcupette => (190, 165, 130),
                PorcupineStage::Den => (95, 72, 48),
            });
        }
        if self.quills_at(point) >= PORCUPINE_QUILL_MIN {
            return Some((225, 215, 190));
        }
        if self.gnawed_at(point) >= PORCUPINE_TRACK_MIN {
            return Some((165, 130, 85));
        }
        if self.track_at(point) >= PORCUPINE_TRACK_MIN {
            return Some((125, 100, 72));
        }
        None
    }

    /// Web/screenshot wash: coat colour over an
    /// adult, shed quills where one was provoked,
    /// gnawed bark where it stripped. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.bristled > 0 {
                return Some(((235, 225, 200), 0.5));
            }
            return Some(match s.stage {
                PorcupineStage::Adult => (s.species.color(), 0.4),
                PorcupineStage::Juvenile => ((140, 115, 88), 0.28),
                PorcupineStage::Porcupette => {
                    ((190, 165, 130), 0.22)
                },
                PorcupineStage::Den => ((95, 72, 48), 0.2),
            });
        }
        let quills = self.quills_at(point);
        if quills >= 3 {
            return Some((
                (225, 215, 190),
                f32::from(quills).mul_add(0.045, 0.05),
            ));
        }
        let gnawed = self.gnawed_at(point);
        if gnawed >= 3 {
            return Some((
                (165, 130, 85),
                f32::from(gnawed).mul_add(0.03, 0.04),
            ));
        }
        let track = self.track_at(point);
        if track >= 3 {
            return Some((
                (125, 100, 72),
                f32::from(track).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "porcupine {} · {} adult · {} out · {} bristled · {} gnawing · {} juvenile · {} porcupette · {} den [F11]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.bristled_count,
            self.gnawing_count,
            self.juveniles,
            self.porcupettes,
            self.dens,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.respects >= 2
            && self.escorts >= 1
            && self.prickles >= 1
        {
            "Prickle Keeper"
        } else if self.respects >= 2 || self.escorts >= 2 {
            "Quillwise"
        } else if self.respects >= 1 {
            "Manners Keeper"
        } else if self.escorts >= 1 {
            "Company Keeper"
        } else if self.prickles >= 1 || self.matured >= 2 {
            "Prickle Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Den Spotter"
        } else {
            "Quill Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "porcupine: {} matured ({} witnessed), {} born, {} weaned, {} litter(s), {} forage(s), {} step(s), {} prickle(s), {} respect(s) +{} pts, {} escort(s) +{} pts, {} gnaw(s), {} bristle(s) ({} startled, {} lowering(s), {} shed(s)), {} torpor(s), {} track tick(s), {} gnawed tick(s), {} quill tick(s), peak {} adult / {} out / {} gnawing / {} bristled — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.weaned,
            self.litters,
            self.forages,
            self.steps,
            self.prickles,
            self.respects,
            self.respect_points,
            self.escorts,
            self.escort_points,
            self.gnaws,
            self.bristles,
            self.startled,
            self.lowerings,
            self.sheds,
            self.torpors,
            self.track_ticks,
            self.gnawed_ticks,
            self.quill_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_gnawing,
            self.peak_bristled,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// porcupine fields if they are stale.
    pub fn ensure_porcupine(&mut self) {
        self.ensure_opossum();
        self.porcupine
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the porcupine marks (F11), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_porcupine_view(&mut self) -> bool {
        self.ensure_porcupine();
        let view = self.porcupine.toggle_view();
        self.emit_audio(AudioEvent::Porcupine {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Porcupine,
            if view {
                format!(
                    "Porcupine view on: {}, {} adult(s) ({} out, {} bristled, {} gnawing), {} juvenile(s), {} porcupette(s), {} den(s); sprinting close raises quills — back off or wait quietly three to five cells away until they lower",
                    self.porcupine.display_state(),
                    self.porcupine.adults,
                    self.porcupine.foraging,
                    self.porcupine.bristled_count,
                    self.porcupine.gnawing_count,
                    self.porcupine.juveniles,
                    self.porcupine.porcupettes,
                    self.porcupine.dens,
                )
            } else {
                "Porcupine view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Porcupine: prickle marks {} (F11 toggles; porcupettes stay by the hollow log, adults gnaw bark, a bristled porcupine backs tail-first and wants respectful distance).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Porcupine tick (see `porcupine.rs`): the
    /// lifecycle and prickle over the final
    /// flora and water. Runs after opossum,
    /// before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every porcupine event narrated"
    )]
    pub fn update_porcupine(&mut self) {
        if self.state != GameState::Playing
            || !PorcupineEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_porcupine();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = PorcupineFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.porcupine.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Gnawed bark under the head is soft
        // going: a little stamina back. Fresh
        // shed quills are the opposite.
        if self.porcupine.head_gnawed >= PORCUPINE_TRACK_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        if self.porcupine.head_quills >= PORCUPINE_QUILL_MIN {
            self.momentum.stamina =
                (self.momentum.stamina - 0.02).max(0.0);
        }
        for event in events {
            match event {
                PorcupineEvent::Matured {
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
                            format!("porcupine +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew up somewhere in the flora",
                                species.name()
                            )
                        },
                    );
                },
                PorcupineEvent::Prickle { foraging } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "porcupine PRICKLE".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "A prickle of {foraging} porcupines lumbers the night woods"
                        ),
                    );
                },
                PorcupineEvent::Respect {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("porcupine RESPECT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "You respected the {} until its quills lowered, +{points} points ({foraging} out, {total} respect(s) this run)",
                            species.name()
                        ),
                    );
                },
                PorcupineEvent::Escort {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("porcupine ESCORT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "You kept company with the {} at a respectful distance, +{points} points ({foraging} out, {total} escort(s) this run)",
                            species.name()
                        ),
                    );
                },
                PorcupineEvent::Bristle { count } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "porcupine BRISTLED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "{count} porcupine(s) bristled and backed tail-first toward you; back off or wait quietly three to five cells away, crowding sheds quills"
                        ),
                    );
                },
                PorcupineEvent::QuillsShed { species } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "porcupine QUILLS SHED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "Provoked past its warning, the {} shed quills into the ground around it",
                            species.name()
                        ),
                    );
                },
                PorcupineEvent::Lowered { species, points } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 5,
                        detail: if points > 0 { 12 } else { 6 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "The {} lowered its quills and lumbers on",
                            species.name()
                        ),
                    );
                },
                PorcupineEvent::Gnawing { species } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 4,
                        detail: species.rattle_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "A {} gnaws bark and cambium in the dense flora",
                            species.name()
                        ),
                    );
                },
                PorcupineEvent::QuillHit { strength } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        "You crossed fresh shed porcupine quills; it costs stamina until they weather away"
                            .to_string(),
                    );
                },
                PorcupineEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Porcupine {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Porcupine,
                        format!(
                            "{count} porcupine(s) sink into torpor as the frost takes the board"
                        ),
                    );
                },
                PorcupineEvent::Born { .. }
                | PorcupineEvent::Weaned { .. } => {},
            }
        }
    }
}
