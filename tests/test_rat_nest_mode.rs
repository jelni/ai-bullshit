use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn rat_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::RatNest;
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
fn test_rat_reset_seeds_nest_and_rats_fairly() {
    let game = rat_game(30, 30);

    assert_eq!(game.rat_spawns, 0);
    assert_eq!(game.rat_scampers, 0);
    assert_eq!(game.rat_feasts, 0);
    assert_eq!(game.rat_calms, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let nest = game.rat_nest.expect("the nest must be seeded on reset");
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
    // initial rats = clamp(30*30/300, 2, 4) = 3
    assert_eq!(game.rats.len(), 3);
    for rat in &game.rats {
        assert!(
            !game.obstacles.contains(rat),
            "a rat must never sit on an obstacle: {rat:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(rat),
            "a rat must never sit on the snake: {rat:?}"
        );
        assert_ne!(*rat, game.food, "a rat must never sit on the food");
        assert_ne!(Some(*rat), game.rat_nest, "a rat must never sit on the nest");
        assert!(
            rat.x.abs_diff(spawn.x).saturating_add(rat.y.abs_diff(spawn.y)) >= 4,
            "a rat must spawn at least 4 cells from the spawn point: {rat:?}"
        );
    }
}

#[test]
fn test_rat_spawns_every_12_ticks_up_to_the_cap() {
    let mut game = rat_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // cap = clamp(40*40/150, 6, 12) = 10, initial rats = clamp(1600/300, 2, 4) = 4
    let cap = 10_usize;
    assert_eq!(game.rats.len(), 4);

    for _ in 0..120 {
        park_snake(&mut game, 20, 20);
        game.update();
        assert!(
            game.rats.len() <= cap,
            "the swarm must never exceed the cap ({cap}): {}",
            game.rats.len()
        );
        if game.lives == 0 {
            panic!("the parked snake must survive the swarm");
        }
    }
    // spawn ticks 12, 24, ..., 120 = 10 scheduled spawns, but the cap (10)
    // stops the last 6 of them (4 initial + 6 spawns = 10)
    assert_eq!(game.rat_spawns, 6, "spawns: {}", game.rat_spawns);
    assert_eq!(game.rats.len(), cap);
}

#[test]
fn test_rat_scamper_is_fair_never_onto_snake_or_next_head() {
    let mut game = rat_game(40, 40);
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
        for rat in &game.rats {
            assert!(
                !pre_body.contains(rat),
                "a rat must never scamper onto a snake body cell: {rat:?}"
            );
            assert_ne!(
                *rat, pre_next,
                "a rat must never scamper onto the cell the snake is about to enter"
            );
            assert!(
                !game.snake.body_map.contains_key(rat),
                "a rat must never end a tick on the snake: {rat:?}"
            );
        }
        if game.lives == 0 {
            panic!("the parked snake must survive the scampering swarm");
        }
    }
    assert!(
        game.rat_scampers > 0,
        "rats must scamper on the scheduled ticks (scampers: {})",
        game.rat_scampers
    );
}

#[test]
fn test_rat_scamper_flees_the_head() {
    let mut game = rat_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    game.rats.clear();
    game.rats.insert(Point { x: 22, y: 20 }); // 2 cells right of the head
    game.rat_nest = Some(Point { x: 2, y: 2 });
    game.tick_counter = 5; // the next update runs tick 6: a scamper tick

    let before = Point { x: 22, y: 20 };
    let head = Point { x: 20, y: 20 };
    let dist_before = before.x.abs_diff(head.x) + before.y.abs_diff(head.y);
    game.update();

    assert_eq!(game.tick_counter, 6);
    if let Some(rat) = game.rats.iter().next() {
        let dist_after = rat.x.abs_diff(head.x) + rat.y.abs_diff(head.y);
        assert!(
            dist_after >= dist_before,
            "a scampering rat must flee the head, not approach it ({before:?} -> {rat:?})"
        );
    }
}

