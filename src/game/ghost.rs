//! Ghost Rival: your best run races you, live, in every supported mode.
//!
//! Playtest evidence (2026-12-26) showed runs lasting thousands of ticks
//! with nothing to chase moment to moment: the high score is a static
//! number, and the old ghost was a Speedrun-only direction list saved
//! only on a win, rendered as a dark-grey snake that never grew, absent
//! from the web frontend entirely. A run had no rival and no pace.
//!
//! The ghost rival fixes that vertically. Every supported run is
//! recorded frame by frame (head cell, length, score, food). The best
//! recorded run per mode and board size is kept in `ghost_rivals.json`;
//! on the next run that ghost replays beside you as a translucent
//! spectral snake with its real recorded length, the HUD shows live
//! pace (`Ghost +120 (+2 food)`), every food you eat produces a split
//! against the ghost's split for the same food (`GHOST -14t` popup +
//! sound when you fall behind, rising chime when ahead), and overtakes
//! are counted. Beat the ghost's final score and your run becomes the
//! new ghost. Bot-driven runs never overwrite the stored ghost.
//!
//! The ghost is a recording, not a simulation: it cannot collide, eat,
//! or be eaten, and it replays exactly even though the board (arena
//! walls, food placement) differs between runs. Its body is rebuilt
//! from the recorded head trail, stopping at respawn teleports so it
//! never streaks across the board.

use serde::{Deserialize, Serialize};

use super::GameMode;
use crate::snake::Point;

/// Recording cap: 90k ticks is 2.5 hours at 10 ticks/s. Past this the
/// run still races the ghost, it just stops being recordable.
pub const MAX_FRAMES: usize = 90_000;
/// A run must eat at least this much food to become a ghost, so a
/// lucky pickup in the first seconds never becomes the rival.
pub const MIN_FOOD_FOR_GHOST: u32 = 3;
/// File the per-mode best runs persist to (next to `stats.json`).
pub const GHOST_STORE_FILE: &str = "ghost_rivals.json";

/// One recorded tick: `(head_x, head_y, length, score, food)`.
/// Serializes as a bare JSON array so a long run stays compact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostFrame(pub u16, pub u16, pub u16, pub u32, pub u32);

impl GhostFrame {
    #[must_use]
    pub const fn head(self) -> Point {
        Point {
            x: self.0,
            y: self.1,
        }
    }
    #[must_use]
    #[expect(clippy::len_without_is_empty, reason = "recorded snake length, never empty")]
    pub const fn len(self) -> usize {
        self.2 as usize
    }
    #[must_use]
    pub const fn score(self) -> u32 {
        self.3
    }
    #[must_use]
    pub const fn food(self) -> u32 {
        self.4
    }
}

/// A complete recorded run: the rival for its mode and board size.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GhostRun {
    pub mode: GameMode,
    pub width: u16,
    pub height: u16,
    pub score: u32,
    pub food: u32,
    /// Total ticks the run lasted (frames may be capped below this).
    pub ticks: u32,
    pub frames: Vec<GhostFrame>,
    /// `splits[i]` is the tick at which food `i + 1` was eaten.
    pub splits: Vec<u32>,
}

impl GhostRun {
    /// Does a run ending with `score` in `ticks` beat this ghost?
    /// Higher score wins; equal score goes to the faster run.
    #[must_use]
    pub const fn is_beaten_by(&self, score: u32, ticks: u32) -> bool {
        score > self.score || (score == self.score && ticks < self.ticks)
    }

    /// Tick at which the ghost ate its `food`-th food (1-based).
    #[must_use]
    pub fn split_tick(&self, food: u32) -> Option<u32> {
        food.checked_sub(1)
            .and_then(|i| self.splits.get(i as usize).copied())
    }
}

/// Every stored ghost, one per mode and board size.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GhostStore {
    pub runs: Vec<GhostRun>,
}

impl GhostStore {
    #[must_use]
    pub fn get(&self, mode: GameMode, width: u16, height: u16) -> Option<&GhostRun> {
        self.runs
            .iter()
            .find(|r| r.mode == mode && r.width == width && r.height == height)
    }

    /// Insert `run`, replacing the stored ghost for its mode/board if
    /// it beats it. Returns whether the store changed.
    pub fn upsert(&mut self, run: GhostRun) -> bool {
        if let Some(existing) = self
            .runs
            .iter_mut()
            .find(|r| r.mode == run.mode && r.width == run.width && r.height == run.height)
        {
            if existing.is_beaten_by(run.score, run.ticks) {
                *existing = run;
                true
            } else {
                false
            }
        } else {
            self.runs.push(run);
            true
        }
    }
}

