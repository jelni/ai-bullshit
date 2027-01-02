//! Danger Sense: the game finally tells you when you are about to die,
//! rewards you for nearly dying, and explains the death afterwards.
//!
//! Playtest evidence (2026-12-27, headless autopilot, 6000 ticks x
//! 2 seeds): every run ended `GameOver` after 3 deaths in 1842/2976
//! ticks, with the living arena up to 106 walls and food gaps up to
//! 282 ticks. Deaths arrived with no telegraph at all — the board
//! silently became a trap several turns before the fatal move, the
//! only feedback was `You Died!`, and threading a one-cell gap past
//! a wall paid exactly the same as cruising open floor. The score
//! ledger showed pickups (609-1030) dwarfing food (92-104), so the
//! riskiest, most skilful play on the board — grazing hazards and
//! escaping pockets — was the one thing the economy ignored.
//!
//! Danger Sense fixes that vertically, for every mode at once:
//!
//! * **Escape analysis every tick.** A flood fill from the head
//!   measures reachable free space against body length, counts safe
//!   next moves, and rays ahead to the nearest lethal cell. That
//!   becomes a five-step level (Calm/Alert/Danger/Critical/Doomed)
//!   driving the HUD warning, the head's light pool in the render
//!   scene, narration, and a heartbeat warning sound — the trap is
//!   telegraphed while there is still a turn that saves you.
//! * **Near-miss grazes.** Sliding alongside a lethal cell and
//!   coming out alive is a graze: escalating points for chained
//!   grazes inside a streak window, floating text, particles, and a
//!   rising whoosh. Escaping a sustained Danger-or-worse pocket
//!   pays an escape bonus. Risk finally has a price tag on it.
//! * **Death autopsy.** Every death records the level at impact,
//!   ticks since the board was last safe, how long the warning had
//!   been sounding, the escape space versus body length, and one
//!   concrete piece of advice — shown on the game-over screen so
//!   the next run starts smarter than the last.
//!
//! The analysis is pure board geometry (no RNG), so seeded runs and
//! replays stay deterministic; the flood fill is capped relative to
//! body length so it stays cheap on huge boards.

use std::collections::{HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::snake::{Direction, Point};

/// Ticks between warning sounds/narration while danger persists.
pub const WARNING_COOLDOWN_TICKS: u32 = 90;
/// Ticks between graze awards, so one wall cannot be farmed.
pub const GRAZE_COOLDOWN_TICKS: u32 = 40;
/// Window in which chained grazes escalate the streak.
pub const GRAZE_STREAK_WINDOW_TICKS: u32 = 200;
/// Sustained ticks at Danger-or-worse that make an escape pay out.
pub const ESCAPE_MIN_TICKS: u32 = 10;
/// Points for escaping a sustained pocket.
pub const ESCAPE_POINTS: u32 = 15;
/// Retained danger-history samples for the autopsy sparkline.
pub const HISTORY_CAP: usize = 240;

/// How trapped the snake is right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DangerLevel {
    #[default]
    Calm,
    Alert,
    Danger,
    Critical,
    Doomed,
}

impl DangerLevel {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Calm => "Calm",
            Self::Alert => "Alert",
            Self::Danger => "Danger",
            Self::Critical => "Critical",
            Self::Doomed => "Doomed",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Calm => "·",
            Self::Alert => "!",
            Self::Danger => "⚠",
            Self::Critical => "‼",
            Self::Doomed => "☠",
        }
    }

    /// 0..=4 severity, for audio pitch / light color / sparkline.
    #[must_use]
    pub const fn severity(self) -> u8 {
        match self {
            Self::Calm => 0,
            Self::Alert => 1,
            Self::Danger => 2,
            Self::Critical => 3,
            Self::Doomed => 4,
        }
    }

    const fn from_score(score: f32) -> Self {
        if score >= 0.9 {
            Self::Doomed
        } else if score >= 0.7 {
            Self::Critical
        } else if score >= 0.45 {
            Self::Danger
        } else if score >= 0.2 {
            Self::Alert
        } else {
            Self::Calm
        }
    }
}

