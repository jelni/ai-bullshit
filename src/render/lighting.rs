//! Dynamic 2D lighting:
//!
//! Emissive things in the world (the snake's head,
//! food, particle bursts) cast colored light pools onto the floor, and the
//! board edges fall off into a vignette. Both renderers and the screenshot
//! rasterizer shade through this one model, so a scene looks the same
//! everywhere instead of each renderer inventing its own flat colors.

use super::palette::Rgb;

/// One point light in board coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub x: f32,
    pub y: f32,
    /// Radius in cells where the light reaches zero.
    pub radius: f32,
    /// Peak strength at the center, roughly `0.0..=1.0`.
    pub intensity: f32,
    pub color: Rgb,
}

impl Light {
    /// Smooth (smoothstep) falloff: full strength at the center, easing
    /// to zero at the radius instead of a hard disc edge.
    #[must_use]
    pub fn falloff(&self, x: f32, y: f32) -> f32 {
        if self.radius <= 0.0 {
            return 0.0;
        }
        let dist = (x - self.x).hypot(y - self.y);
        let t = (1.0 - dist / self.radius).clamp(0.0, 1.0);
        t * t * 2.0f32.mul_add(-t, 3.0) * self.intensity
    }
}

/// The set of lights illuminating one frame, plus ambient level
/// (day/night/weather scale the whole scene).
#[derive(Clone, Debug, Default)]
pub struct Lighting {
    pub lights: Vec<Light>,
    pub ambient: f32,
}

impl Lighting {
    #[must_use]
    pub const fn new(ambient: f32) -> Self {
        Self {
            lights: Vec::new(),
            ambient,
        }
    }

    pub fn add(&mut self, light: Light) {
        self.lights.push(light);
    }

    /// Total light strength at a board position, before ambient.
    #[must_use]
    pub fn brightness_at(&self, x: f32, y: f32) -> f32 {
        self.lights.iter().map(|l| l.falloff(x, y)).sum()
    }

    /// The dominant light color at a position and how strongly it tints,
    /// weighted by each light's falloff so overlapping pools mix.
    #[must_use]
    pub fn tint_at(&self, x: f32, y: f32) -> (Rgb, f32) {
        let mut total = 0.0f32;
        let (mut red, mut green, mut blue) = (0.0f32, 0.0f32, 0.0f32);
        for light in &self.lights {
            let weight = light.falloff(x, y);
            if weight > 0.0 {
                total += weight;
                red = f32::mul_add(f32::from(light.color.r), weight, red);
                green = f32::mul_add(f32::from(light.color.g), weight, green);
                blue = f32::mul_add(f32::from(light.color.b), weight, blue);
            }
        }
        if total <= f32::EPSILON {
            return (Rgb::BLACK, 0.0);
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Weighted average of channels stays within 0..=255"
        )]
        let color = Rgb::new((red / total) as u8, (green / total) as u8, (blue / total) as u8);
        (color, total)
    }
}

/// Vignette factor for a cell: 1.0 at board center, darkening toward the
/// corners so the eye is pulled into the playfield.
#[must_use]
pub fn vignette(x: f32, y: f32, width: f32, height: f32) -> f32 {
    if width <= 1.0 || height <= 1.0 {
        return 1.0;
    }
    let nx = (x / (width - 1.0)).mul_add(2.0, -1.0);
    let ny = (y / (height - 1.0)).mul_add(2.0, -1.0);
    let d2 = ny.mul_add(ny, nx * nx) / 2.0;
    0.45f32.mul_add(-d2, 1.0).clamp(0.4, 1.0)
}
