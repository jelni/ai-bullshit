//! Momentum Engine: sprinting becomes a verb with a price, a build,
//! and a payoff — instead of a free, invisible toggle.
//!
//! Playtest evidence (2026-12-27, headless autopilot): `SinglePlayer`
//! seed 1 ended `GameOver` after 1842 ticks (score 1422, food 46),
//! seed 7 after only 299 ticks, and the score ledger was dominated
//! by pickups (719) over food (104). The one player verb besides
//! steering — sprint on `F` — never appeared in any of it: it was a
//! bare boolean that doubled the tick rate forever, at no cost, with
//! no HUD, no feedback, and no reason ever to switch it off. Always
//! on was optimal and invisible; the game's speed had no economy.
//!
//! The Momentum Engine fixes that vertically, for every mode at once:
//!
//! * **Stamina.** Sprinting drains a 100-point pool; cruising
//!   regenerates it after a short delay. Eating refuels a chunk and
//!   danger grazes top it up, so the risky lines feed the fast ones.
//! * **Exhaustion lockout.** Running the pool dry locks sprint out
//!   until stamina recovers past a threshold (hysteresis), clears
//!   the toggle so the snake never re-accelerates by surprise, and
//!   is announced in HUD, narration, audio, and juice.
//! * **Momentum tiers.** Holding a straight line while sprinting
//!   builds Cruise -> Surge -> Overdrive; every turn bleeds stamina
//!   and halves the build, so weaving is expensive and committing
//!   to a line is a skill. (Playtest after the first cut showed a
//!   full reset on turn made the tier bonus pay ~0 points per run:
//!   real routes turn constantly, so the build now decays instead
//!   of vanishing, and even Cruise food at speed pays +1.) Food eaten at Surge/Overdrive pays bonus
//!   points, the head's light pool stretches and shifts color with
//!   the tier, and speed streaks stream off the head.
//! * **Always-visible HUD bar.** The verb is discoverable: stamina
//!   bar, tier, and the `F` hint are on screen before you ever
//!   sprint, and the game-over summary reports how the run was run.
//!
//! Pure arithmetic, no RNG: seeded runs and replays stay seeded.

use serde::{Deserialize, Serialize};

/// Full stamina pool.
pub const MAX_STAMINA: f32 = 100.0;
/// Stamina drained per sprinting tick (~45 ticks of sprint).
pub const DRAIN_PER_TICK: f32 = 2.2;
/// Extra stamina bled by each turn taken while sprinting.
pub const TURN_BLEED: f32 = 3.0;
/// Stamina regenerated per cruising tick, after the delay.
pub const REGEN_PER_TICK: f32 = 1.7;
/// Cruising ticks before regeneration starts.
pub const REGEN_DELAY_TICKS: u32 = 18;
/// Exhaustion clears once stamina recovers to this level.
pub const RECOVER_AT: f32 = 35.0;
/// Stamina refuelled per food eaten.
pub const FOOD_REFUEL: f32 = 18.0;
/// Stamina refuelled per danger graze.
pub const GRAZE_REFUEL: f32 = 5.0;
/// Straight sprinting ticks to reach Surge (each covers two cells,
/// so this is a committed 10-cell line).
pub const SURGE_AT: u32 = 5;
/// Straight sprinting ticks to reach Overdrive (a 22-cell line:
/// most of the board, held without flinching).
pub const OVERDRIVE_AT: u32 = 11;
/// Stamina floor granted on respawn, so a fresh life can move.
pub const RESPAWN_STAMINA: f32 = 60.0;

/// How much momentum the snake is carrying right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum MomentumTier {
    #[default]
    Cruise,
    Surge,
    Overdrive,
}

impl MomentumTier {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cruise => "CRUISE",
            Self::Surge => "SURGE",
            Self::Overdrive => "OVERDRIVE",
        }
    }

    /// 0..=2, for audio pitch / light color / streak density.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Cruise => 0,
            Self::Surge => 1,
            Self::Overdrive => 2,
        }
    }

    /// Bonus points per food eaten while sprinting at this tier.
    #[must_use]
    pub const fn food_bonus(self) -> u32 {
        match self {
            Self::Cruise => 1,
            Self::Surge => 3,
            Self::Overdrive => 7,
        }
    }

    const fn from_straight(straight: u32) -> Self {
        if straight >= OVERDRIVE_AT {
            Self::Overdrive
        } else if straight >= SURGE_AT {
            Self::Surge
        } else {
            Self::Cruise
        }
    }
}

