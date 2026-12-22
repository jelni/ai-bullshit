use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn spider_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SpiderWeb;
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
fn test_spider_web_reset_seeds_spider_and_webs_fairly() {
    let game = spider_game(30, 30);

    assert_eq!(game.spider_drifts, 0);
    assert_eq!(game.web_spins, 0);
    assert_eq!(game.web_shuffles, 0);
    assert_eq!(game.web_dissolves, 0);
    assert_eq!(game.web_burns, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let spider = game.spider.expect("the spider must be seeded on reset");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        !game.obstacles.contains(&spider),
        "the spider must never sit on an obstacle: {spider:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&spider),
        "the spider must never sit on the snake: {spider:?}"
    );
    assert_ne!(spider, game.food, "the spider must never sit on the food");
    assert!(
        spider.x.abs_diff(spawn.x).saturating_add(spider.y.abs_diff(spawn.y)) >= 6,
        "the spider must spawn at least 6 cells from the spawn point: {spider:?}"
    );
    // initial webs = clamp(30*30/150, 3, 6) = 6
    assert_eq!(game.web_tiles.len(), 6);
    for web in &game.web_tiles {
        assert!(
            !game.obstacles.contains(web),
            "a web must never sit on an obstacle: {web:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(web),
            "a web must never sit on the snake: {web:?}"
        );
        assert_ne!(*web, game.food, "a web must never sit on the food");
        assert_ne!(Some(*web), game.spider, "a web must never sit on the spider");
        assert!(
            web.x.abs_diff(spawn.x).saturating_add(web.y.abs_diff(spawn.y)) >= 4,
            "a web must spawn at least 4 cells from the spawn point: {web:?}"
        );
    }
}

#[test]
fn test_spider_web_spins_every_12_ticks_up_to_the_cap() {
    let mut game = spider_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    // cap = clamp(40*40*10/100, 8, 30) = 30, initial webs = clamp(1600/150, 3, 6) = 6
    let cap = 30_usize;
    assert_eq!(game.web_tiles.len(), 6);

    for _ in 0..120 {
        park_snake(&mut game, 20, 20);
        game.update();
        assert!(
            game.web_tiles.len() <= cap,
            "the webs must never exceed the cap ({cap}): {}",
            game.web_tiles.len()
        );
        if game.lives == 0 {
            panic!("the parked snake must survive the webs");
        }
    }
    // spins at ticks 12, 24, ..., 120 with a burst of 3: 6 initial + 8*3 = 30 hits
    // the cap at tick 96, so the last two spins place nothing
    assert_eq!(game.web_tiles.len(), cap);
    assert_eq!(game.web_spins, 24, "spins: {}", game.web_spins);
}

#[test]
fn test_spider_drift_is_fair_never_onto_snake_or_next_head() {
    let mut game = spider_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);

    for _ in 0..72 {
        park_snake(&mut game, 20, 20);
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        game.update();
        if let Some(spider) = game.spider {
            assert!(
                !pre_body.contains(&spider),
                "the spider must never drift onto a snake body cell: {spider:?}"
            );
            assert_ne!(
                spider, pre_next,
                "the spider must never drift onto the cell the snake is about to enter"
            );
            assert!(
                !game.snake.body_map.contains_key(&spider),
                "the spider must never end a tick on the snake: {spider:?}"
            );
        }
        if game.lives == 0 {
            panic!("the parked snake must survive the spider");
        }
    }
    assert!(
        game.spider_drifts > 0,
        "the spider must drift on the scheduled ticks (drifts: {})",
        game.spider_drifts
    );
}

#[test]
fn test_spider_web_entering_a_web_kills() {
    let mut game = spider_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.spider = Some(Point { x: 2, y: 2 });
    game.web_tiles.clear();
    game.web_tiles.insert(Point { x: 11, y: 10 });
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spin/shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into a web must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into a web"
    );
}

#[test]
fn test_spider_web_entering_the_spider_kills() {
    let mut game = spider_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.spider = Some(Point { x: 11, y: 10 });
    game.web_tiles.clear();
    game.food = Point { x: 25, y: 25 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spin/shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "walking into the spider must kill (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after walking into the spider"
    );
}

#[test]
fn test_spider_web_eating_food_burns_adjacent_webs() {
    let mut game = spider_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.spider = Some(Point { x: 2, y: 2 });
    game.web_tiles.clear();
    game.web_tiles.insert(Point { x: 12, y: 10 });
    game.web_tiles.insert(Point { x: 11, y: 11 });
    game.web_tiles.insert(Point { x: 12, y: 11 });
    game.web_tiles.insert(Point { x: 20, y: 20 });
    game.food = Point { x: 11, y: 10 };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled drift/spin/shuffle
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert!(
        !game.web_tiles.contains(&Point { x: 12, y: 10 }),
        "the web next to the eaten cell must burn"
    );
    assert!(
        !game.web_tiles.contains(&Point { x: 11, y: 11 }),
        "the web next to the eaten cell must burn"
    );
    assert!(
        !game.web_tiles.contains(&Point { x: 12, y: 11 }),
        "the web next to the eaten cell must burn"
    );
    assert!(
        game.web_tiles.contains(&Point { x: 20, y: 20 }),
        "far-away webs must survive"
    );
    assert_eq!(
        game.web_burns, 3,
        "every burned web is counted (burns: {})",
        game.web_burns
    );
}

