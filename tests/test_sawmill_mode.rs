use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, SawBlade, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn sawmill_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Sawmill;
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

fn park_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point { x, y });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
}

#[test]
fn test_sawmill_reset_seeds_blades_fairly() {
    let game = sawmill_game(30, 30);

    assert_eq!(game.saw_jams, 0);
    assert_eq!(game.saw_shifts, 0);
    assert_eq!(game.saw_oils, 0);
    assert_eq!(game.saw_pause, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // blade count = clamp(30*30/80, 3, 6) = 6
    assert_eq!(game.saw_blades.len(), 6);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for saw in &game.saw_blades {
        assert!(
            !game.obstacles.contains(&saw.position),
            "a blade must never sit on an obstacle: {saw:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(&saw.position),
            "a blade must never sit on the snake: {saw:?}"
        );
        assert_ne!(saw.position, game.food, "a blade must never sit on the food");
        assert!(
            matches!(
                saw.dir,
                Direction::Up | Direction::Down | Direction::Left | Direction::Right
            ),
            "a blade must ride a valid rail: {saw:?}"
        );
        assert!(
            saw.position
                .x
                .abs_diff(spawn.x)
                .saturating_add(saw.position.y.abs_diff(spawn.y))
                >= 5,
            "a blade must spawn at least 5 cells from the spawn point: {saw:?}"
        );
    }
}

#[test]
fn test_sawmill_entering_a_blade_kills() {
    let mut game = sawmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.saw_blades.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10);
    // The blade at (11,10) jams against the obstacle at (12,10), so it stays
    // put and the snake drives straight into it
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.saw_blades.push(SawBlade {
        position: Point { x: 11, y: 10 },
        dir: Direction::Right,
    });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled re-rail
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a saw blade must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a blade"
    );
}

#[test]
fn test_sawmill_blade_patrols_and_ping_pongs() {
    let mut game = sawmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    game.saw_blades.clear();
    pin_ambient_spawners(&mut game);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    game.saw_blades.push(SawBlade {
        position: Point { x: 5, y: 5 },
        dir: Direction::Right,
    });

    for expected_x in [6_u16, 7, 8] {
        park_snake(&mut game, 20, 20);
        game.tick_counter = 0; // ticks 1..3: no scheduled re-rail
        game.state = GameState::Playing;
        game.update();
        assert_eq!(
            game.saw_blades[0].position,
            Point {
                x: expected_x,
                y: 5
            },
            "the blade must advance one cell per tick along its rail"
        );
        assert_eq!(game.saw_blades[0].dir, Direction::Right);
        assert_eq!(game.saw_jams, 0, "nothing blocks the rail");
        assert_eq!(game.snake.head(), Point { x: 21, y: 20 });
    }

    // Park the blade at the right edge: it must ping-pong back
    game.saw_blades[0] = SawBlade {
        position: Point { x: 28, y: 5 },
        dir: Direction::Right,
    };
    park_snake(&mut game, 20, 20);
    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();
    assert_eq!(
        game.saw_blades[0].position,
        Point { x: 27, y: 5 },
        "a blade at the border must bounce back"
    );
    assert_eq!(
        game.saw_blades[0].dir,
        Direction::Left,
        "the ping-pong must flip the rail direction"
    );
}

#[test]
fn test_sawmill_blade_jams_instead_of_crushing_a_snake() {
    let mut game = sawmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.obstacles.clear();
    game.saw_blades.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10); // the snake will enter (11,10) this tick
    game.saw_blades.push(SawBlade {
        position: Point { x: 11, y: 9 },
        dir: Direction::Down, // its next cell is exactly the snake's next head
    });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled re-rail
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.saw_blades[0].position,
        Point { x: 11, y: 9 },
        "the blade must jam instead of moving onto the snake's next cell"
    );
    assert_eq!(game.saw_jams, 1, "the jam must be counted");
    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "the snake must survive the tick (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a blade can never crush a snake: the jam fizzles instead (lives: {})",
        game.lives
    );
}

#[test]
fn test_sawmill_rerail_every_24_ticks_stays_fair() {
    let mut game = sawmill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24. The re-rail fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [23_u32, 47, 71, 95, 119] {
        game.state = GameState::Playing;
        // Park the snake deterministically so the pre-update state is exactly
        // the state the re-rail sees (the direction queue is popped first).
        park_snake(&mut game, 20, 20);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        let pre_obstacles: std::collections::HashSet<Point> = game.obstacles.clone();
        let shifts_before = game.saw_shifts;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.saw_shifts > shifts_before,
            "a saw re-rail must happen on tick {}",
            tick + 1
        );
        for saw in &game.saw_blades {
            assert!(
                !pre_obstacles.contains(&saw.position),
                "a re-railed blade must not sit on an obstacle: {saw:?}"
            );
            assert!(
                !pre_body.contains(&saw.position),
                "a re-railed blade must not sit on the snake: {saw:?}"
            );
            assert_ne!(
                saw.position, pre_next,
                "a re-railed blade must not sit on the cell the snake is about to enter"
            );
            assert_ne!(
                saw.position, pre_food,
                "a re-railed blade must not sit on the food"
            );
            assert!(
                saw.position
                    .x
                    .abs_diff(pre_head.x)
                    .saturating_add(saw.position.y.abs_diff(pre_head.y))
                    >= 4,
                "a re-railed blade must keep its distance from snake heads: {saw:?}"
            );
        }
    }
    assert_eq!(game.saw_shifts, 5);
    assert_eq!(game.saw_blades.len(), 6, "clamp(40*40/80, 3, 6) = 6");
}

