//! Opossum Engine: the thicket finally plays dead.
//!
//! Playtest evidence (2027-01-01, headless playtest,
//! 4000 ticks x 2 seeds, debug build): skunks stamped
//! their warning, raccoons washed at the shore,
//! hedgehogs curled into balls — and `opossum`
//! appeared in no engine. Nothing collapsed and
//! played dead when a sprinter startled it, no joeys
//! rode in a pouch, nothing hung by its tail from a
//! branch at night, and no passel snuffled fallen
//! fruit out of the dense flora.
//!
//! The Opossum Engine puts the performance in:
//!
//! * **A whole lifecycle in dense-flora dens.** Dens
//!   bear joeys, who ride in the pouch of the nearest
//!   adult, wean into juveniles, and amble as adults.
//!   Five species, from the Virginia opossum to the
//!   rare water opossum (the yapok), each with its
//!   own grey and chitter pitch.
//! * **Nocturnal, and torpid in frost.** Opossums
//!   come out at dusk, night, and dawn (four or more
//!   out together are a passel — the real collective
//!   noun), sleep by day, and sink into frost torpor.
//! * **Thanatosis.** Sprint within two cells of an
//!   adult and it does not flee: it collapses and
//!   plays dead, tongue out, drool-scent pooling
//!   under it. Crowd it, or keep sprinting nearby,
//!   and the stupor resets — it stays dead exactly as
//!   long as the threat looms, which is the real
//!   behaviour. Only a sustained window of distance
//!   and quiet lets it revive and amble off, and a
//!   revived opossum cannot feign again for a long
//!   while, so the act cannot be farmed on loop.
//! * **Keeping vigil is a verb.** Keep respectful
//!   company three to five cells from a playing-dead
//!   adult, never sprinting, until it revives: the
//!   vigil pays points scaled by passel size, with a
//!   bonus at full night. Sprinting through the
//!   "corpse" pays nothing and extends the stupor.
//!   One paid vigil per long while — patience, not
//!   farming.
//! * **Scavenging and tail-hanging.** Adults snuffle
//!   fallen fruit in dense flora, leaving snuffled
//!   cells and tail-drag track trails (fresh tracks
//!   give a little stamina back; drool-scent does
//!   the opposite). At night some hang by their
//!   prehensile tails from branch cells; sprint
//!   underneath and they drop and scatter — or feign.
//! * **Visible.** Adults, juveniles, joeys, dens,
//!   the playing-dead, the hanging, snuffling,
//!   tracks, and scent paint in terminal, web, and
//!   screenshot; F10 toggles them, and the HUD
//!   segment reports the population by stage and how
//!   many are out, playing dead, and hanging.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, and front: the
//! same thicket always ambles the same opossums, in
//! terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most opossums (all stages) alive at once.
pub const OPOSSUM_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const OPOSSUM_ADULT_CAP: usize = 8;
/// Ticks a den gestates in dense flora.
pub const OPOSSUM_DEN_TICKS: u32 = 500;
/// Ticks a joey rides in the pouch before it weans.
pub const OPOSSUM_JOEY_TICKS: u32 = 700;
/// Ticks a juvenile grows before it is an adult.
pub const OPOSSUM_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const OPOSSUM_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell forages: a busy passel.
pub const OPOSSUM_STEP_TICKS: u64 = 2;
/// Quiet vigil ticks three-to-five cells from a
/// playing-dead adult that earn the payout when
/// it revives.
pub const OPOSSUM_VIGIL_TICKS: u32 = 70;
/// Opossums foraging together that make a passel.
pub const OPOSSUM_PASSEL_MIN: u32 = 4;
/// Ticks between passel announcements.
pub const OPOSSUM_PASSEL_COOLDOWN: u32 = 900;
/// Quiet, distant ticks a playing-dead opossum
/// needs before it dares revive. Crowding or
/// sprinting nearby resets the count in full.
pub const OPOSSUM_FEIGN_TICKS: u32 = 140;
/// Longest total stupor, however crowded.
///
/// After this the opossum gives up the act and
/// slips away. Tuned by autopilot playtest, where
/// a perpetually sprinting snake kept a whole
/// passel "dead" for an entire run.
pub const OPOSSUM_FEIGN_MAX_TICKS: u32 = 900;
/// Track strength that rewards the head.
pub const OPOSSUM_TRACK_MIN: u8 = 4;
/// Flora density worth foraging.
pub const OPOSSUM_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / track a cell holds.
pub const OPOSSUM_MAX: u8 = 9;
/// Ticks an adult spends snuffling fallen fruit
/// out of dense flora.
pub const OPOSSUM_SNUFFLE_TICKS: u32 = 45;
/// Ticks a revived opossum needs before it can
/// play dead again: the act is not a loop.
pub const OPOSSUM_FEIGN_COOLDOWN: u32 = 600;
/// Ticks an adult hangs by its tail from a
/// branch cell at night.
pub const OPOSSUM_HANG_TICKS: u32 = 90;
/// Scent strength that drains the head.
pub const OPOSSUM_SCENT_MIN: u8 = 4;
/// Base points for one vigil kept until revival,
/// before species and passel scaling.
pub const OPOSSUM_VIGIL_POINTS: u32 = 8;

