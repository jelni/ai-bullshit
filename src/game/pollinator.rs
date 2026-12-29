//! Pollinator Engine: the meadow finally flowers, and
//! something finally answers the flowers.
//!
//! Playtest evidence (2026-12-29, headless autopilot,
//! 3,000 ticks x seeds, debug): flora covers most of
//! the board, the Season Engine even rolls a Bloom
//! front, the snake carries seeds and spores — and
//! nothing ever blooms. No flower opens, no bee flies,
//! no fruit sets, no hive hangs in the canopy, and
//! honey — the one treasure a meadow guards — does not
//! exist. The vegetation is all leaf, forever.
//!
//! The Pollinator Engine puts the missing half of the
//! meadow's life cycle on the board:
//!
//! * **Bloom.** Every flora cell has a bloom capacity
//!   from its kind and niche: grass and brush flower
//!   hard, canopy flowers high, reeds barely, pine
//!   almost never, open water not at all. Bloom fronts
//!   and clear weather open flowers toward capacity;
//!   frost, heatwave, storm, and flame close them.
//! * **Hives and bees.** Deterministic founder hives
//!   hang in dense brush and canopy, spaced across the
//!   board, each launching a small workforce of real
//!   bee agents. A bee flies to open bloom, loads
//!   pollen, carries it to a second flower — that
//!   crossing is pollination — then hauls nectar home.
//!   Rain, storm, snowfall, and frost ground the
//!   workforce; a gale shoves bees downwind; flame
//!   eats hives.
//! * **Fruit.** Pollinated flowers set fruit that
//!   ripens while the bloom holds. The head harvests
//!   ripe fruit for points and stamina; prey graze
//!   toward it, so an orchard patch is a hunting
//!   ground. The snake is a pollinator too: crossing
//!   open bloom dusts it with pollen, and the next
//!   flower it crosses sets fruit.
//! * **Honey and the swarm.** Nectar trips bank honey
//!   in the hive. Crossing a ripe hive harvests it —
//!   the richest points on the board — and the colony
//!   answers: its bees chase the head and sting
//!   stamina away. Smoke calms bees (harvest under a
//!   smoke screen and nobody objects), and diving
//!   through water or smoke shakes a chase off. Theft
//!   is a verb with a price and two escapes.
//! * **Visible.** Hives, bees, bloom, and fruit paint
//!   in terminal, web, and screenshot; `[` toggles
//!   them, and the HUD segment reports the colony
//!   live.
//!
//! Pure arithmetic over flora kind/density, moisture,
//! water, flame, smoke, wind, and front: the same
//! meadow always blooms the same way, and the bees
//! fly the same routes in terminal, web, screenshot,
//! and replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks between bloom/fruit steps.
pub const POLLEN_STEP_TICKS: u64 = 12;
/// Ticks between bee movement steps.
pub const BEE_STEP_TICKS: u64 = 2;
/// Most open bloom a cell holds.
pub const BLOOM_MAX: u8 = 9;
/// Bloom at or above which a flower is open: bees
/// work it, pollen dusts the snake.
pub const BLOOM_OPEN_MIN: u8 = 5;
/// Ripest fruit gets.
pub const FRUIT_MAX: u8 = 9;
/// Fruit ripeness the head can harvest.
pub const FRUIT_RIPE_MIN: u8 = 5;
/// Strongest a hive gets.
pub const HIVE_MAX: u8 = 9;
/// Most honey a hive banks.
pub const HONEY_MAX: u8 = 9;
/// Banked honey worth robbing.
pub const HONEY_HARVEST_MIN: u8 = 4;
/// Bees one founder hive launches.
pub const BEES_PER_HIVE: usize = 6;
/// Most bees on the board at once.
pub const BEE_CAP: usize = 36;
/// Nectar deposits that bank one honey.
pub const NECTAR_PER_HONEY: u8 = 6;
/// Ticks a robbed colony stays angry.
pub const AGGRO_TICKS: u32 = 140;
/// Stamina one sting drains.
pub const STING_STAMINA: f32 = 9.0;
/// Stamina one harvested honey restores.
pub const HONEY_STAMINA: f32 = 4.0;
/// Stamina one harvested fruit restores.
pub const FRUIT_STAMINA: f32 = 5.0;
/// Open-bloom cells that count as a superbloom.
pub const SUPERBLOOM_CELLS: u32 = 80;
/// Smoke thickness that calms bees outright.
pub const SMOKE_CALM_MIN: u8 = 3;
/// Wind speed that shoves a flying bee downwind.
pub const BEE_DRIFT_WIND_MIN: i8 = 6;
/// Flowers a bee works before hauling nectar home.
pub const FLOWERS_PER_TRIP: u8 = 2;

/// What the pollinator layer under a cell currently
/// is, loudest first.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum PollenStage {
    #[default]
    Bare,
    /// Open flowers, no fruit yet.
    Bloom,
    /// Fruit standing, ripe or ripening.
    Fruit,
    /// A hive hangs here.
    Hive,
    /// The colony is angry and the head is near it.
    Swarm,
}

impl PollenStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bare => "Bare",
            Self::Bloom => "Bloom",
            Self::Fruit => "Fruit",
            Self::Hive => "Hive",
            Self::Swarm => "Swarm",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Bare => "🍃",
            Self::Bloom => "🌸",
            Self::Fruit => "🍎",
            Self::Hive => "🍯",
            Self::Swarm => "🐝",
        }
    }

    /// Index into the stage-tick ledger (head cell).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Bare => 0,
            Self::Bloom => 1,
            Self::Fruit => 2,
            Self::Hive => 3,
            Self::Swarm => 4,
        }
    }
}

/// How a front treats the bloom; intensity deepens
/// it. Bloom fronts open the meadow, frost and heat
/// shut it.
#[must_use]
pub fn front_pollinator(front: Front, intensity: u8) -> i32 {
    let base = match front {
        Front::Bloom => 4,
        Front::Clear => 2,
        Front::LeafFall => 1,
        Front::Fog | Front::Gale => 0,
        Front::Rain => -1,
        Front::Storm | Front::Snowfall | Front::Heatwave => -3,
        Front::Frost => -4,
    };
    if base < 0 {
        base - i32::from(intensity.saturating_sub(1))
    } else {
        base + i32::from(intensity.saturating_sub(1))
    }
}

