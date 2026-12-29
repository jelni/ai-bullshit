//! Fire Engine: the meadow finally burns.
//!
//! Playtest evidence (2026-12-28, headless autopilot,
//! 3,000 ticks x 5 seeds): flora covers 60-80% of the
//! board and real cover sits at 10-20% every run, warm
//! boards run at 88-91% warm ambient, gales push air at
//! speed 9 — and none of it can ever catch. Dense dry
//! brush is permanent cover, rivers are only a movement
//! obstacle, heatwaves warm the snake but threaten
//! nothing, and there is no smoke, no ash, no burn scar,
//! no reason for prey to abandon a thicket or for the
//! snake to want one gone.
//!
//! The Fire Engine makes the landscape flammable:
//!
//! * **Ignition.** Three honest sources, all
//!   deterministic in the run seed: heatwave sun on dry
//!   dense brush, storm lightning striking vegetation
//!   (the rain then fights its own fire), and friction
//!   sparks when the snake sprints through dry brush in
//!   real heat — starting a burn is a verb, not weather.
//! * **Spread.** Flame eats flora density as fuel and
//!   jumps to neighbours by flammability: dry, dense,
//!   hot, and downwind catches; wet, sparse, upwind
//!   resists. Rivers and lakes never burn, so water is
//!   finally a firebreak, and rain, storm, and snowfall
//!   douse what they touch. The wind field the Wind
//!   Engine simulates is the fire's steering wheel.
//! * **Smoke.** Burning cells pour smoke that drifts
//!   downwind and thins. Smoke masks the snake's own
//!   scent like ripe carrion does, prey refuse to flee
//!   into flame or thick smoke, and eating or catching
//!   from inside a smoke screen pays a capped ember
//!   bonus — flush prey with fire, strike through the
//!   smoke it makes.
//! * **Scar and ash.** Burned-out cells leave a scar:
//!   fresh char repels prey, old ash draws grazing, and
//!   the ash itself lands in the Decay Engine as soil
//!   fertility (and burns carrion clean), so a burn is
//!   first a wall, then a warning, then the richest
//!   ground on the board. Cover the fire took, the
//!   humus grows back thicker.
//! * **Heat.** Standing in flame drains stamina fast
//!   with a warning; standing near it in the cold is a
//!   hearth that warms a torpid body. Fire is the only
//!   warmth winter cannot argue with.
//! * **Visible.** Flame, smoke, and scar paint in
//!   terminal, web, and screenshot; `-` toggles them,
//!   and the HUD segment reports the burn live.
//!
//! Pure arithmetic over flora, water, wind, temperature,
//! and front: the same meadow always burns the same way.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks between fire steps (spread, burn, smoke drift).
pub const FIRE_STEP_TICKS: u64 = 8;
/// Hottest a cell's flame gets.
pub const FLAME_MAX: u8 = 9;
/// Flame at or above which a cell can jump to neighbours.
pub const SPREAD_FLAME_MIN: u8 = 3;
/// Flora density a cell needs to catch at all.
pub const IGNITE_DENSITY_MIN: u8 = 5;
/// Flora density sprinting must tear through to spark.
pub const SPARK_DENSITY_MIN: u8 = 6;
/// Ambient heat (degrees) friction sparks need.
pub const SPARK_AMBIENT_MIN: i32 = 30;
/// Ambient heat (degrees) the sun alone can ignite at.
pub const HEAT_IGNITE_AMBIENT: i32 = 32;
/// Moisture at or below which brush counts as dry.
pub const DRY_MOISTURE_MAX: u8 = 4;
/// Thickest smoke a cell holds.
pub const SMOKE_MAX: u8 = 9;
/// Smoke at or above which the snake is scent-masked.
pub const SMOKE_MASK_MIN: u8 = 4;
/// Cap on the smoke-screen ember bonus, in points.
pub const EMBER_BONUS_CAP: u32 = 30;
/// Flame at or above which standing in it drains stamina.
pub const BURN_FLAME_MIN: u8 = 4;
/// Stamina drained per tick per point of flame stood in.
pub const BURN_DRAIN_PER_FLAME: f32 = 0.02;
/// Ticks between burn warnings.
pub const BURN_WARN_COOLDOWN: u32 = 240;
/// Burning cells that count as a wildfire worth naming.
pub const WILDFIRE_CELLS: u32 = 12;
/// Scar age (fire steps) under which char still repels.
pub const SCAR_FRESH_STEPS: u16 = 60;
/// Oldest a scar is tracked; ash after that is just soil.
pub const SCAR_AGE_CAP: u16 = 999;
/// Body temperature (milli-degrees) under which a hearth
/// still warms the snake instead of cooking it.
pub const HEARTH_BODY_MAX_MILLI: i32 = 20_000;
/// Milli-degrees a hearth tick adds to a cold body.
pub const HEARTH_WARM_MILLI: i32 = 14;

