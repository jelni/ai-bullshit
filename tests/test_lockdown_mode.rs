use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn lockdown_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Lockdown;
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

fn park_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point { x, y });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: game.width - 3, y: game.height - 3 };
    game.auto_pilot = false;
    game.state = GameState::Playing;
}

#[test]
fn test_lockdown_reset_seeds_one_telegraphed_sector_fairly() {
    let game = lockdown_game(30, 30);

    assert_eq!(game.lockdown_sectors, 1, "reset must seed one sector");
    assert_eq!(game.lockdown_locks, 0);
    assert_eq!(game.lockdown_lifts, 0);
    assert_eq!(game.lockdown_breaches, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert!(game.lockdown_sealed.is_empty(), "nothing is sealed at reset");
    // A sector is LOCKDOWN_SECTOR_W x LOCKDOWN_SECTOR_H = 4x4 = 16 cells
    assert_eq!(game.lockdown_warnings.len(), 16);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for (cell, ticks) in &game.lockdown_warnings {
        assert_eq!(*ticks, 6, "a seeded warning starts at LOCKDOWN_WARN_TICKS");
        assert!(
            !game.obstacles.contains(cell),
            "a warning must never sit on an obstacle: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "a warning must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "a warning must never sit on the food");
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y)) >= 2,
            "the seeded sector must keep its distance from the spawn: {cell:?}"
        );
    }
}

#[test]
fn test_lockdown_warned_cells_are_walkable_until_sealed() {
    let mut game = lockdown_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    // The cell ahead is telegraphed with plenty of warning time left: walkable
    game.lockdown_warnings.insert(Point { x: 11, y: 10 }, 5);

    game.tick_counter = 0; // tick 1: no scheduled quarantine, no seal
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "a telegraphed cell is walkable until it seals (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing a telegraphed cell must never kill (lives: {})",
        game.lives
    );
    assert!(
        !game.obstacles.contains(&Point { x: 11, y: 10 }),
        "a warned cell is not an obstacle yet"
    );
}

#[test]
fn test_lockdown_entering_a_sealed_cell_kills() {
    let mut game = lockdown_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10);
    // The cell ahead is sealed and mirrored into obstacles: a wall hit
    game.lockdown_sealed.insert(Point { x: 11, y: 10 }, 18);
    game.obstacles.insert(Point { x: 11, y: 10 });

    game.tick_counter = 0; // tick 1: no scheduled quarantine
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a sealed cell must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a sealed sector"
    );
}

#[test]
fn test_lockdown_warnings_seal_into_obstacles_then_lift() {
    let mut game = lockdown_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    game.lockdown_sectors = 0;
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    // One warning expires this tick (tick 1) and must seal
    game.lockdown_warnings.insert(Point { x: 20, y: 20 }, 1);

    game.tick_counter = 0; // update() runs tick 1
    game.update();

    assert_eq!(game.tick_counter, 1);
    assert!(
        !game.lockdown_warnings.contains_key(&Point { x: 20, y: 20 }),
        "the expired warning must leave the warning set"
    );
    assert_eq!(
        game.lockdown_sealed.get(&Point { x: 20, y: 20 }),
        Some(&Game::LOCKDOWN_SEAL_TICKS),
        "the expired warning must seal for LOCKDOWN_SEAL_TICKS"
    );
    assert!(
        game.obstacles.contains(&Point { x: 20, y: 20 }),
        "a sealed cell must be mirrored into obstacles"
    );
    assert_eq!(game.lockdown_locks, 1, "one cell sealed");

    // Now let the seal expire: tick 2 decrements the sealed timer to 17, so set
    // it to 1 first and run tick 2 -> lifts
    game.lockdown_sealed.insert(Point { x: 20, y: 20 }, 1);
    game.tick_counter = 1; // update() runs tick 2
    game.update();

    assert!(
        !game.lockdown_sealed.contains_key(&Point { x: 20, y: 20 }),
        "the expired seal must lift"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 20, y: 20 }),
        "a lifted cell must leave obstacles"
    );
    assert_eq!(game.lockdown_lifts, 1, "one cell lifted");
}

#[test]
fn test_lockdown_seal_never_lands_on_snake_or_next_head() {
    let mut game = lockdown_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    game.lockdown_sectors = 0;
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10); // next head is (11,10)
    // Warnings expire this tick, but one sits on the cell the snake is about to
    // enter and one on the snake's head: the seal must spare both
    game.lockdown_warnings.insert(Point { x: 11, y: 10 }, 1);
    game.lockdown_warnings.insert(Point { x: 10, y: 10 }, 1);
    game.lockdown_warnings.insert(Point { x: 20, y: 20 }, 1);

    game.tick_counter = 0; // update() runs tick 1
    game.update();

    assert!(
        !game.lockdown_sealed.contains_key(&Point { x: 11, y: 10 }),
        "a seal must never land on the cell a snake is about to enter"
    );
    assert!(
        !game.lockdown_sealed.contains_key(&Point { x: 10, y: 10 }),
        "a seal must never land on a snake"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 11, y: 10 })
            && !game.obstacles.contains(&Point { x: 10, y: 10 }),
        "the spared cells must not become obstacles"
    );
    assert_eq!(
        game.lockdown_sealed.get(&Point { x: 20, y: 20 }),
        Some(&Game::LOCKDOWN_SEAL_TICKS),
        "the fair cell must still seal"
    );
    assert_eq!(game.lockdown_locks, 1, "only the fair cell sealed");
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the seal must never cheap-kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_lockdown_schedules_a_sector_every_12_ticks_staying_fair() {
    let mut game = lockdown_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    game.lockdown_sectors = 0;
    game.auto_pilot = false;

    // update() increments tick_counter first, so 11 makes the next update run
    // tick 12, where the scheduled quarantine fires.
    for tick in [11_u32, 23, 35, 47, 59] {
        game.state = GameState::Playing;
        // Park the snake deterministically so the pre-update state is exactly
        // the state the quarantine sees (the direction queue is popped first).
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
        let sectors_before = game.lockdown_sectors;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.lockdown_sectors > sectors_before,
            "a quarantine sector must be scheduled on tick {}",
            tick + 1
        );
        for cell in game.lockdown_warnings.keys() {
            assert!(
                !pre_obstacles.contains(cell),
                "a quarantined cell must not sit on an obstacle: {cell:?}"
            );
            assert!(
                !pre_body.contains(cell),
                "a quarantined cell must not sit on the snake: {cell:?}"
            );
            assert_ne!(
                *cell, pre_next,
                "a quarantined cell must not sit on the cell the snake is about to enter"
            );
            assert_ne!(*cell, pre_food, "a quarantined cell must not sit on the food");
        }
    }
    assert_eq!(game.lockdown_sectors, 5);
    // 5 scheduled sectors of 16 cells each, capped well below the 40x40 cap (192)
    assert_eq!(game.lockdown_warnings.len(), 5 * 16);
}

