//! Armadillo Engine: the burrow field finally
//! startles straight up.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): porcupines bristled, opossums
//! played dead, skunks stamped — and
//! `armadillo` appeared in no engine. Nothing
//! leapt vertically at a sprinter and then
//! rolled into a closed ball, no identical
//! quadruplet pups stayed by their burrow den,
//! nothing dug for grubs and ants leaving a
//! field of burrow entrances, and no roll
//! shuffled through the night.
//!
//! The Armadillo Engine puts the startle in:
//!
//! * **A whole lifecycle in burrow dens.**
//!   Dens bear pups as identical quadruplets,
//!   staying within a couple of cells of the
//!   den or their mother, who grow into
//!   juveniles and shuffle as adults. Five
//!   species, from the common nine-banded
//!   armadillo to the rare pink fairy
//!   armadillo, each with its own shell colour
//!   and shell-knock pitch.
//! * **Nocturnal, and cold-vulnerable.**
//!   Armadillos come out at dusk, night, and
//!   dawn (four or more out together are a
//!   roll — the real collective noun), sleep
//!   by day in their burrows, and thermoregulate
//!   poorly: frost forces deep burrow torpor
//!   with a long recovery after it lifts.
//! * **Leap, then roll.** Sprint within two
//!   cells of an adult, or crowd it, and it
//!   leaps straight up. Keep threatening
//!   through the grace window and it rolls
//!   into a closed ball and stays rolled while
//!   crowded — crowding resets the unroll
//!   timer. Back off, or wait quietly three to
//!   five cells away until it unrolls, and the
//!   respect pays points, one paid respect per
//!   long while so the startle cannot be
//!   farmed. Sprinting through pays nothing.
//! * **Keeping company is a verb.** Stay three
//!   to five cells from an out adult, never
//!   sprinting, and the escort pays points
//!   scaled by the roll, with a bonus at full
//!   night. One paid escort per long while.
//! * **Digging.** Adults forage-dig for grubs
//!   and ants and dig burrow entrances —
//!   armadillos keep many burrows — leaving
//!   dug cells, burrow mouths, and track trails
//!   that linger (dug ground and tracks give a
//!   little stamina back). Extra burrows
//!   accumulate up to a cap and decay slowly.
//! * **Visible.** Adults, juveniles, pups,
//!   dens, the leaping, the rolled, digging,
//!   burrow mouths, dug ground, and tracks
//!   paint in terminal, web, and screenshot;
//!   F1 toggles them, and the HUD segment
//!   reports the population by stage and how
//!   many are out, rolled, and digging.
//!
//! Pure arithmetic over water depth, flora
//! density and moisture, flame, sun phase, and
//! front: the same ground always shuffles the
//! same armadillos, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most armadillos (all stages) alive at once.
pub const ARMADILLO_POPULATION_CAP: usize = 20;
/// Most adults on the board at once.
pub const ARMADILLO_ADULT_CAP: usize = 8;
/// Ticks a burrow den gestates before the quadruplets are born.
pub const ARMADILLO_DEN_TICKS: u32 = 500;
/// Ticks a pup stays by
/// the den before it ranges as a juvenile.
pub const ARMADILLO_PUP_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const ARMADILLO_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const ARMADILLO_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell lumbers: unhurried.
pub const ARMADILLO_STEP_TICKS: u64 = 2;
/// Quiet ticks three-to-five cells from a
/// rolled adult that earn the respect payout
/// when its burrows lower.
pub const ARMADILLO_RESPECT_TICKS: u32 = 50;
/// Quiet ticks keeping company three-to-five
/// cells from an out adult that earn the
/// escort payout.
pub const ARMADILLO_ESCORT_TICKS: u32 = 120;
/// Armadillos out together that make a roll.
pub const ARMADILLO_ROLL_MIN: u32 = 4;
/// Ticks between roll announcements.
pub const ARMADILLO_ROLL_COOLDOWN: u32 = 900;
/// Ticks a rolled adult stays a closed ball
/// while the snake waits at a respectful
/// distance. Leaving altogether lowers the
/// burrows sooner.
pub const ARMADILLO_ROLL_TICKS: u32 = 90;
/// Threatening ticks inside the leap's grace
/// window — crowding, or sprinting adjacent —
/// before burrows closed into the ground.
pub const ARMADILLO_LEAP_GRACE_TICKS: u32 = 12;
/// Track strength that rewards the head.
pub const ARMADILLO_TRACK_MIN: u8 = 4;
/// Flora density worth forage-digging.
pub const ARMADILLO_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / track a cell holds.
pub const ARMADILLO_MAX: u8 = 9;
/// Ticks an adult spends forage-digging for
/// grubs and ants.
pub const ARMADILLO_DIG_TICKS: u32 = 45;
/// Ticks until closed burrows regrow enough to
/// leap again: the warning is not a loop.
pub const ARMADILLO_STARTLE_COOLDOWN: u32 = 600;
/// Burrow-mouth strength that counts underfoot.
pub const ARMADILLO_BURROW_MIN: u8 = 4;
/// Base points for one respect paid when the
/// burrows lower, before species and roll
/// scaling.
pub const ARMADILLO_RESPECT_POINTS: u32 = 8;
/// Base points for one escort kept beside an
/// out adult, before species and roll
/// scaling.
pub const ARMADILLO_ESCORT_POINTS: u32 = 6;
/// Ticks between paid respects, and between
/// paid escorts: manners, not farming.
pub const ARMADILLO_PAID_COOLDOWN: u32 = 900;
/// Ticks the startle leap hangs in the air:
/// the grace window in which backing off
/// avoids the roll entirely.
pub const ARMADILLO_LEAP_TICKS: u32 = 20;
/// Most burrow entrances standing in the
/// field at once: many burrows, not infinite.
pub const ARMADILLO_BURROW_CAP: u32 = 24;
/// Ticks of deep-burrow recovery after frost
/// lifts before the roll comes out again:
/// poor thermoregulation is genuinely costly,
/// far longer than the neighbours' torpor.
pub const ARMADILLO_TORPOR_RECOVERY: u32 = 600;

