//! Tide Engine: the water finally answers the moon.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! runs to game over): the board has rivers that
//! flood and drought on a weather timer, dew that
//! beads at dawn, fireflies that rise at dusk, and a
//! moon that crosses the night sky throwing shadows
//! — but `tide` appeared in zero source files. The
//! water never rose or fell on a rhythm a player
//! could read, plan around, or harvest: low ground
//! by the river was the same at every hour, and the
//! moon was scenery. The meadow had weather, but no
//! astronomy with consequences.
//!
//! The Tide Engine puts the missing pull in:
//!
//! * **The moon has a phase.** An eight-phase lunar
//!   cycle turns over two day cycles: new, crescent,
//!   quarter, gibbous, full, and back. Illumination
//!   is reported live, and the phase sets the tide's
//!   amplitude — spring tides at new and full moon,
//!   neap tides at the quarters.
//! * **The tide turns twice a day cycle.** A
//!   semi-diurnal level rises to high water, slacks,
//!   falls to low water, and returns, on a period
//!   the player can learn: the HUD counts down to
//!   the next turn, so low ground is a timed route,
//!   not a coin flip.
//! * **High water floods the low shore.** Cells near
//!   open water whose ground sits below the rising
//!   surface inundate cell by cell; a storm or gale
//!   front piles a surge on top of a spring tide,
//!   and deep inundation drags at the head.
//! * **Low water exposes the mudflat.** Shallow
//!   water and damp low ground drain into mudflat
//!   and trapped pools. The ebb leaves a wrack line
//!   along the high-water mark, and the pools hold
//!   tide gifts — shells, amber, glass floats —
//!   that the next flood washes away unclaimed.
//! * **The gift is a verb.** Running a gift collects
//!   it for points and stamina, with a streak for
//!   working the flat before the water returns.
//!   Mudflat under the head is easy going; deep
//!   inundation is not.
//! * **Visible.** Inundation, mudflat, pools, wrack,
//!   and gifts paint in terminal, web, and
//!   screenshot; `~` toggles them, and the HUD
//!   segment reports moon, level, and next turn.
//!
//! Pure arithmetic over water depth, terrain level,
//! flora moisture/density, flame, front, and the
//! lunar clock: the same meadow always floods the
//! same way, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks in one full high-to-high tide cycle.
pub const TIDE_CYCLE_TICKS: u64 = 600;
/// Ticks in one full lunar cycle (two day cycles).
pub const LUNAR_CYCLE_TICKS: u64 = 4_800;
/// Strongest inundation / mudflat strength a cell
/// holds.
pub const TIDE_MAX: u8 = 9;
/// Inundation that drags at the head.
pub const DRAG_MIN: u8 = 5;
/// Level (milli-levels) that reads as high water.
pub const HIGH_WATER_MILLI: i32 = 1_500;
/// Level (milli-levels) that reads as low water.
pub const LOW_WATER_MILLI: i32 = -1_200;
/// Spring amplitude (milli-levels) before surge.
pub const SPRING_AMPLITUDE_MILLI: i32 = 2_600;
/// Most tide gifts waiting on the flat at once.
pub const GIFT_CAP: usize = 12;
/// Ticks a gift survives on the flat unclaimed.
pub const GIFT_TTL_TICKS: u32 = 1_200;
/// Ticks the wrack line stays readable after the
/// ebb.
pub const WRACK_TICKS: u16 = 900;
/// Stamina one collected gift restores.
pub const GIFT_STAMINA: f32 = 3.0;
/// Window in which gifts chain into a streak.
pub const GIFT_STREAK_WINDOW: u64 = 300;

/// The eight faces of the moon, in order.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum MoonPhase {
    #[default]
    New,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    Full,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

