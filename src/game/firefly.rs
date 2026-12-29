//! Firefly Engine: the meadow finally glows.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! 1,500 ticks, seed 1): the night board is busy —
//! hoarfrost whitening 282 cells, fog pooling, the
//! owl hunting, the snake torpid at -2 degrees — and
//! completely dark. `firefly` and `glowworm`
//! appeared in zero source files. Dew beaded pearls
//! nobody could see, fog muffled a head with no
//! lantern to carry through it, the flock roosted
//! and the bees grounded and the night belonged to
//! the owl alone. The meadow had a morning — but no
//! living light after dusk.
//!
//! The Firefly Engine puts the missing glow in:
//!
//! * **Habitat is ground truth.** Larval ground is
//!   seeded deterministically where damp flora stands
//!   in still air; glowworm females anchor in the
//!   best of it and shine steadily from the grass.
//! * **Emergence is weather.** At dusk and night the
//!   males rise in numbers the habitat, the front,
//!   and the temperature agree on: fog and bloom
//!   call them up, rain, storm, gale, snowfall, and
//!   frost keep them down, flame and open water hold
//!   none, and dawn calls everyone home.
//! * **Flashes synchronize.** Each fly is an
//!   oscillator; a neighbour's flash pulls its phase
//!   forward, so scattered blinking organises into
//!   travelling waves of light — measured live as a
//!   synchrony share, announced when the meadow
//!   pulses as one.
//! * **Glow is a field.** Flashing flies and steady
//!   glowworms spill light cell by cell; a head in
//!   strong glow breathes easier, and glow inside
//!   dew-fog lights the bank from within.
//! * **The lantern is a verb.** Running a flashing
//!   fly catches it: points, stamina, and a carried
//!   lantern that lights the head through fog and
//!   frost until it fades. Sprinting scatters the
//!   display dark; so does the hunting owl passing
//!   over it. A concealed, patient head catches
//!   what a charging one never sees.
//! * **Visible.** Flashing flies, dark drifters, and
//!   glowworm anchors paint in terminal, web, and
//!   screenshot; `*` toggles them, and the HUD
//!   segment reports the display live.
//!
//! Pure arithmetic over flora density/moisture,
//! water depth, flame, wind shelter, dew, fog,
//! ambient temperature, front, and sun phase: the
//! same meadow always glows the same way, in
//! terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Strongest glow a cell holds.
pub const GLOW_MAX: u8 = 9;
/// Glow that reads as strong (head breathes easy).
pub const GLOW_STRONG_MIN: u8 = 5;
/// Habitat strength that can launch flies.
pub const HABITAT_MIN: u8 = 4;
/// Most flies on the wing at once.
pub const FLY_CAP: usize = 48;
/// Flash oscillator period, in ticks.
pub const FLASH_PERIOD: u16 = 48;
/// Ticks of each period a fly spends lit.
pub const FLASH_LIT_TICKS: u16 = 9;
/// Synchrony share (permille of flying flies lit in
/// the same window) that reads as a wave.
pub const SYNC_WAVE_PERMILLE: u32 = 550;
/// Flying flies a synchrony wave needs.
pub const SYNC_MIN_FLYING: u32 = 8;
/// Points one caught firefly pays.
pub const CATCH_POINTS: u32 = 10;
/// Stamina one caught firefly restores.
pub const CATCH_STAMINA: f32 = 4.0;
/// Lantern ticks one catch adds.
pub const LANTERN_TICKS_PER_CATCH: u32 = 240;
/// Longest the lantern burns.
pub const LANTERN_MAX_TICKS: u32 = 900;
/// Ambient (milli-degrees) below which nobody rises.
pub const EMERGE_MIN_MILLI: i32 = -2_000;
/// Ambient (milli-degrees) at which the full
/// habitat rises.
pub const EMERGE_FULL_MILLI: i32 = 9_000;

/// Whether the display runs in this phase (dusk and
/// night) rather than everyone being home.
#[must_use]
pub const fn glow_active(phase: SunPhase) -> bool {
    matches!(phase, SunPhase::Dusk | SunPhase::Night)
}

