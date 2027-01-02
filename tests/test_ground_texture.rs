//! Ground texture: terrain, flora, water, and flow marks are the
//! ground the game happens on, not actors in it. They paint as
//! muted, deterministically thinned texture over the calm-floor
//! wash so the snake, food, and creature/hazard signal glyphs keep
//! the board's voice. Thinned cells fold their mark color into the
//! wash, so density information survives as tint.

use snake_game::game::{Difficulty, Game, GameState, Theme};

/// Glyphs the overlay ladder uses for ground cover: terrain ramp,
/// flora kinds, water depth/flow. Kept in sync with
/// `render::ground_texture::classify` by the frame test below.
const GROUND_GLYPHS: &[char] = &[
    '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█', // terrain ramp
    '♧', '♆', '♣', '♠', '▲', '¸', // flora kinds
    '~', '≈', '≋', '↑', '→', '↓', '←', '⇑', '⇒', '⇓', '⇐', // water
];

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game
}

fn frame(game: &Game) -> String {
    let mut buf: Vec<u8> = Vec::new();
    snake_game::ui::draw(game, &mut buf).expect("draw terminal frame");
    String::from_utf8_lossy(&buf).into_owned()
}

#[test]
fn fresh_frame_ground_is_texture_not_a_wall_of_glyphs() {
    // Before ground texture, every one of the 684 interior cells
    // (38x18) painted a full-strength ground glyph. Now roughly
    // GROUND_KEEP_PERCENT survive as muted glyphs and the rest
    // fold into the wash.
    let text = frame(&playing_game());
    let ground = text.chars().filter(|c| GROUND_GLYPHS.contains(c)).count();
    println!("ground glyphs in fresh frame: {ground} of 684 interior cells");
    assert!(
        (150..=420).contains(&ground),
        "ground glyphs {ground}, want thinned texture, not 684 and not bare"
    );
    // Actors and status still paint over the texture.
    assert!(text.contains("Score:"), "status line missing");
}

#[test]
fn classification_matches_the_engines_ground_sets() {
    use snake_game::render::ground_texture::{classify, MarkClass};
    for glyph in GROUND_GLYPHS {
        assert_eq!(classify(*glyph), MarkClass::Ground, "{glyph}");
    }
    for glyph in ['◎', '●', 'X', '>', '✦', '♥'] {
        assert_eq!(classify(glyph), MarkClass::Signal, "{glyph}");
    }
}
