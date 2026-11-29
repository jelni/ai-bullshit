use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn resonance_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Resonance;
    game.reset();
    game.xp_to_next_level = u32::MAX; // keep the game in Playing state while the bot eats
    game
}

fn keep_playing(game: &mut Game) {
    if game.state != GameState::Playing {
        if game.lives == 0 {
            return;
        }
        game.state = GameState::Playing;
    }
}

// Block the ambient portal/mine spawners so single-tick tests are
// deterministic: an existing portal pair stops manage_portals from spawning,
// and a full mine rack (len >= 5) stops manage_mines from dropping new mines.
fn pin_ambient_spawners(game: &mut Game) {
    game.portals = Some((Point { x: 27, y: 27 }, Point { x: 28, y: 28 }));
    game.mines.insert(Point { x: 23, y: 1 });
    game.mines.insert(Point { x: 24, y: 1 });
    game.mines.insert(Point { x: 25, y: 1 });
    game.mines.insert(Point { x: 26, y: 1 });
    game.mines.insert(Point { x: 27, y: 1 });
}

// Park the snake at a fixed cell heading right, with the food far away
fn park_snake(game: &mut Game, at: Point) {
    game.snake = Snake::new(at);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: game.width - 3,
        y: game.height - 3,
    };
    game.auto_pilot = false;
}

#[test]
fn test_resonance_reset_seeds_one_fair_pulse_and_pins_weather() {
    let mut game = resonance_game(30, 30);
    game.resonance_pulses.push((Point { x: 2, y: 2 }, 1));
    game.resonance_strikes = 5;
    game.resonance_dampens = 3;
    game.weather = Weather::Rain;
    game.reset();

    assert_eq!(game.resonance_strikes, 0);
    assert_eq!(game.resonance_dampens, 0);
    assert!(game.resonance_blast.is_empty());
    assert_eq!(
        game.resonance_pulses.len(),
        1,
        "reset must seed exactly one pulse"
    );
    let (center, ticks) = game.resonance_pulses[0];
    assert_eq!(ticks, Game::RESONANCE_TELEGRAPH_TICKS);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    let head = game.snake.head();
    assert!(
        !game.obstacles.contains(&center),
        "a pulse center must never sit on an obstacle: {center:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&center),
        "a pulse center must never sit on the snake: {center:?}"
    );
    assert_ne!(center, game.food, "a pulse center must never sit on the food");
    assert!(
        center
            .x
            .abs_diff(spawn.x)
            .saturating_add(center.y.abs_diff(spawn.y))
            >= 5,
        "a pulse center must spawn at least 5 cells from the spawn point: {center:?}"
    );
    // Fairness: no snake head can start on the ring (Chebyshev == RADIUS)
    assert!(
        center.x.abs_diff(head.x).max(center.y.abs_diff(head.y)) > Game::RESONANCE_RADIUS,
        "the ring must not cover the snake head at telegraph time (center: {center:?}, head: {head:?})"
    );

    // The mode pins the weather to clear so the rings are always visible
    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.weather, Weather::Clear);
}

#[test]
fn test_resonance_schedules_a_fair_pulse_on_period_ticks() {
    let mut game = resonance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.resonance_pulses.clear();

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24: the first RESONANCE_PERIOD tick
    game.tick_counter = 23;
    game.state = GameState::Playing;
    let pre_head = game.snake.head();
    let pre_next = Game::calculate_next_head_dir(pre_head, game.snake.direction);
    game.update();

    assert_eq!(game.tick_counter, 24);
    assert_eq!(
        game.resonance_pulses.len(),
        1,
        "a pulse must be scheduled on tick 24"
    );
    let (center, ticks) = game.resonance_pulses[0];
    assert_eq!(ticks, Game::RESONANCE_TELEGRAPH_TICKS);
    assert_eq!(game.resonance_strikes, 0, "no pulse has detonated yet");
    // Fairness: the ring never covers the head or the cell it is about to enter
    for h in [pre_head, pre_next] {
        assert!(
            center.x.abs_diff(h.x).max(center.y.abs_diff(h.y)) > Game::RESONANCE_RADIUS,
            "the ring must not cover {h:?} (center: {center:?})"
        );
    }
    assert!(
        !game.obstacles.contains(&center) && center != game.food,
        "the pulse center must be fair: {center:?}"
    );
}

