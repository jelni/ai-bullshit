//! Flora Engine: the meadow finally grows something.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 3,000
//! ticks x 5 seeds, deaths at 237/678/542/80/221 ticks, all
//! grade D): Terrain raised the board, Water ran rivers down
//! it, and Scent made it smell — but the land itself is
//! barren. A Meadow biome with zero vegetation: forage
//! sprouts from nowhere, prey have no cover to flee into,
//! the snake has no concealment or ambush play, rain grows
//! nothing, and shade and scent ignore plant life entirely.
//! A landscape with hydrology and no flora is a relief model
//! with plumbing.
//!
//! The Flora Engine grows a living vegetation field over the
//! terrain and water that already exist:
//!
//! * **Seeded niches.** Density 0..=9 per cell from hashed
//!   value noise, terrain elevation, and moisture (water
//!   depth here and nearby, low ground staying damp). Plant
//!   kind follows the niche: reeds at the water's edge and
//!   in the shallows, canopy in wet lowlands, brush where
//!   growth runs thick, grass on the open ground, pine scrub
//!   up high. The spawn clearing is flattened. Same seed,
//!   same meadow in terminal, web, screenshots, and replays;
//!   no RNG stream is consumed.
//! * **It lives.** Rain and Storm fronts grow and spread the
//!   field, clear weather grows it slowly where the ground
//!   is damp, Snow holds it dormant, and heat, wildfire, and
//!   sandstorm wither it back. Snake, prey, and rivals
//!   trample dense growth flat, leaving a visible trail
//!   behind them that springs back over time. A snake
//!   pushing through mature flora picks up seeds and plants
//!   new growth along its path where the ground is damp
//!   enough to take it — the snake is the meadow's gardener,
//!   whether it means to be or not.
//! * **Cover is a verb.** A head in dense flora is concealed:
//!   prey sense it as if it were cells farther away, a
//!   concealed streak builds, and eating or catching prey at
//!   the end of a hidden approach pays a capped ambush bonus.
//!   Sprinting through dense flora rustles: concealment
//!   breaks and nearby prey bolt. Slow and hidden, or fast
//!   and heard — pick one. Dense growth also masks the
//!   snake's own scent trail, taxes sprint stamina a little,
//!   and prey fleeing a predator now score cover cells as
//!   ground worth running to. Forage sprouts favour flora,
//!   so the patches finally grow where plants already are.
//! * **Visible.** Flora renders in every frontend — kind
//!   glyphs in density greens in the terminal, green washes
//!   with canopy markers on the web and in screenshots —
//!   `;` toggles it, and the HUD segment reports cover and
//!   concealment live.
//!
//! Pure integer/hash arithmetic over the seed, terrain
//! levels, and water depths: the same hills and rivers
//! always grow the same meadow.

use serde::{Deserialize, Serialize};

use super::{Game, GameState, ScoreSource, Sky, Weather};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Densest flora (densities run 0 bare..=`MAX_DENSITY` jungle).
pub const MAX_DENSITY: u8 = 9;
/// Effective density that counts as cover: concealment,
/// rustle, and prey escape preference all key off this.
pub const COVER_DENSITY: u8 = 5;
/// Effective density that counts as mature: seed pickup and
/// the brush stamina tax key off this.
pub const MATURE_DENSITY: u8 = 7;
/// Consecutive concealed ticks needed before eating pays
/// the ambush bonus.
pub const AMBUSH_MIN_STREAK: u32 = 4;
/// Cap on the ambush bonus, in points.
pub const AMBUSH_BONUS_CAP: u32 = 40;
/// Cells farther away prey sense a concealed head as being.
pub const CONCEALED_SENSE_BONUS: u16 = 3;
/// Radius (Manhattan) in which a rustle bolts prey.
pub const RUSTLE_RADIUS: u16 = 6;
/// Ticks between rustle announcements/alerts.
pub const RUSTLE_COOLDOWN: u32 = 60;
/// Ticks a trampled cell stays flattened before springing back.
pub const TRAMPLE_TICKS: u16 = 90;
/// Effective density a flattened cell loses while trampled.
pub const TRAMPLE_FLATTENING: u8 = 3;
/// Stamina drained per step through mature flora.
pub const BRUSH_STAMINA_DRAIN: f32 = 0.35;
/// Most seeds the snake can carry at once.
pub const SEED_CAP: u32 = 12;
/// Cells the growth simulation visits per tick (a rotating
/// hashed slice, so the whole board is tended over time).
pub const GROWTH_CELLS_PER_TICK: u64 = 10;
/// Consecutive Rain/Storm ticks that count as a bloom turn.
pub const BLOOM_RAIN_TICKS: u32 = 240;
/// Consecutive heat ticks that count as a wilt turn.
pub const WILT_HEAT_TICKS: u32 = 240;

/// What grows in a cell, by niche. Stored as a code in the
/// field; this is the readable form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloraKind {
    None,
    Grass,
    Reeds,
    Brush,
    Canopy,
    Pine,
}

