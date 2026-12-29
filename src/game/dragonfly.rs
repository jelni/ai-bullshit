//! Dragonfly Engine: the pond finally has a hunter.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! runs): butterflies nectar by day, frogs fall
//! silent and hide by day, fireflies sleep, bees sit
//! grounded — and `dragonfly`, `nymph`, and `hawker`
//! appeared in no engine. The air over the water,
//! the richest hunting ground on the board, is
//! empty: nothing darts, hovers, perches, or patrols
//! it, and the bloom's insects have no predator.
//!
//! The Dragonfly Engine puts the missing hunter in:
//!
//! * **A whole lifecycle across two worlds.** Eggs
//!   are dipped into the shallows, hatch into nymphs
//!   that stalk the wet cells underwater, climb out
//!   onto the bank as pale emergents, and harden
//!   into adults. Five species, from the common
//!   darter to the rare golden-ringed, each with its
//!   own colour and wing hum.
//! * **Hawking.** Adults fly by day and dusk in warm
//!   weather, darting cell to cell over water and
//!   bloom, snatching insects on the wing; a fresh
//!   flight draws neighbours up to join, so a patrol
//!   gathers. Four or more airborne together are a
//!   squadron. Night, rain, frost, and storm ground
//!   them on the reeds; sprinting past the bank
//!   scatters them to perches faster.
//! * **Wakes.** Egg-dips, darts, and low flights ring
//!   the water; rings spread cell to cell and fade.
//!   Running a waked cell is easy, cool going that
//!   gives a little stamina back, so a patrol's
//!   route is a readable trail.
//! * **The draft is a verb.** Linger quietly near a
//!   hawking adult while the squadron flies and you
//!   ride its slipstream: points scaled by how many
//!   wings are airborne. Sprint and the patrol
//!   scatters to the reeds instead.
//! * **Darts and hawks.** Perched adults launch in
//!   three-cell darts toward better hunting ground,
//!   emperors over open water, and hawk bloom
//!   insects while airborne.
//! * **Visible.** Adults, emergents, nymphs, eggs,
//!   and wakes paint in terminal, web, and
//!   screenshot; `)` toggles them, and the HUD
//!   segment reports the population by stage and
//!   the size of the patrol.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, pollinator bloom, flame, sun
//! phase, and front: the same pond always flies the
//! same patrol, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most dragonflies (all stages) alive at once.
pub const DRAGONFLY_POPULATION_CAP: usize = 26;
/// Most adults on the board at once.
pub const DRAGONFLY_ADULT_CAP: usize = 12;
/// Ticks eggs incubate in the shallows before hatching.
pub const DRAGONFLY_EGG_TICKS: u32 = 220;
/// Ticks a nymph stalks underwater before climbing out.
pub const DRAGONFLY_NYMPH_TICKS: u32 = 560;
/// Ticks an emergent hardens on the bank.
pub const DRAGONFLY_EMERGENT_TICKS: u32 = 420;
/// Ticks an adult lives before departing.
pub const DRAGONFLY_ADULT_TICKS: u32 = 2_600;
/// Ticks one hawking flight lasts.
pub const DRAGONFLY_FLIGHT_TICKS: u32 = 90;
/// Quiet ticks near a hawking adult that complete
/// one draft in its slipstream.
pub const DRAGONFLY_DRAFT_TICKS: u32 = 70;
/// Wings airborne together that make a squadron.
pub const DRAGONFLY_SQUADRON_MIN: u32 = 4;
/// Ticks between squadron announcements.
pub const DRAGONFLY_SQUADRON_COOLDOWN: u32 = 900;
/// Ticks a scattered adult stays perched on the reeds.
pub const DRAGONFLY_PERCH_TICKS: u32 = 160;
/// Wake strength that rewards the head.
pub const DRAGONFLY_WAKE_MIN: u8 = 4;
/// Bloom strength worth hawking over.
pub const DRAGONFLY_HAWK_BLOOM_MIN: u8 = 4;
/// Strongest habitat / wake a cell holds.
pub const DRAGONFLY_MAX: u8 = 9;

/// The five species of the patrol, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DragonflySpecies {
    #[default]
    CommonDarter,
    SouthernHawker,
    Emperor,
    BroadBodiedChaser,
    GoldenRinged,
}

