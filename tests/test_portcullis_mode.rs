use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn portcullis_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Portcullis;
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

fn phase_open(game: &Game) -> bool {
    game.portcullis_oil > 0
        || game.tick_counter % Game::PORTCULLIS_PERIOD < Game::PORTCULLIS_CLOSE_TICK
}

#[test]
fn test_portcullis_reset_seeds_gates_fairly() {
    let game = portcullis_game(30, 30);

    assert_eq!(game.portcullis_slams, 0);
    assert_eq!(game.portcullis_shuffles, 0);
    assert_eq!(game.portcullis_oils, 0);
    assert_eq!(game.portcullis_oil, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // gate count = clamp(30*30/60, 4, 8) = 8
    assert_eq!(game.portcullis_gates.len(), 8);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for gate in &game.portcullis_gates {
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
    }
}

#[test]
fn test_portcullis_open_gate_is_walkable() {
    let mut game = portcullis_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.portcullis_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The gate at (11,10) is open on tick 1 (phase 1 < PORTCULLIS_CLOSE_TICK)
    game.portcullis_gates.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: gates open, no scheduled shuffle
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
fn test_portcullis_closed_gate_kills_on_entry() {
    let mut game = portcullis_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.portcullis_gates.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The gate at (11,10) is slammed shut on tick 18 (phase 18 >= CLOSE_TICK)
    game.portcullis_gates.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 17; // the next update runs tick 18: the slam
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a closed gate must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a slammed gate"
    );
}

#[test]
fn test_portcullis_slam_crushes_snake_standing_on_gate() {
    let mut game = portcullis_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.portcullis_gates.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    // The snake is standing ON a gate when it slams shut on tick 18
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.portcullis_gates.insert(Point { x: 10, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 17; // the next update runs tick 18: the slam
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "a snake still standing on a gate when it slams must be crushed (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_portcullis_slam_fires_on_schedule_and_is_telegraphed() {
    let mut game = portcullis_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;

    // Tick 12 (warning window): no slam yet
    game.state = GameState::Playing;
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.tick_counter = 11;
    game.update();
    assert_eq!(game.tick_counter, 12);
    assert_eq!(game.portcullis_slams, 0, "no slam during the warning window");
    assert!(
        game.tick_counter % Game::PORTCULLIS_PERIOD >= Game::PORTCULLIS_WARN_TICK
            && game.tick_counter % Game::PORTCULLIS_PERIOD < Game::PORTCULLIS_CLOSE_TICK,
        "tick 12 must be inside the telegraphed warning window"
    );

    // Tick 18: the slam fires exactly once
    game.state = GameState::Playing;
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.tick_counter = 17;
    game.update();
    assert_eq!(game.tick_counter, 18);
    assert_eq!(game.portcullis_slams, 1, "the slam must fire on tick 18");
    assert!(
        game.tick_counter % Game::PORTCULLIS_PERIOD >= Game::PORTCULLIS_CLOSE_TICK,
        "tick 18 must be inside the closed phase"
    );

    // Tick 24 (next cycle start): shuffle, gates open again, no extra slam
    game.state = GameState::Playing;
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.tick_counter = 23;
    let shuffles_before = game.portcullis_shuffles;
    game.update();
    assert_eq!(game.tick_counter, 24);
    assert_eq!(game.portcullis_slams, 1, "no slam at the cycle start");
    assert!(
        game.portcullis_shuffles > shuffles_before,
        "the gates must shuffle at the start of the cycle"
    );
    assert!(phase_open(&game), "gates are open at the start of a cycle");
}

#[test]
fn test_portcullis_shuffle_every_24_ticks_stays_fair() {
    let mut game = portcullis_game(40, 40);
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
        let shuffles_before = game.portcullis_shuffles;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.portcullis_shuffles > shuffles_before,
            "a gate shuffle must happen on tick {}",
            tick + 1
        );
        for gate in &game.portcullis_gates {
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
    }
    assert_eq!(game.portcullis_shuffles, 5);
    assert_eq!(game.portcullis_gates.len(), 8, "clamp(40*40/60, 4, 8) = 8");
}

#[test]
fn test_portcullis_eating_food_oils_the_gates() {
    let mut game = portcullis_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.portcullis_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.portcullis_oils, 1, "eating food must oil the gates once");
    assert_eq!(
        game.portcullis_oil,
        Game::PORTCULLIS_OIL_TICKS,
        "the oil must last PORTCULLIS_OIL_TICKS ticks"
    );

    // The oil suppresses the tick-18 slam: jump straight to tick 18 and the
    // gates must still be open and no slam may have fired.
    game.state = GameState::Playing;
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.tick_counter = 17;
    game.update();
    assert_eq!(game.tick_counter, 18);
    assert_eq!(
        game.portcullis_slams, 0,
        "oiled gates must never slam shut (oil left: {})",
        game.portcullis_oil
    );
    assert!(phase_open(&game), "oiled gates stay open through the slam tick");
}

#[test]
fn test_portcullis_scraps_gates_under_fresh_obstacles() {
    let mut game = portcullis_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.portcullis_gates.clear();
    game.portcullis_gates.insert(Point { x: 14, y: 14 });
    // Something else (e.g. a meteor) drops an obstacle on the gate
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no shuffle
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.portcullis_gates.contains(&Point { x: 14, y: 14 }),
        "a gate under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_portcullis_respawned_food_never_lands_on_a_gate() {
    let mut game = portcullis_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.portcullis_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.portcullis_gates.insert(Point { x: 20, y: 20 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1);
    assert!(
        !game.portcullis_gates.contains(&game.food),
        "the respawned food must never land on a gate (food: {:?})",
        game.food
    );
}

#[test]
fn test_portcullis_bot_survives_the_gatehouse() {
    let mut game = portcullis_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing
            && game.portcullis_gates.contains(&game.snake.head())
        {
            assert!(
                phase_open(&game),
                "the autopilot may only ever stand on an open gate (head: {:?}, tick: {})",
                game.snake.head(),
                game.tick_counter
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Portcullis (lives: {}, slams: {}, shuffles: {}, score: {})",
        game.lives,
        game.portcullis_slams,
        game.portcullis_shuffles,
        game.score
    );
}

#[test]
fn test_portcullis_persists_through_history_rewind() {
    let mut game = portcullis_game(30, 30);
    game.portcullis_slams = 2;
    game.portcullis_shuffles = 7;
    game.portcullis_oils = 3;
    game.portcullis_oil = 9;
    game.portcullis_gates.insert(Point { x: 12, y: 12 });
    game.save_history_state();
    game.portcullis_slams = 0;
    game.portcullis_shuffles = 0;
    game.portcullis_oils = 0;
    game.portcullis_oil = 0;
    game.portcullis_gates.clear();

    game.rewind_time();

    assert_eq!(
        game.portcullis_slams, 2,
        "portcullis_slams must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.portcullis_shuffles, 7);
    assert_eq!(game.portcullis_oils, 3);
    assert_eq!(game.portcullis_oil, 9);
    assert!(
        game.portcullis_gates.contains(&Point { x: 12, y: 12 }),
        "portcullis_gates must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_portcullis_persists_in_save_file() {
    let mut game = portcullis_game(30, 30);
    game.portcullis_slams = 4;
    game.portcullis_shuffles = 9;
    game.portcullis_oils = 2;
    game.portcullis_oil = 6;
    let path = std::env::temp_dir().join(format!(
        "portcullis_save_test_{}_{}.json",
        std::process::id(),
        11_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"portcullis_slams\":4")
            && json.contains("\"portcullis_shuffles\":9")
            && json.contains("\"portcullis_oils\":2")
            && json.contains("\"portcullis_oil\":6")
            && json.contains("\"portcullis_gates\""),
        "SaveState JSON must contain the portcullis fields, got: {}",
        &json[..json.len().min(200)]
    );
}