/// Whether bees fly under a front at all. Rain,
/// storm, snow, and frost ground the workforce; a
/// gale still flies, badly.
#[must_use]
pub const fn bees_fly(front: Front) -> bool {
    !matches!(
        front,
        Front::Rain
            | Front::Storm
            | Front::Snowfall
            | Front::Frost
    )
}

/// How much bloom one cell can hold, 0..=`BLOOM_MAX`:
/// kind is destiny (brush and grass flower, pine and
/// reeds mostly do not), density is the plant, damp
/// ground helps, open water and flame hold nothing.
/// `kind` is the Flora Engine's kind code.
#[must_use]
pub fn bloom_capacity(
    density: u8,
    kind: u8,
    moisture: u8,
    depth: u8,
    flame: u8,
) -> u8 {
    if depth > 0 || flame > 0 || density < 3 {
        return 0;
    }
    let kind_bonus = match kind {
        // Grass and brush are the meadow's flowerbeds.
        1 => 1,
        3 => 2,
        // Canopy blossom, high and brief.
        4 => 1,
        // Reeds and pine keep their counsel.
        2 => -3,
        5 => -4,
        _ => -9,
    };
    let mut score = i32::from(density) + kind_bonus;
    if moisture >= 6 {
        score += 1;
    } else if moisture <= 1 {
        score -= 2;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0..=BLOOM_MAX"
    )]
    {
        score.clamp(0, i32::from(BLOOM_MAX)) as u8
    }
}

/// Landscape snapshots one pollinator tick reads.
/// Bundled so the tick signature stays honest as the
/// stack grows.
#[derive(Clone, Copy)]
pub struct PollenFields<'a> {
    pub density: &'a [u8],
    pub kind: &'a [u8],
    pub moisture: &'a [u8],
    pub depth: &'a [u8],
    pub flame: &'a [u8],
    pub smoke: &'a [u8],
    pub wind_vx: &'a [i8],
    pub wind_vy: &'a [i8],
}

impl PollenFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8, i8, i8) {
        (
            self.density.get(idx).copied().unwrap_or(0),
            self.kind.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.smoke.get(idx).copied().unwrap_or(0),
            self.wind_vx.get(idx).copied().unwrap_or(0),
            self.wind_vy.get(idx).copied().unwrap_or(0),
        )
    }
}

/// One bee: a real agent with a home, a route, and
/// cargo. Serialized with the run, so a rewind puts
/// every bee back where it was.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bee {
    pub pos: Point,
    pub home: Point,
    /// Flower the bee is currently routed to.
    pub target: Point,
    /// Flora kind code of carried pollen (0 = none).
    pub pollen_kind: u8,
    /// Cell the carried pollen came from.
    pub pollen_from: Point,
    /// Flowers worked on this trip.
    pub flowers_worked: u8,
    /// Hauling nectar home.
    pub returning: bool,
    /// Bee steps spent working the current flower
    /// before flying on (handling time).
    pub work_ticks: u8,
    /// Ticks until this bee may sting again.
    pub sting_cooldown: u16,
    /// Completed nectar trips.
    pub trips: u32,
}

impl Default for Bee {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            home: Point::default(),
            target: Point::default(),
            pollen_kind: 0,
            pollen_from: Point::default(),
            flowers_worked: 0,
            returning: false,
            work_ticks: 0,
            sting_cooldown: 0,
            trips: 0,
        }
    }
}

/// Something the pollinator engine wants announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollinatorEvent {
    /// The meadow opened into a superbloom.
    Superbloom { cells: u32 },
    /// A flower was pollinated and set fruit.
    Pollinated { total: u32, by_snake: bool },
    /// The head harvested ripe fruit.
    FruitHarvest { fruit: u8, points: u32 },
    /// A hive banked enough honey to be worth robbing.
    HoneyReady { honey: u8 },
    /// The head robbed a hive. `calm` when smoke kept
    /// the colony quiet; otherwise the swarm answers.
    HoneyHarvest { honey: u8, points: u32, calm: bool },
    /// An angry bee landed a sting.
    Sting { stings: u32 },
    /// Flame ate a hive.
    HiveBurned { hives_left: u32 },
}

/// The colony's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PollinatorEngine {
    /// Pollinator marks visible (`[` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Open bloom per cell, 0..=`BLOOM_MAX`.
    pub bloom: Vec<u8>,
    /// Fruit ripeness per cell, 0..=`FRUIT_MAX`.
    pub fruit: Vec<u8>,
    /// Hive strength per cell, 0 = no hive.
    pub hive: Vec<u8>,
    /// Banked honey per hive cell, 0..=`HONEY_MAX`.
    pub honey: Vec<u8>,
    /// Nectar deposits toward the next honey, per cell.
    pub nectar: Vec<u8>,
    /// The workforce.
    pub bees: Vec<Bee>,
    /// Whether founder hives have been seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Stage under the head as of the last tick.
    pub head_stage: PollenStage,
    pub head_bloom: u8,
    pub head_fruit: u8,
    pub head_hive: u8,
    pub head_honey: u8,
    /// Bees within two cells of the head, last tick.
    pub bees_near_head: u32,
    /// Flora kind code of pollen dusting the snake.
    pub snake_pollen_kind: u8,
    /// Cell the snake's pollen came from.
    pub snake_pollen_from: Point,
    /// Ticks the robbed colony stays angry.
    pub aggro_ticks: u32,
    /// Hive that was robbed (its bees do the chasing).
    pub aggro_home: Point,
    // Run ledger.
    pub ticks: u64,
    pub steps: u64,
    pub bee_steps: u64,
    pub stage_ticks: [u32; 5],
    pub hives_seeded: u32,
    pub hives_burned: u32,
    pub bees_launched: u32,
    pub flower_visits: u32,
    pub pollinated: u32,
    pub snake_pollinated: u32,
    pub fruit_set: u32,
    pub fruit_harvests: u32,
    pub fruit_points: u32,
    pub nectar_deposits: u32,
    pub honey_banked: u32,
    pub honey_harvests: u32,
    pub honey_points: u32,
    pub calm_harvests: u32,
    pub stings: u32,
    pub grounded_steps: u32,
    pub wind_blown: u32,
    pub peak_bloom_cells: u32,
    pub peak_fruit_cells: u32,
    pub superblooms: u32,
    pub toggles: u32,
    superbloom_announced: bool,
    snake_pollen_cooldown: u32,
}

