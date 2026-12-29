//! Cricket Engine: the meadow finally sings.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! run): hedgehogs asleep by day, snails sheltering
//! sealed, dragonflies hawking, fireflies waiting
//! for dark — and `cricket` appeared in no engine.
//! Nothing sang at dusk, nothing hushed when you
//! rushed it, and the meadow's temperature was a
//! HUD number no living thing reported.
//!
//! The Cricket Engine puts the chorus in:
//!
//! * **A whole lifecycle in the warm grass.** Eggs
//!   laid in the soil hatch wingless nymphs, who
//!   molt into wing-bud juveniles before they sing
//!   as adults. Five species, from the field
//!   cricket to the rare Jerusalem cricket, each
//!   with its own shell colour and chirp pitch —
//!   and the snowy tree cricket, nature's
//!   thermometer, among them.
//! * **The dusk chorus.** Adult crickets sing at
//!   dusk and night when the air is warm enough;
//!   heatwaves and bloom bring the whole meadow
//!   out, five or more singing together are a
//!   chorus, cold air silences everyone whatever
//!   the hour, and sprinting past hushes nearby
//!   crickets mid-chirp — the hush that tells you
//!   something big just moved. Singing lays song
//!   trails in the grass that linger after the
//!   chorus passes. Running a fresh song is calm,
//!   easy going that gives a little stamina back.
//! * **Dolbear's law.** Chirp rate is temperature:
//!   the chorus chirps faster the warmer the
//!   Thermal Engine says the meadow is, and the
//!   HUD reads the temperature back off the song,
//!   the way the snowy tree cricket has always
//!   told it. The fauna now reports the weather.
//! * **Listening is a verb.** Linger quietly near
//!   a singing adult while the chorus is out and
//!   you listen to it: points scaled by how many
//!   crickets are singing, with a bonus on a warm
//!   full-dusk night. Sprint past and the song
//!   stops instead.
//! * **Visible.** Adults, juveniles, nymphs, eggs,
//!   and songs paint in terminal, web, and
//!   screenshot; `@` toggles them, and the HUD
//!   segment reports the population by stage, how
//!   many are singing, and the Dolbear reading.
//!
//! Pure arithmetic over water depth, flora density
//! and moisture, flame, sun phase, front, and mean
//! ambient temperature: the same warm grass always
//! sings the same crickets, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most crickets (all stages) alive at once.
pub const CRICKET_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const CRICKET_ADULT_CAP: usize = 12;
/// Ticks an egg rests in the soil before hatching.
pub const CRICKET_EGG_TICKS: u32 = 500;
/// Ticks a wingless nymph molts before wing buds show.
pub const CRICKET_NYMPH_TICKS: u32 = 700;
/// Ticks a wing-bud juvenile grows before it sings.
pub const CRICKET_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const CRICKET_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell hops: a restless chorus.
pub const CRICKET_STEP_TICKS: u64 = 4;
/// Quiet ticks near a singing adult that complete
/// one listen kept beside it.
pub const CRICKET_LISTEN_TICKS: u32 = 90;
/// Crickets singing together that make a chorus.
pub const CRICKET_CHORUS_MIN: u32 = 5;
/// Ticks between chorus announcements.
pub const CRICKET_CHORUS_COOLDOWN: u32 = 900;
/// Ticks a startled cricket stays hushed.
pub const CRICKET_HUSH_TICKS: u32 = 120;
/// Song strength that rewards the head.
pub const CRICKET_SONG_MIN: u8 = 4;
/// Flora density worth singing from.
pub const CRICKET_SING_DENSITY_MIN: u8 = 3;
/// Strongest habitat / song a cell holds.
pub const CRICKET_MAX: u8 = 9;
/// Mean ambient temperature (milli-degrees) below
/// which no cricket sings, whatever the hour.
pub const CRICKET_SING_TEMP_MIN_MILLI: i32 = 10_000;

/// The five species of the chorus, common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CricketSpecies {
    #[default]
    Field,
    House,
    SnowyTree,
    Mole,
    Jerusalem,
}

