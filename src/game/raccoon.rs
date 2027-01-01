//! Raccoon Engine: the night finally has a bandit.
//!
//! Playtest evidence (2027-01-01, headless staged
//! playtest, debug build): the night already had
//! hedgehogs snuffling the flora, bats hawking,
//! owls hunting and fireflies glowing — and `raccoon`
//! appeared in no engine. Nothing washed its food at
//! the water's edge, nothing raided the bonus dish
//! and carried it off, no muddy paw prints crossed
//! the shallows, and nothing scrambled up a tree
//! when the snake came sprinting past.
//!
//! The Raccoon Engine puts the bandit in:
//!
//! * **A whole lifecycle in hollow-tree dens.** Dens
//!   tucked in dense flora bear kits, who wean into
//!   juveniles before they prowl as adults. Five
//!   species, from the common raccoon to the rare
//!   Cozumel pygmy, each with its own mask colour
//!   and churr pitch.
//! * **Strictly nocturnal.** Raccoons forage at dusk
//!   and night (four or more out together are a
//!   gaze), sleep by day, and winter-sleep in frost
//!   torpor — not true hibernation. Sprinting past
//!   scatters nearby raccoons up trees.
//! * **Washing.** Adults carry found food to the
//!   water's edge and douse it, leaving washed
//!   cells and muddy paw-print trails near water.
//!   Running fresh paw prints is sure-footed going
//!   that gives a little stamina back.
//! * **The raid.** Occasionally an adult steals the
//!   bonus dish (never the main food) and carries
//!   it toward water to wash. Shadow the carrier
//!   and close in to intercept and recover it, or
//!   scatter it up a tree and it drops the loot.
//!   Raids are capped and cooled down, so the
//!   bandit never starves the player.
//! * **Shadowing the bandit is a verb.** Linger
//!   quietly near a foraging or washing adult and
//!   you shadow it: points scaled by how big the
//!   gaze is, with a bonus at full night.
//! * **Visible.** Adults, juveniles, kits, dens,
//!   washing, and paw prints paint in terminal,
//!   web, and screenshot; F8 toggles them, and the
//!   HUD segment reports the population by stage
//!   and how many are out and washing.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, and front: the
//! same shallows always prowl the same raccoons,
//! in terminal, web, screenshot, and replay. No
//! RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most raccoons (all stages) alive at once.
pub const RACCOON_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const RACCOON_ADULT_CAP: usize = 8;
/// Ticks a den gestates in dense flora.
pub const RACCOON_DEN_TICKS: u32 = 500;
/// Ticks a kit stays near the den before it weans.
pub const RACCOON_KIT_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const RACCOON_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const RACCOON_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell forages: a busy gaze.
pub const RACCOON_STEP_TICKS: u64 = 2;
/// Quiet ticks near a foraging adult that complete
/// one shadow kept beside it.
pub const RACCOON_SHADOW_TICKS: u32 = 70;
/// Raccoons foraging together that make a gaze.
pub const RACCOON_GAZE_MIN: u32 = 4;
/// Ticks between gaze announcements.
pub const RACCOON_GAZE_COOLDOWN: u32 = 900;
/// Ticks a startled raccoon stays up a tree.
pub const RACCOON_CLIMB_TICKS: u32 = 140;
/// Paw strength that rewards the head.
pub const RACCOON_PAW_MIN: u8 = 4;
/// Flora density worth foraging.
pub const RACCOON_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / paw a cell holds.
pub const RACCOON_MAX: u8 = 9;
/// Ticks an adult spends dousing food at the
/// water's edge.
pub const RACCOON_WASH_TICKS: u32 = 45;
/// Ticks between raids: the bandit rests.
pub const RACCOON_RAID_COOLDOWN: u32 = 2_400;
/// Most bonus dishes raided in one run.
pub const RACCOON_RAID_CAP: u32 = 6;

/// The five species of the prowl, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum RaccoonSpecies {
    #[default]
    Common,
    CrabEating,
    TresMarias,
    Barbados,
    CozumelPygmy,
}

