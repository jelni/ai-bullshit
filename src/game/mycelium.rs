//! Mycelium Engine: the meadow finally has an
//! underground.
//!
//! Playtest evidence (2026-12-29, headless autopilot,
//! 3,000 ticks x seeds, debug): flora covers 68-80% of
//! the board, decay makes 10-14 rich cells and 92-144
//! fertility per run, rain fronts pass over damp
//! lowlands, fire leaves ash and scar — and nothing
//! underground ever answers. Rich soil feeds only the
//! cell it sits in, rain grows no mushrooms, ash grows
//! no morels, and the snake carries flora seeds but no
//! spores. The board is all surface.
//!
//! The Mycelium Engine grows the wood wide web under
//! it:
//!
//! * **Colonies.** Deterministic founder colonies seed
//!   damp, dense, fertile ground (and old ash, where
//!   morels belong). Hyphae thicken where moisture,
//!   fertility, and standing flora agree, and thread
//!   into neighbouring cells that can support them;
//!   open water, flame, frost, and heatwave push the
//!   web back or put it to sleep.
//! * **Mycorrhiza.** A mature web trades with the
//!   flora standing on it: fed cells thicken past
//!   their usual capacity, paid for out of the soil
//!   fertility the Decay Engine banked. Cover grows
//!   where the web runs, so the map of good ambush
//!   ground is drawn underground.
//! * **Fruiting.** Rain, storm, and leaf-fall fronts
//!   wake a mature web into mushrooms. The head
//!   harvests a ripe cap for points and stamina and
//!   comes away carrying spores; prey graze toward
//!   the flush, so a mushroom ring is also a hunting
//!   ground. Dry heat and frost rot the caps back.
//! * **Spore planting.** Carried spores settle where
//!   the snake crosses damp bare ground, founding new
//!   colonies the web could never reach on its own —
//!   the snake is the fungus's legs.
//! * **Tremor sense.** Eating or catching while the
//!   head rests on a mature web pays a capped bonus:
//!   prey footsteps arrive through the threads before
//!   they arrive through the air.
//! * **Fire and ash.** Flame sterilizes the web it
//!   crosses; the scar it leaves is morel ground, and
//!   the first rain after a burn fruits hardest there.
//! * **Visible.** Threads, web, and caps paint in
//!   terminal, web, and screenshot; `=` toggles them,
//!   and the HUD segment reports the web live.
//!
//! Pure arithmetic over flora, moisture, fertility,
//! water, flame, scar, and front: the same meadow
//! always fruits the same way.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks between mycelium steps (grow, spread, fruit).
pub const MYCELIUM_STEP_TICKS: u64 = 12;
/// Thickest hyphae a cell holds.
pub const HYPHAE_MAX: u8 = 9;
/// Hyphae at or above which the web is mature: it
/// feeds flora, fruits, and carries tremors.
pub const WEB_MATURE_MIN: u8 = 6;
/// Hyphae a cell needs before it threads into a
/// neighbour.
pub const SPREAD_HYPHAE_MIN: u8 = 5;
/// Ripest a mushroom cap gets.
pub const FRUIT_MAX: u8 = 9;
/// Cap ripeness the head can harvest.
pub const HARVEST_FRUIT_MIN: u8 = 4;
/// Cap on the tremor-sense eat bonus, in points.
pub const WEB_BONUS_CAP: u32 = 24;
/// Web ticks (head on mature hyphae) an eat needs
/// before the tremor bonus pays at all.
pub const WEB_STREAK_MIN: u32 = 30;
/// Moisture damp ground needs to take a spore.
pub const SPORE_MOISTURE_MIN: u8 = 5;
/// Spores one harvested cap loads onto the snake.
pub const SPORES_PER_CAP: u32 = 3;
/// Most spores the snake carries at once.
pub const SPORE_CARRY_CAP: u32 = 12;
/// Fruiting cells that count as a flush worth naming.
pub const FLUSH_CELLS: u32 = 10;
/// Stamina a harvested cap restores.
pub const HARVEST_STAMINA: f32 = 6.0;

