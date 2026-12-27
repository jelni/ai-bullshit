//! Replay Theater: every run becomes a watchable, scrubbable film.
//!
//! Playtest evidence (2026-12-27) showed the same hole the ghost
//! rival only half-filled: a run lasts thousands of ticks, builds a
//! combo economy, arena phases, rival races and contract beats —
//! then ends on a static summary card. There was no way to watch
//! the run back, find the moment it turned, learn from the death,
//! or show anyone else what happened. The ghost recording races
//! you live but cannot be watched, scrubbed, or shared.
//!
//! The theater fixes that vertically. Every run is recorded frame
//! by frame — head trail (body rebuilt from it), food and bonus
//! positions, score/food/lives/combo/level, every live rival's
//! head and length, and deduplicated living-arena wall snapshots —
//! with event flags per tick. Highlights are detected as they
//! happen (combo milestones, level-ups, arena shifts, rival
//! knockouts, contract completions, near misses at speed, deaths).
//! At run end the recording becomes the theater's "last run", and
//! the best-scoring human run is kept as "best run"; both persist
//! in `replays.json`. The theater screen plays either back at
//! 0.25x–4x, steps frame by frame, seeks ±10s, jumps between
//! highlights, and shows a timeline with highlight markers. A
//! recording also encodes to a compact share code (delta-friendly
//! binary + checksum, base64url) that another copy of the game can
//! import and watch — the run itself becomes portable.
//!
//! A replay is a recording, not a re-simulation: it plays back
//! exactly what happened even though the board would differ if the
//! run were re-rolled. Bot-driven runs are watchable as "last run"
//! but never become the stored best.

use serde::{Deserialize, Serialize};

use super::{Game, GameMode, GameState};
use crate::snake::Point;

/// Recording cap, matching the ghost rival: 90k ticks is 2.5 hours
/// at 10 ticks/s. Past this the run continues, it just stops being
/// recordable.
pub const MAX_REPLAY_FRAMES: usize = 90_000;
/// File the last/best recordings persist to (next to `stats.json`).
pub const REPLAY_STORE_FILE: &str = "replays.json";
/// Playback speeds, slowest to fastest.
pub const REPLAY_SPEEDS: [f32; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];
/// Share-code prefix; the payload is checksummed binary, base64url.
pub const SHARE_CODE_PREFIX: &str = "SNAKE-REPLAY-1.";
/// Highlights closer together than this (ticks) of the same kind
/// collapse into the first one, so the timeline stays readable.
const HIGHLIGHT_MIN_GAP: u32 = 40;
/// Hard cap on detected highlights per run.
const MAX_HIGHLIGHTS: usize = 64;

/// Per-tick event flags recorded on a frame.
pub mod replay_event {
    pub const ATE: u16 = 1 << 0;
    pub const BONUS: u16 = 1 << 1;
    pub const DIED: u16 = 1 << 2;
    pub const LEVEL_UP: u16 = 1 << 3;
    pub const ARENA_SHIFT: u16 = 1 << 4;
    pub const RIVAL_DOWN: u16 = 1 << 5;
    pub const RIVAL_STEAL: u16 = 1 << 6;
    pub const CONTRACT: u16 = 1 << 7;
    pub const NEAR_MISS: u16 = 1 << 8;
    pub const GHOST_SPLIT: u16 = 1 << 9;
}

/// One live rival as recorded on a frame. `personality` indexes
/// `RivalPersonality::ALL` (0 Vex, 1 Moss, 2 Rook).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RivalFrame {
    pub head: Point,
    pub len: u16,
    pub alive: bool,
    pub personality: u8,
}

/// One recorded tick of a run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayFrame {
    pub head: Point,
    pub len: u16,
    pub food: Point,
    pub bonus: Option<Point>,
    pub score: u32,
    pub food_eaten: u32,
    pub lives: u32,
    pub combo: u32,
    pub level: u32,
    pub rivals: Vec<RivalFrame>,
    /// Index into the recording's deduplicated wall snapshots.
    pub wall_snapshot: u32,
    pub events: u16,
}

/// What made a moment worth jumping to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HighlightKind {
    Combo,
    LevelUp,
    ArenaShift,
    RivalDown,
    Contract,
    NearMiss,
    Death,
    Finish,
}

impl HighlightKind {
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Combo => '!',
            Self::LevelUp => '^',
            Self::ArenaShift => '#',
            Self::RivalDown => 'x',
            Self::Contract => '$',
            Self::NearMiss => '~',
            Self::Death => 'X',
            Self::Finish => '*',
        }
    }

    const fn code(self) -> u8 {
        match self {
            Self::Combo => 0,
            Self::LevelUp => 1,
            Self::ArenaShift => 2,
            Self::RivalDown => 3,
            Self::Contract => 4,
            Self::NearMiss => 5,
            Self::Death => 6,
            Self::Finish => 7,
        }
    }

    const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::Combo,
            1 => Self::LevelUp,
            2 => Self::ArenaShift,
            3 => Self::RivalDown,
            4 => Self::Contract,
            5 => Self::NearMiss,
            6 => Self::Death,
            7 => Self::Finish,
            _ => return None,
        })
    }
}

/// A detected moment on the timeline. `tick` is 1-based, matching
/// the frame index + 1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Highlight {
    pub tick: u32,
    pub kind: HighlightKind,
    pub label: String,
}

/// A complete recorded run, ready to watch or share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayRecording {
    pub mode: GameMode,
    pub width: u16,
    pub height: u16,
    pub score: u32,
    pub food: u32,
    /// Total ticks the run lasted (frames may be capped below this).
    pub ticks: u32,
    /// How it ended ("wall", "self", "won", …), for the title card.
    pub cause: String,
    pub frames: Vec<ReplayFrame>,
    /// Deduplicated living-arena wall layouts, indexed by frames.
    pub wall_snapshots: Vec<Vec<Point>>,
    pub highlights: Vec<Highlight>,
}

