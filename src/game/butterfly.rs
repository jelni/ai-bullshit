//! Butterfly Engine: the meadow finally has a daytime.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! runs): flora covered 63-77% of the board, the
//! pollinator bloom peaked at 119 cells, bees worked
//! it and then sat grounded for 599 ticks, birds
//! flocked overhead, and the fireflies slept through
//! the day (`flying=0`, "Daylight Sleeper") — while
//! `butterfly`, `caterpillar`, and `chrysalis`
//! appeared in zero source files. The night had a
//! display and the day had workers, but nothing in
//! the meadow ever changed its shape: no egg, no
//! larva, no pupa, no emergence. Metamorphosis —
//! the one transformation a snake, of all animals,
//! should understand — did not exist.
//!
//! The Butterfly Engine puts the missing life in:
//!
//! * **A whole lifecycle on the board.** Eggs are
//!   laid on dense flora, hatch into caterpillars
//!   that crawl and graze the leaves, pupate into
//!   chrysalises that hang through cold and rain,
//!   and emerge as adults on a warm morning. Five
//!   species, from the common cabbage white to the
//!   rare monarch, each with its own wing colour.
//! * **Adults work the bloom by day.** They bask at
//!   dawn, nectar from bloom cell to bloom cell
//!   through the day (drifting with the wind, never
//!   into flame or open water), and roost in the
//!   leaves at dusk, at night, and under storm,
//!   rain, gale, or frost fronts.
//! * **Wing dust.** Every flight and nectar stop
//!   sheds scale dust that settles on the ground
//!   and fades; running a dusted cell is easy,
//!   fragrant going that gives a little stamina
//!   back, so a butterfly's route is a readable,
//!   followable trail.
//! * **Trust is a verb.** Linger near a basking or
//!   nectaring adult without sprinting and it
//!   joins you: an escort butterfly follows the
//!   head, and every bloom it nectars on the wing
//!   pays points. Sprint at it and it scatters —
//!   the meadow's gentlest mechanic is also its
//!   most honest one.
//! * **A kaleidoscope.** When enough adults are on
//!   the wing together on a fine day they gather
//!   into a kaleidoscope (the real collective noun)
//!   and drift as one cloud over the bloom.
//! * **Visible.** Adults, caterpillars, chrysalises,
//!   eggs, and dust paint in terminal, web, and
//!   screenshot; `+` toggles them, and the HUD
//!   segment reports the population by stage.
//!
//! Pure arithmetic over flora density/moisture,
//! pollinator bloom, water depth, flame, wind
//! shelter and vectors, sun phase, and front: the
//! same meadow always metamorphoses the same way,
//! in terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most butterflies (all stages) alive at once.
pub const POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const ADULT_CAP: usize = 10;
/// Ticks an egg incubates before hatching.
pub const EGG_TICKS: u32 = 180;
/// Ticks a caterpillar grazes before pupating.
pub const CATERPILLAR_TICKS: u32 = 300;
/// Warm ticks a chrysalis needs before emergence.
pub const CHRYSALIS_TICKS: u32 = 360;
/// Ticks an adult lives before departing.
pub const ADULT_TICKS: u32 = 2_400;
/// Ticks one nectar stop lasts.
pub const NECTAR_TICKS: u32 = 14;
/// Bloom strength that counts as a nectar stop.
pub const NECTAR_BLOOM_MIN: u8 = 4;
/// Quiet ticks near an adult that earn its trust.
pub const TRUST_TICKS: u32 = 30;
/// Longest an escort follows before departing.
pub const ESCORT_TICKS: u32 = 900;
/// Adults on the wing that form a kaleidoscope.
pub const KALEIDOSCOPE_MIN: u32 = 6;
/// Ticks a kaleidoscope drifts together.
pub const KALEIDOSCOPE_TICKS: u32 = 150;
/// Cooldown between kaleidoscopes.
pub const KALEIDOSCOPE_COOLDOWN: u32 = 1_200;
/// Dust strength that rewards the head.
pub const DUST_MIN: u8 = 4;
/// Strongest habitat / dust a cell holds.
pub const BUTTERFLY_MAX: u8 = 9;

/// The five species of the meadow, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum Species {
    #[default]
    CabbageWhite,
    CommonBlue,
    RedAdmiral,
    PaintedLady,
    Monarch,
}

