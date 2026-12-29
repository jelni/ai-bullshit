//! Deer Engine: the meadow finally has a herd.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): flora covered 63% of the board, butterflies
//! nectaring, hedgehogs asleep, crickets quiet, owls
//! roosting and startled by day — and deer in no
//! engine at all, only a `fawn=0` counter in the hunt
//! ledger. The meadow had singers, hunters, and a
//! light show, but nothing grazing it, nothing
//! bedding down at midday, and no herd at dawn.
//!
//! The Deer Engine brings the herd:
//!
//! * **A whole lifecycle in the cover.** Fawns are
//!   born hidden in the grass and lie still while
//!   the herd grazes away, then rise to follow at
//!   heel as fawns, grow into yearlings, and join
//!   the herd as adults. Five species, from the
//!   common roe to the rare red deer, each with its
//!   own coat and call — the muntjac's bark and the
//!   red deer's roar among them. Antlers grow with
//!   adult age, are shed, and grow again; the HUD
//!   reports the finest rack in the herd.
//! * **Crepuscular grazing.** The herd grazes at
//!   dawn and dusk along the flora edge, beds down
//!   in cover through midday and storm, and grazes
//!   warily by night; four or more grazing together
//!   are a herd. Frost still grazes, heatwave sends
//!   everyone to shade, and sprinting past startles
//!   nearby deer into a bound, white tails up.
//!   Grazing lays hoofprint game trails that linger
//!   after the herd passes; running a fresh trail
//!   is calm, easy going that gives a little stamina
//!   back.
//! * **Listening for owls.** A grazing deer lifts
//!   its head at every sound. The more owls are
//!   hunting overhead — counted live from the Owl
//!   Engine — the keener the herd's alertness and
//!   the more head-ups interrupt the grazing. The
//!   prey now listens to the predator.
//! * **Keeping company is a verb.** Linger quietly
//!   near a grazing adult while the herd is out and
//!   it accepts your company: points scaled by how
//!   many deer are grazing, with a bonus for a
//!   quiet dawn or dusk with no owls overhead.
//!   Sprint past and the cover empties instead.
//! * **Visible.** Adults, yearlings, fawns, hidden
//!   fawns, and game trails paint in terminal, web,
//!   and screenshot; `^` toggles them, and the HUD
//!   segment reports the population by stage, how
//!   many are grazing, the owls overhead, and the
//!   finest antlers.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, front, and the
//! Owl Engine's hunting count: the same cover always
//! grazes the same herd, in terminal, web,
//! screenshot, and replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most deer (all stages) alive at once.
pub const DEER_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const DEER_ADULT_CAP: usize = 9;
/// Ticks a newborn fawn lies hidden in the grass.
pub const DEER_HIDDEN_TICKS: u32 = 500;
/// Ticks a fawn follows at heel before it is a yearling.
pub const DEER_FAWN_TICKS: u32 = 700;
/// Ticks a yearling grows before it joins the herd as an adult.
pub const DEER_YEARLING_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const DEER_ADULT_TICKS: u32 = 5_200;
/// Ticks between one-cell steps: a slow graze.
pub const DEER_STEP_TICKS: u64 = 4;
/// Quiet ticks near a grazing adult that complete
/// one company kept beside it.
pub const DEER_COMPANY_TICKS: u32 = 100;
/// Deer grazing together that make a herd.
pub const DEER_HERD_MIN: u32 = 4;
/// Ticks between herd announcements.
pub const DEER_HERD_COOLDOWN: u32 = 900;
/// Ticks a startled deer stays startled.
pub const DEER_STARTLE_TICKS: u32 = 90;
/// Trail strength that rewards the head.
pub const DEER_TRAIL_MIN: u8 = 4;
/// Flora density worth grazing from.
pub const DEER_BROWSE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / trail a cell holds.
pub const DEER_MAX: u8 = 9;
/// Owls hunting overhead at which alertness is full:
/// every head is up.
pub const DEER_OWLS_FULL: i32 = 5;

/// The five species of the herd, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DeerSpecies {
    #[default]
    Roe,
    Muntjac,
    Fallow,
    Sika,
    Red,
}

