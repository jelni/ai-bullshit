//! Echo Engine: the board finally hears you coming.
//!
//! Playtest evidence (2026-12-28, headless autopilot, 6,000
//! ticks x 3 seeds): prey flee by pure Manhattan distance —
//! sprinting half the run (47-54% sprint share) through
//! brush, rivers, and gales alerted nothing beyond the sight
//! radius, flora rustles fired 0 times, and 46-47 of ~50
//! spawned prey were caught with 0 winded catches. The snake
//! had a smell (Scent), a shadow, a temperature — but no
//! sound. Stealth was one flora concealment bonus; noise was
//! not a verb.
//!
//! The Echo Engine gives the snake a noise profile and the
//! board ears:
//!
//! * **Emission.** Every tick the head radiates noise:
//!   cruising is soft, sprinting is loud, stillness is nearly
//!   silent. Brush rustles (flora density at the head),
//!   rivers splash (water depth, ice cracks when frozen),
//!   steep scrambles scrape (terrain slope), eating crunches,
//!   and a long body drags more of itself through the world.
//! * **Masking.** The world makes its own noise and it covers
//!   yours: rain, storm, and gale fronts raise the floor,
//!   local wind adds its voice, and a listener standing in
//!   brush or beside deep water hears less of you. Approach
//!   under a storm is a real tactic now.
//! * **Propagation.** Heard level falls with distance, is
//!   muffled by the listener's cover, and is carried by the
//!   Wind Engine's local vector: downwind prey hear you
//!   early, upwind prey hear you late. Same seed, same
//!   acoustics in terminal, web, screenshots, and replays;
//!   no RNG stream is consumed.
//! * **Ears with teeth.** Prey read the noise field like
//!   they read scent: a loud approach bolts them beyond
//!   sight radius, a soft one only alerts, and a sustained
//!   quiet approach shrinks how far they sense you at all —
//!   catching prey after a long quiet stalk pays a capped
//!   silent bonus. Sprinting at a fawn is now a decision,
//!   not a default.
//! * **Visible.** Noise rings paint how far your sound
//!   carries in terminal, web, and screenshot; `\` toggles
//!   them, and the HUD segment reports emission, zone, and
//!   audible radius live.
//!
//! Pure arithmetic over speed, flora, water, slope, front,
//! and wind: the same hills always carry the same echo.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Noise radiated by a still snake (basking, paused mid-coil).
pub const STILL_EMISSION: i32 = 8;
/// Noise radiated cruising at normal speed on open ground.
pub const CRUISE_EMISSION: i32 = 30;
/// Noise radiated sprinting: a second tick of thrashing.
pub const SPRINT_EMISSION: i32 = 56;
/// Extra noise per point of flora density at the head.
pub const RUSTLE_PER_DENSITY: i32 = 3;
/// Extra noise per point of water depth at the head.
pub const SPLASH_PER_DEPTH: i32 = 6;
/// Extra noise crossing frozen water: the ice talks.
pub const ICE_CRACK: i32 = 10;
/// Extra noise scrambling a steep slope either way.
pub const SCRAMBLE_NOISE: i32 = 8;
/// Slope magnitude that counts as a scramble.
pub const SCRAMBLE_SLOPE: i32 = 2;
/// Extra noise on the tick something is eaten: the crunch.
pub const CRUNCH_NOISE: i32 = 14;
/// Heard level lost per cell of distance.
pub const ATTENUATION_PER_CELL: i32 = 4;
/// Heard level at or above which prey bolt on sound alone.
pub const PREY_NOISE_BOLT: i32 = 30;
/// Heard level at or above which prey go alert on sound.
pub const PREY_NOISE_ALERT: i32 = 16;
/// Effective noise at or below which the snake counts quiet.
pub const QUIET_MAX: i32 = 32;
/// Effective noise at or above which the snake counts loud.
pub const LOUD_MIN: i32 = 50;
/// Cells farther a quiet head is sensed from (stealth).
pub const QUIET_SENSE_BONUS: u16 = 2;
/// Cells closer a loud head is sensed from (heard coming).
pub const LOUD_SENSE_PENALTY: u16 = 2;
/// Consecutive quiet ticks before a catch pays silent.
pub const SILENT_MIN_STREAK: u32 = 40;
/// Cap on the silent-catch bonus, in points.
pub const SILENT_BONUS_CAP: u32 = 36;
/// Quiet streak that counts as a quiet run milestone.
pub const QUIET_RUN_STREAK: u32 = 120;
/// Ticks between loud warnings.
pub const ECHO_WARN_COOLDOWN: u32 = 240;

