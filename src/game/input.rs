//! Input Engine: the turn buffer stops eating your inputs in
//! silence.
//!
//! Playtest evidence (2026-12-28, scripted presses against the
//! pre-engine build): the direction queue capped at 2 and every
//! further press inside the same tick was dropped with no
//! feedback at all — a burst of 6 legal alternating turns in one
//! tick accepted 2 and silently ate 4. Same-direction and
//! opposite presses were likewise swallowed without a trace, the
//! player could not see which turns were queued, and nothing
//! measured how long a press waited before the snake obeyed it.
//! At Insane/GodMode tick rates (60 ms, floor 30 ms) a human
//! double- or triple-turn to thread a gap routinely outruns a
//! 2-deep buffer, so the game felt like it ignored the keyboard
//! exactly when precision mattered most.
//!
//! The Input Engine owns the player's turn buffer policy:
//!
//! * **Deeper buffer** — up to [`MAX_BUFFERED_TURNS`] queued
//!   turns, so a fast triple-turn inside one tick lands whole.
//! * **No silent drops** — every press is accounted as accepted
//!   or rejected with a reason ([`RejectReason`]); a rejection
//!   flashes on the board at the head for a few ticks and bumps
//!   the HUD segment to High priority, so "the game ignored me"
//!   becomes "the buffer was full / that was a reversal".
//! * **Intent preview** — the queued turns are projected onto
//!   the board as fading arrows along the exact cells the head
//!   will visit, ending in a straight-ahead ghost cell; a
//!   projection that runs into a wall is marked blocked. What
//!   you queued is what you see.
//! * **Stale expiry** — a turn queued more than
//!   [`STALE_AFTER_TICKS`] ticks ago (death countdown, long
//!   pause-adjacent stalls, scripted bursts) expires instead of
//!   firing ancient intent into a changed board.
//! * **Latency accounting** — press→applied wait in ticks is
//!   totalled and peaked, reported on the game-over summary, so
//!   control feel is measured, not vibed.
//!
//! The snake's `direction_queue` stays the authoritative storage
//! (autopilot, reflex, save/load, and the Academy all read it);
//! the engine keeps parallel press metadata and resyncs whenever
//! the queue is cleared elsewhere (death, reflex dodge, reset).
//! No RNG is touched: seeded runs stay seeded, only the hands
//! get heard.

use std::collections::VecDeque;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::snake::{Direction, Point};

/// How many turns may be queued ahead of the snake. Was 2, which
/// ate fast triple-turns whole; 4 covers a full thread-the-gap
/// sequence (turn, turn, turn, straighten) inside one tick.
pub const MAX_BUFFERED_TURNS: usize = 4;

/// A queued turn older than this many ticks is stale intent and
/// expires rather than firing into a board that has moved on.
pub const STALE_AFTER_TICKS: u64 = 16;

/// How long a rejected press flashes at the head, in ticks.
pub const REJECT_FLASH_TICKS: u64 = 6;

/// Why a press did not enter the buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RejectReason {
    /// The buffer already holds [`MAX_BUFFERED_TURNS`] turns.
    BufferFull,
    /// A 180° reversal of the effective direction (would be
    /// instant self-collision); the queue refuses it by design.
    Opposite,
    /// Already heading (or already queued to head) that way.
    SameDirection,
}

impl RejectReason {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::BufferFull => "buffer full",
            Self::Opposite => "reversal refused",
            Self::SameDirection => "already heading there",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::BufferFull => '▦',
            Self::Opposite => '↩',
            Self::SameDirection => '≡',
        }
    }
}

/// What happened to one press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferOutcome {
    /// Entered the buffer. `buffered` is true when another turn
    /// was already queued ahead of it (a double-turn).
    Accepted { buffered: bool },
    /// Refused, with the reason the player gets shown.
    Rejected(RejectReason),
}

/// One queued turn and the tick it was pressed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedTurn {
    pub dir: Direction,
    pub pressed_tick: u64,
}

/// One projected cell of the intent preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviewCell {
    pub point: Point,
    /// Direction of travel into this cell (the arrow to draw).
    pub dir: Direction,
    /// 0 = the very next cell the head enters; grows with depth.
    pub depth: usize,
    /// True for the final straight-ahead ghost cell (not a
    /// queued turn, just where momentum carries the head).
    pub ghost: bool,
    /// True when the step after this cell would leave the board
    /// (non-wrap): the projection ends against a wall.
    pub blocked_next: bool,
}

/// Arrow glyph for a direction, shared by preview and HUD.
#[must_use]
pub const fn arrow(dir: Direction) -> char {
    match dir {
        Direction::Up => '↑',
        Direction::Down => '↓',
        Direction::Left => '←',
        Direction::Right => '→',
    }
}

