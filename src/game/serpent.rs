//! Serpent Engine: the snake finally looks like a snake.
//!
//! Playtest evidence (2026-12-28, headless autopilot + staged
//! screenshot frame): every subsystem around the snake learned
//! to speak — Danger Sense reddens the head light, the Conductor
//! conducts, the Shadow Engine moves the sun — but the animal
//! itself still renders exactly as it did a year ago. In the
//! terminal every body segment is the same skin character
//! (`oooooooooo>`: one glyph repeated, a `^v<>` head, no taper,
//! no curves, no tongue), and nothing about the body says
//! whether it is cruising, cornered, sprinting, gorged, or
//! exhausted. The web ribbon glides, but its posture is mute
//! too. A player reads twenty HUD segments (the Focus HUD
//! overflow share is 1.00 — the strip is saturated) because the
//! one thing always on screen, the snake, tells them nothing.
//!
//! The Serpent Engine gives the body a language, in every
//! renderer, with no new HUD segment and no score:
//!
//! * **Posture.** A state machine with dwell discipline and
//!   Alert hysteresis reads danger severity, momentum tier and
//!   exhaustion, sprinting, a stuffed gut, Umbral, and head
//!   sunlight, and settles into Cruise, Basking, Feeding,
//!   Sprint, Alert, Umbral, or Exhausted. Alert entry is urgent
//!   (danger does not wait for dwell); everything else must
//!   hold [`POSTURE_MIN_DWELL_TICKS`] so the body does not
//!   flicker between moods.
//! * **Connected body (terminal).** Segments draw as joined
//!   box-drawing glyphs chosen from their neighbours — double
//!   line at cruise, heavy line when Alert or gorged (the coil
//!   thickens), single line stretched thin at Sprint, dashed
//!   when Exhausted — tapering through single-line into a
//!   half-line tail tip. Purchased emoji/symbol skins keep
//!   their old rendering; plain skins become serpents.
//! * **Head and tongue.** The head glyph carries the posture
//!   (`^v<>` cruise, hollow basking, solid alert triangles,
//!   stretched sprint chevrons, a feeding mouth, an Umbral
//!   diamond), and the tongue flicks on a posture-paced cycle:
//!   lazy while basking, rapid while Alert, held out after a
//!   meal. The flick is drawn on the cell ahead of the head.
//! * **Scale banding and the travelling wave.** Segment shade
//!   alternates in three-segment scale bands under a brightness
//!   wave that runs head-to-tail, so motion is visible in the
//!   body itself; posture tints the whole animal (Alert warms,
//!   Umbral violets, Exhausted greys).
//! * **The rattle.** At danger severity 3+ the tail rattles —
//!   glyph cycling in the terminal, a shake offset on canvas,
//!   a dry rattle phrase in audio, one narration line per
//!   entry — a warning you can see at the far end of your own
//!   body, where the trap usually is.
//!
//! Pure deterministic arithmetic — no RNG, no score — so seeded
//! runs, replays, and fingerprints are untouched. The body
//! only reports what the other subsystems already decided.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use super::{Game, GameState, MomentumTier};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Minimum ticks in a posture before a non-urgent change
/// (only Alert entry ignores it).
pub const POSTURE_MIN_DWELL_TICKS: u32 = 14;
/// Danger severity (0..=4) at which Alert takes the body.
pub const ALERT_MIN_SEVERITY: u8 = 2;
/// Danger severity at which the tail starts rattling.
pub const RATTLE_MIN_SEVERITY: u8 = 3;
/// Ticks the Feeding posture holds after a meal.
pub const FEEDING_TICKS: u32 = 20;
/// Ticks the tongue stays out per flick.
pub const TONGUE_OUT_TICKS: u32 = 3;
/// Head sunlight (0..=255) at which a calm snake basks.
pub const BASKING_MIN_SUN: u8 = 175;
/// Ticks between rattle pulses while the tail keeps rattling.
pub const RATTLE_PULSE_TICKS: u64 = 36;

/// How the body is holding itself right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Posture {
    /// Ordinary travel: double-line body, lazy tongue.
    #[default]
    Cruise,
    /// Calm in bright sun: hollow head, shimmering scales.
    Basking,
    /// Just ate: mouth glyph, tongue held out, heavy neck.
    Feeding,
    /// Sprinting or surging: body stretched to single line.
    Sprint,
    /// Danger is close: heavy coil, solid head, rapid tongue.
    Alert,
    /// Umbral: violet diamond head, double-line body.
    Umbral,
    /// Momentum exhausted: dashed, greyed body.
    Exhausted,
}