/// The five species of the passel, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OpossumSpecies {
    #[default]
    Virginia,
    Common,
    WhiteEared,
    GrayFourEyed,
    Water,
}

impl OpossumSpecies {
    pub const ALL: [Self; 5] = [
        Self::Virginia,
        Self::Common,
        Self::WhiteEared,
        Self::GrayFourEyed,
        Self::Water,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Virginia => "Virginia opossum",
            Self::Common => "common opossum",
            Self::WhiteEared => "white-eared opossum",
            Self::GrayFourEyed => "gray four-eyed opossum",
            Self::Water => "water opossum (yapok)",
        }
    }

    /// Coat colour (r, g, b): greys and pink.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Virginia => (190, 185, 180),
            Self::Common => (170, 160, 150),
            Self::WhiteEared => (235, 230, 220),
            Self::GrayFourEyed => (150, 150, 158),
            Self::Water => (140, 165, 175),
        }
    }

    /// Chitter pitch as a MIDI-ish note: the yapok
    /// chitters high, the gray four-eyed low.
    #[must_use]
    pub const fn chitter_note(self) -> u8 {
        match self {
            Self::Virginia => 62,
            Self::Common => 58,
            Self::WhiteEared => 66,
            Self::GrayFourEyed => 54,
            Self::Water => 74,
        }
    }

    /// Points one vigil kept beside this species
    /// pays before passel scaling.
    #[must_use]
    pub const fn vigil_points(self) -> u32 {
        match self {
            Self::Virginia => 6,
            Self::Common => 8,
            Self::WhiteEared => 10,
            Self::GrayFourEyed => 12,
            Self::Water => 18,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.vigil_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Water,
            1..=3 => Self::GrayFourEyed,
            4..=7 => Self::WhiteEared,
            8..=12 => Self::Common,
            _ => Self::Virginia,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OpossumStage {
    #[default]
    Den,
    Joey,
    Juvenile,
    Adult,
}

impl OpossumStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Den => "den",
            Self::Joey => "joey",
            Self::Juvenile => "juvenile",
            Self::Adult => "opossum",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Opossum {
    pub pos: Point,
    pub species: OpossumSpecies,
    pub stage: OpossumStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Quiet ticks left before a playing-dead
    /// opossum revives; crowding resets it.
    pub feigning: u32,
    /// Total ticks spent playing dead this feign.
    /// Even a crowded opossum eventually gives up
    /// the act and slips away.
    pub feign_age: u32,
    /// Ticks until this opossum can play dead
    /// again after reviving.
    pub revive_cooldown: u32,
    /// Quiet vigil ticks the head has kept beside
    /// this opossum while it plays dead.
    pub vigil: u32,
    /// Ticks left snuffling fallen fruit.
    pub snuffling: u32,
    /// Ticks left hanging by the tail from a
    /// branch cell.
    pub hanging: u32,
}

/// Landscape snapshots one opossum tick reads.
#[derive(Clone, Copy)]
pub struct OpossumFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl OpossumFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Foraging strength of one cell.
///
/// Dense flora is home — fallen-fruit country
/// with branches to hang from. Open water and
/// flame are not (the yapok is the rare exception,
/// not the rule), the shallow shore is crossed
/// but not lived in, and dry bare ground is a
/// desert an opossum crosses only at night.
#[must_use]
pub fn opossum_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let edge_bonus = if depth == 1 { -1 } else { 0 };
    let score = i32::from(density)
        + i32::from(moisture) / 2
        + edge_bonus
        - 1;
    u8::try_from(score.clamp(0, i32::from(OPOSSUM_MAX)))
        .unwrap_or(OPOSSUM_MAX)
}

/// How readily the passel comes out, permille.
///
/// Night brings everyone out, dusk and dawn keep
/// them ambling, leaf-fall fattens them, midday
/// is for sleeping in the den, and frost sends
/// them into torpor — opossums wear winter badly.
#[must_use]
pub const fn opossum_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 1_000,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Rain => 750,
        Front::Gale => 450,
        Front::Heatwave => 400,
        Front::Storm => 250,
        Front::Snowfall => 200,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dusk => 900,
        SunPhase::Night => 1_000,
        SunPhase::Dawn => 700,
        SunPhase::Day => 60,
    };
    front_share * phase_share / 1_000
}