impl CricketSpecies {
    pub const ALL: [Self; 5] = [
        Self::Field,
        Self::House,
        Self::SnowyTree,
        Self::Mole,
        Self::Jerusalem,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Field => "field cricket",
            Self::House => "house cricket",
            Self::SnowyTree => "snowy tree cricket",
            Self::Mole => "mole cricket",
            Self::Jerusalem => "Jerusalem cricket",
        }
    }

    /// Spine colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Field => (105, 80, 45),
            Self::House => (170, 135, 90),
            Self::SnowyTree => (215, 230, 190),
            Self::Mole => (140, 110, 80),
            Self::Jerusalem => (225, 175, 110),
        }
    }

    /// Chirp pitch as a MIDI-ish note: the
    /// Jerusalem cricket drums low, the snowy
    /// tree cricket rings like a bell.
    #[must_use]
    pub const fn chirp_note(self) -> u8 {
        match self {
            Self::Field => 88,
            Self::House => 84,
            Self::SnowyTree => 96,
            Self::Mole => 72,
            Self::Jerusalem => 60,
        }
    }

    /// Points one listen kept beside this species
    /// pays before the chorus multiplier.
    #[must_use]
    pub const fn listen_points(self) -> u32 {
        match self {
            Self::Field => 4,
            Self::House => 6,
            Self::SnowyTree => 10,
            Self::Mole => 8,
            Self::Jerusalem => 14,
        }
    }

    /// Bonus for witnessing this species' first song.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.listen_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Jerusalem,
            1..=3 => Self::Mole,
            4..=7 => Self::SnowyTree,
            8..=12 => Self::House,
            _ => Self::Field,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CricketStage {
    #[default]
    Egg,
    Nymph,
    Juvenile,
    Adult,
}

impl CricketStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg cluster",
            Self::Nymph => "nymph",
            Self::Juvenile => "wing-bud juvenile",
            Self::Adult => "cricket",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cricket {
    pub pos: Point,
    pub species: CricketSpecies,
    pub stage: CricketStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Ticks left hushed (startled).
    pub hushed: u32,
    /// Quiet ticks the head has spent listening.
    pub listen: u32,
    /// Ticks until this cricket can be listend again.
    pub listen_cooldown: u32,
}

/// Landscape snapshots one cricket tick reads.
#[derive(Clone, Copy)]
pub struct CricketFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl CricketFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Singing strength of one cell.
///
/// Warm dry grass is home; open water and flame
/// are not, and sodden ground muffles the song a
/// cricket crosses only at dusk.
#[must_use]
pub fn cricket_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = i32::from(density)
        + (9 - i32::from(moisture)) / 3
        - i32::from(depth) * 3
        - 1;
    u8::try_from(score.clamp(0, i32::from(CRICKET_MAX)))
        .unwrap_or(CRICKET_MAX)
}

/// How readily the chorus comes out, permille.
///
/// Dusk and night bring everyone out, heat and
/// bloom make the meadow sing, midday is quiet,
/// and frost silences the grass entirely.
#[must_use]
pub const fn cricket_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Heatwave => 1_000,
        Front::Bloom => 950,
        Front::Clear => 900,
        Front::LeafFall => 600,
        Front::Fog => 500,
        Front::Rain => 300,
        Front::Gale => 250,
        Front::Storm => 150,
        Front::Snowfall => 50,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 950,
        SunPhase::Dawn => 400,
        SunPhase::Day => 150,
    };
    front_share * phase_share / 1_000
}

/// Chirps per minute at a mean ambient temperature,
/// by Dolbear's law as the snowy tree cricket
/// keeps it: silent below ten degrees, then about
/// seven chirps a minute per degree.
#[must_use]
pub const fn cricket_chirps_per_minute(temp_milli: i32) -> u32 {
    if temp_milli < CRICKET_SING_TEMP_MIN_MILLI {
        return 0;
    }
    let per_minute = (temp_milli - CRICKET_SING_TEMP_MIN_MILLI) * 7 / 1_000;
    if per_minute > 210 {
        210
    } else {
        per_minute.cast_unsigned()
    }
}

/// The temperature the song reports, whole degrees:
/// Dolbear's law read backwards off the chirp rate.
#[must_use]
pub const fn cricket_dolbear_temp_c(temp_milli: i32) -> i32 {
    10 + cricket_chirps_per_minute(temp_milli).cast_signed() / 7
}