#[test]
fn test_sawmill_tick_200_resets_the_blades() {
    let mut game = sawmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = false;
    park_snake(&mut game, 15, 25);
    game.food = Point { x: 25, y: 25 };
    game.saw_pause = 4;
    let pre_head = game.snake.head();
    game.tick_counter = 199; // the next update runs tick 200
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.saw_pause, 0, "the tick-200 reset clears the oil");
    assert!(!game.saw_blades.is_empty(), "the blades re-rail at tick 200");
    for saw in &game.saw_blades {
        assert!(
            saw.position
                .x
                .abs_diff(pre_head.x)
                .saturating_add(saw.position.y.abs_diff(pre_head.y))
                >= 4,
            "a reset blade must keep its distance from snake heads: {saw:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(&saw.position),
            "a reset blade must not sit on the snake: {saw:?}"
        );
    }
}

#[test]
fn test_sawmill_eating_food_oils_the_saws() {
    let mut game = sawmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.saw_blades.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.food = Point { x: 11, y: 10 };
    game.saw_blades.push(SawBlade {
        position: Point { x: 20, y: 20 },
        dir: Direction::Up,
    });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled re-rail
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.saw_oils, 1, "eating food must oil the saws");
    assert_eq!(
        game.saw_pause,
        snake_game::game::Game::SAW_PAUSE_TICKS,
        "the blades must be oiled for SAW_PAUSE_TICKS"
    );

    // While oiled the blade must stay put even across ticks (the blade may
    // have moved once on the eating tick itself, before the oil was applied)
    let oiled_pos = game.saw_blades[0].position;
    for _ in 0..3 {
        park_snake(&mut game, 10, 10);
        game.food = Point { x: 25, y: 25 };
        game.tick_counter = 1; // tick 2: no scheduled re-rail
        game.state = GameState::Playing;
        game.update();
        assert_eq!(
            game.saw_blades[0].position, oiled_pos,
            "an oiled blade must not move"
        );
        assert!(game.saw_pause > 0, "the oil must still be active");
    }
}

#[test]
fn test_sawmill_bot_survives_the_sawmill() {
    let mut game = sawmill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game
                    .saw_blades
                    .iter()
                    .any(|s| s.position == game.snake.head()),
                "the autopilot must never end a tick on a blade (head: {:?})",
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
        "Autopilot should survive the Sawmill (lives: {}, shifts: {}, jams: {}, score: {})",
        game.lives,
        game.saw_shifts,
        game.saw_jams,
        game.score
    );
}

#[test]
fn test_sawmill_persists_through_history_rewind() {
    let mut game = sawmill_game(30, 30);
    game.saw_blades.clear();
    game.saw_blades.push(SawBlade {
        position: Point { x: 12, y: 12 },
        dir: Direction::Down,
    });
    game.saw_jams = 2;
    game.saw_shifts = 7;
    game.saw_oils = 3;
    game.saw_pause = 6;
    game.save_history_state();
    game.saw_blades.clear();
    game.saw_jams = 0;
    game.saw_shifts = 0;
    game.saw_oils = 0;
    game.saw_pause = 0;

    game.rewind_time();

    assert_eq!(game.saw_jams, 2, "saw_jams must survive a time-rewind");
    assert_eq!(game.saw_shifts, 7, "saw_shifts must survive a time-rewind");
    assert_eq!(game.saw_oils, 3, "saw_oils must survive a time-rewind");
    assert_eq!(game.saw_pause, 6, "saw_pause must survive a time-rewind");
    assert_eq!(
        game.saw_blades.len(),
        1,
        "saw_blades must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.saw_blades[0].position, Point { x: 12, y: 12 });
    assert_eq!(game.saw_blades[0].dir, Direction::Down);
}

#[test]
fn test_sawmill_persists_in_save_file() {
    let mut game = sawmill_game(30, 30);
    game.saw_jams = 4;
    game.saw_shifts = 9;
    game.saw_oils = 2;
    game.saw_pause = 5;
    let path = std::env::temp_dir().join(format!(
        "sawmill_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"saw_jams\":4")
            && json.contains("\"saw_shifts\":9")
            && json.contains("\"saw_oils\":2")
            && json.contains("\"saw_pause\":5")
            && json.contains("\"saw_blades\""),
        "SaveState JSON must contain the sawmill fields, got: {}",
        &json[..json.len().min(200)]
    );
}
