//! Frog Engine: the pond finally answers back.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! runs): the water engine floods and drains, the
//! tide answers the moon, butterflies work the day
//! and fireflies light the night — but the shore
//! itself is silent. `frog`, `toad`, `tadpole`, and
//! `spawn` appeared in no engine, and nothing in the
//! meadow ever calls, answers, or plops. The night
//! has a light show and no soundtrack; the water's
//! edge, the richest border on the board, has no
//! tenants.
//!
//! The Frog Engine puts the missing voices in:
//!
//! * **A whole lifecycle at the water's edge.**
//!   Spawn jelly is laid in the shallows, hatches
//!   into tadpoles that swim the wet cells, grows
//!   legs into froglets that haul out onto the bank,
//!   and matures into adults. Five species, from the
//!   common frog to the rare marsh frog, each with
//!   its own skin colour and call pitch.
//! * **The chorus.** Adults call at dusk and through
//!   the night, louder in rain; a call wakes the
//!   neighbours, who answer a few ticks later, so
//!   the song travels around the pond. Four or more
//!   voices together are a full chorus. Frost,
//!   storm, and hard day silence them; sprinting
//!   past the bank silences them faster — every
//!   nearby frog plops into the water and hides.
//! * **Ripples.** Plops, leaps, and calls in the
//!   shallows ring the water; rings spread cell to
//!   cell and fade. Running a rippled cell is easy,
//!   cool going that gives a little stamina back,
//!   so a frog's alarm is a readable trail.
//! * **The duet is a verb.** Linger quietly near a
//!   calling adult while the chorus sings and the
//!   phrase completes with you in it: points scaled
//!   by how many voices are singing. Sprint and the
//!   pond goes silent instead.
//! * **Leaps and tongue-snaps.** Adults hop bank to
//!   bank toward better shore, tree frogs into the
//!   dense flora, and snap at bloom insects by day.
//! * **Visible.** Adults, froglets, tadpoles, spawn,
//!   and ripples paint in terminal, web, and
//!   screenshot; `(` toggles them, and the HUD
//!   segment reports the population by stage and
//!   the size of the chorus.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, pollinator bloom, flame, sun
//! phase, and front: the same pond always sings the
//! same way, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most frogs (all stages) alive at once.
pub const FROG_POPULATION_CAP: usize = 26;
/// Most adults on the board at once.
pub const FROG_ADULT_CAP: usize = 12;
/// Ticks spawn jelly incubates before hatching.
pub const FROG_SPAWN_TICKS: u32 = 260;
/// Ticks a tadpole swims before growing legs.
pub const FROG_TADPOLE_TICKS: u32 = 520;
/// Ticks a froglet spends on the bank maturing.
pub const FROG_FROGLET_TICKS: u32 = 420;
/// Ticks an adult lives before departing.
pub const FROG_ADULT_TICKS: u32 = 2_600;
/// Ticks one call lasts.
pub const FROG_CALL_TICKS: u32 = 18;
/// Quiet ticks near a calling adult that complete
/// one duet phrase.
pub const FROG_DUET_TICKS: u32 = 55;
/// Voices singing together that make a full chorus.
pub const FROG_CHORUS_MIN: u32 = 4;
/// Ticks between full-chorus announcements.
pub const FROG_CHORUS_COOLDOWN: u32 = 900;
/// Ticks a plopped frog hides silent underwater.
pub const FROG_HIDE_TICKS: u32 = 130;
/// Ripple strength that rewards the head.
pub const FROG_RIPPLE_MIN: u8 = 4;
/// Bloom strength worth a tongue-snap.
pub const FROG_SNAP_BLOOM_MIN: u8 = 4;
/// Strongest habitat / ripple a cell holds.
pub const FROG_MAX: u8 = 9;

/// The five species of the pond, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum FrogSpecies {
    #[default]
    CommonFrog,
    PoolFrog,
    TreeFrog,
    Natterjack,
    MarshFrog,
}