/// One tick's escape analysis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DangerAssessment {
    pub level: DangerLevel,
    /// 0.0 (open floor) ..= 1.0 (no way out).
    pub score: f32,
    /// Free cells reachable from the head (capped; see module docs).
    pub reachable: u32,
    /// True when the flood fill hit its cap: real space is larger.
    pub reachable_capped: bool,
    /// Non-lethal moves available next tick (reverse excluded).
    pub safe_moves: u8,
    /// Cells until a lethal cell straight ahead (capped at 12).
    pub ahead_clear: u8,
    /// A lethal cell sits alongside the head: graze territory.
    pub grazing: bool,
}

/// Events the game layer turns into score, sound, and juice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DangerEvent {
    /// Entered (or escalated within) Danger-or-worse.
    Warning { level: DangerLevel },
    /// Slid past a hazard and lived; chained grazes pay more.
    NearMiss { streak: u32, points: u32 },
    /// Escaped a sustained pocket back to Alert-or-better.
    Escaped { ticks_trapped: u32, points: u32 },
}

/// Why the last death happened, in numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeathAutopsy {
    pub cause: String,
    pub level: DangerLevel,
    pub tick: u32,
    /// Ticks between the board last being Calm and the death.
    pub ticks_since_safe: u32,
    /// How long the warning had been sounding before impact.
    pub warning_lead_ticks: u32,
    pub reachable: u32,
    pub body_len: u32,
    pub near_misses: u32,
    pub advice: String,
}

impl DeathAutopsy {
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        vec![
            format!(
                "Autopsy: {} at {} — escape space {} cells vs body {}",
                self.cause, self.level.name(), self.reachable, self.body_len
            ),
            format!(
                "Last safe {}t before death · warning lead {}t · grazes {}",
                self.ticks_since_safe, self.warning_lead_ticks, self.near_misses
            ),
            format!("Lesson: {}", self.advice),
        ]
    }
}

/// Board snapshot the analysis runs on. `blocked` holds every lethal
/// cell except the snake's own body (passed separately so the tail,
/// which vacates, can be treated as free).
pub struct DangerBoard<'a> {
    pub width: u16,
    pub height: u16,
    pub head: Point,
    pub direction: Direction,
    pub body: &'a VecDeque<Point>,
    pub blocked: &'a HashSet<Point>,
    pub wrap: bool,
}

const fn delta(direction: Direction) -> (i32, i32) {
    match direction {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    }
}

const fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::Up => Direction::Down,
        Direction::Down => Direction::Up,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    }
}

const fn perpendiculars(direction: Direction) -> [Direction; 2] {
    match direction {
        Direction::Up | Direction::Down => [Direction::Left, Direction::Right],
        Direction::Left | Direction::Right => [Direction::Up, Direction::Down],
    }
}