/// Emergence the front itself calls for, -4..=+3:
/// fog and bloom evenings are firefly weather;
/// rain, storm, gale, and frost ground the display.
#[must_use]
pub const fn front_glow(front: Front) -> i32 {
    match front {
        Front::Fog => 3,
        Front::Bloom => 2,
        Front::Clear | Front::LeafFall => 1,
        Front::Heatwave => 0,
        Front::Rain => -3,
        Front::Storm | Front::Gale | Front::Snowfall | Front::Frost => -4,
    }
}

/// Landscape snapshots one firefly tick reads.
/// Bundled so the tick signature stays honest as
/// the stack grows.
#[derive(Clone, Copy)]
pub struct FireflyFields<'a> {
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub depth: &'a [u8],
    pub flame: &'a [u8],
    pub shelter: &'a [u8],
    pub dew: &'a [u8],
    pub fog: &'a [u8],
    pub ambient_milli: &'a [i32],
}

impl FireflyFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8, u8, i32) {
        (
            self.density.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.shelter.get(idx).copied().unwrap_or(0),
            self.dew.get(idx).copied().unwrap_or(0),
            self.fog.get(idx).copied().unwrap_or(0),
            self.ambient_milli.get(idx).copied().unwrap_or(15_000),
        )
    }
}

/// The habitat strength of one cell: how much larval
/// ground this exact patch of grass is. Pure, so
/// tests and staged playtests can reason about a
/// single cell without a board.
#[must_use]
pub fn habitat_strength(
    density: u8,
    moisture: u8,
    depth: u8,
    flame: u8,
    shelter: u8,
    dew: u8,
) -> u8 {
    // Flame and open water hold no larvae.
    if flame > 0 || depth > 0 {
        return 0;
    }
    // Damp standing flora in still air, beaded with
    // dew, is the whole recipe.
    let strength = i32::from(density) / 2
        + i32::from(moisture) / 2
        + i32::from(shelter) / 3
        + i32::from(dew) / 3
        - 3;
    u8::try_from(strength.clamp(0, i32::from(GLOW_MAX)))
        .unwrap_or(GLOW_MAX)
}

/// How much of the habitat rises tonight, permille:
/// warmth and front decide, phase gates.
#[must_use]
pub fn emergence_permille(
    ambient_milli: i32,
    front: Front,
    phase: SunPhase,
) -> u32 {
    if !glow_active(phase) {
        return 0;
    }
    if ambient_milli <= EMERGE_MIN_MILLI {
        return 0;
    }
    let warmth = if ambient_milli >= EMERGE_FULL_MILLI {
        1_000
    } else {
        // Linear ramp from a cold trickle to the
        // full display.
        let span = EMERGE_FULL_MILLI - EMERGE_MIN_MILLI;
        let into = ambient_milli - EMERGE_MIN_MILLI;
        300 + into * 700 / span
    };
    let front_shift = front_glow(front) * 70;
    u32::try_from((warmth + front_shift).clamp(0, 1_000))
        .unwrap_or(0)
}

/// Something the firefly engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireflyEvent {
    /// The display rose over the meadow.
    Emergence { flying: u32 },
    /// The flashes organised into a wave.
    Synchrony { permille: u32, flying: u32 },
    /// The head caught a flashing fly.
    Caught { points: u32, total: u32 },
    /// The carried lantern lit (or relit).
    LanternLit { ticks: u32 },
    /// The display scattered dark.
    Scatter { count: u32 },
    /// Dawn called everyone home.
    LightsOut { flying: u32 },
}

/// One male on the wing: an oscillator with a home.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Firefly {
    pub pos: Point,
    pub home: Point,
    /// Oscillator phase, 0..`FLASH_PERIOD`.
    pub phase: u16,
    /// Ticks spent dark after a scatter.
    pub dark_ticks: u16,
}

impl Firefly {
    /// Whether this fly is lit right now.
    #[must_use]
    pub const fn flashing(&self) -> bool {
        self.dark_ticks == 0 && self.phase < FLASH_LIT_TICKS
    }

    /// Flash brightness 0..=9: a quick rise, a slow
    /// fall, dark the rest of the period.
    #[must_use]
    pub const fn brightness(&self) -> u8 {
        if !self.flashing() {
            return 0;
        }
        match self.phase {
            0 | 6 => 5,
            1 => 8,
            2..=4 => 9,
            5 => 7,
            7 => 3,
            _ => 1,
        }
    }
}