impl RaccoonSpecies {
    pub const ALL: [Self; 5] = [
        Self::Common,
        Self::CrabEating,
        Self::TresMarias,
        Self::Barbados,
        Self::CozumelPygmy,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Common => "common raccoon",
            Self::CrabEating => "crab-eating raccoon",
            Self::TresMarias => "Tres Marias raccoon",
            Self::Barbados => "Barbados raccoon",
            Self::CozumelPygmy => "Cozumel pygmy raccoon",
        }
    }

    /// Mask colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Common => (140, 135, 145),
            Self::CrabEating => (110, 95, 80),
            Self::TresMarias => (165, 140, 110),
            Self::Barbados => (90, 80, 75),
            Self::CozumelPygmy => (195, 175, 150),
        }
    }

    /// Churr pitch as a MIDI-ish note: the pygmy
    /// churrs high and quick, the Barbados low.
    #[must_use]
    pub const fn churr_note(self) -> u8 {
        match self {
            Self::Common => 60,
            Self::CrabEating => 57,
            Self::TresMarias => 63,
            Self::Barbados => 52,
            Self::CozumelPygmy => 72,
        }
    }

    /// Points one shadow kept beside this species
    /// pays before the gaze multiplier.
    #[must_use]
    pub const fn shadow_points(self) -> u32 {
        match self {
            Self::Common => 5,
            Self::CrabEating => 7,
            Self::TresMarias => 9,
            Self::Barbados => 11,
            Self::CozumelPygmy => 16,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.shadow_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::CozumelPygmy,
            1..=3 => Self::Barbados,
            4..=7 => Self::TresMarias,
            8..=12 => Self::CrabEating,
            _ => Self::Common,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum RaccoonStage {
    #[default]
    Den,
    Kit,
    Juvenile,
    Adult,
}

impl RaccoonStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Den => "hollow-tree den",
            Self::Kit => "kit",
            Self::Juvenile => "juvenile",
            Self::Adult => "raccoon",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Raccoon {
    pub pos: Point,
    pub species: RaccoonSpecies,
    pub stage: RaccoonStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left up a tree (startled).
    pub climbed: u32,
    /// Quiet ticks the head has spent shadowing.
    pub shadow: u32,
    /// Ticks until this raccoon can be shadowed again.
    pub shadow_cooldown: u32,
    /// Carrying a raided bonus dish to water.
    pub carrying: bool,
    /// Ticks left dousing food at the water's edge.
    pub washing: u32,
}

/// Landscape snapshots one raccoon tick reads.
#[derive(Clone, Copy)]
pub struct RaccoonFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl RaccoonFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Foraging strength of one cell.
///
/// Dense flora is home; open water and
/// flame are not, and dry bare ground is a desert
/// a raccoon crosses only at dusk.
#[must_use]
pub fn raccoon_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge_bonus = if depth == 1 { 3 } else { 0 };
    let score = i32::from(density)
        + i32::from(moisture) / 2
        + edge_bonus
        - 1;
    u8::try_from(score.clamp(0, i32::from(RACCOON_MAX)))
        .unwrap_or(RACCOON_MAX)
}

/// How readily the prowl comes out, permille.
///
/// Dusk and night bring everyone out, leaf-fall
/// fattens them, midday is for sleeping, and
/// frost sends them into torpor.
#[must_use]
pub const fn raccoon_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 1_000,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Rain => 750,
        Front::Gale => 400,
        Front::Heatwave => 350,
        Front::Storm => 250,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 900,
        SunPhase::Dawn => 450,
        SunPhase::Day => 60,
    };
    front_share * phase_share / 1_000
}