impl ReplayRecording {
    #[must_use]
    pub fn frame_at(&self, index: usize) -> Option<&ReplayFrame> {
        self.frames.get(index.min(self.frames.len().saturating_sub(1)))
    }

    /// Walls raised by the living arena at `index`.
    #[must_use]
    pub fn walls_at(&self, index: usize) -> &[Point] {
        self.frame_at(index)
            .and_then(|f| self.wall_snapshots.get(f.wall_snapshot as usize))
            .map_or(&[], Vec::as_slice)
    }

    /// The player's body at `index`, head first, rebuilt from the
    /// head trail at the recorded length. Stops at respawn
    /// teleports so it never streaks across the board.
    #[must_use]
    pub fn body_at(&self, index: usize) -> Vec<Point> {
        let Some(frame) = self.frame_at(index) else {
            return Vec::new();
        };
        let idx = index.min(self.frames.len() - 1);
        trail_body(
            idx,
            usize::from(frame.len).max(1),
            self.width,
            self.height,
            |i| Some(self.frames[i].head),
        )
    }

    /// Rival `rival`'s body at `index`, rebuilt the same way.
    #[must_use]
    pub fn rival_body_at(&self, index: usize, rival: usize) -> Vec<Point> {
        let Some(frame) = self.frame_at(index) else {
            return Vec::new();
        };
        let Some(rf) = frame.rivals.get(rival) else {
            return Vec::new();
        };
        if !rf.alive {
            return Vec::new();
        }
        let idx = index.min(self.frames.len() - 1);
        trail_body(
            idx,
            usize::from(rf.len).max(1),
            self.width,
            self.height,
            |i| {
                self.frames[i]
                    .rivals
                    .get(rival)
                    .filter(|r| r.alive)
                    .map(|r| r.head)
            },
        )
    }

    /// `m:ss` at the nominal 10 ticks/s.
    #[must_use]
    pub fn duration_label(&self) -> String {
        let secs = self.ticks / 10;
        format!("{}:{:02}", secs / 60, secs % 60)
    }

    /// Title-card lines for the theater and game-over summary.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "{:?} — {} pts, {} food, {} ({} ticks), ended: {}",
            self.mode,
            self.score,
            self.food,
            self.duration_label(),
            self.ticks,
            self.cause
        )];
        if !self.highlights.is_empty() {
            lines.push(format!(
                "{} highlights: {}",
                self.highlights.len(),
                self.highlights
                    .iter()
                    .map(|h| format!("{}@{}", h.kind.glyph(), h.tick))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
        lines
    }

    /// The board at `index` as glyph rows (border included), for
    /// the terminal theater and headless verification. `@` head,
    /// `o` body, `*` food, `$` bonus, `#` border/arena wall,
    /// rival heads `V`/`M`/`R` over `x` bodies.
    #[must_use]
    pub fn board_lines(&self, index: usize) -> Vec<String> {
        let w = usize::from(self.width);
        let h = usize::from(self.height);
        let mut grid = vec![vec![' '; w]; h];
        for (y, row) in grid.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                    *cell = '#';
                }
            }
        }
        let put = |grid: &mut Vec<Vec<char>>, p: Point, glyph: char| {
            if usize::from(p.x) < w && usize::from(p.y) < h {
                grid[usize::from(p.y)][usize::from(p.x)] = glyph;
            }
        };
        for &wall in self.walls_at(index) {
            put(&mut grid, wall, '#');
        }
        if let Some(frame) = self.frame_at(index) {
            for (rival, rf) in frame.rivals.iter().enumerate() {
                for cell in self.rival_body_at(index, rival) {
                    put(&mut grid, cell, 'x');
                }
                if rf.alive {
                    let glyph = ['V', 'M', 'R']
                        .get(usize::from(rf.personality))
                        .copied()
                        .unwrap_or('?');
                    put(&mut grid, rf.head, glyph);
                }
            }
            if let Some(bonus) = frame.bonus {
                put(&mut grid, bonus, '$');
            }
            put(&mut grid, frame.food, '*');
            for cell in self.body_at(index).into_iter().skip(1) {
                put(&mut grid, cell, 'o');
            }
            put(&mut grid, frame.head, '@');
        }
        grid.into_iter().map(|row| row.into_iter().collect()).collect()
    }

    /// Timeline bar of `width` cells: `-` track, highlight glyphs
    /// at their positions, `|` playhead.
    #[must_use]
    pub fn timeline(&self, cursor: usize, width: usize) -> String {
        let width = width.max(8);
        let mut bar = vec!['-'; width];
        let total = self.frames.len().max(1);
        for highlight in &self.highlights {
            let pos = (highlight.tick as usize * width / total).min(width - 1);
            bar[pos] = highlight.kind.glyph();
        }
        let head = (cursor * width / total).min(width - 1);
        bar[head] = '|';
        bar.into_iter().collect()
    }
}

/// Rebuild a body from a head trail ending at `idx`, stopping at
/// teleports (respawns) and at trail gaps (`None`).
fn trail_body(
    idx: usize,
    want: usize,
    width: u16,
    height: u16,
    head_at: impl Fn(usize) -> Option<Point>,
) -> Vec<Point> {
    let mut body: Vec<Point> = Vec::with_capacity(want);
    let mut i = idx + 1;
    while i > 0 && body.len() < want {
        i -= 1;
        let Some(cell) = head_at(i) else { break };
        if let Some(&prev) = body.last() {
            if cell == prev {
                continue;
            }
            let dx = i32::from(cell.x) - i32::from(prev.x);
            let dy = i32::from(cell.y) - i32::from(prev.y);
            let wrapped = (dx.abs() == i32::from(width) - 1 && dy == 0)
                || (dy.abs() == i32::from(height) - 1 && dx == 0);
            if dx.abs() + dy.abs() > 1 && !wrapped {
                break;
            }
        }
        body.push(cell);
    }
    body
}

