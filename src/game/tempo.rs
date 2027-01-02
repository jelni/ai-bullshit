//! Tempo Engine: difficulty keeps its identity all run long.
//!
//! Playtest evidence (2027-01-02, headless probe of
//! `tick_rate_ms` across food counts): the old speed rule was
//! `base - 5ms per food, floored at 50ms` for every difficulty.
//! That meant every difficulty converged to the identical 50ms
//! tick — Easy after 30 food, Normal after 20, Hard after 10,
//! Insane after 2 — and then never changed again, so the back
//! half of every run was played at one flat speed whatever you
//! picked in the menu. Worse, `GodMode` *slowed down* when you
//! ate: its 30ms base was under the 50ms floor, so the first
//! food of the run made the game slower, and the skin/gear/
//! vehicle/speed-boost modifiers (all `.max(30.0)`) could slow
//! a fast snake down too. Difficulty was a label, not a curve.
//!
//! The Tempo Engine replaces the flat rule with a per-difficulty
//! exponential curve: each difficulty has its own opening rate,
//! its own floor, and a half-life in food — every half-life of
//! food closes half the remaining gap to the floor. Speed rises
//! fastest early (when the board is empty and you are learning
//! the run), keeps rising all run long, never reaches a flat
//! plateau, and never, ever goes backwards. The five curves
//! stay separated at every food count, so Easy at 100 food is
//! still calmer than Normal at 30.
//!
//! Progress along the curve is named in five tiers — Cruise,
//! Brisk, Swift, Blistering, Terminal — shown in the Focus HUD
//! with the live tick rate, sounded and narrated when a tier is
//! crossed, and fed to the conductor so the band tightens as
//! the game itself quickens. Pure arithmetic on
//! `food_eaten_session`: no RNG, seeded runs stay seeded, and
//! both frontends share `tick_rate_ms`, so web and terminal
//! quicken identically.

use serde::{Deserialize, Serialize};

use super::{Difficulty, Game};
use crate::audio::AudioEvent;

/// One difficulty's speed curve: opening tick, asymptotic
/// floor, and how much food halves the remaining gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoCurve {
    /// Tick milliseconds at zero food (the old base rates, so
    /// every difficulty opens exactly as it used to).
    pub base_ms: f64,
    /// Tick milliseconds the curve approaches but the food term
    /// never crosses; distinct per difficulty, forever.
    pub floor_ms: f64,
    /// Food needed to close half the remaining gap to the floor.
    pub half_life_food: f64,
}

impl TempoCurve {
    /// Tick milliseconds after `food` food: monotonic
    /// non-increasing, always within `[floor_ms, base_ms]`.
    #[must_use]
    pub fn rate_ms(self, food: u32) -> f64 {
        let gap = self.base_ms - self.floor_ms;
        gap.mul_add(0.5_f64.powf(f64::from(food) / self.half_life_food), self.floor_ms)
    }

    /// Fraction of the curve travelled, 0 at the opening rate
    /// approaching 1 at the floor.
    #[must_use]
    pub fn progress(self, food: u32) -> f64 {
        1.0 - 0.5_f64.powf(f64::from(food) / self.half_life_food)
    }

    /// Food still needed to reach `tier`, or `None` if already
    /// there (or past it).
    #[must_use]
    pub fn food_to_tier(self, food: u32, tier: TempoTier) -> Option<u32> {
        let threshold = tier.progress_threshold();
        if threshold <= 0.0 || self.progress(food) >= threshold {
            return None;
        }
        // progress = 1 - 0.5^(f/h) >= t  <=>  f >= h * log2(1/(1-t))
        let needed = self.half_life_food * (1.0 / (1.0 - threshold)).log2();
        #[expect(clippy::cast_possible_truncation, reason = "food counts are small")]
        #[expect(clippy::cast_sign_loss, reason = "needed is positive here")]
        let total = needed.ceil() as u32;
        Some(total.saturating_sub(food).max(1))
    }
}

impl Difficulty {
    /// This difficulty's tempo curve. Opening rates are the
    /// historical bases; floors and half-lives are what make
    /// the five difficulties five different games all run long.
    #[must_use]
    pub const fn tempo_curve(self) -> TempoCurve {
        match self {
            Self::Easy => TempoCurve {
                base_ms: 200.0,
                floor_ms: 95.0,
                half_life_food: 14.0,
            },
            Self::Normal => TempoCurve {
                base_ms: 150.0,
                floor_ms: 68.0,
                half_life_food: 11.0,
            },
            Self::Hard => TempoCurve {
                base_ms: 100.0,
                floor_ms: 46.0,
                half_life_food: 9.0,
            },
            Self::Insane => TempoCurve {
                base_ms: 60.0,
                floor_ms: 33.0,
                half_life_food: 8.0,
            },
            Self::GodMode => TempoCurve {
                base_ms: 30.0,
                floor_ms: 21.0,
                half_life_food: 7.0,
            },
        }
    }
}

