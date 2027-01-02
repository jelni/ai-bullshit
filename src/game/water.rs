//! Water Engine: the valleys finally run wet.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 3,000
//! ticks x 5 seeds): the Terrain Engine gave the board height —
//! seed 2 climbed 336 levels and claimed all 3 summits — but
//! the landscape it raised is bone dry. Valley floors refuel
//! stamina like rest stops, Rain and Storm fronts pass over
//! the board and vanish, and no cell on any seed is wet: there
//! is nowhere to swim, drink, ride a current, or break a scent
//! trail, and prey flee uphill past empty riverbeds that do
//! not exist. A heightmap with no hydrology is a relief model.
//!
//! The Water Engine runs real drainage over that heightmap:
//!
//! * **Flow accumulation.** Every cell routes to its lowest
//!   neighbour (plateaus route by BFS distance to the nearest
//!   drop, so flats drain instead of ponding everywhere), and
//!   upstream area accumulates downhill: damp seeps, streams,
//!   and rivers emerge where the land gathers water, and true
//!   sinks in low ground fill as lakes. Same seed, same rivers
//!   in terminal, web, screenshots, and replays; no RNG stream
//!   is consumed. Stream heads on high ground are springs.
//! * **Currents.** Every wet cell knows which way it flows.
//!   Swimming with the current refunds Momentum stamina and
//!   builds a surge streak that pays a capped bonus when you
//!   eat at the end of the ride; fighting it drains stamina,
//!   and deep water taxes every stroke that is not downstream.
//!   Rivers are roads that only run one way.
//! * **Springs.** Reaching a spring claims it once per run for
//!   points scaled by its altitude and a drink of stamina —
//!   the high, wet counterpart of the summit claim.
//! * **Weather is water.** Rain and Storm fronts raise the
//!   flood level until low ground drowns shallow and streams
//!   deepen; long dry spells drop it and seeps dry up. Snow
//!   freezes the surface: no current, no swim tax, walk the
//!   ice. The front you attune to now moves the waterline.
//! * **Crossing breaks the trail.** Swimming washes the
//!   player's own scent out of the cell, so a river crossing
//!   is how you lose a nose — and hunt prey score deep water
//!   as ground to avoid and shallow edges as ground to graze.
//! * **Visible.** Water renders in every frontend — flow
//!   glyphs in depth blues in the terminal, depth washes with
//!   spring markers on the web and in screenshots — `L`
//!   toggles it, and the HUD segment reports depth, current,
//!   and surge streak live.
//!
//! Pure integer arithmetic over the terrain levels: the same
//! hills always gather the same rivers.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use super::{Game, GameState, ScoreSource, Sky, Weather};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Deepest water (depths run 0 dry..=`MAX_DEPTH` lake).
pub const MAX_DEPTH: u8 = 4;
/// Depth that counts as deep water: swim tax, prey avoidance.
pub const DEEP_DEPTH: u8 = 3;
/// With-current steps in real water needed before eating pays
/// the surge bonus.
pub const SURGE_MIN_STREAK: u32 = 3;
/// Cap on the surge bonus, in points.
pub const SURGE_BONUS_CAP: u32 = 36;
/// Stamina refunded per depth level swum with the current.
pub const WITH_CURRENT_REFUND: f32 = 0.9;
/// Stamina drained per depth level swum against the current.
pub const AGAINST_CURRENT_DRAIN: f32 = 1.2;
/// Stamina drained per deep-water step not taken downstream.
pub const DEEP_SWIM_DRAIN: f32 = 0.7;
/// Stamina refuelled by drinking at a spring.
pub const SPRING_STAMINA: f32 = 18.0;
/// Consecutive Rain/Storm ticks that raise the flood level.
pub const FLOOD_RAIN_TICKS: u32 = 240;
/// Consecutive dry ticks that drop the flood level.
pub const DROUGHT_TICKS: u32 = 480;
/// Ticks between splash announcements.
pub const SPLASH_COOLDOWN: u32 = 90;
/// Ticks between strong-current warnings.
pub const CURRENT_WARN_COOLDOWN: u32 = 120;