/// Something the cricket engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CricketEvent {
    /// An egg cluster hatched.
    Born { species: CricketSpecies },
    /// A nymph molted into wing buds.
    Molted { species: CricketSpecies },
    /// A juvenile sang its first song as an adult.
    Matured {
        species: CricketSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Enough crickets singing to make a chorus.
    Chorus { singing: u32 },
    /// A quiet listen kept beside a singing adult.
    Listen {
        species: CricketSpecies,
        singing: u32,
        points: u32,
        total: u32,
    },
    /// Sprinting hushed nearby crickets mid-chirp.
    Hush { count: u32 },
    /// Cold or frost silenced the chorus.
    Silent { count: u32 },
}

/// The chorus's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus chorus/silence latches, like neighbouring engines"
)]
#[serde(default)]
pub struct CricketEngine {
    /// Cricket marks visible (`@` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Singing strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Song strength per cell, laid by
    /// singing crickets and fading very slowly.
    pub song: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Cricket>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Mean ambient temperature (milli-degrees) as
    /// of the last tick, from the Thermal Engine.
    pub temp_milli: i32,
    /// Chirps per minute the chorus is keeping, by
    /// Dolbear's law at that temperature.
    pub chirps_per_minute: u32,
    /// Stage counts as of the last tick.
    pub eggs: u32,
    pub nymphs: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Crickets currently out singing.
    pub singing: u32,
    /// Crickets currently hushed.
    pub hushed_count: u32,
    /// Whether a listen is building beside the head.
    pub listening: bool,
    /// Song strength under the head.
    pub head_song: u8,
    /// Singing cells as of the last tick.
    pub habitat_cells: u32,
    /// Songed cells as of the last tick.
    pub song_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub molted: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub clutches: u32,
    pub chirps: u32,
    pub steps: u32,
    pub choruses: u32,
    pub listens: u32,
    pub listen_points: u32,
    pub hushes: u32,
    pub hushed_up: u32,
    pub silences: u32,
    pub song_ticks: u32,
    pub peak_adults: u32,
    pub peak_singing: u32,
    pub peak_population: u32,
    pub toggles: u32,
    chorus_cooldown: u32,
    was_out: bool,
    hush_cooldown: u32,
    listen_gate: u32,
}

impl Default for CricketEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            song: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Night,
            activity: 0,
            temp_milli: 0,
            chirps_per_minute: 0,
            eggs: 0,
            nymphs: 0,
            juveniles: 0,
            adults: 0,
            singing: 0,
            hushed_count: 0,
            listening: false,
            head_song: 0,
            habitat_cells: 0,
            song_cells: 0,
            ticks: 0,
            born: 0,
            molted: 0,
            matured: 0,
            witnessed: 0,
            clutches: 0,
            chirps: 0,
            steps: 0,
            choruses: 0,
            listens: 0,
            listen_points: 0,
            hushes: 0,
            hushed_up: 0,
            silences: 0,
            song_ticks: 0,
            peak_adults: 0,
            peak_singing: 0,
            peak_population: 0,
            toggles: 0,
            chorus_cooldown: 0,
            was_out: false,
            hush_cooldown: 0,
            listen_gate: 0,
        }
    }
}

/// Deterministic cell hash: same warm grass,
/// same chorus.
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

