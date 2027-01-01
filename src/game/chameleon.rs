//! Chameleon Engine: the canopy finally
//! changes colour.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): pangolins, platypuses, and
//! armadillos all slept through the day
//! line, and `chameleon` appeared in no
//! engine. Nothing perched in the flora
//! and vanished into it, nothing watched
//! you with one eye while aiming with the
//! other, no tongue struck faster than
//! the eye from a still branch, and the
//! daylight canopy — while every nocturnal
//! engine slept — was empty.
//!
//! The Chameleon Engine puts the canopy in:
//!
//! * **Diurnal, ectothermic, perch-bound.**
//!   Chameleons work the bright day hardest,
//!   bask at dawn to warm up, wind down at
//!   dusk, and sleep pale on a branch all
//!   night. Frost and cold fronts shut the
//!   canopy down, and the recovery outlasts
//!   the front: a cold lizard does not
//!   bounce back the tick the weather lifts.
//! * **Camouflage is a state, not a sprite.**
//!   A still chameleon on a good perch
//!   slowly matches the leaves around it —
//!   its colour literally blends toward the
//!   flora green as its camouflage builds —
//!   and moving, or being flushed, breaks
//!   the match. A flushed chameleon flashes
//!   bright stress colours, drops its
//!   camouflage to nothing, and rocks away
//!   down the branch. Crowd it, or sprint
//!   past it, and that is what you get:
//!   poking pays nothing, ever.
//! * **Two eyes, two jobs.** One eye tracks
//!   the player, the other locks onto an
//!   insect swarm near the perch. Stay two
//!   to four cells off, not sprinting, while
//!   it aims, and you are *witnessing the
//!   strike*: when the tongue finally fires
//!   — faster than the eye, depleting the
//!   swarm — a witnessed strike pays points,
//!   one paid strike per long while so the
//!   branch cannot be farmed. The swarm is
//!   a larder, not a prop: strikes thin it
//!   until the chameleon moves on, and a
//!   rested swarm slowly recovers.
//! * **Eggs in the soil, not pups on a tail.**
//!   A female climbs down and buries a
//!   clutch in moist soil; eggs hatch into
//!   hatchlings that climb, grow into
//!   juveniles, and finally perch as adults.
//!   Witness one growing up beside you and
//!   it pays. Shed skins linger on branches
//!   (soft going: a little stamina back),
//!   and three or more perched out together
//!   is a canopy gathering worth announcing
//!   — they are solitary, so it is rare.
//! * **Visible.** Adults, juveniles,
//!   hatchlings, buried eggs, the aiming
//!   eye, the flushed flash, perches, insect
//!   swarms, and shed skins paint in
//!   terminal, web, and screenshot; F14
//!   toggles them (F1-F13 are all taken),
//!   and the HUD segment reports the
//!   population by stage and how many are
//!   out, aiming, and flushed.
//!
//! Pure arithmetic over flora density and
//! moisture, water depth, flame, sun phase,
//! and front: the same day always perches
//! the same chameleons, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most chameleons (all stages) alive at once.
pub const CHAMELEON_POPULATION_CAP: usize = 16;
/// Most adults on the board at once.
pub const CHAMELEON_ADULT_CAP: usize = 6;
/// Ticks an egg incubates in the soil.
pub const CHAMELEON_EGG_TICKS: u32 = 900;
/// Ticks a hatchling grows before it is a juvenile.
pub const CHAMELEON_HATCHLING_TICKS: u32 = 600;
/// Ticks a juvenile grows before it is an adult.
pub const CHAMELEON_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const CHAMELEON_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell branch steps: unhurried.
pub const CHAMELEON_STEP_TICKS: u64 = 6;
/// Aim ticks before the tongue fires.
pub const CHAMELEON_AIM_TICKS: u32 = 40;
/// Witness ticks two-to-four cells from an
/// aiming chameleon that earn the payout
/// when the tongue fires.
pub const CHAMELEON_WATCH_TICKS: u32 = 25;
/// Chameleons perched out together that make
/// a canopy gathering.
pub const CHAMELEON_GATHERING_MIN: u32 = 3;
/// Ticks between gathering announcements.
pub const CHAMELEON_GATHERING_COOLDOWN: u32 = 900;
/// Ticks a flushed chameleon flashes stress
/// colours before it can settle again.
pub const CHAMELEON_FLUSH_TICKS: u32 = 90;
/// Ticks after settling before it can flush
/// again: the flash is not a loop.
pub const CHAMELEON_FLUSH_COOLDOWN: u32 = 300;
/// Shed-skin strength that rewards the head.
pub const CHAMELEON_SHED_MIN: u8 = 4;
/// Flora density worth perching in.
pub const CHAMELEON_PERCH_DENSITY_MIN: u8 = 4;
/// Strongest habitat / perch / swarm a cell holds.
pub const CHAMELEON_MAX: u8 = 9;
/// Swarm strength worth aiming at.
pub const CHAMELEON_SWARM_AIM_MIN: u8 = 4;
/// Swarm strength below which a hunter gives
/// up and moves on.
pub const CHAMELEON_SWARM_THIN: u8 = 2;
/// Most insect swarms standing at once.
pub const CHAMELEON_SWARM_CAP: u32 = 10;
/// Most perches standing at once.
pub const CHAMELEON_PERCH_CAP: u32 = 12;
/// Perch strength that counts underfoot.
pub const CHAMELEON_PERCH_MIN: u8 = 4;
/// Base points for one witnessed strike,
/// before species and gathering scaling.
pub const CHAMELEON_STRIKE_POINTS: u32 = 10;
/// Ticks between paid strikes: manners, not farming.
pub const CHAMELEON_PAID_COOLDOWN: u32 = 900;
/// Ticks of torpor recovery after frost
/// lifts before the canopy works again.
pub const CHAMELEON_TORPOR_RECOVERY: u32 = 500;
/// Ticks of torpor recovery after a cold front.
pub const CHAMELEON_COLD_RECOVERY: u32 = 150;
/// Ticks in one breeding season of the
/// four-season cycle (the first quarter).
pub const CHAMELEON_BREEDING_TICKS: u64 = 1_800;
/// Camouflage a perfectly matched adult holds.
pub const CHAMELEON_CAMO_MAX: u8 = 9;