impl DeerSpecies {
    pub const ALL: [Self; 5] = [
        Self::Roe,
        Self::Muntjac,
        Self::Fallow,
        Self::Sika,
        Self::Red,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Roe => "roe deer",
            Self::Muntjac => "muntjac",
            Self::Fallow => "fallow deer",
            Self::Sika => "sika deer",
            Self::Red => "red deer",
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Roe => (165, 115, 75),
            Self::Muntjac => (145, 95, 60),
            Self::Fallow => (200, 165, 115),
            Self::Sika => (150, 105, 75),
            Self::Red => (170, 95, 55),
        }
    }

    /// Call pitch as a MIDI-ish note: the red
    /// deer roars low, the sika whistles, the
    /// muntjac barks.
    #[must_use]
    pub const fn call_note(self) -> u8 {
        match self {
            Self::Roe => 58,
            Self::Muntjac => 62,
            Self::Fallow => 45,
            Self::Sika => 66,
            Self::Red => 38,
        }
    }

    /// Points one company kept beside this species
    /// pays before the herd multiplier.
    #[must_use]
    pub const fn company_points(self) -> u32 {
        match self {
            Self::Roe => 6,
            Self::Muntjac => 8,
            Self::Fallow => 10,
            Self::Sika => 12,
            Self::Red => 18,
        }
    }

    /// Bonus for witnessing this species join the herd.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.company_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Red,
            1..=3 => Self::Sika,
            4..=7 => Self::Fallow,
            8..=12 => Self::Muntjac,
            _ => Self::Roe,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum DeerStage {
    #[default]
    Hidden,
    Fawn,
    Yearling,
    Adult,
}

impl DeerStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hidden => "hidden fawn",
            Self::Fawn => "fawn at heel",
            Self::Yearling => "yearling",
            Self::Adult => "deer",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Deer {
    pub pos: Point,
    pub species: DeerSpecies,
    pub stage: DeerStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left startled.
    pub startled: u32,
    /// Quiet ticks the head has spent keeping company.
    pub company: u32,
    /// Ticks until this deer can keep company again.
    pub company_cooldown: u32,
}

/// Landscape snapshots one deer tick reads.
#[derive(Clone, Copy)]
pub struct DeerFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl DeerFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Graze-and-cover strength of one cell.
///
/// Deer graze the flora edge and bed down in the
/// cover behind it: fairly dense growth beside
/// open ground is home; open water and flame are
/// not, and sodden ground holds no bedding.
#[must_use]
pub fn deer_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge = 9 - (i32::from(density) - 6).abs() * 2;
    let score = edge + (9 - i32::from(moisture)) / 4
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(DEER_MAX)))
        .unwrap_or(DEER_MAX)
}

/// How readily the herd comes out, permille.
///
/// Dawn and dusk bring everyone out to graze,
/// night grazing is wary, midday is bedding down
/// in cover, heatwave sends the herd to shade,
/// and storm keeps everyone bedded.
#[must_use]
pub const fn deer_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Heatwave => 300,
        Front::Bloom => 950,
        Front::Clear => 1_000,
        Front::LeafFall => 900,
        Front::Fog => 850,
        Front::Rain => 450,
        Front::Gale => 350,
        Front::Storm => 150,
        Front::Snowfall => 500,
        Front::Frost => 700,
    };
    let phase_share = match phase {
        SunPhase::Night => 550,
        SunPhase::Dusk => 950,
        SunPhase::Dawn => 1_000,
        SunPhase::Day => 250,
    };
    front_share * phase_share / 1_000
}

/// Alertness permille at an owls-overhead level.
///
/// Owls hunting are counted live from the Owl
/// Engine. A grazing deer lifts its head at every
/// sound: a quiet sky is easy grazing, a sky full
/// of hunters is all head-ups.
#[must_use]
pub const fn deer_alert_permille(owls_hunting: i32) -> u32 {
    let noise = if owls_hunting < 0 {
        0
    } else if owls_hunting > DEER_OWLS_FULL {
        DEER_OWLS_FULL
    } else {
        owls_hunting
    };
    150 + noise.cast_unsigned() * 170
}

