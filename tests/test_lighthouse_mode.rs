use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn lighthouse_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Lighthouse;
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

// Park the snake at a fixed cell heading right, with the food far away
fn park_snake(game: &mut Game, at: Point) {
    game.snake = Snake::new(at);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: game.width - 3,
        y: game.height - 3,
    };
    game.auto_pilot = false;
}

// Arm a lighthouse beam ray heading east from the tower at (5, 15): cells (6,15)..(28,15)
fn arm_east_ray(game: &mut Game) {
    game.lighthouse_tower = Some(Point { x: 5, y: 15 });
    game.lighthouse_angle = 0;
    game.lighthouse_cells = (6..29).map(|x| Point { x, y: 15 }).collect();
}

#[test]
fn test_lighthouse_reset_spawns_fair_tower_and_clears_state() {
    let mut game = lighthouse_game(30, 30);
    game.lighthouse_tower = Some(Point { x: 8, y: 8 });
    game.lighthouse_angle = 5;
    game.lighthouse_cells = vec![Point { x: 9, y: 9 }];
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 1;
    game.lighthouse_rots = 3;
    game.lighthouse_strikes = 4;
    game.lighthouse_fizzles = 2;
    game.lighthouse_dim = 6;
    game.weather = Weather::Rain;
    game.reset();

    assert_eq!(game.lighthouse_warn_ticks, 0);
    assert_eq!(game.lighthouse_beam_ticks, 0);
    assert_eq!(game.lighthouse_rots, 0);
    assert_eq!(game.lighthouse_strikes, 0);
    assert_eq!(game.lighthouse_fizzles, 0);
    assert_eq!(game.lighthouse_dim, 0);
    assert!(game.lighthouse_cells.is_empty());
    assert_eq!(game.lighthouse_angle, 0);

    // A tower was seeded at reset, on a fair cell at least 5 cells (Manhattan)
    // from the spawn, never on the snake, the food, or an obstacle
    let tower = game.lighthouse_tower.expect("reset must seed a lighthouse tower");
    let spawn = Point {
        x: game.width / 2,
        y: game.height / 2,
    };
    assert!(
        tower.x.abs_diff(spawn.x).saturating_add(tower.y.abs_diff(spawn.y)) >= 5,
        "tower {tower:?} must be at least 5 cells from the spawn {spawn:?}"
    );
    assert!(!game.snake.body_map.contains_key(&tower));
    assert_ne!(game.food, tower);
    assert!(!game.obstacles.contains(&tower));

    // The mode pins the weather to clear so the beam is always visible
    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.weather, Weather::Clear);
}

#[test]
fn test_lighthouse_rotates_on_period_ticks() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.lighthouse_tower = Some(Point { x: 20, y: 20 });
    game.lighthouse_angle = 0;

    // update() increments tick_counter first, so tick_counter = 5 makes the
    // next update run tick 6: the first LIGHTHOUSE_ROT_PERIOD tick
    game.tick_counter = 5;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(game.lighthouse_rots, 1, "the beam must rotate on tick 6");
    assert_eq!(game.lighthouse_angle, 1, "angle 0 (E) rotates to 1 (SE)");
    assert_eq!(
        game.lighthouse_warn_ticks,
        Game::LIGHTHOUSE_TELEGRAPH_TICKS,
        "the rotated ray must start in telegraph"
    );
    assert_eq!(game.lighthouse_beam_ticks, 0);
    assert_eq!(game.lighthouse_strikes, 0, "no beam has fired yet");
    // The ray runs diagonally SE from the tower, excluding the tower cell
    assert!(!game.lighthouse_cells.is_empty());
    assert!(!game.lighthouse_cells.contains(&Point { x: 20, y: 20 }));
    assert_eq!(game.lighthouse_cells[0], Point { x: 21, y: 21 });
    assert!(
        game.lighthouse_cells.iter().all(|p| p.x == p.y && p.x > 20),
        "every ray cell must lie on the SE diagonal from the tower"
    );
}

#[test]
fn test_lighthouse_no_rotation_off_period() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.lighthouse_tower = Some(Point { x: 20, y: 20 });

    for tick in 0..5_u32 {
        game.tick_counter = tick;
        game.state = GameState::Playing;
        game.update();
        assert_eq!(
            game.lighthouse_rots, 0,
            "no rotation may happen before tick 6 (tick {})",
            tick + 1
        );
        assert_eq!(game.lighthouse_warn_ticks, 0);
        assert!(game.lighthouse_cells.is_empty());
    }
}