impl FloraKind {
    pub(crate) const fn code(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Grass => 1,
            Self::Reeds => 2,
            Self::Brush => 3,
            Self::Canopy => 4,
            Self::Pine => 5,
        }
    }

    const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Grass,
            2 => Self::Reeds,
            3 => Self::Brush,
            4 => Self::Canopy,
            5 => Self::Pine,
            _ => Self::None,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "bare",
            Self::Grass => "grass",
            Self::Reeds => "reeds",
            Self::Brush => "brush",
            Self::Canopy => "canopy",
            Self::Pine => "pine scrub",
        }
    }

    /// Terminal glyph for this kind at a density: sparse
    /// growth is a fleck, cover is unmistakable, and a
    /// flattened trail reads as bent stems.
    #[must_use]
    pub const fn glyph(
        self,
        density: u8,
        flattened: bool,
    ) -> char {
        if density == 0 {
            return ' ';
        }
        if flattened {
            return ',';
        }
        match (self, density) {
            (_, 1) => '·',
            (_, 2) => '¸',
            (Self::Grass, _) => '♧',
            (Self::Reeds, _) => '♆',
            (Self::Brush, 3..=6) | (Self::Canopy, _) => '♣',
            (Self::Brush, _) => '♠',
            (Self::Pine, _) => '▲',
            (Self::None, _) => '·',
        }
    }

    /// Density green: pale sprout through meadow and brush
    /// to deep canopy; reeds lean teal, pine leans blue.
    #[must_use]
    pub const fn color(self, density: u8) -> (u8, u8, u8) {
        let base = match density {
            0 => (0, 0, 0),
            1 => (95, 140, 70),
            2 => (85, 150, 65),
            3 => (70, 160, 60),
            4 => (58, 168, 55),
            5 => (45, 175, 50),
            6 => (35, 180, 48),
            7 => (28, 185, 45),
            8 => (22, 190, 42),
            _ => (16, 195, 40),
        };
        match self {
            Self::Reeds => (base.0, base.1, base.2 + 55),
            Self::Pine => (base.0, base.1 - 35, base.2 + 45),
            Self::Canopy => (base.0 - 8, base.1 - 15, base.2),
            _ => base,
        }
    }
}

/// Something the flora wants the frontend to announce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloraEvent {
    /// Eating/catching after a concealed approach paid out.
    Ambush { streak: u32, points: u32 },
    /// Sprinting through dense flora broke concealment and
    /// alerted nearby prey.
    Rustle { density: u8 },
    /// The concealed streak reached ambush readiness.
    Hidden { streak: u32 },
    /// Carried seeds took root in sparse damp ground.
    Planted { total: u32 },
    /// A long wet front turned the board to growth.
    Bloom,
    /// A long heat front withered the board back.
    Wilt,
}

/// The vegetation of one run plus the snake's account with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FloraEngine {
    /// Flora overlay visible (`;` toggles). Survives reset.
    pub view: bool,
    /// Seed the current field was grown from.
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Raw density 0..=`MAX_DENSITY` per cell, row-major.
    /// Saved and rewound with the run.
    pub density: Vec<u8>,
    /// Plant kind code per cell (see `FloraKind`). A cell at
    /// density 0 keeps its kind as latent rootstock.
    pub kind: Vec<u8>,
    /// Density each cell grows toward under good weather:
    /// generated density plus headroom, or what seeds planted.
    pub capacity: Vec<u8>,
    /// Moisture 0..=9 per cell at generation: water depth
    /// here and nearby, damp low ground. Drives growth.
    pub moisture: Vec<u8>,
    /// Ticks each cell stays trampled flat (0 = standing).
    pub flat: Vec<u16>,
    /// Digger-engineered soil strength per cell: bandicoot
    /// rich soil plus bilby turned pits, refreshed every
    /// tick by `apply_digger_soil`. The diggers' ground
    /// holds moisture and grows thicker than the meadow
    /// around it — shared terrain pressure, not a private
    /// ledger inside each animal engine.
    pub engineered: Vec<u8>,
    /// Cells currently at engineered strength >= 2.
    pub engineered_cells: u32,
    /// Density steps sprouted on digger soil this run.
    pub digger_grown: u32,
    /// Effective density under the head as of the last tick.
    pub head_density: u8,
    /// Whether the head is concealed as of the last tick.
    pub concealed: bool,
    /// Current unbroken concealed streak, in ticks.
    pub conceal_streak: u32,
    /// Best concealed streak this run.
    pub best_conceal: u32,
    /// Seeds currently carried from mature flora.
    pub seeds_carried: u32,
    /// Whether the head actually stepped this tick.
    pub stepped: bool,
    // Run ledger.
    pub ticks: u64,
    pub cover_ticks: u32,
    pub concealed_ticks: u32,
    pub ambushes: u32,
    pub ambush_points: u32,
    pub rustles: u32,
    pub rustle_steps: u32,
    pub tramples: u32,
    pub prey_tramples: u32,
    pub seeds_picked: u32,
    pub seeds_planted: u32,
    pub grown: u32,
    pub spread: u32,
    pub withered: u32,
    pub blooms: u32,
    pub wilts: u32,
    pub scent_masks: u32,
    pub brush_steps: u32,
    pub densest_reached: u8,
    pub toggles: u32,
    prev_head: Option<Point>,
    rustle_cooldown: u32,
    rain_streak: u32,
    heat_streak: u32,
}

