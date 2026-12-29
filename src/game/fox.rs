//! Fox Engine: the meadow finally has a hunter
//! on four feet.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): the herd grazed the flora edge, owls hunted
//! overhead, crickets sang, hedgehogs slept — and fox
//! in no engine at all. The meadow had prey keeping
//! dawn hours and a parliament listening from above,
//! but nothing stalking the edge at dusk, nothing
//! pouncing on what it heard, and no earth dug into
//! the bank.
//!
//! The Fox Engine brings the skulk:
//!
//! * **A whole lifecycle in the earth.** Cubs are
//!   born underground and stay in the earth while the
//!   adults hunt, then emerge to play at the mouth,
//!   disperse as youngsters, and join the skulk as
//!   adults. Five species, from the common red to the
//!   rare silver, each with its own coat and bark —
//!   the fennec's yip and the silver's scream among
//!   them. The brush thickens with adult age into a
//!   winter plume, thins for summer, and thickens
//!   again; the HUD reports the finest brush.
//! * **Dusk-and-night hunting.** Foxes hunt the flora
//!   edge at dusk and through the night, den up
//!   through midday and storm, and hunt warily at
//!   dawn. Frost and snowfall are fine mousing
//!   weather, heatwave and rain keep everyone in, and
//!   sprinting past bolts nearby foxes for the earth.
//!   Three or more hunting together are a skulk.
//! * **Listening, pouncing, caching.** A hunting fox
//!   pricks its ears at every sound. The more deer
//!   are grazing the edge — counted live from the
//!   Deer Engine — the keener the stalk, the more ear
//!   pricks interrupt the hunt, and the oftener a fox
//!   pounces. A caught pounce is buried as a cache
//!   that lingers in the soil; running over a fresh
//!   cache is easy pickings that gives a little
//!   stamina back. The hunter now stalks the herd.
//! * **Shadowing is a verb.** Linger quietly near a
//!   hunting adult while the skulk is out and it lets
//!   you shadow it: points scaled by how many foxes
//!   are hunting, with a bonus when the deer are
//!   grazing thick. Sprint past and the edge empties
//!   instead.
//! * **Visible.** Adults, youngsters, cubs, earth
//!   cubs, and caches paint in terminal, web, and
//!   screenshot; `%` toggles them, and the HUD
//!   segment reports the population by stage, how
//!   many are hunting, the deer grazing, pounces, and
//!   the finest brush.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, front, and the
//! Deer Engine's grazing count: the same edge always
//! hunts the same skulk, in terminal, web,
//! screenshot, and replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most foxes (all stages) alive at once.
pub const FOX_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const FOX_ADULT_CAP: usize = 7;
/// Ticks a newborn cub stays in the earth.
pub const FOX_EARTH_TICKS: u32 = 520;
/// Ticks a cub plays at the earth mouth.
pub const FOX_CUB_TICKS: u32 = 640;
/// Ticks a youngster disperses before adulthood.
pub const FOX_YOUNGSTER_TICKS: u32 = 820;
/// Ticks an adult lives before departing.
pub const FOX_ADULT_TICKS: u32 = 5_200;
/// Ticks between one-cell steps: a hunting trot.
pub const FOX_STEP_TICKS: u64 = 3;
/// Quiet ticks near a hunting adult that complete
/// one shadow kept beside it.
pub const FOX_SHADOW_TICKS: u32 = 95;
/// Fox hunting together that make a skulk.
pub const FOX_SKULK_MIN: u32 = 3;
/// Ticks between skulk announcements.
pub const FOX_SKULK_COOLDOWN: u32 = 900;
/// Ticks a bolted fox stays bolted.
pub const FOX_BOLT_TICKS: u32 = 80;
/// Cache strength that rewards the head.
pub const FOX_CACHE_MIN: u8 = 4;
/// Flora density worth hunting from.
pub const FOX_COVER_DENSITY_MIN: u8 = 3;
/// Strongest habitat / cache a cell holds.
pub const FOX_MAX: u8 = 9;
/// Deer grazing at which the stalk is keenest:
/// every ear is pricked.
pub const FOX_DEER_FULL: i32 = 6;

/// The five species of the skulk, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum FoxSpecies {
    #[default]
    Red,
    Arctic,
    Swift,
    Fennec,
    Silver,
}

