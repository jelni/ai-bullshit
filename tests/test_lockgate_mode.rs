use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn lockgate_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Lockgate;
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
fn test_lockgate_reset_seeds_gates_and_plates_fairly() {
    let game = lockgate_game(30, 30);

    assert_eq!(game.lock_reshuffles, 0);
    assert_eq!(game.lock_toggles, 0);
    assert_eq!(game.lock_unlocks, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // gate count = clamp(30*30/60, 4, 8) = 8
    assert_eq!(game.lockgates.len(), 8);
    assert_eq!(game.lockplates.len(), 8, "every gate gets its own plate");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for (gate, _open) in &game.lockgates {
        assert!(
            !game.obstacles.contains(gate),
            "a gate must never sit on an obstacle: {gate:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(gate),
            "a gate must never sit on the snake: {gate:?}"
        );
        assert_ne!(*gate, game.food, "a gate must never sit on the food");
        assert!(
            gate.x.abs_diff(spawn.x).saturating_add(gate.y.abs_diff(spawn.y)) >= 5,
            "a gate must spawn at least 5 cells from the spawn point: {gate:?}"
        );
        assert!(
            !game.lockplates.contains_key(gate),
            "a gate cell must never double as a plate: {gate:?}"
        );
    }
    for (plate, gate) in &game.lockplates {
        assert!(
            game.lockgates.contains_key(gate),
            "every plate must point at a live gate: {plate:?} -> {gate:?}"
        );
        assert_ne!(*plate, game.food, "a plate must never sit on the food");
        assert!(
            !game.snake.body_map.contains_key(plate),
            "a plate must never sit on the snake: {plate:?}"
        );
    }
}

#[test]
fn test_lockgate_entering_open_gate_is_allowed() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockgates.clear();
    game.lockplates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The gate at (11,10) is open, and the snake moves right: entry allowed
    game.lockgates.insert(Point { x: 11, y: 10 }, true);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reshuffle, no lockdown
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "entering an open gate must be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing an open gate must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_lockgate_entering_closed_gate_kills() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockgates.clear();
    game.lockplates.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The gate at (11,10) is closed, and the snake moves right: wall hit
    game.lockgates.insert(Point { x: 11, y: 10 }, false);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reshuffle, no lockdown
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a closed gate must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a closed gate"
    );
}

#[test]
fn test_lockgate_reshuffle_every_24_ticks_stays_fair() {
    let mut game = lockgate_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24. The reshuffle fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [23_u32, 47, 71, 95, 119] {
        game.state = GameState::Playing;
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
        let reshuffles_before = game.lock_reshuffles;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.lock_reshuffles > reshuffles_before,
            "a gate reshuffle must happen on tick {}",
            tick + 1
        );
        for gate in game.lockgates.keys() {
            assert!(
                !pre_obstacles.contains(gate),
                "a relocated gate must not sit on an obstacle: {gate:?}"
            );
            assert!(
                !pre_body.contains(gate),
                "a relocated gate must not sit on the snake: {gate:?}"
            );
            assert_ne!(
                *gate, pre_next,
                "a relocated gate must not sit on the cell the snake is about to enter"
            );
            assert_ne!(*gate, pre_food, "a relocated gate must not sit on the food");
            assert!(
                gate.x.abs_diff(pre_head.x).saturating_add(gate.y.abs_diff(pre_head.y)) >= 4,
                "a relocated gate must keep its distance from snake heads: {gate:?}"
            );
        }
        for (plate, gate) in &game.lockplates {
            assert!(
                game.lockgates.contains_key(gate),
                "a relocated plate must point at a live gate: {plate:?} -> {gate:?}"
            );
            assert_ne!(*plate, pre_next, "a relocated plate must not sit on the next cell");
            assert!(!pre_body.contains(plate), "a relocated plate must not sit on the snake");
        }
    }
    assert_eq!(game.lock_reshuffles, 5);
    assert_eq!(game.lockgates.len(), 8, "clamp(40*40/60, 4, 8) = 8");
}

#[test]
fn test_lockgate_plate_press_toggles_gate() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockgates.clear();
    game.lockplates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.lockgates.insert(Point { x: 20, y: 20 }, true);
    game.lockplates.insert(Point { x: 10, y: 10 }, Point { x: 20, y: 20 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reshuffle, no lockdown
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.lock_toggles, 1, "stepping on a plate must toggle its gate");
    assert_eq!(
        game.lockgates.get(&Point { x: 20, y: 20 }),
        Some(&false),
        "the open gate must be toggled closed"
    );
}

#[test]
fn test_lockgate_toggle_never_closes_on_next_head() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockgates.clear();
    game.lockplates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The gate sits exactly on the cell the snake is about to enter
    game.lockgates.insert(Point { x: 11, y: 10 }, true);
    game.lockplates.insert(Point { x: 10, y: 10 }, Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lockgates.get(&Point { x: 11, y: 10 }),
        Some(&true),
        "a gate must never close on the cell a snake is about to enter"
    );
    assert_eq!(game.lock_toggles, 0, "a refused toggle is not counted");
}

