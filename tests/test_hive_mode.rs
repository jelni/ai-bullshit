use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn hive_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    // Seed before reset so reset() itself is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(1234);
    game.mode = GameMode::Hive;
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

// Clear every ambient entity reset() may have placed (its rng is entropy-seeded
// until reseeded) so single-tick tests are fully deterministic.
fn clear_entities(game: &mut Game) {
    game.bonus_food = None;
    game.poison_food = None;
    game.power_up = None;
    game.goblin = None;
    game.companion = None;
    game.bosses.clear();
    game.turrets.clear();
    game.lasers.clear();
    game.meteors.clear();
    game.rocks.clear();
    game.xp_gems.clear();
    game.tornado = None;
    game.black_hole = None;
    game.bots.clear();
}

fn pin_ambient_spawners(game: &mut Game) {
    game.portals = Some((Point { x: 27, y: 27 }, Point { x: 28, y: 28 }));
    game.mines.insert(Point { x: 23, y: 1 });
    game.mines.insert(Point { x: 24, y: 1 });
    game.mines.insert(Point { x: 25, y: 1 });
    game.mines.insert(Point { x: 26, y: 1 });
    game.mines.insert(Point { x: 27, y: 1 });
}

#[test]
fn test_hive_reset_seeds_bees_fairly() {
    let game = hive_game(30, 30);

    assert_eq!(game.hive_moves, 0);
    assert_eq!(game.hive_swarms, 0);
    assert_eq!(game.hive_smokes, 0);
    assert_eq!(game.hive_smoke, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // bee count = clamp(30*30/80, 3, 6) = 6
    assert_eq!(game.hive_bees.len(), 6);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for bee in &game.hive_bees {
        assert!(
            !game.obstacles.contains(bee),
            "a bee must never sit on an obstacle: {bee:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(bee),
            "a bee must never sit on the snake: {bee:?}"
        );
        assert_ne!(*bee, game.food, "a bee must never sit on the food");
        assert!(
            !game.mines.contains(bee),
            "a bee must never sit on a mine: {bee:?}"
        );
        assert!(
            bee.x.abs_diff(spawn.x).saturating_add(bee.y.abs_diff(spawn.y)) >= 5,
            "a bee must spawn at least 5 cells from the spawn point: {bee:?}"
        );
    }
    // no two bees share a cell
    let mut unique = game.hive_bees.clone();
    unique.sort_by_key(|p| (p.x, p.y));
    unique.dedup();
    assert_eq!(unique.len(), game.hive_bees.len(), "bees must not overlap");
}

#[test]
fn test_hive_stalk_moves_bees_toward_the_snake_fairly() {
    let mut game = hive_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    clear_entities(&mut game);
    game.hive_bees = vec![Point { x: 30, y: 30 }];
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.auto_pilot = false;

    game.tick_counter = 5; // the next update runs tick 6: a scheduled stalk
    game.state = GameState::Playing;
    let pre_head = game.snake.head();
    let pre_next =
        snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
    let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
    let pre_food = game.food;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(game.hive_moves, 1, "exactly one bee stalked this tick");
    assert_eq!(game.hive_bees.len(), 1);
    let bee = game.hive_bees[0];
    assert_ne!(bee, Point { x: 30, y: 30 }, "the bee must have stalked");
    let dist_before = 30_u16.abs_diff(20).saturating_add(30_u16.abs_diff(20));
    let dist_after = bee.x.abs_diff(pre_head.x).saturating_add(bee.y.abs_diff(pre_head.y));
    assert_eq!(
        dist_after,
        dist_before - 1,
        "the bee must close exactly one cell of Manhattan distance (bee: {bee:?})"
    );
    assert!(
        !pre_body.contains(&bee) && bee != pre_next && bee != pre_food,
        "a stalking bee must never land on the snake, the cell it is about to enter, or the food"
    );
    assert!(
        !game.obstacles.contains(&bee),
        "a stalking bee must never land on an obstacle"
    );
}

#[test]
fn test_hive_smoke_keeps_the_bees_still() {
    let mut game = hive_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    clear_entities(&mut game);
    game.hive_bees = vec![Point { x: 30, y: 30 }];
    game.hive_smoke = 3;
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.auto_pilot = false;

    game.tick_counter = 5; // the next update runs tick 6: a stalk tick, but smoke is up
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(
        game.hive_bees,
        vec![Point { x: 30, y: 30 }],
        "no bee may stalk while smoke is active"
    );
    assert_eq!(game.hive_moves, 0);
    assert_eq!(game.hive_smoke, 2, "the smoke timer counts down every tick");
}

#[test]
fn test_hive_eating_food_releases_smoke() {
    let mut game = hive_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    clear_entities(&mut game);
    game.hive_bees = vec![Point { x: 25, y: 25 }];
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled stalk
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.hive_smokes, 1, "eating food must count a smoke puff");
    assert_eq!(
        game.hive_smoke,
        snake_game::game::Game::HIVE_SMOKE_TICKS,
        "eating food must release smoke for HIVE_SMOKE_TICKS ticks"
    );
    assert_ne!(
        game.food,
        Point { x: 25, y: 25 },
        "the respawned food must never land on a bee"
    );
}