impl FoxSpecies {
    pub const ALL: [Self; 5] = [
        Self::Red,
        Self::Arctic,
        Self::Swift,
        Self::Fennec,
        Self::Silver,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Red => "red fox",
            Self::Arctic => "arctic fox",
            Self::Swift => "swift fox",
            Self::Fennec => "fennec",
            Self::Silver => "silver fox",
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Red => (205, 105, 45),
            Self::Arctic => (235, 238, 242),
            Self::Swift => (215, 175, 120),
            Self::Fennec => (232, 205, 160),
            Self::Silver => (70, 68, 78),
        }
    }

    /// Call pitch as a MIDI-ish note: the red
    /// fox roars low, the sika whistles, the
    /// muntjac barks.
    #[must_use]
    pub const fn call_note(self) -> u8 {
        match self {
            Self::Red => 66,
            Self::Arctic => 72,
            Self::Swift => 76,
            Self::Fennec => 84,
            Self::Silver => 88,
        }
    }

    /// Points one shadow kept beside this species
    /// pays before the skulk multiplier.
    #[must_use]
    pub const fn shadow_points(self) -> u32 {
        match self {
            Self::Red => 6,
            Self::Arctic => 9,
            Self::Swift => 11,
            Self::Fennec => 13,
            Self::Silver => 20,
        }
    }

    /// Bonus for witnessing this species join the skulk.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.shadow_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Silver,
            1..=3 => Self::Fennec,
            4..=7 => Self::Swift,
            8..=12 => Self::Arctic,
            _ => Self::Red,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum FoxStage {
    #[default]
    Earth,
    Cub,
    Youngster,
    Adult,
}

impl FoxStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Earth => "cub in the earth",
            Self::Cub => "cub at the earth mouth",
            Self::Youngster => "youngster",
            Self::Adult => "fox",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fox {
    pub pos: Point,
    pub species: FoxSpecies,
    pub stage: FoxStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left bolted.
    pub bolted: u32,
    /// Quiet ticks the head has spent keeping shadow.
    pub shadow: u32,
    /// Ticks until this fox can keep shadow again.
    pub shadow_cooldown: u32,
}

/// Landscape snapshots one fox tick reads.
#[derive(Clone, Copy)]
pub struct FoxFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl FoxFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Graze-and-cover strength of one cell.
///
/// Foxes hunt the flora edge and den in the
/// cover behind it: fairly dense growth beside
/// open ground is home; open water and flame are
/// not, and sodden ground holds no earth.
#[must_use]
pub fn fox_habitat_strength(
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
    u8::try_from(score.clamp(0, i32::from(FOX_MAX)))
        .unwrap_or(FOX_MAX)
}

/// How readily the skulk comes out, permille.
///
/// Dusk and night bring everyone out to hunt,
/// dawn hunting is wary, midday is denning up
/// in the earth, heatwave keeps everyone in,
/// and storm keeps everyone denned.
#[must_use]
pub const fn fox_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Heatwave => 350,
        Front::Bloom => 850,
        Front::Clear | Front::Frost => 1_000,
        Front::LeafFall => 900,
        Front::Fog => 800,
        Front::Rain => 400,
        Front::Gale => 300,
        Front::Storm => 100,
        Front::Snowfall => 950,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 950,
        SunPhase::Dawn => 800,
        SunPhase::Day => 200,
    };
    front_share * phase_share / 1_000
}

/// Stalk permille at a deer-grazing level.
///
/// Deer grazing are counted live from the Deer
/// Engine. A hunting fox pricks its ears at every
/// sound: an empty edge is a dull hunt, an edge
/// full of deer is all ear pricks and pounces.
#[must_use]
pub const fn fox_stalk_permille(deer_grazing: i32) -> u32 {
    let noise = if deer_grazing < 0 {
        0
    } else if deer_grazing > FOX_DEER_FULL {
        FOX_DEER_FULL
    } else {
        deer_grazing
    };
    120 + noise.cast_unsigned() * 146
}

/// The deer grazing the HUD reports, whole
/// grazing deer, never negative.
#[must_use]
pub const fn fox_prey_deer(deer_grazing: i32) -> i32 {
    if deer_grazing < 0 { 0 } else { deer_grazing }
}

