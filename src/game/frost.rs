//! Frost Engine: the pond finally holds you up
//! (and then doesn't).
//!
//! Playtest evidence (2026-12-29, headless
//! autopilot runs, seeds 1-2): water and cold had
//! no surface. The Water Engine routed rivers the
//! snake swam through at one speed in every
//! season, the Thermal Engine chilled the body,
//! the Dew Engine frosted the grass, the Season
//! Engine turned to winter — and the pond itself
//! never changed. Movement was identical on every
//! surface the game had: grass, river, and the
//! middle of a frozen lake all took turns the
//! same way, so winter was a palette, not a
//! place. The only ice in the game was the static
//! `IceRink` mode's tiles, which block turns
//! outright and never form, crack, or melt.
//!
//! The Frost Engine gives still water a skin:
//!
//! * **Ice forms where the pond skin runs cold.**
//!   Every water cell gets a skin temperature from
//!   the season and front, the sun on it, its
//!   depth (shallows freeze first), the hoarfrost
//!   already on its banks, and its elevation.
//!   Below the freeze line the cell gains chill
//!   credit and thickens layer by layer (0..=9);
//!   above the melt line it thins the same way.
//!   Flame on or beside a cell melts it fast, so
//!   a wildfire eats the pond edge first.
//! * **Thickness is strength, and it talks.**
//!   Skin and thin ice (1..=3) creak under the
//!   snake — sooner when sprinting, sooner when
//!   the body is long and heavy. Cracks spread to
//!   neighbours, seal slowly in hard cold, and at
//!   full crack the ice breaks: breakthrough,
//!   cold shock to the body, stamina spent
//!   hauling out, and a hole that only refreezes
//!   to a treacherous skin before it can bear
//!   weight again.
//! * **Sliding is the verb.** On bearing or thick
//!   ice the snake glides: momentum builds with
//!   every straight cell, and the first turn
//!   asked for at speed is lagged one tick —
//!   requeued, not eaten — so the head carries
//!   one cell further than the hands wanted.
//!   A clean crossing of six or more ice cells
//!   pays points scaled by distance and the
//!   thickest ice crossed; long glides pay
//!   milestones. Thin ice is the shortcut that
//!   might not hold; thick ice is the road that
//!   will not turn.
//! * **Rime and breath.** Banks beside the ice
//!   and hoarfrosted grass whiten with rime that
//!   melts back in warmth; thick ice sparkles in
//!   deterministic glints, and in hard cold the
//!   snake's breath fogs the cell ahead of its
//!   head.
//!
//! Tuning from the staged screenshot run: at a
//! 2.5-degree freeze line only winter cold fronts
//! ever froze; at 4.5 degrees winter-clear
//! shallows and autumn-frost edges skin over thin
//! while deep water stays open, so thin-ice risk
//! shows up before the pond locks.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same winter always
//! freezes the same pond, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Thickest ice a cell can grow.
pub const FROST_ICE_MAX: u8 = 9;
/// Skin temperature (milli-degrees) at or below
/// which a water cell gains chill.
pub const FROST_FREEZE_SKIN_MILLI: i32 = 4_500;
/// Skin temperature above which ice thins.
pub const FROST_MELT_SKIN_MILLI: i32 = 7_000;
/// Chill/warmth credit one layer costs.
pub const FROST_LAYER_CREDIT: i32 = 60;
/// Thickness at or below which ice is thin.
pub const FROST_THIN_MAX: u8 = 3;
/// Thickness from which the snake slides.
pub const FROST_SLIDE_MIN: u8 = 5;
/// Momentum a glide needs before turns lag.
pub const FROST_SLIDE_MOMENTUM_MIN: u8 = 2;
/// Crack at which the ice warns (creaks).
pub const FROST_CRACK_WARN: u8 = 5;
/// Crack at which the ice breaks through.
pub const FROST_CRACK_BREAK: u8 = 9;
/// Body length that counts as a heavy load.
pub const FROST_HEAVY_LEN: usize = 32;
/// Ice cells a clean crossing must span to pay.
pub const FROST_CROSSING_MIN: u32 = 6;
/// Ticks a breakthrough hole stays treacherous.
pub const FROST_HOLE_TICKS: u8 = 90;
/// Ice cells that count as the pond freezing over.
pub const FROST_FREEZE_OVER_CELLS: u32 = 24;
/// Ticks between creak announcements.
pub const FROST_CREAK_COOLDOWN: u32 = 120;
/// Ticks between refreeze announcements.
pub const FROST_REFREEZE_COOLDOWN: u32 = 300;
/// Stamina a breakthrough costs hauling out.
pub const FROST_BREAKTHROUGH_STAMINA: f32 = 18.0;
/// Body milli-degrees a breakthrough shocks away.
pub const FROST_BREAKTHROUGH_CHILL_MILLI: i32 = 2_500;

/// What one cell's surface is right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum IceClass {
    #[default]
    Open,
    Skin,
    Thin,
    Bearing,
    Thick,
    Hole,
}