impl FrogSpecies {
    pub const ALL: [Self; 5] = [
        Self::CommonFrog,
        Self::PoolFrog,
        Self::TreeFrog,
        Self::Natterjack,
        Self::MarshFrog,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CommonFrog => "common frog",
            Self::PoolFrog => "pool frog",
            Self::TreeFrog => "tree frog",
            Self::Natterjack => "natterjack",
            Self::MarshFrog => "marsh frog",
        }
    }

    /// Skin colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::CommonFrog => (110, 160, 80),
            Self::PoolFrog => (70, 200, 110),
            Self::TreeFrog => (60, 230, 140),
            Self::Natterjack => (190, 170, 90),
            Self::MarshFrog => (40, 140, 90),
        }
    }

    /// Call pitch as a MIDI-ish note: the marsh frog
    /// booms, the tree frog peeps.
    #[must_use]
    pub const fn call_note(self) -> u8 {
        match self {
            Self::CommonFrog => 48,
            Self::PoolFrog => 52,
            Self::TreeFrog => 66,
            Self::Natterjack => 57,
            Self::MarshFrog => 41,
        }
    }

    /// Points one duet phrase beside this species
    /// pays before the chorus multiplier.
    #[must_use]
    pub const fn duet_points(self) -> u32 {
        match self {
            Self::CommonFrog => 4,
            Self::PoolFrog => 6,
            Self::TreeFrog => 8,
            Self::Natterjack => 10,
            Self::MarshFrog => 14,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.duet_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::MarshFrog,
            1..=3 => Self::Natterjack,
            4..=7 => Self::TreeFrog,
            8..=12 => Self::PoolFrog,
            _ => Self::CommonFrog,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum FrogStage {
    #[default]
    Spawn,
    Tadpole,
    Froglet,
    Adult,
}

impl FrogStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Spawn => "spawn",
            Self::Tadpole => "tadpole",
            Self::Froglet => "froglet",
            Self::Adult => "frog",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Frog {
    pub pos: Point,
    pub species: FrogSpecies,
    pub stage: FrogStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Call ticks remaining (adults only).
    pub calling: u32,
    /// Ticks until this adult answers a neighbour.
    pub answer_in: u32,
    /// Silent hiding ticks after a plop.
    pub hidden: u32,
    /// Quiet ticks the head has spent nearby.
    pub duet: u32,
    /// Ticks until this adult can duet again.
    pub duet_cooldown: u32,
    /// Ticks until the next leap is allowed.
    pub leap_cooldown: u32,
}

/// Landscape snapshots one frog tick reads.
#[derive(Clone, Copy)]
pub struct FrogFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub bloom: &'a [u8],
    pub flame: &'a [u8],
}

impl FrogFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Shore strength of one cell.
///
/// Shallow water and damp bank beside deeper water
/// are home; flame and dry open ground are not.
/// `neighbour_depth` is the deepest adjacent cell,
/// so the bank scores by the water it borders.
#[must_use]
pub fn frog_habitat_strength(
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
        4..=6 => 3,
        _ => 1,
    };
    let score = water
        + i32::from(moisture) / 3
        + i32::from(density) / 4
        - 1;
    u8::try_from(score.clamp(0, i32::from(FROG_MAX)))
        .unwrap_or(FROG_MAX)
}

/// How loudly the pond sings, permille: full chorus
/// on a rainy night, quiet by day, silent under
/// frost and storm.
#[must_use]
pub const fn frog_chorus_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Rain => 1_000,
        Front::Clear | Front::Bloom | Front::Fog => 900,
        Front::LeafFall => 650,
        Front::Heatwave => 550,
        Front::Gale => 300,
        Front::Storm | Front::Snowfall | Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 850,
        SunPhase::Dawn => 450,
        SunPhase::Day => 150,
    };
    front_share * phase_share / 1_000
}

/// Something the frog engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrogEvent {
    /// Spawn hatched into tadpoles.
    Hatched { species: FrogSpecies },
    /// A tadpole grew legs.
    Legged { species: FrogSpecies },
    /// A froglet matured into an adult.
    Matured {
        species: FrogSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough voices joined into a full chorus.
    Chorus { voices: u32 },
    /// A quiet duet phrase completed beside a
    /// calling adult.
    Duet {
        species: FrogSpecies,
        voices: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting plopped nearby adults into hiding.
    Plop { count: u32 },
    /// The pond fell silent for the day / frost.
    Silenced { count: u32 },
}

/// The pond population's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus chorus/silence latches, like neighbouring engines"
)]
#[serde(default)]
pub struct FrogEngine {
    /// Frog marks visible (`(` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Shore strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Ripple strength per cell, rung by plops,
    /// leaps, and calls, spreading and fading.
    pub ripple: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Frog>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Chorus permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub spawn: u32,
    pub tadpoles: u32,
    pub froglets: u32,
    pub adults: u32,
    /// Adults currently calling.
    pub calling: u32,
    /// Adults currently hidden after a plop.
    pub hidden: u32,
    /// Whether a duet is building beside the head.
    pub duetting: bool,
    /// Ripple strength under the head.
    pub head_ripple: u8,
    /// Shore cells as of the last tick.
    pub habitat_cells: u32,
    /// Rippled cells as of the last tick.
    pub ripple_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub hatched: u32,
    pub legged: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub spawn_laid: u32,
    pub calls: u32,
    pub answers: u32,
    pub choruses: u32,
    pub duets: u32,
    pub duet_points: u32,
    pub plops: u32,
    pub plopped: u32,
    pub silences: u32,
    pub leaps: u32,
    pub snaps: u32,
    pub ripple_ticks: u32,
    pub peak_adults: u32,
    pub peak_calling: u32,
    pub peak_population: u32,
    pub toggles: u32,
    chorus_cooldown: u32,
    was_singing: bool,
    plop_cooldown: u32,
}