/// The five species of the roll, common to
/// rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum ArmadilloSpecies {
    #[default]
    NineBanded,
    SixBanded,
    SouthernThreeBanded,
    Giant,
    PinkFairy,
}

impl ArmadilloSpecies {
    pub const ALL: [Self; 5] = [
        Self::NineBanded,
        Self::SixBanded,
        Self::SouthernThreeBanded,
        Self::Giant,
        Self::PinkFairy,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NineBanded => "nine-banded armadillo",
            Self::SixBanded => "six-banded armadillo",
            Self::SouthernThreeBanded => "southern three-banded armadillo",
            Self::Giant => {
                "giant armadillo"
            },
            Self::PinkFairy => "pink fairy armadillo",
        }
    }

    /// Shell colour (r, g, b): banded tans and
    /// browns, pink for the fairy.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::NineBanded => (150, 125, 95),
            Self::SixBanded => (175, 150, 105),
            Self::SouthernThreeBanded => (160, 120, 80),
            Self::Giant => (120, 100, 80),
            Self::PinkFairy => (235, 170, 185),
        }
    }

    /// Shell-knock pitch as a MIDI-ish note: the
    /// pink fairy knocks high, the six-banded low.
    #[must_use]
    pub const fn shell_note(self) -> u8 {
        match self {
            Self::NineBanded => 60,
            Self::SixBanded => 52,
            Self::SouthernThreeBanded => 56,
            Self::Giant => 64,
            Self::PinkFairy => 72,
        }
    }

    /// Points one respect paid beside this
    /// species earns before roll scaling.
    #[must_use]
    pub const fn respect_points(self) -> u32 {
        match self {
            Self::NineBanded => 6,
            Self::SixBanded => 8,
            Self::SouthernThreeBanded => 10,
            Self::Giant => 12,
            Self::PinkFairy => 18,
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
            0 => Self::PinkFairy,
            1..=3 => Self::Giant,
            4..=7 => Self::SouthernThreeBanded,
            8..=12 => Self::SixBanded,
            _ => Self::NineBanded,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum ArmadilloStage {
    #[default]
    Den,
    Pup,
    Juvenile,
    Adult,
}

impl ArmadilloStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Den => "den",
            Self::Pup => "pup",
            Self::Juvenile => "juvenile",
            Self::Adult => "armadillo",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Armadillo {
    pub pos: Point,
    pub species: ArmadilloSpecies,
    pub stage: ArmadilloStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left hanging in the startle leap;
    /// backing off lets it land and shuffle on,
    /// threatening through it rolls it up.
    pub leaping: u32,
    /// Ticks left rolled into a closed ball;
    /// respectful distance runs it down, leaving
    /// runs it down faster, crowding resets it.
    pub rolled: u32,
    /// Threatening ticks counted inside this
    /// leap's grace window.
    pub provoked: u32,
    /// Whether this leap has already been
    /// counted as a startle.
    pub presented: bool,
    /// Ticks until it can leap again.
    pub startle_cooldown: u32,
    /// Quiet ticks the head has waited three to
    /// five cells away while this adult is rolled.
    pub respect: u32,
    /// Quiet ticks the head has kept company
    /// three to five cells from this out adult.
    pub escort: u32,
    /// Ticks left forage-digging.
    pub digging: u32,
}

/// Landscape snapshots one armadillo tick reads.
#[derive(Clone, Copy)]
pub struct ArmadilloFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl ArmadilloFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Digging strength of one cell.
///
/// Moist, moderately vegetated ground is home
/// — soft soil to dig burrows and grub-hunt
/// in. Open water and flame are not, the
/// shallow shore is crossed but not lived in,
/// and dry bare ground holds no grubs. Soil
/// moisture matters as much as cover.
#[must_use]
pub fn armadillo_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge_bonus = if depth == 1 { -1 } else { 0 };
    let score = i32::from(density) / 2
        + i32::from(moisture) / 2
        + edge_bonus
        - 1;
    u8::try_from(score.clamp(0, i32::from(ARMADILLO_MAX)))
        .unwrap_or(ARMADILLO_MAX)
}

/// How readily the roll comes out, permille.
///
/// Night brings everyone out, dusk and dawn
/// keep them lumbering, leaf-fall fattens
/// them, midday is for sleeping in the burrow,
/// and frost forces deep torpor (with the long
/// recovery handled in the tick).
#[must_use]
pub const fn armadillo_activity_permille(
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

/// Something the armadillo engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmadilloEvent {
    /// A quadruplet litter born in a burrow den.
    Born { species: ArmadilloSpecies },
    /// A pup ranged out of the den.
    Weaned { species: ArmadilloSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: ArmadilloSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough armadillos out to make a roll.
    Roll { foraging: u32 },
    /// Respect paid when it unrolled.
    Respect {
        species: ArmadilloSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// An escort kept beside an out adult paid.
    Escort {
        species: ArmadilloSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// A sprinter or crowder made adults leap.
    Leap { count: u32 },
    /// Frost sent the roll into torpor.
    Torpor { count: u32 },
    /// An adult started forage-digging.
    Digging { species: ArmadilloSpecies },
    /// A rolled adult unrolled again (`points`
    /// is the respect payout, 0 when no respect
    /// was kept or the gate was shut).
    Unrolled {
        species: ArmadilloSpecies,
        points: u32,
    },
    /// Threatened through the leap's grace
    /// window: rolled into a closed ball.
    Rolled { species: ArmadilloSpecies },
    /// The head crossed a burrow mouth.
    BurrowHit { strength: u8 },
}

/// The roll's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus roll/respect/escort latches, like neighbouring engines"
)]
#[serde(default)]
pub struct ArmadilloEngine {
    /// Armadillo marks visible (F1 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Digging strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Track strength per cell, laid by
    /// shuffling armadillos and fading very
    /// slowly.
    pub track: Vec<u8>,
    /// Dug strength per cell, laid where
    /// adults forage-dug and fading slowly.
    pub dug: Vec<u8>,
    /// Burrow-mouth strength per cell, dug by
    /// adults keeping their many burrows and
    /// decaying only very slowly.
    pub burrows: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Armadillo>,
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
    pub pups: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Armadillos currently out shuffling.
    pub foraging: u32,
    /// Adults currently rolled into a ball.
    pub rolled_count: u32,
    /// Adults currently hanging in the leap.
    pub leaping_count: u32,
    /// Ticks of post-frost recovery left: the
    /// roll stays in deep burrows until it runs
    /// out, however kind the night turns.
    pub torpor_recovery: u32,
    /// Adults currently forage-digging.
    pub digging_count: u32,
    /// Whether respect is building beside the head.
    pub respecting: bool,
    /// Whether an escort is building beside the head.
    pub escorting: bool,
    /// Track strength under the head.
    pub head_track: u8,
    /// Dug strength under the head.
    pub head_dug: u8,
    /// Burrow-mouth strength under the head.
    pub head_burrow: u8,
    /// Burrow-mouth cells as of the last tick.
    pub burrow_cells: u32,
    /// Digging cells as of the last tick.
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
    pub rolls: u32,
    pub respects: u32,
    pub respect_points: u32,
    pub escorts: u32,
    pub escort_points: u32,
    pub leaps: u32,
    pub startled: u32,
    pub torpors: u32,
    pub track_ticks: u32,
    pub dug_ticks: u32,
    pub burrow_ticks: u32,
    pub digs: u32,
    pub unrollings: u32,
    pub rolls_closed: u32,
    pub peak_digging: u32,
    pub peak_rolled: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    roll_cooldown: u32,
    was_out: bool,
    leap_cooldown: u32,
    /// Anti-farm gates: one paid respect and one
    /// paid escort per long while, however many
    /// leap or shuffle at once.
    respect_gate: u32,
    escort_gate: u32,
    was_in_burrow: bool,
}

impl Default for ArmadilloEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            track: Vec::new(),
            dug: Vec::new(),
            burrows: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            dens: 0,
            pups: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            rolled_count: 0,
            leaping_count: 0,
            torpor_recovery: 0,
            digging_count: 0,
            respecting: false,
            escorting: false,
            head_track: 0,
            head_dug: 0,
            head_burrow: 0,
            burrow_cells: 0,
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
            rolls: 0,
            respects: 0,
            respect_points: 0,
            escorts: 0,
            escort_points: 0,
            leaps: 0,
            startled: 0,
            torpors: 0,
            track_ticks: 0,
            dug_ticks: 0,
            burrow_ticks: 0,
            digs: 0,
            unrollings: 0,
            rolls_closed: 0,
            peak_digging: 0,
            peak_rolled: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            roll_cooldown: 0,
            was_out: false,
            leap_cooldown: 0,
            respect_gate: 0,
            escort_gate: 0,
            was_in_burrow: false,
        }
    }
}