impl IceClass {
    /// Class from thickness and hole state.
    #[must_use]
    pub const fn of(thickness: u8, hole: bool) -> Self {
        if hole && thickness <= 1 {
            Self::Hole
        } else {
            match thickness {
                0 => Self::Open,
                1 => Self::Skin,
                2..=3 => Self::Thin,
                4..=6 => Self::Bearing,
                _ => Self::Thick,
            }
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Open => "open water",
            Self::Skin => "skin ice",
            Self::Thin => "thin ice",
            Self::Bearing => "bearing ice",
            Self::Thick => "thick ice",
            Self::Hole => "breakthrough hole",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Skin => "skin",
            Self::Thin => "thin",
            Self::Bearing => "bearing",
            Self::Thick => "thick",
            Self::Hole => "hole",
        }
    }
}

/// The pond's reading of itself right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum FrostState {
    #[default]
    Open,
    Skinning,
    Bearing,
    Locked,
    Thawing,
}

impl FrostState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Skinning => "skinning over",
            Self::Bearing => "bearing",
            Self::Locked => "locked",
            Self::Thawing => "thawing",
        }
    }
}

/// The landscape fields one frost tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrostFields<'a> {
    /// Water depth per cell (0 = dry land).
    pub depth: &'a [u8],
    /// Sunlight per cell, 0..=255.
    pub sun: &'a [u8],
    /// Hoarfrost per cell from the Dew Engine.
    pub dew_frost: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell.
    pub level: &'a [u8],
}

impl FrostFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8) {
        (
            self.depth.get(idx).copied().unwrap_or(0),
            self.sun.get(idx).copied().unwrap_or(128),
            self.dew_frost.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
        )
    }
}

/// Skin temperature of one water cell.
///
/// Milli-degrees: the season and front set the
/// air, the sun warms the surface at half the
/// rate it warms dry ground, shallows run colder
/// than deep water (they freeze first and melt
/// first), hoarfrost on the banks and elevation
/// both pull the skin down. Pure, so tests and
/// staged playtests can reason about one cell.
#[must_use]
pub fn frost_skin_milli(
    season: Season,
    front: Front,
    intensity: u8,
    depth: u8,
    sun: u8,
    dew_frost: u8,
    level: u8,
) -> i32 {
    let air = super::season_base_milli(season)
        + super::front_delta_milli(front, intensity);
    let solar = i32::from(sun) * 6_000 / 255;
    // Depth 1 skins over first; depth 4 holds
    // its warmth longest.
    let shallows = (4 - i32::from(depth.min(4))) * 700;
    let rime = i32::from(dew_frost.min(9)) * 350;
    let lapse = i32::from(level.min(9)) * 250;
    air + solar - shallows - rime - lapse
}

/// Crack stress of one tick under the snake.
///
/// Adds to ice of `thickness`: thin ice complains
/// under any snake, sprinting and a long heavy
/// body each add their share, and thick ice only
/// notices a sprinting heavyweight.
#[must_use]
pub const fn frost_load_stress(
    thickness: u8,
    sprinting: bool,
    body_len: usize,
) -> u8 {
    if thickness == 0 {
        return 0;
    }
    let heavy = body_len >= FROST_HEAVY_LEN;
    let base = match thickness {
        1..=2 => 2,
        3 => 1,
        4..=5 => (sprinting && heavy) as u8,
        _ => (sprinting && body_len >= 40) as u8,
    };
    let extra = if thickness <= FROST_THIN_MAX {
        sprinting as u8 + heavy as u8
    } else {
        0
    };
    base + extra
}

/// Points for a clean crossing: distance, plus
/// the thickest ice trusted, capped so one long
/// lake cannot outpay a level.
#[must_use]
pub const fn frost_crossing_points(
    cells: u32,
    peak_thickness: u8,
) -> u32 {
    let points = cells / 2 + peak_thickness as u32;
    if points > 40 { 40 } else { points }
}

/// Something the frost engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrostEvent {
    /// The pond froze over (enough ice to cross).
    FreezeOver { cells: u32 },
    /// Ice under the head is cracking audibly.
    Creak { crack: u8, thickness: u8 },
    /// The ice broke; the snake went through.
    Breakthrough { thickness: u8, glide: u32 },
    /// A clean crossing paid.
    Crossing {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// A long glide reached a milestone.
    Glide { streak: u32, points: u32 },
    /// The ice fell back below half its peak.
    Thaw { cells: u32, peak: u32 },
    /// A breakthrough hole bore weight again.
    Refreeze { cells: u32 },
}

