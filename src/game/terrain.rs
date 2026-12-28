//! Terrain Engine: the board finally has height.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 3,000 ticks
//! x 5 seeds): every subsystem added this week reads the floor —
//! scent diffuses over it, shadow falls on it, turf inks it — but
//! the floor itself is perfectly flat. Seed 1 died at tick 539
//! with a 230-tick food gap and grade D on a board where every
//! cell costs exactly the same to cross: sprint stamina drains
//! identically uphill, downhill, and on the flat, prey flee in
//! whatever direction is farthest with no high ground to run to,
//! and the snake has never once climbed, descended, or stood
//! anywhere. A year of modes on a billiard table.
//!
//! The Terrain Engine gives every run a real landscape:
//!
//! * **Seeded heightmap.** Three octaves of value noise hashed
//!   from the run seed (no RNG state consumed, so seeded runs
//!   stay seeded) shape levels 0..=9 across the board: valleys,
//!   slopes, ridges, and summits that are the same landscape in
//!   the terminal, on the web, in screenshots, and in replays.
//!   The spawn clearing is flattened so no run starts on a cliff.
//! * **Slope physics.** Every step the head takes is graded:
//!   climbing drains Momentum stamina per level gained (steep
//!   climbs warn), descending refunds stamina and builds a
//!   gravity streak. Eating at the bottom of a real descent
//!   pays a capped gravity bonus into the Pickup ledger —
//!   route-planning over the contour lines is now a skill the
//!   score can see.
//! * **Summits and valleys.** Standing on a true local peak
//!   (level 7+, higher than every neighbour) claims it once
//!   per run for points scaled by height; resting on a valley
//!   floor (level 1 or lower, a true local low) refuels
//!   stamina on a cooldown. High ground and low ground are
//!   places with opposite verbs.
//! * **Prey run uphill.** Hunt prey score escape cells by
//!   elevation as well as distance, room, and pooled scent:
//!   cornered prey bolt for the ridge, which is exactly where
//!   a gravity-fed chase wants them.
//! * **Visible.** The floor renders as a topographic heightmap
//!   in every frontend — block-ramp glyphs in level colours in
//!   the terminal, elevation washes with summit markers on the
//!   web and in screenshots — backtick toggles it, and the HUD
//!   segment reports the head's level, slope, and streak live.
//!
//! Pure integer/float arithmetic over a hashed seed: the same
//! seed always raises the same hills.

use serde::{Deserialize, Serialize};

use super::{Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Highest terrain level (levels run 0..=`MAX_LEVEL`).
pub const MAX_LEVEL: u8 = 9;
/// Minimum level that counts as a claimable summit.
pub const SUMMIT_MIN_LEVEL: u8 = 7;
/// Maximum level that counts as a resting valley floor.
pub const VALLEY_MAX_LEVEL: u8 = 1;
/// Descent (levels, one unbroken downhill streak) needed before
/// eating pays the gravity bonus.
pub const GRAVITY_MIN_DROP: u32 = 3;
/// Cap on the gravity bonus, in points.
pub const GRAVITY_BONUS_CAP: u32 = 40;
/// Stamina drained per level climbed in one step.
pub const CLIMB_STAMINA_PER_LEVEL: f32 = 1.4;
/// Stamina refunded per level descended in one step.
pub const DESCENT_STAMINA_PER_LEVEL: f32 = 0.9;
/// Stamina refuelled by resting on a valley floor.
pub const VALLEY_REST_STAMINA: f32 = 14.0;
/// Ticks between valley rests.
pub const VALLEY_REST_COOLDOWN: u32 = 300;
/// Slope (levels in one step) that counts as a steep climb.
pub const STEEP_CLIMB_SLOPE: i32 = 2;
/// Ticks between steep-climb warnings.
pub const STEEP_WARN_COOLDOWN: u32 = 120;

/// Something the terrain wants the frontend to announce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainEvent {
    /// A summit was claimed for the first time this run.
    Summit { level: u8, points: u32 },
    /// Food eaten at the bottom of a descent paid out.
    GravityBonus { drop: u32, points: u32 },
    /// The head rested on a valley floor and refuelled.
    ValleyRest { level: u8 },
    /// A steep climb is eating stamina.
    SteepClimb { slope: i32 },
}