impl Species {
    pub const ALL: [Self; 5] = [
        Self::CabbageWhite,
        Self::CommonBlue,
        Self::RedAdmiral,
        Self::PaintedLady,
        Self::Monarch,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CabbageWhite => "cabbage white",
            Self::CommonBlue => "common blue",
            Self::RedAdmiral => "red admiral",
            Self::PaintedLady => "painted lady",
            Self::Monarch => "monarch",
        }
    }

    /// Wing colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::CabbageWhite => (245, 245, 230),
            Self::CommonBlue => (90, 140, 255),
            Self::RedAdmiral => (230, 60, 60),
            Self::PaintedLady => (245, 150, 90),
            Self::Monarch => (255, 130, 20),
        }
    }

    /// Points one escort nectar stop pays.
    #[must_use]
    pub const fn nectar_points(self) -> u32 {
        match self {
            Self::CabbageWhite => 4,
            Self::CommonBlue => 6,
            Self::RedAdmiral => 8,
            Self::PaintedLady => 10,
            Self::Monarch => 14,
        }
    }

    /// Bonus for witnessing this species emerge.
    #[must_use]
    pub const fn emergence_points(self) -> u32 {
        self.nectar_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Monarch,
            1..=3 => Self::PaintedLady,
            4..=7 => Self::RedAdmiral,
            8..=12 => Self::CommonBlue,
            _ => Self::CabbageWhite,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum Stage {
    #[default]
    Egg,
    Caterpillar,
    Chrysalis,
    Adult,
}

impl Stage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg",
            Self::Caterpillar => "caterpillar",
            Self::Chrysalis => "chrysalis",
            Self::Adult => "butterfly",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Butterfly {
    pub pos: Point,
    pub species: Species,
    pub stage: Stage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Nectar ticks remaining (adults only).
    pub nectar: u32,
    /// Quiet ticks the head has spent nearby.
    pub trust: u32,
    /// Following the head as an escort.
    pub escort: bool,
    /// Ticks spent escorting.
    pub escort_age: u32,
}

/// Landscape snapshots one butterfly tick reads.
#[derive(Clone, Copy)]
pub struct ButterflyFields<'a> {
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub bloom: &'a [u8],
    pub depth: &'a [u8],
    pub flame: &'a [u8],
    pub shelter: &'a [u8],
    pub vx: &'a [i8],
    pub vy: &'a [i8],
}

impl ButterflyFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Habitat strength of one cell: dense, moist,
/// blooming, sheltered flora is home; open water
/// and flame are not.
#[must_use]
pub fn habitat_strength(
    density: u8,
    moisture: u8,
    bloom: u8,
    depth: u8,
    flame: u8,
    shelter: u8,
) -> u8 {
    if depth > 0 || flame > 0 {
        return 0;
    }
    let score = i32::from(density)
        + i32::from(bloom) / 2
        + i32::from(moisture) / 3
        + i32::from(shelter) / 4
        - 2;
    u8::try_from(score.clamp(0, i32::from(BUTTERFLY_MAX)))
        .unwrap_or(BUTTERFLY_MAX)
}

/// How airborne adults are, permille: full flight
/// on a clear day, basking at dawn, roosting at
/// night and under hard fronts.
#[must_use]
pub const fn activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear | Front::Bloom => 1_000,
        Front::Heatwave => 750,
        Front::LeafFall => 550,
        Front::Fog => 400,
        Front::Rain => 120,
        Front::Gale => 80,
        Front::Storm | Front::Snowfall | Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Day => 1_000,
        SunPhase::Dawn => 600,
        SunPhase::Dusk => 300,
        SunPhase::Night => 0,
    };
    front_share * phase_share / 1_000
}

/// Whether a chrysalis can finish emerging now:
/// warm, lit, and not storm-bound.
#[must_use]
pub const fn emergence_weather(
    phase: SunPhase,
    front: Front,
) -> bool {
    activity_permille(phase, front) >= 300
}

/// Something the butterfly engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButterflyEvent {
    /// An egg hatched.
    Hatched { species: Species },
    /// A caterpillar pupated.
    Pupated { species: Species },
    /// A chrysalis opened into an adult.
    Emerged {
        species: Species,
        witnessed: bool,
        points: u32,
    },
    /// An adult joined the head as an escort.
    EscortJoined { species: Species },
    /// The escort nectared on the wing.
    Nectar {
        species: Species,
        points: u32,
        total: u32,
    },
    /// Sprinting scattered nearby adults.
    Scatter { count: u32 },
    /// Enough adults gathered into a kaleidoscope.
    Kaleidoscope { count: u32 },
    /// The population settled to roost.
    Roosting { count: u32 },
}