impl DragonflySpecies {
    pub const ALL: [Self; 5] = [
        Self::CommonDarter,
        Self::SouthernHawker,
        Self::Emperor,
        Self::BroadBodiedChaser,
        Self::GoldenRinged,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CommonDarter => "common darter",
            Self::SouthernHawker => "southern hawker",
            Self::Emperor => "emperor",
            Self::BroadBodiedChaser => "broad-bodied chaser",
            Self::GoldenRinged => "golden-ringed",
        }
    }

    /// Body colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::CommonDarter => (205, 70, 55),
            Self::SouthernHawker => (70, 190, 120),
            Self::Emperor => (60, 140, 235),
            Self::BroadBodiedChaser => (120, 180, 225),
            Self::GoldenRinged => (235, 190, 60),
        }
    }

    /// Wing-hum pitch as a MIDI-ish note: the emperor
    /// drones low, the golden-ringed whines high.
    #[must_use]
    pub const fn wing_note(self) -> u8 {
        match self {
            Self::CommonDarter => 72,
            Self::SouthernHawker => 69,
            Self::Emperor => 62,
            Self::BroadBodiedChaser => 66,
            Self::GoldenRinged => 76,
        }
    }

    /// Points one draft beside this species pays
    /// before the squadron multiplier.
    #[must_use]
    pub const fn draft_points(self) -> u32 {
        match self {
            Self::CommonDarter => 4,
            Self::SouthernHawker => 6,
            Self::Emperor => 8,
            Self::BroadBodiedChaser => 10,
            Self::GoldenRinged => 14,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.draft_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::GoldenRinged,
            1..=3 => Self::BroadBodiedChaser,
            4..=7 => Self::Emperor,
            8..=12 => Self::SouthernHawker,
            _ => Self::CommonDarter,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DragonflyStage {
    #[default]
    Egg,
    Nymph,
    Emergent,
    Adult,
}

impl DragonflyStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg",
            Self::Nymph => "nymph",
            Self::Emergent => "emergent",
            Self::Adult => "dragonfly",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Dragonfly {
    pub pos: Point,
    pub species: DragonflySpecies,
    pub stage: DragonflyStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Hawking ticks remaining (adults only).
    pub hawking: u32,
    /// Ticks until this adult joins a neighbour.
    pub join_in: u32,
    /// Perched ticks after being scattered.
    pub perched: u32,
    /// Quiet ticks the head has spent in the slipstream.
    pub draft: u32,
    /// Ticks until this adult can be drafted again.
    pub draft_cooldown: u32,
    /// Ticks until the next dart is allowed.
    pub dart_cooldown: u32,
}

/// Landscape snapshots one dragonfly tick reads.
#[derive(Clone, Copy)]
pub struct DragonflyFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub bloom: &'a [u8],
    pub flame: &'a [u8],
}

impl DragonflyFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Patrol strength of one cell.
///
/// Open water to hunt over and damp bank to perch
/// on are home; flame and dry open ground are not.
/// `neighbour_depth` is the deepest adjacent cell,
/// so the bank scores by the water it borders.
#[must_use]
pub fn dragonfly_habitat_strength(
    depth: u8,
    neighbour_depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 {
        return 0;
    }
    let water = match depth {
        0 => {
            if neighbour_depth > 0 {
                4
            } else {
                0
            }
        },
        1..=3 => 5,
        4..=6 => 4,
        _ => 2,
    };
    let score = water
        + i32::from(moisture) / 3
        + i32::from(density) / 4
        - 1;
    u8::try_from(score.clamp(0, i32::from(DRAGONFLY_MAX)))
        .unwrap_or(DRAGONFLY_MAX)
}

/// How readily the patrol flies, permille: full
/// flight on a warm day, grounded by night, rain,
/// frost, and storm.
#[must_use]
pub const fn dragonfly_flight_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear | Front::Bloom | Front::Heatwave => 1_000,
        Front::LeafFall => 700,
        Front::Fog => 400,
        Front::Gale => 350,
        Front::Rain => 150,
        Front::Storm | Front::Snowfall | Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Day => 1_000,
        SunPhase::Dusk => 700,
        SunPhase::Dawn => 600,
        SunPhase::Night => 0,
    };
    front_share * phase_share / 1_000
}

