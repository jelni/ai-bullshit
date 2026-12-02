use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn hourglass_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Hourglass;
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
// The pinned cells sit deep inside the board (ring 12), never on the outer
// rings the walls close over.
fn pin_ambient_spawners(game: &mut Game) {
    game.portals = Some((Point { x: 27, y: 27 }, Point { x: 28, y: 28 }));
    game.mines.insert(Point { x: 20, y: 20 });
    game.mines.insert(Point { x: 21, y: 20 });
    game.mines.insert(Point { x: 22, y: 20 });
    game.mines.insert(Point { x: 23, y: 20 });
    game.mines.insert(Point { x: 24, y: 20 });
}

fn ring_of(width: u16, height: u16, p: Point) -> u16 {
    p.x.min(width - 1 - p.x).min(p.y.min(height - 1 - p.y))
}

fn ring_cells(width: u16, height: u16, ring: u16) -> Vec<Point> {
    let mut cells = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if ring_of(width, height, Point { x, y }) == ring {
                cells.push(Point { x, y });
            }
        }
    }
    cells
}

fn park_snake(game: &mut Game, p: Point, dir: Direction) {
    game.snake = Snake::new(p);
    game.snake.direction = dir;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(dir);
}

#[test]
fn test_hourglass_reset_starts_fully_open() {
    let game = hourglass_game(30, 30);

    assert_eq!(game.hourglass_ring, 0);
    assert!(game.hourglass_walls.is_empty());
    assert_eq!(game.hourglass_closes, 0);
    assert_eq!(game.hourglass_reopens, 0);
    assert_eq!(game.hourglass_braces, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
}

#[test]
fn test_hourglass_walls_close_every_12_ticks() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.bonus_food = None;
    game.poison_food = None;
    game.power_up = None;
    game.xp_gems.clear();
    game.auto_pilot = false;

    game.tick_counter = 11; // the next update runs tick 12: the first closure
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 12);
    assert_eq!(game.hourglass_ring, 1, "the walls must close one ring on tick 12");
    assert_eq!(game.hourglass_closes, 1);
    let expected: std::collections::HashSet<Point> = ring_cells(30, 30, 1).into_iter().collect();
    assert_eq!(
        game.hourglass_walls.len(),
        expected.len(),
        "every fair ring-1 cell must become a wall"
    );
    for p in &game.hourglass_walls {
        assert_eq!(ring_of(30, 30, *p), 1, "walls must sit on ring 1: {p:?}");
        assert!(
            game.obstacles.contains(p),
            "every wall must be mirrored into obstacles: {p:?}"
        );
    }
    // A second closure on tick 24 closes ring 2
    game.tick_counter = 23;
    game.state = GameState::Playing;
    game.update();
    assert_eq!(game.hourglass_ring, 2);
    assert_eq!(game.hourglass_closes, 2);
    for p in &game.hourglass_walls {
        assert!(
            ring_of(30, 30, *p) <= 2,
            "walls must sit on rings 1..=2: {p:?}"
        );
    }
}

#[test]
fn test_hourglass_closure_postpones_when_a_snake_is_on_the_ring() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // The snake camps on ring 1: the walls must hold and never close onto it
    park_snake(&mut game, Point { x: 1, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 11; // next update runs tick 12
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.hourglass_ring, 0,
        "the closure must be postponed while a snake stands on the ring"
    );
    assert_eq!(game.hourglass_closes, 0);
    assert!(game.hourglass_walls.is_empty());
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a postponed closure must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_hourglass_closure_postpones_when_food_is_on_the_ring() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 1, y: 1 }; // ring 1: the food must not get sealed inside a wall
    game.auto_pilot = false;

    game.tick_counter = 11;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.hourglass_ring, 0,
        "the closure must be postponed while the food sits on the ring"
    );
    assert_eq!(game.hourglass_closes, 0);
}

#[test]
fn test_hourglass_walls_reexpand_at_tick_200() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    // Simulate two closed rings
    for ring in 1..=2_u16 {
        for p in ring_cells(30, 30, ring) {
            game.hourglass_walls.insert(p);
            game.obstacles.insert(p);
        }
    }
    game.hourglass_ring = 2;
    game.hourglass_closes = 2;

    game.tick_counter = 199; // the next update runs tick 200 of the 250-tick cycle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.hourglass_ring, 0, "the walls must fully re-expand at tick 200");
    assert!(game.hourglass_walls.is_empty());
    assert_eq!(game.hourglass_reopens, 1);
    for p in ring_cells(30, 30, 1).into_iter().chain(ring_cells(30, 30, 2)) {
        assert!(
            !game.obstacles.contains(&p),
            "re-expanded ring cells must leave obstacles: {p:?}"
        );
    }
}

