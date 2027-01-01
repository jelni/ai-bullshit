//! Skunk Engine: the meadow finally has a warning.
//!
//! Playtest evidence (2027-01-01, headless playtest,
//! 4000 ticks x 2 seeds, debug build): raccoons
//! gazed and washed at the shore, hedgehogs curled
//! into balls, boars rooted the thicket — and
//! `skunk` appeared in no engine. Nothing stamped a
//! warning before it defended itself, nothing laid
//! a musk cloud a sprinter had to route around, no
//! kits trailed their mother in single file, and
//! nothing dug grubs out of the damp meadow edge.
//!
//! The Skunk Engine puts the warning in:
//!
//! * **A whole lifecycle in burrow dens.** Dens
//!   tucked in dense flora bear kits, who trail the
//!   nearest adult in single file, wean into
//!   juveniles, and amble as adults. Five species,
//!   from the striped skunk to the rare pygmy
//!   spotted, each with its own stripe colour and
//!   stamp pitch.
//! * **Crepuscular, and communal in winter.**
//!   Skunks forage at dusk and night (four or more
//!   out together are a surfeit), sleep by day,
//!   and den down together in frost torpor.
//! * **The warning stamp.** Sprint past an adult
//!   and it does not flee: it stamps, tail up, and
//!   gives you a few seconds. Back off or stop
//!   sprinting and the stamp is respected — points
//!   for manners. Keep sprinting in close and it
//!   sprays: a musk cloud hangs over the cells
//!   around it, draining stamina from any head
//!   that routes through it, and the skunk's musk
//!   takes a long while to refill. A skunk that
//!   has sprayed cannot stamp again until it has
//!   reloaded, so the warning is a real resource.
//! * **Grub-digging.** Adults dig in damp, dense
//!   flora, leaving dug cells and track trails.
//!   Running fresh tracks is soft going that gives
//!   a little stamina back; musk does the opposite.
//! * **Escorting the surfeit is a verb.** Keep
//!   respectful company three to five cells from a
//!   foraging adult — never crowding it — and you
//!   escort it: points scaled by surfeit size,
//!   with a bonus at full night. Crowding earns
//!   nothing; sprinting earns a stamp.
//! * **Visible.** Adults, juveniles, kits, dens,
//!   stamps, digging, tracks, and musk paint in
//!   terminal, web, and screenshot; F9 toggles
//!   them, and the HUD segment reports the
//!   population by stage and how many are out,
//!   digging, and stamped.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, and front: the
//! same meadow always ambles the same skunks, in
//! terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most skunks (all stages) alive at once.
pub const SKUNK_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const SKUNK_ADULT_CAP: usize = 8;
/// Ticks a den gestates in dense flora.
pub const SKUNK_DEN_TICKS: u32 = 500;
/// Ticks a kit stays near the den before it weans.
pub const SKUNK_KIT_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const SKUNK_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const SKUNK_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell forages: a busy surfeit.
pub const SKUNK_STEP_TICKS: u64 = 2;
/// Quiet ticks at a respectful three-to-five
/// cells from a foraging adult that complete
/// one escort kept beside it.
pub const SKUNK_ESCORT_TICKS: u32 = 80;
/// Skunks foraging together that make a surfeit.
pub const SKUNK_SURFEIT_MIN: u32 = 4;
/// Ticks between surfeit announcements.
pub const SKUNK_SURFEIT_COOLDOWN: u32 = 900;
/// Ticks a stamped warning lasts before the
/// skunk decides you listened.
pub const SKUNK_STAMP_TICKS: u32 = 90;
/// Track strength that rewards the head.
pub const SKUNK_TRACK_MIN: u8 = 4;
/// Flora density worth foraging.
pub const SKUNK_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / track a cell holds.
pub const SKUNK_MAX: u8 = 9;
/// Ticks an adult spends digging grubs out of
/// damp flora.
pub const SKUNK_DIG_TICKS: u32 = 45;
/// Ticks a sprayed skunk needs to refill its
/// musk before it can stamp again.
pub const SKUNK_SPRAY_COOLDOWN: u32 = 1_800;
/// Musk strength that drains the head.
pub const SKUNK_MUSK_MIN: u8 = 4;
/// Points for respecting one warning stamp.
pub const SKUNK_RESPECT_POINTS: u32 = 8;

/// The five species of the surfeit, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SkunkSpecies {
    #[default]
    Striped,
    Spotted,
    Hooded,
    HogNosed,
    PygmySpotted,
}

