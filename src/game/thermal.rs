//! Thermal Engine: the snake finally has a body temperature.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 3,000
//! ticks x 5 seeds): the board has a sun that moves and casts
//! shade (119-502 shade ticks a run), Heatwave and Frost
//! fronts, rivers to swim, canopy to hide under, and wind
//! that now moves cell by cell — and the snake, an ectotherm
//! whose whole life is borrowing heat from its surroundings,
//! felt none of it. Basking was a posture glyph with no
//! warmth behind it; a Frostfall night and a Heatwave noon
//! played identically in the body; swimming cooled nothing,
//! shade sheltered from eyes but not from heat, and
//! digestion ran at the same rate frozen as sun-warmed.
//!
//! The Thermal Engine gives every cell a temperature and the
//! snake a body that lags behind it:
//!
//! * **A real field.** Ambient temperature per cell from the
//!   season and front (Heatwave scorches, Frost bites, rain
//!   chills), solar gain from the Shadow Engine's sunlight
//!   map (open ground bakes, shade stays cool), elevation
//!   lapse over the Terrain heightmap (summits are cold),
//!   canopy shade under dense Flora, water pulling cells
//!   toward river temperature (ice when frozen), and wind
//!   chill from the Wind Engine's local speed. Same seed,
//!   same microclimates in terminal, web, screenshots, and
//!   replays; no RNG stream is consumed.
//! * **A body with inertia.** Body temperature chases the
//!   mean ambient along the whole snake — head in sun, tail
//!   in the river is a real gradient — at a rate set by
//!   length (a long snake is a thermal flywheel), faster
//!   while basking in strong sun, much faster while
//!   swimming, with a little metabolic heat from sprinting.
//!   Crossing the board does not teleport your temperature;
//!   you carry the last microclimate with you.
//! * **Zones with teeth.** Torpid, Sluggish, Warm, Hot, and
//!   Overheating. Warm is the sweet spot: stamina trickles
//!   back, digestion runs half again as fast, and eating
//!   after a sustained warm streak pays a capped bonus.
//!   Torpid and Overheating drain stamina and slow the gut
//!   to a crawl, with warnings before they bite. The verbs
//!   are the landscape's: bask on open high ground to warm
//!   up, slip into shade, canopy, or the river to cool down,
//!   and mind the wind chill on exposed ridges in winter.
//! * **Visible.** A thermal wash paints cold cells blue and
//!   hot cells red in terminal, web, and screenshot; `.`
//!   toggles it, and the HUD segment reports body
//!   temperature, zone, and trend live.
//!
//! Pure arithmetic over season, front, sunlight, elevation,
//! canopy, water, and wind: the same hills always hold the
//! same heat.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Coldest ambient a cell can reach, milli-degrees.
pub const AMBIENT_MIN_MILLI: i32 = -15_000;
/// Hottest ambient a cell can reach, milli-degrees.
pub const AMBIENT_MAX_MILLI: i32 = 48_000;
/// Body temperature a fresh snake starts with.
pub const BODY_START_MILLI: i32 = 24_000;
/// Below this the snake is torpid: cold muscle, slow gut.
pub const TORPID_MAX_MILLI: i32 = 14_000;
/// Below this (and above torpid) the snake is sluggish.
pub const SLUGGISH_MAX_MILLI: i32 = 20_000;
/// Top of the warm sweet spot.
pub const WARM_MAX_MILLI: i32 = 32_000;
/// Above this the snake is overheating, not just hot.
pub const HOT_MAX_MILLI: i32 = 38_000;
/// Sunlight (0..=255) at which basking warms at full rate.
pub const BASK_SUN_MIN: u8 = 175;
/// Consecutive warm ticks before eating pays the bonus.
pub const SWEET_MIN_STREAK: u32 = 60;
/// Cap on the warm-streak eating bonus, in points.
pub const SWEET_BONUS_CAP: u32 = 30;
/// Ticks between torpid/overheating warnings.
pub const THERMAL_WARN_COOLDOWN: u32 = 240;
/// Stamina trickled back per warm tick.
pub const WARM_REFUEL_PER_TICK: f32 = 0.02;
/// Stamina drained per torpid/overheating tick.
pub const EXTREME_DRAIN_PER_TICK: f32 = 0.03;

/// How the body feels, coldest to hottest.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum ThermalZone {
    Torpid,
    Sluggish,
    #[default]
    Warm,
    Hot,
    Overheating,
}

