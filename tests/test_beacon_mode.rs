use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn beacon_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Beacon;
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

fn park_snake(game: &mut Game, head: Point, dir: Direction) {
    game.snake = Snake::new(head);
    game.snake.direction = dir;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(dir);
}

#[test]
fn test_beacon_reset_seeds_fairly() {
    let game = beacon_game(30, 30);

    assert_eq!(game.beacon_sweeps, 0);
    assert_eq!(game.beacon_shuffles, 0);
    assert_eq!(game.beacon_shades, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let lh = game.beacon.expect("a beacon must be seeded on reset");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        !game.obstacles.contains(&lh),
        "the beacon must never sit on an obstacle: {lh:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&lh),
        "the beacon must never sit on the snake: {lh:?}"
    );
    assert_ne!(lh, game.food, "the beacon must never sit on the food");
    assert!(
        lh.x.abs_diff(spawn.x).saturating_add(lh.y.abs_diff(spawn.y)) >= 5,
        "the beacon must spawn at least 5 cells from the spawn point: {lh:?}"
    );
    assert!(
        !game.beacon_beam.is_empty(),
        "the seeded beam must light at least one cell"
    );
    let head = game.snake.head();
    let next = Game::calculate_next_head_dir(head, game.snake.direction);
    assert!(
        !game.beacon_beam.contains(&head) && !game.beacon_beam.contains(&next),
        "the seeded beam must never cover a snake head or the cell about to be entered"
    );
    for p in game.beacon_beam.iter().chain(game.beacon_next_beam.iter()) {
        assert!(p.x < 30 && p.y < 30, "beam cells must be in bounds: {p:?}");
        assert!(
            !game.obstacles.contains(p),
            "the beam must stop at walls, not light them: {p:?}"
        );
    }
}

#[test]
fn test_beacon_beam_is_blocked_by_walls() {
    let mut game = beacon_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.beacon = Some(Point { x: 5, y: 5 });
    game.beacon_dir = 2; // E
    game.obstacles.insert(Point { x: 8, y: 5 });
    game.beacon_beam = game.beacon_beam_cells(Point { x: 5, y: 5 }, 2);

    assert!(game.beacon_beam.contains(&Point { x: 6, y: 5 }));
    assert!(game.beacon_beam.contains(&Point { x: 7, y: 5 }));
    assert!(
        !game.beacon_beam.contains(&Point { x: 8, y: 5 }),
        "the wall cell itself must not be lit"
    );
    assert!(
        !game.beacon_beam.contains(&Point { x: 9, y: 5 }),
        "the beam must stop at the wall"
    );
}

#[test]
fn test_beacon_entering_the_beam_kills() {
    let mut game = beacon_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    // Beam pointing east along row 10 from (5,10)
    game.beacon = Some(Point { x: 5, y: 10 });
    game.beacon_dir = 2; // E
    game.beacon_beam = game.beacon_beam_cells(Point { x: 5, y: 10 }, 2);
    assert!(game.beacon_beam.contains(&Point { x: 10, y: 10 }));
    // The snake at (10,9) moves down into the lit cell (10,10)
    park_snake(&mut game, Point { x: 10, y: 9 }, Direction::Down);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a lit beam cell must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into the beam"
    );
}

#[test]
fn test_beacon_sweep_advances_when_fair() {
    let mut game = beacon_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.beacon = Some(Point { x: 5, y: 5 });
    game.beacon_dir = 1; // NE
    game.beacon_beam = game.beacon_beam_cells(Point { x: 5, y: 5 }, 1);
    // Snake far from the next (east) ray
    park_snake(&mut game, Point { x: 3, y: 3 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 5; // the next update runs tick 6: a scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(
        game.beacon_dir, 2,
        "the beam must advance one compass step on tick 6"
    );
    assert_eq!(game.beacon_sweeps, 1);
    assert!(
        game.beacon_beam.contains(&Point { x: 6, y: 5 }),
        "the new east beam must light (6,5): {:?}",
        game.beacon_beam
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a fair sweep must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_beacon_never_sweeps_onto_a_snake() {
    let mut game = beacon_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.beacon = Some(Point { x: 5, y: 5 });
    game.beacon_dir = 1; // NE; next sweep would go E along row 5
    game.beacon_beam = game.beacon_beam_cells(Point { x: 5, y: 5 }, 1);
    // The snake's head sits on the would-be east ray: the sweep must hold
    park_snake(&mut game, Point { x: 10, y: 5 }, Direction::Down);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 5; // the next update runs tick 6: a scheduled sweep
    game.state = GameState::Playing;
    let pre_head = game.snake.head();
    let pre_next = Game::calculate_next_head_dir(pre_head, game.snake.direction);
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(
        game.beacon_dir, 1,
        "the beam must hold its direction instead of sweeping onto a snake"
    );
    assert_eq!(game.beacon_sweeps, 0, "a held beam is not a sweep");
    assert!(
        !game.beacon_beam.contains(&pre_head)
            && !game.beacon_beam.contains(&pre_next),
        "the held beam must not cover the head or the cell about to be entered"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the fairness hold must keep the snake alive (lives: {})",
        game.lives
    );
}

#[test]
fn test_beacon_relocation_every_24_ticks_stays_fair() {
    let mut game = beacon_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 23 makes the next update run
    // tick 24. The relocation fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [23_u32, 47, 71, 95, 119] {
        game.state = GameState::Playing;
        game.obstacles.clear();
        park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        let pre_obstacles: std::collections::HashSet<Point> = game.obstacles.clone();
        let shuffles_before = game.beacon_shuffles;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.beacon_shuffles > shuffles_before,
            "a beacon relocation must happen on tick {}",
            tick + 1
        );
        let lh = game.beacon.expect("the beacon must exist");
        assert!(
            !pre_obstacles.contains(&lh),
            "the relocated beacon must not sit on an obstacle: {lh:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(&lh),
            "the relocated beacon must not sit on the snake: {lh:?}"
        );
        assert_ne!(
            lh, pre_next,
            "the relocated beacon must not sit on the cell the snake is about to enter"
        );
        assert_ne!(lh, pre_food, "the relocated beacon must not sit on the food");
        assert!(
            lh.x.abs_diff(pre_head.x).saturating_add(lh.y.abs_diff(pre_head.y)) >= 4,
            "the relocated beacon must keep its distance from snake heads: {lh:?}"
        );
        assert!(
            !game.beacon_beam.contains(&pre_head) && !game.beacon_beam.contains(&pre_next),
            "the re-rolled beam must never cover a head or the cell about to be entered"
        );
    }
    assert_eq!(game.beacon_shuffles, 5);
}

#[test]
fn test_beacon_eating_food_shades_the_lamp() {
    let mut game = beacon_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.beacon = Some(Point { x: 5, y: 5 });
    game.beacon_dir = 2;
    game.beacon_beam = game.beacon_beam_cells(Point { x: 5, y: 5 }, 2);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.beacon_shades, 1, "eating food must shade the lamp once");
    assert!(
        game.beacon_dark > 0,
        "the lamp must be dark after eating (dark: {})",
        game.beacon_dark
    );
    assert!(
        game.beacon_beam.is_empty(),
        "a shaded lamp has no lit beam"
    );
}