#[test]
fn test_resonance_no_pulse_off_period_and_cap_holds() {
    let mut game = resonance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.resonance_pulses.clear();

    // Ticks 1..=23 (tick 24 excluded): no new pulse may spawn
    for tick in 0..23_u32 {
        game.tick_counter = tick;
        game.state = GameState::Playing;
        game.update();
        assert!(
            game.resonance_pulses.is_empty(),
            "no pulse may be scheduled before tick 24 (tick {})",
            tick + 1
        );
        assert_eq!(game.resonance_strikes, 0);
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    // At the cap, even a period tick must not add another pulse
    game.resonance_pulses = vec![
        (Point { x: 5, y: 5 }, 100),
        (Point { x: 24, y: 5 }, 100),
        (Point { x: 5, y: 24 }, 100),
    ];
    game.tick_counter = 23; // tick 24
    game.state = GameState::Playing;
    game.update();
    assert_eq!(
        game.resonance_pulses.len(),
        Game::RESONANCE_MAX_PULSES,
        "the pulse count must stay capped at RESONANCE_MAX_PULSES on period ticks"
    );
}

#[test]
fn test_resonance_pulse_telegraphs_then_detonates() {
    let mut game = resonance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 });
    game.resonance_pulses.clear();
    // Arm a pulse one tick away from detonation, far from the snake
    game.resonance_pulses.push((Point { x: 5, y: 25 }, 1));

    game.tick_counter = 0; // tick 1: timer 1 -> 0, still telegraphing this tick
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.resonance_strikes, 0, "no detonation while the timer is above zero");
    assert!(game.resonance_blast.is_empty());
    assert_eq!(game.resonance_pulses.len(), 1);
    assert!(
        game.resonance_danger_cell(Point { x: 10, y: 25 }),
        "a telegraphed ring cell must count as danger"
    );
    assert!(
        !game.resonance_blast_cell(Point { x: 10, y: 25 }),
        "a merely telegraphed ring cell must not be blasting"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "telegraph alone must not kill (lives: {})",
        game.lives
    );

    game.tick_counter = 1; // tick 2: timer hits zero, the ring detonates
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.resonance_strikes, 1, "the pulse must detonate exactly once");
    assert!(
        game.resonance_pulses.is_empty(),
        "a detonated pulse must be removed"
    );
    assert!(
        game.resonance_blast_cell(Point { x: 10, y: 25 }),
        "a ring cell must be blasting on detonation tick"
    );
    assert!(
        game.resonance_blast_cell(Point { x: 5, y: 20 }),
        "the whole ring must blast (Chebyshev == RADIUS)"
    );
    assert!(
        !game.resonance_blast_cell(Point { x: 5, y: 25 }),
        "the center itself is not on the ring"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the blast must not kill a snake off the ring (lives: {})",
        game.lives
    );

    game.tick_counter = 2; // tick 3: the blast is over
    game.state = GameState::Playing;
    game.update();
    assert!(
        game.resonance_blast.is_empty(),
        "the blast must last exactly one tick"
    );
    assert_eq!(game.resonance_strikes, 1, "the pulse detonated exactly once");
}

#[test]
fn test_resonance_blast_kills_a_snake_on_the_ring() {
    let mut game = resonance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(13);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.lives = 1;
    game.resonance_pulses.clear();
    // The snake heads right into (11,10): arm a pulse already at zero so its
    // ring (which covers (11,10)) detonates during this tick's movement.
    game.resonance_pulses.push((Point { x: 16, y: 10 }, 0));
    let lives_before = game.lives;

    game.tick_counter = 1; // tick 2: not a schedule or reset tick
    game.state = GameState::Playing;
    game.update();

    assert!(
        game.resonance_blast_cell(Point { x: 11, y: 10 }),
        "the cell the snake drove into must be blasting"
    );
    assert!(
        game.lives < lives_before || game.state != GameState::Playing,
        "a snake ending its tick on a blasting ring must die (lives: {} -> {}, head: {:?})",
        lives_before,
        game.lives,
        game.snake.head()
    );
    assert_eq!(game.resonance_strikes, 1);
}

#[test]
fn test_resonance_tick_200_discharges_all_pulses() {
    let mut game = resonance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 });
    game.resonance_pulses = vec![(Point { x: 5, y: 5 }, 3), (Point { x: 25, y: 25 }, 4)];
    game.resonance_strikes = 2;

    game.tick_counter = 199; // tick 200: RESONANCE_RESET_TICK of the 250-tick cycle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.resonance_pulses.is_empty(),
        "all pulses must discharge at tick 200 of every 250-tick cycle"
    );
    assert!(game.resonance_blast.is_empty());
    assert_eq!(game.resonance_strikes, 2, "the discharge itself is not a strike");
}

