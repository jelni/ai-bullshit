//! Hedgehog Engine: the meadow finally snuffles.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): snails shelter sealed by day, dragonflies
//! hawk, butterflies nectar, frogs hide, fireflies
//! sleep — and `hedgehog` appeared in no engine.
//! Nothing forages the ground at night, nothing
//! curls up when startled, and the leaf litter
//! under the flora rustles for nobody.
//!
//! The Hedgehog Engine puts the night forager in:
//!
//! * **A whole lifecycle in the leaf litter.** Nests
//!   tucked in dense brush bear hoglets, whose soft
//!   spines harden as juveniles before they ramble
//!   as adults. Five species, from the common
//!   hedgehog to the rare Brandt's, each with its
//!   own spine colour and snuffle pitch.
//! * **The dusk ramble.** Hedgehogs forage at dusk
//!   and night, leaf-fall brings the whole
//!   population out fattening, and four or more
//!   foraging together are a snuffle. Midday is for
//!   sleeping, frost sends everyone into
//!   hibernation, and sprinting past curls nearby
//!   hedgehogs into spiny balls.
//! * **Rustle trails.** Foraging hedgehogs stir the
//!   leaf litter into rustle trails that linger
//!   after they pass. Running a fresh rustle is
//!   easy, beetle-rich going that gives a little
//!   stamina back, so a ramble's route is a
//!   readable map in the litter.
//! * **Ambling along is a verb.** Linger quietly
//!   near a foraging adult while the ramble is out
//!   and you amble along with it: points scaled by
//!   how many hedgehogs are foraging, with a bonus
//!   at full dusk. Sprint past and every nearby
//!   hedgehog curls up instead.
//! * **Visible.** Adults, juveniles, hoglets,
//!   nests, and rustles paint in terminal, web, and
//!   screenshot; `!` toggles them, and the HUD
//!   segment reports the population by stage and
//!   how many are out foraging.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, and front: the
//! same leaf litter always rambles the same
//! hedgehogs, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most hedgehogs (all stages) alive at once.
pub const HEDGEHOG_POPULATION_CAP: usize = 20;
/// Most adults on the board at once.
pub const HEDGEHOG_ADULT_CAP: usize = 9;
/// Ticks a nest gestates in dense brush.
pub const HEDGEHOG_NEST_TICKS: u32 = 500;
/// Ticks a hoglet stays near the nest before its spines harden.
pub const HEDGEHOG_HOGLET_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const HEDGEHOG_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const HEDGEHOG_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell forages: a busy snuffle.
pub const HEDGEHOG_STEP_TICKS: u64 = 3;
/// Quiet ticks near a foraging adult that complete
/// one amble kept beside it.
pub const HEDGEHOG_AMBLE_TICKS: u32 = 70;
/// Hedgehogs foraging together that make a snuffle.
pub const HEDGEHOG_SNUFFLE_MIN: u32 = 4;
/// Ticks between snuffle announcements.
pub const HEDGEHOG_SNUFFLE_COOLDOWN: u32 = 900;
/// Ticks a startled hedgehog stays curled in a ball.
pub const HEDGEHOG_CURL_TICKS: u32 = 140;
/// Rustle strength that rewards the head.
pub const HEDGEHOG_RUSTLE_MIN: u8 = 4;
/// Flora density worth foraging.
pub const HEDGEHOG_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / rustle a cell holds.
pub const HEDGEHOG_MAX: u8 = 9;

/// The five species of the ramble, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HedgehogSpecies {
    #[default]
    Common,
    WhiteBreasted,
    LongEared,
    Desert,
    Brandts,
}

