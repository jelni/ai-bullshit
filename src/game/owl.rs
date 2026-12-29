//! Owl Engine: the night finally has a hunter.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): hedgehogs asleep by day, crickets quiet
//! until dusk, fireflies waiting for dark, and the
//! aviary logging `owl_strikes=0` — a phantom
//! predator striking from nowhere, because no owl
//! existed in any engine. The night had singers
//! and a light show, but nothing listening back.
//!
//! The Owl Engine makes the hunter real:
//!
//! * **A whole lifecycle in the roost trees.**
//!   Eggs in a hollow hatch downy owlets, who
//!   branch into fledglings before they hunt as
//!   adults. Five species, from the tawny owl to
//!   the rare eagle-owl, each with its own plumage
//!   and hoot pitch — the barn owl's screech
//!   among them.
//! * **Silent flight, loud prey.** Adults hunt at
//!   dusk and night on fringed wings that make no
//!   sound, stooping over the flora edge where
//!   prey rustles; three or more hunting together
//!   are a parliament. Frost does not stop an owl
//!   — winter is hunting weather — but rain and
//!   storm ground the parliament, and sprinting
//!   past flushes nearby owls from their perches.
//!   Hunting lays wing-shadow trails that linger
//!   after the parliament passes; running a fresh
//!   shadow is calm, easy going that gives a
//!   little stamina back.
//! * **Hunting by ear.** An owl's ears are
//!   asymmetric: it locates prey by sound alone.
//!   The louder the meadow — crickets singing,
//!   counted live from the Cricket Engine — the
//!   keener the hearing and the richer the stoops.
//!   The fauna now hunts the fauna.
//! * **Watching is a verb.** Linger quietly near
//!   a hunting adult while the parliament is out
//!   and you watch it work: points scaled by how
//!   many owls are hunting, with a bonus when
//!   prey is loud on a full night. Sprint past
//!   and the perch empties instead.
//! * **Visible.** Adults, fledglings, owlets,
//!   eggs, and wing-shadows paint in terminal,
//!   web, and screenshot; `#` toggles them, and
//!   the HUD segment reports the population by
//!   stage, how many are hunting, and the prey
//!   noise the parliament is hunting by.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, front, and the
//! Cricket Engine's singing count: the same roost
//! trees always hunt the same owls, in terminal,
//! web, screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most owls (all stages) alive at once.
pub const OWL_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const OWL_ADULT_CAP: usize = 8;
/// Ticks an egg rests in the hollow before hatching.
pub const OWL_EGG_TICKS: u32 = 600;
/// Ticks a wingless owlet branchs before wing buds show.
pub const OWL_OWLET_TICKS: u32 = 800;
/// Ticks a wing-bud fledgling grows before it hunts.
pub const OWL_FLEDGLING_TICKS: u32 = 1_000;
/// Ticks an adult lives before departing.
pub const OWL_ADULT_TICKS: u32 = 4_200;
/// Ticks between one-cell hops: a restless parliament.
pub const OWL_STEP_TICKS: u64 = 3;
/// Quiet ticks near a hunting adult that complete
/// one watch kept beside it.
pub const OWL_WATCH_TICKS: u32 = 110;
/// Owls hunting together that make a parliament.
pub const OWL_PARLIAMENT_MIN: u32 = 3;
/// Ticks between parliament announcements.
pub const OWL_PARLIAMENT_COOLDOWN: u32 = 900;
/// Ticks a startled owl stays flushed.
pub const OWL_FLUSH_TICKS: u32 = 120;
/// Shadow strength that rewards the head.
pub const OWL_SHADOW_MIN: u8 = 4;
/// Flora density worth hunting from.
pub const OWL_STOOP_DENSITY_MIN: u8 = 3;
/// Strongest habitat / shadow a cell holds.
pub const OWL_MAX: u8 = 9;
/// Singing crickets at which prey noise is full:
/// the parliament hears everything rustling.
pub const OWL_PREY_NOISE_FULL: i32 = 5;

