//! Kangaroo Engine: the open ground
//! finally learns to hop.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the mob engines hold together
//! — a meerkat sentinel over digging
//! foragers, a capybara herd on its bank —
//! but `kangaroo` appeared in no engine, and
//! nothing in the game moved the way a
//! kangaroo moves. Nothing crawled
//! pentapedally at grazing pace and then
//! switched to the great elastic hop to
//! travel, nothing carried its young in a
//! pouch, no two big males stood up and
//! boxed while the mob grazed on, and no
//! foot thumped the ground to scatter the
//! mob in bounds.
//!
//! The Kangaroo Engine puts the mob in:
//!
//! * **Two gaits, and the cheap one is
//!   fast.** At grazing pace a kangaroo
//!   crawls pentapedally — forepaws and tail
//!   planted, hind feet swung through — one
//!   slow cell at a time, and it costs. To
//!   travel it hops: two cells a step on
//!   stored tendon energy, laying a worn
//!   trail behind it, and the faster ground
//!   is the cheaper ground. Stragglers hop
//!   to rejoin the mob; grazers crawl.
//! * **The pouch.** Joeys ride with their
//!   mothers, belly growing while hers
//!   drains, and only come out at foot when
//!   they are grown enough to graze beside
//!   her. A mother with a joey in the pouch
//!   is slower to bound and quicker to
//!   thump.
//! * **Boxing.** When the mob is settled
//!   and grazing and two big males are
//!   well-fed, they stand up, grapple, and
//!   kick — a bout, not a fight to the
//!   death — while everyone else keeps
//!   eating. Witness the bout from four to
//!   eight cells off, not sprinting, and it
//!   pays, scaled by the boxers, the
//!   grazers, the joeys in pouches, and a
//!   dusk bonus. One paid bout per long
//!   while.
//! * **The thump.** Sprint past the mob or
//!   crowd it and a foot thumps: everyone
//!   stands upright and stares, then the
//!   whole mob bounds away in great hops
//!   and the bout, if any, is over.
//!   Crowding pays nothing, ever.
//! * **Crepuscular.** Dawn and dusk are for
//!   grazing; the hot day is for shade —
//!   resting in the scrapes, licking
//!   forearms to cool — and the night is
//!   for quiet grazing. Heatwave noon
//!   drives the mob to shade; frost huddles
//!   it with a recovery that outlasts the
//!   front. Grass lawns thin under grazing
//!   and recover rested; hop trails linger
//!   as easy going.
//! * **Visible.** Boxers, grazers, the
//!   upright stare, the bound, shade
//!   scrapes, grass lawns, and trails paint
//!   in terminal, web, and screenshot; F18
//!   toggles them (F1-F17 are all taken),
//!   and the HUD segment reports the mob by
//!   role and its cohesion.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same dusk always
//! raises the same mob, in terminal, web,
//! screenshot, and replay. No RNG stream
//! is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most kangaroos (all stages) alive at once.
pub const KANGAROO_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const KANGAROO_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const KANGAROO_JOEY_TICKS: u32 = 1_100;
/// Ticks a young-at-foot grows to adult.
pub const KANGAROO_JUVENILE_TICKS: u32 = 1_500;
/// Ticks an adult lives before departing.
pub const KANGAROO_ADULT_TICKS: u32 = 5_600;
/// Ticks between mob steps.
pub const KANGAROO_STEP_TICKS: u64 = 4;
/// Ticks one boxing bout lasts.
pub const KANGAROO_BOUT_TICKS: u32 = 90;
/// Witness ticks four-to-eight cells from
/// the centroid that earn the payout.
pub const KANGAROO_WITNESS_TICKS: u32 = 35;
/// Kangaroos out together that make a
/// mob gathering.
pub const KANGAROO_GATHERING_MIN: u32 = 7;
/// Ticks between gathering announcements.
pub const KANGAROO_GATHERING_COOLDOWN: u32 = 900;
/// Ticks the mob stands upright staring
/// after a thump.
pub const KANGAROO_ALERT_TICKS: u32 = 15;
/// Ticks the mob bounds after a thump.
pub const KANGAROO_FLEE_TICKS: u32 = 45;
/// Ticks after a thump before it can
/// thump again.
pub const KANGAROO_THUMP_COOLDOWN: u32 = 320;
/// Trail strength that rewards the head.
pub const KANGAROO_TRAIL_MIN: u8 = 4;
/// Field strength cap.
pub const KANGAROO_MAX: u8 = 9;
/// Grass strength a grazer will crop.
pub const KANGAROO_GRASS_GRAZE_MIN: u8 = 4;
/// Grass strength that reads as cropped out.
pub const KANGAROO_GRASS_THIN: u8 = 2;
/// Most shade scrapes seeded.
pub const KANGAROO_SHADE_CAP: u32 = 8;
/// Most grass lawns seeded.
pub const KANGAROO_GRASS_CAP: u32 = 14;
/// Shade strength that holds a rester.
pub const KANGAROO_SHADE_MIN: u8 = 4;
/// Base points a witnessed bout pays.
pub const KANGAROO_BOUT_POINTS: u32 = 15;
/// Anti-farm gate: one paid bout per long
/// while.
pub const KANGAROO_PAID_COOLDOWN: u32 = 900;
/// Ticks between bouts.
pub const KANGAROO_BOUT_COOLDOWN: u32 = 500;
/// Ticks of huddle recovery after frost.
pub const KANGAROO_HUDDLE_RECOVERY: u32 = 450;
/// Breeding cycle length.
pub const KANGAROO_BREEDING_TICKS: u64 = 1_800;
/// Belly cap: a full male will box.
pub const KANGAROO_BELLY_MAX: u8 = 9;
/// Distance from the centroid beyond which
/// a kangaroo hops instead of crawling.
pub const KANGAROO_HOP_RANGE: u32 = 7;

/// The five coats of the open ground,
/// common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum KangarooCoat {
    #[default]
    Grey,
    Red,
    Wallaroo,
    Pale,
    Golden,
}

impl KangarooCoat {
    pub const ALL: [Self; 5] = [
        Self::Grey,
        Self::Red,
        Self::Wallaroo,
        Self::Pale,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grey => "grey kangaroo",
            Self::Red => "red kangaroo",
            Self::Wallaroo => "wallaroo",
            Self::Pale => "pale kangaroo",
            Self::Golden => "golden kangaroo",
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Grey => (155, 145, 135),
            Self::Red => (175, 105, 70),
            Self::Wallaroo => (105, 90, 80),
            Self::Pale => (215, 195, 165),
            Self::Golden => (225, 180, 95),
        }
    }

    /// Thump pitch as a MIDI-ish note: the
    /// golden thumps high, the wallaroo low.
    #[must_use]
    pub const fn thump_note(self) -> u8 {
        match self {
            Self::Grey => 52,
            Self::Red => 47,
            Self::Wallaroo => 42,
            Self::Pale => 57,
            Self::Golden => 62,
        }
    }

    /// Points one witnessed bout led by this
    /// coat earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::Grey => 7,
            Self::Red => 10,
            Self::Wallaroo => 12,
            Self::Pale => 14,
            Self::Golden => 24,
        }
    }

    /// Bonus for witnessing this coat mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.bout_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Pale,
            4..=7 => Self::Wallaroo,
            8..=12 => Self::Red,
            _ => Self::Grey,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum KangarooStage {
    /// In the pouch, riding with mother.
    #[default]
    Joey,
    /// Young at foot, grazing beside mother.
    Juvenile,
    Adult,
}

