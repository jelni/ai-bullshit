use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn booby_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::BoobyTrap;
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

#[test]
fn test_booby_reset_seeds_traps_fairly() {
    let game = booby_game(30, 30);

    assert_eq!(game.booby_shuffles, 0);
    assert_eq!(game.booby_blasts, 0);
    assert_eq!(game.booby_disarms, 0);
    assert!(game.booby_armed.is_empty());
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // trap count = clamp(30*30/60, 4, 8) = 8
    assert_eq!(game.booby_tiles.len(), 8);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for trap in &game.booby_tiles {
        assert!(
            !game.obstacles.contains(trap),
            "a trap must never sit on an obstacle: {trap:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(trap),
            "a trap must never sit on the snake: {trap:?}"
        );
        assert_ne!(*trap, game.food, "a trap must never sit on the food");
        assert!(
            trap.x.abs_diff(spawn.x).saturating_add(trap.y.abs_diff(spawn.y)) >= 5,
            "a trap must spawn at least 5 cells from the spawn point: {trap:?}"
        );
    }
}

#[test]
fn test_booby_stepping_on_unarmed_trap_arms_it_without_killing() {
    let mut game = booby_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.booby_tiles.clear();
    game.booby_armed.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The trap at (11,10) is unarmed: crossing it is safe
    game.booby_tiles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "crossing an unarmed trap must be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing an unarmed trap must never kill (lives: {})",
        game.lives
    );
    assert!(
        game.booby_armed.is_empty(),
        "the trap arms on the NEXT tick's manage pass, not instantly"
    );

    // Second tick: manage_booby sees the head standing on the trap and arms it
    game.snake.direction_queue.push_back(Direction::Right);
    game.tick_counter = 1; // tick 2: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 12, y: 10 },
        "the snake must have moved off the trap (head: {:?})",
        game.snake.head()
    );
    assert_eq!(
        game.booby_armed.get(&Point { x: 11, y: 10 }),
        Some(&snake_game::game::Game::BOOBY_DELAY),
        "stepping on a trap must arm it with a full countdown"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "arming a trap under you must not kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_booby_entering_detonating_trap_kills() {
    let mut game = booby_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.booby_tiles.clear();
    game.booby_armed.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The trap at (11,10) is armed with countdown 2: manage_booby decrements it
    // to 1 on this tick, so the cell detonates during this tick's movement
    game.booby_tiles.insert(Point { x: 11, y: 10 });
    game.booby_armed.insert(Point { x: 11, y: 10 }, 2);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a trap on its detonation tick must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a detonating trap"
    );
}

#[test]
fn test_booby_countdown_spends_and_counts_blast() {
    let mut game = booby_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    game.booby_tiles.clear();
    game.booby_armed.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    // An armed trap away from every snake, countdown 1: it spends this tick
    game.booby_tiles.insert(Point { x: 20, y: 20 });
    game.booby_armed.insert(Point { x: 20, y: 20 }, 1);

    game.tick_counter = 0; // tick 1: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.booby_armed.contains_key(&Point { x: 20, y: 20 }),
        "a spent trap must be removed from the armed map"
    );
    assert_eq!(game.booby_blasts, 1, "the detonation must be counted");
    assert!(
        game.booby_tiles.contains(&Point { x: 20, y: 20 }),
        "the trap tile itself stays walkable after the blast"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a blast away from every snake must not kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_booby_shuffle_every_24_ticks_stays_fair() {
    let mut game = booby_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24. The shuffle fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [23_u32, 47, 71, 95, 119] {
        game.state = GameState::Playing;
        // Park the snake deterministically so the pre-update state is exactly
        // the state the shuffle sees (the direction queue is popped first).
        game.snake = Snake::new(Point { x: 20, y: 20 });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        let pre_obstacles: std::collections::HashSet<Point> = game.obstacles.clone();
        let shuffles_before = game.booby_shuffles;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.booby_shuffles > shuffles_before,
            "a trap shuffle must happen on tick {}",
            tick + 1
        );
        for trap in &game.booby_tiles {
            assert!(
                !pre_obstacles.contains(trap),
                "a relocated trap must not sit on an obstacle: {trap:?}"
            );
            assert!(
                !pre_body.contains(trap),
                "a relocated trap must not sit on the snake: {trap:?}"
            );
            assert_ne!(
                *trap, pre_next,
                "a relocated trap must not sit on the cell the snake is about to enter"
            );
            assert_ne!(*trap, pre_food, "a relocated trap must not sit on the food");
            assert!(
                trap.x.abs_diff(pre_head.x).saturating_add(trap.y.abs_diff(pre_head.y)) >= 4,
                "a relocated trap must keep its distance from snake heads: {trap:?}"
            );
        }
    }
    assert_eq!(game.booby_shuffles, 5);
    assert_eq!(game.booby_tiles.len(), 8, "clamp(40*40/60, 4, 8) = 8");
}

#[test]
fn test_booby_eating_food_disarms_nearest_armed_trap() {
    let mut game = booby_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.booby_tiles.clear();
    game.booby_armed.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.booby_tiles.insert(Point { x: 20, y: 20 });
    game.booby_tiles.insert(Point { x: 25, y: 25 });
    game.booby_armed.insert(Point { x: 20, y: 20 }, 5);
    game.booby_armed.insert(Point { x: 25, y: 25 }, 5);
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.booby_disarms, 1, "eating food must disarm one trap");
    assert!(
        !game.booby_armed.contains_key(&Point { x: 20, y: 20 }),
        "the trap nearest the eaten cell must be disarmed"
    );
    assert!(
        game.booby_armed.contains_key(&Point { x: 25, y: 25 }),
        "the farther trap must stay armed"
    );
}