impl Default for FrogEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            ripple: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            spawn: 0,
            tadpoles: 0,
            froglets: 0,
            adults: 0,
            calling: 0,
            hidden: 0,
            duetting: false,
            head_ripple: 0,
            habitat_cells: 0,
            ripple_cells: 0,
            ticks: 0,
            hatched: 0,
            legged: 0,
            matured: 0,
            witnessed: 0,
            spawn_laid: 0,
            calls: 0,
            answers: 0,
            choruses: 0,
            duets: 0,
            duet_points: 0,
            plops: 0,
            plopped: 0,
            silences: 0,
            leaps: 0,
            snaps: 0,
            ripple_ticks: 0,
            peak_adults: 0,
            peak_calling: 0,
            peak_population: 0,
            toggles: 0,
            chorus_cooldown: 0,
            was_singing: false,
            plop_cooldown: 0,
        }
    }
}

/// Deterministic cell hash: same pond, same song.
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

impl FrogEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real shore.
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
        self.ripple = vec![0; cells];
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
    pub fn ripple_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.ripple.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the ear catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Frog> {
        self.population
            .iter()
            .filter(|f| f.pos == point)
            .max_by_key(|f| match f.stage {
                FrogStage::Adult => 3,
                FrogStage::Froglet => 2,
                FrogStage::Tadpole => 1,
                FrogStage::Spawn => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: FrogSpecies,
        stage: FrogStage,
    ) {
        if self.population.len() < FROG_POPULATION_CAP {
            self.population.push(Frog {
                pos,
                species,
                stage,
                ..Frog::default()
            });
        }
        self.generated = true;
    }

    fn neighbour_depth(
        &self,
        fields: &FrogFields<'_>,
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
                best = best.max(FrogFields::get(fields.depth, idx));
            }
        }
        best
    }

    fn habitat_of(
        &self,
        fields: &FrogFields<'_>,
        idx: usize,
    ) -> u8 {
        let point = self.point_of(idx);
        frog_habitat_strength(
            FrogFields::get(fields.depth, idx),
            self.neighbour_depth(fields, point),
            FrogFields::get(fields.moisture, idx),
            FrogFields::get(fields.density, idx),
            FrogFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// shore: adults on the bank, spawn and tadpoles
    /// in the shallows, froglets hauling out — every
    /// stage already in progress so the lifecycle is
    /// visible from the first minute. On a dry board
    /// the dampest flora stands in for the bank.
    fn seed_population(&mut self, fields: &FrogFields<'_>) {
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
                        FrogFields::get(fields.moisture, idx)
                            .saturating_add(
                                FrogFields::get(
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
            (FrogStage::Adult, 5usize),
            (FrogStage::Froglet, 2),
            (FrogStage::Tadpole, 3),
            (FrogStage::Spawn, 2),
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
                self.population.push(Frog {
                    pos: point,
                    species: FrogSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Frog::default()
                });
                placed += 1;
            }
        }
    }
}

impl FrogEngine {
    fn ring(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.ripple.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(FROG_MAX));
        }
    }

    /// One frog tick: refresh the shore, age every
    /// stage, sing / answer / leap / snap / plop the
    /// adults, settle the duet, spread and fade the
    /// ripples. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: shore, lifecycle, chorus, duet"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &FrogFields<'_>,
    ) -> Vec<FrogEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = frog_chorus_permille(phase, front);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the shore.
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
        self.chorus_cooldown =
            self.chorus_cooldown.saturating_sub(1);
        self.plop_cooldown = self.plop_cooldown.saturating_sub(1);

        let singing = self.activity >= 300;
        // Sprinting past the bank: every nearby adult
        // plops into the water and hides.
        let mut plopped_now = 0u32;
        if sprinting {
            for frog in &mut self.population {
                if frog.stage == FrogStage::Adult
                    && frog.hidden == 0
                    && manhattan(frog.pos, head) <= 3
                {
                    frog.hidden = FROG_HIDE_TICKS;
                    frog.calling = 0;
                    frog.duet = 0;
                    plopped_now = plopped_now.saturating_add(1);
                }
            }
            if plopped_now > 0 {
                let spots: Vec<Point> = self
                    .population
                    .iter()
                    .filter(|f| {
                        f.stage == FrogStage::Adult
                            && f.hidden == FROG_HIDE_TICKS
                    })
                    .map(|f| f.pos)
                    .collect();
                for spot in spots {
                    self.ring(spot, 8);
                }
                self.plopped =
                    self.plopped.saturating_add(plopped_now);
                if self.plop_cooldown == 0 {
                    self.plops = self.plops.saturating_add(1);
                    self.plop_cooldown = 240;
                    events.push(FrogEvent::Plop {
                        count: plopped_now,
                    });
                }
            }
        }

        // Lifecycle and adult behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|f| f.stage == FrogStage::Adult)
            .count();
        let mut newborns: Vec<Frog> = Vec::new();
        let mut callers: Vec<Point> = Vec::new();
        for i in 0..self.population.len() {
            let mut frog = self.population[i];
            frog.age = frog.age.saturating_add(1);
            frog.hidden = frog.hidden.saturating_sub(1);
            frog.leap_cooldown =
                frog.leap_cooldown.saturating_sub(1);
            frog.duet_cooldown =
                frog.duet_cooldown.saturating_sub(1);
            let idx = self.index(frog.pos).unwrap_or(0);
            let depth = FrogFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                frog.pos.x,
                frog.pos.y,
                0xF206 + u64::try_from(i).unwrap_or(0),
            );
            match frog.stage {
                FrogStage::Spawn => {
                    if frog.age >= FROG_SPAWN_TICKS {
                        frog.stage = FrogStage::Tadpole;
                        frog.age = 0;
                        self.hatched =
                            self.hatched.saturating_add(1);
                        events.push(FrogEvent::Hatched {
                            species: frog.species,
                        });
                    }
                },
                FrogStage::Tadpole => {
                    // Swim the wet cells, drifting
                    // toward the shallows.
                    if self.ticks.is_multiple_of(3) {
                        frog.pos = self.step_toward(
                            frog.pos,
                            fields,
                            StepGoal::Shallows,
                            roll,
                        );
                    }
                    if frog.age >= FROG_TADPOLE_TICKS {
                        frog.stage = FrogStage::Froglet;
                        frog.age = 0;
                        self.legged =
                            self.legged.saturating_add(1);
                        events.push(FrogEvent::Legged {
                            species: frog.species,
                        });
                    }
                },
                FrogStage::Froglet => {
                    if self.ticks.is_multiple_of(5) {
                        frog.pos = self.step_toward(
                            frog.pos,
                            fields,
                            StepGoal::Bank,
                            roll,
                        );
                    }
                    if frog.age >= FROG_FROGLET_TICKS
                        && adults_now < FROG_ADULT_CAP
                    {
                        frog.stage = FrogStage::Adult;
                        frog.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(frog.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            frog.species.mature_points()
                        } else {
                            0
                        };
                        events.push(FrogEvent::Matured {
                            species: frog.species,
                            witnessed,
                            points,
                        });
                    }
                },
                FrogStage::Adult => {
                    if frog.calling > 0 {
                        frog.calling -= 1;
                        if frog.calling.is_multiple_of(6) {
                            self.ring(frog.pos, 4);
                        }
                    }
                    if frog.hidden == 0 {
                        // Answer a neighbour, or start
                        // a call of one's own.
                        if frog.answer_in > 0 {
                            frog.answer_in -= 1;
                            if frog.answer_in == 0
                                && singing
                                && frog.calling == 0
                            {
                                frog.calling = FROG_CALL_TICKS;
                                self.calls =
                                    self.calls.saturating_add(1);
                                self.answers =
                                    self.answers.saturating_add(1);
                                callers.push(frog.pos);
                            }
                        } else if singing
                            && frog.calling == 0
                            && roll % 3_600
                                < u64::from(self.activity) / 20
                        {
                            frog.calling = FROG_CALL_TICKS;
                            self.calls =
                                self.calls.saturating_add(1);
                            callers.push(frog.pos);
                        }
                        // Lay spawn in the shallows
                        // while the chorus sings.
                        if singing
                            && (1..=3).contains(&depth)
                            && roll.is_multiple_of(3_600)
                            && self.population.len()
                                + newborns.len()
                                < FROG_POPULATION_CAP
                        {
                            newborns.push(Frog {
                                pos: frog.pos,
                                species: frog.species,
                                stage: FrogStage::Spawn,
                                ..Frog::default()
                            });
                            self.spawn_laid =
                                self.spawn_laid.saturating_add(1);
                        }
                        // Tongue-snap at bloom insects
                        // by day.
                        if phase == SunPhase::Day
                            && FrogFields::get(fields.bloom, idx)
                                >= FROG_SNAP_BLOOM_MIN
                            && roll.is_multiple_of(90)
                        {
                            self.snaps =
                                self.snaps.saturating_add(1);
                        }
                        // Leap toward better shore.
                        if frog.leap_cooldown == 0
                            && frog.calling == 0
                            && roll.is_multiple_of(160)
                        {
                            let goal = if frog.species
                                == FrogSpecies::TreeFrog
                            {
                                StepGoal::Flora
                            } else {
                                StepGoal::Bank
                            };
                            let mut landing = frog.pos;
                            for _ in 0..2 {
                                landing = self.step_toward(
                                    landing, fields, goal, roll,
                                );
                            }
                            if landing != frog.pos {
                                frog.pos = landing;
                                frog.leap_cooldown = 120;
                                self.leaps =
                                    self.leaps.saturating_add(1);
                                self.ring(landing, 6);
                            }
                        }
                    }
                },
            }
            self.population[i] = frog;
        }
        self.population.extend(newborns);
        // A fresh call wakes the neighbours: they
        // answer a few ticks later, so the song
        // travels around the pond.
        if !callers.is_empty() {
            for frog in &mut self.population {
                if frog.stage == FrogStage::Adult
                    && frog.hidden == 0
                    && frog.calling == 0
                    && frog.answer_in == 0
                    && cell_hash(
                        self.seed ^ self.ticks,
                        frog.pos.x,
                        frog.pos.y,
                        0xBEEF,
                    )
                    .is_multiple_of(2)
                    && callers.iter().any(|&spot| {
                        let dist = manhattan(frog.pos, spot);
                        (1..=7).contains(&dist)
                    })
                {
                    frog.answer_in = 4
                        + u32::try_from(
                            cell_hash(
                                self.seed ^ self.ticks,
                                frog.pos.x,
                                frog.pos.y,
                                0xA55E,
                            ) % 10,
                        )
                        .unwrap_or(0);
                }
            }
        }
        // Departures: old adults leave the pond.
        self.population.retain(|f| {
            f.stage != FrogStage::Adult
                || f.age < FROG_ADULT_TICKS
        });

        // Counts, chorus, duet, silence.
        self.spawn = 0;
        self.tadpoles = 0;
        self.froglets = 0;
        self.adults = 0;
        self.calling = 0;
        self.hidden = 0;
        for frog in &self.population {
            match frog.stage {
                FrogStage::Spawn => self.spawn += 1,
                FrogStage::Tadpole => self.tadpoles += 1,
                FrogStage::Froglet => self.froglets += 1,
                FrogStage::Adult => {
                    self.adults += 1;
                    if frog.calling > 0 {
                        self.calling += 1;
                    }
                    if frog.hidden > 0 {
                        self.hidden += 1;
                    }
                },
            }
        }
        if self.calling >= FROG_CHORUS_MIN
            && self.chorus_cooldown == 0
        {
            self.choruses = self.choruses.saturating_add(1);
            self.chorus_cooldown = FROG_CHORUS_COOLDOWN;
            events.push(FrogEvent::Chorus {
                voices: self.calling,
            });
        }
        if !singing && self.was_singing && self.adults > 0 {
            self.silences = self.silences.saturating_add(1);
            events.push(FrogEvent::Silenced {
                count: self.adults,
            });
        }
        self.was_singing = singing && self.calling > 0;

        // The duet: quiet company beside a calling
        // adult completes the phrase.
        self.duetting = false;
        if !sprinting && self.calling > 0 {
            let voices = self.calling;
            for frog in &mut self.population {
                if frog.stage != FrogStage::Adult
                    || frog.hidden > 0
                {
                    continue;
                }
                if frog.duet_cooldown == 0
                    && manhattan(frog.pos, head) <= 4
                    && (frog.calling > 0 || voices >= 2)
                {
                    frog.duet = frog.duet.saturating_add(1);
                    self.duetting = true;
                    if frog.duet >= FROG_DUET_TICKS {
                        frog.duet = 0;
                        frog.duet_cooldown = 600;
                        let points = frog.species.duet_points()
                            + voices.min(6).saturating_sub(1) * 2;
                        self.duets =
                            self.duets.saturating_add(1);
                        self.duet_points =
                            self.duet_points.saturating_add(points);
                        events.push(FrogEvent::Duet {
                            species: frog.species,
                            voices,
                            points,
                            total: self.duets,
                        });
                    }
                } else if frog.duet > 0 && self.ticks.is_multiple_of(4) {
                    frog.duet = frog.duet.saturating_sub(1);
                }
            }
        }

        // Ripples spread cell to cell and fade.
        let old = self.ripple.clone();
        self.ripple_cells = 0;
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
            // Rings live on water and damp bank only.
            if FrogFields::get(fields.depth, idx) == 0
                && self.habitat[idx] < 4
            {
                best = best.min(2);
            }
            if best >= 2 {
                self.ripple_cells =
                    self.ripple_cells.saturating_add(1);
            }
            self.ripple[idx] = best;
        }
        self.head_ripple = self.ripple_at(head);
        if self.head_ripple >= FROG_RIPPLE_MIN {
            self.ripple_ticks =
                self.ripple_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_calling = self.peak_calling.max(self.calling);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward a goal, hash-jittered
    /// so the pond does not move in lockstep.
    fn step_toward(
        &self,
        from: Point,
        fields: &FrogFields<'_>,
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
            let depth = FrogFields::get(fields.depth, idx);
            let flame = FrogFields::get(fields.flame, idx);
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
                    // Tadpoles want wet, not deep.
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
                StepGoal::Flora => {
                    i64::from(FrogFields::get(
                        fields.density,
                        idx,
                    )) * 3
                        + habitat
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
            return "silent";
        }
        if self.calling >= FROG_CHORUS_MIN {
            return "full chorus";
        }
        if self.duetting {
            return "duetting";
        }
        if self.hidden > 0 && self.calling == 0 {
            return "hiding";
        }
        if self.calling > 0 {
            return "calling";
        }
        if self.phase == SunPhase::Day {
            return "basking";
        }
        "at the bank"
    }

    /// Board glyph at a cell: adult over froglet
    /// over tadpole over spawn over ripple.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(f) = self.at(point) {
            return Some(match f.stage {
                FrogStage::Adult => '🐸',
                FrogStage::Froglet => '◐',
                FrogStage::Tadpole => '∿',
                FrogStage::Spawn => '⁘',
            });
        }
        if self.ripple_at(point) >= FROG_RIPPLE_MIN {
            return Some('◎');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(f) = self.at(point) {
            return Some(match f.stage {
                FrogStage::Adult => f.species.color(),
                FrogStage::Froglet => (140, 210, 110),
                FrogStage::Tadpole => (90, 120, 90),
                FrogStage::Spawn => (220, 235, 200),
            });
        }
        if self.ripple_at(point) >= FROG_RIPPLE_MIN {
            return Some((150, 220, 235));
        }
        None
    }

    /// Web/screenshot wash: skin colour over an
    /// adult, pale ripple rings where the pond has
    /// been rung. Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(f) = self.at(point) {
            return Some(match f.stage {
                FrogStage::Adult => (f.species.color(), 0.4),
                FrogStage::Froglet => ((140, 210, 110), 0.28),
                FrogStage::Tadpole => ((90, 120, 90), 0.25),
                FrogStage::Spawn => ((220, 235, 200), 0.2),
            });
        }
        let ripple = self.ripple_at(point);
        if ripple >= 2 {
            return Some((
                (150, 220, 235),
                f32::from(ripple).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🐸 {} · {} adult ({} calling, {} hidden) · {} froglet · {} tadpole · {} spawn [(]",
            self.display_state(),
            self.adults,
            self.calling,
            self.hidden,
            self.froglets,
            self.tadpoles,
            self.spawn,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.choruses >= 1 && self.duets >= 3 {
            "Chorus Keeper"
        } else if self.duets >= 1 || self.peak_calling >= 6 {
            "Pond Duettist"
        } else if self.choruses >= 1 || self.matured >= 2 {
            "Bank Listener"
        } else if self.matured >= 1 || self.hatched >= 1 {
            "Spawn Reader"
        } else {
            "Shore Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐸 Frog: {} matured ({} witnessed), {} hatched, {} legged, {} spawn laid, {} call(s), {} answer(s), {} chorus(es), {} duet(s) +{} pts, {} plop(s) ({} hidden), {} silence(s), {} leap(s), {} snap(s), {} ripple tick(s), peak {} adult / {} calling — {}",
            self.matured,
            self.witnessed,
            self.hatched,
            self.legged,
            self.spawn_laid,
            self.calls,
            self.answers,
            self.choruses,
            self.duets,
            self.duet_points,
            self.plops,
            self.plopped,
            self.silences,
            self.leaps,
            self.snaps,
            self.ripple_ticks,
            self.peak_adults,
            self.peak_calling,
            self.rank(),
        )]
    }
}

/// Where a step is trying to get to.
#[derive(Clone, Copy)]
enum StepGoal {
    Shallows,
    Bank,
    Flora,
}

impl Game {
    /// Grow the landscape stack and size the frog
    /// fields if they are stale.
    pub fn ensure_frog(&mut self) {
        self.ensure_butterfly();
        self.frog.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the frog marks (`(`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_frog_view(&mut self) -> bool {
        self.ensure_frog();
        let view = self.frog.toggle_view();
        self.emit_audio(AudioEvent::Frog {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Frog,
            if view {
                format!(
                    "Frog view on: {}, {} adult(s) ({} calling, {} hidden), {} froglet(s), {} tadpole(s), {} spawn; linger quietly beside a calling frog to complete the duet, sprinting plops them into hiding",
                    self.frog.display_state(),
                    self.frog.adults,
                    self.frog.calling,
                    self.frog.hidden,
                    self.frog.froglets,
                    self.frog.tadpoles,
                    self.frog.spawn,
                )
            } else {
                "Frog view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Frog: pond marks {} (( toggles; spawn hatches, tadpoles swim, adults chorus at dusk, quiet company completes the duet).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Frog tick (see `frog.rs`): the lifecycle and
    /// chorus over the final water, flora, and bloom.
    /// Runs after butterfly, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every frog event narrated"
    )]
    pub fn update_frog(&mut self) {
        if self.state != GameState::Playing
            || !FrogEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_frog();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let bloom = self.pollinator.bloom.clone();
        let flame = self.fire.flame.clone();
        let fields = FrogFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            bloom: &bloom,
            flame: &flame,
        };
        let events = self.frog.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Rippled shallows under the head are cool,
        // easy going.
        if self.frog.head_ripple >= FROG_RIPPLE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                FrogEvent::Matured {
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
                            format!("🐸 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Frog {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frog,
                        if witnessed {
                            format!(
                                "A {} matured at the bank beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere at the water's edge",
                                species.name()
                            )
                        },
                    );
                },
                FrogEvent::Chorus { voices } => {
                    self.emit_audio(AudioEvent::Frog {
                        moment: 0,
                        detail: u8::try_from(voices.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐸 FULL CHORUS".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frog,
                        format!(
                            "A full chorus of {voices} frogs sings around the pond; linger quietly beside a caller to join the duet"
                        ),
                    );
                },
                FrogEvent::Duet {
                    species,
                    voices,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Frog {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐸 DUET +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frog,
                        format!(
                            "Your duet with the {} completed the phrase, +{points} points ({voices} voices singing, {total} duet(s) this run)",
                            species.name()
                        ),
                    );
                },
                FrogEvent::Plop { count } => {
                    self.emit_audio(AudioEvent::Frog {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frog,
                        format!(
                            "Sprinting plopped {count} frog(s) into hiding; the bank falls silent"
                        ),
                    );
                },
                FrogEvent::Silenced { count } => {
                    self.emit_audio(AudioEvent::Frog {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frog,
                        format!(
                            "{count} frog(s) fall silent as the light or frost takes the pond"
                        ),
                    );
                },
                FrogEvent::Hatched { .. }
                | FrogEvent::Legged { .. } => {},
            }
        }
    }
}