impl SkunkSpecies {
    pub const ALL: [Self; 5] = [
        Self::Striped,
        Self::Spotted,
        Self::Hooded,
        Self::HogNosed,
        Self::PygmySpotted,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Striped => "striped skunk",
            Self::Spotted => "spotted skunk",
            Self::Hooded => "hooded skunk",
            Self::HogNosed => "hog-nosed skunk",
            Self::PygmySpotted => "pygmy spotted skunk",
        }
    }

    /// Stripe colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Striped => (235, 235, 230),
            Self::Spotted => (215, 205, 180),
            Self::Hooded => (245, 240, 220),
            Self::HogNosed => (200, 185, 165),
            Self::PygmySpotted => (250, 248, 235),
        }
    }

    /// Stamp pitch as a MIDI-ish note: the pygmy
    /// stamps high and quick, the hog-nosed low.
    #[must_use]
    pub const fn stamp_note(self) -> u8 {
        match self {
            Self::Striped => 60,
            Self::Spotted => 57,
            Self::Hooded => 63,
            Self::HogNosed => 52,
            Self::PygmySpotted => 72,
        }
    }

    /// Points one escort kept beside this species
    /// pays before the surfeit multiplier.
    #[must_use]
    pub const fn escort_points(self) -> u32 {
        match self {
            Self::Striped => 5,
            Self::Spotted => 7,
            Self::Hooded => 9,
            Self::HogNosed => 11,
            Self::PygmySpotted => 16,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.escort_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::PygmySpotted,
            1..=3 => Self::HogNosed,
            4..=7 => Self::Hooded,
            8..=12 => Self::Spotted,
            _ => Self::Striped,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum SkunkStage {
    #[default]
    Den,
    Kit,
    Juvenile,
    Adult,
}

impl SkunkStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Den => "burrow den",
            Self::Kit => "kit",
            Self::Juvenile => "juvenile",
            Self::Adult => "skunk",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Skunk {
    pub pos: Point,
    pub species: SkunkSpecies,
    pub stage: SkunkStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left on the warning stamp.
    pub stamped: u32,
    /// Ticks until the musk refills after a spray;
    /// a reloading skunk cannot stamp.
    pub spray_cooldown: u32,
    /// Quiet ticks the head has spent escorting.
    pub escort: u32,
    /// Ticks until this skunk can be escorted again.
    pub escort_cooldown: u32,
    /// Ticks left digging grubs in damp flora.
    pub digging: u32,
}

/// Landscape snapshots one skunk tick reads.
#[derive(Clone, Copy)]
pub struct SkunkFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl SkunkFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Foraging strength of one cell.
///
/// Damp dense flora is home — grub country.
/// Open water and flame are not, the shallow
/// shore is crossed but not lived in, and dry
/// bare ground is a desert a skunk crosses only
/// at dusk.
#[must_use]
pub fn skunk_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge_bonus = if depth == 1 { -2 } else { 0 };
    let score = i32::from(density)
        + i32::from(moisture) / 2
        + edge_bonus
        - 1;
    u8::try_from(score.clamp(0, i32::from(SKUNK_MAX)))
        .unwrap_or(SKUNK_MAX)
}

/// How readily the surfeit comes out, permille.
///
/// Dusk brings everyone out, night and dawn keep
/// them ambling, leaf-fall fattens them, midday
/// is for sleeping, and frost sends them into
/// communal torpor.
#[must_use]
pub const fn skunk_activity_permille(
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
        SunPhase::Dusk => 1_000,
        SunPhase::Night => 900,
        SunPhase::Dawn => 700,
        SunPhase::Day => 80,
    };
    front_share * phase_share / 1_000
}

