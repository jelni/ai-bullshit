//! Run director: the scoring, combo, death and run-summary subsystem.
//!
//! Before this module the run economy was three loose fields and a
//! wall-clock check: `combo` incremented whenever food was eaten within
//! five *real* seconds of the previous bite and multiplied the score
//! directly, with no cap and no decay. At human speed that was merely
//! generous; at autopilot/headless speed (or on `GodMode` tick rates) the
//! chain grew into the hundreds and score grew quadratically — playtests
//! recorded 836,054 points for 634 food. Death was just as loose:
//! `just_died` was set on death and never cleared until reset, so the
//! border flashed red for the rest of the run and respawns had no grace
//! period at all.
//!
//! The director replaces that with a tick-based economy that behaves the
//! same at every tick rate and in headless simulation:
//!
//! * **Combo meter** — eating starts/continues a chain. The window to
//!   keep the chain alive is measured in game ticks and *shrinks* as the
//!   chain grows (44 ticks down to 18), so long chains are a skill, not
//!   an accident of frame rate. The score multiplier is tiered and capped
//!   at x8; the chain itself can keep climbing for the summary/bragging.
//! * **Score ledger** — every point the director awards is booked by
//!   source (food, bonus, pickup, other), so the game-over summary can
//!   show where a score actually came from.
//! * **Death/respawn lifecycle** — deaths are counted with their causes,
//!   the death flash is timed (12 ticks), and a respawn grants a grace
//!   window (20 ticks) during which a further death cannot chain-kill a
//!   run that still has lives to spare. Dying breaks the combo chain.
//! * **Run summary** — a graded report card (S/A/B/C/D) with food, best
//!   chain, deaths, survival ticks, longest food gap and the ledger,
//!   rendered on the game-over screen of both frontends.

use serde::{Deserialize, Serialize};

/// Ticks a fresh chain gives you to eat again before it lapses.
pub const COMBO_WINDOW_START: u32 = 44;
/// The window never shrinks below this, however long the chain gets.
pub const COMBO_WINDOW_MIN: u32 = 18;
/// Hard cap on the score multiplier, however long the chain gets.
pub const COMBO_MULTIPLIER_CAP: u32 = 8;
/// Ticks of post-respawn grace during which death cannot chain-kill.
pub const RESPAWN_GRACE_TICKS: u32 = 20;
/// Ticks the death flash (`just_died`) stays lit after a death.
pub const DEATH_FLASH_TICKS: u32 = 12;

/// Chain lengths at which the multiplier steps up: chain >= threshold
/// earns the corresponding multiplier (index + 1).
const TIER_THRESHOLDS: [u32; 8] = [1, 4, 8, 13, 19, 26, 34, 44];

/// Where a point came from, for the score ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScoreSource {
    Food,
    Bonus,
    Pickup,
    Other,
}

/// Tick-based combo meter: chain, shrinking window, tiered multiplier.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ComboMeter {
    /// Current chain length (consecutive eats inside the window).
    pub chain: u32,
    /// Best chain reached this run.
    pub best_chain: u32,
    /// Ticks since the last eat; the chain lapses past `window()`.
    pub ticks_since_eat: u32,
    /// Whether a chain is currently alive.
    pub active: bool,
}

impl ComboMeter {
    /// Window (ticks) the current chain allows before it lapses. It
    /// shrinks by one tick per chain link, floored at `COMBO_WINDOW_MIN`.
    #[must_use]
    pub const fn window(&self) -> u32 {
        let shrunk = COMBO_WINDOW_START.saturating_sub(self.chain);
        if shrunk < COMBO_WINDOW_MIN {
            COMBO_WINDOW_MIN
        } else {
            shrunk
        }
    }

    /// Score multiplier for the current chain, tiered and capped.
    #[must_use]
    pub fn multiplier(&self) -> u32 {
        if !self.active {
            return 1;
        }
        let tiers = TIER_THRESHOLDS
            .iter()
            .filter(|&&threshold| self.chain >= threshold)
            .count();
        u32::try_from(tiers).unwrap_or(1).clamp(1, COMBO_MULTIPLIER_CAP)
    }