#[test]
fn test_beacon_beam_sears_the_food() {
    let mut game = beacon_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.beacon = Some(Point { x: 5, y: 10 });
    game.beacon_dir = 2; // E along row 10
    game.beacon_beam = game.beacon_beam_cells(Point { x: 5, y: 10 }, 2);
    game.food = Point { x: 10, y: 10 }; // right on the beam
    park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no sweep, but the beam is recomputed
    game.state = GameState::Playing;
    game.update();

    assert_ne!(
        game.food,
        Point { x: 10, y: 10 },
        "the beam must sear the food off its ray"
    );
    assert!(
        !game.beacon_beam.contains(&game.food),
        "the respawned food must not sit on the beam: {:?}",
        game.food
    );
}

#[test]
fn test_beacon_bot_survives_the_beam() {
    let mut game = beacon_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        assert!(
            game.state != GameState::Playing
                || !game.beacon_beam.contains(&game.snake.head()),
            "the autopilot must never stand in the lit beam (head: {:?}, dir: {})",
            game.snake.head(),
            game.beacon_dir
        );
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Beacon mode (lives: {}, sweeps: {}, relocs: {}, score: {})",
        game.lives,
        game.beacon_sweeps,
        game.beacon_shuffles,
        game.score
    );
}

#[test]
fn test_beacon_persists_through_history_rewind() {
    let mut game = beacon_game(30, 30);
    game.beacon = Some(Point { x: 12, y: 12 });
    game.beacon_dir = 5;
    game.beacon_sweeps = 7;
    game.beacon_shuffles = 3;
    game.beacon_shades = 2;
    game.beacon_dark = 4;
    game.beacon_beam.insert(Point { x: 11, y: 13 });
    game.beacon_next_beam.insert(Point { x: 13, y: 13 });
    game.save_history_state();
    game.beacon = None;
    game.beacon_dir = 0;
    game.beacon_sweeps = 0;
    game.beacon_shuffles = 0;
    game.beacon_shades = 0;
    game.beacon_dark = 0;
    game.beacon_beam.clear();
    game.beacon_next_beam.clear();

    game.rewind_time();

    assert_eq!(
        game.beacon,
        Some(Point { x: 12, y: 12 }),
        "the beacon must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.beacon_dir, 5);
    assert_eq!(game.beacon_sweeps, 7);
    assert_eq!(game.beacon_shuffles, 3);
    assert_eq!(game.beacon_shades, 2);
    assert_eq!(game.beacon_dark, 4);
    assert!(game.beacon_beam.contains(&Point { x: 11, y: 13 }));
    assert!(game.beacon_next_beam.contains(&Point { x: 13, y: 13 }));
}

#[test]
fn test_beacon_persists_in_save_file() {
    let mut game = beacon_game(30, 30);
    game.beacon = Some(Point { x: 12, y: 12 });
    game.beacon_sweeps = 9;
    game.beacon_shuffles = 4;
    game.beacon_shades = 2;
    let path = std::env::temp_dir().join(format!(
        "beacon_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"beacon_sweeps\":9")
            && json.contains("\"beacon_shuffles\":4")
            && json.contains("\"beacon_shades\":2")
            && json.contains("\"beacon_beam\"")
            && json.contains("\"beacon_next_beam\"")
            && json.contains("\"beacon_dir\""),
        "SaveState JSON must contain the beacon fields, got: {}",
        &json[..json.len().min(200)]
    );
}