/// The display's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FireflyEngine {
    /// Glow marks visible (`*` toggles). Survives
    /// reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Larval habitat strength per cell, 0 = none.
    pub habitat: Vec<u8>,
    /// Glowworm anchors: steady female light in the
    /// best habitat.
    pub glowworm: Vec<bool>,
    /// Light spill per cell, recomputed every tick.
    pub glow: Vec<u8>,
    /// Males currently on the wing.
    pub flies: Vec<Firefly>,
    /// Whether habitat has been seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Glow under the head (lantern included).
    pub head_glow: u8,
    /// Whether the head stands in strong glow.
    pub head_in_glow: bool,
    /// Carried lantern ticks remaining.
    pub lantern_ticks: u32,
    /// Flies on the wing as of the last tick.
    pub flying: u32,
    /// Flies lit as of the last tick.
    pub flashing: u32,
    /// Synchrony share as of the last tick, permille.
    pub synchrony_permille: u32,
    /// Strong-glow cells as of the last tick.
    pub glow_cells: u32,
    /// Habitat cells as of the last tick.
    pub habitat_cells: u32,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    // Run ledger.
    pub ticks: u64,
    pub emergences: u32,
    pub synchronies: u32,
    pub caught: u32,
    pub catch_points: u32,
    pub lantern_lits: u32,
    pub lantern_ticks_total: u32,
    pub scatters: u32,
    pub scattered_flies: u32,
    pub lights_outs: u32,
    pub glow_ticks: u32,
    pub fog_lit_ticks: u32,
    pub peak_flying: u32,
    pub peak_glow_cells: u32,
    pub peak_synchrony: u32,
    pub toggles: u32,
    sync_cooldown: u32,
    scatter_cooldown: u32,
    was_displaying: bool,
}

impl Default for FireflyEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            glowworm: Vec::new(),
            glow: Vec::new(),
            flies: Vec::new(),
            generated: false,
            head: Point::default(),
            head_glow: 0,
            head_in_glow: false,
            lantern_ticks: 0,
            flying: 0,
            flashing: 0,
            synchrony_permille: 0,
            glow_cells: 0,
            habitat_cells: 0,
            phase: SunPhase::Day,
            ticks: 0,
            emergences: 0,
            synchronies: 0,
            caught: 0,
            catch_points: 0,
            lantern_lits: 0,
            lantern_ticks_total: 0,
            scatters: 0,
            scattered_flies: 0,
            lights_outs: 0,
            glow_ticks: 0,
            fog_lit_ticks: 0,
            peak_flying: 0,
            peak_glow_cells: 0,
            peak_synchrony: 0,
            toggles: 0,
            sync_cooldown: 0,
            scatter_cooldown: 0,
            was_displaying: false,
        }
    }
}

/// Deterministic cell hash: same meadow, same glow.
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