/// The five chameleons of the canopy,
/// common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum ChameleonSpecies {
    #[default]
    Veiled,
    Panther,
    Jacksons,
    Carpet,
    Leaf,
}

impl ChameleonSpecies {
    pub const ALL: [Self; 5] = [
        Self::Veiled,
        Self::Panther,
        Self::Jacksons,
        Self::Carpet,
        Self::Leaf,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Veiled => "veiled chameleon",
            Self::Panther => "panther chameleon",
            Self::Jacksons => "Jackson's chameleon",
            Self::Carpet => "carpet chameleon",
            Self::Leaf => "leaf chameleon",
        }
    }

    /// Display colour (r, g, b) at full stress
    /// flash: the colours it cannot hide.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Veiled => (90, 200, 110),
            Self::Panther => (60, 160, 220),
            Self::Jacksons => (120, 210, 90),
            Self::Carpet => (220, 170, 60),
            Self::Leaf => (170, 140, 90),
        }
    }

    /// Tongue-strike pitch as a MIDI-ish note:
    /// the tiny leaf strikes high, the veiled low.
    #[must_use]
    pub const fn tongue_note(self) -> u8 {
        match self {
            Self::Veiled => 58,
            Self::Panther => 64,
            Self::Jacksons => 62,
            Self::Carpet => 68,
            Self::Leaf => 78,
        }
    }

    /// Points one witnessed strike of this
    /// species earns before gathering scaling.
    #[must_use]
    pub const fn strike_points(self) -> u32 {
        match self {
            Self::Veiled => 6,
            Self::Panther => 10,
            Self::Jacksons => 9,
            Self::Carpet => 12,
            Self::Leaf => 20,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.strike_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Leaf,
            1..=3 => Self::Carpet,
            4..=7 => Self::Jacksons,
            8..=12 => Self::Panther,
            _ => Self::Veiled,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum ChameleonStage {
    #[default]
    Egg,
    Hatchling,
    Juvenile,
    Adult,
}

impl ChameleonStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg",
            Self::Hatchling => "hatchling",
            Self::Juvenile => "juvenile",
            Self::Adult => "chameleon",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Chameleon {
    pub pos: Point,
    pub species: ChameleonSpecies,
    pub stage: ChameleonStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: only
    /// females bury clutches.
    pub male: bool,
    /// Camouflage match, 0 (flashing) to
    /// `CHAMELEON_CAMO_MAX` (gone into the leaves).
    pub camo: u8,
    /// Ticks spent aiming at a swarm so far
    /// (0 = not aiming).
    pub aim_ticks: u32,
    /// Witness ticks the head has kept two to
    /// four cells away inside this aim.
    pub watch_ticks: u32,
    /// Ticks left flashing stress colours
    /// after a flush (0 = settled).
    pub flush_ticks: u32,
    /// Ticks until it can flush again.
    pub flush_cooldown_ind: u32,
    /// Belly load gathered from strikes.
    pub belly: u8,
}

/// Landscape snapshots one chameleon tick reads.
#[derive(Clone, Copy)]
pub struct ChameleonFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl ChameleonFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Canopy strength of one cell.
///
/// Dense flora to perch in and vanish into,
/// some moisture for the insects, no
/// standing water to speak of. Deep water,
/// flame, and bare dust are nothing to it.
#[must_use]
pub fn chameleon_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = i32::from(density) * 2 / 3
        + i32::from(moisture) / 3
        + if depth == 1 { -2 } else { 1 };
    u8::try_from(score.clamp(0, i32::from(CHAMELEON_MAX)))
        .unwrap_or(CHAMELEON_MAX)
}

/// How readily the canopy works, permille.
///
/// Bright day brings everyone out, dawn is
/// for basking warm, dusk winds them down,
/// night is pale sleep on the branch.
/// Frost shuts an ectotherm down entirely;
/// heat, within reason, is a friend.
#[must_use]
pub const fn chameleon_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Bloom => 1_000,
        Front::Heatwave => 950,
        Front::Clear => 900,
        Front::LeafFall => 700,
        Front::Fog => 600,
        Front::Rain => 400,
        Front::Gale => 350,
        Front::Storm => 200,
        Front::Snowfall => 80,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Day => 1_000,
        SunPhase::Dawn => 650,
        SunPhase::Dusk => 450,
        SunPhase::Night => 40,
    };
    front_share * phase_share / 1_000
}

/// Whether the head is close enough to flush
/// a perched chameleon.
///
/// Crowding always flushes; sprinting past
/// within three cells flushes too — one eye
/// was watching you the whole time. A quiet
/// player two cells off, not sprinting, is
/// tolerated and can witness the strike.
#[must_use]
pub const fn chameleon_flushes(
    dist: u32,
    sprinting: bool,
) -> bool {
    dist <= 1 || (sprinting && dist <= 3)
}

