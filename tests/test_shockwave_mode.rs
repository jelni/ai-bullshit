use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn shock_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.mode = GameMode::Shockwave;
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
// the state the shockwave logic sees.
fn park_snake(game: &mut Game, head: Point) {
    game.snake = Snake::new(head);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 35 };
}

#[test]
fn test_shockwave_reset_seeds_epicenter_fairly() {
    let game = shock_game(30, 30);

    assert_eq!(game.shock_emits, 0);
    assert_eq!(game.shock_shoves, 0);
    assert_eq!(game.shock_relocs, 0);
    assert_eq!(game.shock_braces, 0);
    assert_eq!(game.shock_brace, 0);
    assert!(game.shock_waves.is_empty());
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let epicenter = game.shock_epicenter.expect("an epicenter must be seeded");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        !game.obstacles.contains(&epicenter),
        "the epicenter must never sit on an obstacle: {epicenter:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&epicenter),
        "the epicenter must never sit on the snake: {epicenter:?}"
    );
    assert_ne!(epicenter, game.food, "the epicenter must never sit on the food");
    assert!(
        !game.mines.contains(&epicenter),
        "the epicenter must never sit on a mine: {epicenter:?}"
    );
    assert!(
        epicenter
            .x
            .abs_diff(spawn.x)
            .saturating_add(epicenter.y.abs_diff(spawn.y))
            >= 5,
        "the epicenter must spawn at least 5 cells from the spawn point: {epicenter:?}"
    );
}

#[test]
fn test_shockwave_emits_ring_every_6_ticks_capped() {
    let mut game = shock_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);

    // update() increments tick_counter first, so 5 makes the next update run
    // tick 6. Emissions fire on ticks 6, 12, 18, 24, 30 and then the cap
    // SHOCK_MAX_WAVES (5) blocks the tick-36 emission.
    for tick in [5_u32, 11, 17, 23, 29, 35] {
        game.state = GameState::Playing;
        park_snake(&mut game, Point { x: 20, y: 20 });
        game.tick_counter = tick;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
    }
    assert_eq!(game.shock_emits, 5, "emissions on ticks 6,12,18,24,30");
    assert_eq!(
        game.shock_waves.len(),
        5,
        "simultaneous rings must be capped at SHOCK_MAX_WAVES"
    );
    assert!(
        game.shock_waves.iter().all(|(_, r)| *r >= 1),
        "every ring grows one cell per tick"
    );
    assert_eq!(game.shock_relocs, 1, "the epicenter relocates on tick 24");
    assert_eq!(game.weather, Weather::Clear);
}

#[test]
fn test_shockwave_ring_shoves_head_radially_outward() {
    let mut game = shock_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    // Epicenter two cells above the post-move head (11,10); the ring grows
    // from radius 1 to 2 during this tick, so the head ends up on the ring.
    game.shock_epicenter = Some(Point { x: 11, y: 8 });
    game.shock_waves = vec![(Point { x: 11, y: 8 }, 1)];

    game.tick_counter = 1; // tick 2: no emission, relocation, or settle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 11 },
        "the ring must shove the head one cell radially outward (Down), head: {:?}",
        game.snake.head()
    );
    assert_eq!(game.shock_shoves, 1, "the shove must be counted");
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a fair shove must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_shockwave_shove_fizzles_when_destination_blocked() {
    let mut game = shock_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    game.shock_epicenter = Some(Point { x: 11, y: 8 });
    game.shock_waves = vec![(Point { x: 11, y: 8 }, 1)];
    // The outward (Down) shove destination (11,11) is walled off
    game.obstacles.insert(Point { x: 11, y: 11 });

    game.tick_counter = 1;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "a shove onto a blocked cell must fizzle, head: {:?}",
        game.snake.head()
    );
    assert_eq!(game.shock_shoves, 0, "a fizzled shove is not counted");
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a fizzled shove must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_shockwave_brace_prevents_shove() {
    let mut game = shock_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    game.shock_epicenter = Some(Point { x: 11, y: 8 });
    game.shock_waves = vec![(Point { x: 11, y: 8 }, 1)];
    game.shock_brace = 5;

    game.tick_counter = 1;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 11, y: 10 },
        "a braced snake must resist the ring, head: {:?}",
        game.snake.head()
    );
    assert_eq!(game.shock_shoves, 0);
    assert_eq!(game.shock_brace, 4, "the brace counts down once per tick");
}

