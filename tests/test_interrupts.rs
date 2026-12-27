//! Non-blocking interrupts: merchant visits and level-up choices are banked
//! as offers instead of hijacking the run (see src/game/interrupts.rs).

use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameState, PendingInterrupt, Theme};
use snake_game::snake::{Direction, Point, Snake};

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.xp_to_next_level = u32::MAX;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 15 };
    game.merchant = None;
    game
}

#[test]
fn stepping_on_a_merchant_banks_a_visit_instead_of_hijacking_the_run() {
    let mut game = playing_game();
    game.merchant = Some(Point { x: 11, y: 10 });

    game.update();

    assert_eq!(game.state, GameState::Playing, "the run must not be hijacked");
    assert_eq!(game.merchant, None);
    assert_eq!(game.pending_interrupts.len(), 1);
    assert_eq!(
        game.pending_interrupts.count(PendingInterrupt::MerchantVisit),
        1
    );
    let hud = game.pending_interrupts.hud_label().expect("hand shown");
    assert!(hud.contains('🃏'), "deck hand in HUD: {hud}");
    assert!(hud.contains("V open"), "open key taught: {hud}");
}

#[test]
fn levelling_up_banks_the_choice_instead_of_hijacking_the_run() {
    let mut game = playing_game();
    game.xp_to_next_level = 10;
    let level_before = game.player_level;

    game.gain_xp(10);

    assert_eq!(game.state, GameState::Playing, "the run must not be hijacked");
    assert_eq!(game.player_level, level_before + 1);
    assert_eq!(
        game.pending_interrupts.count(PendingInterrupt::LevelUpChoice),
        1
    );
    assert!(game.level_up_options.is_empty(), "options generate on open");

    assert!(game.open_next_interrupt());
    assert_eq!(game.state, GameState::LevelUp);
    assert_eq!(game.level_up_options.len(), 3);
    assert!(game.pending_interrupts.is_empty());
}

#[test]
fn banked_offers_open_oldest_first() {
    let mut game = playing_game();
    game.queue_interrupt(PendingInterrupt::MerchantVisit);
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    assert_eq!(game.pending_interrupts.len(), 2);

    assert!(game.open_next_interrupt());
    assert_eq!(game.state, GameState::MerchantShop);

    game.state = GameState::Playing;
    assert!(game.open_next_interrupt());
    assert_eq!(game.state, GameState::LevelUp);

    game.state = GameState::Playing;
    assert!(!game.open_next_interrupt(), "nothing left to open");
    assert_eq!(game.state, GameState::Playing);
}

#[test]
fn reset_clears_banked_offers() {
    let mut game = playing_game();
    game.queue_interrupt(PendingInterrupt::MerchantVisit);
    game.reset();
    assert!(game.pending_interrupts.is_empty());
    assert_eq!(game.pending_interrupts.hud_label(), None);
}

#[test]
fn autopilot_does_not_detour_to_a_merchant() {
    let mut game = playing_game();
    // Merchant directly above the head, food straight ahead: the bot must
    // keep heading for food rather than detouring up to the merchant.
    game.merchant = Some(Point { x: 10, y: 9 });

    let mv = game.calculate_autopilot_move();

    assert_ne!(mv, Some(Direction::Up));
}
