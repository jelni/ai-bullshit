use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn cascade_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Cascade;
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
fn test_cascade_reset_seeds_a_front_fairly() {
    let game = cascade_game(30, 30);

    assert_eq!(game.cascade_fronts, 0, "seeded fronts are not scheduled fronts");
    assert_eq!(game.cascade_douses, 0);
    assert_eq!(game.weather, Weather::Rain, "a permanent downpour in Cascade mode");
    assert!(!game.cascade_water.is_empty(), "a storm front must be seeded at reset");
    assert!(game.cascade_warnings.is_empty());
    let cap = (30_usize * 30 / Game::CASCADE_MAX_DIVISOR).max(8);
    assert!(game.cascade_water.len() <= cap);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for (cell, ticks) in &game.cascade_water {
        assert!(
            game.obstacles.contains(cell),
            "flood water must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "water must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "water must never sit on the food");
        assert_eq!(*ticks, Game::CASCADE_WATER_TICKS);
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y)) >= 5,
            "water must spawn at least 5 cells from the spawn point: {cell:?}"
        );
    }
}

#[test]
fn test_cascade_telegraphs_then_floods_every_12_ticks() {
    let mut game = cascade_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;

    // update() increments tick_counter first, so tick_counter = 5 runs tick 6,
    // which telegraphs the squall line that floods on tick 12.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    assert_eq!(game.tick_counter, 6);
    assert!(!game.cascade_warnings.is_empty(), "tick 6 must telegraph a squall line");
    for squall in &game.cascade_warnings {
        assert!(!game.cascade_water.contains_key(squall), "a warning must not already be flooded");
        assert!(!game.obstacles.contains(squall), "a warning must not be an obstacle yet");
    }
    let flooded_before = game.cascade_water.len();

    // Tick 12 floods: the warnings are consumed and lethal water comes up.
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();
    assert_eq!(game.tick_counter, 12);
    assert_eq!(game.cascade_fronts, 1);
    assert!(game.cascade_warnings.is_empty(), "the telegraph is consumed by the flood");
    assert!(
        game.cascade_water.len() > flooded_before,
        "tick 12 must flood new water cells"
    );
    for cell in game.cascade_water.keys() {
        assert!(game.obstacles.contains(cell), "water must be mirrored into obstacles");
    }

    // Ticks 24 and 36 flood again (telegraphed on ticks 18 and 30).
    for tick in [23_u32, 35] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
    }
    assert_eq!(game.cascade_fronts, 3);
}

#[test]
fn test_cascade_never_floods_snake_or_next_cell() {
    let mut game = cascade_game(20, 20);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.cascade_water.clear();
    game.cascade_warnings.clear();
    pin_ambient_spawners(&mut game);
    // Park the snake heading Left so its next cell is (4, 5).
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.direction = Direction::Left;
    game.snake.direction_queue.push_back(Direction::Left);
    game.food = Point { x: 15, y: 15 };
    game.auto_pilot = false;

    // Tick 6 telegraphs, tick 12 floods.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();

    assert_eq!(game.cascade_fronts, 1);
    let next = Point { x: 4, y: 5 };
    assert!(
        !game.cascade_water.contains_key(&next),
        "a flood must never land on the cell the snake is about to enter"
    );
    assert!(
        !game.cascade_warnings.contains(&next),
        "a telegraph must never mark the cell the snake is about to enter"
    );
    for seg in &game.snake.body {
        assert!(!game.cascade_water.contains_key(seg), "a flood must never land on the snake's body");
    }
    assert!(!game.cascade_water.contains_key(&game.food), "a flood must never land on the food");
    for cell in game.cascade_water.keys() {
        assert!(game.obstacles.contains(cell));
    }
}