/// Something the dragonfly engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragonflyEvent {
    /// Spawn hatched into nymphs.
    Hatched { species: DragonflySpecies },
    /// A nymph climbed out of the water.
    ClimbedOut { species: DragonflySpecies },
    /// An emergent hardened into an adult.
    Matured {
        species: DragonflySpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough wings airborne to make a squadron.
    Squadron { wings: u32 },
    /// A quiet draft completed in a hawking
    /// adult's slipstream.
    Draft {
        species: DragonflySpecies,
        wings: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting flushed nearby adults into hiding.
    Flush { count: u32 },
    /// The patrol grounded for the night / frost.
    Grounded { count: u32 },
}

/// The patrol's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus squadron/grounding latches, like neighbouring engines"
)]
#[serde(default)]
pub struct DragonflyEngine {
    /// Dragonfly marks visible (`)` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Patrol strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Wake strength per cell, rung by egg-dips,
    /// darts, and low flights, spreading and fading.
    pub wake: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Dragonfly>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Flight permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub eggs: u32,
    pub nymphs: u32,
    pub emergents: u32,
    pub adults: u32,
    /// Adults currently hawking.
    pub hawking: u32,
    /// Adults currently perched after a scatter.
    pub perched: u32,
    /// Whether a draft is building beside the head.
    pub drafting: bool,
    /// Wake strength under the head.
    pub head_wake: u8,
    /// Patrol cells as of the last tick.
    pub habitat_cells: u32,
    /// Waked cells as of the last tick.
    pub wake_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub hatched: u32,
    pub climbed_out: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub eggs_laid: u32,
    pub flights: u32,
    pub joins: u32,
    pub squadrons: u32,
    pub drafts: u32,
    pub draft_points: u32,
    pub flushes: u32,
    pub flushed: u32,
    pub groundings: u32,
    pub darts: u32,
    pub hawks: u32,
    pub wake_ticks: u32,
    pub peak_adults: u32,
    pub peak_hawking: u32,
    pub peak_population: u32,
    pub toggles: u32,
    squadron_cooldown: u32,
    was_airborne: bool,
    flush_cooldown: u32,
}

impl Default for DragonflyEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            wake: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            eggs: 0,
            nymphs: 0,
            emergents: 0,
            adults: 0,
            hawking: 0,
            perched: 0,
            drafting: false,
            head_wake: 0,
            habitat_cells: 0,
            wake_cells: 0,
            ticks: 0,
            hatched: 0,
            climbed_out: 0,
            matured: 0,
            witnessed: 0,
            eggs_laid: 0,
            flights: 0,
            joins: 0,
            squadrons: 0,
            drafts: 0,
            draft_points: 0,
            flushes: 0,
            flushed: 0,
            groundings: 0,
            darts: 0,
            hawks: 0,
            wake_ticks: 0,
            peak_adults: 0,
            peak_hawking: 0,
            peak_population: 0,
            toggles: 0,
            squadron_cooldown: 0,
            was_airborne: false,
            flush_cooldown: 0,
        }
    }
}

/// Deterministic cell hash: same pond, same patrol.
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

impl DragonflyEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real patrol ground.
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
        self.wake = vec![0; cells];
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
    pub fn wake_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.wake.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Dragonfly> {
        self.population
            .iter()
            .filter(|f| f.pos == point)
            .max_by_key(|f| match f.stage {
                DragonflyStage::Adult => 3,
                DragonflyStage::Emergent => 2,
                DragonflyStage::Nymph => 1,
                DragonflyStage::Egg => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: DragonflySpecies,
        stage: DragonflyStage,
    ) {
        if self.population.len() < DRAGONFLY_POPULATION_CAP {
            self.population.push(Dragonfly {
                pos,
                species,
                stage,
                ..Dragonfly::default()
            });
        }
        self.generated = true;
    }

    fn neighbour_depth(
        &self,
        fields: &DragonflyFields<'_>,
        point: Point,
    ) -> u8 {
        let mut best = 0u8;
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = i32::from(point.x) + dx;
            let ny = i32::from(point.y) + dy;
            if nx < 0 || ny < 0 {
                continue;
            }
            let (Ok(nx), Ok(ny)) =
                (u16::try_from(nx), u16::try_from(ny))
            else {
                continue;
            };
            if let Some(idx) = self.index(Point { x: nx, y: ny }) {
                best = best.max(DragonflyFields::get(fields.depth, idx));
            }
        }
        best
    }

    fn habitat_of(
        &self,
        fields: &DragonflyFields<'_>,
        idx: usize,
    ) -> u8 {
        let point = self.point_of(idx);
        dragonfly_habitat_strength(
            DragonflyFields::get(fields.depth, idx),
            self.neighbour_depth(fields, point),
            DragonflyFields::get(fields.moisture, idx),
            DragonflyFields::get(fields.density, idx),
            DragonflyFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// patrol ground: adults on the bank, eggs and
    /// nymphs in the shallows, emergents climbing
    /// out — every
    /// stage already in progress so the lifecycle is
    /// visible from the first minute. On a dry board
    /// the dampest flora stands in for the pond.
    fn seed_population(&mut self, fields: &DragonflyFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (self.habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Dry board: damp flora is the pond.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        DragonflyFields::get(fields.moisture, idx)
                            .saturating_add(
                                DragonflyFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0xF206),
            )
        });
        let stages = [
            (DragonflyStage::Adult, 6usize),
            (DragonflyStage::Emergent, 2),
            (DragonflyStage::Nymph, 3),
            (DragonflyStage::Egg, 2),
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
                    .any(|f| manhattan(f.pos, point) < 3)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x59EC);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Dragonfly {
                    pos: point,
                    species: DragonflySpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Dragonfly::default()
                });
                placed += 1;
            }
        }
    }
}

