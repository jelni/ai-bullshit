use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn vault_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Vault;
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
fn test_vault_reset_seeds_doors_and_keys_fairly() {
    let game = vault_game(30, 30);

    assert_eq!(game.vault_unlocks, 0);
    assert_eq!(game.vault_reseals, 0);
    assert_eq!(game.vault_picks, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // doors = clamp(30*30/100, 3, 6) = 6, keys = clamp(30*30/150, 2, 4) = 4
    assert_eq!(game.vault_doors.len(), 6);
    assert_eq!(game.vault_keys.len(), 4);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for door in &game.vault_doors {
        assert!(
            game.obstacles.contains(door),
            "a sealed door must be mirrored into obstacles: {door:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(door),
            "a door must never sit on the snake: {door:?}"
        );
        assert_ne!(*door, game.food, "a door must never sit on the food");
        assert!(
            door.x.abs_diff(spawn.x).saturating_add(door.y.abs_diff(spawn.y)) >= 5,
            "a door must spawn at least 5 cells from the spawn point: {door:?}"
        );
    }
    for key in &game.vault_keys {
        assert!(
            !game.obstacles.contains(key),
            "a key must never sit on an obstacle/door: {key:?}"
        );
        assert!(
            !game.vault_doors.contains(key),
            "a key must never sit on a door: {key:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(key),
            "a key must never sit on the snake: {key:?}"
        );
        assert_ne!(*key, game.food, "a key must never sit on the food");
        assert!(
            key.x.abs_diff(spawn.x).saturating_add(key.y.abs_diff(spawn.y)) >= 4,
            "a key must spawn at least 4 cells from the spawn point: {key:?}"
        );
    }
}

#[test]
fn test_vault_door_is_a_wall() {
    let mut game = vault_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vault_doors.clear();
    game.vault_keys.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // A sealed door at (11,10): driving into it is a wall hit
    game.vault_doors.insert(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reseal, no reset
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "driving into a sealed door must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a sealed door"
    );
}

#[test]
fn test_vault_key_pickup_unlocks_nearest_door() {
    let mut game = vault_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vault_doors.clear();
    game.vault_keys.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The key at (11,10) is right in front of the snake
    game.vault_keys.insert(Point { x: 11, y: 10 });
    // Two doors: the near one at (12,10) must be the one dissolved
    game.vault_doors.insert(Point { x: 12, y: 10 });
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.vault_doors.insert(Point { x: 20, y: 20 });
    game.obstacles.insert(Point { x: 20, y: 20 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reseal, no reset
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "the snake should have stepped onto the key (head: {:?})",
        game.snake.head()
    );
    assert!(
        !game.vault_keys.contains(&Point { x: 11, y: 10 }),
        "the key must be consumed on pickup"
    );
    assert_eq!(game.vault_unlocks, 1, "one door must have been unlocked");
    assert!(
        !game.vault_doors.contains(&Point { x: 12, y: 10 })
            && !game.obstacles.contains(&Point { x: 12, y: 10 }),
        "the nearest door must be dissolved from both vault_doors and obstacles"
    );
    assert!(
        game.vault_doors.contains(&Point { x: 20, y: 20 }),
        "the far door must remain sealed"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "picking up a key must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_vault_reseal_every_12_ticks_stays_fair() {
    let mut game = vault_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 11 makes the next update run
    // tick 12. The reseal fires in that tick, so fairness is checked against
    // the pre-update board state.
    for tick in [11_u32, 23, 35, 47, 59] {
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
        let pre_food = game.food;
        let pre_keys: std::collections::HashSet<Point> = game.vault_keys.clone();
        let pre_doors: std::collections::HashSet<Point> = game.vault_doors.clone();
        let pre_obstacles: std::collections::HashSet<Point> = game.obstacles.clone();
        let reseals_before = game.vault_reseals;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.vault_reseals > reseals_before,
            "a vault reseal must happen on tick {}",
            tick + 1
        );
        for door in &game.vault_doors {
            assert!(
                game.obstacles.contains(door),
                "a sealed door must stay mirrored into obstacles: {door:?}"
            );
            if !pre_doors.contains(door) {
                assert!(
                    !pre_obstacles.contains(door),
                    "a freshly resealed door must land on a previously free cell: {door:?}"
                );
            }
            assert!(
                !pre_body.contains(door),
                "a resealed door must not sit on the snake: {door:?}"
            );
            assert_ne!(
                *door, pre_next,
                "a resealed door must not sit on the cell the snake is about to enter"
            );
            assert_ne!(*door, pre_food, "a resealed door must not sit on the food");
            assert!(
                !pre_keys.contains(door),
                "a resealed door must not sit on a key: {door:?}"
            );
            assert!(
                door.x.abs_diff(pre_head.x).saturating_add(door.y.abs_diff(pre_head.y)) >= 4,
                "a resealed door must keep its distance from snake heads: {door:?}"
            );
        }
    }
    assert_eq!(game.vault_reseals, 5);
}

#[test]
fn test_vault_tick_200_unlocks_everything() {
    let mut game = vault_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    assert!(!game.vault_doors.is_empty(), "reset must seed some doors");
    let pre_doors: std::collections::HashSet<Point> = game.vault_doors.clone();

    game.state = GameState::Playing;
    game.tick_counter = 199; // the next update runs tick 200 of the 250-tick cycle
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.vault_doors.is_empty(),
        "at tick 200 of the cycle every door must unlock"
    );
    for door in &pre_doors {
        assert!(
            !game.obstacles.contains(door),
            "an unlocked door must also leave obstacles: {door:?}"
        );
    }
}

#[test]
fn test_vault_eating_food_picks_adjacent_locks() {
    let mut game = vault_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vault_doors.clear();
    game.vault_keys.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    // A door adjacent to the eaten cell, and one far away that must survive
    game.vault_doors.insert(Point { x: 11, y: 11 });
    game.obstacles.insert(Point { x: 11, y: 11 });
    game.vault_doors.insert(Point { x: 20, y: 20 });
    game.obstacles.insert(Point { x: 20, y: 20 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no reseal, no reset
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.vault_picks, 1, "eating food must pick one adjacent lock");
    assert!(
        !game.vault_doors.contains(&Point { x: 11, y: 11 })
            && !game.obstacles.contains(&Point { x: 11, y: 11 }),
        "the adjacent door must be dissolved from both vault_doors and obstacles"
    );
    assert!(
        game.vault_doors.contains(&Point { x: 20, y: 20 }),
        "the far door must remain sealed"
    );
}

#[test]
fn test_vault_bot_survives_the_vault() {
    let mut game = vault_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive the Vault (lives: {}, reseals: {}, score: {})",
        game.lives,
        game.vault_reseals,
        game.score
    );
}

#[test]
fn test_vault_persists_through_history_rewind() {
    let mut game = vault_game(30, 30);
    game.vault_unlocks = 7;
    game.vault_reseals = 3;
    game.vault_picks = 5;
    game.vault_doors.insert(Point { x: 12, y: 12 });
    game.vault_keys.insert(Point { x: 6, y: 6 });
    game.save_history_state();
    game.vault_unlocks = 0;
    game.vault_reseals = 0;
    game.vault_picks = 0;
    game.vault_doors.clear();
    game.vault_keys.clear();

    game.rewind_time();

    assert_eq!(
        game.vault_unlocks, 7,
        "vault_unlocks must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.vault_reseals, 3);
    assert_eq!(game.vault_picks, 5);
    assert!(
        game.vault_doors.contains(&Point { x: 12, y: 12 }),
        "vault_doors must survive a time-rewind through HistoryState"
    );
    assert!(
        game.vault_keys.contains(&Point { x: 6, y: 6 }),
        "vault_keys must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_vault_persists_in_save_file() {
    let mut game = vault_game(30, 30);
    game.vault_unlocks = 9;
    game.vault_reseals = 4;
    game.vault_picks = 2;
    let path = std::env::temp_dir().join(format!(
        "vault_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"vault_unlocks\":9")
            && json.contains("\"vault_reseals\":4")
            && json.contains("\"vault_picks\":2")
            && json.contains("\"vault_doors\"")
            && json.contains("\"vault_keys\""),
        "SaveState JSON must contain the vault fields, got: {}",
        &json[..json.len().min(200)]
    );
}