/// Something the opossum engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpossumEvent {
    /// A den litter born.
    Born { species: OpossumSpecies },
    /// A joey weaned out of the pouch.
    Weaned { species: OpossumSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: OpossumSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough opossums out to make a passel.
    Passel { foraging: u32 },
    /// A vigil kept until revival paid out.
    Vigil {
        species: OpossumSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// A sprinter startled adults into playing dead.
    Feign { count: u32 },
    /// Frost sent the passel into torpor.
    Torpor { count: u32 },
    /// An adult started snuffling fallen fruit.
    Snuffling { species: OpossumSpecies },
    /// A playing-dead opossum revived and ambled
    /// off (`points` is the vigil payout, 0 when
    /// no vigil was kept or the gate was shut).
    Revived {
        species: OpossumSpecies,
        points: u32,
    },
    /// An adult hung by its tail from a branch.
    Hanging { species: OpossumSpecies },
    /// A hanging adult dropped: sprinted under.
    Dropped { species: OpossumSpecies },
    /// The head routed into strong drool-scent.
    ScentHit { strength: u8 },
}

/// The passel's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus passel/sealing latches, like neighbouring engines"
)]
#[serde(default)]
pub struct OpossumEngine {
    /// Opossum marks visible (F10 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Foraging strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Track strength per cell, laid by
    /// foraging opossums and fading very slowly.
    pub track: Vec<u8>,
    /// Snuffled strength per cell, laid where
    /// adults scavenged and fading slowly.
    pub snuffled: Vec<u8>,
    /// Drool-scent strength per cell, pooled under
    /// a playing-dead opossum and fading slowly.
    pub scent: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Opossum>,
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
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Opossums currently out foraging.
    pub foraging: u32,
    /// Adults currently playing dead.
    pub feigning_count: u32,
    /// Adults currently snuffling fallen fruit.
    pub snuffling_count: u32,
    /// Adults currently hanging by the tail.
    pub hanging_count: u32,
    /// Whether a vigil is building beside the head.
    pub vigiling: bool,
    /// Track strength under the head.
    pub head_track: u8,
    /// Scent strength under the head.
    pub head_scent: u8,
    /// Scented cells as of the last tick.
    pub scent_cells: u32,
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
    pub passels: u32,
    pub vigils: u32,
    pub vigil_points: u32,
    pub feigns: u32,
    pub startled: u32,
    pub torpors: u32,
    pub track_ticks: u32,
    pub scent_ticks: u32,
    pub snuffles: u32,
    pub revivals: u32,
    pub hangs: u32,
    pub drops: u32,
    pub peak_snuffling: u32,
    pub peak_hanging: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    passel_cooldown: u32,
    was_out: bool,
    feign_cooldown: u32,
    /// Anti-farm gate: one paid vigil per long
    /// while, however many play dead at once.
    paid_gate: u32,
    was_scented: bool,
}

impl Default for OpossumEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            track: Vec::new(),
            snuffled: Vec::new(),
            scent: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            dens: 0,
            joeys: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            feigning_count: 0,
            snuffling_count: 0,
            hanging_count: 0,
            vigiling: false,
            head_track: 0,
            head_scent: 0,
            scent_cells: 0,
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
            passels: 0,
            vigils: 0,
            vigil_points: 0,
            feigns: 0,
            startled: 0,
            torpors: 0,
            track_ticks: 0,
            scent_ticks: 0,
            snuffles: 0,
            revivals: 0,
            hangs: 0,
            drops: 0,
            peak_snuffling: 0,
            peak_hanging: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            passel_cooldown: 0,
            was_out: false,
            feign_cooldown: 0,
            paid_gate: 0,
            was_scented: false,
        }
    }
}

/// Deterministic cell hash: same flora,
/// same passel.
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