/// What the web under a cell currently is, ripest
/// first.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum WebStage {
    #[default]
    Bare,
    /// A few threads, not yet a web.
    Threads,
    /// Mature hyphae: feeding, listening.
    Web,
    /// Mushrooms standing on the web.
    Fruiting,
}

impl WebStage {
    /// Stage for a cell's hyphae and fruit.
    #[must_use]
    pub const fn of(hyphae: u8, fruit: u8) -> Self {
        if fruit >= HARVEST_FRUIT_MIN {
            Self::Fruiting
        } else if hyphae >= WEB_MATURE_MIN {
            Self::Web
        } else if hyphae > 0 {
            Self::Threads
        } else {
            Self::Bare
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bare => "Bare",
            Self::Threads => "Threads",
            Self::Web => "Web",
            Self::Fruiting => "Fruiting",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Bare => "🍃",
            Self::Threads => "🕸",
            Self::Web => "🧵",
            Self::Fruiting => "🍄",
        }
    }

    /// Index into the stage-tick ledger (head cell).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Bare => 0,
            Self::Threads => 1,
            Self::Web => 2,
            Self::Fruiting => 3,
        }
    }
}

/// How a front treats the web; intensity deepens it.
/// Rain wakes it, leaf-fall feeds it, heat and frost
/// put it to sleep.
#[must_use]
pub fn front_mycelium(front: Front, intensity: u8) -> i32 {
    let base = match front {
        Front::Rain => 4,
        Front::Storm | Front::LeafFall => 3,
        Front::Bloom | Front::Fog => 2,
        Front::Clear => 0,
        Front::Gale => -1,
        Front::Snowfall => -2,
        Front::Frost => -3,
        Front::Heatwave => -4,
    };
    if base < 0 {
        base - i32::from(intensity.saturating_sub(1))
    } else {
        base + i32::from(intensity.saturating_sub(1))
    }
}

/// Whether a front wakes fruiting at all.
#[must_use]
pub const fn fruiting_front(front: Front) -> bool {
    matches!(
        front,
        Front::Rain | Front::Storm | Front::LeafFall
    )
}

/// How well one cell supports hyphae, 0..=`HYPHAE_MAX`:
/// damp, fertile, vegetated ground carries a web;
/// open water and flame carry nothing. Old ash is
/// morel ground and supports a web on its own.
#[must_use]
pub fn suitability(
    density: u8,
    moisture: u8,
    fertility: u8,
    depth: u8,
    flame: u8,
    scar: u16,
) -> u8 {
    if depth >= 2 || flame > 0 {
        return 0;
    }
    let mut score = i32::from(moisture)
        + i32::from(fertility) / 2
        + i32::from(density) / 2
        - i32::from(depth) * 3;
    if scar >= super::SCAR_FRESH_STEPS {
        // Old ash: the morels were waiting for this.
        score += 4;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0..=HYPHAE_MAX"
    )]
    {
        score.clamp(0, i32::from(HYPHAE_MAX)) as u8
    }
}

/// Something the mycelium engine wants announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MyceliumEvent {
    /// Rain woke the web into a flush worth naming.
    Flush { cells: u32 },
    /// The head harvested a ripe cap.
    Harvest { fruit: u8, points: u32 },
    /// Carried spores founded a new colony.
    Planted { colonies: u32 },
}