impl Default for PollinatorEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            bloom: Vec::new(),
            fruit: Vec::new(),
            hive: Vec::new(),
            honey: Vec::new(),
            nectar: Vec::new(),
            bees: Vec::new(),
            generated: false,
            head: Point::default(),
            head_stage: PollenStage::Bare,
            head_bloom: 0,
            head_fruit: 0,
            head_hive: 0,
            head_honey: 0,
            bees_near_head: 0,
            snake_pollen_kind: 0,
            snake_pollen_from: Point::default(),
            aggro_ticks: 0,
            aggro_home: Point::default(),
            ticks: 0,
            steps: 0,
            bee_steps: 0,
            stage_ticks: [0; 5],
            hives_seeded: 0,
            hives_burned: 0,
            bees_launched: 0,
            flower_visits: 0,
            pollinated: 0,
            snake_pollinated: 0,
            fruit_set: 0,
            fruit_harvests: 0,
            fruit_points: 0,
            nectar_deposits: 0,
            honey_banked: 0,
            honey_harvests: 0,
            honey_points: 0,
            calm_harvests: 0,
            stings: 0,
            grounded_steps: 0,
            wind_blown: 0,
            peak_bloom_cells: 0,
            peak_fruit_cells: 0,
            superblooms: 0,
            toggles: 0,
            superbloom_announced: false,
            snake_pollen_cooldown: 0,
        }
    }
}

impl PollinatorEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized on the next ensure.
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

    /// Size the fields if the board changed. Founder
    /// hives wait for the first tick's landscape
    /// snapshot: colonies hang where the flora says.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.bloom.len() == self.cells()
            && !self.bloom.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        let cells = self.cells();
        self.bloom = vec![0; cells];
        self.fruit = vec![0; cells];
        self.hive = vec![0; cells];
        self.honey = vec![0; cells];
        self.nectar = vec![0; cells];
    }

    /// Whether the fields are sized yet (renderers skip
    /// the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.bloom.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn bloom_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.bloom.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn fruit_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.fruit.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn hive_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.hive.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn honey_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.honey.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether a bee is standing on a cell (renderers).
    #[must_use]
    pub fn bee_at(&self, point: Point) -> bool {
        self.bees.iter().any(|bee| bee.pos == point)
    }

    #[must_use]
    pub fn stage_at(&self, point: Point) -> PollenStage {
        if self.aggro_ticks > 0
            && manhattan(point, self.aggro_home) <= 6
        {
            PollenStage::Swarm
        } else if self.hive_at(point) > 0 {
            PollenStage::Hive
        } else if self.fruit_at(point) > 0 {
            PollenStage::Fruit
        } else if self.bloom_at(point) >= BLOOM_OPEN_MIN {
            PollenStage::Bloom
        } else {
            PollenStage::Bare
        }
    }

    /// How prey read the pollinator layer: ripe fruit
    /// is worth crossing the board for, open bloom is
    /// sweet ground, a hive is a place to be elsewhere.
    #[must_use]
    pub fn ground_score_at(&self, point: Point) -> i32 {
        let mut score = 0;
        let fruit = i32::from(self.fruit_at(point));
        if fruit >= i32::from(FRUIT_RIPE_MIN) {
            score += fruit;
        }
        if self.bloom_at(point) >= BLOOM_OPEN_MIN {
            score += 2;
        }
        if self.hive_at(point) > 0 {
            score -= 5;
        }
        score
    }

    /// Found a hive directly (staged playtests) and
    /// launch its workforce. Returns bees launched.
    pub fn found_hive(&mut self, point: Point, strength: u8) -> usize {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        if self.hive.get(idx).copied().unwrap_or(0) > 0 {
            return 0;
        }
        if let Some(cell) = self.hive.get_mut(idx) {
            *cell = strength.clamp(1, HIVE_MAX);
        }
        self.hives_seeded = self.hives_seeded.saturating_add(1);
        self.launch_bees(point)
    }

    fn launch_bees(&mut self, home: Point) -> usize {
        let mut launched = 0;
        for _ in 0..BEES_PER_HIVE {
            if self.bees.len() >= BEE_CAP {
                break;
            }
            self.bees.push(Bee {
                pos: home,
                home,
                target: home,
                ..Bee::default()
            });
            launched += 1;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "bee count fits u32"
        )]
        {
            self.bees_launched = self
                .bees_launched
                .saturating_add(launched as u32);
        }
        launched
    }

    /// Cells with open bloom.
    #[must_use]
    pub fn bloom_cells(&self) -> u32 {
        count_cells(&self.bloom, BLOOM_OPEN_MIN)
    }

    /// Cells with harvestable fruit standing.
    #[must_use]
    pub fn fruit_cells(&self) -> u32 {
        count_cells(&self.fruit, FRUIT_RIPE_MIN)
    }

    /// Hives still standing.
    #[must_use]
    pub fn hive_count(&self) -> u32 {
        count_cells(&self.hive, 1)
    }

    /// Honey banked across every hive.
    #[must_use]
    pub fn honey_total(&self) -> u32 {
        self.honey.iter().map(|&h| u32::from(h)).sum()
    }

    /// Small deterministic hash per (seed, step, cell,
    /// salt), same family as the other landscape
    /// engines. No RNG stream is consumed.
    fn hash(&self, step: u64, idx: usize, salt: u64) -> u64 {
        let mut hash = self.seed
            ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ u64::try_from(idx)
                .unwrap_or(0)
                .wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ salt.wrapping_mul(0x1656_6679_19E3_779F);
        hash ^= hash >> 29;
        hash = hash.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        hash ^= hash >> 32;
        hash
    }
}

/// Manhattan distance between two cells.
#[must_use]
pub const fn manhattan(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

fn count_cells(field: &[u8], min: u8) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "board cell count fits u32"
    )]
    {
        field.iter().filter(|&&v| v >= min).count() as u32
    }
}