/// The five species of the parliament, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OwlSpecies {
    #[default]
    Tawny,
    Little,
    Barn,
    LongEared,
    Eagle,
}

impl OwlSpecies {
    pub const ALL: [Self; 5] = [
        Self::Tawny,
        Self::Little,
        Self::Barn,
        Self::LongEared,
        Self::Eagle,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tawny => "tawny owl",
            Self::Little => "little owl",
            Self::Barn => "barn owl",
            Self::LongEared => "long-eared owl",
            Self::Eagle => "Eagle owl",
        }
    }

    /// Spine colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Tawny => (150, 105, 70),
            Self::Little => (120, 110, 95),
            Self::Barn => (235, 220, 190),
            Self::LongEared => (110, 85, 60),
            Self::Eagle => (90, 75, 65),
        }
    }

    /// Chirp pitch as a MIDI-ish note: the
    /// Eagle owl drums low, the snowy
    /// tree owl rings like a bell.
    #[must_use]
    pub const fn hoot_note(self) -> u8 {
        match self {
            Self::Tawny => 52,
            Self::Little => 64,
            Self::Barn => 68,
            Self::LongEared => 48,
            Self::Eagle => 40,
        }
    }

    /// Points one watch kept beside this species
    /// pays before the parliament multiplier.
    #[must_use]
    pub const fn watch_points(self) -> u32 {
        match self {
            Self::Tawny => 6,
            Self::Little => 8,
            Self::Barn => 12,
            Self::LongEared => 10,
            Self::Eagle => 18,
        }
    }

    /// Bonus for witneshunt this species' first hunt.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.watch_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Eagle,
            1..=3 => Self::LongEared,
            4..=7 => Self::Barn,
            8..=12 => Self::Little,
            _ => Self::Tawny,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OwlStage {
    #[default]
    Egg,
    Owlet,
    Fledgling,
    Adult,
}

impl OwlStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg in the hollow",
            Self::Owlet => "owlet",
            Self::Fledgling => "brancher fledgling",
            Self::Adult => "owl",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Owl {
    pub pos: Point,
    pub species: OwlSpecies,
    pub stage: OwlStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left flushed (startled).
    pub flushed: u32,
    /// Quiet ticks the head has spent watching.
    pub watch: u32,
    /// Ticks until this owl can be watchd again.
    pub watch_cooldown: u32,
}

/// Landscape snapshots one owl tick reads.
#[derive(Clone, Copy)]
pub struct OwlFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl OwlFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Roost-and-hunt strength of one cell.
///
/// Owls roost in dense flora and hunt the edge
/// where prey rustles: mid-density cover beside
/// open ground is home; open water and flame are
/// not, and sodden ground holds no perches.
#[must_use]
pub fn owl_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge = 9 - (i32::from(density) - 5).abs() * 2;
    let score = edge + (9 - i32::from(moisture)) / 4
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(OWL_MAX)))
        .unwrap_or(OWL_MAX)
}

/// How readily the parliament comes out, permille.
///
/// Dusk and night bring everyone out, clear and
/// leaf-fall nights and even frost are hunting
/// weather, midday is roosting, and rain or storm
/// grounds the parliament.
#[must_use]
pub const fn owl_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Heatwave => 700,
        Front::Bloom => 850,
        Front::Clear => 1_000,
        Front::LeafFall => 950,
        Front::Fog => 800,
        Front::Rain => 250,
        Front::Gale => 400,
        Front::Storm => 150,
        Front::Snowfall => 350,
        Front::Frost => 900,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 950,
        SunPhase::Dawn => 400,
        SunPhase::Day => 150,
    };
    front_share * phase_share / 1_000
}

/// Hearing permille at a prey-noise level.
///
/// Prey noise is crickets singing, counted live
/// from the Cricket Engine. Asymmetric ears locate
/// prey by sound alone: a silent meadow is still
/// huntable, a singing one is a map.
#[must_use]
pub const fn owl_hearing_permille(prey_noise: i32) -> u32 {
    let noise = if prey_noise < 0 {
        0
    } else if prey_noise > OWL_PREY_NOISE_FULL {
        OWL_PREY_NOISE_FULL
    } else {
        prey_noise
    };
    400 + noise.cast_unsigned() * 120
}