impl OpossumEngine {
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
        self.snuffled = vec![0; cells];
        self.scent = vec![0; cells];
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
    pub fn snuffled_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.snuffled.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.scent.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, playing dead or hanging).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == OpossumStage::Adult
        })
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Opossum> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                OpossumStage::Adult => 3,
                OpossumStage::Juvenile => 2,
                OpossumStage::Joey => 1,
                OpossumStage::Den => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: OpossumSpecies,
        stage: OpossumStage,
    ) {
        if self.population.len() < OPOSSUM_POPULATION_CAP {
            self.population.push(Opossum {
                pos,
                species,
                stage,
                ..Opossum::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &OpossumFields<'_>, idx: usize) -> u8 {
        opossum_habitat_strength(
            OpossumFields::get(fields.depth, idx),
            OpossumFields::get(fields.moisture, idx),
            OpossumFields::get(fields.density, idx),
            OpossumFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// foraging ground: adults and juveniles under
    /// the flora, joeys and dens
    /// in the dense flora — every stage already in
    /// progress so the lifecycle is visible from
    /// the first minute. On a bare board the densest
    /// flora stands in for the meadow ground.
    fn seed_population(&mut self, fields: &OpossumFields<'_>) {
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
                        OpossumFields::get(fields.moisture, idx)
                            .saturating_add(
                                OpossumFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x09A0),
            )
        });
        let stages = [
            (OpossumStage::Adult, 5usize),
            (OpossumStage::Juvenile, 2),
            (OpossumStage::Joey, 2),
            (OpossumStage::Den, 1),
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
                    cell_hash(self.seed, point.x, point.y, 0x09A1);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Opossum {
                    pos: point,
                    species: OpossumSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Opossum::default()
                });
                placed += 1;
            }
        }
    }
}

