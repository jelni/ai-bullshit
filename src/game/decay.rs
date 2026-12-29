//! Decay Engine: the board finally remembers its dead.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 3,000
//! ticks x 5 seeds): meals and catches vanish the tick they
//! happen — food is eaten, prey is caught, and the cell is
//! exactly as clean as before. Flora grows, rivers run,
//! scent pools, sound carries, but nothing the snake kills
//! or eats ever returns to the ground. There is no carrion,
//! no leaf litter, no rich soil where the hunting was good,
//! and no reason to ever revisit a kill site.
//!
//! The Decay Engine closes the loop between eating and
//! growing:
//!
//! * **Remains.** Eating leaves scraps where the head fed;
//!   a prey catch leaves a carcass. The forest floor starts
//!   with deterministic leaf litter under dense flora, so
//!   the ground has a history before the first kill. Mass
//!   is capped per cell; piling kills in one spot wastes
//!   them.
//! * **Rot.** Remains decompose in steps whose rate is set
//!   by the microclimate the other engines already
//!   simulate: warm, wet, vegetated ground rots fast;
//!   frost, ice, and dry high ground preserve. Rain and
//!   storm fronts feed the microbes, drought and snowfall
//!   stall them. No RNG stream is consumed.
//! * **Humus.** Lost mass becomes soil fertility (0..=9).
//!   Rich ground feeds the Flora Engine — cover thickens
//!   where the dead fell — and eating on rich ground pays
//!   a capped harvest bonus and spends some of the soil.
//!   Fertility fades slowly if nothing dies there again.
//! * **Stench.** Mid-rot remains in warm air stink. The
//!   stench masks the snake's own scent (prey smell carrion,
//!   not predator) but costs stamina to linger in, and
//!   prey read the ground too: they graze toward rich soil
//!   and refuse to flee into ripe carrion. A kill site is
//!   first a warning, then a lure, then a garden.
//! * **Visible.** Fresh remains, ripe carrion, and rich
//!   humus paint in terminal, web, and screenshot; `,`
//!   toggles them, and the HUD segment reports the ground
//!   under the head live.
//!
//! Pure arithmetic over flora, water, temperature, and
//! front: the same meadow always rots the same way.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Remains mass left by eating ordinary food (scraps).
pub const FOOD_SCRAPS: u8 = 16;
/// Remains mass left by a prey catch (a carcass).
pub const PREY_CARCASS: u8 = 44;
/// Most remains one cell can hold; excess is wasted.
pub const REMAINS_CAP: u8 = 72;
/// Mass at or above which remains are fresh, not ripe.
pub const FRESH_MIN: u8 = 43;
/// Mass at or above which remains are ripe (stench peak).
pub const RIPE_MIN: u8 = 10;
/// Ticks between decomposition steps.
pub const DECAY_STEP_TICKS: u64 = 16;
/// Mass lost that becomes one point of fertility.
pub const MASS_PER_FERTILITY: u8 = 3;
/// Most fertility one cell can hold.
pub const FERTILITY_CAP: u8 = 9;
/// Fertility at or above which ground counts rich.
pub const RICH_MIN: u8 = 6;
/// Fertility at or above which eating pays a harvest.
pub const HARVEST_MIN: u8 = 4;
/// Cap on the harvest bonus, in points.
pub const HARVEST_BONUS_CAP: u32 = 18;
/// Fertility an eating harvest spends.
pub const HARVEST_SPEND: u8 = 3;
/// Ticks between fertility fade steps.
pub const FERTILITY_FADE_TICKS: u64 = 960;
/// Ticks between rich-ground flora feedings.
pub const FLORA_FEED_TICKS: u64 = 120;
/// Stench at or above which lingering costs stamina and
/// masks the snake's own scent.
pub const STENCH_MIN: i32 = 8;
/// Stamina drained per tick lingering in strong stench.
pub const STENCH_DRAIN_PER_TICK: f32 = 0.02;
/// Ticks between stench warnings.
pub const STENCH_WARN_COOLDOWN: u32 = 300;
/// Rich cells that count as the rich-ground milestone.
pub const RICH_MILESTONE_CELLS: u32 = 6;