/// The prey noise the HUD reports, whole singing
/// crickets, never negative.
#[must_use]
pub const fn owl_prey_noise(prey_noise: i32) -> i32 {
    if prey_noise < 0 { 0 } else { prey_noise }
}

/// Something the owl engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwlEvent {
    /// An egg in the hollow hatched.
    Born { species: OwlSpecies },
    /// An owlet branched out of the hollow.
    Branched { species: OwlSpecies },
    /// A fledgling took its first hunt as an adult.
    Matured {
        species: OwlSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough owls hunting to make a parliament.
    Parliament { hunting: u32 },
    /// A quiet watch kept beside a hunting adult.
    Watch {
        species: OwlSpecies,
        hunting: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting flushed nearby owls from the perch.
    Flush { count: u32 },
    /// Weather grounded the parliament.
    Silent { count: u32 },
}

/// The parliament's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus parliament/silence latches, like neighbouring engines"
)]
#[serde(default)]
pub struct OwlEngine {
    /// Owl marks visible (`#` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Hunting strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Shadow strength per cell, laid by
    /// hunting owls and fading very slowly.
    pub shadow: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Owl>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Prey noise (crickets singing) as of the
    /// last tick, from the Cricket Engine.
    pub prey_noise: i32,
    /// Chirps per minute the parliament is keeping, by
    /// asymmetric ears at that prey noise.
    pub hearing_permille: u32,
    /// Stage counts as of the last tick.
    pub eggs: u32,
    pub owlets: u32,
    pub fledglings: u32,
    pub adults: u32,
    /// Owls currently out hunting.
    pub hunting: u32,
    /// Owls currently flushed.
    pub flushed_count: u32,
    /// Whether a watch is building beside the head.
    pub watching: bool,
    /// Shadow strength under the head.
    pub head_shadow: u8,
    /// Hunting cells as of the last tick.
    pub habitat_cells: u32,
    /// Shadowed cells as of the last tick.
    pub shadow_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub branched: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub clutches: u32,
    pub stoops: u32,
    pub steps: u32,
    pub parliaments: u32,
    pub watches: u32,
    pub watch_points: u32,
    pub flushes: u32,
    pub flushed_up: u32,
    pub silences: u32,
    pub shadow_ticks: u32,
    pub peak_adults: u32,
    pub peak_hunting: u32,
    pub peak_population: u32,
    pub toggles: u32,
    parliament_cooldown: u32,
    was_out: bool,
    flush_cooldown: u32,
    watch_gate: u32,
}

impl Default for OwlEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            shadow: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            prey_noise: 0,
            hearing_permille: 0,
            eggs: 0,
            owlets: 0,
            fledglings: 0,
            adults: 0,
            hunting: 0,
            flushed_count: 0,
            watching: false,
            head_shadow: 0,
            habitat_cells: 0,
            shadow_cells: 0,
            ticks: 0,
            born: 0,
            branched: 0,
            matured: 0,
            witnessed: 0,
            clutches: 0,
            stoops: 0,
            steps: 0,
            parliaments: 0,
            watches: 0,
            watch_points: 0,
            flushes: 0,
            flushed_up: 0,
            silences: 0,
            shadow_ticks: 0,
            peak_adults: 0,
            peak_hunting: 0,
            peak_population: 0,
            toggles: 0,
            parliament_cooldown: 0,
            was_out: false,
            flush_cooldown: 0,
            watch_gate: 0,
        }
    }
}

/// Deterministic cell hash: same roost trees,
/// same parliament.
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