/// The pond's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus freeze/thaw/lag latches, like neighbouring engines"
)]
#[serde(default)]
pub struct FrostEngine {
    /// Ice marks visible (`|` toggles). Survives
    /// reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Ice thickness 0..=`FROST_ICE_MAX` per cell.
    pub thickness: Vec<u8>,
    /// Crack stress 0..=`FROST_CRACK_BREAK` per
    /// cell.
    pub crack: Vec<u8>,
    /// Rime whitening 0..=9 on dry cells.
    pub rime: Vec<u8>,
    /// Breakthrough-hole countdown per cell.
    pub hole: Vec<u8>,
    /// Chill credit toward the next layer (or
    /// warmth credit, negative, toward losing
    /// one).
    pub chill: Vec<i16>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell and heading as of the last tick.
    pub head: Point,
    pub direction: Direction,
    /// The pond's state as of the last tick.
    pub state: FrostState,
    /// Water / ice / thin / thick / cracked /
    /// rime / hole cells as of the last tick.
    pub water_cells: u32,
    pub ice_cells: u32,
    pub thin_cells: u32,
    pub thick_cells: u32,
    pub cracked_cells: u32,
    pub rime_cells: u32,
    pub hole_cells: u32,
    /// Mean skin temperature over water cells.
    pub mean_skin_milli: i32,
    /// Skin temperature at the head.
    pub head_skin_milli: i32,
    /// Ice under the head as of the last tick.
    pub head_thickness: u8,
    pub head_crack: u8,
    /// Consecutive ice cells under the head.
    pub glide_streak: u32,
    /// Slide momentum 0..=9 from the glide.
    pub momentum: u8,
    /// Ice cells spanned by the current crossing.
    pub crossing_cells: u32,
    /// Thickest ice in the current crossing.
    pub crossing_peak: u8,
    // Run ledger.
    pub ticks: u64,
    pub freeze_overs: u32,
    pub thaws: u32,
    pub creaks: u32,
    pub breakthroughs: u32,
    pub crossings: u32,
    pub crossing_points: u32,
    pub glide_milestones: u32,
    pub glide_points: u32,
    pub refreezes: u32,
    pub slide_lags: u32,
    pub best_glide: u32,
    pub peak_ice_cells: u32,
    pub peak_thickness: u8,
    pub ice_ticks: u64,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_direction: Option<Direction>,
    lag_spent: bool,
    frozen_over: bool,
    thawed: bool,
    creak_cooldown: u32,
    refreeze_cooldown: u32,
    glide_paid: u32,
}

impl Default for FrostEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            thickness: Vec::new(),
            crack: Vec::new(),
            rime: Vec::new(),
            hole: Vec::new(),
            chill: Vec::new(),
            generated: false,
            head: Point::default(),
            direction: Direction::Up,
            state: FrostState::Open,
            water_cells: 0,
            ice_cells: 0,
            thin_cells: 0,
            thick_cells: 0,
            cracked_cells: 0,
            rime_cells: 0,
            hole_cells: 0,
            mean_skin_milli: 15_000,
            head_skin_milli: 15_000,
            head_thickness: 0,
            head_crack: 0,
            glide_streak: 0,
            momentum: 0,
            crossing_cells: 0,
            crossing_peak: 0,
            ticks: 0,
            freeze_overs: 0,
            thaws: 0,
            creaks: 0,
            breakthroughs: 0,
            crossings: 0,
            crossing_points: 0,
            glide_milestones: 0,
            glide_points: 0,
            refreezes: 0,
            slide_lags: 0,
            best_glide: 0,
            peak_ice_cells: 0,
            peak_thickness: 0,
            ice_ticks: 0,
            toggles: 0,
            prev_head: None,
            prev_direction: None,
            lag_spent: false,
            frozen_over: false,
            thawed: false,
            creak_cooldown: 0,
            refreeze_cooldown: 0,
            glide_paid: 0,
        }
    }
}

