//! Calm floor: the terminal board stops shouting.
//!
//! The terminal floor used to paint every cell with a density glyph
//! (`▓▒░·`) in a truecolor foreground. With dozens of subsystem
//! overlays able to claim a cell, a mid-run board read as glyph soup:
//! the snake and the food competed with thousands of equally loud
//! floor marks, and the light pools the scene computed were only
//! visible as denser noise.
//!
//! This module turns that inside out. The floor itself is now painted
//! as a truecolor *background* — the same shaded floor the web canvas
//! and the screenshot rasterizer already show (gradient, checkerboard,
//! vignette, sun shade, light pools) — and only genuinely symbolic
//! marks (a creature, a flow arrow, a ring) keep a foreground glyph,
//! sitting on a dimmed version of the floor so they read as objects
//! *on* the ground instead of texture *in* it. Density marks (light
//! pools, umbra, scent, turf ink) fold into the background: their
//! color blends into the floor by their strength, so the information
//! survives as a wash instead of a glyph.
//!
//! The decision is pure and total: given the glyph and color the
//! overlay ladder chose, plus the scene's floor color for the cell,
//! [`paint`] returns exactly what the terminal should emit. The
//! renderer only handles escape-code run-length bookkeeping.

use super::ground_texture::{classify, keep_glyph, muted_fg, thinned_wash, MarkClass};
use super::palette::Rgb;

/// How one terminal floor cell is painted: a glyph (often a space),
/// an optional foreground for symbolic marks, and the background wash
/// every cell now carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloorPaint {
    pub glyph: char,
    pub fg: Option<Rgb>,
    pub bg: Rgb,
}

/// Background quantization step: neighboring cells whose washes land
/// in the same bucket share one escape sequence, so a smooth floor
/// gradient stays a handful of runs instead of one SGR per cell.
pub const BG_QUANTIZE_STEP: u8 = 12;

/// Floor washes are dimmed relative to the rasterizer's floor so
/// actors painted afterwards (snake, food, hazards) keep their pop
/// against the ground they move over.
const FLOOR_DIM: f32 = 0.78;

/// Symbolic marks sit on a darker floor than plain cells: the glyph
/// is the information, the ground under it recedes.
const MARK_FLOOR_DIM: f32 = 0.52;

/// Strength with which a density mark's color folds into the floor
/// wash, by glyph. `None` for symbolic glyphs, which keep their
/// foreground instead.
#[must_use]
pub const fn density_strength(glyph: char) -> Option<f32> {
    match glyph {
        '▓' => Some(0.78),
        '▒' => Some(0.62),
        '░' => Some(0.46),
        '·' => Some(0.30),
        _ => None,
    }
}

/// Decide the paint for one floor cell.
///
/// * `glyph` / `mark_color`: what the overlay precedence ladder chose
///   for this cell (`' '` with `None` for unclaimed floor).
/// * `floor`: the scene's shaded floor color for the cell, already
///   carrying gradient, checkerboard, sun shade, and light pools.
/// * `density`: light-pool coverage (`Scene::light_density`); plain
///   floor brightens gently with it so pools glow even where no
///   overlay claimed the cell.
#[must_use]
pub fn paint(glyph: char, mark_color: Option<Rgb>, floor: Rgb, density: f32) -> FloorPaint {
    if glyph == ' ' {
        let glow = density.clamp(0.0, 1.0).mul_add(0.35, FLOOR_DIM);
        return FloorPaint {
            glyph: ' ',
            fg: None,
            bg: floor.scale(glow).quantized(BG_QUANTIZE_STEP),
        };
    }
    if let Some(strength) = density_strength(glyph) {
        // A density mark becomes a wash: its color, blended into the
        // floor by strength, with no glyph left to compete with the
        // actors. Without a mark color (defensive; the ladder always
        // supplies one) the plain floor wash stands.
        let bg = mark_color.map_or_else(
            || floor.scale(FLOOR_DIM),
            |color| floor.scale(FLOOR_DIM).lerp(color, strength),
        );
        return FloorPaint {
            glyph: ' ',
            fg: None,
            bg: bg.quantized(BG_QUANTIZE_STEP),
        };
    }
    // Ground texture (see ground_texture.rs): a kept terrain /
    // flora / water glyph paints muted toward the floor, so
    // signal marks and the actors above them keep the voice.
    let fg = match (classify(glyph), mark_color) {
        (MarkClass::Ground, Some(color)) => Some(muted_fg(color, floor)),
        (_, color) => color,
    };
    FloorPaint {
        glyph,
        fg,
        bg: floor.scale(MARK_FLOOR_DIM).quantized(BG_QUANTIZE_STEP),
    }
}

