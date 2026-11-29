use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn revolve_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Revolve;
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

fn park_snake(game: &mut Game, at: Point, dir: Direction) {
    game.snake = Snake::new(at);
    game.snake.direction = dir;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(dir);
    game.auto_pilot = false;
}

#[test]
fn test_revolve_reset_pins_clear_weather_and_zero_counters() {
    let game = revolve_game(30, 30);

    assert_eq!(game.revolve_spins, 0);
    assert_eq!(game.revolve_flips, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert!(
        !game.obstacles.is_empty(),
        "Revolve mode still starts with the standard obstacle layout"
    );
}

#[test]
fn test_revolve_rotates_obstacles_90_degrees_clockwise() {
    let mut game = revolve_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    // On a 30x30 board (center 14.5, 14.5) a 90-degree clockwise revolve maps
    // (5, 10) -> (19, 5)
    game.obstacles.insert(Point { x: 5, y: 10 });

    game.tick_counter = 29; // update() increments first, so this runs tick 30
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 30);
    assert_eq!(game.revolve_spins, 1, "tick 30 must fire the scheduled revolve");
    assert_eq!(
        game.obstacles.iter().copied().collect::<Vec<_>>(),
        vec![Point { x: 19, y: 5 }],
        "the obstacle must rotate 90 degrees clockwise around the board center"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the revolve must not kill the parked snake (lives: {})",
        game.lives
    );
}

#[test]
fn test_revolve_scraps_obstacles_that_would_land_on_the_snake() {
    let mut game = revolve_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // Snake at (15,15) moving Right: next head is (16,15), body sits on (15,15).
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    // (15,13) revolves onto the next head (16,15); (15,14) revolves onto the
    // snake's own cell (15,15); both must be scrapped, not placed.
    game.obstacles.insert(Point { x: 15, y: 13 });
    game.obstacles.insert(Point { x: 15, y: 14 });
    // A safe obstacle that rotates to (19,5)
    game.obstacles.insert(Point { x: 5, y: 10 });

    game.tick_counter = 29; // tick 30 fires the revolve
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.revolve_spins, 1);
    assert!(
        !game.obstacles.contains(&Point { x: 16, y: 15 }),
        "a revolved obstacle must never land on the cell the snake is about to enter"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 15, y: 15 }),
        "a revolved obstacle must never land on the snake's body"
    );
    assert_eq!(
        game.obstacles.iter().copied().collect::<Vec<_>>(),
        vec![Point { x: 19, y: 5 }],
        "only the fair obstacle survives the revolve"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the revolve can never kill the snake cheaply (lives: {})",
        game.lives
    );
}

#[test]
fn test_revolve_never_claims_the_food() {
    let mut game = revolve_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    // (25,4) revolves exactly onto the food cell (25,25) and must be scrapped
    game.obstacles.insert(Point { x: 25, y: 4 });

    game.tick_counter = 29; // tick 30
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.revolve_spins, 1);
    assert!(
        game.obstacles.is_empty(),
        "an obstacle revolving onto the food must be scrapped, got {:?}",
        game.obstacles
    );
    assert_eq!(game.food, Point { x: 25, y: 25 }, "the food must not move");
}

#[test]
fn test_revolve_fires_every_30_ticks_and_not_in_between() {
    let mut game = revolve_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.obstacles.clear();
    game.food = Point { x: 35, y: 35 };

    for (tick, expected_spins) in [(29_u32, 1_u32), (30, 1), (59, 2), (60, 2), (89, 3)] {
        pin_ambient_spawners(&mut game);
        park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        game.state = GameState::Playing;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert_eq!(
            game.revolve_spins, expected_spins,
            "revolve_spins after tick {}",
            tick + 1
        );
        keep_playing(&mut game);
        assert!(game.lives > 0, "the parked snake must survive (tick {})", tick + 1);
    }
    assert_eq!(game.revolve_spins, 3, "revolves fire on ticks 30, 60 and 90 only");
}

#[test]
fn test_revolve_eating_food_spins_the_board() {
    let mut game = revolve_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.obstacles.insert(Point { x: 5, y: 10 }); // revolves to (19,5)

    game.tick_counter = 0; // tick 1: no scheduled revolve
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.revolve_flips, 1, "eating food must spin the board once");
    assert_eq!(
        game.revolve_spins, 0,
        "the food spin must not count as a scheduled revolve"
    );
    assert!(
        game.obstacles.contains(&Point { x: 19, y: 5 }),
        "the obstacle must have spun to (19,5), got {:?}",
        game.obstacles
    );
}

#[test]
fn test_revolve_bot_survives_the_spinning_board() {
    let mut game = revolve_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.obstacles.contains(&game.snake.head()),
                "the autopilot must never end a tick inside a revolved obstacle (head: {:?})",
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
        "Autopilot should survive Revolve mode (lives: {}, revolves: {}, spins: {}, score: {})",
        game.lives,
        game.revolve_spins,
        game.revolve_flips,
        game.score
    );
}

#[test]
fn test_revolve_persists_through_history_rewind() {
    let mut game = revolve_game(30, 30);
    game.revolve_spins = 7;
    game.revolve_flips = 3;
    game.save_history_state();
    game.revolve_spins = 0;
    game.revolve_flips = 0;

    game.rewind_time();

    assert_eq!(
        game.revolve_spins, 7,
        "revolve_spins must survive a time-rewind through HistoryState"
    );
    assert_eq!(
        game.revolve_flips, 3,
        "revolve_flips must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_revolve_persists_in_save_file() {
    let mut game = revolve_game(30, 30);
    game.revolve_spins = 9;
    game.revolve_flips = 4;
    let path = std::env::temp_dir().join(format!(
        "revolve_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"revolve_spins\":9") && json.contains("\"revolve_flips\":4"),
        "SaveState JSON must contain the revolve fields, got: {}",
        &json[..json.len().min(200)]
    );
}