/// Something the water wants the frontend to announce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterEvent {
    /// A spring was claimed for the first time this run.
    Spring { level: u8, points: u32 },
    /// Food eaten at the end of a current ride paid out.
    SurgeBonus { streak: u32, points: u32 },
    /// The head entered real water from the bank.
    Splash { depth: u8 },
    /// The head is fighting a deep current.
    StrongCurrent { depth: u8 },
    /// The flood level rose or fell (new level, -1..=2).
    Flood { level: i32 },
    /// Snow froze the surface.
    Freeze,
    /// The ice went out.
    Thaw,
}

/// The drainage of one run plus the snake's account with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WaterEngine {
    /// Water overlay visible (`L` toggles). Survives reset.
    pub view: bool,
    /// Seed the current drainage was routed from.
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Base depth 0..=`MAX_DEPTH` per cell, row-major, before
    /// flood adjustment. Saved and rewound with the run.
    pub depth: Vec<u8>,
    /// Downhill flow per cell: 0 none (sink/dry routing still
    /// records the land's drainage), 1 up, 2 right, 3 down,
    /// 4 left.
    pub flow: Vec<i8>,
    /// Terrain level per cell at routing time, so flood spread
    /// knows which dry ground drowns first.
    pub ground: Vec<u8>,
    /// Spring cells (stream heads on high ground).
    pub springs: Vec<Point>,
    /// Springs already claimed this run (each pays once).
    pub claimed_springs: Vec<Point>,
    /// Flood level: -1 drought, 0 normal, 1..=2 flood.
    pub flood: i32,
    /// Surface frozen by Snow weather this tick.
    pub frozen: bool,
    /// Effective depth under the head as of the last tick.
    pub head_depth: u8,
    /// Current of the last step: +depth with it, -depth
    /// against it, 0 across/dry/frozen/still.
    pub last_current: i32,
    /// Whether the head actually stepped this tick (stamina
    /// and scent washing settle per step, not per tick spent
    /// standing in the river).
    pub stepped: bool,
    /// Current unbroken downstream ride, in steps.
    pub surge_streak: u32,
    /// Best surge streak this run.
    pub best_surge: u32,
    // Run ledger.
    pub ticks: u64,
    pub wet_steps: u32,
    pub swim_steps: u32,
    pub with_steps: u32,
    pub against_steps: u32,
    pub springs_claimed: u32,
    pub spring_points: u32,
    pub surge_bonuses: u32,
    pub surge_points: u32,
    pub splashes: u32,
    pub strong_currents: u32,
    pub floods: u32,
    pub droughts: u32,
    pub frozen_ticks: u32,
    pub scent_washes: u32,
    pub deepest_reached: u8,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_depth: u8,
    splash_cooldown: u32,
    current_cooldown: u32,
    rain_streak: u32,
    dry_streak: u32,
}

impl Default for WaterEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            depth: Vec::new(),
            flow: Vec::new(),
            ground: Vec::new(),
            springs: Vec::new(),
            claimed_springs: Vec::new(),
            flood: 0,
            frozen: false,
            head_depth: 0,
            last_current: 0,
            stepped: false,
            surge_streak: 0,
            best_surge: 0,
            ticks: 0,
            wet_steps: 0,
            swim_steps: 0,
            with_steps: 0,
            against_steps: 0,
            springs_claimed: 0,
            spring_points: 0,
            surge_bonuses: 0,
            surge_points: 0,
            splashes: 0,
            strong_currents: 0,
            floods: 0,
            droughts: 0,
            frozen_ticks: 0,
            scent_washes: 0,
            deepest_reached: 0,
            toggles: 0,
            prev_head: None,
            prev_depth: 0,
            splash_cooldown: 0,
            current_cooldown: 0,
            rain_streak: 0,
            dry_streak: 0,
        }
    }
}

/// Flow code for a step direction (see `WaterEngine::flow`).
const fn flow_code(dx: i32, dy: i32) -> i8 {
    match (dx, dy) {
        (0, -1) => 1,
        (1, 0) => 2,
        (0, 1) => 3,
        (-1, 0) => 4,
        _ => 0,
    }
}

/// Direction a flow code points, if it points anywhere.
const fn code_direction(code: i8) -> Option<Direction> {
    match code {
        1 => Some(Direction::Up),
        2 => Some(Direction::Right),
        3 => Some(Direction::Down),
        4 => Some(Direction::Left),
        _ => None,
    }
}