#[test]
fn test_cascade_water_dries_up_after_its_timer() {
    let mut game = cascade_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.obstacles.clear();
    game.cascade_water.clear();
    game.cascade_warnings.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    game.cascade_water.insert(Point { x: 12, y: 12 }, 2);
    game.obstacles.insert(Point { x: 12, y: 12 });

    // Ticks 1 and 2 are neither telegraph nor flood ticks; the timer ticks down
    // and the cell dries (removed from both water and obstacles).
    for tick in [0_u32, 1] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
    }

    assert!(
        !game.cascade_water.contains_key(&Point { x: 12, y: 12 }),
        "the cell must dry up once its timer runs out"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 12 }),
        "a dried cell must leave the obstacle mirror too"
    );
}

#[test]
fn test_cascade_drains_everything_at_tick_200() {
    let mut game = cascade_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = true;

    // Flood a couple of times first.
    for tick in [11_u32, 23, 35] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
    }
    assert!(!game.cascade_water.is_empty());
    assert!(game.cascade_fronts >= 3);
    game.cascade_warnings.insert(Point { x: 7, y: 7 });

    // Tick 200 of the 250-tick cycle drains the whole flood.
    game.state = GameState::Playing;
    game.tick_counter = 199;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(game.cascade_water.is_empty(), "all water must drain at tick 200");
    assert!(game.cascade_warnings.is_empty(), "all squall warnings must clear at tick 200");
    assert!(
        game.obstacles.is_empty() || game.obstacles.iter().all(|p| !game.cascade_water.contains_key(p)),
        "no obstacle may remain recorded as flood water"
    );
}

#[test]
fn test_cascade_eating_food_douses_adjacent_water() {
    let mut game = cascade_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.cascade_water.clear();
    game.cascade_warnings.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    // Water right in front of the eaten cell, plus a squall warning below it.
    game.cascade_water.insert(Point { x: 12, y: 10 }, 9);
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.cascade_warnings.insert(Point { x: 11, y: 11 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no telegraph, no flood
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.cascade_douses, 2, "eating food must douse the adjacent water and warning");
    assert!(
        !game.cascade_water.contains_key(&Point { x: 12, y: 10 }),
        "the doused cell must leave the water"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 10 }),
        "the doused cell must leave the obstacle mirror"
    );
    assert!(
        !game.cascade_warnings.contains(&Point { x: 11, y: 11 }),
        "the doused squall warning must be cleared"
    );
}

#[test]
fn test_cascade_bot_survives_the_downpour() {
    let mut game = cascade_game(60, 60);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.cascade_water.contains_key(&game.snake.head()),
                "the autopilot must never stand in flood water (head: {:?})",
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
        "Autopilot should survive Cascade (lives: {}, fronts: {}, score: {})",
        game.lives,
        game.cascade_fronts,
        game.score
    );
    assert!(game.cascade_fronts > 0, "storm fronts should have crashed during the run");
}

#[test]
fn test_cascade_persists_through_history_rewind() {
    let mut game = cascade_game(30, 30);
    game.cascade_water.insert(Point { x: 12, y: 12 }, 7);
    game.cascade_warnings.insert(Point { x: 3, y: 3 });
    game.cascade_fronts = 7;
    game.cascade_douses = 3;
    game.save_history_state();
    game.cascade_water.clear();
    game.cascade_warnings.clear();
    game.cascade_fronts = 0;
    game.cascade_douses = 0;

    game.rewind_time();

    assert_eq!(game.cascade_water.get(&Point { x: 12, y: 12 }), Some(&7));
    assert!(game.cascade_warnings.contains(&Point { x: 3, y: 3 }));
    assert_eq!(
        game.cascade_fronts, 7,
        "cascade_fronts must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.cascade_douses, 3);
}

#[test]
fn test_cascade_persists_in_save_file() {
    let mut game = cascade_game(30, 30);
    game.cascade_fronts = 9;
    game.cascade_douses = 4;
    let path = std::env::temp_dir().join(format!(
        "cascade_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"cascade_fronts\":9")
            && json.contains("\"cascade_douses\":4")
            && json.contains("\"cascade_water\"")
            && json.contains("\"cascade_warnings\""),
        "SaveState JSON must contain the cascade fields, got: {}",
        &json[..json.len().min(200)]
    );
}
