//! Sky paint: the front paints the board, not just the HUD.
//!
//! Playtest evidence (2027-01-02 probe, staged 40x20 frame,
//! intensity-3 fronts): scene ambient was 1.050 under every
//! front and mean floor color moved by at most 3/255 between
//! Clear and Storm/Heatwave/Snowfall/Fog. The land already
//! felt the sky (`Sky`, see `game/weather.rs`) and precip
//! glyphs drifted over empty cells, but the floor itself —
//! the largest surface on screen — painted the same noon
//! green in a downpour as in a heatwave, because ambient read
//! only the mode's fixed `Weather` (`Clear` all normal run).
//! A player could not see the forecast they were routing
//! around.
//!
//! [`SkyPaint`] is the pure paint decision, shared by the
//! terminal, web, and screenshot renderers through
//! [`super::Scene`]: an ambient factor for the whole board
//! plus a per-cell wash (color + strength) folded into
//! `Scene::floor_rgb` before light pools, so the head's light
//! still glows through rain and fog while the far floor
//! takes the weather. Signal marks (snake, food, hazards)
//! never pass through here — the sky tints ground, it does
//! not mute warnings. The effective sky follows the same
//! precedence as the land: a mode's fixed weather wins,
//! otherwise the season front paints.

use super::palette::Rgb;
use crate::game::{Front, Weather};

/// Which sky is painting, unified across mode weather and
/// season fronts so both routes look like what they do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintKind {
    Clear,
    Bloom,
    Rain,
    Storm,
    Heat,
    Gale,
    Fog,
    LeafFall,
    Snow,
    Frost,
    Sand,
    Eclipse,
    Fire,
    Tornado,
    Quake,
}

impl PaintKind {
    #[must_use]
    pub const fn from_front(front: Front) -> Self {
        match front {
            Front::Clear => Self::Clear,
            Front::Bloom => Self::Bloom,
            Front::Rain => Self::Rain,
            Front::Storm => Self::Storm,
            Front::Heatwave => Self::Heat,
            Front::Gale => Self::Gale,
            Front::Fog => Self::Fog,
            Front::LeafFall => Self::LeafFall,
            Front::Snowfall => Self::Snow,
            Front::Frost => Self::Frost,
        }
    }

    #[must_use]
    pub const fn from_weather(weather: Weather) -> Self {
        match weather {
            Weather::Clear => Self::Clear,
            Weather::Rain => Self::Rain,
            Weather::Snow => Self::Snow,
            Weather::Storm => Self::Storm,
            Weather::Tornado => Self::Tornado,
            Weather::Sandstorm => Self::Sand,
            Weather::Earthquake => Self::Quake,
            Weather::Eclipse => Self::Eclipse,
            Weather::Fog => Self::Fog,
            Weather::Wildfire | Weather::Inferno | Weather::Firestorm => {
                Self::Fire
            },
        }
    }
}

/// The sky as paint for one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkyPaint {
    pub kind: PaintKind,
    /// Front intensity 1..=3 (mode weather paints at 2).
    pub intensity: u8,
    /// Head cell: fog thins near the snake's own light.
    pub head: (u16, u16),
}

impl SkyPaint {
    /// Effective paint for a frame: mode weather wins over the
    /// season front, exactly as `Game::land_sky` decides for
    /// flora and water, so what the player sees is what the
    /// land feels.
    #[must_use]
    pub const fn effective(
        weather: Weather,
        front: Front,
        intensity: u8,
        head: (u16, u16),
    ) -> Self {
        if matches!(weather, Weather::Clear) {
            Self {
                kind: PaintKind::from_front(front),
                intensity: clamp_intensity(intensity),
                head,
            }
        } else {
            Self {
                kind: PaintKind::from_weather(weather),
                intensity: 2,
                head,
            }
        }
    }

    /// Whole-board ambient multiplier: storms and fog darken,
    /// snow pales bright, heat glares. Intensity deepens it.
    #[must_use]
    pub fn ambient_factor(self) -> f32 {
        let i = f32::from(self.intensity);
        match self.kind {
            PaintKind::Clear => 1.0,
            PaintKind::Bloom => 0.02f32.mul_add(i, 1.0),
            PaintKind::Rain => 0.07f32.mul_add(-i, 0.88),
            PaintKind::Storm => 0.07f32.mul_add(-i, 0.82),
            PaintKind::Heat => 0.04f32.mul_add(i, 1.0),
            PaintKind::Gale => 0.98,
            PaintKind::Fog => 0.05f32.mul_add(-i, 0.94),
            PaintKind::LeafFall => 0.99,
            PaintKind::Snow => 0.03f32.mul_add(i, 1.0),
            PaintKind::Frost => 0.97,
            PaintKind::Sand => 0.88,
            PaintKind::Eclipse => 0.62,
            PaintKind::Fire => 0.94,
            PaintKind::Tornado => 0.82,
            PaintKind::Quake => 0.96,
        }
    }