/// Everything `Game::update` hands the recorder each tick.
#[derive(Clone, Debug)]
pub struct ReplaySnapshot {
    pub head: Point,
    pub len: usize,
    pub food: Point,
    pub bonus: Option<Point>,
    pub score: u32,
    pub food_eaten: u32,
    pub lives: u32,
    pub combo: u32,
    pub level: u32,
    pub rivals: Vec<RivalFrame>,
    /// Living-arena walls right now (any order; sorted internally).
    pub walls: Vec<Point>,
    pub events: u16,
}

/// Which stored recording the theater is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplaySlot {
    Last,
    Best,
}

/// Theater controls, mapped from keys by each frontend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayInput {
    TogglePlay,
    StepBack,
    StepForward,
    SeekBack,
    SeekForward,
    SpeedDown,
    SpeedUp,
    NextHighlight,
    PrevHighlight,
    SwitchSlot,
    Restart,
    Back,
}

/// What a theater input did, for frontend feedback (sound/narration).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayAction {
    None,
    Back,
    Highlight(Highlight),
}

/// Persisted last/best recordings (`replays.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReplayStore {
    pub last: Option<ReplayRecording>,
    pub best: Option<ReplayRecording>,
}

/// Frame index as playhead position; films cap at 90k frames,
/// far inside f32's exact-integer range.
#[expect(clippy::cast_precision_loss, reason = "frames capped at 90k")]
const fn frame_position(index: usize) -> f32 {
    index as f32
}

/// Tick as playhead position (same bound as `frame_position`).
#[expect(clippy::cast_precision_loss, reason = "ticks capped at 90k")]
const fn tick_position(tick: u32) -> f32 {
    tick as f32
}

/// Recorder + library + playback state. Owned by `Game`; recording
/// happens in `Game::update`, persistence in `Game` (pure logic here).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplayTheater {
    // --- recording in progress ---
    pub recording: bool,
    pub mode: GameMode,
    pub width: u16,
    pub height: u16,
    pub tick: u32,
    frames: Vec<ReplayFrame>,
    wall_snapshots: Vec<Vec<Point>>,
    highlights: Vec<Highlight>,
    peak_combo: u32,
    // --- library ---
    pub last: Option<ReplayRecording>,
    pub best: Option<ReplayRecording>,
    /// The just-finished run became the stored best.
    pub new_best: bool,
    // --- playback ---
    pub slot: ReplaySlot,
    /// Playhead, in frames (fractional between ticks at slow speed).
    pub cursor: f32,
    pub playing: bool,
    pub speed_index: usize,
    /// Screen to return to when the theater closes.
    pub return_state: GameState,
}

impl Default for ReplayTheater {
    fn default() -> Self {
        Self {
            recording: false,
            mode: GameMode::SinglePlayer,
            width: 0,
            height: 0,
            tick: 0,
            frames: Vec::new(),
            wall_snapshots: Vec::new(),
            highlights: Vec::new(),
            peak_combo: 0,
            last: None,
            best: None,
            new_best: false,
            slot: ReplaySlot::Last,
            cursor: 0.0,
            playing: false,
            speed_index: 2,
            return_state: GameState::Menu,
        }
    }
}

impl ReplayTheater {
    /// Start recording a fresh run. The library (last/best) and
    /// playback settings survive; the in-progress film does not.
    pub fn begin(&mut self, mode: GameMode, width: u16, height: u16) {
        self.recording = true;
        self.mode = mode;
        self.width = width;
        self.height = height;
        self.tick = 0;
        self.frames.clear();
        self.wall_snapshots.clear();
        self.highlights.clear();
        self.peak_combo = 0;
        self.new_best = false;
    }

    /// Record one tick and detect highlights from its event flags.
    pub fn record(&mut self, snapshot: ReplaySnapshot) {
        if !self.recording {
            return;
        }
        self.tick += 1;
        if self.frames.len() >= MAX_REPLAY_FRAMES {
            return;
        }
        self.detect_highlights(&snapshot);
        let mut walls = snapshot.walls;
        walls.sort_by_key(|p| (p.y, p.x));
        walls.dedup();
        let wall_snapshot =
            if let Some(index) = self.wall_snapshots.iter().rposition(|s| *s == walls) {
                u32::try_from(index).unwrap_or(u32::MAX)
            } else {
                self.wall_snapshots.push(walls);
                u32::try_from(self.wall_snapshots.len() - 1).unwrap_or(u32::MAX)
            };
        self.frames.push(ReplayFrame {
            head: snapshot.head,
            len: u16::try_from(snapshot.len).unwrap_or(u16::MAX),
            food: snapshot.food,
            bonus: snapshot.bonus,
            score: snapshot.score,
            food_eaten: snapshot.food_eaten,
            lives: snapshot.lives,
            combo: snapshot.combo,
            level: snapshot.level,
            rivals: snapshot.rivals,
            wall_snapshot,
            events: snapshot.events,
        });
    }

    fn push_highlight(&mut self, kind: HighlightKind, label: String) {
        if self.highlights.len() >= MAX_HIGHLIGHTS {
            return;
        }
        let min_gap = if kind == HighlightKind::NearMiss {
            HIGHLIGHT_MIN_GAP * 4
        } else {
            HIGHLIGHT_MIN_GAP
        };
        if let Some(prev) = self
            .highlights
            .iter()
            .rev()
            .find(|h| h.kind == kind)
            && self.tick.saturating_sub(prev.tick) < min_gap
            && kind != HighlightKind::Death
        {
            return;
        }
        self.highlights.push(Highlight {
            tick: self.tick,
            kind,
            label,
        });
    }