/// Run the escape analysis on one board snapshot.
#[must_use]
#[expect(clippy::too_many_lines, reason = "one analysis, kept together")]
pub fn assess(board: &DangerBoard<'_>) -> DangerAssessment {
    let body_len = board.body.len().max(1);
    // The tail cell vacates next move (unless growing), so it is an
    // escape route, not a wall. Every other body cell is lethal.
    let tail = board.body.back().copied();
    // Body lookup set built once: the flood fill asks per cell.
    let body_cells: HashSet<Point> = board.body.iter().copied().collect();
    let lethal = |point: Point| -> bool {
        if board.blocked.contains(&point) {
            return true;
        }
        point != board.head && Some(point) != tail && body_cells.contains(&point)
    };
    let step = |from: Point, direction: Direction| -> Option<Point> {
        let (dx, dy) = delta(direction);
        let (mut x, mut y) = (i32::from(from.x) + dx, i32::from(from.y) + dy);
        if board.wrap {
            x = x.rem_euclid(i32::from(board.width.max(1)));
            y = y.rem_euclid(i32::from(board.height.max(1)));
        } else if x <= 0
            || y <= 0
            || x >= i32::from(board.width) - 1
            || y >= i32::from(board.height) - 1
        {
            // The border ring is lethal in non-wrap modes.
            return None;
        }
        #[expect(
            clippy::cast_sign_loss,
            clippy::cast_possible_truncation,
            reason = "bounds-checked above"
        )]
        Some(Point {
            x: x as u16,
            y: y as u16,
        })
    };

    // Flood fill reachable free space, capped relative to body
    // length: past ~6x the body the exact number stops mattering.
    let cap = (body_len * 6).max(300);
    let mut seen: HashSet<Point> = HashSet::with_capacity(cap.min(1024));
    let mut queue: VecDeque<Point> = VecDeque::new();
    seen.insert(board.head);
    queue.push_back(board.head);
    let mut capped = false;
    while let Some(cell) = queue.pop_front() {
        if seen.len() >= cap {
            capped = true;
            break;
        }
        for direction in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(next) = step(cell, direction)
                && !lethal(next)
                && seen.insert(next)
            {
                queue.push_back(next);
            }
        }
    }
    #[expect(clippy::cast_possible_truncation, reason = "board cells fit u32")]
    let reachable = seen.len() as u32;

    let reverse = opposite(board.direction);
    let mut safe_moves = 0u8;
    for direction in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        if direction != reverse
            && let Some(next) = step(board.head, direction)
            && !lethal(next)
        {
            safe_moves += 1;
        }
    }

    let mut ahead_clear = 0u8;
    let mut cursor = board.head;
    while ahead_clear < 12 {
        match step(cursor, board.direction) {
            Some(next) if !lethal(next) => {
                ahead_clear += 1;
                cursor = next;
            }
            _ => break,
        }
    }

    // Only placed hazards count as a graze: hugging the border
    // ring is free and everywhere, and sliding alongside your own
    // body happens constantly in any coil — threading past a
    // wall/mine/rival is the skill being paid for. (Playtest:
    // counting body grazes paid 1363pts in one autopilot run,
    // dwarfing food; hazard-only grazes stay a bonus, not income.)
    let grazing = perpendiculars(board.direction).iter().any(|&side| {
        step(board.head, side).is_some_and(|cell| board.blocked.contains(&cell))
    });

    #[expect(clippy::cast_precision_loss, reason = "ratios, not exact counts")]
    let headroom = reachable as f32 / body_len as f32;
    // Piecewise: >=3x body of space is calm, 1x is a coin flip,
    // under 0.7x the pocket cannot hold the snake.
    let mut score = if headroom >= 3.0 {
        0.05
    } else if headroom >= 2.0 {
        (headroom - 2.0).mul_add(-0.2, 0.25)
    } else if headroom >= 1.2 {
        (headroom - 1.2).mul_add(-0.3125, 0.5)
    } else if headroom >= 0.7 {
        (headroom - 0.7).mul_add(-0.56, 0.78)
    } else {
        headroom.mul_add(-0.24, 0.95)
    };
    match safe_moves {
        0 => score = 1.0,
        1 => score += 0.25,
        _ => {}
    }
    match ahead_clear {
        0 => score += 0.3,
        1 => score += 0.15,
        _ => {}
    }
    let score = score.clamp(0.0, 1.0);

    DangerAssessment {
        level: DangerLevel::from_score(score),
        score,
        reachable,
        reachable_capped: capped,
        safe_moves,
        ahead_clear,
        grazing,
    }
}

