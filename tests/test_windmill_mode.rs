use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn windmill_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Windmill;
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

// Test-side copy of the blade formula: hub plus arms of length 3 (even
// parity) or 1 (odd parity) in Up/Right/Down/Left order.
fn expected_blades(hub: Point, angle: u8, width: u16, height: u16) -> Vec<Point> {
    let mut cells = vec![hub];
    let offsets: [(i16, i16); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    for (i, (dx, dy)) in offsets.iter().enumerate() {
        let len = if (i as u8).wrapping_add(angle) % 2 == 0 { 3 } else { 1 };
        for step in 1..=len {
            let nx = i32::from(hub.x) + i32::from(*dx) * i32::from(step);
            let ny = i32::from(hub.y) + i32::from(*dy) * i32::from(step);
            if nx >= 0 && ny >= 0 && nx < i32::from(width) && ny < i32::from(height) {
                cells.push(Point {
                    x: nx as u16,
                    y: ny as u16,
                });
            }
        }
    }
    cells
}

// Place the windmill deterministically and keep the blade/obstacle mirror
// exact by hand (the engine re-syncs it on the next update anyway).
fn set_windmill(game: &mut Game, hub: Point, angle: u8) {
    game.obstacles.clear();
    game.windmill_hub = Some(hub);
    game.windmill_angle = angle;
    game.windmill_frozen = 0;
    game.windmill_blades.clear();
    for c in expected_blades(hub, angle, game.width, game.height) {
        game.windmill_blades.insert(c);
        game.obstacles.insert(c);
    }
}

fn reach_for(hub: Point, width: u16, height: u16) -> Vec<Point> {
    let mut cells = expected_blades(hub, 0, width, height);
    for p in expected_blades(hub, 1, width, height) {
        if !cells.contains(&p) {
            cells.push(p);
        }
    }
    cells
}

#[test]
fn test_windmill_reset_seeds_hub_fairly() {
    let game = windmill_game(30, 30);

    assert_eq!(game.windmill_moves, 0);
    assert_eq!(game.windmill_rotations, 0);
    assert_eq!(game.windmill_oils, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let hub = game.windmill_hub.expect("a windmill hub must be seeded at reset");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        hub.x.abs_diff(spawn.x).saturating_add(hub.y.abs_diff(spawn.y)) >= 5,
        "the hub must spawn at least 5 cells from the spawn point: {hub:?}"
    );
    // The blade set must match the hub/angle and be mirrored into obstacles
    let expected = expected_blades(hub, game.windmill_angle, 30, 30);
    assert_eq!(game.windmill_blades.len(), expected.len());
    for cell in &expected {
        assert!(
            game.windmill_blades.contains(cell),
            "blade cell missing from windmill_blades: {cell:?}"
        );
        assert!(
            game.obstacles.contains(cell),
            "every blade cell must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "a blade must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "a blade must never sit on the food");
    }
}

#[test]
fn test_windmill_blades_rotate_every_tick() {
    let mut game = windmill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.auto_pilot = false;
    set_windmill(&mut game, Point { x: 30, y: 30 }, 0);
    game.food = Point { x: 5, y: 5 };

    let mut seen_angles = Vec::new();
    let mut prev_blades: Option<std::collections::HashSet<Point>> = None;
    for i in 0..6_u32 {
        game.state = GameState::Playing;
        // Park the snake far away from the windmill so no rotation is skipped
        game.snake = Snake::new(Point { x: 5, y: 20 + i as u16 });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right);
        game.food = Point { x: 35, y: 5 };
        game.tick_counter = i; // ticks 1..6: no scheduled relocation (24)
        let rotations_before = game.windmill_rotations;
        game.update();
        assert_eq!(
            game.windmill_rotations,
            rotations_before + 1,
            "the blades must turn 90 degrees every tick (tick {})",
            i + 1
        );
        seen_angles.push(game.windmill_angle);
        let blades: std::collections::HashSet<Point> = game.windmill_blades.iter().copied().collect();
        for b in &blades {
            assert!(
                game.obstacles.contains(b),
                "blade mirror must stay exact: {b:?}"
            );
            assert!(
                !game.snake.body_map.contains_key(b),
                "a blade must never sweep onto the snake: {b:?}"
            );
        }
        if let Some(prev) = &prev_blades {
            assert_ne!(
                &blades, prev,
                "a quarter-turn must change the blade cells (tick {})",
                i + 1
            );
        }
        prev_blades = Some(blades);
    }
    assert_eq!(
        seen_angles,
        vec![1, 2, 3, 0, 1, 2],
        "the angle must advance mod 4 every tick"
    );
}

#[test]
fn test_windmill_rotation_never_sweeps_a_snake() {
    let mut game = windmill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    pin_ambient_spawners(&mut game);
    game.auto_pilot = false;
    // Hub reach spans the plus shape of radius 3 around (20,20); park the
    // snake right next to it so some turns would sweep onto it.
    set_windmill(&mut game, Point { x: 20, y: 20 }, 0);
    game.food = Point { x: 35, y: 35 };

    for i in 0..8_u32 {
        game.state = GameState::Playing;
        game.snake = Snake::new(Point { x: 20, y: 24 }); // just below the reach
        game.snake.direction = Direction::Up;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Up);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = i;
        let next_head =
            snake_game::game::Game::calculate_next_head_dir(Point { x: 20, y: 24 }, Direction::Up);
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        game.update();
        for b in &game.windmill_blades {
            assert!(
                !pre_body.contains(b) && *b != next_head,
                "a blade must never land on the snake or the cell it is about to enter: {b:?}"
            );
        }
    }
}

