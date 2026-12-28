//! Scent Engine: the board finally smells like something.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 6,000 ticks x
//! 5 seeds): the Serpent Engine gave the snake a tongue that flicks
//! on a posture-paced cycle, but the tongue sampled nothing. Prey
//! sensed predators by Manhattan radius alone — wind, walls, and
//! approach direction were irrelevant, and no prey ever ran itself
//! winded in any seed. Food gaps stretched to 230 ticks in
//! `SinglePlayer` seed 1 while the only route sense was the
//! Wayfinder's exact breadcrumb trail: the game could show the
//! *path* to dinner, but the animal could not smell it. Poison,
//! bosses, rivals, rotten forage, and the snake's own body left no
//! trace on the floor at all.
//!
//! The Scent Engine is a five-channel diffusion field over the
//! whole board — food, prey, rival, danger, and the snake's own
//! trail — simulated every tick:
//!
//! * **Emission.** Food and bonus food breathe sweetness; forage
//!   smells by stage (golden loud, rotten as danger); prey smell by
//!   species and panic; rivals and bots leave body trails; poison,
//!   bosses, lasers, mines, and the goblin reek of danger; remnant
//!   hearts smell like food; the player's own body lays a fading
//!   self-trail, strongest at the head.
//! * **Diffusion, decay, wind.** Scent spreads to neighbours,
//!   decays by weather (rain and storm wash it out, heat burns it
//!   off, fog and frost preserve it, shade slows the loss), and
//!   Gale/Storm fronts advect the whole field downwind. Walls and
//!   arena blocks stop diffusion cold, so a sealed pocket keeps
//!   its smell and a corridor funnels it.
//! * **The tongue works.** Every tick the head samples the field:
//!   strongest channel, strength, gradient direction, confidence.
//!   Tongue flicks (Serpent posture cycle) turn strong samples
//!   into a sniff cue; strong danger scent warns before the cell
//!   itself is lethal and banks a little Reflex charge.
//! * **Tracking.** Moving up-gradient builds a track; reaching
//!   the tracked food, forage, or prey after a real track pays a
//!   capped bonus into the score ledger. Crossing your own fresh
//!   trail confuses the sample and bleeds the track — loops have
//!   a cost now. The gradient can mislead around walls and wind
//!   can lie; that is the difference between a nose and the
//!   Wayfinder's map.
//! * **Prey smell you back.** Hunt prey read the player's
//!   self-scent at their cell: strong scent alerts or bolts them
//!   beyond their sight radius, and escape cells are scored
//!   against the scent pooled there. Approaching downwind of prey
//!   (your smell blown onto them) is detected early; approaching
//!   upwind is stealth.
//! * **Visible.** The dominant channel tints the floor in every
//!   renderer (terminal density glyphs, web/screenshot washes),
//!   `N` toggles the overlay, and the HUD segment reports the
//!   live sample instead of another static label.
//!
//! Pure integer/float arithmetic, no RNG: seeded runs stay seeded,
//! and the same board always smells the same in the terminal, on
//! the web, and in the playtest harness.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{ForageStage, Front, Game, GameState, RemnantKind, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Number of scent channels in the field.
pub const SCENT_CHANNELS: usize = 5;
/// Fixed-point scale of the stored field (levels x16).
pub const SCENT_SCALE: u16 = 16;
/// Sample strength at which a tongue flick becomes a sniff cue.
pub const SNIFF_MIN_STRENGTH: u8 = 35;
/// Danger-scent strength that warns and banks Reflex charge.
pub const DANGER_SCENT_WARN: u8 = 70;
/// Minimum up-gradient steps before a tracked arrival pays.
pub const TRACK_MIN_STEPS: u32 = 4;
/// Cap on the tracking bonus, in points.
pub const TRACK_BONUS_CAP: u32 = 36;
/// Ticks between danger-scent warnings.
pub const DANGER_WARN_COOLDOWN: u32 = 90;
/// Ticks between sniff cues.
pub const SNIFF_COOLDOWN: u32 = 45;
/// Reflex charge banked by a danger-scent warning.
pub const DANGER_SCENT_REFLEX_FILL: f32 = 6.0;
/// Own-scent strength at a prey cell that alerts it beyond sight.
pub const PREY_SCENT_ALERT: u8 = 40;
/// Own-scent strength at a prey cell that bolts it outright.
pub const PREY_SCENT_BOLT: u8 = 85;

/// One smell the board can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScentChannel {
    /// Food, bonus food, ripe/golden forage, remnant hearts.
    Food,
    /// Living prey, by species and panic.
    Prey,
    /// Rivals, bots, player two, the goblin's trail.
    Rival,
    /// Poison, rotten forage, bosses, lasers, mines.
    Danger,
    /// The player's own body trail.
    Own,
}