impl PollinatorEngine {
    /// Seed founder hives and the opening bloom from
    /// the landscape: colonies hang in dense brush and
    /// canopy, spaced so their workforces partition
    /// the meadow, and flowers start part-open so the
    /// first bees have somewhere to be.
    fn seed_colonies(&mut self, fields: &PollenFields<'_>) {
        self.generated = true;
        for idx in 0..self.cells() {
            let (density, kind, moisture, depth, flame, ..) =
                fields.at(idx);
            let capacity =
                bloom_capacity(density, kind, moisture, depth, flame);
            if capacity > 0 {
                let shy =
                    u8::try_from(self.hash(0, idx, 0xBEE1) % 3)
                        .unwrap_or(0);
                if let Some(cell) = self.bloom.get_mut(idx) {
                    *cell = capacity.saturating_sub(shy);
                }
            }
        }
        let max_hives = (self.cells() / 200).clamp(1, 4);
        let mut homes: Vec<Point> = Vec::new();
        let mut best: Option<(i32, Point)> = None;
        for idx in 0..self.cells() {
            let (density, kind, moisture, depth, flame, ..) =
                fields.at(idx);
            let point = self.point_of(idx);
            // Fallback candidate: the best colony site
            // on the board, so a vegetated meadow always
            // has at least one hive even when the hash
            // gate finds none.
            if depth == 0 && flame == 0 && density >= 5 {
                let site = i32::from(density) * 2
                    + match kind {
                        3 | 4 => 6,
                        1 => 2,
                        _ => 0,
                    }
                    + i32::from(moisture.min(6));
                if best.is_none_or(|(score, _)| site > score) {
                    best = Some((site, point));
                }
            }
            if homes.len() < max_hives
                && density >= 6
                && matches!(kind, 3 | 4)
                && (1..=9).contains(&moisture)
                && depth == 0
                && flame == 0
                && self.hash(0, idx, 0xBEE2).is_multiple_of(11)
                && homes
                    .iter()
                    .all(|home| manhattan(*home, point) >= 6)
            {
                homes.push(point);
            }
        }
        if homes.is_empty()
            && let Some((_, point)) = best
        {
            homes.push(point);
        }
        for home in homes {
            self.found_hive(home, 6);
        }
    }