impl HedgehogSpecies {
    pub const ALL: [Self; 5] = [
        Self::Common,
        Self::WhiteBreasted,
        Self::LongEared,
        Self::Desert,
        Self::Brandts,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Common => "common hedgehog",
            Self::WhiteBreasted => "northern white-breasted hedgehog",
            Self::LongEared => "long-eared hedgehog",
            Self::Desert => "desert hedgehog",
            Self::Brandts => "Brandts hedgehog",
        }
    }

    /// Spine colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Common => (120, 85, 55),
            Self::WhiteBreasted => (185, 150, 105),
            Self::LongEared => (205, 170, 125),
            Self::Desert => (220, 190, 140),
            Self::Brandts => (95, 70, 50),
        }
    }

    /// Radula rasp pitch as a MIDI-ish note: the
    /// Brandt's snuffles low and slow, the desert hedgehog
    /// barely whispers.
    #[must_use]
    pub const fn snuffle_note(self) -> u8 {
        match self {
            Self::Common => 55,
            Self::WhiteBreasted => 59,
            Self::LongEared => 62,
            Self::Desert => 67,
            Self::Brandts => 48,
        }
    }

    /// Points one amble kept beside this species pays
    /// before the snuffle multiplier.
    #[must_use]
    pub const fn amble_points(self) -> u32 {
        match self {
            Self::Common => 4,
            Self::WhiteBreasted => 6,
            Self::LongEared => 8,
            Self::Desert => 10,
            Self::Brandts => 14,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.amble_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Brandts,
            1..=3 => Self::Desert,
            4..=7 => Self::LongEared,
            8..=12 => Self::WhiteBreasted,
            _ => Self::Common,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum HedgehogStage {
    #[default]
    Nest,
    Hoglet,
    Juvenile,
    Adult,
}

impl HedgehogStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nest => "nest cluster",
            Self::Hoglet => "hoglet",
            Self::Juvenile => "juvenile",
            Self::Adult => "hedgehog",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hedgehog {
    pub pos: Point,
    pub species: HedgehogSpecies,
    pub stage: HedgehogStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left curled in a ball (startled).
    pub curled: u32,
    /// Quiet ticks the head has spent keeping amble.
    pub amble: u32,
    /// Ticks until this hedgehog can be ambled again.
    pub amble_cooldown: u32,
}

/// Landscape snapshots one hedgehog tick reads.
#[derive(Clone, Copy)]
pub struct HedgehogFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl HedgehogFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Foraging strength of one cell.
///
/// Dense leaf litter is home; open water and
/// flame are not, and dry bare ground is a desert
/// a hedgehog crosses only at dusk.
#[must_use]
pub fn hedgehog_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = i32::from(density)
        + i32::from(moisture) / 2
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(HEDGEHOG_MAX)))
        .unwrap_or(HEDGEHOG_MAX)
}

/// How readily the ramble comes out, permille.
///
/// Dusk and night bring everyone out, leaf-fall
/// fattens them, midday is for sleeping, and
/// frost sends them into hibernation.
#[must_use]
pub const fn hedgehog_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 1_000,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Rain => 550,
        Front::Gale => 400,
        Front::Heatwave => 350,
        Front::Storm => 250,
        Front::Snowfall => 80,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 950,
        SunPhase::Dawn => 500,
        SunPhase::Day => 120,
    };
    front_share * phase_share / 1_000
}

/// Something the hedgehog engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HedgehogEvent {
    /// An nest cluster born.
    Born { species: HedgehogSpecies },
    /// A hoglet grew its spine.
    Spined { species: HedgehogSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: HedgehogSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough hedgehogs foraging to make a snuffle.
    Snuffle { foraging: u32 },
    /// A quiet amble kept beside a foraging adult.
    Amble {
        species: HedgehogSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting curled nearby hedgehogs into balls.
    Curl { count: u32 },
    /// Heat, drought, or frost curled the ramble.
    Hibernating { count: u32 },
}

/// The ramble's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus snuffle/sealing latches, like neighbouring engines"
)]
#[serde(default)]
pub struct HedgehogEngine {
    /// Hedgehog marks visible (`!` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Foraging strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Rustle strength per cell, laid by
    /// foraging hedgehogs and fading very slowly.
    pub rustle: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Hedgehog>,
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
    pub hoglets: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Hedgehogs currently out foraging.
    pub foraging: u32,
    /// Hedgehogs currently curled in balls.
    pub curled_count: u32,
    /// Whether a amble is building beside the head.
    pub ambling: bool,
    /// Rustle strength under the head.
    pub head_rustle: u8,
    /// Foraging cells as of the last tick.
    pub habitat_cells: u32,
    /// Rustleed cells as of the last tick.
    pub rustle_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub spined: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub forages: u32,
    pub steps: u32,
    pub snuffles: u32,
    pub ambles: u32,
    pub amble_points: u32,
    pub curls: u32,
    pub curled_up: u32,
    pub hibernations: u32,
    pub rustle_ticks: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    snuffle_cooldown: u32,
    was_out: bool,
    curl_cooldown: u32,
    amble_gate: u32,
}