impl DragonflyEngine {
    fn ring(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.wake.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(DRAGONFLY_MAX));
        }
    }

    /// One dragonfly tick: refresh the patrol ground,
    /// age every stage, fly / join / dart / hawk /
    /// scatter the adults, settle the draft, spread
    /// and fade the wakes. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: patrol, lifecycle, squadron, draft"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &DragonflyFields<'_>,
    ) -> Vec<DragonflyEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = dragonfly_flight_permille(phase, front);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the patrol ground.
        self.habitat_cells = 0;
        for idx in 0..self.cells() {
            let habitat = self.habitat_of(fields, idx);
            if habitat >= 4 {
                self.habitat_cells =
                    self.habitat_cells.saturating_add(1);
            }
            if let Some(cell) = self.habitat.get_mut(idx) {
                *cell = habitat;
            }
        }
        self.squadron_cooldown =
            self.squadron_cooldown.saturating_sub(1);
        self.flush_cooldown = self.flush_cooldown.saturating_sub(1);

        let on_wing = self.activity >= 300;
        // Sprinting past the bank: every nearby adult
        // scatters to a perch on the reeds.
        let mut scattered_now = 0u32;
        if sprinting {
            for dragonfly in &mut self.population {
                if dragonfly.stage == DragonflyStage::Adult
                    && dragonfly.perched == 0
                    && manhattan(dragonfly.pos, head) <= 3
                {
                    dragonfly.perched = DRAGONFLY_PERCH_TICKS;
                    dragonfly.hawking = 0;
                    dragonfly.draft = 0;
                    scattered_now = scattered_now.saturating_add(1);
                }
            }
            if scattered_now > 0 {
                let spots: Vec<Point> = self
                    .population
                    .iter()
                    .filter(|f| {
                        f.stage == DragonflyStage::Adult
                            && f.perched == DRAGONFLY_PERCH_TICKS
                    })
                    .map(|f| f.pos)
                    .collect();
                for spot in spots {
                    self.ring(spot, 8);
                }
                self.flushed =
                    self.flushed.saturating_add(scattered_now);
                if self.flush_cooldown == 0 {
                    self.flushes = self.flushes.saturating_add(1);
                    self.flush_cooldown = 240;
                    events.push(DragonflyEvent::Flush {
                        count: scattered_now,
                    });
                }
            }
        }

        // Lifecycle and adult behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|f| f.stage == DragonflyStage::Adult)
            .count();
        let mut newborns: Vec<Dragonfly> = Vec::new();
        let mut fliers: Vec<Point> = Vec::new();
        for i in 0..self.population.len() {
            let mut dragonfly = self.population[i];
            dragonfly.age = dragonfly.age.saturating_add(1);
            dragonfly.perched = dragonfly.perched.saturating_sub(1);
            dragonfly.dart_cooldown =
                dragonfly.dart_cooldown.saturating_sub(1);
            dragonfly.draft_cooldown =
                dragonfly.draft_cooldown.saturating_sub(1);
            let idx = self.index(dragonfly.pos).unwrap_or(0);
            let depth = DragonflyFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                dragonfly.pos.x,
                dragonfly.pos.y,
                0xF206 + u64::try_from(i).unwrap_or(0),
            );
            match dragonfly.stage {
                DragonflyStage::Egg => {
                    if dragonfly.age >= DRAGONFLY_EGG_TICKS {
                        dragonfly.stage = DragonflyStage::Nymph;
                        dragonfly.age = 0;
                        self.hatched =
                            self.hatched.saturating_add(1);
                        events.push(DragonflyEvent::Hatched {
                            species: dragonfly.species,
                        });
                    }
                },
                DragonflyStage::Nymph => {
                    // Stalk the wet cells underwater,
                    // drifting toward the shallows.
                    if self.ticks.is_multiple_of(4) {
                        dragonfly.pos = self.step_toward(
                            dragonfly.pos,
                            fields,
                            StepGoal::Shallows,
                            roll,
                        );
                    }
                    if dragonfly.age >= DRAGONFLY_NYMPH_TICKS {
                        dragonfly.stage = DragonflyStage::Emergent;
                        dragonfly.age = 0;
                        self.climbed_out =
                            self.climbed_out.saturating_add(1);
                        events.push(DragonflyEvent::ClimbedOut {
                            species: dragonfly.species,
                        });
                    }
                },
                DragonflyStage::Emergent => {
                    if self.ticks.is_multiple_of(5) {
                        dragonfly.pos = self.step_toward(
                            dragonfly.pos,
                            fields,
                            StepGoal::Bank,
                            roll,
                        );
                    }
                    if dragonfly.age >= DRAGONFLY_EMERGENT_TICKS
                        && adults_now < DRAGONFLY_ADULT_CAP
                    {
                        dragonfly.stage = DragonflyStage::Adult;
                        dragonfly.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(dragonfly.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            dragonfly.species.mature_points()
                        } else {
                            0
                        };
                        events.push(DragonflyEvent::Matured {
                            species: dragonfly.species,
                            witnessed,
                            points,
                        });
                    }
                },
                DragonflyStage::Adult => {
                    if dragonfly.hawking > 0 {
                        dragonfly.hawking -= 1;
                        // On the wing: dart a cell a tick
                        // over water and bloom, ringing
                        // the surface on low passes.
                        dragonfly.pos = self.step_toward(
                            dragonfly.pos,
                            fields,
                            StepGoal::Hunting,
                            roll,
                        );
                        if dragonfly.hawking.is_multiple_of(6) {
                            self.ring(dragonfly.pos, 4);
                        }
                    }
                    if dragonfly.perched == 0 {
                        // Join a neighbour's patrol, or
                        // launch a flight of one's own.
                        if dragonfly.join_in > 0 {
                            dragonfly.join_in -= 1;
                            if dragonfly.join_in == 0
                                && on_wing
                                && dragonfly.hawking == 0
                            {
                                dragonfly.hawking = DRAGONFLY_FLIGHT_TICKS;
                                self.flights =
                                    self.flights.saturating_add(1);
                                self.joins =
                                    self.joins.saturating_add(1);
                                fliers.push(dragonfly.pos);
                            }
                        } else if on_wing
                            && dragonfly.hawking == 0
                            && roll % 3_600
                                < u64::from(self.activity) / 120
                        {
                            dragonfly.hawking = DRAGONFLY_FLIGHT_TICKS;
                            self.flights =
                                self.flights.saturating_add(1);
                            fliers.push(dragonfly.pos);
                        }
                        // Dip eggs into the shallows
                        // while on the wing.
                        if dragonfly.hawking > 0
                            && (1..=3).contains(&depth)
                            && roll.is_multiple_of(900)
                            && self.population.len()
                                + newborns.len()
                                < DRAGONFLY_POPULATION_CAP
                        {
                            newborns.push(Dragonfly {
                                pos: dragonfly.pos,
                                species: dragonfly.species,
                                stage: DragonflyStage::Egg,
                                ..Dragonfly::default()
                            });
                            self.eggs_laid =
                                self.eggs_laid.saturating_add(1);
                        }
                        // Hawk bloom insects on the wing.
                        if dragonfly.hawking > 0
                            && DragonflyFields::get(fields.bloom, idx)
                                >= DRAGONFLY_HAWK_BLOOM_MIN
                            && roll.is_multiple_of(45)
                        {
                            self.hawks =
                                self.hawks.saturating_add(1);
                        }
                        // Dart toward better hunting ground.
                        if dragonfly.dart_cooldown == 0
                            && dragonfly.hawking == 0
                            && roll.is_multiple_of(220)
                        {
                            let goal = if dragonfly.species
                                == DragonflySpecies::Emperor
                            {
                                StepGoal::Shallows
                            } else {
                                StepGoal::Hunting
                            };
                            let mut landing = dragonfly.pos;
                            for _ in 0..3 {
                                landing = self.step_toward(
                                    landing, fields, goal, roll,
                                );
                            }
                            if landing != dragonfly.pos {
                                dragonfly.pos = landing;
                                dragonfly.dart_cooldown = 120;
                                self.darts =
                                    self.darts.saturating_add(1);
                                self.ring(landing, 6);
                            }
                        }
                    }
                },
            }
            self.population[i] = dragonfly;
        }
        self.population.extend(newborns);
        // A fresh flight draws the neighbours up: they
        // join a few ticks later, so the patrol
        // gathers over the pond.
        if !fliers.is_empty() {
            for dragonfly in &mut self.population {
                if dragonfly.stage == DragonflyStage::Adult
                    && dragonfly.perched == 0
                    && dragonfly.hawking == 0
                    && dragonfly.join_in == 0
                    && cell_hash(
                        self.seed ^ self.ticks,
                        dragonfly.pos.x,
                        dragonfly.pos.y,
                        0xBEEF,
                    )
                    .is_multiple_of(2)
                    && fliers.iter().any(|&spot| {
                        let dist = manhattan(dragonfly.pos, spot);
                        (1..=7).contains(&dist)
                    })
                {
                    dragonfly.join_in = 4
                        + u32::try_from(
                            cell_hash(
                                self.seed ^ self.ticks,
                                dragonfly.pos.x,
                                dragonfly.pos.y,
                                0xA55E,
                            ) % 10,
                        )
                        .unwrap_or(0);
                }
            }
        }
        // Departures: old adults leave the patrol.
        self.population.retain(|f| {
            f.stage != DragonflyStage::Adult
                || f.age < DRAGONFLY_ADULT_TICKS
        });

        // Counts, squadron, draft, grounding.
        self.eggs = 0;
        self.nymphs = 0;
        self.emergents = 0;
        self.adults = 0;
        self.hawking = 0;
        self.perched = 0;
        for dragonfly in &self.population {
            match dragonfly.stage {
                DragonflyStage::Egg => self.eggs += 1,
                DragonflyStage::Nymph => self.nymphs += 1,
                DragonflyStage::Emergent => self.emergents += 1,
                DragonflyStage::Adult => {
                    self.adults += 1;
                    if dragonfly.hawking > 0 {
                        self.hawking += 1;
                    }
                    if dragonfly.perched > 0 {
                        self.perched += 1;
                    }
                },
            }
        }
        if self.hawking >= DRAGONFLY_SQUADRON_MIN
            && self.squadron_cooldown == 0
        {
            self.squadrons = self.squadrons.saturating_add(1);
            self.squadron_cooldown = DRAGONFLY_SQUADRON_COOLDOWN;
            events.push(DragonflyEvent::Squadron {
                wings: self.hawking,
            });
        }
        if !on_wing && self.was_airborne && self.adults > 0 {
            self.groundings = self.groundings.saturating_add(1);
            events.push(DragonflyEvent::Grounded {
                count: self.adults,
            });
        }
        self.was_airborne = on_wing && self.hawking > 0;

        // The draft: quiet company in a hawking
        // adult's slipstream completes the ride.
        self.drafting = false;
        if !sprinting && self.hawking > 0 {
            let wings = self.hawking;
            for dragonfly in &mut self.population {
                if dragonfly.stage != DragonflyStage::Adult
                    || dragonfly.perched > 0
                {
                    continue;
                }
                if dragonfly.draft_cooldown == 0
                    && manhattan(dragonfly.pos, head) <= 4
                    && (dragonfly.hawking > 0 || wings >= 2)
                {
                    dragonfly.draft = dragonfly.draft.saturating_add(1);
                    self.drafting = true;
                    if dragonfly.draft >= DRAGONFLY_DRAFT_TICKS {
                        dragonfly.draft = 0;
                        dragonfly.draft_cooldown = 600;
                        let points = dragonfly.species.draft_points()
                            + wings.min(6).saturating_sub(1) * 2;
                        self.drafts =
                            self.drafts.saturating_add(1);
                        self.draft_points =
                            self.draft_points.saturating_add(points);
                        events.push(DragonflyEvent::Draft {
                            species: dragonfly.species,
                            wings,
                            points,
                            total: self.drafts,
                        });
                    }
                } else if dragonfly.draft > 0 && self.ticks.is_multiple_of(4) {
                    dragonfly.draft = dragonfly.draft.saturating_sub(1);
                }
            }
        }

        // Wakes spread cell to cell and fade.
        let old = self.wake.clone();
        self.wake_cells = 0;
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            let mut best = old[idx].saturating_sub(1);
            for (dx, dy) in
                [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
            {
                let nx = i32::from(point.x) + dx;
                let ny = i32::from(point.y) + dy;
                if nx < 0 || ny < 0 {
                    continue;
                }
                let (Ok(nx), Ok(ny)) =
                    (u16::try_from(nx), u16::try_from(ny))
                else {
                    continue;
                };
                if let Some(nidx) =
                    self.index(Point { x: nx, y: ny })
                {
                    best = best.max(
                        old[nidx].saturating_sub(2),
                    );
                }
            }
            // Wakes live on water and damp bank only.
            if DragonflyFields::get(fields.depth, idx) == 0
                && self.habitat[idx] < 4
            {
                best = best.min(2);
            }
            if best >= 2 {
                self.wake_cells =
                    self.wake_cells.saturating_add(1);
            }
            self.wake[idx] = best;
        }
        self.head_wake = self.wake_at(head);
        if self.head_wake >= DRAGONFLY_WAKE_MIN {
            self.wake_ticks =
                self.wake_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_hawking = self.peak_hawking.max(self.hawking);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward a goal, hash-jittered
    /// so the patrol does not move in lockstep.
    fn step_toward(
        &self,
        from: Point,
        fields: &DragonflyFields<'_>,
        goal: StepGoal,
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
            let depth = DragonflyFields::get(fields.depth, idx);
            let flame = DragonflyFields::get(fields.flame, idx);
            if flame > 0 {
                continue;
            }
            let habitat = i64::from(self.habitat_of(fields, idx));
            let jitter = i64::try_from(
                (roll >> (step * 7)) % 5,
            )
            .unwrap_or(0);
            let score = match goal {
                StepGoal::Shallows => {
                    // Nymphs want wet, not deep.
                    let wet = match depth {
                        0 => -30,
                        1..=3 => 20,
                        4..=6 => 8,
                        _ => 0,
                    };
                    wet + habitat + jitter
                },
                StepGoal::Bank => {
                    habitat * 3 - i64::from(depth) * 2 + jitter
                },
                StepGoal::Hunting => {
                    // Adults hunt where bloom insects
                    // gather over open water.
                    i64::from(DragonflyFields::get(
                        fields.bloom,
                        idx,
                    )) * 3
                        + habitat
                        + i64::from(depth.min(4)) * 2
                        + jitter
                },
            };
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One-line state for HUD/narration.
    #[must_use]
    pub fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "grounded";
        }
        if self.hawking >= DRAGONFLY_SQUADRON_MIN {
            return "squadron aloft";
        }
        if self.drafting {
            return "drafting";
        }
        if self.perched > 0 && self.hawking == 0 {
            return "perched";
        }
        if self.hawking > 0 {
            return "hawking";
        }
        if self.phase == SunPhase::Dawn {
            return "basking";
        }
        "on patrol"
    }

    /// Board glyph at a cell: adult over emergent
    /// over nymph over egg over wake.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(f) = self.at(point) {
            return Some(match f.stage {
                DragonflyStage::Adult => '⋈',
                DragonflyStage::Emergent => '◐',
                DragonflyStage::Nymph => '∿',
                DragonflyStage::Egg => '⁘',
            });
        }
        if self.wake_at(point) >= DRAGONFLY_WAKE_MIN {
            return Some('◎');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(f) = self.at(point) {
            return Some(match f.stage {
                DragonflyStage::Adult => f.species.color(),
                DragonflyStage::Emergent => (225, 215, 180),
                DragonflyStage::Nymph => (110, 100, 70),
                DragonflyStage::Egg => (235, 225, 190),
            });
        }
        if self.wake_at(point) >= DRAGONFLY_WAKE_MIN {
            return Some((140, 210, 240));
        }
        None
    }

    /// Web/screenshot wash: body colour over an
    /// adult, pale wake rings where the patrol has
    /// dipped. Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(f) = self.at(point) {
            return Some(match f.stage {
                DragonflyStage::Adult => (f.species.color(), 0.4),
                DragonflyStage::Emergent => ((225, 215, 180), 0.28),
                DragonflyStage::Nymph => ((110, 100, 70), 0.25),
                DragonflyStage::Egg => ((235, 225, 190), 0.2),
            });
        }
        let wake = self.wake_at(point);
        if wake >= 2 {
            return Some((
                (140, 210, 240),
                f32::from(wake).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "⋈ {} · {} adult ({} hawking, {} perched) · {} emergent · {} nymph · {} egg [)]",
            self.display_state(),
            self.adults,
            self.hawking,
            self.perched,
            self.emergents,
            self.nymphs,
            self.eggs,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.squadrons >= 1 && self.drafts >= 3 {
            "Squadron Leader"
        } else if self.drafts >= 1 || self.peak_hawking >= 6 {
            "Draft Rider"
        } else if self.squadrons >= 1 || self.matured >= 2 {
            "Pond Patroller"
        } else if self.matured >= 1 || self.hatched >= 1 {
            "Nymph Reader"
        } else {
            "Reed Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "⋈ Dragonfly: {} matured ({} witnessed), {} hatched, {} climbed out, {} eggs laid, {} flight(s), {} join(s), {} squadron(s), {} draft(s) +{} pts, {} scatter(s) ({} flushed), {} grounding(s), {} dart(s), {} hawk(s), {} wake tick(s), peak {} adult / {} hawking — {}",
            self.matured,
            self.witnessed,
            self.hatched,
            self.climbed_out,
            self.eggs_laid,
            self.flights,
            self.joins,
            self.squadrons,
            self.drafts,
            self.draft_points,
            self.flushes,
            self.flushed,
            self.groundings,
            self.darts,
            self.hawks,
            self.wake_ticks,
            self.peak_adults,
            self.peak_hawking,
            self.rank(),
        )]
    }
}

