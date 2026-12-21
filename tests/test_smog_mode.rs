use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn smog_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.mode = GameMode::Smog;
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

// Block the ambient portal/mine spawners so single-tick step tests are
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

fn park_snake(game: &mut Game, head: Point, dir: Direction) {
    game.snake = Snake::new(head);
    game.snake.direction = dir;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(dir);
}

#[test]
fn test_smog_reset_seeds_cloud_fairly() {
    let game = smog_game(30, 30);

    assert_eq!(game.smog_drifts, 0);
    assert_eq!(game.smog_puffs, 0);
    assert_eq!(game.smog_vents, 0);
    assert_eq!(game.smog_dispersals, 0);
    assert!(
        !game.smog_cells.is_empty(),
        "reset must seed a smog cloud"
    );
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    let cap = (30usize * 30) / Game::SMOG_MAX_DIVISOR;
    assert!(
        game.smog_cells.len() <= cap,
        "seeded smog must respect the board cap ({cap})"
    );
    for cell in &game.smog_cells {
        assert!(
            game.obstacles.contains(cell),
            "every smog cell must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "smog must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "smog must never sit on the food");
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y)) >= 5,
            "smog must spawn at least 5 cells from the spawn point: {cell:?}"
        );
    }
}

#[test]
fn test_smog_forces_clear_weather() {
    let mut game = smog_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.weather = Weather::Storm;
    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();
    // A tick where the snake dies short-circuits update_tick before the mode
    // managers run, so run another tick with the game kept alive.
    keep_playing(&mut game);
    game.update();
    keep_playing(&mut game);
    assert_eq!(
        game.weather,
        Weather::Clear,
        "Smog mode must pin clear skies so the cloud stays visible"
    );
}

#[test]
fn test_smog_step_every_6_ticks_stays_fair() {
    let mut game = smog_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    let cap = (40usize * 40) / Game::SMOG_MAX_DIVISOR;

    // update() increments tick_counter first, so setting tick_counter = n - 1
    // makes the next update run tick n. The smog steps on every 6th tick.
    let steps_before = game.smog_drifts + game.smog_puffs;
    for tick in [5_u32, 11, 17, 23, 29, 35, 41, 47] {
        game.state = GameState::Playing;
        park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let pre_head = game.snake.head();
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_next = Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        let pre_tiles: std::collections::HashSet<Point> = game.smog_cells.clone();
        let pre_drifts = game.smog_drifts;

        game.update();

        assert_eq!(game.tick_counter, tick + 1);
        assert!(game.smog_cells.len() <= cap, "cap must hold after the step");
        if game.smog_drifts > pre_drifts {
            assert_eq!(
                game.smog_cells.len(),
                pre_tiles.len(),
                "a drift moves the whole cloud without changing its size"
            );
        }
        for cell in &game.smog_cells {
            assert!(
                game.obstacles.contains(cell),
                "smog must stay mirrored into obstacles: {cell:?}"
            );
            if pre_tiles.contains(cell) {
                continue; // only newly added cells need the fairness checks
            }
            assert!(
                !pre_body.contains(cell),
                "new smog must not land on the snake body: {cell:?}"
            );
            assert_ne!(
                *cell, pre_next,
                "new smog must not land on the cell the snake is about to enter: {cell:?}"
            );
            assert_ne!(*cell, pre_food, "new smog must not land on the food");
            assert!(
                !game.snake.body_map.contains_key(cell) || pre_body.contains(cell),
                "new smog must not land on the current snake: {cell:?}"
            );
        }
    }
    assert!(
        game.smog_drifts + game.smog_puffs > steps_before,
        "the smog must have drifted or billowed across the step ticks"
    );
}

#[test]
fn test_smog_never_lands_on_next_head_over_many_ticks() {
    let mut game = smog_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    game.food = Point { x: 35, y: 35 };
    pin_ambient_spawners(&mut game);

    for tick in 0..120_u32 {
        game.state = GameState::Playing;
        park_snake(&mut game, Point { x: 8, y: 15 }, Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let pre_head = game.snake.head();
        let pre_next = Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        game.update();
        if game.lives == 0 {
            game.lives = 3;
            game.state = GameState::Playing;
            continue;
        }
        for cell in &game.smog_cells {
            assert_ne!(
                *cell, pre_next,
                "tick {tick}: smog landed on the about-to-enter cell {pre_next:?}"
            );
            assert!(
                !pre_body.contains(cell),
                "tick {tick}: smog landed on the snake body at {cell:?}"
            );
        }
    }
}

#[test]
fn test_smog_dispersal_at_tick_200_clears_tiles_and_obstacles() {
    let mut game = smog_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.obstacles.clear();
    game.smog_cells.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    // Seed a couple of smog cells manually
    game.smog_cells.insert(Point { x: 15, y: 15 });
    game.obstacles.insert(Point { x: 15, y: 15 });
    game.smog_cells.insert(Point { x: 16, y: 15 });
    game.obstacles.insert(Point { x: 16, y: 15 });
    assert_eq!(game.smog_cells.len(), 2);
    assert_eq!(game.smog_dispersals, 0);

    // tick 199 -> update runs tick 200, which disperses the whole cloud
    game.tick_counter = 199;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.smog_dispersals, 1, "the dispersal must be counted");
    assert!(
        game.smog_cells.is_empty(),
        "all smog must disperse at tick 200, got {:?}",
        game.smog_cells
    );
    assert!(
        !game.obstacles.contains(&Point { x: 15, y: 15 })
            && !game.obstacles.contains(&Point { x: 16, y: 15 }),
        "dispersed smog must be removed from obstacles too"
    );
}