/// Things the game layer must make visible/audible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MomentumEvent {
    /// Momentum climbed a tier while holding a straight line.
    TierUp { tier: MomentumTier },
    /// The pool ran dry; sprint is locked out until recovery.
    Exhausted,
    /// Exhaustion cleared; sprint is available again.
    Recovered,
}

/// Stamina / momentum state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Momentum {
    /// Current stamina, 0..=`MAX_STAMINA`.
    pub stamina: f32,
    /// True while the exhaustion lockout is active.
    pub exhausted: bool,
    /// True when the most recent tick was an effective sprint tick.
    pub sprinting: bool,
    /// Consecutive sprinting ticks without a turn.
    pub straight: u32,
    /// Current momentum tier (Cruise unless sprinting straight).
    pub tier: MomentumTier,
    /// Cruising ticks since the last sprint tick (regen delay).
    pub regen_wait: u32,
    /// Total effective sprint ticks this run.
    pub sprint_ticks: u64,
    /// Total ticks observed this run (for sprint share).
    pub total_ticks: u64,
    /// Highest tier reached this run.
    pub peak_tier: MomentumTier,
    /// Tier-ups this run.
    pub tier_ups: u32,
    /// Exhaustion lockouts this run.
    pub exhaustions: u32,
    /// Turns taken while sprinting (each bled stamina).
    pub turns_bled: u32,
    /// Longest straight sprint this run, in ticks.
    pub best_straight: u32,
    /// Food eaten while sprinting.
    pub food_sprinting: u32,
    /// Bonus points paid by momentum food.
    pub momentum_points: u32,
    /// Total stamina refuelled by food/grazes.
    pub refuelled: f32,
}

impl Default for Momentum {
    fn default() -> Self {
        Self {
            stamina: MAX_STAMINA,
            exhausted: false,
            sprinting: false,
            straight: 0,
            tier: MomentumTier::Cruise,
            regen_wait: 0,
            sprint_ticks: 0,
            total_ticks: 0,
            peak_tier: MomentumTier::Cruise,
            tier_ups: 0,
            exhaustions: 0,
            turns_bled: 0,
            best_straight: 0,
            food_sprinting: 0,
            momentum_points: 0,
            refuelled: 0.0,
        }
    }
}

impl Momentum {
    /// Fresh run: full pool, no history.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether sprint can engage on the next tick.
    #[must_use]
    pub fn can_sprint(&self) -> bool {
        !self.exhausted && self.stamina > 0.0
    }

    /// One effective sprint tick. `turned` is whether the snake
    /// changed direction during this tick: turns bleed stamina and
    /// halve the straight-line build.
    pub fn on_sprint_tick(&mut self, turned: bool) -> Vec<MomentumEvent> {
        let mut events = Vec::new();
        self.total_ticks = self.total_ticks.saturating_add(1);
        self.sprint_ticks = self.sprint_ticks.saturating_add(1);
        self.sprinting = true;
        self.regen_wait = 0;
        self.stamina -= DRAIN_PER_TICK;
        if turned {
            self.stamina -= TURN_BLEED;
            self.turns_bled = self.turns_bled.saturating_add(1);
            self.straight /= 2;
        } else {
            self.straight = self.straight.saturating_add(1);
            self.best_straight = self.best_straight.max(self.straight);
        }
        let new_tier = MomentumTier::from_straight(self.straight);
        if new_tier > self.tier {
            self.tier = new_tier;
            self.peak_tier = self.peak_tier.max(new_tier);
            self.tier_ups = self.tier_ups.saturating_add(1);
            events.push(MomentumEvent::TierUp { tier: new_tier });
        } else {
            self.tier = new_tier;
        }
        if self.stamina <= 0.0 {
            self.stamina = 0.0;
            self.exhausted = true;
            self.sprinting = false;
            self.straight = 0;
            self.tier = MomentumTier::Cruise;
            self.exhaustions = self.exhaustions.saturating_add(1);
            events.push(MomentumEvent::Exhausted);
        }
        events
    }

