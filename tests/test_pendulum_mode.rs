use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Pendulum, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn pendulum_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Pendulum;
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

fn park_snake(game: &mut Game, head: Point, dir: Direction) {
    game.snake = Snake::new(head);
    game.snake.direction = dir;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(dir);
    game.food = Point { x: 35, y: 35 };
    game.auto_pilot = false;
}

#[test]
fn test_pendulum_reset_seeds_fairly() {
    let game = pendulum_game(30, 30);

    assert_eq!(game.pendulum_swings, 0);
    assert_eq!(game.pendulum_relocs, 0);
    assert_eq!(game.pendulum_oils, 0);
    assert_eq!(game.pendulum_oiled, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // pendulum count = clamp(30*30/150, 2, 4) = 4
    assert_eq!(game.pendulums.len(), 4);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    let blades = game.pendulum_blade_cells();
    for pd in &game.pendulums {
        assert_eq!(pd.len, Game::PENDULUM_ARM_LEN);
        assert!(
            !game.obstacles.contains(&pd.pivot),
            "a pivot must never sit on an obstacle: {:?}",
            pd.pivot
        );
        assert!(
            !game.snake.body_map.contains_key(&pd.pivot),
            "a pivot must never sit on the snake: {:?}",
            pd.pivot
        );
        assert_ne!(pd.pivot, game.food, "a pivot must never sit on the food");
        assert!(
            pd.pivot.x.abs_diff(spawn.x).saturating_add(pd.pivot.y.abs_diff(spawn.y)) >= 5,
            "a pivot must spawn at least 5 cells from the spawn point: {:?}",
            pd.pivot
        );
    }
    for cell in &blades {
        assert!(
            !game.snake.body_map.contains_key(cell),
            "a blade must never cover the snake at spawn: {cell:?}"
        );
        assert!(
            !game.obstacles.contains(cell),
            "a blade must never cover an obstacle at spawn: {cell:?}"
        );
        assert_ne!(*cell, game.food, "a blade must never cover the food");
    }
    // the pivot cells themselves are walkable, not blades
    for pd in &game.pendulums {
        assert!(!blades.contains(&pd.pivot));
    }
}

#[test]
fn test_pendulum_entering_blade_kills() {
    let mut game = pendulum_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    // Pivot at (9,10) pointing right: the blade covers (10,10), (11,10),
    // (12,10); the snake at (10,10) moves right into (11,10), a blade cell
    game.pendulums.clear();
    game.pendulums.push(Pendulum {
        pivot: Point { x: 9, y: 10 },
        dir: Direction::Right,
        len: 3,
    });
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 0; // tick 1: no scheduled swing/reloc
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a blade cell must kill like a hazard (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a pendulum blade"
    );
}

#[test]
fn test_pendulum_pivot_cell_is_walkable() {
    let mut game = pendulum_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    // Pivot at (11,10) pointing up: blade covers (11,9), (11,8), (11,7); the
    // pivot cell (11,10) itself is walkable
    game.pendulums.clear();
    game.pendulums.push(Pendulum {
        pivot: Point { x: 11, y: 10 },
        dir: Direction::Up,
        len: 3,
    });
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 0; // tick 1: no scheduled swing/reloc
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "the pivot cell must be walkable (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "standing on a pendulum pivot must never kill (lives: {})",
        game.lives
    );
}

fn rot_cw(d: Direction) -> Direction {
    match d {
        Direction::Up => Direction::Right,
        Direction::Right => Direction::Down,
        Direction::Down => Direction::Left,
        Direction::Left => Direction::Up,
    }
}