#[test]
fn test_lighthouse_telegraph_fires_into_beam_then_expires() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 5, y: 5 });
    // Pre-arm a ray one telegraph tick away from firing
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 1;
    game.lighthouse_beam_ticks = 0;
    let lives_before = game.lives;

    game.tick_counter = 0; // tick 1: telegraph hits zero, the beam fires
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.lighthouse_strikes, 1, "the beam must fire once");
    assert_eq!(
        game.lighthouse_beam_ticks,
        Game::LIGHTHOUSE_BEAM_TICKS,
        "the beam must stay active for LIGHTHOUSE_BEAM_TICKS"
    );
    assert!(
        game.lighthouse_beam_cell(Point { x: 20, y: 15 }),
        "a beam ray cell must be lethal"
    );
    assert!(
        !game.lighthouse_beam_cell(Point { x: 20, y: 16 }),
        "a cell off the ray must be safe"
    );
    assert!(
        game.state == GameState::Playing && game.lives == lives_before,
        "the beam must not kill a snake off its ray (lives: {})",
        game.lives
    );

    game.tick_counter = 1; // tick 2: beam counts down
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.lighthouse_beam_ticks, Game::LIGHTHOUSE_BEAM_TICKS - 1);
    assert_eq!(game.lighthouse_strikes, 1);

    game.tick_counter = 2; // tick 3: beam expires, the ray goes dark
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.lighthouse_beam_ticks, 0);
    assert!(
        game.lighthouse_cells.is_empty(),
        "the ray must clear once the beam expires"
    );
    assert_eq!(game.lighthouse_strikes, 1, "the beam fired exactly once");
}

#[test]
fn test_lighthouse_beam_fizzles_when_a_snake_is_on_the_ray() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // The snake's head sits right on the telegraphed ray
    park_snake(&mut game, Point { x: 20, y: 15 });
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 1;
    game.lighthouse_beam_ticks = 0;
    let lives_before = game.lives;

    game.tick_counter = 0; // tick 1: telegraph hits zero, fire attempt
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lighthouse_fizzles, 1,
        "a beam that would hit a snake must fizzle"
    );
    assert_eq!(game.lighthouse_strikes, 0, "a fizzled beam is not a strike");
    assert_eq!(game.lighthouse_beam_ticks, 0);
    assert!(game.lighthouse_cells.is_empty());
    assert!(
        game.lives == lives_before && game.state == GameState::Playing,
        "a fizzled beam must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_lighthouse_beam_kills_a_snake_on_the_ray() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(13);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 15 });
    // The snake heads right into (11,15): arm the ray through it. The beam
    // counts down at the start of the tick, so arm it with 2 ticks left: after
    // the countdown it is still active (1) during this tick's movement.
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 0;
    game.lighthouse_beam_ticks = 2;
    let lives_before = game.lives;

    game.tick_counter = 1; // tick 2: not a rotation tick
    game.state = GameState::Playing;
    game.update();

    assert!(
        game.lives < lives_before || game.state != GameState::Playing,
        "a snake on the active beam ray must die (lives: {} -> {})",
        lives_before,
        game.lives
    );
}

#[test]
fn test_lighthouse_telegraph_alone_is_not_lethal() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(17);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 15 });
    // A merely telegraphed ray on the snake's next cell must not kill yet
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 0;
    let lives_before = game.lives;

    game.tick_counter = 1; // tick 2
    game.state = GameState::Playing;
    game.update();

    assert!(
        game.lives == lives_before && game.state == GameState::Playing,
        "a telegraphed (not yet fired) ray must not kill (lives: {})",
        game.lives
    );
    assert_eq!(game.lighthouse_warn_ticks, 1);
    assert!(
        game.lighthouse_danger_cell(Point { x: 11, y: 15 }),
        "a telegraphed cell must be danger for the autopilot"
    );
    assert!(
        !game.lighthouse_beam_cell(Point { x: 11, y: 15 }),
        "a telegraphed cell must not be lethal yet"
    );
}

#[test]
fn test_lighthouse_tick_200_resets_an_active_ray() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 5, y: 5 });
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 0;

    game.tick_counter = 199; // next update runs tick 200
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.lighthouse_warn_ticks, 0, "tick 200 must rest the light");
    assert_eq!(game.lighthouse_beam_ticks, 0);
    assert!(game.lighthouse_cells.is_empty());
}

#[test]
fn test_lighthouse_eating_food_dims_the_light() {
    let mut game = lighthouse_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(23);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 });
    game.food = Point { x: 11, y: 10 }; // right in front of the snake
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 0;

    game.tick_counter = 1; // tick 2: the snake eats the food
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert_eq!(
        game.lighthouse_dim,
        Game::LIGHTHOUSE_DIM_TICKS,
        "eating food must dim the light"
    );
    assert_eq!(game.lighthouse_warn_ticks, 0);
    assert_eq!(game.lighthouse_beam_ticks, 0);
    assert!(game.lighthouse_cells.is_empty());

    // While dimmed the beam does not rotate, even on a period tick
    game.tick_counter = 5; // next update runs tick 6 (a rotation tick)
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.tick_counter, 6);
    assert_eq!(
        game.lighthouse_rots, 0,
        "a dimmed lighthouse must not rotate on tick 6"
    );
    assert!(game.lighthouse_warn_ticks == 0);
}

