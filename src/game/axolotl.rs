//! Axolotl Engine: the still water finally
//! keeps its gills.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): chameleons owned the bright
//! canopy and platypuses worked the creek,
//! but `axolotl` appeared in no engine.
//! Nothing sat in the still water fanning
//! feathery gills, nothing gulped a snail
//! bed whole from a reedbed, nothing
//! regrew what a startle had cost it, and
//! the dusk pond — while the diurnal
//! engines slept — was empty.
//!
//! The Axolotl Engine puts the pond in:
//!
//! * **Aquatic, crepuscular, reedbed-bound.**
//!   Axolotls work dusk hardest, stay out
//!   through the night, surface at last
//!   light, and rest in the reeds by day.
//!   Frost and heat both shut the pond
//!   down — warm water is as dangerous as
//!   ice — and the recovery outlasts the
//!   front either way.
//! * **Witness the gulp.** An axolotl aims
//!   at a snail/worm bed near its reedbed,
//!   gill flare building as it lines up.
//!   Stay two to four cells off, not
//!   sprinting, while it aims, and when it
//!   finally gulps the bed down the
//!   witnessed gulp pays, one paid gulp
//!   per long while so the pond cannot be
//!   farmed. Crowd it, or sprint past, and
//!   the gills clamp, it darts away, and
//!   poking pays nothing, ever. Beds are a
//!   larder: gulps thin them until the
//!   hunter moves on, rested beds recover.
//! * **Regeneration is a state.** A
//!   startled axolotl loses gill filaments
//!   and regrows them over time in still
//!   water, its colour shifting from pale
//!   regrowth back to its morph. Witness a
//!   regrowth complete beside you and it
//!   pays. Shed gill filaments and slime
//!   traces linger (soft going: a little
//!   stamina back), and three or more out
//!   together is a pond gathering worth
//!   announcing.
//! * **Jelly eggs on reeds, neoteny for
//!   life.** A female lays jelly eggs on
//!   the reeds; they hatch into larvae,
//!   grow into juveniles, and mature into
//!   adults that keep their larval gills
//!   forever. Witness one maturing beside
//!   you and it pays. Five morphs from the
//!   common wildtype to the rare copper.
//! * **Visible.** Adults, juveniles,
//!   larvae, jelly eggs, the gill flare,
//!   the startled dart, reedbeds, beds,
//!   and traces paint in terminal, web,
//!   and screenshot; F15 toggles them
//!   (F1-F14 are all taken), and the HUD
//!   segment reports the population by
//!   stage and how many are out, aiming,
//!   and startled.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same dusk always
//! raises the same axolotls, in terminal,
//! web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most axolotls (all stages) alive at once.
pub const AXOLOTL_POPULATION_CAP: usize = 16;
/// Most adults on the board at once.
pub const AXOLOTL_ADULT_CAP: usize = 6;
/// Ticks a jelly egg incubates on the reeds.
pub const AXOLOTL_EGG_TICKS: u32 = 900;
/// Ticks a larva grows before it is a juvenile.
pub const AXOLOTL_LARVA_TICKS: u32 = 600;
/// Ticks a juvenile grows before it is an adult.
pub const AXOLOTL_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const AXOLOTL_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell bottom steps: unhurried.
pub const AXOLOTL_STEP_TICKS: u64 = 6;
/// Gill-flare aim ticks before the gulp.
pub const AXOLOTL_AIM_TICKS: u32 = 40;
/// Witness ticks two-to-four cells from an
/// aiming axolotl that earn the payout
/// when the gulp fires.
pub const AXOLOTL_WATCH_TICKS: u32 = 25;
/// Axolotls out together that make
/// a pond gathering.
pub const AXOLOTL_GATHERING_MIN: u32 = 3;
/// Ticks between gathering announcements.
pub const AXOLOTL_GATHERING_COOLDOWN: u32 = 900;
/// Ticks a startled axolotl darts with
/// clamped gills before it can settle.
pub const AXOLOTL_STARTLE_TICKS: u32 = 90;
/// Ticks after settling before it can startle
/// again: the dart is not a loop.
pub const AXOLOTL_STARTLE_COOLDOWN: u32 = 300;
/// Gill-filament / slime trace strength
/// that rewards the head.
pub const AXOLOTL_TRACE_MIN: u8 = 4;
/// Flora density worth a reedbed.
pub const AXOLOTL_REEDBED_DENSITY_MIN: u8 = 4;
/// Strongest habitat / reedbed / bed a cell holds.
pub const AXOLOTL_MAX: u8 = 9;
/// Bed strength worth aiming at.
pub const AXOLOTL_BED_AIM_MIN: u8 = 4;
/// Bed strength below which a hunter gives
/// up and moves on.
pub const AXOLOTL_BED_THIN: u8 = 2;
/// Most snail beds standing at once.
pub const AXOLOTL_BED_CAP: u32 = 10;
/// Most reedbeds standing at once.
pub const AXOLOTL_REEDBED_CAP: u32 = 12;
/// Reedbed strength that counts underfoot.
pub const AXOLOTL_REEDBED_MIN: u8 = 4;
/// Base points for one witnessed gulp,
/// before species and gathering scaling.
pub const AXOLOTL_GULP_POINTS: u32 = 10;
/// Ticks between paid gulps: manners, not farming.
pub const AXOLOTL_PAID_COOLDOWN: u32 = 900;
/// Ticks of torpor recovery after frost
/// lifts before the pond works again.
pub const AXOLOTL_TORPOR_RECOVERY: u32 = 500;
/// Ticks of torpor recovery after a cold front.
pub const AXOLOTL_COLD_RECOVERY: u32 = 150;
/// Ticks of torpor recovery after a heatwave:
/// warm water shuts an axolotl down too.
pub const AXOLOTL_HEAT_RECOVERY: u32 = 400;
/// Ticks in one breeding season of the
/// four-season cycle (the first quarter).
pub const AXOLOTL_BREEDING_TICKS: u64 = 1_800;
/// Regrowth a whole adult holds: gills
/// fully regrown, morph colour true.
pub const AXOLOTL_REGROWTH_MAX: u8 = 9;

