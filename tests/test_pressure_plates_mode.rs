use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn plates_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::PressurePlates;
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
fn test_plates_reset_seeds_fairly() {
    let game = plates_game(30, 30);

    assert_eq!(game.plate_arms, 0);
    assert_eq!(game.plate_strikes, 0);
    assert_eq!(game.plate_shuffles, 0);
    assert_eq!(game.plate_disarms, 0);
    assert!(game.armed_plates.is_empty());
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // plate count = clamp(30*30/60, 4, 8) = 8
    assert_eq!(game.plate_tiles.len(), 8);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for plate in &game.plate_tiles {
        assert!(
            !game.obstacles.contains(plate),
            "a plate must never sit on an obstacle: {plate:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(plate),
            "a plate must never sit on the snake: {plate:?}"
        );
        assert_ne!(*plate, game.food, "a plate must never sit on the food");
        assert!(
            plate
                .x
                .abs_diff(spawn.x)
                .saturating_add(plate.y.abs_diff(spawn.y))
                >= 5,
            "a plate must spawn at least 5 cells from the spawn point: {plate:?}"
        );
    }
}

#[test]
fn test_plates_stepping_on_arms_the_plate() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.plate_tiles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The plate at (11,10): the snake steps onto it during tick 1
    game.plate_tiles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no shuffle, snake moves onto the plate
    game.state = GameState::Playing;
    game.update();
    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "plates are walkable, the snake must step onto the plate"
    );
    assert!(
        game.armed_plates.is_empty(),
        "the plate arms on the tick AFTER the head lands on it"
    );

    // tick 2: manage_plates sees the head on the plate and arms it. The next
    // head (12,10) is a neighbor of the plate and is excluded from the cross,
    // so the arm is fair and must succeed.
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.tick_counter = 1;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.plate_arms, 1, "stepping on a plate must arm it");
    assert_eq!(
        game.armed_plates.get(&Point { x: 11, y: 10 }),
        Some(&(Game::PLATE_DELAY - 1)),
        "the countdown starts at PLATE_DELAY and ticks down in the same call"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "arming a plate must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_plates_telegraphed_cross_blocks_autopilot_and_neighbors_stay_safe() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.plate_tiles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.plate_tiles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update(); // head onto the plate
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.tick_counter = 1;
    game.state = GameState::Playing;
    game.update(); // plate armed

    assert_eq!(game.armed_plates.len(), 1);
    // A cell on the armed plate's row (beyond its neighborhood) is telegraphed
    // and must be rejected by the verified-safe check
    assert!(
        !game.is_safe_final_p(Point { x: 5, y: 10 }, 1, 1),
        "a telegraphed cross cell must be unsafe for the autopilot"
    );
    assert!(
        !game.is_safe_final_p(Point { x: 11, y: 20 }, 1, 1),
        "a telegraphed cross cell (column) must be unsafe for the autopilot"
    );
    // The plate's four orthogonal neighbors are never struck and stay safe
    assert!(
        game.is_safe_final_p(Point { x: 10, y: 10 }, 1, 1),
        "the cell next to the plate must stay safe"
    );
    assert!(
        game.is_safe_final_p(Point { x: 11, y: 11 }, 1, 1),
        "the cell below the plate must stay safe"
    );
    // An unrelated cell stays safe
    assert!(game.is_safe_final_p(Point { x: 25, y: 25 }, 1, 1));
}

#[test]
fn test_plates_strike_kills_head_on_cross() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.plate_tiles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 20, y: 15 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.plate_tiles.insert(Point { x: 15, y: 15 });
    // Arm the plate with a 1-tick countdown: it fires on the next update
    game.armed_plates.insert(Point { x: 15, y: 15 }, 1);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no shuffle; the countdown fires the strike
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.plate_strikes, 1, "the armed plate must strike once");
    assert!(
        game.armed_plates.is_empty(),
        "a fired plate disarms itself"
    );
    assert_eq!(
        game.lives, 0,
        "a head on the telegraphed cross must be struck down (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after being struck"
    );
}

#[test]
fn test_plates_neighborhood_is_never_struck() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.plate_tiles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 16, y: 15 }); // orthogonally adjacent to the plate
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.plate_tiles.insert(Point { x: 15, y: 15 });
    game.armed_plates.insert(Point { x: 15, y: 15 }, 1); // fires next tick
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.plate_strikes, 1, "the plate still fires");
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a head on the plate's own neighborhood must never be struck (lives: {})",
        game.lives
    );
}

#[test]
fn test_plates_jam_when_another_snakes_next_head_is_on_the_cross() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.plate_tiles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 15, y: 15 }); // standing on the plate
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.plate_tiles.insert(Point { x: 15, y: 15 });
    // Player 2 is about to step onto (20,15), which lies on the plate's row
    let mut p2 = Snake::new(Point { x: 20, y: 14 });
    p2.direction = Direction::Down;
    p2.direction_queue.push_back(Direction::Down);
    game.player2 = Some(p2);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.plate_arms, 0,
        "a plate whose cross covers another snake's next cell must jam, not arm"
    );
    assert!(
        game.armed_plates.is_empty(),
        "a jammed plate stays inert"
    );
    assert_eq!(game.plate_strikes, 0, "a jammed plate never fires");
}

