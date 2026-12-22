use rand::SeedableRng;
use snake_game::{
    game::{Difficulty, Game, GameMode, GameState, Theme, Weather},
    snake::{Direction, Point, Snake},
};

fn locust_game(width: u16, height: u16,) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal,);
    game.mode = GameMode::LocustSwarm;
    game.reset();
    game.xp_to_next_level = u32::MAX; // keep the game in Playing state while the bot eats
    game
}

fn keep_playing(game: &mut Game,) {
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
fn pin_ambient_spawners(game: &mut Game,) {
    game.portals = Some((
        Point {
            x: 27,
            y: 27,
        },
        Point {
            x: 28,
            y: 28,
        },
    ),);
    game.mines.insert(Point {
        x: 23,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 24,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 25,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 26,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 27,
        y: 1,
    },);
}

// Park the snake deterministically so each update starts from the same board
// state (the direction queue is popped first, so push the same direction).
fn park_snake(game: &mut Game, x: u16, y: u16,) {
    game.snake = Snake::new(Point {
        x,
        y,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right,);
    game.food = Point {
        x: game.width - 5,
        y: game.height - 5,
    };
    game.state = GameState::Playing;
}

#[test]
fn test_locust_reset_seeds_swarm_fairly() {
    let game = locust_game(30, 30,);

    assert_eq!(game.locust_spawns, 0);
    assert_eq!(game.locust_drifts, 0);
    assert_eq!(game.locust_devours, 0);
    assert_eq!(game.locust_scatters, 0);
    assert_eq!(game.locust_calms, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    // initial locusts = clamp(30*30/300, 2, 4) = 3
    assert_eq!(game.locusts.len(), 3);
    for locust in &game.locusts {
        assert!(
            !game.obstacles.contains(locust),
            "a locust must never sit on an obstacle: {locust:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(locust),
            "a locust must never sit on the snake: {locust:?}"
        );
        assert_ne!(*locust, game.food, "a locust must never sit on the food");
        assert!(
            locust.x.abs_diff(spawn.x).saturating_add(locust.y.abs_diff(spawn.y)) >= 4,
            "a locust must spawn at least 4 cells from the spawn point: {locust:?}"
        );
    }
}

#[test]
fn test_locust_spawns_every_12_ticks_up_to_the_cap() {
    let mut game = locust_game(40, 40,);
    game.rng = rand::rngs::StdRng::seed_from_u64(7,);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    // cap = clamp(40*40/150, 6, 12) = 10, initial locusts = clamp(1600/300, 2,
    // 4) = 4
    let cap = 10_usize;
    assert_eq!(game.locusts.len(), 4);

    for _ in 0..120 {
        park_snake(&mut game, 20, 20,);
        game.update();
        assert!(
            game.locusts.len() <= cap,
            "the swarm must never exceed the cap ({cap}): {}",
            game.locusts.len()
        );
        if game.lives == 0 {
            panic!("the parked snake must survive the swarm (locusts are not lethal)");
        }
    }
    // spawn ticks 12, 24, ..., 120 = 10 scheduled spawns, but the cap (10)
    // stops the last 4 of them (4 initial + 6 spawns = 10)
    assert_eq!(game.locust_spawns, 6, "spawns: {}", game.locust_spawns);
    assert_eq!(game.locusts.len(), cap);
}

#[test]
fn test_locust_drift_is_fair_never_onto_snake_or_next_head() {
    let mut game = locust_game(40, 40,);
    game.rng = rand::rngs::StdRng::seed_from_u64(99,);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);

    for _ in 0..72 {
        park_snake(&mut game, 20, 20,);
        let pre_body: Vec<Point,> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction,);
        game.update();
        for locust in &game.locusts {
            assert!(
                !pre_body.contains(locust),
                "a locust must never drift onto a snake body cell: {locust:?}"
            );
            assert_ne!(
                *locust, pre_next,
                "a locust must never drift onto the cell the snake is about to enter"
            );
            assert!(
                !game.snake.body_map.contains_key(locust),
                "a locust must never end a tick on the snake: {locust:?}"
            );
        }
        if game.lives == 0 {
            panic!("the parked snake must survive the drifting swarm");
        }
    }
    assert!(
        game.locust_drifts > 0,
        "locusts must drift on the scheduled ticks (drifts: {})",
        game.locust_drifts
    );
}

#[test]
fn test_locust_entering_a_locust_is_not_lethal() {
    let mut game = locust_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.lives = 1;
    game.snake = Snake::new(Point {
        x: 10,
        y: 10,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right,);
    game.locusts.clear();
    game.locusts.insert(Point {
        x: 11,
        y: 10,
    },);
    game.food = Point {
        x: 25,
        y: 25,
    };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives,
        1,
        "walking onto a locust must NOT kill (locusts only eat food), head: {:?}",
        game.snake.head()
    );
    assert_eq!(
        game.state,
        GameState::Playing,
        "the snake must still be alive after sharing a cell with a locust"
    );
}

#[test]
fn test_locust_devours_food_on_its_cell_and_food_respawns() {
    let mut game = locust_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.snake = Snake::new(Point {
        x: 10,
        y: 10,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right,);
    game.locusts.clear();
    game.locusts.insert(Point {
        x: 20,
        y: 20,
    },);
    let devoured_food = Point {
        x: 20,
        y: 20,
    };
    game.food = devoured_food;
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.locust_devours, 1,
        "the locust on the food cell must devour it (devours: {})",
        game.locust_devours
    );
    assert_ne!(game.food, devoured_food, "the devoured main food must respawn elsewhere");
    assert!(!game.locusts.contains(&game.food), "the respawned food must never land on a locust");
}

#[test]
fn test_locust_devours_bonus_and_poison_food() {
    let mut game = locust_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    park_snake(&mut game, 10, 10,);
    game.locusts.clear();
    game.locusts.insert(Point {
        x: 20,
        y: 20,
    },);
    game.locusts.insert(Point {
        x: 22,
        y: 22,
    },);
    game.bonus_food = Some((
        Point {
            x: 20,
            y: 20,
        },
        web_time::Instant::now(),
    ),);
    game.poison_food = Some((
        Point {
            x: 22,
            y: 22,
        },
        web_time::Instant::now(),
    ),);
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.update();

    assert_eq!(game.bonus_food, None, "the bonus food must be devoured");
    assert_eq!(game.poison_food, None, "the poison food must be devoured");
    assert_eq!(game.locust_devours, 2, "devours: {}", game.locust_devours);
}

#[test]
fn test_locust_eating_food_scatters_the_swarm() {
    let mut game = locust_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.snake = Snake::new(Point {
        x: 10,
        y: 10,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right,);
    game.locusts.clear();
    game.locusts.insert(Point {
        x: 20,
        y: 20,
    },);
    game.locusts.insert(Point {
        x: 21,
        y: 21,
    },);
    game.locusts.insert(Point {
        x: 22,
        y: 22,
    },);
    game.food = Point {
        x: 11,
        y: 10,
    };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert!(
        game.locusts.is_empty(),
        "eating food must scatter the whole swarm, left: {:?}",
        game.locusts
    );
    assert_eq!(
        game.locust_scatters, 3,
        "every scattered locust is counted (scatters: {})",
        game.locust_scatters
    );
}

#[test]
fn test_locust_calm_at_tick_200_disperses_the_swarm() {
    let mut game = locust_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(3,);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    park_snake(&mut game, 10, 10,);
    game.locusts.insert(Point {
        x: 20,
        y: 20,
    },);
    game.locusts.insert(Point {
        x: 21,
        y: 21,
    },);
    game.tick_counter = 199; // the next update runs tick 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.locusts.is_empty(),
        "the swarm must disperse at tick 200, left: {:?}",
        game.locusts
    );
    assert_eq!(game.locust_calms, 1);
}

#[test]
fn test_locust_locusts_scrapped_under_fresh_obstacles() {
    let mut game = locust_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(3,);
    game.locusts.clear();
    game.locusts.insert(Point {
        x: 14,
        y: 14,
    },);
    // Something else (e.g. a meteor) drops an obstacle on the locust
    game.obstacles.insert(Point {
        x: 14,
        y: 14,
    },);

    game.tick_counter = 0; // tick 1: no drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.locusts.contains(&Point {
            x: 14,
            y: 14
        }),
        "a locust under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_locust_bot_survives_the_swarm() {
    let mut game = locust_game(40, 40,);
    // Re-seed and re-reset so the whole initial board (locusts, obstacles,
    // food) is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(99,);
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        keep_playing(&mut game,);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Locust Swarm (lives: {}, locusts: {}, spawns: {}, drifts: {}, \
         score: {})",
        game.lives,
        game.locusts.len(),
        game.locust_spawns,
        game.locust_drifts,
        game.score
    );
}

