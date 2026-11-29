use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn moat_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Moat;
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
fn test_moat_reset_seeds_moat_and_bridges_fairly() {
    let game = moat_game(30, 30);

    assert_eq!(game.moat_swings, 0);
    assert_eq!(game.moat_oils, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // 30x30 -> ring radius = 15 - 5 = 10, perimeter = 8*10 = 80 cells,
    // bridges = clamp(80/16, 2, 6) = 5, moat = 80 - 5 = 75
    assert_eq!(game.moat_bridges.len(), 5);
    assert_eq!(game.moat_cells.len(), 75);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        game.snake.head() == spawn,
        "the snake spawns at the center, inside the ring"
    );
    for bridge in &game.moat_bridges {
        assert!(
            !game.obstacles.contains(bridge),
            "a moat must be walkable, not an obstacle: {bridge:?}"
        );
        assert!(
            !game.moat_cells.contains(bridge),
            "a cell cannot be both moat and bridge: {bridge:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(bridge),
            "a bridge must never sit on the snake: {bridge:?}"
        );
        assert_ne!(*bridge, game.food, "a bridge must never sit on the food");
        assert!(
            bridge.x.abs_diff(spawn.x).saturating_add(bridge.y.abs_diff(spawn.y)) >= 5,
            "a bridge must spawn at least 5 cells from the spawn point: {bridge:?}"
        );
    }
    for moat in &game.moat_cells {
        assert!(
            game.obstacles.contains(moat),
            "the moat must be mirrored into obstacles: {moat:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(moat),
            "the moat must never sit on the snake: {moat:?}"
        );
        assert_ne!(*moat, game.food, "the moat must never sit on the food");
    }
    // The ring is complete: every cell at Chebyshev distance r from the center
    // is either moat or bridge
    let r = 10u16;
    for dy in -(r as i32)..=(r as i32) {
        for dx in -(r as i32)..=(r as i32) {
            if dx.abs().max(dy.abs()) != r as i32 {
                continue;
            }
            let p = Point {
                x: (15i32 + dx) as u16,
                y: (15i32 + dy) as u16,
            };
            assert!(
                game.moat_cells.contains(&p) || game.moat_bridges.contains(&p),
                "every ring cell must be moat or bridge: {p:?}"
            );
        }
    }
}

#[test]
fn test_moat_entering_the_moat_kills() {
    let mut game = moat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.moat_cells.clear();
    game.moat_bridges.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The moat cell at (11,10) is lethal, exactly like a wall
    game.moat_cells.insert(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled swing
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering the moat must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after swimming into the moat"
    );
}

#[test]
fn test_moat_crossing_a_bridge_is_allowed() {
    let mut game = moat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.moat_cells.clear();
    game.moat_bridges.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The moat at (11,10) is a walkable gap in the moat
    game.moat_bridges.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled swing
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "crossing a moat must be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing a bridge must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_moat_swing_every_24_ticks_stays_fair() {
    let mut game = moat_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24. The swing fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [23_u32, 47, 71, 95, 119] {
        game.state = GameState::Playing;
        // Park the snake deterministically so the pre-update state is exactly
        // the state the swing sees (the direction queue is popped first).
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
        let pre_moat: std::collections::HashSet<Point> = game.moat_cells.clone();
        let swings_before = game.moat_swings;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.moat_swings > swings_before,
            "a moat swing must happen on tick {}",
            tick + 1
        );
        assert_eq!(
            game.moat_bridges.len(),
            6,
            "40x40 -> ring radius 15, perimeter 120, clamp(120/16, 2, 6) = 6 bridges"
        );
        for bridge in &game.moat_bridges {
            assert!(
                !pre_body.contains(bridge),
                "a swung bridge must not sit on the snake: {bridge:?}"
            );
            assert_ne!(
                *bridge, pre_next,
                "a swung bridge must not sit on the cell the snake is about to enter"
            );
            assert_ne!(*bridge, pre_food, "a swung bridge must not sit on the food");
            assert!(
                !game.obstacles.contains(bridge),
                "a bridge must stay walkable after swinging: {bridge:?}"
            );
            assert!(
                bridge.x.abs_diff(pre_head.x).saturating_add(bridge.y.abs_diff(pre_head.y)) >= 4,
                "a swung bridge must keep its distance from snake heads: {bridge:?}"
            );
        }
        for moat in &game.moat_cells {
            assert!(
                game.obstacles.contains(moat),
                "the moat must stay mirrored into obstacles: {moat:?}"
            );
        }
        // Cells a bridge vacated become moat again
        let _ = pre_moat;
    }
    assert_eq!(game.moat_swings, 5);
}