/// Deterministic cell hash: same ground,
/// same roll.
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

impl ArmadilloEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding
    /// population re-seeded on the next tick's
    /// real digging ground.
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
        self.dug = vec![0; cells];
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
    pub fn dug_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.dug.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn burrow_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.burrows.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, rolled or digging).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point)
            .is_some_and(|s| s.stage == ArmadilloStage::Adult)
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Armadillo> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                ArmadilloStage::Adult => 3,
                ArmadilloStage::Juvenile => 2,
                ArmadilloStage::Pup => 1,
                ArmadilloStage::Den => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: ArmadilloSpecies,
        stage: ArmadilloStage,
    ) {
        if self.population.len() < ARMADILLO_POPULATION_CAP {
            self.population.push(Armadillo {
                pos,
                species,
                stage,
                ..Armadillo::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &ArmadilloFields<'_>, idx: usize) -> u8 {
        armadillo_habitat_strength(
            ArmadilloFields::get(fields.depth, idx),
            ArmadilloFields::get(fields.moisture, idx),
            ArmadilloFields::get(fields.density, idx),
            ArmadilloFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the
    /// real digging ground: adults and juveniles
    /// under the flora, pups and dens in
    /// the dense flora — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the
    /// densest flora stands in for the woods.
    fn seed_population(&mut self, fields: &ArmadilloFields<'_>) {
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
                        ArmadilloFields::get(fields.density, idx)
                            .saturating_add(
                                ArmadilloFields::get(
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
            (ArmadilloStage::Adult, 5usize),
            (ArmadilloStage::Juvenile, 2),
            (ArmadilloStage::Pup, 4),
            (ArmadilloStage::Den, 1),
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
                self.population.push(Armadillo {
                    pos: point,
                    species: ArmadilloSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Armadillo::default()
                });
                placed += 1;
            }
        }
    }
}

impl ArmadilloEngine {
    fn lay_track(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.track.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(ARMADILLO_MAX));
        }
    }

    fn lay_dug(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.dug.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(ARMADILLO_MAX));
        }
    }

    fn lay_burrow(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.burrows.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(ARMADILLO_MAX));
        }
    }

    /// Whether this armadillo is out shuffling
    /// right now: grown past the den, not
    /// leaping or rolled, and the weather kind.
    /// A rolled armadillo holds its ground; a
    /// pup stays by the burrow instead of
    /// ranging.
    const fn is_foraging(&self, armadillo: &Armadillo) -> bool {
        matches!(
            armadillo.stage,
            ArmadilloStage::Juvenile | ArmadilloStage::Adult
        ) && armadillo.rolled == 0
            && armadillo.leaping == 0
            && self.activity >= 300
    }

    /// Armadillos out together right now:
    /// shuffling plus leaping and rolled where
    /// they stand.
    const fn out_together(&self) -> u32 {
        self.foraging + self.rolled_count + self.leaping_count
    }

    /// One step that reduces the distance to a
    /// target cell (a pup returning to its
    /// anchor). Never into open water or flame.
    fn step_toward_cell(
        &self,
        from: Point,
        target: Point,
        fields: &ArmadilloFields<'_>,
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
            if ArmadilloFields::get(fields.flame, idx) > 0
                || ArmadilloFields::get(fields.depth, idx) >= 2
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

    /// One armadillo tick: refresh the digging
    /// ground, raise and lower burrows, age every
    /// stage, lumber / dig / lay dens, settle
    /// respect and escort, fade the fields.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: roll, lifecycle, leap, respect, escort"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &ArmadilloFields<'_>,
    ) -> Vec<ArmadilloEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = armadillo_activity_permille(phase, front);
        // Poor thermoregulation: frost forces
        // deep burrow torpor, and the recovery
        // outlasts the frost by a long while —
        // the roll does not bounce back the tick
        // the front lifts.
        if front == Front::Frost {
            self.torpor_recovery = ARMADILLO_TORPOR_RECOVERY;
        } else if self.torpor_recovery > 0 {
            self.torpor_recovery =
                self.torpor_recovery.saturating_sub(1);
            self.activity = self.activity.min(100);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the digging ground.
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
        self.roll_cooldown =
            self.roll_cooldown.saturating_sub(1);
        self.leap_cooldown =
            self.leap_cooldown.saturating_sub(1);
        self.respect_gate = self.respect_gate.saturating_sub(1);
        self.escort_gate = self.escort_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Startle leap: sprinting within two
        // cells of an adult, or crowding it,
        // makes it leap straight up — the famous
        // vertical startle. It does not flee and
        // does not advance; what happens next
        // depends on whether the threat persists
        // through the grace window. One still
        // recovering from a startle cannot leap
        // yet, and a sleeping armadillo in its
        // burrow does not perform for a daytime
        // sprinter.
        let mut leaping_now = 0u32;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut armadillo = self.population[i];
                if armadillo.stage != ArmadilloStage::Adult
                    || armadillo.rolled > 0
                    || armadillo.leaping > 0
                    || armadillo.startle_cooldown > 0
                {
                    continue;
                }
                let dist = manhattan(armadillo.pos, head);
                if dist <= 1 || (sprinting && dist <= 2) {
                    armadillo.leaping = ARMADILLO_LEAP_TICKS;
                    armadillo.provoked = 0;
                    armadillo.respect = 0;
                    armadillo.escort = 0;
                    armadillo.digging = 0;
                    armadillo.presented = true;
                    leaping_now = leaping_now.saturating_add(1);
                }
                self.population[i] = armadillo;
            }
            if leaping_now > 0 {
                self.startled =
                    self.startled.saturating_add(leaping_now);
                if self.leap_cooldown == 0 {
                    self.leaps = self.leaps.saturating_add(1);
                    self.leap_cooldown = 240;
                    events.push(ArmadilloEvent::Leap {
                        count: leaping_now,
                    });
                }
            }
        }

        // Lifecycle and shuffling behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == ArmadilloStage::Adult)
            .count();
        let mut newborns: Vec<Armadillo> = Vec::new();
        // Where the dens and adults are, so
        // pups can stay by the burrow or
        // their mother.
        let anchors: Vec<Point> = self
            .population
            .iter()
            .filter(|s| {
                matches!(
                    s.stage,
                    ArmadilloStage::Den | ArmadilloStage::Adult
                )
            })
            .map(|s| s.pos)
            .collect();
        self.respecting = false;
        for i in 0..self.population.len() {
            let mut armadillo = self.population[i];
            armadillo.age = armadillo.age.saturating_add(1);
            armadillo.startle_cooldown =
                armadillo.startle_cooldown.saturating_sub(1);
            // The leap resolves two ways. Threaten
            // it through the grace window —
            // crowding, or sprinting adjacent — and
            // it lands already rolling into a
            // closed ball. Back off and it lands,
            // shakes itself, and shuffles on.
            if armadillo.leaping > 0 {
                let dist = manhattan(armadillo.pos, head);
                let threatening =
                    dist <= 1 || (sprinting && dist <= 2);
                if threatening {
                    armadillo.provoked =
                        armadillo.provoked.saturating_add(1);
                }
                armadillo.leaping =
                    armadillo.leaping.saturating_sub(1);
                if armadillo.leaping == 0 {
                    armadillo.presented = false;
                    if armadillo.provoked
                        >= ARMADILLO_LEAP_GRACE_TICKS
                    {
                        armadillo.rolled = ARMADILLO_ROLL_TICKS;
                        armadillo.respect = 0;
                        self.rolls_closed =
                            self.rolls_closed.saturating_add(1);
                        events.push(ArmadilloEvent::Rolled {
                            species: armadillo.species,
                        });
                    } else {
                        armadillo.startle_cooldown =
                            ARMADILLO_STARTLE_COOLDOWN / 2;
                    }
                    armadillo.provoked = 0;
                }
            }
            // A rolled ball stays rolled while
            // crowded: crowding (or sprinting
            // adjacent) resets the unroll timer and
            // wipes respect. Wait quietly three to
            // five cells away and it unrolls,
            // paying respect; leave altogether and
            // it unrolls sooner, unpaid.
            if armadillo.rolled > 0 {
                let dist = manhattan(armadillo.pos, head);
                let crowding =
                    dist <= 2;
                if crowding {
                    armadillo.rolled = ARMADILLO_ROLL_TICKS;
                    armadillo.respect = 0;
                } else {
                    if !sprinting && (3..=5).contains(&dist) {
                        armadillo.respect =
                            armadillo.respect.saturating_add(1);
                        self.respecting = true;
                    }
                    let step = if dist > 5 { 3 } else { 1 };
                    armadillo.rolled =
                        armadillo.rolled.saturating_sub(step);
                    if armadillo.rolled == 0 {
                        armadillo.provoked = 0;
                        armadillo.startle_cooldown =
                            ARMADILLO_STARTLE_COOLDOWN;
                        self.unrollings =
                            self.unrollings.saturating_add(1);
                        let mut points = 0;
                        if armadillo.respect
                            >= ARMADILLO_RESPECT_TICKS
                            && self.respect_gate == 0
                        {
                            self.respect_gate =
                                ARMADILLO_PAID_COOLDOWN;
                            let night_bonus = u32::from(
                                self.phase == SunPhase::Night
                                    && self.activity >= 850,
                            ) * 4;
                            points = ARMADILLO_RESPECT_POINTS
                                + armadillo.species.respect_points()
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
                            events.push(ArmadilloEvent::Respect {
                                species: armadillo.species,
                                foraging: self.out_together(),
                                points,
                                total: self.respects,
                            });
                        }
                        armadillo.respect = 0;
                        events.push(ArmadilloEvent::Unrolled {
                            species: armadillo.species,
                            points,
                        });
                    }
                }
            }
            let idx = self.index(armadillo.pos).unwrap_or(0);
            let depth = ArmadilloFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                armadillo.pos.x,
                armadillo.pos.y,
                0x09B0 + u64::try_from(i).unwrap_or(0),
            );
            match armadillo.stage {
                ArmadilloStage::Den => {
                    if armadillo.age >= ARMADILLO_DEN_TICKS {
                        armadillo.stage = ArmadilloStage::Pup;
                        armadillo.age = 0;
                        // Identical quadruplets: three
                        // siblings join the first pup,
                        // same species, same den, as
                        // far as the population cap
                        // allows.
                        let mut litter = 1u32;
                        for _ in 0..3 {
                            if self.population.len()
                                + newborns.len()
                                < ARMADILLO_POPULATION_CAP
                            {
                                newborns.push(Armadillo {
                                    pos: armadillo.pos,
                                    species: armadillo.species,
                                    stage: ArmadilloStage::Pup,
                                    ..Armadillo::default()
                                });
                                litter += 1;
                            }
                        }
                        self.born =
                            self.born.saturating_add(litter);
                        events.push(ArmadilloEvent::Born {
                            species: armadillo.species,
                        });
                    }
                },
                ArmadilloStage::Pup => {
                    if armadillo.age >= ARMADILLO_PUP_TICKS {
                        armadillo.stage = ArmadilloStage::Juvenile;
                        armadillo.age = 0;
                        self.weaned = self.weaned.saturating_add(1);
                        events.push(ArmadilloEvent::Weaned {
                            species: armadillo.species,
                        });
                    }
                },
                ArmadilloStage::Juvenile => {
                    if armadillo.age >= ARMADILLO_JUVENILE_TICKS
                        && adults_now < ARMADILLO_ADULT_CAP
                    {
                        armadillo.stage = ArmadilloStage::Adult;
                        armadillo.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(armadillo.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            armadillo.species.mature_points()
                        } else {
                            0
                        };
                        events.push(ArmadilloEvent::Matured {
                            species: armadillo.species,
                            witnessed,
                            points,
                        });
                    }
                },
                ArmadilloStage::Adult => {},
            }
            // The pup stays by the burrow: if
            // it has wandered more than two cells
            // from the nearest den or mother, it
            // shuffles back toward her. Pups
            // do not range.
            if armadillo.stage == ArmadilloStage::Pup
                && let Some(&anchor) = anchors
                    .iter()
                    .min_by_key(|&&pos| {
                        manhattan(pos, armadillo.pos)
                    })
                && manhattan(anchor, armadillo.pos) > 2
                && self.ticks.is_multiple_of(ARMADILLO_STEP_TICKS)
            {
                armadillo.pos = self.step_toward_cell(
                    armadillo.pos,
                    anchor,
                    fields,
                );
            }
            // Forage-digging: in moist cover an
            // adult digs for grubs and ants,
            // leaving dug cells and a track trail;
            // now and then the dig becomes another
            // burrow entrance — armadillos keep
            // many burrows, up to the field cap.
            if armadillo.stage == ArmadilloStage::Adult
                && self.is_foraging(&armadillo)
            {
                if armadillo.digging > 0 {
                    armadillo.digging -= 1;
                    self.lay_dug(armadillo.pos, 9);
                    self.lay_track(armadillo.pos, 5);
                    if armadillo.digging == 0
                        && self.burrow_cells
                            < ARMADILLO_BURROW_CAP
                    {
                        self.lay_burrow(armadillo.pos, 9);
                    }
                } else if depth == 0
                    && ArmadilloFields::get(fields.density, idx)
                        >= 3
                    && ArmadilloFields::get(fields.moisture, idx)
                        >= 2
                    && roll.is_multiple_of(220)
                {
                    armadillo.digging = ARMADILLO_DIG_TICKS;
                    self.digs = self.digs.saturating_add(1);
                    events.push(ArmadilloEvent::Digging {
                        species: armadillo.species,
                    });
                }
            }
            // Shuffling: one slow cell every few
            // ticks toward softer digging ground,
            // laying a track behind. Pups stay by
            // the burrow; the rolled hold ground.
            if self.is_foraging(&armadillo)
                && armadillo.digging == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % ARMADILLO_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(ARMADILLO_STEP_TICKS)
                {
                    let from = armadillo.pos;
                    armadillo.pos =
                        self.step_toward(armadillo.pos, fields, roll);
                    if armadillo.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(armadillo.pos).unwrap_or(0);
                    if ArmadilloFields::get(fields.density, here)
                        >= ARMADILLO_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_track(armadillo.pos, 9);
                // Dig a fresh burrow den in moist
                // cover.
                if armadillo.stage == ArmadilloStage::Adult
                    && depth == 0
                    && ArmadilloFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(2_800)
                    && self.population.len() + newborns.len()
                        < ARMADILLO_POPULATION_CAP
                {
                    newborns.push(Armadillo {
                        pos: armadillo.pos,
                        species: armadillo.species,
                        stage: ArmadilloStage::Den,
                        ..Armadillo::default()
                    });
                    self.litters = self.litters.saturating_add(1);
                }
            }
            self.population[i] = armadillo;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the roll.
        self.population.retain(|s| {
            s.stage != ArmadilloStage::Adult
                || s.age < ARMADILLO_ADULT_TICKS
        });

        // Counts and the roll.
        self.dens = 0;
        self.pups = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.rolled_count = 0;
        self.leaping_count = 0;
        self.digging_count = 0;
        for armadillo in &self.population {
            match armadillo.stage {
                ArmadilloStage::Den => self.dens += 1,
                ArmadilloStage::Pup => {
                    self.pups += 1;
                },
                ArmadilloStage::Juvenile => self.juveniles += 1,
                ArmadilloStage::Adult => self.adults += 1,
            }
            if armadillo.stage != ArmadilloStage::Den {
                if self.is_foraging(armadillo) {
                    self.foraging += 1;
                }
                if armadillo.rolled > 0 {
                    self.rolled_count += 1;
                }
                if armadillo.leaping > 0 {
                    self.leaping_count += 1;
                }
                if armadillo.digging > 0 {
                    self.digging_count += 1;
                }
            }
        }
        if self.out_together() >= ARMADILLO_ROLL_MIN
            && self.roll_cooldown == 0
        {
            self.rolls = self.rolls.saturating_add(1);
            self.roll_cooldown = ARMADILLO_ROLL_COOLDOWN;
            events.push(ArmadilloEvent::Roll {
                foraging: self.out_together(),
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(ArmadilloEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping company: respectful company
        // three to five cells from an out adult,
        // never sprinting, builds the escort that
        // pays scaled by the roll. Sprinting,
        // crowding, or wandering off resets it —
        // company is kept, not passed through.
        self.escorting = false;
        for i in 0..self.population.len() {
            let mut armadillo = self.population[i];
            if armadillo.stage != ArmadilloStage::Adult
                || armadillo.rolled > 0
                || armadillo.leaping > 0
            {
                continue;
            }
            let dist = manhattan(armadillo.pos, head);
            if !sprinting
                && self.activity >= 300
                && (3..=5).contains(&dist)
            {
                armadillo.escort =
                    armadillo.escort.saturating_add(1);
                self.escorting = true;
                if armadillo.escort >= ARMADILLO_ESCORT_TICKS {
                    armadillo.escort = 0;
                    if self.escort_gate == 0 {
                        self.escort_gate = ARMADILLO_PAID_COOLDOWN;
                        let night_bonus = u32::from(
                            self.phase == SunPhase::Night
                                && self.activity >= 850,
                        ) * 4;
                        let points = ARMADILLO_ESCORT_POINTS
                            + armadillo.species.respect_points()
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
                        events.push(ArmadilloEvent::Escort {
                            species: armadillo.species,
                            foraging: self.out_together(),
                            points,
                            total: self.escorts,
                        });
                    }
                }
            } else if sprinting || !(3..=5).contains(&dist) {
                armadillo.escort = 0;
            }
            self.population[i] = armadillo;
        }

        // Tracks and dug ground linger long
        // after the roll has passed; burrow
        // mouths decay slowest of all. None of
        // them spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.track {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.dug {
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
        self.head_burrow = self.burrow_at(head);
        if self.head_burrow >= ARMADILLO_BURROW_MIN {
            self.burrow_ticks = self.burrow_ticks.saturating_add(1);
            if !self.was_in_burrow {
                events.push(ArmadilloEvent::BurrowHit {
                    strength: self.head_burrow,
                });
            }
            self.was_in_burrow = true;
        } else {
            self.was_in_burrow = false;
        }
        self.track_cells = 0;
        for &cell in &self.track {
            if cell >= 3 {
                self.track_cells =
                    self.track_cells.saturating_add(1);
            }
        }
        self.head_track = self.track_at(head);
        if self.head_track >= ARMADILLO_TRACK_MIN {
            self.track_ticks = self.track_ticks.saturating_add(1);
        }
        self.head_dug = self.dug_at(head);
        if self.head_dug >= ARMADILLO_TRACK_MIN {
            self.dug_ticks =
                self.dug_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_digging =
            self.peak_digging.max(self.digging_count);
        self.peak_rolled =
            self.peak_rolled.max(self.rolled_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward softer digging
    /// ground, hash-jittered so the roll
    /// does not move in lockstep. Never into
    /// open water or flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &ArmadilloFields<'_>,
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
            if ArmadilloFields::get(fields.flame, idx) > 0
                || ArmadilloFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx)) * 3
                + i64::from(ArmadilloFields::get(fields.density, idx))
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
        if self.leaping_count > 0 {
            return "leaping";
        }
        if self.respecting {
            return "waiting for the unroll";
        }
        if self.rolled_count > 0 {
            return "rolled";
        }
        if self.escorting {
            return "keeping company";
        }
        if self.digging_count > 0 {
            return "digging for grubs";
        }
        if self.out_together() >= ARMADILLO_ROLL_MIN {
            return "roll";
        }
        if self.foraging > 0 {
            return "shuffling";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: leaping (`⇈`,
    /// straight up) over rolled (`⊚`, closed
    /// ball) over digging over adult over
    /// juvenile over pup over den over burrow
    /// mouth over dug ground over track.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.leaping > 0 {
                return Some('⇈');
            }
            if s.rolled > 0 {
                return Some('⊚');
            }
            if s.digging > 0 {
                return Some('∵');
            }
            return Some(match s.stage {
                ArmadilloStage::Adult => 'A',
                ArmadilloStage::Juvenile => 'a',
                ArmadilloStage::Pup => '∴',
                ArmadilloStage::Den => '⌂',
            });
        }
        if self.burrow_at(point) >= ARMADILLO_BURROW_MIN {
            return Some('◌');
        }
        if self.dug_at(point) >= ARMADILLO_TRACK_MIN {
            return Some('∶');
        }
        if self.track_at(point) >= ARMADILLO_TRACK_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            if s.leaping > 0 {
                return Some((250, 240, 210));
            }
            if s.rolled > 0 {
                return Some((215, 195, 165));
            }
            return Some(match s.stage {
                ArmadilloStage::Adult => s.species.color(),
                ArmadilloStage::Juvenile => (165, 140, 110),
                ArmadilloStage::Pup => (205, 180, 150),
                ArmadilloStage::Den => (110, 88, 60),
            });
        }
        if self.burrow_at(point) >= ARMADILLO_BURROW_MIN {
            return Some((90, 70, 50));
        }
        if self.dug_at(point) >= ARMADILLO_TRACK_MIN {
            return Some((165, 130, 85));
        }
        if self.track_at(point) >= ARMADILLO_TRACK_MIN {
            return Some((125, 100, 72));
        }
        None
    }

    /// Web/screenshot wash: shell colour over
    /// an adult, dark burrow mouths, dug ground
    /// where it forage-dug. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.leaping > 0 {
                return Some(((250, 240, 210), 0.55));
            }
            if s.rolled > 0 {
                return Some(((215, 195, 165), 0.5));
            }
            return Some(match s.stage {
                ArmadilloStage::Adult => (s.species.color(), 0.4),
                ArmadilloStage::Juvenile => ((165, 140, 110), 0.28),
                ArmadilloStage::Pup => {
                    ((205, 180, 150), 0.22)
                },
                ArmadilloStage::Den => ((110, 88, 60), 0.2),
            });
        }
        let burrows = self.burrow_at(point);
        if burrows >= 3 {
            return Some((
                (90, 70, 50),
                f32::from(burrows).mul_add(0.045, 0.05),
            ));
        }
        let dug = self.dug_at(point);
        if dug >= 3 {
            return Some((
                (165, 130, 85),
                f32::from(dug).mul_add(0.03, 0.04),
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
            "armadillo {} · {} adult · {} out · {} rolled · {} digging · {} juvenile · {} pup · {} den [F1]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.rolled_count,
            self.digging_count,
            self.juveniles,
            self.pups,
            self.dens,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.respects >= 2
            && self.escorts >= 1
            && self.rolls >= 1
        {
            "Roll Keeper"
        } else if self.respects >= 2 || self.escorts >= 2 {
            "Shellwise"
        } else if self.respects >= 1 {
            "Manners Keeper"
        } else if self.escorts >= 1 {
            "Company Keeper"
        } else if self.rolls >= 1 || self.matured >= 2 {
            "Roll Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Burrow Spotter"
        } else {
            "Shell Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "armadillo: {} matured ({} witnessed), {} born, {} weaned, {} litter(s), {} forage(s), {} step(s), {} roll(s), {} respect(s) +{} pts, {} escort(s) +{} pts, {} dig(s), {} leap(s) ({} startled, {} unrolling(s), {} rolled shut), {} torpor(s), {} track tick(s), {} dug tick(s), {} burrow tick(s), peak {} adult / {} out / {} digging / {} rolled — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.weaned,
            self.litters,
            self.forages,
            self.steps,
            self.rolls,
            self.respects,
            self.respect_points,
            self.escorts,
            self.escort_points,
            self.digs,
            self.leaps,
            self.startled,
            self.unrollings,
            self.rolls_closed,
            self.torpors,
            self.track_ticks,
            self.dug_ticks,
            self.burrow_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_digging,
            self.peak_rolled,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// armadillo fields if they are stale.
    pub fn ensure_armadillo(&mut self) {
        self.ensure_porcupine();
        self.armadillo
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the armadillo marks (F1), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_armadillo_view(&mut self) -> bool {
        self.ensure_armadillo();
        let view = self.armadillo.toggle_view();
        self.emit_audio(AudioEvent::Armadillo {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Armadillo,
            if view {
                format!(
                    "Armadillo view on: {}, {} adult(s) ({} out, {} rolled, {} digging), {} juvenile(s), {} pup(s), {} den(s); sprinting close makes one leap straight up — back off, or wait quietly three to five cells away until it unrolls",
                    self.armadillo.display_state(),
                    self.armadillo.adults,
                    self.armadillo.foraging,
                    self.armadillo.rolled_count,
                    self.armadillo.digging_count,
                    self.armadillo.juveniles,
                    self.armadillo.pups,
                    self.armadillo.dens,
                )
            } else {
                "Armadillo view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Armadillo: roll marks {} (F1 toggles; quadruplet pups stay by the burrow, adults dig for grubs, a startled armadillo leaps straight up then rolls shut and wants respectful distance).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Armadillo tick (see `armadillo.rs`): the
    /// lifecycle and roll over the final
    /// flora and water. Runs after porcupine,
    /// before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every armadillo event narrated"
    )]
    pub fn update_armadillo(&mut self) {
        if self.state != GameState::Playing
            || !ArmadilloEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_armadillo();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = ArmadilloFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.armadillo.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Dug ground and tracks under the head
        // are soft going: a little stamina back.
        if self.armadillo.head_dug >= ARMADILLO_TRACK_MIN
            || self.armadillo.head_track >= ARMADILLO_TRACK_MIN
        {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                ArmadilloEvent::Matured {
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
                            format!("armadillo +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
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
                ArmadilloEvent::Roll { foraging } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "armadillo ROLL".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "A roll of {foraging} armadillos shuffles the night ground"
                        ),
                    );
                },
                ArmadilloEvent::Respect {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("armadillo RESPECT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "You waited quietly until the {} unrolled, +{points} points ({foraging} out, {total} respect(s) this run)",
                            species.name()
                        ),
                    );
                },
                ArmadilloEvent::Escort {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("armadillo ESCORT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "You kept company with the {} at a respectful distance, +{points} points ({foraging} out, {total} escort(s) this run)",
                            species.name()
                        ),
                    );
                },
                ArmadilloEvent::Leap { count } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "armadillo LEAPT".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "{count} armadillo(s) leapt straight up; back off now or it rolls into a ball, then wait quietly three to five cells away"
                        ),
                    );
                },
                ArmadilloEvent::Rolled { species } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "armadillo ROLLED SHUT".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "Threatened through its leap, the {} rolled into a closed ball; crowding keeps it shut",
                            species.name()
                        ),
                    );
                },
                ArmadilloEvent::Unrolled { species, points } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 5,
                        detail: if points > 0 { 12 } else { 6 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "The {} unrolled and shuffles on",
                            species.name()
                        ),
                    );
                },
                ArmadilloEvent::Digging { species } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 4,
                        detail: species.shell_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "A {} digs for grubs and ants in the moist cover",
                            species.name()
                        ),
                    );
                },
                ArmadilloEvent::BurrowHit { strength } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        "You crossed an armadillo burrow mouth; the dug field is soft going"
                            .to_string(),
                    );
                },
                ArmadilloEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Armadillo {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Armadillo,
                        format!(
                            "{count} armadillo(s) sink into deep burrow torpor; cold is dangerous for them and recovery is long"
                        ),
                    );
                },
                ArmadilloEvent::Born { .. }
                | ArmadilloEvent::Weaned { .. } => {},
            }
        }
    }
}