impl OwlEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real hunting ground.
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
        self.shadow = vec![0; cells];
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
    pub fn shadow_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.shadow.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Owl> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                OwlStage::Adult => 3,
                OwlStage::Fledgling => 2,
                OwlStage::Owlet => 1,
                OwlStage::Egg => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: OwlSpecies,
        stage: OwlStage,
    ) {
        if self.population.len() < OWL_POPULATION_CAP {
            self.population.push(Owl {
                pos,
                species,
                stage,
                ..Owl::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &OwlFields<'_>, idx: usize) -> u8 {
        owl_habitat_strength(
            OwlFields::get(fields.depth, idx),
            OwlFields::get(fields.moisture, idx),
            OwlFields::get(fields.density, idx),
            OwlFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// hunting ground: adults and fledglings in the
    /// roost trees, owlets and eggs in the hollow
    /// beneath — every stage already in progress so
    /// the lifecycle is visible from the first
    /// minute. On a bare board the densest flora
    /// stands in for the hunting ground.
    fn seed_population(&mut self, fields: &OwlFields<'_>) {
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
                        OwlFields::get(fields.moisture, idx)
                            .saturating_add(
                                OwlFields::get(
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
            (OwlStage::Adult, 4usize),
            (OwlStage::Fledgling, 2),
            (OwlStage::Owlet, 2),
            (OwlStage::Egg, 2),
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
                self.population.push(Owl {
                    pos: point,
                    species: OwlSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Owl::default()
                });
                placed += 1;
            }
        }
    }
}

impl OwlEngine {
    fn lay_shadow(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.shadow.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(OWL_MAX));
        }
    }

    /// Whether this owl is out in the grass
    /// right now: hatched, unflushed, and the
    /// weather kind. The young forage; only adults
    /// hunt.
    fn is_out(&self, owl: &Owl) -> bool {
        owl.stage != OwlStage::Egg
            && owl.flushed == 0
            && self.activity >= 300
    }

    /// Whether this owl is actually hunting:
    /// an adult, unflushed, out at dusk in air warm
    /// enough for shadow.
    fn is_hunting(&self, owl: &Owl) -> bool {
        owl.stage == OwlStage::Adult
            && owl.flushed == 0
            && self.activity >= 300
    }

    /// One owl tick: refresh the hunting ground,
    /// age every stage, hunt / lay shadows / lay
    /// clutches, settle the watch, fade the shadows.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: parliament, lifecycle, parliament, watch"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        prey_noise: i32,
        fields: &OwlFields<'_>,
    ) -> Vec<OwlEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = owl_activity_permille(phase, front);
        self.prey_noise = prey_noise;
        self.hearing_permille =
            owl_hearing_permille(prey_noise);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the hunting ground.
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
        self.parliament_cooldown =
            self.parliament_cooldown.saturating_sub(1);
        self.flush_cooldown =
            self.flush_cooldown.saturating_sub(1);
        self.watch_gate = self.watch_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the parliament: every nearby
        // owl flushes from the perch.
        let mut flushed_up_now = 0u32;
        if sprinting {
            for owl in &mut self.population {
                if owl.stage != OwlStage::Egg
                    && owl.flushed == 0
                    && manhattan(owl.pos, head) <= 3
                {
                    owl.flushed = OWL_FLUSH_TICKS;
                    owl.watch = 0;
                    flushed_up_now =
                        flushed_up_now.saturating_add(1);
                }
            }
            if flushed_up_now > 0 {
                self.flushed_up =
                    self.flushed_up.saturating_add(flushed_up_now);
                if self.flush_cooldown == 0 {
                    self.flushes =
                        self.flushes.saturating_add(1);
                    self.flush_cooldown = 240;
                    events.push(OwlEvent::Flush {
                        count: flushed_up_now,
                    });
                }
            }
        }

        // Lifecycle and hunting behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == OwlStage::Adult)
            .count();
        let mut newborns: Vec<Owl> = Vec::new();
        for i in 0..self.population.len() {
            let mut owl = self.population[i];
            owl.age = owl.age.saturating_add(1);
            owl.flushed = owl.flushed.saturating_sub(1);
            owl.watch_cooldown =
                owl.watch_cooldown.saturating_sub(1);
            let idx = self.index(owl.pos).unwrap_or(0);
            let depth = OwlFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                owl.pos.x,
                owl.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match owl.stage {
                OwlStage::Egg => {
                    if owl.age >= OWL_EGG_TICKS {
                        owl.stage = OwlStage::Owlet;
                        owl.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(OwlEvent::Born {
                            species: owl.species,
                        });
                    }
                },
                OwlStage::Owlet => {
                    if owl.age >= OWL_OWLET_TICKS {
                        owl.stage = OwlStage::Fledgling;
                        owl.age = 0;
                        self.branched =
                            self.branched.saturating_add(1);
                        events.push(OwlEvent::Branched {
                            species: owl.species,
                        });
                    }
                },
                OwlStage::Fledgling => {
                    if owl.age >= OWL_FLEDGLING_TICKS
                        && adults_now < OWL_ADULT_CAP
                    {
                        owl.stage = OwlStage::Adult;
                        owl.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(owl.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            owl.species.mature_points()
                        } else {
                            0
                        };
                        events.push(OwlEvent::Matured {
                            species: owl.species,
                            witnessed,
                            points,
                        });
                    }
                },
                OwlStage::Adult => {},
            }
            // Out in the grass: one slow hop every
            // few ticks toward warmer, greener
            // ground. Hunting adults lay a shadow
            // trail behind them. Owlets are slower
            // still.
            if self.is_out(&owl) {
                let step_every = if owl.stage
                    == OwlStage::Owlet
                {
                    OWL_STEP_TICKS + 3
                } else {
                    OWL_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = owl.pos;
                    owl.pos =
                        self.step_toward(owl.pos, fields, roll);
                    if owl.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(owl.pos).unwrap_or(0);
                    if self.is_hunting(&owl)
                        && OwlFields::get(fields.density, here)
                            >= OWL_STOOP_DENSITY_MIN
                        && roll % 1_000
                            < u64::from(self.hearing_permille) / 4
                    {
                        self.stoops =
                            self.stoops.saturating_add(1);
                    }
                }
                if self.is_hunting(&owl) {
                    self.lay_shadow(owl.pos, 9);
                }
                // Lay a clutch into warm soil.
                if owl.stage == OwlStage::Adult
                    && depth == 0
                    && OwlFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < OWL_POPULATION_CAP
                {
                    newborns.push(Owl {
                        pos: owl.pos,
                        species: owl.species,
                        stage: OwlStage::Egg,
                        ..Owl::default()
                    });
                    self.clutches =
                        self.clutches.saturating_add(1);
                }
            }
            self.population[i] = owl;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the parliament.
        self.population.retain(|s| {
            s.stage != OwlStage::Adult
                || s.age < OWL_ADULT_TICKS
        });

        // Counts, parliament, silence.
        self.eggs = 0;
        self.owlets = 0;
        self.fledglings = 0;
        self.adults = 0;
        self.hunting = 0;
        self.flushed_count = 0;
        for owl in &self.population {
            match owl.stage {
                OwlStage::Egg => self.eggs += 1,
                OwlStage::Owlet => self.owlets += 1,
                OwlStage::Fledgling => self.fledglings += 1,
                OwlStage::Adult => self.adults += 1,
            }
            if owl.stage != OwlStage::Egg {
                if self.is_hunting(owl) {
                    self.hunting += 1;
                }
                if owl.flushed > 0 || self.activity < 150 {
                    self.flushed_count += 1;
                }
            }
        }
        if self.hunting >= OWL_PARLIAMENT_MIN
            && self.parliament_cooldown == 0
        {
            self.parliaments =
                self.parliaments.saturating_add(1);
            self.parliament_cooldown =
                OWL_PARLIAMENT_COOLDOWN;
            events.push(OwlEvent::Parliament {
                hunting: self.hunting,
            });
        }
        if self.activity < 150
            && self.was_out
            && self.adults > 0
        {
            self.silences = self.silences.saturating_add(1);
            events.push(OwlEvent::Silent {
                count: self.adults,
            });
        }
        self.was_out = out && self.hunting > 0;

        // Watching: quiet company beside a hunting
        // adult completes the watch.
        self.watching = false;
        if !sprinting && self.hunting > 0 && self.watch_gate == 0 {
            let hunting = self.hunting;
            let dusk_bonus = u32::from(
                self.activity >= 850
                    && self.prey_noise >= 3,
            ) * 4;
            for owl in &mut self.population {
                if owl.stage != OwlStage::Adult
                    || owl.flushed > 0
                {
                    continue;
                }
                if owl.watch_cooldown == 0
                    && manhattan(owl.pos, head) <= 3
                {
                    owl.watch = owl.watch.saturating_add(1);
                    self.watching = true;
                    if owl.watch >= OWL_WATCH_TICKS {
                        owl.watch = 0;
                        owl.watch_cooldown = 1_200;
                        // One watch at a time: the
                        // parliament rests before the next.
                        self.watch_gate = 1_200;
                        let points = owl.species.watch_points()
                            + hunting.min(6).saturating_sub(1) * 2
                            + dusk_bonus;
                        self.watches =
                            self.watches.saturating_add(1);
                        self.watch_points = self
                            .watch_points
                            .saturating_add(points);
                        events.push(OwlEvent::Watch {
                            species: owl.species,
                            hunting,
                            points,
                            total: self.watches,
                        });
                    }
                } else if owl.watch > 0
                    && self.ticks.is_multiple_of(4)
                {
                    owl.watch = owl.watch.saturating_sub(1);
                }
            }
        }

        // Shadows linger long after the parliament has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.shadow {
                *cell = cell.saturating_sub(1);
            }
        }
        self.shadow_cells = 0;
        for &cell in &self.shadow {
            if cell >= 3 {
                self.shadow_cells =
                    self.shadow_cells.saturating_add(1);
            }
        }
        self.head_shadow = self.shadow_at(head);
        if self.head_shadow >= OWL_SHADOW_MIN {
            self.shadow_ticks =
                self.shadow_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_hunting = self.peak_hunting.max(self.hunting);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy hop toward warmer, greener
    /// ground, hash-jittered so the parliament does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &OwlFields<'_>,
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
            if OwlFields::get(fields.flame, idx) > 0
                || OwlFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(OwlFields::get(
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
            return "silent";
        }
        if self.activity < 150 {
            return "roosting";
        }
        if self.hunting >= OWL_PARLIAMENT_MIN {
            return "parliament";
        }
        if self.watching {
            return "watching";
        }
        if self.hunting > 0 {
            return "hunting";
        }
        if self.flushed_count > 0 {
            return "flushed";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: adult over fledgling
    /// over owlet over egg over shadow.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                OwlStage::Adult => '◉',
                OwlStage::Fledgling => '◎',
                OwlStage::Owlet => '·',
                OwlStage::Egg => '◌',
            });
        }
        if self.shadow_at(point) >= OWL_SHADOW_MIN {
            return Some('∼');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                OwlStage::Adult => s.species.color(),
                OwlStage::Fledgling => (190, 200, 140),
                OwlStage::Owlet => (220, 225, 180),
                OwlStage::Egg => (240, 235, 205),
            });
        }
        if self.shadow_at(point) >= OWL_SHADOW_MIN {
            return Some((200, 235, 190));
        }
        None
    }

    /// Web/screenshot wash: plumage over an
    /// adult, shadow-green where the parliament has sung.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                OwlStage::Adult => (s.species.color(), 0.4),
                OwlStage::Fledgling => ((190, 200, 140), 0.28),
                OwlStage::Owlet => ((220, 225, 180), 0.22),
                OwlStage::Egg => ((240, 235, 205), 0.2),
            });
        }
        let shadow = self.shadow_at(point);
        if shadow >= 3 {
            return Some((
                (200, 235, 190),
                f32::from(shadow).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦉 {} · {} adult · {} hunting · {} flushed · {} fledgling · {} owlet · {} egg · prey noise {} [#]",
            self.display_state(),
            self.adults,
            self.hunting,
            self.flushed_count,
            self.fledglings,
            self.owlets,
            self.eggs,
            owl_prey_noise(self.prey_noise),
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.parliaments >= 1 && self.watches >= 3 {
            "Parliament Keeper"
        } else if self.watches >= 1 || self.peak_hunting >= 8 {
            "Owl Watcher"
        } else if self.parliaments >= 1 || self.matured >= 2 {
            "Dusk Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Molt Spotter"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦉 Owl: {} matured ({} witnessed), {} hatched, {} branched, {} clutch(es), {} hoot(s), {} hop(s), {} parliament(es), {} watch(s) +{} pts, {} flush(es) ({} flushed), {} silence(s), {} shadow tick(s), peak {} adult / {} hunting, prey noise {} — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.branched,
            self.clutches,
            self.stoops,
            self.steps,
            self.parliaments,
            self.watches,
            self.watch_points,
            self.flushes,
            self.flushed_up,
            self.silences,
            self.shadow_ticks,
            self.peak_adults,
            self.peak_hunting,
            owl_prey_noise(self.prey_noise),
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the owl
    /// fields if they are stale.
    pub fn ensure_owl(&mut self) {
        self.ensure_cricket();
        self.owl.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the owl marks (`#`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_owl_view(&mut self) -> bool {
        self.ensure_owl();
        let view = self.owl.toggle_view();
        self.emit_audio(AudioEvent::Owl {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Owl,
            if view {
                format!(
                    "Owl view on: {}, {} adult(s) ({} hunting, {} flushed), {} fledgling(s), {} owlet(s), {} egg(s); linger quietly near a hunting owl to watch, sprinting flushes the parliament",
                    self.owl.display_state(),
                    self.owl.adults,
                    self.owl.hunting,
                    self.owl.flushed_count,
                    self.owl.fledglings,
                    self.owl.owlets,
                    self.owl.eggs,
                )
            } else {
                "Owl view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Owl: parliament marks {} (# toggles; eggs hatch owlets, owls hunt at dusk, quiet company watches).",
                if view { "shown" } else { "flushed" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Owl tick (see `owl.rs`): the lifecycle
    /// and parliament over the final flora, water, and
    /// Cricket Engine prey noise. Runs after cricket,
    /// before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every owl event narrated"
    )]
    pub fn update_owl(&mut self) {
        if self.state != GameState::Playing
            || !OwlEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_owl();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = OwlFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.owl.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            i32::try_from(self.cricket.singing).unwrap_or(0),
            &fields,
        );
        // A fresh shadow trail under the head is calm,
        // easy going.
        if self.owl.head_shadow >= OWL_SHADOW_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                OwlEvent::Matured {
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
                            format!("🦉 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Owl {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Owl,
                        if witnessed {
                            format!(
                                "A {} took its first hunt beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} took its first hunt somewhere in the roost trees",
                                species.name()
                            )
                        },
                    );
                },
                OwlEvent::Parliament { hunting } => {
                    self.emit_audio(AudioEvent::Owl {
                        moment: 0,
                        detail: u8::try_from(hunting.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦉 CHORUS".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Owl,
                        format!(
                            "A parliament of {hunting} owls hunts in the roost trees; linger quietly near one to watch"
                        ),
                    );
                },
                OwlEvent::Watch {
                    species,
                    hunting,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Owl {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦉 LISTEN +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Owl,
                        format!(
                            "You watched to the {}, +{points} points ({hunting} hunting, {total} watch(s) this run)",
                            species.name()
                        ),
                    );
                },
                OwlEvent::Flush { count } => {
                    self.emit_audio(AudioEvent::Owl {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Owl,
                        format!(
                            "Sprinting flushed {count} owl(s) from the perch; the parliament stops"
                        ),
                    );
                },
                OwlEvent::Silent { count } => {
                    self.emit_audio(AudioEvent::Owl {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Owl,
                        format!(
                            "{count} owl(s) roost as the weather grounds the parliament"
                        ),
                    );
                },
                OwlEvent::Born { .. }
                | OwlEvent::Branched { .. } => {},
            }
        }
    }
}