    /// One pollinator tick: settle the head against
    /// fruit, honey, and pollen; step the bloom; fly
    /// the bees. Events carry everything the frontend
    /// must announce or pay.
    pub fn on_tick(
        &mut self,
        head: Point,
        front: Front,
        intensity: u8,
        fields: &PollenFields<'_>,
    ) -> Vec<PollinatorEvent> {
        let mut events = Vec::new();
        if !self.generated {
            self.seed_colonies(fields);
        }
        self.head = head;
        self.ticks = self.ticks.saturating_add(1);
        self.snake_pollen_cooldown =
            self.snake_pollen_cooldown.saturating_sub(1);
        self.head_bloom = self.bloom_at(head);
        self.head_fruit = self.fruit_at(head);
        self.head_hive = self.hive_at(head);
        self.head_honey = self.honey_at(head);
        self.head_stage = self.stage_at(head);
        self.stage_ticks[self.head_stage.index()] =
            self.stage_ticks[self.head_stage.index()]
                .saturating_add(1);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "bee count fits u32"
        )]
        {
            self.bees_near_head = self
                .bees
                .iter()
                .filter(|bee| manhattan(bee.pos, head) <= 2)
                .count() as u32;
        }

        self.settle_head(head, fields, &mut events);

        // The chase cools with time, and fast in water
        // or smoke: both are honest escapes.
        if self.aggro_ticks > 0 {
            let head_idx = self.index(head).unwrap_or(0);
            let (_, _, _, depth, _, smoke, ..) = fields.at(head_idx);
            let cooling = if depth > 0 || smoke >= SMOKE_CALM_MIN {
                4
            } else {
                1
            };
            self.aggro_ticks =
                self.aggro_ticks.saturating_sub(cooling);
        }

        if self.ticks.is_multiple_of(POLLEN_STEP_TICKS) {
            self.bloom_step(front, intensity, fields, &mut events);
        }
        if self.ticks.is_multiple_of(BEE_STEP_TICKS) {
            self.bee_step(head, front, fields, &mut events);
        }

        let blooming = self.bloom_cells();
        self.peak_bloom_cells = self.peak_bloom_cells.max(blooming);
        self.peak_fruit_cells =
            self.peak_fruit_cells.max(self.fruit_cells());
        if !self.superbloom_announced && blooming >= SUPERBLOOM_CELLS
        {
            self.superbloom_announced = true;
            self.superblooms = self.superblooms.saturating_add(1);
            events.push(PollinatorEvent::Superbloom {
                cells: blooming,
            });
        }
        if blooming < SUPERBLOOM_CELLS / 2 {
            self.superbloom_announced = false;
        }
        events
    }

    /// The head's business with the colony: harvest
    /// ripe fruit, rob ripe honey (smoke keeps it
    /// quiet), and carry pollen flower to flower.
    fn settle_head(
        &mut self,
        head: Point,
        fields: &PollenFields<'_>,
        events: &mut Vec<PollinatorEvent>,
    ) {
        let Some(idx) = self.index(head) else {
            return;
        };
        let (_, kind, _, _, _, smoke, ..) = fields.at(idx);

        if self.head_fruit >= FRUIT_RIPE_MIN
            && let Some(cell) = self.fruit.get_mut(idx)
        {
            let fruit = *cell;
            *cell = 0;
            let points = 4 + u32::from(fruit) / 2;
            self.fruit_harvests =
                self.fruit_harvests.saturating_add(1);
            self.fruit_points =
                self.fruit_points.saturating_add(points);
            self.head_fruit = 0;
            events.push(PollinatorEvent::FruitHarvest {
                fruit,
                points,
            });
        } else if self.head_hive > 0
            && self.head_honey >= HONEY_HARVEST_MIN
            && let Some(cell) = self.honey.get_mut(idx)
        {
            let honey = *cell;
            *cell = 0;
            let points = u32::from(honey) * 7;
            let calm = smoke >= SMOKE_CALM_MIN;
            self.honey_harvests =
                self.honey_harvests.saturating_add(1);
            self.honey_points =
                self.honey_points.saturating_add(points);
            if calm {
                self.calm_harvests =
                    self.calm_harvests.saturating_add(1);
            } else {
                self.aggro_ticks = AGGRO_TICKS;
                self.aggro_home = head;
            }
            self.head_honey = 0;
            events.push(PollinatorEvent::HoneyHarvest {
                honey,
                points,
                calm,
            });
        }

        // Pollen on the scales: deposit at a flower
        // far enough from the source that the crossing
        // means something, then dust up again here.
        // Adjacent petals keep the original dusting.
        if self.head_bloom >= BLOOM_OPEN_MIN {
            if self.snake_pollen_kind != 0
                && manhattan(self.snake_pollen_from, head) >= 4
            {
                self.set_fruit(idx);
                self.pollinated =
                    self.pollinated.saturating_add(1);
                self.snake_pollinated =
                    self.snake_pollinated.saturating_add(1);
                if self.snake_pollen_cooldown == 0 {
                    self.snake_pollen_cooldown = 90;
                    events.push(PollinatorEvent::Pollinated {
                        total: self.pollinated,
                        by_snake: true,
                    });
                }
                self.snake_pollen_kind = kind.max(1);
                self.snake_pollen_from = head;
            } else if self.snake_pollen_kind == 0 {
                self.snake_pollen_kind = kind.max(1);
                self.snake_pollen_from = head;
            }
        }
    }

    /// A pollinated flower sets fruit (or tops up
    /// fruit already ripening there).
    fn set_fruit(&mut self, idx: usize) {
        if let Some(cell) = self.fruit.get_mut(idx)
            && *cell < 3
        {
            *cell = 3;
            self.fruit_set = self.fruit_set.saturating_add(1);
        }
    }

    /// One bloom step over the whole board: flowers
    /// open toward capacity under a kind front and
    /// close under a hostile one, fruit ripens while
    /// bloom holds and rots when it fails, and flame
    /// eats bloom, fruit, and hives alike.
    fn bloom_step(
        &mut self,
        front: Front,
        intensity: u8,
        fields: &PollenFields<'_>,
        events: &mut Vec<PollinatorEvent>,
    ) {
        self.steps = self.steps.saturating_add(1);
        let step = self.steps;
        let mood = front_pollinator(front, intensity);
        for idx in 0..self.cells() {
            let (density, kind, moisture, depth, flame, ..) =
                fields.at(idx);
            if flame > 0 {
                if let Some(cell) = self.bloom.get_mut(idx) {
                    *cell = 0;
                }
                if let Some(cell) = self.fruit.get_mut(idx) {
                    *cell = 0;
                }
                if self.hive.get(idx).copied().unwrap_or(0) > 0 {
                    self.burn_hive(idx, events);
                }
                continue;
            }
            let capacity =
                bloom_capacity(density, kind, moisture, depth, flame);
            let bloom = self.bloom.get(idx).copied().unwrap_or(0);
            let target = if mood < 0 {
                // A hostile front shuts flowers in
                // proportion to its hostility: frost
                // closes the meadow, rain only dims it.
                capacity.saturating_sub(
                    u8::try_from(2 - mood).unwrap_or(9),
                )
            } else {
                capacity
            };
            let next_bloom = if bloom < target
                && (mood >= 2
                    || self.hash(step, idx, 0xBEE3).is_multiple_of(2))
            {
                bloom + 1
            } else if bloom > target {
                bloom - 1
            } else {
                bloom
            };
            if let Some(cell) = self.bloom.get_mut(idx) {
                *cell = next_bloom.min(BLOOM_MAX);
            }
            let fruit = self.fruit.get(idx).copied().unwrap_or(0);
            if fruit > 0 {
                let next_fruit = if mood <= -3 || next_bloom == 0 {
                    fruit - 1
                } else if next_bloom >= 3
                    && self.hash(step, idx, 0xBEE4).is_multiple_of(2)
                {
                    (fruit + 1).min(FRUIT_MAX)
                } else {
                    fruit
                };
                if let Some(cell) = self.fruit.get_mut(idx) {
                    *cell = next_fruit;
                }
            }
            // A standing hive slowly strengthens where
            // the meadow around it is in bloom.
            if self.hive.get(idx).copied().unwrap_or(0) > 0
                && mood >= 2
                && next_bloom >= BLOOM_OPEN_MIN
                && self.hash(step, idx, 0xBEE5).is_multiple_of(8)
                && let Some(cell) = self.hive.get_mut(idx)
            {
                *cell = (*cell + 1).min(HIVE_MAX);
            }
        }
    }

    /// Flame takes a hive: strength and honey burn
    /// down, and a hive at zero leaves its bees
    /// homeless — they leave the board.
    fn burn_hive(
        &mut self,
        idx: usize,
        events: &mut Vec<PollinatorEvent>,
    ) {
        let strength = self.hive.get(idx).copied().unwrap_or(0);
        if let Some(cell) = self.hive.get_mut(idx) {
            *cell = cell.saturating_sub(3);
        }
        if let Some(cell) = self.honey.get_mut(idx) {
            *cell = cell.saturating_sub(2);
        }
        if strength <= 3 {
            let home = self.point_of(idx);
            self.bees.retain(|bee| bee.home != home);
            if self.aggro_home == home {
                self.aggro_ticks = 0;
            }
            self.hives_burned = self.hives_burned.saturating_add(1);
            events.push(PollinatorEvent::HiveBurned {
                hives_left: self.hive_count(),
            });
        }
    }
}