impl MoonPhase {
    /// All phases in cycle order.
    pub const ALL: [Self; 8] = [
        Self::New,
        Self::WaxingCrescent,
        Self::FirstQuarter,
        Self::WaxingGibbous,
        Self::Full,
        Self::WaningGibbous,
        Self::LastQuarter,
        Self::WaningCrescent,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::New => "New Moon",
            Self::WaxingCrescent => "Waxing Crescent",
            Self::FirstQuarter => "First Quarter",
            Self::WaxingGibbous => "Waxing Gibbous",
            Self::Full => "Full Moon",
            Self::WaningGibbous => "Waning Gibbous",
            Self::LastQuarter => "Last Quarter",
            Self::WaningCrescent => "Waning Crescent",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::New => '🌑',
            Self::WaxingCrescent => '🌒',
            Self::FirstQuarter => '🌓',
            Self::WaxingGibbous => '🌔',
            Self::Full => '🌕',
            Self::WaningGibbous => '🌖',
            Self::LastQuarter => '🌗',
            Self::WaningCrescent => '🌘',
        }
    }

    /// Lit share of the disc, permille.
    #[must_use]
    pub const fn illumination_permille(self) -> u32 {
        match self {
            Self::New => 0,
            Self::WaxingCrescent | Self::WaningCrescent => 146,
            Self::FirstQuarter | Self::LastQuarter => 500,
            Self::WaxingGibbous | Self::WaningGibbous => 854,
            Self::Full => 1_000,
        }
    }

    /// Tidal amplitude share, permille of spring:
    /// new and full moons pull spring tides, the
    /// quarters only neaps.
    #[must_use]
    pub const fn amplitude_permille(self) -> u32 {
        match self {
            Self::New | Self::Full => 1_000,
            Self::WaxingCrescent
            | Self::WaxingGibbous
            | Self::WaningGibbous
            | Self::WaningCrescent => 700,
            Self::FirstQuarter | Self::LastQuarter => 350,
        }
    }

    /// Whether this phase pulls a spring tide.
    #[must_use]
    pub const fn is_spring(self) -> bool {
        matches!(self, Self::New | Self::Full)
    }

    /// Whether this phase pulls only a neap tide.
    #[must_use]
    pub const fn is_neap(self) -> bool {
        matches!(self, Self::FirstQuarter | Self::LastQuarter)
    }
}

/// Moon phase at a lunar-clock tick.
#[must_use]
pub fn moon_phase_at(clock: u64) -> MoonPhase {
    let into = clock % LUNAR_CYCLE_TICKS;
    let idx = usize::try_from(into * 8 / LUNAR_CYCLE_TICKS)
        .unwrap_or(0)
        .min(7);
    MoonPhase::ALL[idx]
}

/// Surge a front piles onto the tide, milli-levels:
/// storm and gale push water ashore, frost locks it
/// down, heatwave lets it fall.
#[must_use]
pub const fn front_surge_milli(front: Front) -> i32 {
    match front {
        Front::Storm => 900,
        Front::Gale => 600,
        Front::Rain => 300,
        Front::Fog | Front::Bloom | Front::Clear => 0,
        Front::LeafFall => -100,
        Front::Snowfall | Front::Frost => -250,
        Front::Heatwave => -400,
    }
}

/// Tide level at a clock tick, milli-levels:
/// `-amplitude` at low slack, `+amplitude` at high
/// slack, surge added on top. Pure, so tests and
/// staged playtests can reason about the clock
/// without a board.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "level is a clamped milli-level readout"
)]
pub fn tide_level_milli(
    clock: u64,
    phase: MoonPhase,
    front: Front,
) -> i32 {
    let frac = (clock % TIDE_CYCLE_TICKS) as f32
        / TIDE_CYCLE_TICKS as f32;
    let amplitude = SPRING_AMPLITUDE_MILLI as f32
        * phase.amplitude_permille() as f32
        / 1_000.0;
    // Low slack at frac 0, high slack at frac 0.5.
    let level = -(frac * std::f32::consts::TAU).cos() * amplitude;
    level as i32 + front_surge_milli(front)
}

/// Ticks until the next slack (high or low turn).
#[must_use]
pub const fn ticks_to_turn(clock: u64) -> u64 {
    let into = clock % TIDE_CYCLE_TICKS;
    let half = TIDE_CYCLE_TICKS / 2;
    if into < half {
        half - into
    } else {
        TIDE_CYCLE_TICKS - into
    }
}

/// Whether the tide is rising at a clock tick.
#[must_use]
pub const fn tide_rising(clock: u64) -> bool {
    clock % TIDE_CYCLE_TICKS < TIDE_CYCLE_TICKS / 2
}

/// What the ebb left behind.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum GiftKind {
    #[default]
    Shell,
    Amber,
    GlassFloat,
}