#[test]
fn test_smog_reseeds_after_dispersal_on_a_step_tick() {
    let mut game = smog_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(13);
    game.obstacles.clear();
    game.smog_cells.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    // Dispersal happens at tick 200; tick 204 is the next 6th-tick step.
    game.tick_counter = 203;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 204);
    assert!(
        !game.smog_cells.is_empty(),
        "a fresh smog bank must roll in on the first step tick after a dispersal"
    );
    for cell in &game.smog_cells {
        assert!(
            game.obstacles.contains(cell),
            "reseeded smog must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "reseeded smog must not sit on the snake: {cell:?}"
        );
    }
}

#[test]
fn test_smog_cap_is_never_exceeded() {
    let mut game = smog_game(10, 10);
    game.rng = rand::rngs::StdRng::seed_from_u64(1);
    game.obstacles.clear();
    game.smog_cells.clear();
    game.auto_pilot = false;
    game.lives = 99;
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 5, y: 5 }, Direction::Right);
    game.food = Point { x: 8, y: 8 };
    let cap = (10usize * 10) / Game::SMOG_MAX_DIVISOR; // 12
    // Fill the board up to the cap with smog (mirrored into obstacles),
    // avoiding the snake head.
    let mut placed = 0usize;
    'outer: for y in 1..9u16 {
        for x in 1..9u16 {
            let p = Point { x, y };
            if p == (Point { x: 5, y: 5 }) {
                continue;
            }
            if game.obstacles.insert(p) {
                game.smog_cells.insert(p);
                placed += 1;
                if placed >= cap {
                    break 'outer;
                }
            }
        }
    }
    assert_eq!(game.smog_cells.len(), cap);

    // Tick 6 is a step tick, but the cap guard must prevent any growth.
    game.tick_counter = 5;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(
        game.smog_cells.len(),
        cap,
        "a billow must not exceed the cap ({cap})"
    );
    assert_eq!(
        game.smog_puffs, 0,
        "no billow may be counted when already at the cap"
    );
}

#[test]
fn test_smog_eating_food_vents_the_cloud_around_the_eaten_cell() {
    let mut game = smog_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.smog_cells.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 11, y: 10 }; // the snake eats here on tick 1
    // Smog cells at Manhattan distance 1, 1, 2 and 3 from the eaten cell (11,10)
    game.smog_cells.insert(Point { x: 12, y: 10 });
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.smog_cells.insert(Point { x: 11, y: 11 });
    game.obstacles.insert(Point { x: 11, y: 11 });
    game.smog_cells.insert(Point { x: 13, y: 10 });
    game.obstacles.insert(Point { x: 13, y: 10 });
    game.smog_cells.insert(Point { x: 14, y: 10 });
    game.obstacles.insert(Point { x: 14, y: 10 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled step
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    for vented in [
        Point { x: 12, y: 10 },
        Point { x: 11, y: 11 },
        Point { x: 13, y: 10 },
    ] {
        assert!(
            !game.smog_cells.contains(&vented),
            "eating food must vent the smog at {vented:?}, got {:?}",
            game.smog_cells
        );
        assert!(
            !game.obstacles.contains(&vented),
            "vented smog must be removed from obstacles too: {vented:?}"
        );
    }
    assert!(
        game.smog_cells.contains(&Point { x: 14, y: 10 }),
        "smog outside the vent radius must survive"
    );
    assert_eq!(game.smog_vents, 3, "the three vented cells must be counted");
}

#[test]
fn test_smog_kills_on_entry() {
    let mut game = smog_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.obstacles.clear();
    game.smog_cells.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    // Smog (a hard obstacle) sits on the cell the snake is about to enter
    game.smog_cells.insert(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    let lives_before = game.lives;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();

    assert!(
        game.lives < lives_before || game.state != GameState::Playing,
        "entering smog must kill the snake (lives: {}/{})",
        game.lives,
        lives_before
    );
}

#[test]
fn test_smog_is_safe_final_p_rejects_cloud_cells() {
    let game = smog_game(30, 30);
    let cell = *game.smog_cells.iter().next().expect("seeded smog");
    assert!(
        !game.is_safe_final_p(cell, 0, 0),
        "is_safe_final_p must treat a smog cell as unsafe (hard obstacle)"
    );
}

#[test]
fn test_smog_bot_survives_the_drifting_cloud() {
    let mut game = smog_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(2024);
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
        "Autopilot should survive Smog mode (lives: {}, drifts: {}, puffs: {}, vents: {}, score: {})",
        game.lives,
        game.smog_drifts,
        game.smog_puffs,
        game.smog_vents,
        game.score
    );
    assert!(
        game.smog_drifts + game.smog_puffs > 0,
        "the smog must actually have stepped during the bot run"
    );
}

#[test]
fn test_smog_persists_through_history_rewind() {
    let mut game = smog_game(30, 30);
    game.smog_drifts = 7;
    game.smog_puffs = 3;
    game.smog_vents = 2;
    game.smog_dispersals = 1;
    game.smog_cells.insert(Point { x: 12, y: 12 });
    game.save_history_state();
    game.smog_drifts = 0;
    game.smog_puffs = 0;
    game.smog_vents = 0;
    game.smog_dispersals = 0;
    game.smog_cells.clear();

    game.rewind_time();

    assert_eq!(
        game.smog_drifts, 7,
        "smog_drifts must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.smog_puffs, 3);
    assert_eq!(game.smog_vents, 2);
    assert_eq!(game.smog_dispersals, 1);
    assert!(
        game.smog_cells.contains(&Point { x: 12, y: 12 }),
        "smog_cells must survive a time-rewind through HistoryState"
    );
}