/// What the ground at a cell currently is, cleanest last.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum RotStage {
    #[default]
    Clean,
    /// Rich humus, no remains left: the garden phase.
    Humus,
    /// Nearly gone: bones and dark soil.
    Bones,
    /// Mid-rot: the stench peak, prey keep away.
    Ripe,
    /// Just fallen: scraps or a fresh carcass.
    Fresh,
}

impl RotStage {
    /// Stage for a cell's remains mass and fertility.
    #[must_use]
    pub const fn of(remains: u8, fertility: u8) -> Self {
        if remains >= FRESH_MIN {
            Self::Fresh
        } else if remains >= RIPE_MIN {
            Self::Ripe
        } else if remains > 0 {
            Self::Bones
        } else if fertility >= HARVEST_MIN {
            Self::Humus
        } else {
            Self::Clean
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::Humus => "Humus",
            Self::Bones => "Bones",
            Self::Ripe => "Ripe",
            Self::Fresh => "Fresh",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Clean => "🍂",
            Self::Humus => "🌱",
            Self::Bones => "🦴",
            Self::Ripe => "♨️",
            Self::Fresh => "🍖",
        }
    }

    /// Index into the stage-tick ledger (head cell).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Clean => 0,
            Self::Humus => 1,
            Self::Bones => 2,
            Self::Ripe => 3,
            Self::Fresh => 4,
        }
    }
}

/// How a front feeds or stalls the microbes; intensity
/// deepens the wet fronts. Rain on carrion is a feast.
#[must_use]
pub fn front_rot(front: Front, intensity: u8) -> i32 {
    let base = match front {
        Front::Frost => -2,
        Front::Snowfall => -1,
        Front::Heatwave => 0,
        Front::Clear | Front::Fog | Front::Gale => 1,
        Front::LeafFall => 2,
        Front::Bloom => 3,
        Front::Rain => 4,
        Front::Storm => 5,
    };
    if base > 0 {
        base + i32::from(intensity.saturating_sub(1))
    } else {
        base
    }
}

/// Decomposition rate for one step at one cell: mass lost
/// per step from temperature, moisture, flora, and front.
/// Warm wet brush rots a carcass in a few hundred ticks;
/// frozen dry rock keeps it all run.
#[must_use]
pub fn rot_rate(
    ambient_deg: i32,
    depth: u8,
    density: u8,
    front: Front,
    intensity: u8,
    frozen: bool,
) -> u8 {
    if frozen && depth > 0 {
        return 0;
    }
    // A carcass should ripen for hundreds of ticks, not
    // vanish in one chase: rates stay 0..=3 per step.
    let mut rate: i32 = 1;
    // Temperature: microbes wake up warm, sleep cold.
    rate += match ambient_deg {
        i32::MIN..=0 => -1,
        1..=24 => 0,
        _ => 1,
    };
    // Moisture: damp ground rots, deep water pickles.
    rate += match depth {
        1 => 1,
        3.. => -1,
        _ => 0,
    };
    // Flora is the decomposer community made visible.
    if density >= 7 {
        rate += 1;
    }
    // Wet fronts feed the microbes; frozen fronts stall.
    rate += match front {
        Front::Rain | Front::Storm | Front::Bloom => 1,
        Front::Frost | Front::Snowfall => -1,
        _ => 0,
    };
    let _ = intensity;
    #[expect(
        clippy::cast_sign_loss,
        reason = "rate is clamped to a small range"
    )]
    {
        rate.clamp(0, 3) as u8
    }
}