    /// Fraction of the window remaining, 0.0..=1.0 (for the HUD bar).
    #[must_use]
    pub fn window_fraction(&self) -> f32 {
        if !self.active {
            return 0.0;
        }
        let window = self.window();
        let remaining = window.saturating_sub(self.ticks_since_eat);
        f32::from(u16::try_from(remaining).unwrap_or(u16::MAX))
            / f32::from(u16::try_from(window).unwrap_or(u16::MAX))
    }

    /// Register an eat. Returns `(chain, multiplier)` after the eat.
    pub fn register_eat(&mut self) -> (u32, u32) {
        if self.active && self.ticks_since_eat <= self.window() {
            self.chain = self.chain.saturating_add(1);
        } else {
            self.chain = 1;
        }
        self.active = true;
        self.ticks_since_eat = 0;
        self.best_chain = self.best_chain.max(self.chain);
        (self.chain, self.multiplier())
    }

    /// Advance one tick; lapses the chain when the window runs out.
    /// Returns true on the tick the chain lapses.
    pub const fn on_tick(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.ticks_since_eat = self.ticks_since_eat.saturating_add(1);
        if self.ticks_since_eat > self.window() {
            self.active = false;
            self.chain = 0;
            return true;
        }
        false
    }

    /// Break the chain immediately (death, reset).
    pub const fn break_chain(&mut self) {
        self.active = false;
        self.chain = 0;
        self.ticks_since_eat = 0;
    }

    /// HUD label with a draining window bar, e.g.
    /// `Combo x4 chain 13 [#####-----]`. Empty when no chain is alive.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if !self.active || self.chain < 2 {
            return String::new();
        }
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "fraction is 0.0..=1.0")]
        let filled = (self.window_fraction() * 10.0).round() as usize;
        let bar: String = "#".repeat(filled.min(10)) + &"-".repeat(10 - filled.min(10));
        format!("Combo x{} chain {} [{bar}]", self.multiplier(), self.chain)
    }
}

/// Points booked by source over a run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreLedger {
    pub food: u32,
    pub bonus: u32,
    pub pickup: u32,
    pub other: u32,
}

impl ScoreLedger {
    pub const fn award(&mut self, source: ScoreSource, points: u32) {
        let slot = match source {
            ScoreSource::Food => &mut self.food,
            ScoreSource::Bonus => &mut self.bonus,
            ScoreSource::Pickup => &mut self.pickup,
            ScoreSource::Other => &mut self.other,
        };
        *slot = slot.saturating_add(points);
    }

    #[must_use]
    pub const fn total(&self) -> u32 {
        self.food
            .saturating_add(self.bonus)
            .saturating_add(self.pickup)
            .saturating_add(self.other)
    }
}

/// The whole run-economy state for one run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RunDirector {
    pub combo: ComboMeter,
    pub ledger: ScoreLedger,
    /// Monotonic ticks this run (never wraps, unlike `tick_counter`).
    pub ticks: u64,
    /// Food + bonus eaten through the director.
    pub eats: u32,
    /// Deaths taken this run (grace-saved deaths do not count).
    pub deaths: u32,
    /// Cause of each death, in order.
    pub death_causes: Vec<String>,
    /// Longest stretch (ticks) between eats.
    pub longest_food_gap: u64,
    /// Tick of the last eat, for gap accounting.
    last_eat_tick: Option<u64>,
    /// Remaining post-respawn grace ticks.
    pub grace_ticks: u32,
    /// Remaining death-flash ticks; drives `Game::just_died`.
    pub death_flash_ticks: u32,
    /// Deaths prevented by respawn grace this run.
    pub grace_saves: u32,
    /// Score already explained by the ledger, for reconciliation.
    accounted_score: u32,
}

impl RunDirector {
    /// Start a fresh run.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Advance one game tick. Returns true while the death flash is lit.
    pub const fn on_tick(&mut self) -> bool {
        self.ticks = self.ticks.saturating_add(1);
        self.combo.on_tick();
        self.grace_ticks = self.grace_ticks.saturating_sub(1);
        self.death_flash_ticks = self.death_flash_ticks.saturating_sub(1);
        self.death_flash_ticks > 0
    }