impl ThermalZone {
    /// Zone for a body temperature in milli-degrees.
    #[must_use]
    pub const fn of(body_milli: i32) -> Self {
        if body_milli < TORPID_MAX_MILLI {
            Self::Torpid
        } else if body_milli < SLUGGISH_MAX_MILLI {
            Self::Sluggish
        } else if body_milli <= WARM_MAX_MILLI {
            Self::Warm
        } else if body_milli <= HOT_MAX_MILLI {
            Self::Hot
        } else {
            Self::Overheating
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Torpid => "Torpid",
            Self::Sluggish => "Sluggish",
            Self::Warm => "Warm",
            Self::Hot => "Hot",
            Self::Overheating => "Overheating",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Torpid => "🥶",
            Self::Sluggish => "🧊",
            Self::Warm => "☀",
            Self::Hot => "🌡",
            Self::Overheating => "🔥",
        }
    }

    /// Digestion rate multiplier, permille: a warm gut is a
    /// fast gut, a torpid gut barely moves.
    #[must_use]
    pub const fn digestion_permille(self) -> u32 {
        match self {
            Self::Torpid => 400,
            Self::Sluggish => 700,
            Self::Warm => 1500,
            Self::Hot => 1100,
            Self::Overheating => 600,
        }
    }

    /// Whether this zone drains stamina each tick.
    #[must_use]
    pub const fn is_extreme(self) -> bool {
        matches!(self, Self::Torpid | Self::Overheating)
    }
}

/// Base ambient for a season before the front speaks.
#[must_use]
pub const fn season_base_milli(season: Season) -> i32 {
    match season {
        Season::Spring => 16_000,
        Season::Summer => 24_000,
        Season::Autumn => 15_000,
        Season::Winter => 4_000,
    }
}

/// Front offset from the seasonal base; intensity deepens
/// the fronts that bite.
#[must_use]
pub const fn front_delta_milli(front: Front, intensity: u8) -> i32 {
    let base = match front {
        Front::Clear => 2_000,
        Front::Bloom => 3_000,
        Front::Rain => -3_000,
        Front::Storm => -4_000,
        Front::Heatwave => 11_000,
        Front::Gale => -2_000,
        Front::Fog => -1_000,
        Front::LeafFall => 0,
        Front::Snowfall => -6_000,
        Front::Frost => -9_000,
    };
    let extra = (intensity.saturating_sub(1) as i32) * 1_500;
    if base > 0 {
        base + extra
    } else if base < 0 {
        base - extra
    } else {
        base
    }
}

/// Something the thermal engine wants announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThermalEvent {
    /// Eating after a sustained warm streak paid.
    SweetBonus { streak: u32, points: u32 },
    /// Body climbed back into the warm zone from the cold.
    WarmedUp,
    /// Body settled back into the warm zone from the heat.
    CooledOff,
    /// Body fell torpid; find sun.
    TorpidWarning,
    /// Body is overheating; find shade or water.
    OverheatWarning,
    /// A long bask in strong sun reached a milestone.
    BaskingRun { streak: u32 },
}

/// The heat of one run plus the snake's account with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ThermalEngine {
    /// Thermal overlay visible (`.` toggles). Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Ambient temperature per cell, milli-degrees.
    pub ambient: Vec<i32>,
    /// Body temperature, milli-degrees.
    pub body_milli: i32,
    /// Ambient at the head as of the last tick.
    pub head_ambient_milli: i32,
    /// Mean ambient along the body as of the last tick.
    pub body_ambient_milli: i32,
    /// Body temperature change last tick (trend arrow).
    pub trend_milli: i32,
    pub zone: ThermalZone,
    /// Consecutive ticks in the warm zone.
    pub warm_streak: u32,
    pub best_warm_streak: u32,
    /// Consecutive basking ticks (strong sun, not sprinting).
    pub bask_streak: u32,
    pub best_bask_streak: u32,
    // Run ledger.
    pub ticks: u64,
    pub zone_ticks: [u32; 5],
    pub sweet_bonuses: u32,
    pub sweet_points: u32,
    pub warm_ups: u32,
    pub cool_offs: u32,
    pub torpid_warnings: u32,
    pub overheat_warnings: u32,
    pub basking_runs: u32,
    pub coldest_body_milli: i32,
    pub hottest_body_milli: i32,
    pub stamina_gained: u32,
    pub stamina_lost: u32,
    pub toggles: u32,
    warn_cooldown: u32,
}