/// The owls overhead the HUD reports, whole
/// hunting owls, never negative.
#[must_use]
pub const fn deer_owls_overhead(owls_hunting: i32) -> i32 {
    if owls_hunting < 0 { 0 } else { owls_hunting }
}

/// Antler points on the finest rack of this
/// species, by adult age.
///
/// Antlers grow through the first part of adult
/// life to the species' rack — the roe's three
/// points, the red deer's seven — then are shed
/// for a bare spell and grow again, season after
/// season, for as long as the deer lives.
#[must_use]
pub const fn deer_antler_points(
    species: DeerSpecies,
    adult_age: u32,
) -> u32 {
    let rack = match species {
        DeerSpecies::Roe => 3,
        DeerSpecies::Muntjac => 1,
        DeerSpecies::Fallow => 5,
        DeerSpecies::Sika => 4,
        DeerSpecies::Red => 7,
    };
    let season = adult_age % 2_400;
    if season >= 1_800 && season < 1_950 {
        return 0; // shed: bare pedicles
    }
    let grown = if season < 1_800 {
        season
    } else {
        season - 1_950
    };
    let grown = if grown > 900 { 900 } else { grown };
    rack * grown / 900
}

/// Something the deer engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeerEvent {
    /// A hidden fawn rose to follow at heel.
    Born { species: DeerSpecies },
    /// A fawn grew into a yearling.
    AtHeel { species: DeerSpecies },
    /// A yearling joined the herd as an adult.
    Matured {
        species: DeerSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough deer grazing to make a herd.
    Herd { grazing: u32 },
    /// Quiet company kept beside a grazing adult.
    Company {
        species: DeerSpecies,
        grazing: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting startled nearby deer into a bound.
    Startle { count: u32 },
    /// The herd bedded down in cover.
    Bedded { count: u32 },
}

/// The herd's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus herd/bedding latches, like neighbouring engines"
)]
#[serde(default)]
pub struct DeerEngine {
    /// Deer marks visible (`^` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Grazing strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Trail strength per cell, laid by
    /// grazing deer and fading very slowly.
    pub trail: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Deer>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Owls hunting overhead as of the last
    /// tick, from the Owl Engine.
    pub owls_hunting: i32,
    /// Alertness permille at that many owls
    /// overhead.
    pub alert_permille: u32,
    /// Stage counts as of the last tick.
    pub hidden_fawns: u32,
    pub fawns: u32,
    pub yearlings: u32,
    pub adults: u32,
    /// Deer currently out grazing.
    pub grazing: u32,
    /// Deer currently startled.
    pub startled_count: u32,
    /// Whether company is building beside the head.
    pub keeping_company: bool,
    /// Trail strength under the head.
    pub head_trail: u8,
    /// Grazing cells as of the last tick.
    pub habitat_cells: u32,
    /// Trail cells as of the last tick.
    pub trail_cells: u32,
    /// Finest antler rack in the herd right now.
    pub max_antlers: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub at_heel: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub calvings: u32,
    pub head_ups: u32,
    pub steps: u32,
    pub herds: u32,
    pub companies: u32,
    pub company_points: u32,
    pub startles: u32,
    pub startled_up: u32,
    pub beddings: u32,
    pub trail_ticks: u32,
    pub peak_adults: u32,
    pub peak_grazing: u32,
    pub peak_population: u32,
    pub toggles: u32,
    herd_cooldown: u32,
    was_out: bool,
    startle_cooldown: u32,
    company_gate: u32,
}

impl Default for DeerEngine {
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
            owls_hunting: 0,
            alert_permille: 0,
            hidden_fawns: 0,
            fawns: 0,
            yearlings: 0,
            adults: 0,
            grazing: 0,
            startled_count: 0,
            keeping_company: false,
            head_trail: 0,
            habitat_cells: 0,
            trail_cells: 0,
            max_antlers: 0,
            ticks: 0,
            born: 0,
            at_heel: 0,
            matured: 0,
            witnessed: 0,
            calvings: 0,
            head_ups: 0,
            steps: 0,
            herds: 0,
            companies: 0,
            company_points: 0,
            startles: 0,
            startled_up: 0,
            beddings: 0,
            trail_ticks: 0,
            peak_adults: 0,
            peak_grazing: 0,
            peak_population: 0,
            toggles: 0,
            herd_cooldown: 0,
            was_out: false,
            startle_cooldown: 0,
            company_gate: 0,
        }
    }
}