impl ScentChannel {
    pub const ALL: [Self; SCENT_CHANNELS] = [
        Self::Food,
        Self::Prey,
        Self::Rival,
        Self::Danger,
        Self::Own,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Food => 0,
            Self::Prey => 1,
            Self::Rival => 2,
            Self::Danger => 3,
            Self::Own => 4,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Prey => "prey",
            Self::Rival => "rival",
            Self::Danger => "danger",
            Self::Own => "own trail",
        }
    }

    /// Stable level for audio events.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Food => 0,
            Self::Prey => 1,
            Self::Rival => 2,
            Self::Danger => 3,
            Self::Own => 4,
        }
    }

    /// Floor tint (r, g, b) for renderers; shape/intensity carry
    /// the meaning too, so color is never the only signal.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Food => (255, 190, 80),
            Self::Prey => (255, 235, 130),
            Self::Rival => (230, 110, 255),
            Self::Danger => (255, 80, 70),
            Self::Own => (110, 230, 170),
        }
    }

    /// How much a unit of this channel matters when the tongue
    /// picks the strongest sample: danger outranks dinner.
    const fn salience(self) -> f32 {
        match self {
            Self::Food => 1.0,
            Self::Prey => 1.15,
            Self::Rival => 0.9,
            Self::Danger => 1.45,
            Self::Own => 0.0,
        }
    }
}

/// What the tongue reads at the head this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScentSample {
    pub channel: ScentChannel,
    /// Strongest local strength (head or best neighbour), 0..=255.
    pub strength: u8,
    /// Gradient heading: the neighbour the smell strengthens
    /// toward, when it clearly does.
    pub direction: Option<Direction>,
    /// Neighbour-minus-head strength along the gradient.
    pub gradient: i16,
    /// Own-trail strength at the head: loop confusion gauge.
    pub own_strength: u8,
}

impl Default for ScentSample {
    fn default() -> Self {
        Self {
            channel: ScentChannel::Food,
            strength: 0,
            direction: None,
            gradient: 0,
            own_strength: 0,
        }
    }
}

impl ScentSample {
    /// 0..=100: how sure the nose is, from strength and gradient.
    #[must_use]
    pub fn confidence(&self) -> u32 {
        let base = u32::from(self.strength) * 100 / 255;
        let slope = u32::try_from(self.gradient.max(0)).unwrap_or(0).min(40);
        (base + slope).min(100)
    }
}

/// One emitter the game layer hands the field each tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScentSource {
    pub point: Point,
    pub channel: ScentChannel,
    pub amount: u8,
}

/// Things one scent tick can raise for audio/narration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScentEvent {
    /// A tongue flick read a strong sample.
    Sniffed { sample: ScentSample },
    /// Danger scent crossed the warning line.
    DangerNear { strength: u8 },
}

/// A tracked arrival paid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScentTrackBonus {
    pub channel: ScentChannel,
    pub points: u32,
    pub steps: u32,
}

/// The whole scent state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ScentEngine {
    /// Overlay visible (`N` toggles). Survives reset.
    pub view: bool,
    pub width: u16,
    pub height: u16,
    /// Flattened field: `width * height * SCENT_CHANNELS` levels,
    /// row-major by cell, channel-minor, fixed-point x16 so the
    /// faint tail of a plume survives per-tick rounding. Saved
    /// and rewound with the run — smell is gameplay state, not
    /// decoration.
    pub cells: Vec<u16>,
    /// Latest tongue sample at the head.
    pub sample: ScentSample,
    /// Channel currently being tracked up-gradient, if any.
    pub track_channel: Option<ScentChannel>,
    /// Consecutive up-gradient steps on the current track.
    pub track_steps: u32,
    pub best_track: u32,
    /// Wind heading of the last tick, when a front blew.
    pub last_wind: Option<Direction>,
    /// Cells whose dominant scent is at least faint, last tick.
    pub scented_cells: u32,
    /// Strongest single cell/channel level, last tick.
    pub peak_strength: u8,
    // Run ledger.
    pub ticks: u64,
    pub sniffs: u32,
    pub strong_samples: u32,
    pub followed_steps: u32,
    pub against_steps: u32,
    pub confused_steps: u32,
    pub bonuses: u32,
    pub bonus_points: u32,
    pub danger_warnings: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_sample: ScentSample,
    sniff_cooldown: u32,
    danger_cooldown: u32,
}

impl Default for ScentEngine {
    fn default() -> Self {
        Self {
            view: true,
            width: 0,
            height: 0,
            cells: Vec::new(),
            sample: ScentSample::default(),
            track_channel: None,
            track_steps: 0,
            best_track: 0,
            last_wind: None,
            scented_cells: 0,
            peak_strength: 0,
            ticks: 0,
            sniffs: 0,
            strong_samples: 0,
            followed_steps: 0,
            against_steps: 0,
            confused_steps: 0,
            bonuses: 0,
            bonus_points: 0,
            danger_warnings: 0,
            toggles: 0,
            prev_head: None,
            prev_sample: ScentSample::default(),
            sniff_cooldown: 0,
            danger_cooldown: 0,
        }
    }
}

const NEIGHBOURS: [(i32, i32, Direction); 4] = [
    (0, -1, Direction::Up),
    (1, 0, Direction::Right),
    (0, 1, Direction::Down),
    (-1, 0, Direction::Left),
];