#[test]
fn test_hive_swarm_every_24_ticks_stays_fair() {
    let mut game = hive_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24. Keep smoke up so no bee stalks during the test and every new
    // bee position is a fresh swarm spawn.
    for tick in [23_u32, 47, 71] {
        game.state = GameState::Playing;
        game.snake = Snake::new(Point { x: 20, y: 20 });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.hive_smoke = 100;
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        let pre_obstacles: std::collections::HashSet<Point> = game.obstacles.clone();
        let pre_bees: Vec<Point> = game.hive_bees.clone();
        let swarms_before = game.hive_swarms;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.hive_swarms > swarms_before,
            "a hive swarm must happen on tick {}",
            tick + 1
        );
        assert!(game.hive_bees.len() <= 12, "the hive cap is clamp(40*40/40, 6, 12) = 12");
        let spawned: Vec<Point> = game
            .hive_bees
            .iter()
            .copied()
            .filter(|b| !pre_bees.contains(b))
            .collect();
        assert!(!spawned.is_empty(), "the swarm must spawn at least one bee");
        for bee in spawned {
            assert!(
                !pre_obstacles.contains(&bee),
                "a swarmed bee must not sit on an obstacle: {bee:?}"
            );
            assert!(
                !pre_body.contains(&bee) && bee != pre_next,
                "a swarmed bee must not sit on the snake or the cell it is about to enter"
            );
            assert_ne!(bee, pre_food, "a swarmed bee must not sit on the food");
            assert!(
                bee.x.abs_diff(pre_head.x).saturating_add(bee.y.abs_diff(pre_head.y)) >= 4,
                "a swarmed bee must keep its distance from snake heads: {bee:?}"
            );
        }
        // no two bees share a cell
        let mut unique = game.hive_bees.clone();
        unique.sort_by_key(|p| (p.x, p.y));
        unique.dedup();
        assert_eq!(unique.len(), game.hive_bees.len(), "bees must not overlap");
    }
    // 6 initial bees + up to 2 per swarm, capped at 12
    assert_eq!(game.hive_bees.len(), 12);
    assert_eq!(game.hive_swarms, 3);
}

#[test]
fn test_hive_entering_a_bee_kills() {
    let mut game = hive_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    clear_entities(&mut game);
    game.lives = 1;
    game.hive_bees = vec![Point { x: 11, y: 10 }];
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled stalk, the bee holds still
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "stepping onto a bee must kill like a mine (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into a bee"
    );
}

#[test]
fn test_hive_bot_survives_the_swarm() {
    // Seed before reset so the initial bee placement is deterministic too,
    // and play on a roomy 60x60 board so the swarm stays survivable
    let mut game = Game::new(60, 60, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.mode = GameMode::Hive;
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.hive_bees.contains(&game.snake.head()),
                "the autopilot must never end a tick on a bee (head: {:?})",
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
        "Autopilot should survive the Hive (lives: {}, moves: {}, swarms: {}, score: {})",
        game.lives,
        game.hive_moves,
        game.hive_swarms,
        game.score
    );
}

#[test]
fn test_hive_persists_through_history_rewind() {
    let mut game = hive_game(30, 30);
    game.hive_moves = 11;
    game.hive_swarms = 2;
    game.hive_smokes = 5;
    game.hive_smoke = 4;
    game.hive_bees = vec![Point { x: 12, y: 12 }, Point { x: 8, y: 8 }];
    game.save_history_state();
    game.hive_moves = 0;
    game.hive_swarms = 0;
    game.hive_smokes = 0;
    game.hive_smoke = 0;
    game.hive_bees.clear();

    game.rewind_time();

    assert_eq!(
        game.hive_moves, 11,
        "hive_moves must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.hive_swarms, 2);
    assert_eq!(game.hive_smokes, 5);
    assert_eq!(game.hive_smoke, 4);
    assert_eq!(
        game.hive_bees,
        vec![Point { x: 12, y: 12 }, Point { x: 8, y: 8 }],
        "hive_bees must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_hive_persists_in_save_file() {
    let mut game = hive_game(30, 30);
    game.hive_moves = 9;
    game.hive_swarms = 2;
    game.hive_smokes = 4;
    game.hive_smoke = 3;
    let path = std::env::temp_dir().join(format!(
        "hive_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"hive_moves\":9")
            && json.contains("\"hive_swarms\":2")
            && json.contains("\"hive_smokes\":4")
            && json.contains("\"hive_smoke\":3")
            && json.contains("\"hive_bees\""),
        "SaveState JSON must contain the hive fields, got: {}",
        &json[..json.len().min(200)]
    );
}