impl KangarooStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "kangaroo",
        }
    }
}

/// What one kangaroo is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum KangarooBehavior {
    #[default]
    Resting,
    Grazing,
    /// Travelling by hop to rejoin the mob.
    Hopping,
    Boxing,
    /// Upright and staring after a thump.
    Alert,
    /// Bounding away after a thump.
    Fleeing,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kangaroo {
    pub pos: Point,
    pub coat: KangarooCoat,
    pub stage: KangarooStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// big males box, the females carry.
    pub male: bool,
    /// Dominance rank, higher leads: joeys
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: KangarooBehavior,
    /// Belly load: grazing fills it, the
    /// pouch and boxing drain it, and the
    /// well-fed box.
    pub belly: u8,
    /// Ticks left upright after a thump.
    pub alert_ticks: u32,
    /// Ticks left bounding after a thump.
    pub flee_ticks: u32,
    /// Lifetime hops taken.
    pub hop_total: u32,
    /// Lifetime pentapedal crawls taken.
    pub crawl_total: u32,
}

impl Default for Kangaroo {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: KangarooCoat::default(),
            stage: KangarooStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: KangarooBehavior::default(),
            belly: 5,
            alert_ticks: 0,
            flee_ticks: 0,
            hop_total: 0,
            crawl_total: 0,
        }
    }
}

/// Landscape snapshots one kangaroo tick reads.
#[derive(Clone, Copy)]
pub struct KangarooFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl KangarooFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Open-ground strength of one cell.
///
/// Grassland in miniature: open, moderately
/// vegetated, not-too-wet ground is home —
/// lawns to graze, shade to rest in, room
/// to bound. Standing water is useless,
/// deep current and flame are nothing to a
/// kangaroo.
#[must_use]
pub fn kangaroo_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = match depth {
        0 => {
            5 + i32::from(density) / 2
                - i32::from(moisture) / 3
        },
        _ => 2,
    };
    u8::try_from(score.clamp(0, i32::from(KANGAROO_MAX)))
        .unwrap_or(KANGAROO_MAX)
}

/// How readily the mob is out, permille.
///
/// Kangaroos are crepuscular: dawn and dusk
/// bring the whole mob out to graze, the
/// night keeps it grazing quietly, and the
/// hot day sends it to shade. Clear and
/// bloom are friends; rain is endured,
/// storm and gale scatter it, frost shuts
/// it down outright. Heatwave keeps a
/// middling share — the shade rest (see
/// the tick) does the rest.
#[must_use]
pub const fn kangaroo_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 950,
        Front::LeafFall => 900,
        Front::Fog => 800,
        Front::Rain => 700,
        Front::Heatwave => 600,
        Front::Gale => 450,
        Front::Storm => 300,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dawn | SunPhase::Dusk => 1_000,
        SunPhase::Night => 700,
        SunPhase::Day => 400,
    };
    front_share * phase_share / 1_000
}

/// Whether the head provokes a thump.
///
/// Sprinting past within five cells or
/// creeping within two reads as a predator:
/// a foot thumps and the mob bounds. A
/// quiet player four to eight cells from
/// the centroid, not sprinting, is tolerated
/// and can witness the bout.
#[must_use]
pub const fn kangaroo_thump(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the kangaroo engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KangarooEvent {
    /// A joey was born into a pouch.
    Born { coat: KangarooCoat },
    /// A young-at-foot matured into the mob.
    Matured {
        coat: KangarooCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch at foot.
    Emerged { coat: KangarooCoat },
    /// The mob out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// Two big males stood up to box.
    BoutStarted { coat: KangarooCoat },
    /// A witnessed bout paid.
    BoutWitnessed {
        coat: KangarooCoat,
        boxers: u32,
        grazers: u32,
        points: u32,
        total: u32,
    },
    /// A bout finished, unwitnessed or unpaid.
    Bout { coat: KangarooCoat },
    /// A foot thumped; the mob stared.
    Thump { count: u32 },
    /// The mob bounded away.
    Bounded { count: u32 },
    /// A grass lawn cropped out under grazing.
    GrassThinned { coat: KangarooCoat },
    /// Heat sent the mob to shade.
    ShadeRest { count: u32 },
    /// Frost huddled the mob down.
    Huddle { count: u32 },
    /// The head crossed a worn hop trail.
    TrailHit { strength: u8 },
}

/// The mob's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gathering/bout/shade latches, like neighbouring engines"
)]
#[serde(default)]
pub struct KangarooEngine {
    /// Kangaroo marks visible (F18 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Open-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Shade-scrape strength per cell.
    pub shade: Vec<u8>,
    /// Grass-lawn strength per cell: cropped
    /// down by grazers, recovering rested.
    pub grass: Vec<u8>,
    /// Hop-trail strength per cell, fading
    /// only very slowly (easy going).
    pub trails: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Kangaroo>,
    /// Whether the founding mob was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Kangaroos currently out with the mob.
    pub out_count: u32,
    /// Kangaroos currently grazing.
    pub grazing_count: u32,
    /// Kangaroos currently boxing.
    pub boxing_count: u32,
    /// Kangaroos currently hopping to rejoin.
    pub hopping_count: u32,
    /// Kangaroos resting in shade.
    pub resting_count: u32,
    /// Joeys currently riding in a pouch.
    pub pouch_count: u32,
    /// Kangaroos alert or bounding.
    pub alarmed_count: u32,
    /// Mob cohesion permille: share of the
    /// grown mob within seven cells of the
    /// centroid.
    pub cohesion: u32,
    /// Mob centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Ticks left in the current bout.
    pub bout_ticks_left: u32,
    /// Witness ticks kept this bout.
    pub witness_ticks: u32,
    /// Ticks of huddle recovery left.
    pub huddle_recovery: u32,
    /// Whether a bout is being witnessed
    /// beside the head.
    pub watching: bool,
    /// Whether heat has sent the mob to
    /// shade this tick.
    pub heat_retreat: bool,
    /// Trail strength under the head.
    pub head_trail: u8,
    /// Shade strength under the head.
    pub head_shade: u8,
    /// Grass strength under the head.
    pub head_grass: u8,
    /// Shade cells as of the last tick.
    pub shade_cells: u32,
    /// Grass cells as of the last tick.
    pub grass_cells: u32,
    /// Habitat cells as of the last tick.
    pub habitat_cells: u32,
    /// Trail cells as of the last tick.
    pub trail_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub hops: u32,
    pub crawls: u32,
    pub gatherings: u32,
    pub bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub thumps: u32,
    pub alarmed: u32,
    pub bounds: u32,
    pub grazes: u32,
    pub grass_thinnings: u32,
    pub boxing_ticks: u32,
    pub pouch_ticks: u32,
    pub shade_ticks: u32,
    pub shade_rests: u32,
    pub huddles: u32,
    pub trail_ticks: u32,
    pub peak_boxing: u32,
    pub peak_grazing: u32,
    pub peak_alarmed: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    thump_cooldown: u32,
    bout_cooldown: u32,
    /// Anti-farm gate: one paid bout per
    /// long while, however steady the mob.
    bout_gate: u32,
    was_shade: bool,
    was_huddle: bool,
    was_on_trail: bool,
}

