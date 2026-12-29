//! Truecolor palettes for the render engine.
//!
//! The game used to render every theme from the same 17 named ANSI colors:
//! a flat glyph on a black void, identical in structure no matter the theme.
//! Each theme now owns a full palette — a two-stop floor gradient, a border
//! gradient, a snake head-to-tail gradient, and food/obstacle/accent colors —
//! and the lighting model shades between those stops per cell.

use crate::color::Color;
use crate::game::Theme;

/// A 24-bit RGB color, the currency of the render engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const WHITE: Self = Self::new(255, 255, 255);

    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Linear interpolation toward `other`; `t` is clamped to `0.0..=1.0`.
    #[must_use]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Interpolated channel stays within 0..=255"
            )]
            let v = f32::mul_add(f32::from(b) - f32::from(a), t, f32::from(a)).round() as u8;
            v
        };
        Self::new(mix(self.r, other.r), mix(self.g, other.g), mix(self.b, other.b))
    }

    /// Multiply brightness by `factor` (values above 1.0 saturate).
    #[must_use]
    pub fn scale(self, factor: f32) -> Self {
        let f = factor.max(0.0);
        let ch = |c: u8| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Scaled channel is clamped to 0..=255"
            )]
            let v = (f32::from(c) * f).clamp(0.0, 255.0).round() as u8;
            v
        };
        Self::new(ch(self.r), ch(self.g), ch(self.b))
    }

    /// Per-channel multiply (sun-phase tint + shade scale in one
    /// pass); channels clamp to 0..=255.
    #[must_use]
    pub fn tint_scale(self, r: f32, g: f32, b: f32) -> Self {
        let ch = |c: u8, f: f32| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Tinted channel is clamped to 0..=255"
            )]
            let v = (f32::from(c) * f.max(0.0)).clamp(0.0, 255.0).round() as u8;
            v
        };
        Self::new(ch(self.r, r), ch(self.g, g), ch(self.b, b))
    }

    /// Additively blend `light` into this color by `amount` (0.0..=1.0),
    /// the way a light pool tints the floor beneath it.
    #[must_use]
    pub fn lit_by(self, light: Self, amount: f32) -> Self {
        let a = amount.clamp(0.0, 1.0);
        let ch = |base: u8, glow: u8| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Blended channel is clamped to 0..=255"
            )]
            let v = f32::mul_add(f32::from(glow), a, f32::from(base))
                .clamp(0.0, 255.0)
                .round() as u8;
            v
        };
        Self::new(ch(self.r, light.r), ch(self.g, light.g), ch(self.b, light.b))
    }

    /// Perceived luminance in `0.0..=1.0` (Rec. 601 weights).
    #[must_use]
    pub fn luminance(self) -> f32 {
        0.114f32.mul_add(
            f32::from(self.b),
            0.587f32.mul_add(f32::from(self.g), 0.299 * f32::from(self.r)),
        ) / 255.0
    }

    /// Snap channels to a multiple of `step`, so terminal frames can skip
    /// re-emitting a color escape when neighboring cells quantize alike.
    #[must_use]
    pub fn quantized(self, step: u8) -> Self {
        if step <= 1 {
            return self;
        }
        let q = |c: u8| (c / step) * step;
        Self::new(q(self.r), q(self.g), q(self.b))
    }

    /// CSS hex form (`#RRGGBB`) for the web canvas renderer.
    #[must_use]
    pub fn to_css(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Truecolor form for the terminal screen renderer: real
    /// crossterm on the CLI, the ANSI shim elsewhere.
    #[cfg(feature = "cli")]
    #[must_use]
    pub const fn to_terminal(self) -> crossterm::style::Color {
        crossterm::style::Color::Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }

    /// Truecolor form for the terminal screen renderer: real
    /// crossterm on the CLI, the ANSI shim elsewhere.
    #[cfg(not(feature = "cli"))]
    #[must_use]
    pub const fn to_terminal(self) -> crate::term::style::Color {
        crate::term::style::Color::Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }
}

