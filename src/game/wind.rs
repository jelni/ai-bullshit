//! Wind Engine: the air finally moves.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 3,000
//! ticks x 5 seeds): Terrain raised the board, Water ran
//! rivers down it, Flora grew over it, and Scent made it
//! smell — scent coverage 58-85% of the board with 7-66
//! confused steps per run — but the air itself was still.
//! Wind existed only as a uniform Gale/Storm gust inside
//! the scent tick and a flat Gale tailwind in the season
//! tick: no local airflow, no shelter behind a ridge or a
//! thicket, no gusts rolling across the meadow, no reason
//! to approach prey from downwind, and nothing visible
//! moving between the plants. A landscape with hydrology,
//! vegetation, and smell but no air is a diorama under
//! glass.
//!
//! The Wind Engine gives every cell a moving vector:
//!
//! * **A real field.** The prevailing wind (the season's
//!   heading, veering by up to a compass point every few
//!   hundred ticks, strength set by the front — Fog barely
//!   stirs, Gale and Storm tear) is shaped cell by cell:
//!   high ground is exposed and fast, the lee of a ridge
//!   and the inside of dense flora are sheltered and slow,
//!   and flow deflects along terrain contours instead of
//!   blowing through hills. Gust bands travel downwind
//!   through strong fronts. Same seed, same air in
//!   terminal, web, screenshots, and replays; no RNG
//!   stream is consumed.
//! * **Scent rides it.** The scent field now advects along
//!   the local vector in every front, not just Gale/Storm:
//!   plumes stretch downwind, pool in shelter, and thin
//!   out over exposed ridges. Approaching with the wind in
//!   your face brings prey scent to you and carries yours
//!   away; approaching with it at your back announces you.
//! * **Wind is a verb.** Riding a tailwind refuels sprint
//!   stamina and fighting a headwind drains it, both by
//!   the local vector at the head — shelter is where you
//!   recover, ridges are where you pay. A sustained
//!   downwind approach (wind in face) that ends in a meal
//!   or a catch pays a capped bonus. Prey standing
//!   downwind of a strong headwind-blown snake wind it and
//!   bolt early. Strong air over mature flora blows seeds
//!   downwind to new ground, and gust motes drift with the
//!   field so the movement is visible, not just numeric.
//! * **Visible.** Sparse streak arrows ride the field in
//!   the terminal, pale streaks on web and screenshot;
//!   `'` toggles it, and the HUD segment reports compass,
//!   speed, and alignment live.
//!
//! Pure hash/trig arithmetic over the seed, front, terrain
//! levels, and flora density: the same hills and thickets
//! always shape the same air.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Fastest local wind (speeds run 0 still..=`WIND_MAX_SPEED`).
pub const WIND_MAX_SPEED: u8 = 9;
/// Speed at or below which a cell counts as sheltered.
pub const WIND_SHELTER_SPEED: u8 = 2;
/// Speed at or above which a cell counts as exposed.
pub const WIND_EXPOSED_SPEED: u8 = 7;
/// Alignment magnitude (dot of wind vector with heading)
/// that counts as a real tailwind/headwind.
pub const WIND_ALIGN_MIN: i8 = 3;
/// Consecutive wind-in-face steps before eating pays the
/// downwind-approach bonus.
pub const DOWNWIND_MIN_STREAK: u32 = 5;
/// Cap on the downwind-approach bonus, in points.
pub const DOWNWIND_BONUS_CAP: u32 = 36;
/// Tailwind streak length that counts as a run worth
/// announcing (and every multiple of it after).
pub const TAILWIND_RUN_STREAK: u32 = 12;
/// Stamina refuelled per point of tailwind alignment.
pub const TAILWIND_REFUEL_PER: f32 = 0.035;
/// Stamina drained per point of headwind alignment.
pub const HEADWIND_DRAIN_PER: f32 = 0.03;
/// Ticks between prevailing-wind veers.
pub const VEER_TICKS: u64 = 480;
/// Ticks between gust announcements at the head.
pub const GUST_COOLDOWN: u32 = 90;
/// Manhattan radius in which downwind prey wind the snake.
pub const PREY_WIND_RADIUS: u16 = 7;
/// Ticks between prey-winded alerts.
pub const PREY_WIND_COOLDOWN: u32 = 120;
/// Local speed that can carry flora seeds to new ground.
pub const SEED_WIND_SPEED: u8 = 6;

/// Compass points, clockwise from east (y grows downward,
/// so index 2 is south). Vectors are unit-ish (diagonals
/// scaled by 1/sqrt(2) at use sites via `unit`).
pub const COMPASS_NAMES: [&str; 8] = [
    "east", "south-east", "south", "south-west", "west",
    "north-west", "north", "north-east",
];
/// Arrow glyph per compass point (direction air moves).
pub const COMPASS_ARROWS: [char; 8] =
    ['→', '↘', '↓', '↙', '←', '↖', '↑', '↗'];