impl WaterEngine {
    /// Modes where the floor is a shared arena (same set as
    /// Terrain, Hunt prey, Territory ink, and the Scent field).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: route the drainage for `seed` over the
    /// terrain `levels`, overlay preference kept, ledger
    /// cleared.
    pub fn reset(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
    ) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.generate(seed, width, height, levels);
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    /// Route the drainage if the seed or board size changed
    /// (first tick, board resize, save from another size).
    pub fn ensure(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
    ) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.depth.len()
                == usize::from(width) * usize::from(height)
        {
            return;
        }
        self.generate(seed, width, height, levels);
        self.prev_head = None;
        self.surge_streak = 0;
    }

    /// Route every cell downhill and accumulate upstream area
    /// into depth. Flat-aware: a plateau cell routes toward
    /// the nearest cell that actually drops (BFS distance over
    /// equal levels), so the (level, distance) key strictly
    /// decreases along every flow path and accumulation is a
    /// single sorted pass. True sinks — local minima no flat
    /// route escapes — are where lakes fill.
    #[expect(
        clippy::too_many_lines,
        reason = "one routing: drop distance, flow, accumulation, springs"
    )]
    fn generate(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
    ) {
        self.seed = seed;
        self.width = width;
        self.height = height;
        let (w, h) = (usize::from(width), usize::from(height));
        let area = w * h;
        self.ground = (0..area)
            .map(|idx| levels.get(idx).copied().unwrap_or(0))
            .collect();
        let neighbours = |idx: usize| -> Vec<usize> {
            let (x, y) = (idx % w.max(1), idx / w.max(1));
            let mut out = Vec::with_capacity(4);
            if y > 0 {
                out.push(idx - w);
            }
            if x + 1 < w {
                out.push(idx + 1);
            }
            if y + 1 < h {
                out.push(idx + w);
            }
            if x > 0 {
                out.push(idx - 1);
            }
            out
        };
        // Distance over equal ground to a cell that drops.
        let mut drop_dist = vec![u32::MAX; area];
        let mut queue = VecDeque::new();
        for idx in 0..area {
            if neighbours(idx)
                .iter()
                .any(|&n| self.ground[n] < self.ground[idx])
            {
                drop_dist[idx] = 0;
                queue.push_back(idx);
            }
        }
        while let Some(idx) = queue.pop_front() {
            for next in neighbours(idx) {
                if self.ground[next] == self.ground[idx]
                    && drop_dist[next] == u32::MAX
                {
                    drop_dist[next] = drop_dist[idx] + 1;
                    queue.push_back(next);
                }
            }
        }
        // Steepest descent on the (level, drop distance) key.
        self.flow = vec![0; area];
        let mut downstream: Vec<Option<usize>> = vec![None; area];
        for idx in 0..area {
            let (x, y) = (idx % w.max(1), idx / w.max(1));
            let own = (self.ground[idx], drop_dist[idx]);
            let mut best: Option<usize> = None;
            for next in neighbours(idx) {
                let key = (self.ground[next], drop_dist[next]);
                if key < own
                    && best.is_none_or(|b| {
                        key < (self.ground[b], drop_dist[b])
                    })
                {
                    best = Some(next);
                }
            }
            if let Some(next) = best {
                downstream[idx] = Some(next);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_possible_wrap,
                    reason = "neighbour offsets are -1, 0, or 1"
                )]
                let (dx, dy) = (
                    (next % w.max(1)) as i32 - x as i32,
                    (next / w.max(1)) as i32 - y as i32,
                );
                self.flow[idx] = flow_code(dx, dy);
            }
        }
        // Accumulate upstream area, highest ground first; the
        // key order guarantees downstream is processed later.
        let mut order: Vec<usize> = (0..area).collect();
        order.sort_by_key(|&idx| {
            (
                std::cmp::Reverse(self.ground[idx]),
                std::cmp::Reverse(drop_dist[idx]),
            )
        });
        let mut acc = vec![1u32; area];
        for &idx in &order {
            if let Some(next) = downstream[idx] {
                acc[next] = acc[next].saturating_add(acc[idx]);
            }
        }
        // Depth from gathered area, thresholds scaled to the
        // board so a 40x20 arena and a pocket board both get
        // seeps, streams, and a river worth riding.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board areas are far inside u32 range"
        )]
        let area_u32 = area as u32;
        let damp = (area_u32 / 64).max(4);
        let stream = (area_u32 / 32).max(8);
        let river = (area_u32 / 13).max(16);
        let lake_acc = (area_u32 / 40).max(10);
        self.depth = (0..area)
            .map(|idx| {
                let gathered = acc[idx];
                if downstream[idx].is_none()
                    && self.ground[idx] <= 2
                    && gathered >= lake_acc
                {
                    MAX_DEPTH
                } else if gathered >= river {
                    3
                } else if gathered >= stream {
                    2
                } else if gathered >= damp {
                    1
                } else {
                    // Lowest ground seeps at half the gathering.
                    u8::from(
                        self.ground[idx] == 0
                            && gathered * 2 >= damp,
                    )
                }
            })
            .collect();
        // Guarantee real water on any board big enough to hold
        // it: a freak flat landscape still gets its lake at
        // the hardest-gathering sink.
        if area >= 25
            && !self.depth.iter().any(|&d| d >= 2)
            && let Some(&sink) = order
                .iter()
                .filter(|&&idx| downstream[idx].is_none())
                .max_by_key(|&&idx| acc[idx])
        {
            self.depth[sink] = 2;
        }
        // Springs: wet stream heads on high ground — no wet
        // cell flows into them, so the water starts here.
        self.springs = (0..area)
            .filter(|&idx| {
                let (x, y) = (idx % w.max(1), idx / w.max(1));
                self.depth[idx] >= 1
                    && self.ground[idx] >= 3
                    && x > 0
                    && y > 0
                    && x + 1 < w
                    && y + 1 < h
                    && !neighbours(idx).iter().any(|&n| {
                        self.depth[n] >= 1
                            && downstream[n] == Some(idx)
                    })
            })
            .map(|idx| Point {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "board coordinates fit u16 by construction"
                )]
                x: (idx % w.max(1)) as u16,
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "board coordinates fit u16 by construction"
                )]
                y: (idx / w.max(1)) as u16,
            })
            .collect();
    }

    /// Whether drainage has been routed yet (renderers skip
    /// the water until the first reset/tick routes it).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.depth.is_empty()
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

    /// Base depth at a cell before flood adjustment.
    #[must_use]
    pub fn base_depth_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.depth.get(idx).copied())
            .unwrap_or(0)
    }

    /// Effective depth at a cell: flood deepens wet cells and
    /// drowns low dry ground shallow; drought dries seeps and
    /// shallows rivers. Frozen water keeps its depth — the
    /// ice is walkable, not absent.
    #[must_use]
    pub fn depth_at(&self, point: Point) -> u8 {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        let base = i32::from(self.depth.get(idx).copied().unwrap_or(0));
        if base > 0 {
            #[expect(
                clippy::cast_sign_loss,
                clippy::cast_possible_truncation,
                reason = "clamped to 0..=MAX_DEPTH before the cast"
            )]
            let depth =
                (base + self.flood).clamp(0, i32::from(MAX_DEPTH))
                    as u8;
            depth
        } else if self.flood >= 1 {
            let ground =
                i32::from(self.ground.get(idx).copied().unwrap_or(0));
            if ground < self.flood {
                #[expect(
                    clippy::cast_sign_loss,
                    clippy::cast_possible_truncation,
                    reason = "flood is 1..=2 in this arm"
                )]
                let depth = self.flood as u8;
                depth.min(2)
            } else {
                0
            }
        } else {
            0
        }
    }

    /// Which way the water at a cell flows, if it is wet and
    /// not a still sink.
    #[must_use]
    pub fn flow_at(&self, point: Point) -> Option<Direction> {
        if self.base_depth_at(point) == 0 {
            return None;
        }
        self.index(point)
            .and_then(|idx| self.flow.get(idx).copied())
            .and_then(code_direction)
    }

    /// Whether a cell is a spring (stream head on high ground).
    #[must_use]
    pub fn is_spring(&self, point: Point) -> bool {
        self.springs.contains(&point)
    }

    /// Wet cells at the current flood level.
    #[must_use]
    pub fn wet_cells(&self) -> u32 {
        let mut count = 0u32;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.depth_at(Point { x, y }) > 0 {
                    count = count.saturating_add(1);
                }
            }
        }
        count
    }

    /// Share of the board under water, percent.
    #[must_use]
    pub fn coverage_percent(&self) -> u32 {
        let area =
            u32::from(self.width) * u32::from(self.height);
        if area == 0 {
            return 0;
        }
        self.wet_cells() * 100 / area
    }

    /// Deepest effective water on the board.
    #[must_use]
    pub fn deepest(&self) -> u8 {
        let mut best = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                best = best.max(self.depth_at(Point { x, y }));
            }
        }
        best
    }

    /// Terminal glyph for water of a depth flowing a way:
    /// arrows on moving water, waves on still shallows, a
    /// solid block on the lake.
    #[must_use]
    pub const fn glyph(
        depth: u8,
        flow: Option<Direction>,
    ) -> char {
        match (depth, flow) {
            (0, _) => ' ',
            (1, _) => '~',
            (2, Some(Direction::Up)) => '↑',
            (2, Some(Direction::Right)) => '→',
            (2, Some(Direction::Down)) => '↓',
            (2, Some(Direction::Left)) => '←',
            (2, None) => '≈',
            (3, Some(Direction::Up)) => '⇑',
            (3, Some(Direction::Right)) => '⇒',
            (3, Some(Direction::Down)) => '⇓',
            (3, Some(Direction::Left)) => '⇐',
            (3, None) => '≋',
            _ => '█',
        }
    }

    /// Depth blue: pale seep through stream and river to the
    /// dark lake.
    #[must_use]
    pub const fn color(depth: u8) -> (u8, u8, u8) {
        match depth {
            0 => (0, 0, 0),
            1 => (90, 160, 200),
            2 => (50, 130, 210),
            3 => (30, 95, 200),
            _ => (18, 60, 160),
        }
    }

    /// Points a spring at this altitude pays when claimed.
    #[must_use]
    pub const fn spring_points(level: u8) -> u32 {
        8 + level as u32 * 3
    }

    /// Surge bonus for eating after riding `streak` steps.
    #[must_use]
    pub const fn surge_points(streak: u32) -> u32 {
        if streak < SURGE_MIN_STREAK {
            0
        } else {
            let points = streak * 4;
            if points > SURGE_BONUS_CAP {
                SURGE_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Grade one head step against the water and collect what
    /// it does about it. `ate` = food/forage/prey reached this
    /// tick, which is what a surge streak pays on; `weather`
    /// drives flood, drought, and freeze. Stamina itself is
    /// applied by the caller from `last_current`/`head_depth`
    /// (Momentum owns the pool); points come back as events.
    pub fn on_head(
        &mut self,
        head: Point,
        ate: bool,
        weather: Weather,
    ) -> Vec<WaterEvent> {
        self.on_head_sky(head, ate, Sky::from_weather(weather))
    }

    /// [`Self::on_head`] under an explicit sky — the game
    /// layer passes `Game::land_sky()`, so season fronts
    /// flood, dry, and freeze the water in normal play.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: weather, current, surge, spring, splash"
    )]
    pub fn on_head_sky(
        &mut self,
        head: Point,
        ate: bool,
        sky: Sky,
    ) -> Vec<WaterEvent> {
        self.ticks = self.ticks.saturating_add(1);
        self.splash_cooldown =
            self.splash_cooldown.saturating_sub(1);
        self.current_cooldown =
            self.current_cooldown.saturating_sub(1);
        let mut events = Vec::new();

        // The sky is water: wet fronts move the waterline
        // up, dry spells (twice as fast under heat) move it
        // down, damp skies (bloom, fog, snow) hold it, and
        // a freezing sky skins it with ice. One flood step
        // per long front at most (240 of its 240..=420
        // ticks); intensity shows in growth, not spam.
        if sky.wet >= 2 {
            self.rain_streak =
                self.rain_streak.saturating_add(1);
            self.dry_streak = 0;
            if self.rain_streak >= FLOOD_RAIN_TICKS
                && self.flood < 2
            {
                self.rain_streak = 0;
                self.flood += 1;
                self.floods = self.floods.saturating_add(1);
                events.push(WaterEvent::Flood {
                    level: self.flood,
                });
            }
        } else if sky.wet == 1 {
            // Damp: neither flood nor drought advances.
            self.rain_streak = 0;
            self.dry_streak = 0;
        } else {
            self.dry_streak = self.dry_streak.saturating_add(
                if sky.heat >= 2 { 2 } else { 1 },
            );
            self.rain_streak = 0;
            if self.dry_streak >= DROUGHT_TICKS
                && self.flood > -1
            {
                self.dry_streak = 0;
                self.flood -= 1;
                self.droughts =
                    self.droughts.saturating_add(1);
                events.push(WaterEvent::Flood {
                    level: self.flood,
                });
            }
        }
        let frozen_now = sky.freeze;
        if frozen_now != self.frozen && self.is_generated() {
            events.push(if frozen_now {
                WaterEvent::Freeze
            } else {
                WaterEvent::Thaw
            });
        }
        self.frozen = frozen_now;
        if self.frozen {
            self.frozen_ticks =
                self.frozen_ticks.saturating_add(1);
        }

        let depth = self.depth_at(head);
        self.head_depth = depth;
        self.deepest_reached = self.deepest_reached.max(depth);
        // Only a step taken this tick may move stamina; a head
        // that did not move (grace, death, pause) has no
        // current, and neither does ice.
        self.last_current = 0;
        self.stepped = false;
        if let Some(prev) = self.prev_head {
            let dx = i32::from(head.x) - i32::from(prev.x);
            let dy = i32::from(head.y) - i32::from(prev.y);
            if dx.abs() + dy.abs() == 1 {
                self.stepped = true;
                if depth > 0 {
                    self.wet_steps =
                        self.wet_steps.saturating_add(1);
                }
                if depth >= 2 {
                    self.swim_steps =
                        self.swim_steps.saturating_add(1);
                }
                let step = match (dx, dy) {
                    (0, -1) => Some(Direction::Up),
                    (1, 0) => Some(Direction::Right),
                    (0, 1) => Some(Direction::Down),
                    (-1, 0) => Some(Direction::Left),
                    _ => None,
                };
                // The current you feel is the water you left
                // and the water you entered, whichever runs
                // deeper.
                let leaving = self.flow_at(prev);
                let entering = self.flow_at(head);
                let flow = if self.depth_at(prev) >= depth {
                    leaving.or(entering)
                } else {
                    entering.or(leaving)
                };
                let strength = i32::from(depth.max(
                    self.depth_at(prev),
                ));
                if !self.frozen
                    && strength >= 2
                    && step.is_some()
                    && flow == step
                {
                    self.last_current = strength;
                    self.with_steps =
                        self.with_steps.saturating_add(1);
                    self.surge_streak =
                        self.surge_streak.saturating_add(1);
                    self.best_surge =
                        self.best_surge.max(self.surge_streak);
                } else if !self.frozen
                    && strength >= 2
                    && step.is_some()
                    && flow.is_some_and(|f| {
                        step.is_some_and(|s| f.is_opposite(s))
                    })
                {
                    self.last_current = -strength;
                    self.against_steps =
                        self.against_steps.saturating_add(1);
                    self.surge_streak = 0;
                    if strength >= i32::from(DEEP_DEPTH)
                        && self.current_cooldown == 0
                    {
                        self.current_cooldown =
                            CURRENT_WARN_COOLDOWN;
                        self.strong_currents = self
                            .strong_currents
                            .saturating_add(1);
                        #[expect(
                            clippy::cast_sign_loss,
                            clippy::cast_possible_truncation,
                            reason = "strength is a depth, 3..=4 here"
                        )]
                        events.push(WaterEvent::StrongCurrent {
                            depth: strength as u8,
                        });
                    }
                } else if depth == 0 {
                    // Back on the bank: the ride is over.
                    self.surge_streak = 0;
                }
                if depth >= 2
                    && self.prev_depth < 2
                    && !self.frozen
                    && self.splash_cooldown == 0
                {
                    self.splash_cooldown = SPLASH_COOLDOWN;
                    self.splashes =
                        self.splashes.saturating_add(1);
                    events.push(WaterEvent::Splash { depth });
                }
            } else if dx.abs() + dy.abs() > 1 {
                // Wrap, portal, respawn: no ride survives it.
                self.surge_streak = 0;
            }
        }
        self.prev_head = Some(head);
        self.prev_depth = depth;

        if ate {
            let points = Self::surge_points(self.surge_streak);
            if points > 0 {
                self.surge_bonuses =
                    self.surge_bonuses.saturating_add(1);
                self.surge_points =
                    self.surge_points.saturating_add(points);
                events.push(WaterEvent::SurgeBonus {
                    streak: self.surge_streak,
                    points,
                });
            }
            self.surge_streak = 0;
        }

        if self.is_spring(head)
            && !self.claimed_springs.contains(&head)
        {
            self.claimed_springs.push(head);
            let level = self
                .index(head)
                .and_then(|idx| self.ground.get(idx).copied())
                .unwrap_or(0);
            let points = Self::spring_points(level);
            self.springs_claimed =
                self.springs_claimed.saturating_add(1);
            self.spring_points =
                self.spring_points.saturating_add(points);
            events.push(WaterEvent::Spring { level, points });
        }
        events
    }

    /// Run rank, river-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.springs_claimed >= 3 && self.surge_bonuses >= 3 {
            "Riverkeeper"
        } else if self.best_surge >= 8
            || self.springs_claimed >= 2
        {
            "Current Rider"
        } else if self.springs_claimed >= 1
            || self.surge_bonuses >= 1
        {
            "Wader"
        } else if self.swim_steps >= 20 {
            "Paddler"
        } else if self.ticks > 0 {
            "Dry Boots"
        } else {
            "Unrouted"
        }
    }

    /// HUD segment: how wet the head is and what the current
    /// is doing to it, live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let state = if self.frozen && self.head_depth > 0 {
            format!("ice {}", self.head_depth)
        } else if self.head_depth == 0 {
            "dry".to_string()
        } else {
            let current = match self.last_current.cmp(&0) {
                std::cmp::Ordering::Greater => {
                    format!(" ⇓+{}", self.last_current)
                },
                std::cmp::Ordering::Less => {
                    format!(" ⇑{}", self.last_current)
                },
                std::cmp::Ordering::Equal => String::new(),
            };
            format!("depth {}{current}", self.head_depth)
        };
        let surge = if self.surge_streak >= 2 {
            format!(" · surge {}", self.surge_streak)
        } else {
            String::new()
        };
        let flood = match self.flood {
            1 => " · flood",
            2 => " · FLOOD",
            -1 => " · drought",
            _ => "",
        };
        format!(
            "🌊 {state}{surge}{flood} · 💧{} [L]",
            self.springs_claimed
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🌊 Water: {} wet steps ({} swum, {} with current, {} against, best surge {}) · {} spring(s) +{} pts · {} surge bonus(es) +{} pts · {} splash(es) · {} strong current(s) · {} flood(s)/{} drought(s) · {} frozen ticks · {} scent wash(es) · deepest {} · board {}% wet — {}",
            self.wet_steps,
            self.swim_steps,
            self.with_steps,
            self.against_steps,
            self.best_surge,
            self.springs_claimed,
            self.spring_points,
            self.surge_bonuses,
            self.surge_points,
            self.splashes,
            self.strong_currents,
            self.floods,
            self.droughts,
            self.frozen_ticks,
            self.scent_washes,
            self.deepest_reached,
            self.coverage_percent(),
            self.rank(),
        )]
    }
}