/// Approximate RGB values for the legacy named colors, so existing colored
/// entities (particles, floating text) can join the truecolor pipeline.
#[must_use]
pub const fn legacy_rgb(color: Color) -> Rgb {
    match color {
        Color::Reset | Color::White => Rgb::new(255, 255, 255),
        Color::Black => Rgb::new(0, 0, 0),
        Color::DarkGrey => Rgb::new(128, 128, 128),
        Color::Red => Rgb::new(255, 60, 60),
        Color::DarkRed => Rgb::new(139, 0, 0),
        Color::Green => Rgb::new(60, 255, 60),
        Color::DarkGreen => Rgb::new(0, 139, 0),
        Color::Yellow => Rgb::new(255, 255, 60),
        Color::DarkYellow => Rgb::new(139, 139, 0),
        Color::Blue => Rgb::new(80, 80, 255),
        Color::DarkBlue => Rgb::new(0, 0, 139),
        Color::Magenta => Rgb::new(255, 60, 255),
        Color::DarkMagenta => Rgb::new(139, 0, 139),
        Color::Cyan => Rgb::new(60, 255, 255),
        Color::DarkCyan => Rgb::new(0, 139, 139),
        Color::Grey => Rgb::new(192, 192, 192),
    }
}

/// The full set of gradient stops one theme renders with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemePalette {
    /// Floor gradient: shadowed corner to lit center.
    pub floor_deep: Rgb,
    pub floor_light: Rgb,
    /// Border gradient swept around the perimeter.
    pub border_a: Rgb,
    pub border_b: Rgb,
    /// Snake gradient: bright head fading to the tail.
    pub snake_head: Rgb,
    pub snake_tail: Rgb,
    pub food: Rgb,
    pub obstacle: Rgb,
    /// Particles, halos, and other emissive accents.
    pub accent: Rgb,
}

#[expect(
    clippy::too_many_arguments,
    reason = "One argument per palette stop keeps theme tables readable"
)]
const fn palette(
    floor_deep: (u8, u8, u8),
    floor_light: (u8, u8, u8),
    border_a: (u8, u8, u8),
    border_b: (u8, u8, u8),
    snake_head: (u8, u8, u8),
    snake_tail: (u8, u8, u8),
    food: (u8, u8, u8),
    obstacle: (u8, u8, u8),
    accent: (u8, u8, u8),
) -> ThemePalette {
    ThemePalette {
        floor_deep: Rgb::new(floor_deep.0, floor_deep.1, floor_deep.2),
        floor_light: Rgb::new(floor_light.0, floor_light.1, floor_light.2),
        border_a: Rgb::new(border_a.0, border_a.1, border_a.2),
        border_b: Rgb::new(border_b.0, border_b.1, border_b.2),
        snake_head: Rgb::new(snake_head.0, snake_head.1, snake_head.2),
        snake_tail: Rgb::new(snake_tail.0, snake_tail.1, snake_tail.2),
        food: Rgb::new(food.0, food.1, food.2),
        obstacle: Rgb::new(obstacle.0, obstacle.1, obstacle.2),
        accent: Rgb::new(accent.0, accent.1, accent.2),
    }
}