#[test]
fn test_lockdown_tick_200_of_cycle_lifts_everything() {
    let mut game = lockdown_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.lockdown_warnings.insert(Point { x: 20, y: 20 }, 3);
    game.lockdown_warnings.insert(Point { x: 21, y: 20 }, 3);
    game.lockdown_sealed.insert(Point { x: 25, y: 25 }, 9);
    game.obstacles.insert(Point { x: 25, y: 25 });
    let lifts_before = game.lockdown_lifts;

    game.tick_counter = 199; // update() runs tick 200: 200 % 250 == 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.lockdown_warnings.is_empty(),
        "the cycle lift must clear all warnings"
    );
    assert!(
        game.lockdown_sealed.is_empty(),
        "the cycle lift must clear all seals"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 25, y: 25 }),
        "the cycle lift must remove sealed cells from obstacles"
    );
    assert_eq!(
        game.lockdown_lifts,
        lifts_before + 3,
        "the cycle lift must count all lifted cells"
    );
}

#[test]
fn test_lockdown_eating_food_breaches_adjacent_cells() {
    let mut game = lockdown_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 }; // the snake eats this tick
    game.lockdown_warnings.insert(Point { x: 11, y: 11 }, 4); // below the eaten cell
    game.lockdown_sealed.insert(Point { x: 12, y: 10 }, 18); // right of the eaten cell
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled quarantine
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.lockdown_breaches, 2,
        "eating food must breach both adjacent lockdown cells"
    );
    assert!(
        !game.lockdown_warnings.contains_key(&Point { x: 11, y: 11 }),
        "the breached warning must be gone"
    );
    assert!(
        !game.lockdown_sealed.contains_key(&Point { x: 12, y: 10 }),
        "the breached seal must be gone"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 10 }),
        "the breached seal must leave obstacles"
    );
}

#[test]
fn test_lockdown_bot_survives_the_quarantine() {
    let mut game = lockdown_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.lockdown_sealed.contains_key(&head),
                "the autopilot must never stand on a sealed cell (head: {head:?})"
            );
            assert!(
                !game.lockdown_warnings.contains_key(&head),
                "the autopilot must never stand on a telegraphed cell (head: {head:?})"
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Lockdown (lives: {}, sectors: {}, locks: {}, score: {})",
        game.lives,
        game.lockdown_sectors,
        game.lockdown_locks,
        game.score
    );
}

#[test]
fn test_lockdown_persists_through_history_rewind() {
    let mut game = lockdown_game(30, 30);
    game.lockdown_sectors = 7;
    game.lockdown_locks = 16;
    game.lockdown_lifts = 3;
    game.lockdown_breaches = 2;
    game.lockdown_warnings.insert(Point { x: 12, y: 12 }, 5);
    game.lockdown_sealed.insert(Point { x: 14, y: 12 }, 9);
    game.save_history_state();
    game.lockdown_sectors = 0;
    game.lockdown_locks = 0;
    game.lockdown_lifts = 0;
    game.lockdown_breaches = 0;
    game.lockdown_warnings.clear();
    game.lockdown_sealed.clear();

    game.rewind_time();

    assert_eq!(
        game.lockdown_sectors, 7,
        "lockdown_sectors must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.lockdown_locks, 16);
    assert_eq!(game.lockdown_lifts, 3);
    assert_eq!(game.lockdown_breaches, 2);
    assert_eq!(
        game.lockdown_warnings.get(&Point { x: 12, y: 12 }),
        Some(&5),
        "lockdown_warnings must survive a time-rewind through HistoryState"
    );
    assert_eq!(
        game.lockdown_sealed.get(&Point { x: 14, y: 12 }),
        Some(&9),
        "lockdown_sealed must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_lockdown_persists_in_save_file() {
    let mut game = lockdown_game(30, 30);
    game.lockdown_sectors = 9;
    game.lockdown_locks = 16;
    game.lockdown_lifts = 4;
    game.lockdown_breaches = 1;
    let path = std::env::temp_dir().join(format!(
        "lockdown_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"lockdown_sectors\":9")
            && json.contains("\"lockdown_locks\":16")
            && json.contains("\"lockdown_lifts\":4")
            && json.contains("\"lockdown_breaches\":1")
            && json.contains("\"lockdown_warnings\"")
            && json.contains("\"lockdown_sealed\""),
        "SaveState JSON must contain the lockdown fields, got: {}",
        &json[..json.len().min(200)]
    );
}