    fn detect_highlights(&mut self, snapshot: &ReplaySnapshot) {
        use replay_event as ev;
        if snapshot.combo > self.peak_combo {
            self.peak_combo = snapshot.combo;
            if snapshot.combo >= 5 && snapshot.combo.is_multiple_of(5) {
                self.push_highlight(
                    HighlightKind::Combo,
                    format!("Combo chain x{}", snapshot.combo),
                );
            }
        }
        if snapshot.events & ev::LEVEL_UP != 0 {
            self.push_highlight(
                HighlightKind::LevelUp,
                format!("Level {} reached", snapshot.level),
            );
        }
        if snapshot.events & ev::ARENA_SHIFT != 0 {
            self.push_highlight(
                HighlightKind::ArenaShift,
                "The arena shifted".to_string(),
            );
        }
        if snapshot.events & ev::RIVAL_DOWN != 0 {
            self.push_highlight(
                HighlightKind::RivalDown,
                "A rival went down".to_string(),
            );
        }
        if snapshot.events & ev::CONTRACT != 0 {
            self.push_highlight(
                HighlightKind::Contract,
                "Contract complete".to_string(),
            );
        }
        if snapshot.events & ev::NEAR_MISS != 0 && snapshot.combo >= 3 {
            self.push_highlight(
                HighlightKind::NearMiss,
                format!("Near miss at combo x{}", snapshot.combo),
            );
        }
        if snapshot.events & ev::DIED != 0 {
            self.push_highlight(HighlightKind::Death, "Death".to_string());
        }
    }

    /// End the run: the film becomes "last run", and the best
    /// human run so far becomes "best run". Returns the recording
    /// when it is worth persisting (any finished film), plus
    /// whether it took the best slot.
    pub fn finish(
        &mut self,
        score: u32,
        food: u32,
        cause: &str,
        bot_driven: bool,
    ) -> Option<(ReplayRecording, bool)> {
        if !self.recording || self.frames.is_empty() {
            self.recording = false;
            return None;
        }
        self.recording = false;
        if self.highlights.last().is_none_or(|h| h.tick != self.tick) {
            self.highlights.push(Highlight {
                tick: self.tick,
                kind: HighlightKind::Finish,
                label: format!("Run ended: {cause}"),
            });
        }
        let recording = ReplayRecording {
            mode: self.mode,
            width: self.width,
            height: self.height,
            score,
            food,
            ticks: self.tick,
            cause: cause.to_string(),
            frames: std::mem::take(&mut self.frames),
            wall_snapshots: std::mem::take(&mut self.wall_snapshots),
            highlights: std::mem::take(&mut self.highlights),
        };
        self.last = Some(recording.clone());
        self.new_best = !bot_driven
            && score > 0
            && self.best.as_ref().is_none_or(|b| {
                score > b.score || (score == b.score && recording.ticks < b.ticks)
            });
        if self.new_best {
            self.best = Some(recording.clone());
        }
        self.slot = ReplaySlot::Last;
        self.cursor = 0.0;
        Some((recording, self.new_best))
    }

    /// Adopt a persisted library (does not touch a live recording).
    pub fn load_store(&mut self, store: ReplayStore) {
        if self.last.is_none() {
            self.last = store.last;
        }
        if self.best.is_none() {
            self.best = store.best;
        }
    }

    #[must_use]
    pub fn store(&self) -> ReplayStore {
        ReplayStore {
            last: self.last.clone(),
            best: self.best.clone(),
        }
    }

    /// The recording currently on screen, if any.
    #[must_use]
    pub fn current(&self) -> Option<&ReplayRecording> {
        match self.slot {
            ReplaySlot::Last => self.last.as_ref().or(self.best.as_ref()),
            ReplaySlot::Best => self.best.as_ref().or(self.last.as_ref()),
        }
    }

    #[must_use]
    pub const fn has_replay(&self) -> bool {
        self.last.is_some() || self.best.is_some()
    }

    /// Open the theater from `return_state`, rewound and playing.
    pub fn open(&mut self, return_state: GameState) {
        self.return_state = return_state;
        self.cursor = 0.0;
        self.playing = self.has_replay();
        if self.slot == ReplaySlot::Best && self.best.is_none() {
            self.slot = ReplaySlot::Last;
        }
    }

