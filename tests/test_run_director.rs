//! Run director: tick-based combo economy, score ledger, death/respawn
//! grace, and the graded run summary. Regression target: the old
//! wall-clock combo multiplied score by an uncapped chain, so headless
//! playtests scored 836k points for 634 food.

use snake_game::game::{
    ComboMeter, Difficulty, Game, GameMode, GameState, RunDirector, ScoreSource, Theme,
};

#[test]
fn multiplier_is_tiered_and_capped_at_eight() {
    let mut meter = ComboMeter::default();
    let mut last_multiplier = 0;
    for _ in 0..500 {
        let (_, multiplier) = meter.register_eat();
        assert!(multiplier <= 8, "multiplier must cap at x8");
        last_multiplier = multiplier;
    }
    assert_eq!(meter.chain, 500);
    assert_eq!(last_multiplier, 8);
    assert_eq!(meter.best_chain, 500);
}

#[test]
fn window_shrinks_as_chain_grows() {
    let mut meter = ComboMeter::default();
    meter.register_eat();
    let early = meter.window();
    for _ in 0..30 {
        meter.register_eat();
    }
    assert!(meter.window() < early);
    assert_eq!(meter.window(), 18, "window floors at 18 ticks");
}

#[test]
fn chain_lapses_after_window_and_restarts_at_one() {
    let mut meter = ComboMeter::default();
    meter.register_eat();
    meter.register_eat();
    assert_eq!(meter.chain, 2);
    let mut lapsed = false;
    for _ in 0..100 {
        lapsed |= meter.on_tick();
    }
    assert!(lapsed);
    assert!(!meter.active);
    let (chain, multiplier) = meter.register_eat();
    assert_eq!(chain, 1);
    assert_eq!(multiplier, 1);
    assert_eq!(meter.best_chain, 2, "best chain survives the lapse");
}

#[test]
fn hud_label_shows_multiplier_chain_and_bar() {
    let mut meter = ComboMeter::default();
    assert!(meter.hud_label().is_empty());
    for _ in 0..13 {
        meter.register_eat();
    }
    let label = meter.hud_label();
    assert!(label.contains("Combo x4"), "label: {label}");
    assert!(label.contains("chain 13"), "label: {label}");
    assert!(label.contains('['), "label: {label}");
}

#[test]
fn ledger_books_points_by_source() {
    let mut director = RunDirector::default();
    director.award(ScoreSource::Food, 16);
    director.award(ScoreSource::Bonus, 80);
    director.award(ScoreSource::Pickup, 25);
    director.award(ScoreSource::Other, 5);
    assert_eq!(director.ledger.total(), 126);
    assert_eq!(director.ledger.food, 16);
}

#[test]
fn grace_only_saves_a_run_with_a_spare_life() {
    let mut director = RunDirector::default();
    director.on_death("wall", true);
    assert!(director.grace_saves(3));
    assert!(director.grace_saves(2));
    assert!(!director.grace_saves(1), "final death always lands");
    assert!(!director.grace_saves(0), "scripted endings always land");
    for _ in 0..25 {
        director.on_tick();
    }
    assert!(!director.grace_saves(3), "grace expires");
}

#[test]
fn death_breaks_chain_and_flash_is_timed() {
    let mut director = RunDirector::default();
    for _ in 0..10 {
        director.register_food();
    }
    director.on_death("You Died!", true);
    assert_eq!(director.deaths, 1);
    assert_eq!(director.combo.chain, 0);
    assert!(director.on_tick(), "flash lit right after death");
    let mut lit = true;
    for _ in 0..20 {
        lit = director.on_tick();
    }
    assert!(!lit, "flash clears instead of staying lit all run");
}

#[test]
fn summary_lines_report_grade_ledger_and_cause() {
    let mut director = RunDirector::default();
    for _ in 0..60 {
        director.register_food();
        director.on_tick();
    }
    director.award(ScoreSource::Food, 480);
    director.on_death("You Died!", false);
    let lines = director.summary_lines(480);
    assert!(lines[0].contains("Grade"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("Best chain 60")));
    assert!(lines.iter().any(|l| l.contains("food 480")));
    assert!(lines.iter().any(|l| l.contains("Final cause")));
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn game_death_counts_and_grace_absorbs_chain_death() {
    let mut game = playing_game();
    assert_eq!(game.lives, 3);
    game.handle_death("You Died!");
    assert_eq!(game.lives, 2);
    assert_eq!(game.director.deaths, 1);
    assert!(game.just_died);
    // Immediate second death inside the grace window is absorbed.
    game.handle_death("You Died!");
    assert_eq!(game.lives, 2, "grace absorbs the chain-death");
    assert_eq!(game.director.deaths, 1);
    assert_eq!(game.director.grace_saves, 1);
    // After grace expires deaths land again, and just_died clears.
    for _ in 0..30 {
        game.director.on_tick();
    }
    game.update();
    assert!(!game.just_died, "death flash must clear during play");
    game.handle_death("You Died!");
    assert_eq!(game.lives, 1);
    assert_eq!(game.director.deaths, 2);
}

#[test]
fn eating_through_game_books_ledger_and_caps_score() {
    let mut game = playing_game();
    let head = game.snake.head();
    // Eat 200 food in a row through the real collision path: the old
    // economy would pay ~2+4+6+... (quadratic); the director caps the
    // multiplier at x8, so 200 Normal food pays at most 200*2*8.
    for _ in 0..200 {
        game.process_food_collision(head, false);
    }
    assert_eq!(game.director.combo.chain, 200);
    assert_eq!(game.director.combo.multiplier(), 8);
    assert!(game.score <= 200 * 2 * 8, "score {} must stay bounded", game.score);
    // Level-ups bank Decision Deck cards; past the hand limit the
    // oldest liquidates into bonus points, so the ledger total (food
    // + deck bonus) explains the score, not food alone.
    assert!(game.director.ledger.bonus > 0, "deck liquidations booked");
    assert_eq!(game.director.ledger.total(), game.score);
    assert_eq!(game.director.eats, 200);
}

#[test]
fn reconcile_books_unbooked_score_into_other() {
    let mut director = RunDirector::default();
    director.award(ScoreSource::Food, 16);
    director.reconcile(116); // e.g. a +100 boss kill bypassed award()
    assert_eq!(director.ledger.other, 100);
    assert_eq!(director.ledger.total(), 116);
    director.reconcile(106); // a -10 penalty
    assert_eq!(director.ledger.other, 90);
    assert_eq!(director.ledger.total(), 106);
}