const fn manhattan(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

impl FireflyEngine {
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

    /// Size the fields if the board changed. Habitat
    /// waits for the first tick's flora: larvae live
    /// where the damp grass stands.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.habitat.len() == self.cells()
            && !self.habitat.is_empty()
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
        self.habitat = vec![0; cells];
        self.glowworm = vec![false; cells];
        self.glow = vec![0; cells];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.habitat.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn glow_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.glow.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn habitat_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.habitat.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether a glowworm anchor shines here.
    #[must_use]
    pub fn glowworm_at(&self, point: Point) -> bool {
        self.index(point)
            .and_then(|idx| self.glowworm.get(idx).copied())
            .unwrap_or(false)
    }

    /// The brightest fly over a cell, if any.
    #[must_use]
    pub fn fly_at(&self, point: Point) -> Option<Firefly> {
        self.flies
            .iter()
            .filter(|fly| fly.pos == point)
            .max_by_key(|fly| fly.brightness())
            .copied()
    }

    /// Stage habitat directly (staged playtests).
    pub fn set_habitat(&mut self, point: Point, value: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.habitat.get_mut(idx)
        {
            *cell = value.min(GLOW_MAX);
        }
        self.generated = true;
    }

    /// Stage a glowworm anchor directly.
    pub fn set_glowworm(&mut self, point: Point) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.glowworm.get_mut(idx)
        {
            *cell = true;
        }
        self.generated = true;
    }

    /// Stage a fly directly (staged playtests).
    pub fn add_fly(&mut self, pos: Point, phase: u16) {
        if self.flies.len() < FLY_CAP {
            self.flies.push(Firefly {
                pos,
                home: pos,
                phase: phase % FLASH_PERIOD,
                dark_ticks: 0,
            });
        }
        self.generated = true;
    }

    fn seed_habitat(&mut self, fields: &FireflyFields<'_>) {
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            if !self.interior(point) {
                continue;
            }
            let (density, moisture, depth, flame, shelter, dew, ..) =
                fields.at(idx);
            let strength = habitat_strength(
                density, moisture, depth, flame, shelter, dew,
            );
            // Larval ground is patchy: strong cells
            // seed sparsely and deterministically, so
            // the display has addresses, not a wash.
            if strength >= HABITAT_MIN - 1
                && cell_hash(self.seed, point.x, point.y, 0xF17E)
                    .is_multiple_of(3)
            {
                self.habitat[idx] = strength;
                // The best ground holds a steady
                // female glow.
                if strength >= 7
                    && cell_hash(self.seed, point.x, point.y, 0x6107)
                        .is_multiple_of(3)
                {
                    self.glowworm[idx] = true;
                }
            }
        }
        self.generated = true;
    }
}