#[test]
fn test_pendulum_swing_every_6_ticks_stays_fair() {
    let mut game = pendulum_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.obstacles.clear();
    game.auto_pilot = false;

    // update() increments tick_counter first, so 5 makes the next update run
    // tick 6, where the scheduled swing fires.
    let mut expected_dirs: Vec<Direction> = game.pendulums.iter().map(|pd| pd.dir).collect();
    let arm_count = game.pendulums.len();
    // ticks 6, 12, 18, 24: swing ticks that are not rehang ticks (tick 30)
    for tick in [5_u32, 11, 17, 23] {
        game.state = GameState::Playing;
        // Park the snake deterministically so the pre-update state is exactly
        // the state the swing sees (the direction queue is popped first).
        park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        let swings_before = game.pendulum_swings;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert_eq!(
            game.pendulum_swings,
            swings_before + u32::try_from(arm_count).unwrap(),
            "every arm must swing on tick {} (all blades are fair)",
            tick + 1
        );
        for pd in &mut expected_dirs {
            *pd = rot_cw(*pd);
        }
        for (pd, expected) in game.pendulums.iter().zip(&expected_dirs) {
            assert_eq!(
                pd.dir, *expected,
                "each arm must rotate 90 degrees clockwise on the swing tick"
            );
        }
        let blades = game.pendulum_blade_cells();
        for cell in &blades {
            assert!(
                !pre_body.contains(cell),
                "a swung blade must never cover a snake body cell: {cell:?}"
            );
            assert_ne!(
                *cell, pre_next,
                "a swung blade must never cover the cell the snake is about to enter"
            );
            assert_ne!(*cell, pre_food, "a swung blade must never cover the food");
            assert!(
                !game.obstacles.contains(cell),
                "a swung blade must never cover an obstacle: {cell:?}"
            );
        }
        // the snake survived, so its head is not on a blade either
        assert!(!blades.contains(&game.snake.head()));
    }
    assert_eq!(
        game.pendulum_swings,
        u32::try_from(arm_count).unwrap() * 4,
        "four swing ticks with all arms swinging"
    );
}

#[test]
fn test_pendulum_swing_skipped_when_it_would_cover_the_snake() {
    let mut game = pendulum_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.pendulums.clear();
    // Pivot at (10,10) pointing left: blade covers (9,10), (8,10), (7,10).
    // Rotating clockwise gives Up, whose blade would cover (10,9), (10,8),
    // (10,7) — exactly where the snake's next head (and body) is, so the
    // swing must fizzle. (Snake::new trails its body downward, so the snake
    // at (10,8) safely faces Up.)
    game.pendulums.push(Pendulum {
        pivot: Point { x: 10, y: 10 },
        dir: Direction::Left,
        len: 3,
    });
    park_snake(&mut game, Point { x: 10, y: 8 }, Direction::Up);
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 5; // tick 6: scheduled swing
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.pendulums[0].dir,
        Direction::Left,
        "a swing whose new blade would cover the snake's next head must be skipped"
    );
    assert_eq!(
        game.pendulum_swings, 0,
        "no swing may be counted when the only arm holds its angle"
    );
    assert_eq!(
        game.snake.head(),
        Point { x: 10, y: 7 },
        "the snake still makes its normal move (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the skipped swing must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_pendulum_reloc_every_30_ticks_stays_fair() {
    let mut game = pendulum_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    for tick in [29_u32, 59, 89] {
        game.state = GameState::Playing;
        park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_food = game.food;
        let relocs_before = game.pendulum_relocs;
        let count_before = game.pendulums.len();
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.pendulum_relocs > relocs_before,
            "a rehang must happen on tick {}",
            tick + 1
        );
        assert_eq!(
            game.pendulums.len(),
            count_before,
            "a rehang relocates an arm, it does not add one"
        );
        for pd in &game.pendulums {
            assert!(
                !pre_body.contains(&pd.pivot),
                "a rehang must not move a pivot onto the snake: {:?}",
                pd.pivot
            );
            assert_ne!(pd.pivot, pre_food, "a rehang must not move a pivot onto the food");
            assert!(
                !game.obstacles.contains(&pd.pivot),
                "a rehang must not move a pivot onto an obstacle: {:?}",
                pd.pivot
            );
            assert!(
                pd.pivot.x.abs_diff(pre_head.x).saturating_add(pd.pivot.y.abs_diff(pre_head.y)) >= 4
                    || pd.pivot == pre_head,
                "a rehang must keep its distance from snake heads: {:?}",
                pd.pivot
            );
            assert!(
                game.pendulum_blade_fair(pd.pivot, pd.dir, pd.len),
                "a rehang arm must have a fair blade: {:?}",
                pd.pivot
            );
        }
    }
    assert_eq!(game.pendulum_relocs, 3);
}

