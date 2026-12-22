use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn tumbleweed_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Tumbleweed;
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
fn test_tumbleweed_reset_seeds_weeds_fairly() {
    let game = tumbleweed_game(30, 30);

    assert_eq!(game.tumbleweed_spawns, 0);
    assert_eq!(game.tumbleweed_rolls, 0);
    assert_eq!(game.tumbleweed_bags, 0);
    assert_eq!(game.tumbleweed_calms, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    // initial tumbleweeds = clamp(30*30/400, 2, 4) = 2
    assert_eq!(game.tumbleweeds.len(), 2);
    for (weed, dir) in &game.tumbleweeds {
        assert!(
            !game.obstacles.contains(weed),
            "a tumbleweed must never sit on an obstacle: {weed:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(weed),
            "a tumbleweed must never sit on the snake: {weed:?}"
        );
        assert_ne!(*weed, game.food, "a tumbleweed must never sit on the food");
        assert!(
            weed.x.abs_diff(spawn.x).saturating_add(weed.y.abs_diff(spawn.y)) >= 4,
            "a tumbleweed must spawn at least 4 cells from the spawn point: {weed:?}"
        );
        assert!(
            matches!(
                dir,
                Direction::Up | Direction::Down | Direction::Left | Direction::Right
            ),
            "every tumbleweed rolls in a cardinal direction: {dir:?}"
        );
    }
}

#[test]
fn test_tumbleweed_sprouts_every_12_ticks_up_to_the_cap() {
    let mut game = tumbleweed_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // cap = clamp(40*40/200, 4, 8) = 8, initial tumbleweeds = clamp(1600/400, 2, 4) = 4
    let cap = 8_usize;
    assert_eq!(game.tumbleweeds.len(), 4);

    for _ in 0..120 {
        park_snake(&mut game, 20, 20);
        game.update();
        assert!(
            game.tumbleweeds.len() <= cap,
            "the weeds must never exceed the cap ({cap}): {}",
            game.tumbleweeds.len()
        );
        if game.lives == 0 {
            panic!("the parked snake must survive the sprouting tumbleweeds");
        }
    }
    assert!(
        game.tumbleweed_spawns > 0,
        "tumbleweeds must sprout on the scheduled ticks (spawns: {})",
        game.tumbleweed_spawns
    );
}

#[test]
fn test_tumbleweed_roll_is_fair_never_onto_snake_or_next_head() {
    let mut game = tumbleweed_game(40, 40);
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
        for weed in game.tumbleweeds.keys() {
            assert!(
                !pre_body.contains(weed),
                "a tumbleweed must never roll onto a snake body cell: {weed:?}"
            );
            assert_ne!(
                *weed, pre_next,
                "a tumbleweed must never roll onto the cell the snake is about to enter"
            );
            assert!(
                !game.snake.body_map.contains_key(weed),
                "a tumbleweed must never end a tick on the snake: {weed:?}"
            );
        }
        if game.lives == 0 {
            panic!("the parked snake must survive the rolling weeds");
        }
    }
    assert!(
        game.tumbleweed_rolls > 0,
        "tumbleweeds must roll on the scheduled ticks (rolls: {})",
        game.tumbleweed_rolls
    );
}

#[test]
fn test_tumbleweed_roll_bounces_off_blocked_cells() {
    let mut game = tumbleweed_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.auto_pilot = false;
    park_snake(&mut game, 15, 15);
    game.tumbleweeds.clear();
    // A weed rolling right into a wall of obstacles must bounce, not overlap
    game.obstacles.insert(Point { x: 21, y: 10 });
    game.tumbleweeds
        .insert(Point { x: 20, y: 10 }, Direction::Right);

    game.tick_counter = 5; // the next update runs tick 6 (a roll tick)
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert!(
        game.tumbleweeds.contains_key(&Point { x: 19, y: 10 })
            || game.tumbleweeds.contains_key(&Point { x: 20, y: 10 }),
        "the weed must bounce off the obstacle instead of overlapping it: {:?}",
        game.tumbleweeds
    );
    assert!(
        !game.tumbleweeds.contains_key(&Point { x: 21, y: 10 }),
        "a tumbleweed must never roll onto an obstacle"
    );
    assert_eq!(game.tumbleweed_rolls, 1, "a bounce-move still counts as a roll");
}

#[test]
fn test_tumbleweed_entering_a_weed_kills() {
    let mut game = tumbleweed_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.tumbleweeds.clear();
    game.tumbleweeds
        .insert(Point { x: 11, y: 10 }, Direction::Left);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled roll/sprout
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into a tumbleweed must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into a tumbleweed"
    );
}

