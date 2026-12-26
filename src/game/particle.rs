//! A single simulated particle (see `particles.rs` for the engine
//! that spawns, steps, and culls them).
//!
//! Positions and velocities are in board cells / cells-per-tick;
//! lifetimes are in ticks. `gravity` and `drag` are per-particle so
//! one engine can run sparks that arc and fall, confetti that
//! flutters, dust that settles, and motes that barely move.

use serde::{Deserialize, Serialize};

/// What a particle is doing, which decides its physics defaults and
/// the glyph it shrinks through as it ages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParticleKind {
    /// Fast radial burst debris (eating, pickups, legacy spawns).
    Spark,
    /// Celebration paper: launched up, flutters down slowly.
    Confetti,
    /// Arena-shift debris: heavy, short-lived, settles fast.
    Dust,
    /// Ambient drifting mote: near-weightless, long-lived.
    Mote,
    /// Head trail ember left behind at speed / high combo.
    Trail,
    /// Death shatter fragment: strong gravity, bounces once.
    Shatter,
    /// Expanding ring marker (contract beacon pulse, level-up).
    Ring,
}

impl ParticleKind {
    /// Glyphs from fresh to dying; the engine walks this ladder as
    /// the particle's life fraction falls, so bursts visibly shrink
    /// instead of popping out at full size.
    #[must_use]
    pub const fn glyph_ladder(self) -> [char; 4] {
        match self {
            Self::Spark => ['✦', '*', '•', '·'],
            Self::Confetti => ['▰', '▱', '▪', '·'],
            Self::Dust => ['▒', '░', '·', '·'],
            Self::Mote => ['·', '·', '·', '·'],
            Self::Trail => ['●', '○', '•', '·'],
            Self::Shatter => ['◆', '◇', '•', '·'],
            Self::Ring => ['○', '○', '·', '·'],
        }
    }

    /// Default downward acceleration, cells per tick squared.
    #[must_use]
    pub const fn gravity(self) -> f32 {
        match self {
            Self::Spark => 0.045,
            Self::Confetti => 0.018,
            Self::Dust => 0.06,
            Self::Mote => -0.0015,
            Self::Trail => -0.008,
            Self::Shatter => 0.09,
            Self::Ring => 0.0,
        }
    }

    /// Default velocity retention per tick (1.0 = no drag).
    #[must_use]
    pub const fn drag(self) -> f32 {
        match self {
            Self::Spark => 0.92,
            Self::Confetti => 0.94,
            Self::Dust => 0.88,
            Self::Mote => 0.995,
            Self::Trail => 0.90,
            Self::Shatter => 0.97,
            Self::Ring => 0.96,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub symbol: char,
    pub color: crate::color::Color,
    pub kind: ParticleKind,
    /// Downward acceleration applied each tick.
    pub gravity: f32,
    /// Velocity retention factor applied each tick.
    pub drag: f32,
    /// Render size multiplier (web/screenshot radius, light pool).
    pub size: f32,
    /// Sideways flutter phase for confetti/motes (radians).
    pub flutter: f32,
}

impl Particle {
    #[must_use]
    pub const fn new(
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        lifetime: f32,
        kind: ParticleKind,
        color: crate::color::Color,
    ) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            lifetime,
            max_lifetime: lifetime,
            symbol: kind.glyph_ladder()[0],
            color,
            kind,
            gravity: kind.gravity(),
            drag: kind.drag(),
            size: 1.0,
            flutter: 0.0,
        }
    }

    /// Remaining life as a 0.0..=1.0 fraction (1.0 = just spawned).
    #[must_use]
    pub fn life_frac(&self) -> f32 {
        if self.max_lifetime > 0.0 {
            (self.lifetime / self.max_lifetime).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The glyph for the particle's current age; bursts visibly
    /// shrink instead of popping out at full size.
    #[must_use]
    pub fn aged_symbol(&self) -> char {
        let ladder = self.kind.glyph_ladder();
        let frac = self.life_frac();
        if frac > 0.66 {
            ladder[0]
        } else if frac > 0.4 {
            ladder[1]
        } else if frac > 0.18 {
            ladder[2]
        } else {
            ladder[3]
        }
    }
}
