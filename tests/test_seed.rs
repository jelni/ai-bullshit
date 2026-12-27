//! Seeded Runs: a seed is a promise — same seed, same run.

use snake_game::game::{
    Difficulty, Game, GameMode, GameState, RunFingerprint, SeedCode, SeedEntryInput, SeedInput,
    SeedStore, Theme, challenge_seed, parse_seed_input,
};
use snake_game::snake::Point;

fn code(seed: u64) -> SeedCode {
    SeedCode {
        seed,
        mode: GameMode::SinglePlayer,
        difficulty: Difficulty::Normal,
        width: 40,
        height: 20,
    }
}

fn seeded_game(seed: u64) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(seed);
    game.reset();
    game
}

#[test]
fn seed_code_round_trips() {
    for seed in [0, 1, 42, u64::MAX, 0xDEAD_BEEF_CAFE_F00D] {
        let original = code(seed);
        let text = original.encode();
        assert!(text.starts_with("SNAKE-SEED-1."), "{text}");
        assert_eq!(SeedCode::decode(&text), Some(original));
        // Prefix and grouping are optional on the way back in.
        let bare = text.trim_start_matches("SNAKE-SEED-1.").replace('-', "");
        assert_eq!(SeedCode::decode(&bare), Some(original));
    }
}

#[test]
fn seed_code_carries_mode_difficulty_and_board() {
    let original = SeedCode {
        seed: 7,
        mode: GameMode::CrackSealer,
        difficulty: Difficulty::Hard,
        width: 30,
        height: 24,
    };
    assert_eq!(SeedCode::decode(&original.encode()), Some(original));
}

#[test]
fn seed_code_rejects_typos() {
    let text = code(1234).encode();
    // Flip one payload character: the checksum must catch it.
    let mut chars: Vec<char> = text.chars().collect();
    let index = text.len() - 3;
    chars[index] = if chars[index] == '0' { '1' } else { '0' };
    let typo: String = chars.into_iter().collect();
    assert_eq!(SeedCode::decode(&typo), None);
    assert_eq!(SeedCode::decode("SNAKE-SEED-1.!!!"), None);
    assert_eq!(SeedCode::decode(""), None);
}

#[test]
fn parse_seed_input_accepts_code_bare_and_hex() {
    assert_eq!(
        parse_seed_input(&code(99).encode()),
        Some(SeedInput::Code(code(99)))
    );
    assert_eq!(parse_seed_input("12345"), Some(SeedInput::Bare(12345)));
    assert_eq!(parse_seed_input("0xff"), Some(SeedInput::Bare(255)));
    assert_eq!(parse_seed_input("  "), None);
    assert_eq!(parse_seed_input("not a seed"), None);
}

#[test]
fn challenge_seed_is_stable_within_its_period() {
    let day = 86_400;
    let morning = challenge_seed(GameMode::DailyChallenge, day * 20_000 + 100);
    let evening = challenge_seed(GameMode::DailyChallenge, day * 20_000 + day - 100);
    let tomorrow = challenge_seed(GameMode::DailyChallenge, day * 20_001);
    assert_eq!(morning, evening);
    assert_ne!(morning, tomorrow);
    assert_eq!(challenge_seed(GameMode::SinglePlayer, day * 20_000), None);
    assert_eq!(
        challenge_seed(GameMode::HourlyChallenge, 3_600 * 5 + 3_599),
        Some(5)
    );
}

#[test]
fn fingerprint_distinguishes_runs() {
    let mut a = RunFingerprint::new();
    let mut b = RunFingerprint::new();
    for tick in 0..50u16 {
        let head = Point { x: tick % 40, y: 5 };
        a.feed(head, Point { x: 9, y: 9 }, 10, 3, 3);
        b.feed(head, Point { x: 9, y: 9 }, 10, 3, 3);
    }
    assert_eq!(a, b);
    b.feed(Point { x: 1, y: 1 }, Point { x: 9, y: 9 }, 10, 3, 3);
    assert_ne!(a.short(), b.short());
}

#[test]
fn seed_store_tracks_best_and_attempts() {
    let mut store = SeedStore::default();
    let fingerprint = RunFingerprint::new();
    assert!(store.record(&code(5), 100, 4, &fingerprint));
    assert!(!store.record(&code(5), 80, 3, &fingerprint));
    assert!(store.record(&code(5), 150, 6, &fingerprint));
    let record = store.get(&code(5).encode()).expect("recorded");
    assert_eq!(record.best_score, 150);
    assert_eq!(record.best_food, 6);
    assert_eq!(record.attempts, 3);
}