    #[must_use]
    pub fn cursor_index(&self) -> usize {
        let Some(recording) = self.current() else {
            return 0;
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "cursor is clamped to the recording"
        )]
        let index = self.cursor.max(0.0) as usize;
        index.min(recording.frames.len().saturating_sub(1))
    }

    #[must_use]
    pub fn speed(&self) -> f32 {
        REPLAY_SPEEDS[self.speed_index.min(REPLAY_SPEEDS.len() - 1)]
    }

    /// Advance playback by `ticks` nominal ticks (scaled by speed).
    /// Returns a highlight the playhead just crossed, for feedback.
    pub fn advance(&mut self, ticks: f32) -> Option<Highlight> {
        if !self.playing {
            return None;
        }
        let (end, highlights) = {
            let recording = self.current()?;
            (
                recording.frames.len().saturating_sub(1),
                recording.highlights.clone(),
            )
        };
        let before = self.cursor;
        self.cursor = ticks.mul_add(self.speed(), self.cursor).min(frame_position(end));
        if self.cursor >= frame_position(end) {
            self.playing = false;
        }
        highlights.into_iter().find(|h| {
            let at = tick_position(h.tick.saturating_sub(1));
            at > before && at <= self.cursor
        })
    }

    fn seek_to(&mut self, frame: f32) {
        if let Some(recording) = self.current() {
            let end = frame_position(recording.frames.len().saturating_sub(1));
            self.cursor = frame.clamp(0.0, end);
        }
    }

    /// Apply a theater control.
    pub fn handle_input(&mut self, input: ReplayInput) -> ReplayAction {
        match input {
            ReplayInput::Back => return ReplayAction::Back,
            ReplayInput::TogglePlay => {
                if self.current().is_some() {
                    // Pressing play at the end rewinds first.
                    let end = self
                        .current()
                        .map_or(0, |r| r.frames.len().saturating_sub(1));
                    if !self.playing && self.cursor_index() >= end && end > 0 {
                        self.cursor = 0.0;
                    }
                    self.playing = !self.playing;
                }
            },
            ReplayInput::StepBack => {
                self.playing = false;
                self.seek_to(self.cursor.floor() - 1.0);
            },
            ReplayInput::StepForward => {
                self.playing = false;
                self.seek_to(self.cursor.floor() + 1.0);
            },
            ReplayInput::SeekBack => self.seek_to(self.cursor - 100.0),
            ReplayInput::SeekForward => self.seek_to(self.cursor + 100.0),
            ReplayInput::SpeedDown => {
                self.speed_index = self.speed_index.saturating_sub(1);
            },
            ReplayInput::SpeedUp => {
                self.speed_index = (self.speed_index + 1).min(REPLAY_SPEEDS.len() - 1);
            },
            ReplayInput::Restart => {
                self.cursor = 0.0;
                self.playing = self.has_replay();
            },
            ReplayInput::SwitchSlot => {
                self.slot = match self.slot {
                    ReplaySlot::Last => ReplaySlot::Best,
                    ReplaySlot::Best => ReplaySlot::Last,
                };
                self.cursor = 0.0;
                self.playing = self.has_replay();
            },
            ReplayInput::NextHighlight | ReplayInput::PrevHighlight => {
                let Some(recording) = self.current() else {
                    return ReplayAction::None;
                };
                let here = u32::try_from(self.cursor_index()).unwrap_or(u32::MAX) + 1;
                let target = if input == ReplayInput::NextHighlight {
                    recording.highlights.iter().find(|h| h.tick > here)
                } else {
                    recording.highlights.iter().rev().find(|h| h.tick < here)
                }
                .cloned();
                if let Some(highlight) = target {
                    self.seek_to(tick_position(highlight.tick.saturating_sub(1)));
                    return ReplayAction::Highlight(highlight);
                }
            },
        }
        ReplayAction::None
    }

    /// Game-over / menu lines about the theater, if a film exists.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.new_best {
            lines.push("New best replay saved — watch it in the Replay Theater (T)".to_string());
        } else if let Some(last) = &self.last {
            lines.push(format!(
                "Replay saved: {} highlights — watch it in the Replay Theater (T)",
                last.highlights.len()
            ));
        }
        lines
    }

    /// Share code for the recording on screen.
    #[must_use]
    pub fn share_code(&self) -> Option<String> {
        self.current().map(encode_share_code)
    }

    /// Import a share code as the "last run" and cue it up.
    ///
    /// # Errors
    /// Returns a human-readable reason when the code is malformed,
    /// truncated, or fails its checksum.
    pub fn import_share_code(&mut self, code: &str) -> Result<(), String> {
        let recording = decode_share_code(code)?;
        self.last = Some(recording);
        self.slot = ReplaySlot::Last;
        self.cursor = 0.0;
        self.playing = true;
        Ok(())
    }
}

// ---------------------------------------------------------------------
// Share codes: checksummed binary, base64url. Varint fields keep a
// typical frame to ~10 bytes before encoding, so a 1,500-tick run
// shares as a few kilobytes of text.
// ---------------------------------------------------------------------

fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = u8::try_from(value & 0x7f).unwrap_or(0);
        value >>= 7;
        if value == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

fn put_zigzag(out: &mut Vec<u8>, value: i64) {
    put_varint(out, u64::try_from((value << 1) ^ (value >> 63)).unwrap_or(0));
}

fn put_delta(out: &mut Vec<u8>, current: u32, previous: u32) {
    put_zigzag(out, i64::from(current) - i64::from(previous));
}

fn put_point_delta(out: &mut Vec<u8>, current: Point, previous: Point) {
    put_zigzag(out, i64::from(current.x) - i64::from(previous.x));
    put_zigzag(out, i64::from(current.y) - i64::from(previous.y));
}

fn put_point(out: &mut Vec<u8>, point: Point) {
    put_varint(out, u64::from(point.x));
    put_varint(out, u64::from(point.y));
}

fn put_str(out: &mut Vec<u8>, text: &str) {
    put_varint(out, text.len() as u64);
    out.extend_from_slice(text.as_bytes());
}

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(char::from(B64[(n >> 18) as usize & 63]));
        out.push(char::from(B64[(n >> 12) as usize & 63]));
        if chunk.len() > 1 {
            out.push(char::from(B64[(n >> 6) as usize & 63]));
        }
        if chunk.len() > 2 {
            out.push(char::from(B64[n as usize & 63]));
        }
    }
    out
}

fn base64url_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut values = Vec::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_whitespace() {
            continue;
        }
        let value = B64
            .iter()
            .position(|&c| char::from(c) == ch)
            .ok_or_else(|| format!("invalid share-code character {ch:?}"))?;
        values.push(u32::try_from(value).unwrap_or(0));
    }
    if values.len() % 4 == 1 {
        return Err("truncated share code".to_string());
    }
    let mut out = Vec::with_capacity(values.len() * 3 / 4);
    for chunk in values.chunks(4) {
        let mut n: u32 = 0;
        for i in 0..4 {
            n = (n << 6) | chunk.get(i).copied().unwrap_or(0);
        }
        out.push(u8::try_from((n >> 16) & 0xff).unwrap_or(0));
        if chunk.len() > 2 {
            out.push(u8::try_from((n >> 8) & 0xff).unwrap_or(0));
        }
        if chunk.len() > 3 {
            out.push(u8::try_from(n & 0xff).unwrap_or(0));
        }
    }
    Ok(out)
}