/// The landscape of one run plus the snake's account with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TerrainEngine {
    /// Heightmap overlay visible (backtick toggles). Survives reset.
    pub view: bool,
    /// Seed the current heightmap was raised from.
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Flattened levels 0..=`MAX_LEVEL`, row-major. Saved and
    /// rewound with the run — the hills are gameplay state.
    pub levels: Vec<u8>,
    /// Level under the head as of the last tick.
    pub head_level: u8,
    /// Slope of the last step taken (levels, signed).
    pub last_slope: i32,
    /// Current unbroken descent, in levels dropped.
    pub descent_streak: u32,
    /// Best descent streak this run.
    pub best_descent: u32,
    /// Summits already claimed this run (each pays once).
    pub claimed_summits: Vec<Point>,
    // Run ledger.
    pub ticks: u64,
    pub climb_steps: u32,
    pub descent_steps: u32,
    pub flat_steps: u32,
    pub climbed: u32,
    pub descended: u32,
    pub summits: u32,
    pub summit_points: u32,
    pub valley_rests: u32,
    pub gravity_bonuses: u32,
    pub gravity_points: u32,
    pub steep_climbs: u32,
    pub highest_reached: u8,
    pub lowest_reached: u8,
    pub toggles: u32,
    prev_head: Option<Point>,
    valley_cooldown: u32,
    steep_cooldown: u32,
}

impl Default for TerrainEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            levels: Vec::new(),
            head_level: 0,
            last_slope: 0,
            descent_streak: 0,
            best_descent: 0,
            claimed_summits: Vec::new(),
            ticks: 0,
            climb_steps: 0,
            descent_steps: 0,
            flat_steps: 0,
            climbed: 0,
            descended: 0,
            summits: 0,
            summit_points: 0,
            valley_rests: 0,
            gravity_bonuses: 0,
            gravity_points: 0,
            steep_climbs: 0,
            highest_reached: 0,
            lowest_reached: MAX_LEVEL,
            toggles: 0,
            prev_head: None,
            valley_cooldown: 0,
            steep_cooldown: 0,
        }
    }
}

/// Hash one lattice point of one octave to 0.0..1.0. `SplitMix64`
/// finalizer over seed/coords/octave: deterministic everywhere,
/// no RNG stream consumed.
fn lattice(seed: u64, octave: u64, lat_x: i64, lat_y: i64) -> f64 {
    let mut z = seed
        ^ octave.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ lat_x.cast_unsigned().wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ lat_y.cast_unsigned().wrapping_mul(0x94D0_49BB_1331_11EB);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    // Top 53 bits to a unit float.
    #[expect(
        clippy::cast_precision_loss,
        reason = "53-bit value is exact in f64 by construction"
    )]
    let unit = (z >> 11) as f64 / (1u64 << 53) as f64;
    unit
}

/// Smoothstep-interpolated value noise at board coords for one
/// octave whose lattice cells are `cell` board cells across.
fn noise(
    seed: u64,
    octave: u64,
    cell: f64,
    pos_x: f64,
    pos_y: f64,
) -> f64 {
    let grid_x = pos_x / cell;
    let grid_y = pos_y / cell;
    let base_x = grid_x.floor();
    let base_y = grid_y.floor();
    let frac_x = grid_x - base_x;
    let frac_y = grid_y - base_y;
    let smooth_x = frac_x * frac_x * 2.0f64.mul_add(-frac_x, 3.0);
    let smooth_y = frac_y * frac_y * 2.0f64.mul_add(-frac_y, 3.0);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "board-scale coordinates, far inside i64 range"
    )]
    let (lattice_x, lattice_y) = (base_x as i64, base_y as i64);
    let corners = [
        lattice(seed, octave, lattice_x, lattice_y),
        lattice(seed, octave, lattice_x + 1, lattice_y),
        lattice(seed, octave, lattice_x, lattice_y + 1),
        lattice(seed, octave, lattice_x + 1, lattice_y + 1),
    ];
    let top = (corners[1] - corners[0]).mul_add(smooth_x, corners[0]);
    let bottom =
        (corners[3] - corners[2]).mul_add(smooth_x, corners[2]);
    (bottom - top).mul_add(smooth_y, top)
}