/// Stench of remains at a temperature: only the ripe phase
/// stinks, and heat makes it honest. Fresh kills are quiet;
/// bones are done talking.
#[must_use]
pub const fn stench_of(remains: u8, ambient_deg: i32) -> i32 {
    if remains < RIPE_MIN || remains >= FRESH_MIN {
        return 0;
    }
    if ambient_deg < 14 {
        return 0;
    }
    let base = remains as i32 / 4;
    let heat = (ambient_deg - 14) / 3;
    let stench = base + heat;
    if stench > 18 { 18 } else { stench }
}

/// Something the decay engine wants announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecayEvent {
    /// The board grew its first rich ground worth naming.
    RichGround { rich_cells: u32 },
    /// The head is lingering in strong stench.
    StenchWarning { stench: i32 },
}

/// The ground's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DecayEngine {
    /// Ground marks visible (`,` toggles). Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Remains mass per cell, 0..=`REMAINS_CAP`.
    pub remains: Vec<u8>,
    /// Soil fertility per cell, 0..=`FERTILITY_CAP`.
    pub fertility: Vec<u8>,
    /// Mass lost toward the next fertility point, per cell.
    pub compost: Vec<u8>,
    /// Whether leaf litter has been seeded for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Stage under the head as of the last tick.
    pub head_stage: RotStage,
    /// Stench at the head as of the last tick.
    pub head_stench: i32,
    /// Cells rich ground fed flora on the last feed step;
    /// the caller drains this into the Flora Engine.
    pub fed_cells: Vec<Point>,
    // Run ledger.
    pub ticks: u64,
    pub stage_ticks: [u32; 5],
    pub deposits: u32,
    pub deposited_mass: u32,
    pub rotted_mass: u32,
    pub fertility_made: u32,
    pub rich_made: u32,
    pub harvests: u32,
    pub harvest_points: u32,
    pub stench_ticks: u32,
    pub stench_warnings: u32,
    pub scent_masks: u32,
    pub flora_fed: u32,
    pub peak_rich_cells: u32,
    pub toggles: u32,
    rich_announced: bool,
    warn_cooldown: u32,
}

impl Default for DecayEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            remains: Vec::new(),
            fertility: Vec::new(),
            compost: Vec::new(),
            generated: false,
            head: Point::default(),
            head_stage: RotStage::Clean,
            head_stench: 0,
            fed_cells: Vec::new(),
            ticks: 0,
            stage_ticks: [0; 5],
            deposits: 0,
            deposited_mass: 0,
            rotted_mass: 0,
            fertility_made: 0,
            rich_made: 0,
            harvests: 0,
            harvest_points: 0,
            stench_ticks: 0,
            stench_warnings: 0,
            scent_masks: 0,
            flora_fed: 0,
            peak_rich_cells: 0,
            toggles: 0,
            rich_announced: false,
            warn_cooldown: 0,
        }
    }
}

impl DecayEngine {
    /// Modes where the floor is a shared arena (same set as
    /// Terrain, Water, Flora, Wind, Thermal, Scent, Echo).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, ground
    /// re-seeded on the next ensure.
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

