use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn roundabout_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Roundabout;
    game.reset();
    game.xp_to_next_level = u32::MAX; // keep the game in Playing state while the bot eats
    game
}

// Replace the seeded ring with a deterministic radius-5 ring around the center
fn pin_ring(game: &mut Game, width: u16, height: u16) {
    game.obstacles.clear();
    game.roundabout_ring.clear();
    let cx = width / 2;
    let cy = height / 2;
    let r = 5_u16;
    game.roundabout_center = Point { x: cx, y: cy };
    game.roundabout_radius = r;
    for x in cx - r..=cx + r {
        for y in cy - r..=cy + r {
            if x.abs_diff(cx).max(y.abs_diff(cy)) == r {
                game.roundabout_ring.insert(Point { x, y });
            }
        }
    }
    game.roundabout_clockwise = true;
    game.roundabout_flips = 0;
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
fn test_roundabout_reset_seeds_ring_fairly() {
    let game = roundabout_game(30, 30);

    assert_eq!(game.roundabout_flips, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.roundabout_center, Point { x: 15, y: 15 });
    let r = game.roundabout_radius;
    assert!((2..=7).contains(&r), "radius must be in [2, 30/4=7], got {r}");
    assert_eq!(game.roundabout_ring.len(), 8 * usize::from(r));
    for p in &game.roundabout_ring {
        assert_eq!(
            p.x.abs_diff(15).max(p.y.abs_diff(15)),
            r,
            "every ring cell must sit at Chebyshev distance r from the center: {p:?}"
        );
        assert!(
            !game.obstacles.contains(p),
            "the ring must never sit on an obstacle: {p:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(p),
            "the ring must never sit on the snake: {p:?}"
        );
        assert_ne!(*p, game.food, "the ring must never sit on the food");
    }
    // Every ring cell carries a valid flow tangent
    for p in &game.roundabout_ring {
        assert!(
            game.roundabout_tangent(*p).is_some(),
            "every ring cell must have a flow tangent: {p:?}"
        );
    }
}

#[test]
fn test_roundabout_tangent_directions() {
    let mut game = roundabout_game(30, 30);
    pin_ring(&mut game, 30, 30);
    // center (15,15), radius 5
    game.roundabout_clockwise = true;
    // Clockwise (screen coordinates): top edge -> right, right edge -> down,
    // bottom edge -> left, left edge -> up, corners turn the corner
    assert_eq!(
        game.roundabout_tangent(Point { x: 15, y: 10 }),
        Some(Direction::Right)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 20, y: 15 }),
        Some(Direction::Down)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 15, y: 20 }),
        Some(Direction::Left)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 10, y: 15 }),
        Some(Direction::Up)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 10, y: 10 }),
        Some(Direction::Right)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 20, y: 10 }),
        Some(Direction::Down)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 20, y: 20 }),
        Some(Direction::Left)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 10, y: 20 }),
        Some(Direction::Up)
    );
    // Counter-clockwise is the exact reverse
    game.roundabout_clockwise = false;
    assert_eq!(
        game.roundabout_tangent(Point { x: 15, y: 10 }),
        Some(Direction::Left)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 20, y: 15 }),
        Some(Direction::Up)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 15, y: 20 }),
        Some(Direction::Right)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 10, y: 15 }),
        Some(Direction::Down)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 10, y: 10 }),
        Some(Direction::Down)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 20, y: 10 }),
        Some(Direction::Left)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 20, y: 20 }),
        Some(Direction::Up)
    );
    assert_eq!(
        game.roundabout_tangent(Point { x: 10, y: 20 }),
        Some(Direction::Right)
    );
    // Off-ring cells have no tangent
    assert_eq!(game.roundabout_tangent(Point { x: 15, y: 15 }), None);
}