#[test]
fn seeded_reset_deals_the_same_board() {
    let a = seeded_game(42);
    let b = seeded_game(42);
    assert_eq!(a.food, b.food);
    assert_eq!(a.obstacles, b.obstacles);
    assert_eq!(a.run_seed, 42);
    assert!(a.seed_locked);

    let c = seeded_game(43);
    assert!(
        c.food != a.food || c.obstacles != a.obstacles,
        "a different seed should deal a different board"
    );
}

fn autopilot_run(seed: u64, ticks: u32) -> Game {
    let mut game = seeded_game(seed);
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;
    for _ in 0..ticks {
        match game.state {
            GameState::Playing => game.update(),
            GameState::LevelUp => game.state = GameState::Playing,
            _ => break,
        }
        let _ = game.drain_audio_events();
    }
    game
}

#[test]
fn same_seed_same_inputs_same_run() {
    // The bug this engine exists to fix: the "same" seeded run used
    // to diverge within hundreds of ticks (wall-clock timers,
    // entropy reseeds). Fingerprint, score, and food must match.
    let a = autopilot_run(1, 400);
    let b = autopilot_run(1, 400);
    assert_eq!(a.fingerprint, b.fingerprint);
    assert_eq!(a.score, b.score);
    assert_eq!(a.food_eaten_session, b.food_eaten_session);
    assert_eq!(a.snake.head(), b.snake.head());

    let c = autopilot_run(2, 400);
    assert_ne!(a.fingerprint.short(), c.fingerprint.short());
}

#[test]
fn retry_seed_replays_and_new_seed_unlocks() {
    let mut game = seeded_game(77);
    let food = game.food;
    let obstacles = game.obstacles.clone();
    game.retry_seed();
    assert_eq!(game.run_seed, 77);
    assert!(game.seed_locked);
    assert_eq!(game.food, food);
    assert_eq!(game.obstacles, obstacles);

    game.new_seed_run();
    assert!(!game.seed_locked);
}

#[test]
fn seed_entry_starts_typed_code() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.open_seed_entry();
    assert_eq!(game.state, GameState::SeedEntry);
    for ch in code(4242).encode().chars() {
        game.handle_seed_entry_input(SeedEntryInput::Char(ch));
    }
    game.handle_seed_entry_input(SeedEntryInput::Submit);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.run_seed, 4242);
    assert!(game.seed_locked);
    assert_eq!(game.food, seeded_game(4242).food);
}

#[test]
fn seed_entry_rejects_garbage_and_offers_daily() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.open_seed_entry();
    for ch in "SNAKE-SEED-1.XXXX".chars() {
        game.handle_seed_entry_input(SeedEntryInput::Char(ch));
    }
    game.handle_seed_entry_input(SeedEntryInput::Submit);
    assert_eq!(game.state, GameState::SeedEntry);
    assert!(game.seed_entry.error.is_some());

    game.handle_seed_entry_input(SeedEntryInput::Back);
    assert_eq!(game.state, GameState::Menu);

    game.open_seed_entry();
    let daily = game.seed_entry.daily_seed;
    game.handle_seed_entry_input(SeedEntryInput::Daily);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.run_seed, daily);
    assert!(game.seed_locked);
}

#[test]
fn bonus_food_expires_on_ticks_not_wall_clock() {
    let mut game = seeded_game(9);
    game.state = GameState::Playing;
    game.obstacles.clear();
    game.sim_tick = 500;
    game.bonus_food = Some((Point { x: 2, y: 2 }, 500 - 51));
    for _ in 0..5 {
        game.state = GameState::Playing;
        game.update();
        if game.bonus_food.is_none_or(|(p, _)| p != Point { x: 2, y: 2 }) {
            break;
        }
    }
    assert!(
        game.bonus_food.is_none_or(|(p, _)| p != Point { x: 2, y: 2 }),
        "bonus older than its tick TTL must expire"
    );
}

#[test]
fn powerup_duration_runs_on_sim_seconds() {
    let mut game = seeded_game(9);
    game.sim_tick = 1_000;
    assert_eq!(game.sim_now_secs(), 100);
    game.power_up = Some(snake_game::game::PowerUp {
        p_type: snake_game::game::PowerUpType::Invincibility,
        location: Point { x: 0, y: 0 },
        activation_time: Some(100),
    });
    assert!(game.powerup_active(snake_game::game::PowerUpType::Invincibility));
    game.sim_tick = 1_000 + 60; // 6 sim-seconds later: expired
    assert!(!game.powerup_active(snake_game::game::PowerUpType::Invincibility));
}

#[test]
fn menu_offers_seeded_run() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    let entry = snake_game::game::MENU_ITEMS
        .iter()
        .find(|item| item.label == "Seeded Run")
        .expect("menu catalog entry");
    game.activate_menu_action(entry.action);
    assert_eq!(game.state, GameState::SeedEntry);
}