/// Brush plume on the finest brush of this
/// species, by adult age.
///
/// The brush thickens through the first part of
/// adult life to the species' plume — the fennec's
/// three, the silver's seven — then thins for a
/// summer spell and thickens again, season after
/// season, for as long as the fox lives.
#[must_use]
pub const fn fox_brush_plume(
    species: FoxSpecies,
    adult_age: u32,
) -> u32 {
    let plume = match species {
        FoxSpecies::Red => 5,
        FoxSpecies::Arctic => 6,
        FoxSpecies::Swift => 4,
        FoxSpecies::Fennec => 3,
        FoxSpecies::Silver => 7,
    };
    let season = adult_age % 2_400;
    if season >= 1_800 && season < 1_950 {
        return 1; // summer: a thin brush
    }
    let grown = if season < 1_800 {
        season
    } else {
        season - 1_950
    };
    let grown = if grown > 900 { 900 } else { grown };
    plume * grown / 900
}

/// Something the fox engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoxEvent {
    /// A cub emerged from the earth to play.
    Emerged { species: FoxSpecies },
    /// A cub dispersed as a youngster.
    Dispersed { species: FoxSpecies },
    /// A youngster joined the skulk as an adult.
    Matured {
        species: FoxSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough foxes hunting to make a skulk.
    Skulk { hunting: u32 },
    /// Quiet shadowing beside a hunting adult.
    Shadow {
        species: FoxSpecies,
        hunting: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting bolted nearby foxes for the earth.
    Bolt { count: u32 },
    /// The skulk denned up.
    Denned { count: u32 },
}

/// The skulk's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus skulk/denning latches, like neighbouring engines"
)]
#[serde(default)]
pub struct FoxEngine {
    /// Fox marks visible (`%` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Hunting strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Cache strength per cell, buried by
    /// caught pounces and fading slowly.
    pub cache: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Fox>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Deer grazing as of the last
    /// tick, from the Deer Engine.
    pub deer_grazing: i32,
    /// Stalk permille at that many deer
    /// grazing.
    pub stalk_permille: u32,
    /// Stage counts as of the last tick.
    pub earth_cubs: u32,
    pub cubs: u32,
    pub youngsters: u32,
    pub adults: u32,
    /// Foxes currently out hunting.
    pub hunting: u32,
    /// Foxes currently bolted.
    pub bolted_count: u32,
    /// Whether shadowing is building beside the head.
    pub shadowing: bool,
    /// Cache strength under the head.
    pub head_cache: u8,
    /// Hunting cells as of the last tick.
    pub habitat_cells: u32,
    /// Cache cells as of the last tick.
    pub cache_cells: u32,
    /// Finest brush in the skulk right now.
    pub max_brush: u32,
    // Run ledger.
    pub ticks: u64,
    pub emerged: u32,
    pub dispersed: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub pounces: u32,
    pub catches: u32,
    pub cached: u32,
    pub ear_pricks: u32,
    pub steps: u32,
    pub skulks: u32,
    pub shadows: u32,
    pub shadow_points: u32,
    pub bolts: u32,
    pub bolted_up: u32,
    pub dennings: u32,
    pub cache_ticks: u32,
    pub peak_adults: u32,
    pub peak_hunting: u32,
    pub peak_population: u32,
    pub toggles: u32,
    skulk_cooldown: u32,
    was_out: bool,
    bolt_cooldown: u32,
    shadow_gate: u32,
}

impl Default for FoxEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            cache: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            deer_grazing: 0,
            stalk_permille: 0,
            earth_cubs: 0,
            cubs: 0,
            youngsters: 0,
            adults: 0,
            hunting: 0,
            bolted_count: 0,
            shadowing: false,
            head_cache: 0,
            habitat_cells: 0,
            cache_cells: 0,
            max_brush: 0,
            ticks: 0,
            emerged: 0,
            dispersed: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            pounces: 0,
            catches: 0,
            cached: 0,
            ear_pricks: 0,
            steps: 0,
            skulks: 0,
            shadows: 0,
            shadow_points: 0,
            bolts: 0,
            bolted_up: 0,
            dennings: 0,
            cache_ticks: 0,
            peak_adults: 0,
            peak_hunting: 0,
            peak_population: 0,
            toggles: 0,
            skulk_cooldown: 0,
            was_out: false,
            bolt_cooldown: 0,
            shadow_gate: 0,
        }
    }
}