/// Named stretch of the tempo curve. Crossing into a new tier
/// is the moment the run audibly and visibly quickens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TempoTier {
    #[default]
    Cruise,
    Brisk,
    Swift,
    Blistering,
    Terminal,
}

impl TempoTier {
    /// Curve progress at which this tier begins.
    #[must_use]
    pub const fn progress_threshold(self) -> f64 {
        match self {
            Self::Cruise => 0.0,
            Self::Brisk => 0.25,
            Self::Swift => 0.5,
            Self::Blistering => 0.75,
            Self::Terminal => 0.92,
        }
    }

    /// Tier for a curve progress fraction.
    #[must_use]
    pub fn from_progress(progress: f64) -> Self {
        if progress >= Self::Terminal.progress_threshold() {
            Self::Terminal
        } else if progress >= Self::Blistering.progress_threshold() {
            Self::Blistering
        } else if progress >= Self::Swift.progress_threshold() {
            Self::Swift
        } else if progress >= Self::Brisk.progress_threshold() {
            Self::Brisk
        } else {
            Self::Cruise
        }
    }

    /// 0..=4, for audio/conductor/HUD plumbing.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Cruise => 0,
            Self::Brisk => 1,
            Self::Swift => 2,
            Self::Blistering => 3,
            Self::Terminal => 4,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cruise => "Cruise",
            Self::Brisk => "Brisk",
            Self::Swift => "Swift",
            Self::Blistering => "Blistering",
            Self::Terminal => "Terminal",
        }
    }

    /// Next tier up, if any.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self {
            Self::Cruise => Some(Self::Brisk),
            Self::Brisk => Some(Self::Swift),
            Self::Swift => Some(Self::Blistering),
            Self::Blistering => Some(Self::Terminal),
            Self::Terminal => None,
        }
    }
}

/// Run-scoped tempo bookkeeping: which tier has been announced
/// (so crossing sounds once), how many crossings, and the
/// fastest tier reached for the run summary.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tempo {
    pub announced: TempoTier,
    pub crossings: u32,
    pub peak: TempoTier,
}

impl Tempo {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

impl Game {
    /// Current tempo tier from food eaten on this difficulty's
    /// curve.
    #[must_use]
    pub fn tempo_tier(&self) -> TempoTier {
        TempoTier::from_progress(
            self.difficulty
                .tempo_curve()
                .progress(self.food_eaten_session),
        )
    }

    /// Focus HUD label: tier, live tick rate, and food to the
    /// next tier so the quickening is something you can see
    /// coming instead of a surprise.
    #[must_use]
    pub fn tempo_hud_label(&self) -> String {
        let tier = self.tempo_tier();
        let rate = self.tick_rate_ms();
        match tier.next().and_then(|next| {
            self.difficulty
                .tempo_curve()
                .food_to_tier(self.food_eaten_session, next)
                .map(|food| (next, food))
        }) {
            Some((next, food)) => format!(
                "Tempo {} {rate:.0}ms ({} in {food})",
                tier.name(),
                next.name()
            ),
            None => format!("Tempo {} {rate:.0}ms", tier.name()),
        }
    }

    /// Tempo tick: if eating crossed into a new tier, sound it,
    /// narrate it, and float it over the head. Runs after the
    /// food accounting of the tick, before the conductor, so
    /// the band hears the new tempo the same tick.
    pub fn update_tempo(&mut self, food_before: u32) {
        if self.food_eaten_session <= food_before {
            return;
        }
        let tier = self.tempo_tier();
        if tier <= self.tempo.announced {
            return;
        }
        self.tempo.announced = tier;
        self.tempo.crossings += 1;
        if tier > self.tempo.peak {
            self.tempo.peak = tier;
        }
        self.emit_audio(AudioEvent::TempoShift { tier: tier.level() });
        let head = self.snake.head();
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y),
            format!("TEMPO {}", tier.name().to_uppercase()),
            crate::color::Color::Yellow,
        );
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Tempo,
            format!(
                "Tempo {}: the game quickens to {:.0}ms a tick",
                tier.name(),
                self.tick_rate_ms()
            ),
        );
    }
}