#[test]
fn test_locust_persists_through_history_rewind() {
    let mut game = locust_game(30, 30,);
    game.locusts.insert(Point {
        x: 12,
        y: 12,
    },);
    game.locust_spawns = 7;
    game.locust_drifts = 13;
    game.locust_devours = 3;
    game.locust_scatters = 2;
    game.locust_calms = 1;
    game.save_history_state();
    game.locusts.clear();
    game.locust_spawns = 0;
    game.locust_drifts = 0;
    game.locust_devours = 0;
    game.locust_scatters = 0;
    game.locust_calms = 0;

    game.rewind_time();

    assert!(
        game.locusts.contains(&Point {
            x: 12,
            y: 12
        }),
        "locusts must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.locust_spawns, 7);
    assert_eq!(game.locust_drifts, 13);
    assert_eq!(game.locust_devours, 3);
    assert_eq!(game.locust_scatters, 2);
    assert_eq!(game.locust_calms, 1);
}

#[test]
fn test_locust_persists_in_save_file() {
    let mut game = locust_game(30, 30,);
    game.locusts.insert(Point {
        x: 12,
        y: 12,
    },);
    game.locust_spawns = 9;
    game.locust_drifts = 4;
    let path = std::env::temp_dir().join(format!(
        "locust_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ),);
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str,);
    let json = std::fs::read_to_string(&path,).expect("save file should exist",);
    let _ = std::fs::remove_file(&path,);

    assert!(
        json.contains("\"locust_spawns\":9")
            && json.contains("\"locust_drifts\":4")
            && json.contains("\"locusts\""),
        "SaveState JSON must contain the locust fields, got: {}",
        &json[..json.len().min(200)]
    );
}