/// Encode a recording as a portable share code.
#[must_use]
#[expect(clippy::too_many_lines, reason = "one field per line, kept together")]
pub fn encode_share_code(recording: &ReplayRecording) -> String {
    let mut out = Vec::new();
    out.extend_from_slice(b"SNR3");
    let mode_index = GameMode::ALL
        .iter()
        .position(|&m| m == recording.mode)
        .unwrap_or(0);
    put_varint(&mut out, mode_index as u64);
    put_varint(&mut out, u64::from(recording.width));
    put_varint(&mut out, u64::from(recording.height));
    put_varint(&mut out, u64::from(recording.score));
    put_varint(&mut out, u64::from(recording.food));
    put_varint(&mut out, u64::from(recording.ticks));
    put_str(&mut out, &recording.cause);
    put_varint(&mut out, recording.wall_snapshots.len() as u64);
    for snapshot in &recording.wall_snapshots {
        put_varint(&mut out, snapshot.len() as u64);
        for &point in snapshot {
            put_point(&mut out, point);
        }
    }
    put_varint(&mut out, recording.frames.len() as u64);
    // Frames delta-encode against the previous frame behind a
    // change mask: heads move one cell, score/food/combo creep,
    // food sits still — an ordinary tick costs ~12 bytes.
    // Mask bits: 0 len, 1 food, 2 bonus, 3 score, 4 food_eaten,
    // 5 lives, 6 combo, 7 level, 8 wall_snapshot, 9 events,
    // 10 rival count.
    let mut prev = ReplayFrame {
        head: Point { x: 0, y: 0 },
        len: 0,
        food: Point { x: 0, y: 0 },
        bonus: None,
        score: 0,
        food_eaten: 0,
        lives: 0,
        combo: 0,
        level: 0,
        rivals: Vec::new(),
        wall_snapshot: 0,
        events: 0,
    };
    for frame in &recording.frames {
        put_point_delta(&mut out, frame.head, prev.head);
        let mut mask: u64 = 0;
        if frame.len != prev.len {
            mask |= 1 << 0;
        }
        if frame.food != prev.food {
            mask |= 1 << 1;
        }
        if frame.bonus != prev.bonus {
            mask |= 1 << 2;
        }
        if frame.score != prev.score {
            mask |= 1 << 3;
        }
        if frame.food_eaten != prev.food_eaten {
            mask |= 1 << 4;
        }
        if frame.lives != prev.lives {
            mask |= 1 << 5;
        }
        if frame.combo != prev.combo {
            mask |= 1 << 6;
        }
        if frame.level != prev.level {
            mask |= 1 << 7;
        }
        if frame.wall_snapshot != prev.wall_snapshot {
            mask |= 1 << 8;
        }
        if frame.events != prev.events {
            mask |= 1 << 9;
        }
        if frame.rivals.len() != prev.rivals.len() {
            mask |= 1 << 10;
        }
        put_varint(&mut out, mask);
        if mask & (1 << 0) != 0 {
            put_delta(&mut out, u32::from(frame.len), u32::from(prev.len));
        }
        if mask & (1 << 1) != 0 {
            put_point_delta(&mut out, frame.food, prev.food);
        }
        if mask & (1 << 2) != 0 {
            match frame.bonus {
                Some(bonus) => {
                    out.push(1);
                    put_point_delta(&mut out, bonus, prev.bonus.unwrap_or(Point { x: 0, y: 0 }));
                },
                None => out.push(0),
            }
        }
        if mask & (1 << 3) != 0 {
            put_delta(&mut out, frame.score, prev.score);
        }
        if mask & (1 << 4) != 0 {
            put_delta(&mut out, frame.food_eaten, prev.food_eaten);
        }
        if mask & (1 << 5) != 0 {
            put_delta(&mut out, frame.lives, prev.lives);
        }
        if mask & (1 << 6) != 0 {
            put_delta(&mut out, frame.combo, prev.combo);
        }
        if mask & (1 << 7) != 0 {
            put_delta(&mut out, frame.level, prev.level);
        }
        if mask & (1 << 8) != 0 {
            put_delta(&mut out, frame.wall_snapshot, prev.wall_snapshot);
        }
        if mask & (1 << 9) != 0 {
            put_varint(&mut out, u64::from(frame.events));
        }
        if mask & (1 << 10) != 0 {
            put_varint(&mut out, frame.rivals.len() as u64);
        }
        for (index, rival) in frame.rivals.iter().enumerate() {
            let prev_rival = prev.rivals.get(index);
            // Packed byte: alive, personality (2 bits), moved, len changed.
            let moved = prev_rival.is_none_or(|r| r.head != rival.head);
            let len_changed = prev_rival.is_none_or(|r| r.len != rival.len);
            let packed = u8::from(rival.alive)
                | (rival.personality & 0b11) << 1
                | u8::from(moved) << 3
                | u8::from(len_changed) << 4;
            out.push(packed);
            if moved {
                put_point_delta(
                    &mut out,
                    rival.head,
                    prev_rival.map_or(Point { x: 0, y: 0 }, |r| r.head),
                );
            }
            if len_changed {
                put_delta(
                    &mut out,
                    u32::from(rival.len),
                    prev_rival.map_or(0, |r| u32::from(r.len)),
                );
            }
        }
        prev = frame.clone();
    }
    put_varint(&mut out, recording.highlights.len() as u64);
    for highlight in &recording.highlights {
        put_varint(&mut out, u64::from(highlight.tick));
        out.push(highlight.kind.code());
        put_str(&mut out, &highlight.label);
    }
    let checksum = fnv1a(&out);
    out.extend_from_slice(&checksum.to_be_bytes());
    format!("{SHARE_CODE_PREFIX}{}", base64url_encode(&out))
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let byte = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| "truncated share code".to_string())?;
        self.pos += 1;
        Ok(byte)
    }

    fn varint(&mut self) -> Result<u64, String> {
        let mut value: u64 = 0;
        let mut shift = 0;
        loop {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
            if shift >= 64 {
                return Err("share-code number too large".to_string());
            }
        }
    }

    fn bounded(&mut self, max: u64, what: &str) -> Result<u64, String> {
        let value = self.varint()?;
        if value > max {
            return Err(format!("share-code {what} out of range"));
        }
        Ok(value)
    }

    fn zigzag(&mut self) -> Result<i64, String> {
        let value = self.varint()?;
        let decoded = i64::try_from(value >> 1).unwrap_or(i64::MAX);
        Ok(if value & 1 == 1 { -decoded - 1 } else { decoded })
    }

    fn delta(&mut self, previous: u32) -> Result<u32, String> {
        let value = i64::from(previous) + self.zigzag()?;
        u32::try_from(value).map_err(|_| "share-code value out of range".to_string())
    }

    fn point_delta(&mut self, previous: Point) -> Result<Point, String> {
        let x = i64::from(previous.x) + self.zigzag()?;
        let y = i64::from(previous.y) + self.zigzag()?;
        Ok(Point {
            x: u16::try_from(x).map_err(|_| "share-code coordinate out of range".to_string())?,
            y: u16::try_from(y).map_err(|_| "share-code coordinate out of range".to_string())?,
        })
    }

    fn u32_field(&mut self) -> Result<u32, String> {
        u32::try_from(self.varint()?).map_err(|_| "share-code number too large".to_string())
    }

    fn point(&mut self) -> Result<Point, String> {
        let x = u16::try_from(self.bounded(4096, "coordinate")?)
            .map_err(|_| "share-code coordinate out of range".to_string())?;
        let y = u16::try_from(self.bounded(4096, "coordinate")?)
            .map_err(|_| "share-code coordinate out of range".to_string())?;
        Ok(Point { x, y })
    }

    fn text(&mut self) -> Result<String, String> {
        let len = usize::try_from(self.bounded(4096, "text length")?)
            .map_err(|_| "share-code text too long".to_string())?;
        let end = self
            .pos
            .checked_add(len)
            .filter(|&end| end <= self.bytes.len())
            .ok_or_else(|| "truncated share code".to_string())?;
        let text = String::from_utf8(self.bytes[self.pos..end].to_vec())
            .map_err(|_| "share-code text is not UTF-8".to_string())?;
        self.pos = end;
        Ok(text)
    }
}

