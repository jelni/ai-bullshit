//! Calm floor: the terminal board paints its shaded floor as a
//! truecolor background wash instead of density-glyph soup, density
//! marks fold into that wash, and symbolic marks keep their glyphs.

use std::collections::HashSet;

use snake_game::game::{Difficulty, Game, GameState, Theme};
use snake_game::render::calm_floor::{density_strength, fog_paint, paint};
use snake_game::render::Rgb;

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
fn density_glyphs_are_the_only_ones_that_fold() {
    for glyph in ['▓', '▒', '░', '·'] {
        assert!(density_strength(glyph).is_some(), "{glyph} folds");
    }
    for glyph in ['→', '♣', '◎', 'X', '●', ' '] {
        assert!(density_strength(glyph).is_none(), "{glyph} stays symbolic");
    }
}

#[test]
fn paint_keeps_symbolic_marks_and_washes_density() {
    let floor = Rgb::new(50, 80, 50);
    let mark = Rgb::new(240, 120, 40);
    let symbolic = paint('◎', Some(mark), floor, 0.0);
    assert_eq!(symbolic.glyph, '◎');
    assert_eq!(symbolic.fg, Some(mark));
    // Ground cover (flora ♣) keeps its glyph here but paints
    // muted toward the floor — see render::ground_texture.
    let ground = paint('♣', Some(mark), floor, 0.0);
    assert_eq!(ground.glyph, '♣');
    assert_ne!(ground.fg, Some(mark));
    let density = paint('▒', Some(mark), floor, 0.0);
    assert_eq!(density.glyph, ' ');
    assert_eq!(density.fg, None);
    assert!(density.bg.r > floor.r, "mark color survives in the wash");
    assert!(fog_paint(floor).bg.luminance() < 0.05);
}

#[test]
fn terminal_frame_paints_floor_as_background_wash() {
    let text = frame(&playing_game());
    // Truecolor background escapes, many distinct washes (gradient +
    // checkerboard + light pools), not one flat fill.
    let washes: HashSet<&str> = text
        .split("\u{1b}[48;2;")
        .skip(1)
        .filter_map(|rest| rest.split('m').next())
        .collect();
    assert!(
        washes.len() >= 8,
        "expected a shaded floor gradient, got {} washes",
        washes.len()
    );
    // The wash is reset before actors/status paint.
    assert!(text.contains("\u{1b}[49m"), "background reset missing");
}

#[test]
fn terminal_frame_is_no_longer_density_glyph_soup() {
    let text = frame(&playing_game());
    let density_glyphs = text.chars().filter(|c| matches!(c, '▓' | '▒' | '░')).count();
    assert!(
        density_glyphs < 20,
        "floor still shouts: {density_glyphs} density glyphs in one frame"
    );
}

#[test]
fn actors_still_paint_over_the_wash() {
    let game = playing_game();
    let text = frame(&game);
    // Status line and border survive; the frame is a full board, not
    // a blank wash.
    assert!(text.contains("Score:"), "status line missing");
    assert!(text.chars().count() > 800, "frame suspiciously small");
}