/// The butterfly population's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus roost/escort latches, like neighbouring engines"
)]
#[serde(default)]
pub struct ButterflyEngine {
    /// Butterfly marks visible (`+` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Habitat strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Wing-dust strength per cell, shed by flight
    /// and nectar stops, fading over time.
    pub dust: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Butterfly>,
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
    pub caterpillars: u32,
    pub chrysalises: u32,
    pub adults: u32,
    /// Adults currently flying (not roosting).
    pub flying: u32,
    /// Adults currently nectaring.
    pub nectaring: u32,
    /// Whether an escort follows the head.
    pub escorted: bool,
    /// Ticks left in the current kaleidoscope.
    pub kaleidoscope_ticks: u32,
    /// Dust strength under the head.
    pub head_dust: u8,
    /// Habitat cells as of the last tick.
    pub habitat_cells: u32,
    /// Dusted cells as of the last tick.
    pub dust_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub hatched: u32,
    pub pupated: u32,
    pub emergences: u32,
    pub witnessed: u32,
    pub eggs_laid: u32,
    pub nectar_stops: u32,
    pub escort_joins: u32,
    pub escort_nectars: u32,
    pub escort_points: u32,
    pub scatters: u32,
    pub scattered: u32,
    pub kaleidoscopes: u32,
    pub roosts: u32,
    pub grazed: u32,
    pub dust_ticks: u32,
    pub peak_adults: u32,
    pub peak_flying: u32,
    pub peak_population: u32,
    pub toggles: u32,
    kaleidoscope_cooldown: u32,
    was_roosting: bool,
    scatter_cooldown: u32,
}

impl Default for ButterflyEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            dust: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Day,
            activity: 0,
            eggs: 0,
            caterpillars: 0,
            chrysalises: 0,
            adults: 0,
            flying: 0,
            nectaring: 0,
            escorted: false,
            kaleidoscope_ticks: 0,
            head_dust: 0,
            habitat_cells: 0,
            dust_cells: 0,
            ticks: 0,
            hatched: 0,
            pupated: 0,
            emergences: 0,
            witnessed: 0,
            eggs_laid: 0,
            nectar_stops: 0,
            escort_joins: 0,
            escort_nectars: 0,
            escort_points: 0,
            scatters: 0,
            scattered: 0,
            kaleidoscopes: 0,
            roosts: 0,
            grazed: 0,
            dust_ticks: 0,
            peak_adults: 0,
            peak_flying: 0,
            peak_population: 0,
            toggles: 0,
            kaleidoscope_cooldown: 0,
            was_roosting: false,
            scatter_cooldown: 0,
        }
    }
}

/// Deterministic cell hash: same meadow, same wings.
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

impl ButterflyEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real flora.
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
        self.dust = vec![0; cells];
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
    pub fn dust_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.dust.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Butterfly> {
        self.population
            .iter()
            .filter(|b| b.pos == point)
            .max_by_key(|b| match b.stage {
                Stage::Adult => 3,
                Stage::Chrysalis => 2,
                Stage::Caterpillar => 1,
                Stage::Egg => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(&mut self, pos: Point, species: Species, stage: Stage) {
        if self.population.len() < POPULATION_CAP {
            self.population.push(Butterfly {
                pos,
                species,
                stage,
                ..Butterfly::default()
            });
        }
        self.generated = true;
    }

    /// Seed the founding population from the real
    /// flora: adults over the best bloom, and every
    /// earlier stage already in progress so the
    /// lifecycle is visible from the first minute.
    fn seed_population(&mut self, fields: &ButterflyFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| {
                (
                    habitat_strength(
                        ButterflyFields::get(fields.density, idx),
                        ButterflyFields::get(fields.moisture, idx),
                        ButterflyFields::get(fields.bloom, idx),
                        ButterflyFields::get(fields.depth, idx),
                        ButterflyFields::get(fields.flame, idx),
                        ButterflyFields::get(fields.shelter, idx),
                    ),
                    idx,
                )
            })
            .filter(|&(habitat, _)| habitat >= 4)
            .collect();
        // Best habitat first, hash breaks ties so the
        // founders spread instead of clumping.
        ranked.sort_by_key(|&(habitat, idx)| {
            let point = self.point_of(idx);
            (
                std::cmp::Reverse(habitat),
                cell_hash(self.seed, point.x, point.y, 0xB077),
            )
        });
        let stages = [
            (Stage::Adult, 5usize),
            (Stage::Chrysalis, 3),
            (Stage::Caterpillar, 4),
            (Stage::Egg, 4),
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
                    .any(|b| manhattan(b.pos, point) < 3)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x59EC);
                // Stagger ages so stages turn over
                // through the run, not all at once.
                let age = u32::try_from(roll % 120).unwrap_or(0);
                self.population.push(Butterfly {
                    pos: point,
                    species: Species::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Butterfly::default()
                });
                placed += 1;
            }
        }
    }
}