#[test]
fn test_lockgate_lockdown_at_tick_200_seals_fairly() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    game.lockgates.clear();
    game.lockplates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.lockgates.insert(Point { x: 20, y: 20 }, true);
    game.lockgates.insert(Point { x: 21, y: 20 }, true);
    // This gate sits on the cell the snake is about to enter: it must stay open
    game.lockgates.insert(Point { x: 11, y: 10 }, true);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 199; // the next update runs tick 200: lockdown
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(
        game.lockgates.get(&Point { x: 20, y: 20 }),
        Some(&false),
        "lockdown must seal open gates"
    );
    assert_eq!(
        game.lockgates.get(&Point { x: 21, y: 20 }),
        Some(&false),
        "lockdown must seal open gates"
    );
    assert_eq!(
        game.lockgates.get(&Point { x: 11, y: 10 }),
        Some(&true),
        "lockdown must never seal the cell a snake is about to enter"
    );
}

#[test]
fn test_lockgate_eating_food_unlocks_all_gates() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockgates.clear();
    game.lockplates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.lockgates.insert(Point { x: 20, y: 20 }, false);
    game.lockgates.insert(Point { x: 21, y: 20 }, false);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reshuffle, no lockdown
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.lockgates.get(&Point { x: 20, y: 20 }),
        Some(&true),
        "eating food must unlock closed gates"
    );
    assert_eq!(game.lockgates.get(&Point { x: 21, y: 20 }), Some(&true));
    assert_eq!(game.lock_unlocks, 2, "every opened gate is counted");
}

#[test]
fn test_lockgate_scraps_gates_and_plates_under_fresh_obstacles() {
    let mut game = lockgate_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.lockgates.clear();
    game.lockplates.clear();
    game.lockgates.insert(Point { x: 14, y: 14 }, true);
    game.lockplates.insert(Point { x: 15, y: 14 }, Point { x: 14, y: 14 });
    game.lockplates.insert(Point { x: 16, y: 14 }, Point { x: 14, y: 14 });
    // Something else (e.g. a meteor) drops an obstacle on the gate and on one plate
    game.obstacles.insert(Point { x: 14, y: 14 });
    game.obstacles.insert(Point { x: 15, y: 14 });

    game.tick_counter = 0; // tick 1: no reshuffle
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.lockgates.contains_key(&Point { x: 14, y: 14 }),
        "a gate under a fresh obstacle must be scrapped on the next tick"
    );
    assert!(
        !game.lockplates.contains_key(&Point { x: 15, y: 14 }),
        "a plate under a fresh obstacle must be scrapped on the next tick"
    );
    assert!(
        !game.lockplates.contains_key(&Point { x: 16, y: 14 }),
        "a plate whose gate was scrapped must be scrapped too"
    );
}

#[test]
fn test_lockgate_bot_survives_the_lockworks() {
    let mut game = lockgate_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing
            && let Some(open) = game.lockgates.get(&game.snake.head())
        {
            assert!(
                *open,
                "the autopilot must never stand on a closed gate (head: {:?})",
                game.snake.head()
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Lockgate (lives: {}, reshuffles: {}, score: {})",
        game.lives,
        game.lock_reshuffles,
        game.score
    );
}

#[test]
fn test_lockgate_persists_through_history_rewind() {
    let mut game = lockgate_game(30, 30);
    game.lock_reshuffles = 7;
    game.lock_toggles = 3;
    game.lock_unlocks = 2;
    game.lockgates.insert(Point { x: 12, y: 12 }, false);
    game.lockplates.insert(Point { x: 5, y: 5 }, Point { x: 12, y: 12 });
    game.save_history_state();
    game.lock_reshuffles = 0;
    game.lock_toggles = 0;
    game.lock_unlocks = 0;
    game.lockgates.clear();
    game.lockplates.clear();

    game.rewind_time();

    assert_eq!(
        game.lock_reshuffles, 7,
        "lock_reshuffles must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.lock_toggles, 3);
    assert_eq!(game.lock_unlocks, 2);
    assert_eq!(
        game.lockgates.get(&Point { x: 12, y: 12 }),
        Some(&false),
        "lockgates must survive a time-rewind through HistoryState"
    );
    assert_eq!(
        game.lockplates.get(&Point { x: 5, y: 5 }),
        Some(&Point { x: 12, y: 12 }),
        "lockplates must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_lockgate_persists_in_save_file() {
    let mut game = lockgate_game(30, 30);
    game.lock_reshuffles = 9;
    game.lock_toggles = 4;
    game.lock_unlocks = 6;
    let path = std::env::temp_dir().join(format!(
        "lockgate_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"lock_reshuffles\":9")
            && json.contains("\"lock_toggles\":4")
            && json.contains("\"lock_unlocks\":6")
            && json.contains("\"lockgates\"")
            && json.contains("\"lockplates\""),
        "SaveState JSON must contain the lockgate fields, got: {}",
        &json[..json.len().min(200)]
    );
}
