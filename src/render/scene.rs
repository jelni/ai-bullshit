//! Scene composition:
//!
//! Turns a `Game` snapshot into the colors every
//! renderer paints with — shaded floor, gradient border, gradient snake,
//! pulsing food. Terminal, web, and the screenshot rasterizer all ask the
//! scene instead of hard-coding their own flat colors, which is how the
//! board stops looking like white squares on a black void.

use super::lighting::{vignette, Light, Lighting};
use super::palette::{legacy_rgb, Rgb, ThemePalette};
use crate::accessibility::VisionMode;
use crate::game::{Game, Particle, TimeOfDay, Weather};

/// Everything needed to shade one frame.
#[derive(Clone, Debug)]
pub struct Scene {
    pub palette: ThemePalette,
    /// Vision adaptation applied to this frame (see
    /// `crate::accessibility`); renderers adapt legacy colors with it.
    pub vision: VisionMode,
    pub lighting: Lighting,
    /// Seconds since the run started; drives pulses and shimmer.
    pub phase: f32,
    pub width: u16,
    pub height: u16,
}

impl Scene {
    #[must_use]
    pub fn from_game(game: &Game) -> Self {
        let vision = game.stats.accessibility.vision;
        let palette = vision.adapt_palette(ThemePalette::for_theme(game.theme));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Animation phase does not need f64 precision"
        )]
        let phase = game.start_time.elapsed().as_secs_f64() as f32;

        let ambient = match game.time_of_day {
            TimeOfDay::Day => 1.0,
            TimeOfDay::Night => 0.45,
        } * match game.weather {
            Weather::Fog | Weather::Sandstorm | Weather::Eclipse => 0.7,
            Weather::Storm | Weather::Rain => 0.85,
            _ => 1.0,
        };
        let mut lighting = Lighting::new(ambient);

        // The snake carries its own light: the board is brightest where
        // the action is, and the head reads as the focal point.
        let head = game.snake.head();
        lighting.add(Light {
            x: f32::from(head.x),
            y: f32::from(head.y),
            radius: 7.5,
            intensity: 0.55,
            color: palette.snake_head,
        });
        if let Some(p2) = &game.player2 {
            let h = p2.head();
            lighting.add(Light {
                x: f32::from(h.x),
                y: f32::from(h.y),
                radius: 6.0,
                intensity: 0.4,
                color: palette.accent,
            });
        }
        for bot in game.bots.iter().take(8) {
            let h = bot.head();
            lighting.add(Light {
                x: f32::from(h.x),
                y: f32::from(h.y),
                radius: 5.0,
                intensity: 0.3,
                color: palette.accent,
            });
        }

        // Live rivals carry their own colored light, so a racer
        // entering your peripheral vision reads before its glyphs do.
        for rival in game.rivals.rivals.iter().filter(|r| r.alive) {
            if let Some(h) = rival.head() {
                let (r, g, b) = rival.personality.rgb();
                lighting.add(Light {
                    x: f32::from(h.x),
                    y: f32::from(h.y),
                    radius: 5.5,
                    intensity: 0.4,
                    color: super::palette::Rgb::new(r, g, b),
                });
            }
        }

        // Food pulses: its halo breathes so the eye finds the goal even
        // across a crowded board.
        let pulse = Self::pulse(phase);
        lighting.add(Light {
            x: f32::from(game.food.x),
            y: f32::from(game.food.y),
            radius: pulse.mul_add(1.5, 4.0),
            intensity: pulse.mul_add(0.25, 0.45),
            color: palette.food,
        });

        // Particle bursts glow briefly where they erupt.
        for p in game.particles.iter().take(24) {
            let frac = if p.max_lifetime > 0.0 {
                (p.lifetime / p.max_lifetime).clamp(0.0, 1.0)
            } else {
                0.0
            };
            if frac > 0.05 {
                lighting.add(Light {
                    x: p.x,
                    y: p.y,
                    radius: 2.5,
                    intensity: 0.35 * frac,
                    color: legacy_rgb(p.color),
                });
            }
        }

        Self {
            palette,
            vision,
            lighting,
            phase,
            width: game.width,
            height: game.height,
        }
    }

    /// A `0.0..=1.0` breathing pulse, one cycle every ~1.6 seconds.
    #[must_use]
    pub fn pulse(phase: f32) -> f32 {
        0.5f32.mul_add((phase * 3.9).sin(), 0.5)
    }

    /// Shaded floor color for one cell: vertical gradient, checkerboard
    /// texture, vignette, ambient, and whatever light pools reach it.
    #[must_use]
    pub fn floor_rgb(&self, x: u16, y: u16) -> Rgb {
        let (fx, fy) = (f32::from(x), f32::from(y));
        let vertical = if self.height > 1 {
            fy / f32::from(self.height - 1)
        } else {
            0.0
        };
        let mut color = self
            .palette
            .floor_deep
            .lerp(self.palette.floor_light, vertical);
        // Checkerboard gives the floor scale and makes motion readable.
        if (x + y).is_multiple_of(2) {
            color = color.scale(1.18);
        }
        color = color.scale(
            vignette(fx, fy, f32::from(self.width), f32::from(self.height))
                * self.lighting.ambient,
        );
        let (tint, strength) = self.lighting.tint_at(fx, fy);
        color.lit_by(tint, strength * 0.35)
    }

    /// How strongly light pools cover a cell; the terminal renderer maps
    /// this to glyph density so pools are visible even without a
    /// background fill.
    #[must_use]
    pub fn light_density(&self, x: u16, y: u16) -> f32 {
        self.lighting.brightness_at(f32::from(x), f32::from(y))
    }

    /// Border color at perimeter position `t` (`0.0..=1.0` around the
    /// board), sweeping the theme's border gradient.
    #[must_use]
    pub fn border_rgb(&self, t: f32) -> Rgb {
        let wave = 0.5f32.mul_add((self.phase.mul_add(0.03, t) * std::f32::consts::TAU).sin(), 0.5);
        self.palette
            .border_a
            .lerp(self.palette.border_b, wave)
            .scale(0.25f32.mul_add(self.lighting.ambient, 0.75))
    }

    /// Snake segment color: bright head fading along the body to the
    /// tail, so length and direction read at a glance.
    #[must_use]
    pub fn snake_rgb(&self, index: usize, len: usize) -> Rgb {
        let t = if len > 1 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Segment index ratio does not need exact precision"
            )]
            let ratio = index as f32 / (len - 1) as f32;
            ratio
        } else {
            0.0
        };
        let base = self.palette.snake_head.lerp(self.palette.snake_tail, t);
        if index == 0 {
            base.scale(1.15)
        } else {
            base
        }
    }

    /// Food color at the current pulse phase.
    #[must_use]
    pub fn food_rgb(&self) -> Rgb {
        self.palette
            .food
            .scale(0.45f32.mul_add(Self::pulse(self.phase), 0.85))
    }

    /// Obstacle color shaded by the light reaching its cell, so hazards
    /// near the snake pop and distant ones recede.
    #[must_use]
    pub fn obstacle_rgb(&self, x: u16, y: u16) -> Rgb {
        let light = self.light_density(x, y);
        self.palette
            .obstacle
            .scale((0.55 + light).clamp(0.55, 1.25) * self.lighting.ambient.max(0.6))
    }

    /// Particle color fading with its remaining lifetime instead of
    /// snapping to grey at an arbitrary threshold.
    #[must_use]
    pub fn particle_rgb(&self, particle: &Particle) -> Rgb {
        let frac = if particle.max_lifetime > 0.0 {
            (particle.lifetime / particle.max_lifetime).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.vision
            .adapt_rgb(legacy_rgb(particle.color))
            .scale(0.95f32.mul_add(frac, 0.25))
    }
}