impl Default for FloraEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            density: Vec::new(),
            kind: Vec::new(),
            capacity: Vec::new(),
            moisture: Vec::new(),
            flat: Vec::new(),
            engineered: Vec::new(),
            engineered_cells: 0,
            digger_grown: 0,
            head_density: 0,
            concealed: false,
            conceal_streak: 0,
            best_conceal: 0,
            seeds_carried: 0,
            stepped: false,
            ticks: 0,
            cover_ticks: 0,
            concealed_ticks: 0,
            ambushes: 0,
            ambush_points: 0,
            rustles: 0,
            rustle_steps: 0,
            tramples: 0,
            prey_tramples: 0,
            seeds_picked: 0,
            seeds_planted: 0,
            grown: 0,
            spread: 0,
            withered: 0,
            blooms: 0,
            wilts: 0,
            scent_masks: 0,
            brush_steps: 0,
            densest_reached: 0,
            toggles: 0,
            prev_head: None,
            rustle_cooldown: 0,
            rain_streak: 0,
            heat_streak: 0,
        }
    }
}

/// Hashed lattice value in 0..1 for value noise; no RNG
/// stream is consumed, so the field is a pure function of
/// the seed.
fn lattice(seed: u64, octave: u64, x: i64, y: i64) -> f64 {
    #[expect(
        clippy::cast_sign_loss,
        reason = "lattice coords are hashed; sign wrap is the hash"
    )]
    let mut z = seed
        ^ octave.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (x as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (y as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    z = super::splitmix64(z);
    #[expect(
        clippy::cast_precision_loss,
        reason = "53-bit value is exact in f64 by construction"
    )]
    let unit = (z >> 11) as f64 / (1u64 << 53) as f64;
    unit
}

/// Smoothstep-interpolated value noise at board coords.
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

/// The plant a niche grows: reeds in and beside the water,
/// canopy in wet lowlands, pine scrub up high, brush where
/// growth runs thick, grass everywhere else.
const fn niche_kind(
    level: u8,
    moisture: u8,
    depth: u8,
    near_water: bool,
    density: u8,
) -> FloraKind {
    if depth > 0 || (near_water && level <= 2) {
        FloraKind::Reeds
    } else if level >= 7 {
        FloraKind::Pine
    } else if density >= 6 && moisture >= 5 && level <= 4 {
        FloraKind::Canopy
    } else if density >= 5 {
        FloraKind::Brush
    } else {
        FloraKind::Grass
    }
}

