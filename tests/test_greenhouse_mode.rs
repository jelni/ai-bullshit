use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn greenhouse_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Greenhouse;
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
fn test_greenhouse_reset_seeds_vine_patches_fairly() {
    let game = greenhouse_game(30, 30);

    assert_eq!(
        game.vine_seeds,
        Game::GREENHOUSE_SEEDS,
        "reset must seed GREENHOUSE_SEEDS vine patches"
    );
    assert_eq!(game.vine_cells.len(), Game::GREENHOUSE_SEEDS as usize);
    assert_eq!(game.vine_grows, 0);
    assert_eq!(game.vine_overgrowths, 0);
    assert_eq!(game.vine_calms, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert!(
        !game.vine_sprouts.is_empty(),
        "the first ring of sprouts must be telegraphed at reset"
    );
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for cell in &game.vine_cells {
        assert!(
            game.obstacles.contains(cell),
            "a grown vine must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "a vine must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "a vine must never sit on the food");
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y)) >= 5,
            "a seeded vine must keep its distance from the spawn: {cell:?}"
        );
    }
    for sprout in &game.vine_sprouts {
        assert!(
            !game.obstacles.contains(sprout),
            "a sprout must not be an obstacle yet: {sprout:?}"
        );
        assert!(
            !game.vine_cells.contains(sprout),
            "a sprout must not already be a vine: {sprout:?}"
        );
    }
}

#[test]
fn test_greenhouse_sprouts_are_walkable_until_grown() {
    let mut game = greenhouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_cells.clear();
    game.vine_sprouts.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    // The cell ahead is telegraphed: walkable this tick (tick 1 is no growth tick)
    game.vine_sprouts.insert(Point { x: 11, y: 10 });

    game.tick_counter = 0; // tick 1: 1 % GREENHOUSE_GROW_TICKS != 0
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "a telegraphed sprout is walkable until it grows (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing a telegraphed sprout must never kill (lives: {})",
        game.lives
    );
    assert!(
        !game.obstacles.contains(&Point { x: 11, y: 10 }),
        "a sprout is not an obstacle yet"
    );
}

#[test]
fn test_greenhouse_entering_a_grown_vine_kills() {
    let mut game = greenhouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_cells.clear();
    game.vine_sprouts.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10);
    // The cell ahead is a grown vine, mirrored into obstacles: a wall hit
    game.vine_cells.insert(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });

    game.tick_counter = 0; // tick 1: no growth
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a grown vine must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a vine"
    );
}

#[test]
fn test_greenhouse_scheduled_growth_converts_fair_sprouts_only() {
    let mut game = greenhouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_cells.clear();
    game.vine_sprouts.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10); // next head is (11,10)
    game.vine_cells.insert(Point { x: 19, y: 20 });
    game.obstacles.insert(Point { x: 19, y: 20 });
    // (20,20) is a fair sprout next to the vine; (11,10) sits on the cell the
    // snake is about to enter and (10,10) on the snake itself: both must wither
    game.vine_sprouts.insert(Point { x: 20, y: 20 });
    game.vine_sprouts.insert(Point { x: 11, y: 10 });
    game.vine_sprouts.insert(Point { x: 10, y: 10 });

    game.tick_counter = 7; // update() runs tick 8: 8 % GREENHOUSE_GROW_TICKS == 0
    game.update();

    assert_eq!(game.tick_counter, 8);
    assert!(
        game.vine_cells.contains(&Point { x: 20, y: 20 }),
        "the fair sprout must grow into a vine"
    );
    assert!(
        game.obstacles.contains(&Point { x: 20, y: 20 }),
        "the grown vine must be mirrored into obstacles"
    );
    assert!(
        !game.vine_cells.contains(&Point { x: 11, y: 10 })
            && !game.vine_cells.contains(&Point { x: 10, y: 10 }),
        "growth must never land on the cell a snake is about to enter or on a snake"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 11, y: 10 })
            && !game.obstacles.contains(&Point { x: 10, y: 10 }),
        "the spared sprouts must not become obstacles"
    );
    assert_eq!(game.vine_grows, 1, "one scheduled growth event");
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the growth must never cheap-kill (lives: {})",
        game.lives
    );
    // A fresh ring of sprouts is telegraphed around the grown vines
    assert!(
        !game.vine_sprouts.is_empty(),
        "a fresh ring of sprouts must be telegraphed after growth"
    );
}

#[test]
fn test_greenhouse_growth_never_lands_on_snake_or_next_head_across_ticks() {
    let mut game = greenhouse_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.vine_cells.clear();
    game.vine_sprouts.clear();
    game.obstacles.clear();
    game.auto_pilot = false;
    game.vine_cells.insert(Point { x: 25, y: 25 });
    game.obstacles.insert(Point { x: 25, y: 25 });
    game.vine_sprouts.insert(Point { x: 26, y: 25 });

    for tick in [7_u32, 15, 23, 31, 39, 47] {
        game.state = GameState::Playing;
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
        let grows_before = game.vine_grows;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.vine_grows > grows_before,
            "a growth event must fire on tick {}",
            tick + 1
        );
        for cell in &game.vine_cells {
            assert!(
                !pre_body.contains(cell),
                "a grown vine must not sit on the snake: {cell:?}"
            );
            assert_ne!(
                *cell, pre_next,
                "a grown vine must not sit on the cell the snake was about to enter"
            );
            assert_ne!(*cell, game.food, "a grown vine must not sit on the food");
        }
    }
}