/// The five morphs of the pond,
/// common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AxolotlSpecies {
    #[default]
    Wildtype,
    Leucistic,
    GoldenAlbino,
    Melanoid,
    Copper,
}

impl AxolotlSpecies {
    pub const ALL: [Self; 5] = [
        Self::Wildtype,
        Self::Leucistic,
        Self::GoldenAlbino,
        Self::Melanoid,
        Self::Copper,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Wildtype => "wildtype axolotl",
            Self::Leucistic => "leucistic axolotl",
            Self::GoldenAlbino => "golden albino axolotl",
            Self::Melanoid => "melanoid axolotl",
            Self::Copper => "copper axolotl",
        }
    }

    /// Morph colour (r, g, b) when whole:
    /// regrowth pales it, a startle clamps
    /// the gills and darkens it.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Wildtype => (110, 95, 80),
            Self::Leucistic => (245, 210, 215),
            Self::GoldenAlbino => (250, 220, 120),
            Self::Melanoid => (45, 45, 55),
            Self::Copper => (190, 120, 70),
        }
    }

    /// Gulp pitch as a MIDI-ish note:
    /// the copper gulps high, the melanoid low.
    #[must_use]
    pub const fn gulp_note(self) -> u8 {
        match self {
            Self::Wildtype => 52,
            Self::Leucistic => 60,
            Self::GoldenAlbino => 64,
            Self::Melanoid => 48,
            Self::Copper => 70,
        }
    }

    /// Points one witnessed gulp of this
    /// morph earns before gathering scaling.
    #[must_use]
    pub const fn gulp_points(self) -> u32 {
        match self {
            Self::Wildtype => 6,
            Self::Leucistic => 10,
            Self::GoldenAlbino => 12,
            Self::Melanoid => 14,
            Self::Copper => 22,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.gulp_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Copper,
            1..=3 => Self::Melanoid,
            4..=7 => Self::GoldenAlbino,
            8..=12 => Self::Leucistic,
            _ => Self::Wildtype,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AxolotlStage {
    #[default]
    Egg,
    Larva,
    Juvenile,
    Adult,
}

impl AxolotlStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egg => "egg",
            Self::Larva => "larva",
            Self::Juvenile => "juvenile",
            Self::Adult => "axolotl",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Axolotl {
    pub pos: Point,
    pub species: AxolotlSpecies,
    pub stage: AxolotlStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: only
    /// females lay jelly eggs on the reeds.
    pub male: bool,
    /// Regrowth, 0 (gills clamped bare) to
    /// `AXOLOTL_REGROWTH_MAX` (whole again).
    /// A startle knocks it down; still
    /// water builds it back, colour and all.
    pub regrowth: u8,
    /// Ticks spent aiming at a bed, gill
    /// flare building (0 = not aiming).
    pub aim_ticks: u32,
    /// Witness ticks the head has kept two to
    /// four cells away inside this aim.
    pub watch_ticks: u32,
    /// Ticks left darting with clamped
    /// gills after a startle (0 = settled).
    pub startle_ticks: u32,
    /// Ticks until it can startle again.
    pub startle_cooldown_ind: u32,
    /// Belly load gathered from gulps.
    pub belly: u8,
}

/// Landscape snapshots one axolotl tick reads.
#[derive(Clone, Copy)]
pub struct AxolotlFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl AxolotlFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Still-water strength of one cell.
///
/// Standing water first: a cell or two of
/// depth over moist, flora-thick ground is
/// a reedbed home; dry dust is nothing,
/// flame is nothing, and the deepest
/// current is no place for a bottom-sitter.
#[must_use]
pub fn axolotl_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 {
        return 0;
    }
    let score = match depth {
        1 | 2 => {
            5 + i32::from(moisture) / 3
                + i32::from(density) / 4
        },
        3 => 3 + i32::from(density) / 4,
        0 => {
            i32::from(moisture) / 2
                + i32::from(density) / 3
                - 3
        },
        _ => 0,
    };
    u8::try_from(score.clamp(0, i32::from(AXOLOTL_MAX)))
        .unwrap_or(AXOLOTL_MAX)
}

/// How readily the pond works, permille.
///
/// Dusk brings everyone out, the night
/// keeps them feeding, dawn winds them
/// down, and bright day is rest in the
/// reeds. Frost and heatwave both shut
/// an axolotl down; still, foggy, rainy
/// air is a friend.
#[must_use]
pub const fn axolotl_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Fog => 950,
        Front::Rain => 900,
        Front::Clear => 850,
        Front::Bloom | Front::LeafFall => 800,
        Front::Gale => 400,
        Front::Storm => 300,
        Front::Snowfall => 100,
        Front::Heatwave => 60,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dusk => 1_000,
        SunPhase::Night => 850,
        SunPhase::Dawn => 650,
        SunPhase::Day => 180,
    };
    front_share * phase_share / 1_000
}

/// Whether the head is close enough to
/// startle an axolotl in its reedbed.
///
/// Crowding always startles; sprinting
/// past within three cells startles too —
/// the lateral line felt you coming. A
/// quiet player two cells off, not
/// sprinting, is tolerated and can
/// witness the gulp.
#[must_use]
pub const fn axolotl_startles(
    dist: u32,
    sprinting: bool,
) -> bool {
    dist <= 1 || (sprinting && dist <= 3)
}