/// Deterministic cell hash: same cover,
/// same skulk.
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

impl FoxEngine {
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
        self.cache = vec![0; cells];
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
    pub fn cache_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.cache.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Fox> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                FoxStage::Adult => 3,
                FoxStage::Youngster => 2,
                FoxStage::Cub => 1,
                FoxStage::Earth => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: FoxSpecies,
        stage: FoxStage,
    ) {
        if self.population.len() < FOX_POPULATION_CAP {
            self.population.push(Fox {
                pos,
                species,
                stage,
                ..Fox::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &FoxFields<'_>, idx: usize) -> u8 {
        fox_habitat_strength(
            FoxFields::get(fields.depth, idx),
            FoxFields::get(fields.moisture, idx),
            FoxFields::get(fields.density, idx),
            FoxFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// hunting ground: adults and youngsters on the
    /// flora edge, cubs and earth cubs in the
    /// cover behind it — every stage in progress so
    /// the lifecycle is visible from the first
    /// minute. On a bare board the densest flora
    /// stands in for the hunting ground.
    fn seed_population(&mut self, fields: &FoxFields<'_>) {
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
                        FoxFields::get(fields.moisture, idx)
                            .saturating_add(
                                FoxFields::get(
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
            (FoxStage::Adult, 4usize),
            (FoxStage::Youngster, 2),
            (FoxStage::Cub, 2),
            (FoxStage::Earth, 2),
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
                self.population.push(Fox {
                    pos: point,
                    species: FoxSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Fox::default()
                });
                placed += 1;
            }
        }
    }
}

impl FoxEngine {
    fn lay_cache(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.cache.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(FOX_MAX));
        }
    }

    /// Whether this fox is out of cover right
    /// now: risen from hiding, unbolted, and the
    /// hour kind. Earth cubs lie still.
    fn is_out(&self, fox: &Fox) -> bool {
        fox.stage != FoxStage::Earth
            && fox.bolted == 0
            && self.activity >= 300
    }

    /// Whether this fox is actually hunting:
    /// an adult or youngster, unbolted, out in a
    /// hunting hour.
    const fn is_hunting(&self, fox: &Fox) -> bool {
        matches!(fox.stage, FoxStage::Adult | FoxStage::Youngster)
            && fox.bolted == 0
            && self.activity >= 300
    }

    /// One fox tick: refresh the hunting ground,
    /// age every stage, hunt / pounce / litter,
    /// settle the shadow, fade the caches.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: skulk, lifecycle, shadow"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        deer_grazing: i32,
        fields: &FoxFields<'_>,
    ) -> Vec<FoxEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = fox_activity_permille(phase, front);
        self.deer_grazing = deer_grazing;
        self.stalk_permille =
            fox_stalk_permille(deer_grazing);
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
        self.skulk_cooldown =
            self.skulk_cooldown.saturating_sub(1);
        self.bolt_cooldown =
            self.bolt_cooldown.saturating_sub(1);
        self.shadow_gate = self.shadow_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the skulk: every nearby
        // foxes bolt for the earth.
        let mut bolted_up_now = 0u32;
        if sprinting {
            for fox in &mut self.population {
                if fox.stage != FoxStage::Earth
                    && fox.bolted == 0
                    && manhattan(fox.pos, head) <= 3
                {
                    fox.bolted = FOX_BOLT_TICKS;
                    fox.shadow = 0;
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
                    events.push(FoxEvent::Bolt {
                        count: bolted_up_now,
                    });
                }
            }
        }

        // Lifecycle and hunting behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == FoxStage::Adult)
            .count();
        let mut newborns: Vec<Fox> = Vec::new();
        for i in 0..self.population.len() {
            let mut fox = self.population[i];
            fox.age = fox.age.saturating_add(1);
            fox.bolted = fox.bolted.saturating_sub(1);
            fox.shadow_cooldown =
                fox.shadow_cooldown.saturating_sub(1);
            let idx = self.index(fox.pos).unwrap_or(0);
            let depth = FoxFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                fox.pos.x,
                fox.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match fox.stage {
                FoxStage::Earth => {
                    if fox.age >= FOX_EARTH_TICKS {
                        fox.stage = FoxStage::Cub;
                        fox.age = 0;
                        self.emerged =
                            self.emerged.saturating_add(1);
                        events.push(FoxEvent::Emerged {
                            species: fox.species,
                        });
                    }
                },
                FoxStage::Cub => {
                    if fox.age >= FOX_CUB_TICKS {
                        fox.stage = FoxStage::Youngster;
                        fox.age = 0;
                        self.dispersed =
                            self.dispersed.saturating_add(1);
                        events.push(FoxEvent::Dispersed {
                            species: fox.species,
                        });
                    }
                },
                FoxStage::Youngster => {
                    if fox.age >= FOX_YOUNGSTER_TICKS
                        && adults_now < FOX_ADULT_CAP
                    {
                        fox.stage = FoxStage::Adult;
                        fox.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(fox.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            fox.species.mature_points()
                        } else {
                            0
                        };
                        events.push(FoxEvent::Matured {
                            species: fox.species,
                            witnessed,
                            points,
                        });
                    }
                },
                FoxStage::Adult => {},
            }
            // Out of cover: one slow step every few
            // ticks toward better cover. Hunting
            // foxes listen as they go.
            // Cubs are slower still.
            if self.is_out(&fox) {
                let step_every = if fox.stage
                    == FoxStage::Cub
                {
                    FOX_STEP_TICKS + 3
                } else {
                    FOX_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = fox.pos;
                    fox.pos =
                        self.step_toward(fox.pos, fields, roll);
                    if fox.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(fox.pos).unwrap_or(0);
                    if self.is_hunting(&fox)
                        && FoxFields::get(fields.density, here)
                            >= FOX_COVER_DENSITY_MIN
                        && roll % 1_000
                            < u64::from(self.stalk_permille) / 10
                    {
                        self.ear_pricks =
                            self.ear_pricks.saturating_add(1);
                    }
                }
                // Listening pays: a hunting adult
                // pounces on what it hears, oftener
                // the keener the stalk, and buries
                // a caught pounce as a cache.
                if fox.stage == FoxStage::Adult
                    && self.is_hunting(&fox)
                    && roll % 1_000
                        < u64::from(self.stalk_permille) / 60
                {
                    self.pounces =
                        self.pounces.saturating_add(1);
                    if (roll >> 20).is_multiple_of(2) {
                        self.catches =
                            self.catches.saturating_add(1);
                        self.cached =
                            self.cached.saturating_add(1);
                        self.lay_cache(fox.pos, 9);
                    }
                }
                // Litter into the earth: a new cub.
                if fox.stage == FoxStage::Adult
                    && depth == 0
                    && FoxFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_800)
                    && self.population.len() + newborns.len()
                        < FOX_POPULATION_CAP
                {
                    newborns.push(Fox {
                        pos: fox.pos,
                        species: fox.species,
                        stage: FoxStage::Earth,
                        ..Fox::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = fox;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the skulk.
        self.population.retain(|s| {
            s.stage != FoxStage::Adult
                || s.age < FOX_ADULT_TICKS
        });

        // Counts, skulk, denning.
        self.earth_cubs = 0;
        self.cubs = 0;
        self.youngsters = 0;
        self.adults = 0;
        self.hunting = 0;
        self.bolted_count = 0;
        self.max_brush = 0;
        for fox in &self.population {
            match fox.stage {
                FoxStage::Earth => self.earth_cubs += 1,
                FoxStage::Cub => self.cubs += 1,
                FoxStage::Youngster => self.youngsters += 1,
                FoxStage::Adult => self.adults += 1,
            }
            if fox.stage == FoxStage::Adult {
                self.max_brush = self.max_brush.max(
                    fox_brush_plume(fox.species, fox.age),
                );
            }
            if fox.stage != FoxStage::Earth {
                if self.is_hunting(fox) {
                    self.hunting += 1;
                }
                if fox.bolted > 0 || self.activity < 150 {
                    self.bolted_count += 1;
                }
            }
        }
        if self.hunting >= FOX_SKULK_MIN
            && self.skulk_cooldown == 0
        {
            self.skulks =
                self.skulks.saturating_add(1);
            self.skulk_cooldown =
                FOX_SKULK_COOLDOWN;
            events.push(FoxEvent::Skulk {
                hunting: self.hunting,
            });
        }
        if self.activity < 150
            && self.was_out
            && self.adults > 0
        {
            self.dennings = self.dennings.saturating_add(1);
            events.push(FoxEvent::Denned {
                count: self.adults,
            });
        }
        self.was_out = out && self.hunting > 0;

        // Shadowing: quiet company beside a
        // hunting adult completes it.
        self.shadowing = false;
        if !sprinting && self.hunting > 0 && self.shadow_gate == 0 {
            let hunting = self.hunting;
            // Herd bonus: a full hunting hour
            // with deer grazing thick on the edge.
            let herd_bonus = u32::from(
                self.activity >= 850
                    && self.deer_grazing >= 3,
            ) * 4;
            for fox in &mut self.population {
                if fox.stage != FoxStage::Adult
                    || fox.bolted > 0
                {
                    continue;
                }
                if fox.shadow_cooldown == 0
                    && manhattan(fox.pos, head) <= 3
                {
                    fox.shadow = fox.shadow.saturating_add(1);
                    self.shadowing = true;
                    if fox.shadow >= FOX_SHADOW_TICKS {
                        fox.shadow = 0;
                        fox.shadow_cooldown = 1_200;
                        // One shadow at a time: the
                        // skulk rests before the next.
                        self.shadow_gate = 1_200;
                        let points = fox.species.shadow_points()
                            + hunting.min(5).saturating_sub(1) * 2
                            + herd_bonus;
                        self.shadows =
                            self.shadows.saturating_add(1);
                        self.shadow_points = self
                            .shadow_points
                            .saturating_add(points);
                        events.push(FoxEvent::Shadow {
                            species: fox.species,
                            hunting,
                            points,
                            total: self.shadows,
                        });
                    }
                } else if fox.shadow > 0
                    && self.ticks.is_multiple_of(4)
                {
                    fox.shadow = fox.shadow.saturating_sub(1);
                }
            }
        }

        // Caches linger long after the skulk has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(12) {
            for cell in &mut self.cache {
                *cell = cell.saturating_sub(1);
            }
        }
        self.cache_cells = 0;
        for &cell in &self.cache {
            if cell >= 3 {
                self.cache_cells =
                    self.cache_cells.saturating_add(1);
            }
        }
        self.head_cache = self.cache_at(head);
        if self.head_cache >= FOX_CACHE_MIN {
            self.cache_ticks =
                self.cache_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_hunting = self.peak_hunting.max(self.hunting);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward better cover and
    /// cover, hash-jittered so the skulk does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &FoxFields<'_>,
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
            if FoxFields::get(fields.flame, idx) > 0
                || FoxFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(FoxFields::get(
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
            return "in the earth";
        }
        if self.activity < 150 {
            return "denned up";
        }
        if self.hunting >= FOX_SKULK_MIN {
            return "skulk";
        }
        if self.shadowing {
            return "being shadowed";
        }
        if self.hunting > 0 {
            return "hunting";
        }
        if self.bolted_count > 0 {
            return "bolted";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: adult over youngster
    /// over cub over earth cub over cache.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                FoxStage::Adult => 'F',
                FoxStage::Youngster => 'f',
                FoxStage::Cub => 'o',
                FoxStage::Earth => '○',
            });
        }
        if self.cache_at(point) >= FOX_CACHE_MIN {
            return Some('◦');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                FoxStage::Adult => s.species.color(),
                FoxStage::Youngster => (205, 140, 90),
                FoxStage::Cub => (225, 175, 130),
                FoxStage::Earth => (240, 220, 190),
            });
        }
        if self.cache_at(point) >= FOX_CACHE_MIN {
            return Some((215, 190, 150));
        }
        None
    }

    /// Web/screenshot wash: coat over an adult,
    /// cache-tan where a catch is buried.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                FoxStage::Adult => (s.species.color(), 0.4),
                FoxStage::Youngster => ((185, 140, 95), 0.28),
                FoxStage::Cub => ((215, 180, 135), 0.22),
                FoxStage::Earth => ((235, 215, 180), 0.2),
            });
        }
        let cache = self.cache_at(point);
        if cache >= 3 {
            return Some((
                (215, 190, 150),
                f32::from(cache).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦊 {} · {} adult · {} hunting · {} bolted · {} youngster · {} cub · {} earth · deer grazing {} · pounces {} · brush {} [%]",
            self.display_state(),
            self.adults,
            self.hunting,
            self.bolted_count,
            self.youngsters,
            self.cubs,
            self.earth_cubs,
            fox_prey_deer(self.deer_grazing),
            self.pounces,
            self.max_brush,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.skulks >= 1 && self.shadows >= 3 {
            "Skulk Keeper"
        } else if self.shadows >= 1 || self.peak_hunting >= 8 {
            "Fox Friend"
        } else if self.skulks >= 1 || self.matured >= 2 {
            "Dusk Watcher"
        } else if self.matured >= 1 || self.emerged >= 1 {
            "Cub Spotter"
        } else {
            "Midday Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦊 Fox: {} matured ({} witnessed), {} cub(s) emerged, {} dispersed, {} litter(s), {} ear prick(s), {} pounce(s) ({} caught, {} cached), {} step(s), {} skulk(s), {} shadowed +{} pts, {} bolt(s) ({} bolted), {} denning(s), {} cache tick(s), peak {} adult / {} hunting, deer grazing {}, finest brush {} — {}",
            self.matured,
            self.witnessed,
            self.emerged,
            self.dispersed,
            self.litters,
            self.ear_pricks,
            self.pounces,
            self.catches,
            self.cached,
            self.steps,
            self.skulks,
            self.shadows,
            self.shadow_points,
            self.bolts,
            self.bolted_up,
            self.dennings,
            self.cache_ticks,
            self.peak_adults,
            self.peak_hunting,
            fox_prey_deer(self.deer_grazing),
            self.max_brush,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the fox
    /// fields if they are stale.
    pub fn ensure_fox(&mut self) {
        self.ensure_deer();
        self.fox.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the fox marks (`%`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_fox_view(&mut self) -> bool {
        self.ensure_fox();
        let view = self.fox.toggle_view();
        self.emit_audio(AudioEvent::Fox {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Fox,
            if view {
                format!(
                    "Fox view on: {}, {} adult(s) ({} hunting, {} bolted), {} youngster(s), {} cub(s), {} in the earth; linger quietly near a hunting fox to shadow it, sprinting bolts the skulk",
                    self.fox.display_state(),
                    self.fox.adults,
                    self.fox.hunting,
                    self.fox.bolted_count,
                    self.fox.youngsters,
                    self.fox.cubs,
                    self.fox.earth_cubs,
                )
            } else {
                "Fox view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Fox: skulk marks {} (% toggles; cubs wait in the earth, foxes hunt at dusk and night, quiet shadowing is allowed).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Fox tick (see `fox.rs`): the lifecycle
    /// and skulk over the final flora and water,
    /// stalking by the Deer Engine's grazing count.
    /// Runs after deer, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every fox event narrated"
    )]
    pub fn update_fox(&mut self) {
        if self.state != GameState::Playing
            || !FoxEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_fox();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = FoxFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.fox.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            i32::try_from(self.deer.grazing).unwrap_or(0),
            &fields,
        );
        // A fresh cache under the head is easy
        // pickings.
        if self.fox.head_cache >= FOX_CACHE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                FoxEvent::Matured {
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
                            format!("🦊 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Fox {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fox,
                        if witnessed {
                            format!(
                                "A {} joined the skulk beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} joined the skulk somewhere in the cover",
                                species.name()
                            )
                        },
                    );
                },
                FoxEvent::Skulk { hunting } => {
                    self.emit_audio(AudioEvent::Fox {
                        moment: 0,
                        detail: u8::try_from(hunting.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦊 SKULK".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fox,
                        format!(
                            "A skulk of {hunting} foxes hunts the flora edge; linger quietly near one to shadow it"
                        ),
                    );
                },
                FoxEvent::Shadow {
                    species,
                    hunting,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Fox {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦊 SHADOW +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fox,
                        format!(
                            "The {} let you shadow it, +{points} points ({hunting} hunting, {total} shadowed this run)",
                            species.name()
                        ),
                    );
                },
                FoxEvent::Bolt { count } => {
                    self.emit_audio(AudioEvent::Fox {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fox,
                        format!(
                            "Sprinting bolted {count} fox(es) for the earth, brushes streaming"
                        ),
                    );
                },
                FoxEvent::Denned { count } => {
                    self.emit_audio(AudioEvent::Fox {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fox,
                        format!(
                            "{count} fox(es) den up as the hour turns"
                        ),
                    );
                },
                FoxEvent::Emerged { .. }
                | FoxEvent::Dispersed { .. } => {},
            }
        }
    }
}