/// Decode a share code back into a watchable recording.
///
/// # Errors
/// Returns a human-readable reason for a wrong prefix, bad
/// characters, truncation, out-of-range fields, or a checksum
/// mismatch (the usual sign of a copy/paste accident).
#[expect(clippy::too_many_lines, reason = "one field per line, kept together")]
pub fn decode_share_code(code: &str) -> Result<ReplayRecording, String> {
    let payload = code
        .trim()
        .strip_prefix(SHARE_CODE_PREFIX)
        .ok_or_else(|| format!("share code must start with {SHARE_CODE_PREFIX}"))?;
    let bytes = base64url_decode(payload)?;
    if bytes.len() < 8 {
        return Err("truncated share code".to_string());
    }
    let (body, checksum_bytes) = bytes.split_at(bytes.len() - 4);
    let stored = u32::from_be_bytes(
        checksum_bytes
            .try_into()
            .map_err(|_| "truncated share code".to_string())?,
    );
    if fnv1a(body) != stored {
        return Err("share code checksum mismatch (copy/paste damage?)".to_string());
    }
    let mut reader = Reader { bytes: body, pos: 0 };
    let magic: Vec<u8> = (0..4).map(|_| reader.byte()).collect::<Result<_, _>>()?;
    if magic != b"SNR3" {
        return Err("not a snake replay share code".to_string());
    }
    let mode_index = usize::try_from(reader.bounded(10_000, "mode")?)
        .map_err(|_| "share-code mode out of range".to_string())?;
    let mode = *GameMode::ALL
        .get(mode_index)
        .ok_or_else(|| "share-code mode out of range".to_string())?;
    let width = u16::try_from(reader.bounded(512, "board width")?)
        .map_err(|_| "share-code board out of range".to_string())?;
    let height = u16::try_from(reader.bounded(512, "board height")?)
        .map_err(|_| "share-code board out of range".to_string())?;
    if width < 4 || height < 4 {
        return Err("share-code board too small".to_string());
    }
    let score = reader.u32_field()?;
    let food = reader.u32_field()?;
    let ticks = reader.u32_field()?;
    let cause = reader.text()?;
    let snapshot_count = reader.bounded(10_000, "wall snapshot count")?;
    let mut wall_snapshots = Vec::new();
    for _ in 0..snapshot_count {
        let count = reader.bounded(100_000, "wall count")?;
        let mut snapshot = Vec::new();
        for _ in 0..count {
            snapshot.push(reader.point()?);
        }
        wall_snapshots.push(snapshot);
    }
    let frame_count = reader.bounded(MAX_REPLAY_FRAMES as u64, "frame count")?;
    let mut frames: Vec<ReplayFrame> = Vec::new();
    for _ in 0..frame_count {
        let prev = frames.last().cloned().unwrap_or(ReplayFrame {
            head: Point { x: 0, y: 0 },
            len: 0,
            food: Point { x: 0, y: 0 },
            bonus: None,
            score: 0,
            food_eaten: 0,
            lives: 0,
            combo: 0,
            level: 0,
            rivals: Vec::new(),
            wall_snapshot: 0,
            events: 0,
        });
        let head = reader.point_delta(prev.head)?;
        let mask = reader.bounded(0x7ff, "frame mask")?;
        let len = if mask & (1 << 0) != 0 {
            u16::try_from(reader.delta(u32::from(prev.len))?)
                .map_err(|_| "share-code snake length out of range".to_string())?
        } else {
            prev.len
        };
        let food_pos = if mask & (1 << 1) != 0 {
            reader.point_delta(prev.food)?
        } else {
            prev.food
        };
        let bonus = if mask & (1 << 2) != 0 {
            match reader.byte()? {
                0 => None,
                1 => Some(reader.point_delta(prev.bonus.unwrap_or(Point { x: 0, y: 0 }))?),
                _ => return Err("corrupt share code".to_string()),
            }
        } else {
            prev.bonus
        };
        let frame_score = if mask & (1 << 3) != 0 {
            reader.delta(prev.score)?
        } else {
            prev.score
        };
        let food_eaten = if mask & (1 << 4) != 0 {
            reader.delta(prev.food_eaten)?
        } else {
            prev.food_eaten
        };
        let lives = if mask & (1 << 5) != 0 {
            reader.delta(prev.lives)?
        } else {
            prev.lives
        };
        let combo = if mask & (1 << 6) != 0 {
            reader.delta(prev.combo)?
        } else {
            prev.combo
        };
        let level = if mask & (1 << 7) != 0 {
            reader.delta(prev.level)?
        } else {
            prev.level
        };
        let wall_snapshot = if mask & (1 << 8) != 0 {
            reader.delta(prev.wall_snapshot)?
        } else {
            prev.wall_snapshot
        };
        let events = if mask & (1 << 9) != 0 {
            u16::try_from(reader.bounded(u64::from(u16::MAX), "events")?)
                .map_err(|_| "share-code events out of range".to_string())?
        } else {
            prev.events
        };
        let rival_count = if mask & (1 << 10) != 0 {
            reader.bounded(16, "rival count")?
        } else {
            prev.rivals.len() as u64
        };
        let mut rivals = Vec::new();
        for index in 0..rival_count {
            let prev_rival = prev.rivals.get(usize::try_from(index).unwrap_or(usize::MAX));
            let packed = reader.byte()?;
            let alive = packed & 1 != 0;
            let personality = (packed >> 1) & 0b11;
            let moved = packed & (1 << 3) != 0;
            let len_changed = packed & (1 << 4) != 0;
            let rival_head = if moved {
                reader.point_delta(prev_rival.map_or(Point { x: 0, y: 0 }, |r| r.head))?
            } else {
                prev_rival.map_or(Point { x: 0, y: 0 }, |r| r.head)
            };
            let rival_len = if len_changed {
                u16::try_from(reader.delta(prev_rival.map_or(0, |r| u32::from(r.len)))?)
                    .map_err(|_| "share-code rival length out of range".to_string())?
            } else {
                prev_rival.map_or(0, |r| r.len)
            };
            rivals.push(RivalFrame {
                head: rival_head,
                len: rival_len,
                alive,
                personality,
            });
        }
        frames.push(ReplayFrame {
            head,
            len,
            food: food_pos,
            bonus,
            score: frame_score,
            food_eaten,
            lives,
            combo,
            level,
            rivals,
            wall_snapshot,
            events,
        });
    }
    let highlight_count = reader.bounded(4096, "highlight count")?;
    let mut highlights = Vec::new();
    for _ in 0..highlight_count {
        let tick = reader.u32_field()?;
        let kind = HighlightKind::from_code(reader.byte()?)
            .ok_or_else(|| "corrupt share code".to_string())?;
        let label = reader.text()?;
        highlights.push(Highlight { tick, kind, label });
    }
    if reader.pos != body.len() {
        return Err("share code has trailing data".to_string());
    }
    Ok(ReplayRecording {
        mode,
        width,
        height,
        score,
        food,
        ticks,
        cause,
        frames,
        wall_snapshots,
        highlights,
    })
}