/// Something the axolotl engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxolotlEvent {
    /// Jelly eggs were laid on the reeds.
    Clutch { species: AxolotlSpecies },
    /// An egg hatched.
    Hatched { species: AxolotlSpecies },
    /// A juvenile matured, keeping its
    /// larval gills for life (neoteny).
    Matured {
        species: AxolotlSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Three or more axolotls out in the
    /// pond at once.
    Gathering { out_count: u32 },
    /// A witnessed gulp paid.
    Gulped {
        species: AxolotlSpecies,
        out_count: u32,
        points: u32,
        total: u32,
    },
    /// The gulp landed, unwitnessed or unpaid.
    Gulp { species: AxolotlSpecies },
    /// Startled axolotls clamped and darted.
    Startled { count: u32 },
    /// A startled axolotl settled again.
    Settled { species: AxolotlSpecies },
    /// Regrowth completed: gills whole
    /// again, witnessed or not.
    Regrown {
        species: AxolotlSpecies,
        witnessed: bool,
        points: u32,
    },
    /// A bed ran thin under the gulps.
    BedThinned { species: AxolotlSpecies },
    /// Frost or heat sent the pond into torpor.
    Torpor { count: u32 },
    /// The head crossed a gill-filament trace.
    TraceHit { strength: u8 },
}

/// The pond's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gathering/watch latches, like neighbouring engines"
)]
#[serde(default)]
pub struct AxolotlEngine {
    /// Axolotl marks visible (F15 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Pond strength per cell, recomputed
    /// every tick.
    pub habitat: Vec<u8>,
    /// Reedbed strength per cell: seeded
    /// on still, flora-thick water.
    pub reedbeds: Vec<u8>,
    /// Snail/worm bed strength per cell:
    /// depleted by gulps, recovering
    /// slowly when rested.
    pub beds: Vec<u8>,
    /// Gill-filament / slime trace strength
    /// per cell, fading only very slowly.
    pub traces: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Axolotl>,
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
    pub larvae: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Axolotls currently out in the pond.
    pub out_count: u32,
    /// Axolotls currently aiming.
    pub aiming_count: u32,
    /// Axolotls currently startled.
    pub startled_count: u32,
    /// Mean regrowth of adults.
    pub mean_regrowth: u32,
    /// Ticks of torpor recovery left: the
    /// pond stays shut until it runs out,
    /// however kind the day turns.
    pub torpor_recovery: u32,
    /// Whether a gulp is being witnessed
    /// beside the head.
    pub watching: bool,
    /// Trace strength under the head.
    pub head_trace: u8,
    /// Bed strength under the head.
    pub head_bed: u8,
    /// Reedbed strength under the head.
    pub head_reedbed: u8,
    /// Reedbed cells as of the last tick.
    pub reedbed_cells: u32,
    /// Bed cells as of the last tick.
    pub bed_cells: u32,
    /// Pond cells as of the last tick.
    pub habitat_cells: u32,
    /// Trace-skin cells as of the last tick.
    pub trace_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub clutches: u32,
    pub hatched: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub surfacings: u32,
    pub steps: u32,
    pub gatherings: u32,
    pub gulps: u32,
    pub witnessed_gulps: u32,
    pub gulp_points: u32,
    pub startles: u32,
    pub startled: u32,
    pub settles: u32,
    pub regrown: u32,
    pub witnessed_regrowth: u32,
    pub torpors: u32,
    pub trace_ticks: u32,
    pub bed_ticks: u32,
    pub reedbed_ticks: u32,
    pub bed_thinnings: u32,
    pub peak_aiming: u32,
    pub peak_startled: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    startle_cooldown: u32,
    /// Anti-farm gate: one paid gulp per
    /// long while, however many aim.
    gulp_gate: u32,
    was_out: bool,
    was_on_trace: bool,
}

impl Default for AxolotlEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            reedbeds: Vec::new(),
            beds: Vec::new(),
            traces: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Day,
            activity: 0,
            eggs: 0,
            larvae: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            aiming_count: 0,
            startled_count: 0,
            mean_regrowth: 0,
            torpor_recovery: 0,
            watching: false,
            head_trace: 0,
            head_bed: 0,
            head_reedbed: 0,
            reedbed_cells: 0,
            bed_cells: 0,
            habitat_cells: 0,
            trace_cells: 0,
            ticks: 0,
            clutches: 0,
            hatched: 0,
            matured: 0,
            witnessed: 0,
            surfacings: 0,
            steps: 0,
            gatherings: 0,
            gulps: 0,
            witnessed_gulps: 0,
            gulp_points: 0,
            startles: 0,
            startled: 0,
            settles: 0,
            regrown: 0,
            witnessed_regrowth: 0,
            torpors: 0,
            trace_ticks: 0,
            bed_ticks: 0,
            reedbed_ticks: 0,
            bed_thinnings: 0,
            peak_aiming: 0,
            peak_startled: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            toggles: 0,
            gathering_cooldown: 0,
            startle_cooldown: 0,
            gulp_gate: 0,
            was_out: false,
            was_on_trace: false,
        }
    }
}

/// Deterministic cell hash: same day, same axolotls.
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

