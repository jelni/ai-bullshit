use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn siren_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Siren;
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

// Park the snake deterministically so each update starts from the same board
// state (the direction queue is popped first, so push the same direction).
fn park_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point { x, y });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: game.width - 5,
        y: game.height - 5,
    };
    game.state = GameState::Playing;
}

#[test]
fn test_siren_reset_seeds_perch_fairly() {
    let game = siren_game(30, 30);

    assert_eq!(game.siren_song, 0);
    assert_eq!(game.siren_wax, 0);
    assert_eq!(game.siren_pulls, 0);
    assert_eq!(game.siren_songs, 0);
    assert_eq!(game.siren_sleeps, 0);
    assert_eq!(game.siren_relocs, 0);
    assert_eq!(game.siren_waxes, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let perch = game.siren.expect("the perch must be seeded on reset");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        game.obstacles.contains(&perch),
        "the perch must be mirrored into obstacles: {perch:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&perch),
        "the perch must never sit on the snake: {perch:?}"
    );
    assert_ne!(perch, game.food, "the perch must never sit on the food");
    assert!(
        perch.x.abs_diff(spawn.x).saturating_add(perch.y.abs_diff(spawn.y)) >= 6,
        "the perch must spawn at least 6 cells from the spawn point: {perch:?}"
    );
}

#[test]
fn test_siren_song_starts_every_36_ticks_and_lasts_12() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.auto_pilot = false;
    game.obstacles.clear();
    if let Some(s) = game.siren {
        game.obstacles.remove(&s);
    }
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.siren = Some(Point { x: 25, y: 25 });
    game.obstacles.insert(Point { x: 25, y: 25 });
    game.siren_song = 0;
    game.siren_songs = 0;
    game.tick_counter = 35; // the next update runs tick 36
    game.update();

    assert_eq!(game.tick_counter, 36);
    assert_eq!(game.siren_songs, 1, "a new song must start on tick 36");
    // The song started with SIREN_SONG_TICKS (12) and ticks down once per tick
    assert_eq!(game.siren_song, 11, "song: {}", game.siren_song);
}

#[test]
fn test_siren_sleeps_at_tick_200_of_the_cycle() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    game.obstacles.clear();
    if let Some(s) = game.siren {
        game.obstacles.remove(&s);
    }
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.siren = Some(Point { x: 25, y: 25 });
    game.obstacles.insert(Point { x: 25, y: 25 });
    game.siren_song = 5;
    game.siren_sleeps = 0;
    game.tick_counter = 199; // the next update runs tick 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.siren_song, 0, "the song must end at tick 200");
    assert_eq!(game.siren_sleeps, 1);
    assert!(
        game.siren.is_some(),
        "the perch itself must survive the sleep"
    );
}

#[test]
fn test_siren_pull_lures_the_head_one_cell_closer() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.siren = Some(Point { x: 20, y: 10 });
    game.obstacles.insert(Point { x: 20, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.siren_song = 5;
    game.siren_wax = 0;
    game.siren_pulls = 0;
    game.tick_counter = 2; // the next update runs tick 3 (a pull tick)
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 12, y: 10 },
        "the normal step lands on (11,10) and the song lures one cell closer to (20,10)"
    );
    assert_eq!(game.siren_pulls, 1, "the pull must be counted");
}

#[test]
fn test_siren_wax_suppresses_the_pull() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.siren = Some(Point { x: 20, y: 10 });
    game.obstacles.insert(Point { x: 20, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.siren_song = 5;
    game.siren_wax = 8; // earplugs on
    game.siren_pulls = 0;
    game.tick_counter = 2; // the next update runs tick 3 (a pull tick)
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "with wax on, the song must not lure the head"
    );
    assert_eq!(game.siren_pulls, 0);
    assert_eq!(game.siren_wax, 7, "the wax counts down once per tick");
}

#[test]
fn test_siren_pull_fizzles_onto_next_head_cell() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // The dominant-axis pull destination (11,10) is exactly the cell the snake
    // is about to enter this tick, so the pull must fizzle
    game.siren = Some(Point { x: 12, y: 10 });
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.siren_song = 5;
    game.siren_wax = 0;
    game.siren_pulls = 0;
    game.tick_counter = 2; // the next update runs tick 3 (a pull tick)
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "the pull must never move the head onto its own next-head cell"
    );
    assert_eq!(game.siren_pulls, 0, "a fizzled pull is not counted");
}