    fn note_eat(&mut self) {
        self.eats = self.eats.saturating_add(1);
        if let Some(last) = self.last_eat_tick {
            self.longest_food_gap = self.longest_food_gap.max(self.ticks.saturating_sub(last));
        }
        self.last_eat_tick = Some(self.ticks);
    }

    /// Register eating regular food; returns `(chain, multiplier)`.
    pub fn register_food(&mut self) -> (u32, u32) {
        self.note_eat();
        self.combo.register_eat()
    }

    /// Register eating bonus food; returns `(chain, multiplier)`.
    pub fn register_bonus(&mut self) -> (u32, u32) {
        self.note_eat();
        self.combo.register_eat()
    }

    /// Book points into the ledger (the caller adds them to the score).
    pub const fn award(&mut self, source: ScoreSource, points: u32) {
        self.ledger.award(source, points);
        self.accounted_score = self.accounted_score.saturating_add(points);
    }

    /// Book any score change that bypassed `award` (boss kills, mode
    /// bonuses, penalties) into the ledger's `other` bucket, so the
    /// summary always explains the full score. Call after each tick.
    pub const fn reconcile(&mut self, score: u32) {
        if score > self.accounted_score {
            self.ledger.other = self
                .ledger
                .other
                .saturating_add(score - self.accounted_score);
        } else if score < self.accounted_score {
            let penalty = self.accounted_score - score;
            self.ledger.other = self.ledger.other.saturating_sub(penalty);
        }
        self.accounted_score = score;
    }

    /// Whether a death right now would be absorbed by respawn grace.
    /// Grace only saves a run that still has a spare life, so a final
    /// death (or a scripted run-ending death at 0 lives) always lands.
    #[must_use]
    pub const fn grace_saves(&self, lives: u32) -> bool {
        self.grace_ticks > 0 && lives > 1
    }

    /// Record a death that actually landed. `respawning` grants grace.
    pub fn on_death(&mut self, cause: &str, respawning: bool) {
        self.deaths = self.deaths.saturating_add(1);
        self.death_causes.push(cause.to_string());
        self.combo.break_chain();
        self.death_flash_ticks = DEATH_FLASH_TICKS;
        if respawning {
            self.grace_ticks = RESPAWN_GRACE_TICKS;
        }
    }

    /// Record a death absorbed by grace.
    pub const fn on_grace_save(&mut self) {
        self.grace_saves = self.grace_saves.saturating_add(1);
        self.death_flash_ticks = DEATH_FLASH_TICKS;
    }

    /// Letter grade for the run: rewards eating, long chains and
    /// surviving, penalises deaths. Deliberately independent of the raw
    /// score so it stays meaningful across modes and difficulties.
    #[must_use]
    pub fn grade(&self) -> char {
        let mut points: i64 = 0;
        points += i64::from(self.eats.min(120)) * 2;
        points += i64::from(self.combo.best_chain.min(50)) * 6;
        points += i64::try_from((self.ticks / 100).min(60)).unwrap_or(0);
        points -= i64::from(self.deaths) * 40;
        match points {
            420.. => 'S',
            300.. => 'A',
            200.. => 'B',
            110.. => 'C',
            _ => 'D',
        }
    }

    /// Game-over report card lines (without the GAME OVER header).
    #[must_use]
    pub fn summary_lines(&self, score: u32) -> Vec<String> {
        let mut lines = vec![
            format!("Grade {}  Score {score}", self.grade()),
            format!(
                "Food {}  Best chain {}  Deaths {}",
                self.eats, self.combo.best_chain, self.deaths
            ),
            format!(
                "Survived {} ticks  Longest food gap {}",
                self.ticks, self.longest_food_gap
            ),
            format!(
                "Points: food {} bonus {} pickup {} other {}",
                self.ledger.food, self.ledger.bonus, self.ledger.pickup, self.ledger.other
            ),
        ];
        if self.grace_saves > 0 {
            lines.push(format!("Grace saves {}", self.grace_saves));
        }
        if let Some(cause) = self.death_causes.last() {
            lines.push(format!("Final cause: {cause}"));
        }
        lines
    }
}