/// Something the raccoon engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaccoonEvent {
    /// An den cluster born.
    Born { species: RaccoonSpecies },
    /// A kit weaned.
    Weaned { species: RaccoonSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: RaccoonSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough raccoons foraging to make a gaze.
    Gaze { foraging: u32 },
    /// A quiet shadow kept beside a foraging adult.
    Shadow {
        species: RaccoonSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting climbed nearby raccoons into balls.
    Scatter { count: u32 },
    /// Frost sent the prowl into winter torpor.
    Torpor { count: u32 },
    /// An adult started dousing food at the shore.
    Washing { species: RaccoonSpecies },
    /// An adult stole the bonus dish at `pos`.
    Raid {
        species: RaccoonSpecies,
        pos: Point,
    },
    /// The player closed on the carrier; the dish
    /// is recovered at `pos`.
    Intercepted {
        species: RaccoonSpecies,
        pos: Point,
        points: u32,
    },
    /// A scattered carrier dropped the dish at `pos`.
    Dropped {
        species: RaccoonSpecies,
        pos: Point,
    },
    /// The carrier washed and ate the raided dish.
    RaidWashed { species: RaccoonSpecies },
}

/// The prowl's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gaze/sealing latches, like neighbouring engines"
)]
#[serde(default)]
pub struct RaccoonEngine {
    /// Raccoon marks visible (`!` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Foraging strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Paw strength per cell, laid by
    /// foraging raccoons and fading very slowly.
    pub paw: Vec<u8>,
    /// Washed strength per cell, laid at the
    /// water's edge and fading slowly.
    pub washed: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Raccoon>,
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
    pub kits: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Raccoons currently out foraging.
    pub foraging: u32,
    /// Raccoons currently up trees.
    pub climbed_count: u32,
    /// Adults currently washing at the shore.
    pub washing_count: u32,
    /// Adults currently carrying raided dishes.
    pub carrying_count: u32,
    /// Whether a shadow is building beside the head.
    pub shadowing: bool,
    /// Paw strength under the head.
    pub head_paw: u8,
    /// Foraging cells as of the last tick.
    pub habitat_cells: u32,
    /// Pawed cells as of the last tick.
    pub paw_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub weaned: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub forages: u32,
    pub steps: u32,
    pub gazes: u32,
    pub shadows: u32,
    pub shadow_points: u32,
    pub scatters: u32,
    pub climbed_up: u32,
    pub torpors: u32,
    pub paw_ticks: u32,
    pub washes: u32,
    pub raids: u32,
    pub raid_washed: u32,
    pub intercepts: u32,
    pub peak_washing: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    gaze_cooldown: u32,
    was_out: bool,
    scatter_cooldown: u32,
    shadow_gate: u32,
    raid_cooldown: u32,
}

impl Default for RaccoonEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            paw: Vec::new(),
            washed: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            dens: 0,
            kits: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            climbed_count: 0,
            washing_count: 0,
            carrying_count: 0,
            shadowing: false,
            head_paw: 0,
            habitat_cells: 0,
            paw_cells: 0,
            ticks: 0,
            born: 0,
            weaned: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            forages: 0,
            steps: 0,
            gazes: 0,
            shadows: 0,
            shadow_points: 0,
            scatters: 0,
            climbed_up: 0,
            torpors: 0,
            paw_ticks: 0,
            washes: 0,
            raids: 0,
            raid_washed: 0,
            intercepts: 0,
            peak_washing: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            gaze_cooldown: 0,
            was_out: false,
            scatter_cooldown: 0,
            shadow_gate: 0,
            raid_cooldown: 0,
        }
    }
}

/// Deterministic cell hash: same flora,
/// same prowl.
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