impl OpossumEngine {
    fn lay_track(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.track.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(OPOSSUM_MAX));
        }
    }

    fn lay_snuffled(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.snuffled.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(OPOSSUM_MAX));
        }
    }

    fn lay_scent(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.scent.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(OPOSSUM_MAX));
        }
    }

    /// Drool-scent pooling under a playing-dead
    /// opossum: a small diamond, strongest at the
    /// body, fading where it was laid.
    fn scent_patch(&mut self, from: Point) {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let dist = dx.unsigned_abs() + dy.unsigned_abs();
                if dist > 1 {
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
                let strength = if dist == 0 { 7 } else { 4 };
                self.lay_scent(point, strength);
            }
        }
    }

    /// Whether this opossum is out foraging right
    /// now: grown past the pouch, not playing dead,
    /// not hanging, and the weather kind. A
    /// playing-dead opossum does not amble; a joey
    /// rides instead of foraging.
    const fn is_foraging(&self, opossum: &Opossum) -> bool {
        matches!(
            opossum.stage,
            OpossumStage::Juvenile | OpossumStage::Adult
        ) && opossum.feigning == 0
            && opossum.hanging == 0
            && self.activity >= 300
    }

    /// Opossums out together right now: foraging
    /// plus hanging by their tails.
    const fn out_together(&self) -> u32 {
        self.foraging + self.hanging_count
    }

    /// One opossum tick: refresh the foraging ground,
    /// age every stage, forage / lay tracks / lay
    /// dens, settle the vigil, fade the tracks.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: passel, lifecycle, feign, vigil"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &OpossumFields<'_>,
    ) -> Vec<OpossumEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = opossum_activity_permille(phase, front);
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
        self.passel_cooldown =
            self.passel_cooldown.saturating_sub(1);
        self.feign_cooldown =
            self.feign_cooldown.saturating_sub(1);
        self.paid_gate =
            self.paid_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Thanatosis: sprinting within two cells of
        // an adult does not scatter it — it collapses
        // and plays dead. A hanging adult sprinted
        // under drops first, and feigns if the
        // sprinter is close. A recently revived
        // opossum cannot feign again yet.
        let mut feigning_now = 0u32;
        if sprinting {
            for opossum in &mut self.population {
                if opossum.stage != OpossumStage::Adult {
                    continue;
                }
                let dist = manhattan(opossum.pos, head);
                if opossum.hanging > 0 && dist <= 3 {
                    opossum.hanging = 0;
                    self.drops = self.drops.saturating_add(1);
                    events.push(OpossumEvent::Dropped {
                        species: opossum.species,
                    });
                }
                if opossum.feigning == 0
                    && opossum.revive_cooldown == 0
                    && dist <= 2
                {
                    opossum.feigning = OPOSSUM_FEIGN_TICKS;
                    opossum.feign_age = 0;
                    opossum.vigil = 0;
                    opossum.snuffling = 0;
                    feigning_now =
                        feigning_now.saturating_add(1);
                }
            }
            if feigning_now > 0 {
                self.startled =
                    self.startled.saturating_add(feigning_now);
                if self.feign_cooldown == 0 {
                    self.feigns =
                        self.feigns.saturating_add(1);
                    self.feign_cooldown = 240;
                    events.push(OpossumEvent::Feign {
                        count: feigning_now,
                    });
                }
            }
        }

        // Lifecycle and foraging behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == OpossumStage::Adult)
            .count();
        let mut newborns: Vec<Opossum> = Vec::new();
        // Where the adults are, so joeys can ride
        // in the nearest pouch.
        let adult_positions: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == OpossumStage::Adult)
            .map(|s| s.pos)
            .collect();
        for i in 0..self.population.len() {
            let mut opossum = self.population[i];
            opossum.age = opossum.age.saturating_add(1);
            opossum.revive_cooldown =
                opossum.revive_cooldown.saturating_sub(1);
            // Thanatosis resolves only in quiet:
            // crowding within two cells, or sprinting
            // within five, resets the revival count in
            // full — it stays dead while the threat
            // looms. Sprinting through the "corpse"
            // also wipes any vigil kept. After a
            // sustained window of distance and calm it
            // revives; a vigil kept three-to-five
            // cells away through the stupor pays,
            // scaled by the passel out and full night,
            // one paid vigil per long while.
            if opossum.feigning > 0 {
                let dist = manhattan(opossum.pos, head);
                opossum.feign_age =
                    opossum.feign_age.saturating_add(1);
                self.scent_patch(opossum.pos);
                if opossum.feign_age < OPOSSUM_FEIGN_MAX_TICKS
                    && (dist <= 2 || (sprinting && dist <= 5))
                {
                    opossum.feigning = OPOSSUM_FEIGN_TICKS;
                    if sprinting && dist <= 2 {
                        opossum.vigil = 0;
                    }
                } else {
                    opossum.feigning -= 1;
                    if opossum.feigning == 0 {
                        opossum.revive_cooldown =
                            OPOSSUM_FEIGN_COOLDOWN;
                        self.revivals =
                            self.revivals.saturating_add(1);
                        let mut points = 0;
                        if opossum.vigil >= OPOSSUM_VIGIL_TICKS
                            && self.paid_gate == 0
                        {
                            self.paid_gate = 900;
                            let night_bonus = u32::from(
                                self.phase == SunPhase::Night
                                    && self.activity >= 850,
                            ) * 4;
                            points = OPOSSUM_VIGIL_POINTS
                                + opossum.species.vigil_points()
                                + self
                                    .out_together()
                                    .min(6)
                                    .saturating_sub(1)
                                + night_bonus;
                            self.vigils =
                                self.vigils.saturating_add(1);
                            self.vigil_points = self
                                .vigil_points
                                .saturating_add(points);
                            events.push(OpossumEvent::Vigil {
                                species: opossum.species,
                                foraging: self.out_together(),
                                points,
                                total: self.vigils,
                            });
                        }
                        opossum.vigil = 0;
                        events.push(OpossumEvent::Revived {
                            species: opossum.species,
                            points,
                        });
                    }
                }
            }
            let idx = self.index(opossum.pos).unwrap_or(0);
            let depth = OpossumFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                opossum.pos.x,
                opossum.pos.y,
                0x09A0 + u64::try_from(i).unwrap_or(0),
            );
            match opossum.stage {
                OpossumStage::Den => {
                    if opossum.age >= OPOSSUM_DEN_TICKS {
                        opossum.stage = OpossumStage::Joey;
                        opossum.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(OpossumEvent::Born {
                            species: opossum.species,
                        });
                    }
                },
                OpossumStage::Joey => {
                    if opossum.age >= OPOSSUM_JOEY_TICKS {
                        opossum.stage = OpossumStage::Juvenile;
                        opossum.age = 0;
                        self.weaned =
                            self.weaned.saturating_add(1);
                        events.push(OpossumEvent::Weaned {
                            species: opossum.species,
                        });
                    }
                },
                OpossumStage::Juvenile => {
                    if opossum.age >= OPOSSUM_JUVENILE_TICKS
                        && adults_now < OPOSSUM_ADULT_CAP
                    {
                        opossum.stage = OpossumStage::Adult;
                        opossum.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(opossum.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            opossum.species.mature_points()
                        } else {
                            0
                        };
                        events.push(OpossumEvent::Matured {
                            species: opossum.species,
                            witnessed,
                            points,
                        });
                    }
                },
                OpossumStage::Adult => {},
            }
            // The pouch: a joey rides the nearest
            // adult, its position tracking hers cell
            // for cell until it weans.
            if opossum.stage == OpossumStage::Joey
                && let Some(&mother) = adult_positions
                    .iter()
                    .min_by_key(|&&pos| {
                        manhattan(pos, opossum.pos)
                    })
            {
                opossum.pos = mother;
            }
            // Hanging by the tail: still, until the
            // timer runs out or a sprinter drops it
            // (handled in the startle pass above).
            if opossum.hanging > 0 {
                opossum.hanging -= 1;
            }
            // Scavenging: in dense flora an adult
            // snuffles fallen fruit, leaving snuffled
            // cells and a tail-drag track trail. At
            // night, in the densest flora, it may
            // instead hang by its prehensile tail.
            if opossum.stage == OpossumStage::Adult
                && self.is_foraging(&opossum)
                && opossum.snuffling == 0
                && self.phase == SunPhase::Night
                && depth == 0
                && OpossumFields::get(fields.density, idx) >= 5
                && roll.is_multiple_of(300)
            {
                opossum.hanging = OPOSSUM_HANG_TICKS;
                self.hangs = self.hangs.saturating_add(1);
                events.push(OpossumEvent::Hanging {
                    species: opossum.species,
                });
            }
            if opossum.stage == OpossumStage::Adult
                && self.is_foraging(&opossum)
            {
                if opossum.snuffling > 0 {
                    opossum.snuffling -= 1;
                    self.lay_snuffled(opossum.pos, 9);
                    self.lay_track(opossum.pos, 5);
                } else if depth == 0
                    && OpossumFields::get(fields.density, idx)
                        >= 4
                    && OpossumFields::get(fields.moisture, idx)
                        >= 2
                    && roll.is_multiple_of(220)
                {
                    opossum.snuffling = OPOSSUM_SNUFFLE_TICKS;
                    self.snuffles = self.snuffles.saturating_add(1);
                    events.push(OpossumEvent::Snuffling {
                        species: opossum.species,
                    });
                }
            }
            // Foraging: one slow cell every few ticks
            // toward denser ground, laying a tail-drag
            // track behind. Joeys ride; the playing
            // dead and the hanging stay put.
            if self.is_foraging(&opossum)
                && opossum.snuffling == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % OPOSSUM_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(OPOSSUM_STEP_TICKS)
                {
                    let from = opossum.pos;
                    opossum.pos =
                        self.step_toward(opossum.pos, fields, roll);
                    if opossum.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(opossum.pos).unwrap_or(0);
                    if OpossumFields::get(fields.density, here)
                        >= OPOSSUM_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_track(opossum.pos, 9);
                // Tuck a den into dense flora.
                if opossum.stage == OpossumStage::Adult
                    && depth == 0
                    && OpossumFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < OPOSSUM_POPULATION_CAP
                {
                    newborns.push(Opossum {
                        pos: opossum.pos,
                        species: opossum.species,
                        stage: OpossumStage::Den,
                        ..Opossum::default()
                    });
                    self.litters =
                        self.litters.saturating_add(1);
                }
            }
            self.population[i] = opossum;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the passel.
        self.population.retain(|s| {
            s.stage != OpossumStage::Adult
                || s.age < OPOSSUM_ADULT_TICKS
        });

        // Counts and the passel.
        self.dens = 0;
        self.joeys = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.feigning_count = 0;
        self.snuffling_count = 0;
        self.hanging_count = 0;
        for opossum in &self.population {
            match opossum.stage {
                OpossumStage::Den => self.dens += 1,
                OpossumStage::Joey => self.joeys += 1,
                OpossumStage::Juvenile => self.juveniles += 1,
                OpossumStage::Adult => self.adults += 1,
            }
            if opossum.stage != OpossumStage::Den {
                if self.is_foraging(opossum) {
                    self.foraging += 1;
                }
                if opossum.feigning > 0 {
                    self.feigning_count += 1;
                }
                if opossum.snuffling > 0 {
                    self.snuffling_count += 1;
                }
                if opossum.hanging > 0 {
                    self.hanging_count += 1;
                }
            }
        }
        if self.out_together() >= OPOSSUM_PASSEL_MIN
            && self.passel_cooldown == 0
        {
            self.passels =
                self.passels.saturating_add(1);
            self.passel_cooldown =
                OPOSSUM_PASSEL_COOLDOWN;
            events.push(OpossumEvent::Passel {
                foraging: self.out_together(),
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0
        {
            self.torpors = self.torpors.saturating_add(1);
            events.push(OpossumEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Keeping vigil: respectful company three
        // to five cells from a playing-dead adult,
        // never sprinting, builds the vigil that
        // pays when it revives. Crowding builds
        // nothing and extends the stupor instead.
        self.vigiling = false;
        if !sprinting && self.feigning_count > 0 {
            for opossum in &mut self.population {
                if opossum.stage != OpossumStage::Adult
                    || opossum.feigning == 0
                {
                    continue;
                }
                if (3..=5)
                    .contains(&manhattan(opossum.pos, head))
                {
                    opossum.vigil =
                        opossum.vigil.saturating_add(1);
                    self.vigiling = true;
                }
            }
        }

        // Tracks and snuffled cells linger long after
        // the passel has passed; scent hangs in the
        // air and clears faster. None of them spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.track {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.snuffled {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(4) {
            for cell in &mut self.scent {
                *cell = cell.saturating_sub(1);
            }
        }
        self.scent_cells = 0;
        for &cell in &self.scent {
            if cell >= 3 {
                self.scent_cells =
                    self.scent_cells.saturating_add(1);
            }
        }
        self.head_scent = self.scent_at(head);
        if self.head_scent >= OPOSSUM_SCENT_MIN {
            self.scent_ticks =
                self.scent_ticks.saturating_add(1);
            if !self.was_scented {
                events.push(OpossumEvent::ScentHit {
                    strength: self.head_scent,
                });
            }
            self.was_scented = true;
        } else {
            self.was_scented = false;
        }
        self.track_cells = 0;
        for &cell in &self.track {
            if cell >= 3 {
                self.track_cells =
                    self.track_cells.saturating_add(1);
            }
        }
        self.head_track = self.track_at(head);
        if self.head_track >= OPOSSUM_TRACK_MIN {
            self.track_ticks =
                self.track_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_snuffling =
            self.peak_snuffling.max(self.snuffling_count);
        self.peak_hanging =
            self.peak_hanging.max(self.hanging_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward denser, fruit-rich
    /// ground, hash-jittered so the passel does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &OpossumFields<'_>,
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
            if OpossumFields::get(fields.flame, idx) > 0
                || OpossumFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(OpossumFields::get(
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
            return "torpor";
        }
        if self.activity < 150 {
            return "asleep";
        }
        if self.vigiling {
            return "keeping vigil";
        }
        if self.feigning_count > 0 {
            return "playing dead";
        }
        if self.hanging_count > 0 {
            return "hanging by tails";
        }
        if self.snuffling_count > 0 {
            return "snuffling";
        }
        if self.out_together() >= OPOSSUM_PASSEL_MIN {
            return "passel";
        }
        if self.foraging > 0 {
            return "foraging";
        }
        "waiting for night"
    }

    /// Board glyph at a cell: playing dead (`x`,
    /// tongue out) over hanging (`q`, tail curled)
    /// over adult over juvenile over joey over den
    /// over scent over snuffled earth over track.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.feigning > 0 {
                return Some('x');
            }
            if s.hanging > 0 {
                return Some('q');
            }
            if s.snuffling > 0 {
                return Some('∴');
            }
            return Some(match s.stage {
                OpossumStage::Adult => 'O',
                OpossumStage::Juvenile => 'o',
                OpossumStage::Joey => 'j',
                OpossumStage::Den => '⌂',
            });
        }
        if self.scent_at(point) >= OPOSSUM_SCENT_MIN {
            return Some('%');
        }
        if self.snuffled_at(point) >= OPOSSUM_TRACK_MIN {
            return Some('∵');
        }
        if self.track_at(point) >= OPOSSUM_TRACK_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                OpossumStage::Adult => s.species.color(),
                OpossumStage::Juvenile => (175, 170, 165),
                OpossumStage::Joey => (230, 180, 190),
                OpossumStage::Den => (120, 100, 80),
            });
        }
        if self.scent_at(point) >= OPOSSUM_SCENT_MIN {
            return Some((200, 190, 120));
        }
        if self.snuffled_at(point) >= OPOSSUM_TRACK_MIN {
            return Some((140, 110, 75));
        }
        if self.track_at(point) >= OPOSSUM_TRACK_MIN {
            return Some((150, 125, 95));
        }
        None
    }

    /// Web/screenshot wash: coat colour over an
    /// adult, drool-scent where one plays dead,
    /// snuffled earth where fruit was. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                OpossumStage::Adult => (s.species.color(), 0.4),
                OpossumStage::Juvenile => ((175, 170, 165), 0.28),
                OpossumStage::Joey => ((230, 180, 190), 0.22),
                OpossumStage::Den => ((120, 100, 80), 0.2),
            });
        }
        let scent = self.scent_at(point);
        if scent >= 3 {
            return Some((
                (200, 190, 120),
                f32::from(scent).mul_add(0.045, 0.05),
            ));
        }
        let snuffled = self.snuffled_at(point);
        if snuffled >= 3 {
            return Some((
                (140, 110, 75),
                f32::from(snuffled).mul_add(0.03, 0.04),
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
            "opossum {} · {} adult · {} out · {} playing dead · {} hanging · {} juvenile · {} joey · {} den [F10]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.feigning_count,
            self.hanging_count,
            self.juveniles,
            self.joeys,
            self.dens,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.vigils >= 3 && self.passels >= 1 {
            "Keeper of the Long Nap"
        } else if self.vigils >= 2 {
            "Thanatosis Witness"
        } else if self.vigils >= 1 {
            "Vigil Keeper"
        } else if self.passels >= 1 || self.matured >= 2 {
            "Passel Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Pouch Spotter"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "opossum: {} matured ({} witnessed), {} born, {} weaned, {} litter(s), {} forage(s), {} step(s), {} passel(s), {} vigil(s) +{} pts, {} snuffle(s), {} feign(s) ({} startled, {} revival(s)), {} hang(s) ({} dropped), {} torpor(s), {} track tick(s), {} scent tick(s), peak {} adult / {} out / {} snuffling / {} hanging — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.weaned,
            self.litters,
            self.forages,
            self.steps,
            self.passels,
            self.vigils,
            self.vigil_points,
            self.snuffles,
            self.feigns,
            self.startled,
            self.revivals,
            self.hangs,
            self.drops,
            self.torpors,
            self.track_ticks,
            self.scent_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_snuffling,
            self.peak_hanging,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the opossum
    /// fields if they are stale.
    pub fn ensure_opossum(&mut self) {
        self.ensure_skunk();
        self.opossum.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the opossum marks (F10), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_opossum_view(&mut self) -> bool {
        self.ensure_opossum();
        let view = self.opossum.toggle_view();
        self.emit_audio(AudioEvent::Opossum {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Opossum,
            if view {
                format!(
                    "Opossum view on: {}, {} adult(s) ({} out, {} playing dead, {} hanging), {} juvenile(s), {} joey(s), {} den(s); sprinting close startles one into playing dead — keep vigil three to five cells away until it revives",
                    self.opossum.display_state(),
                    self.opossum.adults,
                    self.opossum.foraging,
                    self.opossum.feigning_count,
                    self.opossum.hanging_count,
                    self.opossum.juveniles,
                    self.opossum.joeys,
                    self.opossum.dens,
                )
            } else {
                "Opossum view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Opossum: passel marks {} (F10 toggles; joeys ride in the pouch, adults snuffle fallen fruit and hang by their tails, a playing-dead opossum wants a quiet vigil).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Opossum tick (see `opossum.rs`): the lifecycle
    /// and passel over the final flora and water.
    /// Runs after skunk, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every opossum event narrated"
    )]
    pub fn update_opossum(&mut self) {
        if self.state != GameState::Playing
            || !OpossumEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_opossum();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = OpossumFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.opossum.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Fresh tail-drag tracks under the head are
        // soft going: a little stamina back.
        // Drool-scent is the opposite.
        if self.opossum.head_track >= OPOSSUM_TRACK_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        if self.opossum.head_scent >= OPOSSUM_SCENT_MIN {
            self.momentum.stamina =
                (self.momentum.stamina - 0.02).max(0.0);
        }
        for event in events {
            match event {
                OpossumEvent::Matured {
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
                            format!("opossum +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew up somewhere in the flora",
                                species.name()
                            )
                        },
                    );
                },
                OpossumEvent::Passel { foraging } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "opossum PASSEL".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "A passel of {foraging} opossums ambles the thicket"
                        ),
                    );
                },
                OpossumEvent::Vigil {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("opossum VIGIL +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "Your vigil beside the {} was kept until it revived, +{points} points ({foraging} out, {total} vigil(s) this run)",
                            species.name()
                        ),
                    );
                },
                OpossumEvent::Feign { count } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "opossum PLAYING DEAD".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "{count} opossum(s) collapsed and play dead; keep a quiet vigil three to five cells away, crowding only extends the stupor"
                        ),
                    );
                },
                OpossumEvent::Revived { species, points } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 5,
                        detail: if points > 0 { 12 } else { 6 },
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "opossum REVIVED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "The {} revived and ambles off, quite alive after all",
                            species.name()
                        ),
                    );
                },
                OpossumEvent::Hanging { species } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 4,
                        detail: species.chitter_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "A {} hangs by its tail from a branch",
                            species.name()
                        ),
                    );
                },
                OpossumEvent::Dropped { species } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 2,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "The {} dropped from its branch as you sprinted under",
                            species.name()
                        ),
                    );
                },
                OpossumEvent::ScentHit { strength } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        "You routed through opossum drool-scent; it costs stamina until it clears"
                            .to_string(),
                    );
                },
                OpossumEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "{count} opossum(s) sink into torpor as the frost takes the board"
                        ),
                    );
                },
                OpossumEvent::Snuffling { species } => {
                    self.emit_audio(AudioEvent::Opossum {
                        moment: 4,
                        detail: species.chitter_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Opossum,
                        format!(
                            "A {} snuffles fallen fruit out of the dense flora",
                            species.name()
                        ),
                    );
                },
                OpossumEvent::Born { .. }
                | OpossumEvent::Weaned { .. } => {},
            }
        }
    }
}