impl ButterflyEngine {
    /// One butterfly tick: refresh habitat, age every
    /// stage, fly / nectar / bask / roost the adults,
    /// settle trust and the escort, shed and fade
    /// dust. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: habitat, lifecycle, flight, trust"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &ButterflyFields<'_>,
    ) -> Vec<ButterflyEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = activity_permille(phase, front);
        self.kaleidoscope_cooldown =
            self.kaleidoscope_cooldown.saturating_sub(1);
        self.scatter_cooldown =
            self.scatter_cooldown.saturating_sub(1);
        if self.kaleidoscope_ticks > 0 {
            self.kaleidoscope_ticks -= 1;
        }

        // Habitat from the living board.
        let mut habitat_cells = 0_u32;
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            self.habitat[idx] = if self.interior(point) {
                habitat_strength(
                    ButterflyFields::get(fields.density, idx),
                    ButterflyFields::get(fields.moisture, idx),
                    ButterflyFields::get(fields.bloom, idx),
                    ButterflyFields::get(fields.depth, idx),
                    ButterflyFields::get(fields.flame, idx),
                    ButterflyFields::get(fields.shelter, idx),
                )
            } else {
                0
            };
            if self.habitat[idx] >= 4 {
                habitat_cells += 1;
            }
        }
        self.habitat_cells = habitat_cells;
        if !self.generated {
            self.seed_population(fields);
        }

        let flying_weather = self.activity >= 300;
        let basking = phase == SunPhase::Dawn && self.activity > 0;
        let roosting = self.activity < 300;
        if roosting && !self.was_roosting {
            let adults = self
                .population
                .iter()
                .filter(|b| b.stage == Stage::Adult)
                .count();
            if adults > 0 {
                self.roosts = self.roosts.saturating_add(1);
                events.push(ButterflyEvent::Roosting {
                    count: u32::try_from(adults).unwrap_or(0),
                });
            }
        }
        self.was_roosting = roosting;

        // Sprinting at an adult scatters it; sprinting
        // at the escort ends the escort.
        if sprinting && self.scatter_cooldown == 0 {
            let mut scattered = 0_u32;
            for b in &mut self.population {
                if b.stage == Stage::Adult
                    && manhattan(b.pos, head) <= 2
                {
                    scattered += 1;
                    b.escort = false;
                    b.trust = 0;
                    b.nectar = 0;
                    // Bolt away from the head.
                    if b.pos.x >= head.x
                        && b.pos.x + 2 < self.width
                    {
                        b.pos.x += 2;
                    } else if b.pos.x >= 3 {
                        b.pos.x -= 2;
                    }
                    if b.pos.y >= head.y
                        && b.pos.y + 2 < self.height
                    {
                        b.pos.y += 2;
                    } else if b.pos.y >= 3 {
                        b.pos.y -= 2;
                    }
                }
            }
            if scattered > 0 {
                self.scatter_cooldown = 60;
                self.scatters = self.scatters.saturating_add(1);
                self.scattered =
                    self.scattered.saturating_add(scattered);
                events.push(ButterflyEvent::Scatter {
                    count: scattered,
                });
            }
        }

        let centroid = self.adult_centroid();
        let mut newborns: Vec<Butterfly> = Vec::new();
        let mut flying = 0_u32;
        let mut nectaring = 0_u32;
        let population_now = self.population.len();
        for i in 0..population_now {
            let mut b = self.population[i];
            b.age = b.age.saturating_add(1);
            match b.stage {
                Stage::Egg => {
                    if b.age >= EGG_TICKS {
                        b.stage = Stage::Caterpillar;
                        b.age = 0;
                        self.hatched =
                            self.hatched.saturating_add(1);
                        events.push(ButterflyEvent::Hatched {
                            species: b.species,
                        });
                    }
                },
                Stage::Caterpillar => {
                    // Crawl toward denser leaves, grazing.
                    if self.ticks.is_multiple_of(6) {
                        b.pos = self.step_toward(
                            b.pos,
                            fields,
                            StepGoal::Leaves,
                            head,
                        );
                        if ButterflyFields::get(
                            fields.density,
                            self.index(b.pos).unwrap_or(0),
                        ) >= 3
                        {
                            self.grazed =
                                self.grazed.saturating_add(1);
                        }
                    }
                    if b.age >= CATERPILLAR_TICKS {
                        b.stage = Stage::Chrysalis;
                        b.age = 0;
                        self.pupated =
                            self.pupated.saturating_add(1);
                        events.push(ButterflyEvent::Pupated {
                            species: b.species,
                        });
                    }
                },
                Stage::Chrysalis => {
                    // Cold and storm pause the clock:
                    // emergence waits for a warm morning.
                    let adults_now = self
                        .population
                        .iter()
                        .filter(|o| o.stage == Stage::Adult)
                        .count();
                    if !emergence_weather(phase, front)
                        || adults_now >= ADULT_CAP
                    {
                        // Cold, storm, or a sky already
                        // full of adults: wait in the case.
                        b.age = b.age.saturating_sub(1);
                    } else if b.age >= CHRYSALIS_TICKS {
                        b.stage = Stage::Adult;
                        b.age = 0;
                        self.emergences =
                            self.emergences.saturating_add(1);
                        let witnessed =
                            manhattan(b.pos, head) <= 6;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            b.species.emergence_points()
                        } else {
                            0
                        };
                        events.push(ButterflyEvent::Emerged {
                            species: b.species,
                            witnessed,
                            points,
                        });
                    }
                },
                Stage::Adult => {
                    let adult_count = self
                        .population
                        .iter()
                        .filter(|o| o.stage == Stage::Adult)
                        .count();
                    self.tick_adult(
                        &mut b,
                        head,
                        sprinting,
                        flying_weather,
                        basking,
                        centroid,
                        fields,
                        adult_count,
                        population_now + newborns.len(),
                        &mut newborns,
                        &mut events,
                    );
                    if flying_weather && b.nectar == 0 {
                        flying += 1;
                    }
                    if b.nectar > 0 {
                        nectaring += 1;
                    }
                },
            }
            self.population[i] = b;
        }
        // Adults that lived their span depart; the
        // escort departs when its time is up.
        self.population.retain(|b| {
            (b.stage != Stage::Adult || b.age < ADULT_TICKS)
                && (!b.escort || b.escort_age < ESCORT_TICKS)
        });
        self.population.extend(newborns);
        self.population.truncate(POPULATION_CAP);

        // Wing dust fades.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.dust {
                *cell = cell.saturating_sub(1);
            }
        }
        self.dust_cells = u32::try_from(
            self.dust.iter().filter(|&&d| d >= DUST_MIN).count(),
        )
        .unwrap_or(u32::MAX);

        // Counts and peaks.
        self.eggs = self.count_stage(Stage::Egg);
        self.caterpillars = self.count_stage(Stage::Caterpillar);
        self.chrysalises = self.count_stage(Stage::Chrysalis);
        self.adults = self.count_stage(Stage::Adult);
        self.flying = flying;
        self.nectaring = nectaring;
        self.escorted =
            self.population.iter().any(|b| b.escort);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_flying = self.peak_flying.max(flying);
        let population =
            u32::try_from(self.population.len()).unwrap_or(0);
        self.peak_population =
            self.peak_population.max(population);

        // A kaleidoscope gathers on a fine day:
        // nectaring adults are part of the cloud,
        // not apart from it.
        if flying + nectaring >= KALEIDOSCOPE_MIN
            && self.kaleidoscope_ticks == 0
            && self.kaleidoscope_cooldown == 0
        {
            self.kaleidoscope_ticks = KALEIDOSCOPE_TICKS;
            self.kaleidoscope_cooldown = KALEIDOSCOPE_COOLDOWN;
            self.kaleidoscopes =
                self.kaleidoscopes.saturating_add(1);
            events.push(ButterflyEvent::Kaleidoscope {
                count: flying + nectaring,
            });
        }

        self.head_dust = self.dust_at(head);
        if self.head_dust >= DUST_MIN {
            self.dust_ticks = self.dust_ticks.saturating_add(1);
        }
        events
    }

    fn count_stage(&self, stage: Stage) -> u32 {
        u32::try_from(
            self.population
                .iter()
                .filter(|b| b.stage == stage)
                .count(),
        )
        .unwrap_or(0)
    }

    fn adult_centroid(&self) -> Option<Point> {
        let adults: Vec<Point> = self
            .population
            .iter()
            .filter(|b| b.stage == Stage::Adult)
            .map(|b| b.pos)
            .collect();
        if adults.is_empty() {
            return None;
        }
        let n = u32::try_from(adults.len()).unwrap_or(1).max(1);
        let sx: u32 =
            adults.iter().map(|p| u32::from(p.x)).sum();
        let sy: u32 =
            adults.iter().map(|p| u32::from(p.y)).sum();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "centroid of board coords fits u16"
        )]
        Some(Point {
            x: (sx / n) as u16,
            y: (sy / n) as u16,
        })
    }

    /// One adult's tick: trust, escort, nectar,
    /// flight, basking, roosting, egg-laying.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one adult tick reads the whole sky"
    )]
    fn tick_adult(
        &mut self,
        b: &mut Butterfly,
        head: Point,
        sprinting: bool,
        flying_weather: bool,
        basking: bool,
        centroid: Option<Point>,
        fields: &ButterflyFields<'_>,
        adult_count: usize,
        population_count: usize,
        newborns: &mut Vec<Butterfly>,
        events: &mut Vec<ButterflyEvent>,
    ) {
        // Trust: quiet proximity, never sprinting.
        let near = manhattan(b.pos, head) <= 3;
        if near && !sprinting && flying_weather && !b.escort {
            b.trust = b.trust.saturating_add(1);
            let any_escort =
                self.population.iter().any(|o| o.escort);
            if b.trust >= TRUST_TICKS && !any_escort {
                b.escort = true;
                b.escort_age = 0;
                self.escort_joins =
                    self.escort_joins.saturating_add(1);
                events.push(ButterflyEvent::EscortJoined {
                    species: b.species,
                });
            }
        } else if !near {
            b.trust = b.trust.saturating_sub(1);
        }

        if b.nectar > 0 {
            b.nectar -= 1;
            self.shed_dust(b.pos, 2);
            return;
        }
        if !flying_weather {
            // Roost in the leaves: settle, shed nothing.
            return;
        }
        if basking && !b.escort {
            // Dawn bask: wings open, warming up.
            self.shed_dust(b.pos, 1);
            return;
        }

        // Flight every other tick: a flutter, not a
        // glide. The escort keeps station by the head
        // and detours to bloom it passes.
        if self.ticks.is_multiple_of(2) {
            b.pos = if b.escort {
                b.escort_age = b.escort_age.saturating_add(2);
                let bloom_here = ButterflyFields::get(
                    fields.bloom,
                    self.index(b.pos).unwrap_or(0),
                );
                if bloom_here >= NECTAR_BLOOM_MIN {
                    b.pos
                } else {
                    self.step_toward(
                        b.pos,
                        fields,
                        StepGoal::Escort(head),
                        head,
                    )
                }
            } else if self.kaleidoscope_ticks > 0 {
                match centroid {
                    Some(centre)
                        if manhattan(b.pos, centre) > 3 =>
                    {
                        self.step_toward(
                            b.pos,
                            fields,
                            StepGoal::Gather(centre),
                            head,
                        )
                    },
                    _ => self.step_toward(
                        b.pos,
                        fields,
                        StepGoal::Bloom,
                        head,
                    ),
                }
            } else {
                self.step_toward(
                    b.pos,
                    fields,
                    StepGoal::Bloom,
                    head,
                )
            };
            self.shed_dust(b.pos, 1);
        }

        // Nectar stop on strong bloom.
        let idx = self.index(b.pos).unwrap_or(0);
        let bloom = ButterflyFields::get(fields.bloom, idx);
        if bloom >= NECTAR_BLOOM_MIN {
            let roll = cell_hash(
                self.seed ^ self.ticks,
                b.pos.x,
                b.pos.y,
                0x9EC7,
            );
            if roll.is_multiple_of(24) {
                b.nectar = NECTAR_TICKS;
                self.nectar_stops =
                    self.nectar_stops.saturating_add(1);
                if b.escort {
                    let points = b.species.nectar_points();
                    self.escort_nectars =
                        self.escort_nectars.saturating_add(1);
                    self.escort_points =
                        self.escort_points.saturating_add(points);
                    events.push(ButterflyEvent::Nectar {
                        species: b.species,
                        points,
                        total: self.escort_nectars,
                    });
                }
                // A nectaring adult may lay on dense
                // flora nearby: the cycle closes.
                let density =
                    ButterflyFields::get(fields.density, idx);
                if density >= 4
                    && population_count + 3 < POPULATION_CAP
                    && adult_count < ADULT_CAP
                    && (roll >> 8).is_multiple_of(4)
                {
                    newborns.push(Butterfly {
                        pos: b.pos,
                        species: b.species,
                        stage: Stage::Egg,
                        ..Butterfly::default()
                    });
                    self.eggs_laid =
                        self.eggs_laid.saturating_add(1);
                }
            }
        }
    }

    fn shed_dust(&mut self, pos: Point, amount: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.dust.get_mut(idx))
        {
            *cell = cell.saturating_add(amount).min(BUTTERFLY_MAX);
        }
    }

    /// Best neighbouring cell (or staying) for a
    /// goal, hash-jittered so flight looks alive but
    /// replays identically. Flame and open water
    /// are never entered.
    fn step_toward(
        &self,
        pos: Point,
        fields: &ButterflyFields<'_>,
        goal: StepGoal,
        head: Point,
    ) -> Point {
        let mut best = pos;
        let mut best_score = i64::MIN;
        for (dx, dy) in
            [(0_i32, 0_i32), (1, 0), (-1, 0), (0, 1), (0, -1)]
        {
            let nx = i32::from(pos.x) + dx;
            let ny = i32::from(pos.y) + dy;
            if nx < 1
                || ny < 1
                || nx + 1 >= i32::from(self.width)
                || ny + 1 >= i32::from(self.height)
            {
                continue;
            }
            #[expect(
                clippy::cast_sign_loss,
                clippy::cast_possible_truncation,
                reason = "bounds checked above"
            )]
            let point = Point {
                x: nx as u16,
                y: ny as u16,
            };
            let idx = self.index(point).unwrap_or(0);
            if ButterflyFields::get(fields.flame, idx) > 0
                || ButterflyFields::get(fields.depth, idx) >= 3
            {
                continue;
            }
            let bloom =
                i64::from(ButterflyFields::get(fields.bloom, idx));
            let density = i64::from(ButterflyFields::get(
                fields.density,
                idx,
            ));
            let habitat = i64::from(self.habitat_at(point));
            let jitter = i64::try_from(
                cell_hash(
                    self.seed ^ self.ticks,
                    point.x,
                    point.y,
                    0xF117,
                ) % 7,
            )
            .unwrap_or(0);
            let score = match goal {
                StepGoal::Bloom => {
                    bloom * 6 + habitat * 2 + jitter
                        + wind_bonus(fields, idx, dx, dy)
                },
                StepGoal::Leaves => density * 6 + habitat + jitter,
                StepGoal::Gather(centre) => {
                    -i64::from(manhattan(point, centre)) * 4
                        + bloom * 3
                        + jitter
                },
                StepGoal::Escort(head_pos) => {
                    // Keep station 1-2 cells off the
                    // head, preferring bloom on the way.
                    let dist = manhattan(point, head_pos);
                    let station = if dist == 0 {
                        -30
                    } else if dist <= 2 {
                        20
                    } else {
                        -i64::from(dist) * 6
                    };
                    station + bloom * 5 + jitter
                },
            };
            // A sprinting head is a predator shadow.
            let score = if manhattan(point, head) <= 1
                && !matches!(goal, StepGoal::Escort(_))
            {
                score - 25
            } else {
                score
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
            return "roosting";
        }
        if self.kaleidoscope_ticks > 0 {
            return "kaleidoscope";
        }
        if self.escorted {
            return "escorting you";
        }
        if self.phase == SunPhase::Dawn {
            return "basking";
        }
        if self.nectaring > 0 {
            return "nectaring";
        }
        if self.flying > 0 {
            return "on the wing";
        }
        "in the leaves"
    }

    /// Board glyph at a cell: adult over chrysalis
    /// over caterpillar over egg over dust.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(b) = self.at(point) {
            return Some(match b.stage {
                Stage::Adult => '🦋',
                Stage::Chrysalis => '◍',
                Stage::Caterpillar => '🐛',
                Stage::Egg => '∘',
            });
        }
        if self.dust_at(point) >= DUST_MIN {
            return Some('✦');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(b) = self.at(point) {
            return Some(match b.stage {
                Stage::Adult => b.species.color(),
                Stage::Chrysalis => (150, 190, 120),
                Stage::Caterpillar => (120, 220, 90),
                Stage::Egg => (240, 240, 200),
            });
        }
        if self.dust_at(point) >= DUST_MIN {
            return Some((255, 215, 150));
        }
        None
    }

    /// Web/screenshot wash: wing colour over an
    /// adult, gold dust where flight has passed.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(b) = self.at(point) {
            return Some(match b.stage {
                Stage::Adult => (b.species.color(), 0.38),
                Stage::Chrysalis => ((150, 190, 120), 0.25),
                Stage::Caterpillar => ((120, 220, 90), 0.25),
                Stage::Egg => ((240, 240, 200), 0.18),
            });
        }
        let dust = self.dust_at(point);
        if dust >= 2 {
            return Some((
                (255, 215, 150),
                f32::from(dust).mul_add(0.025, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦋 {} · {} adult ({} flying, {} nectar) · {} chrysalis · {} caterpillar · {} egg [+]",
            self.display_state(),
            self.adults,
            self.flying,
            self.nectaring,
            self.chrysalises,
            self.caterpillars,
            self.eggs,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.kaleidoscopes >= 1 && self.escort_joins >= 1 {
            "Kaleidoscope Keeper"
        } else if self.escort_nectars >= 5
            || self.witnessed >= 3
        {
            "Butterfly Friend"
        } else if self.escort_joins >= 1
            || self.emergences >= 2
        {
            "Chrysalis Watcher"
        } else if self.emergences >= 1 || self.hatched >= 1 {
            "Leaf Reader"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦋 Butterfly: {} emerged ({} witnessed), {} hatched, {} pupated, {} egg(s) laid, {} nectar stop(s), {} escort(s) +{} pts from {} escort nectar(s), {} kaleidoscope(s), {} scatter(s), {} roost(s), {} grazed, {} dust tick(s), peak {} adult / {} flying — {}",
            self.emergences,
            self.witnessed,
            self.hatched,
            self.pupated,
            self.eggs_laid,
            self.nectar_stops,
            self.escort_joins,
            self.escort_points,
            self.escort_nectars,
            self.kaleidoscopes,
            self.scatters,
            self.roosts,
            self.grazed,
            self.dust_ticks,
            self.peak_adults,
            self.peak_flying,
            self.rank(),
        )]
    }
}

/// Where a step is trying to get to.
#[derive(Clone, Copy)]
enum StepGoal {
    Bloom,
    Leaves,
    Gather(Point),
    Escort(Point),
}

/// Drift bonus for stepping with the local wind.
fn wind_bonus(
    fields: &ButterflyFields<'_>,
    idx: usize,
    dx: i32,
    dy: i32,
) -> i64 {
    let vx = i64::from(fields.vx.get(idx).copied().unwrap_or(0));
    let vy = i64::from(fields.vy.get(idx).copied().unwrap_or(0));
    (vx * i64::from(dx) + vy * i64::from(dy)) / 3
}

impl Game {
    /// Grow the landscape stack and size the
    /// butterfly fields if they are stale.
    pub fn ensure_butterfly(&mut self) {
        self.ensure_tide();
        self.butterfly
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the butterfly marks (`+`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_butterfly_view(&mut self) -> bool {
        self.ensure_butterfly();
        let view = self.butterfly.toggle_view();
        self.emit_audio(AudioEvent::Butterfly {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Butterfly,
            if view {
                format!(
                    "Butterfly view on: {}, {} adult(s) ({} flying, {} nectaring), {} chrysalis(es), {} caterpillar(s), {} egg(s); linger quietly near an adult to earn an escort, sprinting scatters them",
                    self.butterfly.display_state(),
                    self.butterfly.adults,
                    self.butterfly.flying,
                    self.butterfly.nectaring,
                    self.butterfly.chrysalises,
                    self.butterfly.caterpillars,
                    self.butterfly.eggs,
                )
            } else {
                "Butterfly view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Butterfly: wing marks {} (+ toggles; eggs hatch, caterpillars graze, chrysalises open on warm mornings, quiet company earns an escort).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Butterfly tick (see `butterfly.rs`): the
    /// lifecycle over the final flora, bloom, water,
    /// flame, and wind. Runs after tide, before the
    /// Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every butterfly event narrated"
    )]
    pub fn update_butterfly(&mut self) {
        if self.state != GameState::Playing
            || !ButterflyEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_butterfly();
        let head = self.snake.head();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let bloom = self.pollinator.bloom.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let shelter = self.wind.shelter.clone();
        let vx = self.wind.vx.clone();
        let vy = self.wind.vy.clone();
        let fields = ButterflyFields {
            density: &density,
            moisture: &moisture,
            bloom: &bloom,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            vx: &vx,
            vy: &vy,
        };
        let events = self.butterfly.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Wing dust under the head is fragrant, easy
        // going.
        if self.butterfly.head_dust >= DUST_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                ButterflyEvent::Emerged {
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
                            format!("🦋 +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Butterfly {
                        moment: 0,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Butterfly,
                        if witnessed {
                            format!(
                                "A {} emerged from its chrysalis beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} emerged somewhere in the leaves",
                                species.name()
                            )
                        },
                    );
                },
                ButterflyEvent::EscortJoined { species } => {
                    self.emit_audio(AudioEvent::Butterfly {
                        moment: 1,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦋 ESCORT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Butterfly,
                        format!(
                            "A {} trusts you and joins as an escort; every bloom it nectars pays, sprinting will scatter it",
                            species.name()
                        ),
                    );
                },
                ButterflyEvent::Nectar {
                    species,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Butterfly {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦋 +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Butterfly,
                        format!(
                            "Your {} escort nectared, +{points} points ({total} this run)",
                            species.name()
                        ),
                    );
                },
                ButterflyEvent::Kaleidoscope { count } => {
                    self.emit_audio(AudioEvent::Butterfly {
                        moment: 0,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦋 KALEIDOSCOPE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Butterfly,
                        format!(
                            "A kaleidoscope of {count} butterflies gathers over the bloom"
                        ),
                    );
                },
                ButterflyEvent::Scatter { count } => {
                    self.emit_audio(AudioEvent::Butterfly {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Butterfly,
                        format!(
                            "Sprinting scattered {count} butterfly(ies)"
                        ),
                    );
                },
                ButterflyEvent::Roosting { count } => {
                    self.emit_audio(AudioEvent::Butterfly {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Butterfly,
                        format!(
                            "{count} butterfly(ies) settle to roost in the leaves"
                        ),
                    );
                },
                ButterflyEvent::Hatched { .. }
                | ButterflyEvent::Pupated { .. } => {},
            }
        }
    }
}
