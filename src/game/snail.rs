//! Snail Engine: the meadow finally slows down.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! runs): dragonflies hawk by day, butterflies nectar,
//! frogs hide by day, fireflies sleep, bees sit
//! grounded — and rain grounds or silences nearly
//! everything. `snail`, `shell`, and `slime` appeared
//! in no engine. Nothing on the board loves the rain,
//! nothing moves slowly on purpose, and the damp
//! ground under the flora has no grazer at all.
//!
//! The Snail Engine puts the missing grazer in:
//!
//! * **A whole lifecycle in the damp soil.** Egg
//!   clusters buried in moist earth hatch into
//!   hatchlings, grow shells as juveniles, and harden
//!   into adults. Five species, from the common
//!   garden snail to the rare Roman, each with its
//!   own shell colour and radula rasp.
//! * **The rain parade.** Snails graze at dawn, dusk,
//!   and night, and rain or fog brings the whole
//!   population out at once; four or more grazing
//!   together are a procession. Dry midday sun slows
//!   them to a stop, and heat, drought, and frost
//!   seal them in their shells (aestivation).
//! * **Silver trails.** Grazing snails lay slime
//!   trails that glisten for a long while after they
//!   pass. Running a fresh trail is slick, easy
//!   going that gives a little stamina back, so a
//!   procession's route is a readable silver map.
//! * **Keeping pace is a verb.** Linger quietly near
//!   a grazing adult while the parade is out and you
//!   keep pace with it: points scaled by how many
//!   snails are grazing, with a bonus in the rain.
//!   Sprint past and every nearby snail retreats
//!   into its shell instead.
//! * **Visible.** Adults, juveniles, hatchlings,
//!   eggs, and trails paint in terminal, web, and
//!   screenshot; `_` toggles them, and the HUD
//!   segment reports the population by stage and
//!   how many are out grazing.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, and front: the
//! same damp meadow always parades the same snails,
//! in terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most snails (all stages) alive at once.
pub const SNAIL_POPULATION_CAP: usize = 26;
/// Most adults on the board at once.
pub const SNAIL_ADULT_CAP: usize = 12;
/// Ticks egg clusters incubate in damp soil.
pub const SNAIL_EGG_TICKS: u32 = 420;
/// Ticks a hatchling grazes before its shell grows.
pub const SNAIL_HATCHLING_TICKS: u32 = 650;
/// Ticks a juvenile grows before it is an adult.
pub const SNAIL_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const SNAIL_ADULT_TICKS: u32 = 3_000;
/// Ticks between one-cell grazes: snails are slow.
pub const SNAIL_STEP_TICKS: u64 = 6;
/// Quiet ticks near a grazing adult that complete
/// one pace kept beside it.
pub const SNAIL_PACE_TICKS: u32 = 80;
/// Snails grazing together that make a procession.
pub const SNAIL_PROCESSION_MIN: u32 = 4;
/// Ticks between procession announcements.
pub const SNAIL_PROCESSION_COOLDOWN: u32 = 900;
/// Ticks a startled snail stays in its shell.
pub const SNAIL_RETREAT_TICKS: u32 = 180;
/// Trail strength that rewards the head.
pub const SNAIL_TRAIL_MIN: u8 = 4;
/// Flora density worth grazing.
pub const SNAIL_GRAZE_DENSITY_MIN: u8 = 4;
/// Strongest habitat / trail a cell holds.
pub const SNAIL_MAX: u8 = 9;

/// The five species of the parade, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SnailSpecies {
    #[default]
    Garden,
    BandedGrove,
    WhiteLipped,
    Glass,
    Roman,
}

