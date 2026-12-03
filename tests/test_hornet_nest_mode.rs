use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn hornet_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::HornetNest;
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

// Park the snake deterministically so each update starts from the same board
// state (the direction queue is popped first, so push the same direction).
fn park_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point { x, y });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: game.width - 5,
        y: game.height - 5,
    };
    game.state = GameState::Playing;
}

#[test]
fn test_hornet_reset_seeds_nest_and_hornets_fairly() {
    let game = hornet_game(30, 30);

    assert_eq!(game.hornet_spawns, 0);
    assert_eq!(game.hornet_drifts, 0);
    assert_eq!(game.hornet_smokes, 0);
    assert_eq!(game.hornet_calms, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let nest = game.hornet_hive.expect("the nest must be seeded on reset");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        !game.obstacles.contains(&nest),
        "the nest must never sit on an obstacle: {nest:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&nest),
        "the nest must never sit on the snake: {nest:?}"
    );
    assert_ne!(nest, game.food, "the nest must never sit on the food");
    assert!(
        nest.x.abs_diff(spawn.x).saturating_add(nest.y.abs_diff(spawn.y)) >= 6,
        "the nest must spawn at least 6 cells from the spawn point: {nest:?}"
    );
    // initial hornets = clamp(30*30/300, 2, 4) = 3
    assert_eq!(game.hornets.len(), 3);
    for hornet in &game.hornets {
        assert!(
            !game.obstacles.contains(hornet),
            "a hornet must never sit on an obstacle: {hornet:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(hornet),
            "a hornet must never sit on the snake: {hornet:?}"
        );
        assert_ne!(*hornet, game.food, "a hornet must never sit on the food");
        assert_ne!(
            Some(*hornet),
            game.hornet_hive,
            "a hornet must never sit on the nest"
        );
        assert!(
            hornet.x.abs_diff(spawn.x).saturating_add(hornet.y.abs_diff(spawn.y)) >= 4,
            "a hornet must spawn at least 4 cells from the spawn point: {hornet:?}"
        );
    }
}

#[test]
fn test_hornet_spawns_every_12_ticks_up_to_the_cap() {
    let mut game = hornet_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // cap = clamp(40*40/150, 6, 12) = 10, initial hornets = clamp(1600/300, 2, 4) = 4
    let cap = 10_usize;
    assert_eq!(game.hornets.len(), 4);

    for _ in 0..120 {
        park_snake(&mut game, 20, 20);
        game.update();
        assert!(
            game.hornets.len() <= cap,
            "the swarm must never exceed the cap ({cap}): {}",
            game.hornets.len()
        );
        if game.lives == 0 {
            panic!("the parked snake must survive the swarm");
        }
    }
    // spawn ticks 12, 24, ..., 120 = 10 scheduled spawns, but the cap (10)
    // stops the last 6 of them (4 initial + 6 spawns = 10)
    assert_eq!(game.hornet_spawns, 6, "spawns: {}", game.hornet_spawns);
    assert_eq!(game.hornets.len(), cap);
}

#[test]
fn test_hornet_drift_is_fair_never_onto_snake_or_next_head() {
    let mut game = hornet_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);

    for _ in 0..72 {
        park_snake(&mut game, 20, 20);
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        game.update();
        for hornet in &game.hornets {
            assert!(
                !pre_body.contains(hornet),
                "a hornet must never drift onto a snake body cell: {hornet:?}"
            );
            assert_ne!(
                *hornet, pre_next,
                "a hornet must never drift onto the cell the snake is about to enter"
            );
            assert!(
                !game.snake.body_map.contains_key(hornet),
                "a hornet must never end a tick on the snake: {hornet:?}"
            );
        }
        if game.lives == 0 {
            panic!("the parked snake must survive the drifting swarm");
        }
    }
    assert!(
        game.hornet_drifts > 0,
        "hornets must drift on the scheduled ticks (drifts: {})",
        game.hornet_drifts
    );
}

