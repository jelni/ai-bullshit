//! Rabbit Engine: the meadow finally has prey
//! worth hunting.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): the skulk hunted the flora edge (6 adults,
//! 8 hunting, 43 pounces), owls hunted overhead, the
//! herd grazed — and rabbit in no engine at all. The
//! meadow had two hunters and nothing rabbit-sized
//! for either of them: no warren in the bank, no
//! thump of warning, nothing freezing in the grass
//! while the foxes worked the edge.
//!
//! The Rabbit Engine brings the colony:
//!
//! * **A whole lifecycle in the warren.** Kits are
//!   born underground in the nest and stay in the
//!   warren while the adults graze, then emerge to
//!   nibble at the mouth, disperse as youngsters, and
//!   join the colony as adults. Five species, from
//!   the common cottontail to the rare volcano
//!   rabbit, each with its own coat and thump — the
//!   marsh rabbit's low drum and the pygmy's patter
//!   among them. Ears grow with adult age to the
//!   species' span; the HUD reports the longest ears.
//! * **Crepuscular grazing.** Rabbits graze the short
//!   turf at dawn and dusk, rest in their forms
//!   through midday and storm, and graze warily at
//!   night. Bloom and clear skies bring everyone out,
//!   rain and heatwave keep everyone in, and
//!   sprinting past bolts nearby rabbits for the
//!   warren. Five or more grazing together are a
//!   colony out.
//! * **Thump, freeze, bolt.** Danger is counted live
//!   from the Fox Engine's hunting count: the more
//!   foxes hunting the edge, the keener the alarm, the
//!   oftener a grazing adult thumps the warning, and
//!   every thump freezes the neighbours where they
//!   sit. Frozen rabbits do not graze; sprint at a
//!   frozen rabbit and it bolts. When no fox hunts
//!   and the hour is kind, grazing rabbits binky —
//!   the leap and twist of a rabbit with nothing to
//!   fear. Grazing crops the turf into a lawn that
//!   lingers; running over a fresh lawn is easy
//!   going that gives a little stamina back. The
//!   prey now watches the hunter.
//! * **Stillness is a verb.** Linger quietly near a
//!   grazing adult while the colony is out and it
//!   grazes on beside you: points scaled by how many
//!   rabbits are grazing, with a bonus when foxes are
//!   hunting and you stayed still anyway. Sprint past
//!   and the turf empties instead.
//! * **Visible.** Adults, youngsters, kits, warren
//!   kits, and cropped lawns paint in terminal, web,
//!   and screenshot; `&` toggles them, and the HUD
//!   segment reports the population by stage, how
//!   many are grazing, the foxes hunting, thumps, and
//!   the longest ears.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, front, and the
//! Fox Engine's hunting count: the same turf always
//! grazes the same colony, in terminal, web,
//! screenshot, and replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most rabbits (all stages) alive at once.
pub const RABBIT_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const RABBIT_ADULT_CAP: usize = 10;
/// Ticks a newborn kit stays in the warren.
pub const RABBIT_WARREN_TICKS: u32 = 380;
/// Ticks a kit nibbles at the warren mouth.
pub const RABBIT_KIT_TICKS: u32 = 480;
/// Ticks a youngster disperses before adulthood.
pub const RABBIT_YOUNGSTER_TICKS: u32 = 620;
/// Ticks an adult lives before departing.
pub const RABBIT_ADULT_TICKS: u32 = 4_200;
/// Ticks between one-cell steps: a grazing hop.
pub const RABBIT_STEP_TICKS: u64 = 4;
/// Quiet ticks near a grazing adult that complete
/// one stillness kept beside it.
pub const RABBIT_STILLNESS_TICKS: u32 = 95;
/// Rabbits grazing together that make a colony out.
pub const RABBIT_COLONY_MIN: u32 = 5;
/// Ticks between colony announcements.
pub const RABBIT_COLONY_COOLDOWN: u32 = 900;
/// Ticks a bolted rabbit stays bolted.
pub const RABBIT_BOLT_TICKS: u32 = 80;
/// Ticks a thump freezes the neighbours.
pub const RABBIT_FREEZE_TICKS: u32 = 45;
/// Lawn strength that rewards the head.
pub const RABBIT_LAWN_MIN: u8 = 4;
/// Flora density worth grazing from.
pub const RABBIT_COVER_DENSITY_MIN: u8 = 2;
/// Strongest habitat / lawn a cell holds.
pub const RABBIT_MAX: u8 = 9;
/// Foxes hunting at which the alarm is keenest:
/// every foot is ready to thump.
pub const RABBIT_FOX_FULL: i32 = 6;