impl SnailSpecies {
    pub const ALL: [Self; 5] = [
        Self::Garden,
        Self::BandedGrove,
        Self::WhiteLipped,
        Self::Glass,
        Self::Roman,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Garden => "garden snail",
            Self::BandedGrove => "banded grove snail",
            Self::WhiteLipped => "white-lipped snail",
            Self::Glass => "glass snail",
            Self::Roman => "Roman snail",
        }
    }

    /// Shell colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Garden => (150, 110, 70),
            Self::BandedGrove => (215, 175, 80),
            Self::WhiteLipped => (230, 220, 195),
            Self::Glass => (170, 205, 190),
            Self::Roman => (190, 140, 95),
        }
    }

    /// Radula rasp pitch as a MIDI-ish note: the
    /// Roman rasps low and slow, the glass snail
    /// barely whispers.
    #[must_use]
    pub const fn rasp_note(self) -> u8 {
        match self {
            Self::Garden => 55,
            Self::BandedGrove => 59,
            Self::WhiteLipped => 62,
            Self::Glass => 67,
            Self::Roman => 48,
        }
    }

    /// Points one pace kept beside this species pays
    /// before the procession multiplier.
    #[must_use]
    pub const fn pace_points(self) -> u32 {
        match self {
            Self::Garden => 4,
            Self::BandedGrove => 6,
            Self::WhiteLipped => 8,
            Self::Glass => 10,
            Self::Roman => 14,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.pace_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Roman,
            1..=3 => Self::Glass,
            4..=7 => Self::WhiteLipped,
            8..=12 => Self::BandedGrove,
            _ => Self::Garden,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SnailStage {
    #[default]
    Egg,
    Hatchling,
    Juvenile,
    Adult,
}

impl SnailStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg cluster",
            Self::Hatchling => "hatchling",
            Self::Juvenile => "juvenile",
            Self::Adult => "snail",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Snail {
    pub pos: Point,
    pub species: SnailSpecies,
    pub stage: SnailStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left sealed in the shell (startled).
    pub sealed: u32,
    /// Quiet ticks the head has spent keeping pace.
    pub pace: u32,
    /// Ticks until this snail can be paced again.
    pub pace_cooldown: u32,
}

/// Landscape snapshots one snail tick reads.
#[derive(Clone, Copy)]
pub struct SnailFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl SnailFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Grazing strength of one cell.
///
/// Damp, vegetated soil is home; open water and
/// flame are not, and dry bare ground is a desert
/// a snail crosses only in the rain.
#[must_use]
pub fn snail_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = i32::from(moisture)
        + i32::from(density) / 2
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(SNAIL_MAX)))
        .unwrap_or(SNAIL_MAX)
}

/// How readily the parade comes out, permille.
///
/// Rain and fog at dusk or night bring everyone
/// out; dry midday slows them, heat and frost
/// seal them in their shells. The inverse of
/// every winged engine on the board.
#[must_use]
pub const fn snail_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Rain => 1_000,
        Front::Fog => 850,
        Front::Storm => 700,
        Front::LeafFall => 600,
        Front::Clear => 450,
        Front::Bloom => 400,
        Front::Gale => 300,
        Front::Heatwave => 80,
        Front::Snowfall => 60,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 900,
        SunPhase::Dawn => 850,
        SunPhase::Day => 650,
    };
    front_share * phase_share / 1_000
}

/// Something the snail engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnailEvent {
    /// An egg cluster hatched.
    Hatched { species: SnailSpecies },
    /// A hatchling grew its shell.
    Shelled { species: SnailSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: SnailSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough snails grazing to make a procession.
    Procession { grazing: u32 },
    /// A quiet pace kept beside a grazing adult.
    Pace {
        species: SnailSpecies,
        grazing: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting startled nearby snails into shells.
    Retreat { count: u32 },
    /// Heat, drought, or frost sealed the parade.
    Sealed { count: u32 },
}

/// The parade's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus procession/sealing latches, like neighbouring engines"
)]
#[serde(default)]
pub struct SnailEngine {
    /// Snail marks visible (`_` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Grazing strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Slime trail strength per cell, laid by
    /// grazing snails and fading very slowly.
    pub trail: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Snail>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub eggs: u32,
    pub hatchlings: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Snails currently out grazing.
    pub grazing: u32,
    /// Snails currently sealed in their shells.
    pub sealed_count: u32,
    /// Whether a pace is building beside the head.
    pub pacing: bool,
    /// Trail strength under the head.
    pub head_trail: u8,
    /// Grazing cells as of the last tick.
    pub habitat_cells: u32,
    /// Trailed cells as of the last tick.
    pub trail_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub hatched: u32,
    pub shelled: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub eggs_laid: u32,
    pub grazes: u32,
    pub steps: u32,
    pub processions: u32,
    pub paces: u32,
    pub pace_points: u32,
    pub retreats: u32,
    pub retreated: u32,
    pub sealings: u32,
    pub trail_ticks: u32,
    pub peak_adults: u32,
    pub peak_grazing: u32,
    pub peak_population: u32,
    pub toggles: u32,
    procession_cooldown: u32,
    was_out: bool,
    retreat_cooldown: u32,
    pace_gate: u32,
}