impl Default for HedgehogEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            rustle: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            nests: 0,
            hoglets: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            curled_count: 0,
            ambling: false,
            head_rustle: 0,
            habitat_cells: 0,
            rustle_cells: 0,
            ticks: 0,
            born: 0,
            spined: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            forages: 0,
            steps: 0,
            snuffles: 0,
            ambles: 0,
            amble_points: 0,
            curls: 0,
            curled_up: 0,
            hibernations: 0,
            rustle_ticks: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            snuffle_cooldown: 0,
            was_out: false,
            curl_cooldown: 0,
            amble_gate: 0,
        }
    }
}

/// Deterministic cell hash: same leaf litter,
/// same ramble.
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

impl HedgehogEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real foraging ground.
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
        self.rustle = vec![0; cells];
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
    pub fn rustle_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.rustle.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Hedgehog> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                HedgehogStage::Adult => 3,
                HedgehogStage::Juvenile => 2,
                HedgehogStage::Hoglet => 1,
                HedgehogStage::Nest => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: HedgehogSpecies,
        stage: HedgehogStage,
    ) {
        if self.population.len() < HEDGEHOG_POPULATION_CAP {
            self.population.push(Hedgehog {
                pos,
                species,
                stage,
                ..Hedgehog::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &HedgehogFields<'_>, idx: usize) -> u8 {
        hedgehog_habitat_strength(
            HedgehogFields::get(fields.depth, idx),
            HedgehogFields::get(fields.moisture, idx),
            HedgehogFields::get(fields.density, idx),
            HedgehogFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// foraging ground: adults and juveniles under
    /// the leaf litter, hoglets and nests
    /// in the dense brush — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the densest
    /// flora stands in for the ramble ground.
    fn seed_population(&mut self, fields: &HedgehogFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the ramble.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        HedgehogFields::get(fields.moisture, idx)
                            .saturating_add(
                                HedgehogFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x59A1),
            )
        });
        let stages = [
            (HedgehogStage::Adult, 5usize),
            (HedgehogStage::Juvenile, 2),
            (HedgehogStage::Hoglet, 2),
            (HedgehogStage::Nest, 1),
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
                    cell_hash(self.seed, point.x, point.y, 0x59EC);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Hedgehog {
                    pos: point,
                    species: HedgehogSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Hedgehog::default()
                });
                placed += 1;
            }
        }
    }
}