/// A split comparison at the moment the player eats a food the ghost
/// also ate. Positive `delta_ticks` means the player got there first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostSplit {
    pub food: u32,
    pub delta_ticks: i64,
}

impl GhostSplit {
    #[must_use]
    pub const fn ahead(self) -> bool {
        self.delta_ticks >= 0
    }
}

/// Live pace against the ghost at the same elapsed tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GhostPace {
    pub score_delta: i64,
    pub food_delta: i64,
    /// The ghost's recording has ended; its final score is the target.
    pub ghost_done: bool,
}

/// Per-run ghost state. Owned by `Game`; recording and racing happen
/// in `Game::update`, persistence in `Game` (this type is pure logic).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GhostRival {
    pub active: bool,
    pub mode: GameMode,
    pub width: u16,
    pub height: u16,
    /// Ticks recorded/raced so far this run.
    pub tick: u32,
    pub frames: Vec<GhostFrame>,
    pub splits: Vec<u32>,
    /// The stored best run being raced, if one exists.
    pub best: Option<GhostRun>,
    pub last_split: Option<GhostSplit>,
    /// Times the score lead changed hands this run.
    pub overtakes: u32,
    /// Whether the player currently leads on score (`None` = tied/none).
    pub ahead: Option<bool>,
    /// Set by `finish` when this run becomes the new ghost.
    pub new_best: bool,
    /// The recording `finish` produced, kept for inspection.
    pub last_run: Option<GhostRun>,
    pub finished: bool,
}