/// Something the skunk engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkunkEvent {
    /// An den cluster born.
    Born { species: SkunkSpecies },
    /// A kit weaned.
    Weaned { species: SkunkSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: SkunkSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough skunks foraging to make a surfeit.
    Surfeit { foraging: u32 },
    /// A quiet escort kept beside a foraging adult.
    Escort {
        species: SkunkSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting past stamped a warning, tail up.
    Stamp { count: u32 },
    /// Frost sent the surfeit into communal torpor.
    Torpor { count: u32 },
    /// An adult started digging grubs in damp flora.
    Digging { species: SkunkSpecies },
    /// A stamped skunk was crowded anyway and
    /// sprayed at `pos`.
    Spray {
        species: SkunkSpecies,
        pos: Point,
    },
    /// The stamp ran out unprovoked: the warning
    /// was respected.
    Respected {
        species: SkunkSpecies,
        points: u32,
    },
    /// The head routed into strong musk.
    MuskHit { strength: u8 },
}

/// The surfeit's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus surfeit/sealing latches, like neighbouring engines"
)]
#[serde(default)]
pub struct SkunkEngine {
    /// Skunk marks visible (F9 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Foraging strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Track strength per cell, laid by
    /// foraging skunks and fading very slowly.
    pub track: Vec<u8>,
    /// Dug strength per cell, laid where adults
    /// dug grubs and fading slowly.
    pub dug: Vec<u8>,
    /// Musk strength per cell, laid by a spray
    /// and hanging in the air as it fades.
    pub musk: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Skunk>,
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
    /// Skunks currently out foraging.
    pub foraging: u32,
    /// Adults currently stamped in warning.
    pub stamped_count: u32,
    /// Adults currently digging grubs.
    pub digging_count: u32,
    /// Whether an escort is building beside the head.
    pub escorting: bool,
    /// Track strength under the head.
    pub head_track: u8,
    /// Musk strength under the head.
    pub head_musk: u8,
    /// Musked cells as of the last tick.
    pub musk_cells: u32,
    /// Foraging cells as of the last tick.
    pub habitat_cells: u32,
    /// Tracked cells as of the last tick.
    pub track_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub weaned: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub forages: u32,
    pub steps: u32,
    pub surfeits: u32,
    pub escorts: u32,
    pub escort_points: u32,
    pub stamps: u32,
    pub stamped_up: u32,
    pub torpors: u32,
    pub track_ticks: u32,
    pub musk_ticks: u32,
    pub digs: u32,
    pub sprays: u32,
    pub respects: u32,
    pub respect_points: u32,
    pub peak_digging: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    surfeit_cooldown: u32,
    was_out: bool,
    stamp_cooldown: u32,
    escort_gate: u32,
    respect_gate: u32,
    was_musked: bool,
}

impl Default for SkunkEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            track: Vec::new(),
            dug: Vec::new(),
            musk: Vec::new(),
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
            stamped_count: 0,
            digging_count: 0,
            escorting: false,
            head_track: 0,
            head_musk: 0,
            musk_cells: 0,
            habitat_cells: 0,
            track_cells: 0,
            ticks: 0,
            born: 0,
            weaned: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            forages: 0,
            steps: 0,
            surfeits: 0,
            escorts: 0,
            escort_points: 0,
            stamps: 0,
            stamped_up: 0,
            torpors: 0,
            track_ticks: 0,
            musk_ticks: 0,
            digs: 0,
            sprays: 0,
            respects: 0,
            respect_points: 0,
            peak_digging: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            surfeit_cooldown: 0,
            was_out: false,
            stamp_cooldown: 0,
            escort_gate: 0,
            respect_gate: 0,
            was_musked: false,
        }
    }
}

/// Deterministic cell hash: same flora,
/// same surfeit.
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