#[test]
fn test_hourglass_eating_food_braces_one_ring_open() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;
    // One closed ring already
    for p in ring_cells(30, 30, 1) {
        game.hourglass_walls.insert(p);
        game.obstacles.insert(p);
    }
    game.hourglass_ring = 1;

    game.tick_counter = 0; // tick 1: no scheduled closure
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.hourglass_braces, 1, "eating food must brace the walls");
    assert_eq!(
        game.hourglass_ring, 0,
        "bracing must re-open the outermost closed ring"
    );
    assert!(game.hourglass_walls.is_empty());
    for p in ring_cells(30, 30, 1) {
        assert!(
            !game.obstacles.contains(&p),
            "braced ring cells must leave obstacles: {p:?}"
        );
    }
}

#[test]
fn test_hourglass_wall_is_lethal_like_an_obstacle() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, Point { x: 10, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    // A closed wall cell right in front of the snake
    game.hourglass_walls.insert(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });
    game.hourglass_ring = 10;

    game.tick_counter = 0; // tick 1: no scheduled closure
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "driving into a closed hourglass wall must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after hitting a closed wall"
    );
}

#[test]
fn test_hourglass_ring_is_capped_leaving_a_playable_core() {
    let mut game = hourglass_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, Point { x: 15, y: 15 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;
    // max ring for 30x30 = 30/2 - 4 = 11
    game.hourglass_ring = 11;

    game.tick_counter = 11; // tick 12: the close attempt must be capped
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.hourglass_ring, 11,
        "the ring must never close past the cap, a playable core stays open"
    );
    assert_eq!(game.hourglass_closes, 0);
}

#[test]
fn test_hourglass_warning_cells_telegraph_the_next_ring() {
    let mut game = hourglass_game(30, 30);
    // Nothing closed yet: the telegraph shows ring 1 (minus pre-existing obstacles)
    let warnings = game.hourglass_warning_cells();
    let expected1: Vec<Point> = ring_cells(30, 30, 1)
        .into_iter()
        .filter(|p| !game.obstacles.contains(p))
        .collect();
    assert_eq!(warnings.len(), expected1.len());
    for p in &warnings {
        assert_eq!(ring_of(30, 30, *p), 1);
    }
    // With ring 1 closed, the telegraph shows ring 2
    for p in ring_cells(30, 30, 1) {
        game.hourglass_walls.insert(p);
    }
    game.hourglass_ring = 1;
    let warnings = game.hourglass_warning_cells();
    let expected2: Vec<Point> = ring_cells(30, 30, 2)
        .into_iter()
        .filter(|p| !game.obstacles.contains(p))
        .collect();
    assert_eq!(warnings.len(), expected2.len());
    for p in &warnings {
        assert_eq!(ring_of(30, 30, *p), 2);
        assert!(!game.hourglass_walls.contains(p));
    }
}

#[test]
fn test_hourglass_bot_survives_the_closing_arena() {
    let mut game = hourglass_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        for cell in &game.snake.body {
            assert!(
                !game.hourglass_walls.contains(cell),
                "a snake body cell must never end up inside a closed wall: {cell:?}"
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Hourglass (lives: {}, ring: {}, closes: {}, reopens: {}, score: {})",
        game.lives,
        game.hourglass_ring,
        game.hourglass_closes,
        game.hourglass_reopens,
        game.score
    );
    assert!(
        game.hourglass_closes > 0,
        "the walls must have closed at least once during 300 ticks"
    );
}

#[test]
fn test_hourglass_persists_through_history_rewind() {
    let mut game = hourglass_game(30, 30);
    game.hourglass_ring = 3;
    game.hourglass_closes = 5;
    game.hourglass_reopens = 1;
    game.hourglass_braces = 2;
    game.hourglass_walls.insert(Point { x: 1, y: 7 });
    game.save_history_state();
    game.hourglass_ring = 0;
    game.hourglass_closes = 0;
    game.hourglass_reopens = 0;
    game.hourglass_braces = 0;
    game.hourglass_walls.clear();

    game.rewind_time();

    assert_eq!(
        game.hourglass_ring, 3,
        "hourglass_ring must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.hourglass_closes, 5);
    assert_eq!(game.hourglass_reopens, 1);
    assert_eq!(game.hourglass_braces, 2);
    assert!(
        game.hourglass_walls.contains(&Point { x: 1, y: 7 }),
        "hourglass_walls must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_hourglass_persists_in_save_file() {
    let mut game = hourglass_game(30, 30);
    game.hourglass_ring = 2;
    game.hourglass_closes = 4;
    game.hourglass_reopens = 1;
    game.hourglass_braces = 3;
    game.hourglass_walls.insert(Point { x: 1, y: 9 });
    let path = std::env::temp_dir().join(format!(
        "hourglass_save_test_{}_{}.json",
        std::process::id(),
        7_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"hourglass_ring\":2")
            && json.contains("\"hourglass_closes\":4")
            && json.contains("\"hourglass_reopens\":1")
            && json.contains("\"hourglass_braces\":3")
            && json.contains("\"hourglass_walls\""),
        "SaveState JSON must contain the hourglass fields, got: {}",
        &json[..json.len().min(200)]
    );
}