#[test]
fn test_greenhouse_tick_200_of_cycle_prunes_the_vines() {
    let mut game = greenhouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_cells.clear();
    game.vine_sprouts.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.vine_cells.insert(Point { x: 20, y: 20 });
    game.obstacles.insert(Point { x: 20, y: 20 });
    game.vine_cells.insert(Point { x: 21, y: 20 });
    game.obstacles.insert(Point { x: 21, y: 20 });
    game.vine_sprouts.insert(Point { x: 22, y: 20 });

    game.tick_counter = 199; // update() runs tick 200: 200 % 250 == 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(
        game.vine_cells.len(),
        1,
        "the prune must cut the vines back to one fresh patch"
    );
    assert!(
        !game.vine_sprouts.contains(&Point { x: 22, y: 20 }),
        "the old sprouts must be cleared by the prune"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 20, y: 20 })
            && !game.obstacles.contains(&Point { x: 21, y: 20 }),
        "the prune must remove the old vines from obstacles"
    );
    assert_eq!(game.vine_calms, 1, "the prune must be counted");
    for cell in &game.vine_cells {
        assert!(
            game.obstacles.contains(cell),
            "the fresh patch must be mirrored into obstacles: {cell:?}"
        );
    }
}

#[test]
fn test_greenhouse_eating_food_triggers_overgrowth() {
    let mut game = greenhouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_cells.clear();
    game.vine_sprouts.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 }; // the snake eats this tick
    game.vine_cells.insert(Point { x: 19, y: 20 });
    game.obstacles.insert(Point { x: 19, y: 20 });
    game.vine_sprouts.insert(Point { x: 20, y: 20 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled growth, only the food hook
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.vine_overgrowths, 1,
        "eating food must trigger one overgrowth event"
    );
    assert!(
        game.vine_cells.contains(&Point { x: 20, y: 20 }),
        "the telegraphed sprout must overgrow into a vine immediately"
    );
    assert!(
        game.obstacles.contains(&Point { x: 20, y: 20 }),
        "the overgrown vine must be mirrored into obstacles"
    );
}

#[test]
fn test_greenhouse_bot_survives_the_overgrowth() {
    let mut game = greenhouse_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.vine_cells.contains(&head),
                "the autopilot must never stand on a grown vine (head: {head:?})"
            );
            assert!(
                !game.vine_sprouts.contains(&head),
                "the autopilot must never stand on a telegraphed sprout (head: {head:?})"
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Greenhouse (lives: {}, vines: {}, grows: {}, score: {})",
        game.lives,
        game.vine_cells.len(),
        game.vine_grows,
        game.score
    );
}

#[test]
fn test_greenhouse_persists_through_history_rewind() {
    let mut game = greenhouse_game(30, 30);
    game.vine_seeds = 3;
    game.vine_grows = 7;
    game.vine_overgrowths = 2;
    game.vine_calms = 1;
    game.vine_cells.clear();
    game.vine_cells.insert(Point { x: 12, y: 12 });
    game.vine_sprouts.clear();
    game.vine_sprouts.insert(Point { x: 13, y: 12 });
    game.save_history_state();
    game.vine_seeds = 0;
    game.vine_grows = 0;
    game.vine_overgrowths = 0;
    game.vine_calms = 0;
    game.vine_cells.clear();
    game.vine_sprouts.clear();

    game.rewind_time();

    assert_eq!(
        game.vine_seeds, 3,
        "vine_seeds must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.vine_grows, 7);
    assert_eq!(game.vine_overgrowths, 2);
    assert_eq!(game.vine_calms, 1);
    assert!(
        game.vine_cells.contains(&Point { x: 12, y: 12 }),
        "vine_cells must survive a time-rewind through HistoryState"
    );
    assert!(
        game.vine_sprouts.contains(&Point { x: 13, y: 12 }),
        "vine_sprouts must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_greenhouse_persists_in_save_file() {
    let mut game = greenhouse_game(30, 30);
    game.vine_seeds = 3;
    game.vine_grows = 7;
    game.vine_overgrowths = 2;
    game.vine_calms = 1;
    let path = std::env::temp_dir().join(format!(
        "greenhouse_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"vine_seeds\":3")
            && json.contains("\"vine_grows\":7")
            && json.contains("\"vine_overgrowths\":2")
            && json.contains("\"vine_calms\":1")
            && json.contains("\"vine_cells\"")
            && json.contains("\"vine_sprouts\""),
        "SaveState JSON must contain the greenhouse fields, got: {}",
        &json[..json.len().min(200)]
    );
}