impl HedgehogEngine {
    fn lay_rustle(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.rustle.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(HEDGEHOG_MAX));
        }
    }

    /// Whether this hedgehog is out foraging right now:
    /// old enough, uncurled, and the weather kind.
    fn is_foraging(&self, hedgehog: &Hedgehog) -> bool {
        hedgehog.stage != HedgehogStage::Nest
            && hedgehog.curled == 0
            && self.activity >= 300
    }

    /// One hedgehog tick: refresh the foraging ground,
    /// age every stage, forage / lay rustles / lay
    /// nests, settle the amble, fade the rustles.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ramble, lifecycle, snuffle, amble"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &HedgehogFields<'_>,
    ) -> Vec<HedgehogEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = hedgehog_activity_permille(phase, front);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the foraging ground.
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
        self.snuffle_cooldown =
            self.snuffle_cooldown.saturating_sub(1);
        self.curl_cooldown =
            self.curl_cooldown.saturating_sub(1);
        self.amble_gate = self.amble_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the ramble: every nearby
        // hedgehog curls into a ball.
        let mut curled_up_now = 0u32;
        if sprinting {
            for hedgehog in &mut self.population {
                if hedgehog.stage != HedgehogStage::Nest
                    && hedgehog.curled == 0
                    && manhattan(hedgehog.pos, head) <= 3
                {
                    hedgehog.curled = HEDGEHOG_CURL_TICKS;
                    hedgehog.amble = 0;
                    curled_up_now =
                        curled_up_now.saturating_add(1);
                }
            }
            if curled_up_now > 0 {
                self.curled_up =
                    self.curled_up.saturating_add(curled_up_now);
                if self.curl_cooldown == 0 {
                    self.curls =
                        self.curls.saturating_add(1);
                    self.curl_cooldown = 240;
                    events.push(HedgehogEvent::Curl {
                        count: curled_up_now,
                    });
                }
            }
        }

        // Lifecycle and foraging behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == HedgehogStage::Adult)
            .count();
        let mut newborns: Vec<Hedgehog> = Vec::new();
        for i in 0..self.population.len() {
            let mut hedgehog = self.population[i];
            hedgehog.age = hedgehog.age.saturating_add(1);
            hedgehog.curled = hedgehog.curled.saturating_sub(1);
            hedgehog.amble_cooldown =
                hedgehog.amble_cooldown.saturating_sub(1);
            let idx = self.index(hedgehog.pos).unwrap_or(0);
            let depth = HedgehogFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                hedgehog.pos.x,
                hedgehog.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match hedgehog.stage {
                HedgehogStage::Nest => {
                    if hedgehog.age >= HEDGEHOG_NEST_TICKS {
                        hedgehog.stage = HedgehogStage::Hoglet;
                        hedgehog.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(HedgehogEvent::Born {
                            species: hedgehog.species,
                        });
                    }
                },
                HedgehogStage::Hoglet => {
                    if hedgehog.age >= HEDGEHOG_HOGLET_TICKS {
                        hedgehog.stage = HedgehogStage::Juvenile;
                        hedgehog.age = 0;
                        self.spined =
                            self.spined.saturating_add(1);
                        events.push(HedgehogEvent::Spined {
                            species: hedgehog.species,
                        });
                    }
                },
                HedgehogStage::Juvenile => {
                    if hedgehog.age >= HEDGEHOG_JUVENILE_TICKS
                        && adults_now < HEDGEHOG_ADULT_CAP
                    {
                        hedgehog.stage = HedgehogStage::Adult;
                        hedgehog.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(hedgehog.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            hedgehog.species.mature_points()
                        } else {
                            0
                        };
                        events.push(HedgehogEvent::Matured {
                            species: hedgehog.species,
                            witnessed,
                            points,
                        });
                    }
                },
                HedgehogStage::Adult => {},
            }
            // Foraging: one slow cell every few ticks
            // toward damper, greener ground, laying
            // a leaf-litter rustle behind. Hoglets are
            // slower still.
            if self.is_foraging(&hedgehog) {
                let step_every = if hedgehog.stage
                    == HedgehogStage::Hoglet
                {
                    HEDGEHOG_STEP_TICKS + 3
                } else {
                    HEDGEHOG_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = hedgehog.pos;
                    hedgehog.pos =
                        self.step_toward(hedgehog.pos, fields, roll);
                    if hedgehog.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(hedgehog.pos).unwrap_or(0);
                    if HedgehogFields::get(fields.density, here)
                        >= HEDGEHOG_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_rustle(hedgehog.pos, 9);
                // Tuck a nest into dense brush.
                if hedgehog.stage == HedgehogStage::Adult
                    && depth == 0
                    && HedgehogFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < HEDGEHOG_POPULATION_CAP
                {
                    newborns.push(Hedgehog {
                        pos: hedgehog.pos,
                        species: hedgehog.species,
                        stage: HedgehogStage::Nest,
                        ..Hedgehog::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = hedgehog;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the ramble.
        self.population.retain(|s| {
            s.stage != HedgehogStage::Adult
                || s.age < HEDGEHOG_ADULT_TICKS
        });

        // Counts, snuffle, sealing.
        self.nests = 0;
        self.hoglets = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.curled_count = 0;
        for hedgehog in &self.population {
            match hedgehog.stage {
                HedgehogStage::Nest => self.nests += 1,
                HedgehogStage::Hoglet => self.hoglets += 1,
                HedgehogStage::Juvenile => self.juveniles += 1,
                HedgehogStage::Adult => self.adults += 1,
            }
            if hedgehog.stage != HedgehogStage::Nest {
                if self.is_foraging(hedgehog) {
                    self.foraging += 1;
                }
                if hedgehog.curled > 0 || self.activity < 150 {
                    self.curled_count += 1;
                }
            }
        }
        if self.foraging >= HEDGEHOG_SNUFFLE_MIN
            && self.snuffle_cooldown == 0
        {
            self.snuffles =
                self.snuffles.saturating_add(1);
            self.snuffle_cooldown =
                HEDGEHOG_SNUFFLE_COOLDOWN;
            events.push(HedgehogEvent::Snuffle {
                foraging: self.foraging,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0
        {
            self.hibernations = self.hibernations.saturating_add(1);
            events.push(HedgehogEvent::Hibernating {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping amble: quiet company beside a
        // foraging adult completes the amble.
        self.ambling = false;
        if !sprinting && self.foraging > 0 && self.amble_gate == 0 {
            let foraging = self.foraging;
            let dusk_bonus = u32::from(self.activity >= 850) * 4;
            for hedgehog in &mut self.population {
                if hedgehog.stage != HedgehogStage::Adult
                    || hedgehog.curled > 0
                {
                    continue;
                }
                if hedgehog.amble_cooldown == 0
                    && manhattan(hedgehog.pos, head) <= 3
                {
                    hedgehog.amble = hedgehog.amble.saturating_add(1);
                    self.ambling = true;
                    if hedgehog.amble >= HEDGEHOG_AMBLE_TICKS {
                        hedgehog.amble = 0;
                        hedgehog.amble_cooldown = 600;
                        // One amble at a time: the
                        // ramble rests before the next.
                        self.amble_gate = 600;
                        let points = hedgehog.species.amble_points()
                            + foraging.min(6).saturating_sub(1) * 2
                            + dusk_bonus;
                        self.ambles =
                            self.ambles.saturating_add(1);
                        self.amble_points = self
                            .amble_points
                            .saturating_add(points);
                        events.push(HedgehogEvent::Amble {
                            species: hedgehog.species,
                            foraging,
                            points,
                            total: self.ambles,
                        });
                    }
                } else if hedgehog.amble > 0
                    && self.ticks.is_multiple_of(4)
                {
                    hedgehog.amble = hedgehog.amble.saturating_sub(1);
                }
            }
        }

        // Rustles linger long after the ramble has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.rustle {
                *cell = cell.saturating_sub(1);
            }
        }
        self.rustle_cells = 0;
        for &cell in &self.rustle {
            if cell >= 3 {
                self.rustle_cells =
                    self.rustle_cells.saturating_add(1);
            }
        }
        self.head_rustle = self.rustle_at(head);
        if self.head_rustle >= HEDGEHOG_RUSTLE_MIN {
            self.rustle_ticks =
                self.rustle_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward denser, litter-rich
    /// ground, hash-jittered so the ramble does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &HedgehogFields<'_>,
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
            if HedgehogFields::get(fields.flame, idx) > 0
                || HedgehogFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(HedgehogFields::get(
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
            return "hibernating";
        }
        if self.activity < 150 {
            return "asleep";
        }
        if self.foraging >= HEDGEHOG_SNUFFLE_MIN {
            return "snuffle";
        }
        if self.ambling {
            return "ambling along";
        }
        if self.foraging > 0 {
            return "foraging";
        }
        if self.curled_count > 0 {
            return "curled up";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: adult over juvenile
    /// over hoglet over nest over rustle.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                HedgehogStage::Adult => 'ʰ',
                HedgehogStage::Juvenile => 'h',
                HedgehogStage::Hoglet => '·',
                HedgehogStage::Nest => '◌',
            });
        }
        if self.rustle_at(point) >= HEDGEHOG_RUSTLE_MIN {
            return Some('…');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                HedgehogStage::Adult => s.species.color(),
                HedgehogStage::Juvenile => (205, 185, 150),
                HedgehogStage::Hoglet => (225, 215, 190),
                HedgehogStage::Nest => (240, 235, 215),
            });
        }
        if self.rustle_at(point) >= HEDGEHOG_RUSTLE_MIN {
            return Some((215, 225, 235));
        }
        None
    }

    /// Web/screenshot wash: spine colour over an
    /// adult, leaf-litter where the ramble has passed.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                HedgehogStage::Adult => (s.species.color(), 0.4),
                HedgehogStage::Juvenile => ((205, 185, 150), 0.28),
                HedgehogStage::Hoglet => ((225, 215, 190), 0.22),
                HedgehogStage::Nest => ((240, 235, 215), 0.2),
            });
        }
        let rustle = self.rustle_at(point);
        if rustle >= 3 {
            return Some((
                (215, 225, 235),
                f32::from(rustle).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦔 {} · {} adult · {} foraging · {} curled · {} juvenile · {} hoglet · {} nest [!]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.curled_count,
            self.juveniles,
            self.hoglets,
            self.nests,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.snuffles >= 1 && self.ambles >= 3 {
            "Snuffle Leader"
        } else if self.ambles >= 1 || self.peak_foraging >= 8 {
            "Hog Whisperer"
        } else if self.snuffles >= 1 || self.matured >= 2 {
            "Dusk Reader"
        } else if self.matured >= 1 || self.born >= 1 {
            "Spine Spotter"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦔 Hedgehog: {} matured ({} witnessed), {} born, {} spined, {} litter(s), {} forage(s), {} step(s), {} snuffle(s), {} amble(s) +{} pts, {} curl(s) ({} curled), {} hibernation(s), {} rustle tick(s), peak {} adult / {} foraging — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.spined,
            self.litters,
            self.forages,
            self.steps,
            self.snuffles,
            self.ambles,
            self.amble_points,
            self.curls,
            self.curled_up,
            self.hibernations,
            self.rustle_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the hedgehog
    /// fields if they are stale.
    pub fn ensure_hedgehog(&mut self) {
        self.ensure_snail();
        self.hedgehog.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the hedgehog marks (`!`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_hedgehog_view(&mut self) -> bool {
        self.ensure_hedgehog();
        let view = self.hedgehog.toggle_view();
        self.emit_audio(AudioEvent::Hedgehog {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Hedgehog,
            if view {
                format!(
                    "Hedgehog view on: {}, {} adult(s) ({} foraging, {} curled), {} juvenile(s), {} hoglet(s), {} nest(s); linger quietly near a foraging hedgehog to amble along, sprinting curls them into balls",
                    self.hedgehog.display_state(),
                    self.hedgehog.adults,
                    self.hedgehog.foraging,
                    self.hedgehog.curled_count,
                    self.hedgehog.juveniles,
                    self.hedgehog.hoglets,
                    self.hedgehog.nests,
                )
            } else {
                "Hedgehog view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Hedgehog: ramble marks {} (! toggles; nests bear hoglets, hedgehogs forage at dusk, quiet company ambles along).",
                if view { "shown" } else { "curled" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Hedgehog tick (see `hedgehog.rs`): the lifecycle
    /// and ramble over the final flora and water.
    /// Runs after dragonfly, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every hedgehog event narrated"
    )]
    pub fn update_hedgehog(&mut self) {
        if self.state != GameState::Playing
            || !HedgehogEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_hedgehog();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = HedgehogFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.hedgehog.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // A fresh leaf-litter rustle under the head is
        // slick, easy going.
        if self.hedgehog.head_rustle >= HEDGEHOG_RUSTLE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                HedgehogEvent::Matured {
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
                            format!("🦔 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        if witnessed {
                            format!(
                                "A {} grew into its spines beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew into its spines somewhere in the leaf litter",
                                species.name()
                            )
                        },
                    );
                },
                HedgehogEvent::Snuffle { foraging } => {
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦔 SNUFFLE".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "A snuffle of {foraging} hedgehogs forages the leaf litter; linger quietly near one to amble along"
                        ),
                    );
                },
                HedgehogEvent::Amble {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦔 AMBLE +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "You kept amble with the {}, +{points} points ({foraging} foraging, {total} amble(s) this run)",
                            species.name()
                        ),
                    );
                },
                HedgehogEvent::Curl { count } => {
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "Sprinting curled {count} hedgehog(s) into spiny balls; the ramble stops"
                        ),
                    );
                },
                HedgehogEvent::Hibernating { count } => {
                    self.emit_audio(AudioEvent::Hedgehog {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hedgehog,
                        format!(
                            "{count} hedgehog(s) settle into hibernation as the frost takes the meadow"
                        ),
                    );
                },
                HedgehogEvent::Born { .. }
                | HedgehogEvent::Spined { .. } => {},
            }
        }
    }
}