impl TerrainEngine {
    /// Modes where the floor is a shared arena (same set as the
    /// Hunt prey, Territory ink, and Scent field).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: raise the landscape for `seed` at board size,
    /// overlay preference kept, ledger cleared.
    pub fn reset(&mut self, seed: u64, width: u16, height: u16) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.generate(seed, width, height);
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    /// Raise the heightmap if the seed or board size changed
    /// (first tick, board resize, save from another size).
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.levels.len()
                == usize::from(width) * usize::from(height)
        {
            return;
        }
        self.generate(seed, width, height);
        self.prev_head = None;
        self.descent_streak = 0;
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one landscape: noise, shaping, summits, clearing"
    )]
    fn generate(&mut self, seed: u64, width: u16, height: u16) {
        self.seed = seed;
        self.width = width;
        self.height = height;
        let mut raw = Vec::with_capacity(
            usize::from(width) * usize::from(height),
        );
        for y in 0..height {
            for x in 0..width {
                let (fx, fy) = (f64::from(x), f64::from(y));
                // Three octaves: massif, ridge, detail.
                let mut v = 0.15f64.mul_add(
                    noise(seed, 2, 3.5, fx, fy),
                    0.30f64.mul_add(
                        noise(seed, 1, 7.0, fx, fy),
                        0.55 * noise(seed, 0, 14.0, fx, fy),
                    ),
                );
                // Gentle bowl: edges sit a little lower than the
                // middle, so summits are destinations, not walls.
                let cx = (fx - f64::from(width) / 2.0)
                    / (f64::from(width) / 2.0).max(1.0);
                let cy = (fy - f64::from(height) / 2.0)
                    / (f64::from(height) / 2.0).max(1.0);
                v = 0.06f64.mul_add(-cx.mul_add(cx, cy * cy).min(1.0), v);
                raw.push(v);
            }
        }
        self.levels = raw
            .iter()
            .map(|v| {
                // Fixed contrast around the noise mean, NOT
                // min-max normalisation: stretching every board
                // to the full range turned seed 42 into one
                // giant 8-9 plateau with valleys in one corner.
                // Summits and valley floors are carved/guaranteed
                // below; the middle of the land stays middle.
                let t = (v - 0.435).mul_add(2.05, 0.5).clamp(0.0, 1.0);
                let shaped = t.powf(1.1);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "shaped is clamped to 0..=1 before scaling"
                )]
                let level = (shaped.clamp(0.0, 1.0)
                    * f64::from(MAX_LEVEL))
                .round() as u8;
                level.min(MAX_LEVEL)
            })
            .collect();
        // Guarantee claimable summits: value noise loves
        // plateaus, and a plateau top is nobody's peak. Take
        // the highest separated high cells and carve each into
        // a strict local maximum.
        let mut candidates: Vec<(u8, u16, u16)> = Vec::new();
        for y in 1..height.saturating_sub(1) {
            for x in 1..width.saturating_sub(1) {
                let level = self.level_at(Point { x, y });
                if level >= SUMMIT_MIN_LEVEL - 1 {
                    candidates.push((level, x, y));
                }
            }
        }
        candidates.sort_by(|a, b| b.cmp(a));
        let mut carved: Vec<Point> = Vec::new();
        for (_, x, y) in candidates {
            if carved.len() >= 3 {
                break;
            }
            let point = Point { x, y };
            if carved.iter().any(|other: &Point| {
                i32::from(point.x.abs_diff(other.x))
                    + i32::from(point.y.abs_diff(other.y))
                    < 7
            }) {
                continue;
            }
            let neighbour_max = Self::neighbours(point)
                .map(|n| self.level_at(n))
                .max()
                .unwrap_or(0);
            let peak = (neighbour_max + 1)
                .clamp(SUMMIT_MIN_LEVEL, MAX_LEVEL);
            if let Some(idx) = self.index(point) {
                self.levels[idx] = peak;
            }
            // A capped peak needs its shoulders lowered instead.
            let shoulders: Vec<Point> =
                Self::neighbours(point).collect();
            for shoulder in shoulders {
                if self.level_at(shoulder) >= peak
                    && let Some(idx) = self.index(shoulder)
                {
                    self.levels[idx] = peak - 1;
                }
            }
            carved.push(point);
        }
        // Flatten the spawn clearing (board centre) so no run
        // starts pinned on a cliff face.
        let (cx, cy) = (i32::from(width) / 2, i32::from(height) / 2);
        let centre = self.level_at(Point {
            x: u16::try_from(cx).unwrap_or(0),
            y: u16::try_from(cy).unwrap_or(0),
        });
        for dy in -2..=2i32 {
            for dx in -3..=3i32 {
                let (x, y) = (cx + dx, cy + dy);
                if x <= 0
                    || y <= 0
                    || x >= i32::from(width) - 1
                    || y >= i32::from(height) - 1
                {
                    continue;
                }
                let idx = usize::try_from(y).unwrap_or(0)
                    * usize::from(width)
                    + usize::try_from(x).unwrap_or(0);
                if let Some(cell) = self.levels.get_mut(idx) {
                    // Blend toward the centre level by distance.
                    let dist = dx.abs().max(dy.abs());
                    let keep = i32::from(*cell);
                    let target = i32::from(centre);
                    let blended = match dist {
                        0..=1 => target,
                        2 => (keep + target * 2) / 3,
                        _ => (keep * 2 + target) / 3,
                    };
                    *cell = u8::try_from(blended.clamp(0, i32::from(MAX_LEVEL)))
                        .unwrap_or(centre);
                }
            }
        }
    }

    /// Whether a landscape has been raised yet (renderers skip
    /// the heightmap until the first reset/tick generates it).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.levels.is_empty()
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

    /// Terrain level at a cell, 0..=`MAX_LEVEL` (0 off-board or
    /// before generation).
    #[must_use]
    pub fn level_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.levels.get(idx).copied())
            .unwrap_or(0)
    }

    /// Signed slope of stepping from one cell to another.
    #[must_use]
    pub fn slope(&self, from: Point, to: Point) -> i32 {
        i32::from(self.level_at(to)) - i32::from(self.level_at(from))
    }

    fn neighbours(point: Point) -> impl Iterator<Item = Point> {
        let (x, y) = (i32::from(point.x), i32::from(point.y));
        [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .filter_map(move |(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 {
                    return None;
                }
                Some(Point {
                    x: u16::try_from(nx).ok()?,
                    y: u16::try_from(ny).ok()?,
                })
            })
    }

    /// A true summit: level 7+, strictly higher than every
    /// neighbour (plateau tops do not count — stand on the peak).
    #[must_use]
    pub fn is_summit(&self, point: Point) -> bool {
        let level = self.level_at(point);
        level >= SUMMIT_MIN_LEVEL
            && Self::neighbours(point)
                .all(|n| self.level_at(n) < level)
    }

    /// A valley floor: level 1 or lower and no neighbour lower.
    #[must_use]
    pub fn is_valley(&self, point: Point) -> bool {
        let level = self.level_at(point);
        level <= VALLEY_MAX_LEVEL
            && Self::neighbours(point)
                .all(|n| self.level_at(n) >= level)
    }

    /// Count of true summits on the current landscape.
    #[must_use]
    pub fn summit_count(&self) -> u32 {
        let mut count = 0;
        for y in 1..self.height.saturating_sub(1) {
            for x in 1..self.width.saturating_sub(1) {
                if self.is_summit(Point { x, y }) {
                    count += 1;
                }
            }
        }
        count
    }

    /// Highest and lowest levels present on the landscape.
    #[must_use]
    pub fn relief(&self) -> (u8, u8) {
        (
            self.levels.iter().copied().min().unwrap_or(0),
            self.levels.iter().copied().max().unwrap_or(0),
        )
    }

    /// Mean level across the board, for staging/reporting.
    #[must_use]
    pub fn mean_level(&self) -> f32 {
        if self.levels.is_empty() {
            return 0.0;
        }
        let total: f32 =
            self.levels.iter().map(|l| f32::from(*l)).sum();
        #[expect(
            clippy::cast_precision_loss,
            reason = "board cell counts are far below f32 exact range"
        )]
        let count = self.levels.len() as f32;
        total / count
    }

    /// Terminal block-ramp glyph for a level: the floor itself
    /// rises toward the viewer as the land does.
    #[must_use]
    pub const fn glyph(level: u8) -> char {
        match level {
            0 => '▁',
            1 => '▂',
            2 => '▃',
            3 => '▄',
            4 => '▅',
            5 => '▆',
            6 => '▇',
            _ => '█',
        }
    }

    /// Hypsometric tint for a level: valley green through
    /// foothill olive and rock brown to summit white.
    #[must_use]
    pub const fn color(level: u8) -> (u8, u8, u8) {
        match level {
            0 => (46, 110, 72),
            1 => (62, 128, 70),
            2 => (92, 140, 66),
            3 => (128, 146, 64),
            4 => (158, 142, 72),
            5 => (172, 128, 78),
            6 => (168, 112, 84),
            7 => (160, 128, 110),
            8 => (188, 172, 160),
            _ => (238, 240, 244),
        }
    }

    /// Points a summit of this level pays when claimed.
    #[must_use]
    pub const fn summit_points(level: u8) -> u32 {
        10 + level as u32 * 3
    }

    /// Gravity bonus for eating after dropping `drop` levels.
    #[must_use]
    pub const fn gravity_points(drop: u32) -> u32 {
        if drop < GRAVITY_MIN_DROP {
            0
        } else {
            let points = drop * 5;
            if points > GRAVITY_BONUS_CAP {
                GRAVITY_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Grade one head step and collect what the land does about
    /// it. `ate` = food/forage/prey reached this tick, which is
    /// what a gravity streak pays on. Stamina itself is applied
    /// by the caller from the returned slope (Momentum owns the
    /// pool); points and rests come back as events.
    pub fn on_head(&mut self, head: Point, ate: bool) -> Vec<TerrainEvent> {
        self.ticks = self.ticks.saturating_add(1);
        self.valley_cooldown = self.valley_cooldown.saturating_sub(1);
        self.steep_cooldown = self.steep_cooldown.saturating_sub(1);
        let level = self.level_at(head);
        self.head_level = level;
        // Only a step graded this tick may move stamina; a head
        // that did not move (grace, death, pause) has slope 0.
        self.last_slope = 0;
        self.highest_reached = self.highest_reached.max(level);
        self.lowest_reached = self.lowest_reached.min(level);
        let mut events = Vec::new();

        if let Some(prev) = self.prev_head {
            let dist = i32::from(head.x.abs_diff(prev.x))
                + i32::from(head.y.abs_diff(prev.y));
            if dist == 1 {
                let slope = self.slope(prev, head);
                self.last_slope = slope;
                match slope.cmp(&0) {
                    std::cmp::Ordering::Greater => {
                        #[expect(
                            clippy::cast_sign_loss,
                            reason = "slope is positive in this arm"
                        )]
                        let gained = slope as u32;
                        self.climb_steps =
                            self.climb_steps.saturating_add(1);
                        self.climbed = self.climbed.saturating_add(gained);
                        self.descent_streak = 0;
                        if slope >= STEEP_CLIMB_SLOPE {
                            self.steep_climbs =
                                self.steep_climbs.saturating_add(1);
                            if self.steep_cooldown == 0 {
                                self.steep_cooldown = STEEP_WARN_COOLDOWN;
                                events.push(TerrainEvent::SteepClimb {
                                    slope,
                                });
                            }
                        }
                    },
                    std::cmp::Ordering::Less => {
                        #[expect(
                            clippy::cast_sign_loss,
                            reason = "-slope is positive in this arm"
                        )]
                        let dropped = (-slope) as u32;
                        self.descent_steps =
                            self.descent_steps.saturating_add(1);
                        self.descended =
                            self.descended.saturating_add(dropped);
                        self.descent_streak =
                            self.descent_streak.saturating_add(dropped);
                        self.best_descent =
                            self.best_descent.max(self.descent_streak);
                    },
                    std::cmp::Ordering::Equal => {
                        self.flat_steps =
                            self.flat_steps.saturating_add(1);
                    },
                }
            } else if dist > 1 {
                // Wrap, portal, respawn: the streak does not
                // survive teleporting across the landscape.
                self.last_slope = 0;
                self.descent_streak = 0;
            }
        }
        self.prev_head = Some(head);

        if ate {
            let points = Self::gravity_points(self.descent_streak);
            if points > 0 {
                self.gravity_bonuses =
                    self.gravity_bonuses.saturating_add(1);
                self.gravity_points =
                    self.gravity_points.saturating_add(points);
                events.push(TerrainEvent::GravityBonus {
                    drop: self.descent_streak,
                    points,
                });
            }
            self.descent_streak = 0;
        }

        if self.is_summit(head) && !self.claimed_summits.contains(&head)
        {
            self.claimed_summits.push(head);
            let points = Self::summit_points(level);
            self.summits = self.summits.saturating_add(1);
            self.summit_points =
                self.summit_points.saturating_add(points);
            events.push(TerrainEvent::Summit { level, points });
        } else if self.is_valley(head) && self.valley_cooldown == 0 {
            self.valley_cooldown = VALLEY_REST_COOLDOWN;
            self.valley_rests = self.valley_rests.saturating_add(1);
            events.push(TerrainEvent::ValleyRest { level });
        }
        events
    }

    /// Run rank, mountaineering-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.summits >= 3 && self.gravity_bonuses >= 3 {
            "Alpinist"
        } else if self.summits >= 2 || self.best_descent >= 8 {
            "Mountaineer"
        } else if self.summits >= 1 || self.gravity_bonuses >= 1 {
            "Hillwalker"
        } else if self.climbed >= 20 {
            "Scrambler"
        } else if self.ticks > 0 {
            "Flatlander"
        } else {
            "Unsurveyed"
        }
    }

    /// HUD segment: where the head stands and what the slope is
    /// doing to it, live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let slope = match self.last_slope.cmp(&0) {
            std::cmp::Ordering::Greater => {
                format!(" ↗+{}", self.last_slope)
            },
            std::cmp::Ordering::Less => {
                format!(" ↘{}", self.last_slope)
            },
            std::cmp::Ordering::Equal => String::new(),
        };
        let streak = if self.descent_streak >= 2 {
            format!(" · drop {}", self.descent_streak)
        } else {
            String::new()
        };
        format!(
            "⛰ lvl {}{slope}{streak} · ⛰{} [`]",
            self.head_level, self.summits
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "⛰ Terrain: climbed {} lvl ({} steps) · descended {} lvl ({} steps, best drop {}) · {} summit(s) +{} pts · {} gravity bonus(es) +{} pts · {} valley rest(s) · {} steep climb(s) · stood lvl {}..{} — {}",
            self.climbed,
            self.climb_steps,
            self.descended,
            self.descent_steps,
            self.best_descent,
            self.summits,
            self.summit_points,
            self.gravity_bonuses,
            self.gravity_points,
            self.valley_rests,
            self.steep_climbs,
            self.lowest_reached,
            self.highest_reached,
            self.rank(),
        )]
    }
}

