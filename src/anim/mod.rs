//! The animation & juice engine: everything that happens *between*
//! simulation ticks.
//!
//! The simulation is discrete — the snake teleports one cell per tick,
//! 30–200 ms apart — and until now the renderers faithfully showed
//! exactly that: a snake jumping cell to cell at 10 fps on web, one
//! static frame per tick in the terminal, eating and dying with no
//! visual feedback at all beyond a glyph change. The render engine
//! made frames pretty; nothing made them *move*.
//!
//! This subsystem owns the in-between:
//! - [`motion::BodyTrack`] interpolates the snake's body between the
//!   previous and current tick, so it glides as a smooth ribbon.
//! - [`juice::Juice`] turns game events (the same [`AudioEvent`] stream
//!   the sound engine consumes) into trauma screen shake, color
//!   flashes, head squash-and-stretch, and rising score popups.
//! - [`easing`] is the shared timing vocabulary both are built on.
//!
//! Frontends drive it: each frame they set `alpha` (how far between
//! ticks we are) and call [`AnimState::advance`] with real frame time,
//! then renderers read fractional positions and juice state. Headless
//! runs never touch it — `alpha` defaults to `1.0`, the discrete body,
//! so simulation, tests, and playtests are unaffected.
//!
//! [`AudioEvent`]: crate::audio::AudioEvent

pub mod easing;
pub mod juice;
pub mod motion;

pub use easing::Easing;
pub use juice::{Flash, Juice, Popup};
pub use motion::{radius_at, smooth_ribbon, BodyTrack, FPos};

use std::collections::VecDeque;

use crate::audio::AudioEvent;
use crate::snake::Point;

/// Per-run animation state, owned by `Game`.
#[derive(Clone, Debug)]
pub struct AnimState {
    pub track: BodyTrack,
    pub juice: Juice,
    /// How far between the last tick (`0.0`) and the current one
    /// (`1.0`) the next rendered frame sits. Frontends update this
    /// every frame; it defaults to `1.0` (fully discrete).
    pub alpha: f32,
    /// Accessibility switch: disables shake/flash/squash and forces
    /// discrete motion. Toggle with `J` in the terminal, or start with
    /// `SNAKE_REDUCED_MOTION=1`.
    pub reduced_motion: bool,
}

impl Default for AnimState {
    fn default() -> Self {
        Self {
            track: BodyTrack::default(),
            juice: Juice::default(),
            alpha: 1.0,
            reduced_motion: false,
        }
    }
}

impl AnimState {
    /// The alpha renderers should actually use (reduced motion pins
    /// rendering to the discrete tick body).
    #[must_use]
    pub const fn effective_alpha(&self) -> f32 {
        if self.reduced_motion {
            1.0
        } else {
            self.alpha.clamp(0.0, 1.0)
        }
    }

    /// Record a simulation tick for interpolation.
    pub fn on_tick(&mut self, body: &VecDeque<Point>) {
        self.track.commit(body);
        self.alpha = 0.0;
    }

    /// Reset interpolation + juice (new run, respawn).
    pub fn snap(&mut self, body: &VecDeque<Point>) {
        self.track.snap(body);
        self.juice.clear();
        self.alpha = 1.0;
    }

    /// Feed a game event into the juice layer.
    pub fn on_event(&mut self, event: AudioEvent, head: Point, score_delta: u32) {
        self.juice.reduced_motion = self.reduced_motion;
        self.juice.on_event(event, FPos::of(head), score_delta);
    }

    /// Advance juice timers by real frame time.
    pub fn advance(&mut self, dt: f32) {
        self.juice.reduced_motion = self.reduced_motion;
        self.juice.advance(dt);
    }

    /// Fractional snake segment positions for the next frame.
    #[must_use]
    pub fn body_positions(&self) -> Vec<FPos> {
        self.track.positions(self.effective_alpha())
    }

    /// Interpolated positions for `body`, falling back to the discrete
    /// cells when the track does not describe this body yet (staged
    /// scenes, first frame, length changed outside a tick).
    #[must_use]
    pub fn positions_for(&self, body: &VecDeque<Point>) -> Vec<FPos> {
        let positions = self.body_positions();
        if positions.len() == body.len() && !positions.is_empty() {
            positions
        } else {
            body.iter().map(|&p| FPos::of(p)).collect()
        }
    }

    /// True while a sub-tick frame would show something different from
    /// the last tick frame (gliding motion or active juice).
    #[must_use]
    pub fn needs_frame(&self) -> bool {
        !self.reduced_motion
            && ((self.alpha < 1.0 && !self.track.is_settled()) || self.juice.is_active())
    }
}