#[test]
fn test_shockwave_settles_at_tick_200() {
    let mut game = shock_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 20, y: 20 });
    game.shock_waves = vec![
        (game.shock_epicenter.unwrap(), 3),
        (game.shock_epicenter.unwrap(), 9),
    ];

    game.tick_counter = 199; // the next update runs tick 200
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.shock_waves.is_empty(),
        "all rings must dissipate at tick 200 of the 250-tick cycle"
    );
}

#[test]
fn test_shockwave_epicenter_relocation_stays_fair() {
    let mut game = shock_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);

    for tick in [23_u32, 47, 71] {
        game.state = GameState::Playing;
        park_snake(&mut game, Point { x: 20, y: 20 });
        game.tick_counter = tick;
        let pre_head = game.snake.head();
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let old_epicenter = game.shock_epicenter;
        let relocs_before = game.shock_relocs;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.shock_relocs > relocs_before,
            "the epicenter must relocate on tick {}",
            tick + 1
        );
        let epi = game.shock_epicenter.expect("an epicenter must exist");
        assert_ne!(Some(epi), old_epicenter, "the epicenter must move");
        assert!(!pre_body.contains(&epi), "never on the snake: {epi:?}");
        assert_ne!(epi, pre_next, "never on the cell the snake is about to enter");
        assert_ne!(epi, game.food, "never on the food");
        assert!(!game.obstacles.contains(&epi), "never on an obstacle");
        assert!(
            epi.x.abs_diff(pre_head.x).saturating_add(epi.y.abs_diff(pre_head.y)) >= 4,
            "the relocated epicenter must keep its distance from snake heads: {epi:?}"
        );
    }
    assert_eq!(game.shock_relocs, 3);
}

#[test]
fn test_shockwave_eating_food_braces() {
    let mut game = shock_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.shock_waves.clear();
    game.auto_pilot = false;

    game.tick_counter = 1; // tick 2: no emission
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.shock_brace,
        Game::SHOCK_BRACE_TICKS,
        "eating food must brace the snakes for SHOCK_BRACE_TICKS"
    );
    assert_eq!(game.shock_braces, 1, "the brace must be counted");
}

#[test]
fn test_shockwave_bot_survives_the_waves() {
    let mut game = shock_game(40, 40);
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
        "Autopilot should survive Shockwave mode (lives: {}, emits: {}, shoves: {}, score: {})",
        game.lives,
        game.shock_emits,
        game.shock_shoves,
        game.score
    );
}

#[test]
fn test_shockwave_persists_through_history_rewind() {
    let mut game = shock_game(30, 30);
    game.shock_epicenter = Some(Point { x: 12, y: 12 });
    game.shock_waves = vec![(Point { x: 12, y: 12 }, 4)];
    game.shock_emits = 7;
    game.shock_shoves = 3;
    game.shock_relocs = 2;
    game.shock_braces = 1;
    game.shock_brace = 9;
    game.save_history_state();
    game.shock_epicenter = None;
    game.shock_waves.clear();
    game.shock_emits = 0;
    game.shock_shoves = 0;
    game.shock_relocs = 0;
    game.shock_braces = 0;
    game.shock_brace = 0;

    game.rewind_time();

    assert_eq!(
        game.shock_epicenter,
        Some(Point { x: 12, y: 12 }),
        "shock_epicenter must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.shock_waves, vec![(Point { x: 12, y: 12 }, 4)]);
    assert_eq!(game.shock_emits, 7);
    assert_eq!(game.shock_shoves, 3);
    assert_eq!(game.shock_relocs, 2);
    assert_eq!(game.shock_braces, 1);
    assert_eq!(game.shock_brace, 9);
}

#[test]
fn test_shockwave_persists_in_save_file() {
    let mut game = shock_game(30, 30);
    game.shock_emits = 9;
    game.shock_shoves = 4;
    game.shock_relocs = 2;
    let path = std::env::temp_dir().join(format!(
        "shockwave_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"shock_emits\":9")
            && json.contains("\"shock_shoves\":4")
            && json.contains("\"shock_relocs\":2")
            && json.contains("\"shock_waves\"")
            && json.contains("\"shock_epicenter\""),
        "SaveState JSON must contain the shockwave fields, got: {}",
        &json[..json.len().min(200)]
    );
}