#[test]
fn test_windmill_relocates_every_24_ticks_stays_fair() {
    let mut game = windmill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    for tick in [23_u32, 47, 71, 95, 119] {
        game.state = GameState::Playing;
        game.snake = Snake::new(Point { x: 8, y: 8 });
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
        let moves_before = game.windmill_moves;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.windmill_moves > moves_before,
            "the windmill must relocate on tick {}",
            tick + 1
        );
        let hub = game.windmill_hub.expect("a hub must exist after relocation");
        for c in reach_for(hub, game.width, game.height) {
            assert!(
                !pre_body.contains(&c),
                "the new windmill reach must not sit on the snake: {c:?}"
            );
            assert_ne!(
                c, pre_next,
                "the new windmill reach must not sit on the cell the snake is about to enter"
            );
            assert_ne!(c, pre_food, "the new windmill reach must not sit on the food");
            assert!(
                c.x.abs_diff(pre_head.x).saturating_add(c.y.abs_diff(pre_head.y)) >= 5,
                "the new windmill reach must keep its distance from the snake head: {c:?}"
            );
        }
        // Mirror exact after relocation
        let expected = expected_blades(hub, game.windmill_angle, game.width, game.height);
        for cell in &expected {
            assert!(game.windmill_blades.contains(cell));
            assert!(game.obstacles.contains(cell));
        }
    }
    assert_eq!(game.windmill_moves, 5);
}

#[test]
fn test_windmill_entering_a_blade_kills() {
    let mut game = windmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    // Hub at (15,15) is a blade at every angle; drive straight into it
    set_windmill(&mut game, Point { x: 15, y: 15 }, 0);
    game.snake = Snake::new(Point { x: 14, y: 15 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no relocation
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "driving into a windmill blade must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a blade"
    );
}

#[test]
fn test_windmill_eating_food_oils_the_gears() {
    let mut game = windmill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    set_windmill(&mut game, Point { x: 22, y: 22 }, 0);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no relocation
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.windmill_oils, 1,
        "eating food must oil the windmill once"
    );
    assert!(
        game.windmill_frozen > 0,
        "eating food must freeze the blades (frozen: {})",
        game.windmill_frozen
    );

    // While frozen the blades must not turn
    let frozen = game.windmill_frozen;
    let rotations = game.windmill_rotations;
    let angle = game.windmill_angle;
    for i in 0..frozen {
        game.state = GameState::Playing;
        game.snake = Snake::new(Point { x: 10, y: 12 + i as u16 });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right);
        game.food = Point { x: 25, y: 25 };
        game.tick_counter = i + 1;
        game.update();
        assert_eq!(
            game.windmill_angle, angle,
            "the blades must stay put while oiled (tick {})",
            i + 2
        );
        assert_eq!(game.windmill_rotations, rotations);
        assert_eq!(game.windmill_frozen, frozen - 1 - i);
    }
}

#[test]
fn test_windmill_bot_survives_the_blades() {
    let mut game = windmill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    // Fully deterministic board: fixed hub far from the spawn, no random
    // obstacles, ambient spawners pinned.
    pin_ambient_spawners(&mut game);
    game.obstacles.clear();
    set_windmill(&mut game, Point { x: 30, y: 30 }, 0);
    game.food = Point { x: 8, y: 8 };
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.windmill_blades.contains(&game.snake.head()),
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
        "Autopilot should survive Windmill mode (lives: {}, turns: {}, moves: {}, score: {})",
        game.lives,
        game.windmill_rotations,
        game.windmill_moves,
        game.score
    );
}

#[test]
fn test_windmill_persists_through_history_rewind() {
    let mut game = windmill_game(30, 30);
    game.windmill_hub = Some(Point { x: 12, y: 12 });
    game.windmill_angle = 3;
    game.windmill_frozen = 2;
    game.windmill_rotations = 7;
    game.windmill_moves = 3;
    game.windmill_oils = 1;
    game.windmill_blades.clear();
    game.windmill_blades.insert(Point { x: 12, y: 12 });
    game.save_history_state();
    game.windmill_hub = None;
    game.windmill_angle = 0;
    game.windmill_frozen = 0;
    game.windmill_rotations = 0;
    game.windmill_moves = 0;
    game.windmill_oils = 0;
    game.windmill_blades.clear();

    game.rewind_time();

    assert_eq!(
        game.windmill_hub,
        Some(Point { x: 12, y: 12 }),
        "windmill_hub must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.windmill_angle, 3);
    assert_eq!(game.windmill_frozen, 2);
    assert_eq!(game.windmill_rotations, 7);
    assert_eq!(game.windmill_moves, 3);
    assert_eq!(game.windmill_oils, 1);
    assert!(
        game.windmill_blades.contains(&Point { x: 12, y: 12 }),
        "windmill_blades must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_windmill_persists_in_save_file() {
    let mut game = windmill_game(30, 30);
    game.windmill_hub = Some(Point { x: 12, y: 9 });
    game.windmill_rotations = 9;
    game.windmill_moves = 4;
    game.windmill_oils = 2;
    let path = std::env::temp_dir().join(format!(
        "windmill_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"windmill_rotations\":9")
            && json.contains("\"windmill_moves\":4")
            && json.contains("\"windmill_oils\":2")
            && json.contains("\"windmill_hub\"")
            && json.contains("\"windmill_blades\""),
        "SaveState JSON must contain the windmill fields, got: {}",
        &json[..json.len().min(200)]
    );
}
