//! The render engine: truecolor theme palettes, dynamic lighting, and
//! scene composition shared by the terminal renderer, the web canvas
//! renderer, and the headless screenshot rasterizer.
//!
//! Before this module every renderer hard-coded its own flat colors —
//! white square snake, green square food, black void — so the game looked
//! the same no matter the theme or what was happening on the board. Now a
//! [`Scene`] shades the floor with a gradient, checkerboard, vignette, and
//! light pools cast by the snake, food, and particles; the snake is a
//! head-to-tail gradient; food pulses; borders sweep a gradient. The
//! renderers only decide *how* to paint (glyphs vs. canvas vs. pixels),
//! never *what color* anything is.

pub mod calm_floor;
pub mod framebuffer;
pub mod ground_texture;
pub mod lighting;
pub mod palette;
pub mod scene;
pub mod screenshot;
pub mod sky_paint;

pub use framebuffer::{
    Cell, FrameBuffer, PresentOutcome, PresentStats, Presenter, Style, char_width,
};
pub use lighting::{vignette, Light, Lighting};
pub use palette::{legacy_rgb, Rgb, ThemePalette};
pub use scene::Scene;