/// Where a step is trying to get to.
#[derive(Clone, Copy)]
enum StepGoal {
    Shallows,
    Bank,
    Hunting,
}

impl Game {
    /// Grow the landscape stack and size the dragonfly
    /// fields if they are stale.
    pub fn ensure_dragonfly(&mut self) {
        self.ensure_frog();
        self.dragonfly.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the dragonfly marks (`)`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_dragonfly_view(&mut self) -> bool {
        self.ensure_dragonfly();
        let view = self.dragonfly.toggle_view();
        self.emit_audio(AudioEvent::Dragonfly {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Dragonfly,
            if view {
                format!(
                    "Dragonfly view on: {}, {} adult(s) ({} hawking, {} perched), {} emergent(s), {} nymph(s), {} egg(s); linger quietly near a hawking dragonfly to ride its draft, sprinting scatters them to perches",
                    self.dragonfly.display_state(),
                    self.dragonfly.adults,
                    self.dragonfly.hawking,
                    self.dragonfly.perched,
                    self.dragonfly.emergents,
                    self.dragonfly.nymphs,
                    self.dragonfly.eggs,
                )
            } else {
                "Dragonfly view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Dragonfly: patrol marks {} () toggles; eggs hatch, nymphs stalk, adults hawk by day, quiet company rides the draft).",
                if view { "shown" } else { "perched" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Dragonfly tick (see `dragonfly.rs`): the lifecycle
    /// and patrol over the final water, flora, and
    /// bloom. Runs after frog, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every dragonfly event narrated"
    )]
    pub fn update_dragonfly(&mut self) {
        if self.state != GameState::Playing
            || !DragonflyEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_dragonfly();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let bloom = self.pollinator.bloom.clone();
        let flame = self.fire.flame.clone();
        let fields = DragonflyFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            bloom: &bloom,
            flame: &flame,
        };
        let events = self.dragonfly.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Waked shallows under the head are cool,
        // easy going.
        if self.dragonfly.head_wake >= DRAGONFLY_WAKE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                DragonflyEvent::Matured {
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
                            format!("⋈ +{points}"),
                            crate::color::Color::Cyan,
                        );
                    }
                    self.emit_audio(AudioEvent::Dragonfly {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dragonfly,
                        if witnessed {
                            format!(
                                "A {} hardened on the bank beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} hardened somewhere at the water's edge",
                                species.name()
                            )
                        },
                    );
                },
                DragonflyEvent::Squadron { wings } => {
                    self.emit_audio(AudioEvent::Dragonfly {
                        moment: 0,
                        detail: u8::try_from(wings.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "⋈ SQUADRON".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dragonfly,
                        format!(
                            "A squadron of {wings} dragonflies patrols the pond; linger quietly near a hawking adult to ride its draft"
                        ),
                    );
                },
                DragonflyEvent::Draft {
                    species,
                    wings,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Dragonfly {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⋈ DRAFT +{points}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dragonfly,
                        format!(
                            "Your draft behind the {} completed the ride, +{points} points ({wings} wings airborne, {total} draft(s) this run)",
                            species.name()
                        ),
                    );
                },
                DragonflyEvent::Flush { count } => {
                    self.emit_audio(AudioEvent::Dragonfly {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dragonfly,
                        format!(
                            "Sprinting scattered {count} dragonfly(ies) to perches; the patrol breaks up"
                        ),
                    );
                },
                DragonflyEvent::Grounded { count } => {
                    self.emit_audio(AudioEvent::Dragonfly {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dragonfly,
                        format!(
                            "{count} dragonfly(ies) ground on the reeds as the light or frost takes the pond"
                        ),
                    );
                },
                DragonflyEvent::Hatched { .. }
                | DragonflyEvent::ClimbedOut { .. } => {},
            }
        }
    }
}