impl Game {
    /// Toggle the terrain heightmap (backtick), with audio +
    /// narration + chat confirmation like every other view verb.
    pub fn toggle_terrain_view(&mut self) -> bool {
        self.terrain.ensure(self.run_seed, self.width, self.height);
        let view = self.terrain.toggle_view();
        self.emit_audio(AudioEvent::Terrain {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Terrain,
            if view {
                let (lo, hi) = self.terrain.relief();
                format!(
                    "Terrain view on: levels {lo} to {hi}, {} summit(s); climbing costs stamina, descending refunds it",
                    self.terrain.summit_count()
                )
            } else {
                "Terrain view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Terrain: heightmap {} (backtick toggles; climb for summits, descend for gravity).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Terrain tick (see `terrain.rs`): grade the head's step,
    /// settle stamina against the slope, and pay summits,
    /// gravity bonuses, and valley rests.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: slope stamina, summit/gravity/valley/steep"
    )]
    pub fn update_terrain(&mut self, food_before: u32) {
        if self.state != GameState::Playing
            || !TerrainEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.terrain.ensure(self.run_seed, self.width, self.height);
        let head = self.snake.head();
        let ate = self.food_eaten_session > food_before;
        let events = self.terrain.on_head(head, ate);
        // Slope physics against the Momentum pool: climbing is
        // work, descending is recovery. Applied once per graded
        // step (on_head already filtered teleports via slope 0).
        let slope = self.terrain.last_slope;
        if slope > 0 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "slope is a tiny level difference"
            )]
            let drain = slope as f32 * CLIMB_STAMINA_PER_LEVEL;
            self.momentum.stamina =
                (self.momentum.stamina - drain).max(0.0);
        } else if slope < 0 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "slope is a tiny level difference"
            )]
            let refund = (-slope) as f32 * DESCENT_STAMINA_PER_LEVEL;
            if let Some(event) = self.momentum.refuel(refund) {
                self.handle_momentum_events(vec![event]);
            }
        }
        for event in events {
            match event {
                TerrainEvent::Summit { level, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Bonus, points);
                    self.emit_audio(AudioEvent::Terrain {
                        moment: 0,
                        detail: level,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛰ SUMMIT lvl {level} +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Terrain,
                        format!(
                            "Summit claimed at level {level}: +{points} points; the whole board is downhill from here"
                        ),
                    );
                },
                TerrainEvent::GravityBonus { drop, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Terrain {
                        moment: 1,
                        detail: u8::try_from(drop.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛰ GRAVITY ↓{drop} +{points}"),
                        crate::color::Color::Green,
                    );
                    if points >= 20 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Terrain,
                            format!(
                                "Gravity bonus: ate after dropping {drop} levels, +{points} points"
                            ),
                        );
                    }
                },
                TerrainEvent::ValleyRest { level } => {
                    if let Some(event) =
                        self.momentum.refuel(VALLEY_REST_STAMINA)
                    {
                        self.handle_momentum_events(vec![event]);
                    }
                    self.emit_audio(AudioEvent::Terrain {
                        moment: 2,
                        detail: level,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "⛰ VALLEY REST +stamina".to_string(),
                        crate::color::Color::Cyan,
                    );
                },
                TerrainEvent::SteepClimb { slope } => {
                    self.emit_audio(AudioEvent::Terrain {
                        moment: 4,
                        detail: u8::try_from(slope.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("⛰ STEEP ↗+{slope}"),
                        crate::color::Color::Red,
                    );
                },
            }
        }
    }
}