impl Posture {
    pub const ALL: [Self; 7] = [
        Self::Cruise,
        Self::Basking,
        Self::Feeding,
        Self::Sprint,
        Self::Alert,
        Self::Umbral,
        Self::Exhausted,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cruise => "Cruise",
            Self::Basking => "Basking",
            Self::Feeding => "Feeding",
            Self::Sprint => "Sprint",
            Self::Alert => "Alert",
            Self::Umbral => "Umbral",
            Self::Exhausted => "Exhausted",
        }
    }

    /// Stable level for audio events and tick ledgers.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Cruise => 0,
            Self::Basking => 1,
            Self::Feeding => 2,
            Self::Sprint => 3,
            Self::Alert => 4,
            Self::Umbral => 5,
            Self::Exhausted => 6,
        }
    }

    /// Tongue-flick period in ticks: the tongue is a mood ring.
    #[must_use]
    pub const fn flick_period(self) -> u32 {
        match self {
            Self::Cruise => 30,
            Self::Basking => 48,
            Self::Feeding => 8,
            Self::Sprint => 20,
            Self::Alert => 12,
            Self::Umbral => 16,
            Self::Exhausted => 60,
        }
    }

    /// Canvas ribbon radius multiplier: the coil thickens when
    /// Alert or gorged, stretches thin at Sprint.
    #[must_use]
    pub const fn girth(self) -> f32 {
        match self {
            Self::Cruise => 1.0,
            Self::Basking => 1.04,
            Self::Feeding => 1.12,
            Self::Sprint => 0.84,
            Self::Alert => 1.16,
            Self::Umbral => 1.02,
            Self::Exhausted => 0.9,
        }
    }

    /// Whole-animal tint multipliers (r, g, b).
    #[must_use]
    pub const fn tint(self) -> (f32, f32, f32) {
        match self {
            Self::Cruise => (1.0, 1.0, 1.0),
            Self::Basking => (1.12, 1.08, 0.88),
            Self::Feeding => (1.06, 1.0, 0.92),
            Self::Sprint => (0.94, 1.08, 1.1),
            Self::Alert => (1.18, 0.82, 0.72),
            Self::Umbral => (1.05, 0.82, 1.3),
            Self::Exhausted => (0.72, 0.74, 0.78),
        }
    }

    /// Head glyph for a travel direction: posture you can read
    /// at a glance, direction never lost (except the feeding
    /// mouth and Umbral diamond, which are the point).
    #[must_use]
    pub const fn head_glyph(self, direction: Direction) -> char {
        match (self, direction) {
            (Self::Basking, Direction::Up) => '△',
            (Self::Basking, Direction::Down) => '▽',
            (Self::Basking, Direction::Left) => '◁',
            (Self::Basking, Direction::Right) => '▷',
            (Self::Alert, Direction::Up) => '▲',
            (Self::Alert, Direction::Down) => '▼',
            (Self::Alert, Direction::Left) => '◀',
            (Self::Alert, Direction::Right) => '▶',
            (Self::Sprint, Direction::Up) => '⋀',
            (Self::Sprint, Direction::Down) => '⋁',
            (Self::Sprint, Direction::Left) => '«',
            (Self::Sprint, Direction::Right) => '»',
            (Self::Feeding, _) => '◎',
            (Self::Umbral, _) => '◆',
            (_, Direction::Up) => '^',
            (_, Direction::Down) => 'v',
            (_, Direction::Left) => '<',
            (_, Direction::Right) => '>',
        }
    }
}

/// Tongue glyph drawn on the cell ahead of the head.
#[must_use]
pub const fn tongue_glyph(direction: Direction) -> char {
    match direction {
        Direction::Up => '˄',
        Direction::Down => '˅',
        Direction::Left => '˂',
        Direction::Right => '˃',
    }
}

/// Plain skins become connected serpents; purchased
/// emoji/symbol skins keep their identity glyph per segment.
#[must_use]
pub const fn serpent_skin(skin: char) -> bool {
    matches!(skin, '█' | '▓' | '▒' | '░' | 'o' | 'O' | 'x' | 'X' | '#' | '@')
}

/// One tick of everything the body listens to. Pure data, so
/// tests and the playtest harness can stage a mood directly.
#[derive(Clone, Copy, Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per subsystem the body listens to, like ConductorSignals"
)]
pub struct SerpentSignals {
    pub danger_severity: u8,
    pub danger_score: f32,
    pub sprinting: bool,
    pub tier: MomentumTier,
    pub exhausted: bool,
    pub stuffed: bool,
    pub umbral: bool,
    pub head_sun: u8,
}

