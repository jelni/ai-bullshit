//! Focus HUD: the status strip shows what matters now, not everything.
//!
//! Every vertical subsystem shipped this week added its own label to
//! the status strip — combo, arena, ghost, contracts, rivals,
//! expedition, danger, momentum, forage, remnant, coilcraft, academy,
//! biome, seed, vision, plus the Decision Deck hand. Concatenated
//! with ` | ` the strip runs to several hundred columns on a 40-wide
//! board in an 80-column terminal: it wraps over the board, and the
//! one label that can save your life (Danger Sense at Critical, a
//! Golden card about to go Stale, your Heart shard fading) sits
//! buried mid-sentence where no eye lands in time.
//!
//! This subsystem replaces concatenation with editing:
//!
//! * Every subsystem label becomes a **segment** with a live
//!   **priority** derived from game state: Urgent (act now or lose
//!   something), High (a decision is live), Normal, Low (ambient).
//!   The same label changes priority as the run changes — a deck
//!   hand is Normal, a Golden card in it is Urgent.
//! * **Focus mode** (default) lays segments out inside a column
//!   budget over a two-line strip block: Urgent/High are pinned
//!   first, Normal/Low rotate
//!   through the remaining space every [`HUD_ROTATE_TICKS`] ticks so
//!   everything surfaces over time, and whatever is currently hidden
//!   is counted in a `+N more (Tab)` tail instead of wrapping.
//!   Urgent segments are never silently dropped: if one cannot fit
//!   whole it is truncated with `…`, keeping its signal visible.
//! * **What changed surfaces first.** With ~80 live segments the
//!   rotating window alone takes thousands of ticks to come back
//!   around, so a segment whose *state* just changed (its text
//!   fingerprint — digits and meter bars collapsed, so ticking
//!   countdowns do not count) jumps the queue for
//!   [`HUD_FRESH_TICKS`] ticks, marked `✦`, newest first, capped
//!   at [`HUD_FRESH_SLOTS`] so rotation is never fully starved.
//!   The first observation of a run is a baseline, not a flood.
//! * **Tab** cycles Focus -> Full -> Minimal. Full is the old
//!   everything-at-once strip for players who want it; Minimal shows
//!   Urgent only, for a clean board. The mode persists in
//!   save/history, and cycling is narrated + sounded like every
//!   other subsystem moment.
//!
//! Pure layout arithmetic, no RNG: seeded runs stay seeded, and the
//! same segments at the same tick always lay out identically in the
//! terminal, on the web, and in the playtest harness.

use serde::{Deserialize, Serialize};

use super::{DeckTier, ForageStage, Game, RemnantKind};
use crate::audio::AudioEvent;

/// Ticks each rotation window of Normal/Low segments stays up.
pub const HUD_ROTATE_TICKS: u64 = 40;
/// Default column budget for the segment strip (an 80-col terminal
/// minus the core score line's share is handled by the frontend,
/// which passes its real budget; this is the playtest standard).
pub const HUD_DEFAULT_BUDGET: usize = 80;
/// Narrowest budget the layout will honour; below this even one
/// truncated Urgent segment stops being readable.
pub const HUD_MIN_BUDGET: usize = 24;
/// Columns reserved for the `+N more (Tab)` tail when hiding.
/// Sized for a two-digit hidden count: ` | +10 more (Tab)` is
/// 18 columns (the Terrain segment pushed hiding into double
/// digits and the strip overflowed its budget by the digit).
const HUD_TAIL_RESERVE: usize = 19;
/// Ticks a just-changed segment stays fresh and queue-jumping.
pub const HUD_FRESH_TICKS: u64 = 120;
/// Most fresh segments that may jump the queue at once.
pub const HUD_FRESH_SLOTS: usize = 3;
/// Marker prefixed to a fresh segment in the strip.
pub const HUD_FRESH_MARK: &str = "✦ ";
/// Separator between segments in the strip.
const HUD_SEPARATOR: &str = " | ";

/// How much of the strip the player wants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HudMode {
    /// Urgent/High pinned, the rest rotating inside the budget.
    #[default]
    Focus,
    /// Every segment, concatenated — the pre-Focus strip.
    Full,
    /// Urgent segments only; a clean board.
    Minimal,
}

impl HudMode {
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Focus => Self::Full,
            Self::Full => Self::Minimal,
            Self::Minimal => Self::Focus,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Focus => "Focus",
            Self::Full => "Full",
            Self::Minimal => "Minimal",
        }
    }

    /// Audio mode code (see `AudioEvent::HudFocus`).
    #[must_use]
    pub const fn audio_code(self) -> u8 {
        match self {
            Self::Focus => 0,
            Self::Full => 1,
            Self::Minimal => 2,
        }
    }
}

/// How badly a segment needs the player's eyes right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HudPriority {
    /// Ambient context (seed, biome, vision mode).
    Low,
    /// Live state worth a glance (rivals, ghost pace, forage).
    Normal,
    /// A decision is live (contract deadline, exhausted sprint).
    High,
    /// Act now or lose something (Critical danger, Golden card,
    /// fading Heart shard).
    Urgent,
}

impl HudPriority {
    /// Pinned segments never rotate away in Focus mode. Only
    /// Urgent pins: pinning High as well starved the rotating
    /// window entirely in playtest layouts (urgent + high labels
    /// alone exceed the two-line strip), so High leads the
    /// rotating queue instead.
    #[must_use]
    pub const fn pinned(self) -> bool {
        matches!(self, Self::Urgent)
    }
}

/// One subsystem label competing for strip space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudSegment {
    /// Stable subsystem key (`"danger"`, `"deck"`, ...), for
    /// playtest accounting and tests.
    pub key: &'static str,
    pub text: String,
    pub priority: HudPriority,
}

impl HudSegment {
    #[must_use]
    pub const fn new(key: &'static str, text: String, priority: HudPriority) -> Self {
        Self {
            key,
            text,
            priority,
        }
    }

    #[must_use]
    pub fn width(&self) -> usize {
        display_width(&self.text)
    }
}

/// The result of laying segments out inside a budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudLayout {
    /// The strip text to draw, lines joined with `\n` (may be empty).
    pub text: String,
    /// Individual strip lines, each within budget (Focus/Minimal).
    pub lines: Vec<String>,
    /// Keys of segments shown whole or truncated, in placement order.
    pub shown: Vec<&'static str>,
    /// Keys of segments currently hidden behind the tail count.
    pub hidden: Vec<&'static str>,
    /// Fresh (just-changed) segments shown, newest first.
    pub fresh: Vec<&'static str>,
    /// Urgent segments that existed / that made the strip.
    pub urgent_total: usize,
    pub urgent_shown: usize,
    /// Width the old concatenation would have taken.
    pub raw_width: usize,
    /// The budget this layout was given.
    pub budget: usize,
}

impl HudLayout {
    /// Widest line, in columns.
    #[must_use]
    pub fn width(&self) -> usize {
        self.lines.iter().map(|l| display_width(l)).max().unwrap_or(0)
    }

    /// True when the strip fits its budget (Full mode aside).
    #[must_use]
    pub fn fits(&self) -> bool {
        self.width() <= self.budget
    }
}

/// Approximate terminal column width.
///
/// Wide emoji/presentation codepoints count 2, combining and
/// variation marks count 0, the rest count 1. Good enough for
/// budgeting; exactness lives in the terminal, and the budget
/// keeps slack for it.
#[must_use]
pub fn display_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

const fn char_width(c: char) -> usize {
    match c as u32 {
        // Combining marks, variation selectors, zero-width joiner.
        0x300..=0x36F | 0xFE00..=0xFE0F | 0x200D => 0,
        // Emoji and wide presentation ranges used by subsystem labels.
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF => 2,
        _ => 1,
    }
}