#[test]
fn test_siren_entering_the_perch_kills() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.siren = Some(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.siren_song = 0;
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled song/pull/reloc
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into the perch must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into the perch"
    );
}

#[test]
fn test_siren_eating_food_grants_earwax() {
    let mut game = siren_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.siren = Some(Point { x: 2, y: 2 });
    game.obstacles.insert(Point { x: 2, y: 2 });
    game.food = Point { x: 11, y: 10 };
    game.siren_wax = 0;
    game.siren_waxes = 0;
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled song/pull/reloc
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.siren_wax,
        Game::SIREN_WAX_TICKS,
        "eating food must grant earwax (wax: {})",
        game.siren_wax
    );
    assert_eq!(game.siren_waxes, 1);
}

#[test]
fn test_siren_relocates_every_48_ticks() {
    let mut game = siren_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    let old = game.siren.expect("the perch must be seeded on reset");
    game.obstacles.insert(old);
    game.siren_relocs = 0;
    game.tick_counter = 47; // the next update runs tick 48
    game.update();

    assert_eq!(game.tick_counter, 48);
    assert_eq!(game.siren_relocs, 1, "the siren must relocate on tick 48");
    let new = game.siren.expect("the perch must still exist after relocation");
    assert!(
        game.obstacles.contains(&new),
        "the new perch must be mirrored into obstacles: {new:?}"
    );
    if new != old {
        assert!(
            !game.obstacles.contains(&old),
            "the old perch must leave the obstacle mirror: {old:?}"
        );
    }
    assert!(
        !game.snake.body_map.contains_key(&new),
        "the new perch must never sit on the snake: {new:?}"
    );
    assert_ne!(new, game.food, "the new perch must never sit on the food");
}

#[test]
fn test_siren_bot_survives_the_song() {
    let mut game = siren_game(40, 40);
    // Re-seed and re-reset so the whole initial board (perch, obstacles,
    // food) is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        if game.state == GameState::Playing {
            assert_ne!(
                game.siren,
                Some(game.snake.head()),
                "the autopilot must never end a tick on the perch (head: {:?})",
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
        "Autopilot should survive Siren Song (lives: {}, pulls: {}, songs: {}, relocs: {}, score: {})",
        game.lives,
        game.siren_pulls,
        game.siren_songs,
        game.siren_relocs,
        game.score
    );
}

#[test]
fn test_siren_persists_through_history_rewind() {
    let mut game = siren_game(30, 30);
    game.siren = Some(Point { x: 6, y: 6 });
    game.siren_song = 7;
    game.siren_wax = 3;
    game.siren_pulls = 13;
    game.siren_songs = 2;
    game.siren_sleeps = 1;
    game.siren_relocs = 4;
    game.siren_waxes = 5;
    game.save_history_state();
    game.siren = None;
    game.siren_song = 0;
    game.siren_wax = 0;
    game.siren_pulls = 0;
    game.siren_songs = 0;
    game.siren_sleeps = 0;
    game.siren_relocs = 0;
    game.siren_waxes = 0;

    game.rewind_time();

    assert_eq!(
        game.siren,
        Some(Point { x: 6, y: 6 }),
        "the perch must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.siren_song, 7);
    assert_eq!(game.siren_wax, 3);
    assert_eq!(game.siren_pulls, 13);
    assert_eq!(game.siren_songs, 2);
    assert_eq!(game.siren_sleeps, 1);
    assert_eq!(game.siren_relocs, 4);
    assert_eq!(game.siren_waxes, 5);
}

#[test]
fn test_siren_persists_in_save_file() {
    let mut game = siren_game(30, 30);
    game.siren = Some(Point { x: 6, y: 6 });
    game.siren_song = 9;
    game.siren_pulls = 11;
    let path = std::env::temp_dir().join(format!(
        "siren_save_test_{}_{}.json",
        std::process::id(),
        11_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"siren_pulls\":11")
            && json.contains("\"siren_song\":9")
            && json.contains("\"siren\""),
        "SaveState JSON must contain the siren fields, got: {}",
        &json[..json.len().min(200)]
    );
}