impl Default for KangarooEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            shade: Vec::new(),
            grass: Vec::new(),
            trails: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Dusk,
            activity: 0,
            joeys: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            grazing_count: 0,
            boxing_count: 0,
            hopping_count: 0,
            resting_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            bout_ticks_left: 0,
            witness_ticks: 0,
            huddle_recovery: 0,
            watching: false,
            heat_retreat: false,
            head_trail: 0,
            head_shade: 0,
            head_grass: 0,
            shade_cells: 0,
            grass_cells: 0,
            habitat_cells: 0,
            trail_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            hops: 0,
            crawls: 0,
            gatherings: 0,
            bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            thumps: 0,
            alarmed: 0,
            bounds: 0,
            grazes: 0,
            grass_thinnings: 0,
            boxing_ticks: 0,
            pouch_ticks: 0,
            shade_ticks: 0,
            shade_rests: 0,
            huddles: 0,
            trail_ticks: 0,
            peak_boxing: 0,
            peak_grazing: 0,
            peak_alarmed: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            toggles: 0,
            gathering_cooldown: 0,
            thump_cooldown: 0,
            bout_cooldown: 0,
            bout_gate: 0,
            was_shade: false,
            was_huddle: false,
            was_on_trail: false,
        }
    }
}

/// Deterministic cell hash: same dusk, same mob.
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

impl KangarooEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding mob
    /// re-seeded on the next tick's real ground.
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
        self.shade = vec![0; cells];
        self.grass = vec![0; cells];
        self.trails = vec![0; cells];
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
    pub fn shade_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.shade.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn grass_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.grass.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn trail_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.trails.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, boxers, and any alarm
    /// flash — a grazing juvenile does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == KangarooStage::Adult
                || s.behavior == KangarooBehavior::Boxing
                || s.alert_ticks > 0
                || s.flee_ticks > 0
        })
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches). A joey
    /// in the pouch rides at its mother's cell
    /// and is not shown separately.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Kangaroo> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != KangarooBehavior::Pouch
            })
            .max_by_key(|s| match s.stage {
                KangarooStage::Adult => 2,
                KangarooStage::Juvenile => 1,
                KangarooStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests). A staged adult is female;
    /// use `add_ranked` for a chosen sex/rank.
    pub fn add(
        &mut self,
        pos: Point,
        coat: KangarooCoat,
        stage: KangarooStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and dominance rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: KangarooCoat,
        stage: KangarooStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < KANGAROO_POPULATION_CAP {
            self.population.push(Kangaroo {
                pos,
                coat,
                stage,
                male,
                rank,
                ..Kangaroo::default()
            });
        }
        self.generated = true;
    }

    /// Stage a shade scrape directly.
    pub fn add_shade(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.shade.get_mut(idx))
        {
            *cell = strength.min(KANGAROO_MAX);
        }
        self.generated = true;
    }

    /// Stage a grass lawn directly.
    pub fn add_grass(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.grass.get_mut(idx))
        {
            *cell = strength.min(KANGAROO_MAX);
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when a female may take a joey.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / KANGAROO_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &KangarooFields<'_>, idx: usize) -> u8 {
        kangaroo_habitat_strength(
            KangarooFields::get(fields.depth, idx),
            KangarooFields::get(fields.moisture, idx),
            KangarooFields::get(fields.density, idx),
            KangarooFields::get(fields.flame, idx),
        )
    }

    /// The leading adult: highest rank.
    fn leader(&self) -> Option<Kangaroo> {
        self.population
            .iter()
            .filter(|s| s.stage == KangarooStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the living mob.
    fn refresh_mob_metrics(&mut self) {
        let grown: Vec<&Kangaroo> = self
            .population
            .iter()
            .filter(|s| s.stage != KangarooStage::Joey)
            .collect();
        if grown.is_empty() {
            self.leader_rank = 0;
            self.cohesion = 0;
            return;
        }
        let n = u32::try_from(grown.len()).unwrap_or(1).max(1);
        let sum_x: u32 =
            grown.iter().map(|s| u32::from(s.pos.x)).sum();
        let sum_y: u32 =
            grown.iter().map(|s| u32::from(s.pos.y)).sum();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board coords fit u16"
        )]
        {
            self.centroid = Point {
                x: (sum_x / n) as u16,
                y: (sum_y / n) as u16,
            };
        }
        let near = grown
            .iter()
            .filter(|s| {
                manhattan(s.pos, self.centroid)
                    <= KANGAROO_HOP_RANGE
            })
            .count();
        self.cohesion = u32::try_from(near).unwrap_or(0)
            * 1_000
            / n;
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
    }

    /// Seed shade scrapes and grass lawns
    /// spaced over the best open ground, then
    /// the founding mob around the best cell
    /// with ranks already sorted, joeys in
    /// pouches, so the mob is visible from
    /// the first minute. On a bare board the
    /// most open ground stands in.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &KangarooFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 4)
            .collect();
        if ranked.is_empty() {
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        9u8.saturating_sub(KangarooFields::get(
                            fields.moisture,
                            idx,
                        )),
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
                cell_hash(self.seed, point.x, point.y, 0x0A60),
            )
        });
        let mut shade_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if shade_points.len()
                >= usize::try_from(KANGAROO_SHADE_CAP).unwrap_or(8)
            {
                break;
            }
            let point = self.point_of(idx);
            if shade_points
                .iter()
                .any(|&m| manhattan(m, point) < 6)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0A61);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_shade(point, strength);
            shade_points.push(point);
        }
        let mut grass_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if grass_points.len()
                >= usize::try_from(KANGAROO_GRASS_CAP)
                    .unwrap_or(14)
            {
                break;
            }
            let point = self.point_of(idx);
            if grass_points
                .iter()
                .any(|&m| manhattan(m, point) < 4)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0A62);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_grass(point, strength);
            grass_points.push(point);
        }
        // Home needs room for the founding
        // offsets: prefer a cell three in from
        // every wall, else the best cell there is.
        let home_idx = ranked
            .iter()
            .find(|&&(_, idx)| {
                let point = self.point_of(idx);
                point.x >= 3
                    && point.y >= 3
                    && point.x + 3 < self.width
                    && point.y + 3 < self.height
            })
            .or_else(|| ranked.first())
            .map(|&(_, idx)| idx);
        let Some(home_idx) = home_idx else {
            return;
        };
        let home = self.point_of(home_idx);
        let offsets: [(i32, i32); 11] = [
            (0, 0),
            (1, 0),
            (-1, 1),
            (2, 1),
            (-2, -1),
            (1, -2),
            (-1, -2),
            (0, 2),
            (2, -1),
            (-2, 2),
            (3, 0),
        ];
        let stages = [
            KangarooStage::Adult,
            KangarooStage::Adult,
            KangarooStage::Adult,
            KangarooStage::Adult,
            KangarooStage::Adult,
            KangarooStage::Adult,
            KangarooStage::Juvenile,
            KangarooStage::Juvenile,
            KangarooStage::Joey,
            KangarooStage::Joey,
            KangarooStage::Joey,
        ];
        for (i, stage) in stages.iter().enumerate() {
            let (dx, dy) = offsets[i];
            let (Ok(nx), Ok(ny)) = (
                u16::try_from(i32::from(home.x) + dx),
                u16::try_from(i32::from(home.y) + dy),
            ) else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0A63);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Kangaroo {
                pos: point,
                coat: KangarooCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                belly: 4 + u8::try_from(roll % 5).unwrap_or(0),
                behavior: if *stage == KangarooStage::Joey {
                    KangarooBehavior::Pouch
                } else {
                    KangarooBehavior::Grazing
                },
                ..Kangaroo::default()
            });
        }
        self.refresh_mob_metrics();
    }
}