/// Truncate to at most `budget` columns, marking the cut with `…`.
#[must_use]
pub fn truncate_to_width(text: &str, budget: usize) -> String {
    if display_width(text) <= budget {
        return text.to_string();
    }
    if budget == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0usize;
    for c in text.chars() {
        let w = char_width(c);
        if used + w + 1 > budget {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

/// A segment's state fingerprint: its text with digit runs and
/// meter-bar runs collapsed, so `42t` -> `41t` and a draining bar
/// are the same state, while `ripe` -> `rotting` is a change.
#[must_use]
pub fn hud_fingerprint(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last_was_digit = false;
    let mut last_was_bar = false;
    for c in text.chars() {
        if c.is_ascii_digit() {
            if !last_was_digit {
                out.push('#');
            }
            last_was_digit = true;
            last_was_bar = false;
        } else if matches!(c, '▰' | '▱' | '▓' | '▒' | '░') {
            if !last_was_bar {
                out.push('▰');
            }
            last_was_bar = true;
            last_was_digit = false;
        } else {
            out.push(c);
            last_was_digit = false;
            last_was_bar = false;
        }
    }
    out
}

/// Last observed state of one segment, for freshness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HudChange {
    pub key: String,
    pub fingerprint: String,
    pub changed_tick: u64,
}

/// Focus HUD state: the player's mode plus run statistics proving
/// the strip stayed readable (reported at game over and in the
/// playtest harness).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HudFocus {
    pub mode: HudMode,
    /// Layouts produced this run.
    pub frames: u64,
    /// Frames where the raw concatenation exceeded the budget.
    pub overflow_frames: u64,
    /// Frames with at least one Urgent segment live.
    pub urgent_frames: u64,
    /// Urgent segments shown / that existed, across all frames.
    pub urgent_shown_total: u64,
    pub urgent_total_total: u64,
    /// Widest raw concatenation seen, in columns.
    pub peak_raw_width: usize,
    /// Segments hidden behind the tail, summed over frames.
    pub hidden_total: u64,
    /// Mode cycles this run.
    pub mode_cycles: u32,
    /// Per-segment last state, for what-changed freshness.
    #[serde(default)]
    pub changes: Vec<HudChange>,
    /// Fresh segments shown, summed over frames.
    #[serde(default)]
    pub fresh_shown_total: u64,
}

impl HudFocus {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// New run: statistics reset, the player's mode preference stays.
    pub fn reset(&mut self) {
        let mode = self.mode;
        *self = Self::default();
        self.mode = mode;
    }

    pub const fn cycle_mode(&mut self) -> HudMode {
        self.mode = self.mode.cycle();
        self.mode_cycles += 1;
        self.mode
    }

    /// Record segment states at `tick`; a fingerprint change (or a
    /// segment appearing after the baseline) stamps it fresh.
    pub fn observe(&mut self, segments: &[HudSegment], tick: u64) {
        let baseline = self.changes.is_empty();
        self.changes
            .retain(|c| segments.iter().any(|s| s.key == c.key));
        for segment in segments {
            let fingerprint = hud_fingerprint(&segment.text);
            match self.changes.iter_mut().find(|c| c.key == segment.key) {
                Some(change) => {
                    if change.fingerprint != fingerprint {
                        change.fingerprint = fingerprint;
                        change.changed_tick = tick;
                    }
                }
                None => self.changes.push(HudChange {
                    key: segment.key.to_string(),
                    fingerprint,
                    // Baseline stamps use a sentinel future tick so
                    // they are never fresh, even at tick 0.
                    changed_tick: if baseline { u64::MAX } else { tick },
                }),
            }
        }
    }

    /// Keys fresh at `tick`, newest first, capped at the slot limit.
    #[must_use]
    pub fn fresh_keys(&self, tick: u64) -> Vec<&str> {
        let mut fresh: Vec<&HudChange> = self
            .changes
            .iter()
            .filter(|c| {
                c.changed_tick <= tick && tick - c.changed_tick <= HUD_FRESH_TICKS
            })
            .collect();
        fresh.sort_by_key(|c| std::cmp::Reverse(c.changed_tick));
        fresh.truncate(HUD_FRESH_SLOTS);
        fresh.iter().map(|c| c.key.as_str()).collect()
    }

    /// Lay `segments` out for display using recorded freshness,
    /// without observing or recording statistics (frontends redraw
    /// many times per tick; [`Self::layout`] is the per-tick path).
    #[must_use]
    pub fn layout_for_display(
        &self,
        segments: &[HudSegment],
        budget: usize,
        tick: u64,
    ) -> HudLayout {
        Self::layout_with_fresh(self.mode, segments, budget, tick, &self.fresh_keys(tick))
    }

    /// Lay `segments` out inside `budget` columns at `tick`,
    /// recording run statistics.
    pub fn layout(&mut self, segments: &[HudSegment], budget: usize, tick: u64) -> HudLayout {
        self.observe(segments, tick);
        let layout = self.layout_for_display(segments, budget, tick);
        self.fresh_shown_total += layout.fresh.len() as u64;
        self.frames += 1;
        if layout.raw_width > layout.budget {
            self.overflow_frames += 1;
        }
        if layout.urgent_total > 0 {
            self.urgent_frames += 1;
        }
        self.urgent_shown_total += layout.urgent_shown as u64;
        self.urgent_total_total += layout.urgent_total as u64;
        self.peak_raw_width = self.peak_raw_width.max(layout.raw_width);
        self.hidden_total += layout.hidden.len() as u64;
        layout
    }

    /// The layout itself, without statistics — frontends that redraw
    /// many times per tick and tests use this; [`Self::layout`] is
    /// the once-per-tick accounting path.
    #[must_use]
    pub fn layout_pure(
        mode: HudMode,
        segments: &[HudSegment],
        budget: usize,
        tick: u64,
    ) -> HudLayout {
        Self::layout_with_fresh(mode, segments, budget, tick, &[])
    }

    /// The layout itself, with `fresh` keys (newest first) jumping
    /// the rotating queue in Focus mode.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one layout algorithm, kept together")]
    pub fn layout_with_fresh(
        mode: HudMode,
        segments: &[HudSegment],
        budget: usize,
        tick: u64,
        fresh: &[&str],
    ) -> HudLayout {
        let budget = budget.max(HUD_MIN_BUDGET);
        let raw_width = segments
            .iter()
            .map(HudSegment::width)
            .sum::<usize>()
            .saturating_add(
                segments.len().saturating_sub(1) * display_width(HUD_SEPARATOR),
            );
        let urgent_total = segments
            .iter()
            .filter(|s| s.priority == HudPriority::Urgent)
            .count();
        let mut layout = HudLayout {
            text: String::new(),
            lines: Vec::new(),
            shown: Vec::new(),
            hidden: Vec::new(),
            fresh: Vec::new(),
            urgent_total,
            urgent_shown: 0,
            raw_width,
            budget,
        };
        if segments.is_empty() {
            return layout;
        }
        if mode == HudMode::Full {
            layout.text = segments
                .iter()
                .map(|s| s.text.as_str())
                .collect::<Vec<_>>()
                .join(HUD_SEPARATOR);
            layout.shown = segments.iter().map(|s| s.key).collect();
            layout.urgent_shown = urgent_total;
            layout.lines = vec![layout.text.clone()];
            return layout;
        }

        // Two-line strip block. The last line reserves room for the
        // "+N more (Tab)" tail when hiding is going to happen.
        let max_lines = 2usize;
        let tail_reserve = if budget >= 48 { HUD_TAIL_RESERVE } else { 8 };
        let line_budget = |line: usize| -> usize {
            if raw_width > budget && line + 1 == max_lines {
                budget.saturating_sub(tail_reserve)
            } else {
                budget
            }
        };

        // Draw order: pinned first (Urgent before High, stable within
        // a priority), then the rotating window of the rest.
        let mut pinned: Vec<&HudSegment> = segments
            .iter()
            .filter(|s| s.priority.pinned())
            .collect();
        pinned.sort_by_key(|s| std::cmp::Reverse(s.priority));
        let mut rotating: Vec<&HudSegment> = segments
            .iter()
            .filter(|s| !s.priority.pinned())
            .collect();
        rotating.sort_by_key(|s| std::cmp::Reverse(s.priority));
        let rotation = if rotating.is_empty() {
            0
        } else {
            usize::try_from(tick / HUD_ROTATE_TICKS).unwrap_or(0) % rotating.len()
        };

        let mut lines: Vec<Vec<String>> = vec![Vec::new()];
        let mut used: Vec<usize> = vec![0];
        let try_place = |segment: &HudSegment,
                             truncate_if_needed: bool,
                             lines: &mut Vec<Vec<String>>,
                             used: &mut Vec<usize>,
                             layout: &mut HudLayout|
         -> bool {
            let width = segment.width();
            for line in 0..max_lines {
                if line >= lines.len() {
                    lines.push(Vec::new());
                    used.push(0);
                }
                let separator = if lines[line].is_empty() {
                    0
                } else {
                    display_width(HUD_SEPARATOR)
                };
                if used[line] + separator + width <= line_budget(line) {
                    lines[line].push(segment.text.clone());
                    used[line] += separator + width;
                    layout.shown.push(segment.key);
                    if segment.priority == HudPriority::Urgent {
                        layout.urgent_shown += 1;
                    }
                    return true;
                }
            }
            // Urgent is never silently dropped, and the head of
            // the rotation window must surface even when its label
            // is wider than every remaining gap (coilcraft's verb
            // strip is 42 columns): truncate into whatever room
            // the last line has left, if a readable stub fits.
            if truncate_if_needed {
                let line = max_lines - 1;
                let separator = if lines[line].is_empty() {
                    0
                } else {
                    display_width(HUD_SEPARATOR)
                };
                let room = line_budget(line).saturating_sub(used[line] + separator);
                if room >= 10 {
                    let stub = truncate_to_width(&segment.text, room);
                    used[line] += separator + display_width(&stub);
                    lines[line].push(stub);
                    layout.shown.push(segment.key);
                    if segment.priority == HudPriority::Urgent {
                        layout.urgent_shown += 1;
                    }
                    return true;
                }
            }
            layout.hidden.push(segment.key);
            false
        };

        for segment in &pinned {
            if mode == HudMode::Minimal && segment.priority != HudPriority::Urgent {
                layout.hidden.push(segment.key);
                continue;
            }
            try_place(segment, true, &mut lines, &mut used, &mut layout);
        }
        let mut attempted: Vec<&'static str> = Vec::new();
        if mode == HudMode::Focus {
            // What changed jumps the queue, newest first, marked.
            for key in fresh {
                if let Some(segment) = rotating.iter().find(|s| s.key == *key) {
                    let marked = HudSegment::new(
                        segment.key,
                        format!("{HUD_FRESH_MARK}{}", segment.text),
                        segment.priority,
                    );
                    attempted.push(segment.key);
                    if try_place(&marked, true, &mut lines, &mut used, &mut layout) {
                        layout.fresh.push(segment.key);
                    }
                }
            }
            for offset in 0..rotating.len() {
                let segment = rotating[(rotation + offset) % rotating.len()];
                if attempted.contains(&segment.key) {
                    continue;
                }
                // The head of the rotation window truncates rather
                // than starving behind wider-than-the-gap labels.
                try_place(segment, offset == 0, &mut lines, &mut used, &mut layout);
            }
        } else {
            for segment in &rotating {
                layout.hidden.push(segment.key);
            }
        }

        layout.lines = lines
            .into_iter()
            .filter(|parts| !parts.is_empty())
            .map(|parts| parts.join(HUD_SEPARATOR))
            .collect();
        if !layout.hidden.is_empty() {
            let tail = if budget >= 48 {
                format!("+{} more (Tab)", layout.hidden.len())
            } else {
                format!("+{}⇥", layout.hidden.len())
            };
            match layout.lines.last_mut() {
                Some(last) => {
                    last.push_str(HUD_SEPARATOR);
                    last.push_str(&tail);
                }
                None => layout.lines.push(tail),
            }
        }
        layout.text = layout.lines.join("\n");
        layout
    }

    /// Share of frames where the old strip would have overflowed.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "frame counts, share only")]
    pub fn overflow_share(&self) -> f64 {
        if self.frames == 0 {
            0.0
        } else {
            self.overflow_frames as f64 / self.frames as f64
        }
    }

    /// Game-over summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.frames == 0 {
            return Vec::new();
        }
        vec![format!(
            "HUD {}: strip peaked at {} cols, overflowed {:.0}% of frames, urgent shown {}/{}, fresh shown {}",
            self.mode.name(),
            self.peak_raw_width,
            self.overflow_share() * 100.0,
            self.urgent_shown_total,
            self.urgent_total_total,
            self.fresh_shown_total,
        )]
    }
}