impl Default for ThermalEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            ambient: Vec::new(),
            body_milli: BODY_START_MILLI,
            head_ambient_milli: BODY_START_MILLI,
            body_ambient_milli: BODY_START_MILLI,
            trend_milli: 0,
            zone: ThermalZone::Warm,
            warm_streak: 0,
            best_warm_streak: 0,
            bask_streak: 0,
            best_bask_streak: 0,
            ticks: 0,
            zone_ticks: [0; 5],
            sweet_bonuses: 0,
            sweet_points: 0,
            warm_ups: 0,
            cool_offs: 0,
            torpid_warnings: 0,
            overheat_warnings: 0,
            basking_runs: 0,
            coldest_body_milli: BODY_START_MILLI,
            hottest_body_milli: BODY_START_MILLI,
            stamina_gained: 0,
            stamina_lost: 0,
            toggles: 0,
            warn_cooldown: 0,
        }
    }
}

impl ThermalEngine {
    /// Modes where the floor is a shared arena (same set as
    /// Terrain, Water, Flora, Wind, and the Scent field).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: shape the field for `seed`, body back to a
    /// mild start, overlay kept, ledger cleared.
    pub fn reset(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
        density: &[u8],
        depth: &[u8],
    ) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.shape(
            Season::Spring,
            Front::Clear,
            1,
            levels,
            density,
            depth,
            false,
            &[],
            &[],
        );
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    /// Shape the field if the seed or board size changed
    /// (first tick, board resize, save from another size).
    pub fn ensure(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
        density: &[u8],
        depth: &[u8],
    ) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.ambient.len()
                == usize::from(width) * usize::from(height)
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        let body = self.body_milli;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.body_milli = body;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.shape(
            Season::Spring,
            Front::Clear,
            1,
            levels,
            density,
            depth,
            false,
            &[],
            &[],
        );
    }

    /// Whether the field has been shaped yet (renderers skip
    /// the wash until the first reset/tick shapes it).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.ambient.is_empty()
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

    /// Ambient temperature at a cell, milli-degrees.
    #[must_use]
    pub fn ambient_at(&self, point: Point) -> i32 {
        self.index(point)
            .and_then(|idx| self.ambient.get(idx).copied())
            .unwrap_or(BODY_START_MILLI)
    }

    /// Body temperature in whole degrees, for display.
    #[must_use]
    pub const fn body_degrees(&self) -> i32 {
        self.body_milli.div_euclid(1000)
    }

    /// Cells in the warm sweet spot right now.
    #[must_use]
    pub fn warm_cells(&self) -> u32 {
        let mut count = 0u32;
        for milli in &self.ambient {
            if ThermalZone::of(*milli) == ThermalZone::Warm {
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Share of the board in the warm zone, percent.
    #[must_use]
    pub fn warm_percent(&self) -> u32 {
        let area =
            u32::from(self.width) * u32::from(self.height);
        if area == 0 {
            return 0;
        }
        self.warm_cells() * 100 / area
    }

    /// Mean ambient across the board, milli-degrees.
    #[must_use]
    pub fn mean_ambient_milli(&self) -> i32 {
        if self.ambient.is_empty() {
            return BODY_START_MILLI;
        }
        let total: i64 =
            self.ambient.iter().map(|m| i64::from(*m)).sum();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap,
            reason = "mean of clamped ambients fits i32, board is small"
        )]
        {
            (total / self.ambient.len() as i64) as i32
        }
    }

    /// Warmest cell on the board (the basking rock).
    #[must_use]
    pub fn warmest_cell(&self) -> Option<Point> {
        let mut best: Option<(i32, Point)> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point { x, y };
                let milli = self.ambient_at(point);
                if best.is_none_or(|(top, _)| milli > top) {
                    best = Some((milli, point));
                }
            }
        }
        best.map(|(_, point)| point)
    }

    /// Coldest cell on the board (the deep shade / summit).
    #[must_use]
    pub fn coldest_cell(&self) -> Option<Point> {
        let mut best: Option<(i32, Point)> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point { x, y };
                let milli = self.ambient_at(point);
                if best.is_none_or(|(low, _)| milli < low) {
                    best = Some((milli, point));
                }
            }
        }
        best.map(|(_, point)| point)
    }

    /// Wash colour for an ambient temperature: deep blue
    /// cold through teal, green, amber, to red hot.
    #[must_use]
    pub const fn color(milli: i32) -> (u8, u8, u8) {
        match milli {
            i32::MIN..=0 => (70, 110, 220),
            1..=10_000 => (80, 170, 220),
            10_001..=19_999 => (90, 200, 190),
            20_000..=32_000 => (150, 220, 130),
            32_001..=38_000 => (245, 190, 90),
            _ => (245, 110, 80),
        }
    }

    /// Terminal glyph for a cell: only thermal extremes
    /// mark the floor (frost, chill, heat shimmer, scorch),
    /// sparse by checker so the land still reads through.
    /// `None` = comfortable, no mark.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        let milli = self.ambient_at(point);
        let glyph = match milli {
            i32::MIN..=2_000 => '❄',
            2_001..=12_000 => '✳',
            33_000..=39_999 => '≈',
            40_000..=i32::MAX => '♨',
            _ => return None,
        };
        if (point.x + point.y).is_multiple_of(2) {
            Some(glyph)
        } else {
            None
        }
    }

    /// Warm-streak eating bonus for a streak of warm ticks.
    #[must_use]
    pub const fn sweet_points(streak: u32) -> u32 {
        if streak < SWEET_MIN_STREAK {
            0
        } else {
            let points = streak / 8;
            if points > SWEET_BONUS_CAP {
                SWEET_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Shape the whole field: seasonal base plus front, then
    /// per-cell solar gain, elevation lapse, canopy shade,
    /// water pull, and wind chill. `sun` is the Shadow
    /// Engine's sunlight map and `wind_speed` the Wind
    /// Engine's local speeds; either may be empty (treated
    /// as full sun / still air) before those engines tick.
    #[expect(
        clippy::too_many_arguments,
        reason = "one field, six landscape inputs"
    )]
    pub fn shape(
        &mut self,
        season: Season,
        front: Front,
        intensity: u8,
        levels: &[u8],
        density: &[u8],
        depth: &[u8],
        frozen: bool,
        sun: &[u8],
        wind_speed: &[u8],
    ) {
        let (w, h) =
            (usize::from(self.width), usize::from(self.height));
        let area = w * h;
        if area == 0 {
            return;
        }
        let base = season_base_milli(season)
            + front_delta_milli(front, intensity);
        self.ambient = vec![0; area];
        for (idx, cell) in self.ambient.iter_mut().enumerate() {
            let level =
                i32::from(levels.get(idx).copied().unwrap_or(0));
            let flora =
                i32::from(density.get(idx).copied().unwrap_or(0));
            let wet =
                i32::from(depth.get(idx).copied().unwrap_or(0));
            let sunlight =
                i32::from(sun.get(idx).copied().unwrap_or(255));
            let air =
                i32::from(wind_speed.get(idx).copied().unwrap_or(0));
            // Solar gain: open ground bakes up to +12 degrees
            // over base, deep shade gains almost nothing.
            let solar = sunlight * 12_000 / 255;
            // Elevation lapse: summits run cold.
            let lapse = level * 700;
            // Canopy shade: dense flora holds cool air.
            let canopy = flora * 450;
            let mut milli = base + solar - lapse - canopy;
            // Wind chill bites hardest in the cold; in heat
            // moving air still carries a little warmth away.
            let chill = if milli < 20_000 {
                air * 400
            } else {
                air * 150
            };
            milli -= chill;
            // Water pulls hard toward river temperature;
            // deeper pulls harder, ice is ice.
            if wet > 0 {
                let water_milli = if frozen { 0 } else { 14_000 };
                let pull = (wet * 22).min(88);
                milli = milli
                    + (water_milli - milli) * pull / 100;
            }
            *cell =
                milli.clamp(AMBIENT_MIN_MILLI, AMBIENT_MAX_MILLI);
        }
    }

    /// One body tick. `body_ambient_milli` is the mean
    /// ambient along the snake, `head_sun` the sunlight at
    /// the head, `head_depth` the water depth at the head.
    /// The caller shapes the field first and settles stamina
    /// from the zone; points come back as events.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one body tick, six readings, zone ledger"
    )]
    pub fn on_body(
        &mut self,
        head_ambient_milli: i32,
        body_ambient_milli: i32,
        head_sun: u8,
        head_depth: u8,
        sprinting: bool,
        body_len: usize,
        ate: bool,
    ) -> Vec<ThermalEvent> {
        self.ticks = self.ticks.saturating_add(1);
        self.warn_cooldown = self.warn_cooldown.saturating_sub(1);
        let mut events = Vec::new();
        self.head_ambient_milli = head_ambient_milli;
        self.body_ambient_milli = body_ambient_milli;

        // Thermal inertia: the body chases its surroundings
        // at a permille rate. Length is a flywheel; basking
        // in strong sun warms fast; swimming equilibrates
        // fastest of all.
        let basking = head_sun >= BASK_SUN_MIN && !sprinting;
        let mut rate: i32 =
            if basking && body_ambient_milli > self.body_milli {
                42
            } else {
                18
            };
        if head_depth >= 2 {
            rate = 55;
        } else if head_depth == 1 {
            rate = rate.max(32);
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap,
            reason = "body length is bounded by the board"
        )]
        let inertia = 1000 + (body_len as i32) * 12;
        let delta = (body_ambient_milli - self.body_milli)
            * rate
            / inertia;
        let metabolic = if sprinting { 22 } else { 0 };
        let before = self.body_milli;
        self.body_milli = (self.body_milli + delta + metabolic)
            .clamp(AMBIENT_MIN_MILLI, AMBIENT_MAX_MILLI);
        self.trend_milli = self.body_milli - before;
        self.coldest_body_milli =
            self.coldest_body_milli.min(self.body_milli);
        self.hottest_body_milli =
            self.hottest_body_milli.max(self.body_milli);

        if basking {
            self.bask_streak = self.bask_streak.saturating_add(1);
            self.best_bask_streak =
                self.best_bask_streak.max(self.bask_streak);
            if self.bask_streak.is_multiple_of(60) {
                self.basking_runs =
                    self.basking_runs.saturating_add(1);
                events.push(ThermalEvent::BaskingRun {
                    streak: self.bask_streak,
                });
            }
        } else {
            self.bask_streak = 0;
        }

        let prev_zone = self.zone;
        self.zone = ThermalZone::of(self.body_milli);
        let zone_idx = match self.zone {
            ThermalZone::Torpid => 0,
            ThermalZone::Sluggish => 1,
            ThermalZone::Warm => 2,
            ThermalZone::Hot => 3,
            ThermalZone::Overheating => 4,
        };
        self.zone_ticks[zone_idx] =
            self.zone_ticks[zone_idx].saturating_add(1);

        if self.zone == ThermalZone::Warm {
            self.warm_streak = self.warm_streak.saturating_add(1);
            self.best_warm_streak =
                self.best_warm_streak.max(self.warm_streak);
            if prev_zone == ThermalZone::Sluggish
                || prev_zone == ThermalZone::Torpid
            {
                self.warm_ups = self.warm_ups.saturating_add(1);
                events.push(ThermalEvent::WarmedUp);
            } else if prev_zone == ThermalZone::Hot
                || prev_zone == ThermalZone::Overheating
            {
                self.cool_offs = self.cool_offs.saturating_add(1);
                events.push(ThermalEvent::CooledOff);
            }
        } else {
            self.warm_streak = 0;
        }

        if self.zone.is_extreme() && self.warn_cooldown == 0 {
            self.warn_cooldown = THERMAL_WARN_COOLDOWN;
            if self.zone == ThermalZone::Torpid {
                self.torpid_warnings =
                    self.torpid_warnings.saturating_add(1);
                events.push(ThermalEvent::TorpidWarning);
            } else {
                self.overheat_warnings =
                    self.overheat_warnings.saturating_add(1);
                events.push(ThermalEvent::OverheatWarning);
            }
        }

        if ate {
            let points = Self::sweet_points(self.warm_streak);
            if points > 0 {
                self.sweet_bonuses =
                    self.sweet_bonuses.saturating_add(1);
                self.sweet_points =
                    self.sweet_points.saturating_add(points);
                events.push(ThermalEvent::SweetBonus {
                    streak: self.warm_streak,
                    points,
                });
                // The meal spends half the streak; staying
                // warm keeps paying, camping does not compound.
                self.warm_streak /= 2;
            }
        }
        events
    }

    /// Run rank, thermal-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.sweet_bonuses >= 3 && self.best_bask_streak >= 60 {
            "Solar Serpent"
        } else if self.sweet_bonuses >= 2
            || self.best_warm_streak >= 240
        {
            "Warm-Blooded Impostor"
        } else if self.sweet_bonuses >= 1
            || self.basking_runs >= 1
        {
            "Sunbather"
        } else if self.zone_ticks[2] >= 120 {
            "Fair-Weather Coil"
        } else if self.ticks > 0 {
            "Cold-Blooded"
        } else {
            "Ungrown"
        }
    }

    /// HUD segment: body temperature, zone, and trend live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let trend = if self.trend_milli > 12 {
            "↗"
        } else if self.trend_milli < -12 {
            "↘"
        } else {
            "→"
        };
        let streak = if self.warm_streak >= SWEET_MIN_STREAK {
            format!(" · 🎯{}", self.warm_streak)
        } else {
            String::new()
        };
        format!(
            "🌡 {}° {} {}{} [.]",
            self.body_degrees(),
            self.zone.name(),
            trend,
            streak,
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🌡 Thermal: body {}°..{}° (now {}° {}) · zone ticks torpid/sluggish/warm/hot/over {} / {} / {} / {} / {} · best warm streak {} · {} sweet bonus(es) +{} pts · {} warm-up(s), {} cool-off(s) · {} torpid / {} overheat warning(s) · best bask {} · board {}% warm, mean {}° — {}",
            self.coldest_body_milli.div_euclid(1000),
            self.hottest_body_milli.div_euclid(1000),
            self.body_degrees(),
            self.zone.name(),
            self.zone_ticks[0],
            self.zone_ticks[1],
            self.zone_ticks[2],
            self.zone_ticks[3],
            self.zone_ticks[4],
            self.best_warm_streak,
            self.sweet_bonuses,
            self.sweet_points,
            self.warm_ups,
            self.cool_offs,
            self.torpid_warnings,
            self.overheat_warnings,
            self.best_bask_streak,
            self.warm_percent(),
            self.mean_ambient_milli().div_euclid(1000),
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow terrain, water, flora, wind, and thermal in
    /// dependency order if any of them is stale.
    pub fn ensure_thermal(&mut self) {
        self.ensure_wind();
        let levels = self.terrain.levels.clone();
        let density = self.flora.density.clone();
        let depth = self.water.depth.clone();
        self.thermal.ensure(
            self.run_seed,
            self.width,
            self.height,
            &levels,
            &density,
            &depth,
        );
    }

    /// Toggle the thermal overlay (`.`), with audio +
    /// narration + chat confirmation like every view verb.
    pub fn toggle_thermal_view(&mut self) -> bool {
        self.ensure_thermal();
        let view = self.thermal.toggle_view();
        self.emit_audio(AudioEvent::Thermal {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Thermal,
            if view {
                format!(
                    "Thermal view on: body {} degrees {}, {} percent of the board is warm; bask in sun to warm up, shade and rivers cool you down",
                    self.thermal.body_degrees(),
                    self.thermal.zone.name(),
                    self.thermal.warm_percent()
                )
            } else {
                "Thermal view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Thermal: heat map {} (. toggles; warm body digests fast, torpid and overheating drain stamina).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Thermal tick (see `thermal.rs`): shape the ambient
    /// field from season, sun, elevation, canopy, water, and
    /// wind chill; move the body temperature toward the mean
    /// microclimate along the snake; settle zone stamina;
    /// pay warm-streak bonuses. Runs after wind (chill reads
    /// this tick's air) and flora/water (canopy and depth
    /// are final), before the chronicle distils the tick.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: shape, body, stamina, events"
    )]
    pub fn update_thermal(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !ThermalEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_thermal();
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        let frozen = self.water.frozen;
        let levels = self.terrain.levels.clone();
        let density = self.flora.density.clone();
        let depth = self.water.depth.clone();
        let sun = self.shadow.sun_map.clone();
        let mut wind_speed: Vec<u8> = Vec::with_capacity(
            usize::from(self.width) * usize::from(self.height),
        );
        for y in 0..self.height {
            for x in 0..self.width {
                wind_speed.push(self.wind.speed_at(Point { x, y }));
            }
        }
        self.thermal.shape(
            season, front, intensity, &levels, &density, &depth,
            frozen, &sun, &wind_speed,
        );
        let head = self.snake.head();
        let head_ambient = self.thermal.ambient_at(head);
        let body_ambient = {
            let mut total: i64 = 0;
            let mut count: i64 = 0;
            for segment in &self.snake.body {
                total +=
                    i64::from(self.thermal.ambient_at(*segment));
                count += 1;
            }
            if count == 0 {
                head_ambient
            } else {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "mean of clamped ambients fits i32"
                )]
                {
                    (total / count) as i32
                }
            }
        };
        let head_sun = self.shadow.sun_at_cell(head.x, head.y);
        let head_depth = self.water.depth_at(head);
        let ate = self.food_eaten_session > food_before
            || self.hunt.caught > hunt_before;
        let events = self.thermal.on_body(
            head_ambient,
            body_ambient,
            head_sun,
            head_depth,
            self.is_sprinting,
            self.snake.body.len(),
            ate,
        );

        // Zone stamina: a warm body recovers, a torpid or
        // overheating body pays to exist.
        match self.thermal.zone {
            ThermalZone::Warm => {
                let before = self.momentum.stamina;
                if let Some(event) =
                    self.momentum.refuel(WARM_REFUEL_PER_TICK)
                {
                    self.handle_momentum_events(vec![event]);
                }
                if self.momentum.stamina > before {
                    self.thermal.stamina_gained = self
                        .thermal
                        .stamina_gained
                        .saturating_add(1);
                }
            },
            zone if zone.is_extreme() => {
                let before = self.momentum.stamina;
                self.momentum.stamina = (self.momentum.stamina
                    - EXTREME_DRAIN_PER_TICK)
                    .max(0.0);
                if self.momentum.stamina < before {
                    self.thermal.stamina_lost = self
                        .thermal
                        .stamina_lost
                        .saturating_add(1);
                }
            },
            _ => {},
        }

        // Heat shimmer / frost motes: the body shows its zone.
        if self.thermal.zone.is_extreme()
            && self.thermal.ticks.is_multiple_of(3)
        {
            let hot =
                self.thermal.zone == ThermalZone::Overheating;
            let mut mote = super::Particle::new(
                f32::from(head.x),
                f32::from(head.y),
                0.0,
                if hot { -0.05 } else { 0.03 },
                24.0,
                super::ParticleKind::Mote,
                if hot {
                    crate::color::Color::Red
                } else {
                    crate::color::Color::Cyan
                },
            );
            mote.size = 0.5;
            mote.drag = 0.99;
            mote.gravity = 0.0;
            self.particles.push(mote);
        }

        for event in events {
            match event {
                ThermalEvent::SweetBonus { streak, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Thermal {
                        moment: 0,
                        detail: u8::try_from(
                            (streak / 10).min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("☀ WARM {streak} +{points}"),
                        crate::color::Color::Yellow,
                    );
                    if points >= 18 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Thermal,
                            format!(
                                "Warm body: ate after {streak} warm ticks, +{points} points"
                            ),
                        );
                    }
                },
                ThermalEvent::WarmedUp => {
                    self.emit_audio(AudioEvent::Thermal {
                        moment: 1,
                        detail: u8::try_from(
                            self.thermal.body_degrees().clamp(0, 15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "☀ WARMED UP".to_string(),
                        crate::color::Color::Yellow,
                    );
                },
                ThermalEvent::CooledOff => {
                    self.emit_audio(AudioEvent::Thermal {
                        moment: 2,
                        detail: u8::try_from(
                            self.thermal.body_degrees().clamp(0, 15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌊 COOLED OFF".to_string(),
                        crate::color::Color::Cyan,
                    );
                },
                ThermalEvent::TorpidWarning => {
                    self.emit_audio(AudioEvent::Thermal {
                        moment: 4,
                        detail: 0,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🥶 TORPID — FIND SUN".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Thermal,
                        format!(
                            "Torpid at {} degrees: stamina draining, digestion crawling; bask in open sun",
                            self.thermal.body_degrees()
                        ),
                    );
                },
                ThermalEvent::OverheatWarning => {
                    self.emit_audio(AudioEvent::Thermal {
                        moment: 5,
                        detail: 0,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🔥 OVERHEATING — FIND SHADE".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Thermal,
                        format!(
                            "Overheating at {} degrees: stamina draining; shade, canopy, or the river will cool you",
                            self.thermal.body_degrees()
                        ),
                    );
                },
                ThermalEvent::BaskingRun { streak } => {
                    self.emit_audio(AudioEvent::Thermal {
                        moment: 6,
                        detail: u8::try_from(
                            (streak / 10).min(15),
                        )
                        .unwrap_or(15),
                    });
                },
            }
        }
    }
}
