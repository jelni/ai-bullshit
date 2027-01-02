//! Boss intent is drawn, not just logged: the telegraph every
//! frontend renders (gaze while tracking, truncated at cover
//! while losing the trail, last-seen + sweep ring while
//! searching, dashed-through-walls for spectral kinds).
//! Regression context (2027-01-02 playtest): bosses searched
//! 43-122 ticks/run with only a HUD suffix saying so; the
//! board showed neither last-seen nor where they would look
//! next, and screenshots did not draw bosses at all.

use snake_game::game::{
    Boss, BossIntentKind, BossType, Difficulty, Game, GameMode,
    GameState, Theme,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn playing_game() -> Game {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

fn boss_at(x: u16, y: u16, kind: BossType) -> Boss {
    Boss {
        position: pt(x, y),
        health: 10,
        max_health: 10,
        move_timer: 0,
        shoot_timer: 0,
        kind,
        state_timer: 0,
    }
}

#[test]
fn tracking_gaze_reaches_toward_the_head() {
    let game = playing_game();
    let head = game.snake.head();
    let boss = boss_at(head.x - 6, head.y, BossType::Charger);
    let intent = game.boss_intent(&boss);
    assert_eq!(intent.kind, BossIntentKind::Tracking);
    assert!(!intent.gaze.is_empty());
    assert!(intent.sweep.is_empty());
    assert_eq!(intent.alert, 1.0);
}

#[test]
fn concealed_head_reads_as_losing_the_trail() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.flora.concealed = true;
    let boss = boss_at(head.x - 6, head.y, BossType::Charger);
    let intent = game.boss_intent(&boss);
    assert_eq!(intent.kind, BossIntentKind::LosingTrail);
}

#[test]
fn searching_shows_last_seen_and_sweep_ring() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.boss_scent.observe(head, false, 0, Some(6));
    for streak in 1..=4 {
        game.boss_scent.observe(head, true, streak, Some(6));
    }
    assert!(game.boss_scent.searching());
    let boss = boss_at(head.x - 6, head.y, BossType::Charger);
    let intent = game.boss_intent(&boss);
    assert_eq!(intent.kind, BossIntentKind::Searching);
    assert!(intent.gaze.is_empty());
    assert_eq!(intent.last_seen, Some(head));
    assert_eq!(intent.sweep.len(), 8);
    assert!(intent.sweep_target.is_some());
}

#[test]
fn spectral_gaze_ignores_cover_and_search() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.flora.concealed = true;
    let boss = boss_at(head.x - 6, head.y, BossType::Phantom);
    let intent = game.boss_intent(&boss);
    assert_eq!(intent.kind, BossIntentKind::Spectral);
    assert!(!intent.gaze.is_empty());
}

#[test]
fn sweep_cells_empty_unless_searching() {
    let game = playing_game();
    assert!(
        game.boss_scent
            .sweep_cells(pt(5, 5), game.width, game.height)
            .is_empty()
    );
}