    /// Seed leaf litter and baseline fertility if the board
    /// changed: dense flora drops litter, damp low ground
    /// starts richer. Deterministic in the run seed; no RNG
    /// stream is consumed, so terminal, web, screenshot,
    /// and replay all rot identically.
    pub fn ensure(
        &mut self,
        seed: u64,
        width: u16,
        height: u16,
        density: &[u8],
        depth: &[u8],
        moisture: &[u8],
    ) {
        if self.generated
            && self.seed == seed
            && self.width == width
            && self.height == height
            && self.remains.len() == self.cells()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        let deposits = self.deposits;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.deposits = deposits;
        self.seed = seed;
        self.width = width;
        self.height = height;
        let cells = self.cells();
        self.remains = vec![0; cells];
        self.fertility = vec![0; cells];
        self.compost = vec![0; cells];
        let at = |field: &[u8], idx: usize| -> u8 {
            field.get(idx).copied().unwrap_or(0)
        };
        for y in 0..height {
            for x in 0..width {
                let idx = usize::from(y) * usize::from(width)
                    + usize::from(x);
                // Small deterministic hash per cell, same
                // family as the other landscape engines.
                let mut hash = seed
                    ^ u64::from(x)
                        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ u64::from(y)
                        .wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
                hash ^= hash >> 29;
                hash = hash.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                hash ^= hash >> 32;
                let dens = at(density, idx);
                let dep = at(depth, idx);
                let moist = at(moisture, idx);
                // Leaf litter gathers under standing flora,
                // never in open water.
                if dep == 0 && dens >= 5 && hash.is_multiple_of(5) {
                    self.remains[idx] =
                        5 + u8::try_from(hash % 9).unwrap_or(0);
                }
                // Baseline soil: damp and vegetated starts
                // partway to rich, dry bare rock starts poor.
                let base = (i32::from(moist) + i32::from(dens))
                    / 4
                    - i32::from(dep);
                #[expect(
                    clippy::cast_sign_loss,
                    reason = "baseline fertility is clamped small"
                )]
                {
                    // Capped below HARVEST_MIN: baseline
                    // soil alone never pays a harvest.
                    self.fertility[idx] =
                        base.clamp(0, 3) as u8;
                }
            }
        }
        self.generated = true;
        self.peak_rich_cells = self.rich_cells();
    }

    /// Whether the ground has been seeded yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        self.generated && self.width > 0
    }

    #[must_use]
    pub fn remains_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.remains.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn fertility_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.fertility.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn stage_at(&self, point: Point) -> RotStage {
        RotStage::of(
            self.remains_at(point),
            self.fertility_at(point),
        )
    }

    /// Stench at a cell given its ambient temperature.
    #[must_use]
    pub fn stench_at(&self, point: Point, ambient_deg: i32) -> i32 {
        stench_of(self.remains_at(point), ambient_deg)
    }

    /// How prey read the ground at a cell (see `hunt.rs`):
    /// rich soil is grazing worth moving to, ripe carrion
    /// is a warning worth refusing. Temperature-free so
    /// prey read the stage, not the weather.
    #[must_use]
    pub fn ground_score_at(&self, point: Point) -> i32 {
        let remains = self.remains_at(point);
        let fertility = i32::from(self.fertility_at(point));
        let carrion = if (RIPE_MIN..FRESH_MIN).contains(&remains)
        {
            -8
        } else if remains >= FRESH_MIN {
            -4
        } else {
            0
        };
        fertility * 2 + carrion
    }

    /// Leave remains on a cell. Returns the mass actually
    /// accepted (the cap wastes the rest).
    pub fn deposit(&mut self, point: Point, mass: u8) -> u8 {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        let Some(cell) = self.remains.get_mut(idx) else {
            return 0;
        };
        let accepted = mass.min(REMAINS_CAP - *cell);
        *cell += accepted;
        if accepted > 0 {
            self.deposits = self.deposits.saturating_add(1);
            self.deposited_mass = self
                .deposited_mass
                .saturating_add(u32::from(accepted));
        }
        accepted
    }

    /// Cells at or above rich fertility.
    #[must_use]
    pub fn rich_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.fertility
                .iter()
                .filter(|&&f| f >= RICH_MIN)
                .count() as u32
        }
    }

    /// Cells holding ripe, stinking remains.
    #[must_use]
    pub fn ripe_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.remains
                .iter()
                .filter(|&&m| (RIPE_MIN..FRESH_MIN).contains(&m))
                .count() as u32
        }
    }

    /// Total remains mass on the board.
    #[must_use]
    pub fn total_remains(&self) -> u32 {
        self.remains.iter().map(|&m| u32::from(m)).sum()
    }

    /// Mean fertility x10, for playtest lines.
    #[must_use]
    pub fn mean_fertility_x10(&self) -> u32 {
        if self.fertility.is_empty() {
            return 0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        let cells = self.fertility.len() as u32;
        self.fertility
            .iter()
            .map(|&f| u32::from(f))
            .sum::<u32>()
            * 10
            / cells
    }

    /// One decay tick: settle the head's ground, and on
    /// step ticks decompose every cell against the
    /// microclimate snapshots. Rich cells due to feed the
    /// flora are collected in `fed_cells` for the caller.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: head, front, microclimate fields"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        front: Front,
        intensity: u8,
        ambient: &[i32],
        density: &[u8],
        depth: &[u8],
        frozen: bool,
    ) -> Vec<DecayEvent> {
        let mut events = Vec::new();
        self.head = head;
        self.ticks = self.ticks.saturating_add(1);
        let head_ambient = self
            .index(head)
            .and_then(|idx| ambient.get(idx).copied())
            .unwrap_or(18_000)
            .div_euclid(1000);
        self.head_stage = self.stage_at(head);
        self.head_stench =
            stench_of(self.remains_at(head), head_ambient);
        self.stage_ticks[self.head_stage.index()] =
            self.stage_ticks[self.head_stage.index()]
                .saturating_add(1);
        if self.head_stench >= STENCH_MIN {
            self.stench_ticks =
                self.stench_ticks.saturating_add(1);
        }
        if self.warn_cooldown > 0 {
            self.warn_cooldown -= 1;
        }
        if self.head_stench >= STENCH_MIN + 4
            && self.warn_cooldown == 0
        {
            self.warn_cooldown = STENCH_WARN_COOLDOWN;
            self.stench_warnings =
                self.stench_warnings.saturating_add(1);
            events.push(DecayEvent::StenchWarning {
                stench: self.head_stench,
            });
        }

        if self.ticks.is_multiple_of(DECAY_STEP_TICKS) {
            self.decompose_step(
                front, intensity, ambient, density, depth, frozen,
            );
        }
        if self.ticks.is_multiple_of(FERTILITY_FADE_TICKS) {
            // Soil nobody feeds slowly forgets: one point
            // fades everywhere it is not being renewed.
            for fertility in &mut self.fertility {
                *fertility = fertility.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(FLORA_FEED_TICKS) {
            self.fed_cells.clear();
            for y in 0..self.height {
                for x in 0..self.width {
                    let point = Point { x, y };
                    if self.fertility_at(point) >= RICH_MIN
                        && self.remains_at(point) < RIPE_MIN
                    {
                        self.fed_cells.push(point);
                    }
                }
            }
        }
        let rich = self.rich_cells();
        self.peak_rich_cells = self.peak_rich_cells.max(rich);
        if !self.rich_announced && rich >= RICH_MILESTONE_CELLS
        {
            self.rich_announced = true;
            events.push(DecayEvent::RichGround {
                rich_cells: rich,
            });
        }
        events
    }

    /// One decomposition step over the whole board: mass
    /// lost at the microclimate rate becomes compost, and
    /// every `MASS_PER_FERTILITY` compost becomes fertility,
    /// spilling to the poorest neighbour at the cap so a
    /// long-used kill site enriches its surroundings.
    fn decompose_step(
        &mut self,
        front: Front,
        intensity: u8,
        ambient: &[i32],
        density: &[u8],
        depth: &[u8],
        frozen: bool,
    ) {
        let width = usize::from(self.width);
        for idx in 0..self.remains.len() {
            let mass = self.remains[idx];
            if mass == 0 {
                continue;
            }
            let ambient_deg = ambient
                .get(idx)
                .copied()
                .unwrap_or(18_000)
                .div_euclid(1000);
            let rate = rot_rate(
                ambient_deg,
                depth.get(idx).copied().unwrap_or(0),
                density.get(idx).copied().unwrap_or(0),
                front,
                intensity,
                frozen,
            );
            let lost = rate.min(mass);
            if lost == 0 {
                continue;
            }
            self.remains[idx] = mass - lost;
            self.rotted_mass = self
                .rotted_mass
                .saturating_add(u32::from(lost));
            self.compost[idx] =
                self.compost[idx].saturating_add(lost);
            while self.compost[idx] >= MASS_PER_FERTILITY {
                self.compost[idx] -= MASS_PER_FERTILITY;
                if self.fertility[idx] < FERTILITY_CAP {
                    let was = self.fertility[idx];
                    self.fertility[idx] += 1;
                    self.fertility_made =
                        self.fertility_made.saturating_add(1);
                    if was < RICH_MIN
                        && self.fertility[idx] >= RICH_MIN
                    {
                        self.rich_made =
                            self.rich_made.saturating_add(1);
                    }
                } else if width > 0 {
                    // Spill to the poorest orthogonal
                    // neighbour: richness spreads.
                    let x = idx % width;
                    let y = idx / width;
                    let mut poorest: Option<usize> = None;
                    for (dx, dy) in
                        [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
                    {
                        #[expect(
                            clippy::cast_sign_loss,
                            reason = "neighbour is bounds-checked"
                        )]
                        let (nx, ny) = (
                            (i32::try_from(x).unwrap_or(0) + dx) as usize,
                            (i32::try_from(y).unwrap_or(0) + dy) as usize,
                        );
                        if nx >= width
                            || ny >= self.remains.len() / width
                        {
                            continue;
                        }
                        let nidx = ny * width + nx;
                        if self.fertility[nidx] < FERTILITY_CAP
                            && poorest.is_none_or(|best| {
                                self.fertility[nidx]
                                    < self.fertility[best]
                            })
                        {
                            poorest = Some(nidx);
                        }
                    }
                    if let Some(nidx) = poorest {
                        self.fertility[nidx] += 1;
                        self.fertility_made = self
                            .fertility_made
                            .saturating_add(1);
                    }
                }
            }
        }
    }

    /// Land fire ash on a cell (see `fire.rs`): ash is
    /// instant fertility, and the burn takes half the
    /// carrion with it. Returns whether soil was gained.
    pub fn add_ash(&mut self, point: Point) -> bool {
        let Some(idx) = self.index(point) else {
            return false;
        };
        let mut gained = false;
        if let Some(cell) = self.fertility.get_mut(idx)
            && *cell < FERTILITY_CAP
        {
            *cell = (*cell + 2).min(FERTILITY_CAP);
            gained = true;
            self.fertility_made =
                self.fertility_made.saturating_add(1);
        }
        if let Some(cell) = self.remains.get_mut(idx) {
            *cell /= 2;
        }
        gained
    }

    /// Harvest bonus for eating on fertile ground, capped.
    #[must_use]
    pub const fn harvest_points(fertility: u8) -> u32 {
        if fertility < HARVEST_MIN {
            0
        } else {
            let points = fertility as u32 * 2;
            if points > HARVEST_BONUS_CAP {
                HARVEST_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Settle an eat against the soil under the head: rich
    /// ground pays and is spent. Returns `(fertility,
    /// points)` when it pays.
    pub fn note_eat(&mut self, head: Point) -> Option<(u8, u32)> {
        let fertility = self.fertility_at(head);
        let points = Self::harvest_points(fertility);
        if points == 0 {
            return None;
        }
        if let Some(idx) = self.index(head)
            && let Some(cell) = self.fertility.get_mut(idx)
        {
            *cell = cell.saturating_sub(HARVEST_SPEND);
        }
        self.harvests = self.harvests.saturating_add(1);
        self.harvest_points =
            self.harvest_points.saturating_add(points);
        Some((fertility, points))
    }

    /// Ground glyph for a cell. `None` on clean poor soil.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        match self.stage_at(point) {
            RotStage::Fresh => Some('✚'),
            RotStage::Ripe => Some('♨'),
            RotStage::Bones => Some('∴'),
            RotStage::Humus => {
                if self.fertility_at(point) >= RICH_MIN {
                    Some('✿')
                } else {
                    Some('❀')
                }
            },
            RotStage::Clean => {
                if self.fertility_at(point) >= 3
                    && (point.x + point.y).is_multiple_of(2)
                {
                    Some('·')
                } else {
                    None
                }
            },
        }
    }

    /// Ground colour by stage: pale scraps, amber stench,
    /// bone grey, gold-green humus.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        match self.stage_at(point) {
            RotStage::Fresh => Some((232, 205, 170)),
            RotStage::Ripe => Some((235, 160, 70)),
            RotStage::Bones => Some((200, 195, 180)),
            RotStage::Humus => Some((150, 220, 110)),
            RotStage::Clean => {
                if self.fertility_at(point) >= 3 {
                    Some((140, 170, 100))
                } else {
                    None
                }
            },
        }
    }

    /// Wash colour and alpha for web/screenshot: remains
    /// read strongest, humus scales with fertility.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let color = self.color_at(point)?;
        let alpha = match self.stage_at(point) {
            RotStage::Fresh => 0.38,
            RotStage::Ripe => 0.42,
            RotStage::Bones => 0.26,
            RotStage::Humus => {
                f32::from(self.fertility_at(point)).mul_add(0.03, 0.16)
            },
            RotStage::Clean => 0.10,
        };
        Some((color, alpha))
    }

    /// Run rank, decay-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.harvests >= 4 && self.rich_made >= 6 {
            "Gardener of the Dead"
        } else if self.harvests >= 2 || self.rich_made >= 4 {
            "Soil Keeper"
        } else if self.harvests >= 1 || self.rich_made >= 1 {
            "Composter"
        } else if self.deposits >= 4 {
            "Leaves a Mess"
        } else if self.ticks > 0 {
            "Clean Plate"
        } else {
            "Unrotted"
        }
    }

    /// HUD segment: ground under the head, rich and ripe
    /// cells board-wide.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let stench = if self.head_stench >= STENCH_MIN {
            format!(" · ♨{}", self.head_stench)
        } else {
            String::new()
        };
        format!(
            "{} {} fert {} · rich {} ripe {} [,]{}",
            self.head_stage.glyph(),
            self.head_stage.name(),
            self.fertility_at(self.head),
            self.rich_cells(),
            self.ripe_cells(),
            stench,
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🍂 Decay: {} deposit(s) ({} mass) · {} rotted into {} fertility · {} rich cell(s) made (peak {} standing, {} ripe now) · {} harvest(s) +{} pts · {} stench tick(s), {} warning(s), {} scent mask(s) · {} flora fed · mean fertility {}.{} — {}",
            self.deposits,
            self.deposited_mass,
            self.rotted_mass,
            self.fertility_made,
            self.rich_made,
            self.peak_rich_cells,
            self.ripe_cells(),
            self.harvests,
            self.harvest_points,
            self.stench_ticks,
            self.stench_warnings,
            self.scent_masks,
            self.flora_fed,
            self.mean_fertility_x10() / 10,
            self.mean_fertility_x10() % 10,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and seed the ground if it
    /// is stale.
    pub fn ensure_decay(&mut self) {
        self.ensure_echo();
        let density = self.flora.density.clone();
        let depth = self.water.depth.clone();
        let moisture = self.flora.moisture.clone();
        self.decay.ensure(
            self.run_seed,
            self.width,
            self.height,
            &density,
            &depth,
            &moisture,
        );
    }

    /// Toggle the ground marks (`,`), with audio + narration
    /// + chat confirmation like every view verb.
    pub fn toggle_decay_view(&mut self) -> bool {
        self.ensure_decay();
        let view = self.decay.toggle_view();
        self.emit_audio(AudioEvent::Decay {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Decay,
            if view {
                format!(
                    "Decay view on: {} rich cells and {} ripe carrion cells; kills rot into soil, rich ground feeds flora and pays harvests, ripe stench masks your scent",
                    self.decay.rich_cells(),
                    self.decay.ripe_cells()
                )
            } else {
                "Decay view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Decay: ground marks {} (, toggles; remains rot into fertility, rich soil pays harvests and thickens flora, ripe stench masks scent but drains stamina).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Decay tick (see `decay.rs`): deposit this tick's
    /// scraps and carcass, decompose the board against the
    /// final flora, water, and temperature, feed rich
    /// ground into the flora, and settle stench at the
    /// head. Runs after echo; prey read the ground on the
    /// next hunt tick, the same one-tick lag as scent.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: deposit, rot, feed, stench, events"
    )]
    pub fn update_decay(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !DecayEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_decay();
        let head = self.snake.head();
        let ate_food = self.food_eaten_session > food_before;
        let caught = self.hunt.caught > hunt_before;
        // Settle the harvest before depositing scraps: the
        // soil pays for the meal it grew, then takes the
        // leavings back.
        if ate_food || caught {
            self.note_decay_eat(head);
        }
        if caught {
            self.decay.deposit(head, PREY_CARCASS);
        } else if ate_food {
            self.decay.deposit(head, FOOD_SCRAPS);
        }
        let ambient = self.thermal.ambient.clone();
        let density = self.flora.density.clone();
        let depth = self.water.depth.clone();
        let events = self.decay.on_tick(
            head,
            self.season.front,
            self.season.intensity,
            &ambient,
            &density,
            &depth,
            self.water.frozen,
        );
        // Rich ground thickens the flora standing on it:
        // cover grows where the dead fell.
        let fed = std::mem::take(&mut self.decay.fed_cells);
        for point in fed {
            if self.water.depth_at(point) > 0 {
                continue;
            }
            let idx = usize::from(point.y)
                * usize::from(self.width)
                + usize::from(point.x);
            if let Some(cell) = self.flora.density.get_mut(idx)
                && *cell < 9
                && *cell
                    < self
                        .flora
                        .capacity
                        .get(idx)
                        .copied()
                        .unwrap_or(9)
                        .saturating_add(2)
            {
                *cell += 1;
                self.decay.flora_fed =
                    self.decay.flora_fed.saturating_add(1);
            }
        }
        // Stench masks the trail but costs breath.
        if self.decay.head_stench >= STENCH_MIN {
            self.scent
                .wash(head, super::ScentChannel::Own);
            self.decay.scent_masks =
                self.decay.scent_masks.saturating_add(1);
            self.momentum.stamina = (self.momentum.stamina
                - STENCH_DRAIN_PER_TICK)
                .max(0.0);
        }
        for event in events {
            match event {
                DecayEvent::RichGround { rich_cells } => {
                    self.emit_audio(AudioEvent::Decay {
                        moment: 1,
                        detail: u8::try_from(
                            rich_cells.min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌱 RICH GROUND".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Decay,
                        format!(
                            "Rich ground: {rich_cells} cells of humus now feed the flora; eat there for a harvest bonus, and prey will graze toward it"
                        ),
                    );
                },
                DecayEvent::StenchWarning { stench } => {
                    self.emit_audio(AudioEvent::Decay {
                        moment: 2,
                        detail: u8::try_from(
                            (stench / 2).clamp(0, 15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "♨ RIPE — THE STENCH MASKS YOU, MOVE ON"
                            .to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Decay,
                        format!(
                            "Ripe carrion at stench {stench}: it masks your scent from prey but drains stamina while you linger"
                        ),
                    );
                },
            }
        }
    }

    /// Settle an eat against the soil (called from the
    /// decay tick): rich ground pays the harvest bonus
    /// with score, audio, juice, and narration.
    pub fn note_decay_eat(&mut self, head: Point) {
        let Some((fertility, points)) =
            self.decay.note_eat(head)
        else {
            return;
        };
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.emit_audio(AudioEvent::Decay {
            moment: 0,
            detail: fertility.min(15),
        });
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            format!("🌱 HARVEST fert {fertility} +{points}"),
            crate::color::Color::Green,
        );
        if points >= 12 {
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Decay,
                format!(
                    "Harvest bonus: ate on soil of fertility {fertility}, +{points} points"
                ),
            );
        }
    }
}