/// Persistent Danger Sense state for one run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DangerSense {
    pub assessment: DangerAssessment,
    pub peak_level: DangerLevel,
    /// Total ticks spent at Danger-or-worse this run.
    pub ticks_in_danger: u32,
    pub warnings: u32,
    pub near_misses: u32,
    pub graze_streak: u32,
    pub best_graze_streak: u32,
    pub graze_points: u32,
    pub escapes: u32,
    pub deaths: u32,
    pub autopsy: Option<DeathAutopsy>,
    /// (tick, severity) samples for the autopsy sparkline.
    pub history: Vec<(u32, u8)>,
    last_safe_tick: u32,
    danger_since: Option<u32>,
    last_warning_tick: Option<u32>,
    graze_episode_ticks: u32,
    graze_episode_peak: DangerLevel,
    graze_clear_ticks: u32,
    last_graze_tick: Option<u32>,
}

impl DangerSense {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// After a respawn the board is safe again but the run's graze /
    /// escape / autopsy record stands.
    pub fn on_respawn(&mut self, tick: u32) {
        self.assessment = DangerAssessment::default();
        self.danger_since = None;
        self.graze_episode_ticks = 0;
        self.graze_clear_ticks = 0;
        self.last_safe_tick = tick;
        self.last_warning_tick = None;
    }

    /// Observe one tick; returns events for score/sound/juice.
    pub fn observe(&mut self, board: &DangerBoard<'_>, tick: u32) -> Vec<DangerEvent> {
        let previous = self.assessment.level;
        self.assessment = assess(board);
        let level = self.assessment.level;
        if level > self.peak_level {
            self.peak_level = level;
        }
        if level == DangerLevel::Calm {
            self.last_safe_tick = tick;
        }
        if self.history.last().map(|&(t, _)| t) != Some(tick) {
            self.history.push((tick, level.severity()));
            if self.history.len() > HISTORY_CAP {
                self.history.remove(0);
            }
        }

        let mut events = Vec::new();

        // Sustained-danger bookkeeping + escape payout.
        if level >= DangerLevel::Danger {
            self.ticks_in_danger += 1;
            self.danger_since.get_or_insert(tick);
            let entered = previous < DangerLevel::Danger;
            let escalated = level > previous && previous >= DangerLevel::Danger;
            let cooldown_done = self
                .last_warning_tick
                .is_none_or(|last| tick.saturating_sub(last) >= WARNING_COOLDOWN_TICKS);
            if (entered || escalated || cooldown_done)
                && (cooldown_done || level == DangerLevel::Doomed)
            {
                self.warnings += 1;
                self.last_warning_tick = Some(tick);
                events.push(DangerEvent::Warning { level });
            }
        } else if let Some(since) = self.danger_since.take() {
            let trapped = tick.saturating_sub(since);
            if trapped >= ESCAPE_MIN_TICKS && level <= DangerLevel::Alert {
                self.escapes += 1;
                self.graze_points += ESCAPE_POINTS;
                events.push(DangerEvent::Escaped {
                    ticks_trapped: trapped,
                    points: ESCAPE_POINTS,
                });
            }
        }

        // Graze episodes: alongside a hazard, then clear of it alive.
        if self.assessment.grazing {
            self.graze_episode_ticks += 1;
            if level > self.graze_episode_peak {
                self.graze_episode_peak = level;
            }
            self.graze_clear_ticks = 0;
        } else if self.graze_episode_ticks > 0 {
            self.graze_clear_ticks += 1;
            if self.graze_clear_ticks >= 2 {
                let episode = self.graze_episode_ticks;
                let peak = self.graze_episode_peak;
                self.graze_episode_ticks = 0;
                self.graze_episode_peak = DangerLevel::Calm;
                self.graze_clear_ticks = 0;
                let cooldown_done = self
                    .last_graze_tick
                    .is_none_or(|last| tick.saturating_sub(last) >= GRAZE_COOLDOWN_TICKS);
                if (episode >= 2 || peak >= DangerLevel::Alert) && cooldown_done {
                    let chained = self.last_graze_tick.is_some_and(|last| {
                        tick.saturating_sub(last) <= GRAZE_STREAK_WINDOW_TICKS
                    });
                    self.graze_streak = if chained { self.graze_streak + 1 } else { 1 };
                    self.best_graze_streak = self.best_graze_streak.max(self.graze_streak);
                    let points = 3 + self.graze_streak.min(7);
                    self.near_misses += 1;
                    self.graze_points += points;
                    self.last_graze_tick = Some(tick);
                    events.push(DangerEvent::NearMiss {
                        streak: self.graze_streak,
                        points,
                    });
                }
            }
        }
        events
    }

