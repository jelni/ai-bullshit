//! Ground texture: the land stops competing with the actors.
//!
//! Calm floor gave the board a shaded background wash and folded
//! density marks into it, but every remaining cell still painted a
//! full-strength foreground glyph: in a fresh 40x20 frame all 684
//! interior cells carry a ground glyph — terrain ramp blocks, flora
//! suits, water waves and flow arrows — each as loud as the snake.
//! The board read as texture with a snake lost in it.
//!
//! This module splits overlay marks into two voices:
//!
//! * **Ground** — terrain height, flora cover, water depth and
//!   flow: the land the game happens on. Ground glyphs paint
//!   *muted* (foreground blended toward the floor wash) and
//!   *thinned*: a deterministic per-cell hash keeps roughly
//!   [`GROUND_KEEP_PERCENT`] of them as glyphs and folds the rest
//!   into the wash as tint, so cover density still reads as color
//!   where the glyph itself recedes. The hash is a pure function
//!   of `(x, y, glyph)`, so a cell never flickers between frames
//!   and seeded runs render identically everywhere.
//! * **Signal** — creatures, hazards, rings, and every other mark
//!   a subsystem raises to be noticed. Signal glyphs keep their
//!   exact foreground, untouched: muting the ground is what gives
//!   them their pop back.
//!
//! Classification is by glyph, matching the sets the terrain,
//! flora, and water engines emit (`TerrainEngine::glyph`,
//! `FloraKind::glyph`, `WaterEngine::glyph`). A signal mark that
//! happens to reuse a ground glyph is muted and possibly thinned
//! but never erased — its color survives in the wash tint.

use super::palette::Rgb;

/// Which voice an overlay mark speaks in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkClass {
    /// Terrain, flora, water, flow: texture on the wash.
    Ground,
    /// Creatures, hazards, rings: full-strength foreground.
    Signal,
}

/// Share of ground cells that keep their glyph.
///
/// The rest fold into the wash as tint. Low enough that the
/// board reads as
/// land with texture, high enough that cover patterns (a reed
/// bed, a ridge line, a river's course) stay legible.
pub const GROUND_KEEP_PERCENT: u32 = 42;

/// How far a kept ground glyph's foreground blends toward the
/// floor wash. The hue survives; the shout does not.
const GROUND_MUTE: f32 = 0.55;

/// Strength with which a thinned ground cell's mark color tints
/// the wash, so density information survives the glyph.
const GROUND_TINT: f32 = 0.38;

/// Classify an overlay glyph. Ground is exactly the glyph sets
/// the terrain ramp, flora kinds, and water depth/flow emit;
/// everything else is signal.
#[must_use]
pub const fn classify(glyph: char) -> MarkClass {
    match glyph {
        // Terrain ramp (TerrainEngine::glyph), summit/deep block.
        '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█'
        // Flora kinds (FloraKind::glyph): grass, reeds, brush,
        // canopy, pine, sparse fleck.
        | '♧' | '♆' | '♣' | '♠' | '▲' | '¸'
        // Water (WaterEngine::glyph): shallows, still water,
        // flow arrows at both depths.
        | '~' | '≈' | '≋' | '↑' | '→' | '↓' | '←' | '⇑' | '⇒'
        | '⇓' | '⇐' => MarkClass::Ground,
        _ => MarkClass::Signal,
    }
}

/// Whether the ground glyph at `(x, y)` survives thinning.
///
/// Pure and stable: the same cell with the same glyph decides
/// identically every frame, so texture never flickers; a cell
/// whose cover kind changes re-rolls, which reads as the land
/// itself changing.
#[must_use]
pub fn keep_glyph(x: u16, y: u16, glyph: char) -> bool {
    // Splitmix-style integer hash over the cell and glyph; the
    // multipliers spread neighboring cells across the range so
    // kept glyphs scatter instead of striping.
    let mut h = u32::from(x)
        .wrapping_mul(0x9E37_79B1)
        ^ u32::from(y).wrapping_mul(0x85EB_CA6B)
        ^ (glyph as u32).wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h % 100 < GROUND_KEEP_PERCENT
}

/// Mute a kept ground glyph's foreground toward the floor: hue
/// kept, volume down, so signal marks and actors outrank it.
#[must_use]
pub fn muted_fg(mark: Rgb, floor: Rgb) -> Rgb {
    mark.lerp(floor, GROUND_MUTE)
}

/// Wash for a thinned ground cell: the floor tinted by the mark
/// color, so a dense reed bed still reads denser than bare land
/// even where its glyphs receded.
#[must_use]
pub fn thinned_wash(mark: Option<Rgb>, floor: Rgb) -> Rgb {
    mark.map_or(floor, |color| floor.lerp(color, GROUND_TINT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_sets_classify_as_ground() {
        for glyph in [
            '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█', '♧', '♆', '♣',
            '♠', '▲', '¸', '~', '≈', '≋', '↑', '→', '↓', '←', '⇑',
            '⇒', '⇓', '⇐',
        ] {
            assert_eq!(classify(glyph), MarkClass::Ground, "{glyph}");
        }
    }

    #[test]
    fn signal_glyphs_stay_signal() {
        for glyph in ['◎', '●', 'X', '>', '✦', '♞', '⚠', '♥', ' '] {
            assert_eq!(classify(glyph), MarkClass::Signal, "{glyph}");
        }
    }

    #[test]
    fn thinning_keeps_roughly_the_configured_share() {
        let mut kept = 0_u32;
        let mut total = 0_u32;
        for y in 0..40_u16 {
            for x in 0..80_u16 {
                total += 1;
                if keep_glyph(x, y, '♧') {
                    kept += 1;
                }
            }
        }
        let percent = kept * 100 / total;
        assert!(
            (30..=55).contains(&percent),
            "kept {percent}% of ground cells, want ~{GROUND_KEEP_PERCENT}%"
        );
    }

    #[test]
    fn thinning_is_stable_and_scattered() {
        // Same cell, same decision, every call: no flicker.
        for y in 0..20_u16 {
            for x in 0..40_u16 {
                assert_eq!(keep_glyph(x, y, '█'), keep_glyph(x, y, '█'));
            }
        }
        // Neighbors do not move in lockstep: some adjacent pairs
        // disagree, so texture scatters instead of striping.
        let disagreements = (0..40_u16)
            .filter(|&x| keep_glyph(x, 7, '♧') != keep_glyph(x + 1, 7, '♧'))
            .count();
        assert!(disagreements >= 8, "only {disagreements} disagreements");
    }

    #[test]
    fn muted_fg_moves_toward_the_floor() {
        let mark = Rgb::new(240, 40, 40);
        let floor = Rgb::new(40, 80, 40);
        let muted = muted_fg(mark, floor);
        assert!(muted.r < mark.r && muted.r > floor.r);
        assert!(muted.g > mark.g && muted.g < floor.g);
    }

    #[test]
    fn thinned_wash_carries_the_mark_tint() {
        let mark = Rgb::new(30, 95, 200);
        let floor = Rgb::new(50, 80, 50);
        let wash = thinned_wash(Some(mark), floor);
        assert!(wash.b > floor.b, "water tint lost in the wash");
        assert_eq!(thinned_wash(None, floor), floor);
    }
}