impl PollinatorEngine {
    /// One bee step: every bee flies one cell. Angry
    /// bees chase the thief, grounded bees wait out
    /// the weather at home, laden bees haul nectar,
    /// and the rest work flowers — pollen picked up
    /// at one bloom is delivered at the next, which
    /// is the whole point of a bee.
    fn bee_step(
        &mut self,
        head: Point,
        front: Front,
        fields: &PollenFields<'_>,
        events: &mut Vec<PollinatorEvent>,
    ) {
        self.bee_steps = self.bee_steps.saturating_add(1);
        let flying = bees_fly(front);
        for index in 0..self.bees.len() {
            let Some(mut bee) = self.bees.get(index).copied() else {
                continue;
            };
            bee.sting_cooldown = bee.sting_cooldown.saturating_sub(1);
            let head_idx = self.index(head).unwrap_or(0);
            let (_, _, _, head_depth, _, head_smoke, ..) =
                fields.at(head_idx);
            let angry = self.aggro_ticks > 0
                && bee.home == self.aggro_home
                && bee.sting_cooldown == 0
                && head_depth == 0
                && head_smoke < SMOKE_CALM_MIN;
            if angry {
                if manhattan(bee.pos, head) <= 1 {
                    bee.sting_cooldown = 160;
                    bee.returning = true;
                    self.stings = self.stings.saturating_add(1);
                    self.aggro_ticks =
                        self.aggro_ticks.saturating_sub(25);
                    events.push(PollinatorEvent::Sting {
                        stings: self.stings,
                    });
                } else {
                    bee.pos = step_toward(bee.pos, head, self.width, self.height);
                }
            } else if !flying {
                // Grounded: drift home and wait it out.
                if bee.pos != bee.home {
                    bee.pos = step_toward(
                        bee.pos, bee.home, self.width, self.height,
                    );
                } else {
                    self.grounded_steps =
                        self.grounded_steps.saturating_add(1);
                }
            } else if bee.returning {
                if bee.pos == bee.home {
                    self.deposit_nectar(&mut bee, events);
                } else {
                    bee.pos = step_toward(
                        bee.pos, bee.home, self.width, self.height,
                    );
                    if bee.pos == bee.home {
                        self.deposit_nectar(&mut bee, events);
                    }
                }
            } else {
                self.forage(&mut bee, index, fields, events);
            }
            // A gale shoves flying bees downwind.
            if flying
                && bee.pos != bee.home
                && let Some(idx) = self.index(bee.pos)
            {
                let (.., vx, vy) = fields.at(idx);
                let drift = if vx.abs() >= BEE_DRIFT_WIND_MIN {
                    Some((i32::from(vx.signum()), 0))
                } else if vy.abs() >= BEE_DRIFT_WIND_MIN {
                    Some((0, i32::from(vy.signum())))
                } else {
                    None
                };
                if let Some((dx, dy)) = drift
                    && self
                        .hash(self.bee_steps, index, 0xBEE6)
                        .is_multiple_of(2)
                {
                    let moved = shift(bee.pos, dx, dy, self.width, self.height);
                    if moved != bee.pos {
                        bee.pos = moved;
                        self.wind_blown =
                            self.wind_blown.saturating_add(1);
                    }
                }
            }
            if let Some(slot) = self.bees.get_mut(index) {
                *slot = bee;
            }
        }
    }

    /// A laden bee banks its nectar: enough deposits
    /// become honey, and honey worth robbing is
    /// announced as it crosses the line.
    fn deposit_nectar(
        &mut self,
        bee: &mut Bee,
        events: &mut Vec<PollinatorEvent>,
    ) {
        bee.returning = false;
        bee.flowers_worked = 0;
        bee.trips = bee.trips.saturating_add(1);
        self.nectar_deposits =
            self.nectar_deposits.saturating_add(1);
        let Some(idx) = self.index(bee.home) else {
            return;
        };
        if self.hive.get(idx).copied().unwrap_or(0) == 0 {
            return;
        }
        let deposits = self.nectar.get(idx).copied().unwrap_or(0) + 1;
        if deposits >= NECTAR_PER_HONEY {
            if let Some(cell) = self.nectar.get_mut(idx) {
                *cell = deposits - NECTAR_PER_HONEY;
            }
            let honey = self.honey.get(idx).copied().unwrap_or(0);
            if honey < HONEY_MAX {
                let banked = honey + 1;
                if let Some(cell) = self.honey.get_mut(idx) {
                    *cell = banked;
                }
                self.honey_banked =
                    self.honey_banked.saturating_add(1);
                if banked == HONEY_HARVEST_MIN {
                    events.push(PollinatorEvent::HoneyReady {
                        honey: banked,
                    });
                }
            }
        } else if let Some(cell) = self.nectar.get_mut(idx) {
            *cell = deposits;
        }
    }

    /// One foraging bee: work the flower it stands
    /// on, or fly toward the best bloom it knows.
    /// Routing scans a radius around the bee and
    /// scores bloom against distance with a per-bee
    /// hash jitter, so the workforce spreads over
    /// the meadow instead of queueing on one flower.
    fn forage(
        &mut self,
        bee: &mut Bee,
        index: usize,
        fields: &PollenFields<'_>,
        events: &mut Vec<PollinatorEvent>,
    ) {
        // Handling time: a bee on a flower works it
        // for a few steps before flying on, so a
        // meadow in full bloom is a route, not a
        // teleport between adjacent petals.
        if bee.work_ticks > 0 {
            bee.work_ticks -= 1;
            return;
        }
        // Routed to another flower: fly, even though
        // this cell is also in bloom. A bee works the
        // flower it routed to, not every petal it
        // stands on — otherwise pollen never travels.
        if bee.target != bee.pos
            && self.bloom_at(bee.target) >= BLOOM_OPEN_MIN
        {
            bee.pos = step_toward(
                bee.pos, bee.target, self.width, self.height,
            );
            return;
        }
        let here_bloom = self.bloom_at(bee.pos);
        if here_bloom >= BLOOM_OPEN_MIN && bee.pos != bee.home {
            let idx = self.index(bee.pos).unwrap_or(0);
            let (_, kind, ..) = fields.at(idx);
            self.flower_visits =
                self.flower_visits.saturating_add(1);
            // Deliver before loading: pollen from
            // another flower sets fruit here.
            if bee.pollen_kind != 0 && bee.pollen_from != bee.pos {
                self.set_fruit(idx);
                self.pollinated =
                    self.pollinated.saturating_add(1);
                events.push(PollinatorEvent::Pollinated {
                    total: self.pollinated,
                    by_snake: false,
                });
            }
            bee.pollen_kind = kind.max(1);
            bee.pollen_from = bee.pos;
            bee.work_ticks = 6;
            bee.flowers_worked =
                bee.flowers_worked.saturating_add(1);
            if bee.flowers_worked >= FLOWERS_PER_TRIP {
                bee.returning = true;
            } else {
                bee.target = self.best_bloom(bee, index, true);
            }
            return;
        }
        if bee.target == bee.pos
            || self.bloom_at(bee.target) < BLOOM_OPEN_MIN
        {
            bee.target = self.best_bloom(bee, index, false);
        }
        if bee.target != bee.pos {
            bee.pos = step_toward(
                bee.pos, bee.target, self.width, self.height,
            );
        }
    }

