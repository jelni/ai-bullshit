use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn drawbridge_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Drawbridge;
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
fn test_drawbridge_reset_seeds_plates_and_gates_fairly() {
    let game = drawbridge_game(30, 30);

    assert!(!game.drawbridge_open, "the bridge starts slammed shut");
    assert_eq!(game.drawbridge_lift, 0);
    assert_eq!(game.drawbridge_presses, 0);
    assert_eq!(game.drawbridge_toggles, 0);
    assert_eq!(game.drawbridge_lifts, 0);
    assert_eq!(game.drawbridge_saves, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    // plates = clamp(30*30/80, 3, 6) = 6, gates = clamp(30*30/50, 6, 12) = 12
    assert_eq!(game.drawbridge_plates.len(), 6);
    assert_eq!(game.drawbridge_gates.len(), 12);
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for p in game.drawbridge_plates.iter().chain(game.drawbridge_gates.iter()) {
        assert!(
            !game.obstacles.contains(p) || game.drawbridge_gates.contains(p),
            "a plate must never sit on an obstacle: {p:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(p),
            "a plate/gate must never sit on the snake: {p:?}"
        );
        assert_ne!(*p, game.food, "a plate/gate must never sit on the food");
        assert!(
            p.x.abs_diff(spawn.x).saturating_add(p.y.abs_diff(spawn.y)) >= 5,
            "a plate/gate must spawn at least 5 cells from the spawn point: {p:?}"
        );
    }
    for p in &game.drawbridge_plates {
        assert!(
            !game.drawbridge_gates.contains(p),
            "a plate must never share a cell with a gate: {p:?}"
        );
    }
    // Every gate starts closed, so it is mirrored into `obstacles`
    for g in &game.drawbridge_gates {
        assert!(
            game.obstacles.contains(g),
            "a closed gate must be mirrored into obstacles: {g:?}"
        );
    }
}

#[test]
fn test_drawbridge_closed_gate_kills_like_a_wall() {
    let mut game = drawbridge_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.drawbridge_plates.clear();
    game.drawbridge_gates.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // A shut gate at (11,10): driving into it is a wall hit
    game.drawbridge_gates.insert(Point { x: 11, y: 10 });
    game.drawbridge_open = false;
    game.obstacles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled toggle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "driving into a shut gate must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into a shut gate"
    );
}

#[test]
fn test_drawbridge_open_gate_is_walkable() {
    let mut game = drawbridge_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.drawbridge_plates.clear();
    game.drawbridge_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // An open gate at (11,10): crossing it is fine
    game.drawbridge_gates.insert(Point { x: 11, y: 10 });
    game.drawbridge_open = true;
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled toggle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "crossing an open gate must be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing an open gate must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_drawbridge_plate_press_toggles_the_bridge() {
    let mut game = drawbridge_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.drawbridge_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.drawbridge_plates.insert(Point { x: 11, y: 10 });
    game.drawbridge_gates.insert(Point { x: 20, y: 20 });
    game.drawbridge_open = false;
    game.obstacles.insert(Point { x: 20, y: 20 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled toggle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "the snake should have stepped onto the plate (head: {:?})",
        game.snake.head()
    );
    assert_eq!(game.drawbridge_presses, 1, "stepping on a plate must press it");
    assert!(
        game.drawbridge_open,
        "a plate press must flip the shut bridge open"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 20, y: 20 }),
        "an open gate must leave `obstacles`"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "pressing a plate must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_drawbridge_scheduled_toggle_every_24_ticks() {
    let mut game = drawbridge_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24, where the scheduled toggle fires at the start of the tick.
    game.state = GameState::Playing;
    game.snake = Snake::new(Point { x: 20, y: 20 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
    game.tick_counter = 23;
    assert!(!game.drawbridge_open, "the bridge starts shut");
    let gates: Vec<Point> = game.drawbridge_gates.iter().copied().collect();
    assert!(gates.iter().all(|g| game.obstacles.contains(g)));
    game.update();

    assert_eq!(game.tick_counter, 24);
    assert_eq!(game.drawbridge_toggles, 1, "a scheduled toggle must fire on tick 24");
    assert!(game.drawbridge_open, "the scheduled toggle must open the shut bridge");
    for g in &gates {
        assert!(
            !game.obstacles.contains(g),
            "an open gate must leave `obstacles`: {g:?}"
        );
    }
}

#[test]
fn test_drawbridge_close_never_lands_on_a_snake() {
    let mut game = drawbridge_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    game.drawbridge_plates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The snake is about to enter (11,10); a gate there must stay open when
    // the bridge slams shut, while a distant gate may close.
    game.drawbridge_gates.clear();
    game.drawbridge_gates.insert(Point { x: 11, y: 10 });
    game.drawbridge_gates.insert(Point { x: 20, y: 20 });
    game.drawbridge_open = true;
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 23; // next update runs tick 24: scheduled toggle closes the bridge
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 24);
    assert_eq!(game.drawbridge_toggles, 1);
    assert!(!game.drawbridge_open, "the scheduled toggle must shut the open bridge");
    assert!(
        !game.obstacles.contains(&Point { x: 11, y: 10 }),
        "a gate may never slam shut on the cell the snake is about to enter"
    );
    assert!(
        game.obstacles.contains(&Point { x: 20, y: 20 }),
        "a distant gate must close normally"
    );
    assert_eq!(
        game.drawbridge_saves, 1,
        "the held-open gate must be counted as a save"
    );
    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "the snake must have moved onto the held-open gate cell safely"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a gate slamming shut must never kill the snake (lives: {})",
        game.lives
    );
}