impl RaccoonEngine {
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
        self.paw = vec![0; cells];
        self.washed = vec![0; cells];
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
    pub fn paw_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.paw.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn washed_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.washed.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, carriers, washers).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == RaccoonStage::Adult
        })
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Raccoon> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                RaccoonStage::Adult => 3,
                RaccoonStage::Juvenile => 2,
                RaccoonStage::Kit => 1,
                RaccoonStage::Den => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: RaccoonSpecies,
        stage: RaccoonStage,
    ) {
        if self.population.len() < RACCOON_POPULATION_CAP {
            self.population.push(Raccoon {
                pos,
                species,
                stage,
                ..Raccoon::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &RaccoonFields<'_>, idx: usize) -> u8 {
        raccoon_habitat_strength(
            RaccoonFields::get(fields.depth, idx),
            RaccoonFields::get(fields.moisture, idx),
            RaccoonFields::get(fields.density, idx),
            RaccoonFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// foraging ground: adults and juveniles under
    /// the flora, kits and dens
    /// in the dense flora — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the densest
    /// flora stands in for the prowl ground.
    fn seed_population(&mut self, fields: &RaccoonFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the prowl.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        RaccoonFields::get(fields.moisture, idx)
                            .saturating_add(
                                RaccoonFields::get(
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
            (RaccoonStage::Adult, 5usize),
            (RaccoonStage::Juvenile, 2),
            (RaccoonStage::Kit, 2),
            (RaccoonStage::Den, 1),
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
                self.population.push(Raccoon {
                    pos: point,
                    species: RaccoonSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Raccoon::default()
                });
                placed += 1;
            }
        }
    }
}

impl RaccoonEngine {
    fn lay_paw(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.paw.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(RACCOON_MAX));
        }
    }

    fn lay_washed(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.washed.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(RACCOON_MAX));
        }
    }

    /// At the water's edge: in the shallows or
    /// beside open water, where washing happens.
    fn near_water(
        &self,
        point: Point,
        fields: &RaccoonFields<'_>,
    ) -> bool {
        for (dx, dy) in [(0i32, 0i32), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nx = i32::from(point.x) + dx;
            let ny = i32::from(point.y) + dy;
            let (Ok(nx), Ok(ny)) =
                (u16::try_from(nx), u16::try_from(ny))
            else {
                continue;
            };
            if let Some(idx) = self.index(Point { x: nx, y: ny })
                && RaccoonFields::get(fields.depth, idx) >= 1
            {
                return true;
            }
        }
        false
    }

    /// Whether this raccoon is out foraging right now:
    /// old enough, unclimbed, and the weather kind.
    fn is_foraging(&self, raccoon: &Raccoon) -> bool {
        raccoon.stage != RaccoonStage::Den
            && raccoon.climbed == 0
            && self.activity >= 300
    }

    /// One raccoon tick: refresh the foraging ground,
    /// age every stage, forage / lay paws / lay
    /// dens, settle the shadow, fade the paws.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: prowl, lifecycle, gaze, shadow"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &RaccoonFields<'_>,
        bonus: Option<Point>,
    ) -> Vec<RaccoonEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = raccoon_activity_permille(phase, front);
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
        self.gaze_cooldown =
            self.gaze_cooldown.saturating_sub(1);
        self.scatter_cooldown =
            self.scatter_cooldown.saturating_sub(1);
        self.shadow_gate = self.shadow_gate.saturating_sub(1);
        self.raid_cooldown =
            self.raid_cooldown.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the prowl: every nearby
        // raccoon scatters into a ball.
        let mut climbed_up_now = 0u32;
        if sprinting {
            for raccoon in &mut self.population {
                if raccoon.stage != RaccoonStage::Den
                    && raccoon.climbed == 0
                    && manhattan(raccoon.pos, head) <= 3
                {
                    raccoon.climbed = RACCOON_CLIMB_TICKS;
                    raccoon.shadow = 0;
                    raccoon.washing = 0;
                    if raccoon.carrying {
                        raccoon.carrying = false;
                        self.intercepts =
                            self.intercepts.saturating_add(1);
                        events.push(RaccoonEvent::Dropped {
                            species: raccoon.species,
                            pos: raccoon.pos,
                        });
                    }
                    climbed_up_now =
                        climbed_up_now.saturating_add(1);
                }
            }
            if climbed_up_now > 0 {
                self.climbed_up =
                    self.climbed_up.saturating_add(climbed_up_now);
                if self.scatter_cooldown == 0 {
                    self.scatters =
                        self.scatters.saturating_add(1);
                    self.scatter_cooldown = 240;
                    events.push(RaccoonEvent::Scatter {
                        count: climbed_up_now,
                    });
                }
            }
        }

        // Lifecycle and foraging behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == RaccoonStage::Adult)
            .count();
        let mut newborns: Vec<Raccoon> = Vec::new();
        for i in 0..self.population.len() {
            let mut raccoon = self.population[i];
            raccoon.age = raccoon.age.saturating_add(1);
            raccoon.climbed = raccoon.climbed.saturating_sub(1);
            raccoon.shadow_cooldown =
                raccoon.shadow_cooldown.saturating_sub(1);
            let idx = self.index(raccoon.pos).unwrap_or(0);
            let depth = RaccoonFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                raccoon.pos.x,
                raccoon.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match raccoon.stage {
                RaccoonStage::Den => {
                    if raccoon.age >= RACCOON_DEN_TICKS {
                        raccoon.stage = RaccoonStage::Kit;
                        raccoon.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(RaccoonEvent::Born {
                            species: raccoon.species,
                        });
                    }
                },
                RaccoonStage::Kit => {
                    if raccoon.age >= RACCOON_KIT_TICKS {
                        raccoon.stage = RaccoonStage::Juvenile;
                        raccoon.age = 0;
                        self.weaned =
                            self.weaned.saturating_add(1);
                        events.push(RaccoonEvent::Weaned {
                            species: raccoon.species,
                        });
                    }
                },
                RaccoonStage::Juvenile => {
                    if raccoon.age >= RACCOON_JUVENILE_TICKS
                        && adults_now < RACCOON_ADULT_CAP
                    {
                        raccoon.stage = RaccoonStage::Adult;
                        raccoon.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(raccoon.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            raccoon.species.mature_points()
                        } else {
                            0
                        };
                        events.push(RaccoonEvent::Matured {
                            species: raccoon.species,
                            witnessed,
                            points,
                        });
                    }
                },
                RaccoonStage::Adult => {},
            }
            // Intercept: close on the carrier and
            // the raided dish is recovered.
            if raccoon.carrying
                && raccoon.climbed == 0
                && manhattan(raccoon.pos, head) <= 2
            {
                raccoon.carrying = false;
                raccoon.washing = 0;
                self.intercepts =
                    self.intercepts.saturating_add(1);
                events.push(RaccoonEvent::Intercepted {
                    species: raccoon.species,
                    pos: raccoon.pos,
                    points: 12,
                });
            }
            // The raid: an adult beside the bonus
            // dish, far from the head, steals it.
            // Capped and cooled down; main food is
            // never touched.
            if let Some(dish) = bonus
                && raccoon.stage == RaccoonStage::Adult
                && !raccoon.carrying
                && self.is_foraging(&raccoon)
                && self.raid_cooldown == 0
                && self.raids < RACCOON_RAID_CAP
                && self.activity >= 700
                && manhattan(raccoon.pos, dish) <= 2
                && manhattan(head, dish) > 6
                {
                raccoon.carrying = true;
                self.raids = self.raids.saturating_add(1);
                self.raid_cooldown = RACCOON_RAID_COOLDOWN;
                events.push(RaccoonEvent::Raid {
                    species: raccoon.species,
                    pos: dish,
                });
            }
            // Washing: at the shore an adult douses
            // its food, leaving washed cells and
            // muddy paw prints. A carrier washes the
            // raid and eats it; a forager washes
            // what it found.
            if raccoon.stage == RaccoonStage::Adult
                && self.is_foraging(&raccoon)
            {
                if raccoon.washing > 0 {
                    raccoon.washing -= 1;
                    self.lay_washed(raccoon.pos, 9);
                    if self.near_water(raccoon.pos, fields) {
                    self.lay_paw(raccoon.pos, 9);
                } else {
                    self.lay_paw(raccoon.pos, 5);
                }
                    if raccoon.washing == 0 && raccoon.carrying {
                        raccoon.carrying = false;
                        self.raid_washed =
                            self.raid_washed.saturating_add(1);
                        events.push(RaccoonEvent::RaidWashed {
                            species: raccoon.species,
                        });
                    }
                } else if self.near_water(raccoon.pos, fields)
                    && (raccoon.carrying
                        || roll.is_multiple_of(260))
                {
                    raccoon.washing = RACCOON_WASH_TICKS;
                    self.washes = self.washes.saturating_add(1);
                    events.push(RaccoonEvent::Washing {
                        species: raccoon.species,
                    });
                }
            }
            // Foraging: one slow cell every few ticks
            // toward damper, greener ground, laying
            // a leaf-litter paw behind. Kits are
            // slower still.
            if self.is_foraging(&raccoon)
                && raccoon.washing == 0
            {
                let step_every = if raccoon.stage
                    == RaccoonStage::Kit
                {
                    RACCOON_STEP_TICKS + 3
                } else {
                    RACCOON_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = raccoon.pos;
                    raccoon.pos = if raccoon.carrying {
                        self.step_toward_water(
                            raccoon.pos, fields, roll,
                        )
                    } else {
                        self.step_toward(raccoon.pos, fields, roll)
                    };
                    if raccoon.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(raccoon.pos).unwrap_or(0);
                    if RaccoonFields::get(fields.density, here)
                        >= RACCOON_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_paw(raccoon.pos, 9);
                // Tuck a den into dense flora.
                if raccoon.stage == RaccoonStage::Adult
                    && depth == 0
                    && RaccoonFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < RACCOON_POPULATION_CAP
                {
                    newborns.push(Raccoon {
                        pos: raccoon.pos,
                        species: raccoon.species,
                        stage: RaccoonStage::Den,
                        ..Raccoon::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = raccoon;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the prowl.
        self.population.retain(|s| {
            s.stage != RaccoonStage::Adult
                || s.age < RACCOON_ADULT_TICKS
        });

        // Counts, gaze, sealing.
        self.dens = 0;
        self.kits = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.climbed_count = 0;
        self.washing_count = 0;
        self.carrying_count = 0;
        for raccoon in &self.population {
            match raccoon.stage {
                RaccoonStage::Den => self.dens += 1,
                RaccoonStage::Kit => self.kits += 1,
                RaccoonStage::Juvenile => self.juveniles += 1,
                RaccoonStage::Adult => self.adults += 1,
            }
            if raccoon.stage != RaccoonStage::Den {
                if self.is_foraging(raccoon) {
                    self.foraging += 1;
                }
                if raccoon.climbed > 0 || self.activity < 150 {
                    self.climbed_count += 1;
                }
                if raccoon.washing > 0 {
                    self.washing_count += 1;
                }
                if raccoon.carrying {
                    self.carrying_count += 1;
                }
            }
        }
        if self.foraging >= RACCOON_GAZE_MIN
            && self.gaze_cooldown == 0
        {
            self.gazes =
                self.gazes.saturating_add(1);
            self.gaze_cooldown =
                RACCOON_GAZE_COOLDOWN;
            events.push(RaccoonEvent::Gaze {
                foraging: self.foraging,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0
        {
            self.torpors = self.torpors.saturating_add(1);
            events.push(RaccoonEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping shadow: quiet company beside a
        // foraging adult completes the shadow.
        self.shadowing = false;
        if !sprinting && self.foraging > 0 && self.shadow_gate == 0 {
            let foraging = self.foraging;
            let dusk_bonus = u32::from(self.phase == SunPhase::Night && self.activity >= 850) * 4;
            for raccoon in &mut self.population {
                if raccoon.stage != RaccoonStage::Adult
                    || raccoon.climbed > 0
                {
                    continue;
                }
                if raccoon.shadow_cooldown == 0
                    && manhattan(raccoon.pos, head) <= 3
                {
                    raccoon.shadow = raccoon.shadow.saturating_add(1);
                    self.shadowing = true;
                    if raccoon.shadow >= RACCOON_SHADOW_TICKS {
                        raccoon.shadow = 0;
                        raccoon.shadow_cooldown = 600;
                        // One shadow at a time: the
                        // prowl rests before the next.
                        self.shadow_gate = 600;
                        let points = raccoon.species.shadow_points()
                            + foraging.min(6).saturating_sub(1)
                            + dusk_bonus;
                        self.shadows =
                            self.shadows.saturating_add(1);
                        self.shadow_points = self
                            .shadow_points
                            .saturating_add(points);
                        events.push(RaccoonEvent::Shadow {
                            species: raccoon.species,
                            foraging,
                            points,
                            total: self.shadows,
                        });
                    }
                } else if raccoon.shadow > 0
                    && self.ticks.is_multiple_of(4)
                {
                    raccoon.shadow = raccoon.shadow.saturating_sub(1);
                }
            }
        }

        // Paws linger long after the prowl has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.paw {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.washed {
                *cell = cell.saturating_sub(1);
            }
        }
        self.paw_cells = 0;
        for &cell in &self.paw {
            if cell >= 3 {
                self.paw_cells =
                    self.paw_cells.saturating_add(1);
            }
        }
        self.head_paw = self.paw_at(head);
        if self.head_paw >= RACCOON_PAW_MIN {
            self.paw_ticks =
                self.paw_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_washing =
            self.peak_washing.max(self.washing_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward denser, litter-rich
    /// ground, hash-jittered so the prowl does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &RaccoonFields<'_>,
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
            if RaccoonFields::get(fields.flame, idx) > 0
                || RaccoonFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(RaccoonFields::get(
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

    /// One greedy step toward the water's edge,
    /// where a carrier washes its raid. Never into
    /// open water or flame.
    fn step_toward_water(
        &self,
        from: Point,
        fields: &RaccoonFields<'_>,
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
            if RaccoonFields::get(fields.flame, idx) > 0
                || RaccoonFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 3)
                    .unwrap_or(0);
            let edge_bonus = if self.near_water(point, fields) {
                40
            } else {
                0
            };
            // Prefer damper, lower ground en route.
            let score = edge_bonus
                + i64::from(RaccoonFields::get(
                    fields.moisture, idx,
                )) * 2
                + i64::from(RaccoonFields::get(fields.depth, idx))
                    * 6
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
        if self.carrying_count > 0 {
            return "raiding";
        }
        if self.washing_count > 0 {
            return "washing";
        }
        if self.foraging >= RACCOON_GAZE_MIN {
            return "gaze";
        }
        if self.shadowing {
            return "shadowing";
        }
        if self.foraging > 0 {
            return "foraging";
        }
        if self.climbed_count > 0 {
            return "up a tree";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: adult over juvenile
    /// over kit over den over paw.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.washing > 0 {
                return Some('≈');
            }
            return Some(match s.stage {
                RaccoonStage::Adult => 'R',
                RaccoonStage::Juvenile => 'r',
                RaccoonStage::Kit => 'k',
                RaccoonStage::Den => '⌂',
            });
        }
        if self.paw_at(point) >= RACCOON_PAW_MIN {
            return Some('∴');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                RaccoonStage::Adult => s.species.color(),
                RaccoonStage::Juvenile => (170, 165, 175),
                RaccoonStage::Kit => (200, 195, 205),
                RaccoonStage::Den => (120, 100, 80),
            });
        }
        if self.paw_at(point) >= RACCOON_PAW_MIN {
            return Some((150, 125, 95));
        }
        None
    }

    /// Web/screenshot wash: mask colour over an
    /// adult, leaf-litter where the prowl has passed.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                RaccoonStage::Adult => (s.species.color(), 0.4),
                RaccoonStage::Juvenile => ((170, 165, 175), 0.28),
                RaccoonStage::Kit => ((200, 195, 205), 0.22),
                RaccoonStage::Den => ((120, 100, 80), 0.2),
            });
        }
        let washed = self.washed_at(point);
        if washed >= 3 {
            return Some((
                (110, 160, 190),
                f32::from(washed).mul_add(0.03, 0.04),
            ));
        }
        let paw = self.paw_at(point);
        if paw >= 3 {
            return Some((
                (150, 125, 95),
                f32::from(paw).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦝 {} · {} adult · {} out · {} washing · {} raiding · {} juvenile · {} kit · {} den [F8]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.washing_count,
            self.carrying_count,
            self.juveniles,
            self.kits,
            self.dens,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.intercepts >= 1 && self.shadows >= 3 {
            "Bandit Whisperer"
        } else if self.shadows >= 1 || self.peak_washing >= 2 {
            "Shore Shadow"
        } else if self.gazes >= 1 || self.matured >= 2 {
            "Dusk Reader"
        } else if self.matured >= 1 || self.born >= 1 {
            "Mask Spotter"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦝 Raccoon: {} matured ({} witnessed), {} born, {} weaned, {} litter(s), {} forage(s), {} step(s), {} gaze(s), {} shadow(s) +{} pts, {} wash(es), {} raid(s) ({} washed, {} recovered), {} scatter(s) ({} up trees), {} torpor(s), {} paw tick(s), peak {} adult / {} out / {} washing — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.weaned,
            self.litters,
            self.forages,
            self.steps,
            self.gazes,
            self.shadows,
            self.shadow_points,
            self.washes,
            self.raids,
            self.raid_washed,
            self.intercepts,
            self.scatters,
            self.climbed_up,
            self.torpors,
            self.paw_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_washing,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the raccoon
    /// fields if they are stale.
    pub fn ensure_raccoon(&mut self) {
        self.ensure_hedgehog();
        self.raccoon.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the raccoon marks (F8), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_raccoon_view(&mut self) -> bool {
        self.ensure_raccoon();
        let view = self.raccoon.toggle_view();
        self.emit_audio(AudioEvent::Raccoon {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Raccoon,
            if view {
                format!(
                    "Raccoon view on: {}, {} adult(s) ({} out, {} washing, {} raiding), {} juvenile(s), {} kit(s), {} den(s); linger quietly near a foraging raccoon to shadow the bandit, sprinting scatters them up trees",
                    self.raccoon.display_state(),
                    self.raccoon.adults,
                    self.raccoon.foraging,
                    self.raccoon.washing_count,
                    self.raccoon.carrying_count,
                    self.raccoon.juveniles,
                    self.raccoon.kits,
                    self.raccoon.dens,
                )
            } else {
                "Raccoon view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Raccoon: prowl marks {} (F8 toggles; dens bear kits, raccoons wash at the shore, quiet company shadows the bandit).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Raccoon tick (see `raccoon.rs`): the lifecycle
    /// and prowl over the final flora and water.
    /// Runs after hedgehog, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every raccoon event narrated"
    )]
    pub fn update_raccoon(&mut self) {
        if self.state != GameState::Playing
            || !RaccoonEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_raccoon();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = RaccoonFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.raccoon.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
            self.bonus_food.map(|(pos, _)| pos),
        );
        // Fresh muddy paw prints under the head are
        // sure-footed going: a little stamina back.
        if self.raccoon.head_paw >= RACCOON_PAW_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                RaccoonEvent::Matured {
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
                            format!("🦝 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        if witnessed {
                            format!(
                                "A {} grew into its mask beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew into its mask somewhere in the flora",
                                species.name()
                            )
                        },
                    );
                },
                RaccoonEvent::Gaze { foraging } => {
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦝 GAZE".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "A gaze of {foraging} raccoons prowls the shore; linger quietly near one to shadow the bandit"
                        ),
                    );
                },
                RaccoonEvent::Shadow {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦝 SHADOW +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "You shadowed the {}, +{points} points ({foraging} foraging, {total} shadow(s) this run)",
                            species.name()
                        ),
                    );
                },
                RaccoonEvent::Scatter { count } => {
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "Sprinting scattered {count} raccoon(s) up trees; the prowl stops"
                        ),
                    );
                },
                RaccoonEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "{count} raccoon(s) settle into winter torpor as the frost takes the board"
                        ),
                    );
                },
                RaccoonEvent::Washing { species } => {
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 4,
                        detail: species.churr_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "A {} douses its food at the water's edge",
                            species.name()
                        ),
                    );
                },
                RaccoonEvent::Raid { species, .. } => {
                    self.bonus_food = None;
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 5,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦝 RAID".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "A {} raided the bonus dish and carries it toward water; close in to intercept",
                            species.name()
                        ),
                    );
                },
                RaccoonEvent::Intercepted {
                    species,
                    pos,
                    points,
                } => {
                    self.bonus_food =
                        Some((pos, self.sim_tick));
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 1,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦝 INTERCEPT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "You intercepted the {} and recovered the bonus dish, +{points} points",
                            species.name()
                        ),
                    );
                },
                RaccoonEvent::Dropped { species, pos } => {
                    self.bonus_food =
                        Some((pos, self.sim_tick));
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "The scattered {} dropped the bonus dish",
                            species.name()
                        ),
                    );
                },
                RaccoonEvent::RaidWashed { species } => {
                    self.emit_audio(AudioEvent::Raccoon {
                        moment: 4,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Raccoon,
                        format!(
                            "The {} washed and ate the raided dish",
                            species.name()
                        ),
                    );
                },
                RaccoonEvent::Born { .. }
                | RaccoonEvent::Weaned { .. } => {},
            }
        }
    }
}