    /// One non-sprinting tick: momentum collapses, stamina
    /// regenerates after the delay, exhaustion may clear.
    pub fn on_cruise_tick(&mut self) -> Vec<MomentumEvent> {
        let mut events = Vec::new();
        self.total_ticks = self.total_ticks.saturating_add(1);
        self.sprinting = false;
        self.straight = 0;
        self.tier = MomentumTier::Cruise;
        self.regen_wait = self.regen_wait.saturating_add(1);
        if self.regen_wait > REGEN_DELAY_TICKS && self.stamina < MAX_STAMINA {
            self.stamina = (self.stamina + REGEN_PER_TICK).min(MAX_STAMINA);
            if self.exhausted && self.stamina >= RECOVER_AT {
                self.exhausted = false;
                events.push(MomentumEvent::Recovered);
            }
        }
        events
    }

    /// Refuel from food or a graze. Returns `Recovered` when the
    /// refuel itself clears an exhaustion lockout.
    pub fn refuel(&mut self, amount: f32) -> Option<MomentumEvent> {
        if amount <= 0.0 {
            return None;
        }
        let before = self.stamina;
        self.stamina = (self.stamina + amount).min(MAX_STAMINA);
        self.refuelled += self.stamina - before;
        if self.exhausted && self.stamina >= RECOVER_AT {
            self.exhausted = false;
            return Some(MomentumEvent::Recovered);
        }
        None
    }

    /// Food eaten this tick: pays the tier bonus when sprinting,
    /// refuels either way. Returns (bonus points, recovery event).
    pub fn on_food(&mut self, eaten: u32) -> (u32, Option<MomentumEvent>) {
        if eaten == 0 {
            return (0, None);
        }
        let bonus = if self.sprinting {
            self.food_sprinting = self.food_sprinting.saturating_add(eaten);
            let points = self.tier.food_bonus().saturating_mul(eaten);
            self.momentum_points = self.momentum_points.saturating_add(points);
            points
        } else {
            0
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "food eaten per tick is a handful"
        )]
        let event = self.refuel(FOOD_REFUEL * eaten as f32);
        (bonus, event)
    }

    /// Death: momentum dies with the snake, but a respawn never
    /// starts locked out of its own verb.
    pub const fn on_death(&mut self) {
        self.sprinting = false;
        self.straight = 0;
        self.tier = MomentumTier::Cruise;
        self.exhausted = false;
        self.stamina = self.stamina.max(RESPAWN_STAMINA);
        self.regen_wait = 0;
    }

    /// Share of observed ticks spent sprinting, 0.0..=1.0.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "tick counts stay far below f32 exact-integer range in a run"
    )]
    pub fn sprint_share(&self) -> f32 {
        if self.total_ticks == 0 {
            0.0
        } else {
            self.sprint_ticks as f32 / self.total_ticks as f32
        }
    }

    /// Ten-cell stamina bar, e.g. `▰▰▰▰▰▰▱▱▱▱`.
    #[must_use]
    pub fn bar(&self) -> String {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "stamina is clamped to 0..=MAX_STAMINA"
        )]
        let filled = (((self.stamina / MAX_STAMINA) * 10.0).round() as usize).min(10);
        let mut bar = String::with_capacity(30);
        for i in 0..10 {
            bar.push(if i < filled { '▰' } else { '▱' });
        }
        bar
    }

    /// Always-on HUD label: the verb must be discoverable before
    /// it is ever used, and its state readable at a glance.
    #[must_use]
    pub fn hud_label(&self, sprint_intent: bool) -> String {
        if self.exhausted {
            format!("⚡ EXHAUSTED {} recovering", self.bar())
        } else if self.sprinting || sprint_intent {
            match self.tier {
                MomentumTier::Cruise => {
                    format!("⚡ {} SPRINT +1/food", self.bar())
                }
                tier => format!(
                    "⚡ {} {} +{}/food",
                    self.bar(),
                    tier.name(),
                    tier.food_bonus()
                ),
            }
        } else {
            format!("⚡ {} [F] sprint", self.bar())
        }
    }

    /// Game-over summary lines; empty when the verb was never used.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.sprint_ticks == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Momentum: sprinted {} ticks ({:.0}% of the run), peak {}, best straight {}",
            self.sprint_ticks,
            self.sprint_share() * 100.0,
            self.peak_tier.name(),
            self.best_straight
        )];
        if self.momentum_points > 0 || self.food_sprinting > 0 {
            lines.push(format!(
                "Momentum food: {} eaten at speed, +{} bonus points",
                self.food_sprinting, self.momentum_points
            ));
        }
        if self.exhaustions > 0 {
            lines.push(format!(
                "Exhausted {}x — turns bled stamina {}x; straighter lines hold Surge longer",
                self.exhaustions, self.turns_bled
            ));
        }
        lines
    }
}