#[test]
fn test_resonance_eating_food_dampens_the_most_imminent_pulse() {
    let mut game = resonance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;
    game.resonance_pulses.clear();
    game.resonance_pulses.push((Point { x: 8, y: 8 }, 5));
    game.resonance_pulses.push((Point { x: 20, y: 20 }, 3));

    game.tick_counter = 0; // tick 1: no scheduled spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.resonance_dampens, 1, "eating food must dampen one pulse");
    assert_eq!(
        game.resonance_pulses.len(),
        1,
        "the dampened pulse must fizzle without detonating"
    );
    assert_eq!(
        game.resonance_pulses[0].0,
        Point { x: 8, y: 8 },
        "the most imminent pulse (fewest ticks left) must be the one dampened"
    );
    assert_eq!(game.resonance_strikes, 0, "a dampened pulse never detonates");
}

#[test]
fn test_resonance_autopilot_rejects_ring_cells() {
    let mut game = resonance_game(30, 30);
    game.obstacles.clear();
    game.snake = Snake::new(Point { x: 15, y: 15 });
    game.resonance_pulses.clear();
    game.resonance_pulses.push((Point { x: 10, y: 10 }, 3));

    assert!(
        !game.is_safe_final_p(Point { x: 15, y: 10 }, 1, 1),
        "a telegraphed ring cell must be rejected by is_safe_final_p"
    );
    assert!(
        !game.is_safe_final_p(Point { x: 5, y: 10 }, 1, 1),
        "a telegraphed ring cell must be rejected by is_safe_final_p"
    );
    assert!(
        game.is_safe_final_p(Point { x: 12, y: 12 }, 1, 1),
        "a cell off the ring must stay safe"
    );

    game.resonance_blast.insert(Point { x: 12, y: 12 });
    assert!(
        !game.is_safe_final_p(Point { x: 12, y: 12 }, 1, 1),
        "a blasting cell must be rejected by is_safe_final_p"
    );
    assert!(game.resonance_danger_cell(Point { x: 12, y: 12 }));
    assert!(!game.resonance_ring_cell(Point { x: 12, y: 12 }));
}

#[test]
fn test_resonance_bot_survives_the_shockwaves() {
    let mut game = resonance_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Resonance mode (lives: {}, strikes: {}, score: {})",
        game.lives,
        game.resonance_strikes,
        game.score
    );
    assert!(
        game.resonance_strikes > 0,
        "shockwaves should have detonated during a 250-tick run"
    );
}

#[test]
fn test_resonance_persists_through_history_rewind() {
    let mut game = resonance_game(30, 30);
    game.resonance_pulses = vec![(Point { x: 8, y: 12 }, 4)];
    game.resonance_blast.insert(Point { x: 13, y: 12 });
    game.resonance_strikes = 7;
    game.resonance_dampens = 2;
    game.save_history_state();
    game.resonance_pulses.clear();
    game.resonance_blast.clear();
    game.resonance_strikes = 0;
    game.resonance_dampens = 0;

    game.rewind_time();

    assert_eq!(
        game.resonance_pulses,
        vec![(Point { x: 8, y: 12 }, 4)],
        "resonance_pulses must survive a time-rewind through HistoryState"
    );
    assert!(game.resonance_blast.contains(&Point { x: 13, y: 12 }));
    assert_eq!(game.resonance_strikes, 7);
    assert_eq!(game.resonance_dampens, 2);
}

#[test]
fn test_resonance_persists_in_save_file() {
    let mut game = resonance_game(30, 30);
    game.resonance_pulses = vec![(Point { x: 8, y: 12 }, 4)];
    game.resonance_strikes = 9;
    game.resonance_dampens = 1;
    let path = std::env::temp_dir().join(format!(
        "resonance_save_test_{}.json",
        std::process::id()
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"resonance_pulses\"")
            && json.contains("\"resonance_blast\"")
            && json.contains("\"resonance_strikes\":9")
            && json.contains("\"resonance_dampens\":1"),
        "SaveState JSON must contain the resonance fields, got: {}",
        &json[..json.len().min(200)]
    );
}