#[test]
fn test_tumbleweed_eating_food_bags_the_nearest_weed() {
    let mut game = tumbleweed_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.tumbleweeds.clear();
    game.tumbleweeds
        .insert(Point { x: 13, y: 10 }, Direction::Right); // 3 cells from the eaten cell
    game.tumbleweeds
        .insert(Point { x: 25, y: 25 }, Direction::Left); // far away, out of bag range
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled roll/sprout
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.tumbleweed_bags, 1,
        "exactly the nearest in-range weed is bagged (bags: {})",
        game.tumbleweed_bags
    );
    assert!(
        !game.tumbleweeds.contains_key(&Point { x: 13, y: 10 }),
        "the nearest weed must be bagged: {:?}",
        game.tumbleweeds
    );
    assert!(
        game.tumbleweeds.contains_key(&Point { x: 25, y: 25 }),
        "out-of-range weeds must stay on the board: {:?}",
        game.tumbleweeds
    );
}

#[test]
fn test_tumbleweed_calm_at_tick_200_scatters_the_weeds() {
    let mut game = tumbleweed_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.tumbleweeds.clear();
    game.tumbleweeds
        .insert(Point { x: 20, y: 20 }, Direction::Up);
    game.tumbleweeds
        .insert(Point { x: 21, y: 21 }, Direction::Down);
    game.tick_counter = 199; // the next update runs tick 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.tumbleweeds.is_empty(),
        "the weeds must scatter at tick 200, left: {:?}",
        game.tumbleweeds
    );
    assert_eq!(game.tumbleweed_calms, 1);
}

#[test]
fn test_tumbleweed_scrapped_under_fresh_obstacles() {
    let mut game = tumbleweed_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.tumbleweeds.clear();
    game.tumbleweeds
        .insert(Point { x: 14, y: 14 }, Direction::Right);
    // Something else (e.g. a meteor) drops an obstacle on the tumbleweed
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no roll/sprout
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.tumbleweeds.contains_key(&Point { x: 14, y: 14 }),
        "a tumbleweed under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_tumbleweed_bot_survives_the_weeds() {
    let mut game = tumbleweed_game(40, 40);
    // Re-seed and re-reset so the whole initial board (weeds, obstacles, food)
    // is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.tumbleweeds.contains_key(&game.snake.head()),
                "the autopilot must never end a tick on a tumbleweed (head: {:?})",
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
        "Autopilot should survive Tumbleweed mode (lives: {}, weeds: {}, sprouts: {}, rolls: {}, score: {})",
        game.lives,
        game.tumbleweeds.len(),
        game.tumbleweed_spawns,
        game.tumbleweed_rolls,
        game.score
    );
}

#[test]
fn test_tumbleweed_persists_through_history_rewind() {
    let mut game = tumbleweed_game(30, 30);
    game.tumbleweeds.clear();
    game.tumbleweeds
        .insert(Point { x: 12, y: 12 }, Direction::Right);
    game.tumbleweed_spawns = 7;
    game.tumbleweed_rolls = 13;
    game.tumbleweed_bags = 3;
    game.tumbleweed_calms = 2;
    game.save_history_state();
    game.tumbleweeds.clear();
    game.tumbleweed_spawns = 0;
    game.tumbleweed_rolls = 0;
    game.tumbleweed_bags = 0;
    game.tumbleweed_calms = 0;

    game.rewind_time();

    assert_eq!(
        game.tumbleweeds.get(&Point { x: 12, y: 12 }),
        Some(&Direction::Right),
        "tumbleweeds must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.tumbleweed_spawns, 7);
    assert_eq!(game.tumbleweed_rolls, 13);
    assert_eq!(game.tumbleweed_bags, 3);
    assert_eq!(game.tumbleweed_calms, 2);
}

#[test]
fn test_tumbleweed_persists_in_save_file() {
    let mut game = tumbleweed_game(30, 30);
    game.tumbleweeds.clear();
    game.tumbleweeds
        .insert(Point { x: 12, y: 12 }, Direction::Right);
    game.tumbleweed_spawns = 9;
    game.tumbleweed_rolls = 4;
    let path = std::env::temp_dir().join(format!(
        "tumbleweed_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"tumbleweed_spawns\":9")
            && json.contains("\"tumbleweed_rolls\":4")
            && json.contains("\"tumbleweeds\""),
        "SaveState JSON must contain the tumbleweed fields, got: {}",
        &json[..json.len().min(200)]
    );
}