impl Game {
    /// Every live subsystem label as a prioritised segment. This is
    /// the single collection point both frontends lay out; priority
    /// is derived from live state, so urgency follows the run.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one segment per subsystem, kept together")]
    pub fn hud_segments(&self) -> Vec<HudSegment> {
        let mut segments = Vec::new();
        let mut push = |key: &'static str, text: String, priority: HudPriority| {
            if !text.trim().is_empty() {
                segments.push(HudSegment::new(key, text, priority));
            }
        };

        // Danger first in collection order: within Urgent it is the
        // label that keeps you alive.
        if let Some(danger) = self.danger.hud_label() {
            let priority = if self.danger.assessment.level.severity() >= 3 {
                HudPriority::Urgent
            } else {
                HudPriority::High
            };
            push("danger", danger, priority);
        }
        if let Some(deck) = self.pending_interrupts.hud_label() {
            let golden_or_stale = self
                .pending_interrupts
                .hand
                .iter()
                .any(|c| matches!(c.tier(), DeckTier::Golden | DeckTier::Stale));
            let priority = if golden_or_stale {
                HudPriority::Urgent
            } else if self.pending_interrupts.len() >= 3 {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("deck", deck, priority);
        }
        if crate::game::RemnantEngine::mode_supported(self.mode)
            && !self.remnant.hud_label().is_empty()
        {
            let heart_live = self
                .remnant
                .shards
                .iter()
                .any(|s| s.kind == RemnantKind::Heart);
            let priority = if heart_live {
                HudPriority::Urgent
            } else {
                HudPriority::High
            };
            push("remnant", self.remnant.hud_label(), priority);
        }
        if let Some(contract) = self.contracts.hud_label(self.snake.head()) {
            push("contract", contract, HudPriority::High);
        }
        let momentum_priority = if self.momentum.exhausted || self.momentum.stamina < 20.0 {
            HudPriority::High
        } else {
            HudPriority::Normal
        };
        push(
            "momentum",
            self.momentum.hud_label(self.is_sprinting),
            momentum_priority,
        );
        let tempo_priority = if self.tempo_tier() >= crate::game::TempoTier::Blistering {
            HudPriority::High
        } else {
            HudPriority::Normal
        };
        push("tempo", self.tempo_hud_label(), tempo_priority);
        let combo = self.director.combo.hud_label();
        if !combo.is_empty() {
            let priority = if self.director.combo.chain >= 6 {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("combo", combo, priority);
        }
        if crate::game::ForageEngine::mode_supported(self.mode)
            && !self.forage.hud_label().is_empty()
        {
            let golden_live = self
                .forage
                .patches
                .iter()
                .any(|p| p.stage() == ForageStage::Golden);
            let priority = if golden_live {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("forage", self.forage.hud_label(), priority);
        }
        if crate::game::Coilcraft::mode_supported(self.mode) {
            let priority = if self.coilcraft.guard_ticks > 0 || self.coilcraft.phase_ticks > 0 {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "coilcraft",
                self.coilcraft.hud_label(self.snake.body.len()),
                priority,
            );
        }
        if crate::game::Wayfinder::mode_supported(self.mode)
            && !self.wayfinder.hud_label().is_empty()
        {
            let priority = if self.wayfinder.contested
                || self.wayfinder.blocked.is_some()
                || self
                    .wayfinder
                    .target
                    .is_some_and(|target| target.kind.is_urgent_kind())
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("wayfinder", self.wayfinder.hud_label(), priority);
        }
        if crate::game::Reflex::mode_supported(self.mode) {
            // Always visible while supported: the dodge must be
            // discoverable before the fatal cell, not after it.
            let priority = if (self.reflex.ready()
                && self.danger.assessment.level.severity() >= 3)
                || self.reflex.recently_dodged(self.sim_tick)
            {
                HudPriority::High
            } else if self.reflex.armed {
                HudPriority::Normal
            } else {
                HudPriority::Low
            };
            push("reflex", self.reflex.hud_label(), priority);
        }
        if crate::game::Territory::mode_supported(self.mode) {
            // Coverage is a progression track, so it stays
            // visible; a fresh enclosure or rival paint ahead of
            // yours raises it.
            let priority = if self.territory.recently_enclosed(self.sim_tick)
                || (self.territory.rival_cells()
                    > self.territory.cells_of(crate::game::TURF_PLAYER)
                    && self.territory.rival_cells() > 0)
            {
                HudPriority::High
            } else if self.territory.visible {
                HudPriority::Normal
            } else {
                HudPriority::Low
            };
            push("territory", self.territory.hud_label(), priority);
        }
        if crate::game::HuntEngine::mode_supported(self.mode) {
            // A live chase is the most time-sensitive routing
            // decision on the board; grazing prey stays visible
            // at normal priority so the hunt is discoverable.
            let priority = if self.hunt.chase_live() {
                HudPriority::High
            } else if self.hunt.markers {
                HudPriority::Normal
            } else {
                HudPriority::Low
            };
            push("hunt", self.hunt.hud_label(self.snake.head()), priority);
        }
        if crate::game::SeasonEngine::mode_supported(self.mode) {
            // Attune-ready and a hard front inside the forecast
            // warning are routing decisions; the turning sky
            // otherwise stays readable at normal priority.
            let priority = if self.season.attune_ready()
                || (self.season.front_ticks_left
                    <= crate::game::FORECAST_WARN_TICKS
                    && matches!(
                        self.season.next_front,
                        crate::game::Front::Storm
                            | crate::game::Front::Frost
                            | crate::game::Front::Heatwave
                    ))
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("season", self.season.hud_label(), priority);
        }
        if crate::game::DigestionEngine::mode_supported(self.mode) {
            // A stuffed gut or a live digestion chain is a pacing
            // decision; the travelling meals otherwise stay
            // readable at normal priority.
            let priority = if self.digestion.stuffed
                || self.digestion.chain_live()
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("digestion", self.digestion.hud_label(), priority);
        }
        {
            // The governor is always visible; it raises itself
            // when intensity is pinned or the player has dialed
            // away from the Balanced default.
            let priority = if self.calm.intensity_pinned()
                || self.calm.mode != crate::game::CalmMode::Balanced
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("calm", self.calm.hud_label(), priority);
        }
        {
            let label = self.input.hud_label(&self.snake.direction_queue, self.sim_tick);
            if !label.is_empty() {
                let priority = if self.input.active_reject(self.sim_tick).is_some() {
                    HudPriority::High
                } else {
                    HudPriority::Normal
                };
                push("input", label, priority);
            }
        }
        {
            // The conductor is always on the podium; Climax and
            // Dread raise the segment, the form otherwise stays
            // readable at normal priority.
            let priority = if matches!(
                self.conductor.section,
                crate::audio::MusicSection::Climax
                    | crate::audio::MusicSection::Dread
            ) {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("conductor", self.conductor.hud_label(), priority);
        }
        if crate::game::ShadowEngine::mode_supported(self.mode) {
            // Umbral is a timed double-pay window: surface it.
            let priority = if self.shadow.umbral() {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("shadow", self.shadow.hud_label(), priority);
        }
        if crate::game::ScentEngine::mode_supported(self.mode) {
            // The live tongue sample: danger scent and a long
            // track raise the segment, faint air stays ambient.
            let priority = if self.scent.sample.channel
                == crate::game::ScentChannel::Danger
                && self.scent.sample.strength
                    >= crate::game::DANGER_SCENT_WARN
            {
                HudPriority::Urgent
            } else if self.scent.track_steps
                >= crate::game::TRACK_MIN_STEPS
                || self.scent.sample.strength >= 90
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("scent", self.scent.hud_label(), priority);
        }
        if crate::game::TerrainEngine::mode_supported(self.mode) {
            // Where the head stands: steep climbs and a live
            // gravity streak raise the segment, flat ground is
            // ambient.
            let priority = if self.terrain.last_slope
                >= crate::game::STEEP_CLIMB_SLOPE
            {
                HudPriority::High
            } else if self.terrain.descent_streak
                >= crate::game::GRAVITY_MIN_DROP
                || self.terrain.head_level
                    >= crate::game::SUMMIT_MIN_LEVEL
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("terrain", self.terrain.hud_label(), priority);
        }
        if crate::game::WaterEngine::mode_supported(self.mode) {
            // How wet the head is: deep water, a live surge, or
            // a flood raise the segment; dry boots are ambient.
            let priority = if self.water.head_depth
                >= crate::game::DEEP_DEPTH
                || self.water.surge_streak
                    >= crate::game::SURGE_MIN_STREAK
                || self.water.flood >= 1
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("water", self.water.hud_label(), priority);
        }
        if crate::game::FloraEngine::mode_supported(self.mode) {
            // How hidden the head is: concealment ready to pay
            // or a head full of seeds raises the segment; bare
            // ground is ambient.
            let priority = if self.flora.conceal_streak
                >= crate::game::AMBUSH_MIN_STREAK
                || self.flora.seeds_carried
                    >= crate::game::SEED_CAP
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            let priority = if self.boss_scent.searching() {
                HudPriority::High
            } else {
                priority
            };
            push(
                "flora",
                format!(
                    "{}{}",
                    self.flora.hud_label(),
                    self.boss_scent.hud_suffix()
                ),
                priority,
            );
        }
        if crate::game::WindEngine::mode_supported(self.mode) {
            // Air at the head: a bonus-ready downwind
            // approach or a gust raises the segment; plain
            // breeze is ambient.
            let priority = if self.wind.downwind_streak
                >= crate::game::DOWNWIND_MIN_STREAK
                || self.wind.head_gusting
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("wind", self.wind.hud_label(), priority);
        }
        if crate::game::ThermalEngine::mode_supported(self.mode) {
            // Body temperature: an extreme zone or a
            // bonus-ready warm streak raises the segment;
            // comfortable is ambient.
            let priority = if self.thermal.zone.is_extreme()
                || self.thermal.warm_streak
                    >= crate::game::SWEET_MIN_STREAK
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("thermal", self.thermal.hud_label(), priority);
        }
        if crate::game::EchoEngine::mode_supported(self.mode) {
            // How loud the head is: a silent-bonus-ready
            // quiet streak or a deafening approach raises
            // the segment; ordinary travel is ambient.
            let priority = if self.echo.quiet_streak
                >= crate::game::SILENT_MIN_STREAK
                || self.echo.effective >= 70
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("echo", self.echo.hud_label(), priority);
        }
        if crate::game::DecayEngine::mode_supported(self.mode) {
            // Ground under the head: harvest-ready soil or
            // strong stench raises the segment; ordinary
            // dirt is ambient.
            let priority = if self.decay.fertility_at(self.decay.head)
                >= crate::game::HARVEST_MIN
                || self.decay.head_stench
                    >= crate::game::STENCH_MIN
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("decay", self.decay.hud_label(), priority);
        }
        if crate::game::FireEngine::mode_supported(self.mode) {
            // Burn under the head: open flame, masking
            // smoke, or a board-wide wildfire raises the
            // segment; unburned ground is ambient.
            let priority = if self.fire.head_flame
                >= crate::game::BURN_FLAME_MIN
                || self.fire.head_smoke
                    >= crate::game::SMOKE_MASK_MIN
                || self.fire.burning_cells()
                    >= crate::game::WILDFIRE_CELLS
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("fire", self.fire.hud_label(), priority);
        }
        if crate::game::MyceliumEngine::mode_supported(self.mode) {
            // Web under the head: a ripe cap or a board
            // flush raises the segment; bare ground is
            // ambient.
            let priority = if self.mycelium.head_fruit
                >= crate::game::HARVEST_FRUIT_MIN
                || self.mycelium.fruiting_cells()
                    >= crate::game::FLUSH_CELLS
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("mycelium", self.mycelium.hud_label(), priority);
        }
        if crate::game::PollinatorEngine::mode_supported(self.mode) {
            // Colony state: an angry swarm, ripe honey
            // under the head, or a superbloom raises the
            // segment; quiet foraging is ambient.
            let priority = if self.pollinator.aggro_ticks > 0
                || self.pollinator.head_honey
                    >= crate::game::HONEY_HARVEST_MIN
                || self.pollinator.bloom_cells()
                    >= crate::game::SUPERBLOOM_CELLS
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "pollinator",
                self.pollinator.hud_label(),
                priority,
            );
        }
        if crate::game::AviaryEngine::mode_supported(self.mode) {
            // Flock state: an alarm or a murmuration
            // raises the segment; perched birds are
            // ambient.
            let priority = if self.aviary.murmuring
                || self.aviary.birds_near_head >= 3
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "aviary",
                self.aviary.hud_label(),
                priority,
            );
        }
        if crate::game::BurrowEngine::mode_supported(self.mode) {
            // Tenant state: a worm feast or an alarmed
            // colony raises the segment; digging is
            // ambient.
            let priority = if self.burrow.worms_up
                && self.burrow.surface_worms >= 8
                || self.burrow.colony_state() == "alarmed"
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "burrow",
                self.burrow.hud_label(),
                priority,
            );
        }
        if crate::game::DewEngine::mode_supported(self.mode) {
            // Morning state: beaded pearls or a fog
            // bank raise the segment; damp is ambient.
            let priority = if self.dew.pearls_ready >= 1
                || self.dew.morning_state() == "fog bank"
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("dew", self.dew.hud_label(), priority);
        }
        if crate::game::FireflyEngine::mode_supported(self.mode) {
            // Living light: a synchrony wave or a lit
            // lantern raises the segment; a grounded
            // display is ambient.
            let priority = if self.firefly.display_state()
                == "synchrony wave"
                || self.firefly.lantern_ticks > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("firefly", self.firefly.hud_label(), priority);
        }
        if crate::game::TideEngine::mode_supported(self.mode) {
            // The moon's pull: a surge or a flat full
            // of gifts raises the segment; an ordinary
            // turn of the tide is ambient.
            let priority = if self.tide.display_state()
                == "storm surge"
                || self.tide.gifts.len() >= 3
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("tide", self.tide.hud_label(), priority);
        }
        if crate::game::ButterflyEngine::mode_supported(self.mode)
        {
            // Wings: a kaleidoscope or an escort raises
            // the segment; ordinary flight is ambient.
            let priority = if self.butterfly.kaleidoscope_ticks > 0
                || self.butterfly.escorted
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "butterfly",
                self.butterfly.hud_label(),
                priority,
            );
        }
        if crate::game::FrogEngine::mode_supported(self.mode) {
            // Pond: a full chorus or a building duet
            // raises the segment; basking is ambient.
            let priority = if self.frog.calling
                >= crate::game::FROG_CHORUS_MIN
                || self.frog.duetting
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("frog", self.frog.hud_label(), priority);
        }
        if crate::game::DragonflyEngine::mode_supported(self.mode) {
            // Patrol: a squadron aloft or a building
            // draft raises the segment; perched is
            // ambient.
            let priority = if self.dragonfly.hawking
                >= crate::game::DRAGONFLY_SQUADRON_MIN
                || self.dragonfly.drafting
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "dragonfly",
                self.dragonfly.hud_label(),
                priority,
            );
        }
        if crate::game::SnailEngine::mode_supported(self.mode) {
            // Parade: a procession out or a building
            // pace raises the segment; sealed is
            // ambient.
            let priority = if self.snail.grazing
                >= crate::game::SNAIL_PROCESSION_MIN
                || self.snail.pacing
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("snail", self.snail.hud_label(), priority);
        }
        if crate::game::HedgehogEngine::mode_supported(self.mode) {
            // Ramble: a snuffle out or a building
            // amble raises the segment; curled is
            // ambient.
            let priority = if self.hedgehog.foraging
                >= crate::game::HEDGEHOG_SNUFFLE_MIN
                || self.hedgehog.ambling
                || matches!(
                    self.hedgehog.resident_state,
                    crate::game::HedgehogResidentState::Curled
                        | crate::game::HedgehogResidentState::Anointing
                )
                || self.hedgehog.head_sign
                    >= crate::game::HEDGEHOG_SIGN_FRESH
                || self.hedgehog.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("hedgehog", self.hedgehog.hud_label(), priority);
        }
        if crate::game::RaccoonEngine::mode_supported(self.mode) {
            // Prowl: a gaze out, a building shadow,
            // washing, or a raid raises the segment.
            let priority = if self.raccoon.foraging
                >= crate::game::RACCOON_GAZE_MIN
                || self.raccoon.shadowing
                || self.raccoon.washing_count > 0
                || self.raccoon.carrying_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("raccoon", self.raccoon.hud_label(), priority);
        }
        if crate::game::SkunkEngine::mode_supported(self.mode) {
            // Surfeit: a surfeit out, a building
            // escort, digging, or a stamp raises
            // the segment.
            let priority = if self.skunk.foraging
                >= crate::game::SKUNK_SURFEIT_MIN
                || self.skunk.escorting
                || self.skunk.digging_count > 0
                || self.skunk.stamped_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("skunk", self.skunk.hud_label(), priority);
        }
        if crate::game::OpossumEngine::mode_supported(self.mode) {
            // Passel: a passel out, a building
            // vigil, one playing dead, or one
            // hanging raises the segment.
            let priority = if self.opossum.foraging
                + self.opossum.hanging_count
                >= crate::game::OPOSSUM_PASSEL_MIN
                || self.opossum.vigiling
                || self.opossum.feigning_count > 0
                || self.opossum.hanging_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "opossum",
                self.opossum.hud_label(),
                priority,
            );
        }
        if crate::game::PorcupineEngine::mode_supported(self.mode)
        {
            // Prickle: a prickle out, a building
            // respect or escort, or one bristled
            // raises the segment.
            let priority = if self.porcupine.foraging
                + self.porcupine.bristled_count
                >= crate::game::PORCUPINE_PRICKLE_MIN
                || self.porcupine.respecting
                || self.porcupine.escorting
                || self.porcupine.bristled_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "porcupine",
                self.porcupine.hud_label(),
                priority,
            );
        }
        if crate::game::ArmadilloEngine::mode_supported(self.mode)
        {
            // Roll: a roll out, a building respect
            // or escort, or one leaping/rolled
            // raises the segment.
            let priority = if self.armadillo.foraging
                + self.armadillo.rolled_count
                + self.armadillo.leaping_count
                >= crate::game::ARMADILLO_ROLL_MIN
                || self.armadillo.respecting
                || self.armadillo.escorting
                || self.armadillo.rolled_count > 0
                || self.armadillo.leaping_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "armadillo",
                self.armadillo.hud_label(),
                priority,
            );
        }
        if crate::game::PlatypusEngine::mode_supported(self.mode)
        {
            // Creek: a gathering out, a building
            // reading or escort, one diving /
            // chewing, or a telegraphed spur
            // raises the segment.
            let priority = if self.platypus.foraging
                >= crate::game::PLATYPUS_CREEK_MIN
                || self.platypus.sensing
                || self.platypus.escorting
                || self.platypus.diving_count > 0
                || self.platypus.chewing_count > 0
                || self.platypus.telegraphing_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "platypus",
                self.platypus.hud_label(),
                priority,
            );
        }
        if crate::game::PangolinEngine::mode_supported(self.mode)
        {
            // Night ground: a meeting out, a
            // building guard, one feeding or
            // curled raises the segment.
            let priority = if self.pangolin.foraging
                >= crate::game::PANGOLIN_MEETING_MIN
                || self.pangolin.guarding
                || self.pangolin.feeding_count > 0
                || self.pangolin.curled_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "pangolin",
                self.pangolin.hud_label(),
                priority,
            );
        }
        if crate::game::ChameleonEngine::mode_supported(self.mode)
        {
            // Canopy: a gathering out, a building
            // witness, one aiming or flushed
            // raises the segment.
            let priority = if self.chameleon.perched
                >= crate::game::CHAMELEON_GATHERING_MIN
                || self.chameleon.watching
                || self.chameleon.aiming_count > 0
                || self.chameleon.flushed_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "chameleon",
                self.chameleon.hud_label(),
                priority,
            );
        }
        if crate::game::AxolotlEngine::mode_supported(self.mode)
        {
            // Pond: a gathering out, a building
            // witness, one aiming or startled
            // raises the segment.
            let priority = if self.axolotl.out_count
                >= crate::game::AXOLOTL_GATHERING_MIN
                || self.axolotl.watching
                || self.axolotl.aiming_count > 0
                || self.axolotl.startled_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "axolotl",
                self.axolotl.hud_label(),
                priority,
            );
        }
        if crate::game::CapybaraEngine::mode_supported(self.mode)
        {
            // Herd: a gathering out, a building
            // witness, grazing/soaking together
            // or an alarm raises the segment.
            let priority = if self.capybara.out_count
                >= crate::game::CAPYBARA_GATHERING_MIN
                || self.capybara.watching
                || self.capybara.grazing_count >= 3
                || self.capybara.soaking_count >= 3
                || self.capybara.alarmed_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "capybara",
                self.capybara.hud_label(),
                priority,
            );
        }
        if crate::game::MeerkatEngine::mode_supported(self.mode)
        {
            // Mob: a gathering out, a building
            // witness, a sentinel over diggers
            // or an alarm raises the segment.
            let priority = if self.meerkat.out_count
                >= crate::game::MEERKAT_GATHERING_MIN
                || self.meerkat.watching
                || (self.meerkat.sentinel_count >= 1
                    && self.meerkat.foraging_count >= 3)
                || self.meerkat.alarmed_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "meerkat",
                self.meerkat.hud_label(),
                priority,
            );
        }
        if crate::game::KangarooEngine::mode_supported(self.mode)
        {
            // Mob: a gathering out, a building
            // witness, boxers over grazers or a
            // thump raises the segment.
            let priority = if self.kangaroo.out_count
                >= crate::game::KANGAROO_GATHERING_MIN
                || self.kangaroo.watching
                || (self.kangaroo.boxing_count >= 2
                    && self.kangaroo.grazing_count >= 3)
                || self.kangaroo.alarmed_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "kangaroo",
                self.kangaroo.hud_label(),
                priority,
            );
        }
        if crate::game::WombatEngine::mode_supported(self.mode) {
            // Warren: a gathering out, a
            // building witness, a marking over
            // grazers/diggers or a dive raises
            // the segment.
            let priority = if self.wombat.out_count
                >= crate::game::WOMBAT_GATHERING_MIN
                || self.wombat.watching
                || (self.wombat.marking_count >= 1
                    && self.wombat.grazing_count
                        + self.wombat.digging_count
                        >= 3)
                || self.wombat.alarmed_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("wombat", self.wombat.hud_label(), priority);
        }
        if crate::game::EchidnaEngine::mode_supported(self.mode) {
            // Shuffle: a gathering out, a
            // building witness, a tongue-flick
            // over foragers or a spine ball
            // raises the segment.
            let priority = if self.echidna.out_count
                >= crate::game::ECHIDNA_GATHERING_MIN
                || self.echidna.watching
                || (self.echidna.flicking_count >= 1
                    && self.echidna.foraging_count >= 3)
                || self.echidna.curled_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("echidna", self.echidna.hud_label(), priority);
        }
        if crate::game::KoalaEngine::mode_supported(self.mode) {
            // Canopy: a gathering out, a
            // building witness, feeding or
            // bellowing out, or a freeze
            // raises the segment.
            let priority = if self.koala.out_count
                >= crate::game::KOALA_GATHERING_MIN
                || self.koala.watching
                || self.koala.feeding_count
                    + self.koala.bellowing_count
                    >= 3
                || self.koala.frozen_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("koala", self.koala.hud_label(), priority);
        }
        if crate::game::BilbyEngine::mode_supported(self.mode) {
            // Warren: a gathering out, a
            // building witness, digging or
            // grunting out, or a scatter
            // raises the segment.
            let priority = if self.bilby.out_count
                >= crate::game::BILBY_GATHERING_MIN
                || self.bilby.watching
                || self.bilby.digging_count
                    + self.bilby.grunting_count
                    >= 3
                || self.bilby.scattered_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("bilby", self.bilby.hud_label(), priority);
        }
        if crate::game::QuokkaEngine::mode_supported(self.mode) {
            // Thicket: a gathering out, a
            // building witness, browsing or
            // grining out, or a scatter
            // raises the segment.
            let priority = if self.quokka.out_count
                >= crate::game::QUOKKA_GATHERING_MIN
                || self.quokka.watching
                || self.quokka.browsing_count
                    + self.quokka.grinning_count
                    >= 3
                || self.quokka.scattered_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("quokka", self.quokka.hud_label(), priority);
        }
        if crate::game::SugarGliderEngine::mode_supported(self.mode)
        {
            // Canopy: a gathering out, a building
            // witness, gliding or licking out, or a
            // scatter raises the segment.
            let priority = if self.sugar_glider.out_count
                >= crate::game::SUGAR_GLIDER_GATHERING_MIN
                || self.sugar_glider.watching
                || self.sugar_glider.gliding_count
                    + self.sugar_glider.licking_count
                    >= 3
                || self.sugar_glider.scattered_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "sugar_glider",
                self.sugar_glider.hud_label(),
                priority,
            );
        }
        if crate::game::DevilEngine::mode_supported(self.mode) {
            // Mob: a gathering out, a building
            // witness, a feast with displays, or
            // a scatter raises the segment.
            let priority = if self.devil.out_count
                >= crate::game::DEVIL_GATHERING_MIN
                || self.devil.watching
                || self.devil.feeding_count
                    + self.devil.displaying_count
                    >= 3
                || self.devil.scattered_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("devil", self.devil.hud_label(), priority);
        }
        if crate::game::NumbatEngine::mode_supported(self.mode) {
            // Drove: a gathering out, a building
            // witness, digging/licking with
            // waiters, or a dash raises the segment.
            let priority = if self.numbat.out_count
                >= crate::game::NUMBAT_GATHERING_MIN
                || self.numbat.watching
                || self.numbat.digging_count
                    + self.numbat.licking_count
                    + self.numbat.waiting_count
                    >= 3
                || self.numbat.dashing_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("numbat", self.numbat.hud_label(), priority);
        }
        if crate::game::QuollEngine::mode_supported(self.mode) {
            // Hunters: a rendezvous out, a
            // building witness, stalking/marking
            // with waiters, or a flight raises
            // the segment.
            let priority = if self.quoll.out_count
                >= crate::game::QUOLL_RENDEZVOUS_MIN
                || self.quoll.watching
                || self.quoll.stalking_count
                    + self.quoll.marking_count
                    + self.quoll.waiting_count
                    >= 3
                || self.quoll.fleeing_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("quoll", self.quoll.hud_label(), priority);
        }
        if crate::game::BandicootEngine::mode_supported(self.mode) {
            // Diggers: a rendezvous out, a
            // building witness, snuffling/pit-
            // digging with waiters, or a flight
            // raises the segment.
            let priority = if self.bandicoot.out_count
                >= crate::game::BANDICOOT_RENDEZVOUS_MIN
                || self.bandicoot.watching
                || self.bandicoot.snuffling_count
                    + self.bandicoot.pit_digging_count
                    + self.bandicoot.waiting_count
                    >= 3
                || self.bandicoot.fleeing_count > 0
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push(
                "bandicoot",
                self.bandicoot.hud_label(),
                priority,
            );
        }
        if crate::game::CricketEngine::mode_supported(self.mode) {
            // Chorus: a chorus out or a building
            // listen raises the segment; hushed is
            // ambient.
            let priority = if self.cricket.singing
                >= crate::game::CRICKET_CHORUS_MIN
                || self.cricket.listening
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("cricket", self.cricket.hud_label(), priority);
        }
        if crate::game::OwlEngine::mode_supported(self.mode) {
            // Parliament: a parliament out or a building
            // watch raises the segment; flushed is
            // ambient.
            let priority = if self.owl.hunting
                >= crate::game::OWL_PARLIAMENT_MIN
                || self.owl.watching
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("owl", self.owl.hud_label(), priority);
        }
        if crate::game::DeerEngine::mode_supported(self.mode) {
            // Herd: a herd out or building company
            // raises the segment; bedded is ambient.
            let priority = if self.deer.grazing
                >= crate::game::DEER_HERD_MIN
                || self.deer.keeping_company
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("deer", self.deer.hud_label(), priority);
        }
        if crate::game::FoxEngine::mode_supported(self.mode) {
            // Skulk: a skulk out or building a shadow
            // raises the segment; denned is ambient.
            let priority = if self.fox.hunting
                >= crate::game::FOX_SKULK_MIN
                || self.fox.shadowing
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("fox", self.fox.hud_label(), priority);
        }
        if crate::game::RabbitEngine::mode_supported(self.mode) {
            // Colony: a colony out or building a
            // stillness raises the segment;
            // underground is ambient.
            let priority = if self.rabbit.grazing
                >= crate::game::RABBIT_COLONY_MIN
                || self.rabbit.keeping_stillness
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("rabbit", self.rabbit.hud_label(), priority);
        }
        if crate::game::TrophicEngine::mode_supported(self.mode) {
            // Web: a building harmony or a fragile
            // web raises the segment; balance is
            // ambient otherwise.
            let priority = if self.trophic.keeping_harmony
                || self.trophic.was_fragile
                || self.trophic.state
                    == crate::game::TrophicState::Inverted
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("trophic", self.trophic.hud_label(), priority);
        }
        if crate::game::FrostEngine::mode_supported(self.mode) {
            // Pond: thin or cracking ice under the
            // head, or a long glide, raises the
            // segment; the frozen pond is ambient
            // otherwise.
            let priority = if self.frost.head_in_danger()
                || self.frost.glide_streak >= 6
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("frost", self.frost.hud_label(), priority);
        }
        if crate::game::BeaverEngine::mode_supported(self.mode) {
            // Pond: a breach, a hidden colony, or a
            // dry crossing under way raises the
            // segment; the dam is ambient otherwise.
            let priority = if self.beaver.state
                == crate::game::BeaverState::Repairing
                || self.beaver.is_hidden()
                || self.beaver.crossing_cells >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("beaver", self.beaver.hud_label(), priority);
        }
        if crate::game::AuroraEngine::mode_supported(self.mode) {
            // Sky: a substorm, a near-full charge,
            // or an arc crossing under way raises
            // the segment; the forecast is ambient
            // otherwise.
            let priority = if self.aurora.state
                == crate::game::AuroraState::Substorm
                || self.aurora.charge >= 75
                || self.aurora.crossing_cells >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("aurora", self.aurora.hud_label(), priority);
        }
        if crate::game::BadgerEngine::mode_supported(self.mode) {
            // Clan: emergence, cub play, a bolt, or
            // a nearly complete ring raises the
            // segment; the sett is ambient otherwise.
            let priority = if self.badger.state
                == crate::game::BadgerState::Emerging
                || self.badger.state
                    == crate::game::BadgerState::Playing
                || self.badger.state
                    == crate::game::BadgerState::Hidden
                || self.badger.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("badger", self.badger.hud_label(), priority);
        }
        if crate::game::BatEngine::mode_supported(self.mode) {
            // Colony: emergence, a scatter, strong
            // echo on the head, or a nearly complete
            // drinking circuit raises the segment;
            // the roost is ambient otherwise.
            let priority = if self.bat.state
                == crate::game::BatState::Emerging
                || self.bat.state
                    == crate::game::BatState::Scattered
                || self.bat.head_echo
                    >= crate::game::BAT_ECHO_STRONG
                || self.bat.tour_mask.count_ones() >= 3
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("bat", self.bat.hud_label(), priority);
        }
        if crate::game::OtterEngine::mode_supported(self.mode) {
            // Family: a romp, a scatter, strong
            // wake on the head, or a nearly complete
            // fishing circuit raises the segment;
            // the holt is ambient otherwise.
            let priority = if self.otter.state
                == crate::game::OtterState::Romping
                || self.otter.state
                    == crate::game::OtterState::Scattered
                || self.otter.head_wake
                    >= crate::game::OTTER_WAKE_STRONG
                || self.otter.tour_mask.count_ones() >= 3
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("otter", self.otter.hud_label(), priority);
        }
        if crate::game::WolfEngine::mode_supported(self.mode) {
            // Pack: a chorus, a scatter, strong
            // scent on the head, or a nearly
            // complete boundary tour raises the
            // segment; the den is ambient otherwise.
            let priority = if self.wolf.state
                == crate::game::WolfState::Howling
                || self.wolf.state
                    == crate::game::WolfState::Scattered
                || self.wolf.head_scent
                    >= crate::game::WOLF_SCENT_STRONG
                || self.wolf.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("wolf", self.wolf.hud_label(), priority);
        }
        if crate::game::LynxEngine::mode_supported(self.mode) {
            // Cat: a stalk, a cache feeding, a
            // scatter, fresh scrape on the head,
            // or a nearly complete post tour
            // raises the segment; the den is
            // ambient otherwise.
            let priority = if self.lynx.state
                == crate::game::LynxState::Stalking
                || self.lynx.state
                    == crate::game::LynxState::Feeding
                || self.lynx.state
                    == crate::game::LynxState::Scattered
                || self.lynx.head_scrape
                    >= crate::game::LYNX_SCRAPE_FRESH
                || self.lynx.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("lynx", self.lynx.hud_label(), priority);
        }
        if crate::game::BearEngine::mode_supported(self.mode) {
            // Bear: emergence, fishing, a scatter
            // or stir, fresh claw sign on the
            // head, or a nearly complete rub-tree
            // tour raises the segment; the den
            // (and hibernation) is ambient.
            let priority = if matches!(
                self.bear.state,
                crate::game::BearState::Emerging
                    | crate::game::BearState::Fishing
                    | crate::game::BearState::Scattered
                    | crate::game::BearState::Stirring
            ) || self.bear.head_sign
                >= crate::game::BEAR_SIGN_FRESH
                || self.bear.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("bear", self.bear.hud_label(), priority);
        }
        if crate::game::SquirrelEngine::mode_supported(self.mode) {
            // Squirrel: hoarding, digging, alarm,
            // a scatter, fresh dig sign on the
            // head, or a nearly complete mast-tree
            // tour raises the segment; wintering
            // in the drey is ambient.
            let priority = if matches!(
                self.squirrel.state,
                crate::game::SquirrelState::Hoarding
                    | crate::game::SquirrelState::Digging
                    | crate::game::SquirrelState::Alarmed
                    | crate::game::SquirrelState::Scattered
            ) || self.squirrel.head_dig
                >= crate::game::SQUIRREL_SIGN_FRESH
                || self.squirrel.tour_mask.count_ones() >= 6
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("squirrel", self.squirrel.hud_label(), priority);
        }
        if crate::game::MoleEngine::mode_supported(self.mode) {
            // Mole: digging, heaving, hauling,
            // a deep dive, flood, fresh heave on
            // the head, or a nearly complete
            // feeding-ground tour raises the
            // segment; resting is ambient.
            let priority = if matches!(
                self.mole.state,
                crate::game::MoleEngineState::Digging
                    | crate::game::MoleEngineState::Heaving
                    | crate::game::MoleEngineState::Hauling
                    | crate::game::MoleEngineState::Deep
                    | crate::game::MoleEngineState::Flooded
                    | crate::game::MoleEngineState::Scattered
            ) || self.mole.head_heave
                >= crate::game::MOLE_SIGN_FRESH
                || self.mole.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("mole", self.mole.hud_label(), priority);
        }
        if crate::game::CraneEngine::mode_supported(self.mode) {
            // Crane: a crossing, dance, staging,
            // flush, fresh feather on the head,
            // or a nearly complete staging tour
            // raises the segment; absence and
            // roosting are ambient.
            let priority = if matches!(
                self.crane.state,
                crate::game::CraneEngineState::Arriving
                    | crate::game::CraneEngineState::Departing
                    | crate::game::CraneEngineState::Dancing
                    | crate::game::CraneEngineState::Staging
                    | crate::game::CraneEngineState::Circling
                    | crate::game::CraneEngineState::Scattered
                    | crate::game::CraneEngineState::Vigilant
            ) || self.crane.head_feather
                >= crate::game::CRANE_SIGN_FRESH
                || self.crane.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("crane", self.crane.hud_label(), priority);
        }
        if crate::game::WeaselEngine::mode_supported(self.mode) {
            // Weasel: a burrow dive, war-dance,
            // courtship, scatter, freeze, fresh
            // scent on the head, or a nearly
            // complete circuit tour raises the
            // segment; denning is ambient.
            let priority = if matches!(
                self.weasel.state,
                crate::game::WeaselEngineState::BurrowDiving
                    | crate::game::WeaselEngineState::WarDancing
                    | crate::game::WeaselEngineState::Courting
                    | crate::game::WeaselEngineState::Scattered
                    | crate::game::WeaselEngineState::Frozen
                    | crate::game::WeaselEngineState::Pouncing
            ) || self.weasel.head_scent
                >= crate::game::WEASEL_SIGN_FRESH
                || self.weasel.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("weasel", self.weasel.hud_label(), priority);
        }
        if crate::game::BoarEngine::mode_supported(self.mode) {
            // Boar: a charge telegraph, charge,
            // stand, rut, farrowing, scatter,
            // fresh rooting on the head, or a
            // nearly complete tour raises the
            // segment; resting is ambient.
            let priority = if matches!(
                self.boar.state,
                crate::game::BoarEngineState::Telegraphing
                    | crate::game::BoarEngineState::Charging
                    | crate::game::BoarEngineState::Standing
                    | crate::game::BoarEngineState::Rutting
                    | crate::game::BoarEngineState::Farrowing
                    | crate::game::BoarEngineState::Scattered
            ) || self.boar.head_rooting
                >= crate::game::BOAR_SIGN_FRESH
                || self.boar.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("boar", self.boar.hud_label(), priority);
        }
        if crate::game::AntEngine::mode_supported(self.mode) {
            // Ant: a swarm, nuptial flight, fresh
            // pheromone on the head, or a nearly
            // complete tour raises the segment;
            // the working column is ambient.
            let priority = if matches!(
                self.ant.state,
                crate::game::AntEngineState::Swarming
                    | crate::game::AntEngineState::Flying
            ) || self.ant.head_pheromone
                >= crate::game::ANT_SIGN_FRESH
                || self.ant.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("ant", self.ant.hud_label(), priority);
        }
        if crate::game::HeronEngine::mode_supported(self.mode) {
            // Heron: a flush, courtship, fresh
            // sign on the head, or a nearly
            // complete tour raises the segment;
            // the statue is ambient.
            let priority = if matches!(
                self.heron.state,
                crate::game::HeronEngineState::Alarmed
                    | crate::game::HeronEngineState::Courting
            ) || self.heron.head_sign
                >= crate::game::HERON_SIGN_FRESH
                || self.heron.tour_mask.count_ones() >= 4
            {
                HudPriority::High
            } else {
                HudPriority::Normal
            };
            push("heron", self.heron.hud_label(), priority);
        }
        if let Some(rivals) = self.rivals.hud_label(self.food_eaten_session) {
            push("rivals", rivals, HudPriority::Normal);
        }
        if let Some(expedition) = self.expedition.hud_label(self.food_eaten_session) {
            push("expedition", expedition, HudPriority::Normal);
        }
        if let Some(ghost) = self.ghost.hud_label(self.score, self.food_eaten_session) {
            push("ghost", ghost, HudPriority::Normal);
        }
        if let Some(arena) = self.arena.hud_label() {
            push("arena", arena, HudPriority::Normal);
        }
        if let Some(academy) = self.academy.hud_label() {
            push("academy", academy, HudPriority::Normal);
        }
        if crate::game::BiomeDirector::mode_supported(self.mode) {
            push(
                "biome",
                self.biome.hud_label(self.food_eaten_session),
                HudPriority::Low,
            );
        }
        push(
            "seed",
            crate::game::seed_hud_label(self.run_seed, self.seed_locked),
            HudPriority::Low,
        );
        if let Some(vision) = self.stats.accessibility.vision.hud_label() {
            push("vision", vision.to_string(), HudPriority::Low);
        }
        segments
    }

    /// Lay the current segments out for a frontend, recording stats.
    pub fn hud_layout(&mut self, budget: usize) -> HudLayout {
        let segments = self.hud_segments();
        let tick = self.sim_tick;
        self.hud_focus.layout(&segments, budget, tick)
    }

    /// Cycle Focus -> Full -> Minimal (`Tab`), with the usual
    /// audio + narration + chat confirmation.
    pub fn cycle_hud_mode(&mut self) -> HudMode {
        let mode = self.hud_focus.cycle_mode();
        self.emit_audio(AudioEvent::HudFocus {
            mode: mode.audio_code(),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::HudFocus,
            format!("HUD mode {}", mode.name()),
        );
        self.chat_log.push_back((
            format!(
                "HUD: {} (Tab cycles Focus/Full/Minimal).",
                mode.name()
            ),
            crate::color::Color::Cyan,
        ));
        mode
    }
}