/// The posture the signals ask for, before dwell discipline.
/// Priority: Alert > Exhausted > Umbral > Sprint > Feeding
/// (handled by the engine's meal timer) > Basking > Cruise.
#[must_use]
pub fn desired_posture(signals: &SerpentSignals, feeding: bool) -> Posture {
    if signals.danger_severity >= ALERT_MIN_SEVERITY {
        Posture::Alert
    } else if signals.exhausted {
        Posture::Exhausted
    } else if signals.umbral {
        Posture::Umbral
    } else if signals.sprinting || signals.tier == MomentumTier::Overdrive {
        Posture::Sprint
    } else if feeding || signals.stuffed {
        Posture::Feeding
    } else if signals.danger_severity == 0 && signals.head_sun >= BASKING_MIN_SUN {
        Posture::Basking
    } else {
        Posture::Cruise
    }
}

/// What one serpent tick decided, for audio/narration wiring.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SerpentTick {
    pub changed: Option<(Posture, Posture)>,
    pub rattle_started: bool,
    pub rattle_pulse: bool,
}

/// The body-language state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SerpentEngine {
    pub posture: Posture,
    pub posture_ticks: u32,
    pub ticks_total: [u64; 7],
    pub transitions: u32,
    pub alert_entries: u32,
    pub flicks: u32,
    pub tongue_out_left: u32,
    pub flick_cooldown: u32,
    pub feeding_left: u32,
    pub rattling: bool,
    pub rattle_entries: u32,
    pub rattle_ticks: u64,
    pub rattle_pulses: u32,
    /// Monotonic body clock: drives the scale wave, the rattle
    /// glyph cycle, and canvas tail shake.
    pub wave_tick: u64,
}

impl Default for SerpentEngine {
    fn default() -> Self {
        Self {
            posture: Posture::Cruise,
            posture_ticks: 0,
            ticks_total: [0; 7],
            transitions: 0,
            alert_entries: 0,
            flicks: 0,
            tongue_out_left: 0,
            flick_cooldown: 12,
            feeding_left: 0,
            rattling: false,
            rattle_entries: 0,
            rattle_ticks: 0,
            rattle_pulses: 0,
            wave_tick: 0,
        }
    }
}

impl SerpentEngine {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Advance the body one tick. `ate` starts the Feeding
    /// posture (and holds the tongue out over the meal).
    pub fn tick(&mut self, signals: &SerpentSignals, ate: bool) -> SerpentTick {
        self.wave_tick = self.wave_tick.saturating_add(1);
        self.posture_ticks = self.posture_ticks.saturating_add(1);
        self.ticks_total[usize::from(self.posture.level())] += 1;
        if ate {
            self.feeding_left = FEEDING_TICKS;
            self.tongue_out_left = self.tongue_out_left.max(TONGUE_OUT_TICKS + 3);
        } else {
            self.feeding_left = self.feeding_left.saturating_sub(1);
        }

        // Alert hysteresis: once coiled, severity 1 keeps the
        // body Alert; only a genuinely calm board uncoils it.
        let mut desired = desired_posture(signals, self.feeding_left > 0);
        if self.posture == Posture::Alert
            && signals.danger_severity >= 1
            && desired != Posture::Alert
        {
            desired = Posture::Alert;
        }
        let mut outcome = SerpentTick::default();
        if desired != self.posture
            && (desired == Posture::Alert || self.posture_ticks >= POSTURE_MIN_DWELL_TICKS)
        {
            let from = self.posture;
            self.posture = desired;
            self.posture_ticks = 0;
            self.transitions = self.transitions.saturating_add(1);
            if desired == Posture::Alert {
                self.alert_entries = self.alert_entries.saturating_add(1);
                // The tongue snaps out the tick danger lands.
                self.tongue_out_left = self.tongue_out_left.max(TONGUE_OUT_TICKS);
            }
            outcome.changed = Some((from, desired));
        }

        // Tongue cycle, paced by posture.
        if self.tongue_out_left > 0 {
            self.tongue_out_left -= 1;
        } else if self.flick_cooldown > 0 {
            self.flick_cooldown -= 1;
        } else {
            self.tongue_out_left = TONGUE_OUT_TICKS;
            self.flick_cooldown = self.posture.flick_period();
            self.flicks = self.flicks.saturating_add(1);
        }

        // The rattle: severity 3+ shakes the tail.
        let rattling_now = signals.danger_severity >= RATTLE_MIN_SEVERITY;
        if rattling_now {
            self.rattle_ticks = self.rattle_ticks.saturating_add(1);
            if !self.rattling {
                self.rattle_entries = self.rattle_entries.saturating_add(1);
                self.rattle_pulses = self.rattle_pulses.saturating_add(1);
                outcome.rattle_started = true;
            } else if self.rattle_ticks.is_multiple_of(RATTLE_PULSE_TICKS) {
                self.rattle_pulses = self.rattle_pulses.saturating_add(1);
                outcome.rattle_pulse = true;
            }
        }
        self.rattling = rattling_now;
        outcome
    }