/// What the burn at a cell currently is, hottest first.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum BurnStage {
    #[default]
    Clear,
    /// Old ash: the garden phase, prey graze it.
    Ash,
    /// Fresh char: prey keep away.
    Scar,
    /// Smoke overhead, no flame underfoot.
    Smoke,
    /// Heat from a neighbouring flame, no flame here.
    Warmth,
    /// Open flame in this cell.
    Flame,
}

impl BurnStage {
    /// Stage for a cell's flame, smoke, scar, and heat.
    #[must_use]
    pub const fn of(
        flame: u8,
        smoke: u8,
        scar_age: u16,
        heat: u8,
    ) -> Self {
        if flame > 0 {
            Self::Flame
        } else if smoke >= SMOKE_MASK_MIN {
            Self::Smoke
        } else if heat > 0 {
            Self::Warmth
        } else if scar_age > 0 && scar_age < SCAR_FRESH_STEPS {
            Self::Scar
        } else if scar_age >= SCAR_FRESH_STEPS {
            Self::Ash
        } else {
            Self::Clear
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Ash => "Ash",
            Self::Scar => "Scar",
            Self::Smoke => "Smoke",
            Self::Warmth => "Warmth",
            Self::Flame => "Flame",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Clear => "🍃",
            Self::Ash => "🌱",
            Self::Scar => "⬛",
            Self::Smoke => "🌫",
            Self::Warmth => "♨️",
            Self::Flame => "🔥",
        }
    }

    /// Index into the stage-tick ledger (head cell).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Clear => 0,
            Self::Ash => 1,
            Self::Scar => 2,
            Self::Smoke => 3,
            Self::Warmth => 4,
            Self::Flame => 5,
        }
    }
}

/// How a front feeds or fights fire; intensity deepens
/// the wet fronts. Gale fans, rain drowns.
#[must_use]
pub fn front_fire(front: Front, intensity: u8) -> i32 {
    let base = match front {
        Front::Storm => -4,
        Front::Rain | Front::Snowfall => -3,
        Front::Frost => -2,
        Front::Bloom | Front::Fog => -1,
        Front::Clear | Front::LeafFall => 1,
        Front::Gale => 3,
        Front::Heatwave => 4,
    };
    if base < 0 {
        base - i32::from(intensity.saturating_sub(1))
    } else {
        base + i32::from(intensity.saturating_sub(1))
    }
}

/// Flammability of one cell as a percentage chance for a
/// neighbouring flame to jump into it this step: dry,
/// dense, hot, downwind brush catches; wet, sparse,
/// upwind ground refuses. Open water never burns.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "one cell: fuel, wetness, heat, wind, front"
)]
pub fn flammability(
    density: u8,
    moisture: u8,
    depth: u8,
    ambient_deg: i32,
    wind_alignment: i32,
    front: Front,
    intensity: u8,
    frozen: bool,
) -> i32 {
    if depth > 0 || density < IGNITE_DENSITY_MIN {
        return 0;
    }
    let mut chance = i32::from(density) * 3
        - i32::from(moisture) * 5
        + wind_alignment * 2
        + front_fire(front, intensity) * 2;
    chance += match ambient_deg {
        i32::MIN..=4 => -12,
        5..=17 => -4,
        18..=27 => 0,
        28..=33 => 5,
        _ => 9,
    };
    if frozen {
        chance -= 16;
    }
    chance.clamp(0, 92)
}

/// Something the fire engine wants announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireEvent {
    /// A new fire started; `spark` when the snake's own
    /// sprint struck it.
    Ignition { cells: u32, spark: bool },
    /// The burn grew into a wildfire worth naming.
    Wildfire { cells: u32 },
    /// The head is standing in open flame.
    BurnWarning { flame: u8 },
}