impl FloraEngine {
    /// Modes where the floor is a shared arena (same set as
    /// Terrain, Water, Hunt prey, and the Scent field).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: grow the field for `seed` over the terrain
    /// `levels` and water base `depths`, overlay preference
    /// kept, ledger cleared.
    pub fn reset(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
        depths: &[u8],
    ) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.generate(seed, width, height, levels, depths);
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    /// Grow the field if the seed or board size changed
    /// (first tick, board resize, save from another size).
    pub fn ensure(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
        depths: &[u8],
    ) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.density.len()
                == usize::from(width) * usize::from(height)
        {
            return;
        }
        self.generate(seed, width, height, levels, depths);
        self.prev_head = None;
        self.conceal_streak = 0;
        self.concealed = false;
    }

    /// Grow density from noise, elevation, and moisture.
    /// Deep water stays open, shallows grow reeds, wet
    /// lowlands run thick, and high dry ground thins to
    /// scrub. The spawn clearing is flattened like terrain.
    #[expect(
        clippy::too_many_lines,
        reason = "one field: moisture, density, kinds, clearing"
    )]
    fn generate(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
        depths: &[u8],
    ) {
        self.seed = seed;
        self.width = width;
        self.height = height;
        let (w, h) = (usize::from(width), usize::from(height));
        let area = w * h;
        let level_at = |idx: usize| {
            levels.get(idx).copied().unwrap_or(0)
        };
        let depth_at = |idx: usize| {
            depths.get(idx).copied().unwrap_or(0)
        };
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
        // Moisture: water here counts most, water nearby
        // next, and low ground stays damp on its own.
        self.moisture = (0..area)
            .map(|idx| {
                let own = u32::from(depth_at(idx)) * 3;
                let near = neighbours(idx)
                    .iter()
                    .map(|&n| u32::from(depth_at(n)))
                    .max()
                    .unwrap_or(0)
                    * 2;
                let low = match level_at(idx) {
                    0..=1 => 3,
                    2 => 2,
                    3..=4 => 1,
                    _ => 0,
                };
                u8::try_from((own + near + low).min(9))
                    .unwrap_or(9)
            })
            .collect();
        self.density = vec![0; area];
        self.kind = vec![0; area];
        self.capacity = vec![0; area];
        for y in 0..height {
            for x in 0..width {
                let idx =
                    usize::from(y) * w + usize::from(x);
                if x == 0 || y == 0 || x + 1 >= width || y + 1 >= height
                {
                    continue;
                }
                let level = level_at(idx);
                let depth = depth_at(idx);
                let moisture = self.moisture[idx];
                let near_water = neighbours(idx)
                    .iter()
                    .any(|&n| depth_at(n) > 0);
                let density = if depth >= 3 {
                    // Open water grows nothing you can hide in.
                    0
                } else if depth >= 1 {
                    // Shallows: a reed bed, thicker in stiller
                    // water.
                    7 - depth * 2
                } else {
                    let (fx, fy) = (f64::from(x), f64::from(y));
                    let v = 0.45f64.mul_add(
                        noise(seed, 11, 4.5, fx, fy),
                        0.55 * noise(seed, 10, 9.0, fx, fy),
                    );
                    let high = f64::from(level.saturating_sub(4));
                    let score = (-high).mul_add(
                        0.55,
                        v.mul_add(7.0, f64::from(moisture) * 0.45),
                    );
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped to 0..=MAX_DENSITY first"
                    )]
                    let grown = (score - 1.2)
                        .round()
                        .clamp(0.0, f64::from(MAX_DENSITY))
                        as u8;
                    grown
                };
                self.density[idx] = density;
                self.kind[idx] = niche_kind(
                    level, moisture, depth, near_water, density,
                )
                .code();
                // Headroom to grow into, and a floor for
                // colonising damp bare ground from seed rain.
                self.capacity[idx] = if depth >= 3 {
                    0
                } else {
                    (density + 2)
                        .min(MAX_DENSITY)
                        .max(if moisture >= 4 { 3 } else { 1 })
                };
            }
        }
        // Flatten the spawn clearing (board centre) so no run
        // starts already hidden — or already rustling.
        let (cx, cy) = (i32::from(width) / 2, i32::from(height) / 2);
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
                #[expect(
                    clippy::cast_sign_loss,
                    reason = "bounds-checked positive above"
                )]
                let idx = y as usize * w + x as usize;
                if let Some(cell) = self.density.get_mut(idx) {
                    *cell = (*cell).min(1);
                }
                if let Some(cell) = self.capacity.get_mut(idx) {
                    *cell = (*cell).min(2);
                }
            }
        }
        self.flat = vec![0; area];
        self.engineered = vec![0; area];
        self.engineered_cells = 0;
    }

    /// Whether the field has been grown yet (renderers skip
    /// the flora until the first reset/tick grows it).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.density.is_empty()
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

    /// Raw density at a cell, before trampling.
    #[must_use]
    pub fn raw_density_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.density.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether a cell is currently trampled flat.
    #[must_use]
    pub fn is_flattened(&self, point: Point) -> bool {
        self.index(point)
            .and_then(|idx| self.flat.get(idx).copied())
            .unwrap_or(0)
            > 0
    }

    /// Effective density at a cell: what conceals, rustles,
    /// and renders. Trampled growth stands shorter.
    #[must_use]
    pub fn density_at(&self, point: Point) -> u8 {
        let raw = self.raw_density_at(point);
        if self.is_flattened(point) {
            raw.saturating_sub(TRAMPLE_FLATTENING)
        } else {
            raw
        }
    }

    /// What grows at a cell (`None` on bare ground).
    #[must_use]
    pub fn kind_at(&self, point: Point) -> FloraKind {
        if self.raw_density_at(point) == 0 {
            return FloraKind::None;
        }
        self.index(point)
            .and_then(|idx| self.kind.get(idx).copied())
            .map_or(FloraKind::None, FloraKind::from_code)
    }

    /// Moisture at a cell, 0..=9.
    #[must_use]
    pub fn moisture_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.moisture.get(idx).copied())
            .unwrap_or(0)
    }

    /// Cells with any growth standing.
    #[must_use]
    pub fn vegetated_cells(&self) -> u32 {
        self.density
            .iter()
            .filter(|&&density| density > 0)
            .count()
            .try_into()
            .unwrap_or(u32::MAX)
    }

    /// Cells dense enough to hide in.
    #[must_use]
    pub fn cover_cells(&self) -> u32 {
        let mut count = 0u32;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.density_at(Point { x, y }) >= COVER_DENSITY
                {
                    count = count.saturating_add(1);
                }
            }
        }
        count
    }

    /// Share of the board under vegetation, percent.
    #[must_use]
    pub fn coverage_percent(&self) -> u32 {
        let area =
            u32::from(self.width) * u32::from(self.height);
        if area == 0 {
            return 0;
        }
        self.vegetated_cells() * 100 / area
    }

    /// Share of the board that is cover, percent.
    #[must_use]
    pub fn cover_percent(&self) -> u32 {
        let area =
            u32::from(self.width) * u32::from(self.height);
        if area == 0 {
            return 0;
        }
        self.cover_cells() * 100 / area
    }

    /// Densest effective cell on the board, if any grows.
    #[must_use]
    pub fn densest_cell(&self) -> Option<Point> {
        let mut best: Option<(u8, Point)> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point { x, y };
                let density = self.density_at(point);
                if density > 0
                    && best.is_none_or(|(top, _)| density > top)
                {
                    best = Some((density, point));
                }
            }
        }
        best.map(|(_, point)| point)
    }

    /// Ambush bonus for eating after `streak` concealed ticks.
    #[must_use]
    pub const fn ambush_points(streak: u32) -> u32 {
        if streak < AMBUSH_MIN_STREAK {
            0
        } else {
            let points = streak * 3;
            if points > AMBUSH_BONUS_CAP {
                AMBUSH_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Trample a cell flat: dense growth bends into a trail
    /// that springs back after `TRAMPLE_TICKS`. Returns true
    /// when this crossing newly flattened the cell.
    pub fn flatten(&mut self, point: Point, by_prey: bool) -> bool {
        let Some(idx) = self.index(point) else {
            return false;
        };
        if self.density.get(idx).copied().unwrap_or(0) < 4
            || self.flat.get(idx).copied().unwrap_or(0) > 0
        {
            return false;
        }
        if let Some(cell) = self.flat.get_mut(idx) {
            *cell = TRAMPLE_TICKS;
        }
        if by_prey {
            self.prey_tramples =
                self.prey_tramples.saturating_add(1);
        } else {
            self.tramples = self.tramples.saturating_add(1);
        }
        true
    }

    /// One growth slice: tend a rotating hashed handful of
    /// cells. Rain grows and spreads, clear weather grows
    /// damp ground slowly, snow is dormant, heat withers.
    /// Deterministic in (seed, tick): replays regrow alike.
    fn grow_slice(&mut self, sky: Sky) {
        let area = self.density.len();
        if area == 0 {
            return;
        }
        // Grow/wither permille come from the sky itself, so
        // mode weather and season fronts share one table
        // (`Sky::from_weather` keeps the original rates).
        let (grow, wither) = (sky.grow, sky.wither);
        let w = usize::from(self.width).max(1);
        for slot in 0..GROWTH_CELLS_PER_TICK {
            let roll = super::splitmix64(
                self.seed
                    ^ self.ticks.wrapping_mul(0xA24B_AED4_963E_E407)
                    ^ slot.wrapping_mul(0x9FB2_1C65_1E98_DF25),
            );
            #[expect(
                clippy::cast_possible_truncation,
                reason = "modulo board area before the cast"
            )]
            let idx = (roll % area as u64) as usize;
            // Turned, enriched soil holds water the bare
            // ground sheds: digger cells grow as if damper.
            let moisture = u64::from(
                self.moisture.get(idx).copied().unwrap_or(0),
            ) + u64::from(
                self.engineered.get(idx).copied().unwrap_or(0),
            ) / 3;
            let chance = grow * (35 + moisture * 9) / 100;
            let density =
                self.density.get(idx).copied().unwrap_or(0);
            let capacity =
                self.capacity.get(idx).copied().unwrap_or(0);
            let dice = (roll >> 24) % 1000;
            if density < capacity && dice < chance {
                if let Some(cell) = self.density.get_mut(idx) {
                    *cell = (*cell + 1).min(MAX_DENSITY);
                }
                if density == 0
                    && let Some(cell) = self.kind.get_mut(idx)
                    && *cell == 0
                {
                    *cell = FloraKind::Grass.code();
                }
                self.grown = self.grown.saturating_add(1);
            } else if density >= 6 && dice < chance / 2 {
                // Seed rain: mature growth colonises a
                // neighbour that has room.
                let (x, y) = (idx % w, idx / w);
                let dir = (roll >> 40) % 4;
                let next = match dir {
                    0 if y > 0 => Some(idx - w),
                    1 if x + 1 < w => Some(idx + 1),
                    2 if idx + w < area => Some(idx + w),
                    3 if x > 0 => Some(idx - 1),
                    _ => None,
                };
                if let Some(next) = next
                    && self.density.get(next).copied().unwrap_or(0)
                        < self.capacity.get(next).copied().unwrap_or(0)
                {
                    if let Some(cell) = self.density.get_mut(next) {
                        *cell = (*cell + 1).min(MAX_DENSITY);
                    }
                    let parent_kind = self
                        .kind
                        .get(idx)
                        .copied()
                        .unwrap_or(FloraKind::Grass.code());
                    if let Some(cell) = self.kind.get_mut(next)
                        && *cell == 0
                    {
                        *cell = parent_kind;
                    }
                    self.spread = self.spread.saturating_add(1);
                }
            } else if density > 0 && dice >= 1000 - wither {
                if let Some(cell) = self.density.get_mut(idx) {
                    *cell = cell.saturating_sub(1);
                }
                self.withered = self.withered.saturating_add(1);
            }
        }
    }

    /// Shared terrain pressure: the night diggers work
    /// this same ground. Bandicoot rich soil (`soil`) and
    /// bilby turned pits (`pits`) are read cell-for-cell
    /// (last tick's fields; flora ticks before the diggers
    /// in the game tick). Strong engineered soil raises a
    /// cell's capacity — the legacy outlasts the pits —
    /// and sprouts growth directly, except under fire,
    /// snow, or sandstorm, and never in open water
    /// (capacity 0) or on trampled-flat cells. Returns
    /// density steps sprouted this call. Deterministic in
    /// (seed, tick, cell): replays regrow alike.
    pub fn apply_digger_soil(
        &mut self,
        soil: &[u8],
        pits: &[u8],
        weather: Weather,
    ) -> u32 {
        self.apply_digger_soil_sky(soil, pits, Sky::from_weather(weather))
    }

    /// [`Self::apply_digger_soil`] under an explicit sky:
    /// turned soil rests under ice, scorching heat, or a
    /// sand-blasting wither, whoever sent that sky.
    pub fn apply_digger_soil_sky(
        &mut self,
        soil: &[u8],
        pits: &[u8],
        sky: Sky,
    ) -> u32 {
        let area = self.density.len();
        if area == 0 {
            return 0;
        }
        if self.engineered.len() != area {
            self.engineered = vec![0; area];
        }
        let dormant = sky.diggers_dormant();
        let mut cells = 0u32;
        let mut sprouted = 0u32;
        for idx in 0..area {
            let strength = soil
                .get(idx)
                .copied()
                .unwrap_or(0)
                .saturating_add(pits.get(idx).copied().unwrap_or(0))
                .min(MAX_DENSITY);
            self.engineered[idx] = strength;
            if strength < 2 {
                continue;
            }
            cells = cells.saturating_add(1);
            let capacity =
                self.capacity.get(idx).copied().unwrap_or(0);
            if capacity == 0 {
                continue;
            }
            // Enriched ground can carry thicker growth than
            // the niche it started as, up to jungle.
            let target = (3 + strength / 2).min(MAX_DENSITY);
            if capacity < target
                && let Some(cell) = self.capacity.get_mut(idx)
            {
                *cell = target;
            }
            if dormant
                || self.density[idx] >= target
                || self.flat.get(idx).copied().unwrap_or(0) > 0
            {
                continue;
            }
            let roll = super::splitmix64(
                self.seed
                    ^ self
                        .ticks
                        .wrapping_mul(0xD16D_1CE5_5011_0001)
                    ^ (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            ) % 120;
            if roll < u64::from(strength) * 2 {
                self.density[idx] =
                    (self.density[idx] + 1).min(MAX_DENSITY);
                if self.kind.get(idx).copied().unwrap_or(0) == 0
                    && let Some(cell) = self.kind.get_mut(idx)
                {
                    *cell = FloraKind::Grass.code();
                }
                sprouted = sprouted.saturating_add(1);
            }
        }
        self.engineered_cells = cells;
        self.digger_grown =
            self.digger_grown.saturating_add(sprouted);
        sprouted
    }

    /// Grade one head tick against the flora and collect
    /// what it does about it. `ate` = food/forage/prey
    /// reached this tick, which is what a concealed streak
    /// pays on; `sprinting` rustles instead of hiding;
    /// `weather` drives growth. Stamina and scent masking
    /// are applied by the caller from `head_density` /
    /// `stepped`; points come back as events.
    pub fn on_head(
        &mut self,
        head: Point,
        ate: bool,
        sprinting: bool,
        weather: Weather,
    ) -> Vec<FloraEvent> {
        self.on_head_sky(head, ate, sprinting, Sky::from_weather(weather))
    }

    /// [`Self::on_head`] under an explicit sky — the game
    /// layer passes `Game::land_sky()`, so season fronts
    /// bloom and wilt the meadow in normal play.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: growth, cover, rustle, seeds, ambush"
    )]
    pub fn on_head_sky(
        &mut self,
        head: Point,
        ate: bool,
        sprinting: bool,
        sky: Sky,
    ) -> Vec<FloraEvent> {
        self.ticks = self.ticks.saturating_add(1);
        self.rustle_cooldown =
            self.rustle_cooldown.saturating_sub(1);
        let mut events = Vec::new();

        // Sky turns: long wet fronts bloom, long heat wilts;
        // the growth slice below does the daily work. One
        // streak step per tick, so a front crosses the
        // 240-tick line at most once — intensity shows in
        // the growth/wither rates instead.
        if sky.wet >= 2 {
            self.rain_streak =
                self.rain_streak.saturating_add(1);
            self.heat_streak = 0;
            if self.rain_streak >= BLOOM_RAIN_TICKS {
                self.rain_streak = 0;
                self.blooms = self.blooms.saturating_add(1);
                events.push(FloraEvent::Bloom);
            }
        } else if sky.heat >= 2
            || (sky.wither >= 70 && sky.heat >= 1)
        {
            self.heat_streak =
                self.heat_streak.saturating_add(1);
            self.rain_streak = 0;
            if self.heat_streak >= WILT_HEAT_TICKS {
                self.heat_streak = 0;
                self.wilts = self.wilts.saturating_add(1);
                events.push(FloraEvent::Wilt);
            }
        } else {
            self.rain_streak = 0;
            self.heat_streak = 0;
        }
        self.grow_slice(sky);
        // Trampled trails spring back.
        for cell in &mut self.flat {
            *cell = cell.saturating_sub(1);
        }

        let density = self.density_at(head);
        self.head_density = density;
        self.densest_reached = self.densest_reached.max(density);
        self.stepped = false;
        let mut moved = false;
        if let Some(prev) = self.prev_head {
            let dx = i32::from(head.x) - i32::from(prev.x);
            let dy = i32::from(head.y) - i32::from(prev.y);
            if dx.abs() + dy.abs() == 1 {
                self.stepped = true;
                moved = true;
                // The trail bends behind you: the cell you
                // left is trampled, the cover you entered
                // still stands around the head.
                self.flatten(prev, false);
            } else if dx.abs() + dy.abs() > 1 {
                // Wrap, portal, respawn: no ambush survives it.
                self.conceal_streak = 0;
                moved = true;
            }
        }
        let _ = moved;

        // Cover is a verb: slow in dense flora hides, fast
        // in dense flora rustles.
        if density >= COVER_DENSITY {
            self.cover_ticks = self.cover_ticks.saturating_add(1);
            if sprinting && self.stepped {
                self.rustle_steps =
                    self.rustle_steps.saturating_add(1);
                self.conceal_streak = 0;
                self.concealed = false;
                if self.rustle_cooldown == 0 {
                    self.rustle_cooldown = RUSTLE_COOLDOWN;
                    self.rustles = self.rustles.saturating_add(1);
                    events.push(FloraEvent::Rustle { density });
                }
            } else if !sprinting {
                self.concealed = true;
                self.concealed_ticks =
                    self.concealed_ticks.saturating_add(1);
                self.conceal_streak =
                    self.conceal_streak.saturating_add(1);
                self.best_conceal =
                    self.best_conceal.max(self.conceal_streak);
                if self.conceal_streak == AMBUSH_MIN_STREAK {
                    events.push(FloraEvent::Hidden {
                        streak: self.conceal_streak,
                    });
                }
            } else {
                self.concealed = false;
            }
        } else {
            self.concealed = false;
            if density < 3 {
                self.conceal_streak = 0;
            } else {
                // Thin growth: the streak leaks away slowly
                // instead of snapping off at the treeline.
                self.conceal_streak =
                    self.conceal_streak.saturating_sub(1);
            }
        }

        // Seed dispersal: mature flora loads the snake with
        // seeds; sparse damp ground takes them.
        if self.stepped {
            let roll = super::splitmix64(
                self.seed
                    ^ self.ticks.wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                    ^ (u64::from(head.x) << 16)
                    ^ u64::from(head.y),
            );
            if density >= MATURE_DENSITY
                && self.seeds_carried < SEED_CAP
                && roll.is_multiple_of(2)
            {
                self.seeds_carried += 1;
                self.seeds_picked =
                    self.seeds_picked.saturating_add(1);
            } else if density <= 1
                && self.seeds_carried > 0
                && self.moisture_at(head) >= 2
                && roll.is_multiple_of(2)
                && let Some(idx) = self.index(head)
            {
                self.seeds_carried -= 1;
                self.seeds_planted =
                    self.seeds_planted.saturating_add(1);
                if let Some(cell) = self.density.get_mut(idx) {
                    *cell = (*cell).max(2);
                }
                if let Some(cell) = self.capacity.get_mut(idx) {
                    *cell = (*cell).max(5);
                }
                if let Some(cell) = self.kind.get_mut(idx)
                    && *cell == 0
                {
                    *cell = FloraKind::Grass.code();
                }
                events.push(FloraEvent::Planted {
                    total: self.seeds_planted,
                });
            }
        }
        self.prev_head = Some(head);

        if ate {
            let points = Self::ambush_points(self.conceal_streak);
            if points > 0 {
                self.ambushes = self.ambushes.saturating_add(1);
                self.ambush_points =
                    self.ambush_points.saturating_add(points);
                events.push(FloraEvent::Ambush {
                    streak: self.conceal_streak,
                    points,
                });
                self.conceal_streak = 0;
            }
        }
        events
    }

    /// Run rank, meadow-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.ambushes >= 3 && self.seeds_planted >= 5 {
            "Ambush Gardener"
        } else if self.ambushes >= 2 || self.best_conceal >= 16 {
            "Grass Ghost"
        } else if self.ambushes >= 1 || self.seeds_planted >= 3 {
            "Undergrowth Hunter"
        } else if self.concealed_ticks >= 40 {
            "Meadow Lurker"
        } else if self.ticks > 0 {
            "Open Ground"
        } else {
            "Ungrown"
        }
    }

    /// HUD segment: how hidden the head is, live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let state = if self.concealed {
            format!("hidden {}", self.conceal_streak)
        } else if self.head_density >= COVER_DENSITY {
            format!("cover {}", self.head_density)
        } else if self.head_density > 0 {
            format!("growth {}", self.head_density)
        } else {
            "bare".to_string()
        };
        let seeds = if self.seeds_carried > 0 {
            format!(" · 🌱{}", self.seeds_carried)
        } else {
            String::new()
        };
        let dug = if self.engineered_cells > 0 {
            format!(" · dug soil {}", self.engineered_cells)
        } else {
            String::new()
        };
        format!(
            "🌿 {state}{seeds}{dug} · 🎯{} [;]",
            self.ambushes
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🌿 Flora: {} cover ticks ({} concealed, best streak {}) · {} ambush(es) +{} pts · {} rustle(s) · {} trample(s) (+{} prey) · {} seed(s) picked, {} planted · {} grown/{} spread/{} withered · {} bloom(s)/{} wilt(s) · {} scent mask(s) · densest {} · board {}% vegetated, {}% cover — {}",
            self.cover_ticks,
            self.concealed_ticks,
            self.best_conceal,
            self.ambushes,
            self.ambush_points,
            self.rustles,
            self.tramples,
            self.prey_tramples,
            self.seeds_picked,
            self.seeds_planted,
            self.grown,
            self.spread,
            self.withered,
            self.blooms,
            self.wilts,
            self.scent_masks,
            self.densest_reached,
            self.coverage_percent(),
            self.cover_percent(),
            self.rank(),
        )]
    }

    /// Digger-soil line for summaries that want the coupling
    /// named on its own; empty until diggers have worked.
    #[must_use]
    pub fn digger_summary(&self) -> String {
        if self.digger_grown == 0 && self.engineered_cells == 0 {
            return String::new();
        }
        format!(
            "digger soil: {} engineered cell(s), {} growth step(s) sprouted on bandicoot/bilby ground",
            self.engineered_cells, self.digger_grown
        )
    }
}

