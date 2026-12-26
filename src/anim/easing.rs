//! Easing curves.
//!
//! How a normalized `0.0..=1.0` progress value is shaped over time.
//! Every animated quantity in the game (interpolated motion,
//! squash-and-stretch, popup rise, flash decay) picks a curve from here
//! instead of open-coding its own polynomial, so the whole game shares
//! one sense of timing.

/// A named easing curve. `apply` maps linear progress to eased progress;
/// inputs are clamped, outputs may overshoot for `BackOut`/`ElasticOut`
/// (that overshoot is the point — it is what makes a popup pop).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear,
    EaseOutCubic,
    EaseInOutCubic,
    EaseOutQuad,
    BackOut,
    ElasticOut,
    BounceOut,
}

impl Easing {
    #[must_use]
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0f32).mul_add(t, 2.0).powi(3) / 2.0
                }
            },
            Self::EaseOutQuad => (1.0 - t).mul_add(-(1.0 - t), 1.0),
            Self::BackOut => {
                // Standard back-out with s = 1.70158: overshoots past 1.0
                // around t = 0.7, then settles exactly on 1.0.
                const S: f32 = 1.70158;
                let u = t - 1.0;
                (S + 1.0).mul_add(u * u * u, S * u * u) + 1.0
            },
            Self::ElasticOut => {
                if t <= 0.0 || t >= 1.0 {
                    t
                } else {
                    let decay = (-10.0 * t).exp2();
                    decay.mul_add((t.mul_add(10.0, -0.75) * std::f32::consts::TAU / 3.0).sin(), 1.0)
                }
            },
            Self::BounceOut => {
                const N1: f32 = 7.5625;
                const D1: f32 = 2.75;
                if t < 1.0 / D1 {
                    N1 * t * t
                } else if t < 2.0 / D1 {
                    let u = t - 1.5 / D1;
                    N1.mul_add(u * u, 0.75)
                } else if t < 2.5 / D1 {
                    let u = t - 2.25 / D1;
                    N1.mul_add(u * u, 0.9375)
                } else {
                    let u = t - 2.625 / D1;
                    N1.mul_add(u * u, 0.984_375)
                }
            },
        }
    }
}

/// Linear interpolation between two scalars.
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    (b - a).mul_add(t, a)
}

/// Frame-rate independent exponential approach.
///
/// `current` moves toward `target` with time constant `rate` (per
/// second), correctly for any frame delta. Used for camera-style
/// smoothing where a fixed lerp factor would behave differently at
/// 30 vs 144 fps.
#[must_use]
pub fn damp(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    lerp(current, target, 1.0 - (-rate * dt.max(0.0)).exp())
}