    #[must_use]
    pub const fn tongue_out(&self) -> bool {
        self.tongue_out_left > 0
    }

    /// Connected body glyph for segment `index` of `body`
    /// (index 0 is the head; renderers draw it separately).
    /// Neighbours decide the joins; the last two segments taper;
    /// posture picks the line weight; a rattling tail cycles.
    #[must_use]
    pub fn body_glyph(&self, body: &VecDeque<Point>, index: usize) -> char {
        let len = body.len();
        if index >= len || len < 2 {
            return '·';
        }
        if self.rattling && index == len - 1 && len > 4 {
            const RATTLE: [char; 3] = ['∿', '~', '≈'];
            return RATTLE[usize::try_from(self.wave_tick / 2 % 3).unwrap_or(0)];
        }
        let cell = body[index];
        let mut mask = 0u8; // N=1 S=2 W=4 E=8, toward each neighbour
        for neighbour in [index.checked_sub(1), (index + 1 < len).then_some(index + 1)]
            .into_iter()
            .flatten()
        {
            let other = body[neighbour];
            let dx = i32::from(other.x) - i32::from(cell.x);
            let dy = i32::from(other.y) - i32::from(cell.y);
            mask |= match (dx, dy) {
                (0, -1) => 1,
                (0, 1) => 2,
                (-1, 0) => 4,
                (1, 0) => 8,
                // Portal/wrap/teleport neighbours are not joins;
                // the segment draws from its other neighbour.
                _ => 0,
            };
        }
        // Taper: the tail tip is a half-line toward its only
        // neighbour; the segment before it drops a line weight.
        if index == len - 1 {
            return match mask {
                1 => '╵',
                2 => '╷',
                4 => '╴',
                8 => '╶',
                _ => '·',
            };
        }
        let weight = if index == len - 2 {
            LineWeight::Single
        } else {
            match self.posture {
                Posture::Alert | Posture::Feeding => LineWeight::Heavy,
                Posture::Sprint => LineWeight::Single,
                Posture::Exhausted => LineWeight::Dashed,
                _ => LineWeight::Double,
            }
        };
        weight.glyph(mask)
    }

    /// Scale-band shade for a segment: three-segment bands
    /// under a brightness wave travelling head-to-tail, so the
    /// body visibly flows. Basking shimmers harder.
    #[must_use]
    pub fn segment_shade(&self, index: usize) -> f32 {
        let band = if (index / 3).is_multiple_of(2) {
            1.0
        } else {
            0.88
        };
        let phase = usize::try_from((self.wave_tick / 3 + index as u64) % 28).unwrap_or(0);
        let wave = if phase < 4 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "wave phase is below 4"
            )]
            let boost = 0.05f32.mul_add((4 - phase) as f32, 1.0);
            boost
        } else {
            1.0
        };
        let shimmer = if self.posture == Posture::Basking && (index + phase).is_multiple_of(5) {
            1.12
        } else {
            1.0
        };
        band * wave * shimmer
    }

    /// Canvas tail-shake offset (in cells) while rattling;
    /// zero otherwise. Applied to the last ribbon points.
    #[must_use]
    pub fn rattle_offset(&self) -> f32 {
        if self.rattling {
            #[expect(
                clippy::cast_precision_loss,
                reason = "shake phase does not need u64 precision"
            )]
            let t = self.wave_tick as f32;
            (t * 2.4).sin() * 0.16
        } else {
            0.0
        }
    }

    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🐍 {} · flicks {} · rattle {}t",
            self.posture.name(),
            self.flicks,
            self.rattle_ticks
        )
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match (self.alert_entries, self.rattle_entries, self.flicks) {
            (0, _, 0) => "Still a Block",
            (0, _, _) => "Sunbather",
            (_, 0, _) => "Coiled, Never Cornered",
            (_, 1..=4, _) => "Tail-Talker",
            _ => "Every Scale Speaks",
        }
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.wave_tick == 0 {
            return Vec::new();
        }
        let form: Vec<String> = Posture::ALL
            .iter()
            .filter(|posture| self.ticks_total[usize::from(posture.level())] > 0)
            .map(|posture| {
                format!(
                    "{} {}t",
                    posture.name(),
                    self.ticks_total[usize::from(posture.level())]
                )
            })
            .collect();
        vec![format!(
            "🐍 Serpent: {} posture change(s), {} alert coil(s), {} tongue flick(s), tail rattled {}t in {} warning(s) — body: {} — {}",
            self.transitions,
            self.alert_entries,
            self.flicks,
            self.rattle_ticks,
            self.rattle_entries,
            form.join(" · "),
            self.rank(),
        )]
    }
}

