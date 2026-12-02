use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn frost_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Permafrost;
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

// Park the snake deterministically so the pre-update board state is exactly
// the state the permafrost logic sees.
fn park_snake(game: &mut Game, head: Point) {
    game.snake = Snake::new(head);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
}

#[test]
fn test_permafrost_reset_starts_fair_and_empty() {
    let game = frost_game(30, 30);

    assert!(game.frost_tiles.is_empty(), "no frost exists at reset");
    assert_eq!(game.frost_ring, 0);
    assert_eq!(game.frost_creeps, 0);
    assert_eq!(game.frost_thaws, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
}

#[test]
fn test_permafrost_creeps_inward_every_6_ticks() {
    let mut game = frost_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 20, y: 20 });

    // Run exactly 13 ticks: scheduled creeps fire on ticks 6 and 12. Ring 0
    // (the outermost edge band) sits inside the safe-zone margin, so it freezes
    // nothing; ring 1 is the first band that actually freezes.
    for expected_tick in 1..=13_u32 {
        game.tick_counter = expected_tick - 1;
        game.state = GameState::Playing;
        game.update();
        assert_eq!(game.tick_counter, expected_tick);
    }

    assert_eq!(game.frost_creeps, 2, "creeps on ticks 6 and 12");
    assert_eq!(game.frost_ring, 2, "the front advanced exactly two rings");
    assert!(
        !game.frost_tiles.is_empty(),
        "the first fair ring must have frozen"
    );
    // Every ring-1 cell (one cell inside the outermost playable band) that was
    // fair at freeze time must now be frost.
    for p in [
        Point { x: 1, y: 10 },
        Point { x: 38, y: 10 },
        Point { x: 10, y: 1 },
        Point { x: 10, y: 38 },
    ] {
        assert!(
            game.frost_tiles.contains(&p),
            "ring-1 cell {p:?} must be frozen after the second creep"
        );
    }
    assert_eq!(game.weather, Weather::Clear);
}

#[test]
fn test_permafrost_never_freezes_a_snake_or_entity() {
    let mut game = frost_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    // The snake starts right on the first freezable ring band and food sits
    // there too; run 12 ticks so ring 1 freezes on tick 12.
    park_snake(&mut game, Point { x: 1, y: 15 });
    game.obstacles.clear();
    game.food = Point { x: 15, y: 28 };

    for tick in 0..12_u32 {
        game.tick_counter = tick;
        game.state = GameState::Playing;
        game.update();
        keep_playing(&mut game);
        for p in &game.frost_tiles {
            assert!(
                !game.snake.body_map.contains_key(p),
                "frost must never freeze the snake: {p:?}"
            );
            assert_ne!(*p, game.food, "frost must never freeze the food");
            assert!(
                !game.mines.contains(p),
                "frost must never freeze over a mine: {p:?}"
            );
            assert!(
                game.obstacles.contains(p),
                "frost must be mirrored into obstacles: {p:?}"
            );
        }
    }
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the frost must never directly kill a snake (lives: {})",
        game.lives
    );
}

#[test]
fn test_permafrost_ring_is_capped() {
    let mut game = frost_game(21, 21);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    let center = Point { x: 10, y: 10 };
    park_snake(&mut game, center);
    // 21 / PERMAFROST_MAX_RING_FRAC = 7: the front stops at ring 7
    game.frost_ring = 7;

    game.tick_counter = 5; // the next update runs tick 6: a scheduled creep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.frost_ring, 7,
        "the frost ring must stop advancing at the cap"
    );
    assert_eq!(game.frost_creeps, 0, "a capped creep is a no-op");
    assert!(
        game.frost_tiles.is_empty(),
        "nothing may freeze once the front is capped"
    );
    assert!(
        !game.frost_tiles.contains(&center),
        "the center of the board must never freeze: {center:?}"
    );
}

#[test]
fn test_permafrost_thaws_at_tick_200() {
    let mut game = frost_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 });
    // Seed an established frost field
    game.frost_tiles.insert(Point { x: 5, y: 5 });
    game.obstacles.insert(Point { x: 5, y: 5 });
    game.frost_creeps = 4;

    game.tick_counter = 199; // the next update runs tick 200
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.frost_tiles.is_empty(),
        "all frost must melt at tick 200 of the 250-tick cycle"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 5, y: 5 }),
        "the obstacles mirror must drop the melted frost"
    );
    assert_eq!(game.frost_ring, 0, "the front restarts from the edges");
    assert_eq!(game.frost_thaws, 1, "the thaw must be counted");
}

#[test]
fn test_permafrost_eating_food_thaws_adjacent_frost() {
    let mut game = frost_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;
    // Frost right next to the food: (12,10) is Right of it and (11,9) is Up
    // of it — both must thaw — while (20,20) is far away and must stay frozen.
    game.frost_tiles.insert(Point { x: 12, y: 10 });
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.frost_tiles.insert(Point { x: 11, y: 9 });
    game.obstacles.insert(Point { x: 11, y: 9 });
    game.frost_tiles.insert(Point { x: 20, y: 20 });
    game.obstacles.insert(Point { x: 20, y: 20 });

    game.tick_counter = 1; // tick 2: no creep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert!(
        !game.frost_tiles.contains(&Point { x: 12, y: 10 }),
        "frost adjacent to the eaten cell must thaw"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 10 }),
        "the thawed frost must leave the obstacles mirror"
    );
    assert!(
        !game.frost_tiles.contains(&Point { x: 11, y: 9 }),
        "frost adjacent to the eaten cell must thaw"
    );
    assert!(
        game.frost_tiles.contains(&Point { x: 20, y: 20 }),
        "frost not adjacent to the eaten cell must stay frozen"
    );
}

#[test]
fn test_permafrost_bot_survives_the_cold() {
    let mut game = frost_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Permafrost mode (lives: {}, creeps: {}, thaws: {}, score: {})",
        game.lives,
        game.frost_creeps,
        game.frost_thaws,
        game.score
    );
}

#[test]
fn test_permafrost_persists_through_history_rewind() {
    let mut game = frost_game(30, 30);
    let mut tiles = std::collections::HashSet::new();
    tiles.insert(Point { x: 3, y: 3 });
    tiles.insert(Point { x: 26, y: 26 });
    game.frost_tiles = tiles.clone();
    game.frost_ring = 3;
    game.frost_creeps = 9;
    game.frost_thaws = 2;
    game.save_history_state();
    game.frost_tiles = std::collections::HashSet::new();
    game.frost_ring = 0;
    game.frost_creeps = 0;
    game.frost_thaws = 0;

    game.rewind_time();

    assert_eq!(
        game.frost_tiles, tiles,
        "frost_tiles must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.frost_ring, 3);
    assert_eq!(game.frost_creeps, 9);
    assert_eq!(game.frost_thaws, 2);
}

#[test]
fn test_permafrost_persists_in_save_file() {
    let mut game = frost_game(30, 30);
    game.frost_creeps = 9;
    game.frost_thaws = 2;
    game.frost_ring = 3;
    let path = std::env::temp_dir().join(format!(
        "permafrost_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"frost_creeps\":9")
            && json.contains("\"frost_thaws\":2")
            && json.contains("\"frost_ring\":3")
            && json.contains("\"frost_tiles\""),
        "SaveState JSON must contain the permafrost fields, got: {}",
        &json[..json.len().min(200)]
    );
}