/// The player's turn-buffer governor: policy, feedback, stats.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InputEngine {
    /// Press metadata parallel to `snake.direction_queue`.
    entries: VecDeque<QueuedTurn>,
    pub pressed: u32,
    pub accepted: u32,
    pub applied: u32,
    pub rejected_full: u32,
    pub rejected_opposite: u32,
    pub rejected_same: u32,
    pub expired: u32,
    /// Accepted turns that queued behind another turn.
    pub buffered_turns: u32,
    pub peak_buffer: usize,
    latency_total: u64,
    pub latency_max: u64,
    last_reject: Option<(RejectReason, Direction, u64)>,
}

impl InputEngine {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Drop press metadata when the queue was cleared elsewhere
    /// (death, reflex, reset) so stats never describe ghosts.
    fn resync(&mut self, queue_len: usize) {
        if self.entries.len() != queue_len {
            self.entries.clear();
        }
    }

    /// Offer one press to the buffer. `current_dir` is the
    /// snake's live direction, `queue_len` the authoritative
    /// queue length before this press. On `Accepted` the caller
    /// pushes `dir` onto `snake.direction_queue`.
    pub fn offer(
        &mut self,
        dir: Direction,
        current_dir: Direction,
        queue_len: usize,
        tick: u64,
    ) -> OfferOutcome {
        self.resync(queue_len);
        self.pressed += 1;
        let effective = self.entries.back().map_or(current_dir, |turn| turn.dir);
        let reject = if queue_len >= MAX_BUFFERED_TURNS {
            Some(RejectReason::BufferFull)
        } else if dir == effective {
            Some(RejectReason::SameDirection)
        } else if dir.is_opposite(effective) {
            Some(RejectReason::Opposite)
        } else {
            None
        };
        if let Some(reason) = reject {
            match reason {
                RejectReason::BufferFull => self.rejected_full += 1,
                RejectReason::Opposite => self.rejected_opposite += 1,
                RejectReason::SameDirection => self.rejected_same += 1,
            }
            self.last_reject = Some((reason, dir, tick));
            return OfferOutcome::Rejected(reason);
        }
        let buffered = queue_len > 0;
        if buffered {
            self.buffered_turns += 1;
        }
        self.entries.push_back(QueuedTurn {
            dir,
            pressed_tick: tick,
        });
        self.accepted += 1;
        self.peak_buffer = self.peak_buffer.max(queue_len + 1);
        OfferOutcome::Accepted { buffered }
    }

    /// The front queued turn is about to be applied this tick:
    /// record its press→applied latency. Returns false when the
    /// metadata had desynced (queue cleared elsewhere) and was
    /// resynced instead.
    pub fn note_applied(&mut self, dir: Direction, tick: u64) -> bool {
        match self.entries.front() {
            Some(turn) if turn.dir == dir => {
                let latency = tick.saturating_sub(turn.pressed_tick);
                self.latency_total += latency;
                self.latency_max = self.latency_max.max(latency);
                self.applied += 1;
                self.entries.pop_front();
                true
            },
            _ => {
                self.entries.clear();
                false
            },
        }
    }

    /// True when the front entry is stale at `tick` and must
    /// expire (caller pops the authoritative queue in step).
    #[must_use]
    pub fn front_is_stale(&self, tick: u64) -> bool {
        self.entries
            .front()
            .is_some_and(|turn| tick.saturating_sub(turn.pressed_tick) > STALE_AFTER_TICKS)
    }

    /// Expire the front entry (paired with a queue pop).
    pub fn note_expired(&mut self) {
        if self.entries.pop_front().is_some() {
            self.expired += 1;
        }
    }

    /// Total rejected presses, all reasons.
    #[must_use]
    pub const fn rejected(&self) -> u32 {
        self.rejected_full + self.rejected_opposite + self.rejected_same
    }