/// Something the chameleon engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChameleonEvent {
    /// A clutch was buried in the soil.
    Clutch { species: ChameleonSpecies },
    /// An egg hatched.
    Hatched { species: ChameleonSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: ChameleonSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Three or more solitary chameleons
    /// perched out in the canopy at once.
    Gathering { perched: u32 },
    /// A witnessed tongue strike paid.
    Struck {
        species: ChameleonSpecies,
        perched: u32,
        points: u32,
        total: u32,
    },
    /// The tongue fired, unwitnessed or unpaid.
    Strike { species: ChameleonSpecies },
    /// Startled chameleons flashed and fled.
    Flushed { count: u32 },
    /// A flushed chameleon settled again.
    Settled { species: ChameleonSpecies },
    /// A swarm ran thin under the tongue.
    SwarmThinned { species: ChameleonSpecies },
    /// Cold sent the canopy into torpor.
    Torpor { count: u32 },
    /// The head crossed a shed skin.
    ShedHit { strength: u8 },
}

/// The canopy's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gathering/watch latches, like neighbouring engines"
)]
#[serde(default)]
pub struct ChameleonEngine {
    /// Chameleon marks visible (F14 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Canopy strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Perch (branch) strength per cell:
    /// seeded on dense flora, slowly worn.
    pub perches: Vec<u8>,
    /// Insect swarm strength per cell:
    /// depleted by tongue strikes, recovering
    /// slowly when rested.
    pub swarms: Vec<u8>,
    /// Shed-skin strength per cell, fading
    /// only very slowly.
    pub sheds: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Chameleon>,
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
    pub hatchlings: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Chameleons currently perched out.
    pub perched: u32,
    /// Chameleons currently aiming.
    pub aiming_count: u32,
    /// Chameleons currently flushed.
    pub flushed_count: u32,
    /// Mean camouflage of perched adults.
    pub mean_camo: u32,
    /// Ticks of torpor recovery left: the
    /// canopy stays shut until it runs out,
    /// however kind the day turns.
    pub torpor_recovery: u32,
    /// Whether a strike is being witnessed
    /// beside the head.
    pub watching: bool,
    /// Shed-skin strength under the head.
    pub head_shed: u8,
    /// Swarm strength under the head.
    pub head_swarm: u8,
    /// Perch strength under the head.
    pub head_perch: u8,
    /// Perch cells as of the last tick.
    pub perch_cells: u32,
    /// Swarm cells as of the last tick.
    pub swarm_cells: u32,
    /// Canopy cells as of the last tick.
    pub habitat_cells: u32,
    /// Shed-skin cells as of the last tick.
    pub shed_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub clutches: u32,
    pub hatched: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub basks: u32,
    pub steps: u32,
    pub gatherings: u32,
    pub strikes: u32,
    pub witnessed_strikes: u32,
    pub strike_points: u32,
    pub flushes: u32,
    pub startled: u32,
    pub settles: u32,
    pub torpors: u32,
    pub shed_ticks: u32,
    pub swarm_ticks: u32,
    pub perch_ticks: u32,
    pub swarm_thinnings: u32,
    pub peak_aiming: u32,
    pub peak_flushed: u32,
    pub peak_adults: u32,
    pub peak_perched: u32,
    pub peak_population: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    flush_cooldown: u32,
    /// Anti-farm gate: one paid strike per
    /// long while, however many aim.
    strike_gate: u32,
    was_out: bool,
    was_on_shed: bool,
}

impl Default for ChameleonEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            perches: Vec::new(),
            swarms: Vec::new(),
            sheds: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Day,
            activity: 0,
            eggs: 0,
            hatchlings: 0,
            juveniles: 0,
            adults: 0,
            perched: 0,
            aiming_count: 0,
            flushed_count: 0,
            mean_camo: 0,
            torpor_recovery: 0,
            watching: false,
            head_shed: 0,
            head_swarm: 0,
            head_perch: 0,
            perch_cells: 0,
            swarm_cells: 0,
            habitat_cells: 0,
            shed_cells: 0,
            ticks: 0,
            clutches: 0,
            hatched: 0,
            matured: 0,
            witnessed: 0,
            basks: 0,
            steps: 0,
            gatherings: 0,
            strikes: 0,
            witnessed_strikes: 0,
            strike_points: 0,
            flushes: 0,
            startled: 0,
            settles: 0,
            torpors: 0,
            shed_ticks: 0,
            swarm_ticks: 0,
            perch_ticks: 0,
            swarm_thinnings: 0,
            peak_aiming: 0,
            peak_flushed: 0,
            peak_adults: 0,
            peak_perched: 0,
            peak_population: 0,
            toggles: 0,
            gathering_cooldown: 0,
            flush_cooldown: 0,
            strike_gate: 0,
            was_out: false,
            was_on_shed: false,
        }
    }
}

/// Deterministic cell hash: same day, same chameleons.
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