impl GiftKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shell => "shell",
            Self::Amber => "amber",
            Self::GlassFloat => "glass float",
        }
    }

    #[must_use]
    pub const fn points(self) -> u32 {
        match self {
            Self::Shell => 8,
            Self::Amber => 18,
            Self::GlassFloat => 35,
        }
    }

    /// Rarity roll from a deterministic hash: mostly
    /// shells, amber sometimes, a float rarely.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::GlassFloat,
            1..=4 => Self::Amber,
            _ => Self::Shell,
        }
    }
}

/// One gift waiting on the flat.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TideGift {
    pub pos: Point,
    pub kind: GiftKind,
    /// Ticks before the flat reclaims it.
    pub ttl: u32,
}

/// Landscape snapshots one tide tick reads.
#[derive(Clone, Copy)]
pub struct TideFields<'a> {
    pub depth: &'a [u8],
    pub ground: &'a [u8],
    pub moisture: &'a [u8],
    pub density: &'a [u8],
    pub flame: &'a [u8],
}

impl TideFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8) {
        (
            self.depth.get(idx).copied().unwrap_or(0),
            self.ground.get(idx).copied().unwrap_or(4),
            self.moisture.get(idx).copied().unwrap_or(0),
            self.density.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
        )
    }
}

/// Inundation strength of one dry cell: how deep
/// the rising surface stands over its ground.
/// Open water and flame hold no new flooding.
#[must_use]
pub fn inundation_strength(
    level_milli: i32,
    ground: u8,
    depth: u8,
    flame: u8,
    shore_distance: u8,
) -> u8 {
    if depth > 0 || flame > 0 || shore_distance > 3 {
        return 0;
    }
    // The water surface sits at ground 1.5 at mean
    // level and climbs a level per 1000 milli.
    let surface_milli = 1_500 + level_milli;
    let over = surface_milli - i32::from(ground) * 1_000;
    if over <= 0 {
        return 0;
    }
    // Reach fades with distance from open water:
    // the flood fingers inland, it does not teleport.
    let reach = over / 600 - i32::from(shore_distance) / 2;
    u8::try_from(reach.clamp(0, i32::from(TIDE_MAX)))
        .unwrap_or(TIDE_MAX)
}

/// Mudflat strength of one cell at low water:
/// shallow water and damp low ground drain bare.
#[must_use]
pub fn mudflat_strength(
    level_milli: i32,
    ground: u8,
    depth: u8,
    moisture: u8,
    flame: u8,
    shore_distance: u8,
) -> u8 {
    if level_milli > LOW_WATER_MILLI || flame > 0 {
        return 0;
    }
    if depth >= 3 {
        return 0;
    }
    let base = if depth > 0 {
        // Shallows drain first and firmest.
        5 + i32::from(moisture) / 3
    } else if ground <= 2 && moisture >= 5 && shore_distance <= 3 {
        3 + i32::from(moisture) / 3
    } else {
        return 0;
    };
    let exposed = (LOW_WATER_MILLI - level_milli) / 600;
    u8::try_from((base + exposed).clamp(0, i32::from(TIDE_MAX)))
        .unwrap_or(TIDE_MAX)
}

/// Something the tide engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TideEvent {
    /// The tide reached high water.
    HighWater { level_milli: i32, flooded: u32 },
    /// The tide reached low water; the flat is out.
    LowWater { level_milli: i32, mudflat: u32 },
    /// A spring tide is running.
    SpringTide { phase: MoonPhase },
    /// Storm surge on top of the tide.
    Surge { level_milli: i32, flooded: u32 },
    /// The head collected a gift.
    Gift { kind: GiftKind, points: u32, total: u32 },
    /// Unclaimed gifts washed away on the flood.
    WashedAway { count: u32 },
}