impl AxolotlEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding
    /// population re-seeded on the next tick's
    /// real pond.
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
        self.reedbeds = vec![0; cells];
        self.beds = vec![0; cells];
        self.traces = vec![0; cells];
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
    pub fn reedbed_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.reedbeds.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn bed_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.beds.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn trace_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.traces.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, and any startled flash —
    /// regrowth is the point, so a matched
    /// juvenile does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == AxolotlStage::Adult || s.startle_ticks > 0
        })
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches — when
    /// they let it).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Axolotl> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                AxolotlStage::Adult => 3,
                AxolotlStage::Juvenile => 2,
                AxolotlStage::Larva => 1,
                AxolotlStage::Egg => 0,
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
        species: AxolotlSpecies,
        stage: AxolotlStage,
    ) {
        self.add_sexed(pos, species, stage, false);
    }

    /// Stage an individual of a chosen sex.
    pub fn add_sexed(
        &mut self,
        pos: Point,
        species: AxolotlSpecies,
        stage: AxolotlStage,
        male: bool,
    ) {
        if self.population.len() < AXOLOTL_POPULATION_CAP {
            self.population.push(Axolotl {
                pos,
                species,
                stage,
                male,
                regrowth: AXOLOTL_REGROWTH_MAX,
                ..Axolotl::default()
            });
        }
        self.generated = true;
    }

    /// Stage a snail/worm bed directly (staged playtests).
    pub fn add_bed(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.beds.get_mut(idx))
        {
            *cell = strength.min(AXOLOTL_MAX);
        }
        self.generated = true;
    }

    /// Stage a reedbed directly (staged playtests).
    pub fn add_reedbed(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.reedbeds.get_mut(idx))
        {
            *cell = strength.min(AXOLOTL_MAX);
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when a female may lay jelly eggs.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / AXOLOTL_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &AxolotlFields<'_>, idx: usize) -> u8 {
        axolotl_habitat_strength(
            AxolotlFields::get(fields.depth, idx),
            AxolotlFields::get(fields.moisture, idx),
            AxolotlFields::get(fields.density, idx),
            AxolotlFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population, its
    /// reedbeds, and its beds from the real
    /// pond: adults and juveniles in the
    /// still water, larvae among the reeds,
    /// jelly eggs on the reed stems, reedbeds
    /// and beds spaced apart — every stage
    /// already in progress so the lifecycle
    /// is visible from the first minute. On a
    /// bare board the densest flora stands in.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &AxolotlFields<'_>) {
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
                        AxolotlFields::get(fields.density, idx)
                            .saturating_add(
                                AxolotlFields::get(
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
        // Reedbeds and beds first: spaced
        // reed stands and snail beds the
        // founders will hunt between.
        let mut reedbed_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if reedbed_points.len()
                >= usize::try_from(AXOLOTL_REEDBED_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if reedbed_points
                .iter()
                .any(|&m| manhattan(m, point) < 5)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C41);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_reedbed(point, strength);
            reedbed_points.push(point);
        }
        let mut bed_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if bed_points.len()
                >= usize::try_from(AXOLOTL_BED_CAP).unwrap_or(10)
            {
                break;
            }
            let point = self.point_of(idx);
            if bed_points
                .iter()
                .any(|&m| manhattan(m, point) < 6)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C42);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_bed(point, strength);
            bed_points.push(point);
        }
        let stages = [
            (AxolotlStage::Adult, 4usize),
            (AxolotlStage::Juvenile, 2),
            (AxolotlStage::Larva, 2),
            (AxolotlStage::Egg, 2),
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
                self.population.push(Axolotl {
                    pos: point,
                    species: AxolotlSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    male: roll & 1 == 0,
                    regrowth: 4, // some founders regrowing
                    ..Axolotl::default()
                });
                placed += 1;
            }
        }
    }
}

