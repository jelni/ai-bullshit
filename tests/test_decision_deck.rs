//! Decision Deck: banked offers are a hand of aging cards that pay a
//! dividend for when they are opened (see src/game/decision_deck.rs).
//! Regression context: the old FIFO queue finished a playtest run
//! with nine offers banked and never opened.

use rand::SeedableRng;
use snake_game::game::{
    DECK_GOLDEN_TICKS, DECK_HAND_LIMIT, DECK_RIPENING_TICKS, DECK_STALE_TICKS, DecisionDeck,
    DeckEvent, DeckTier, Difficulty, Game, GameState, PendingInterrupt, Theme,
};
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
fn cards_age_through_tiers() {
    assert_eq!(DeckTier::from_age(0), DeckTier::Fresh);
    assert_eq!(DeckTier::from_age(DECK_RIPENING_TICKS - 1), DeckTier::Fresh);
    assert_eq!(DeckTier::from_age(DECK_RIPENING_TICKS), DeckTier::Ripening);
    assert_eq!(DeckTier::from_age(DECK_GOLDEN_TICKS), DeckTier::Golden);
    assert_eq!(DeckTier::from_age(DECK_STALE_TICKS), DeckTier::Stale);
    assert_eq!(DeckTier::from_age(DECK_STALE_TICKS + 5000), DeckTier::Stale);
}

#[test]
fn dividend_rewards_timing() {
    let mut deck = DecisionDeck::new();
    deck.push(PendingInterrupt::LevelUpChoice);
    let fresh = deck.hand[0].dividend(0);
    deck.hand[0].age_ticks = DECK_RIPENING_TICKS;
    let ripening = deck.hand[0].dividend(0);
    deck.hand[0].age_ticks = DECK_GOLDEN_TICKS;
    let golden = deck.hand[0].dividend(0);
    deck.hand[0].age_ticks = DECK_STALE_TICKS;
    let stale = deck.hand[0].dividend(0);
    assert!(golden.points > ripening.points, "golden is the jackpot");
    assert!(ripening.points > fresh.points);
    assert!(stale.points < fresh.points, "stale is a pittance");
    assert!(golden.coins > stale.coins);
    assert!(golden.stamina > 0.0);
    assert_eq!(stale.stamina, 0.0);
}

#[test]
fn fresh_opens_build_a_tempo_streak() {
    let mut deck = DecisionDeck::new();
    for _ in 0..3 {
        deck.push(PendingInterrupt::MerchantVisit);
        let opened = deck.open_selected().expect("card opens");
        assert_eq!(opened.tier, DeckTier::Fresh);
    }
    assert_eq!(deck.best_tempo_streak, 3);
    assert_eq!(deck.opened, 3);
    // A stale open breaks the streak.
    deck.push(PendingInterrupt::MerchantVisit);
    deck.hand[0].age_ticks = DECK_STALE_TICKS;
    let opened = deck.open_selected().expect("stale card opens");
    assert_eq!(opened.tier, DeckTier::Stale);
    assert_eq!(deck.tempo_streak, 0);
    assert_eq!(deck.stale_opened, 1);
}

#[test]
fn selection_cycles_and_opens_the_chosen_card_not_the_oldest() {
    let mut game = playing_game();
    game.queue_interrupt(PendingInterrupt::MerchantVisit);
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    // Default selection is the oldest (merchant); cycle to the level-up.
    assert!(game.cycle_decision_deck());
    assert!(game.open_next_interrupt());
    assert_eq!(game.state, GameState::LevelUp, "chosen card opened");
    assert_eq!(game.pending_interrupts.len(), 1);
    assert_eq!(
        game.pending_interrupts.count(PendingInterrupt::MerchantVisit),
        1,
        "merchant card still in hand"
    );
}

#[test]
fn hand_limit_liquidates_the_oldest_card() {
    let mut game = playing_game();
    for _ in 0..DECK_HAND_LIMIT {
        game.queue_interrupt(PendingInterrupt::MerchantVisit);
    }
    assert_eq!(game.pending_interrupts.len(), DECK_HAND_LIMIT);
    let score_before = game.score;
    let coins_before = game.stats.coins;
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    assert_eq!(
        game.pending_interrupts.len(),
        DECK_HAND_LIMIT,
        "hand never piles past the limit"
    );
    assert_eq!(game.pending_interrupts.liquidated, 1);
    assert!(game.score > score_before, "liquidation pays consolation");
    assert!(game.stats.coins > coins_before);
    assert_eq!(
        game.pending_interrupts.count(PendingInterrupt::LevelUpChoice),
        1,
        "the new card was dealt"
    );
}