/// The five species of the colony, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum RabbitSpecies {
    #[default]
    Cottontail,
    European,
    Marsh,
    Pygmy,
    Volcano,
}

impl RabbitSpecies {
    pub const ALL: [Self; 5] = [
        Self::Cottontail,
        Self::European,
        Self::Marsh,
        Self::Pygmy,
        Self::Volcano,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cottontail => "cottontail",
            Self::European => "european rabbit",
            Self::Marsh => "marsh rabbit",
            Self::Pygmy => "pygmy rabbit",
            Self::Volcano => "volcano rabbit",
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Cottontail => (170, 135, 100),
            Self::European => (150, 130, 115),
            Self::Marsh => (120, 95, 75),
            Self::Pygmy => (185, 160, 135),
            Self::Volcano => (105, 90, 85),
        }
    }

    /// Thump pitch as a MIDI-ish note: the marsh
    /// rabbit drums low, the pygmy patters high.
    #[must_use]
    pub const fn thump_note(self) -> u8 {
        match self {
            Self::Cottontail => 58,
            Self::European => 55,
            Self::Marsh => 48,
            Self::Pygmy => 70,
            Self::Volcano => 76,
        }
    }

    /// Points one stillness kept beside this species
    /// pays before the colony multiplier.
    #[must_use]
    pub const fn stillness_points(self) -> u32 {
        match self {
            Self::Cottontail => 6,
            Self::European => 8,
            Self::Marsh => 11,
            Self::Pygmy => 13,
            Self::Volcano => 20,
        }
    }

    /// Bonus for witnessing this species join the
    /// colony.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.stillness_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Volcano,
            1..=3 => Self::Pygmy,
            4..=7 => Self::Marsh,
            8..=12 => Self::European,
            _ => Self::Cottontail,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum RabbitStage {
    #[default]
    Warren,
    Kit,
    Youngster,
    Adult,
}

impl RabbitStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Warren => "kit in the warren",
            Self::Kit => "kit at the warren mouth",
            Self::Youngster => "youngster",
            Self::Adult => "rabbit",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rabbit {
    pub pos: Point,
    pub species: RabbitSpecies,
    pub stage: RabbitStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left bolted.
    pub bolted: u32,
    /// Ticks left frozen by a neighbour's thump.
    pub frozen: u32,
    /// Quiet ticks the head has spent keeping
    /// stillness.
    pub stillness: u32,
    /// Ticks until this rabbit can keep stillness
    /// again.
    pub stillness_cooldown: u32,
}

/// Landscape snapshots one rabbit tick reads.
#[derive(Clone, Copy)]
pub struct RabbitFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl RabbitFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Graze-and-cover strength of one cell.
///
/// Rabbits graze short turf beside cover they can
/// bolt into: light-to-middling growth is home,
/// open water and flame are not, and sodden ground
/// holds no warren.
#[must_use]
pub fn rabbit_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let turf = 9 - (i32::from(density) - 4).abs() * 2;
    let score = turf + (9 - i32::from(moisture)) / 4
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(RABBIT_MAX)))
        .unwrap_or(RABBIT_MAX)
}

/// How readily the colony comes out, permille.
///
/// Dawn and dusk bring everyone out to graze,
/// midday is resting in the forms, night grazing
/// is wary, heatwave keeps everyone in, and storm
/// keeps everyone underground.
#[must_use]
pub const fn rabbit_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Heatwave => 300,
        Front::Bloom | Front::Clear => 1_000,
        Front::Frost => 700,
        Front::LeafFall => 900,
        Front::Fog => 800,
        Front::Rain => 350,
        Front::Gale => 400,
        Front::Storm => 80,
        Front::Snowfall => 500,
    };
    let phase_share = match phase {
        SunPhase::Dawn | SunPhase::Dusk => 1_000,
        SunPhase::Day => 450,
        SunPhase::Night => 350,
    };
    front_share * phase_share / 1_000
}