impl AxolotlEngine {
    fn lay_trace(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.traces.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(AXOLOTL_MAX));
        }
    }

    /// Whether this axolotl is out right
    /// now: grown past the egg, not
    /// startled, and the hour kind.
    const fn is_out(&self, axolotl: &Axolotl) -> bool {
        matches!(
            axolotl.stage,
            AxolotlStage::Larva
                | AxolotlStage::Juvenile
                | AxolotlStage::Adult
        ) && axolotl.startle_ticks == 0
            && self.activity >= 300
    }

    /// Best bed strength within gulp range
    /// (two cells) of a reedbed, and its cell.
    fn bed_near(&self, pos: Point) -> Option<(Point, u8)> {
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
                let strength = self.bed_at(point);
                if strength >= AXOLOTL_BED_AIM_MIN
                    && best.is_none_or(|(_, s)| strength > s)
                {
                    best = Some((point, strength));
                }
            }
        }
        best
    }

    /// One axolotl tick: refresh the pond,
    /// age every stage, surface / aim / gulp /
    /// startle / regrow, fade the fields.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: pond, lifecycle, regrowth, aim, gulp, startle"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &AxolotlFields<'_>,
    ) -> Vec<AxolotlEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = axolotl_activity_permille(phase, front);
        // Torpor: frost shuts the pond down,
        // a snowfall chills it, a heatwave
        // warms the water past bearing, and
        // the recovery outlasts the front by
        // a long while either way.
        if front == Front::Frost {
            self.torpor_recovery = AXOLOTL_TORPOR_RECOVERY;
        } else if front == Front::Heatwave {
            self.torpor_recovery =
                self.torpor_recovery.max(AXOLOTL_HEAT_RECOVERY);
        } else if front == Front::Snowfall {
            self.torpor_recovery =
                self.torpor_recovery.max(AXOLOTL_COLD_RECOVERY);
        } else if self.torpor_recovery > 0 {
            self.torpor_recovery =
                self.torpor_recovery.saturating_sub(1);
            self.activity = self.activity.min(100);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the pond.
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
        self.startle_cooldown = self.startle_cooldown.saturating_sub(1);
        self.gulp_gate = self.gulp_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // The startle: crowd it, or sprint
        // past it, and the gills clamp — aim
        // abandoned, darting away through the
        // reeds, filaments lost to regrow.
        // The lateral line felt you coming.
        let mut startling_now = 0u32;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut axolotl = self.population[i];
                if axolotl.stage == AxolotlStage::Egg
                    || axolotl.startle_ticks > 0
                    || axolotl.startle_cooldown_ind > 0
                {
                    continue;
                }
                let dist = manhattan(axolotl.pos, head);
                if axolotl_startles(dist, sprinting) {
                    axolotl.startle_ticks = AXOLOTL_STARTLE_TICKS;
                    axolotl.regrowth = axolotl.regrowth.min(2);
                    axolotl.aim_ticks = 0;
                    axolotl.watch_ticks = 0;
                    startling_now = startling_now.saturating_add(1);
                }
                self.population[i] = axolotl;
            }
            if startling_now > 0 {
                self.startled =
                    self.startled.saturating_add(startling_now);
                if self.startle_cooldown == 0 {
                    self.startles = self.startles.saturating_add(1);
                    self.startle_cooldown = 240;
                    events.push(AxolotlEvent::Startled {
                        count: startling_now,
                    });
                }
            }
        }

        // Lifecycle and pond behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == AxolotlStage::Adult)
            .count();
        let mut newborns: Vec<Axolotl> = Vec::new();
        self.watching = false;
        for i in 0..self.population.len() {
            let mut axolotl = self.population[i];
            axolotl.age = axolotl.age.saturating_add(1);
            axolotl.startle_cooldown_ind =
                axolotl.startle_cooldown_ind.saturating_sub(1);
            let idx = self.index(axolotl.pos).unwrap_or(0);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                axolotl.pos.x,
                axolotl.pos.y,
                0x0C40 + u64::try_from(i).unwrap_or(0),
            );
            // The startle runs its course:
            // darting away from the head with
            // clamped gills, then settling back
            // into the reeds.
            if axolotl.startle_ticks > 0 {
                axolotl.startle_ticks -= 1;
                if axolotl.startle_ticks == 0 {
                    axolotl.startle_cooldown_ind =
                        AXOLOTL_STARTLE_COOLDOWN;
                    self.settles = self.settles.saturating_add(1);
                    events.push(AxolotlEvent::Settled {
                        species: axolotl.species,
                    });
                } else if self.ticks.is_multiple_of(3) {
                    let from = axolotl.pos;
                    axolotl.pos =
                        self.step_away(axolotl.pos, head, fields);
                    if axolotl.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                }
            }
            match axolotl.stage {
                AxolotlStage::Egg => {
                    if axolotl.age >= AXOLOTL_EGG_TICKS {
                        axolotl.stage = AxolotlStage::Larva;
                        axolotl.age = 0;
                        axolotl.regrowth = AXOLOTL_REGROWTH_MAX;
                        self.hatched = self.hatched.saturating_add(1);
                        events.push(AxolotlEvent::Hatched {
                            species: axolotl.species,
                        });
                    }
                },
                AxolotlStage::Larva => {
                    if axolotl.age >= AXOLOTL_LARVA_TICKS {
                        axolotl.stage = AxolotlStage::Juvenile;
                        axolotl.age = 0;
                    }
                },
                AxolotlStage::Juvenile => {
                    if axolotl.age >= AXOLOTL_JUVENILE_TICKS
                        && adults_now < AXOLOTL_ADULT_CAP
                    {
                        axolotl.stage = AxolotlStage::Adult;
                        axolotl.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(axolotl.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            axolotl.species.mature_points()
                        } else {
                            0
                        };
                        events.push(AxolotlEvent::Matured {
                            species: axolotl.species,
                            witnessed,
                            points,
                        });
                    }
                },
                AxolotlStage::Adult => {},
            }
            // Surfacing at dusk: a gulp of air
            // before the night's feeding.
            if phase == SunPhase::Dusk
                && self.is_out(&axolotl)
                && roll.is_multiple_of(120)
            {
                self.surfacings = self.surfacings.saturating_add(1);
            }
            // Regeneration: in still water a
            // startled axolotl regrows its gill
            // filaments stage by stage, colour
            // returning with them. Completing
            // beside the head pays; the pond
            // cannot be farmed for it, because
            // only a startle starts a regrowth
            // and a startle itself pays nothing.
            if axolotl.stage != AxolotlStage::Egg
                && axolotl.startle_ticks == 0
                && axolotl.regrowth < AXOLOTL_REGROWTH_MAX
                && self.habitat_at(axolotl.pos) >= 3
                && self.ticks.is_multiple_of(6)
            {
                axolotl.regrowth += 1;
                if axolotl.regrowth >= AXOLOTL_REGROWTH_MAX {
                    self.regrown = self.regrown.saturating_add(1);
                    let witnessed =
                        manhattan(axolotl.pos, head) <= 5;
                    let points = if witnessed {
                        self.witnessed_regrowth =
                            self.witnessed_regrowth
                                .saturating_add(1);
                        axolotl.species.gulp_points()
                    } else {
                        0
                    };
                    events.push(AxolotlEvent::Regrown {
                        species: axolotl.species,
                        witnessed,
                        points,
                    });
                }
            }
            // The aim and the gulp: gill flare
            // builds on the bed. Witness ticks
            // build two to four cells off, not
            // sprinting; the gulp lands at full
            // aim and thins the bed.
            if matches!(
                axolotl.stage,
                AxolotlStage::Juvenile | AxolotlStage::Adult
            ) && self.is_out(&axolotl)
            {
                if let Some((bed_pos, _)) =
                    self.bed_near(axolotl.pos)
                {
                    axolotl.aim_ticks =
                        axolotl.aim_ticks.saturating_add(1);
                    let dist = manhattan(axolotl.pos, head);
                    if !sprinting && (2..=4).contains(&dist) {
                        axolotl.watch_ticks = axolotl
                            .watch_ticks
                            .saturating_add(1)
                            .min(AXOLOTL_WATCH_TICKS * 2);
                        self.watching = true;
                    }
                    if axolotl.aim_ticks >= AXOLOTL_AIM_TICKS {
                        axolotl.aim_ticks = 0;
                        self.gulps =
                            self.gulps.saturating_add(1);
                        axolotl.belly =
                            axolotl.belly.saturating_add(1).min(9);
                        if let Some(cell) = self
                            .index(bed_pos)
                            .and_then(|at| self.beds.get_mut(at))
                        {
                            *cell = cell.saturating_sub(2);
                        }
                        let witnessed = axolotl.watch_ticks
                            >= AXOLOTL_WATCH_TICKS;
                        if witnessed && self.gulp_gate == 0 {
                            self.gulp_gate =
                                AXOLOTL_PAID_COOLDOWN;
                            let dusk_bonus = u32::from(
                                self.phase == SunPhase::Dusk
                                    && self.activity >= 850,
                            ) * 4;
                            let points = AXOLOTL_GULP_POINTS
                                + axolotl.species.gulp_points()
                                + self
                                    .out_count
                                    .min(6)
                                    .saturating_sub(1)
                                + dusk_bonus;
                            self.witnessed_gulps =
                                self.witnessed_gulps
                                    .saturating_add(1);
                            self.gulp_points = self
                                .gulp_points
                                .saturating_add(points);
                            events.push(AxolotlEvent::Gulped {
                                species: axolotl.species,
                                out_count: self.out_count,
                                points,
                                total: self.witnessed_gulps,
                            });
                        } else {
                            events.push(AxolotlEvent::Gulp {
                                species: axolotl.species,
                            });
                        }
                        axolotl.watch_ticks = 0;
                        if self.bed_at(bed_pos)
                            < AXOLOTL_BED_THIN
                        {
                            self.bed_thinnings =
                                self.bed_thinnings
                                    .saturating_add(1);
                            events.push(
                                AxolotlEvent::BedThinned {
                                    species: axolotl.species,
                                },
                            );
                        }
                    }
                } else {
                    axolotl.aim_ticks = 0;
                    axolotl.watch_ticks = 0;
                }
            }
            // Bottom steps: a sit-and-wait
            // hunter mostly does not move.
            // Only with no bed in gulp range
            // does it walk its feathery feet,
            // one slow cell every few ticks,
            // toward better still water, now
            // and then leaving a trace behind.
            if self.is_out(&axolotl)
                && axolotl.aim_ticks == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % AXOLOTL_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(AXOLOTL_STEP_TICKS)
                    && self.bed_near(axolotl.pos).is_none()
                    && roll.is_multiple_of(3)
                {
                    let from = axolotl.pos;
                    axolotl.pos =
                        self.step_toward(axolotl.pos, fields, roll);
                    if axolotl.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                }
                if axolotl.stage == AxolotlStage::Adult
                    && roll.is_multiple_of(900)
                {
                    self.lay_trace(axolotl.pos, 9);
                }
                // A female lays jelly eggs on
                // the reeds in breeding season,
                // well away from any other egg:
                // the reed stems keep them.
                if axolotl.stage == AxolotlStage::Adult
                    && !axolotl.male
                    && self.breeding_season()
                    && AxolotlFields::get(fields.depth, idx) >= 1
                    && self.reedbed_at(axolotl.pos)
                        >= AXOLOTL_REEDBED_MIN
                    && roll.is_multiple_of(800)
                    && self.population.len() + newborns.len()
                        < AXOLOTL_POPULATION_CAP
                    && !self.population.iter().any(|other| {
                        other.stage == AxolotlStage::Egg
                            && manhattan(other.pos, axolotl.pos)
                                < 6
                    })
                {
                    newborns.push(Axolotl {
                        pos: axolotl.pos,
                        species: axolotl.species,
                        stage: AxolotlStage::Egg,
                        male: roll & 1 == 0,
                        ..Axolotl::default()
                    });
                    self.clutches = self.clutches.saturating_add(1);
                    events.push(AxolotlEvent::Clutch {
                        species: axolotl.species,
                    });
                }
            }
            self.population[i] = axolotl;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the pond.
        self.population.retain(|s| {
            s.stage != AxolotlStage::Adult
                || s.age < AXOLOTL_ADULT_TICKS
        });

        // Counts and the pond gathering.
        self.eggs = 0;
        self.larvae = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.aiming_count = 0;
        self.startled_count = 0;
        let mut regrowth_sum = 0u32;
        let mut regrowth_n = 0u32;
        for axolotl in &self.population {
            match axolotl.stage {
                AxolotlStage::Egg => self.eggs += 1,
                AxolotlStage::Larva => self.larvae += 1,
                AxolotlStage::Juvenile => self.juveniles += 1,
                AxolotlStage::Adult => self.adults += 1,
            }
            if axolotl.stage != AxolotlStage::Egg {
                if self.is_out(axolotl) {
                    self.out_count += 1;
                }
                if axolotl.aim_ticks > 0 {
                    self.aiming_count += 1;
                }
                if axolotl.startle_ticks > 0 {
                    self.startled_count += 1;
                }
                if axolotl.stage == AxolotlStage::Adult {
                    regrowth_sum += u32::from(axolotl.regrowth);
                    regrowth_n += 1;
                }
            }
        }
        self.mean_regrowth = regrowth_sum.checked_div(regrowth_n).unwrap_or(0);
        if self.out_count >= AXOLOTL_GATHERING_MIN
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = AXOLOTL_GATHERING_COOLDOWN;
            events.push(AxolotlEvent::Gathering {
                out_count: self.out_count,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(AxolotlEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.out_count > 0;

        // Traces fade slowly, a rested bed
        // slowly recovers, reedbeds wear
        // slower still. None spread.
        if self.ticks.is_multiple_of(160) {
            for idx in 0..self.cells() {
                if self.beds.get(idx).copied().unwrap_or(0) > 0
                    && self.beds.get(idx).copied().unwrap_or(0)
                        < AXOLOTL_MAX
                    && self.habitat.get(idx).copied().unwrap_or(0)
                        >= 3
                    && let Some(cell) = self.beds.get_mut(idx)
                {
                    *cell = cell.saturating_add(1);
                }
            }
        }
        if self.ticks.is_multiple_of(256) {
            for cell in &mut self.traces {
                *cell = cell.saturating_sub(1);
            }
        }
        self.reedbed_cells = 0;
        for &cell in &self.reedbeds {
            if cell >= AXOLOTL_REEDBED_MIN {
                self.reedbed_cells = self.reedbed_cells.saturating_add(1);
            }
        }
        self.bed_cells = 0;
        for &cell in &self.beds {
            if cell >= AXOLOTL_BED_AIM_MIN {
                self.bed_cells = self.bed_cells.saturating_add(1);
            }
        }
        self.trace_cells = 0;
        for &cell in &self.traces {
            if cell >= 3 {
                self.trace_cells = self.trace_cells.saturating_add(1);
            }
        }
        self.head_trace = self.trace_at(head);
        if self.head_trace >= AXOLOTL_TRACE_MIN {
            self.trace_ticks = self.trace_ticks.saturating_add(1);
            if !self.was_on_trace {
                events.push(AxolotlEvent::TraceHit {
                    strength: self.head_trace,
                });
            }
            self.was_on_trace = true;
        } else {
            self.was_on_trace = false;
        }
        self.head_bed = self.bed_at(head);
        if self.head_bed >= AXOLOTL_BED_AIM_MIN {
            self.bed_ticks = self.bed_ticks.saturating_add(1);
        }
        self.head_reedbed = self.reedbed_at(head);
        if self.head_reedbed >= AXOLOTL_REEDBED_MIN {
            self.reedbed_ticks = self.reedbed_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_aiming = self.peak_aiming.max(self.aiming_count);
        self.peak_startled =
            self.peak_startled.max(self.startled_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward better still
    /// water and richer beds, hash-jittered
    /// so the pond does not move in
    /// lockstep. Never into flame; dry
    /// ground scores poorly and is avoided.
    fn step_toward(
        &self,
        from: Point,
        fields: &AxolotlFields<'_>,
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
            if AxolotlFields::get(fields.flame, idx) > 0 {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx)) * 3
                + i64::from(self.bed_at(point)) * 2
                + i64::from(self.reedbed_at(point))
                + jitter;
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One darting step away from the head
    /// while startled. Never into flame.
    fn step_away(
        &self,
        from: Point,
        head: Point,
        fields: &AxolotlFields<'_>,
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
            if AxolotlFields::get(fields.flame, idx) > 0 {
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
        if self.torpor_recovery > 0 && self.activity <= 100 {
            return "torpor recovery";
        }
        if self.activity < 150 {
            return "resting in the reeds";
        }
        if self.startled_count > 0 {
            return "gills clamped, darting";
        }
        if self.aiming_count > 0 && self.watching {
            return "gill flare under your watch";
        }
        if self.aiming_count > 0 {
            return "gill flare building";
        }
        if self.out_count >= AXOLOTL_GATHERING_MIN {
            return "sharing the still water";
        }
        if self.out_count > 0 && self.mean_regrowth < 9 {
            return "regrowing in the still water";
        }
        if self.out_count > 0 {
            return "out among the reeds";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: startled dart
    /// (`◍`) over gill flare (`⊙`) over adult
    /// (`◑`) over juvenile (`◔`) over
    /// larva (`∘`) over jelly egg (`◦`) over
    /// bed (`⁚`) over reedbed (`⌒`) over
    /// trace (`◠`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.startle_ticks > 0 {
                return Some('◍');
            }
            if s.aim_ticks > 0 {
                return Some('⊙');
            }
            return Some(match s.stage {
                AxolotlStage::Adult => '◑',
                AxolotlStage::Juvenile => '◔',
                AxolotlStage::Larva => '∘',
                AxolotlStage::Egg => '◦',
            });
        }
        if self.bed_at(point) >= AXOLOTL_BED_AIM_MIN {
            return Some('⁚');
        }
        if self.reedbed_at(point) >= AXOLOTL_REEDBED_MIN {
            return Some('⌒');
        }
        if self.trace_at(point) >= AXOLOTL_TRACE_MIN {
            return Some('◠');
        }
        None
    }

    /// The colour an axolotl actually shows:
    /// pale regrowth blending back to the
    /// morph colour as the gills regrow,
    /// darkened while startled and clamped.
    fn shown_color(axolotl: &Axolotl) -> (u8, u8, u8) {
        let (r, g, b) = axolotl.species.color();
        if axolotl.startle_ticks > 0 {
            return (r / 2, g / 2, b / 2);
        }
        let regrowth =
            u32::from(axolotl.regrowth.min(AXOLOTL_REGROWTH_MAX));
        let blend = |own: u8, pale: u8| -> u8 {
            let mixed = (u32::from(own) * regrowth
                + u32::from(pale) * (9 - regrowth))
                / 9;
            u8::try_from(mixed).unwrap_or(own)
        };
        (blend(r, 235), blend(g, 220), blend(b, 215))
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(match s.stage {
                AxolotlStage::Egg => (230, 225, 200),
                _ => Self::shown_color(&s),
            });
        }
        if self.bed_at(point) >= AXOLOTL_BED_AIM_MIN {
            return Some((170, 150, 90));
        }
        if self.reedbed_at(point) >= AXOLOTL_REEDBED_MIN {
            return Some((80, 140, 90));
        }
        if self.trace_at(point) >= AXOLOTL_TRACE_MIN {
            return Some((220, 200, 210));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over an axolotl (paler while
    /// regrowing — regeneration you can see
    /// working), bed gold, reedbed green.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.startle_ticks > 0 {
                return Some((s.species.color(), 0.55));
            }
            let alpha = match s.stage {
                AxolotlStage::Adult => {
                    f32::from(s.regrowth.min(9)).mul_add(0.02, 0.30)
                },
                AxolotlStage::Juvenile => 0.28,
                AxolotlStage::Larva => 0.22,
                AxolotlStage::Egg => 0.18,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let bed = self.bed_at(point);
        if bed >= 3 {
            return Some((
                (170, 150, 90),
                f32::from(bed).mul_add(0.04, 0.04),
            ));
        }
        let reedbed = self.reedbed_at(point);
        if reedbed >= 3 {
            return Some((
                (80, 140, 90),
                f32::from(reedbed).mul_add(0.045, 0.05),
            ));
        }
        let trace = self.trace_at(point);
        if trace >= 3 {
            return Some((
                (220, 200, 210),
                f32::from(trace).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "axolotl {} · {} adult · {} out · {} aiming · {} startled · {} juvenile · {} larva · {} egg · regrowth {} [F15]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.aiming_count,
            self.startled_count,
            self.juveniles,
            self.larvae,
            self.eggs,
            self.mean_regrowth,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_gulps >= 2 && self.gatherings >= 1 {
            "Gill Keeper"
        } else if self.witnessed_gulps >= 2 {
            "Gulp Witness"
        } else if self.witnessed_gulps >= 1
            || self.witnessed_regrowth >= 1
        {
            "Reed Watcher"
        } else if self.gatherings >= 1 || self.matured >= 2 {
            "Pond Watcher"
        } else if self.matured >= 1 || self.hatched >= 1 {
            "Reed Spotter"
        } else {
            "Pond Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "axolotl: {} matured ({} witnessed), {} clutch(es), {} hatched, {} surfacing(s), {} step(s), {} gathering(s), {} gulp(s) ({} witnessed +{} pts), {} startle(s) ({} startled, {} settle(s)), {} regrown ({} witnessed), {} bed thinning(s), {} torpor(s), {} trace tick(s), {} bed tick(s), {} reedbed tick(s), peak {} adult / {} out / {} aiming / {} startled — {}",
            self.matured,
            self.witnessed,
            self.clutches,
            self.hatched,
            self.surfacings,
            self.steps,
            self.gatherings,
            self.gulps,
            self.witnessed_gulps,
            self.gulp_points,
            self.startles,
            self.startled,
            self.settles,
            self.regrown,
            self.witnessed_regrowth,
            self.bed_thinnings,
            self.torpors,
            self.trace_ticks,
            self.bed_ticks,
            self.reedbed_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_aiming,
            self.peak_startled,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// axolotl fields if they are stale.
    pub fn ensure_axolotl(&mut self) {
        self.ensure_chameleon();
        self.axolotl
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the axolotl marks (F15), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_axolotl_view(&mut self) -> bool {
        self.ensure_axolotl();
        let view = self.axolotl.toggle_view();
        self.emit_audio(AudioEvent::Axolotl {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Axolotl,
            if view {
                format!(
                    "Axolotl view on: {}, {} adult(s) ({} out, {} aiming, {} startled), {} juvenile(s), {} larva(e), {} egg(s); gill flare builds on a bed — witness the gulp from two to four cells off and it pays, crowding it clamps the gills and pays nothing",
                    self.axolotl.display_state(),
                    self.axolotl.adults,
                    self.axolotl.out_count,
                    self.axolotl.aiming_count,
                    self.axolotl.startled_count,
                    self.axolotl.juveniles,
                    self.axolotl.larvae,
                    self.axolotl.eggs,
                )
            } else {
                "Axolotl view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Axolotl: pond marks {} (F15 toggles; gill flare builds on a bed, crowding or sprinting past clamps the gills and darts it away — witness the gulp from two to four cells off, never crowd it).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Magenta,
        ));
        view
    }

    /// Axolotl tick (see `axolotl.rs`):
    /// the lifecycle and pond over the
    /// final flora and water. Runs after
    /// chameleon, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every axolotl event narrated"
    )]
    pub fn update_axolotl(&mut self) {
        if self.state != GameState::Playing
            || !AxolotlEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_axolotl();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = AxolotlFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.axolotl.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Gill-filament traces under the head
        // are soft going: a little stamina back.
        if self.axolotl.head_trace >= AXOLOTL_TRACE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                AxolotlEvent::Matured {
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
                            format!("axolotl +{points}"),
                            crate::color::Color::Magenta,
                        );
                    }
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the reeds, gills kept for life",
                                species.name()
                            )
                        },
                    );
                },
                AxolotlEvent::Gathering { out_count } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "axolotl POND GATHERING".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "{out_count} axolotls share the still water at once"
                        ),
                    );
                },
                AxolotlEvent::Gulped {
                    species,
                    out_count,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("axolotl GULPED +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "You witnessed the {}'s gulp and it paid, +{points} points ({out_count} out, {total} witnessed gulp(s) this run)",
                            species.name()
                        ),
                    );
                },
                AxolotlEvent::Gulp { species } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 4,
                        detail: species.gulp_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "A {} gulped a snail bed down whole",
                            species.name()
                        ),
                    );
                },
                AxolotlEvent::Startled { count } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "axolotl STARTLED".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "{count} axolotl(s) clamped their gills and darted away; crowding pays nothing — witness the gulp from two to four cells off"
                        ),
                    );
                },
                AxolotlEvent::Settled { species } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "The {} settled among the reeds and is regrowing",
                            species.name()
                        ),
                    );
                },
                AxolotlEvent::Regrown {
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
                            format!("axolotl REGROWN +{points}"),
                            crate::color::Color::Magenta,
                        );
                    }
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 1,
                        detail: if witnessed { 12 } else { 5 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        if witnessed {
                            format!(
                                "The {} finished regrowing its gills beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} finished regrowing somewhere in the still water",
                                species.name()
                            )
                        },
                    );
                },
                AxolotlEvent::BedThinned { species } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "The bed ran thin under the {}'s gulps; it moves on while the snails recover",
                            species.name()
                        ),
                    );
                },
                AxolotlEvent::TraceHit { strength } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        "You crossed a shed gill-filament trace; the slimy ground is soft going"
                            .to_string(),
                    );
                },
                AxolotlEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Axolotl {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Axolotl,
                        format!(
                            "{count} axolotl(s) shut down in torpor; frost and warm water are both dangerous for them and recovery is long"
                        ),
                    );
                },
                AxolotlEvent::Clutch { .. }
                | AxolotlEvent::Hatched { .. } => {},
            }
        }
    }
}