    /// The best open bloom within a bee's knowledge:
    /// bloom strength, minus distance, plus jitter.
    /// `exclude_here` forces a different flower, so
    /// pollen actually travels.
    fn best_bloom(
        &self,
        bee: &Bee,
        index: usize,
        exclude_here: bool,
    ) -> Point {
        let radius = 14i32;
        let mut best = bee.pos;
        let mut best_score = i32::MIN;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let x = i32::from(bee.pos.x) + dx;
                let y = i32::from(bee.pos.y) + dy;
                if x < 0
                    || y < 0
                    || x >= i32::from(self.width)
                    || y >= i32::from(self.height)
                {
                    continue;
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "bounds checked above"
                )]
                let point = Point {
                    x: x as u16,
                    y: y as u16,
                };
                if exclude_here && point == bee.pos {
                    continue;
                }
                let bloom = self.bloom_at(point);
                if bloom < BLOOM_OPEN_MIN {
                    continue;
                }
                let dist = dx.abs() + dy.abs();
                let jitter = i32::try_from(
                    self.hash(
                        self.bee_steps / 8,
                        index * 4096
                            + usize::from(point.y)
                                * usize::from(self.width)
                            + usize::from(point.x),
                        0xBEE7,
                    ) % 7,
                )
                .unwrap_or(0);
                let score = i32::from(bloom) * 4 - dist + jitter;
                if score > best_score {
                    best_score = score;
                    best = point;
                }
            }
        }
        best
    }

    /// Pollinator glyph for a cell. `None` on bare
    /// ground. Hives and ripe fruit read first; bees
    /// are flecks over the bloom.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.hive_at(point) > 0 {
            return Some(if self.honey_at(point) >= HONEY_HARVEST_MIN {
                '⬢'
            } else {
                '⌂'
            });
        }
        let fruit = self.fruit_at(point);
        if fruit >= 7 {
            return Some('●');
        }
        if fruit >= FRUIT_RIPE_MIN {
            return Some('○');
        }
        if self.bee_at(point) {
            return Some('✦');
        }
        let bloom = self.bloom_at(point);
        if bloom >= 7 {
            return Some('✿');
        }
        if bloom >= BLOOM_OPEN_MIN {
            return Some('✾');
        }
        None
    }

    /// Pollinator colour: honey gold, fruit red,
    /// bees amber, bloom pink deepening with openness.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.hive_at(point) > 0 {
            return Some((235, 180, 60));
        }
        let fruit = self.fruit_at(point);
        if fruit >= FRUIT_RIPE_MIN {
            return Some((220, 70, 60));
        }
        if self.bee_at(point) {
            return Some((245, 200, 70));
        }
        let bloom = self.bloom_at(point);
        if bloom >= BLOOM_OPEN_MIN {
            return Some((
                215,
                120_u8.saturating_sub(bloom * 4),
                175,
            ));
        }
        None
    }

    /// Wash colour and alpha for web/screenshot:
    /// hives and fruit read strongest, bloom is a
    /// pink haze over the meadow.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let color = self.color_at(point)?;
        let alpha = if self.hive_at(point) > 0 {
            0.5
        } else if self.fruit_at(point) >= FRUIT_RIPE_MIN {
            0.45
        } else if self.bee_at(point) {
            0.55
        } else {
            f32::from(self.bloom_at(point)).mul_add(0.02, 0.1)
        };
        Some((color, alpha.min(0.6)))
    }

    /// Run rank, colony-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.honey_harvests >= 2 && self.calm_harvests >= 1 {
            "Smoke Beekeeper"
        } else if self.honey_harvests >= 1 {
            "Honey Thief"
        } else if self.fruit_harvests >= 3
            || self.snake_pollinated >= 3
        {
            "Orchard Keeper"
        } else if self.pollinated >= 10 {
            "Bee Watcher"
        } else if self.ticks > 0 {
            "Flower Dodger"
        } else {
            "Unbloomed"
        }
    }

    /// HUD segment: stage under the head, colony
    /// state board-wide.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "{} {} · bloom {} fruit {} hives {} honey {} bees {} [[]",
            self.head_stage.glyph(),
            self.head_stage.name(),
            self.bloom_cells(),
            self.fruit_cells(),
            self.hive_count(),
            self.honey_total(),
            self.bees.len(),
        )
    }

    /// One-line run summary for the chronicle ledger
    /// pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🐝 Pollinator: {} hive(s) seeded ({} burned), {} bee(s) · {} flower visit(s), {} pollination(s) ({} by snake), {} fruit set · {} fruit harvested +{} pts · {} nectar deposit(s), {} honey banked, {} robbed +{} pts ({} calm, {} sting(s)) · peak {} bloom / {} fruit, {} superbloom(s), {} grounded, {} wind-blown — {}",
            self.hives_seeded,
            self.hives_burned,
            self.bees.len(),
            self.flower_visits,
            self.pollinated,
            self.snake_pollinated,
            self.fruit_set,
            self.fruit_harvests,
            self.fruit_points,
            self.nectar_deposits,
            self.honey_banked,
            self.honey_harvests,
            self.honey_points,
            self.calm_harvests,
            self.stings,
            self.peak_bloom_cells,
            self.peak_fruit_cells,
            self.superblooms,
            self.grounded_steps,
            self.wind_blown,
            self.rank(),
        )]
    }
}