#[test]
fn test_plates_shuffle_every_24_ticks_stays_fair() {
    let mut game = plates_game(40, 40);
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
        let shuffles_before = game.plate_shuffles;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.plate_shuffles > shuffles_before,
            "a plate shuffle must happen on tick {}",
            tick + 1
        );
        assert!(
            game.armed_plates.is_empty(),
            "the shuffle resets the mechanism: all armed plates disarm"
        );
        for plate in game.plate_tiles.iter() {
            assert!(
                !pre_obstacles.contains(plate),
                "a relocated plate must not sit on an obstacle: {plate:?}"
            );
            assert!(
                !pre_body.contains(plate),
                "a relocated plate must not sit on the snake: {plate:?}"
            );
            assert_ne!(
                *plate, pre_next,
                "a relocated plate must not sit on the cell the snake is about to enter"
            );
            assert_ne!(*plate, pre_food, "a relocated plate must not sit on the food");
            assert!(
                plate
                    .x
                    .abs_diff(pre_head.x)
                    .saturating_add(plate.y.abs_diff(pre_head.y))
                    >= 4,
                "a relocated plate must keep its distance from snake heads: {plate:?}"
            );
        }
    }
    assert_eq!(game.plate_shuffles, 5);
    assert_eq!(game.plate_tiles.len(), 8, "clamp(40*40/60, 4, 8) = 8");
}

#[test]
fn test_plates_eating_food_disarms_one_plate() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.plate_tiles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.plate_tiles.insert(Point { x: 20, y: 20 });
    game.armed_plates.insert(Point { x: 20, y: 20 }, 5);
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.plate_disarms, 1, "eating food must disarm one plate");
    assert!(
        game.armed_plates.is_empty(),
        "the disarmed plate must be gone from the armed set"
    );
    assert_ne!(
        game.food,
        Point { x: 20, y: 20 },
        "the respawned food must never land on a plate"
    );
}

#[test]
fn test_plates_scraps_plates_under_fresh_obstacles() {
    let mut game = plates_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.plate_tiles.clear();
    game.plate_tiles.insert(Point { x: 14, y: 14 });
    game.armed_plates.insert(Point { x: 14, y: 14 }, 3);
    // Something else (e.g. a meteor) drops an obstacle on the plate
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no shuffle
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.plate_tiles.contains(&Point { x: 14, y: 14 }),
        "a plate under a fresh obstacle must be scrapped on the next tick"
    );
    assert!(
        !game.armed_plates.contains_key(&Point { x: 14, y: 14 }),
        "a scrapped plate must also be disarmed"
    );
}

#[test]
fn test_plates_bot_survives_the_plate_field() {
    let mut game = plates_game(40, 40);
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
        "Autopilot should survive Pressure Plates (lives: {}, strikes: {}, shuffles: {}, score: {})",
        game.lives,
        game.plate_strikes,
        game.plate_shuffles,
        game.score
    );
}

#[test]
fn test_plates_persists_through_history_rewind() {
    let mut game = plates_game(30, 30);
    game.plate_shuffles = 7;
    game.plate_strikes = 3;
    game.plate_disarms = 2;
    game.plate_tiles.insert(Point { x: 12, y: 12 });
    game.armed_plates.insert(Point { x: 12, y: 12 }, 4);
    game.save_history_state();
    game.plate_shuffles = 0;
    game.plate_strikes = 0;
    game.plate_disarms = 0;
    game.plate_tiles.clear();
    game.armed_plates.clear();

    game.rewind_time();

    assert_eq!(
        game.plate_shuffles, 7,
        "plate_shuffles must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.plate_strikes, 3);
    assert_eq!(game.plate_disarms, 2);
    assert!(
        game.plate_tiles.contains(&Point { x: 12, y: 12 }),
        "plate_tiles must survive a time-rewind through HistoryState"
    );
    assert_eq!(
        game.armed_plates.get(&Point { x: 12, y: 12 }),
        Some(&4),
        "armed_plates must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_plates_persists_in_save_file() {
    let mut game = plates_game(30, 30);
    game.plate_shuffles = 9;
    game.plate_strikes = 4;
    game.plate_disarms = 2;
    game.plate_arms = 6;
    let path = std::env::temp_dir().join(format!(
        "plates_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"plate_shuffles\":9")
            && json.contains("\"plate_strikes\":4")
            && json.contains("\"plate_disarms\":2")
            && json.contains("\"plate_arms\":6")
            && json.contains("\"plate_tiles\"")
            && json.contains("\"armed_plates\""),
        "SaveState JSON must contain the pressure-plate fields, got: {}",
        &json[..json.len().min(200)]
    );
}