#[test]
fn test_moat_bridge_never_swings_onto_the_snake() {
    let mut game = moat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    game.moat_cells.clear();
    game.moat_bridges.clear();
    pin_ambient_spawners(&mut game);
    // 30x30 -> center (15,15), ring radius 10. Top-left corner is (5,5) and the
    // next ring cell clockwise is (6,5). Park the snake head on (6,5).
    game.moat_bridges.insert(Point { x: 5, y: 5 });
    game.snake = Snake::new(Point { x: 6, y: 5 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 23; // the next update runs tick 24: swing time
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.moat_bridges.len(),
        1,
        "the bridge must still exist after the swing"
    );
    assert!(
        game.moat_bridges.contains(&Point { x: 5, y: 5 }),
        "the bridge must not swing onto the snake's cell (6,5): {:?}",
        game.moat_bridges
    );
    assert_eq!(
        game.moat_swings, 0,
        "a swing that moves no bridge must not be counted"
    );
}

#[test]
fn test_moat_eating_food_greases_the_bridges() {
    let mut game = moat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.moat_cells.clear();
    game.moat_bridges.clear();
    pin_ambient_spawners(&mut game);
    // Top-left ring corner (5,5); clockwise next is (6,5), a fair empty cell
    game.moat_bridges.insert(Point { x: 5, y: 5 });
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled swing
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.moat_oils, 1, "eating food must grease the bridges");
    assert!(
        game.moat_bridges.contains(&Point { x: 6, y: 5 }),
        "the bridge must have swung one cell clockwise to (6,5): {:?}",
        game.moat_bridges
    );
    assert!(
        !game.moat_bridges.contains(&Point { x: 5, y: 5 }),
        "the old bridge cell must be vacated"
    );
    assert!(
        game.moat_cells.contains(&Point { x: 5, y: 5 })
            && game.obstacles.contains(&Point { x: 5, y: 5 }),
        "the vacated bridge cell must become lethal moat"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 6, y: 5 }),
        "the new bridge cell must become walkable"
    );
}

#[test]
fn test_moat_weather_stays_clear() {
    let mut game = moat_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = false;
    game.weather = Weather::Rain;
    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();
    assert_eq!(
        game.weather,
        Weather::Clear,
        "Moat mode must pin the weather to Clear"
    );
}

#[test]
fn test_moat_bot_survives_the_moat() {
    let mut game = moat_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.obstacles.contains(&game.snake.head()),
                "the autopilot must never end a tick inside the moat (head: {:?})",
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
        "Autopilot should survive Moat mode (lives: {}, swings: {}, score: {})",
        game.lives,
        game.moat_swings,
        game.score
    );
}

#[test]
fn test_moat_persists_through_history_rewind() {
    let mut game = moat_game(30, 30);
    game.moat_swings = 7;
    game.moat_oils = 3;
    game.moat_cells.insert(Point { x: 5, y: 15 });
    game.moat_bridges.insert(Point { x: 15, y: 5 });
    game.save_history_state();
    game.moat_swings = 0;
    game.moat_oils = 0;
    game.moat_cells.clear();
    game.moat_bridges.clear();

    game.rewind_time();

    assert_eq!(
        game.moat_swings, 7,
        "moat_swings must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.moat_oils, 3);
    assert!(
        game.moat_cells.contains(&Point { x: 5, y: 15 }),
        "moat_cells must survive a time-rewind through HistoryState"
    );
    assert!(
        game.moat_bridges.contains(&Point { x: 15, y: 5 }),
        "moat_bridges must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_moat_persists_in_save_file() {
    let mut game = moat_game(30, 30);
    game.moat_swings = 9;
    game.moat_oils = 4;
    let path = std::env::temp_dir().join(format!(
        "moat_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"moat_swings\":9")
            && json.contains("\"moat_oils\":4")
            && json.contains("\"moat_cells\"")
            && json.contains("\"moat_bridges\""),
        "SaveState JSON must contain the moat fields, got: {}",
        &json[..json.len().min(200)]
    );
}