    /// Wash for one floor cell at animation `phase` (seconds):
    /// the color the sky pulls the ground toward and how hard
    /// (0 = untouched). Deterministic per cell; precipitation
    /// texture drifts with phase so rain streaks fall, snow
    /// sparkles, heat shimmers in bands, and fog thickens
    /// with distance from the head.
    #[must_use]
    pub fn wash(self, x: u16, y: u16, phase: f32) -> (Rgb, f32) {
        let i = f32::from(self.intensity);
        let hash = cell_hash(x, y);
        #[expect(clippy::cast_possible_truncation, reason = "drift steps are whole cells")]
        let drift = (phase * 4.0) as i32;
        match self.kind {
            PaintKind::Clear => (Rgb::new(0, 0, 0), 0.0),
            PaintKind::Bloom => {
                // Pollen flecks: sparse pink-gold glints.
                let fleck: f32 = if hash.is_multiple_of(11) { 0.22 } else { 0.0 };
                (Rgb::new(175, 112, 142), (fleck / 3.0).mul_add(i, 0.05))
            },
            PaintKind::Rain | PaintKind::Storm => {
                // Diagonal streaks: cells on the falling lattice
                // darken bluer than their neighbours.
                let streak = (i32::from(x) + 2 * i32::from(y) - drift)
                    .rem_euclid(7)
                    == 0;
                let base = if self.kind == PaintKind::Storm {
                    0.30
                } else {
                    0.22
                };
                let extra = if streak { 0.18 } else { 0.0 };
                (
                    // Dark slate-blue: rain darkens the ground
                    // it soaks, it does not light it.
                    Rgb::new(16, 34, 70),
                    (base + extra) * 0.2f32.mul_add(i, 0.6),
                )
            },
            PaintKind::Heat => {
                // Shimmer bands crawl upward; ground warms amber.
                let band = phase.mul_add(-2.2, f32::from(y) * 0.9).sin();
                let shimmer = 0.06 * band.mul_add(0.5, 0.5);
                (Rgb::new(150, 82, 34), 0.05f32.mul_add(i, 0.10 + shimmer))
            },
            PaintKind::Gale => {
                let streak = (i32::from(x) - 3 * drift).rem_euclid(9) == 0;
                (
                    Rgb::new(112, 152, 142),
                    if streak { 0.16 } else { 0.04 },
                )
            },
            PaintKind::Fog => {
                // Veil by distance from the head: the far board
                // drowns in grey, the snake's clearing stays.
                let dx = f32::from(x) - f32::from(self.head.0);
                let dy = f32::from(y) - f32::from(self.head.1);
                let dist = dx.hypot(dy);
                let veil = ((dist - 5.0) / 22.0).clamp(0.0, 1.0);
                (
                    Rgb::new(122, 130, 142),
                    veil * 0.12f32.mul_add(i, 0.30),
                )
            },
            PaintKind::LeafFall => {
                let fleck = if hash.is_multiple_of(7) { 0.20 } else { 0.0 };
                (Rgb::new(172, 122, 62), 0.06 + fleck)
            },
            PaintKind::Snow => {
                // Pale blanket, sparse sparkle where flakes land.
                let sparkle = if (hash + drift.unsigned_abs()).is_multiple_of(13) {
                    0.25
                } else {
                    0.0
                };
                (
                    Rgb::new(225, 235, 250),
                    0.06f32.mul_add(i, 0.16 + sparkle),
                )
            },
            PaintKind::Frost => {
                let crystal = if hash.is_multiple_of(9) { 0.18 } else { 0.0 };
                (Rgb::new(92, 142, 172), 0.14 + crystal)
            },
            PaintKind::Sand => (Rgb::new(215, 175, 110), 0.28),
            PaintKind::Eclipse => (Rgb::new(60, 50, 110), 0.35),
            PaintKind::Fire => {
                let ember = if hash.is_multiple_of(17) { 0.30 } else { 0.0 };
                (Rgb::new(255, 110, 50), 0.16 + ember)
            },
            PaintKind::Tornado => (Rgb::new(150, 160, 170), 0.24),
            PaintKind::Quake => (Rgb::new(140, 120, 95), 0.14),
        }
    }
}

const fn clamp_intensity(intensity: u8) -> u8 {
    if intensity == 0 {
        1
    } else if intensity > 3 {
        3
    } else {
        intensity
    }
}

/// Deterministic per-cell hash (splitmix-style finalizer).
fn cell_hash(x: u16, y: u16) -> u32 {
    let mut z = u32::from(x)
        .wrapping_mul(0x9E37_79B1)
        ^ u32::from(y).wrapping_mul(0x85EB_CA6B);
    z ^= z >> 13;
    z = z.wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}