impl Default for SnailEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            trail: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            eggs: 0,
            hatchlings: 0,
            juveniles: 0,
            adults: 0,
            grazing: 0,
            sealed_count: 0,
            pacing: false,
            head_trail: 0,
            habitat_cells: 0,
            trail_cells: 0,
            ticks: 0,
            hatched: 0,
            shelled: 0,
            matured: 0,
            witnessed: 0,
            eggs_laid: 0,
            grazes: 0,
            steps: 0,
            processions: 0,
            paces: 0,
            pace_points: 0,
            retreats: 0,
            retreated: 0,
            sealings: 0,
            trail_ticks: 0,
            peak_adults: 0,
            peak_grazing: 0,
            peak_population: 0,
            toggles: 0,
            procession_cooldown: 0,
            was_out: false,
            retreat_cooldown: 0,
            pace_gate: 0,
        }
    }
}

/// Deterministic cell hash: same damp meadow,
/// same parade.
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

impl SnailEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real grazing ground.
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
        self.trail = vec![0; cells];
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
    pub fn trail_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.trail.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Snail> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                SnailStage::Adult => 3,
                SnailStage::Juvenile => 2,
                SnailStage::Hatchling => 1,
                SnailStage::Egg => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: SnailSpecies,
        stage: SnailStage,
    ) {
        if self.population.len() < SNAIL_POPULATION_CAP {
            self.population.push(Snail {
                pos,
                species,
                stage,
                ..Snail::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &SnailFields<'_>, idx: usize) -> u8 {
        snail_habitat_strength(
            SnailFields::get(fields.depth, idx),
            SnailFields::get(fields.moisture, idx),
            SnailFields::get(fields.density, idx),
            SnailFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// grazing ground: adults and juveniles under
    /// the damp flora, hatchlings and egg clusters
    /// in the moist soil — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a dry board the dampest
    /// flora stands in for the parade ground.
    fn seed_population(&mut self, fields: &SnailFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Dry board: damp flora is the parade.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        SnailFields::get(fields.moisture, idx)
                            .saturating_add(
                                SnailFields::get(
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
            (SnailStage::Adult, 6usize),
            (SnailStage::Juvenile, 3),
            (SnailStage::Hatchling, 2),
            (SnailStage::Egg, 2),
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
                self.population.push(Snail {
                    pos: point,
                    species: SnailSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Snail::default()
                });
                placed += 1;
            }
        }
    }
}

impl SnailEngine {
    fn lay_trail(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.trail.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(SNAIL_MAX));
        }
    }

    /// Whether this snail is out grazing right now:
    /// old enough, unsealed, and the weather kind.
    fn is_grazing(&self, snail: &Snail) -> bool {
        snail.stage != SnailStage::Egg
            && snail.sealed == 0
            && self.activity >= 300
    }

    /// One snail tick: refresh the grazing ground,
    /// age every stage, graze / lay trails / lay
    /// eggs, settle the pace, fade the trails.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: parade, lifecycle, procession, pace"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &SnailFields<'_>,
    ) -> Vec<SnailEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = snail_activity_permille(phase, front);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the grazing ground.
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
        self.procession_cooldown =
            self.procession_cooldown.saturating_sub(1);
        self.retreat_cooldown =
            self.retreat_cooldown.saturating_sub(1);
        self.pace_gate = self.pace_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the parade: every nearby
        // snail retreats into its shell.
        let mut retreated_now = 0u32;
        if sprinting {
            for snail in &mut self.population {
                if snail.stage != SnailStage::Egg
                    && snail.sealed == 0
                    && manhattan(snail.pos, head) <= 3
                {
                    snail.sealed = SNAIL_RETREAT_TICKS;
                    snail.pace = 0;
                    retreated_now =
                        retreated_now.saturating_add(1);
                }
            }
            if retreated_now > 0 {
                self.retreated =
                    self.retreated.saturating_add(retreated_now);
                if self.retreat_cooldown == 0 {
                    self.retreats =
                        self.retreats.saturating_add(1);
                    self.retreat_cooldown = 240;
                    events.push(SnailEvent::Retreat {
                        count: retreated_now,
                    });
                }
            }
        }

        // Lifecycle and grazing behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == SnailStage::Adult)
            .count();
        let mut newborns: Vec<Snail> = Vec::new();
        for i in 0..self.population.len() {
            let mut snail = self.population[i];
            snail.age = snail.age.saturating_add(1);
            snail.sealed = snail.sealed.saturating_sub(1);
            snail.pace_cooldown =
                snail.pace_cooldown.saturating_sub(1);
            let idx = self.index(snail.pos).unwrap_or(0);
            let depth = SnailFields::get(fields.depth, idx);
            let moisture =
                SnailFields::get(fields.moisture, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                snail.pos.x,
                snail.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match snail.stage {
                SnailStage::Egg => {
                    if snail.age >= SNAIL_EGG_TICKS {
                        snail.stage = SnailStage::Hatchling;
                        snail.age = 0;
                        self.hatched =
                            self.hatched.saturating_add(1);
                        events.push(SnailEvent::Hatched {
                            species: snail.species,
                        });
                    }
                },
                SnailStage::Hatchling => {
                    if snail.age >= SNAIL_HATCHLING_TICKS {
                        snail.stage = SnailStage::Juvenile;
                        snail.age = 0;
                        self.shelled =
                            self.shelled.saturating_add(1);
                        events.push(SnailEvent::Shelled {
                            species: snail.species,
                        });
                    }
                },
                SnailStage::Juvenile => {
                    if snail.age >= SNAIL_JUVENILE_TICKS
                        && adults_now < SNAIL_ADULT_CAP
                    {
                        snail.stage = SnailStage::Adult;
                        snail.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(snail.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            snail.species.mature_points()
                        } else {
                            0
                        };
                        events.push(SnailEvent::Matured {
                            species: snail.species,
                            witnessed,
                            points,
                        });
                    }
                },
                SnailStage::Adult => {},
            }
            // Grazing: one slow cell every few ticks
            // toward damper, greener ground, laying
            // a silver trail behind. Hatchlings are
            // slower still.
            if self.is_grazing(&snail) {
                let step_every = if snail.stage
                    == SnailStage::Hatchling
                {
                    SNAIL_STEP_TICKS + 3
                } else {
                    SNAIL_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = snail.pos;
                    snail.pos =
                        self.step_toward(snail.pos, fields, roll);
                    if snail.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(snail.pos).unwrap_or(0);
                    if SnailFields::get(fields.density, here)
                        >= SNAIL_GRAZE_DENSITY_MIN
                    {
                        self.grazes =
                            self.grazes.saturating_add(1);
                    }
                }
                self.lay_trail(snail.pos, 9);
                // Bury an egg cluster in damp soil.
                if snail.stage == SnailStage::Adult
                    && depth == 0
                    && moisture >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < SNAIL_POPULATION_CAP
                {
                    newborns.push(Snail {
                        pos: snail.pos,
                        species: snail.species,
                        stage: SnailStage::Egg,
                        ..Snail::default()
                    });
                    self.eggs_laid =
                        self.eggs_laid.saturating_add(1);
                }
            }
            self.population[i] = snail;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the parade.
        self.population.retain(|s| {
            s.stage != SnailStage::Adult
                || s.age < SNAIL_ADULT_TICKS
        });

        // Counts, procession, sealing.
        self.eggs = 0;
        self.hatchlings = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.grazing = 0;
        self.sealed_count = 0;
        for snail in &self.population {
            match snail.stage {
                SnailStage::Egg => self.eggs += 1,
                SnailStage::Hatchling => self.hatchlings += 1,
                SnailStage::Juvenile => self.juveniles += 1,
                SnailStage::Adult => self.adults += 1,
            }
            if snail.stage != SnailStage::Egg {
                if self.is_grazing(snail) {
                    self.grazing += 1;
                }
                if snail.sealed > 0 || self.activity < 150 {
                    self.sealed_count += 1;
                }
            }
        }
        if self.grazing >= SNAIL_PROCESSION_MIN
            && self.procession_cooldown == 0
        {
            self.processions =
                self.processions.saturating_add(1);
            self.procession_cooldown =
                SNAIL_PROCESSION_COOLDOWN;
            events.push(SnailEvent::Procession {
                grazing: self.grazing,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0
        {
            self.sealings = self.sealings.saturating_add(1);
            events.push(SnailEvent::Sealed {
                count: self.adults,
            });
        }
        self.was_out = out && self.grazing > 0;

        // Keeping pace: quiet company beside a
        // grazing adult completes the slow ride.
        self.pacing = false;
        if !sprinting && self.grazing > 0 && self.pace_gate == 0 {
            let grazing = self.grazing;
            let rain_bonus = u32::from(self.activity >= 800) * 4;
            for snail in &mut self.population {
                if snail.stage != SnailStage::Adult
                    || snail.sealed > 0
                {
                    continue;
                }
                if snail.pace_cooldown == 0
                    && manhattan(snail.pos, head) <= 3
                {
                    snail.pace = snail.pace.saturating_add(1);
                    self.pacing = true;
                    if snail.pace >= SNAIL_PACE_TICKS {
                        snail.pace = 0;
                        snail.pace_cooldown = 600;
                        // One pace at a time: the
                        // parade rests before the next.
                        self.pace_gate = 300;
                        let points = snail.species.pace_points()
                            + grazing.min(6).saturating_sub(1) * 2
                            + rain_bonus;
                        self.paces =
                            self.paces.saturating_add(1);
                        self.pace_points = self
                            .pace_points
                            .saturating_add(points);
                        events.push(SnailEvent::Pace {
                            species: snail.species,
                            grazing,
                            points,
                            total: self.paces,
                        });
                    }
                } else if snail.pace > 0
                    && self.ticks.is_multiple_of(4)
                {
                    snail.pace = snail.pace.saturating_sub(1);
                }
            }
        }

        // Trails glisten long after the parade has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.trail {
                *cell = cell.saturating_sub(1);
            }
        }
        self.trail_cells = 0;
        for &cell in &self.trail {
            if cell >= 3 {
                self.trail_cells =
                    self.trail_cells.saturating_add(1);
            }
        }
        self.head_trail = self.trail_at(head);
        if self.head_trail >= SNAIL_TRAIL_MIN {
            self.trail_ticks =
                self.trail_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_grazing = self.peak_grazing.max(self.grazing);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One slow greedy step toward damper, greener
    /// ground, hash-jittered so the parade does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &SnailFields<'_>,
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
            if SnailFields::get(fields.flame, idx) > 0
                || SnailFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(SnailFields::get(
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
        if self.activity < 150 {
            return "sealed";
        }
        if self.grazing >= SNAIL_PROCESSION_MIN {
            return "procession";
        }
        if self.pacing {
            return "keeping pace";
        }
        if self.grazing > 0 {
            return "grazing";
        }
        if self.sealed_count > 0 {
            return "sheltering";
        }
        "waiting for rain"
    }

    /// Board glyph at a cell: adult over juvenile
    /// over hatchling over egg over trail.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                SnailStage::Adult => '@',
                SnailStage::Juvenile => 'o',
                SnailStage::Hatchling => '∘',
                SnailStage::Egg => '⁚',
            });
        }
        if self.trail_at(point) >= SNAIL_TRAIL_MIN {
            return Some('…');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                SnailStage::Adult => s.species.color(),
                SnailStage::Juvenile => (205, 185, 150),
                SnailStage::Hatchling => (225, 215, 190),
                SnailStage::Egg => (240, 235, 215),
            });
        }
        if self.trail_at(point) >= SNAIL_TRAIL_MIN {
            return Some((215, 225, 235));
        }
        None
    }

    /// Web/screenshot wash: shell colour over an
    /// adult, silver where the parade has passed.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                SnailStage::Adult => (s.species.color(), 0.4),
                SnailStage::Juvenile => ((205, 185, 150), 0.28),
                SnailStage::Hatchling => ((225, 215, 190), 0.22),
                SnailStage::Egg => ((240, 235, 215), 0.2),
            });
        }
        let trail = self.trail_at(point);
        if trail >= 3 {
            return Some((
                (215, 225, 235),
                f32::from(trail).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "@ {} · {} adult · {} grazing · {} sealed · {} juvenile · {} hatchling · {} egg [_]",
            self.display_state(),
            self.adults,
            self.grazing,
            self.sealed_count,
            self.juveniles,
            self.hatchlings,
            self.eggs,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.processions >= 1 && self.paces >= 3 {
            "Procession Leader"
        } else if self.paces >= 1 || self.peak_grazing >= 8 {
            "Pace Keeper"
        } else if self.processions >= 1 || self.matured >= 2 {
            "Rain Reader"
        } else if self.matured >= 1 || self.hatched >= 1 {
            "Shell Spotter"
        } else {
            "Dry Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "@ Snail: {} matured ({} witnessed), {} hatched, {} shelled, {} eggs laid, {} graze(s), {} step(s), {} procession(s), {} pace(s) +{} pts, {} retreat(s) ({} in shells), {} sealing(s), {} trail tick(s), peak {} adult / {} grazing — {}",
            self.matured,
            self.witnessed,
            self.hatched,
            self.shelled,
            self.eggs_laid,
            self.grazes,
            self.steps,
            self.processions,
            self.paces,
            self.pace_points,
            self.retreats,
            self.retreated,
            self.sealings,
            self.trail_ticks,
            self.peak_adults,
            self.peak_grazing,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the snail
    /// fields if they are stale.
    pub fn ensure_snail(&mut self) {
        self.ensure_dragonfly();
        self.snail.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the snail marks (`_`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_snail_view(&mut self) -> bool {
        self.ensure_snail();
        let view = self.snail.toggle_view();
        self.emit_audio(AudioEvent::Snail {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Snail,
            if view {
                format!(
                    "Snail view on: {}, {} adult(s) ({} grazing, {} sealed), {} juvenile(s), {} hatchling(s), {} egg cluster(s); linger quietly near a grazing snail to keep pace, sprinting startles them into their shells",
                    self.snail.display_state(),
                    self.snail.adults,
                    self.snail.grazing,
                    self.snail.sealed_count,
                    self.snail.juveniles,
                    self.snail.hatchlings,
                    self.snail.eggs,
                )
            } else {
                "Snail view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Snail: parade marks {} (_ toggles; eggs hatch, snails graze in the rain, quiet company keeps pace).",
                if view { "shown" } else { "sealed" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Snail tick (see `snail.rs`): the lifecycle
    /// and parade over the final flora and water.
    /// Runs after dragonfly, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every snail event narrated"
    )]
    pub fn update_snail(&mut self) {
        if self.state != GameState::Playing
            || !SnailEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_snail();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = SnailFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.snail.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // A fresh silver trail under the head is
        // slick, easy going.
        if self.snail.head_trail >= SNAIL_TRAIL_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                SnailEvent::Matured {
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
                            format!("@ +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Snail {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Snail,
                        if witnessed {
                            format!(
                                "A {} finished growing its shell beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} finished growing its shell somewhere in the damp flora",
                                species.name()
                            )
                        },
                    );
                },
                SnailEvent::Procession { grazing } => {
                    self.emit_audio(AudioEvent::Snail {
                        moment: 0,
                        detail: u8::try_from(grazing.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "@ PROCESSION".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Snail,
                        format!(
                            "A procession of {grazing} snails grazes the damp ground; linger quietly near one to keep pace"
                        ),
                    );
                },
                SnailEvent::Pace {
                    species,
                    grazing,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Snail {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("@ PACE +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Snail,
                        format!(
                            "You kept pace with the {}, +{points} points ({grazing} grazing, {total} pace(s) this run)",
                            species.name()
                        ),
                    );
                },
                SnailEvent::Retreat { count } => {
                    self.emit_audio(AudioEvent::Snail {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Snail,
                        format!(
                            "Sprinting startled {count} snail(s) into their shells; the parade stops"
                        ),
                    );
                },
                SnailEvent::Sealed { count } => {
                    self.emit_audio(AudioEvent::Snail {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Snail,
                        format!(
                            "{count} snail(s) seal themselves in their shells as the heat or frost takes the meadow"
                        ),
                    );
                },
                SnailEvent::Hatched { .. }
                | SnailEvent::Shelled { .. } => {},
            }
        }
    }
}