    /// Record a death and produce its autopsy.
    pub fn on_death(&mut self, cause: &str, tick: u32, body_len: u32) -> DeathAutopsy {
        self.deaths += 1;
        let assessment = self.assessment;
        // Death-cause attribution: when the collision site recorded
        // what actually killed the snake, the autopsy advises on
        // that instead of guessing from geometry alone.
        let advice = if let Some(cause) = super::death_cause::DeathCause::from_label(cause) {
            cause.advice()
        } else if assessment.reachable < body_len {
            "that pocket was smaller than your body — check the escape space before entering"
        } else if assessment.safe_moves == 0 {
            "every exit was already closed a turn earlier — turn while two moves remain"
        } else if assessment.ahead_clear == 0 {
            "the wall ahead was visible — the warning glyph means turn now, not next tick"
        } else if self.danger_since.is_some() {
            "you stayed in Danger too long — leave the pocket before chasing one more pickup"
        } else {
            "a sudden hazard — grazes pay, but only with an exit already chosen"
        };
        let autopsy = DeathAutopsy {
            cause: cause.to_string(),
            level: assessment.level,
            tick,
            ticks_since_safe: tick.saturating_sub(self.last_safe_tick),
            warning_lead_ticks: self
                .danger_since
                .map_or(0, |since| tick.saturating_sub(since)),
            reachable: assessment.reachable,
            body_len,
            near_misses: self.near_misses,
            advice: advice.to_string(),
        };
        self.autopsy = Some(autopsy.clone());
        self.danger_since = None;
        self.graze_episode_ticks = 0;
        autopsy
    }

    /// HUD warning, shown only when there is something to warn about
    /// (or a graze streak worth protecting).
    #[must_use]
    pub fn hud_label(&self) -> Option<String> {
        let level = self.assessment.level;
        if level >= DangerLevel::Alert {
            let space = if self.assessment.reachable_capped {
                format!("{}+", self.assessment.reachable)
            } else {
                self.assessment.reachable.to_string()
            };
            Some(format!(
                "{} {} escape {space} · exits {} · graze x{}",
                level.glyph(),
                level.name().to_uppercase(),
                self.assessment.safe_moves,
                self.graze_streak
            ))
        } else if self.graze_streak >= 2 {
            Some(format!("✦ graze streak x{}", self.graze_streak))
        } else {
            None
        }
    }

    /// Danger history as a sparkline, oldest to newest.
    #[must_use]
    pub fn sparkline(&self) -> String {
        const BARS: [char; 5] = ['▁', '▂', '▄', '▆', '█'];
        self.history
            .iter()
            .map(|&(_, severity)| BARS[usize::from(severity.min(4))])
            .collect()
    }

    /// Game-over lines: autopsy first, then the run's risk record.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(autopsy) = &self.autopsy {
            lines.extend(autopsy.lines());
        }
        if self.near_misses > 0 || self.escapes > 0 || self.ticks_in_danger > 0 {
            lines.push(format!(
                "Danger Sense: grazes {} (best streak x{}, {}pts) · escapes {} · {}t in danger · peak {}",
                self.near_misses,
                self.best_graze_streak,
                self.graze_points,
                self.escapes,
                self.ticks_in_danger,
                self.peak_level.name()
            ));
            let spark = self.sparkline();
            if !spark.is_empty() {
                lines.push(format!("Danger trace: {spark}"));
            }
        }
        lines
    }
}