/// Deterministic cell hash: same cover,
/// same herd.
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

impl DeerEngine {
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
    pub fn at(&self, point: Point) -> Option<Deer> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                DeerStage::Adult => 3,
                DeerStage::Yearling => 2,
                DeerStage::Fawn => 1,
                DeerStage::Hidden => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: DeerSpecies,
        stage: DeerStage,
    ) {
        if self.population.len() < DEER_POPULATION_CAP {
            self.population.push(Deer {
                pos,
                species,
                stage,
                ..Deer::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &DeerFields<'_>, idx: usize) -> u8 {
        deer_habitat_strength(
            DeerFields::get(fields.depth, idx),
            DeerFields::get(fields.moisture, idx),
            DeerFields::get(fields.density, idx),
            DeerFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// grazing ground: adults and yearlings on the
    /// flora edge, fawns and hidden fawns in the
    /// cover behind it — every stage in progress so
    /// the lifecycle is visible from the first
    /// minute. On a bare board the densest flora
    /// stands in for the grazing ground.
    fn seed_population(&mut self, fields: &DeerFields<'_>) {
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
                        DeerFields::get(fields.moisture, idx)
                            .saturating_add(
                                DeerFields::get(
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
            (DeerStage::Adult, 5usize),
            (DeerStage::Yearling, 2),
            (DeerStage::Fawn, 2),
            (DeerStage::Hidden, 2),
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
                self.population.push(Deer {
                    pos: point,
                    species: DeerSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Deer::default()
                });
                placed += 1;
            }
        }
    }
}

impl DeerEngine {
    fn lay_trail(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.trail.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(DEER_MAX));
        }
    }

    /// Whether this deer is out of cover right
    /// now: risen from hiding, unstartled, and the
    /// hour kind. Hidden fawns lie still.
    fn is_out(&self, deer: &Deer) -> bool {
        deer.stage != DeerStage::Hidden
            && deer.startled == 0
            && self.activity >= 300
    }

    /// Whether this deer is actually grazing:
    /// an adult or yearling, unstartled, out in a
    /// grazing hour.
    const fn is_grazing(&self, deer: &Deer) -> bool {
        matches!(deer.stage, DeerStage::Adult | DeerStage::Yearling)
            && deer.startled == 0
            && self.activity >= 300
    }

    /// One deer tick: refresh the grazing ground,
    /// age every stage, graze / lay trails / calve,
    /// settle the company, fade the trails.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: herd, lifecycle, company"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        owls_hunting: i32,
        fields: &DeerFields<'_>,
    ) -> Vec<DeerEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = deer_activity_permille(phase, front);
        self.owls_hunting = owls_hunting;
        self.alert_permille =
            deer_alert_permille(owls_hunting);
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
        self.herd_cooldown =
            self.herd_cooldown.saturating_sub(1);
        self.startle_cooldown =
            self.startle_cooldown.saturating_sub(1);
        self.company_gate = self.company_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the herd: every nearby
        // deer startles into a bound.
        let mut startled_up_now = 0u32;
        if sprinting {
            for deer in &mut self.population {
                if deer.stage != DeerStage::Hidden
                    && deer.startled == 0
                    && manhattan(deer.pos, head) <= 3
                {
                    deer.startled = DEER_STARTLE_TICKS;
                    deer.company = 0;
                    startled_up_now =
                        startled_up_now.saturating_add(1);
                }
            }
            if startled_up_now > 0 {
                self.startled_up =
                    self.startled_up.saturating_add(startled_up_now);
                if self.startle_cooldown == 0 {
                    self.startles =
                        self.startles.saturating_add(1);
                    self.startle_cooldown = 240;
                    events.push(DeerEvent::Startle {
                        count: startled_up_now,
                    });
                }
            }
        }

        // Lifecycle and grazing behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == DeerStage::Adult)
            .count();
        let mut newborns: Vec<Deer> = Vec::new();
        for i in 0..self.population.len() {
            let mut deer = self.population[i];
            deer.age = deer.age.saturating_add(1);
            deer.startled = deer.startled.saturating_sub(1);
            deer.company_cooldown =
                deer.company_cooldown.saturating_sub(1);
            let idx = self.index(deer.pos).unwrap_or(0);
            let depth = DeerFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                deer.pos.x,
                deer.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match deer.stage {
                DeerStage::Hidden => {
                    if deer.age >= DEER_HIDDEN_TICKS {
                        deer.stage = DeerStage::Fawn;
                        deer.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(DeerEvent::Born {
                            species: deer.species,
                        });
                    }
                },
                DeerStage::Fawn => {
                    if deer.age >= DEER_FAWN_TICKS {
                        deer.stage = DeerStage::Yearling;
                        deer.age = 0;
                        self.at_heel =
                            self.at_heel.saturating_add(1);
                        events.push(DeerEvent::AtHeel {
                            species: deer.species,
                        });
                    }
                },
                DeerStage::Yearling => {
                    if deer.age >= DEER_YEARLING_TICKS
                        && adults_now < DEER_ADULT_CAP
                    {
                        deer.stage = DeerStage::Adult;
                        deer.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(deer.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            deer.species.mature_points()
                        } else {
                            0
                        };
                        events.push(DeerEvent::Matured {
                            species: deer.species,
                            witnessed,
                            points,
                        });
                    }
                },
                DeerStage::Adult => {},
            }
            // Out of cover: one slow step every few
            // ticks toward better browse. Grazing
            // deer lay a game trail behind them.
            // Fawns are slower still.
            if self.is_out(&deer) {
                let step_every = if deer.stage
                    == DeerStage::Fawn
                {
                    DEER_STEP_TICKS + 3
                } else {
                    DEER_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = deer.pos;
                    deer.pos =
                        self.step_toward(deer.pos, fields, roll);
                    if deer.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(deer.pos).unwrap_or(0);
                    if self.is_grazing(&deer)
                        && DeerFields::get(fields.density, here)
                            >= DEER_BROWSE_DENSITY_MIN
                        && roll % 1_000
                            < u64::from(self.alert_permille) / 4
                    {
                        self.head_ups =
                            self.head_ups.saturating_add(1);
                    }
                }
                if self.is_grazing(&deer) {
                    self.lay_trail(deer.pos, 9);
                }
                // Calve into the cover: a hidden fawn.
                if deer.stage == DeerStage::Adult
                    && depth == 0
                    && DeerFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_600)
                    && self.population.len() + newborns.len()
                        < DEER_POPULATION_CAP
                {
                    newborns.push(Deer {
                        pos: deer.pos,
                        species: deer.species,
                        stage: DeerStage::Hidden,
                        ..Deer::default()
                    });
                    self.calvings =
                        self.calvings.saturating_add(1);
                }
            }
            self.population[i] = deer;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the herd.
        self.population.retain(|s| {
            s.stage != DeerStage::Adult
                || s.age < DEER_ADULT_TICKS
        });

        // Counts, herd, bedding.
        self.hidden_fawns = 0;
        self.fawns = 0;
        self.yearlings = 0;
        self.adults = 0;
        self.grazing = 0;
        self.startled_count = 0;
        self.max_antlers = 0;
        for deer in &self.population {
            match deer.stage {
                DeerStage::Hidden => self.hidden_fawns += 1,
                DeerStage::Fawn => self.fawns += 1,
                DeerStage::Yearling => self.yearlings += 1,
                DeerStage::Adult => self.adults += 1,
            }
            if deer.stage == DeerStage::Adult {
                self.max_antlers = self.max_antlers.max(
                    deer_antler_points(deer.species, deer.age),
                );
            }
            if deer.stage != DeerStage::Hidden {
                if self.is_grazing(deer) {
                    self.grazing += 1;
                }
                if deer.startled > 0 || self.activity < 150 {
                    self.startled_count += 1;
                }
            }
        }
        if self.grazing >= DEER_HERD_MIN
            && self.herd_cooldown == 0
        {
            self.herds =
                self.herds.saturating_add(1);
            self.herd_cooldown =
                DEER_HERD_COOLDOWN;
            events.push(DeerEvent::Herd {
                grazing: self.grazing,
            });
        }
        if self.activity < 150
            && self.was_out
            && self.adults > 0
        {
            self.beddings = self.beddings.saturating_add(1);
            events.push(DeerEvent::Bedded {
                count: self.adults,
            });
        }
        self.was_out = out && self.grazing > 0;

        // Keeping company: quiet company beside a
        // grazing adult completes it.
        self.keeping_company = false;
        if !sprinting && self.grazing > 0 && self.company_gate == 0 {
            let grazing = self.grazing;
            // Quiet dawn/dusk bonus: a full grazing
            // hour with no owls overhead.
            let dusk_bonus = u32::from(
                self.activity >= 850
                    && self.owls_hunting <= 0,
            ) * 4;
            for deer in &mut self.population {
                if deer.stage != DeerStage::Adult
                    || deer.startled > 0
                {
                    continue;
                }
                if deer.company_cooldown == 0
                    && manhattan(deer.pos, head) <= 3
                {
                    deer.company = deer.company.saturating_add(1);
                    self.keeping_company = true;
                    if deer.company >= DEER_COMPANY_TICKS {
                        deer.company = 0;
                        deer.company_cooldown = 1_200;
                        // One company at a time: the
                        // herd rests before the next.
                        self.company_gate = 1_200;
                        let points = deer.species.company_points()
                            + grazing.min(6).saturating_sub(1) * 2
                            + dusk_bonus;
                        self.companies =
                            self.companies.saturating_add(1);
                        self.company_points = self
                            .company_points
                            .saturating_add(points);
                        events.push(DeerEvent::Company {
                            species: deer.species,
                            grazing,
                            points,
                            total: self.companies,
                        });
                    }
                } else if deer.company > 0
                    && self.ticks.is_multiple_of(4)
                {
                    deer.company = deer.company.saturating_sub(1);
                }
            }
        }

        // Trails linger long after the herd has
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
        if self.head_trail >= DEER_TRAIL_MIN {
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

    /// One greedy step toward better browse and
    /// cover, hash-jittered so the herd does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &DeerFields<'_>,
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
            if DeerFields::get(fields.flame, idx) > 0
                || DeerFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(DeerFields::get(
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
            return "bedded";
        }
        if self.activity < 150 {
            return "bedded down";
        }
        if self.grazing >= DEER_HERD_MIN {
            return "herd";
        }
        if self.keeping_company {
            return "keeping company";
        }
        if self.grazing > 0 {
            return "grazing";
        }
        if self.startled_count > 0 {
            return "startled";
        }
        "waiting for dawn"
    }

    /// Board glyph at a cell: adult over yearling
    /// over fawn over hidden fawn over trail.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                DeerStage::Adult => 'Ψ',
                DeerStage::Yearling => 'Y',
                DeerStage::Fawn => 'v',
                DeerStage::Hidden => '·',
            });
        }
        if self.trail_at(point) >= DEER_TRAIL_MIN {
            return Some('∴');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                DeerStage::Adult => s.species.color(),
                DeerStage::Yearling => (185, 140, 95),
                DeerStage::Fawn => (215, 180, 135),
                DeerStage::Hidden => (235, 215, 180),
            });
        }
        if self.trail_at(point) >= DEER_TRAIL_MIN {
            return Some((205, 185, 150));
        }
        None
    }

    /// Web/screenshot wash: coat over an adult,
    /// trail-tan where the herd has grazed.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                DeerStage::Adult => (s.species.color(), 0.4),
                DeerStage::Yearling => ((185, 140, 95), 0.28),
                DeerStage::Fawn => ((215, 180, 135), 0.22),
                DeerStage::Hidden => ((235, 215, 180), 0.2),
            });
        }
        let trail = self.trail_at(point);
        if trail >= 3 {
            return Some((
                (205, 185, 150),
                f32::from(trail).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦌 {} · {} adult · {} grazing · {} startled · {} yearling · {} fawn · {} hidden · owls overhead {} · antlers {} [^]",
            self.display_state(),
            self.adults,
            self.grazing,
            self.startled_count,
            self.yearlings,
            self.fawns,
            self.hidden_fawns,
            deer_owls_overhead(self.owls_hunting),
            self.max_antlers,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.herds >= 1 && self.companies >= 3 {
            "Herd Keeper"
        } else if self.companies >= 1 || self.peak_grazing >= 8 {
            "Deer Friend"
        } else if self.herds >= 1 || self.matured >= 2 {
            "Dawn Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Fawn Spotter"
        } else {
            "Midday Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦌 Deer: {} matured ({} witnessed), {} fawn(s) risen, {} at heel, {} calving(s), {} head-up(s), {} step(s), {} herd(s), {} company kept +{} pts, {} startle(s) ({} startled), {} bedding(s), {} trail tick(s), peak {} adult / {} grazing, owls overhead {}, finest antlers {} — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.at_heel,
            self.calvings,
            self.head_ups,
            self.steps,
            self.herds,
            self.companies,
            self.company_points,
            self.startles,
            self.startled_up,
            self.beddings,
            self.trail_ticks,
            self.peak_adults,
            self.peak_grazing,
            deer_owls_overhead(self.owls_hunting),
            self.max_antlers,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the deer
    /// fields if they are stale.
    pub fn ensure_deer(&mut self) {
        self.ensure_owl();
        self.deer.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the deer marks (`^`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_deer_view(&mut self) -> bool {
        self.ensure_deer();
        let view = self.deer.toggle_view();
        self.emit_audio(AudioEvent::Deer {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Deer,
            if view {
                format!(
                    "Deer view on: {}, {} adult(s) ({} grazing, {} startled), {} yearling(s), {} fawn(s), {} hidden fawn(s); linger quietly near a grazing deer to keep company, sprinting startles the herd",
                    self.deer.display_state(),
                    self.deer.adults,
                    self.deer.grazing,
                    self.deer.startled_count,
                    self.deer.yearlings,
                    self.deer.fawns,
                    self.deer.hidden_fawns,
                )
            } else {
                "Deer view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Deer: herd marks {} (^ toggles; fawns hide in the grass, deer graze at dawn and dusk, quiet company is kept).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Deer tick (see `deer.rs`): the lifecycle
    /// and herd over the final flora and water,
    /// listening to the Owl Engine's hunting count.
    /// Runs after owl, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every deer event narrated"
    )]
    pub fn update_deer(&mut self) {
        if self.state != GameState::Playing
            || !DeerEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_deer();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = DeerFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.deer.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            i32::try_from(self.owl.hunting).unwrap_or(0),
            &fields,
        );
        // A fresh game trail under the head is calm,
        // easy going.
        if self.deer.head_trail >= DEER_TRAIL_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                DeerEvent::Matured {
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
                            format!("🦌 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Deer {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Deer,
                        if witnessed {
                            format!(
                                "A {} joined the herd beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} joined the herd somewhere in the cover",
                                species.name()
                            )
                        },
                    );
                },
                DeerEvent::Herd { grazing } => {
                    self.emit_audio(AudioEvent::Deer {
                        moment: 0,
                        detail: u8::try_from(grazing.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦌 HERD".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Deer,
                        format!(
                            "A herd of {grazing} deer grazes the flora edge; linger quietly near one to keep company"
                        ),
                    );
                },
                DeerEvent::Company {
                    species,
                    grazing,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Deer {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦌 COMPANY +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Deer,
                        format!(
                            "The {} accepted your company, +{points} points ({grazing} grazing, {total} company kept this run)",
                            species.name()
                        ),
                    );
                },
                DeerEvent::Startle { count } => {
                    self.emit_audio(AudioEvent::Deer {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Deer,
                        format!(
                            "Sprinting startled {count} deer into a bound, white tails up"
                        ),
                    );
                },
                DeerEvent::Bedded { count } => {
                    self.emit_audio(AudioEvent::Deer {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Deer,
                        format!(
                            "{count} deer bed down in cover as the hour turns"
                        ),
                    );
                },
                DeerEvent::Born { .. }
                | DeerEvent::AtHeel { .. } => {},
            }
        }
    }
}