impl ChameleonEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding
    /// population re-seeded on the next tick's
    /// real canopy.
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
        self.perches = vec![0; cells];
        self.swarms = vec![0; cells];
        self.sheds = vec![0; cells];
    }

    /// Whether the fields are sized yet
    /// (renderers skip the marks until the first
    /// reset/tick).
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
    pub fn perch_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.perches.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn swarm_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.swarms.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn shed_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.sheds.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, and any flushed flash —
    /// camouflage is the point, so a matched
    /// juvenile does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == ChameleonStage::Adult || s.flush_ticks > 0
        })
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches — when
    /// they let it).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Chameleon> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                ChameleonStage::Adult => 3,
                ChameleonStage::Juvenile => 2,
                ChameleonStage::Hatchling => 1,
                ChameleonStage::Egg => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests). A staged adult is female, so
    /// she can bury a clutch; use `add_sexed`
    /// for a male.
    pub fn add(
        &mut self,
        pos: Point,
        species: ChameleonSpecies,
        stage: ChameleonStage,
    ) {
        self.add_sexed(pos, species, stage, false);
    }

    /// Stage an individual of a chosen sex.
    pub fn add_sexed(
        &mut self,
        pos: Point,
        species: ChameleonSpecies,
        stage: ChameleonStage,
        male: bool,
    ) {
        if self.population.len() < CHAMELEON_POPULATION_CAP {
            self.population.push(Chameleon {
                pos,
                species,
                stage,
                male,
                ..Chameleon::default()
            });
        }
        self.generated = true;
    }

    /// Stage an insect swarm directly (staged playtests).
    pub fn add_swarm(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.swarms.get_mut(idx))
        {
            *cell = strength.min(CHAMELEON_MAX);
        }
        self.generated = true;
    }

    /// Stage a perch directly (staged playtests).
    pub fn add_perch(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.perches.get_mut(idx))
        {
            *cell = strength.min(CHAMELEON_MAX);
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when a female may bury a clutch.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / CHAMELEON_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &ChameleonFields<'_>, idx: usize) -> u8 {
        chameleon_habitat_strength(
            ChameleonFields::get(fields.depth, idx),
            ChameleonFields::get(fields.moisture, idx),
            ChameleonFields::get(fields.density, idx),
            ChameleonFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population, its
    /// perches, and its swarms from the real
    /// canopy: adults and juveniles on the
    /// dense flora, hatchlings climbing, eggs
    /// buried in the soil below, perches and
    /// swarms spaced apart — every stage
    /// already in progress so the lifecycle is
    /// visible from the first minute. On a
    /// bare board the densest flora stands in.
    fn seed_population(&mut self, fields: &ChameleonFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        ChameleonFields::get(fields.density, idx)
                            .saturating_add(
                                ChameleonFields::get(
                                    fields.moisture,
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
                cell_hash(self.seed, point.x, point.y, 0x0C40),
            )
        });
        // Perches and swarms first: spaced
        // branches and insect clouds the
        // founders will hunt between.
        let mut perch_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if perch_points.len()
                >= usize::try_from(CHAMELEON_PERCH_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if perch_points
                .iter()
                .any(|&m| manhattan(m, point) < 5)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C41);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_perch(point, strength);
            perch_points.push(point);
        }
        let mut swarm_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if swarm_points.len()
                >= usize::try_from(CHAMELEON_SWARM_CAP).unwrap_or(10)
            {
                break;
            }
            let point = self.point_of(idx);
            if swarm_points
                .iter()
                .any(|&m| manhattan(m, point) < 6)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C42);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_swarm(point, strength);
            swarm_points.push(point);
        }
        let stages = [
            (ChameleonStage::Adult, 4usize),
            (ChameleonStage::Juvenile, 2),
            (ChameleonStage::Hatchling, 2),
            (ChameleonStage::Egg, 2),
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
                    .any(|s| manhattan(s.pos, point) < 5)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x0C43);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Chameleon {
                    pos: point,
                    species: ChameleonSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    male: roll & 1 == 0,
                    camo: 4,
                    ..Chameleon::default()
                });
                placed += 1;
            }
        }
    }
}