const COMPASS_VECTORS: [(f64, f64); 8] = [
    (1.0, 0.0),
    (std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2),
    (0.0, 1.0),
    (-std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2),
    (-1.0, 0.0),
    (-std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2),
    (0.0, -1.0),
    (std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2),
];

/// Compass index for a cardinal heading.
#[must_use]
pub const fn compass_of(direction: Direction) -> u8 {
    match direction {
        Direction::Right => 0,
        Direction::Down => 2,
        Direction::Left => 4,
        Direction::Up => 6,
    }
}

/// Nearest compass index for a vector (0 = east, clockwise).
#[must_use]
pub fn compass_of_vector(vx: i8, vy: i8) -> u8 {
    let (x, y) = (f64::from(vx), f64::from(vy));
    if x == 0.0 && y == 0.0 {
        return 0;
    }
    let mut angle = y.atan2(x); // 0 = east, + = south (y down)
    if angle < 0.0 {
        angle += std::f64::consts::TAU;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "angle normalised to 0..TAU, sector 0..8"
    )]
    let sector =
        ((angle / (std::f64::consts::TAU / 8.0)) + 0.5) as usize % 8;
    u8::try_from(sector).unwrap_or(0)
}

/// Base prevailing speed for a front before local shaping.
#[must_use]
pub const fn front_base_speed(front: Front, intensity: u8) -> u8 {
    let base: u8 = match front {
        Front::Fog => 1,
        Front::Heatwave | Front::Frost => 2,
        Front::Clear | Front::Bloom => 3,
        Front::Rain | Front::Snowfall => 4,
        Front::LeafFall => 5,
        Front::Storm => 8,
        Front::Gale => 9,
    };
    let extra = if intensity > 3 {
        2
    } else {
        intensity.saturating_sub(1)
    };
    let speed = base.saturating_add(extra);
    if speed > WIND_MAX_SPEED {
        WIND_MAX_SPEED
    } else {
        speed
    }
}

/// Something the wind wants the frontend to announce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindEvent {
    /// Eating/catching after a wind-in-face approach paid.
    DownwindBonus { streak: u32, points: u32 },
    /// A sustained tailwind run reached a milestone.
    TailwindRun { streak: u32 },
    /// A gust band rolled over the head.
    Gust { speed: u8 },
    /// The prevailing wind veered to a new compass point.
    Veer { compass: u8 },
    /// Strong air blew flora seeds to new ground.
    SeedsBlown { total: u32 },
    /// Prey downwind caught the snake's scent and bolted.
    PreyWinded,
}

/// The air of one run plus the snake's account with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WindEngine {
    /// Wind overlay visible (`'` toggles). Survives reset.
    pub view: bool,
    /// Seed the current field was shaped from.
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Local wind vector x component per cell, -9..=9.
    pub vx: Vec<i8>,
    /// Local wind vector y component per cell, -9..=9.
    pub vy: Vec<i8>,
    /// Shelter score per cell, 0 exposed..=9 dead still:
    /// lee of high ground plus flora drag.
    pub shelter: Vec<u8>,
    /// Prevailing compass index (see `COMPASS_NAMES`).
    pub compass: u8,
    /// Prevailing base speed before local shaping.
    pub base_speed: u8,
    /// Front the field was last shaped for (code).
    pub front_code: u8,
    /// Local speed at the head as of the last tick.
    pub head_speed: u8,
    /// Alignment at the head: + tailwind, - headwind.
    pub head_alignment: i8,
    /// Whether the head sits in shelter as of last tick.
    pub head_sheltered: bool,
    /// Whether a gust band is over the head.
    pub head_gusting: bool,
    /// Consecutive wind-in-face steps.
    pub downwind_streak: u32,
    pub best_downwind: u32,
    /// Consecutive tailwind steps.
    pub tailwind_streak: u32,
    pub best_tailwind: u32,
    // Run ledger.
    pub ticks: u64,
    pub tailwind_ticks: u32,
    pub headwind_ticks: u32,
    pub shelter_ticks: u32,
    pub exposed_ticks: u32,
    pub gust_ticks: u32,
    pub gusts_felt: u32,
    pub veers: u32,
    pub downwind_bonuses: u32,
    pub downwind_points: u32,
    pub tailwind_runs: u32,
    pub seeds_blown: u32,
    pub prey_winded: u32,
    pub stamina_gained: u32,
    pub stamina_lost: u32,
    pub fastest_felt: u8,
    pub toggles: u32,
    prev_head: Option<Point>,
    gust_cooldown: u32,
    prey_wind_cooldown: u32,
    veer_index: u64,
}