/// The burn's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FireEngine {
    /// Burn marks visible (`-` toggles). Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Flame intensity per cell, 0..=`FLAME_MAX`.
    pub flame: Vec<u8>,
    /// Smoke thickness per cell, 0..=`SMOKE_MAX`.
    pub smoke: Vec<u8>,
    /// Scar age in fire steps per cell; 0 = never burned.
    pub scar: Vec<u16>,
    /// Cells that have held strong flame and will scar
    /// when they burn out, however gently they die.
    pub charred: Vec<bool>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Stage under the head as of the last tick.
    pub head_stage: BurnStage,
    /// Flame at the head as of the last tick.
    pub head_flame: u8,
    /// Smoke at the head as of the last tick.
    pub head_smoke: u8,
    /// Heat reaching the head as of the last tick.
    pub head_heat: u8,
    /// Cells whose fuel the fire ate on the last step;
    /// the caller drains this into the Flora Engine.
    pub burned_cells: Vec<Point>,
    /// Cells that burned out on the last step; the caller
    /// drains this into the Decay Engine as ash.
    pub ash_cells: Vec<Point>,
    // Run ledger.
    pub ticks: u64,
    pub steps: u64,
    pub stage_ticks: [u32; 6],
    pub ignitions: u32,
    pub sparks: u32,
    pub cells_burned: u32,
    pub flora_burned: u32,
    pub ash_made: u32,
    pub peak_flames: u32,
    pub smoke_ticks: u32,
    pub smoke_masks: u32,
    pub burn_ticks: u32,
    pub burn_warnings: u32,
    pub hearth_ticks: u32,
    pub ember_eats: u32,
    pub ember_points: u32,
    pub doused: u32,
    pub toggles: u32,
    wildfire_announced: bool,
    warn_cooldown: u32,
}

impl Default for FireEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            flame: Vec::new(),
            smoke: Vec::new(),
            scar: Vec::new(),
            charred: Vec::new(),
            generated: false,
            head: Point::default(),
            head_stage: BurnStage::Clear,
            head_flame: 0,
            head_smoke: 0,
            head_heat: 0,
            burned_cells: Vec::new(),
            ash_cells: Vec::new(),
            ticks: 0,
            steps: 0,
            stage_ticks: [0; 6],
            ignitions: 0,
            sparks: 0,
            cells_burned: 0,
            flora_burned: 0,
            ash_made: 0,
            peak_flames: 0,
            smoke_ticks: 0,
            smoke_masks: 0,
            burn_ticks: 0,
            burn_warnings: 0,
            hearth_ticks: 0,
            ember_eats: 0,
            ember_points: 0,
            doused: 0,
            toggles: 0,
            wildfire_announced: false,
            warn_cooldown: 0,
        }
    }
}

impl FireEngine {
    /// Modes where the floor is a shared arena (same set
    /// as Terrain, Water, Flora, Wind, Thermal, Scent,
    /// Echo, Decay).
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

    /// Size the fields if the board changed. A fresh board
    /// starts unburned: fire is an event, not a texture.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.generated
            && self.seed == seed
            && self.width == width
            && self.height == height
            && self.flame.len() == self.cells()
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
        self.flame = vec![0; cells];
        self.smoke = vec![0; cells];
        self.scar = vec![0; cells];
        self.charred = vec![false; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers skip
    /// the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        self.generated && self.width > 0
    }

    #[must_use]
    pub fn flame_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.flame.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn smoke_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.smoke.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn scar_at(&self, point: Point) -> u16 {
        self.index(point)
            .and_then(|idx| self.scar.get(idx).copied())
            .unwrap_or(0)
    }

    /// Heat reaching a cell: its own flame whole, the
    /// strongest neighbouring flame discounted. This is
    /// what warms a cold body at the fire's edge and what
    /// prey refuse to approach.
    #[must_use]
    pub fn heat_at(&self, point: Point) -> u8 {
        let own = self.flame_at(point);
        let mut heat = own;
        for (dx, dy) in
            [(1i32, 0i32), (-1, 0), (0, 1), (0, -1),
             (1, 1), (1, -1), (-1, 1), (-1, -1)]
        {
            let nx = i32::from(point.x) + dx;
            let ny = i32::from(point.y) + dy;
            if nx < 0 || ny < 0 {
                continue;
            }
            let neighbour = Point {
                x: u16::try_from(nx).unwrap_or(0),
                y: u16::try_from(ny).unwrap_or(0),
            };
            heat = heat
                .max(self.flame_at(neighbour).saturating_sub(2));
        }
        heat
    }

    #[must_use]
    pub fn stage_at(&self, point: Point) -> BurnStage {
        BurnStage::of(
            self.flame_at(point),
            self.smoke_at(point),
            self.scar_at(point),
            self.heat_at(point),
        )
    }

    /// How prey read the burn at a cell (see `hunt.rs`):
    /// flame is a wall, thick smoke and fresh char are
    /// warnings, old ash is grazing worth returning to.
    #[must_use]
    pub fn ground_score_at(&self, point: Point) -> i32 {
        let flame = i32::from(self.flame_at(point));
        if flame > 0 {
            return -24 - flame * 2;
        }
        let mut score = 0;
        if self.heat_at(point) >= 3 {
            score -= 10;
        }
        let smoke = i32::from(self.smoke_at(point));
        if smoke >= i32::from(SMOKE_MASK_MIN) {
            score -= smoke;
        }
        let scar = self.scar_at(point);
        if scar > 0 && scar < SCAR_FRESH_STEPS {
            score -= 5;
        } else if scar >= SCAR_FRESH_STEPS {
            score += 6;
        }
        score
    }

