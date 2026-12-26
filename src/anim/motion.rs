//! Motion interpolation.
//!
//! The simulation moves in discrete ticks (every 30–200 ms depending
//! on difficulty), but the eye should not have to. A [`BodyTrack`]
//! remembers where the snake's body was last tick and
//! where it is now; renderers ask for fractional positions at any
//! `alpha` between the two and draw a snake that glides instead of
//! teleporting cell to cell ten times a second.

use std::collections::VecDeque;

use super::easing::{lerp, Easing};
use crate::snake::Point;

/// A fractional board position, in cell coordinates (cell centers are at
/// `x + 0.5` when painting, matching the existing renderers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FPos {
    pub x: f32,
    pub y: f32,
}

impl FPos {
    #[must_use]
    pub fn of(p: Point) -> Self {
        Self {
            x: f32::from(p.x),
            y: f32::from(p.y),
        }
    }

    #[must_use]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            x: lerp(self.x, other.x, t),
            y: lerp(self.y, other.y, t),
        }
    }

    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

/// Previous/current body snapshots for one snake.
///
/// Invariants the renderers rely on:
/// - `positions(1.0)` is exactly the current discrete body.
/// - `positions(0.0)` is exactly the previous discrete body (extended
///   at the tail when the snake grew, so growth slides out of the old
///   tail instead of popping in).
/// - Teleports (portals, wrap-around, respawn, room changes) snap:
///   a segment whose previous cell is more than 1.5 cells away renders
///   at its current cell for every alpha, never streaking across the
///   board.
#[derive(Clone, Debug, Default)]
pub struct BodyTrack {
    prev: Vec<Point>,
    curr: Vec<Point>,
}

impl BodyTrack {
    /// Record a new tick: the old current body becomes the previous one.
    /// Call once per simulation tick, after the snake has moved.
    pub fn commit(&mut self, body: &VecDeque<Point>) {
        self.prev = std::mem::replace(&mut self.curr, body.iter().copied().collect());
        if self.prev.is_empty() {
            self.prev.clone_from(&self.curr);
        }
    }

    /// Forget history (reset/respawn): the next frame is discrete.
    pub fn snap(&mut self, body: &VecDeque<Point>) {
        self.curr = body.iter().copied().collect();
        self.prev.clone_from(&self.curr);
    }

    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.prev == self.curr
    }

    /// Fractional segment positions at `alpha` (`0.0` = last tick,
    /// `1.0` = this tick). Motion is eased slightly (`EaseOutQuad`) so
    /// the head arrives decisively instead of drifting, while the body
    /// still flows continuously from tick to tick.
    #[must_use]
    pub fn positions(&self, alpha: f32) -> Vec<FPos> {
        let t = Easing::EaseOutQuad.apply(alpha);
        self.curr
            .iter()
            .enumerate()
            .map(|(i, &cell)| {
                let cur = FPos::of(cell);
                // Segment i now sits where segment i-1 sat last tick in
                // the common case, but indexing straight across is what
                // makes the whole ribbon flow: each rendered segment
                // glides from its own previous cell to its new one.
                // Growth: the new tail segment has no previous cell, so
                // it slides out of the old tail.
                let prev_cell = self
                    .prev
                    .get(i)
                    .or_else(|| self.prev.last())
                    .copied()
                    .unwrap_or(cell);
                let prev = FPos::of(prev_cell);
                if prev.distance(cur) > 1.5 {
                    cur
                } else {
                    prev.lerp(cur, t)
                }
            })
            .collect()
    }

    /// The head's fractional position at `alpha` — where lights, eyes,
    /// and popups should anchor while the snake glides.
    #[must_use]
    pub fn head(&self, alpha: f32) -> Option<FPos> {
        self.positions(alpha).into_iter().next()
    }
}

/// Chaikin corner-cutting: turns the angular segment polyline into a
/// smooth ribbon centerline. Two iterations are plenty at cell scale;
/// endpoints (head and tail tip) are preserved.
#[must_use]
pub fn smooth_ribbon(points: &[FPos], iterations: u8) -> Vec<FPos> {
    let mut pts: Vec<FPos> = points.to_vec();
    for _ in 0..iterations {
        if pts.len() < 3 {
            break;
        }
        let mut out = Vec::with_capacity(pts.len() * 2);
        out.push(pts[0]);
        for pair in pts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            out.push(a.lerp(b, 0.25));
            out.push(a.lerp(b, 0.75));
        }
        out.push(pts[pts.len() - 1]);
        pts = out;
    }
    pts
}

/// Body radius profile: a fat head tapering to a thin tail tip, in cell
/// units. `t` is `0.0` at the head, `1.0` at the tail. The slight bulge
/// just behind the head is what reads as a snake rather than a rope.
#[must_use]
pub fn radius_at(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let bulge = (-((t - 0.08) * 6.0).powi(2)).exp() * 0.06;
    0.30f32.mul_add(1.0 - t, 0.16) + bulge
}