impl SkunkEngine {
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
        self.track = vec![0; cells];
        self.dug = vec![0; cells];
        self.musk = vec![0; cells];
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
    pub fn track_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.track.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn dug_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.dug.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn musk_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.musk.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, stamped or digging).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == SkunkStage::Adult
        })
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Skunk> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                SkunkStage::Adult => 3,
                SkunkStage::Juvenile => 2,
                SkunkStage::Kit => 1,
                SkunkStage::Den => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: SkunkSpecies,
        stage: SkunkStage,
    ) {
        if self.population.len() < SKUNK_POPULATION_CAP {
            self.population.push(Skunk {
                pos,
                species,
                stage,
                ..Skunk::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &SkunkFields<'_>, idx: usize) -> u8 {
        skunk_habitat_strength(
            SkunkFields::get(fields.depth, idx),
            SkunkFields::get(fields.moisture, idx),
            SkunkFields::get(fields.density, idx),
            SkunkFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// foraging ground: adults and juveniles under
    /// the flora, kits and dens
    /// in the dense flora — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the densest
    /// flora stands in for the meadow ground.
    fn seed_population(&mut self, fields: &SkunkFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            // Bare board: dense flora is the meadow.
            ranked = (0..self.cells())
                .filter(|&idx| {
                    self.interior(self.point_of(idx))
                })
                .map(|idx| {
                    (
                        SkunkFields::get(fields.moisture, idx)
                            .saturating_add(
                                SkunkFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x5C0A),
            )
        });
        let stages = [
            (SkunkStage::Adult, 5usize),
            (SkunkStage::Juvenile, 2),
            (SkunkStage::Kit, 2),
            (SkunkStage::Den, 1),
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
                    cell_hash(self.seed, point.x, point.y, 0x5C0B);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Skunk {
                    pos: point,
                    species: SkunkSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Skunk::default()
                });
                placed += 1;
            }
        }
    }
}

impl SkunkEngine {
    fn lay_track(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.track.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(SKUNK_MAX));
        }
    }

    fn lay_dug(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.dug.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(SKUNK_MAX));
        }
    }

    fn lay_musk(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.musk.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(SKUNK_MAX));
        }
    }

    /// The spray itself: a diamond of musk around
    /// the skunk, strongest at its tail and biased
    /// toward the head that crowded it. The cloud
    /// hangs where it was laid and fades in place.
    fn spray_cloud(&mut self, from: Point, head: Point) {
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                let dist = dx.unsigned_abs() + dy.unsigned_abs();
                if dist > 2 {
                    continue;
                }
                let nx = i32::from(from.x) + dx;
                let ny = i32::from(from.y) + dy;
                let (Ok(nx), Ok(ny)) =
                    (u16::try_from(nx), u16::try_from(ny))
                else {
                    continue;
                };
                let point = Point { x: nx, y: ny };
                if !self.interior(point) {
                    continue;
                }
                let mut strength = 9u8.saturating_sub(
                    u8::try_from(dist).unwrap_or(2) * 2,
                );
                if manhattan(point, head) < manhattan(from, head) {
                    strength = strength.saturating_add(1);
                }
                self.lay_musk(point, strength);
            }
        }
    }

    /// Whether this skunk is out foraging right now:
    /// old enough, not stamped in warning, and the
    /// weather kind. A stamped skunk stands its
    /// ground instead of ambling.
    fn is_foraging(&self, skunk: &Skunk) -> bool {
        skunk.stage != SkunkStage::Den
            && skunk.stamped == 0
            && self.activity >= 300
    }

    /// One skunk tick: refresh the foraging ground,
    /// age every stage, forage / lay tracks / lay
    /// dens, settle the escort, fade the tracks.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: surfeit, lifecycle, stamp, escort"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &SkunkFields<'_>,
    ) -> Vec<SkunkEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = skunk_activity_permille(phase, front);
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
        self.surfeit_cooldown =
            self.surfeit_cooldown.saturating_sub(1);
        self.stamp_cooldown =
            self.stamp_cooldown.saturating_sub(1);
        self.escort_gate = self.escort_gate.saturating_sub(1);
        self.respect_gate =
            self.respect_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past an adult: it does not flee.
        // It stamps, tail up — a warning with a
        // timer. A skunk still refilling its musk
        // cannot stamp and just ambles on.
        let mut stamped_now = 0u32;
        if sprinting {
            for skunk in &mut self.population {
                if skunk.stage == SkunkStage::Adult
                    && skunk.stamped == 0
                    && skunk.spray_cooldown == 0
                    && manhattan(skunk.pos, head) <= 3
                {
                    skunk.stamped = SKUNK_STAMP_TICKS;
                    skunk.escort = 0;
                    skunk.digging = 0;
                    stamped_now =
                        stamped_now.saturating_add(1);
                }
            }
            if stamped_now > 0 {
                self.stamped_up =
                    self.stamped_up.saturating_add(stamped_now);
                if self.stamp_cooldown == 0 {
                    self.stamps =
                        self.stamps.saturating_add(1);
                    self.stamp_cooldown = 240;
                    events.push(SkunkEvent::Stamp {
                        count: stamped_now,
                    });
                }
            }
        }

        // Lifecycle and foraging behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == SkunkStage::Adult)
            .count();
        let mut newborns: Vec<Skunk> = Vec::new();
        // Where the adults are, so kits can trail
        // the nearest one in single file.
        let adult_positions: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == SkunkStage::Adult)
            .map(|s| s.pos)
            .collect();
        for i in 0..self.population.len() {
            let mut skunk = self.population[i];
            skunk.age = skunk.age.saturating_add(1);
            skunk.spray_cooldown =
                skunk.spray_cooldown.saturating_sub(1);
            // The stamp resolves: crowded anyway, it
            // sprays; left alone, the warning was
            // respected and manners pay. The first
            // fifteen ticks are grace to react — it
            // cannot spray yet.
            if skunk.stamped > 0 {
                if sprinting
                    && skunk.stamped + 15 < SKUNK_STAMP_TICKS
                    && manhattan(skunk.pos, head) <= 2
                {
                    skunk.stamped = 0;
                    skunk.spray_cooldown =
                        SKUNK_SPRAY_COOLDOWN;
                    self.sprays =
                        self.sprays.saturating_add(1);
                    self.spray_cloud(skunk.pos, head);
                    events.push(SkunkEvent::Spray {
                        species: skunk.species,
                        pos: skunk.pos,
                    });
                } else {
                    skunk.stamped -= 1;
                    // One paid respect at a time: a
                    // whole surfeit stamping together
                    // is one act of manners, not four.
                    if skunk.stamped == 0
                        && self.respect_gate == 0
                    {
                        self.respect_gate = 900;
                        let points = SKUNK_RESPECT_POINTS
                            + skunk.species.escort_points() / 2;
                        self.respects =
                            self.respects.saturating_add(1);
                        self.respect_points = self
                            .respect_points
                            .saturating_add(points);
                        events.push(SkunkEvent::Respected {
                            species: skunk.species,
                            points,
                        });
                    }
                }
            }
            skunk.escort_cooldown =
                skunk.escort_cooldown.saturating_sub(1);
            let idx = self.index(skunk.pos).unwrap_or(0);
            let depth = SkunkFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                skunk.pos.x,
                skunk.pos.y,
                0x5C0A + u64::try_from(i).unwrap_or(0),
            );
            match skunk.stage {
                SkunkStage::Den => {
                    if skunk.age >= SKUNK_DEN_TICKS {
                        skunk.stage = SkunkStage::Kit;
                        skunk.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(SkunkEvent::Born {
                            species: skunk.species,
                        });
                    }
                },
                SkunkStage::Kit => {
                    if skunk.age >= SKUNK_KIT_TICKS {
                        skunk.stage = SkunkStage::Juvenile;
                        skunk.age = 0;
                        self.weaned =
                            self.weaned.saturating_add(1);
                        events.push(SkunkEvent::Weaned {
                            species: skunk.species,
                        });
                    }
                },
                SkunkStage::Juvenile => {
                    if skunk.age >= SKUNK_JUVENILE_TICKS
                        && adults_now < SKUNK_ADULT_CAP
                    {
                        skunk.stage = SkunkStage::Adult;
                        skunk.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(skunk.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            skunk.species.mature_points()
                        } else {
                            0
                        };
                        events.push(SkunkEvent::Matured {
                            species: skunk.species,
                            witnessed,
                            points,
                        });
                    }
                },
                SkunkStage::Adult => {},
            }
            // Grub-digging: in damp, dense flora an
            // adult digs, leaving dug cells and a
            // track trail. Soft, grub-rich going.
            if skunk.stage == SkunkStage::Adult
                && self.is_foraging(&skunk)
            {
                if skunk.digging > 0 {
                    skunk.digging -= 1;
                    self.lay_dug(skunk.pos, 9);
                    self.lay_track(skunk.pos, 5);
                } else if depth == 0
                    && SkunkFields::get(fields.density, idx)
                        >= 4
                    && SkunkFields::get(fields.moisture, idx)
                        >= 3
                    && roll.is_multiple_of(220)
                {
                    skunk.digging = SKUNK_DIG_TICKS;
                    self.digs = self.digs.saturating_add(1);
                    events.push(SkunkEvent::Digging {
                        species: skunk.species,
                    });
                }
            }
            // Foraging: one slow cell every few ticks
            // toward damper, greener ground, laying
            // a track behind. Kits trail the nearest
            // adult in single file instead, slower
            // still.
            if self.is_foraging(&skunk)
                && skunk.digging == 0
            {
                let step_every = if skunk.stage
                    == SkunkStage::Kit
                {
                    SKUNK_STEP_TICKS + 3
                } else {
                    SKUNK_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = skunk.pos;
                    let mother = if skunk.stage
                        == SkunkStage::Kit
                    {
                        adult_positions
                            .iter()
                            .copied()
                            .filter(|&pos| {
                                manhattan(pos, from) > 2
                            })
                            .min_by_key(|&pos| {
                                manhattan(pos, from)
                            })
                    } else {
                        None
                    };
                    skunk.pos = mother.map_or_else(
                        || {
                            self.step_toward(
                                skunk.pos, fields, roll,
                            )
                        },
                        |mother| {
                            self.step_toward_point(
                                skunk.pos, mother, fields,
                            )
                        },
                    );
                    if skunk.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(skunk.pos).unwrap_or(0);
                    if SkunkFields::get(fields.density, here)
                        >= SKUNK_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_track(skunk.pos, 9);
                // Tuck a den into dense flora.
                if skunk.stage == SkunkStage::Adult
                    && depth == 0
                    && SkunkFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < SKUNK_POPULATION_CAP
                {
                    newborns.push(Skunk {
                        pos: skunk.pos,
                        species: skunk.species,
                        stage: SkunkStage::Den,
                        ..Skunk::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = skunk;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the surfeit.
        self.population.retain(|s| {
            s.stage != SkunkStage::Adult
                || s.age < SKUNK_ADULT_TICKS
        });

        // Counts and the surfeit.
        self.dens = 0;
        self.kits = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.stamped_count = 0;
        self.digging_count = 0;
        for skunk in &self.population {
            match skunk.stage {
                SkunkStage::Den => self.dens += 1,
                SkunkStage::Kit => self.kits += 1,
                SkunkStage::Juvenile => self.juveniles += 1,
                SkunkStage::Adult => self.adults += 1,
            }
            if skunk.stage != SkunkStage::Den {
                if self.is_foraging(skunk) {
                    self.foraging += 1;
                }
                if skunk.stamped > 0 {
                    self.stamped_count += 1;
                }
                if skunk.digging > 0 {
                    self.digging_count += 1;
                }
            }
        }
        if self.foraging >= SKUNK_SURFEIT_MIN
            && self.surfeit_cooldown == 0
        {
            self.surfeits =
                self.surfeits.saturating_add(1);
            self.surfeit_cooldown =
                SKUNK_SURFEIT_COOLDOWN;
            events.push(SkunkEvent::Surfeit {
                foraging: self.foraging,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0
        {
            self.torpors = self.torpors.saturating_add(1);
            events.push(SkunkEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Escorting: respectful company three to
        // five cells from a foraging adult — never
        // crowding it — completes the escort.
        self.escorting = false;
        if !sprinting && self.foraging > 0 && self.escort_gate == 0 {
            let foraging = self.foraging;
            let dusk_bonus = u32::from(self.phase == SunPhase::Night && self.activity >= 850) * 4;
            for skunk in &mut self.population {
                if skunk.stage != SkunkStage::Adult
                    || skunk.stamped > 0
                {
                    continue;
                }
                if skunk.escort_cooldown == 0
                    && (3..=5).contains(&manhattan(skunk.pos, head))
                {
                    skunk.escort = skunk.escort.saturating_add(1);
                    self.escorting = true;
                    if skunk.escort >= SKUNK_ESCORT_TICKS {
                        skunk.escort = 0;
                        skunk.escort_cooldown = 600;
                        // One escort at a time: the
                        // surfeit rests before the next.
                        self.escort_gate = 600;
                        let points = skunk.species.escort_points()
                            + foraging.min(6).saturating_sub(1)
                            + dusk_bonus;
                        self.escorts =
                            self.escorts.saturating_add(1);
                        self.escort_points = self
                            .escort_points
                            .saturating_add(points);
                        events.push(SkunkEvent::Escort {
                            species: skunk.species,
                            foraging,
                            points,
                            total: self.escorts,
                        });
                    }
                } else if skunk.escort > 0
                    && self.ticks.is_multiple_of(4)
                {
                    skunk.escort = skunk.escort.saturating_sub(1);
                }
            }
        }

        // Tracks and dug cells linger long after
        // the surfeit has passed; musk hangs in the
        // air and clears faster. None of them spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.track {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.dug {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(4) {
            for cell in &mut self.musk {
                *cell = cell.saturating_sub(1);
            }
        }
        self.musk_cells = 0;
        for &cell in &self.musk {
            if cell >= 3 {
                self.musk_cells =
                    self.musk_cells.saturating_add(1);
            }
        }
        self.head_musk = self.musk_at(head);
        if self.head_musk >= SKUNK_MUSK_MIN {
            self.musk_ticks =
                self.musk_ticks.saturating_add(1);
            if !self.was_musked {
                events.push(SkunkEvent::MuskHit {
                    strength: self.head_musk,
                });
            }
            self.was_musked = true;
        } else {
            self.was_musked = false;
        }
        self.track_cells = 0;
        for &cell in &self.track {
            if cell >= 3 {
                self.track_cells =
                    self.track_cells.saturating_add(1);
            }
        }
        self.head_track = self.track_at(head);
        if self.head_track >= SKUNK_TRACK_MIN {
            self.track_ticks =
                self.track_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_digging =
            self.peak_digging.max(self.digging_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward denser, grub-rich
    /// ground, hash-jittered so the surfeit does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &SkunkFields<'_>,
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
            if SkunkFields::get(fields.flame, idx) > 0
                || SkunkFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(SkunkFields::get(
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

    /// One greedy step toward a point — a kit
    /// trailing its mother. Never into open water
    /// or flame, and never crowding her: it stops
    /// two cells out and ambles there.
    fn step_toward_point(
        &self,
        from: Point,
        target: Point,
        fields: &SkunkFields<'_>,
    ) -> Point {
        let mut best = from;
        let mut best_dist = manhattan(from, target);
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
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
            if SkunkFields::get(fields.flame, idx) > 0
                || SkunkFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let dist = manhattan(point, target);
            if dist >= 2 && dist < best_dist {
                best_dist = dist;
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
        if self.stamped_count > 0 {
            return "stamped — back off";
        }
        if self.musk_cells > 0 {
            return "musk in the air";
        }
        if self.digging_count > 0 {
            return "digging";
        }
        if self.foraging >= SKUNK_SURFEIT_MIN {
            return "surfeit";
        }
        if self.escorting {
            return "escorting";
        }
        if self.foraging > 0 {
            return "foraging";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: stamped warning over
    /// adult over juvenile over kit over den over
    /// musk over dug earth over track.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.stamped > 0 {
                return Some('!');
            }
            if s.digging > 0 {
                return Some('∴');
            }
            return Some(match s.stage {
                SkunkStage::Adult => 'S',
                SkunkStage::Juvenile => 's',
                SkunkStage::Kit => 'k',
                SkunkStage::Den => '⌂',
            });
        }
        if self.musk_at(point) >= SKUNK_MUSK_MIN {
            return Some('*');
        }
        if self.dug_at(point) >= SKUNK_TRACK_MIN {
            return Some('∵');
        }
        if self.track_at(point) >= SKUNK_TRACK_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                SkunkStage::Adult => s.species.color(),
                SkunkStage::Juvenile => (190, 190, 185),
                SkunkStage::Kit => (220, 220, 210),
                SkunkStage::Den => (120, 100, 80),
            });
        }
        if self.musk_at(point) >= SKUNK_MUSK_MIN {
            return Some((185, 205, 90));
        }
        if self.dug_at(point) >= SKUNK_TRACK_MIN {
            return Some((140, 110, 75));
        }
        if self.track_at(point) >= SKUNK_TRACK_MIN {
            return Some((150, 125, 95));
        }
        None
    }

    /// Web/screenshot wash: stripe colour over an
    /// adult, musk hanging where a spray landed,
    /// dug earth where grubs were. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                SkunkStage::Adult => (s.species.color(), 0.4),
                SkunkStage::Juvenile => ((190, 190, 185), 0.28),
                SkunkStage::Kit => ((220, 220, 210), 0.22),
                SkunkStage::Den => ((120, 100, 80), 0.2),
            });
        }
        let musk = self.musk_at(point);
        if musk >= 3 {
            return Some((
                (185, 205, 90),
                f32::from(musk).mul_add(0.045, 0.05),
            ));
        }
        let dug = self.dug_at(point);
        if dug >= 3 {
            return Some((
                (140, 110, 75),
                f32::from(dug).mul_add(0.03, 0.04),
            ));
        }
        let track = self.track_at(point);
        if track >= 3 {
            return Some((
                (150, 125, 95),
                f32::from(track).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦨 {} · {} adult · {} out · {} digging · {} stamped · {} juvenile · {} kit · {} den [F9]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.digging_count,
            self.stamped_count,
            self.juveniles,
            self.kits,
            self.dens,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.respects >= 1 && self.escorts >= 3 {
            "Musk Diplomat"
        } else if self.sprays >= 3 {
            "Perfumed"
        } else if self.escorts >= 1 || self.respects >= 1 {
            "Respectful Neighbour"
        } else if self.surfeits >= 1 || self.matured >= 2 {
            "Surfeit Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Stripe Spotter"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦨 Skunk: {} matured ({} witnessed), {} born, {} weaned, {} litter(s), {} forage(s), {} step(s), {} surfeit(s), {} escort(s) +{} pts, {} dig(s), {} stamp(s) ({} respected +{} pts, {} sprayed), {} torpor(s), {} track tick(s), {} musk tick(s), peak {} adult / {} out / {} digging — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.weaned,
            self.litters,
            self.forages,
            self.steps,
            self.surfeits,
            self.escorts,
            self.escort_points,
            self.digs,
            self.stamps,
            self.respects,
            self.respect_points,
            self.sprays,
            self.torpors,
            self.track_ticks,
            self.musk_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_digging,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the skunk
    /// fields if they are stale.
    pub fn ensure_skunk(&mut self) {
        self.ensure_raccoon();
        self.skunk.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the skunk marks (F9), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_skunk_view(&mut self) -> bool {
        self.ensure_skunk();
        let view = self.skunk.toggle_view();
        self.emit_audio(AudioEvent::Skunk {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Skunk,
            if view {
                format!(
                    "Skunk view on: {}, {} adult(s) ({} out, {} digging, {} stamped), {} juvenile(s), {} kit(s), {} den(s); keep respectful company three to five cells away to escort the surfeit, sprinting past earns a warning stamp",
                    self.skunk.display_state(),
                    self.skunk.adults,
                    self.skunk.foraging,
                    self.skunk.digging_count,
                    self.skunk.stamped_count,
                    self.skunk.juveniles,
                    self.skunk.kits,
                    self.skunk.dens,
                )
            } else {
                "Skunk view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Skunk: surfeit marks {} (F9 toggles; kits trail their mother, adults dig grubs, a stamp means back off).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Skunk tick (see `skunk.rs`): the lifecycle
    /// and surfeit over the final flora and water.
    /// Runs after raccoon, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every skunk event narrated"
    )]
    pub fn update_skunk(&mut self) {
        if self.state != GameState::Playing
            || !SkunkEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_skunk();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = SkunkFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.skunk.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Fresh tracks under the head are soft
        // going: a little stamina back. Musk is the
        // opposite: routing through the cloud costs.
        if self.skunk.head_track >= SKUNK_TRACK_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        if self.skunk.head_musk >= SKUNK_MUSK_MIN {
            self.momentum.stamina =
                (self.momentum.stamina - 0.05).max(0.0);
        }
        for event in events {
            match event {
                SkunkEvent::Matured {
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
                            format!("🦨 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        if witnessed {
                            format!(
                                "A {} grew into its stripe beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew into its stripe somewhere in the flora",
                                species.name()
                            )
                        },
                    );
                },
                SkunkEvent::Surfeit { foraging } => {
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦨 SURFEIT".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "A surfeit of {foraging} skunks ambles the meadow; keep respectful company to escort them"
                        ),
                    );
                },
                SkunkEvent::Escort {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦨 ESCORT +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "You escorted the {} at a respectful distance, +{points} points ({foraging} foraging, {total} escort(s) this run)",
                            species.name()
                        ),
                    );
                },
                SkunkEvent::Stamp { count } => {
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦨 STAMP — BACK OFF".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "{count} skunk(s) stamped a warning, tail up; back off or stop sprinting"
                        ),
                    );
                },
                SkunkEvent::Respected { species, points } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 1,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦨 RESPECTED +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "The {} lowered its tail; the warning was respected, +{points} points",
                            species.name()
                        ),
                    );
                },
                SkunkEvent::Spray { species, .. } => {
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 5,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦨 SPRAYED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "The {} sprayed; musk hangs over the meadow and drains stamina",
                            species.name()
                        ),
                    );
                },
                SkunkEvent::MuskHit { strength } => {
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        "You routed into skunk musk; it drains stamina until it clears"
                            .to_string(),
                    );
                },
                SkunkEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "{count} skunk(s) den down together as the frost takes the board"
                        ),
                    );
                },
                SkunkEvent::Digging { species } => {
                    self.emit_audio(AudioEvent::Skunk {
                        moment: 4,
                        detail: species.stamp_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Skunk,
                        format!(
                            "A {} digs grubs out of the damp flora",
                            species.name()
                        ),
                    );
                },
                SkunkEvent::Born { .. }
                | SkunkEvent::Weaned { .. } => {},
            }
        }
    }
}
