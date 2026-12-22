use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn hailstorm_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Hailstorm;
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
fn test_hailstorm_reset_seeds_hail_fairly() {
    let game = hailstorm_game(30, 30);

    assert_eq!(game.weather, Weather::Snow, "a permanent hailstorm in Hailstorm mode");
    assert_eq!(game.hail_volleys, 0, "seeded hail is not a scheduled volley");
    assert_eq!(game.hail_strikes, 0);
    assert_eq!(game.hail_sweeps, 0);
    assert!(game.hail_warnings.is_empty(), "no telegraphs at reset");
    assert!(!game.hail_tiles.is_empty(), "an initial hail volley must be seeded at reset");
    let cap = (30_usize * 30 / Game::HAIL_MAX_DIVISOR).max(8);
    assert!(game.hail_tiles.len() <= cap);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for (cell, ticks) in &game.hail_tiles {
        assert!(
            game.obstacles.contains(cell),
            "hail must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "hail must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "hail must never sit on the food");
        assert_eq!(*ticks, Game::HAIL_TTL);
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y)) >= 5,
            "hail must seed at least 5 cells from the spawn point: {cell:?}"
        );
    }
}

#[test]
fn test_hailstorm_telegraphs_then_strikes_every_12_ticks() {
    let mut game = hailstorm_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    let seeded = game.hail_tiles.len();

    // update() increments tick_counter first, so tick_counter = 5 runs tick 6,
    // which telegraphs the hail targets that strike on tick 12.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    assert_eq!(game.tick_counter, 6);
    assert!(!game.hail_warnings.is_empty(), "tick 6 must telegraph hail targets");
    assert!(game.hail_warnings.len() <= Game::HAIL_VOLLEY_SIZE);
    for target in &game.hail_warnings {
        assert!(!game.hail_tiles.contains_key(target), "a warning must not already be landed hail");
        assert!(!game.obstacles.contains(target), "a warning must not be an obstacle yet");
    }

    // Tick 12 strikes: the warnings are consumed and lethal hail comes down.
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();
    assert_eq!(game.tick_counter, 12);
    assert_eq!(game.hail_volleys, 1);
    assert!(game.hail_warnings.is_empty(), "the telegraph is consumed by the volley");
    assert!(
        !game.hail_tiles.is_empty(),
        "tick 12 must land hail cells"
    );
    assert_eq!(game.hail_strikes as usize, game.hail_tiles.len() - seeded);
    for (cell, ticks) in &game.hail_tiles {
        assert!(game.obstacles.contains(cell), "hail must be mirrored into obstacles: {cell:?}");
        assert!(*ticks <= Game::HAIL_TTL);
    }
    assert!(
        game.hail_tiles.values().any(|t| *t == Game::HAIL_TTL),
        "freshly landed hail must start at full TTL"
    );

    // Ticks 24 and 36 strike again (telegraphed on ticks 18 and 30).
    for tick in [23_u32, 35] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
    }
    assert_eq!(game.hail_volleys, 3);
}

#[test]
fn test_hailstorm_never_strikes_snake_or_next_cell() {
    let mut game = hailstorm_game(20, 20);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.hail_tiles.clear();
    game.hail_warnings.clear();
    pin_ambient_spawners(&mut game);
    // Park the snake heading Left so its next cell is (4, 5).
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.direction = Direction::Left;
    game.snake.direction_queue.push_back(Direction::Left);
    game.food = Point { x: 15, y: 15 };
    game.auto_pilot = false;

    // Tick 6 telegraphs, tick 12 strikes.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();

    assert_eq!(game.hail_volleys, 1);
    let next = Point { x: 4, y: 5 };
    assert!(
        !game.hail_tiles.contains_key(&next),
        "hail must never land on the cell the snake is about to enter"
    );
    assert!(
        !game.hail_warnings.contains(&next),
        "a telegraph must never mark the cell the snake is about to enter"
    );
    for seg in &game.snake.body {
        assert!(!game.hail_tiles.contains_key(seg), "hail must never land on the snake's body");
    }
    assert!(!game.hail_tiles.contains_key(&game.food), "hail must never land on the food");
    for cell in game.hail_tiles.keys() {
        assert!(game.obstacles.contains(cell));
    }
}