/// [`paint`] at a known cell.
///
/// Ground marks (terrain, flora, water, flow — see
/// `ground_texture`) additionally thin deterministically by
/// cell, folding into the wash as tint where their glyph
/// recedes. Signal marks are unaffected.
#[must_use]
pub fn paint_at(
    glyph: char,
    mark_color: Option<Rgb>,
    floor: Rgb,
    density: f32,
    x: u16,
    y: u16,
) -> FloorPaint {
    if classify(glyph) == MarkClass::Ground && !keep_glyph(x, y, glyph) {
        return FloorPaint {
            glyph: ' ',
            fg: None,
            bg: thinned_wash(mark_color, floor.scale(FLOOR_DIM))
                .quantized(BG_QUANTIZE_STEP),
        };
    }
    paint(glyph, mark_color, floor, density)
}

/// The wash for a fogged cell: near-black, so fog reads as darkness
/// swallowing the board rather than as unpainted terminal default.
#[must_use]
pub fn fog_paint(floor: Rgb) -> FloorPaint {
    FloorPaint {
        glyph: ' ',
        fg: None,
        bg: floor.scale(0.10).quantized(BG_QUANTIZE_STEP),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: Rgb = Rgb::new(60, 90, 60);

    #[test]
    fn plain_floor_is_a_space_on_a_shaded_wash() {
        let p = paint(' ', None, FLOOR, 0.0);
        assert_eq!(p.glyph, ' ');
        assert_eq!(p.fg, None);
        assert!(p.bg.luminance() < FLOOR.luminance());
        assert!(p.bg.luminance() > 0.0);
    }

    #[test]
    fn light_pools_brighten_plain_floor() {
        let dark = paint(' ', None, FLOOR, 0.0);
        let lit = paint(' ', None, FLOOR, 1.0);
        assert!(lit.bg.luminance() > dark.bg.luminance());
    }

    #[test]
    fn density_glyphs_fold_into_the_wash() {
        let scent = Rgb::new(255, 120, 40);
        for glyph in ['▓', '▒', '░', '·'] {
            let p = paint(glyph, Some(scent), FLOOR, 0.0);
            assert_eq!(p.glyph, ' ', "{glyph} should not survive as a glyph");
            assert_eq!(p.fg, None);
            // The wash moved toward the mark color: redder than floor.
            assert!(p.bg.r > FLOOR.r, "{glyph} wash lost its mark color");
        }
    }

    #[test]
    fn stronger_density_marks_wash_harder() {
        let scent = Rgb::new(255, 120, 40);
        let faint = paint('·', Some(scent), FLOOR, 0.0);
        let strong = paint('▓', Some(scent), FLOOR, 0.0);
        assert!(strong.bg.r > faint.bg.r);
    }

    #[test]
    fn symbolic_marks_keep_their_glyph_and_foreground() {
        let ring = Rgb::new(80, 160, 255);
        let p = paint('◎', Some(ring), FLOOR, 0.0);
        assert_eq!(p.glyph, '◎');
        assert_eq!(p.fg, Some(ring));
        // Ground under a mark recedes below plain floor.
        assert!(p.bg.luminance() < paint(' ', None, FLOOR, 0.0).bg.luminance());
    }

    #[test]
    fn ground_marks_paint_muted_and_thin_by_cell() {
        let grass = Rgb::new(45, 175, 50);
        // Kept ground glyph: muted toward the floor, not exact.
        let kept = paint('♧', Some(grass), FLOOR, 0.0);
        assert_eq!(kept.glyph, '♧');
        assert_ne!(kept.fg, Some(grass));
        // Across a row of cells some ground glyphs thin into the
        // wash and some stay; signal marks never thin.
        let mut thinned = 0;
        let mut stayed = 0;
        for x in 0..40_u16 {
            let p = paint_at('♧', Some(grass), FLOOR, 0.0, x, 3);
            if p.glyph == ' ' {
                thinned += 1;
                assert_eq!(p.fg, None);
            } else {
                stayed += 1;
            }
            assert_eq!(paint_at('◎', Some(grass), FLOOR, 0.0, x, 3).glyph, '◎');
        }
        assert!(thinned > 0 && stayed > 0, "thinned={thinned} stayed={stayed}");
    }

    #[test]
    fn fog_is_near_black() {
        let p = fog_paint(FLOOR);
        assert_eq!(p.glyph, ' ');
        assert!(p.bg.luminance() < 0.05);
    }

    #[test]
    fn washes_are_quantized_for_run_length() {
        for density in [0.0, 0.37, 1.0] {
            let p = paint(' ', None, Rgb::new(61, 91, 63), density);
            assert_eq!(p.bg.r % BG_QUANTIZE_STEP, 0);
            assert_eq!(p.bg.g % BG_QUANTIZE_STEP, 0);
            assert_eq!(p.bg.b % BG_QUANTIZE_STEP, 0);
        }
    }
}