#[test]
fn test_rat_entering_a_rat_kills() {
    let mut game = rat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.rats.clear();
    game.rats.insert(Point { x: 11, y: 10 });
    game.rat_nest = Some(Point { x: 2, y: 2 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled scamper/spawn
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into a rat must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into a rat"
    );
}

#[test]
fn test_rat_entering_the_nest_kills() {
    let mut game = rat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.rats.clear();
    game.rat_nest = Some(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled scamper/spawn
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
fn test_rat_feast_steals_food_near_a_rat() {
    let mut game = rat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.rats.clear();
    game.rats.insert(Point { x: 20, y: 20 });
    game.rat_nest = Some(Point { x: 2, y: 2 });
    let stolen_food = Point { x: 21, y: 20 }; // within 2 cells of the rat
    game.food = stolen_food;
    game.auto_pilot = false;

    game.tick_counter = 7; // the next update runs tick 8: a feast tick
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 8);
    assert_eq!(game.rat_feasts, 1, "the rat must have stolen the food");
    assert_ne!(
        game.food, stolen_food,
        "the stolen food must respawn on a different fair cell"
    );
    assert!(
        !game.rats.contains(&game.food) && game.rat_nest != Some(game.food),
        "the new food must never spawn on the swarm"
    );
}

#[test]
fn test_rat_no_feast_when_no_rat_near_food() {
    let mut game = rat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.rats.clear();
    game.rats.insert(Point { x: 25, y: 25 });
    game.rat_nest = Some(Point { x: 2, y: 2 });
    game.food = Point { x: 5, y: 5 }; // far from every rat
    game.auto_pilot = false;

    game.tick_counter = 7; // the next update runs tick 8: a feast tick
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.rat_feasts, 0, "no rat was near the food");
    assert_eq!(game.food, Point { x: 5, y: 5 }, "the food must stay put");
}

#[test]
fn test_rat_calm_at_tick_200_disperses_the_swarm() {
    let mut game = rat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.rat_nest = Some(Point { x: 2, y: 2 });
    game.rats.insert(Point { x: 20, y: 20 });
    game.rats.insert(Point { x: 21, y: 21 });
    game.tick_counter = 199; // the next update runs tick 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.rats.is_empty(),
        "the swarm must disperse at tick 200, left: {:?}",
        game.rats
    );
    assert_eq!(game.rat_calms, 1);
    assert!(
        game.rat_nest.is_some(),
        "the nest itself must survive the calm"
    );
}

#[test]
fn test_rat_rats_scrapped_under_fresh_obstacles() {
    let mut game = rat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.rats.clear();
    game.rats.insert(Point { x: 14, y: 14 });
    // Something else (e.g. a meteor) drops an obstacle on the rat
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no scamper/spawn
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.rats.contains(&Point { x: 14, y: 14 }),
        "a rat under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_rat_bot_survives_the_swarm() {
    let mut game = rat_game(40, 40);
    // Re-seed and re-reset so the whole initial board (nest, rats,
    // obstacles, food) is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.rats.contains(&game.snake.head()),
                "the autopilot must never end a tick on a rat (head: {:?})",
                game.snake.head()
            );
            assert_ne!(
                game.rat_nest,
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
        "Autopilot should survive Rat Nest (lives: {}, rats: {}, spawns: {}, scampers: {}, score: {})",
        game.lives,
        game.rats.len(),
        game.rat_spawns,
        game.rat_scampers,
        game.score
    );
}

#[test]
fn test_rat_persists_through_history_rewind() {
    let mut game = rat_game(30, 30);
    game.rat_nest = Some(Point { x: 6, y: 6 });
    game.rats.insert(Point { x: 12, y: 12 });
    game.rat_spawns = 7;
    game.rat_scampers = 13;
    game.rat_feasts = 3;
    game.rat_calms = 2;
    game.save_history_state();
    game.rat_nest = None;
    game.rats.clear();
    game.rat_spawns = 0;
    game.rat_scampers = 0;
    game.rat_feasts = 0;
    game.rat_calms = 0;

    game.rewind_time();

    assert_eq!(
        game.rat_nest,
        Some(Point { x: 6, y: 6 }),
        "the nest must survive a time-rewind through HistoryState"
    );
    assert!(
        game.rats.contains(&Point { x: 12, y: 12 }),
        "rats must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.rat_spawns, 7);
    assert_eq!(game.rat_scampers, 13);
    assert_eq!(game.rat_feasts, 3);
    assert_eq!(game.rat_calms, 2);
}

#[test]
fn test_rat_persists_in_save_file() {
    let mut game = rat_game(30, 30);
    game.rat_nest = Some(Point { x: 6, y: 6 });
    game.rats.insert(Point { x: 12, y: 12 });
    game.rat_spawns = 9;
    game.rat_scampers = 4;
    let path = std::env::temp_dir().join(format!(
        "rat_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"rat_spawns\":9")
            && json.contains("\"rat_scampers\":4")
            && json.contains("\"rats\"")
            && json.contains("\"rat_nest\""),
        "SaveState JSON must contain the rat fields, got: {}",
        &json[..json.len().min(200)]
    );
}