    /// Light a cell directly (staged playtests, sparks).
    /// Returns the flame actually set.
    pub fn ignite(&mut self, point: Point, intensity: u8) -> u8 {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        let Some(cell) = self.flame.get_mut(idx) else {
            return 0;
        };
        let was = *cell;
        *cell = (*cell).max(intensity.min(FLAME_MAX));
        if was == 0 && *cell > 0 {
            self.ignitions = self.ignitions.saturating_add(1);
        }
        *cell
    }

    /// Cells currently in open flame.
    #[must_use]
    pub fn burning_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.flame.iter().filter(|&&f| f > 0).count() as u32
        }
    }

    /// Cells under masking smoke.
    #[must_use]
    pub fn smoke_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.smoke
                .iter()
                .filter(|&&s| s >= SMOKE_MASK_MIN)
                .count() as u32
        }
    }

    /// Cells carrying a burn scar or old ash.
    #[must_use]
    pub fn scar_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.scar.iter().filter(|&&s| s > 0).count() as u32
        }
    }

    /// Small deterministic hash per (seed, step, cell,
    /// salt), same family as the other landscape engines.
    /// No RNG stream is consumed, so terminal, web,
    /// screenshot, and replay all burn identically.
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

    /// One fire tick: settle the head's burn, check the
    /// friction spark, and on step ticks burn, spread,
    /// drift smoke, and age scars against the landscape
    /// snapshots. Fuel eaten and ash made are collected
    /// for the caller to land in Flora and Decay.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: head, front, landscape fields"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        front: Front,
        intensity: u8,
        ambient: &[i32],
        density: &[u8],
        moisture: &[u8],
        depth: &[u8],
        air_x: &[i8],
        air_y: &[i8],
        sprinting: bool,
        frozen: bool,
    ) -> Vec<FireEvent> {
        let mut events = Vec::new();
        self.head = head;
        self.ticks = self.ticks.saturating_add(1);
        self.head_flame = self.flame_at(head);
        self.head_smoke = self.smoke_at(head);
        self.head_heat = self.heat_at(head);
        self.head_stage = self.stage_at(head);
        self.stage_ticks[self.head_stage.index()] =
            self.stage_ticks[self.head_stage.index()]
                .saturating_add(1);
        if self.head_smoke >= SMOKE_MASK_MIN {
            self.smoke_ticks =
                self.smoke_ticks.saturating_add(1);
        }
        if self.head_flame >= BURN_FLAME_MIN {
            self.burn_ticks =
                self.burn_ticks.saturating_add(1);
        }
        if self.warn_cooldown > 0 {
            self.warn_cooldown -= 1;
        }
        if self.head_flame >= BURN_FLAME_MIN
            && self.warn_cooldown == 0
        {
            self.warn_cooldown = BURN_WARN_COOLDOWN;
            self.burn_warnings =
                self.burn_warnings.saturating_add(1);
            events.push(FireEvent::BurnWarning {
                flame: self.head_flame,
            });
        }

        // Friction spark: sprinting tears through dry
        // brush in real heat and the brush answers. The
        // snake is moving fast enough to leave its own
        // spark behind — usually.
        if sprinting
            && !matches!(
                front,
                Front::Rain
                    | Front::Storm
                    | Front::Snowfall
                    | Front::Frost
            )
            && let Some(idx) = self.index(head)
        {
            let dens = density.get(idx).copied().unwrap_or(0);
            let moist = moisture.get(idx).copied().unwrap_or(9);
            let dep = depth.get(idx).copied().unwrap_or(0);
            let ambient_deg = ambient
                .get(idx)
                .copied()
                .unwrap_or(18_000)
                .div_euclid(1000);
            if dens >= SPARK_DENSITY_MIN
                && moist <= DRY_MOISTURE_MAX
                && dep == 0
                && ambient_deg >= SPARK_AMBIENT_MIN
                && self.flame_at(head) == 0
                && self.hash(self.ticks, idx, 0x5EED).is_multiple_of(60)
            {
                self.ignite(head, 3);
                self.sparks = self.sparks.saturating_add(1);
                events.push(FireEvent::Ignition {
                    cells: self.burning_cells(),
                    spark: true,
                });
            }
        }

        if self.ticks.is_multiple_of(FIRE_STEP_TICKS) {
            self.fire_step(
                front, intensity, ambient, density, moisture,
                depth, air_x, air_y, frozen, &mut events,
            );
        }
        let burning = self.burning_cells();
        self.peak_flames = self.peak_flames.max(burning);
        if !self.wildfire_announced
            && burning >= WILDFIRE_CELLS
        {
            self.wildfire_announced = true;
            events.push(FireEvent::Wildfire { cells: burning });
        }
        if burning == 0 {
            self.wildfire_announced = false;
        }
        events
    }

    /// One fire step over the whole board: flames eat
    /// fuel and grow or starve, fronts douse, fire jumps
    /// downwind through dry brush, smoke drifts with the
    /// air, scars age toward ash, and the sun or lightning
    /// may start something new.
    #[expect(
        clippy::too_many_arguments,
        reason = "one step: front and landscape fields"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one step: burn, spread, ignite, smoke, scar"
    )]
    fn fire_step(
        &mut self,
        front: Front,
        intensity: u8,
        ambient: &[i32],
        density: &[u8],
        moisture: &[u8],
        depth: &[u8],
        air_x: &[i8],
        air_y: &[i8],
        frozen: bool,
        events: &mut Vec<FireEvent>,
    ) {
        self.steps = self.steps.saturating_add(1);
        let step = self.steps;
        let width = usize::from(self.width);
        if width == 0 {
            return;
        }
        let at = |field: &[u8], idx: usize| -> u8 {
            field.get(idx).copied().unwrap_or(0)
        };
        let ambient_deg = |idx: usize| -> i32 {
            ambient
                .get(idx)
                .copied()
                .unwrap_or(18_000)
                .div_euclid(1000)
        };
        let douse = match front {
            Front::Storm => 3,
            Front::Rain | Front::Snowfall => 2,
            Front::Frost => 1,
            _ => 0,
        } + i32::from(intensity.saturating_sub(1))
            * i32::from(douse_front(front));

        // Burn: flame eats one point of flora fuel a step
        // while it is strong, grows on dense fuel, starves
        // on bare ground, and drowns under wet fronts.
        // Burned-out cells scar and ash.
        let snapshot = self.flame.clone();
        for idx in 0..snapshot.len() {
            let flame = snapshot[idx];
            if flame == 0 {
                continue;
            }
            let dens = at(density, idx);
            let mut next = i32::from(flame);
            if dens >= 7 {
                next += 1;
            } else if dens == 0 {
                next -= 2;
            }
            next -= douse;
            if at(depth, idx) > 0 {
                next = 0;
            }
            self.flame[idx] = u8::try_from(
                next.clamp(0, i32::from(FLAME_MAX)),
            )
            .unwrap_or(0);
            let point = Point {
                x: u16::try_from(idx % width).unwrap_or(0),
                y: u16::try_from(idx / width).unwrap_or(0),
            };
            if flame >= SPREAD_FLAME_MIN {
                self.charred[idx] = true;
                if dens > 0 {
                    self.burned_cells.push(point);
                }
            }
            if self.flame[idx] == 0 {
                if self.charred[idx] {
                    self.charred[idx] = false;
                    self.scar[idx] = 1;
                    self.cells_burned =
                        self.cells_burned.saturating_add(1);
                    self.ash_cells.push(point);
                }
                if douse > 0 {
                    self.doused =
                        self.doused.saturating_add(1);
                }
            }
            // Smoke pours off anything still burning.
            if self.flame[idx] > 0 {
                let pour = self.flame[idx] / 2;
                self.smoke[idx] =
                    (self.smoke[idx] + pour).min(SMOKE_MAX);
            }
        }

        // Spread: each strong flame rolls against every
        // neighbour's flammability, wind alignment steering
        // the jump downwind. Snapshot-based, so a step
        // moves fire one cell, never a chain reaction.
        let mut lit: Vec<usize> = Vec::new();
        for idx in 0..snapshot.len() {
            if snapshot[idx] < SPREAD_FLAME_MIN {
                continue;
            }
            let x = idx % width;
            let y = idx / width;
            for (slot, (dx, dy)) in
                [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .enumerate()
            {
                let nx = i32::try_from(x).unwrap_or(0) + dx;
                let ny = i32::try_from(y).unwrap_or(0) + dy;
                if nx < 0
                    || ny < 0
                    || nx >= i32::try_from(width).unwrap_or(0)
                    || ny
                        >= i32::try_from(snapshot.len() / width)
                            .unwrap_or(0)
                {
                    continue;
                }
                #[expect(
                    clippy::cast_sign_loss,
                    reason = "neighbour is bounds-checked above"
                )]
                let nidx = (ny as usize) * width + (nx as usize);
                if snapshot[nidx] > 0 || self.flame[nidx] > 0 {
                    continue;
                }
                let alignment = i32::from(
                    air_x.get(idx).copied().unwrap_or(0),
                ) * dx
                    + i32::from(
                        air_y.get(idx).copied().unwrap_or(0),
                    ) * dy;
                let chance = flammability(
                    at(density, nidx),
                    at(moisture, nidx),
                    at(depth, nidx),
                    ambient_deg(nidx),
                    alignment,
                    front,
                    intensity,
                    frozen,
                );
                if chance > 0
                    && self.hash(step, nidx, slot as u64) % 100
                        < u64::try_from(chance).unwrap_or(0)
                {
                    lit.push(nidx);
                }
            }
        }
        for idx in lit {
            if self.flame[idx] == 0 {
                self.flame[idx] = 3;
                self.ignitions =
                    self.ignitions.saturating_add(1);
            }
        }

        // Natural ignition: heatwave sun on dry dense
        // brush, or storm lightning striking vegetation
        // the rain then has to argue with. Rare on purpose:
        // most fires should be the snake's fault or the
        // season's headline, not background noise.
        let natural = match front {
            Front::Heatwave => Some((HEAT_IGNITE_AMBIENT, 1_500u64)),
            Front::Storm => Some((8, 3_000u64)),
            _ => None,
        };
        if let Some((min_ambient, odds)) = natural {
            for idx in 0..self.flame.len() {
                if self.flame[idx] > 0
                    || at(density, idx) < 7
                    || at(moisture, idx) > DRY_MOISTURE_MAX
                    || at(depth, idx) > 0
                    || ambient_deg(idx) < min_ambient
                {
                    continue;
                }
                if self.hash(step, idx, 0xF17E).is_multiple_of(odds) {
                    self.flame[idx] = 3;
                    self.ignitions =
                        self.ignitions.saturating_add(1);
                    events.push(FireEvent::Ignition {
                        cells: self.burning_cells(),
                        spark: false,
                    });
                    break;
                }
            }
        }

        // Smoke drift: thick smoke rides the local air one
        // cell downwind and thins; still air lets it hang
        // and thin where it was made.
        let smoke_snapshot = self.smoke.clone();
        for idx in 0..smoke_snapshot.len() {
            let smoke = smoke_snapshot[idx];
            if smoke == 0 {
                continue;
            }
            self.smoke[idx] = self.smoke[idx].saturating_sub(1);
            let vx = i32::from(air_x.get(idx).copied().unwrap_or(0));
            let vy = i32::from(air_y.get(idx).copied().unwrap_or(0));
            if vx.abs() + vy.abs() < 4 || smoke < 3 {
                continue;
            }
            let x = idx % width;
            let y = idx / width;
            let nx = i32::try_from(x).unwrap_or(0) + vx.signum();
            let ny = i32::try_from(y).unwrap_or(0) + vy.signum();
            if nx < 0
                || ny < 0
                || nx >= i32::try_from(width).unwrap_or(0)
                || ny
                    >= i32::try_from(smoke_snapshot.len() / width)
                        .unwrap_or(0)
            {
                continue;
            }
            #[expect(
                clippy::cast_sign_loss,
                reason = "neighbour is bounds-checked above"
            )]
            let nidx = (ny as usize) * width + (nx as usize);
            self.smoke[nidx] =
                (self.smoke[nidx] + smoke / 2).min(SMOKE_MAX);
        }

        // Scars age toward ash; ash eventually just soil.
        for scar in &mut self.scar {
            if *scar > 0 && *scar < SCAR_AGE_CAP {
                *scar += 1;
            }
        }
    }

    /// Ember bonus for eating from inside a smoke screen,
    /// capped. Thin smoke pays nothing: the screen has to
    /// actually hide the strike.
    #[must_use]
    pub const fn ember_points(smoke: u8) -> u32 {
        if smoke < SMOKE_MASK_MIN {
            0
        } else {
            let points = 6 + smoke as u32 * 2;
            if points > EMBER_BONUS_CAP {
                EMBER_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Settle an eat against the smoke over the head.
    /// Returns `(smoke, points)` when it pays.
    pub const fn note_eat(&mut self) -> Option<(u8, u32)> {
        let points = Self::ember_points(self.head_smoke);
        if points == 0 {
            return None;
        }
        self.ember_eats = self.ember_eats.saturating_add(1);
        self.ember_points =
            self.ember_points.saturating_add(points);
        Some((self.head_smoke, points))
    }

    /// Burn glyph for a cell. `None` on clear ground.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        let flame = self.flame_at(point);
        if flame >= 7 {
            return Some('▲');
        }
        if flame >= SPREAD_FLAME_MIN {
            return Some('△');
        }
        if flame > 0 {
            return Some('▴');
        }
        let smoke = self.smoke_at(point);
        if smoke >= 7 {
            return Some('▓');
        }
        if smoke >= SMOKE_MASK_MIN {
            return Some('▒');
        }
        let scar = self.scar_at(point);
        if scar > 0 && scar < SCAR_FRESH_STEPS {
            return Some('░');
        }
        if scar >= SCAR_FRESH_STEPS && (point.x + point.y).is_multiple_of(2) {
            return Some('·');
        }
        None
    }

    /// Burn colour by stage: white-hot core, orange flame,
    /// grey smoke, black char, pale ash.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        let flame = self.flame_at(point);
        if flame >= 7 {
            return Some((255, 210, 120));
        }
        if flame >= SPREAD_FLAME_MIN {
            return Some((255, 120, 40));
        }
        if flame > 0 {
            return Some((230, 80, 30));
        }
        if self.smoke_at(point) >= SMOKE_MASK_MIN {
            return Some((155, 155, 160));
        }
        let scar = self.scar_at(point);
        if scar > 0 && scar < SCAR_FRESH_STEPS {
            return Some((75, 65, 60));
        }
        if scar >= SCAR_FRESH_STEPS {
            return Some((175, 170, 155));
        }
        None
    }

    /// Wash colour and alpha for web/screenshot: flame
    /// reads strongest, smoke and scar scale with state.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let color = self.color_at(point)?;
        let flame = self.flame_at(point);
        let alpha = if flame > 0 {
            f32::from(flame).mul_add(0.04, 0.30)
        } else if self.smoke_at(point) >= SMOKE_MASK_MIN {
            f32::from(self.smoke_at(point)).mul_add(0.025, 0.16)
        } else if self.scar_at(point) < SCAR_FRESH_STEPS {
            0.38
        } else {
            0.18
        };
        Some((color, alpha.min(0.66)))
    }

    /// Run rank, fire-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.ember_eats >= 3 && self.cells_burned >= 40 {
            "Arsonist of the Meadow"
        } else if self.cells_burned >= 24 || self.ember_eats >= 2 {
            "Smoke Hunter"
        } else if self.cells_burned >= 6 || self.ember_eats >= 1 {
            "Brush Burner"
        } else if self.ignitions >= 1 {
            "Spark Watcher"
        } else if self.ticks > 0 {
            "Unburned"
        } else {
            "Cold Hearth"
        }
    }

    /// HUD segment: burn under the head, flames and smoke
    /// board-wide.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "{} {} · flames {} smoke {} scar {} [-]",
            self.head_stage.glyph(),
            self.head_stage.name(),
            self.burning_cells(),
            self.smoke_cells(),
            self.scar_cells(),
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🔥 Fire: {} ignition(s) ({} spark(s) struck sprinting) · {} cell(s) burned out (peak {} aflame, {} doused) · {} flora fuel eaten · {} ash cell(s) into soil · {} smoke tick(s), {} scent mask(s) · {} burn tick(s), {} warning(s), {} hearth tick(s) · {} ember eat(s) +{} pts — {}",
            self.ignitions,
            self.sparks,
            self.cells_burned,
            self.peak_flames,
            self.doused,
            self.flora_burned,
            self.ash_made,
            self.smoke_ticks,
            self.smoke_masks,
            self.burn_ticks,
            self.burn_warnings,
            self.hearth_ticks,
            self.ember_eats,
            self.ember_points,
            self.rank(),
        )]
    }
}