impl ScentEngine {
    /// Modes where the floor is a shared arena (same set as the
    /// Hunt prey and Territory ink).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: field cleared, overlay preference kept.
    pub fn reset(&mut self) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    fn ensure_size(&mut self, width: u16, height: u16) {
        if self.width == width
            && self.height == height
            && self.cells.len()
                == usize::from(width) * usize::from(height) * SCENT_CHANNELS
        {
            return;
        }
        self.width = width;
        self.height = height;
        self.cells = vec![
            0;
            usize::from(width) * usize::from(height) * SCENT_CHANNELS
        ];
        self.prev_head = None;
        self.track_channel = None;
        self.track_steps = 0;
    }

    fn index(&self, x: u16, y: u16, channel: ScentChannel) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(
            (usize::from(y) * usize::from(self.width) + usize::from(x))
                * SCENT_CHANNELS
                + channel.index(),
        )
    }

    /// Level of one channel at one cell, 0..=255 (0 off-board).
    #[must_use]
    pub fn level_at(&self, point: Point, channel: ScentChannel) -> u8 {
        let scaled = self
            .index(point.x, point.y, channel)
            .and_then(|idx| self.cells.get(idx).copied())
            .unwrap_or(0);
        u8::try_from((scaled / SCENT_SCALE).min(255)).unwrap_or(255)
    }

    /// Dominant channel at a cell and its level. Ties break toward
    /// the channel a player most needs to notice.
    #[must_use]
    pub fn dominant_at(&self, point: Point) -> (ScentChannel, u8) {
        let mut best = (ScentChannel::Own, 0u8);
        let mut best_score = -1.0f32;
        for channel in ScentChannel::ALL {
            let level = self.level_at(point, channel);
            let score = f32::from(level)
                * match channel {
                    ScentChannel::Danger => 1.3,
                    ScentChannel::Prey => 1.15,
                    ScentChannel::Food => 1.05,
                    ScentChannel::Rival => 1.0,
                    ScentChannel::Own => 0.75,
                };
            if score > best_score {
                best_score = score;
                best = (channel, level);
            }
        }
        best
    }

    /// Terminal density glyph for a scent level; `None` when the
    /// air is effectively clean.
    #[must_use]
    pub const fn glyph(level: u8) -> Option<char> {
        match level {
            0..=7 => None,
            8..=24 => Some('·'),
            25..=55 => Some('∿'),
            56..=110 => Some('≋'),
            _ => Some('≣'),
        }
    }

    /// Directly lay scent at a cell (staging, tests, emitters).
    pub fn emit(&mut self, point: Point, channel: ScentChannel, amount: u8) {
        if let Some(idx) = self.index(point.x, point.y, channel)
            && let Some(cell) = self.cells.get_mut(idx)
        {
            *cell = cell
                .saturating_add(u16::from(amount) * SCENT_SCALE)
                .min(255 * SCENT_SCALE);
        }
    }

    /// Wash one channel out of a cell: swimming through water
    /// (see `water.rs`) halves the trail laid there, so a
    /// river crossing is how a snake loses a nose.
    pub fn wash(&mut self, point: Point, channel: ScentChannel) {
        if let Some(idx) = self.index(point.x, point.y, channel)
            && let Some(cell) = self.cells.get_mut(idx)
        {
            *cell /= 2;
        }
    }

    /// One field tick: diffuse, decay, advect downwind, emit,
    /// sample the head, and score the movement against last
    /// tick's gradient. `decay_permille` is the weather/shade
    /// retention (1000 = scent never fades); `wind` is the front
    /// heading and strength 0..=3 when air is moving.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: board, walls, emitters, head, weather, tongue"
    )]
    pub fn tick(
        &mut self,
        width: u16,
        height: u16,
        blocked: &HashSet<Point>,
        sources: &[ScentSource],
        head: Point,
        wind: Option<(Direction, u8)>,
        decay_permille: u16,
        tongue_out: bool,
    ) -> Vec<ScentEvent> {
        self.tick_inner(
            width,
            height,
            blocked,
            sources,
            head,
            wind,
            None,
            decay_permille,
            tongue_out,
        )
    }

    /// Field tick with the Wind Engine's local vectors
    /// (see `wind.rs`): every cell advects along its own
    /// air instead of one uniform gust, in every front.
    /// `vx`/`vy` are row-major components -9..=9 matching
    /// the board; a length mismatch falls back to `wind`.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick: board, walls, emitters, head, air, tongue"
    )]
    pub fn tick_with_wind_field(
        &mut self,
        width: u16,
        height: u16,
        blocked: &HashSet<Point>,
        sources: &[ScentSource],
        head: Point,
        wind_field: (&[i8], &[i8]),
        decay_permille: u16,
        tongue_out: bool,
    ) -> Vec<ScentEvent> {
        self.tick_inner(
            width,
            height,
            blocked,
            sources,
            head,
            None,
            Some(wind_field),
            decay_permille,
            tongue_out,
        )
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "shared body of tick / tick_with_wind_field"
    )]
    fn tick_inner(
        &mut self,
        width: u16,
        height: u16,
        blocked: &HashSet<Point>,
        sources: &[ScentSource],
        head: Point,
        wind: Option<(Direction, u8)>,
        wind_field: Option<(&[i8], &[i8])>,
        decay_permille: u16,
        tongue_out: bool,
    ) -> Vec<ScentEvent> {
        let mut events = Vec::new();
        if width < 3 || height < 3 {
            return events;
        }
        self.ensure_size(width, height);
        self.ticks = self.ticks.saturating_add(1);
        self.last_wind = wind.map(|(direction, _)| direction);
        if self.sniff_cooldown > 0 {
            self.sniff_cooldown -= 1;
        }
        if self.danger_cooldown > 0 {
            self.danger_cooldown -= 1;
        }

        self.diffuse(blocked, decay_permille);
        if let Some((vx, vy)) = wind_field
            && vx.len() == usize::from(width) * usize::from(height)
            && vy.len() == vx.len()
        {
            self.advect_field(blocked, vx, vy);
        } else if let Some((direction, strength)) = wind
            && strength > 0
        {
            self.advect(blocked, direction, strength);
        }
        for source in sources {
            if !blocked.contains(&source.point) {
                self.emit(source.point, source.channel, source.amount);
            }
        }

        // Coverage evidence for HUD/playtest.
        let mut scented = 0u32;
        let mut peak = 0u8;
        for y in 0..self.height {
            for x in 0..self.width {
                let (_, level) = self.dominant_at(Point { x, y });
                if level >= 8 {
                    scented = scented.saturating_add(1);
                }
                peak = peak.max(level);
            }
        }
        self.scented_cells = scented;
        self.peak_strength = peak;

        // Score the step just taken against last tick's gradient
        // before sampling the new head cell.
        self.score_movement(head);
        self.sample = self.sample_at(head);
        if self.sample.strength >= SNIFF_MIN_STRENGTH {
            self.strong_samples = self.strong_samples.saturating_add(1);
        }
        if tongue_out
            && self.sample.strength >= SNIFF_MIN_STRENGTH
            && self.sniff_cooldown == 0
        {
            self.sniff_cooldown = SNIFF_COOLDOWN;
            self.sniffs = self.sniffs.saturating_add(1);
            events.push(ScentEvent::Sniffed {
                sample: self.sample,
            });
        }
        if self.sample.channel == ScentChannel::Danger
            && self.sample.strength >= DANGER_SCENT_WARN
            && self.danger_cooldown == 0
        {
            self.danger_cooldown = DANGER_WARN_COOLDOWN;
            self.danger_warnings = self.danger_warnings.saturating_add(1);
            events.push(ScentEvent::DangerNear {
                strength: self.sample.strength,
            });
        }
        self.prev_sample = self.sample;
        self.prev_head = Some(head);
        events
    }

    /// Diffusion + decay. A cell keeps most of its scent, shares
    /// the rest with free neighbours, and weather takes its cut.
    /// Blocked cells neither hold nor pass scent.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "neighbour coordinates are bounds-checked; levels clamp"
    )]
    fn diffuse(&mut self, blocked: &HashSet<Point>, decay_permille: u16) {
        let decay = f32::from(decay_permille.min(1000)) / 1000.0;
        let old = self.cells.clone();
        let at = |cells: &[u16], x: i32, y: i32, channel: usize| -> f32 {
            if x < 0 || y < 0 || x >= i32::from(self.width) || y >= i32::from(self.height)
            {
                return 0.0;
            }
            let point = Point {
                x: x as u16,
                y: y as u16,
            };
            if blocked.contains(&point) {
                return 0.0;
            }
            let idx = (y as usize * usize::from(self.width) + x as usize)
                * SCENT_CHANNELS
                + channel;
            cells.get(idx).map_or(0.0, |level| f32::from(*level))
        };
        for y in 0..i32::from(self.height) {
            for x in 0..i32::from(self.width) {
                let point = Point {
                    x: x as u16,
                    y: y as u16,
                };
                let base =
                    (y as usize * usize::from(self.width) + x as usize) * SCENT_CHANNELS;
                if blocked.contains(&point) {
                    for channel in 0..SCENT_CHANNELS {
                        self.cells[base + channel] = 0;
                    }
                    continue;
                }
                for channel in 0..SCENT_CHANNELS {
                    let here = at(&old, x, y, channel);
                    let neighbours = at(&old, x, y - 1, channel)
                        + at(&old, x + 1, y, channel)
                        + at(&old, x, y + 1, channel)
                        + at(&old, x - 1, y, channel);
                    let mixed = 0.22f32.mul_add(here, 0.195 * neighbours);
                    let level = (mixed * decay)
                        .round()
                        .clamp(0.0, f32::from(255 * SCENT_SCALE));
                    self.cells[base + channel] = level as u16;
                }
            }
        }
    }

    /// Wind advection: a share of each cell's scent is replaced
    /// by what blew in from upwind, stretching every plume
    /// downwind of its source.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "upwind coordinates are bounds-checked; levels clamp"
    )]
    fn advect(&mut self, blocked: &HashSet<Point>, wind: Direction, strength: u8) {
        let (dx, dy) = match wind {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let share = 0.07 * f32::from(strength.min(3));
        let old = self.cells.clone();
        for y in 0..i32::from(self.height) {
            for x in 0..i32::from(self.width) {
                let point = Point {
                    x: x as u16,
                    y: y as u16,
                };
                if blocked.contains(&point) {
                    continue;
                }
                let up_x = x - dx;
                let up_y = y - dy;
                let base =
                    (y as usize * usize::from(self.width) + x as usize) * SCENT_CHANNELS;
                for channel in 0..SCENT_CHANNELS {
                    let here = f32::from(old[base + channel]);
                    let inflow = if up_x < 0
                        || up_y < 0
                        || up_x >= i32::from(self.width)
                        || up_y >= i32::from(self.height)
                        || blocked.contains(&Point {
                            x: up_x as u16,
                            y: up_y as u16,
                        }) {
                        0.0
                    } else {
                        let idx = (up_y as usize * usize::from(self.width)
                            + up_x as usize)
                            * SCENT_CHANNELS
                            + channel;
                        f32::from(old[idx])
                    };
                    let level = share.mul_add(inflow - here, here);
                    self.cells[base + channel] = level
                        .round()
                        .clamp(0.0, f32::from(255 * SCENT_SCALE))
                        as u16;
                }
            }
        }
    }

    /// Wind-field advection (see `wind.rs`): each cell
    /// takes inflow from its upwind neighbours weighted by
    /// the local vector components, so plumes stretch
    /// downwind, pool in shelter, and thin over ridges.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "neighbour coordinates are bounds-checked; levels clamp"
    )]
    fn advect_field(
        &mut self,
        blocked: &HashSet<Point>,
        vx: &[i8],
        vy: &[i8],
    ) {
        let old = self.cells.clone();
        let w = usize::from(self.width);
        let inflow_at = |x: i32, y: i32, channel: usize| -> f32 {
            if x < 0 || y < 0 || x >= i32::from(self.width)
                || y >= i32::from(self.height)
            {
                return 0.0;
            }
            let point = Point { x: x as u16, y: y as u16 };
            if blocked.contains(&point) {
                return 0.0;
            }
            let idx = (y as usize * w + x as usize)
                * SCENT_CHANNELS
                + channel;
            old.get(idx).map_or(0.0, |level| f32::from(*level))
        };
        for y in 0..i32::from(self.height) {
            for x in 0..i32::from(self.width) {
                let point = Point { x: x as u16, y: y as u16 };
                if blocked.contains(&point) {
                    continue;
                }
                let cell = y as usize * w + x as usize;
                let wind_x = f32::from(vx.get(cell).copied().unwrap_or(0));
                let wind_y = f32::from(vy.get(cell).copied().unwrap_or(0));
                let speed = wind_x.hypot(wind_y);
                if speed < 0.5 {
                    continue;
                }
                // Share replaced by upwind air this tick,
                // capped like the uniform gust at full tear.
                let share = (0.028 * speed).min(0.25);
                let base = cell * SCENT_CHANNELS;
                for channel in 0..SCENT_CHANNELS {
                    let here = f32::from(old[base + channel]);
                    let mut inflow = 0.0f32;
                    let mut weight = 0.0f32;
                    if wind_x.abs() >= 1.0 {
                        let up_x = x - wind_x.signum() as i32;
                        inflow = wind_x.abs().mul_add(
                            inflow_at(up_x, y, channel),
                            inflow,
                        );
                        weight += wind_x.abs();
                    }
                    if wind_y.abs() >= 1.0 {
                        let up_y = y - wind_y.signum() as i32;
                        inflow = wind_y.abs().mul_add(
                            inflow_at(x, up_y, channel),
                            inflow,
                        );
                        weight += wind_y.abs();
                    }
                    if weight <= 0.0 {
                        continue;
                    }
                    let level =
                        share.mul_add(inflow / weight - here, here);
                    self.cells[base + channel] = level
                        .round()
                        .clamp(0.0, f32::from(255 * SCENT_SCALE))
                        as u16;
                }
            }
        }
    }

    /// Read the field at the head: strongest salient channel,
    /// its local strength, and the gradient heading.
    #[must_use]
    pub fn sample_at(&self, head: Point) -> ScentSample {
        let own_strength = self.level_at(head, ScentChannel::Own);
        let mut best = ScentSample {
            own_strength,
            ..ScentSample::default()
        };
        let mut best_score = 0.0f32;
        for channel in ScentChannel::ALL {
            if channel == ScentChannel::Own {
                continue;
            }
            let here = self.level_at(head, channel);
            let mut strongest = here;
            let mut direction = None;
            for (dx, dy, heading) in NEIGHBOURS {
                let nx = i32::from(head.x) + dx;
                let ny = i32::from(head.y) + dy;
                if nx < 0
                    || ny < 0
                    || nx >= i32::from(self.width)
                    || ny >= i32::from(self.height)
                {
                    continue;
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "neighbour coordinates are bounds-checked above"
                )]
                let neighbour = Point {
                    x: nx as u16,
                    y: ny as u16,
                };
                let level = self.level_at(neighbour, channel);
                if level > strongest {
                    strongest = level;
                    direction = Some(heading);
                }
            }
            let gradient = i16::from(strongest) - i16::from(here);
            let direction = if gradient >= 3 { direction } else { None };
            let score = f32::from(gradient.max(0)).mul_add(
                0.6,
                f32::from(strongest) * channel.salience(),
            );
            if score > best_score {
                best_score = score;
                best = ScentSample {
                    channel,
                    strength: strongest,
                    direction,
                    gradient,
                    own_strength,
                };
            }
        }
        best
    }

    /// Score the step into `head` against the previous sample:
    /// up-gradient builds the track, against bleeds it, and a
    /// head swimming in its own fresh trail is confused.
    fn score_movement(&mut self, head: Point) {
        let Some(prev) = self.prev_head else {
            return;
        };
        if prev == head {
            return;
        }
        let dx = i32::from(head.x) - i32::from(prev.x);
        let dy = i32::from(head.y) - i32::from(prev.y);
        let moved = match (dx, dy) {
            (0, -1) => Some(Direction::Up),
            (0, 1) => Some(Direction::Down),
            (-1, 0) => Some(Direction::Left),
            (1, 0) => Some(Direction::Right),
            // Teleport / wrap / respawn: no track judgement.
            _ => None,
        };
        let Some(moved) = moved else {
            self.track_channel = None;
            self.track_steps = 0;
            return;
        };
        let sample = self.prev_sample;
        if sample.strength < 4 {
            // Clean air: the track cools slowly, never resets.
            self.track_steps = self.track_steps.saturating_sub(1);
            if self.track_steps == 0 {
                self.track_channel = None;
            }
            return;
        }
        if sample.own_strength >= 130
            && sample.channel != ScentChannel::Danger
        {
            // Crossing your own fresh trail: the nose reads
            // itself and the track bleeds.
            self.confused_steps = self.confused_steps.saturating_add(1);
            self.track_steps = self.track_steps.saturating_sub(2);
            if self.track_steps == 0 {
                self.track_channel = None;
            }
            return;
        }
        match sample.direction {
            Some(heading) if heading == moved => {
                if self.track_channel == Some(sample.channel) {
                    self.track_steps = self.track_steps.saturating_add(1);
                } else if self.track_steps >= 3 && sample.strength < 90 {
                    // A faint cross-smell does not erase a real
                    // track; it only cools it by a step.
                    self.track_steps = self.track_steps.saturating_sub(1);
                } else {
                    self.track_channel = Some(sample.channel);
                    self.track_steps = 1;
                }
                self.followed_steps = self.followed_steps.saturating_add(1);
                self.best_track = self.best_track.max(self.track_steps);
            },
            Some(heading) if heading.is_opposite(moved) => {
                self.against_steps = self.against_steps.saturating_add(1);
                self.track_steps = self.track_steps.saturating_sub(2);
                if self.track_steps == 0 {
                    self.track_channel = None;
                }
            },
            _ => {
                self.track_steps = self.track_steps.saturating_sub(1);
                if self.track_steps == 0 {
                    self.track_channel = None;
                }
            },
        }
    }

    /// The tracked thing was reached: pay by track length when
    /// the track was real and on this channel, then clear it.
    pub fn note_arrival(
        &mut self,
        channel: ScentChannel,
    ) -> Option<ScentTrackBonus> {
        if self.track_channel != Some(channel)
            || self.track_steps < TRACK_MIN_STEPS
        {
            return None;
        }
        let steps = self.track_steps;
        let base = 4 + steps.saturating_mul(2);
        let points = match channel {
            ScentChannel::Prey => base + base / 2,
            _ => base,
        }
        .min(TRACK_BONUS_CAP);
        self.bonuses = self.bonuses.saturating_add(1);
        self.bonus_points = self.bonus_points.saturating_add(points);
        self.track_channel = None;
        self.track_steps = 0;
        Some(ScentTrackBonus {
            channel,
            points,
            steps,
        })
    }

    /// Share of the board carrying at least faint scent.
    #[must_use]
    pub fn coverage_percent(&self) -> u32 {
        let cells = u32::from(self.width) * u32::from(self.height);
        (self.scented_cells * 100).checked_div(cells).unwrap_or(0)
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match self.bonus_points {
            0 => "Noseblind",
            1..=40 => "Sniffer",
            41..=120 => "Tracker",
            121..=300 => "Bloodhound",
            _ => "The Wind Reports To You",
        }
    }

    /// HUD fragment: the live sample, not a static label.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.view {
            return "👃 scent off [N]".to_string();
        }
        let sample = self.sample;
        if sample.strength < 10 {
            return self.last_wind.map_or_else(
                || "👃 faint air [N]".to_string(),
                |wind| {
                    format!(
                        "👃 faint air · wind {} [N]",
                        direction_arrow(wind)
                    )
                },
            );
        }
        let arrow = sample.direction.map_or("◎", direction_arrow);
        let track = if self.track_steps > 0 {
            format!(" · track {}", self.track_steps)
        } else {
            String::new()
        };
        format!(
            "👃 {} {} {}{} [N]",
            sample.channel.name(),
            arrow,
            sample.strength,
            track
        )
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "👃 Scent: {} sniff(s), {} strong sample(s), {} step(s) up-gradient ({} against, {} confused by own trail), best track {} steps, {} tracked arrival(s) +{} pts, {} danger warning(s) — {}",
            self.sniffs,
            self.strong_samples,
            self.followed_steps,
            self.against_steps,
            self.confused_steps,
            self.best_track,
            self.bonuses,
            self.bonus_points,
            self.danger_warnings,
            self.rank(),
        )]
    }
}