impl GhostRival {
    /// Modes with another snake, an authored board, or no real ending
    /// keep their own structure; everything else gets a ghost rival.
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        !matches!(
            mode,
            GameMode::Campaign
                | GameMode::LocalMultiplayer
                | GameMode::OnlineMultiplayer
                | GameMode::MassiveMultiplayer
                | GameMode::Tournament
                | GameMode::PlayerVsBot
                | GameMode::BotVsBot
                | GameMode::BattleRoyale
                | GameMode::Maze
                | GameMode::Cave
                | GameMode::Dungeon
                | GameMode::DungeonCrawler
                | GameMode::CustomLevel
                | GameMode::PacMan
                | GameMode::CaptureTheFlag
                | GameMode::Tron
                | GameMode::Sandbox
                | GameMode::Zen
                | GameMode::Fortress
                | GameMode::TurfWar
                | GameMode::KingOfTheHill
        )
    }

    /// Start recording a fresh run, racing `best` if there is one.
    pub fn begin(&mut self, mode: GameMode, width: u16, height: u16, best: Option<GhostRun>) {
        *self = Self {
            active: Self::mode_supported(mode),
            mode,
            width,
            height,
            best: if Self::mode_supported(mode) {
                best
            } else {
                None
            },
            ..Self::default()
        };
    }

    /// Record one tick. Returns a split when this tick's food count
    /// crossed a food the ghost also ate, for popup/sound feedback.
    pub fn record(
        &mut self,
        head: Point,
        len: usize,
        score: u32,
        food: u32,
    ) -> Option<GhostSplit> {
        if !self.active || self.finished {
            return None;
        }
        self.tick += 1;
        if self.frames.len() < MAX_FRAMES {
            self.frames.push(GhostFrame(
                head.x,
                head.y,
                u16::try_from(len).unwrap_or(u16::MAX),
                score,
                food,
            ));
        }
        let mut split = None;
        while u32::try_from(self.splits.len()).unwrap_or(u32::MAX) < food {
            self.splits.push(self.tick);
            let eaten = u32::try_from(self.splits.len()).unwrap_or(u32::MAX);
            if let Some(ghost_tick) = self.best.as_ref().and_then(|b| b.split_tick(eaten)) {
                split = Some(GhostSplit {
                    food: eaten,
                    delta_ticks: i64::from(ghost_tick) - i64::from(self.tick),
                });
            }
        }
        if let Some(s) = split {
            self.last_split = Some(s);
        }
        if let Some(pace) = self.pace(score, food)
            && pace.score_delta != 0
        {
            let now_ahead = pace.score_delta > 0;
            if let Some(was_ahead) = self.ahead
                && was_ahead != now_ahead
            {
                self.overtakes += 1;
            }
            self.ahead = Some(now_ahead);
        }
        split
    }

    /// The ghost's frame at the player's current elapsed tick.
    #[must_use]
    pub fn ghost_frame(&self) -> Option<GhostFrame> {
        let best = self.best.as_ref()?;
        if self.tick == 0 || best.frames.is_empty() {
            return None;
        }
        let idx = (self.tick as usize - 1).min(best.frames.len() - 1);
        Some(best.frames[idx])
    }

    /// The ghost's body right now, head first, rebuilt from its head
    /// trail at its recorded length. Stops at respawn teleports.
    #[must_use]
    pub fn ghost_body(&self) -> Vec<Point> {
        let Some(best) = self.best.as_ref() else {
            return Vec::new();
        };
        if self.tick == 0 || best.frames.is_empty() {
            return Vec::new();
        }
        let idx = (self.tick as usize - 1).min(best.frames.len() - 1);
        let want = best.frames[idx].len().max(1);
        let mut body: Vec<Point> = Vec::with_capacity(want);
        let mut i = idx + 1;
        while i > 0 && body.len() < want {
            i -= 1;
            let cell = best.frames[i].head();
            if let Some(&prev) = body.last() {
                if cell == prev {
                    continue;
                }
                let dx = i32::from(cell.x) - i32::from(prev.x);
                let dy = i32::from(cell.y) - i32::from(prev.y);
                let wrapped = (dx.abs() == i32::from(self.width) - 1 && dy == 0)
                    || (dy.abs() == i32::from(self.height) - 1 && dx == 0);
                if dx.abs() + dy.abs() > 1 && !wrapped {
                    break; // respawn teleport: the trail restarts here
                }
            }
            body.push(cell);
        }
        body
    }

    /// Live pace: player minus ghost at the same elapsed tick. Once
    /// the ghost's recording ends, pace is against its final score.
    #[must_use]
    pub fn pace(&self, score: u32, food: u32) -> Option<GhostPace> {
        let best = self.best.as_ref()?;
        let frame = self.ghost_frame()?;
        Some(GhostPace {
            score_delta: i64::from(score) - i64::from(frame.score()),
            food_delta: i64::from(food) - i64::from(frame.food()),
            ghost_done: self.tick >= best.ticks,
        })
    }

    /// HUD fragment, e.g. `Ghost +120 (+2 food)` or `Ghost beaten!`.
    #[must_use]
    pub fn hud_label(&self, score: u32, food: u32) -> Option<String> {
        let best = self.best.as_ref()?;
        let pace = self.pace(score, food)?;
        if pace.ghost_done {
            if score > best.score {
                return Some("Ghost beaten!".to_string());
            }
            return Some(format!("Ghost done: {} to beat", best.score - score + 1));
        }
        let food_part = match pace.food_delta {
            0 => String::new(),
            d if d > 0 => format!(" (+{d} food)"),
            d => format!(" ({d} food)"),
        };
        Some(format!("Ghost {:+}{food_part}", pace.score_delta))
    }

    /// Time-rewind support: forget everything recorded after `tick`
    /// so the recording stays a truthful trail of the run as played.
    pub fn truncate_to(&mut self, tick: u32) {
        if tick >= self.tick {
            return;
        }
        self.tick = tick;
        self.frames.truncate(tick as usize);
        self.splits.retain(|&t| t <= tick);
        self.last_split = None;
        self.finished = false;
        self.new_best = false;
    }

    /// End the run. Returns the recording when it becomes the new
    /// ghost (first qualifying run, or it beat the stored best).
    pub fn finish(&mut self, score: u32, food: u32) -> Option<GhostRun> {
        if !self.active || self.finished {
            return None;
        }
        self.finished = true;
        if food < MIN_FOOD_FOR_GHOST || score == 0 {
            return None;
        }
        let beats = self
            .best
            .as_ref()
            .is_none_or(|b| b.is_beaten_by(score, self.tick));
        if !beats {
            return None;
        }
        self.new_best = true;
        let run = GhostRun {
            mode: self.mode,
            width: self.width,
            height: self.height,
            score,
            food,
            ticks: self.tick,
            frames: std::mem::take(&mut self.frames),
            splits: self.splits.clone(),
        };
        self.last_run = Some(run.clone());
        Some(run)
    }

    /// Game-over report lines about the race, if there was one.
    #[must_use]
    pub fn summary_lines(&self, score: u32) -> Vec<String> {
        let mut lines = Vec::new();
        if self.new_best {
            lines.push(format!("New ghost set: {score} pts — race it next run"));
            return lines;
        }
        if let Some(best) = &self.best {
            if score > best.score {
                lines.push(format!(
                    "Ghost beaten: {score} vs {} (+{})",
                    best.score,
                    score - best.score
                ));
            } else {
                lines.push(format!(
                    "Ghost wins: {} vs {score} ({} short)",
                    best.score,
                    best.score - score
                ));
            }
            if self.overtakes > 0 {
                lines.push(format!("Lead changes vs ghost: {}", self.overtakes));
            }
            if let Some(split) = self.last_split {
                lines.push(format!(
                    "Last split (food {}): {:+} ticks",
                    split.food, split.delta_ticks
                ));
            }
        }
        lines
    }
}