impl FireflyEngine {
    /// One firefly tick: emerge, drift, flash,
    /// synchronise, spill glow, and settle the
    /// head's catch and lantern. Deterministic: the
    /// same meadow glows the same way every run.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: head, weather, predator, fields"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: emergence, display, catch"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        concealed: bool,
        phase: SunPhase,
        front: Front,
        predator: Option<Point>,
        fields: &FireflyFields<'_>,
    ) -> Vec<FireflyEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        if !self.generated {
            self.seed_habitat(fields);
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.sync_cooldown = self.sync_cooldown.saturating_sub(1);
        self.scatter_cooldown =
            self.scatter_cooldown.saturating_sub(1);

        // Habitat census and tonight's target display.
        let mut habitat_cells = 0_u32;
        let mut glowworms = 0_u32;
        for idx in 0..self.cells() {
            if self.habitat[idx] >= HABITAT_MIN {
                habitat_cells += 1;
            }
            if self.glowworm[idx] {
                glowworms += 1;
            }
        }
        self.habitat_cells = habitat_cells;
        // Emergence reads the warm pockets, not the
        // board mean: sun-warmed damp hollows launch
        // flies on nights whose average is winter.
        let ambient_warm = if fields.ambient_milli.is_empty() {
            15_000
        } else {
            let mut sorted = fields.ambient_milli.to_vec();
            sorted.sort_unstable();
            sorted[sorted.len() * 3 / 4]
        };
        let permille = emergence_permille(ambient_warm, front, phase);
        let potential = (habitat_cells + glowworms)
            .min(u32::try_from(FLY_CAP).unwrap_or(48));
        let target = potential * permille / 1_000;

        // Emergence: launch up to two a tick from
        // habitat cells, scanning from a rotating
        // offset so launches spread over the ground.
        if u32::try_from(self.flies.len()).unwrap_or(0) < target {
            let cells = self.cells().max(1);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "offset taken modulo cell count"
            )]
            let start = (self.ticks as usize) % cells;
            let mut launched = 0;
            for step in 0..cells {
                if launched >= 2
                    || u32::try_from(self.flies.len()).unwrap_or(0)
                        >= target
                    || self.flies.len() >= FLY_CAP
                {
                    break;
                }
                let idx = (start + step) % cells;
                if self.habitat[idx] < HABITAT_MIN {
                    continue;
                }
                let point = self.point_of(idx);
                let (_, _, depth, flame, ..) = fields.at(idx);
                if depth > 0 || flame > 0 {
                    continue;
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "phase taken modulo the period"
                )]
                let phase0 = (cell_hash(
                    self.seed,
                    point.x,
                    point.y,
                    0x9A5E ^ self.ticks,
                ) % u64::from(FLASH_PERIOD))
                    as u16;
                self.flies.push(Firefly {
                    pos: point,
                    home: point,
                    phase: phase0,
                    dark_ticks: 0,
                });
                launched += 1;
            }
        }
        // Return: when the night ends or the weather
        // grounds the display, flies drift home a few
        // at a time instead of vanishing.
        if u32::try_from(self.flies.len()).unwrap_or(0) > target
            && !glow_active(phase)
        {
            let excess = self.flies.len()
                - usize::try_from(target).unwrap_or(0);
            let retire = excess.min(4);
            self.flies.truncate(self.flies.len() - retire);
        }

        // Scatter: a sprinting head (unless concealed)
        // and the hunting owl both put the lights out
        // around them.
        let mut scattered = 0_u32;
        for fly in &mut self.flies {
            let by_head = sprinting
                && !concealed
                && manhattan(fly.pos, head) <= 2;
            let by_owl = predator
                .is_some_and(|owl| manhattan(fly.pos, owl) <= 3);
            if (by_head || by_owl) && fly.dark_ticks == 0 {
                fly.dark_ticks = if by_owl { 60 } else { 90 };
                scattered += 1;
            }
        }
        if scattered > 0 {
            self.scattered_flies =
                self.scattered_flies.saturating_add(scattered);
            if scattered >= 3 && self.scatter_cooldown == 0 {
                self.scatter_cooldown = 180;
                self.scatters = self.scatters.saturating_add(1);
                events.push(FireflyEvent::Scatter {
                    count: scattered,
                });
            }
        }

        // Synchrony coupling: a neighbour's flash
        // pulls a dark fly's oscillator forward, so
        // blinking organises into waves.
        let lit: Vec<Point> = self
            .flies
            .iter()
            .filter(|fly| fly.flashing())
            .map(|fly| fly.pos)
            .collect();
        if !lit.is_empty() {
            for fly in &mut self.flies {
                if fly.flashing() || fly.dark_ticks > 0 {
                    continue;
                }
                if lit.iter().any(|pos| manhattan(fly.pos, *pos) <= 4)
                {
                    fly.phase = (fly.phase + 2) % FLASH_PERIOD;
                }
            }
        }

        // Drift and oscillators. Flies step every
        // third tick toward damp habitat, away from
        // flame and open water; dark flies flee the
        // head. Hash jitter keeps routes organic.
        let habitat = self.habitat.clone();
        let board_width = self.width;
        let board_height = self.height;
        let seed = self.seed;
        for (i, fly) in self.flies.iter_mut().enumerate() {
            fly.phase = (fly.phase + 1) % FLASH_PERIOD;
            fly.dark_ticks = fly.dark_ticks.saturating_sub(1);
            if !(self.ticks + i as u64).is_multiple_of(3) {
                continue;
            }
            let mut best = fly.pos;
            let mut best_score = i32::MIN;
            for (dx, dy) in
                [(0_i32, 0_i32), (1, 0), (-1, 0), (0, 1), (0, -1)]
            {
                let nx = i32::from(fly.pos.x) + dx;
                let ny = i32::from(fly.pos.y) + dy;
                if nx < 1
                    || ny < 1
                    || nx + 1 >= i32::from(board_width)
                    || ny + 1 >= i32::from(board_height)
                {
                    continue;
                }
                #[expect(
                    clippy::cast_sign_loss,
                    reason = "bounds checked above"
                )]
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "bounds checked above"
                )]
                let point = Point {
                    x: nx as u16,
                    y: ny as u16,
                };
                let idx = usize::from(point.y)
                    * usize::from(board_width)
                    + usize::from(point.x);
                let (density, moisture, depth, flame, _, dew, ..) =
                    fields.at(idx);
                if flame > 0 || depth > 2 {
                    continue;
                }
                let mut score = i32::from(habitat[idx]) * 2
                    + i32::from(moisture)
                    + i32::from(dew) / 2
                    + i32::from(density) / 2
                    - i32::from(manhattan(point, fly.home)) / 2;
                if fly.dark_ticks > 0 {
                    score +=
                        i32::from(manhattan(point, head)) * 3;
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "jitter taken modulo a small range"
                )]
                {
                    score += (cell_hash(
                        seed,
                        point.x,
                        point.y,
                        0xD21F ^ self.ticks ^ i as u64,
                    ) % 5) as i32;
                }
                if score > best_score {
                    best_score = score;
                    best = point;
                }
            }
            fly.pos = best;
        }

        // Glow spill: steady glowworms and flashing
        // males light the cells around them.
        for cell in &mut self.glow {
            *cell = 0;
        }
        let spill = |glow: &mut Vec<u8>,
                         centre: Point,
                         brightness: u8,
                         width: u16,
                         height: u16| {
            for dy in -2_i32..=2 {
                for dx in -2_i32..=2 {
                    let dist = dx.unsigned_abs() + dy.unsigned_abs();
                    if dist > 2 {
                        continue;
                    }
                    let nx = i32::from(centre.x) + dx;
                    let ny = i32::from(centre.y) + dy;
                    if nx < 0
                        || ny < 0
                        || nx >= i32::from(width)
                        || ny >= i32::from(height)
                    {
                        continue;
                    }
                    let add = match dist {
                        0 => brightness,
                        1 => brightness * 2 / 3,
                        _ => brightness / 3,
                    };
                    #[expect(
                        clippy::cast_sign_loss,
                        reason = "bounds checked above"
                    )]
                    let idx = ny as usize * usize::from(width)
                        + nx as usize;
                    if let Some(cell) = glow.get_mut(idx) {
                        *cell = (*cell + add).min(GLOW_MAX);
                    }
                }
            }
        };
        if glow_active(phase) {
            for idx in 0..self.cells() {
                if self.glowworm[idx] {
                    let point = self.point_of(idx);
                    spill(
                        &mut self.glow,
                        point,
                        6,
                        self.width,
                        self.height,
                    );
                }
            }
        }
        let flashing_flies: Vec<(Point, u8)> = self
            .flies
            .iter()
            .filter(|fly| fly.flashing())
            .map(|fly| (fly.pos, fly.brightness()))
            .collect();
        for (pos, brightness) in &flashing_flies {
            spill(
                &mut self.glow,
                *pos,
                *brightness,
                self.width,
                self.height,
            );
        }

        // Tallies and threshold announcements.
        self.flying =
            u32::try_from(self.flies.len()).unwrap_or(0);
        self.flashing =
            u32::try_from(flashing_flies.len()).unwrap_or(0);
        self.synchrony_permille = if self.flying > 0 {
            self.flashing * 1_000 / self.flying
        } else {
            0
        };
        self.glow_cells = self
            .glow
            .iter()
            .filter(|&&v| v >= GLOW_STRONG_MIN)
            .count() as u32;
        self.peak_flying = self.peak_flying.max(self.flying);
        self.peak_glow_cells =
            self.peak_glow_cells.max(self.glow_cells);
        self.peak_synchrony =
            self.peak_synchrony.max(self.synchrony_permille);

        let displaying = self.flying >= 6;
        if displaying && !self.was_displaying {
            self.emergences = self.emergences.saturating_add(1);
            events.push(FireflyEvent::Emergence {
                flying: self.flying,
            });
        }
        if !displaying && self.was_displaying && !glow_active(phase)
        {
            self.lights_outs = self.lights_outs.saturating_add(1);
            events.push(FireflyEvent::LightsOut {
                flying: self.flying,
            });
        }
        self.was_displaying = displaying;

        if self.flying >= SYNC_MIN_FLYING
            && self.synchrony_permille >= SYNC_WAVE_PERMILLE
            && self.sync_cooldown == 0
        {
            self.sync_cooldown = 600;
            self.synchronies = self.synchronies.saturating_add(1);
            events.push(FireflyEvent::Synchrony {
                permille: self.synchrony_permille,
                flying: self.flying,
            });
        }

        // The head's catch: a flashing fly under the
        // head is caught (a sprinting head scattered
        // it dark first, so patience pays).
        if let Some(pos) = self
            .flies
            .iter()
            .position(|fly| fly.pos == head && fly.flashing())
        {
            self.flies.swap_remove(pos);
            self.caught = self.caught.saturating_add(1);
            self.catch_points =
                self.catch_points.saturating_add(CATCH_POINTS);
            events.push(FireflyEvent::Caught {
                points: CATCH_POINTS,
                total: self.caught,
            });
            let was_dark = self.lantern_ticks == 0;
            self.lantern_ticks = (self.lantern_ticks
                + LANTERN_TICKS_PER_CATCH)
                .min(LANTERN_MAX_TICKS);
            if was_dark {
                self.lantern_lits =
                    self.lantern_lits.saturating_add(1);
                events.push(FireflyEvent::LanternLit {
                    ticks: self.lantern_ticks,
                });
            }
            self.flying =
                u32::try_from(self.flies.len()).unwrap_or(0);
        }

        // Lantern and head glow settle last.
        if self.lantern_ticks > 0 {
            self.lantern_ticks -= 1;
            self.lantern_ticks_total =
                self.lantern_ticks_total.saturating_add(1);
        }
        self.head_glow = self.glow_at(head);
        if self.lantern_ticks > 0 {
            self.head_glow = self.head_glow.max(7);
        }
        self.head_in_glow = self.head_glow >= GLOW_STRONG_MIN;
        if self.head_in_glow {
            self.glow_ticks = self.glow_ticks.saturating_add(1);
            let fog_here = self
                .index(head)
                .and_then(|idx| fields.fog.get(idx).copied())
                .unwrap_or(0);
            if fog_here >= 4 {
                self.fog_lit_ticks =
                    self.fog_lit_ticks.saturating_add(1);
            }
        }
        events
    }

    /// One-line state of the display for HUD and
    /// narration.
    #[must_use]
    pub fn display_state(&self) -> &'static str {
        if self.lantern_ticks > 0 && self.flying < 6 {
            return "lantern lit";
        }
        if self.flying >= SYNC_MIN_FLYING
            && self.synchrony_permille >= SYNC_WAVE_PERMILLE
        {
            return "synchrony wave";
        }
        if self.flying >= 20 {
            return "full display";
        }
        if self.flying >= 6 {
            return "display rising";
        }
        if self.flying > 0 {
            return "first sparks";
        }
        if glow_active(self.phase) && self.habitat_cells > 0 {
            return "grounded";
        }
        "asleep in the grass"
    }

    /// Board glyph at a cell: flashing fly over
    /// glowworm over dark drifter over strong glow.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(fly) = self.fly_at(point)
            && fly.flashing()
        {
            return Some('✨');
        }
        if self.glowworm_at(point) && glow_active(self.phase) {
            return Some('✧');
        }
        if self.fly_at(point).is_some() {
            return Some('·');
        }
        if self.glow_at(point) >= 7 {
            return Some('☼');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell: firefly
    /// yellow-green, brighter at the flash peak.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(fly) = self.fly_at(point)
            && fly.flashing()
        {
            return Some((215, 255, 140));
        }
        if self.glowworm_at(point) && glow_active(self.phase) {
            return Some((180, 240, 150));
        }
        if self.glow_at(point) >= GLOW_STRONG_MIN {
            return Some((165, 225, 130));
        }
        None
    }

    /// Web/screenshot wash: warm living light.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let glow = self.glow_at(point);
        if glow >= 3 {
            return Some((
                (195, 250, 140),
                0.05 + f32::from(glow) * 0.04,
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "✨ {} · flying {} flashing {} sync {}% lantern {}t [*]",
            self.display_state(),
            self.flying,
            self.flashing,
            self.synchrony_permille / 10,
            self.lantern_ticks,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.caught >= 8 || self.lantern_ticks_total >= 1_500 {
            "Lantern Keeper"
        } else if self.synchronies >= 2 || self.caught >= 4 {
            "Synchrony Reader"
        } else if self.caught >= 1 || self.glow_ticks >= 300 {
            "Glow Chaser"
        } else if self.emergences >= 1 {
            "Dusk Watcher"
        } else {
            "Daylight Sleeper"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "✨ Firefly: {} emergence(s), {} synchrony wave(s) (peak {}%), {} caught +{} pts, {} lantern lighting(s) ({} ticks carried), {} scatter(s), {} lights-out(s), {} glow tick(s), {} fog-lit tick(s), peak {} flying — {}",
            self.emergences,
            self.synchronies,
            self.peak_synchrony / 10,
            self.caught,
            self.catch_points,
            self.lantern_lits,
            self.lantern_ticks_total,
            self.scatters,
            self.lights_outs,
            self.glow_ticks,
            self.fog_lit_ticks,
            self.peak_flying,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the firefly
    /// fields if they are stale.
    pub fn ensure_firefly(&mut self) {
        self.ensure_dew();
        self.firefly
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the firefly marks (`*`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_firefly_view(&mut self) -> bool {
        self.ensure_firefly();
        let view = self.firefly.toggle_view();
        self.emit_audio(AudioEvent::Firefly {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Firefly,
            if view {
                format!(
                    "Firefly view on: display {}, {} flying, {} flashing, synchrony {}%, lantern {} tick(s); catch a flashing fly to carry its light, sprinting scatters them",
                    self.firefly.display_state(),
                    self.firefly.flying,
                    self.firefly.flashing,
                    self.firefly.synchrony_permille / 10,
                    self.firefly.lantern_ticks,
                )
            } else {
                "Firefly view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Firefly: glow marks {} (* toggles; the display rises at dusk, flashes synchronise, a caught fly lights your lantern).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Firefly tick (see `firefly.rs`): emerge over
    /// the final flora, water, flame, shelter, dew,
    /// fog, and temperature, with the hunting owl as
    /// predator, then settle glow, catch, and
    /// lantern. Runs after dew, before the Chronicle.
    pub fn update_firefly(&mut self) {
        if self.state != GameState::Playing
            || !FireflyEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_firefly();
        let head = self.snake.head();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let shelter = self.wind.shelter.clone();
        let dew = self.dew.dew.clone();
        let fog = self.dew.fog.clone();
        let ambient = self.thermal.ambient.clone();
        let fields = FireflyFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            dew: &dew,
            fog: &fog,
            ambient_milli: &ambient,
        };
        let predator = self
            .aviary
            .birds
            .iter()
            .find(|bird| bird.kind == super::BirdKind::Owl)
            .map(|bird| bird.pos);
        let events = self.firefly.on_tick(
            head,
            self.is_sprinting,
            self.flora.concealed,
            self.shadow.sun().phase,
            self.season.front,
            predator,
            &fields,
        );
        // Strong glow is easy breathing; a lit lantern
        // in fog is easier still.
        if self.firefly.head_in_glow {
            self.momentum.stamina =
                (self.momentum.stamina + 0.03).min(100.0);
        }
        for event in events {
            match event {
                FireflyEvent::Emergence { flying } => {
                    self.emit_audio(AudioEvent::Firefly {
                        moment: 0,
                        detail: u8::try_from(flying.min(14))
                            .unwrap_or(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Firefly,
                        format!(
                            "Fireflies rose over the meadow: {flying} on the wing; run a flashing one to catch its light"
                        ),
                    );
                },
                FireflyEvent::Synchrony { permille, flying } => {
                    self.emit_audio(AudioEvent::Firefly {
                        moment: 0,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "✨ SYNCHRONY".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Firefly,
                        format!(
                            "The flashes synchronised: {}% of {flying} flies lit as one wave",
                            permille / 10
                        ),
                    );
                },
                FireflyEvent::Caught { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + CATCH_STAMINA)
                        .min(100.0);
                    self.emit_audio(AudioEvent::Firefly {
                        moment: 1,
                        detail: u8::try_from(total.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("✨ CAUGHT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Firefly,
                        format!(
                            "Caught a firefly, +{points} points ({total} this run); its light rides with you"
                        ),
                    );
                },
                FireflyEvent::LanternLit { ticks } => {
                    self.emit_audio(AudioEvent::Firefly {
                        moment: 1,
                        detail: 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Firefly,
                        format!(
                            "Lantern lit for {ticks} tick(s); fog and frost read easier by carried light"
                        ),
                    );
                },
                FireflyEvent::Scatter { count } => {
                    self.emit_audio(AudioEvent::Firefly {
                        moment: 2,
                        detail: u8::try_from(count.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Firefly,
                        format!(
                            "The display scattered dark: {count} flies put their lights out; approach slow and concealed"
                        ),
                    );
                },
                FireflyEvent::LightsOut { flying } => {
                    self.emit_audio(AudioEvent::Firefly {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Firefly,
                        format!(
                            "Lights out: the last {flying} fireflies went home to the grass"
                        ),
                    );
                },
            }
        }
    }
}