impl ThemePalette {
    /// Every theme gets its own visual identity instead of a recolored
    /// glyph set on the same black board.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "One palette table entry per theme"
    )]
    pub const fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Classic => palette(
                (10, 26, 14),
                (28, 64, 34),
                (38, 92, 180),
                (90, 200, 120),
                (140, 255, 150),
                (24, 120, 44),
                (255, 84, 84),
                (196, 90, 220),
                (255, 214, 90),
            ),
            Theme::Dark => palette(
                (6, 6, 12),
                (22, 22, 38),
                (70, 70, 96),
                (150, 60, 90),
                (120, 255, 170),
                (20, 90, 60),
                (255, 70, 90),
                (150, 80, 200),
                (255, 180, 80),
            ),
            Theme::Retro => palette(
                (4, 18, 6),
                (12, 44, 16),
                (30, 160, 60),
                (120, 255, 140),
                (190, 255, 190),
                (30, 140, 50),
                (240, 255, 160),
                (20, 110, 40),
                (160, 255, 120),
            ),
            Theme::Neon => palette(
                (12, 4, 30),
                (34, 10, 66),
                (0, 229, 255),
                (255, 0, 200),
                (255, 240, 120),
                (255, 120, 0),
                (255, 0, 200),
                (255, 60, 60),
                (0, 255, 240),
            ),
            Theme::Ocean => palette(
                (4, 22, 44),
                (10, 54, 92),
                (0, 110, 180),
                (60, 220, 230),
                (170, 255, 240),
                (0, 140, 170),
                (255, 214, 90),
                (240, 248, 255),
                (120, 230, 255),
            ),
            Theme::Matrix => palette(
                (2, 12, 4),
                (6, 34, 12),
                (0, 120, 40),
                (80, 255, 120),
                (210, 255, 210),
                (0, 160, 60),
                (160, 255, 160),
                (0, 90, 30),
                (120, 255, 160),
            ),
            Theme::Galactic => palette(
                (6, 4, 24),
                (20, 14, 56),
                (40, 60, 180),
                (170, 80, 255),
                (160, 240, 255),
                (60, 80, 220),
                (255, 240, 180),
                (220, 90, 255),
                (255, 220, 140),
            ),
            Theme::Premium => palette(
                (26, 20, 6),
                (58, 44, 14),
                (190, 140, 30),
                (255, 220, 110),
                (170, 255, 230),
                (0, 150, 140),
                (120, 255, 120),
                (255, 90, 90),
                (255, 215, 0),
            ),
            Theme::Cyberpunk => palette(
                (18, 4, 26),
                (44, 10, 58),
                (255, 0, 140),
                (0, 240, 255),
                (255, 235, 90),
                (255, 140, 0),
                (0, 240, 255),
                (255, 50, 80),
                (255, 0, 200),
            ),
            Theme::Rainbow => palette(
                (16, 10, 30),
                (40, 26, 70),
                (255, 80, 80),
                (80, 160, 255),
                (255, 240, 130),
                (80, 200, 255),
                (255, 120, 220),
                (255, 160, 80),
                (160, 255, 200),
            ),
            Theme::Hacker => palette(
                (4, 14, 8),
                (10, 38, 20),
                (0, 170, 70),
                (120, 255, 170),
                (200, 255, 200),
                (0, 150, 60),
                (140, 255, 140),
                (90, 110, 100),
                (80, 255, 140),
            ),
            Theme::Blockchain => palette(
                (20, 16, 4),
                (48, 38, 10),
                (160, 120, 20),
                (255, 200, 60),
                (230, 230, 230),
                (110, 110, 120),
                (255, 200, 60),
                (0, 170, 190),
                (255, 190, 40),
            ),
            Theme::Esports => palette(
                (14, 8, 22),
                (36, 18, 52),
                (255, 50, 70),
                (60, 140, 255),
                (140, 240, 255),
                (40, 100, 230),
                (90, 160, 255),
                (255, 80, 200),
                (255, 220, 80),
            ),
            Theme::Solar => palette(
                (34, 14, 4),
                (78, 34, 10),
                (255, 150, 30),
                (255, 220, 90),
                (255, 230, 140),
                (230, 110, 20),
                (255, 80, 60),
                (170, 50, 30),
                (255, 190, 70),
            ),
            Theme::Metaverse => palette(
                (16, 6, 34),
                (42, 16, 78),
                (200, 60, 255),
                (60, 220, 255),
                (255, 255, 255),
                (150, 120, 255),
                (60, 240, 255),
                (230, 80, 220),
                (255, 140, 255),
            ),
        }
    }
}