impl Game {
    /// Toggle the water overlay (`L`), with audio + narration
    /// + chat confirmation like every other view verb.
    pub fn toggle_water_view(&mut self) -> bool {
        self.terrain.ensure(self.run_seed, self.width, self.height);
        self.water.ensure(
            self.run_seed,
            self.width,
            self.height,
            &self.terrain.levels,
        );
        let view = self.water.toggle_view();
        self.emit_audio(AudioEvent::Water {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Water,
            if view {
                format!(
                    "Water view on: {} percent of the board is wet, {} spring(s); ride currents downstream, springs pay and refill stamina",
                    self.water.coverage_percent(),
                    self.water.springs.len()
                )
            } else {
                "Water view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Water: rivers {} (L toggles; ride the current, drink at springs).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Water tick (see `water.rs`): grade the head's step
    /// against the current, settle stamina with Momentum,
    /// wash the scent trail out of swum cells, and pay
    /// springs and surge bonuses.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: current stamina, wash, spring/surge/flood"
    )]
    pub fn update_water(&mut self, food_before: u32) {
        if self.state != GameState::Playing
            || !WaterEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.terrain.ensure(self.run_seed, self.width, self.height);
        self.water.ensure(
            self.run_seed,
            self.width,
            self.height,
            &self.terrain.levels,
        );
        let head = self.snake.head();
        let ate = self.food_eaten_session > food_before;
        // The sky the land feels: season fronts in normal
        // play, mode weather where a mode sets its own.
        let sky = self.land_sky();
        let events = self.water.on_head_sky(head, ate, sky);
        // Current physics against the Momentum pool: the river
        // carries you or fights you, and deep water taxes any
        // stroke that is not downstream. Ice does neither.
        let current = self.water.last_current;
        if current > 0 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "current is a tiny depth value"
            )]
            let refund = current as f32 * WITH_CURRENT_REFUND;
            if let Some(event) = self.momentum.refuel(refund) {
                self.handle_momentum_events(vec![event]);
            }
        } else if current < 0 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "current is a tiny depth value"
            )]
            let drain = (-current) as f32 * AGAINST_CURRENT_DRAIN;
            self.momentum.stamina =
                (self.momentum.stamina - drain).max(0.0);
        }
        if self.water.stepped
            && self.water.head_depth >= DEEP_DEPTH
            && !self.water.frozen
            && current <= 0
        {
            self.momentum.stamina =
                (self.momentum.stamina - DEEP_SWIM_DRAIN).max(0.0);
        }
        // Crossing water breaks the trail: swimming washes
        // your own scent out of the cell you swam through.
        if self.water.stepped
            && self.water.head_depth >= 2
            && !self.water.frozen
        {
            self.scent.wash(
                head,
                crate::game::ScentChannel::Own,
            );
            self.water.scent_washes =
                self.water.scent_washes.saturating_add(1);
        }
        for event in events {
            match event {
                WaterEvent::Spring { level, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Bonus, points);
                    if let Some(momentum_event) =
                        self.momentum.refuel(SPRING_STAMINA)
                    {
                        self.handle_momentum_events(vec![
                            momentum_event,
                        ]);
                    }
                    self.emit_audio(AudioEvent::Water {
                        moment: 0,
                        detail: level,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("💧 SPRING lvl {level} +{points}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Water,
                        format!(
                            "Spring claimed at level {level}: +{points} points and a drink of stamina; the river starts here"
                        ),
                    );
                },
                WaterEvent::SurgeBonus { streak, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Water {
                        moment: 1,
                        detail: u8::try_from(streak.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌊 SURGE {streak} +{points}"),
                        crate::color::Color::Cyan,
                    );
                    if points >= 20 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Water,
                            format!(
                                "Surge bonus: ate after riding the current {streak} steps, +{points} points"
                            ),
                        );
                    }
                },
                WaterEvent::Splash { depth } => {
                    self.emit_audio(AudioEvent::Water {
                        moment: 2,
                        detail: depth,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌊 SPLASH depth {depth}"),
                        crate::color::Color::Cyan,
                    );
                },
                WaterEvent::StrongCurrent { depth } => {
                    self.emit_audio(AudioEvent::Water {
                        moment: 4,
                        detail: depth,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌊 STRONG CURRENT depth {depth}"),
                        crate::color::Color::Red,
                    );
                },
                WaterEvent::Flood { level } => {
                    self.emit_audio(AudioEvent::Water {
                        moment: 5,
                        detail: u8::try_from(level + 1)
                            .unwrap_or(0),
                    });
                    let label = match level {
                        2 => "🌊 FLOOD: low ground drowns",
                        1 => "🌊 waters rising",
                        0 => "🌊 waters settle",
                        _ => "🌊 drought: seeps dry up",
                    };
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        label.to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Water,
                        label.to_string(),
                    );
                },
                WaterEvent::Freeze | WaterEvent::Thaw => {
                    let frozen = event == WaterEvent::Freeze;
                    self.emit_audio(AudioEvent::Water {
                        moment: 6,
                        detail: u8::from(frozen),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        if frozen {
                            "❄ THE WATER FREEZES".to_string()
                        } else {
                            "🌊 THE ICE GOES OUT".to_string()
                        },
                        crate::color::Color::Cyan,
                    );
                },
            }
        }
    }
}