/// The tide's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus turn-of-tide latches, like neighbouring engines"
)]
#[serde(default)]
pub struct TideEngine {
    /// Tide marks visible (`~` toggles). Survives
    /// reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Inundation strength per cell, recomputed
    /// every tick.
    pub inundation: Vec<u8>,
    /// Exposed mudflat strength per cell.
    pub mudflat: Vec<u8>,
    /// Trapped-pool strength per cell at low water.
    pub pool: Vec<u8>,
    /// Wrack-line ticks remaining per cell.
    pub wrack: Vec<u16>,
    /// Gifts waiting on the flat.
    pub gifts: Vec<TideGift>,
    /// Whether the fields have been sized.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Lunar clock as of the last tick.
    pub clock: u64,
    /// Moon phase as of the last tick.
    pub moon: MoonPhase,
    /// Tide level as of the last tick, milli-levels.
    pub level_milli: i32,
    /// Whether the tide was rising last tick.
    pub rising: bool,
    /// Whether a surge front is piling on high water.
    pub surging: bool,
    /// Inundation under the head.
    pub head_inundation: u8,
    /// Mudflat under the head.
    pub head_mudflat: u8,
    /// Flooded dry cells as of the last tick.
    pub flooded_cells: u32,
    /// Mudflat cells as of the last tick.
    pub mudflat_cells: u32,
    /// Pool cells as of the last tick.
    pub pool_cells: u32,
    /// Wrack cells as of the last tick.
    pub wrack_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub high_waters: u32,
    pub low_waters: u32,
    pub spring_tides: u32,
    pub neap_tides: u32,
    pub surges: u32,
    pub gifts_collected: u32,
    pub gift_points: u32,
    pub gifts_washed: u32,
    pub gifts_spawned: u32,
    pub best_streak: u32,
    pub drag_ticks: u32,
    pub mudflat_ticks: u32,
    pub pool_ticks: u32,
    pub peak_flooded: u32,
    pub peak_mudflat: u32,
    pub peak_level_milli: i32,
    pub lowest_level_milli: i32,
    pub toggles: u32,
    prev_level_milli: i32,
    was_high: bool,
    was_low: bool,
    spring_announced: bool,
    surge_cooldown: u32,
    streak: u32,
    last_gift_tick: u64,
    peak_wet: Vec<bool>,
}

impl Default for TideEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            inundation: Vec::new(),
            mudflat: Vec::new(),
            pool: Vec::new(),
            wrack: Vec::new(),
            gifts: Vec::new(),
            generated: false,
            head: Point::default(),
            clock: 0,
            moon: MoonPhase::New,
            level_milli: 0,
            rising: true,
            surging: false,
            head_inundation: 0,
            head_mudflat: 0,
            flooded_cells: 0,
            mudflat_cells: 0,
            pool_cells: 0,
            wrack_cells: 0,
            ticks: 0,
            high_waters: 0,
            low_waters: 0,
            spring_tides: 0,
            neap_tides: 0,
            surges: 0,
            gifts_collected: 0,
            gift_points: 0,
            gifts_washed: 0,
            gifts_spawned: 0,
            best_streak: 0,
            drag_ticks: 0,
            mudflat_ticks: 0,
            pool_ticks: 0,
            peak_flooded: 0,
            peak_mudflat: 0,
            peak_level_milli: i32::MIN,
            lowest_level_milli: i32::MAX,
            toggles: 0,
            prev_level_milli: 0,
            was_high: false,
            was_low: false,
            spring_announced: false,
            surge_cooldown: 0,
            streak: 0,
            last_gift_tick: 0,
            peak_wet: Vec::new(),
        }
    }
}

/// Deterministic cell hash: same shore, same gifts.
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