/// How loud the snake currently is, quietest to loudest.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum NoiseZone {
    #[default]
    Silent,
    Soft,
    Audible,
    Loud,
    Deafening,
}

impl NoiseZone {
    /// Zone for an effective noise level.
    #[must_use]
    pub const fn of(effective: i32) -> Self {
        if effective < 20 {
            Self::Silent
        } else if effective < 40 {
            Self::Soft
        } else if effective < 60 {
            Self::Audible
        } else if effective < 80 {
            Self::Loud
        } else {
            Self::Deafening
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Silent => "Silent",
            Self::Soft => "Soft",
            Self::Audible => "Audible",
            Self::Loud => "Loud",
            Self::Deafening => "Deafening",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Silent => "🔇",
            Self::Soft => "🔈",
            Self::Audible => "🔉",
            Self::Loud | Self::Deafening => "🔊",
        }
    }

    /// Index into the zone-tick ledger.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Silent => 0,
            Self::Soft => 1,
            Self::Audible => 2,
            Self::Loud => 3,
            Self::Deafening => 4,
        }
    }
}

/// Ambient masking a front lays over the board; intensity
/// deepens the loud fronts. Rain on leaves covers a lot of
/// snake.
#[must_use]
pub fn front_masking(front: Front, intensity: u8) -> i32 {
    let base = match front {
        Front::Heatwave | Front::Frost => 2,
        Front::Clear | Front::Fog => 4,
        Front::Bloom => 6,
        Front::LeafFall => 8,
        Front::Snowfall => 10,
        Front::Rain => 14,
        Front::Gale => 16,
        Front::Storm => 22,
    };
    base + i32::from(intensity.saturating_sub(1)) * 2
}

/// Something the echo engine wants announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EchoEvent {
    /// A long quiet stalk reached the milestone.
    QuietRun { streak: u32 },
    /// The snake is deafening; everything with ears knows.
    LoudWarning { effective: i32 },
}

/// The sound of one run plus the snake's account with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EchoEngine {
    /// Noise rings visible (`\` toggles). Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Flora density snapshot for listener muffling.
    pub density: Vec<u8>,
    /// Water depth snapshot for listener masking.
    pub depth: Vec<u8>,
    /// Wind vector snapshot for sound carry.
    pub wind_vx: Vec<i8>,
    pub wind_vy: Vec<i8>,
    /// Head cell as of the last tick (the sound source).
    pub head: Point,
    /// Raw noise radiated last tick.
    pub emission: i32,
    /// Ambient masking subtracted last tick.
    pub masking: i32,
    /// Emission minus masking: what the board can hear.
    pub effective: i32,
    pub zone: NoiseZone,
    /// Consecutive ticks at or below [`QUIET_MAX`].
    pub quiet_streak: u32,
    pub best_quiet_streak: u32,
    /// Consecutive ticks at or above [`LOUD_MIN`].
    pub loud_streak: u32,
    pub best_loud_streak: u32,
    // Run ledger.
    pub ticks: u64,
    pub zone_ticks: [u32; 5],
    pub silent_catches: u32,
    pub silent_points: u32,
    pub quiet_runs: u32,
    pub loud_warnings: u32,
    pub peak_effective: i32,
    pub toggles: u32,
    warn_cooldown: u32,
}