impl FrostEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized on the next tick.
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

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.thickness.len() == self.cells()
            && !self.thickness.is_empty()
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
        self.thickness = vec![0; cells];
        self.crack = vec![0; cells];
        self.rime = vec![0; cells];
        self.hole = vec![0; cells];
        self.chill = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.thickness.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn thickness_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.thickness.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn crack_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.crack.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn rime_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.rime.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn hole_at(&self, point: Point) -> bool {
        self.index(point)
            .and_then(|idx| self.hole.get(idx).copied())
            .unwrap_or(0)
            > 0
    }

    /// Surface class at a cell.
    #[must_use]
    pub fn class_at(&self, point: Point) -> IceClass {
        IceClass::of(self.thickness_at(point), self.hole_at(point))
    }

    /// Stage ice directly (tests, staged playtests,
    /// screenshot): thickness set, crack and hole
    /// cleared.
    pub fn set_ice(&mut self, point: Point, thickness: u8) {
        if let Some(idx) = self.index(point) {
            if let Some(cell) = self.thickness.get_mut(idx) {
                *cell = thickness.min(FROST_ICE_MAX);
            }
            if let Some(cell) = self.crack.get_mut(idx) {
                *cell = 0;
            }
            if let Some(cell) = self.hole.get_mut(idx) {
                *cell = 0;
            }
        }
    }

    /// Ice as a permille of the water it covers.
    #[must_use]
    pub const fn coverage_permille(&self) -> u32 {
        if self.water_cells == 0 {
            return 0;
        }
        self.ice_cells * 1_000 / self.water_cells
    }

    /// Mean thickness over ice cells, in tenths.
    #[must_use]
    pub fn mean_thickness_tenths(&self) -> u32 {
        if self.ice_cells == 0 {
            return 0;
        }
        let sum: u32 = self
            .thickness
            .iter()
            .map(|&t| u32::from(t))
            .sum();
        sum * 10 / self.ice_cells
    }

    /// Whether the head is on ice thin or cracked
    /// enough to deserve a loud HUD.
    #[must_use]
    pub const fn head_in_danger(&self) -> bool {
        (self.head_thickness > 0
            && self.head_thickness <= FROST_THIN_MAX)
            || self.head_crack >= FROST_CRACK_WARN
    }

    /// The slide verb, asked at turn-application
    /// time: on slippery ice at momentum, the
    /// first turn lags one tick (the caller
    /// requeues it, so the intent is delayed, not
    /// eaten). Returns true when this turn must
    /// wait. One lag per glide: once the snake has
    /// carried through and turned, it has grip
    /// again until the next straight run builds.
    pub fn try_slide_lag(
        &mut self,
        head: Point,
        current: Direction,
        new: Direction,
    ) -> bool {
        if new == current
            || self.lag_spent
            || self.momentum < FROST_SLIDE_MOMENTUM_MIN
            || self.thickness_at(head) < FROST_SLIDE_MIN
        {
            return false;
        }
        self.lag_spent = true;
        self.slide_lags = self.slide_lags.saturating_add(1);
        true
    }

    /// Cell the breath fogs in hard cold: one step
    /// ahead of the head, on a slow pulse.
    #[must_use]
    pub fn breath_point(&self) -> Option<Point> {
        if self.head_skin_milli > 1_000 || self.ticks % 16 >= 4 {
            return None;
        }
        let (dx, dy): (i32, i32) = match self.direction {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let x = i32::from(self.head.x) + dx;
        let y = i32::from(self.head.y) + dy;
        if x < 1
            || y < 1
            || x + 1 >= i32::from(self.width)
            || y + 1 >= i32::from(self.height)
        {
            return None;
        }
        #[expect(
            clippy::cast_sign_loss,
            clippy::cast_possible_truncation,
            reason = "bounds checked above"
        )]
        Some(Point {
            x: x as u16,
            y: y as u16,
        })
    }

    /// One tick of the pond: grow and melt the
    /// skin, whiten the banks, load the ice under
    /// the head, and advance the glide / crossing
    /// arcs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: skin physics, load, glide arcs"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        direction: Direction,
        sprinting: bool,
        body_len: usize,
        season: Season,
        front: Front,
        intensity: u8,
        fields: FrostFields<'_>,
    ) -> Vec<FrostEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.thickness.len() != cells {
            self.thickness = vec![0; cells];
            self.crack = vec![0; cells];
            self.rime = vec![0; cells];
            self.hole = vec![0; cells];
            self.chill = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.direction = direction;
        self.creak_cooldown =
            self.creak_cooldown.saturating_sub(1);
        self.refreeze_cooldown =
            self.refreeze_cooldown.saturating_sub(1);
        let width = usize::from(self.width).max(1);

        // Skin physics over every cell. Water cells
        // gain or lose layers; dry cells only rime.
        let mut water = 0u32;
        let mut skin_sum = 0i64;
        let mut refroze = 0u32;
        for idx in 0..cells {
            let (depth, sun, dew_frost, flame, level) =
                fields.at(idx);
            let skin = frost_skin_milli(
                season, front, intensity, depth, sun,
                dew_frost, level,
            );
            if self.index(head) == Some(idx) {
                self.head_skin_milli = skin;
            }
            if depth == 0 {
                if self.thickness[idx] > 0 {
                    // The water left (flood/drought
                    // shift): the ice goes with it.
                    self.thickness[idx] = 0;
                    self.crack[idx] = 0;
                    self.hole[idx] = 0;
                    self.chill[idx] = 0;
                }
                continue;
            }
            water += 1;
            skin_sum += i64::from(skin);
            self.rime[idx] = 0;
            // Flame on the cell, or a strong flame
            // beside it, eats ice outright.
            let neighbours = [
                idx.checked_sub(1),
                Some(idx + 1),
                idx.checked_sub(width),
                Some(idx + width),
            ];
            let fire_near = flame > 0
                || neighbours.iter().flatten().any(|&n| {
                    fields.flame.get(n).copied().unwrap_or(0)
                        >= 4
                });
            if self.hole[idx] > 0 {
                self.hole[idx] -= 1;
            }
            let credit = if fire_near {
                -30
            } else if skin <= FROST_FREEZE_SKIN_MILLI {
                // Colder skin, faster growth; a hole
                // only skins over until it settles.
                let cold = (FROST_FREEZE_SKIN_MILLI - skin)
                    / 1_000
                    + 1;
                if self.hole[idx] > FROST_HOLE_TICKS / 2
                    && self.thickness[idx] >= 1
                {
                    0
                } else {
                    cold.min(8)
                }
            } else if skin >= FROST_MELT_SKIN_MILLI {
                let warm =
                    (skin - FROST_MELT_SKIN_MILLI) / 1_000 + 1;
                -warm.min(8)
            } else {
                // Between the lines the pond holds
                // what it has; credit decays.
                self.chill[idx] /= 2;
                0
            };
            #[expect(
                clippy::cast_possible_truncation,
                reason = "credit is clamped to one layer"
            )]
            {
                self.chill[idx] = (i32::from(self.chill[idx])
                    + credit)
                    .clamp(
                        -FROST_LAYER_CREDIT,
                        FROST_LAYER_CREDIT,
                    ) as i16;
            }
            if i32::from(self.chill[idx]) >= FROST_LAYER_CREDIT
            {
                self.chill[idx] = 0;
                if self.thickness[idx] < FROST_ICE_MAX {
                    let was_hole = self.hole[idx] > 0;
                    self.thickness[idx] += 1;
                    if was_hole && self.thickness[idx] >= 2 {
                        self.hole[idx] = 0;
                        refroze += 1;
                    }
                }
            } else if i32::from(self.chill[idx])
                <= -FROST_LAYER_CREDIT
            {
                self.chill[idx] = 0;
                self.thickness[idx] =
                    self.thickness[idx].saturating_sub(1);
                if self.thickness[idx] == 0 {
                    self.crack[idx] = 0;
                }
            }
            // Hard cold seals cracks slowly; warmth
            // lets them gape.
            if self.crack[idx] > 0
                && skin <= FROST_FREEZE_SKIN_MILLI
                && (self.ticks + idx as u64).is_multiple_of(8)
            {
                self.crack[idx] -= 1;
            }
        }
        self.water_cells = water;
        self.mean_skin_milli = if water > 0 {
            i32::try_from(skin_sum / i64::from(water))
                .unwrap_or(15_000)
        } else {
            15_000
        };
        if refroze > 0 {
            self.refreezes =
                self.refreezes.saturating_add(refroze);
            if self.refreeze_cooldown == 0 {
                self.refreeze_cooldown =
                    FROST_REFREEZE_COOLDOWN;
                events.push(FrostEvent::Refreeze {
                    cells: refroze,
                });
            }
        }

        // Rime on dry ground: hoarfrosted grass and
        // the banks of bearing ice whiten; warmth
        // takes it back. One step per cell per
        // twelve ticks, offset so the board does
        // not pulse in unison.
        for idx in 0..cells {
            let (depth, sun, dew_frost, flame, level) =
                fields.at(idx);
            if depth > 0 {
                continue;
            }
            let skin = frost_skin_milli(
                season, front, intensity, 1, sun,
                dew_frost, level,
            );
            let bank = [
                idx.checked_sub(1),
                Some(idx + 1),
                idx.checked_sub(width),
                Some(idx + width),
            ]
            .iter()
            .flatten()
            .filter_map(|&n| self.thickness.get(n).copied())
            .max()
            .unwrap_or(0);
            let target = if flame > 0
                || skin >= FROST_MELT_SKIN_MILLI
            {
                0
            } else if bank >= 4 {
                5
            } else if dew_frost >= 4 {
                dew_frost - 2
            } else if bank >= 1 {
                3
            } else {
                0
            };
            if (self.ticks + idx as u64).is_multiple_of(12) {
                if self.rime[idx] < target {
                    self.rime[idx] += 1;
                } else if self.rime[idx] > target {
                    self.rime[idx] -= 1;
                }
            }
        }

        // Census of the surface as it now stands.
        self.ice_cells = 0;
        self.thin_cells = 0;
        self.thick_cells = 0;
        self.cracked_cells = 0;
        self.rime_cells = 0;
        self.hole_cells = 0;
        for idx in 0..cells {
            let t = self.thickness[idx];
            if t > 0 {
                self.ice_cells += 1;
                if t <= FROST_THIN_MAX {
                    self.thin_cells += 1;
                }
                if t >= 7 {
                    self.thick_cells += 1;
                }
                self.peak_thickness =
                    self.peak_thickness.max(t);
            }
            if self.crack[idx] >= FROST_CRACK_WARN {
                self.cracked_cells += 1;
            }
            if self.rime[idx] >= 2 {
                self.rime_cells += 1;
            }
            if self.hole[idx] > 0 {
                self.hole_cells += 1;
            }
        }
        if self.ice_cells > 0 {
            self.ice_ticks = self.ice_ticks.saturating_add(1);
        }
        self.peak_ice_cells =
            self.peak_ice_cells.max(self.ice_cells);
        self.state = if self.ice_cells == 0 {
            FrostState::Open
        } else if self.mean_skin_milli
            >= FROST_MELT_SKIN_MILLI
        {
            FrostState::Thawing
        } else if self.thick_cells * 2 >= self.ice_cells
            && self.coverage_permille() >= 600
        {
            FrostState::Locked
        } else if self.thin_cells * 2 < self.ice_cells {
            FrostState::Bearing
        } else {
            FrostState::Skinning
        };

        // Freeze-over and thaw episodes, latched so
        // each speaks once.
        if !self.frozen_over
            && self.ice_cells >= FROST_FREEZE_OVER_CELLS
        {
            self.frozen_over = true;
            self.thawed = false;
            self.freeze_overs =
                self.freeze_overs.saturating_add(1);
            events.push(FrostEvent::FreezeOver {
                cells: self.ice_cells,
            });
        }
        if self.frozen_over
            && !self.thawed
            && self.peak_ice_cells >= FROST_FREEZE_OVER_CELLS
            && self.ice_cells * 2 < self.peak_ice_cells
        {
            self.thawed = true;
            self.frozen_over = false;
            self.thaws = self.thaws.saturating_add(1);
            events.push(FrostEvent::Thaw {
                cells: self.ice_cells,
                peak: self.peak_ice_cells,
            });
        }

        // The head's account with the ice.
        let head_idx = self.index(head);
        let head_t = head_idx
            .and_then(|idx| self.thickness.get(idx).copied())
            .unwrap_or(0);
        let stepped = self.prev_head != Some(head);
        let turned = self
            .prev_direction
            .is_some_and(|prev| prev != direction);
        if turned {
            // Grip regained: the next straight run
            // must build its own momentum.
            self.lag_spent = false;
            self.momentum /= 2;
        }
        if head_t > 0 {
            if stepped {
                self.glide_streak =
                    self.glide_streak.saturating_add(1);
                self.crossing_cells =
                    self.crossing_cells.saturating_add(1);
                self.crossing_peak =
                    self.crossing_peak.max(head_t);
            }
            self.best_glide =
                self.best_glide.max(self.glide_streak);
            self.momentum = u8::try_from(
                (self.glide_streak / 2).min(9),
            )
            .unwrap_or(9);
            if sprinting {
                self.momentum =
                    self.momentum.saturating_add(2).min(9);
            }
            // Glide milestones every twenty cells.
            let milestone = self.glide_streak / 20;
            if milestone > self.glide_paid {
                self.glide_paid = milestone;
                let points = self.glide_streak / 2;
                self.glide_milestones =
                    self.glide_milestones.saturating_add(1);
                self.glide_points =
                    self.glide_points.saturating_add(points);
                events.push(FrostEvent::Glide {
                    streak: self.glide_streak,
                    points,
                });
            }
            // Load: the ice answers the weight.
            if let Some(idx) = head_idx {
                let stress = frost_load_stress(
                    head_t, sprinting, body_len,
                );
                if stress > 0 {
                    self.crack[idx] = self.crack[idx]
                        .saturating_add(stress)
                        .min(FROST_CRACK_BREAK);
                    // Cracks run to the neighbours.
                    if self.crack[idx] >= 7 {
                        for n in [
                            idx.checked_sub(1),
                            Some(idx + 1),
                            idx.checked_sub(width),
                            Some(idx + width),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            if let Some(cell) =
                                self.crack.get_mut(n)
                                && self
                                    .thickness
                                    .get(n)
                                    .copied()
                                    .unwrap_or(0)
                                    > 0
                            {
                                *cell = (*cell + 1)
                                    .min(FROST_CRACK_BREAK - 1);
                            }
                        }
                    }
                }
                let crack_now = self.crack[idx];
                if crack_now >= FROST_CRACK_BREAK {
                    // Through. The hole skins over
                    // treacherously before it bears.
                    self.thickness[idx] = 0;
                    self.crack[idx] = 0;
                    self.hole[idx] = FROST_HOLE_TICKS;
                    self.chill[idx] = 0;
                    self.breakthroughs =
                        self.breakthroughs.saturating_add(1);
                    events.push(FrostEvent::Breakthrough {
                        thickness: head_t,
                        glide: self.glide_streak,
                    });
                    self.glide_streak = 0;
                    self.glide_paid = 0;
                    self.momentum = 0;
                    self.crossing_cells = 0;
                    self.crossing_peak = 0;
                    self.lag_spent = false;
                } else if crack_now >= FROST_CRACK_WARN
                    && self.creak_cooldown == 0
                {
                    self.creak_cooldown = FROST_CREAK_COOLDOWN;
                    self.creaks =
                        self.creaks.saturating_add(1);
                    events.push(FrostEvent::Creak {
                        crack: crack_now,
                        thickness: head_t,
                    });
                }
            }
        } else {
            // Off the ice: a finished crossing pays,
            // momentum dies on the bank.
            if self.crossing_cells >= FROST_CROSSING_MIN {
                let points = frost_crossing_points(
                    self.crossing_cells,
                    self.crossing_peak,
                );
                self.crossings =
                    self.crossings.saturating_add(1);
                self.crossing_points =
                    self.crossing_points.saturating_add(points);
                events.push(FrostEvent::Crossing {
                    points,
                    cells: self.crossing_cells,
                    total: self.crossings,
                });
            }
            self.glide_streak = 0;
            self.glide_paid = 0;
            self.momentum = 0;
            self.crossing_cells = 0;
            self.crossing_peak = 0;
            self.lag_spent = false;
        }
        self.head_thickness = head_idx
            .and_then(|idx| self.thickness.get(idx).copied())
            .unwrap_or(0);
        self.head_crack = head_idx
            .and_then(|idx| self.crack.get(idx).copied())
            .unwrap_or(0);
        self.prev_head = Some(head);
        self.prev_direction = Some(direction);
        events
    }

    /// Board glyph at a cell: hole, cracking ice,
    /// and the thickness ladder read first; rime
    /// whitens dry ground; thick ice sparkles on
    /// a deterministic glint.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        let thickness = self.thickness_at(point);
        if thickness > 0 || self.hole_at(point) {
            if self.hole_at(point) && thickness <= 1 {
                return Some('◎');
            }
            if self.crack_at(point) >= FROST_CRACK_WARN {
                return Some('╳');
            }
            return Some(match thickness {
                1 => '·',
                2..=3 => '◇',
                4..=6 => '⬡',
                _ => {
                    let glint = (u64::from(point.x) * 31
                        + u64::from(point.y) * 17
                        + self.ticks / 8)
                        % 23;
                    if glint == 0 { '✦' } else { '⬢' }
                },
            });
        }
        match self.rime_at(point) {
            5..=9 => Some('✻'),
            2..=4 => Some('✼'),
            _ => None,
        }
    }

    /// Whether the mark at a cell must read
    /// through flora and water glyphs (ice and
    /// holes do; light rime does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.thickness_at(point) >= 2
            || self.hole_at(point)
            || self.crack_at(point) >= FROST_CRACK_WARN
            || self.rime_at(point) >= 5
    }

    /// Glyph colour (r, g, b) at a cell: pale
    /// blue deepening with thickness, amber where
    /// the ice is cracking, dark water in a hole,
    /// near-white rime.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        let thickness = self.thickness_at(point);
        if self.hole_at(point) && thickness <= 1 {
            return Some((40, 90, 140));
        }
        if thickness > 0 {
            if self.crack_at(point) >= FROST_CRACK_WARN {
                return Some((240, 180, 120));
            }
            return Some(match thickness {
                1 => (150, 200, 235),
                2..=3 => (110, 175, 225),
                4..=6 => (125, 190, 238),
                _ => (145, 205, 248),
            });
        }
        if self.rime_at(point) >= 2 {
            return Some((218, 236, 246));
        }
        None
    }

    /// Web/screenshot wash: ice as a pale sheet
    /// whose opacity is its thickness, rime as a
    /// faint whitening, breath as a brief fog.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let thickness = self.thickness_at(point);
        if thickness > 0 || self.hole_at(point) {
            let color = self.color_at(point)?;
            let alpha = if self.hole_at(point)
                && thickness <= 1
            {
                0.45
            } else {
                f32::from(thickness).mul_add(0.055, 0.16)
            };
            return Some((color, alpha));
        }
        let rime = self.rime_at(point);
        if rime >= 2 {
            return Some((
                (218, 236, 246),
                f32::from(rime).mul_add(0.018, 0.06),
            ));
        }
        if self.breath_point() == Some(point) {
            return Some(((235, 244, 250), 0.20));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let mean = self.mean_thickness_tenths();
        format!(
            "🧊 {} · ice {}/{} water ({}‰) · mean {}.{} · thin {} thick {} cracked {} rime {} holes {} · head {} {} crack {} · glide {} momentum {} · crossings {} breakthroughs {} [|]",
            self.state.name(),
            self.ice_cells,
            self.water_cells,
            self.coverage_permille(),
            mean / 10,
            mean % 10,
            self.thin_cells,
            self.thick_cells,
            self.cracked_cells,
            self.rime_cells,
            self.hole_cells,
            IceClass::of(
                self.head_thickness,
                self.hole_at(self.head),
            )
            .tag(),
            self.head_thickness,
            self.head_crack,
            self.glide_streak,
            self.momentum,
            self.crossings,
            self.breakthroughs,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.crossings >= 3 && self.breakthroughs == 0 {
            "Pond Walker"
        } else if self.crossings >= 1 {
            "Ice Runner"
        } else if self.best_glide >= 20 {
            "Long Glider"
        } else if self.breakthroughs >= 1 {
            "Cold Swimmer"
        } else if self.peak_ice_cells
            >= FROST_FREEZE_OVER_CELLS
        {
            "Shore Watcher"
        } else {
            "Open-Water Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🧊 Frost: {} freeze-over(s), {} thaw(s), {} crossing(s) +{} pts, {} glide milestone(s) +{} pts, best glide {}, {} slide lag(s), {} creak(s), {} breakthrough(s), {} refreeze(s), peak {} ice cell(s) at thickness {}, {} ice tick(s) — {}",
            self.freeze_overs,
            self.thaws,
            self.crossings,
            self.crossing_points,
            self.glide_milestones,
            self.glide_points,
            self.best_glide,
            self.slide_lags,
            self.creaks,
            self.breakthroughs,
            self.refreezes,
            self.peak_ice_cells,
            self.peak_thickness,
            self.ice_ticks,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// frost fields if they are stale.
    pub fn ensure_frost(&mut self) {
        self.ensure_trophic();
        self.frost
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the frost ice marks (`|`), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_frost_view(&mut self) -> bool {
        self.ensure_frost();
        let view = self.frost.toggle_view();
        self.emit_audio(AudioEvent::Frost {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Frost,
            if view {
                format!(
                    "Frost view on: the pond is {}, {} of {} water cells frozen ({} permille), {} thin and {} thick, {} cracked; glide on thick ice but expect the first turn to lag, and listen for creaks on thin ice",
                    self.frost.state.name(),
                    self.frost.ice_cells,
                    self.frost.water_cells,
                    self.frost.coverage_permille(),
                    self.frost.thin_cells,
                    self.frost.thick_cells,
                    self.frost.cracked_cells,
                )
            } else {
                "Frost view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Frost: ice marks {} (| toggles; thin ice creaks, thick ice slides, crossings pay).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Slide lag for a turn about to be applied:
    /// true when the ice carries the snake one
    /// cell further and the caller must requeue
    /// the turn for next tick.
    pub fn frost_slide_lag(
        &mut self,
        current: Direction,
        new: Direction,
    ) -> bool {
        if self.state != GameState::Playing
            || !FrostEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return false;
        }
        let head = self.snake.head();
        self.frost.try_slide_lag(head, current, new)
    }

    /// Frost tick (see `frost.rs`): the pond skin
    /// over the final water, sun, hoarfrost, and
    /// flame of the tick, after the trophic
    /// census and before the Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_frost(&mut self) {
        if self.state != GameState::Playing
            || !FrostEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_frost();
        let head = self.snake.head();
        let direction = self.snake.direction;
        let sprinting = self.is_sprinting;
        let body_len = self.snake.body.len();
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        let depth = self.water.depth.clone();
        let sun = self.shadow.sun_map.clone();
        let dew_frost = self.dew.frost.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let fields = FrostFields {
            depth: &depth,
            sun: &sun,
            dew_frost: &dew_frost,
            flame: &flame,
            level: &level,
        };
        let events = self.frost.on_tick(
            head, direction, sprinting, body_len, season,
            front, intensity, fields,
        );
        for event in events {
            match event {
                FrostEvent::FreezeOver { cells } => {
                    self.emit_audio(AudioEvent::Frost {
                        moment: 0,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🧊 POND FROZEN".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "The pond froze over: {cells} ice cells; thick ice will carry a glide, thin ice will creak first"
                        ),
                    );
                },
                FrostEvent::Creak { crack, thickness } => {
                    self.emit_audio(AudioEvent::Frost {
                        moment: 1,
                        detail: crack,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "The ice creaks under you: thickness {thickness}, crack {crack} of {FROST_CRACK_BREAK}; get off or get through"
                        ),
                    );
                },
                FrostEvent::Breakthrough {
                    thickness,
                    glide,
                } => {
                    // Cold shock through the systems
                    // that own it: body temperature
                    // and sprint stamina.
                    self.thermal.body_milli = (self
                        .thermal
                        .body_milli
                        - FROST_BREAKTHROUGH_CHILL_MILLI)
                        .max(super::AMBIENT_MIN_MILLI);
                    self.momentum.stamina = (self
                        .momentum
                        .stamina
                        - FROST_BREAKTHROUGH_STAMINA)
                        .max(0.0);
                    self.emit_audio(AudioEvent::Frost {
                        moment: 2,
                        detail: thickness,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🧊 THROUGH THE ICE".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "Breakthrough: thickness {thickness} ice gave way after a {glide}-cell glide; cold shock and the haul-out cost stamina, and the hole will only skin over at first"
                        ),
                    );
                },
                FrostEvent::Crossing {
                    points,
                    cells,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Frost {
                        moment: 0,
                        detail: u8::try_from(
                            (cells / 2).min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🧊 CROSSING +{points}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "Clean crossing: {cells} ice cells, +{points} points ({total} crossings this run)"
                        ),
                    );
                },
                FrostEvent::Glide { streak, points } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Frost {
                        moment: 0,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "Long glide: {streak} cells on the ice, +{points} points"
                        ),
                    );
                },
                FrostEvent::Thaw { cells, peak } => {
                    self.emit_audio(AudioEvent::Frost {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "The thaw took the pond back: {cells} ice cells left of {peak} at the peak"
                        ),
                    );
                },
                FrostEvent::Refreeze { cells } => {
                    self.emit_audio(AudioEvent::Frost {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Frost,
                        format!(
                            "The hole refroze: {cells} cell(s) bear weight again"
                        ),
                    );
                },
            }
        }
    }
}