impl KangarooEngine {
    fn lay_trail(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.trails.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(KANGAROO_MAX));
        }
    }

    /// Whether this kangaroo is out right now:
    /// not alert, bounding, or in a pouch, and
    /// the hour is kind.
    fn is_out(&self, kangaroo: &Kangaroo) -> bool {
        kangaroo.alert_ticks == 0
            && kangaroo.flee_ticks == 0
            && kangaroo.stage != KangarooStage::Joey
            && self.activity >= 300
    }

    /// Best grass strength within cropping
    /// range (one cell) of a kangaroo.
    fn grass_near(&self, pos: Point) -> Option<(Point, u8)> {
        let mut best: Option<(Point, u8)> = None;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let (Ok(nx), Ok(ny)) = (
                    u16::try_from(i32::from(pos.x) + dx),
                    u16::try_from(i32::from(pos.y) + dy),
                ) else {
                    continue;
                };
                let point = Point { x: nx, y: ny };
                let strength = self.grass_at(point);
                if strength >= KANGAROO_GRASS_GRAZE_MIN
                    && best.is_none_or(|(_, s)| strength > s)
                {
                    best = Some((point, strength));
                }
            }
        }
        best
    }

    /// Nearest strong cell of a field to a
    /// point (shade scrapes and lawns).
    fn nearest_field(
        &self,
        field: &[u8],
        from: Point,
        min: u8,
    ) -> Option<Point> {
        let mut best: Option<(u32, Point)> = None;
        for (idx, &strength) in field.iter().enumerate() {
            if strength < min {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// One step toward a target, preferring
    /// the axis with more ground to cover.
    /// A hop takes this step twice: the same
    /// line, two cells, on stored energy.
    fn step_toward(&self, from: Point, to: Point) -> Point {
        if from == to {
            return from;
        }
        let dx = i32::from(to.x) - i32::from(from.x);
        let dy = i32::from(to.y) - i32::from(from.y);
        let (sx, sy) = if dx.abs() >= dy.abs() && dx != 0 {
            (dx.signum(), 0)
        } else {
            (0, dy.signum())
        };
        let (Ok(nx), Ok(ny)) = (
            u16::try_from(i32::from(from.x) + sx),
            u16::try_from(i32::from(from.y) + sy),
        ) else {
            return from;
        };
        let next = Point { x: nx, y: ny };
        if self.interior(next) { next } else { from }
    }

    /// A hop toward a target: two cells if
    /// the ground allows, one if it does not.
    fn hop_toward(&self, from: Point, to: Point) -> Point {
        let first = self.step_toward(from, to);
        if first == from {
            return from;
        }
        let second = self.step_toward(first, to);
        if second == first { first } else { second }
    }

    /// A bound away from a threat: hop the
    /// other way, two cells at a time.
    fn bound_away(&self, from: Point, threat: Point) -> Point {
        let dx = i32::from(from.x) - i32::from(threat.x);
        let dy = i32::from(from.y) - i32::from(threat.y);
        let (sx, sy) = if dx.abs() >= dy.abs() && dx != 0 {
            (dx.signum(), 0)
        } else if dy != 0 {
            (0, dy.signum())
        } else {
            (1, 0)
        };
        let mut pos = from;
        for _ in 0..2 {
            let (Ok(nx), Ok(ny)) = (
                u16::try_from(i32::from(pos.x) + sx),
                u16::try_from(i32::from(pos.y) + sy),
            ) else {
                break;
            };
            let next = Point { x: nx, y: ny };
            if !self.interior(next) {
                break;
            }
            pos = next;
        }
        pos
    }

    /// The two boxers: the highest-rank
    /// well-fed adult males, if a bout can
    /// stand. Boxing is a settled-mob ritual,
    /// not a scramble: hungry males graze.
    fn boxers(&self) -> Vec<usize> {
        let mut males: Vec<usize> = self
            .population
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.stage == KangarooStage::Adult
                    && s.male
                    // Hungry males will not start a
                    // bout, but a bout already
                    // standing does not dissolve as
                    // the boxers spend their belly.
                    && (s.belly >= 4
                        || self.bout_ticks_left > 0)
                    && s.alert_ticks == 0
                    && s.flee_ticks == 0
            })
            .map(|(i, _)| i)
            .collect();
        males.sort_by_key(|&i| {
            std::cmp::Reverse(self.population[i].rank)
        });
        males.truncate(2);
        if males.len() == 2 { males } else { Vec::new() }
    }

    /// One kangaroo tick: refresh the ground,
    /// age every stage, graze / crawl / hop /
    /// box / thump / bound as a mob, fade the
    /// fields. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, gaits, bout, thump"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &KangarooFields<'_>,
    ) -> Vec<KangarooEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.shade = vec![0; cells];
            self.grass = vec![0; cells];
            self.trails = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity =
            kangaroo_activity_permille(phase, front);
        self.heat_retreat = front == Front::Heatwave
            && phase == SunPhase::Day;
        for idx in 0..self.cells() {
            self.habitat[idx] = Self::habitat_of(fields, idx);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        self.gathering_cooldown =
            self.gathering_cooldown.saturating_sub(1);
        self.thump_cooldown =
            self.thump_cooldown.saturating_sub(1);
        self.bout_cooldown =
            self.bout_cooldown.saturating_sub(1);
        self.bout_gate = self.bout_gate.saturating_sub(1);
        self.huddle_recovery =
            self.huddle_recovery.saturating_sub(1);

        // Lifecycle: age, emerge, mature,
        // depart, take a joey.
        let mut matured_now: Vec<KangarooCoat> = Vec::new();
        let mut emerged_now: Vec<KangarooCoat> = Vec::new();
        for kangaroo in &mut self.population {
            kangaroo.age = kangaroo.age.saturating_add(1);
            match kangaroo.stage {
                KangarooStage::Joey
                    if kangaroo.age >= KANGAROO_JOEY_TICKS =>
                {
                    kangaroo.stage = KangarooStage::Juvenile;
                    kangaroo.age = 0;
                    kangaroo.behavior =
                        KangarooBehavior::Grazing;
                    emerged_now.push(kangaroo.coat);
                },
                KangarooStage::Juvenile
                    if kangaroo.age
                        >= KANGAROO_JUVENILE_TICKS =>
                {
                    kangaroo.stage = KangarooStage::Adult;
                    kangaroo.age = 0;
                    matured_now.push(kangaroo.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == KangarooStage::Adult
                && s.age >= KANGAROO_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == KangarooStage::Adult)
            .count();
        if adults_now > KANGAROO_ADULT_CAP {
            // The lowest-rank adults disperse,
            // as subordinate males do.
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    s.stage == KangarooStage::Adult
                })
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - KANGAROO_ADULT_CAP;
            let mut drop: Vec<usize> =
                order.into_iter().take(excess).collect();
            drop.sort_unstable_by(|a, b| b.cmp(a));
            for i in drop {
                self.population.remove(i);
            }
        }
        self.refresh_mob_metrics();
        for coat in emerged_now {
            self.emergences = self.emergences.saturating_add(1);
            events.push(KangarooEvent::Emerged { coat });
        }
        for coat in matured_now {
            self.matured = self.matured.saturating_add(1);
            let witnessed =
                manhattan(head, self.centroid) <= 8;
            let points = if witnessed {
                self.witnessed =
                    self.witnessed.saturating_add(1);
                coat.mature_points()
            } else {
                0
            };
            events.push(KangarooEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a joey in season,
        // if she is not already carrying one.
        let females = self
            .population
            .iter()
            .filter(|s| {
                s.stage == KangarooStage::Adult && !s.male
            })
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|s| s.stage == KangarooStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < KANGAROO_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == KangarooStage::Adult && !s.male
                })
                .max_by_key(|s| s.rank)
                .copied()
        {
            let roll = cell_hash(
                self.seed,
                mother.pos.x,
                mother.pos.y,
                self.ticks,
            );
            self.population.push(Kangaroo {
                pos: mother.pos,
                coat: mother.coat,
                stage: KangarooStage::Joey,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: KangarooBehavior::Pouch,
                ..Kangaroo::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(KangarooEvent::Born {
                coat: mother.coat,
            });
        }

        // Frost huddle and heat shade: the
        // mob stops and stays stopped.
        let huddling = self.activity == 0
            && front == Front::Frost;
        if huddling && !self.was_huddle {
            let count = u32::try_from(self.population.len())
                .unwrap_or(0);
            if count > 0 {
                self.huddles = self.huddles.saturating_add(1);
                self.huddle_recovery =
                    KANGAROO_HUDDLE_RECOVERY;
                self.bout_ticks_left = 0;
                events.push(KangarooEvent::Huddle { count });
            }
        }
        self.was_huddle = huddling;
        if self.heat_retreat && !self.was_shade {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != KangarooStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.shade_rests =
                    self.shade_rests.saturating_add(1);
                events.push(KangarooEvent::ShadeRest { count });
            }
        }
        self.was_shade = self.heat_retreat;

        // The thump: the nearest out kangaroo
        // decides whether a foot comes down.
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        if self.thump_cooldown == 0
            && let Some(dist) = nearest_out
            && kangaroo_thump(dist, sprinting)
        {
            let mut count = 0u32;
            for kangaroo in &mut self.population {
                if kangaroo.stage != KangarooStage::Joey
                    && kangaroo.flee_ticks == 0
                {
                    count += 1;
                    kangaroo.alert_ticks =
                        KANGAROO_ALERT_TICKS;
                    kangaroo.behavior =
                        KangarooBehavior::Alert;
                }
            }
            if count > 0 {
                self.thumps = self.thumps.saturating_add(1);
                self.alarmed = self.alarmed.saturating_add(count);
                self.thump_cooldown = KANGAROO_THUMP_COOLDOWN;
                // A thump ends any bout: nobody
                // boxes through an alarm.
                self.bout_ticks_left = 0;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(KangarooEvent::Thump { count });
            }
        }

        let mob_out = self.activity >= 300
            && !self.heat_retreat
            && self.huddle_recovery == 0;

        // Boxing: two well-fed big males stand
        // up while the mob grazes on. A bout
        // starts only on a settled mob.
        let grazers_now = self
            .population
            .iter()
            .filter(|s| {
                s.behavior == KangarooBehavior::Grazing
                    && self.is_out(s)
            })
            .count();
        if mob_out
            && self.bout_ticks_left == 0
            && self.bout_cooldown == 0
            && grazers_now >= 3
            && self.boxers().len() == 2
        {
            self.bout_ticks_left = KANGAROO_BOUT_TICKS;
            self.witness_ticks = 0;
            let coat = self
                .leader()
                .map_or(KangarooCoat::Grey, |l| l.coat);
            events.push(KangarooEvent::BoutStarted { coat });
        }
        let boxer_idx = if self.bout_ticks_left > 0 {
            self.boxers()
        } else {
            Vec::new()
        };

        // Movement and work, on step ticks.
        let stepping =
            self.ticks.is_multiple_of(KANGAROO_STEP_TICKS);
        let shade = self.shade.clone();
        let centroid = self.centroid;
        // Mothers for joeys to ride with: the
        // nearest adult female's cell.
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| {
                s.stage == KangarooStage::Adult && !s.male
            })
            .map(|s| s.pos)
            .collect();
        let mut grass_crops: Vec<Point> = Vec::new();
        let mut thinned: Vec<KangarooCoat> = Vec::new();
        let mut bounded_now = 0u32;
        for i in 0..self.population.len() {
            let s = self.population[i];
            // Alarm states run down first:
            // stare, then bound.
            if s.alert_ticks > 0 {
                let kangaroo = &mut self.population[i];
                kangaroo.alert_ticks -= 1;
                if kangaroo.alert_ticks == 0 {
                    kangaroo.flee_ticks =
                        KANGAROO_FLEE_TICKS;
                    kangaroo.behavior =
                        KangarooBehavior::Fleeing;
                    bounded_now += 1;
                }
                continue;
            }
            if s.flee_ticks > 0 {
                if stepping {
                    let next = self.bound_away(s.pos, head);
                    if next != s.pos {
                        self.population[i].pos = next;
                        self.population[i].hop_total =
                            self.population[i]
                                .hop_total
                                .saturating_add(1);
                        self.hops =
                            self.hops.saturating_add(1);
                        self.lay_trail(next, 6);
                    }
                }
                let kangaroo = &mut self.population[i];
                kangaroo.flee_ticks -= 1;
                if kangaroo.flee_ticks == 0 {
                    kangaroo.behavior =
                        KangarooBehavior::Resting;
                }
                continue;
            }
            // Joeys ride: pouch cell is the
            // nearest mother's cell, belly
            // growing on hers.
            if s.stage == KangarooStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let kangaroo = &mut self.population[i];
                kangaroo.behavior = KangarooBehavior::Pouch;
                if let Some(&mother) = mothers.iter().min_by_key(
                    |&&m| manhattan(m, s.pos),
                ) {
                    kangaroo.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && kangaroo.belly < KANGAROO_BELLY_MAX
                {
                    kangaroo.belly += 1;
                }
                continue;
            }
            if !mob_out {
                // Shade, frost, or the hot day:
                // rest, in shade if there is any.
                let kangaroo = &mut self.population[i];
                kangaroo.behavior = KangarooBehavior::Resting;
                if self.heat_retreat {
                    self.shade_ticks =
                        self.shade_ticks.saturating_add(1);
                    if stepping
                        && self.shade_at(s.pos)
                            < KANGAROO_SHADE_MIN
                        && let Some(scrape) = self
                            .nearest_field(
                                &shade,
                                s.pos,
                                KANGAROO_SHADE_MIN,
                            )
                    {
                        let next =
                            self.step_toward(s.pos, scrape);
                        if next != s.pos {
                            self.population[i].pos = next;
                            self.population[i].crawl_total =
                                self.population[i]
                                    .crawl_total
                                    .saturating_add(1);
                            self.crawls =
                                self.crawls.saturating_add(1);
                        }
                    }
                }
                continue;
            }
            if boxer_idx.contains(&i) {
                self.boxing_ticks =
                    self.boxing_ticks.saturating_add(1);
                let kangaroo = &mut self.population[i];
                kangaroo.behavior = KangarooBehavior::Boxing;
                // Boxing costs: grappling and
                // kicking on a full belly.
                if self.ticks.is_multiple_of(45) {
                    kangaroo.belly =
                        kangaroo.belly.saturating_sub(1);
                }
                if stepping && manhattan(s.pos, centroid) > 2 {
                    let next =
                        self.step_toward(s.pos, centroid);
                    if next != s.pos {
                        self.population[i].pos = next;
                    }
                }
                continue;
            }
            // A straggler hops; a grazer crawls.
            // The fast gait is the cheap one:
            // hopping drains the belly slower
            // per cell than crawling does.
            if manhattan(s.pos, centroid) > KANGAROO_HOP_RANGE
            {
                let kangaroo = &mut self.population[i];
                kangaroo.behavior = KangarooBehavior::Hopping;
                if stepping {
                    let next =
                        self.hop_toward(s.pos, centroid);
                    if next != s.pos {
                        self.population[i].pos = next;
                        self.population[i].hop_total =
                            self.population[i]
                                .hop_total
                                .saturating_add(1);
                        self.hops =
                            self.hops.saturating_add(1);
                        self.lay_trail(next, 6);
                    }
                }
                continue;
            }
            // Grazing: crop a lawn if one is
            // near, else crawl pentapedally
            // toward the best lawn by the mob.
            self.population[i].behavior =
                KangarooBehavior::Grazing;
            // The mob grazes as a mob: a lawn
            // far from the centroid is not worth
            // scattering for, however green.
            let anchored =
                manhattan(s.pos, centroid) <= 8;
            if anchored
                && let Some((lawn, _)) = self.grass_near(s.pos)
            {
                if self.ticks.is_multiple_of(12) {
                    grass_crops.push(lawn);
                    self.grazes = self.grazes.saturating_add(1);
                    let kangaroo = &mut self.population[i];
                    if kangaroo.belly < KANGAROO_BELLY_MAX
                        && self.ticks.is_multiple_of(24)
                    {
                        kangaroo.belly += 1;
                    }
                }
            } else if stepping {
                let target = self
                    .nearest_field(
                        &self.grass.clone(),
                        s.pos,
                        KANGAROO_GRASS_GRAZE_MIN,
                    )
                    .filter(|&lawn| {
                        manhattan(lawn, centroid) <= 8
                    })
                    .unwrap_or(centroid);
                let next = self.step_toward(s.pos, target);
                if next != s.pos {
                    self.population[i].pos = next;
                    self.population[i].crawl_total =
                        self.population[i]
                            .crawl_total
                            .saturating_add(1);
                    self.crawls =
                        self.crawls.saturating_add(1);
                    // Crawling costs more per cell
                    // than hopping: the tail and
                    // forepaws do the work.
                    if self.crawls.is_multiple_of(24) {
                        let kangaroo =
                            &mut self.population[i];
                        kangaroo.belly =
                            kangaroo.belly.saturating_sub(1);
                    }
                }
            }
        }
        if bounded_now > 0 {
            self.bounds = self.bounds.saturating_add(1);
            events.push(KangarooEvent::Bounded {
                count: bounded_now,
            });
        }
        // Grazing crops lawns; rested lawns
        // recover (below).
        for lawn in grass_crops {
            if let Some(idx) = self.index(lawn)
                && let Some(cell) = self.grass.get_mut(idx)
            {
                let before = *cell;
                *cell = cell.saturating_sub(1);
                if before > KANGAROO_GRASS_THIN
                    && *cell <= KANGAROO_GRASS_THIN
                {
                    self.grass_thinnings =
                        self.grass_thinnings.saturating_add(1);
                    if let Some(leader) = self.leader() {
                        thinned.push(leader.coat);
                    }
                }
            }
        }
        for coat in thinned {
            events.push(KangarooEvent::GrassThinned { coat });
        }
        // Mothers carrying joeys pay for the
        // pouch out of their own belly.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == KangarooStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == KangarooStage::Adult
                            && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                mother.belly = mother.belly.saturating_sub(1);
            }
        }

        // Counts, cohesion, and peaks.
        self.refresh_mob_metrics();
        self.joeys = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.grazing_count = 0;
        self.boxing_count = 0;
        self.hopping_count = 0;
        self.resting_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        for s in &self.population {
            match s.stage {
                KangarooStage::Joey => self.joeys += 1,
                KangarooStage::Juvenile => {
                    self.juveniles += 1;
                },
                KangarooStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                KangarooBehavior::Grazing => {
                    self.grazing_count += 1;
                },
                KangarooBehavior::Boxing => {
                    self.boxing_count += 1;
                },
                KangarooBehavior::Hopping => {
                    self.hopping_count += 1;
                },
                KangarooBehavior::Resting => {
                    self.resting_count += 1;
                },
                KangarooBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                KangarooBehavior::Alert
                | KangarooBehavior::Fleeing => {
                    self.alarmed_count += 1;
                },
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.peak_boxing =
            self.peak_boxing.max(self.boxing_count);
        self.peak_grazing =
            self.peak_grazing.max(self.grazing_count);
        self.peak_alarmed =
            self.peak_alarmed.max(self.alarmed_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion =
            self.peak_cohesion.max(self.cohesion);

        // Gathering: the mob out together and
        // cohesive on the open ground.
        if self.out_count >= KANGAROO_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown =
                KANGAROO_GATHERING_COOLDOWN;
            events.push(KangarooEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Witness the bout: boxers up, grazers
        // trusting them head-down.
        let head_dist = manhattan(head, self.centroid);
        self.watching = self.bout_ticks_left > 0
            && self.boxing_count >= 2
            && (4..=8).contains(&head_dist)
            && !sprinting;
        if self.bout_ticks_left > 0 {
            if self.watching {
                self.witness_ticks =
                    self.witness_ticks.saturating_add(1);
            }
            self.bout_ticks_left -= 1;
            if self.bout_ticks_left == 0 {
                self.bouts = self.bouts.saturating_add(1);
                self.bout_cooldown = KANGAROO_BOUT_COOLDOWN;
                let coat = self
                    .leader()
                    .map_or(KangarooCoat::Grey, |l| l.coat);
                if self.witness_ticks >= KANGAROO_WITNESS_TICKS
                    && self.bout_gate == 0
                {
                    let dusk_bonus = if phase == SunPhase::Dusk
                        || phase == SunPhase::Dawn
                    {
                        6
                    } else {
                        0
                    };
                    let points = KANGAROO_BOUT_POINTS
                        + coat.bout_points()
                        + self.boxing_count * 3
                        + self.grazing_count
                        + self.pouch_count * 2
                        + dusk_bonus;
                    self.witnessed_bouts =
                        self.witnessed_bouts.saturating_add(1);
                    self.bout_points =
                        self.bout_points.saturating_add(points);
                    self.bout_gate = KANGAROO_PAID_COOLDOWN;
                    events.push(KangarooEvent::BoutWitnessed {
                        coat,
                        boxers: self.boxing_count,
                        grazers: self.grazing_count,
                        points,
                        total: self.witnessed_bouts,
                    });
                } else {
                    events.push(KangarooEvent::Bout { coat });
                }
                self.witness_ticks = 0;
                self.watching = false;
            }
        } else {
            self.watching = false;
        }

        // Fields: trails fade slowly, lawns
        // recover rested.
        if self.ticks.is_multiple_of(30) {
            for cell in &mut self.trails {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(45) {
            for (idx, cell) in self.grass.iter_mut().enumerate()
            {
                if *cell > 0
                    && *cell < KANGAROO_MAX
                    && self.habitat.get(idx).copied().unwrap_or(0)
                        >= 4
                {
                    *cell += 1;
                }
            }
        }
        self.shade_cells = u32::try_from(
            self.shade.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.grass_cells = u32::try_from(
            self.grass.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.trail_cells = u32::try_from(
            self.trails.iter().filter(|&&c| c >= 3).count(),
        )
        .unwrap_or(0);

        // Head over the fields.
        self.head_trail = self.trail_at(head);
        self.head_shade = self.shade_at(head);
        self.head_grass = self.grass_at(head);
        if self.head_trail >= KANGAROO_TRAIL_MIN {
            self.trail_ticks =
                self.trail_ticks.saturating_add(1);
            if !self.was_on_trail {
                events.push(KangarooEvent::TrailHit {
                    strength: self.head_trail,
                });
            }
            self.was_on_trail = true;
        } else {
            self.was_on_trail = false;
        }
        events
    }
}

impl KangarooEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "huddled against the frost";
        }
        if self.huddle_recovery > 0 && self.activity <= 150 {
            return "huddle recovery";
        }
        if self.heat_retreat {
            return "resting in the shade";
        }
        if self.activity < 300 {
            return "waiting out the weather";
        }
        if self.alarmed_count > 0 && self.out_count == 0 {
            return "thump — mob bounding away";
        }
        if self.watching && self.bout_ticks_left > 0 {
            return "bout under your witness";
        }
        if self.boxing_count >= 2 {
            return "big males boxing, mob grazing";
        }
        if self.hopping_count >= 2 {
            return "stragglers hopping to rejoin";
        }
        if self.out_count >= KANGAROO_GATHERING_MIN {
            return "mob together on the open ground";
        }
        if self.out_count > 0 {
            return "grazing the open ground";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: upright stare
    /// (`!`) over bound (`»`) over boxing
    /// (`⚔`) over resting (`◐`) over adult
    /// (`♞`) over young-at-foot (`♟`) over
    /// joey (`▪`) over shade (`♣`) over grass
    /// lawn (`ψ`) over hop trail (`∿`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.alert_ticks > 0 {
                return Some('!');
            }
            if s.flee_ticks > 0 {
                return Some('»');
            }
            return Some(match s.behavior {
                KangarooBehavior::Boxing => '⚔',
                KangarooBehavior::Resting
                    if self.heat_retreat
                        || self.activity < 300 =>
                {
                    '◐'
                },
                _ => match s.stage {
                    KangarooStage::Adult => '♞',
                    KangarooStage::Juvenile => '♟',
                    KangarooStage::Joey => '▪',
                },
            });
        }
        if self.shade_at(point) >= KANGAROO_SHADE_MIN {
            return Some('♣');
        }
        if self.grass_at(point) >= KANGAROO_GRASS_GRAZE_MIN {
            return Some('ψ');
        }
        if self.trail_at(point) >= KANGAROO_TRAIL_MIN {
            return Some('∿');
        }
        None
    }

    /// The colour a kangaroo actually shows:
    /// paler upright and staring, deeper red
    /// in the bout.
    fn shown_color(kangaroo: &Kangaroo) -> (u8, u8, u8) {
        let (r, g, b) = kangaroo.coat.color();
        if kangaroo.alert_ticks > 0 {
            return (
                r.saturating_add(50),
                g.saturating_add(45),
                b.saturating_add(40),
            );
        }
        if kangaroo.behavior == KangarooBehavior::Boxing {
            return (
                r.saturating_add(30),
                g.saturating_sub(10),
                b.saturating_sub(10),
            );
        }
        (r, g, b)
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(Self::shown_color(&s));
        }
        if self.shade_at(point) >= KANGAROO_SHADE_MIN {
            return Some((110, 130, 85));
        }
        if self.grass_at(point) >= KANGAROO_GRASS_GRAZE_MIN {
            return Some((140, 165, 90));
        }
        if self.trail_at(point) >= KANGAROO_TRAIL_MIN {
            return Some((195, 165, 120));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a kangaroo (paler staring,
    /// deeper boxing), shade green, lawn
    /// green, trail dust. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.alert_ticks > 0 || s.flee_ticks > 0 {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                KangarooStage::Adult => 0.42,
                KangarooStage::Juvenile => 0.32,
                KangarooStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let shade = self.shade_at(point);
        if shade >= 3 {
            return Some((
                (110, 130, 85),
                f32::from(shade).mul_add(0.04, 0.04),
            ));
        }
        let grass = self.grass_at(point);
        if grass >= 3 {
            return Some((
                (140, 165, 90),
                f32::from(grass).mul_add(0.03, 0.04),
            ));
        }
        let trail = self.trail_at(point);
        if trail >= 3 {
            return Some((
                (195, 165, 120),
                f32::from(trail).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "kangaroo {} · {} adult · {} out · {} grazing · {} boxing · {} hopping · {} resting · {} alarmed · {} young-at-foot · {} joey ({} in pouch) · cohesion {} [F18]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.grazing_count,
            self.boxing_count,
            self.hopping_count,
            self.resting_count,
            self.alarmed_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.cohesion,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts >= 2 && self.gatherings >= 1 {
            "Mob Elder"
        } else if self.witnessed_bouts >= 2 {
            "Bout Witness"
        } else if self.witnessed_bouts >= 1
            || self.emergences >= 2
        {
            "Pouch Watcher"
        } else if self.gatherings >= 1 || self.matured >= 2 {
            "Mob Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Ground Spotter"
        } else {
            "Outback Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "kangaroo: {} matured ({} witnessed), {} birth(s), {} emergence(s), {} hop(s), {} crawl(s), {} gathering(s), {} bout(s) ({} witnessed +{} pts), {} thump(s) ({} alarmed, {} bound(s)), {} graze(s), {} grass thinning(s), {} boxing tick(s), {} pouch tick(s), {} shade rest(s), {} huddle(s), {} trail tick(s), peak {} adult / {} out / {} boxing / {} grazing / {} alarmed, peak cohesion {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.hops,
            self.crawls,
            self.gatherings,
            self.bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.thumps,
            self.alarmed,
            self.bounds,
            self.grazes,
            self.grass_thinnings,
            self.boxing_ticks,
            self.pouch_ticks,
            self.shade_rests,
            self.huddles,
            self.trail_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_boxing,
            self.peak_grazing,
            self.peak_alarmed,
            self.peak_cohesion,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// kangaroo fields if they are stale.
    pub fn ensure_kangaroo(&mut self) {
        self.ensure_meerkat();
        self.kangaroo
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the kangaroo marks (F18), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_kangaroo_view(&mut self) -> bool {
        self.ensure_kangaroo();
        let view = self.kangaroo.toggle_view();
        self.emit_audio(AudioEvent::Kangaroo {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Kangaroo,
            if view {
                format!(
                    "Kangaroo view on: {}, {} adult(s) ({} out, {} grazing, {} boxing, {} hopping, {} resting, {} alarmed), {} young-at-foot, {} joey(s) ({} in pouch), cohesion {}; witness the bout from four to eight cells off and it pays, crowding the mob draws a thump and pays nothing",
                    self.kangaroo.display_state(),
                    self.kangaroo.adults,
                    self.kangaroo.out_count,
                    self.kangaroo.grazing_count,
                    self.kangaroo.boxing_count,
                    self.kangaroo.hopping_count,
                    self.kangaroo.resting_count,
                    self.kangaroo.alarmed_count,
                    self.kangaroo.juveniles,
                    self.kangaroo.joeys,
                    self.kangaroo.pouch_count,
                    self.kangaroo.cohesion,
                )
            } else {
                "Kangaroo view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Kangaroo: mob marks {} (F18 toggles; grazers crawl pentapedally, stragglers hop, big males box while the mob eats — witness the bout from four to eight cells off, never crowd the mob).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Kangaroo tick (see `kangaroo.rs`): the
    /// mob over the final flora and water.
    /// Runs after meerkat, before the
    /// Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every kangaroo event narrated"
    )]
    pub fn update_kangaroo(&mut self) {
        if self.state != GameState::Playing
            || !KangarooEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_kangaroo();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = KangarooFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.kangaroo.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Hop trails under the head are easy
        // going: a little stamina back.
        if self.kangaroo.head_trail >= KANGAROO_TRAIL_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                KangarooEvent::Matured {
                    coat,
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
                            format!("kangaroo +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the mob",
                                coat.name()
                            )
                        },
                    );
                },
                KangarooEvent::Emerged { coat } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "A {} joey came out of the pouch to graze at foot",
                            coat.name()
                        ),
                    );
                },
                KangarooEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "kangaroo MOB GATHERING".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "{out_count} kangaroos are out together on the open ground, cohesion {cohesion}"
                        ),
                    );
                },
                KangarooEvent::BoutStarted { coat } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 4,
                        detail: coat.thump_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "Two big males stood up to box in the {}'s mob; witness it from four to eight cells off",
                            coat.name()
                        ),
                    );
                },
                KangarooEvent::BoutWitnessed {
                    coat,
                    boxers,
                    grazers,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("kangaroo BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "You witnessed the {}'s mob box and it paid, +{points} points ({boxers} boxer(s) up, {grazers} grazing head-down, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                KangarooEvent::Bout { coat } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 4,
                        detail: coat.thump_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "The {}'s mob finished a steady bout on the open ground",
                            coat.name()
                        ),
                    );
                },
                KangarooEvent::Thump { count } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "kangaroo THUMP".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "A foot thumped and {count} kangaroo(s) stood upright and stared; crowding pays nothing — witness the bout from four to eight cells off"
                        ),
                    );
                },
                KangarooEvent::Bounded { count } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 2,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "{count} kangaroo(s) bounded away in great hops"
                        ),
                    );
                },
                KangarooEvent::GrassThinned { coat } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "A grass lawn cropped out under the {}'s mob; it moves on while the lawn recovers",
                            coat.name()
                        ),
                    );
                },
                KangarooEvent::TrailHit { strength } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        "You crossed a worn kangaroo hop trail; the beaten ground is easy going"
                            .to_string(),
                    );
                },
                KangarooEvent::ShadeRest { count } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "{count} kangaroo(s) settled into the shade, licking forearms against the heat"
                        ),
                    );
                },
                KangarooEvent::Huddle { count } => {
                    self.emit_audio(AudioEvent::Kangaroo {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Kangaroo,
                        format!(
                            "{count} kangaroo(s) huddled down; frost shuts the mob down and recovery is long"
                        ),
                    );
                },
                KangarooEvent::Born { .. } => {},
            }
        }
    }
}