/// Whether a front douses at all (intensity deepens it).
const fn douse_front(front: Front) -> bool {
    matches!(
        front,
        Front::Storm | Front::Rain | Front::Snowfall | Front::Frost
    )
}

impl Game {
    /// Grow the landscape stack and size the burn fields
    /// if they are stale.
    pub fn ensure_fire(&mut self) {
        self.ensure_decay();
        self.fire.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the burn marks (`-`), with audio + narration
    /// + chat confirmation like every view verb.
    pub fn toggle_fire_view(&mut self) -> bool {
        self.ensure_fire();
        let view = self.fire.toggle_view();
        self.emit_audio(AudioEvent::Fire {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Fire,
            if view {
                format!(
                    "Fire view on: {} cells aflame, {} under smoke, {} scarred; dry brush burns downwind, rivers stop it, rain douses it, smoke masks your scent",
                    self.fire.burning_cells(),
                    self.fire.smoke_cells(),
                    self.fire.scar_cells()
                )
            } else {
                "Fire view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Fire: burn marks {} (- toggles; sprinting dry brush in heat can spark a burn, flame eats cover and flushes prey, smoke masks scent, ash feeds the soil).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Fire tick (see `fire.rs`): settle the ember bonus,
    /// burn and spread against the final flora, water,
    /// wind, and temperature, land fuel loss in Flora and
    /// ash in Decay, and settle smoke, burn, and hearth
    /// at the head. Runs after decay; prey read the burn
    /// on the next hunt tick, the same one-tick lag as
    /// scent and ground.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ember, burn, ash, smoke, events"
    )]
    pub fn update_fire(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !FireEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_fire();
        let head = self.snake.head();
        let ate_food = self.food_eaten_session > food_before;
        let caught = self.hunt.caught > hunt_before;
        // The smoke screen that hid the strike is last
        // tick's smoke over the head; settle before this
        // tick's burn moves it.
        if ate_food || caught {
            self.note_fire_eat(head);
        }
        let ambient = self.thermal.ambient.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let depth = self.water.depth.clone();
        let air_x = self.wind.vx.clone();
        let air_y = self.wind.vy.clone();
        let events = self.fire.on_tick(
            head,
            self.season.front,
            self.season.intensity,
            &ambient,
            &density,
            &moisture,
            &depth,
            &air_x,
            &air_y,
            self.is_sprinting,
            self.water.frozen,
        );
        // Fuel the flame ate comes off the flora: cover
        // the fire took is cover that is gone.
        let burned = std::mem::take(&mut self.fire.burned_cells);
        for point in burned {
            let idx = usize::from(point.y)
                * usize::from(self.width)
                + usize::from(point.x);
            if let Some(cell) = self.flora.density.get_mut(idx)
                && *cell > 0
            {
                *cell -= 1;
                self.fire.flora_burned =
                    self.fire.flora_burned.saturating_add(1);
            }
        }
        // Ash lands in the soil (and burns carrion clean):
        // the burn feeds the ground it cleared.
        let ash = std::mem::take(&mut self.fire.ash_cells);
        for point in ash {
            if self.decay.add_ash(point) {
                self.fire.ash_made =
                    self.fire.ash_made.saturating_add(1);
            }
        }
        // Smoke masks the trail; thick smoke costs breath.
        if self.fire.head_smoke >= SMOKE_MASK_MIN {
            self.scent.wash(head, super::ScentChannel::Own);
            self.fire.smoke_masks =
                self.fire.smoke_masks.saturating_add(1);
            if self.fire.head_smoke >= 8 {
                self.momentum.stamina =
                    (self.momentum.stamina - 0.02).max(0.0);
            }
        }
        // Open flame burns; its edge is a hearth. A cold
        // body near fire warms faster than any sun patch
        // winter offers, a hot one just gets cooked.
        if self.fire.head_flame >= BURN_FLAME_MIN {
            self.momentum.stamina = (-BURN_DRAIN_PER_FLAME)
                .mul_add(
                    f32::from(self.fire.head_flame),
                    self.momentum.stamina,
                )
                .max(0.0);
        } else if self.fire.head_heat >= 2
            && self.thermal.body_milli < HEARTH_BODY_MAX_MILLI
        {
            self.thermal.body_milli += HEARTH_WARM_MILLI;
            self.fire.hearth_ticks =
                self.fire.hearth_ticks.saturating_add(1);
        }
        for event in events {
            match event {
                FireEvent::Ignition { cells, spark } => {
                    self.emit_audio(AudioEvent::Fire {
                        moment: 1,
                        detail: u8::try_from(cells.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        if spark {
                            "🔥 SPARK! THE BRUSH CATCHES"
                                .to_string()
                        } else {
                            "🔥 FIRE STARTS".to_string()
                        },
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fire,
                        if spark {
                            "Your sprint struck a spark in dry brush: fire spreads downwind through cover, prey flee flame and smoke, rivers and rain stop it"
                                .to_string()
                        } else {
                            format!(
                                "Fire started: {cells} cell(s) aflame; it spreads downwind through dry brush and stops at water"
                            )
                        },
                    );
                },
                FireEvent::Wildfire { cells } => {
                    self.emit_audio(AudioEvent::Fire {
                        moment: 1,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🔥 WILDFIRE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fire,
                        format!(
                            "Wildfire: {cells} cells aflame; prey will flee the flame front and the smoke downwind of it"
                        ),
                    );
                },
                FireEvent::BurnWarning { flame } => {
                    self.emit_audio(AudioEvent::Fire {
                        moment: 2,
                        detail: flame.min(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🔥 BURNING — GET OUT OF THE FLAME"
                            .to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Fire,
                        format!(
                            "Standing in flame of intensity {flame}: stamina drains while you linger; the fire's edge warms a cold body instead"
                        ),
                    );
                },
            }
        }
    }

    /// Settle an eat against the smoke screen (called
    /// from the fire tick): eating unseen pays the ember
    /// bonus with score, audio, juice, and narration.
    pub fn note_fire_eat(&mut self, head: Point) {
        let Some((smoke, points)) = self.fire.note_eat()
        else {
            return;
        };
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.emit_audio(AudioEvent::Fire {
            moment: 0,
            detail: smoke.min(15),
        });
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            format!("🔥 EMBER smoke {smoke} +{points}"),
            crate::color::Color::Yellow,
        );
        if points >= 16 {
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Fire,
                format!(
                    "Ember bonus: ate from inside a smoke screen of {smoke}, +{points} points"
                ),
            );
        }
    }
}