/// Alarm permille at a fox-hunting level.
///
/// Foxes hunting are counted live from the Fox
/// Engine. A grazing rabbit listens with its whole
/// body: no foxes is a binky hour, a full skulk is
/// all thumps and frozen neighbours.
#[must_use]
pub const fn rabbit_alarm_permille(foxes_hunting: i32) -> u32 {
    let danger = if foxes_hunting < 0 {
        0
    } else if foxes_hunting > RABBIT_FOX_FULL {
        RABBIT_FOX_FULL
    } else {
        foxes_hunting
    };
    danger.cast_unsigned() * 160
}

/// The foxes hunting the HUD reports, whole
/// hunting foxes, never negative.
#[must_use]
pub const fn rabbit_danger_foxes(foxes_hunting: i32) -> i32 {
    if foxes_hunting < 0 { 0 } else { foxes_hunting }
}

/// Ear span on the longest ears of this species,
/// by adult age.
///
/// Ears grow through the first part of adult life
/// to the species' span — the pygmy's three, the
/// marsh rabbit's seven — and stay there, listening,
/// for as long as the rabbit lives.
#[must_use]
pub const fn rabbit_ear_span(
    species: RabbitSpecies,
    adult_age: u32,
) -> u32 {
    let span = match species {
        RabbitSpecies::Cottontail => 5,
        RabbitSpecies::European => 6,
        RabbitSpecies::Marsh => 7,
        RabbitSpecies::Pygmy => 3,
        RabbitSpecies::Volcano => 4,
    };
    let grown = if adult_age > 900 { 900 } else { adult_age };
    span * grown / 900
}

/// Something the rabbit engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RabbitEvent {
    /// A kit emerged from the warren to nibble.
    Emerged { species: RabbitSpecies },
    /// A kit dispersed as a youngster.
    Dispersed { species: RabbitSpecies },
    /// A youngster joined the colony as an adult.
    Matured {
        species: RabbitSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough rabbits grazing to make a colony out.
    Colony { grazing: u32 },
    /// Quiet stillness beside a grazing adult.
    Stillness {
        species: RabbitSpecies,
        grazing: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting bolted nearby rabbits for the
    /// warren.
    Bolt { count: u32 },
    /// The colony went underground.
    Underground { count: u32 },
}

/// The colony's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus colony/underground latches, like neighbouring engines"
)]
#[serde(default)]
pub struct RabbitEngine {
    /// Rabbit marks visible (`&` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Grazing strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Cropped-lawn strength per cell, nibbled
    /// down by grazing and fading slowly.
    pub lawn: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Rabbit>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Foxes hunting as of the last tick, from
    /// the Fox Engine.
    pub foxes_hunting: i32,
    /// Alarm permille at that many foxes hunting.
    pub alarm_permille: u32,
    /// Stage counts as of the last tick.
    pub warren_kits: u32,
    pub kits: u32,
    pub youngsters: u32,
    pub adults: u32,
    /// Rabbits currently out grazing.
    pub grazing: u32,
    /// Rabbits currently frozen by a thump.
    pub frozen_count: u32,
    /// Rabbits currently bolted.
    pub bolted_count: u32,
    /// Whether stillness is building beside the
    /// head.
    pub keeping_stillness: bool,
    /// Lawn strength under the head.
    pub head_lawn: u8,
    /// Grazing cells as of the last tick.
    pub habitat_cells: u32,
    /// Lawn cells as of the last tick.
    pub lawn_cells: u32,
    /// Longest ears in the colony right now.
    pub max_ears: u32,
    // Run ledger.
    pub ticks: u64,
    pub emerged: u32,
    pub dispersed: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub nibbles: u32,
    pub thumps: u32,
    pub freezes: u32,
    pub binkies: u32,
    pub steps: u32,
    pub colonies: u32,
    pub stillnesses: u32,
    pub stillness_points: u32,
    pub bolts: u32,
    pub bolted_up: u32,
    pub undergrounds: u32,
    pub lawn_ticks: u32,
    pub peak_adults: u32,
    pub peak_grazing: u32,
    pub peak_population: u32,
    pub toggles: u32,
    colony_cooldown: u32,
    was_out: bool,
    bolt_cooldown: u32,
    stillness_gate: u32,
}