#[test]
fn test_pendulum_eating_food_oils_the_arms() {
    let mut game = pendulum_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.pendulums.clear();
    game.pendulums.push(Pendulum {
        pivot: Point { x: 20, y: 20 },
        dir: Direction::Up,
        len: 3,
    });
    game.food = Point { x: 11, y: 10 }; // right in front of the snake

    game.tick_counter = 0; // tick 1: eat, no scheduled swing
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.pendulum_oils, 1, "eating food must oil the pendulums");
    assert_eq!(
        game.pendulum_oiled,
        Game::PENDULUM_OIL_TICKS,
        "the oil must last PENDULUM_OIL_TICKS ticks"
    );

    // While oiled, a scheduled swing tick must not swing any arm
    park_snake(&mut game, Point { x: 12, y: 10 }, Direction::Right);
    game.tick_counter = 5; // tick 6: would be a swing tick, but the oil lasts
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.pendulum_swings, 0,
        "no arm may swing while oiled (oiled left: {})",
        game.pendulum_oiled
    );
    assert_eq!(
        game.pendulums[0].dir,
        Direction::Up,
        "the oiled arm must hold its angle"
    );
}

#[test]
fn test_pendulum_bot_survives_the_blades() {
    let mut game = pendulum_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.pendulum_blade_hit(game.snake.head()),
                "the autopilot must never end a tick on a blade cell (head: {:?})",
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
        "Autopilot should survive Pendulum mode (lives: {}, swings: {}, relocs: {}, score: {})",
        game.lives,
        game.pendulum_swings,
        game.pendulum_relocs,
        game.score
    );
}

#[test]
fn test_pendulum_persists_through_history_rewind() {
    let mut game = pendulum_game(30, 30);
    game.pendulums.clear();
    game.pendulums.push(Pendulum {
        pivot: Point { x: 12, y: 12 },
        dir: Direction::Down,
        len: 3,
    });
    game.pendulum_swings = 7;
    game.pendulum_relocs = 3;
    game.pendulum_oils = 2;
    game.pendulum_oiled = 5;
    game.save_history_state();
    game.pendulums.clear();
    game.pendulum_swings = 0;
    game.pendulum_relocs = 0;
    game.pendulum_oils = 0;
    game.pendulum_oiled = 0;

    game.rewind_time();

    assert_eq!(game.pendulum_swings, 7);
    assert_eq!(game.pendulum_relocs, 3);
    assert_eq!(game.pendulum_oils, 2);
    assert_eq!(game.pendulum_oiled, 5);
    assert_eq!(game.pendulums.len(), 1);
    assert_eq!(game.pendulums[0].pivot, Point { x: 12, y: 12 });
    assert_eq!(game.pendulums[0].dir, Direction::Down);
    assert_eq!(
        game.pendulums[0].len, 3,
        "pendulums must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_pendulum_persists_in_save_file() {
    let mut game = pendulum_game(30, 30);
    game.pendulum_swings = 9;
    game.pendulum_relocs = 4;
    game.pendulum_oils = 2;
    game.pendulum_oiled = 6;
    let path = std::env::temp_dir().join(format!(
        "pendulum_save_test_{}_{}.json",
        std::process::id(),
        11_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"pendulum_swings\":9")
            && json.contains("\"pendulum_relocs\":4")
            && json.contains("\"pendulum_oils\":2")
            && json.contains("\"pendulum_oiled\":6")
            && json.contains("\"pendulums\""),
        "SaveState JSON must contain the pendulum fields, got: {}",
        &json[..json.len().min(200)]
    );
}