impl Game {
    /// Open the Replay Theater from `return_state`, loading the
    /// persisted library first when this session has none yet.
    pub fn open_replay_theater(&mut self, return_state: GameState) {
        self.load_replay_library();
        self.replay.open(return_state);
        self.state = GameState::ReplayTheater;
        if let Some(recording) = self.replay.current() {
            let label = recording.summary_lines().into_iter().next().unwrap_or_default();
            self.announcer.push(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Replay,
                format!("Replay Theater: {label}"),
            );
        }
    }

    /// Handle one theater control; closing returns to the screen
    /// the theater was opened from.
    pub fn handle_replay_input(&mut self, input: ReplayInput) {
        match self.replay.handle_input(input) {
            ReplayAction::Back => {
                self.state = self.replay.return_state;
                self.emit_audio(crate::audio::AudioEvent::UiBack);
            },
            ReplayAction::Highlight(highlight) => {
                self.emit_audio(crate::audio::AudioEvent::ReplayHighlight);
                self.announcer.push(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Replay,
                    format!("Highlight at tick {}: {}", highlight.tick, highlight.label),
                );
            },
            ReplayAction::None => {},
        }
    }

    /// Advance theater playback one nominal tick (frontends call
    /// this at the game tick rate while the theater is open).
    pub fn tick_replay(&mut self) {
        if self.state != GameState::ReplayTheater {
            return;
        }
        if let Some(highlight) = self.replay.advance(1.0) {
            self.emit_audio(crate::audio::AudioEvent::ReplayHighlight);
            self.announcer.push(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Replay,
                format!("Highlight: {}", highlight.label),
            );
        }
    }
}