#[test]
fn test_booby_scraps_traps_under_fresh_obstacles() {
    let mut game = booby_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.booby_tiles.clear();
    game.booby_armed.clear();
    game.booby_tiles.insert(Point { x: 14, y: 14 });
    game.booby_armed.insert(Point { x: 14, y: 14 }, 6);
    // Something else (e.g. a meteor) drops an obstacle on the trap
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no shuffle
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.booby_tiles.contains(&Point { x: 14, y: 14 }),
        "a trap under a fresh obstacle must be scrapped on the next tick"
    );
    assert!(
        !game.booby_armed.contains_key(&Point { x: 14, y: 14 }),
        "a scrapped trap must also be disarmed"
    );
}

#[test]
fn test_booby_is_safe_final_p_rejects_imminent_blast() {
    let mut game = booby_game(30, 30);
    game.obstacles.clear();
    game.booby_tiles.clear();
    game.booby_armed.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.food = Point { x: 25, y: 25 };
    game.booby_tiles.insert(Point { x: 20, y: 20 });
    game.booby_tiles.insert(Point { x: 21, y: 21 });
    game.booby_armed.insert(Point { x: 20, y: 20 }, 3);

    assert!(
        game.is_safe_final_p(Point { x: 20, y: 20 }, 1, 1),
        "a trap with countdown 3 is still safe one step out (3 > 1 + 1)"
    );
    assert!(
        !game.is_safe_final_p(Point { x: 20, y: 20 }, 2, 1),
        "a trap with countdown 3 is lethal within 2 steps (3 <= 2 + 1)"
    );
    assert!(
        !game.is_safe_final_p(Point { x: 20, y: 20 }, 10, 1),
        "a trap with countdown 3 is lethal within 10 steps"
    );
    assert!(
        game.is_safe_final_p(Point { x: 21, y: 21 }, 10, 1),
        "an unarmed trap tile is always safe to plan onto"
    );
}

#[test]
fn test_booby_path_is_safe_rejects_armed_trap_and_reentry() {
    let mut game = booby_game(30, 30);
    game.obstacles.clear();
    game.booby_tiles.clear();
    game.booby_armed.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.booby_tiles.insert(Point { x: 8, y: 5 });

    // A path straight through the unarmed trap is fine
    let path = vec![
        Point { x: 6, y: 5 },
        Point { x: 7, y: 5 },
        Point { x: 8, y: 5 },
    ];
    assert!(
        game.path_is_safe(Point { x: 5, y: 5 }, &path, &[Point { x: 8, y: 5 }], 1),
        "the bot may plan across an unarmed trap"
    );

    // Once the trap is armed with a short countdown, the same path is rejected
    game.booby_armed.insert(Point { x: 8, y: 5 }, 2);
    assert!(
        !game.path_is_safe(Point { x: 5, y: 5 }, &path, &[Point { x: 8, y: 5 }], 1),
        "a path into an armed trap within the horizon must be rejected"
    );
    game.booby_armed.clear();

    // A path that re-enters a trap it already crossed could be caught by its
    // own blast, so it must be rejected even while the trap is unarmed
    let loop_path = vec![
        Point { x: 6, y: 5 },
        Point { x: 7, y: 5 },
        Point { x: 8, y: 5 },
        Point { x: 8, y: 6 },
        Point { x: 8, y: 5 },
    ];
    assert!(
        !game.path_is_safe(Point { x: 5, y: 5 }, &loop_path, &[Point { x: 8, y: 5 }], 1),
        "a path that re-enters a trap tile must be rejected"
    );
}

#[test]
fn test_booby_bot_survives_the_traps() {
    let mut game = booby_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Booby Traps (lives: {}, blasts: {}, shuffles: {}, score: {})",
        game.lives,
        game.booby_blasts,
        game.booby_shuffles,
        game.score
    );
}

#[test]
fn test_booby_persists_through_history_rewind() {
    let mut game = booby_game(30, 30);
    game.booby_shuffles = 7;
    game.booby_blasts = 2;
    game.booby_disarms = 3;
    game.booby_tiles.insert(Point { x: 12, y: 12 });
    game.booby_armed.insert(Point { x: 12, y: 12 }, 4);
    game.save_history_state();
    game.booby_shuffles = 0;
    game.booby_blasts = 0;
    game.booby_disarms = 0;
    game.booby_tiles.clear();
    game.booby_armed.clear();

    game.rewind_time();

    assert_eq!(
        game.booby_shuffles, 7,
        "booby_shuffles must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.booby_blasts, 2);
    assert_eq!(game.booby_disarms, 3);
    assert!(
        game.booby_tiles.contains(&Point { x: 12, y: 12 }),
        "booby_tiles must survive a time-rewind through HistoryState"
    );
    assert_eq!(
        game.booby_armed.get(&Point { x: 12, y: 12 }),
        Some(&4),
        "booby_armed must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_booby_persists_in_save_file() {
    let mut game = booby_game(30, 30);
    game.booby_shuffles = 9;
    game.booby_blasts = 4;
    game.booby_disarms = 2;
    let path = std::env::temp_dir().join(format!(
        "booby_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"booby_shuffles\":9")
            && json.contains("\"booby_blasts\":4")
            && json.contains("\"booby_disarms\":2")
            && json.contains("\"booby_tiles\"")
            && json.contains("\"booby_armed\""),
        "SaveState JSON must contain the booby fields, got: {}",
        &json[..json.len().min(200)]
    );
}