/// Compass arrow for a heading, HUD/summary shared.
#[must_use]
pub const fn direction_arrow(direction: Direction) -> &'static str {
    match direction {
        Direction::Up => "↑",
        Direction::Down => "↓",
        Direction::Left => "←",
        Direction::Right => "→",
    }
}

impl Game {
    /// Toggle the scent overlay (`N`), with audio + narration +
    /// chat confirmation like every other view verb.
    pub fn toggle_scent_view(&mut self) -> bool {
        let view = self.scent.toggle_view();
        self.emit_audio(AudioEvent::Scent {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Scent,
            if view {
                format!(
                    "Scent view on: {}% of the board carries a smell; follow the gradient with your tongue",
                    self.scent.coverage_percent()
                )
            } else {
                "Scent view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Scent: overlay {} (N toggles; food, prey, rivals, danger, and your own trail all smell).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Every emitter on the board this tick, by channel.
    #[expect(
        clippy::too_many_lines,
        reason = "one emitter block per actor kind, kept together"
    )]
    fn scent_sources(&self) -> Vec<ScentSource> {
        let mut sources = Vec::new();
        let mut push = |point: Point, channel: ScentChannel, amount: u8| {
            sources.push(ScentSource {
                point,
                channel,
                amount,
            });
        };
        push(self.food, ScentChannel::Food, 185);
        if let Some((point, _)) = self.bonus_food {
            push(point, ScentChannel::Food, 230);
        }
        if let Some((point, _)) = self.poison_food {
            push(point, ScentChannel::Danger, 220);
        }
        for patch in &self.forage.patches {
            match patch.stage() {
                ForageStage::Sprout => {
                    push(patch.point, ScentChannel::Food, 45);
                },
                ForageStage::Ripe => {
                    push(patch.point, ScentChannel::Food, 120);
                },
                ForageStage::Golden => {
                    push(patch.point, ScentChannel::Food, 215);
                },
                ForageStage::Rotten => {
                    push(patch.point, ScentChannel::Danger, 170);
                },
            }
        }
        for prey in &self.hunt.prey {
            let panic = if prey.mood() == super::PreyMood::Fleeing {
                35
            } else {
                0
            };
            let amount = match prey.species {
                super::PreySpecies::Mouse => 130,
                super::PreySpecies::Hare => 165,
                super::PreySpecies::Fawn => 205,
            } + panic;
            push(prey.point, ScentChannel::Prey, amount);
        }
        for rival in self.rivals.rivals.iter().filter(|rival| rival.alive) {
            for (index, point) in rival.body.iter().enumerate() {
                push(
                    *point,
                    ScentChannel::Rival,
                    if index == 0 { 150 } else { 34 },
                );
            }
        }
        for bot in &self.bots {
            for (index, point) in bot.body.iter().enumerate() {
                push(
                    *point,
                    ScentChannel::Rival,
                    if index == 0 { 120 } else { 26 },
                );
            }
        }
        if let Some(player2) = &self.player2 {
            for (index, point) in player2.body.iter().enumerate() {
                push(
                    *point,
                    ScentChannel::Rival,
                    if index == 0 { 130 } else { 30 },
                );
            }
        }
        if let Some(goblin) = &self.goblin {
            push(goblin.position, ScentChannel::Rival, 140);
        }
        for boss in &self.bosses {
            push(boss.position, ScentChannel::Danger, 240);
        }
        for laser in &self.lasers {
            push(laser.position, ScentChannel::Danger, 90);
        }
        for mine in &self.mines {
            push(*mine, ScentChannel::Danger, 55);
        }
        for shard in &self.remnant.shards {
            let amount = match shard.kind {
                RemnantKind::Heart => 150,
                RemnantKind::Soul => 95,
                RemnantKind::Echo => 60,
            };
            push(shard.point, ScentChannel::Food, amount);
        }
        // The player's own trail: head loudest, fading down the
        // body, husk still smelling of snake.
        for (index, point) in self.snake.body.iter().enumerate() {
            // The head itself barely smells: confusion must
            // mean crossing the trail the body already laid,
            // not standing in your own emission.
            let amount = match index {
                0 => 24,
                1..=4 => 34,
                5..=12 => 30,
                _ => 16,
            };
            push(*point, ScentChannel::Own, amount);
        }
        for point in &self.coilcraft.husk {
            push(*point, ScentChannel::Own, 34);
        }
        sources
    }

    /// Weather retention for the field: rain washes, heat burns,
    /// fog and frost preserve, shade slows the loss.
    fn scent_decay_permille(&self) -> u16 {
        let mut decay: i32 = match self.season.front {
            Front::Clear => 990,
            Front::Bloom => 992,
            Front::Rain => 950,
            Front::Storm => 935,
            Front::Heatwave => 965,
            Front::Gale => 978,
            Front::Fog => 996,
            Front::LeafFall => 993,
            Front::Snowfall | Front::Frost => 997,
        };
        decay -= i32::from(self.season.intensity.saturating_sub(1)) * 4;
        if self.shadow.coverage_percent() >= 35 {
            decay += 4;
        }
        u16::try_from(decay.clamp(900, 998)).unwrap_or(990)
    }

    /// Scent tick (see `scent.rs`): run the field, sample the
    /// tongue, warn on danger, and pay tracked arrivals. Runs
    /// after Serpent so the flick that samples is this tick's.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: field, events, tracked arrival"
    )]
    pub fn update_scent(
        &mut self,
        food_before: u32,
        hunt_before: u32,
        forage_before: u32,
    ) {
        if self.state != GameState::Playing
            || !ScentEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        let mut blocked: HashSet<Point> = self.arena.walls.clone();
        blocked.extend(self.obstacles.iter().copied());
        let sources = self.scent_sources();
        let decay = self.scent_decay_permille();
        let head = self.snake.head();
        // The Wind Engine's local field advects plumes in
        // every front (see wind.rs); the uniform Gale/Storm
        // gust remains only as a fallback before the field
        // is shaped.
        let events = if self.wind.is_generated()
            && self.wind.width == self.width
            && self.wind.height == self.height
        {
            let vx = self.wind.vx.clone();
            let vy = self.wind.vy.clone();
            self.scent.tick_with_wind_field(
                self.width,
                self.height,
                &blocked,
                &sources,
                head,
                (&vx, &vy),
                decay,
                self.serpent.tongue_out(),
            )
        } else {
            let wind = match self.season.front {
                Front::Gale | Front::Storm => Some((
                    self.season.wind_direction(),
                    self.season.intensity,
                )),
                _ => None,
            };
            self.scent.tick(
                self.width,
                self.height,
                &blocked,
                &sources,
                head,
                wind,
                decay,
                self.serpent.tongue_out(),
            )
        };
        for event in events {
            match event {
                ScentEvent::Sniffed { sample } => {
                    self.emit_audio(AudioEvent::Scent {
                        moment: sample.channel.level(),
                        detail: sample.strength / 16,
                    });
                    if sample.strength >= 90 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Scent,
                            format!(
                                "Strong {} scent {} ({}): the tongue is sure",
                                sample.channel.name(),
                                sample.direction.map_or("here", direction_arrow),
                                sample.strength,
                            ),
                        );
                    }
                },
                ScentEvent::DangerNear { strength } => {
                    self.emit_audio(AudioEvent::Scent {
                        moment: 4,
                        detail: strength / 16,
                    });
                    let reflex_full =
                        self.reflex.fill(DANGER_SCENT_REFLEX_FILL);
                    self.reflex_note_fill(reflex_full);
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "👃 DANGER SCENT".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Scent,
                        format!(
                            "Danger scent {strength}: poison, rot, or something with teeth is close"
                        ),
                    );
                },
            }
        }

        // Tracked arrivals: the thing the nose followed was
        // reached this tick.
        let arrival = if self.hunt.caught > hunt_before {
            Some(ScentChannel::Prey)
        } else if self.food_eaten_session > food_before
            || self.forage_eaten_total() > forage_before
        {
            Some(ScentChannel::Food)
        } else {
            None
        };
        if let Some(channel) = arrival
            && let Some(bonus) = self.scent.note_arrival(channel)
        {
            self.score = self.score.saturating_add(bonus.points);
            self.director.award(ScoreSource::Pickup, bonus.points);
            self.emit_audio(AudioEvent::Scent {
                moment: 5,
                detail: u8::try_from((bonus.points / 4).min(9)).unwrap_or(9),
            });
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y.saturating_sub(1)),
                format!(
                    "👃 TRACKED {} +{}",
                    bonus.channel.name().to_uppercase(),
                    bonus.points
                ),
                crate::color::Color::Green,
            );
            if bonus.points >= 20 {
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Scent,
                    format!(
                        "Tracked {} by scent for {} steps: +{} points",
                        bonus.channel.name(),
                        bonus.steps,
                        bonus.points,
                    ),
                );
            }
        }
    }

    /// Total forage patches eaten this run, for arrival checks.
    #[must_use]
    pub const fn forage_eaten_total(&self) -> u32 {
        self.forage.eaten_sprout
            + self.forage.eaten_ripe
            + self.forage.eaten_golden
            + self.forage.eaten_rotten
    }
}