/// Connected body glyph for a snake that is not the player's
/// (player 2): same joins and taper, posture given explicitly,
/// never a rattle.
#[must_use]
pub fn connected_glyph(body: &VecDeque<Point>, index: usize, posture: Posture) -> char {
    SerpentEngine {
        posture,
        ..SerpentEngine::default()
    }
    .body_glyph(body, index)
}

/// Box-drawing line weights the posture chooses between.
#[derive(Clone, Copy)]
enum LineWeight {
    Single,
    Double,
    Heavy,
    Dashed,
}

impl LineWeight {
    /// Glyph joining the masked directions (N=1 S=2 W=4 E=8).
    const fn glyph(self, mask: u8) -> char {
        match (self, mask) {
            // Straight joins, per weight. Mask 3 is N|S, 12 is
            // W|E; a lone neighbour (1/2/4/8) draws the same
            // straight toward it.
            (Self::Single, 4 | 8 | 12) => '─',
            (Self::Single, 1..=3) => '│',
            (Self::Double, 4 | 8 | 12) => '═',
            (Self::Double, 1..=3) => '║',
            (Self::Heavy, 4 | 8 | 12) => '━',
            (Self::Heavy, 1..=3) => '┃',
            (Self::Dashed, 4 | 8 | 12) => '╌',
            (Self::Dashed, 1..=3) => '╎',
            // Corners: dashed has no dashed corners in Unicode,
            // so it borrows the single-line ones.
            (Self::Single | Self::Dashed, 10) => '┌',
            (Self::Single | Self::Dashed, 6) => '┐',
            (Self::Single | Self::Dashed, 9) => '└',
            (Self::Single | Self::Dashed, 5) => '┘',
            (Self::Double, 10) => '╔',
            (Self::Double, 6) => '╗',
            (Self::Double, 9) => '╚',
            (Self::Double, 5) => '╝',
            (Self::Heavy, 10) => '┏',
            (Self::Heavy, 6) => '┓',
            (Self::Heavy, 9) => '┗',
            (Self::Heavy, 5) => '┛',
            // A segment whose neighbours teleported away (or a
            // doubled-back body) still reads as body.
            _ => '●',
        }
    }
}

impl Game {
    /// Gather everything the body listens to from the live
    /// subsystems.
    #[must_use]
    pub fn serpent_signals(&self) -> SerpentSignals {
        SerpentSignals {
            danger_severity: self.danger.assessment.level.severity(),
            danger_score: self.danger.assessment.score,
            sprinting: self.is_sprinting && self.momentum.can_sprint(),
            tier: self.momentum.tier,
            exhausted: self.momentum.exhausted,
            stuffed: self.digestion.stuffed,
            umbral: self.shadow.umbral(),
            head_sun: self.shadow.head_sun,
        }
    }

    /// Serpent tick (see `serpent.rs`): settle the posture,
    /// flick the tongue, rattle the tail. Runs after danger,
    /// momentum, digestion, and shadow have ticked.
    pub fn update_serpent(&mut self, food_before: u32) {
        if self.state != GameState::Playing {
            return;
        }
        let signals = self.serpent_signals();
        let ate = self.food_eaten_session > food_before;
        let outcome = self.serpent.tick(&signals, ate);
        if let Some((from, to)) = outcome.changed {
            self.emit_audio(AudioEvent::Serpent {
                moment: to.level(),
                detail: from.level(),
            });
            // Only the postures a player cannot afford to miss
            // narrate; the rest is body language, not bookkeeping.
            if matches!(to, Posture::Alert | Posture::Exhausted) {
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Serpent,
                    format!(
                        "Posture: {} — {}",
                        to.name(),
                        match to {
                            Posture::Alert => "the coil thickens, danger is close",
                            _ => "the body goes dashed and grey, momentum spent",
                        }
                    ),
                );
            }
        }
        if outcome.rattle_started || outcome.rattle_pulse {
            self.emit_audio(AudioEvent::Serpent {
                moment: 7,
                detail: signals.danger_severity,
            });
        }
        if outcome.rattle_started {
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Serpent,
                "Tail rattling — the trap is closing".to_string(),
            );
        }
    }
}