impl Default for EchoEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            density: Vec::new(),
            depth: Vec::new(),
            wind_vx: Vec::new(),
            wind_vy: Vec::new(),
            head: Point::default(),
            emission: 0,
            masking: 0,
            effective: 0,
            zone: NoiseZone::Silent,
            quiet_streak: 0,
            best_quiet_streak: 0,
            loud_streak: 0,
            best_loud_streak: 0,
            ticks: 0,
            zone_ticks: [0; 5],
            silent_catches: 0,
            silent_points: 0,
            quiet_runs: 0,
            loud_warnings: 0,
            peak_effective: 0,
            toggles: 0,
            warn_cooldown: 0,
        }
    }
}

impl EchoEngine {
    /// Modes where the floor is a shared arena (same set as
    /// Terrain, Water, Flora, Wind, Thermal, and Scent).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: quiet ledger, overlay kept.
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

    /// Shape the snapshots if the seed or board size changed
    /// (first tick, board resize, save from another size).
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.width > 0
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
    }

    /// Whether the field has been shaped yet (renderers skip
    /// the rings until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        self.width > 0 && self.ticks > 0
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

    /// Snapshot the listener-side fields and the front's
    /// masking floor for this tick.
    #[expect(
        clippy::similar_names,
        reason = "wind components and snapshot helpers pair up"
    )]
    pub fn shape(
        &mut self,
        front: Front,
        intensity: u8,
        density: &[u8],
        depth: &[u8],
        wind_vx: &[i8],
        wind_vy: &[i8],
    ) {
        self.masking = front_masking(front, intensity);
        let cells =
            usize::from(self.width) * usize::from(self.height);
        let snap_u8 = |src: &[u8]| -> Vec<u8> {
            if src.len() == cells {
                src.to_vec()
            } else {
                vec![0; cells]
            }
        };
        let snap_i8 = |src: &[i8]| -> Vec<i8> {
            if src.len() == cells {
                src.to_vec()
            } else {
                vec![0; cells]
            }
        };
        self.density = snap_u8(density);
        self.depth = snap_u8(depth);
        self.wind_vx = snap_i8(wind_vx);
        self.wind_vy = snap_i8(wind_vy);
    }

    /// Raw emission for one tick of movement, before masking.
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        clippy::fn_params_excessive_bools,
        reason = "one tick: motion, ground, body, meal"
    )]
    pub fn emission_for(
        sprinting: bool,
        moved: bool,
        head_density: u8,
        head_depth: u8,
        frozen: bool,
        slope: i32,
        body_len: usize,
        ate: bool,
    ) -> i32 {
        let mut emission = if !moved {
            STILL_EMISSION
        } else if sprinting {
            SPRINT_EMISSION
        } else {
            CRUISE_EMISSION
        };
        if moved {
            emission +=
                i32::from(head_density) * RUSTLE_PER_DENSITY;
            emission +=
                i32::from(head_depth) * SPLASH_PER_DEPTH;
            if frozen && head_depth > 0 {
                emission += ICE_CRACK;
            }
            if slope.abs() >= SCRAMBLE_SLOPE {
                emission += SCRAMBLE_NOISE;
            }
        }
        // A long body drags more of itself through the world.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap,
            reason = "body length is bounded by the board"
        )]
        {
            emission += ((body_len / 20) as i32).min(6);
        }
        if ate {
            emission += CRUNCH_NOISE;
        }
        emission
    }

    /// One echo tick: radiate, subtract masking (front floor
    /// plus local wind voice), settle streaks and zone.
    #[expect(
        clippy::too_many_arguments,
        clippy::fn_params_excessive_bools,
        reason = "one tick: head, motion, ground, body, meal"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        moved: bool,
        head_density: u8,
        head_depth: u8,
        frozen: bool,
        slope: i32,
        body_len: usize,
        ate: bool,
        head_wind_speed: u8,
    ) -> Vec<EchoEvent> {
        let mut events = Vec::new();
        self.head = head;
        self.emission = Self::emission_for(
            sprinting,
            moved,
            head_density,
            head_depth,
            frozen,
            slope,
            body_len,
            ate,
        );
        // Local wind is both carrier and cover: its voice at
        // the head masks the snake that rides it.
        let masking = self.masking + i32::from(head_wind_speed);
        self.effective = (self.emission - masking).max(0);
        self.zone = NoiseZone::of(self.effective);
        self.ticks = self.ticks.saturating_add(1);
        self.zone_ticks[self.zone.index()] =
            self.zone_ticks[self.zone.index()].saturating_add(1);
        self.peak_effective =
            self.peak_effective.max(self.effective);

        if self.effective <= QUIET_MAX {
            self.quiet_streak =
                self.quiet_streak.saturating_add(1);
            self.best_quiet_streak =
                self.best_quiet_streak.max(self.quiet_streak);
            if self.quiet_streak == QUIET_RUN_STREAK {
                self.quiet_runs =
                    self.quiet_runs.saturating_add(1);
                events.push(EchoEvent::QuietRun {
                    streak: self.quiet_streak,
                });
            }
        } else {
            self.quiet_streak = 0;
        }
        if self.effective >= LOUD_MIN {
            self.loud_streak =
                self.loud_streak.saturating_add(1);
            self.best_loud_streak =
                self.best_loud_streak.max(self.loud_streak);
        } else {
            self.loud_streak = 0;
        }
        if self.warn_cooldown > 0 {
            self.warn_cooldown -= 1;
        }
        if self.effective >= 70 && self.warn_cooldown == 0 {
            self.warn_cooldown = ECHO_WARN_COOLDOWN;
            self.loud_warnings =
                self.loud_warnings.saturating_add(1);
            events.push(EchoEvent::LoudWarning {
                effective: self.effective,
            });
        }
        events
    }

    /// Heard level at a listener cell: effective noise minus
    /// distance attenuation, muffled by the listener's brush
    /// and river noise, carried or opposed by the wind at
    /// the head. This is what prey ears read.
    #[must_use]
    pub fn heard_at(&self, point: Point) -> i32 {
        if self.ticks == 0 {
            return 0;
        }
        let dx = i32::from(point.x) - i32::from(self.head.x);
        let dy = i32::from(point.y) - i32::from(self.head.y);
        let dist = dx.abs() + dy.abs();
        let mut heard =
            self.effective - dist * ATTENUATION_PER_CELL;
        if let Some(idx) = self.index(point) {
            // Brush absorbs sound; a river beside the listener
            // talks over you.
            heard -= i32::from(
                self.density.get(idx).copied().unwrap_or(0),
            ) * 2;
            heard -= i32::from(
                self.depth.get(idx).copied().unwrap_or(0),
            ) * 4;
        }
        if dist > 0
            && let Some(idx) = self.index(self.head)
        {
            let vx = i32::from(
                self.wind_vx.get(idx).copied().unwrap_or(0),
            );
            let vy = i32::from(
                self.wind_vy.get(idx).copied().unwrap_or(0),
            );
                // Alignment of the wind with the direction to
                // the listener, scaled to a carry of ±12:
                // downwind ears hear early, upwind ears late.
            let dot = vx * dx + vy * dy;
            heard += (dot * 2 / dist).clamp(-12, 12);
        }
        heard.max(0)
    }

    /// Open-ground radius at which the current noise still
    /// alerts prey (heard >= [`PREY_NOISE_ALERT`]).
    #[must_use]
    pub const fn audible_radius(&self) -> u16 {
        if self.effective < PREY_NOISE_ALERT {
            0
        } else {
            #[expect(
                clippy::cast_sign_loss,
                clippy::cast_possible_truncation,
                reason = "effective noise is clamped small"
            )]
            {
                ((self.effective - PREY_NOISE_ALERT)
                    / ATTENUATION_PER_CELL) as u16
            }
        }
    }

    /// How the head's sound bends prey sight-sensing: a quiet
    /// head is sensed as farther, a loud head as closer.
    /// Returns `(bonus, penalty)` cells.
    #[must_use]
    pub const fn sense_adjustment(&self) -> (u16, u16) {
        if self.ticks == 0 {
            (0, 0)
        } else if self.effective <= QUIET_MAX {
            (QUIET_SENSE_BONUS, 0)
        } else if self.effective >= LOUD_MIN {
            (0, LOUD_SENSE_PENALTY)
        } else {
            (0, 0)
        }
    }

    /// Ring glyph for a cell: how loudly the snake is heard
    /// there. `None` where the board hears nothing.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        let heard = self.heard_at(point);
        if heard >= PREY_NOISE_BOLT {
            Some('◉')
        } else if heard >= PREY_NOISE_ALERT {
            Some('○')
        } else if heard >= 6 && (point.x + point.y).is_multiple_of(2)
        {
            Some('·')
        } else {
            None
        }
    }

    /// Ring colour by heard level: pale hush to hot alarm.
    #[must_use]
    pub const fn color(heard: i32) -> (u8, u8, u8) {
        if heard >= PREY_NOISE_BOLT {
            (255, 120, 90)
        } else if heard >= PREY_NOISE_ALERT {
            (240, 200, 120)
        } else {
            (150, 170, 200)
        }
    }

    /// Silent-catch bonus for a quiet streak, capped.
    #[must_use]
    pub const fn silent_points(streak: u32) -> u32 {
        if streak < SILENT_MIN_STREAK {
            0
        } else {
            let points = streak / 6;
            if points > SILENT_BONUS_CAP {
                SILENT_BONUS_CAP
            } else {
                points
            }
        }
    }

    /// Settle a prey catch against the quiet streak: pays
    /// and spends half the streak, like the thermal sweet
    /// bonus. Returns `(streak, points)` when it pays.
    #[must_use]
    pub const fn note_catch(&mut self) -> Option<(u32, u32)> {
        let points = Self::silent_points(self.quiet_streak);
        if points == 0 {
            return None;
        }
        let streak = self.quiet_streak;
        self.silent_catches =
            self.silent_catches.saturating_add(1);
        self.silent_points =
            self.silent_points.saturating_add(points);
        self.quiet_streak /= 2;
        Some((streak, points))
    }

    /// Run rank, echo-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.silent_catches >= 3
            && self.best_quiet_streak >= QUIET_RUN_STREAK
        {
            "Ghost in the Grass"
        } else if self.silent_catches >= 2
            || self.best_quiet_streak >= 240
        {
            "Soft Step"
        } else if self.silent_catches >= 1
            || self.quiet_runs >= 1
        {
            "Hushed Hunter"
        } else if self.zone_ticks[0] + self.zone_ticks[1] >= 120
        {
            "Mostly Weather"
        } else if self.ticks > 0 {
            "Brass Band"
        } else {
            "Unheard"
        }
    }

    /// HUD segment: emission, zone, and audible radius live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let streak = if self.quiet_streak >= SILENT_MIN_STREAK {
            format!(" · 🎯{}", self.quiet_streak)
        } else {
            String::new()
        };
        format!(
            "{} {} {} · heard {} [\\]{}",
            self.zone.glyph(),
            self.effective,
            self.zone.name(),
            self.audible_radius(),
            streak,
        )
    }

    /// One-line run summary for the chronicle ledger pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🔊 Echo: now {} {} (emission {} − masking {}) · heard {} cells · zone ticks silent/soft/audible/loud/deafening {} / {} / {} / {} / {} · best quiet streak {} · {} silent catch(es) +{} pts · {} quiet run(s) · {} loud warning(s) · peak {} — {}",
            self.effective,
            self.zone.name(),
            self.emission,
            self.masking,
            self.audible_radius(),
            self.zone_ticks[0],
            self.zone_ticks[1],
            self.zone_ticks[2],
            self.zone_ticks[3],
            self.zone_ticks[4],
            self.best_quiet_streak,
            self.silent_catches,
            self.silent_points,
            self.quiet_runs,
            self.loud_warnings,
            self.peak_effective,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and shape the echo snapshots
    /// if any of them is stale.
    pub fn ensure_echo(&mut self) {
        self.ensure_thermal();
        self.echo.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the noise rings (`\`), with audio + narration
    /// + chat confirmation like every view verb.
    pub fn toggle_echo_view(&mut self) -> bool {
        self.ensure_echo();
        let view = self.echo.toggle_view();
        self.emit_audio(AudioEvent::Echo {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Echo,
            if view {
                format!(
                    "Echo view on: you are {} at {} noise, heard {} cells away; sprinting, brush, and rivers are loud, storms and rain cover you",
                    self.echo.zone.name().to_lowercase(),
                    self.echo.effective,
                    self.echo.audible_radius()
                )
            } else {
                "Echo view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Echo: noise rings {} (\\ toggles; quiet stalks shrink prey senses and pay silent bonuses, loud approaches bolt prey early).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Echo tick (see `echo.rs`): radiate this tick's noise
    /// from speed, brush, water, slope, and meals; subtract
    /// the front's masking and the local wind's voice. Runs
    /// after thermal (flora, water, wind, and slope are
    /// final); prey read the field on the next hunt tick,
    /// the same one-tick lag as the scent trail.
    #[expect(
        clippy::similar_names,
        reason = "wind components pair up"
    )]
    pub fn update_echo(
        &mut self,
        food_before: u32,
        hunt_before: u32,
    ) {
        if self.state != GameState::Playing
            || !EchoEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_echo();
        let density = self.flora.density.clone();
        let depth = self.water.depth.clone();
        let mut wind_vx: Vec<i8> = Vec::with_capacity(
            usize::from(self.width) * usize::from(self.height),
        );
        let mut wind_vy: Vec<i8> = Vec::with_capacity(
            usize::from(self.width) * usize::from(self.height),
        );
        for y in 0..self.height {
            for x in 0..self.width {
                let (vx, vy) = self.wind.vector_at(Point { x, y });
                wind_vx.push(vx);
                wind_vy.push(vy);
            }
        }
        self.echo.shape(
            self.season.front,
            self.season.intensity,
            &density,
            &depth,
            &wind_vx,
            &wind_vy,
        );
        let head = self.snake.head();
        let moved = self.echo.ticks == 0 || head != self.echo.head;
        let ate = self.food_eaten_session > food_before
            || self.hunt.caught > hunt_before;
        let events = self.echo.on_tick(
            head,
            self.is_sprinting,
            moved,
            self.flora.density_at(head),
            self.water.depth_at(head),
            self.water.frozen,
            self.terrain.last_slope,
            self.snake.body.len(),
            ate,
            self.wind.speed_at(head),
        );
        for event in events {
            match event {
                EchoEvent::QuietRun { streak } => {
                    self.emit_audio(AudioEvent::Echo {
                        moment: 1,
                        detail: u8::try_from(
                            (streak / 10).min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🔇 QUIET {streak}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echo,
                        format!(
                            "Quiet for {streak} ticks: prey sense you late, and a catch now pays the silent bonus"
                        ),
                    );
                },
                EchoEvent::LoudWarning { effective } => {
                    self.emit_audio(AudioEvent::Echo {
                        moment: 2,
                        detail: u8::try_from(
                            (effective / 8).clamp(0, 15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🔊 DEAFENING — EVERYTHING HEARS YOU"
                            .to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Echo,
                        format!(
                            "Deafening at {effective} noise: prey bolt on sound alone; stop sprinting, leave the brush, or wait for weather to cover you"
                        ),
                    );
                },
            }
        }
    }

    /// Settle a prey catch against the echo quiet streak
    /// (called from the hunt catch): pays the silent bonus
    /// with score, audio, juice, and narration.
    pub fn note_echo_catch(&mut self, head: Point) {
        let Some((streak, points)) = self.echo.note_catch()
        else {
            return;
        };
        self.score = self.score.saturating_add(points);
        self.director.award(ScoreSource::Pickup, points);
        self.emit_audio(AudioEvent::Echo {
            moment: 0,
            detail: u8::try_from((streak / 10).min(15))
                .unwrap_or(15),
        });
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y.saturating_sub(1)),
            format!("🔇 SILENT {streak} +{points}"),
            crate::color::Color::Cyan,
        );
        if points >= 18 {
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Echo,
                format!(
                    "Silent catch after {streak} quiet ticks, +{points} points"
                ),
            );
        }
    }
}