impl CricketEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized and the founding population re-seeded
    /// on the next tick's real singing ground.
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
        self.song = vec![0; cells];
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
    pub fn song_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.song.get(idx).copied())
            .unwrap_or(0)
    }

    /// The individual at a cell, adults first (they
    /// are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Cricket> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                CricketStage::Adult => 3,
                CricketStage::Juvenile => 2,
                CricketStage::Nymph => 1,
                CricketStage::Egg => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests).
    pub fn add(
        &mut self,
        pos: Point,
        species: CricketSpecies,
        stage: CricketStage,
    ) {
        if self.population.len() < CRICKET_POPULATION_CAP {
            self.population.push(Cricket {
                pos,
                species,
                stage,
                ..Cricket::default()
            });
        }
        self.generated = true;
    }

    fn habitat_of(fields: &CricketFields<'_>, idx: usize) -> u8 {
        cricket_habitat_strength(
            CricketFields::get(fields.depth, idx),
            CricketFields::get(fields.moisture, idx),
            CricketFields::get(fields.density, idx),
            CricketFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population from the real
    /// singing ground: adults and juveniles in the
    /// warm grass, nymphs and eggs in the soil
    /// beneath — every stage already in progress so
    /// the lifecycle is visible from the first
    /// minute. On a bare board the densest flora
    /// stands in for the singing ground.
    fn seed_population(&mut self, fields: &CricketFields<'_>) {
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
                        CricketFields::get(fields.moisture, idx)
                            .saturating_add(
                                CricketFields::get(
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
            (CricketStage::Adult, 6usize),
            (CricketStage::Juvenile, 3),
            (CricketStage::Nymph, 3),
            (CricketStage::Egg, 2),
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
                self.population.push(Cricket {
                    pos: point,
                    species: CricketSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    ..Cricket::default()
                });
                placed += 1;
            }
        }
    }
}

impl CricketEngine {
    fn lay_song(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.song.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(CRICKET_MAX));
        }
    }

    /// Whether this cricket is out in the grass
    /// right now: hatched, unhushed, and the
    /// weather kind. The young forage; only adults
    /// sing.
    fn is_out(&self, cricket: &Cricket) -> bool {
        cricket.stage != CricketStage::Egg
            && cricket.hushed == 0
            && self.activity >= 300
    }

    /// Whether this cricket is actually singing:
    /// an adult, unhushed, out at dusk in air warm
    /// enough for song.
    fn is_singing(&self, cricket: &Cricket) -> bool {
        cricket.stage == CricketStage::Adult
            && cricket.hushed == 0
            && self.activity >= 300
            && self.temp_milli >= CRICKET_SING_TEMP_MIN_MILLI
    }

    /// One cricket tick: refresh the singing ground,
    /// age every stage, sing / lay songs / lay
    /// clutches, settle the listen, fade the songs.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: chorus, lifecycle, chorus, listen"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        temp_milli: i32,
        fields: &CricketFields<'_>,
    ) -> Vec<CricketEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = cricket_activity_permille(phase, front);
        self.temp_milli = temp_milli;
        self.chirps_per_minute =
            cricket_chirps_per_minute(temp_milli);
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the singing ground.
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
        self.chorus_cooldown =
            self.chorus_cooldown.saturating_sub(1);
        self.hush_cooldown =
            self.hush_cooldown.saturating_sub(1);
        self.listen_gate = self.listen_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // Sprinting past the chorus: every nearby
        // cricket hushes mid-chirp.
        let mut hushed_up_now = 0u32;
        if sprinting {
            for cricket in &mut self.population {
                if cricket.stage != CricketStage::Egg
                    && cricket.hushed == 0
                    && manhattan(cricket.pos, head) <= 3
                {
                    cricket.hushed = CRICKET_HUSH_TICKS;
                    cricket.listen = 0;
                    hushed_up_now =
                        hushed_up_now.saturating_add(1);
                }
            }
            if hushed_up_now > 0 {
                self.hushed_up =
                    self.hushed_up.saturating_add(hushed_up_now);
                if self.hush_cooldown == 0 {
                    self.hushes =
                        self.hushes.saturating_add(1);
                    self.hush_cooldown = 240;
                    events.push(CricketEvent::Hush {
                        count: hushed_up_now,
                    });
                }
            }
        }

        // Lifecycle and singing behaviour.
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == CricketStage::Adult)
            .count();
        let mut newborns: Vec<Cricket> = Vec::new();
        for i in 0..self.population.len() {
            let mut cricket = self.population[i];
            cricket.age = cricket.age.saturating_add(1);
            cricket.hushed = cricket.hushed.saturating_sub(1);
            cricket.listen_cooldown =
                cricket.listen_cooldown.saturating_sub(1);
            let idx = self.index(cricket.pos).unwrap_or(0);
            let depth = CricketFields::get(fields.depth, idx);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                cricket.pos.x,
                cricket.pos.y,
                0x59A1 + u64::try_from(i).unwrap_or(0),
            );
            match cricket.stage {
                CricketStage::Egg => {
                    if cricket.age >= CRICKET_EGG_TICKS {
                        cricket.stage = CricketStage::Nymph;
                        cricket.age = 0;
                        self.born =
                            self.born.saturating_add(1);
                        events.push(CricketEvent::Born {
                            species: cricket.species,
                        });
                    }
                },
                CricketStage::Nymph => {
                    if cricket.age >= CRICKET_NYMPH_TICKS {
                        cricket.stage = CricketStage::Juvenile;
                        cricket.age = 0;
                        self.molted =
                            self.molted.saturating_add(1);
                        events.push(CricketEvent::Molted {
                            species: cricket.species,
                        });
                    }
                },
                CricketStage::Juvenile => {
                    if cricket.age >= CRICKET_JUVENILE_TICKS
                        && adults_now < CRICKET_ADULT_CAP
                    {
                        cricket.stage = CricketStage::Adult;
                        cricket.age = 0;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(cricket.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            cricket.species.mature_points()
                        } else {
                            0
                        };
                        events.push(CricketEvent::Matured {
                            species: cricket.species,
                            witnessed,
                            points,
                        });
                    }
                },
                CricketStage::Adult => {},
            }
            // Out in the grass: one slow hop every
            // few ticks toward warmer, greener
            // ground. Singing adults lay a song
            // trail behind them. Nymphs are slower
            // still.
            if self.is_out(&cricket) {
                let step_every = if cricket.stage
                    == CricketStage::Nymph
                {
                    CRICKET_STEP_TICKS + 3
                } else {
                    CRICKET_STEP_TICKS
                };
                let offset =
                    u64::try_from(i).unwrap_or(0) % step_every;
                if (self.ticks + offset)
                    .is_multiple_of(step_every)
                {
                    let from = cricket.pos;
                    cricket.pos =
                        self.step_toward(cricket.pos, fields, roll);
                    if cricket.pos != from {
                        self.steps =
                            self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(cricket.pos).unwrap_or(0);
                    if CricketFields::get(fields.density, here)
                        >= CRICKET_SING_DENSITY_MIN
                    {
                        self.chirps =
                            self.chirps.saturating_add(1);
                    }
                }
                if self.is_singing(&cricket) {
                    self.lay_song(cricket.pos, 9);
                }
                // Lay a clutch into warm soil.
                if cricket.stage == CricketStage::Adult
                    && depth == 0
                    && CricketFields::get(fields.density, idx) >= 5
                    && roll.is_multiple_of(1_400)
                    && self.population.len() + newborns.len()
                        < CRICKET_POPULATION_CAP
                {
                    newborns.push(Cricket {
                        pos: cricket.pos,
                        species: cricket.species,
                        stage: CricketStage::Egg,
                        ..Cricket::default()
                    });
                    self.clutches =
                        self.clutches.saturating_add(1);
                }
            }
            self.population[i] = cricket;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the chorus.
        self.population.retain(|s| {
            s.stage != CricketStage::Adult
                || s.age < CRICKET_ADULT_TICKS
        });

        // Counts, chorus, silence.
        self.eggs = 0;
        self.nymphs = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.singing = 0;
        self.hushed_count = 0;
        for cricket in &self.population {
            match cricket.stage {
                CricketStage::Egg => self.eggs += 1,
                CricketStage::Nymph => self.nymphs += 1,
                CricketStage::Juvenile => self.juveniles += 1,
                CricketStage::Adult => self.adults += 1,
            }
            if cricket.stage != CricketStage::Egg {
                if self.is_singing(cricket) {
                    self.singing += 1;
                }
                if cricket.hushed > 0 || self.activity < 150 {
                    self.hushed_count += 1;
                }
            }
        }
        if self.singing >= CRICKET_CHORUS_MIN
            && self.chorus_cooldown == 0
        {
            self.choruses =
                self.choruses.saturating_add(1);
            self.chorus_cooldown =
                CRICKET_CHORUS_COOLDOWN;
            events.push(CricketEvent::Chorus {
                singing: self.singing,
            });
        }
        if (self.activity < 150
            || self.temp_milli < CRICKET_SING_TEMP_MIN_MILLI)
            && self.was_out
            && self.adults > 0
        {
            self.silences = self.silences.saturating_add(1);
            events.push(CricketEvent::Silent {
                count: self.adults,
            });
        }
        self.was_out = out && self.singing > 0;

        // Listening: quiet company beside a singing
        // adult completes the listen.
        self.listening = false;
        if !sprinting && self.singing > 0 && self.listen_gate == 0 {
            let singing = self.singing;
            let dusk_bonus = u32::from(
                self.activity >= 850
                    && self.temp_milli >= 20_000,
            ) * 4;
            for cricket in &mut self.population {
                if cricket.stage != CricketStage::Adult
                    || cricket.hushed > 0
                    || self.temp_milli
                        < CRICKET_SING_TEMP_MIN_MILLI
                {
                    continue;
                }
                if cricket.listen_cooldown == 0
                    && manhattan(cricket.pos, head) <= 3
                {
                    cricket.listen = cricket.listen.saturating_add(1);
                    self.listening = true;
                    if cricket.listen >= CRICKET_LISTEN_TICKS {
                        cricket.listen = 0;
                        cricket.listen_cooldown = 900;
                        // One listen at a time: the
                        // chorus rests before the next.
                        self.listen_gate = 900;
                        let points = cricket.species.listen_points()
                            + singing.min(6).saturating_sub(1) * 2
                            + dusk_bonus;
                        self.listens =
                            self.listens.saturating_add(1);
                        self.listen_points = self
                            .listen_points
                            .saturating_add(points);
                        events.push(CricketEvent::Listen {
                            species: cricket.species,
                            singing,
                            points,
                            total: self.listens,
                        });
                    }
                } else if cricket.listen > 0
                    && self.ticks.is_multiple_of(4)
                {
                    cricket.listen = cricket.listen.saturating_sub(1);
                }
            }
        }

        // Songs linger long after the chorus has
        // passed: they fade one step every few ticks
        // and never spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.song {
                *cell = cell.saturating_sub(1);
            }
        }
        self.song_cells = 0;
        for &cell in &self.song {
            if cell >= 3 {
                self.song_cells =
                    self.song_cells.saturating_add(1);
            }
        }
        self.head_song = self.song_at(head);
        if self.head_song >= CRICKET_SONG_MIN {
            self.song_ticks =
                self.song_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_singing = self.peak_singing.max(self.singing);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy hop toward warmer, greener
    /// ground, hash-jittered so the chorus does not
    /// move in lockstep. Never into open water or
    /// flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &CricketFields<'_>,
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
            if CricketFields::get(fields.flame, idx) > 0
                || CricketFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx))
                * 3
                + i64::from(CricketFields::get(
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
        if self.temp_milli < CRICKET_SING_TEMP_MIN_MILLI
            && self.activity >= 300
        {
            return "too cold to sing";
        }
        if self.activity < 150 {
            return "quiet";
        }
        if self.singing >= CRICKET_CHORUS_MIN {
            return "chorus";
        }
        if self.listening {
            return "listening";
        }
        if self.singing > 0 {
            return "singing";
        }
        if self.hushed_count > 0 {
            return "hushed";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: adult over juvenile
    /// over nymph over egg over song.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                CricketStage::Adult => '♪',
                CricketStage::Juvenile => '♩',
                CricketStage::Nymph => '·',
                CricketStage::Egg => '◌',
            });
        }
        if self.song_at(point) >= CRICKET_SONG_MIN {
            return Some('∼');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                CricketStage::Adult => s.species.color(),
                CricketStage::Juvenile => (190, 200, 140),
                CricketStage::Nymph => (220, 225, 180),
                CricketStage::Egg => (240, 235, 205),
            });
        }
        if self.song_at(point) >= CRICKET_SONG_MIN {
            return Some((200, 235, 190));
        }
        None
    }

    /// Web/screenshot wash: shell colour over an
    /// adult, song-green where the chorus has sung.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                CricketStage::Adult => (s.species.color(), 0.4),
                CricketStage::Juvenile => ((190, 200, 140), 0.28),
                CricketStage::Nymph => ((220, 225, 180), 0.22),
                CricketStage::Egg => ((240, 235, 205), 0.2),
            });
        }
        let song = self.song_at(point);
        if song >= 3 {
            return Some((
                (200, 235, 190),
                f32::from(song).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦗 {} · {} adult · {} singing · {} hushed · {} juvenile · {} nymph · {} egg · ~{}°C by Dolbear [@]",
            self.display_state(),
            self.adults,
            self.singing,
            self.hushed_count,
            self.juveniles,
            self.nymphs,
            self.eggs,
            cricket_dolbear_temp_c(self.temp_milli),
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.choruses >= 1 && self.listens >= 3 {
            "Chorus Keeper"
        } else if self.listens >= 1 || self.peak_singing >= 8 {
            "Cricket Listener"
        } else if self.choruses >= 1 || self.matured >= 2 {
            "Dusk Listener"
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
            "🦗 Cricket: {} matured ({} witnessed), {} hatched, {} molted, {} clutch(es), {} chirp(s), {} hop(s), {} chorus(es), {} listen(s) +{} pts, {} hush(es) ({} hushed), {} silence(s), {} song tick(s), peak {} adult / {} singing, ~{}°C by Dolbear — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.molted,
            self.clutches,
            self.chirps,
            self.steps,
            self.choruses,
            self.listens,
            self.listen_points,
            self.hushes,
            self.hushed_up,
            self.silences,
            self.song_ticks,
            self.peak_adults,
            self.peak_singing,
            cricket_dolbear_temp_c(self.temp_milli),
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the cricket
    /// fields if they are stale.
    pub fn ensure_cricket(&mut self) {
        self.ensure_hedgehog();
        self.cricket.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the cricket marks (`@`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_cricket_view(&mut self) -> bool {
        self.ensure_cricket();
        let view = self.cricket.toggle_view();
        self.emit_audio(AudioEvent::Cricket {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Cricket,
            if view {
                format!(
                    "Cricket view on: {}, {} adult(s) ({} singing, {} hushed), {} juvenile(s), {} nymph(s), {} egg(s); linger quietly near a singing cricket to listen, sprinting hushes the chorus",
                    self.cricket.display_state(),
                    self.cricket.adults,
                    self.cricket.singing,
                    self.cricket.hushed_count,
                    self.cricket.juveniles,
                    self.cricket.nymphs,
                    self.cricket.eggs,
                )
            } else {
                "Cricket view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Cricket: chorus marks {} (@ toggles; eggs hatch nymphs, crickets sing at dusk, quiet company listens).",
                if view { "shown" } else { "hushed" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Cricket tick (see `cricket.rs`): the lifecycle
    /// and chorus over the final flora, water, and
    /// Thermal Engine air. Runs after hedgehog,
    /// before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every cricket event narrated"
    )]
    pub fn update_cricket(&mut self) {
        if self.state != GameState::Playing
            || !CricketEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_cricket();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = CricketFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.cricket.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            self.thermal.mean_ambient_milli(),
            &fields,
        );
        // A fresh song trail under the head is calm,
        // easy going.
        if self.cricket.head_song >= CRICKET_SONG_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                CricketEvent::Matured {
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
                            format!("🦗 +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Cricket {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Cricket,
                        if witnessed {
                            format!(
                                "A {} sang its first song beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} sang its first song somewhere in the warm grass",
                                species.name()
                            )
                        },
                    );
                },
                CricketEvent::Chorus { singing } => {
                    self.emit_audio(AudioEvent::Cricket {
                        moment: 0,
                        detail: u8::try_from(singing.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦗 CHORUS".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Cricket,
                        format!(
                            "A chorus of {singing} crickets sings in the warm grass; linger quietly near one to listen"
                        ),
                    );
                },
                CricketEvent::Listen {
                    species,
                    singing,
                    points,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Cricket {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦗 LISTEN +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Cricket,
                        format!(
                            "You listened to the {}, +{points} points ({singing} singing, {total} listen(s) this run)",
                            species.name()
                        ),
                    );
                },
                CricketEvent::Hush { count } => {
                    self.emit_audio(AudioEvent::Cricket {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Cricket,
                        format!(
                            "Sprinting hushed {count} cricket(s) mid-chirp; the chorus stops"
                        ),
                    );
                },
                CricketEvent::Silent { count } => {
                    self.emit_audio(AudioEvent::Cricket {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Cricket,
                        format!(
                            "{count} cricket(s) fall silent as the cold takes the meadow"
                        ),
                    );
                },
                CricketEvent::Born { .. }
                | CricketEvent::Molted { .. } => {},
            }
        }
    }
}