#[test]
fn test_hornet_entering_a_hornet_kills() {
    let mut game = hornet_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.hornets.clear();
    game.hornets.insert(Point { x: 11, y: 10 });
    game.hornet_hive = Some(Point { x: 2, y: 2 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into a hornet must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into a hornet"
    );
}

#[test]
fn test_hornet_entering_the_nest_kills() {
    let mut game = hornet_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.hornets.clear();
    game.hornet_hive = Some(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into the nest must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into the nest"
    );
}

#[test]
fn test_hornet_eating_food_smokes_the_swarm_out() {
    let mut game = hornet_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.hornets.clear();
    game.hornets.insert(Point { x: 20, y: 20 });
    game.hornets.insert(Point { x: 21, y: 21 });
    game.hornets.insert(Point { x: 22, y: 22 });
    game.hornet_hive = Some(Point { x: 2, y: 2 });
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert!(
        game.hornets.is_empty(),
        "eating food must smoke out the whole swarm, left: {:?}",
        game.hornets
    );
    assert_eq!(
        game.hornet_smokes, 3,
        "every smoked hornet is counted (smokes: {})",
        game.hornet_smokes
    );
}

#[test]
fn test_hornet_calm_at_tick_200_disperses_the_swarm() {
    let mut game = hornet_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.hornet_hive = Some(Point { x: 2, y: 2 });
    game.hornets.insert(Point { x: 20, y: 20 });
    game.hornets.insert(Point { x: 21, y: 21 });
    game.tick_counter = 199; // the next update runs tick 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.hornets.is_empty(),
        "the swarm must disperse at tick 200, left: {:?}",
        game.hornets
    );
    assert_eq!(game.hornet_calms, 1);
    assert!(
        game.hornet_hive.is_some(),
        "the nest itself must survive the calm"
    );
}

#[test]
fn test_hornet_hornets_scrapped_under_fresh_obstacles() {
    let mut game = hornet_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.hornets.clear();
    game.hornets.insert(Point { x: 14, y: 14 });
    // Something else (e.g. a meteor) drops an obstacle on the hornet
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no drift/spawn
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.hornets.contains(&Point { x: 14, y: 14 }),
        "a hornet under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_hornet_bot_survives_the_swarm() {
    let mut game = hornet_game(40, 40);
    // Re-seed and re-reset so the whole initial board (nest, hornets,
    // obstacles, food) is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.hornets.contains(&game.snake.head()),
                "the autopilot must never end a tick on a hornet (head: {:?})",
                game.snake.head()
            );
            assert_ne!(
                game.hornet_hive,
                Some(game.snake.head()),
                "the autopilot must never end a tick on the nest"
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Hornet Nest (lives: {}, hornets: {}, spawns: {}, drifts: {}, score: {})",
        game.lives,
        game.hornets.len(),
        game.hornet_spawns,
        game.hornet_drifts,
        game.score
    );
}

#[test]
fn test_hornet_persists_through_history_rewind() {
    let mut game = hornet_game(30, 30);
    game.hornet_hive = Some(Point { x: 6, y: 6 });
    game.hornets.insert(Point { x: 12, y: 12 });
    game.hornet_spawns = 7;
    game.hornet_drifts = 13;
    game.hornet_smokes = 3;
    game.hornet_calms = 2;
    game.save_history_state();
    game.hornet_hive = None;
    game.hornets.clear();
    game.hornet_spawns = 0;
    game.hornet_drifts = 0;
    game.hornet_smokes = 0;
    game.hornet_calms = 0;

    game.rewind_time();

    assert_eq!(
        game.hornet_hive,
        Some(Point { x: 6, y: 6 }),
        "the nest must survive a time-rewind through HistoryState"
    );
    assert!(
        game.hornets.contains(&Point { x: 12, y: 12 }),
        "hornets must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.hornet_spawns, 7);
    assert_eq!(game.hornet_drifts, 13);
    assert_eq!(game.hornet_smokes, 3);
    assert_eq!(game.hornet_calms, 2);
}

#[test]
fn test_hornet_persists_in_save_file() {
    let mut game = hornet_game(30, 30);
    game.hornet_hive = Some(Point { x: 6, y: 6 });
    game.hornets.insert(Point { x: 12, y: 12 });
    game.hornet_spawns = 9;
    game.hornet_drifts = 4;
    let path = std::env::temp_dir().join(format!(
        "hornet_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"hornet_spawns\":9")
            && json.contains("\"hornet_drifts\":4")
            && json.contains("\"hornets\"")
            && json.contains("\"hornet_hive\""),
        "SaveState JSON must contain the hornet fields, got: {}",
        &json[..json.len().min(200)]
    );
}