#[test]
fn test_spider_web_dissolve_at_tick_200() {
    let mut game = spider_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.spider = Some(Point { x: 2, y: 2 });
    game.web_tiles.insert(Point { x: 20, y: 20 });
    game.web_tiles.insert(Point { x: 21, y: 21 });
    game.tick_counter = 199; // the next update runs tick 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.web_tiles.is_empty(),
        "the webs must dissolve at tick 200, left: {:?}",
        game.web_tiles
    );
    assert_eq!(game.web_dissolves, 1);
    assert!(
        game.spider.is_some(),
        "the spider itself must survive the dissolve"
    );
}

#[test]
fn test_spider_web_shuffle_relocates_webs_every_24_ticks() {
    let mut game = spider_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(11);
    game.auto_pilot = false;
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    let before: Vec<Point> = game.web_tiles.iter().copied().collect();
    assert!(!before.is_empty());
    game.tick_counter = 23; // the next update runs tick 24: shuffle (and spin)
    game.update();

    assert_eq!(game.tick_counter, 24);
    assert_eq!(
        game.web_shuffles, 1,
        "the shuffle must fire on tick 24 (shuffles: {})",
        game.web_shuffles
    );
    // Tick 24 is also a spin tick (24 is a multiple of 12), so the spin adds a
    // burst of 3 webs before the shuffle relocates everything.
    assert_eq!(
        game.web_tiles.len(),
        before.len() + 3,
        "the shuffle relocates the spun webs without dropping any"
    );
    for web in &game.web_tiles {
        assert!(
            !game.snake.body_map.contains_key(web),
            "a relocated web must never land on the snake: {web:?}"
        );
        assert!(
            !game.obstacles.contains(web),
            "a relocated web must never land on an obstacle: {web:?}"
        );
    }
}

#[test]
fn test_spider_web_webs_scrapped_under_fresh_obstacles() {
    let mut game = spider_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.web_tiles.clear();
    game.web_tiles.insert(Point { x: 14, y: 14 });
    // Something else (e.g. a meteor) drops an obstacle on the web
    game.obstacles.insert(Point { x: 14, y: 14 });

    game.tick_counter = 0; // tick 1: no drift/spin/shuffle
    game.state = GameState::Playing;
    game.update();

    assert!(
        !game.web_tiles.contains(&Point { x: 14, y: 14 }),
        "a web under a fresh obstacle must be scrapped on the next tick"
    );
}

#[test]
fn test_spider_web_bot_survives_the_spider_and_webs() {
    let mut game = spider_game(40, 40);
    // Re-seed and re-reset so the whole initial board (spider, webs,
    // obstacles, food) is deterministic
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.web_tiles.contains(&game.snake.head()),
                "the autopilot must never end a tick on a web (head: {:?})",
                game.snake.head()
            );
            assert_ne!(
                game.spider,
                Some(game.snake.head()),
                "the autopilot must never end a tick on the spider"
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Spider Web (lives: {}, webs: {}, drifts: {}, spins: {}, score: {})",
        game.lives,
        game.web_tiles.len(),
        game.spider_drifts,
        game.web_spins,
        game.score
    );
}

#[test]
fn test_spider_web_persists_through_history_rewind() {
    let mut game = spider_game(30, 30);
    game.spider = Some(Point { x: 6, y: 6 });
    game.web_tiles.insert(Point { x: 12, y: 12 });
    game.spider_drifts = 7;
    game.web_spins = 13;
    game.web_shuffles = 3;
    game.web_dissolves = 2;
    game.web_burns = 5;
    game.save_history_state();
    game.spider = None;
    game.web_tiles.clear();
    game.spider_drifts = 0;
    game.web_spins = 0;
    game.web_shuffles = 0;
    game.web_dissolves = 0;
    game.web_burns = 0;

    game.rewind_time();

    assert_eq!(
        game.spider,
        Some(Point { x: 6, y: 6 }),
        "the spider must survive a time-rewind through HistoryState"
    );
    assert!(
        game.web_tiles.contains(&Point { x: 12, y: 12 }),
        "webs must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.spider_drifts, 7);
    assert_eq!(game.web_spins, 13);
    assert_eq!(game.web_shuffles, 3);
    assert_eq!(game.web_dissolves, 2);
    assert_eq!(game.web_burns, 5);
}

#[test]
fn test_spider_web_persists_in_save_file() {
    let mut game = spider_game(30, 30);
    game.spider = Some(Point { x: 6, y: 6 });
    game.web_tiles.insert(Point { x: 12, y: 12 });
    game.spider_drifts = 9;
    game.web_spins = 4;
    let path = std::env::temp_dir().join(format!(
        "spider_web_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"spider_drifts\":9")
            && json.contains("\"web_spins\":4")
            && json.contains("\"web_tiles\"")
            && json.contains("\"spider\""),
        "SaveState JSON must contain the spider web fields, got: {}",
        &json[..json.len().min(200)]
    );
}