#[test]
fn test_hailstorm_hail_melts_after_its_timer() {
    let mut game = hailstorm_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.obstacles.clear();
    game.hail_tiles.clear();
    game.hail_warnings.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    game.hail_tiles.insert(Point { x: 12, y: 12 }, 2);
    game.obstacles.insert(Point { x: 12, y: 12 });

    // Ticks 1 and 2 are neither telegraph nor volley ticks; the timer ticks down
    // and the hailstone melts (removed from both hail and obstacles).
    for tick in [0_u32, 1] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
    }

    assert!(
        !game.hail_tiles.contains_key(&Point { x: 12, y: 12 }),
        "the cell must melt once its timer runs out"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 12 }),
        "a melted cell must leave the obstacle mirror too"
    );
}

#[test]
fn test_hailstorm_melts_everything_at_tick_200() {
    let mut game = hailstorm_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = true;

    // Strike a couple of volleys first (telegraphed on ticks 6, 18, and 30).
    for tick in [5_u32, 11, 23, 35] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
    }
    assert!(!game.hail_tiles.is_empty());
    assert!(game.hail_volleys >= 3);
    game.hail_warnings.insert(Point { x: 7, y: 7 });

    // Tick 200 of the 250-tick cycle melts the whole storm.
    game.state = GameState::Playing;
    game.tick_counter = 199;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(game.hail_tiles.is_empty(), "all hail must melt at tick 200");
    assert!(game.hail_warnings.is_empty(), "all hail telegraphs must clear at tick 200");
    assert!(
        game.obstacles.is_empty() || game.obstacles.iter().all(|p| !game.hail_tiles.contains_key(p)),
        "no obstacle may remain recorded as hail"
    );
}

#[test]
fn test_hailstorm_eating_food_sweeps_adjacent_hail() {
    let mut game = hailstorm_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.hail_tiles.clear();
    game.hail_warnings.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    // Hail right in front of the eaten cell, plus a telegraph below it.
    game.hail_tiles.insert(Point { x: 12, y: 10 }, 9);
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.hail_warnings.insert(Point { x: 11, y: 11 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no telegraph, no volley
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.hail_sweeps, 2, "eating food must sweep the adjacent hail and telegraph");
    assert!(
        !game.hail_tiles.contains_key(&Point { x: 12, y: 10 }),
        "the swept cell must leave the hail"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 10 }),
        "the swept cell must leave the obstacle mirror"
    );
    assert!(
        !game.hail_warnings.contains(&Point { x: 11, y: 11 }),
        "the swept telegraph must be cleared"
    );
}

#[test]
fn test_hailstorm_bot_survives_the_storm() {
    let mut game = hailstorm_game(60, 60);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.hail_tiles.contains_key(&game.snake.head()),
                "the autopilot must never stand in landed hail (head: {:?})",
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
        "Autopilot should survive Hailstorm (lives: {}, volleys: {}, score: {})",
        game.lives,
        game.hail_volleys,
        game.score
    );
    assert!(game.hail_volleys > 0, "hail volleys should have struck during the run");
}

#[test]
fn test_hailstorm_persists_through_history_rewind() {
    let mut game = hailstorm_game(30, 30);
    game.hail_tiles.insert(Point { x: 12, y: 12 }, 7);
    game.hail_warnings.insert(Point { x: 3, y: 3 });
    game.hail_volleys = 7;
    game.hail_strikes = 13;
    game.hail_sweeps = 3;
    game.save_history_state();
    game.hail_tiles.clear();
    game.hail_warnings.clear();
    game.hail_volleys = 0;
    game.hail_strikes = 0;
    game.hail_sweeps = 0;

    game.rewind_time();

    assert_eq!(game.hail_tiles.get(&Point { x: 12, y: 12 }), Some(&7));
    assert!(game.hail_warnings.contains(&Point { x: 3, y: 3 }));
    assert_eq!(
        game.hail_volleys, 7,
        "hail_volleys must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.hail_strikes, 13);
    assert_eq!(game.hail_sweeps, 3);
}

#[test]
fn test_hailstorm_persists_in_save_file() {
    let mut game = hailstorm_game(30, 30);
    game.hail_volleys = 9;
    game.hail_strikes = 21;
    game.hail_sweeps = 4;
    let path = std::env::temp_dir().join(format!(
        "hailstorm_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"hail_volleys\":9")
            && json.contains("\"hail_strikes\":21")
            && json.contains("\"hail_sweeps\":4")
            && json.contains("\"hail_tiles\"")
            && json.contains("\"hail_warnings\""),
        "SaveState JSON must contain the hailstorm fields, got: {}",
        &json[..json.len().min(200)]
    );
}