impl Default for WindEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            vx: Vec::new(),
            vy: Vec::new(),
            shelter: Vec::new(),
            compass: 0,
            base_speed: 0,
            front_code: u8::MAX,
            head_speed: 0,
            head_alignment: 0,
            head_sheltered: false,
            head_gusting: false,
            downwind_streak: 0,
            best_downwind: 0,
            tailwind_streak: 0,
            best_tailwind: 0,
            ticks: 0,
            tailwind_ticks: 0,
            headwind_ticks: 0,
            shelter_ticks: 0,
            exposed_ticks: 0,
            gust_ticks: 0,
            gusts_felt: 0,
            veers: 0,
            downwind_bonuses: 0,
            downwind_points: 0,
            tailwind_runs: 0,
            seeds_blown: 0,
            prey_winded: 0,
            stamina_gained: 0,
            stamina_lost: 0,
            fastest_felt: 0,
            toggles: 0,
            prev_head: None,
            gust_cooldown: 0,
            prey_wind_cooldown: 0,
            veer_index: 0,
        }
    }
}

const fn front_code(front: Front) -> u8 {
    match front {
        Front::Clear => 0,
        Front::Bloom => 1,
        Front::Rain => 2,
        Front::Storm => 3,
        Front::Heatwave => 4,
        Front::Gale => 5,
        Front::Fog => 6,
        Front::LeafFall => 7,
        Front::Snowfall => 8,
        Front::Frost => 9,
    }
}