#[test]
fn test_drawbridge_eating_food_lifts_the_bridge() {
    let mut game = drawbridge_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.drawbridge_plates.clear();
    game.drawbridge_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.drawbridge_gates.insert(Point { x: 20, y: 20 });
    game.drawbridge_open = false;
    game.obstacles.insert(Point { x: 20, y: 20 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled toggle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.drawbridge_lifts, 1, "eating food must lift the bridge once");
    assert_eq!(
        game.drawbridge_lift,
        snake_game::game::Game::DRAWBRIDGE_LIFT_TICKS,
        "the lift timer must be armed (the tick-1 manage pass already ran)"
    );
    assert!(
        game.drawbridge_open,
        "eating food must open the shut bridge"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 20, y: 20 }),
        "the lifted bridge must leave `obstacles`"
    );
}

#[test]
fn test_drawbridge_lift_expires_and_drops_shut() {
    let mut game = drawbridge_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.drawbridge_plates.clear();
    game.drawbridge_gates.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.drawbridge_gates.insert(Point { x: 20, y: 20 });
    game.drawbridge_open = true;
    game.drawbridge_lift = 1; // one tick of lift left
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 5; // tick 6: not a multiple of 24, so only the lift expiry can act
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.drawbridge_lift, 0, "the lift must tick down to zero");
    assert!(
        !game.drawbridge_open,
        "when the lift expires the bridge must drop shut"
    );
    assert!(
        game.obstacles.contains(&Point { x: 20, y: 20 }),
        "the dropped bridge must mirror its gates back into `obstacles`"
    );
    assert_eq!(game.drawbridge_toggles, 0, "no scheduled toggle on tick 6");
}

#[test]
fn test_drawbridge_bot_survives_the_bridge() {
    let mut game = drawbridge_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing && !game.drawbridge_open {
            assert!(
                !game.drawbridge_gates.contains(&game.snake.head())
                    || !game.obstacles.contains(&game.snake.head()),
                "the autopilot must never end a tick on a shut gate (head: {:?})",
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
        "Autopilot should survive Drawbridge (lives: {}, toggles: {}, presses: {}, score: {})",
        game.lives,
        game.drawbridge_toggles,
        game.drawbridge_presses,
        game.score
    );
}

#[test]
fn test_drawbridge_persists_through_history_rewind() {
    let mut game = drawbridge_game(30, 30);
    game.drawbridge_plates.insert(Point { x: 12, y: 12 });
    game.drawbridge_gates.insert(Point { x: 18, y: 12 });
    game.drawbridge_open = true;
    game.drawbridge_lift = 4;
    game.drawbridge_presses = 7;
    game.drawbridge_toggles = 3;
    game.drawbridge_lifts = 2;
    game.drawbridge_saves = 5;
    game.save_history_state();
    game.drawbridge_plates.clear();
    game.drawbridge_gates.clear();
    game.drawbridge_open = false;
    game.drawbridge_lift = 0;
    game.drawbridge_presses = 0;
    game.drawbridge_toggles = 0;
    game.drawbridge_lifts = 0;
    game.drawbridge_saves = 0;

    game.rewind_time();

    assert!(game.drawbridge_plates.contains(&Point { x: 12, y: 12 }));
    assert!(game.drawbridge_gates.contains(&Point { x: 18, y: 12 }));
    assert!(game.drawbridge_open);
    assert_eq!(game.drawbridge_lift, 4);
    assert_eq!(game.drawbridge_presses, 7, "presses must survive a time-rewind");
    assert_eq!(game.drawbridge_toggles, 3);
    assert_eq!(game.drawbridge_lifts, 2);
    assert_eq!(game.drawbridge_saves, 5);
}

#[test]
fn test_drawbridge_persists_in_save_file() {
    let mut game = drawbridge_game(30, 30);
    game.drawbridge_presses = 9;
    game.drawbridge_toggles = 4;
    game.drawbridge_lift = 6;
    let path = std::env::temp_dir().join(format!(
        "drawbridge_save_test_{}_{}.json",
        std::process::id(),
        11_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"drawbridge_presses\":9")
            && json.contains("\"drawbridge_toggles\":4")
            && json.contains("\"drawbridge_lift\":6")
            && json.contains("\"drawbridge_plates\"")
            && json.contains("\"drawbridge_gates\""),
        "SaveState JSON must contain the drawbridge fields, got: {}",
        &json[..json.len().min(200)]
    );
}