impl ChameleonEngine {
    fn lay_shed(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.sheds.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(CHAMELEON_MAX));
        }
    }

    /// Whether this chameleon is perched out
    /// right now: grown past the egg, not
    /// flushed, and the day kind.
    const fn is_perched(&self, chameleon: &Chameleon) -> bool {
        matches!(
            chameleon.stage,
            ChameleonStage::Hatchling
                | ChameleonStage::Juvenile
                | ChameleonStage::Adult
        ) && chameleon.flush_ticks == 0
            && self.activity >= 300
    }

    /// Best swarm strength within tongue range
    /// (two cells) of a perch, and its cell.
    fn swarm_near(&self, pos: Point) -> Option<(Point, u8)> {
        let mut best: Option<(Point, u8)> = None;
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                if dx.abs() + dy.abs() > 2 {
                    continue;
                }
                let (Ok(nx), Ok(ny)) = (
                    u16::try_from(i32::from(pos.x) + dx),
                    u16::try_from(i32::from(pos.y) + dy),
                ) else {
                    continue;
                };
                let point = Point { x: nx, y: ny };
                let strength = self.swarm_at(point);
                if strength >= CHAMELEON_SWARM_AIM_MIN
                    && best.is_none_or(|(_, s)| strength > s)
                {
                    best = Some((point, strength));
                }
            }
        }
        best
    }

    /// One chameleon tick: refresh the canopy,
    /// age every stage, bask / aim / strike /
    /// flush, fade the fields. Deterministic
    /// throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: canopy, lifecycle, camo, aim, strike, flush"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &ChameleonFields<'_>,
    ) -> Vec<ChameleonEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = chameleon_activity_permille(phase, front);
        // Cold torpor: frost shuts the canopy
        // down, a snowfall chills it, and the
        // recovery outlasts the front by a
        // long while.
        if front == Front::Frost {
            self.torpor_recovery = CHAMELEON_TORPOR_RECOVERY;
        } else if front == Front::Snowfall {
            self.torpor_recovery =
                self.torpor_recovery.max(CHAMELEON_COLD_RECOVERY);
        } else if self.torpor_recovery > 0 {
            self.torpor_recovery =
                self.torpor_recovery.saturating_sub(1);
            self.activity = self.activity.min(100);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the canopy.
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
        self.gathering_cooldown =
            self.gathering_cooldown.saturating_sub(1);
        self.flush_cooldown = self.flush_cooldown.saturating_sub(1);
        self.strike_gate = self.strike_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // The flush: crowd it, or sprint past
        // it, and the camouflage breaks — bright
        // stress colours, aim abandoned, rocking
        // away down the branch. One eye was
        // watching you the whole time.
        let mut flushing_now = 0u32;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut chameleon = self.population[i];
                if chameleon.stage == ChameleonStage::Egg
                    || chameleon.flush_ticks > 0
                    || chameleon.flush_cooldown_ind > 0
                {
                    continue;
                }
                let dist = manhattan(chameleon.pos, head);
                if chameleon_flushes(dist, sprinting) {
                    chameleon.flush_ticks = CHAMELEON_FLUSH_TICKS;
                    chameleon.camo = 0;
                    chameleon.aim_ticks = 0;
                    chameleon.watch_ticks = 0;
                    flushing_now = flushing_now.saturating_add(1);
                }
                self.population[i] = chameleon;
            }
            if flushing_now > 0 {
                self.startled =
                    self.startled.saturating_add(flushing_now);
                if self.flush_cooldown == 0 {
                    self.flushes = self.flushes.saturating_add(1);
                    self.flush_cooldown = 240;
                    events.push(ChameleonEvent::Flushed {
                        count: flushing_now,
                    });
                }
            }
        }

        // Lifecycle and canopy behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == ChameleonStage::Adult)
            .count();
        let mut newborns: Vec<Chameleon> = Vec::new();
        self.watching = false;
        for i in 0..self.population.len() {
            let mut chameleon = self.population[i];
            chameleon.age = chameleon.age.saturating_add(1);
            chameleon.flush_cooldown_ind =
                chameleon.flush_cooldown_ind.saturating_sub(1);
            let idx = self.index(chameleon.pos).unwrap_or(0);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                chameleon.pos.x,
                chameleon.pos.y,
                0x0C40 + u64::try_from(i).unwrap_or(0),
            );
            // The flush runs its course: flashing,
            // rocking away from the head, then
            // settling back into the leaves.
            if chameleon.flush_ticks > 0 {
                chameleon.flush_ticks -= 1;
                if chameleon.flush_ticks == 0 {
                    chameleon.flush_cooldown_ind =
                        CHAMELEON_FLUSH_COOLDOWN;
                    self.settles = self.settles.saturating_add(1);
                    events.push(ChameleonEvent::Settled {
                        species: chameleon.species,
                    });
                } else if self.ticks.is_multiple_of(3) {
                    let from = chameleon.pos;
                    chameleon.pos =
                        self.step_away(chameleon.pos, head, fields);
                    if chameleon.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                }
            }
            match chameleon.stage {
                ChameleonStage::Egg => {
                    if chameleon.age >= CHAMELEON_EGG_TICKS {
                        chameleon.stage = ChameleonStage::Hatchling;
                        chameleon.age = 0;
                        chameleon.camo = 2;
                        self.hatched = self.hatched.saturating_add(1);
                        events.push(ChameleonEvent::Hatched {
                            species: chameleon.species,
                        });
                    }
                },
                ChameleonStage::Hatchling => {
                    if chameleon.age >= CHAMELEON_HATCHLING_TICKS {
                        chameleon.stage = ChameleonStage::Juvenile;
                        chameleon.age = 0;
                    }
                },
                ChameleonStage::Juvenile => {
                    if chameleon.age >= CHAMELEON_JUVENILE_TICKS
                        && adults_now < CHAMELEON_ADULT_CAP
                    {
                        chameleon.stage = ChameleonStage::Adult;
                        chameleon.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(chameleon.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            chameleon.species.mature_points()
                        } else {
                            0
                        };
                        events.push(ChameleonEvent::Matured {
                            species: chameleon.species,
                            witnessed,
                            points,
                        });
                    }
                },
                ChameleonStage::Adult => {},
            }
            // Basking at dawn: the ectotherm
            // warms up before it hunts.
            if phase == SunPhase::Dawn
                && self.is_perched(&chameleon)
                && roll.is_multiple_of(120)
            {
                self.basks = self.basks.saturating_add(1);
            }
            // Camouflage: stillness on a good
            // perch matches the leaves, tick by
            // tick; the cap is the perch itself.
            if self.is_perched(&chameleon)
                && chameleon.aim_ticks == 0
                && self.ticks.is_multiple_of(6)
            {
                let cap = self
                    .habitat_at(chameleon.pos)
                    .max(self.perch_at(chameleon.pos))
                    .min(CHAMELEON_CAMO_MAX);
                if chameleon.camo < cap {
                    chameleon.camo += 1;
                }
            }
            // The aim and the strike: one eye on
            // the swarm, one eye on you. Witness
            // ticks build two to four cells off,
            // not sprinting; the tongue fires at
            // full aim and thins the swarm.
            if matches!(
                chameleon.stage,
                ChameleonStage::Juvenile | ChameleonStage::Adult
            ) && self.is_perched(&chameleon)
            {
                if let Some((swarm_pos, _)) =
                    self.swarm_near(chameleon.pos)
                {
                    chameleon.aim_ticks =
                        chameleon.aim_ticks.saturating_add(1);
                    let dist = manhattan(chameleon.pos, head);
                    if !sprinting && (2..=4).contains(&dist) {
                        chameleon.watch_ticks = chameleon
                            .watch_ticks
                            .saturating_add(1)
                            .min(CHAMELEON_WATCH_TICKS * 2);
                        self.watching = true;
                    }
                    if chameleon.aim_ticks >= CHAMELEON_AIM_TICKS {
                        chameleon.aim_ticks = 0;
                        self.strikes =
                            self.strikes.saturating_add(1);
                        chameleon.belly =
                            chameleon.belly.saturating_add(1).min(9);
                        if let Some(cell) = self
                            .index(swarm_pos)
                            .and_then(|at| self.swarms.get_mut(at))
                        {
                            *cell = cell.saturating_sub(2);
                        }
                        let witnessed = chameleon.watch_ticks
                            >= CHAMELEON_WATCH_TICKS;
                        if witnessed && self.strike_gate == 0 {
                            self.strike_gate =
                                CHAMELEON_PAID_COOLDOWN;
                            let day_bonus = u32::from(
                                self.phase == SunPhase::Day
                                    && self.activity >= 850,
                            ) * 4;
                            let points = CHAMELEON_STRIKE_POINTS
                                + chameleon.species.strike_points()
                                + self
                                    .perched
                                    .min(6)
                                    .saturating_sub(1)
                                + day_bonus;
                            self.witnessed_strikes =
                                self.witnessed_strikes
                                    .saturating_add(1);
                            self.strike_points = self
                                .strike_points
                                .saturating_add(points);
                            events.push(ChameleonEvent::Struck {
                                species: chameleon.species,
                                perched: self.perched,
                                points,
                                total: self.witnessed_strikes,
                            });
                        } else {
                            events.push(ChameleonEvent::Strike {
                                species: chameleon.species,
                            });
                        }
                        chameleon.watch_ticks = 0;
                        if self.swarm_at(swarm_pos)
                            < CHAMELEON_SWARM_THIN
                        {
                            self.swarm_thinnings =
                                self.swarm_thinnings
                                    .saturating_add(1);
                            events.push(
                                ChameleonEvent::SwarmThinned {
                                    species: chameleon.species,
                                },
                            );
                        }
                    }
                } else {
                    chameleon.aim_ticks = 0;
                    chameleon.watch_ticks = 0;
                }
            }
            // Branch steps: a sit-and-wait hunter
            // mostly does not move — stillness is
            // the camouflage. Only with no swarm
            // in tongue range does it rock, one
            // slow cell every few ticks, toward
            // better canopy, breaking the match a
            // little, now and then shedding skin.
            if self.is_perched(&chameleon)
                && chameleon.aim_ticks == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % CHAMELEON_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(CHAMELEON_STEP_TICKS)
                    && self.swarm_near(chameleon.pos).is_none()
                    && roll.is_multiple_of(3)
                {
                    let from = chameleon.pos;
                    chameleon.pos =
                        self.step_toward(chameleon.pos, fields, roll);
                    if chameleon.pos != from {
                        self.steps = self.steps.saturating_add(1);
                        chameleon.camo =
                            chameleon.camo.saturating_sub(2);
                    }
                }
                if chameleon.stage == ChameleonStage::Adult
                    && roll.is_multiple_of(900)
                {
                    self.lay_shed(chameleon.pos, 9);
                }
                // A female buries a clutch in
                // moist soil in breeding season,
                // well away from any other egg:
                // solitary, and the soil keeps them.
                if chameleon.stage == ChameleonStage::Adult
                    && !chameleon.male
                    && self.breeding_season()
                    && ChameleonFields::get(fields.moisture, idx)
                        >= 3
                    && roll.is_multiple_of(800)
                    && self.population.len() + newborns.len()
                        < CHAMELEON_POPULATION_CAP
                    && !self.population.iter().any(|other| {
                        other.stage == ChameleonStage::Egg
                            && manhattan(other.pos, chameleon.pos)
                                < 6
                    })
                {
                    newborns.push(Chameleon {
                        pos: chameleon.pos,
                        species: chameleon.species,
                        stage: ChameleonStage::Egg,
                        male: roll & 1 == 0,
                        ..Chameleon::default()
                    });
                    self.clutches = self.clutches.saturating_add(1);
                    events.push(ChameleonEvent::Clutch {
                        species: chameleon.species,
                    });
                }
            }
            self.population[i] = chameleon;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the canopy.
        self.population.retain(|s| {
            s.stage != ChameleonStage::Adult
                || s.age < CHAMELEON_ADULT_TICKS
        });

        // Counts and the canopy gathering.
        self.eggs = 0;
        self.hatchlings = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.perched = 0;
        self.aiming_count = 0;
        self.flushed_count = 0;
        let mut camo_sum = 0u32;
        let mut camo_n = 0u32;
        for chameleon in &self.population {
            match chameleon.stage {
                ChameleonStage::Egg => self.eggs += 1,
                ChameleonStage::Hatchling => self.hatchlings += 1,
                ChameleonStage::Juvenile => self.juveniles += 1,
                ChameleonStage::Adult => self.adults += 1,
            }
            if chameleon.stage != ChameleonStage::Egg {
                if self.is_perched(chameleon) {
                    self.perched += 1;
                }
                if chameleon.aim_ticks > 0 {
                    self.aiming_count += 1;
                }
                if chameleon.flush_ticks > 0 {
                    self.flushed_count += 1;
                }
                if chameleon.stage == ChameleonStage::Adult {
                    camo_sum += u32::from(chameleon.camo);
                    camo_n += 1;
                }
            }
        }
        self.mean_camo = camo_sum.checked_div(camo_n).unwrap_or(0);
        if self.perched >= CHAMELEON_GATHERING_MIN
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = CHAMELEON_GATHERING_COOLDOWN;
            events.push(ChameleonEvent::Gathering {
                perched: self.perched,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(ChameleonEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.perched > 0;

        // Shed skins fade slowly, a rested swarm
        // slowly recovers, perches wear slower
        // still. None spread.
        if self.ticks.is_multiple_of(160) {
            for idx in 0..self.cells() {
                if self.swarms.get(idx).copied().unwrap_or(0) > 0
                    && self.swarms.get(idx).copied().unwrap_or(0)
                        < CHAMELEON_MAX
                    && self.habitat.get(idx).copied().unwrap_or(0)
                        >= 3
                    && let Some(cell) = self.swarms.get_mut(idx)
                {
                    *cell = cell.saturating_add(1);
                }
            }
        }
        if self.ticks.is_multiple_of(256) {
            for cell in &mut self.sheds {
                *cell = cell.saturating_sub(1);
            }
        }
        self.perch_cells = 0;
        for &cell in &self.perches {
            if cell >= CHAMELEON_PERCH_MIN {
                self.perch_cells = self.perch_cells.saturating_add(1);
            }
        }
        self.swarm_cells = 0;
        for &cell in &self.swarms {
            if cell >= CHAMELEON_SWARM_AIM_MIN {
                self.swarm_cells = self.swarm_cells.saturating_add(1);
            }
        }
        self.shed_cells = 0;
        for &cell in &self.sheds {
            if cell >= 3 {
                self.shed_cells = self.shed_cells.saturating_add(1);
            }
        }
        self.head_shed = self.shed_at(head);
        if self.head_shed >= CHAMELEON_SHED_MIN {
            self.shed_ticks = self.shed_ticks.saturating_add(1);
            if !self.was_on_shed {
                events.push(ChameleonEvent::ShedHit {
                    strength: self.head_shed,
                });
            }
            self.was_on_shed = true;
        } else {
            self.was_on_shed = false;
        }
        self.head_swarm = self.swarm_at(head);
        if self.head_swarm >= CHAMELEON_SWARM_AIM_MIN {
            self.swarm_ticks = self.swarm_ticks.saturating_add(1);
        }
        self.head_perch = self.perch_at(head);
        if self.head_perch >= CHAMELEON_PERCH_MIN {
            self.perch_ticks = self.perch_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_perched = self.peak_perched.max(self.perched);
        self.peak_aiming = self.peak_aiming.max(self.aiming_count);
        self.peak_flushed =
            self.peak_flushed.max(self.flushed_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward better canopy
    /// and richer swarms, hash-jittered so
    /// the branches do not move in lockstep.
    /// Never into deep water or flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &ChameleonFields<'_>,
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
            if ChameleonFields::get(fields.flame, idx) > 0
                || ChameleonFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx)) * 3
                + i64::from(self.swarm_at(point)) * 2
                + i64::from(self.perch_at(point))
                + jitter;
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One rocking step away from the head
    /// while flushed. Never into deep water
    /// or flame.
    fn step_away(
        &self,
        from: Point,
        head: Point,
        fields: &ChameleonFields<'_>,
    ) -> Point {
        let mut best = from;
        let mut best_dist = manhattan(from, head);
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
            if ChameleonFields::get(fields.flame, idx) > 0
                || ChameleonFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let dist = manhattan(point, head);
            if dist > best_dist {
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
            return "cold torpor";
        }
        if self.activity < 150 {
            return "asleep pale on the branch";
        }
        if self.flushed_count > 0 {
            return "flushed bright";
        }
        if self.aiming_count > 0 && self.watching {
            return "aiming under your watch";
        }
        if self.aiming_count > 0 {
            return "one eye aiming";
        }
        if self.perched >= CHAMELEON_GATHERING_MIN {
            return "sharing the canopy";
        }
        if self.perched > 0 && self.mean_camo >= 6 {
            return "gone into the leaves";
        }
        if self.perched > 0 {
            return "perched and matching";
        }
        "waiting for daylight"
    }

    /// Board glyph at a cell: flushed flash
    /// (`◍`) over aiming eye (`⊙`) over adult
    /// (`◑`) over juvenile (`◔`) over
    /// hatchling (`∘`) over egg (`◦`) over
    /// swarm (`⁚`) over perch (`⌒`) over shed
    /// skin (`◠`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.flush_ticks > 0 {
                return Some('◍');
            }
            if s.aim_ticks > 0 {
                return Some('⊙');
            }
            return Some(match s.stage {
                ChameleonStage::Adult => '◑',
                ChameleonStage::Juvenile => '◔',
                ChameleonStage::Hatchling => '∘',
                ChameleonStage::Egg => '◦',
            });
        }
        if self.swarm_at(point) >= CHAMELEON_SWARM_AIM_MIN {
            return Some('⁚');
        }
        if self.perch_at(point) >= CHAMELEON_PERCH_MIN {
            return Some('⌒');
        }
        if self.shed_at(point) >= CHAMELEON_SHED_MIN {
            return Some('◠');
        }
        None
    }

    /// The colour a chameleon actually shows:
    /// its species colour blended toward leaf
    /// green by its camouflage, full flash
    /// when flushed.
    fn shown_color(chameleon: &Chameleon) -> (u8, u8, u8) {
        let (r, g, b) = chameleon.species.color();
        if chameleon.flush_ticks > 0 {
            return (r, g, b);
        }
        let camo = u32::from(chameleon.camo.min(CHAMELEON_CAMO_MAX));
        let blend = |own: u8, leaf: u8| -> u8 {
            let mixed = (u32::from(own) * (9 - camo)
                + u32::from(leaf) * camo)
                / 9;
            u8::try_from(mixed).unwrap_or(own)
        };
        (blend(r, 70), blend(g, 140), blend(b, 70))
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                ChameleonStage::Egg => (225, 215, 190),
                _ => Self::shown_color(&s),
            });
        }
        if self.swarm_at(point) >= CHAMELEON_SWARM_AIM_MIN {
            return Some((200, 190, 120));
        }
        if self.perch_at(point) >= CHAMELEON_PERCH_MIN {
            return Some((110, 85, 55));
        }
        if self.shed_at(point) >= CHAMELEON_SHED_MIN {
            return Some((190, 200, 175));
        }
        None
    }

    /// Web/screenshot wash: shown colour over
    /// a chameleon (fainter the better matched
    /// — camouflage you can see working),
    /// swarm gold, perch brown. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.flush_ticks > 0 {
                return Some((s.species.color(), 0.55));
            }
            let alpha = match s.stage {
                ChameleonStage::Adult => {
                    0.45 - f32::from(s.camo.min(9)) * 0.035
                },
                ChameleonStage::Juvenile => 0.28,
                ChameleonStage::Hatchling => 0.22,
                ChameleonStage::Egg => 0.18,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let swarm = self.swarm_at(point);
        if swarm >= 3 {
            return Some((
                (200, 190, 120),
                f32::from(swarm).mul_add(0.04, 0.04),
            ));
        }
        let perch = self.perch_at(point);
        if perch >= 3 {
            return Some((
                (110, 85, 55),
                f32::from(perch).mul_add(0.045, 0.05),
            ));
        }
        let shed = self.shed_at(point);
        if shed >= 3 {
            return Some((
                (190, 200, 175),
                f32::from(shed).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "chameleon {} · {} adult · {} out · {} aiming · {} flushed · {} juvenile · {} hatchling · {} egg · camo {} [F14]",
            self.display_state(),
            self.adults,
            self.perched,
            self.aiming_count,
            self.flushed_count,
            self.juveniles,
            self.hatchlings,
            self.eggs,
            self.mean_camo,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_strikes >= 2 && self.gatherings >= 1 {
            "Colour Keeper"
        } else if self.witnessed_strikes >= 2 {
            "Strike Witness"
        } else if self.witnessed_strikes >= 1 {
            "Eye Watcher"
        } else if self.gatherings >= 1 || self.matured >= 2 {
            "Canopy Watcher"
        } else if self.matured >= 1 || self.hatched >= 1 {
            "Perch Spotter"
        } else {
            "Canopy Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "chameleon: {} matured ({} witnessed), {} clutch(es), {} hatched, {} bask(s), {} step(s), {} gathering(s), {} strike(s) ({} witnessed +{} pts), {} flush(es) ({} startled, {} settle(s)), {} swarm thinning(s), {} torpor(s), {} shed tick(s), {} swarm tick(s), {} perch tick(s), peak {} adult / {} out / {} aiming / {} flushed — {}",
            self.matured,
            self.witnessed,
            self.clutches,
            self.hatched,
            self.basks,
            self.steps,
            self.gatherings,
            self.strikes,
            self.witnessed_strikes,
            self.strike_points,
            self.flushes,
            self.startled,
            self.settles,
            self.swarm_thinnings,
            self.torpors,
            self.shed_ticks,
            self.swarm_ticks,
            self.perch_ticks,
            self.peak_adults,
            self.peak_perched,
            self.peak_aiming,
            self.peak_flushed,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// chameleon fields if they are stale.
    pub fn ensure_chameleon(&mut self) {
        self.ensure_pangolin();
        self.chameleon
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the chameleon marks (F14), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_chameleon_view(&mut self) -> bool {
        self.ensure_chameleon();
        let view = self.chameleon.toggle_view();
        self.emit_audio(AudioEvent::Chameleon {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Chameleon,
            if view {
                format!(
                    "Chameleon view on: {}, {} adult(s) ({} out, {} aiming, {} flushed), {} juvenile(s), {} hatchling(s), {} egg(s); one eye watches you while the other aims — witness a tongue strike from two to four cells off and it pays, crowding it flushes bright and pays nothing",
                    self.chameleon.display_state(),
                    self.chameleon.adults,
                    self.chameleon.perched,
                    self.chameleon.aiming_count,
                    self.chameleon.flushed_count,
                    self.chameleon.juveniles,
                    self.chameleon.hatchlings,
                    self.chameleon.eggs,
                )
            } else {
                "Chameleon view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Chameleon: canopy marks {} (F14 toggles; stillness matches the leaves, crowding or sprinting past flushes bright stress colours — witness the strike from two to four cells off, never crowd it).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Chameleon tick (see `chameleon.rs`):
    /// the lifecycle and canopy over the
    /// final flora. Runs after pangolin,
    /// before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every chameleon event narrated"
    )]
    pub fn update_chameleon(&mut self) {
        if self.state != GameState::Playing
            || !ChameleonEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_chameleon();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = ChameleonFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.chameleon.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Shed skins under the head are soft
        // going: a little stamina back.
        if self.chameleon.head_shed >= CHAMELEON_SHED_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                ChameleonEvent::Matured {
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
                            format!("chameleon +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew up somewhere in the leaves",
                                species.name()
                            )
                        },
                    );
                },
                ChameleonEvent::Gathering { perched } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 0,
                        detail: u8::try_from(perched.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "chameleon CANOPY GATHERING".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "{perched} solitary chameleons share the canopy at once"
                        ),
                    );
                },
                ChameleonEvent::Struck {
                    species,
                    perched,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("chameleon STRUCK +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "You witnessed the {}'s tongue strike and it paid, +{points} points ({perched} out, {total} witnessed strike(s) this run)",
                            species.name()
                        ),
                    );
                },
                ChameleonEvent::Strike { species } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 4,
                        detail: species.tongue_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "A {}'s tongue fired faster than the eye and took an insect from the swarm",
                            species.name()
                        ),
                    );
                },
                ChameleonEvent::Flushed { count } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "chameleon FLUSHED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "{count} chameleon(s) flushed bright and rocked away; crowding pays nothing — witness the strike from two to four cells off"
                        ),
                    );
                },
                ChameleonEvent::Settled { species } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "The {} settled and is matching the leaves again",
                            species.name()
                        ),
                    );
                },
                ChameleonEvent::SwarmThinned { species } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "The swarm ran thin under the {}'s tongue; it moves on while the insects recover",
                            species.name()
                        ),
                    );
                },
                ChameleonEvent::ShedHit { strength } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        "You crossed a shed chameleon skin; the papery ground is soft going"
                            .to_string(),
                    );
                },
                ChameleonEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Chameleon {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Chameleon,
                        format!(
                            "{count} chameleon(s) shut down in cold torpor; frost is dangerous for them and recovery is long"
                        ),
                    );
                },
                ChameleonEvent::Clutch { .. }
                | ChameleonEvent::Hatched { .. } => {},
            }
        }
    }
}