impl WindEngine {
    /// Modes where the floor is a shared arena (same set as
    /// Terrain, Water, Flora, and the Scent field).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: shape the field for `seed` over terrain
    /// `levels` and flora `density`, overlay kept, ledger
    /// cleared. Air starts as a light clear-front breeze;
    /// the first tick re-shapes it for the live front.
    pub fn reset(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        levels: &[u8],
        density: &[u8],
    ) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.shape(Front::Clear, 1, Direction::Right, levels, density);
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
    ) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.vx.len()
                == usize::from(width) * usize::from(height)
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
        self.shape(Front::Clear, 1, Direction::Right, levels, density);
    }

    /// Whether the field has been shaped yet (renderers
    /// skip the wind until the first reset/tick shapes it).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.vx.is_empty()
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

    /// Local wind vector at a cell, components -9..=9.
    #[must_use]
    pub fn vector_at(&self, point: Point) -> (i8, i8) {
        self.index(point).map_or((0, 0), |idx| {
            (
                self.vx.get(idx).copied().unwrap_or(0),
                self.vy.get(idx).copied().unwrap_or(0),
            )
        })
    }

    /// Local wind speed at a cell, 0..=`WIND_MAX_SPEED`.
    #[must_use]
    pub fn speed_at(&self, point: Point) -> u8 {
        let (vx, vy) = self.vector_at(point);
        let mag = f64::from(vx).hypot(f64::from(vy)).round();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "magnitude of clamped components, 0..=13"
        )]
        let speed = mag as u8;
        speed.min(WIND_MAX_SPEED)
    }

    /// Shelter score at a cell, 0 exposed..=9 dead still.
    #[must_use]
    pub fn shelter_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.shelter.get(idx).copied())
            .unwrap_or(0)
    }

    /// Alignment of the local wind with a heading: positive
    /// is a tailwind pushing the snake along, negative a
    /// headwind in its face.
    #[must_use]
    pub fn alignment_at(
        &self,
        point: Point,
        heading: Direction,
    ) -> i8 {
        let (vx, vy) = self.vector_at(point);
        match heading {
            Direction::Right => vx,
            Direction::Left => -vx,
            Direction::Down => vy,
            Direction::Up => -vy,
        }
    }

    /// Cells calm enough to shelter in.
    #[must_use]
    pub fn sheltered_cells(&self) -> u32 {
        let mut count = 0u32;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.speed_at(Point { x, y })
                    <= WIND_SHELTER_SPEED
                {
                    count = count.saturating_add(1);
                }
            }
        }
        count
    }

    /// Cells exposed to a hard blow.
    #[must_use]
    pub fn exposed_cells(&self) -> u32 {
        let mut count = 0u32;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.speed_at(Point { x, y })
                    >= WIND_EXPOSED_SPEED
                {
                    count = count.saturating_add(1);
                }
            }
        }
        count
    }

    /// Share of the board that is shelter, percent.
    #[must_use]
    pub fn shelter_percent(&self) -> u32 {
        let area =
            u32::from(self.width) * u32::from(self.height);
        if area == 0 {
            return 0;
        }
        self.sheltered_cells() * 100 / area
    }

    /// Mean local speed across the board, x10.
    #[must_use]
    pub fn mean_speed_x10(&self) -> u32 {
        let area =
            u32::from(self.width) * u32::from(self.height);
        if area == 0 {
            return 0;
        }
        let mut total = 0u32;
        for y in 0..self.height {
            for x in 0..self.width {
                total += u32::from(self.speed_at(Point { x, y }));
            }
        }
        total * 10 / area
    }

    /// Windiest cell on the board, if any air moves.
    #[must_use]
    pub fn windiest_cell(&self) -> Option<Point> {
        let mut best: Option<(u8, Point)> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point { x, y };
                let speed = self.speed_at(point);
                if speed > 0
                    && best.is_none_or(|(top, _)| speed > top)
                {
                    best = Some((speed, point));
                }
            }
        }
        best.map(|(_, point)| point)
    }

    /// Terminal streak glyph for a cell: sparse arrows that
    /// ride the field (hashed by cell and tick bucket, so
    /// they appear to travel downwind). `None` = no streak
    /// here this frame.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        let speed = self.speed_at(point);
        if speed < 4 {
            return None;
        }
        // Streaks drift: the hash bucket slides downwind
        // with time, denser where the air runs faster.
        let bucket = self.ticks / 3;
        let roll = super::splitmix64(
            self.seed
                ^ (u64::from(point.x) << 20)
                ^ (u64::from(point.y) << 8)
                ^ bucket.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let density = u64::from(speed) * 4; // percent-ish
        if roll % 100 >= density {
            return None;
        }
        let (vx, vy) = self.vector_at(point);
        let compass = compass_of_vector(vx, vy);
        Some(COMPASS_ARROWS[usize::from(compass % 8)])
    }

    /// Streak colour by speed: pale air to bright gust.
    #[must_use]
    pub const fn color(speed: u8) -> (u8, u8, u8) {
        match speed {
            0..=3 => (120, 150, 160),
            4..=5 => (160, 205, 215),
            6..=7 => (195, 235, 240),
            _ => (235, 255, 255),
        }
    }

    /// Downwind-approach bonus for eating after `streak`
    /// wind-in-face steps.
    #[must_use]
    pub const fn downwind_points(streak: u32) -> u32 {
        if streak < DOWNWIND_MIN_STREAK {
            0
        } else {
            let points = streak * 3;
            if points > DOWNWIND_BONUS_CAP {
                DOWNWIND_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Veer offset (-1, 0, +1 compass points) for the
    /// current veer period: deterministic in (seed, period).
    const fn veer_offset(&self) -> i8 {
        let roll = super::splitmix64(
            self.seed
                ^ self
                    .veer_index
                    .wrapping_mul(0xA24B_AED4_963E_E407),
        );
        match roll % 3 {
            0 => -1,
            1 => 0,
            _ => 1,
        }
    }

    /// Whether a gust band covers a cell this tick: bands
    /// travel downwind through strong fronts.
    fn gusting_at(&self, point: Point) -> bool {
        if self.base_speed < 5 {
            return false;
        }
        let (ux, uy) =
            COMPASS_VECTORS[usize::from(self.compass % 8)];
        let along = f64::from(point.y)
            .mul_add(uy, f64::from(point.x) * ux);
        #[expect(
            clippy::cast_precision_loss,
            reason = "tick counts are far inside f64 exact range"
        )]
        let travelled = self.ticks as f64 * 0.45;
        let phase = (along - travelled).rem_euclid(18.0);
        phase < 4.0
    }

    /// Shape the whole field for a front: prevailing vector
    /// from the season heading plus veer, then per-cell
    /// exposure, lee shelter, flora drag, contour
    /// deflection, and gust bands.
    #[expect(
        clippy::too_many_lines,
        reason = "one field: exposure, shelter, deflection, gusts"
    )]
    pub fn shape(
        &mut self,
        front: Front,
        intensity: u8,
        season_wind: Direction,
        levels: &[u8],
        density: &[u8],
    ) {
        let (w, h) = (usize::from(self.width), usize::from(self.height));
        let area = w * h;
        if area == 0 {
            return;
        }
        let base_compass = i16::from(compass_of(season_wind));
        let compass = (base_compass + i16::from(self.veer_offset()))
            .rem_euclid(8);
        #[expect(
            clippy::cast_sign_loss,
            clippy::cast_possible_truncation,
            reason = "rem_euclid(8) is 0..8"
        )]
        {
            self.compass = compass as u8;
        }
        self.base_speed = front_base_speed(front, intensity);
        self.front_code = front_code(front);
        let (ux, uy) =
            COMPASS_VECTORS[usize::from(self.compass % 8)];
        // Perpendicular, for contour deflection.
        let (px, py) = (-uy, ux);
        let level_at = |x: i32, y: i32| -> i32 {
            if x < 0 || y < 0 || x >= i32::from(self.width)
                || y >= i32::from(self.height)
            {
                return 0;
            }
            #[expect(
                clippy::cast_sign_loss,
                reason = "bounds-checked positive above"
            )]
            let idx = y as usize * w + x as usize;
            i32::from(levels.get(idx).copied().unwrap_or(0))
        };
        self.vx = vec![0; area];
        self.vy = vec![0; area];
        self.shelter = vec![0; area];
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = usize::from(y) * w + usize::from(x);
                if x == 0 || y == 0 || x + 1 >= self.width
                    || y + 1 >= self.height
                {
                    // Border walls: no air inside the wall.
                    self.shelter[idx] = 9;
                    continue;
                }
                let level = level_at(i32::from(x), i32::from(y));
                let flora =
                    i32::from(density.get(idx).copied().unwrap_or(0));
                // Lee shelter: higher ground (or dense
                // flora) upwind blocks the flow; nearer and
                // taller blocks more.
                let mut shelter = 0i32;
                for step in 1..=3i32 {
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "board-scale offsets"
                    )]
                    let up_x =
                        i32::from(x) - (ux * f64::from(step)).round() as i32;
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "board-scale offsets"
                    )]
                    let up_y =
                        i32::from(y) - (uy * f64::from(step)).round() as i32;
                    let rise = level_at(up_x, up_y) - level;
                    if rise > 0 {
                        shelter += rise * (4 - step);
                    }
                    if up_x >= 0 && up_y >= 0
                        && up_x < i32::from(self.width)
                        && up_y < i32::from(self.height)
                    {
                        #[expect(
                            clippy::cast_sign_loss,
                            reason = "bounds-checked positive above"
                        )]
                        let up_idx =
                            up_y as usize * w + up_x as usize;
                        let up_flora = i32::from(
                            density.get(up_idx).copied().unwrap_or(0),
                        );
                        if up_flora >= 7 {
                            shelter += 4 - step;
                        }
                    }
                }
                shelter += flora / 2;
                let shelter = shelter.clamp(0, 9);
                #[expect(
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..=9 above"
                )]
                {
                    self.shelter[idx] = shelter as u8;
                }
                // Speed: exposed high ground runs fast,
                // shelter and flora drag slow the air,
                // gust bands add a travelling surge.
                let exposure = 0.08f64.mul_add(f64::from(level), 0.5);
                let drag = 0.04f64.mul_add(-f64::from(flora), 1.0);
                let lee = 0.085f64.mul_add(-f64::from(shelter), 1.0);
                let mut speed = f64::from(self.base_speed)
                    * exposure
                    * drag
                    * lee.max(0.25);
                if self.gusting_at(Point { x, y }) {
                    speed += 2.5;
                }
                let speed = speed.clamp(0.0, f64::from(WIND_MAX_SPEED));
                // Contour deflection: flow bends along the
                // hillside instead of through it.
                let grad_x = f64::from(
                    level_at(i32::from(x) + 1, i32::from(y))
                        - level_at(i32::from(x) - 1, i32::from(y)),
                );
                let grad_y = f64::from(
                    level_at(i32::from(x), i32::from(y) + 1)
                        - level_at(i32::from(x), i32::from(y) - 1),
                );
                let deflect = (0.07
                    * grad_y.mul_add(py, grad_x * px))
                    .clamp(-0.65, 0.65);
                let dir_x = px.mul_add(deflect, ux);
                let dir_y = py.mul_add(deflect, uy);
                let norm =
                    dir_x.hypot(dir_y).max(0.001);
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "speed clamped to 0..=9, components inside i8"
                )]
                {
                    self.vx[idx] =
                        (dir_x / norm * speed).round() as i8;
                    self.vy[idx] =
                        (dir_y / norm * speed).round() as i8;
                }
            }
        }
    }

    /// One head tick against the air. `heading` is the
    /// snake's current direction; `ate` = food/forage/prey
    /// reached this tick, which is what a wind-in-face
    /// approach pays on. The caller shapes the field first
    /// (`shape`) and settles stamina/prey/seeds from the
    /// head readings; points come back as events.
    pub fn on_head(
        &mut self,
        head: Point,
        heading: Direction,
        ate: bool,
    ) -> Vec<WindEvent> {
        self.ticks = self.ticks.saturating_add(1);
        self.gust_cooldown = self.gust_cooldown.saturating_sub(1);
        self.prey_wind_cooldown =
            self.prey_wind_cooldown.saturating_sub(1);
        let mut events = Vec::new();

        // Veering: the prevailing wind shifts a compass
        // point every VEER_TICKS; the caller re-shapes.
        let period = self.ticks / VEER_TICKS;
        if period != self.veer_index {
            self.veer_index = period;
            self.veers = self.veers.saturating_add(1);
            events.push(WindEvent::Veer {
                compass: self.compass,
            });
        }

        let speed = self.speed_at(head);
        let alignment = self.alignment_at(head, heading);
        self.head_speed = speed;
        self.head_alignment = alignment;
        self.head_sheltered = speed <= WIND_SHELTER_SPEED;
        self.head_gusting = self.gusting_at(head)
            && speed >= WIND_EXPOSED_SPEED;
        self.fastest_felt = self.fastest_felt.max(speed);
        if self.head_sheltered {
            self.shelter_ticks =
                self.shelter_ticks.saturating_add(1);
        }
        if speed >= WIND_EXPOSED_SPEED {
            self.exposed_ticks =
                self.exposed_ticks.saturating_add(1);
        }
        if self.head_gusting {
            self.gust_ticks = self.gust_ticks.saturating_add(1);
            if self.gust_cooldown == 0 {
                self.gust_cooldown = GUST_COOLDOWN;
                self.gusts_felt =
                    self.gusts_felt.saturating_add(1);
                events.push(WindEvent::Gust { speed });
            }
        }

        // Streaks only count on real steps.
        let mut stepped = false;
        if let Some(prev) = self.prev_head {
            let dx = i32::from(head.x) - i32::from(prev.x);
            let dy = i32::from(head.y) - i32::from(prev.y);
            if dx.abs() + dy.abs() == 1 {
                stepped = true;
            } else if dx.abs() + dy.abs() > 1 {
                // Wrap, portal, respawn: streaks break.
                self.downwind_streak = 0;
                self.tailwind_streak = 0;
            }
        }
        if stepped {
            if alignment <= -WIND_ALIGN_MIN {
                // Wind in face: prey scent comes to you,
                // yours blows away behind you.
                self.downwind_streak =
                    self.downwind_streak.saturating_add(1);
                self.best_downwind =
                    self.best_downwind.max(self.downwind_streak);
                self.headwind_ticks =
                    self.headwind_ticks.saturating_add(1);
                self.tailwind_streak = 0;
            } else if alignment >= WIND_ALIGN_MIN {
                self.tailwind_streak =
                    self.tailwind_streak.saturating_add(1);
                self.best_tailwind =
                    self.best_tailwind.max(self.tailwind_streak);
                self.tailwind_ticks =
                    self.tailwind_ticks.saturating_add(1);
                self.downwind_streak = 0;
                if self
                    .tailwind_streak
                    .is_multiple_of(TAILWIND_RUN_STREAK)
                {
                    self.tailwind_runs =
                        self.tailwind_runs.saturating_add(1);
                    events.push(WindEvent::TailwindRun {
                        streak: self.tailwind_streak,
                    });
                }
            } else {
                // Crosswind/shelter: streaks leak away.
                self.downwind_streak =
                    self.downwind_streak.saturating_sub(1);
                self.tailwind_streak =
                    self.tailwind_streak.saturating_sub(1);
            }
        }
        self.prev_head = Some(head);

        if ate {
            let points =
                Self::downwind_points(self.downwind_streak);
            if points > 0 {
                self.downwind_bonuses =
                    self.downwind_bonuses.saturating_add(1);
                self.downwind_points =
                    self.downwind_points.saturating_add(points);
                events.push(WindEvent::DownwindBonus {
                    streak: self.downwind_streak,
                    points,
                });
                self.downwind_streak = 0;
            }
        }
        events
    }

    /// Whether prey at `prey` would wind the snake at
    /// `head`: strong air at the head blowing from snake
    /// toward prey inside the radius. Cooldown-gated by
    /// the caller through `note_prey_winded`.
    #[must_use]
    pub fn prey_winds_snake(
        &self,
        head: Point,
        prey: Point,
    ) -> bool {
        if self.prey_wind_cooldown > 0 {
            return false;
        }
        let dx = i32::from(prey.x) - i32::from(head.x);
        let dy = i32::from(prey.y) - i32::from(head.y);
        let dist = dx.abs() + dy.abs();
        if dist == 0 || dist > i32::from(PREY_WIND_RADIUS) {
            return false;
        }
        let (vx, vy) = self.vector_at(head);
        let speed = self.speed_at(head);
        if speed < 5 {
            return false;
        }
        // Dot of wind with snake->prey offset, normalised
        // by distance: strongly positive = scent delivered.
        let dot = i32::from(vx) * dx + i32::from(vy) * dy;
        dot > i32::from(speed) * dist * 3 / 5
    }

    /// Record a prey-winded alert (starts the cooldown).
    pub const fn note_prey_winded(&mut self) {
        self.prey_wind_cooldown = PREY_WIND_COOLDOWN;
        self.prey_winded = self.prey_winded.saturating_add(1);
    }

    /// Run rank, air-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.downwind_bonuses >= 3
            && self.best_tailwind >= TAILWIND_RUN_STREAK
        {
            "Wind Reader"
        } else if self.downwind_bonuses >= 2
            || self.best_downwind >= 14
        {
            "Downwind Hunter"
        } else if self.downwind_bonuses >= 1
            || self.tailwind_runs >= 1
        {
            "Breeze Rider"
        } else if self.shelter_ticks >= 60 {
            "Lee Dweller"
        } else if self.ticks > 0 {
            "Still Air"
        } else {
            "Ungrown"
        }
    }

    /// HUD segment: compass, speed, and alignment live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let arrow =
            COMPASS_ARROWS[usize::from(self.compass % 8)];
        let state = if self.head_gusting {
            format!("gust {}", self.head_speed)
        } else if self.head_alignment >= WIND_ALIGN_MIN {
            format!("tailwind {}", self.head_alignment)
        } else if self.head_alignment <= -WIND_ALIGN_MIN {
            format!("in face {}", -self.head_alignment)
        } else if self.head_sheltered {
            "sheltered".to_string()
        } else {
            format!("air {}", self.head_speed)
        };
        let streak = if self.downwind_streak
            >= DOWNWIND_MIN_STREAK
        {
            format!(" · 🎯{}", self.downwind_streak)
        } else {
            String::new()
        };
        format!(
            "🌬 {arrow} {state}{streak} [']",
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🌬 Wind: {} base {} · {} tailwind/{} headwind ticks (best {}/{}) · {} downwind bonus(es) +{} pts · {} shelter/{} exposed/{} gust ticks ({} gust(s) felt, fastest {}) · {} veer(s) · {} seed(s) blown · {} prey winded · board {}% shelter, mean air {}.{} — {}",
            COMPASS_NAMES[usize::from(self.compass % 8)],
            self.base_speed,
            self.tailwind_ticks,
            self.headwind_ticks,
            self.best_tailwind,
            self.best_downwind,
            self.downwind_bonuses,
            self.downwind_points,
            self.shelter_ticks,
            self.exposed_ticks,
            self.gust_ticks,
            self.gusts_felt,
            self.fastest_felt,
            self.veers,
            self.seeds_blown,
            self.prey_winded,
            self.shelter_percent(),
            self.mean_speed_x10() / 10,
            self.mean_speed_x10() % 10,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow terrain, water, flora, and wind in dependency
    /// order if any of them is stale for this seed/board.
    pub fn ensure_wind(&mut self) {
        self.ensure_flora();
        self.wind.ensure(
            self.run_seed,
            self.width,
            self.height,
            &self.terrain.levels,
            &self.flora.density,
        );
    }

    /// Toggle the wind overlay (`'`), with audio +
    /// narration + chat confirmation like every view verb.
    pub fn toggle_wind_view(&mut self) -> bool {
        self.ensure_wind();
        let view = self.wind.toggle_view();
        self.emit_audio(AudioEvent::Wind {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Wind,
            if view {
                format!(
                    "Wind view on: air moving {}, {} percent of the board is shelter; approach prey with the wind in your face, ride tailwinds to recover stamina",
                    COMPASS_NAMES
                        [usize::from(self.wind.compass % 8)],
                    self.wind.shelter_percent()
                )
            } else {
                "Wind view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Wind: airflow {} (' toggles; wind in face hides your scent, tailwind refuels).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Wind tick (see `wind.rs`): shape the field for the
    /// live front, grade the head against the local vector,
    /// settle tail/headwind stamina, wind downwind prey,
    /// blow flora seeds, drift gust motes, and pay
    /// downwind-approach bonuses. Runs before the scent
    /// tick so plumes advect along this tick's air.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: shape, grade, stamina, prey, seeds"
    )]
    pub fn update_wind(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !WindEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_wind();
        let front = self.season.front;
        let intensity = self.season.intensity;
        let season_wind = self.season.wind_direction();
        // Re-shape every tick: gust bands travel and flora
        // grows/tramples under the air. 40x20 cells is
        // trivial next to the scent diffusion.
        let levels = self.terrain.levels.clone();
        let density = self.flora.density.clone();
        self.wind
            .shape(front, intensity, season_wind, &levels, &density);
        let head = self.snake.head();
        let heading = self.snake.direction;
        let ate = self.food_eaten_session > food_before
            || self.hunt.caught > hunt_before;
        let mut events = self.wind.on_head(head, heading, ate);

        // Tailwind refuels, headwind drains — by the local
        // vector, so shelter and ridges matter, and only at
        // sprint speed, where air resistance is real. This
        // replaces the season tick's flat Gale tailwind.
        let alignment = self.wind.head_alignment;
        if self.is_sprinting && alignment >= WIND_ALIGN_MIN {
            #[expect(
                clippy::cast_sign_loss,
                reason = "alignment checked positive above"
            )]
            let gain = TAILWIND_REFUEL_PER
                * f32::from(alignment as u8);
            let before = self.momentum.stamina;
            if let Some(event) = self.momentum.refuel(gain) {
                self.handle_momentum_events(vec![event]);
            }
            if self.momentum.stamina > before {
                self.wind.stamina_gained =
                    self.wind.stamina_gained.saturating_add(1);
            }
        } else if self.is_sprinting && alignment <= -WIND_ALIGN_MIN {
            #[expect(
                clippy::cast_sign_loss,
                reason = "alignment checked negative above"
            )]
            let drain = HEADWIND_DRAIN_PER
                * f32::from((-alignment) as u8);
            let before = self.momentum.stamina;
            self.momentum.stamina =
                (self.momentum.stamina - drain).max(0.0);
            if self.momentum.stamina < before {
                self.wind.stamina_lost =
                    self.wind.stamina_lost.saturating_add(1);
            }
        }

        // Prey downwind of strong air wind the snake and
        // bolt before it arrives.
        let prey_points: Vec<Point> =
            self.hunt.prey.iter().map(|prey| prey.point).collect();
        for point in prey_points {
            if self.wind.prey_winds_snake(head, point) {
                self.wind.note_prey_winded();
                self.hunt.alert_near(point, 3);
                events.push(WindEvent::PreyWinded);
                break;
            }
        }

        // Seed rain on the wind: strong air over mature
        // flora carries seeds a few cells downwind to
        // ground that can take them.
        if self.wind.base_speed >= SEED_WIND_SPEED {
            let roll = super::splitmix64(
                self.wind.seed
                    ^ self
                        .wind
                        .ticks
                        .wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
            );
            if roll.is_multiple_of(6) {
                let area = usize::from(self.width)
                    * usize::from(self.height);
                let idx = usize::try_from(roll >> 16)
                    .unwrap_or(0)
                    % area.max(1);
                let point = Point {
                    x: u16::try_from(
                        idx % usize::from(self.width).max(1),
                    )
                    .unwrap_or(0),
                    y: u16::try_from(
                        idx / usize::from(self.width).max(1),
                    )
                    .unwrap_or(0),
                };
                if self.flora.density_at(point)
                    >= super::MATURE_DENSITY
                    && self.wind.speed_at(point)
                        >= SEED_WIND_SPEED
                {
                    let (vx, vy) = self.wind.vector_at(point);
                    let tx = i32::from(point.x)
                        + i32::from(vx).signum() * 3;
                    let ty = i32::from(point.y)
                        + i32::from(vy).signum() * 3;
                    if tx > 0 && ty > 0
                        && tx < i32::from(self.width) - 1
                        && ty < i32::from(self.height) - 1
                    {
                        #[expect(
                            clippy::cast_sign_loss,
                            clippy::cast_possible_truncation,
                            reason = "bounds-checked positive above"
                        )]
                        let target = Point {
                            x: tx as u16,
                            y: ty as u16,
                        };
                        let tidx = usize::from(target.y)
                            * usize::from(self.width)
                            + usize::from(target.x);
                        let can_take = self
                            .flora
                            .density
                            .get(tidx)
                            .copied()
                            .unwrap_or(9)
                            < self
                                .flora
                                .capacity
                                .get(tidx)
                                .copied()
                                .unwrap_or(0)
                            && self.flora.moisture_at(target) >= 2;
                        if can_take {
                            if let Some(cell) =
                                self.flora.density.get_mut(tidx)
                            {
                                *cell = (*cell + 1)
                                    .min(super::MAX_DENSITY);
                            }
                            if let Some(cell) =
                                self.flora.kind.get_mut(tidx)
                                && *cell == 0
                            {
                                *cell =
                                    super::FloraKind::Grass
                                        .code();
                            }
                            self.wind.seeds_blown = self
                                .wind
                                .seeds_blown
                                .saturating_add(1);
                            if self.wind.seeds_blown.is_multiple_of(5) {
                                events.push(
                                    WindEvent::SeedsBlown {
                                        total: self
                                            .wind
                                            .seeds_blown,
                                    },
                                );
                            }
                        }
                    }
                }
            }
        }

        // Gust motes: visible air. A hashed handful of
        // cells spawn motes drifting with the local vector.
        if self.wind.head_speed >= 4
            && self.wind.ticks.is_multiple_of(2)
        {
            let (vx, vy) = self.wind.vector_at(head);
            let mut mote = super::Particle::new(
                f32::from(head.x),
                f32::from(head.y),
                f32::from(vx) * 0.045,
                f32::from(vy) * 0.045,
                26.0,
                super::ParticleKind::Mote,
                crate::color::Color::Cyan,
            );
            mote.size = 0.5;
            mote.drag = 0.99;
            mote.gravity = 0.0;
            self.particles.push(mote);
        }

        for event in events {
            match event {
                WindEvent::DownwindBonus { streak, points } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wind {
                        moment: 0,
                        detail: u8::try_from(streak.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!(
                            "🌬 DOWNWIND {streak} +{points}"
                        ),
                        crate::color::Color::Cyan,
                    );
                    if points >= 18 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Wind,
                            format!(
                                "Downwind approach: ate after {streak} wind-in-face steps, +{points} points"
                            ),
                        );
                    }
                },
                WindEvent::TailwindRun { streak } => {
                    self.emit_audio(AudioEvent::Wind {
                        moment: 1,
                        detail: u8::try_from(streak.min(15))
                            .unwrap_or(15),
                    });

                },
                WindEvent::Gust { speed } => {
                    self.emit_audio(AudioEvent::Wind {
                        moment: 2,
                        detail: speed,
                    });

                },
                WindEvent::Veer { compass } => {
                    self.emit_audio(AudioEvent::Wind {
                        moment: 4,
                        detail: compass,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wind,
                        format!(
                            "The wind veers {}",
                            COMPASS_NAMES
                                [usize::from(compass % 8)]
                        ),
                    );
                },
                WindEvent::SeedsBlown { total } => {
                    self.emit_audio(AudioEvent::Wind {
                        moment: 5,
                        detail: u8::try_from(total.min(15))
                            .unwrap_or(15),
                    });

                },
                WindEvent::PreyWinded => {
                    self.emit_audio(AudioEvent::Wind {
                        moment: 6,
                        detail: self.wind.head_speed,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌬 PREY WINDED YOU".to_string(),
                        crate::color::Color::Yellow,
                    );
                },
            }
        }
    }
}
