use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn crusher_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Crusher;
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
fn test_crusher_reset_seeds_walls_fairly() {
    let game = crusher_game(30, 30);

    assert_eq!(game.crusher_slams, 0, "seeded walls are not scheduled slams");
    assert_eq!(game.crusher_retracts, 0);
    assert_eq!(game.crusher_jams, 0);
    assert_eq!(game.crusher_jam, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear in Crusher mode");
    assert_eq!(
        game.crusher_depth,
        Game::CRUSHER_SEED_DEPTH,
        "reset must seed the initial wall depth"
    );
    assert!(!game.crusher_walls.is_empty(), "crusher walls must be seeded at reset");
    assert!(game.crusher_warnings.is_empty());
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    for cell in &game.crusher_walls {
        assert!(
            game.obstacles.contains(cell),
            "closed walls must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "walls must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "walls must never sit on the food");
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y))
                >= Game::CRUSHER_SPAWN_MIN_DIST,
            "walls must spawn at least {} cells from the spawn point: {cell:?}",
            Game::CRUSHER_SPAWN_MIN_DIST
        );
    }
}

#[test]
fn test_crusher_telegraphs_then_slams_every_12_ticks() {
    let mut game = crusher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;

    // update() increments tick_counter first, so tick_counter = 5 runs tick 6,
    // which telegraphs the wall lines that slam shut on tick 12.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    assert_eq!(game.tick_counter, 6);
    assert!(!game.crusher_warnings.is_empty(), "tick 6 must telegraph the wall lines");
    for warn in &game.crusher_warnings {
        assert!(!game.crusher_walls.contains(warn), "a warning must not already be a wall");
        assert!(!game.obstacles.contains(warn), "a warning must not be an obstacle yet");
    }
    let walls_before = game.crusher_walls.len();

    // Tick 12 slams: the warnings are consumed and lethal walls come up.
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();
    assert_eq!(game.tick_counter, 12);
    assert_eq!(game.crusher_slams, 1);
    assert!(game.crusher_warnings.is_empty(), "the telegraph is consumed by the slam");
    assert!(
        game.crusher_walls.len() > walls_before,
        "tick 12 must close new wall cells"
    );
    assert_eq!(game.crusher_depth, Game::CRUSHER_SEED_DEPTH + 1);
    for cell in &game.crusher_walls {
        assert!(game.obstacles.contains(cell), "walls must be mirrored into obstacles");
    }

    // Ticks 24 and 36 slam again (telegraphed on ticks 18 and 30).
    for tick in [23_u32, 35] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
    }
    assert_eq!(game.crusher_slams, 3);
}

#[test]
fn test_crusher_never_slams_on_snake_or_next_cell() {
    let mut game = crusher_game(20, 20);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.crusher_walls.clear();
    game.crusher_warnings.clear();
    game.crusher_depth = 0;
    pin_ambient_spawners(&mut game);
    // Park the snake heading Left so its next cell is (4, 5).
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.direction = Direction::Left;
    game.snake.direction_queue.push_back(Direction::Left);
    game.food = Point { x: 15, y: 15 };
    game.auto_pilot = false;

    // Tick 6 telegraphs, tick 12 slams.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();

    assert_eq!(game.crusher_slams, 1);
    let next = Point { x: 4, y: 5 };
    assert!(
        !game.crusher_walls.contains(&next),
        "a slam must never land on the cell the snake is about to enter"
    );
    assert!(
        !game.crusher_warnings.contains(&next),
        "a telegraph must never mark the cell the snake is about to enter"
    );
    for seg in &game.snake.body {
        assert!(!game.crusher_walls.contains(seg), "a slam must never land on the snake's body");
    }
    assert!(!game.crusher_walls.contains(&game.food), "a slam must never land on the food");
    for cell in &game.crusher_walls {
        assert!(game.obstacles.contains(cell));
    }
}

#[test]
fn test_crusher_stops_at_max_depth() {
    let mut game = crusher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 15, y: 15 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    let max_depth = if game.crusher_horizontal { 30 / 2 - 4 } else { 30 / 2 - 4 };
    game.crusher_depth = max_depth;

    // Tick 6: no telegraph past the cap. Tick 12: no slam past the cap.
    game.state = GameState::Playing;
    game.tick_counter = 5;
    game.update();
    assert!(game.crusher_warnings.is_empty(), "no telegraph once the cap is reached");
    let walls_before = game.crusher_walls.len();
    game.state = GameState::Playing;
    game.tick_counter = 11;
    game.update();
    assert_eq!(game.crusher_depth, max_depth, "the depth must not pass the cap");
    assert_eq!(game.crusher_walls.len(), walls_before, "no new walls once the cap is reached");
}