/// The web's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MyceliumEngine {
    /// Web marks visible (`=` toggles). Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Hyphae density per cell, 0..=`HYPHAE_MAX`.
    pub hyphae: Vec<u8>,
    /// Mushroom ripeness per cell, 0..=`FRUIT_MAX`.
    pub fruit: Vec<u8>,
    /// Whether founder colonies have been seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Stage under the head as of the last tick.
    pub head_stage: WebStage,
    /// Hyphae at the head as of the last tick.
    pub head_hyphae: u8,
    /// Fruit at the head as of the last tick.
    pub head_fruit: u8,
    /// Current unbroken run of ticks with the head on
    /// a mature web (the tremor-sense ledger).
    pub web_streak: u32,
    /// Spores currently carried from harvested caps.
    pub spores_carried: u32,
    /// Cells the web fed on the last step; the caller
    /// drains this into Flora (and pays Decay).
    pub fed_cells: Vec<Point>,
    // Run ledger.
    pub ticks: u64,
    pub steps: u64,
    pub stage_ticks: [u32; 4],
    pub colonies_seeded: u32,
    pub colonies_planted: u32,
    pub spread_cells: u32,
    pub flora_fed: u32,
    pub harvests: u32,
    pub harvest_points: u32,
    pub spores_picked: u32,
    pub peak_fruiting: u32,
    pub flushes: u32,
    pub sterilized: u32,
    pub web_eats: u32,
    pub web_points: u32,
    pub toggles: u32,
    flush_announced: bool,
}

impl Default for MyceliumEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            hyphae: Vec::new(),
            fruit: Vec::new(),
            generated: false,
            head: Point::default(),
            head_stage: WebStage::Bare,
            head_hyphae: 0,
            head_fruit: 0,
            web_streak: 0,
            spores_carried: 0,
            fed_cells: Vec::new(),
            ticks: 0,
            steps: 0,
            stage_ticks: [0; 4],
            colonies_seeded: 0,
            colonies_planted: 0,
            spread_cells: 0,
            flora_fed: 0,
            harvests: 0,
            harvest_points: 0,
            spores_picked: 0,
            peak_fruiting: 0,
            flushes: 0,
            sterilized: 0,
            web_eats: 0,
            web_points: 0,
            toggles: 0,
            flush_announced: false,
        }
    }
}

impl MyceliumEngine {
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

    /// Size the fields if the board changed. Founder
    /// colonies wait for the first tick's landscape
    /// snapshot: the web seeds where the ground says.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.generated
            && self.seed == seed
            && self.width == width
            && self.height == height
            && self.hyphae.len() == self.cells()
        {
            return;
        }
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.hyphae.len() == self.cells()
            && !self.hyphae.is_empty()
        {
            // Sized but not yet seeded (fresh reset).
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
        self.hyphae = vec![0; cells];
        self.fruit = vec![0; cells];
    }