#[test]
fn opening_a_golden_card_pays_the_jackpot() {
    let mut game = playing_game();
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    game.pending_interrupts.hand[0].age_ticks = DECK_GOLDEN_TICKS + 10;
    let score_before = game.score;
    let coins_before = game.stats.coins;
    assert!(game.open_next_interrupt());
    assert_eq!(game.state, GameState::LevelUp);
    assert_eq!(game.pending_interrupts.golden_opened, 1);
    assert!(
        game.score - score_before >= 60,
        "golden dividend landed in score"
    );
    assert!(game.stats.coins - coins_before >= 25);
}

#[test]
fn tick_reports_golden_and_stale_transitions() {
    let mut deck = DecisionDeck::new();
    deck.push(PendingInterrupt::MerchantVisit);
    deck.hand[0].age_ticks = DECK_GOLDEN_TICKS - 1;
    let events = deck.tick();
    assert_eq!(
        events,
        vec![DeckEvent::GoldenReady {
            kind: PendingInterrupt::MerchantVisit
        }]
    );
    deck.hand[0].age_ticks = DECK_STALE_TICKS - 1;
    let events = deck.tick();
    assert_eq!(
        events,
        vec![DeckEvent::WentStale {
            kind: PendingInterrupt::MerchantVisit
        }]
    );
}

#[test]
fn hud_shows_the_hand_with_tiers_and_dividend() {
    let mut deck = DecisionDeck::new();
    assert_eq!(deck.hud_label(), None);
    deck.push(PendingInterrupt::LevelUpChoice);
    deck.push(PendingInterrupt::MerchantVisit);
    deck.hand[0].age_ticks = DECK_GOLDEN_TICKS;
    let hud = deck.hud_label().expect("hand shown");
    assert!(hud.contains('🃏'), "deck glyph: {hud}");
    assert!(hud.contains('✦'), "golden tier glyph: {hud}");
    assert!(hud.contains("+70"), "selected dividend shown: {hud}");
    assert!(hud.contains("V open"), "open key taught: {hud}");
    assert!(hud.contains("B cycle"), "cycle key taught: {hud}");
}

#[test]
fn safe_prompt_fires_for_a_fullish_hand_then_cools_down() {
    let mut deck = DecisionDeck::new();
    deck.push(PendingInterrupt::MerchantVisit);
    assert!(!deck.take_safe_prompt(), "one card is not a prompt");
    deck.push(PendingInterrupt::MerchantVisit);
    deck.push(PendingInterrupt::LevelUpChoice);
    assert!(deck.take_safe_prompt(), "three cards prompt");
    assert!(!deck.take_safe_prompt(), "cooldown suppresses repeats");
    assert_eq!(deck.prompts, 1);
}

#[test]
fn reset_clears_the_hand_and_stats() {
    let mut game = playing_game();
    game.queue_interrupt(PendingInterrupt::MerchantVisit);
    game.reset();
    assert!(game.pending_interrupts.is_empty());
    assert_eq!(game.pending_interrupts.banked, 0);
    assert_eq!(game.pending_interrupts.hud_label(), None);
}

#[test]
fn deck_survives_save_and_load() {
    let mut game = playing_game();
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    game.queue_interrupt(PendingInterrupt::MerchantVisit);
    game.pending_interrupts.hand[0].age_ticks = DECK_GOLDEN_TICKS;
    let dir = std::env::temp_dir().join(format!("deck-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("\"decision_deck\""),
        "deck persisted in SaveState"
    );
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let deck: DecisionDeck = serde_json::from_value(value["decision_deck"].clone()).unwrap();
    assert_eq!(deck.len(), 2);
    assert_eq!(deck.banked, 2);
    assert_eq!(
        deck.hand[0].tier(),
        DeckTier::Golden,
        "card age survives the save"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rank_reflects_how_the_hand_was_played() {
    let mut deck = DecisionDeck::new();
    assert_eq!(deck.rank(), "Undealt");
    for _ in 0..6 {
        deck.push(PendingInterrupt::LevelUpChoice);
        deck.hand[0].age_ticks = DECK_GOLDEN_TICKS;
        deck.open_selected();
    }
    assert_eq!(deck.golden_opened, 6);
    assert_eq!(deck.rank(), "Master of the Deck");
}