impl Game {
    /// Grow terrain, water, and flora in dependency order if
    /// any of them is stale for this seed/board.
    pub fn ensure_flora(&mut self) {
        self.terrain
            .ensure(self.run_seed, self.width, self.height);
        self.water.ensure(
            self.run_seed,
            self.width,
            self.height,
            &self.terrain.levels,
        );
        self.flora.ensure(
            self.run_seed,
            self.width,
            self.height,
            &self.terrain.levels,
            &self.water.depth,
        );
    }

    /// Toggle the flora overlay (`Z`), with audio + narration
    /// + chat confirmation like every other view verb.
    pub fn toggle_flora_view(&mut self) -> bool {
        self.ensure_flora();
        let view = self.flora.toggle_view();
        self.emit_audio(AudioEvent::Flora {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Flora,
            if view {
                format!(
                    "Flora view on: {} percent of the board is vegetated, {} percent is cover; move slowly through dense growth to hide, sprinting rustles",
                    self.flora.coverage_percent(),
                    self.flora.cover_percent()
                )
            } else {
                "Flora view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Flora: vegetation {} (; toggles; slow in cover hides, sprinting rustles).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Flora tick (see `flora.rs`): grade the head against
    /// the vegetation, settle brush stamina and scent
    /// masking, trample prey/rival trails, alert prey on a
    /// rustle, and pay ambush bonuses.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: cover, rustle, trample, ambush"
    )]
    pub fn update_flora(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !FloraEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_flora();
        let head = self.snake.head();
        let ate = self.food_eaten_session > food_before
            || self.hunt.caught > hunt_before;
        let sprinting = self.is_sprinting;
        // The sky the land feels: season fronts in normal
        // play, mode weather where a mode sets its own.
        let sky = self.land_sky();
        // Diggers feed the meadow: last tick's bandicoot
        // rich soil and bilby turned pits raise capacity
        // and sprout growth on the cells they worked, so
        // the pit field and the warren visibly green over
        // a run — and that cover then hides the snake
        // (and, via the bilby alarm radius, the diggers).
        self.flora.apply_digger_soil_sky(
            &self.bandicoot.soil,
            &self.bilby.pits,
            sky,
        );
        let events =
            self.flora.on_head_sky(head, ate, sprinting, sky);
        // Pushing through mature brush costs a little wind.
        if self.flora.stepped
            && self.flora.head_density >= MATURE_DENSITY
        {
            self.flora.brush_steps =
                self.flora.brush_steps.saturating_add(1);
            self.momentum.stamina =
                (self.momentum.stamina - BRUSH_STAMINA_DRAIN)
                    .max(0.0);
        }
        // Dense growth masks the trail: leaves hold the
        // snake's own scent down where it passed hidden.
        if self.flora.stepped
            && self.flora.head_density >= 6
            && !sprinting
        {
            self.scent
                .wash(head, crate::game::ScentChannel::Own);
            self.flora.scent_masks =
                self.flora.scent_masks.saturating_add(1);
        }
        // Cover breaks boss tracking too: grade this
        // tick's concealment against the nearest boss, so
        // a sustained hidden streak shakes it into
        // searching where it last saw you (boss_scent.rs).
        self.update_boss_scent();
        // Prey and rivals bend their own trails through it.
        let prey_points: Vec<Point> =
            self.hunt.prey.iter().map(|prey| prey.point).collect();
        for point in prey_points {
            self.flora.flatten(point, true);
        }
        let rival_heads: Vec<Point> = self
            .rivals
            .rivals
            .iter()
            .filter(|rival| rival.alive)
            .filter_map(super::rivals::Rival::head)
            .collect();
        for point in rival_heads {
            self.flora.flatten(point, true);
        }
        for event in events {
            match event {
                FloraEvent::Ambush { streak, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Flora {
                        moment: 0,
                        detail: u8::try_from(streak.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌿 AMBUSH {streak} +{points}"),
                        crate::color::Color::Green,
                    );
                    if points >= 18 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Flora,
                            format!(
                                "Ambush bonus: ate after {streak} concealed ticks in the flora, +{points} points"
                            ),
                        );
                    }
                },
                FloraEvent::Rustle { density } => {
                    // The whole thicket hears it.
                    self.hunt.alert_near(head, RUSTLE_RADIUS);
                    self.emit_audio(AudioEvent::Flora {
                        moment: 1,
                        detail: density,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌿 RUSTLE cover {density}"),
                        crate::color::Color::Yellow,
                    );
                },
                FloraEvent::Hidden { streak } => {
                    self.emit_audio(AudioEvent::Flora {
                        moment: 2,
                        detail: u8::try_from(streak.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌿 HIDDEN — ambush ready".to_string(),
                        crate::color::Color::Green,
                    );
                },
                FloraEvent::Planted { total } => {
                    self.emit_audio(AudioEvent::Flora {
                        moment: 4,
                        detail: u8::try_from(total.min(15))
                            .unwrap_or(15),
                    });
                    if total % 5 == 0 {
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            format!("🌱 {total} seeds planted"),
                            crate::color::Color::Green,
                        );
                    }
                },
                FloraEvent::Bloom | FloraEvent::Wilt => {
                    let bloom = event == FloraEvent::Bloom;
                    self.emit_audio(AudioEvent::Flora {
                        moment: 5,
                        detail: u8::from(bloom),
                    });
                    let label = if bloom {
                        "🌿 THE MEADOW BLOOMS"
                    } else {
                        "🍂 THE FLORA WILTS"
                    };
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        label.to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Flora,
                        label.to_string(),
                    );
                },
            }
        }
    }
}