    /// Mean press→applied latency in ticks over applied turns.
    #[must_use]
    pub fn mean_latency(&self) -> f64 {
        if self.applied == 0 {
            0.0
        } else {
            #[expect(
                clippy::cast_precision_loss,
                reason = "tick totals stay far below f64 integer precision"
            )]
            {
                self.latency_total as f64 / f64::from(self.applied)
            }
        }
    }

    /// The rejection still flashing at `tick`, if any: reason
    /// and the direction the press wanted.
    #[must_use]
    pub fn active_reject(&self, tick: u64) -> Option<(RejectReason, Direction)> {
        self.last_reject.and_then(|(reason, dir, at)| {
            (tick.saturating_sub(at) < REJECT_FLASH_TICKS).then_some((reason, dir))
        })
    }

    /// Project the queued turns onto the board: the exact cells
    /// the head will visit, one arrow per queued turn plus a
    /// straight-ahead ghost cell. Stops at the board edge in
    /// non-wrap mode, marking the last cell `blocked_next`.
    #[must_use]
    pub fn preview(
        head: Point,
        current_dir: Direction,
        queue: &VecDeque<Direction>,
        width: u16,
        height: u16,
        wrap_mode: bool,
    ) -> Vec<PreviewCell> {
        let mut cells = Vec::with_capacity(queue.len() + 1);
        let mut pos = head;
        let mut dir = current_dir;
        for (depth, queued) in queue.iter().enumerate() {
            dir = *queued;
            if let Some(next) = step(pos, dir, width, height, wrap_mode) {
                pos = next;
                cells.push(PreviewCell {
                    point: pos,
                    dir,
                    depth,
                    ghost: false,
                    blocked_next: false,
                });
            } else {
                if let Some(last) = cells.last_mut() {
                    last.blocked_next = true;
                }
                return cells;
            }
        }
        // Straight-ahead ghost: where momentum carries the head
        // after the last queued turn (or immediately, unqueued).
        if let Some(next) = step(pos, dir, width, height, wrap_mode) {
            cells.push(PreviewCell {
                point: next,
                dir,
                depth: queue.len(),
                ghost: true,
                blocked_next: step(next, dir, width, height, wrap_mode).is_none(),
            });
        } else if let Some(last) = cells.last_mut() {
            last.blocked_next = true;
        }
        cells
    }

    /// HUD strip label: buffer depth as pips, queued arrows,
    /// drops. Empty until the first press so a fresh run's strip
    /// is not taxed for a system the player has not touched yet —
    /// the preview arrows teach it on the board instead.
    #[must_use]
    pub fn hud_label(&self, queue: &VecDeque<Direction>, tick: u64) -> String {
        if self.pressed == 0 {
            return String::new();
        }
        let mut pips = String::new();
        for slot in 0..MAX_BUFFERED_TURNS {
            pips.push(if slot < queue.len() { '▰' } else { '▱' });
        }
        let arrows: String = queue.iter().map(|dir| arrow(*dir)).collect();
        let mut label = format!("⌨ {pips}");
        if !arrows.is_empty() {
            let _ = write!(label, " {arrows}");
        }
        if let Some((reason, _)) = self.active_reject(tick) {
            let _ = write!(label, " {} {}", reason.glyph(), reason.label());
        } else if self.rejected() > 0 {
            let _ = write!(label, " · {} dropped", self.rejected());
        }
        label
    }

    /// Hands rank from accepted volume and drop share.
    #[must_use]
    pub fn rank(&self) -> &'static str {
        if self.accepted == 0 {
            return "Untouched Keys";
        }
        let drop_share = if self.pressed == 0 {
            0.0
        } else {
            f64::from(self.rejected()) / f64::from(self.pressed)
        };
        match (self.accepted, drop_share) {
            (400.., share) if share < 0.05 => "Frame-Perfect Hands",
            (200.., share) if share < 0.10 => "Buffer Whisperer",
            (80.., _) => "Double-Turn Regular",
            (20.., _) => "Finding the Keys",
            _ => "Warming Up",
        }
    }

    /// Game-over summary lines (empty if never pressed).
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.pressed == 0 {
            return Vec::new();
        }
        vec![format!(
            "⌨ Input: {} presses, {} landed ({} buffered), {} dropped \
             ({} full · {} reversal · {} same), {} expired, \
             latency avg {:.1}t max {}t — {}",
            self.pressed,
            self.applied,
            self.buffered_turns,
            self.rejected(),
            self.rejected_full,
            self.rejected_opposite,
            self.rejected_same,
            self.expired,
            self.mean_latency(),
            self.latency_max,
            self.rank(),
        )]
    }
}

/// One step from `pos` in `dir`, honouring wrap; `None` when the
/// step would leave a non-wrapping board.
fn step(pos: Point, dir: Direction, width: u16, height: u16, wrap_mode: bool) -> Option<Point> {
    let (dx, dy): (i32, i32) = match dir {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    };
    let x = i32::from(pos.x) + dx;
    let y = i32::from(pos.y) + dy;
    if wrap_mode {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "rem_euclid keeps the result inside the board"
        )]
        return Some(Point {
            x: x.rem_euclid(i32::from(width)) as u16,
            y: y.rem_euclid(i32::from(height)) as u16,
        });
    }
    if x < 0 || y < 0 || x >= i32::from(width) || y >= i32::from(height) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "bounds-checked above"
    )]
    Some(Point {
        x: x as u16,
        y: y as u16,
    })
}