impl TideEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized on the next ensure. The lunar clock
    /// starts at a seed-chosen phase so runs do not
    /// all open on the same moon.
    pub fn reset(&mut self, seed: u64, width: u16, height: u16) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.clock = seed % LUNAR_CYCLE_TICKS;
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
            && self.inundation.len() == self.cells()
            && !self.inundation.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        let clock = if self.seed == seed && self.clock != 0 {
            self.clock
        } else {
            seed % LUNAR_CYCLE_TICKS
        };
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.clock = clock;
        self.seed = seed;
        self.width = width;
        self.height = height;
        let cells = self.cells();
        self.inundation = vec![0; cells];
        self.mudflat = vec![0; cells];
        self.pool = vec![0; cells];
        self.wrack = vec![0; cells];
        self.peak_wet = vec![false; cells];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.inundation.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn inundation_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.inundation.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn mudflat_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.mudflat.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn pool_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.pool.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn gift_at(&self, point: Point) -> Option<TideGift> {
        self.gifts.iter().find(|gift| gift.pos == point).copied()
    }

    /// Stage the lunar clock directly (staged
    /// playtests): jump to a phase/level without
    /// simulating the wait.
    pub const fn set_clock(&mut self, clock: u64) {
        self.clock = clock;
        self.was_high = false;
        self.was_low = false;
        self.spring_announced = false;
    }

    /// Stage a gift directly (staged playtests).
    pub fn add_gift(&mut self, pos: Point, kind: GiftKind) {
        if self.gifts.len() < GIFT_CAP {
            self.gifts.push(TideGift {
                pos,
                kind,
                ttl: GIFT_TTL_TICKS,
            });
        }
        self.generated = true;
    }

    /// Distance to open water per cell, capped at 5:
    /// the flood and the flat both live near shore.
    fn shore_distances(&self, depth: &[u8]) -> Vec<u8> {
        let cells = self.cells();
        let mut dist = vec![5u8; cells];
        let mut frontier: Vec<usize> = Vec::new();
        for (idx, cell) in dist.iter_mut().enumerate() {
            if depth.get(idx).copied().unwrap_or(0) > 0 {
                *cell = 0;
                frontier.push(idx);
            }
        }
        for step in 1..=4u8 {
            let mut next = Vec::new();
            for &idx in &frontier {
                let point = self.point_of(idx);
                for (dx, dy) in
                    [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)]
                {
                    let nx = i32::from(point.x) + dx;
                    let ny = i32::from(point.y) + dy;
                    if nx < 0
                        || ny < 0
                        || nx >= i32::from(self.width)
                        || ny >= i32::from(self.height)
                    {
                        continue;
                    }
                    #[expect(
                        clippy::cast_sign_loss,
                        reason = "bounds checked above"
                    )]
                    let nidx = ny as usize
                        * usize::from(self.width)
                        + nx as usize;
                    if dist[nidx] > step {
                        dist[nidx] = step;
                        next.push(nidx);
                    }
                }
            }
            frontier = next;
        }
        dist
    }
}