#[test]
fn test_lighthouse_autopilot_avoids_danger_ray() {
    let mut game = lighthouse_game(30, 30);
    game.obstacles.clear();
    game.snake = Snake::new(Point { x: 15, y: 15 });
    arm_east_ray(&mut game);
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 0;

    assert!(
        !game.is_safe_final_p(Point { x: 25, y: 15 }, 1, 1),
        "a telegraphed beam ray cell must be rejected by is_safe_final_p"
    );
    assert!(
        game.is_safe_final_p(Point { x: 10, y: 10 }, 1, 1),
        "a cell off the ray must stay safe"
    );

    game.lighthouse_beam_ticks = 2;
    game.lighthouse_warn_ticks = 0;
    assert!(
        !game.is_safe_final_p(Point { x: 25, y: 15 }, 1, 1),
        "an active beam ray cell must be rejected by is_safe_final_p"
    );
}

#[test]
fn test_lighthouse_bot_survives_the_beam() {
    let mut game = lighthouse_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Lighthouse mode (lives: {}, strikes: {}, fizzles: {}, score: {})",
        game.lives,
        game.lighthouse_strikes,
        game.lighthouse_fizzles,
        game.score
    );
    assert!(
        game.lighthouse_strikes > 0,
        "beams should have fired during a 250-tick run"
    );
    assert!(game.lighthouse_rots > 0, "the beam should have rotated");
}

#[test]
fn test_lighthouse_persists_through_history_rewind() {
    let mut game = lighthouse_game(30, 30);
    game.lighthouse_tower = Some(Point { x: 8, y: 12 });
    game.lighthouse_angle = 4;
    game.lighthouse_cells = vec![Point { x: 7, y: 12 }, Point { x: 6, y: 12 }];
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 0;
    game.lighthouse_rots = 6;
    game.lighthouse_strikes = 7;
    game.lighthouse_fizzles = 1;
    game.lighthouse_dim = 3;
    game.save_history_state();
    game.lighthouse_tower = None;
    game.lighthouse_angle = 0;
    game.lighthouse_cells.clear();
    game.lighthouse_warn_ticks = 0;
    game.lighthouse_beam_ticks = 0;
    game.lighthouse_rots = 0;
    game.lighthouse_strikes = 0;
    game.lighthouse_fizzles = 0;
    game.lighthouse_dim = 0;

    game.rewind_time();

    assert_eq!(
        game.lighthouse_tower,
        Some(Point { x: 8, y: 12 }),
        "lighthouse_tower must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.lighthouse_angle, 4);
    assert_eq!(
        game.lighthouse_cells,
        vec![Point { x: 7, y: 12 }, Point { x: 6, y: 12 }]
    );
    assert_eq!(game.lighthouse_warn_ticks, 2);
    assert_eq!(game.lighthouse_rots, 6);
    assert_eq!(game.lighthouse_strikes, 7);
    assert_eq!(game.lighthouse_fizzles, 1);
    assert_eq!(game.lighthouse_dim, 3);
}

#[test]
fn test_lighthouse_persists_in_save_file() {
    let mut game = lighthouse_game(30, 30);
    game.lighthouse_tower = Some(Point { x: 8, y: 12 });
    game.lighthouse_angle = 4;
    game.lighthouse_cells = vec![Point { x: 7, y: 12 }];
    game.lighthouse_warn_ticks = 2;
    game.lighthouse_beam_ticks = 1;
    game.lighthouse_rots = 6;
    game.lighthouse_strikes = 9;
    game.lighthouse_fizzles = 2;
    game.lighthouse_dim = 5;
    let path = std::env::temp_dir().join(format!(
        "lighthouse_save_test_{}.json",
        std::process::id()
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"lighthouse_angle\":4")
            && json.contains("\"lighthouse_warn_ticks\":2")
            && json.contains("\"lighthouse_beam_ticks\":1")
            && json.contains("\"lighthouse_rots\":6")
            && json.contains("\"lighthouse_strikes\":9")
            && json.contains("\"lighthouse_fizzles\":2")
            && json.contains("\"lighthouse_dim\":5"),
        "SaveState JSON must contain the lighthouse fields, got: {}",
        &json[..json.len().min(200)]
    );
}