#[test]
fn test_roundabout_circulating_with_the_flow_survives() {
    let mut game = roundabout_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ring(&mut game, 30, 30);
    pin_ambient_spawners(&mut game);
    // Top edge of the ring at (15,10); clockwise flow points right
    park_snake(&mut game, Point { x: 15, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled reversal
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 16, y: 10 },
        "circulating with the flow must be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "moving with the flow must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_roundabout_against_the_flow_kills() {
    let mut game = roundabout_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ring(&mut game, 30, 30);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    // Top edge of the ring at (15,10); clockwise flow points right, so
    // moving left goes ring-to-ring against the flow: a wall hit
    park_snake(&mut game, Point { x: 15, y: 10 }, Direction::Left);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled reversal
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "driving around the ring against the flow must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after going the wrong way around the ring"
    );
}

#[test]
fn test_roundabout_entering_and_leaving_the_ring_is_free() {
    let mut game = roundabout_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ring(&mut game, 30, 30);
    pin_ambient_spawners(&mut game);
    // Off-ring cell just left of the ring: entering the ring is free
    park_snake(&mut game, Point { x: 9, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 10, y: 10 },
        "entering the ring from outside must always be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(game.state == GameState::Playing && game.lives > 0);

    // Leaving the ring radially is free too: head on the left edge, moving out
    park_snake(&mut game, Point { x: 10, y: 15 }, Direction::Left);
    game.tick_counter = 1;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 9, y: 15 },
        "leaving the ring radially must always be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(game.state == GameState::Playing && game.lives > 0);
}

#[test]
fn test_roundabout_flow_reverses_every_24_ticks_and_redirects_riders() {
    let mut game = roundabout_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    pin_ring(&mut game, 40, 40);
    game.roundabout_clockwise = true;
    game.auto_pilot = false;

    for tick in [23_u32, 47, 71] {
        game.state = GameState::Playing;
        // Park the snake on the top edge circulating with the flow
        park_snake(&mut game, Point { x: 20, y: 15 }, Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let cw_before = game.roundabout_clockwise;
        let flips_before = game.roundabout_flips;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert_ne!(
            game.roundabout_clockwise, cw_before,
            "the flow must reverse on tick {}",
            tick + 1
        );
        assert_eq!(game.roundabout_flips, flips_before + 1);
        // The rider is redirected onto the new tangent and moves with the new
        // flow in the same tick (top edge: Right when CW, Left when CCW)
        let tangent = game
            .roundabout_tangent(Point { x: 20, y: 15 })
            .expect("the top-edge ring cell must have a tangent");
        assert_eq!(game.snake.direction, tangent);
        assert_eq!(
            game.snake.head(),
            Game::calculate_next_head_dir(Point { x: 20, y: 15 }, tangent)
        );
        // Riding on after the reversal must not kill the snake cheaply
        game.update();
        assert!(
            game.state == GameState::Playing && game.lives > 0,
            "the scheduled reversal must never kill a rider cheaply (lives: {}, head: {:?})",
            game.lives,
            game.snake.head()
        );
    }
    assert_eq!(game.roundabout_flips, 3);
}

#[test]
fn test_roundabout_eating_food_reverses_the_flow() {
    let mut game = roundabout_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ring(&mut game, 30, 30);
    pin_ambient_spawners(&mut game);
    game.roundabout_clockwise = true;
    // Snake on the top edge moving right (with the flow) onto the food
    park_snake(&mut game, Point { x: 15, y: 10 }, Direction::Right);
    game.food = Point { x: 16, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled reversal
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.roundabout_flips, 1, "eating food must reverse the flow once");
    assert!(
        !game.roundabout_clockwise,
        "eating food must flip clockwise -> counter-clockwise"
    );
}

#[test]
fn test_roundabout_scraps_ring_cells_under_fresh_obstacles() {
    let mut game = roundabout_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    pin_ring(&mut game, 30, 30);
    // Something else (e.g. a meteor) drops an obstacle on a ring cell
    game.obstacles.insert(Point { x: 15, y: 10 });

    game.tick_counter = 0; // tick 1: no reversal
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.roundabout_ring.contains(&Point { x: 15, y: 10 }),
        "a ring cell under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_roundabout_bot_survives_the_ring() {
    let mut game = roundabout_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        let prev_head = game.snake.head();
        game.update();
        if game.state == GameState::Playing {
            let head = game.snake.head();
            let to = Game::calculate_next_head_dir(head, game.snake.direction);
            // Only a snake that was already riding the ring must keep moving
            // with the flow on its next ring-to-ring step; a snake that just
            // entered the ring radially may still face along the ring.
            if game.roundabout_ring.contains(&prev_head)
                && game.roundabout_ring.contains(&head)
                && game.roundabout_ring.contains(&to)
            {
                assert_eq!(
                    game.roundabout_tangent(head),
                    Some(game.snake.direction),
                    "the autopilot must only ever ride the ring with the flow (head: {head:?})"
                );
            }
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive the Roundabout (lives: {}, flips: {}, score: {})",
        game.lives,
        game.roundabout_flips,
        game.score
    );
}

#[test]
fn test_roundabout_persists_through_history_rewind() {
    let mut game = roundabout_game(30, 30);
    pin_ring(&mut game, 30, 30);
    game.roundabout_flips = 7;
    game.roundabout_clockwise = false;
    game.save_history_state();
    game.roundabout_flips = 0;
    game.roundabout_clockwise = true;
    game.roundabout_ring.clear();

    game.rewind_time();

    assert_eq!(
        game.roundabout_flips, 7,
        "roundabout_flips must survive a time-rewind through HistoryState"
    );
    assert!(
        !game.roundabout_clockwise,
        "roundabout_clockwise must survive a time-rewind through HistoryState"
    );
    assert_eq!(
        game.roundabout_ring.len(),
        8 * usize::from(game.roundabout_radius),
        "roundabout_ring must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_roundabout_persists_in_save_file() {
    let mut game = roundabout_game(30, 30);
    pin_ring(&mut game, 30, 30);
    game.roundabout_flips = 9;
    game.roundabout_clockwise = false;
    let path = std::env::temp_dir().join(format!(
        "roundabout_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"roundabout_flips\":9")
            && json.contains("\"roundabout_clockwise\":false")
            && json.contains("\"roundabout_ring\"")
            && json.contains("\"roundabout_center\"")
            && json.contains("\"roundabout_radius\""),
        "SaveState JSON must contain the roundabout fields, got: {}",
        &json[..json.len().min(200)]
    );
}