    /// Whether the fields are sized yet (renderers skip
    /// the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.hyphae.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn hyphae_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.hyphae.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn fruit_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.fruit.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn stage_at(&self, point: Point) -> WebStage {
        WebStage::of(self.hyphae_at(point), self.fruit_at(point))
    }

    /// How prey read the web: a ripe cap is grazing
    /// worth crossing the board for, mature threads
    /// are damp ground worth lingering on.
    #[must_use]
    pub fn ground_score_at(&self, point: Point) -> i32 {
        let fruit = i32::from(self.fruit_at(point));
        let mut score = 0;
        if fruit >= i32::from(HARVEST_FRUIT_MIN) {
            score += fruit;
        }
        if self.hyphae_at(point) >= WEB_MATURE_MIN {
            score += 2;
        }
        score
    }

    /// Found a colony directly (staged playtests,
    /// spores). Returns the hyphae actually set.
    pub fn colonize(&mut self, point: Point, density: u8) -> u8 {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        let Some(cell) = self.hyphae.get_mut(idx) else {
            return 0;
        };
        let was = *cell;
        *cell = (*cell).max(density.min(HYPHAE_MAX));
        if was == 0 && *cell > 0 {
            self.colonies_seeded =
                self.colonies_seeded.saturating_add(1);
        }
        *cell
    }

    /// Cells carrying any hyphae.
    #[must_use]
    pub fn web_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.hyphae.iter().filter(|&&h| h > 0).count() as u32
        }
    }

    /// Cells with a mature web.
    #[must_use]
    pub fn mature_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.hyphae
                .iter()
                .filter(|&&h| h >= WEB_MATURE_MIN)
                .count() as u32
        }
    }

    /// Cells with a harvestable cap standing.
    #[must_use]
    pub fn fruiting_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.fruit
                .iter()
                .filter(|&&f| f >= HARVEST_FRUIT_MIN)
                .count() as u32
        }
    }

    /// Share of the board under hyphae, percent.
    #[must_use]
    pub fn coverage_percent(&self) -> u32 {
        let cells = self.cells();
        if cells == 0 {
            return 0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.web_cells() * 100 / cells as u32
        }
    }

    /// Small deterministic hash per (seed, step, cell,
    /// salt), same family as the other landscape
    /// engines. No RNG stream is consumed, so terminal,
    /// web, screenshot, and replay all fruit alike.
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

    /// Seed founder colonies from the landscape: damp,
    /// dense, fertile cells and old ash take a colony
    /// on a deterministic hash gate, so every run of
    /// the same seed grows the same underground.
    fn seed_colonies(
        &mut self,
        density: &[u8],
        moisture: &[u8],
        fertility: &[u8],
        depth: &[u8],
        scar: &[u16],
    ) {
        self.generated = true;
        for idx in 0..self.cells() {
            let dens = density.get(idx).copied().unwrap_or(0);
            let moist = moisture.get(idx).copied().unwrap_or(0);
            let fert = fertility.get(idx).copied().unwrap_or(0);
            let dep = depth.get(idx).copied().unwrap_or(0);
            let scar_age = scar.get(idx).copied().unwrap_or(0);
            let suit = suitability(dens, moist, fert, dep, 0, scar_age);
            let ash_ground = scar_age >= super::SCAR_FRESH_STEPS;
            let gate = if ash_ground { 3 } else { 14 };
            if suit >= 7
                && self.hash(0, idx, 0x4D59).is_multiple_of(gate)
                && let Some(cell) = self.hyphae.get_mut(idx)
                && *cell == 0
            {
                *cell = 4;
                self.colonies_seeded =
                    self.colonies_seeded.saturating_add(1);
            }
        }
    }

    /// One mycelium tick: settle the head's web, harvest
    /// or plant at the head, and on step ticks grow,
    /// spread, fruit, and feed against the landscape
    /// snapshots. Fed cells are collected for the
    /// caller to land in Flora and pay out of Decay.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: head, front, landscape fields"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        front: Front,
        intensity: u8,
        density: &[u8],
        moisture: &[u8],
        fertility: &[u8],
        depth: &[u8],
        flame: &[u8],
        scar: &[u16],
    ) -> Vec<MyceliumEvent> {
        let mut events = Vec::new();
        if !self.generated {
            self.seed_colonies(
                density, moisture, fertility, depth, scar,
            );
        }
        self.head = head;
        self.ticks = self.ticks.saturating_add(1);
        self.head_hyphae = self.hyphae_at(head);
        self.head_fruit = self.fruit_at(head);
        self.head_stage = self.stage_at(head);
        self.stage_ticks[self.head_stage.index()] =
            self.stage_ticks[self.head_stage.index()]
                .saturating_add(1);
        if self.head_hyphae >= WEB_MATURE_MIN {
            self.web_streak = self.web_streak.saturating_add(1);
        } else {
            self.web_streak = 0;
        }

        // Harvest: the head crosses a ripe cap and
        // comes away fed and carrying spores.
        if self.head_fruit >= HARVEST_FRUIT_MIN
            && let Some(idx) = self.index(head)
            && let Some(cap) = self.fruit.get_mut(idx)
        {
            let fruit = *cap;
            *cap = 0;
            let points = 4 + u32::from(fruit) * 2;
            self.harvests = self.harvests.saturating_add(1);
            self.harvest_points =
                self.harvest_points.saturating_add(points);
            let picked = SPORES_PER_CAP
                .min(SPORE_CARRY_CAP - self.spores_carried);
            self.spores_carried += picked;
            self.spores_picked =
                self.spores_picked.saturating_add(picked);
            self.head_fruit = 0;
            events.push(MyceliumEvent::Harvest { fruit, points });
        } else if self.spores_carried > 0
            && self.head_hyphae == 0
            && let Some(idx) = self.index(head)
        {
            // Planting: carried spores settle on damp
            // bare ground the web could not reach.
            let moist = moisture.get(idx).copied().unwrap_or(0);
            let dep = depth.get(idx).copied().unwrap_or(0);
            if moist >= SPORE_MOISTURE_MIN && dep == 0 {
                self.spores_carried -= 1;
                if let Some(cell) = self.hyphae.get_mut(idx) {
                    *cell = 3;
                }
                self.colonies_planted =
                    self.colonies_planted.saturating_add(1);
                self.head_hyphae = 3;
                events.push(MyceliumEvent::Planted {
                    colonies: self.colonies_planted,
                });
            }
        }

        if self.ticks.is_multiple_of(MYCELIUM_STEP_TICKS) {
            self.web_step(
                front, intensity, density, moisture,
                fertility, depth, flame, scar,
            );
        }
        let fruiting = self.fruiting_cells();
        self.peak_fruiting = self.peak_fruiting.max(fruiting);
        if !self.flush_announced && fruiting >= FLUSH_CELLS {
            self.flush_announced = true;
            self.flushes = self.flushes.saturating_add(1);
            events.push(MyceliumEvent::Flush { cells: fruiting });
        }
        if fruiting == 0 {
            self.flush_announced = false;
        }
        events
    }

    /// One web step over the whole board: flame
    /// sterilizes, hyphae grow toward what the ground
    /// supports and thread into neighbours, fruiting
    /// fronts raise caps on a mature web (hardest on
    /// old ash), hostile fronts rot caps and thin the
    /// threads, and a mature web feeds the flora
    /// standing on it.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one step: sterilize, grow, spread, feed, fruit"
    )]
    fn web_step(
        &mut self,
        front: Front,
        intensity: u8,
        density: &[u8],
        moisture: &[u8],
        fertility: &[u8],
        depth: &[u8],
        flame: &[u8],
        scar: &[u16],
    ) {
        self.steps = self.steps.saturating_add(1);
        let step = self.steps;
        let mood = front_mycelium(front, intensity);
        let width = usize::from(self.width);
        let height = usize::from(self.height);
        let mut next = self.hyphae.clone();
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                let dens = density.get(idx).copied().unwrap_or(0);
                let moist = moisture.get(idx).copied().unwrap_or(0);
                let fert = fertility.get(idx).copied().unwrap_or(0);
                let dep = depth.get(idx).copied().unwrap_or(0);
                let fl = flame.get(idx).copied().unwrap_or(0);
                let scar_age = scar.get(idx).copied().unwrap_or(0);
                let suit =
                    suitability(dens, moist, fert, dep, fl, scar_age);
                let here = self.hyphae.get(idx).copied().unwrap_or(0);

                // Flame sterilizes; deep water drowns.
                if fl > 0 || dep >= 2 {
                    if here > 0 {
                        self.sterilized =
                            self.sterilized.saturating_add(1);
                    }
                    if let Some(cell) = next.get_mut(idx) {
                        *cell = 0;
                    }
                    if let Some(cap) = self.fruit.get_mut(idx) {
                        *cap = 0;
                    }
                    continue;
                }

                if here > 0 {
                    // Grow toward what the ground
                    // supports; a hostile front thins
                    // the web back a thread at a time.
                    let target = if mood < 0 {
                        suit.saturating_sub(2)
                    } else {
                        suit
                    };
                    let grown = if here < target
                        && self
                            .hash(step, idx, 0x6B01)
                            .is_multiple_of(2)
                    {
                        here + 1
                    } else if here > target.saturating_add(2)
                        && mood <= 0
                    {
                        here - 1
                    } else {
                        here
                    };
                    if let Some(cell) = next.get_mut(idx) {
                        *cell = (*cell).max(grown).min(HYPHAE_MAX);
                        if grown == 0 {
                            *cell = 0;
                        }
                    }
                    // Thread into a neighbour that can
                    // support a web.
                    if here >= SPREAD_HYPHAE_MIN {
                        let dir =
                            self.hash(step, idx, 0x6B02) % 4;
                        let (nx, ny) = match dir {
                            0 => (x.wrapping_add(1), y),
                            1 => (x.wrapping_sub(1), y),
                            2 => (x, y.wrapping_add(1)),
                            _ => (x, y.wrapping_sub(1)),
                        };
                        if nx < width && ny < height {
                            let nidx = ny * width + nx;
                            let nsuit = suitability(
                                density.get(nidx).copied().unwrap_or(0),
                                moisture
                                    .get(nidx)
                                    .copied()
                                    .unwrap_or(0),
                                fertility
                                    .get(nidx)
                                    .copied()
                                    .unwrap_or(0),
                                depth.get(nidx).copied().unwrap_or(0),
                                flame.get(nidx).copied().unwrap_or(0),
                                scar.get(nidx).copied().unwrap_or(0),
                            );
                            if nsuit >= 5
                                && self
                                    .hyphae
                                    .get(nidx)
                                    .copied()
                                    .unwrap_or(0)
                                    == 0
                                && let Some(cell) =
                                    next.get_mut(nidx)
                                && *cell == 0
                            {
                                *cell = 2;
                                self.spread_cells = self
                                    .spread_cells
                                    .saturating_add(1);
                            }
                        }
                    }
                    // Mycorrhiza: a mature web feeds the
                    // flora standing on it, now and then,
                    // paid out of banked fertility.
                    if here >= WEB_MATURE_MIN
                        && dens > 0
                        && fert > 0
                        && mood >= 0
                        && self
                            .hash(step, idx, 0x6B03)
                            .is_multiple_of(24)
                    {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "board coords fit u16"
                        )]
                        self.fed_cells.push(Point {
                            x: x as u16,
                            y: y as u16,
                        });
                    }
                }

                // Fruiting: wet fronts raise caps on a
                // mature web, hardest on old ash; hostile
                // fronts rot them back.
                let cap = self.fruit.get(idx).copied().unwrap_or(0);
                let new_cap = if fruiting_front(front)
                    && here >= WEB_MATURE_MIN
                    && suit >= 6
                {
                    let rate = if scar_age
                        >= super::SCAR_FRESH_STEPS
                    {
                        2
                    } else {
                        1
                    };
                    cap.saturating_add(rate).min(FRUIT_MAX)
                } else if cap > 0
                    && (mood < 0
                        || self
                            .hash(step, idx, 0x6B04)
                            .is_multiple_of(6))
                {
                    cap - 1
                } else {
                    cap
                };
                if let Some(cell) = self.fruit.get_mut(idx) {
                    *cell = new_cap;
                }
            }
        }
        self.hyphae = next;
    }

    /// Settle an eat against the web: a sustained run
    /// with the head on mature hyphae pays the tremor
    /// bonus. Returns (streak, points) when it pays.
    pub fn note_eat(&mut self) -> Option<(u32, u32)> {
        if self.web_streak < WEB_STREAK_MIN
            || self.head_hyphae < WEB_MATURE_MIN
        {
            return None;
        }
        let points =
            (self.web_streak / 8).min(WEB_BONUS_CAP);
        if points == 0 {
            return None;
        }
        self.web_eats = self.web_eats.saturating_add(1);
        self.web_points = self.web_points.saturating_add(points);
        Some((self.web_streak, points))
    }

    /// Web glyph for a cell. `None` on bare ground.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        let fruit = self.fruit_at(point);
        if fruit >= 7 {
            return Some('♣');
        }
        if fruit >= HARVEST_FRUIT_MIN {
            return Some('♧');
        }
        let hyphae = self.hyphae_at(point);
        if hyphae >= WEB_MATURE_MIN
            && (point.x + point.y).is_multiple_of(2)
        {
            return Some('∴');
        }
        if hyphae >= 3 && (point.x * 3 + point.y).is_multiple_of(3) {
            return Some('·');
        }
        None
    }

    /// Web colour by stage: ripe cap red-brown, young
    /// cap pale tan, mature threads violet-grey.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        let fruit = self.fruit_at(point);
        if fruit >= 7 {
            return Some((205, 90, 70));
        }
        if fruit >= HARVEST_FRUIT_MIN {
            return Some((215, 175, 130));
        }
        if self.hyphae_at(point) >= WEB_MATURE_MIN {
            return Some((165, 150, 190));
        }
        if self.hyphae_at(point) >= 3 {
            return Some((130, 120, 150));
        }
        None
    }

    /// Wash colour and alpha for web/screenshot: caps
    /// read strongest, threads are a faint violet haze.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let color = self.color_at(point)?;
        let fruit = self.fruit_at(point);
        let alpha = if fruit >= HARVEST_FRUIT_MIN {
            f32::from(fruit).mul_add(0.03, 0.28)
        } else {
            f32::from(self.hyphae_at(point)).mul_add(0.015, 0.08)
        };
        Some((color, alpha.min(0.55)))
    }

    /// Run rank, fungus-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.harvests >= 5 && self.colonies_planted >= 5 {
            "Spore Shepherd"
        } else if self.harvests >= 3 || self.web_eats >= 2 {
            "Morel Hunter"
        } else if self.harvests >= 1 || self.colonies_planted >= 1 {
            "Cap Picker"
        } else if self.mature_cells_cached() > 0 {
            "Thread Walker"
        } else if self.ticks > 0 {
            "Surface Dweller"
        } else {
            "Unseeded"
        }
    }

    /// Mature-cell count for `rank` (const context
    /// workaround: counts from the ledger instead).
    const fn mature_cells_cached(&self) -> u32 {
        self.stage_ticks[2] + self.stage_ticks[3]
    }

    /// HUD segment: web under the head, coverage and
    /// caps board-wide.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "{} {} · web {}% caps {} spores {} [=]",
            self.head_stage.glyph(),
            self.head_stage.name(),
            self.coverage_percent(),
            self.fruiting_cells(),
            self.spores_carried,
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
            "🍄 Mycelium: {} founder colon(ies), {} planted from {} spore(s) picked · web {}% of board ({} mature, {} spread, {} sterilized) · {} flora fed · {} cap(s) harvested +{} pts (peak {} fruiting, {} flush(es)) · {} tremor eat(s) +{} pts — {}",
            self.colonies_seeded,
            self.colonies_planted,
            self.spores_picked,
            self.coverage_percent(),
            self.mature_cells(),
            self.spread_cells,
            self.sterilized,
            self.flora_fed,
            self.harvests,
            self.harvest_points,
            self.peak_fruiting,
            self.flushes,
            self.web_eats,
            self.web_points,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the web fields
    /// if they are stale.
    pub fn ensure_mycelium(&mut self) {
        self.ensure_fire();
        self.mycelium
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the web marks (`=`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_mycelium_view(&mut self) -> bool {
        self.ensure_mycelium();
        let view = self.mycelium.toggle_view();
        self.emit_audio(AudioEvent::Mycelium {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Mycelium,
            if view {
                format!(
                    "Mycelium view on: web under {}% of the board, {} mushroom cap(s) standing; rain fruits a mature web, harvest caps for spores, plant them on damp ground",
                    self.mycelium.coverage_percent(),
                    self.mycelium.fruiting_cells()
                )
            } else {
                "Mycelium view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Mycelium: web marks {} (= toggles; rain fruits mushrooms on mature hyphae, caps pay points and stamina and load spores, damp bare ground takes a planting, prey graze the flush).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Magenta,
        ));
        view
    }

    /// Mycelium tick (see `mycelium.rs`): settle the
    /// tremor bonus, grow and fruit the web against
    /// the final flora, soil, water, and burn, land
    /// mycorrhiza feeding in Flora paid out of Decay
    /// fertility, and settle harvests at the head.
    /// Runs after fire; prey read the web on the next
    /// hunt tick, the same one-tick lag as ground.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: tremor, web, feeding, events"
    )]
    pub fn update_mycelium(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !MyceliumEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_mycelium();
        let head = self.snake.head();
        let ate_food = self.food_eaten_session > food_before;
        let caught = self.hunt.caught > hunt_before;
        // The web that heard the strike is last tick's
        // web under the head; settle before this tick's
        // growth moves it.
        if ate_food || caught {
            self.note_mycelium_eat(head);
        }
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let fertility = self.decay.fertility.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let scar = self.fire.scar.clone();
        let events = self.mycelium.on_tick(
            head,
            self.season.front,
            self.season.intensity,
            &density,
            &moisture,
            &fertility,
            &depth,
            &flame,
            &scar,
        );
        // Mycorrhiza: the web thickens flora past its
        // usual capacity, paid out of banked fertility.
        let fed = std::mem::take(&mut self.mycelium.fed_cells);
        for point in fed {
            if self.water.depth_at(point) > 0 {
                continue;
            }
            let idx = usize::from(point.y)
                * usize::from(self.width)
                + usize::from(point.x);
            let paid = self
                .decay
                .fertility
                .get_mut(idx)
                .is_some_and(|fert| {
                    if *fert > 0 {
                        *fert -= 1;
                        true
                    } else {
                        false
                    }
                });
            if !paid {
                continue;
            }
            if let Some(cell) = self.flora.density.get_mut(idx)
                && *cell < 9
                && *cell
                    < self
                        .flora
                        .capacity
                        .get(idx)
                        .copied()
                        .unwrap_or(9)
                        .saturating_add(3)
            {
                *cell += 1;
                self.mycelium.flora_fed =
                    self.mycelium.flora_fed.saturating_add(1);
            }
        }
        for event in events {
            match event {
                MyceliumEvent::Flush { cells } => {
                    self.emit_audio(AudioEvent::Mycelium {
                        moment: 1,
                        detail: u8::try_from(cells.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🍄 MUSHROOM FLUSH".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mycelium,
                        format!(
                            "Mushroom flush: {cells} caps standing on the web; harvest them for points, stamina, and spores, and expect prey grazing toward them"
                        ),
                    );
                },
                MyceliumEvent::Harvest { fruit, points } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina =
                        (self.momentum.stamina + HARVEST_STAMINA)
                            .min(100.0);
                    self.emit_audio(AudioEvent::Mycelium {
                        moment: 0,
                        detail: fruit.min(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🍄 CAP {fruit} +{points}"),
                        crate::color::Color::Magenta,
                    );
                    if points >= 16 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Mycelium,
                            format!(
                                "Harvested a ripe cap of {fruit}, +{points} points and stamina; you carry {} spore(s) for damp bare ground",
                                self.mycelium.spores_carried
                            ),
                        );
                    }
                },
                MyceliumEvent::Planted { colonies } => {
                    self.emit_audio(AudioEvent::Mycelium {
                        moment: 2,
                        detail: u8::try_from(colonies.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🍄 SPORES PLANTED".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Mycelium,
                        format!(
                            "Spores planted: colony {colonies} founded on damp ground; rain will fruit it once the web matures"
                        ),
                    );
                },
            }
        }
    }

    /// Settle an eat against the web (called from the
    /// mycelium tick): prey footsteps through mature
    /// hyphae pay the tremor bonus.
    pub fn note_mycelium_eat(&mut self, head: Point) {
        let Some((streak, points)) = self.mycelium.note_eat()
        else {
            return;
        };
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.emit_audio(AudioEvent::Mycelium {
            moment: 0,
            detail: u8::try_from((streak / 8).min(15))
                .unwrap_or(15),
        });
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            format!("🍄 TREMOR {streak} +{points}"),
            crate::color::Color::Magenta,
        );
        if points >= 12 {
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Mycelium,
                format!(
                    "Tremor bonus: ate after {streak} ticks listening through the web, +{points} points"
                ),
            );
        }
    }
}