#[test]
fn test_crusher_retracts_everything_at_tick_200() {
    let mut game = crusher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = true;

    // Slam a couple of times first.
    for tick in [11_u32, 23, 35] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
    }
    assert!(!game.crusher_walls.is_empty());
    assert!(game.crusher_slams >= 3);
    game.crusher_warnings.insert(Point { x: 7, y: 7 });

    // Tick 200 of the 250-tick cycle retracts the whole crusher.
    game.state = GameState::Playing;
    game.tick_counter = 199;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(game.crusher_walls.is_empty(), "all walls must retract at tick 200");
    assert!(game.crusher_warnings.is_empty(), "all telegraphs must clear at tick 200");
    assert_eq!(game.crusher_depth, 0);
    assert_eq!(game.crusher_retracts, 1);
    for p in [Point { x: 0, y: 5 }, Point { x: 29, y: 5 }] {
        assert!(
            !game.obstacles.contains(&p) || !game.crusher_walls.contains(&p),
            "no obstacle may remain recorded as a crusher wall"
        );
    }
}

#[test]
fn test_crusher_eating_food_jams_the_crusher() {
    let mut game = crusher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.crusher_walls.clear();
    game.crusher_warnings.clear();
    game.crusher_depth = 0;
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.crusher_warnings.insert(Point { x: 11, y: 11 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no telegraph, no slam; the snake eats the food
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.crusher_jams, 1, "eating food must jam the crusher once");
    assert_eq!(game.crusher_jam, Game::CRUSHER_JAM_TICKS);
    assert!(game.crusher_warnings.is_empty(), "jamming must clear the telegraph");

    // While jammed, neither the tick-6 telegraph nor the tick-12 slam may fire.
    let slams_before = game.crusher_slams;
    let depth_before = game.crusher_depth;
    for tick in [5_u32, 11] {
        game.state = GameState::Playing;
        game.tick_counter = tick;
        game.update();
    }
    assert_eq!(game.tick_counter, 12);
    assert!(game.crusher_warnings.is_empty(), "a jammed crusher must not telegraph");
    assert_eq!(game.crusher_slams, slams_before, "a jammed crusher must not slam");
    assert_eq!(game.crusher_depth, depth_before);
    assert!(game.crusher_jam < Game::CRUSHER_JAM_TICKS, "the jam must count down");
}

#[test]
fn test_crusher_walls_are_lethal_on_entry() {
    let mut game = crusher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(13);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    // Put a wall right in front of the snake and drive into it.
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    let wall = Point { x: 11, y: 10 };
    game.crusher_walls.insert(wall);
    game.obstacles.insert(wall);
    game.food = Point { x: 25, y: 25 };
    game.lives = 3;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();

    assert_ne!(
        game.snake.head(),
        wall,
        "the snake must not end its tick on a closed crusher wall"
    );
    assert!(game.lives < 3, "driving into a crusher wall must cost a life");
}

#[test]
fn test_crusher_bot_survives_the_slams() {
    let mut game = crusher_game(60, 60);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.crusher_walls.contains(&game.snake.head()),
                "the autopilot must never stand on a crusher wall (head: {:?})",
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
        "Autopilot should survive Crusher (lives: {}, slams: {}, score: {})",
        game.lives,
        game.crusher_slams,
        game.score
    );
    assert!(game.crusher_slams > 0, "crusher slams should have fired during the run");
}

#[test]
fn test_crusher_persists_through_history_rewind() {
    let mut game = crusher_game(30, 30);
    game.crusher_horizontal = false;
    game.crusher_depth = 4;
    game.crusher_walls.insert(Point { x: 12, y: 12 });
    game.crusher_warnings.insert(Point { x: 3, y: 3 });
    game.crusher_slams = 7;
    game.crusher_retracts = 2;
    game.crusher_jams = 1;
    game.crusher_jam = 5;
    game.save_history_state();
    game.crusher_horizontal = true;
    game.crusher_depth = 0;
    game.crusher_walls.clear();
    game.crusher_warnings.clear();
    game.crusher_slams = 0;
    game.crusher_retracts = 0;
    game.crusher_jams = 0;
    game.crusher_jam = 0;

    game.rewind_time();

    assert!(!game.crusher_horizontal);
    assert_eq!(game.crusher_depth, 4);
    assert!(game.crusher_walls.contains(&Point { x: 12, y: 12 }));
    assert!(game.crusher_warnings.contains(&Point { x: 3, y: 3 }));
    assert_eq!(
        game.crusher_slams, 7,
        "crusher_slams must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.crusher_retracts, 2);
    assert_eq!(game.crusher_jams, 1);
    assert_eq!(game.crusher_jam, 5);
}

#[test]
fn test_crusher_persists_in_save_file() {
    let mut game = crusher_game(30, 30);
    game.crusher_depth = 3;
    game.crusher_slams = 9;
    game.crusher_retracts = 4;
    let path = std::env::temp_dir().join(format!(
        "crusher_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"crusher_slams\":9")
            && json.contains("\"crusher_retracts\":4")
            && json.contains("\"crusher_depth\":3")
            && json.contains("\"crusher_walls\"")
            && json.contains("\"crusher_warnings\""),
        "SaveState JSON must contain the crusher fields, got: {}",
        &json[..json.len().min(400)]
    );
}