impl TideEngine {
    /// One tide tick: turn the moon, move the level,
    /// flood or drain the shore, leave wrack and
    /// gifts, and settle the head. Deterministic:
    /// the same meadow floods the same way every run.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: moon, level, shore, gifts"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        front: Front,
        fields: &TideFields<'_>,
    ) -> Vec<TideEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.clock = self.clock.saturating_add(1);
        self.head = head;
        self.surge_cooldown = self.surge_cooldown.saturating_sub(1);

        let prev_moon = self.moon;
        self.moon = moon_phase_at(self.clock);
        if self.moon != prev_moon {
            self.spring_announced = false;
            if self.moon.is_neap() {
                self.neap_tides = self.neap_tides.saturating_add(1);
            }
        }
        self.prev_level_milli = self.level_milli;
        self.level_milli =
            tide_level_milli(self.clock, self.moon, front);
        self.rising = tide_rising(self.clock);
        self.surging = front_surge_milli(front) >= 600
            && self.level_milli >= HIGH_WATER_MILLI;
        self.peak_level_milli =
            self.peak_level_milli.max(self.level_milli);
        self.lowest_level_milli =
            self.lowest_level_milli.min(self.level_milli);

        if self.moon.is_spring() && !self.spring_announced {
            self.spring_announced = true;
            self.spring_tides = self.spring_tides.saturating_add(1);
            events.push(TideEvent::SpringTide { phase: self.moon });
        }

        // Shore fields for this level.
        let shore = self.shore_distances(fields.depth);
        let mut flooded = 0_u32;
        let mut mudflat = 0_u32;
        let mut pools = 0_u32;
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            if !self.interior(point) {
                self.inundation[idx] = 0;
                self.mudflat[idx] = 0;
                self.pool[idx] = 0;
                continue;
            }
            let (depth, ground, moisture, _density, flame) =
                fields.at(idx);
            let dist = shore.get(idx).copied().unwrap_or(5);
            self.inundation[idx] = inundation_strength(
                self.level_milli,
                ground,
                depth,
                flame,
                dist,
            );
            self.mudflat[idx] = mudflat_strength(
                self.level_milli,
                ground,
                depth,
                moisture,
                flame,
                dist,
            );
            // Trapped pools: the deepest hollows of
            // the flat keep their water at low tide.
            self.pool[idx] = if self.mudflat[idx] >= 6
                && ground <= 1
                && cell_hash(self.seed, point.x, point.y, 0x9001)
                    .is_multiple_of(3)
            {
                self.mudflat[idx]
            } else {
                0
            };
            if self.inundation[idx] > 0 {
                flooded += 1;
                if self.level_milli >= HIGH_WATER_MILLI
                    && idx < self.peak_wet.len()
                {
                    self.peak_wet[idx] = true;
                }
            }
            if self.mudflat[idx] > 0 {
                mudflat += 1;
            }
            if self.pool[idx] > 0 {
                pools += 1;
            }
            if self.wrack[idx] > 0 {
                self.wrack[idx] -= 1;
            }
        }
        self.flooded_cells = flooded;
        self.mudflat_cells = mudflat;
        self.pool_cells = pools;
        self.wrack_cells = u32::try_from(
            self.wrack.iter().filter(|&&ticks| ticks > 0).count(),
        )
        .unwrap_or(u32::MAX);
        self.peak_flooded = self.peak_flooded.max(flooded);
        self.peak_mudflat = self.peak_mudflat.max(mudflat);

        // Turns of the tide.
        let is_high = self.level_milli >= HIGH_WATER_MILLI;
        let is_low = self.level_milli <= LOW_WATER_MILLI;
        if is_high && !self.was_high {
            self.high_waters = self.high_waters.saturating_add(1);
            events.push(TideEvent::HighWater {
                level_milli: self.level_milli,
                flooded,
            });
            if front_surge_milli(front) >= 600
                && self.surge_cooldown == 0
            {
                self.surge_cooldown =
                    u32::try_from(TIDE_CYCLE_TICKS).unwrap_or(600);
                self.surges = self.surges.saturating_add(1);
                events.push(TideEvent::Surge {
                    level_milli: self.level_milli,
                    flooded,
                });
            }
        }
        if is_low && !self.was_low {
            self.low_waters = self.low_waters.saturating_add(1);
            events.push(TideEvent::LowWater {
                level_milli: self.level_milli,
                mudflat,
            });
            self.leave_wrack_and_gifts(fields);
        }
        // The ebb crossing mean level lays the wrack
        // line even when low water stays shallow.
        if self.prev_level_milli > 0
            && self.level_milli <= 0
            && !self.rising
        {
            self.lay_wrack();
        }
        self.was_high = is_high;
        self.was_low = is_low;

        // Gifts age, wash away under returning water,
        // and collect under the head.
        let mut washed = 0_u32;
        let inundation = self.inundation.clone();
        let width = self.width;
        self.gifts.retain_mut(|gift| {
            gift.ttl = gift.ttl.saturating_sub(1);
            let idx = usize::from(gift.pos.y) * usize::from(width)
                + usize::from(gift.pos.x);
            // The flat itself drowns once the flood
            // stands a level over mean water, gift
            // cell or not: the harvest window closes.
            let drowned =
                inundation.get(idx).copied().unwrap_or(0) >= 2
                    || self.level_milli > 1_000;
            if drowned || gift.ttl == 0 {
                washed += 1;
                return false;
            }
            true
        });
        if washed > 0 {
            self.gifts_washed =
                self.gifts_washed.saturating_add(washed);
            events.push(TideEvent::WashedAway { count: washed });
        }
        if let Some(pos) =
            self.gifts.iter().position(|gift| gift.pos == head)
        {
            let gift = self.gifts.swap_remove(pos);
            let points = gift.kind.points();
            self.gifts_collected =
                self.gifts_collected.saturating_add(1);
            self.gift_points =
                self.gift_points.saturating_add(points);
            if self.ticks.saturating_sub(self.last_gift_tick)
                <= GIFT_STREAK_WINDOW
                && self.last_gift_tick > 0
            {
                self.streak = self.streak.saturating_add(1);
            } else {
                self.streak = 1;
            }
            self.best_streak = self.best_streak.max(self.streak);
            self.last_gift_tick = self.ticks;
            events.push(TideEvent::Gift {
                kind: gift.kind,
                points,
                total: self.gifts_collected,
            });
        }

        // The head settles last.
        self.head_inundation = self.inundation_at(head);
        self.head_mudflat = self.mudflat_at(head);
        if self.head_inundation >= DRAG_MIN {
            self.drag_ticks = self.drag_ticks.saturating_add(1);
        }
        if self.head_mudflat > 0 {
            self.mudflat_ticks =
                self.mudflat_ticks.saturating_add(1);
        }
        if self.pool_at(head) > 0 {
            self.pool_ticks = self.pool_ticks.saturating_add(1);
        }
        events
    }

    /// The ebb's signature: wrack along every cell
    /// the high water reached.
    fn lay_wrack(&mut self) {
        for idx in 0..self.cells() {
            if self.peak_wet.get(idx).copied().unwrap_or(false)
                && self.inundation[idx] == 0
            {
                self.wrack[idx] = WRACK_TICKS;
            }
            if idx < self.peak_wet.len() {
                self.peak_wet[idx] = false;
            }
        }
    }

    /// Low water: lay the wrack and seed the flat
    /// with gifts, deterministically, richest in the
    /// pools.
    fn leave_wrack_and_gifts(&mut self, fields: &TideFields<'_>) {
        self.lay_wrack();
        let cycle = self.clock / TIDE_CYCLE_TICKS;
        for idx in 0..self.cells() {
            if self.gifts.len() >= GIFT_CAP {
                break;
            }
            if self.mudflat[idx] < 5 {
                continue;
            }
            let point = self.point_of(idx);
            if !self.interior(point)
                || self.gift_at(point).is_some()
            {
                continue;
            }
            let (_, _, _, density, flame) = fields.at(idx);
            if flame > 0 || density >= 8 {
                continue;
            }
            let salt = 0x71DE ^ cycle;
            let roll =
                cell_hash(self.seed, point.x, point.y, salt);
            // Pools pay oftener than bare flat.
            let odds = if self.pool[idx] > 0 { 4 } else { 9 };
            if roll.is_multiple_of(odds) {
                self.gifts.push(TideGift {
                    pos: point,
                    kind: GiftKind::from_roll(roll >> 8),
                    ttl: GIFT_TTL_TICKS,
                });
                self.gifts_spawned =
                    self.gifts_spawned.saturating_add(1);
            }
        }
    }

    /// One-line state of the tide for HUD/narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.surging {
            return "storm surge";
        }
        if self.level_milli >= HIGH_WATER_MILLI {
            return "high water";
        }
        if self.level_milli <= LOW_WATER_MILLI {
            return "low water";
        }
        if self.rising {
            "flood tide rising"
        } else {
            "ebb tide falling"
        }
    }

    /// Board glyph at a cell: gift over pool over
    /// inundation over mudflat over wrack.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.gift_at(point).is_some() {
            return Some('🐚');
        }
        if self.pool_at(point) > 0 {
            return Some('◌');
        }
        let inundation = self.inundation_at(point);
        if inundation >= 6 {
            return Some('≈');
        }
        if inundation >= 3 {
            return Some('≋');
        }
        if self.mudflat_at(point) >= 4 {
            return Some('░');
        }
        if self
            .index(point)
            .and_then(|idx| self.wrack.get(idx).copied())
            .unwrap_or(0)
            > 0
        {
            return Some('∿');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.gift_at(point).is_some() {
            return Some((255, 214, 170));
        }
        if self.pool_at(point) > 0 {
            return Some((120, 210, 235));
        }
        if self.inundation_at(point) >= 3 {
            return Some((90, 170, 230));
        }
        if self.mudflat_at(point) >= 4 {
            return Some((190, 160, 120));
        }
        None
    }

    /// Web/screenshot wash: flood blue, flat sand.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let inundation = self.inundation_at(point);
        if inundation >= 2 {
            return Some((
                (70, 150, 220),
                f32::from(inundation).mul_add(0.035, 0.06),
            ));
        }
        if self.pool_at(point) > 0 {
            return Some(((110, 200, 230), 0.22));
        }
        let mudflat = self.mudflat_at(point);
        if mudflat >= 4 {
            return Some((
                (185, 155, 115),
                f32::from(mudflat).mul_add(0.02, 0.05),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let sign = if self.level_milli >= 0 { "+" } else { "" };
        format!(
            "{} {} · {} {}{}.{} · turn {}t · flat {} gifts {} [~]",
            self.moon.glyph(),
            self.moon.name(),
            self.display_state(),
            sign,
            self.level_milli / 1_000,
            (self.level_milli.abs() % 1_000) / 100,
            ticks_to_turn(self.clock),
            self.mudflat_cells,
            self.gifts.len(),
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.gifts_collected >= 10 || self.best_streak >= 5 {
            "Tide Reader"
        } else if self.gifts_collected >= 4
            || self.spring_tides >= 2
        {
            "Flat Walker"
        } else if self.gifts_collected >= 1
            || self.low_waters >= 1
        {
            "Ebb Watcher"
        } else if self.high_waters >= 1 {
            "Shore Sleeper"
        } else {
            "Moon Blind"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🌙 Tide: {} high / {} low water(s), {} spring / {} neap tide(s), {} surge(s), peak flooded {} / peak flat {}, {} gift(s) +{} pts ({} washed away, best streak {}), {} drag / {} mudflat / {} pool tick(s) — {}",
            self.high_waters,
            self.low_waters,
            self.spring_tides,
            self.neap_tides,
            self.surges,
            self.peak_flooded,
            self.peak_mudflat,
            self.gifts_collected,
            self.gift_points,
            self.gifts_washed,
            self.best_streak,
            self.drag_ticks,
            self.mudflat_ticks,
            self.pool_ticks,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the tide
    /// fields if they are stale.
    pub fn ensure_tide(&mut self) {
        self.ensure_firefly();
        self.tide.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the tide marks (`~`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_tide_view(&mut self) -> bool {
        self.ensure_tide();
        let view = self.tide.toggle_view();
        self.emit_audio(AudioEvent::Tide {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Tide,
            if view {
                format!(
                    "Tide view on: {} {}, {} level {} milli, next turn in {} tick(s), {} mudflat cell(s), {} gift(s) on the flat; work the flat at low water before the flood returns",
                    self.tide.moon.glyph(),
                    self.tide.moon.name(),
                    self.tide.display_state(),
                    self.tide.level_milli,
                    ticks_to_turn(self.tide.clock),
                    self.tide.mudflat_cells,
                    self.tide.gifts.len(),
                )
            } else {
                "Tide view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Tide: shore marks {} (~ toggles; the moon pulls spring and neap tides, low water leaves gifts on the mudflat).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Tide tick (see `tide.rs`): turn the moon over
    /// the final water, terrain, and flora, then
    /// settle flooding, the flat, and gifts. Runs
    /// after firefly, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every tide event narrated"
    )]
    pub fn update_tide(&mut self) {
        if self.state != GameState::Playing
            || !TideEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_tide();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let ground = self.terrain.levels.clone();
        let moisture = self.flora.moisture.clone();
        let density = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let fields = TideFields {
            depth: &depth,
            ground: &ground,
            moisture: &moisture,
            density: &density,
            flame: &flame,
        };
        let events =
            self.tide.on_tick(head, self.season.front, &fields);
        // Deep inundation drags; firm mudflat and a
        // pool drink give a little back.
        if self.tide.head_inundation >= DRAG_MIN {
            self.momentum.stamina =
                (self.momentum.stamina - 0.02).max(0.0);
        } else if self.tide.head_mudflat >= 4 {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                TideEvent::HighWater { flooded, .. } => {
                    self.emit_audio(AudioEvent::Tide {
                        moment: 0,
                        detail: u8::try_from(flooded.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Tide,
                        format!(
                            "High water: {flooded} low cell(s) flooded; the ebb will leave its wrack line behind"
                        ),
                    );
                },
                TideEvent::LowWater { mudflat, .. } => {
                    self.emit_audio(AudioEvent::Tide {
                        moment: 2,
                        detail: u8::try_from(mudflat.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Tide,
                        format!(
                            "Low water: {mudflat} mudflat cell(s) exposed; gifts wait in the pools until the flood returns"
                        ),
                    );
                },
                TideEvent::SpringTide { phase } => {
                    self.emit_audio(AudioEvent::Tide {
                        moment: 0,
                        detail: 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Tide,
                        format!(
                            "{} {}: a spring tide is running — the highest flood and the lowest flat of the cycle",
                            phase.glyph(),
                            phase.name()
                        ),
                    );
                },
                TideEvent::Surge { flooded, .. } => {
                    self.emit_audio(AudioEvent::Tide {
                        moment: 0,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌊 SURGE".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Tide,
                        format!(
                            "Storm surge: the front piled water over {flooded} flooded cell(s); keep to high ground"
                        ),
                    );
                },
                TideEvent::Gift { kind, points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + GIFT_STAMINA)
                        .min(100.0);
                    self.emit_audio(AudioEvent::Tide {
                        moment: 1,
                        detail: u8::try_from(total.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐚 +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Tide,
                        format!(
                            "Collected a tide {} , +{points} points ({total} this run)",
                            kind.name()
                        ),
                    );
                },
                TideEvent::WashedAway { count } => {
                    self.emit_audio(AudioEvent::Tide {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Tide,
                        format!(
                            "The flood took {count} unclaimed gift(s) back"
                        ),
                    );
                },
            }
        }
    }
}