impl Default for RabbitEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            lawn: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Dawn,
            activity: 0,
            foxes_hunting: 0,
            alarm_permille: 0,
            warren_kits: 0,
            kits: 0,
            youngsters: 0,
            adults: 0,
            grazing: 0,
            frozen_count: 0,
            bolted_count: 0,
            keeping_stillness: false,
            head_lawn: 0,
            habitat_cells: 0,
            lawn_cells: 0,
            max_ears: 0,
            ticks: 0,
            emerged: 0,
            dispersed: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            nibbles: 0,
            thumps: 0,
            freezes: 0,
            binkies: 0,
            steps: 0,
            colonies: 0,
            stillnesses: 0,
            stillness_points: 0,
            bolts: 0,
            bolted_up: 0,
            undergrounds: 0,
            lawn_ticks: 0,
            peak_adults: 0,
            peak_grazing: 0,
            peak_population: 0,
            toggles: 0,
            colony_cooldown: 0,
            was_out: false,
            bolt_cooldown: 0,
            stillness_gate: 0,
        }
    }
}

/// Deterministic cell hash: same turf,
/// same colony.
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

impl RabbitEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real grazing turf.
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
        self.lawn = vec![0; cells];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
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
    pub fn lawn_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.lawn.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Rabbit> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                RabbitStage::Adult => 3,
                RabbitStage::Youngster => 2,
                RabbitStage::Kit => 1,
                RabbitStage::Warren => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: RabbitSpecies,
        stage: RabbitStage,
    ) {
        if self.population.len() < RABBIT_POPULATION_CAP {
            self.population.push(Rabbit {
                pos,
                species,
                stage,
                ..Rabbit::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &RabbitFields<'_>, idx: usize) -> u8 {
        rabbit_habitat_strength(
            RabbitFields::get(fields.depth, idx),
            RabbitFields::get(fields.moisture, idx),
            RabbitFields::get(fields.density, idx),
            RabbitFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// grazing turf: adults and youngsters on the
    /// short turf, kits and warren kits in the cover
    /// behind it — every stage in progress so the
    /// lifecycle is visible from the first minute.
    /// On a bare board the densest flora stands in
    /// for the grazing turf.
    fn seed_population(&mut self, fields: &RabbitFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the grass.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        RabbitFields::get(fields.moisture, idx)
                            .saturating_add(
                                RabbitFields::get(
                                    fields.density,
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
                cell_hash(self.seed, point.x, point.y, 0x8A11),
            )
        });
        let stages = [
            (RabbitStage::Adult, 6usize),
            (RabbitStage::Youngster, 3),
            (RabbitStage::Kit, 3),
            (RabbitStage::Warren, 3),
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
                    cell_hash(self.seed, point.x, point.y, 0x8AEC);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Rabbit {
                    pos: point,
                    species: RabbitSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Rabbit::default()
                });
                placed += 1;
            }
        }
    }
}

impl RabbitEngine {
    fn crop_lawn(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.lawn.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(RABBIT_MAX));
        }
    }

    /// Whether this rabbit is out of the warren
    /// right now: emerged, unbolted, unfrozen, and
    /// the hour kind. Warren kits lie still.
    fn is_out(&self, rabbit: &Rabbit) -> bool {
        rabbit.stage != RabbitStage::Warren
            && rabbit.bolted == 0
            && self.activity >= 300
    }

    /// Whether this rabbit is actually grazing:
    /// an adult or youngster, unbolted, unfrozen,
    /// out in a grazing hour.
    const fn is_grazing(&self, rabbit: &Rabbit) -> bool {
        matches!(
            rabbit.stage,
            RabbitStage::Adult | RabbitStage::Youngster
        ) && rabbit.bolted == 0
            && rabbit.frozen == 0
            && self.activity >= 300
    }

    /// One rabbit tick: refresh the grazing turf,
    /// age every stage, graze / thump / freeze /
    /// binky / litter, settle the stillness, fade
    /// the lawns. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: colony, lifecycle, stillness"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        foxes_hunting: i32,
        fields: &RabbitFields<'_>,
    ) -> Vec<RabbitEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = rabbit_activity_permille(phase, front);
        self.foxes_hunting = foxes_hunting;
        self.alarm_permille =
            rabbit_alarm_permille(foxes_hunting);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the grazing turf.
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
        self.colony_cooldown =
            self.colony_cooldown.saturating_sub(1);
        self.bolt_cooldown =
            self.bolt_cooldown.saturating_sub(1);
        self.stillness_gate =
            self.stillness_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the colony: every nearby
        // rabbit bolts for the warren, frozen or not.
        let mut bolted_up_now = 0u32;
        if sprinting {
            for rabbit in &mut self.population {
                if rabbit.stage != RabbitStage::Warren
                    && rabbit.bolted == 0
                    && manhattan(rabbit.pos, head) <= 3
                {
                    rabbit.bolted = RABBIT_BOLT_TICKS;
                    rabbit.frozen = 0;
                    rabbit.stillness = 0;
                    bolted_up_now =
                        bolted_up_now.saturating_add(1);
                }
            }
            if bolted_up_now > 0 {
                self.bolted_up =
                    self.bolted_up.saturating_add(bolted_up_now);
                if self.bolt_cooldown == 0 {
                    self.bolts =
                        self.bolts.saturating_add(1);
                    self.bolt_cooldown = 240;
                    events.push(RabbitEvent::Bolt {
                        count: bolted_up_now,
                    });
                }
            }
        }

        // Lifecycle and grazing behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == RabbitStage::Adult)
            .count();
        let mut newborns: Vec<Rabbit> = Vec::new();
        let mut thump_at: Vec<Point> = Vec::new();
        for i in 0..self.population.len() {
            let mut rabbit = self.population[i];
            rabbit.age = rabbit.age.saturating_add(1);
            rabbit.bolted = rabbit.bolted.saturating_sub(1);
            rabbit.frozen = rabbit.frozen.saturating_sub(1);
            rabbit.stillness_cooldown =
                rabbit.stillness_cooldown.saturating_sub(1);
            let idx = self.index(rabbit.pos).unwrap_or(0);
            let depth = RabbitFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                rabbit.pos.x,
                rabbit.pos.y,
                0x8A11 + u64::try_from(i).unwrap_or(0),
            );
            match rabbit.stage {
                RabbitStage::Warren => {
                    if rabbit.age >= RABBIT_WARREN_TICKS {
                        rabbit.stage = RabbitStage::Kit;
                        rabbit.age = 0;
                        self.emerged =
                            self.emerged.saturating_add(1);
                        events.push(RabbitEvent::Emerged {
                            species: rabbit.species,
                        });
                    }
                },
                RabbitStage::Kit => {
                    if rabbit.age >= RABBIT_KIT_TICKS {
                        rabbit.stage = RabbitStage::Youngster;
                        rabbit.age = 0;
                        self.dispersed =
                            self.dispersed.saturating_add(1);
                        events.push(RabbitEvent::Dispersed {
                            species: rabbit.species,
                        });
                    }
                },
                RabbitStage::Youngster => {
                    if rabbit.age >= RABBIT_YOUNGSTER_TICKS
                        && adults_now < RABBIT_ADULT_CAP
                    {
                        rabbit.stage = RabbitStage::Adult;
                        rabbit.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(rabbit.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            rabbit.species.mature_points()
                        } else {
                            0
                        };
                        events.push(RabbitEvent::Matured {
                            species: rabbit.species,
                            witnessed,
                            points,
                        });
                    }
                },
                RabbitStage::Adult => {},
            }
            // Out of the warren: one slow hop every
            // few ticks toward better turf. Grazing
            // rabbits nibble as they go; kits are
            // slower still. Frozen rabbits sit.
            if self.is_out(&rabbit) && rabbit.frozen == 0 {
                let step_every = if rabbit.stage
                    == RabbitStage::Kit
                {
                    RABBIT_STEP_TICKS + 3
                } else {
                    RABBIT_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = rabbit.pos;
                    rabbit.pos =
                        self.step_toward(rabbit.pos, fields, roll);
                    if rabbit.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(rabbit.pos).unwrap_or(0);
                    if self.is_grazing(&rabbit)
                        && RabbitFields::get(fields.density, here)
                            >= RABBIT_COVER_DENSITY_MIN
                        && roll % 1_000 < 400
                    {
                        self.nibbles =
                            self.nibbles.saturating_add(1);
                        self.crop_lawn(rabbit.pos, 9);
                    }
                }
                // The alarm: a grazing adult thumps
                // the warning, oftener the more foxes
                // hunt; the neighbours freeze below.
                if rabbit.stage == RabbitStage::Adult
                    && self.is_grazing(&rabbit)
                    && self.alarm_permille > 0
                    && roll % 1_000
                        < u64::from(self.alarm_permille) / 80
                {
                    self.thumps =
                        self.thumps.saturating_add(1);
                    thump_at.push(rabbit.pos);
                }
                // No foxes, kind hour: a grazing
                // rabbit binkies for joy.
                if self.is_grazing(&rabbit)
                    && self.alarm_permille == 0
                    && self.activity >= 850
                    && roll % 1_000 < 3
                {
                    self.binkies =
                        self.binkies.saturating_add(1);
                }
                // Litter into the warren: a new kit.
                // Rabbits are famously quick about it.
                if rabbit.stage == RabbitStage::Adult
                    && depth == 0
                    && RabbitFields::get(fields.density, idx) >= 4
                    && roll.is_multiple_of(1_200)
                    && self.population.len() + newborns.len()
                        < RABBIT_POPULATION_CAP
                {
                    newborns.push(Rabbit {
                        pos: rabbit.pos,
                        species: rabbit.species,
                        stage: RabbitStage::Warren,
                        ..Rabbit::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = rabbit;
        }
        // Every thump freezes the neighbours where
        // they sit (not the thumper: it already ran
        // its warning).
        if !thump_at.is_empty() {
            for rabbit in &mut self.population {
                if rabbit.stage == RabbitStage::Warren
                    || rabbit.bolted > 0
                    || rabbit.frozen > 0
                {
                    continue;
                }
                if thump_at.iter().any(|&at| {
                    at != rabbit.pos
                        && manhattan(at, rabbit.pos) <= 4
                }) {
                    rabbit.frozen = RABBIT_FREEZE_TICKS;
                    self.freezes =
                        self.freezes.saturating_add(1);
                }
            }
        }
        self.population.extend(newborns);
        // Departures: old adults leave the colony.
        self.population.retain(|s| {
            s.stage != RabbitStage::Adult
                || s.age < RABBIT_ADULT_TICKS
        });

        // Counts, colony, underground.
        self.warren_kits = 0;
        self.kits = 0;
        self.youngsters = 0;
        self.adults = 0;
        self.grazing = 0;
        self.frozen_count = 0;
        self.bolted_count = 0;
        self.max_ears = 0;
        for rabbit in &self.population {
            match rabbit.stage {
                RabbitStage::Warren => self.warren_kits += 1,
                RabbitStage::Kit => self.kits += 1,
                RabbitStage::Youngster => self.youngsters += 1,
                RabbitStage::Adult => self.adults += 1,
            }
            if rabbit.stage == RabbitStage::Adult {
                self.max_ears = self.max_ears.max(
                    rabbit_ear_span(rabbit.species, rabbit.age),
                );
            }
            if rabbit.stage != RabbitStage::Warren {
                if self.is_grazing(rabbit) {
                    self.grazing += 1;
                }
                if rabbit.frozen > 0 {
                    self.frozen_count += 1;
                }
                if rabbit.bolted > 0 || self.activity < 150 {
                    self.bolted_count += 1;
                }
            }
        }
        if self.grazing >= RABBIT_COLONY_MIN
            && self.colony_cooldown == 0
        {
            self.colonies =
                self.colonies.saturating_add(1);
            self.colony_cooldown =
                RABBIT_COLONY_COOLDOWN;
            events.push(RabbitEvent::Colony {
                grazing: self.grazing,
            });
        }
        if self.activity < 150
            && self.was_out
            && self.adults > 0
        {
            self.undergrounds =
                self.undergrounds.saturating_add(1);
            events.push(RabbitEvent::Underground {
                count: self.adults,
            });
        }
        self.was_out = out && self.grazing > 0;

        // Stillness: quiet company beside a grazing
        // adult completes it.
        self.keeping_stillness = false;
        if !sprinting
            && self.grazing > 0
            && self.stillness_gate == 0
        {
            let grazing = self.grazing;
            // Brave-stillness bonus: foxes hunting
            // and you stayed quiet anyway.
            let brave_bonus =
                u32::from(self.foxes_hunting >= 3) * 4;
            for rabbit in &mut self.population {
                if rabbit.stage != RabbitStage::Adult
                    || rabbit.bolted > 0
                    || rabbit.frozen > 0
                {
                    continue;
                }
                if rabbit.stillness_cooldown == 0
                    && manhattan(rabbit.pos, head) <= 3
                {
                    rabbit.stillness =
                        rabbit.stillness.saturating_add(1);
                    self.keeping_stillness = true;
                    if rabbit.stillness
                        >= RABBIT_STILLNESS_TICKS
                    {
                        rabbit.stillness = 0;
                        rabbit.stillness_cooldown = 1_200;
                        // One stillness at a time: the
                        // colony rests before the next.
                        self.stillness_gate = 1_200;
                        let points =
                            rabbit.species.stillness_points()
                                + grazing.min(6)
                                    .saturating_sub(1)
                                    * 2
                                + brave_bonus;
                        self.stillnesses =
                            self.stillnesses.saturating_add(1);
                        self.stillness_points = self
                            .stillness_points
                            .saturating_add(points);
                        events.push(RabbitEvent::Stillness {
                            species: rabbit.species,
                            grazing,
                            points,
                            total: self.stillnesses,
                        });
                    }
                } else if rabbit.stillness > 0
                    && self.ticks.is_multiple_of(4)
                {
                    rabbit.stillness =
                        rabbit.stillness.saturating_sub(1);
                }
            }
        }

        // Lawns linger long after the colony has
        // cropped them: they fade one step every
        // few ticks and never spread.
        if self.ticks.is_multiple_of(12) {
            for cell in &mut self.lawn {
                *cell = cell.saturating_sub(1);
            }
        }
        self.lawn_cells = 0;
        for &cell in &self.lawn {
            if cell >= 3 {
                self.lawn_cells =
                    self.lawn_cells.saturating_add(1);
            }
        }
        self.head_lawn = self.lawn_at(head);
        if self.head_lawn >= RABBIT_LAWN_MIN {
            self.lawn_ticks =
                self.lawn_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_grazing =
            self.peak_grazing.max(self.grazing);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy hop toward better turf, hash-
    /// jittered so the colony does not move in
    /// lockstep. Never into open water or flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &RabbitFields<'_>,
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
            if RabbitFields::get(fields.flame, idx) > 0
                || RabbitFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(RabbitFields::get(
                    fields.density,
                    idx,
                ))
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
            return "in the warren";
        }
        if self.activity < 150 {
            return "underground";
        }
        if self.frozen_count >= 3 {
            return "frozen";
        }
        if self.grazing >= RABBIT_COLONY_MIN {
            return "colony out";
        }
        if self.keeping_stillness {
            return "grazing beside you";
        }
        if self.grazing > 0 {
            return "grazing";
        }
        if self.bolted_count > 0 {
            return "bolted";
        }
        "waiting for dawn"
    }

    /// Board glyph at a cell: adult over youngster
    /// over kit over warren kit over lawn.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                RabbitStage::Adult => 'R',
                RabbitStage::Youngster => 'r',
                RabbitStage::Kit => 'o',
                RabbitStage::Warren => '○',
            });
        }
        if self.lawn_at(point) >= RABBIT_LAWN_MIN {
            return Some(',');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                RabbitStage::Adult => s.species.color(),
                RabbitStage::Youngster => (185, 155, 120),
                RabbitStage::Kit => (205, 180, 150),
                RabbitStage::Warren => (235, 220, 200),
            });
        }
        if self.lawn_at(point) >= RABBIT_LAWN_MIN {
            return Some((140, 190, 110));
        }
        None
    }

    /// Web/screenshot wash: coat over an adult,
    /// short-turf green where the lawn is cropped.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                RabbitStage::Adult => (s.species.color(), 0.4),
                RabbitStage::Youngster => ((185, 155, 120), 0.28),
                RabbitStage::Kit => ((205, 180, 150), 0.22),
                RabbitStage::Warren => ((235, 220, 200), 0.2),
            });
        }
        let lawn = self.lawn_at(point);
        if lawn >= 3 {
            return Some((
                (140, 190, 110),
                f32::from(lawn).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🐰 {} · {} adult · {} grazing · {} frozen · {} youngster · {} kit · {} warren · foxes hunting {} · thumps {} · ears {} [&]",
            self.display_state(),
            self.adults,
            self.grazing,
            self.frozen_count,
            self.youngsters,
            self.kits,
            self.warren_kits,
            rabbit_danger_foxes(self.foxes_hunting),
            self.thumps,
            self.max_ears,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.colonies >= 1 && self.stillnesses >= 3 {
            "Colony Keeper"
        } else if self.stillnesses >= 1 || self.peak_grazing >= 10
        {
            "Rabbit Friend"
        } else if self.colonies >= 1 || self.matured >= 2 {
            "Dawn Watcher"
        } else if self.matured >= 1 || self.emerged >= 1 {
            "Kit Spotter"
        } else {
            "Midday Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐰 Rabbit: {} matured ({} witnessed), {} kit(s) emerged, {} dispersed, {} litter(s), {} nibble(s), {} thump(s) ({} froze), {} binky(ies), {} step(s), {} colony(ies) out, {} stillness(es) +{} pts, {} bolt(s) ({} bolted), {} underground(s), {} lawn tick(s), peak {} adult / {} grazing, foxes hunting {}, longest ears {} — {}",
            self.matured,
            self.witnessed,
            self.emerged,
            self.dispersed,
            self.litters,
            self.nibbles,
            self.thumps,
            self.freezes,
            self.binkies,
            self.steps,
            self.colonies,
            self.stillnesses,
            self.stillness_points,
            self.bolts,
            self.bolted_up,
            self.undergrounds,
            self.lawn_ticks,
            self.peak_adults,
            self.peak_grazing,
            rabbit_danger_foxes(self.foxes_hunting),
            self.max_ears,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the rabbit
    /// fields if they are stale.
    pub fn ensure_rabbit(&mut self) {
        self.ensure_fox();
        self.rabbit
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the rabbit marks (`&`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_rabbit_view(&mut self) -> bool {
        self.ensure_rabbit();
        let view = self.rabbit.toggle_view();
        self.emit_audio(AudioEvent::Rabbit {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Rabbit,
            if view {
                format!(
                    "Rabbit view on: {}, {} adult(s) ({} grazing, {} frozen), {} youngster(s), {} kit(s), {} in the warren; linger quietly near a grazing rabbit to keep stillness, sprinting bolts the colony",
                    self.rabbit.display_state(),
                    self.rabbit.adults,
                    self.rabbit.grazing,
                    self.rabbit.frozen_count,
                    self.rabbit.youngsters,
                    self.rabbit.kits,
                    self.rabbit.warren_kits,
                )
            } else {
                "Rabbit view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Rabbit: colony marks {} (& toggles; kits wait in the warren, rabbits graze at dawn and dusk, quiet stillness is allowed).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Rabbit tick (see `rabbit.rs`): the lifecycle
    /// and colony over the final flora and water,
    /// alarmed by the Fox Engine's hunting count.
    /// Runs after fox, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every rabbit event narrated"
    )]
    pub fn update_rabbit(&mut self) {
        if self.state != GameState::Playing
            || !RabbitEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_rabbit();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = RabbitFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.rabbit.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            i32::try_from(self.fox.hunting).unwrap_or(0),
            &fields,
        );
        // A fresh lawn under the head is easy going.
        if self.rabbit.head_lawn >= RABBIT_LAWN_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                RabbitEvent::Matured {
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
                            format!("🐰 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Rabbit {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Rabbit,
                        if witnessed {
                            format!(
                                "A {} joined the colony beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} joined the colony somewhere in the turf",
                                species.name()
                            )
                        },
                    );
                },
                RabbitEvent::Colony { grazing } => {
                    self.emit_audio(AudioEvent::Rabbit {
                        moment: 0,
                        detail: u8::try_from(grazing.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐰 COLONY OUT".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Rabbit,
                        format!(
                            "A colony of {grazing} rabbits grazes the short turf; linger quietly near one to keep stillness"
                        ),
                    );
                },
                RabbitEvent::Stillness {
                    species,
                    grazing,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Rabbit {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐰 STILLNESS +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Rabbit,
                        format!(
                            "The {} grazed on beside you, +{points} points ({grazing} grazing, {total} stillness(es) this run)",
                            species.name()
                        ),
                    );
                },
                RabbitEvent::Bolt { count } => {
                    self.emit_audio(AudioEvent::Rabbit {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Rabbit,
                        format!(
                            "Sprinting bolted {count} rabbit(s) for the warren, white tails flashing"
                        ),
                    );
                },
                RabbitEvent::Underground { count } => {
                    self.emit_audio(AudioEvent::Rabbit {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Rabbit,
                        format!(
                            "{count} rabbit(s) go underground as the hour turns"
                        ),
                    );
                },
                RabbitEvent::Emerged { .. }
                | RabbitEvent::Dispersed { .. } => {},
            }
        }
    }
}