/// One cell toward a target, larger axis first,
/// clamped to the board. Bees fly: no obstacle
/// checks, water is just scenery from up there.
fn step_toward(
    from: Point,
    to: Point,
    width: u16,
    height: u16,
) -> Point {
    let dx = i32::from(to.x) - i32::from(from.x);
    let dy = i32::from(to.y) - i32::from(from.y);
    if dx == 0 && dy == 0 {
        return from;
    }
    if dx.abs() >= dy.abs() && dx != 0 {
        shift(from, dx.signum(), 0, width, height)
    } else {
        shift(from, 0, dy.signum(), width, height)
    }
}

fn shift(
    from: Point,
    dx: i32,
    dy: i32,
    width: u16,
    height: u16,
) -> Point {
    let x = (i32::from(from.x) + dx)
        .clamp(0, i32::from(width.saturating_sub(1)));
    let y = (i32::from(from.y) + dy)
        .clamp(0, i32::from(height.saturating_sub(1)));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to the board"
    )]
    Point {
        x: x as u16,
        y: y as u16,
    }
}

impl Game {
    /// Grow the landscape stack and size the colony
    /// fields if they are stale.
    pub fn ensure_pollinator(&mut self) {
        self.ensure_mycelium();
        self.pollinator
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the pollinator marks (`[`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_pollinator_view(&mut self) -> bool {
        self.ensure_pollinator();
        let view = self.pollinator.toggle_view();
        self.emit_audio(AudioEvent::Pollinator {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Pollinator,
            if view {
                format!(
                    "Pollinator view on: {} bloom cell(s), {} hive(s), {} bee(s) flying; bees pollinate flowers into fruit, ripe hives can be robbed, smoke keeps a robbery calm",
                    self.pollinator.bloom_cells(),
                    self.pollinator.hive_count(),
                    self.pollinator.bees.len()
                )
            } else {
                "Pollinator view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Pollinator: colony marks {} ([ toggles; bloom fronts open flowers, bees cross-pollinate them into fruit, honey banks in hives, robbing one angers the colony unless smoke covers you).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Pollinator tick (see `pollinator.rs`): fly the
    /// colony against the final flora, water, burn,
    /// and wind, and settle harvests, robberies, and
    /// stings at the head. Runs after mycelium; prey
    /// read fruit and hives on the next hunt tick.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: colony, harvests, swarm"
    )]
    pub fn update_pollinator(&mut self) {
        if self.state != GameState::Playing
            || !PollinatorEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_pollinator();
        let head = self.snake.head();
        let density = self.flora.density.clone();
        let kind = self.flora.kind.clone();
        let moisture = self.flora.moisture.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let smoke = self.fire.smoke.clone();
        let wind_vx = self.wind.vx.clone();
        let wind_vy = self.wind.vy.clone();
        let fields = PollenFields {
            density: &density,
            kind: &kind,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            smoke: &smoke,
            wind_vx: &wind_vx,
            wind_vy: &wind_vy,
        };
        let events = self.pollinator.on_tick(
            head,
            self.season.front,
            self.season.intensity,
            &fields,
        );
        for event in events {
            match event {
                PollinatorEvent::Superbloom { cells } => {
                    self.emit_audio(AudioEvent::Pollinator {
                        moment: 2,
                        detail: u8::try_from((cells / 16).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌸 SUPERBLOOM".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pollinator,
                        format!(
                            "Superbloom: {cells} cells in open flower; the bees are working overtime and fruit will follow"
                        ),
                    );
                },
                PollinatorEvent::Pollinated { total, by_snake } => {
                    if by_snake {
                        let points = 3;
                        self.score =
                            self.score.saturating_add(points);
                        self.director
                            .award(ScoreSource::Pickup, points);
                        self.emit_audio(AudioEvent::Pollinator {
                            moment: 2,
                            detail: u8::try_from(total.min(15))
                                .unwrap_or(15),
                        });
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            "🌸 POLLINATED +3".to_string(),
                            crate::color::Color::Magenta,
                        );
                    }
                },
                PollinatorEvent::FruitHarvest { fruit, points } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina =
                        (self.momentum.stamina + FRUIT_STAMINA)
                            .min(100.0);
                    self.emit_audio(AudioEvent::Pollinator {
                        moment: 0,
                        detail: fruit.min(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🍎 FRUIT {fruit} +{points}"),
                        crate::color::Color::Red,
                    );
                },
                PollinatorEvent::HoneyReady { honey } => {
                    self.emit_audio(AudioEvent::Pollinator {
                        moment: 2,
                        detail: honey.min(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pollinator,
                        format!(
                            "A hive has banked {honey} honey; cross it to rob the colony, and bring smoke if you want it quiet"
                        ),
                    );
                },
                PollinatorEvent::HoneyHarvest {
                    honey,
                    points,
                    calm,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum.stamina
                        + HONEY_STAMINA * f32::from(honey))
                    .min(100.0);
                    self.emit_audio(AudioEvent::Pollinator {
                        moment: if calm { 0 } else { 1 },
                        detail: honey.min(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🍯 HONEY {honey} +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pollinator,
                        if calm {
                            format!(
                                "Robbed {honey} honey under smoke, +{points} points; the colony never woke"
                            )
                        } else {
                            format!(
                                "Robbed {honey} honey, +{points} points; the colony is coming — water or smoke shakes them off"
                            )
                        },
                    );
                },
                PollinatorEvent::Sting { stings } => {
                    self.momentum.stamina =
                        (self.momentum.stamina - STING_STAMINA)
                            .max(0.0);
                    self.emit_audio(AudioEvent::Pollinator {
                        moment: 1,
                        detail: u8::try_from(stings.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐝 STING".to_string(),
                        crate::color::Color::Yellow,
                    );
                    if stings == 1 || stings.is_multiple_of(5) {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Pollinator,
                            format!(
                                "Stung ({stings} so far); stamina drains while the swarm is on you — dive through water or smoke"
                            ),
                        );
                    }
                },
                PollinatorEvent::HiveBurned { hives_left } => {
                    self.emit_audio(AudioEvent::Pollinator {
                        moment: 1,
                        detail: u8::try_from(hives_left.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pollinator,
                        format!(
                            "Flame ate a hive; {hives_left} colon(ies) left on the board"
                        ),
                    );
                },
            }
        }
    }
}
