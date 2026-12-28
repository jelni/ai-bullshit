use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn knightfall_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Knightfall;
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

fn park_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point { x, y });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: game.width - 3,
        y: game.height - 3,
    };
    game.auto_pilot = false;
    game.state = GameState::Playing;
}

fn place_knights(game: &mut Game, knights: &[Point]) {
    game.obstacles.clear();
    game.knights.clear();
    game.knight_targets.clear();
    for knight in knights {
        game.knights.push(*knight);
        game.knight_targets.push(None);
        game.obstacles.insert(*knight);
    }
}

fn is_knight_move(from: Point, to: Point) -> bool {
    let dx = from.x.abs_diff(to.x);
    let dy = from.y.abs_diff(to.y);
    (dx == 1 && dy == 2) || (dx == 2 && dy == 1)
}

#[test]
fn test_knightfall_reset_seeds_knights_fairly() {
    let game = knightfall_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.knights.len(), 3, "reset must seed three knights");
    assert_eq!(game.knight_targets.len(), 3);
    assert!(game.knight_targets.iter().all(Option::is_none));
    assert_eq!(game.knight_spawns, 3);
    assert_eq!(game.knight_warnings, 0);
    assert_eq!(game.knight_leaps, 0);
    assert_eq!(game.knight_stuns, 0);
    assert_eq!(game.knight_stunned, 0);
    assert_eq!(game.knight_retreats, 0);
    let spawn = Point { x: 15, y: 15 };
    for knight in &game.knights {
        assert!(
            game.obstacles.contains(knight),
            "a knight must be mirrored into obstacles: {knight:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(knight),
            "a knight must never sit on the snake: {knight:?}"
        );
        assert_ne!(*knight, game.food, "a knight must never sit on the food");
        assert!(
            knight
                .x
                .abs_diff(spawn.x)
                .saturating_add(knight.y.abs_diff(spawn.y))
                >= 6,
            "a seeded knight must keep its distance from the spawn: {knight:?}"
        );
    }
}

#[test]
fn test_knightfall_entering_a_knight_kills() {
    let mut game = knightfall_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10);
    place_knights(&mut game, &[Point { x: 11, y: 10 }]);

    game.tick_counter = 0; // tick 1: no telegraph or leap
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a knight must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_knightfall_telegraphs_a_fair_l_shaped_landing_cell() {
    let mut game = knightfall_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    let knight = Point { x: 10, y: 10 };
    place_knights(&mut game, &[knight]);
    let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
    let pre_next = Game::calculate_next_head_dir(game.snake.head(), game.snake.direction);
    let pre_food = game.food;

    game.tick_counter = 5; // tick 6: the warning offset in the 12-tick leap cycle
    game.update();

    let target = game.knight_targets[0].expect("the knight must telegraph a landing cell");
    assert!(
        is_knight_move(knight, target),
        "the telegraphed cell must be an L-shaped knight move: {knight:?} -> {target:?}"
    );
    assert_eq!(game.knight_warnings, 1);
    assert_eq!(game.knights[0], knight, "a warning must not move the knight");
    assert!(
        !game.obstacles.contains(&target),
        "a telegraphed landing cell is not lethal until the leap"
    );
    assert!(!pre_body.contains(&target), "never warn onto the snake");
    assert_ne!(target, pre_next, "never warn onto the next head cell");
    assert_ne!(target, pre_food, "never warn onto the food");
}

#[test]
fn test_knightfall_leaps_to_the_telegraphed_cell() {
    let mut game = knightfall_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    let knight = Point { x: 10, y: 10 };
    let target = Point { x: 11, y: 12 };
    place_knights(&mut game, &[knight]);
    game.knight_targets[0] = Some(target);

    game.tick_counter = 11; // tick 12: the scheduled leap
    game.update();

    assert_eq!(game.knights[0], target, "the knight must land on its warning");
    assert_eq!(game.knight_targets[0], None, "the warning is spent");
    assert_eq!(game.knight_leaps, 1);
    assert!(game.obstacles.contains(&target), "the landed knight is lethal");
    assert!(
        !game.obstacles.contains(&knight),
        "the vacated cell must leave obstacles"
    );
}

#[test]
fn test_knightfall_leap_fizzles_rather_than_land_on_the_snake() {
    let mut game = knightfall_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    let knight = Point { x: 20, y: 18 };
    place_knights(&mut game, &[knight]);
    game.knight_targets[0] = Some(Point { x: 21, y: 20 });

    game.tick_counter = 11; // tick 12: the scheduled leap
    game.update();

    assert_eq!(
        game.knights[0], knight,
        "a knight must never land on the cell a snake is about to enter"
    );
    assert_eq!(game.knight_leaps, 0, "an unfair leap fizzles");
    assert_eq!(game.knight_targets[0], None, "the spent warning is cleared");
    assert!(game.obstacles.contains(&knight));
}

#[test]
fn test_knightfall_reinforcements_ride_in_up_to_the_cap() {
    let mut game = knightfall_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_knights(&mut game, &[]);
    game.knight_spawns = 0;

    game.tick_counter = 47; // tick 48: the scheduled reinforcement
    game.update();

    assert_eq!(game.knights.len(), 1, "a reinforcement must ride in");
    assert_eq!(game.knight_spawns, 1);
    assert!(game.obstacles.contains(&game.knights[0]));

    // At the cap (40x40 -> 6) no further knight rides in.
    let full: Vec<Point> = (0..6).map(|i| Point { x: 5 + i * 3, y: 5 }).collect();
    place_knights(&mut game, &full);
    park_snake(&mut game, 20, 20);
    game.tick_counter = 95; // tick 96: another scheduled reinforcement
    game.update();
    assert_eq!(game.knights.len(), 6, "knights must stay capped");
    assert_eq!(game.knight_spawns, 1, "a capped reinforcement spawns nothing");
}

#[test]
fn test_knightfall_tick_200_of_cycle_retreats_every_knight() {
    let mut game = knightfall_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_knights(
        &mut game,
        &[Point { x: 20, y: 20 }, Point { x: 22, y: 18 }],
    );
    game.knight_targets[0] = Some(Point { x: 21, y: 22 });
    game.knight_stunned = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.knights.is_empty(), "every knight must retreat");
    assert!(game.knight_targets.is_empty(), "warnings retreat with them");
    assert!(!game.obstacles.contains(&Point { x: 20, y: 20 }));
    assert!(!game.obstacles.contains(&Point { x: 22, y: 18 }));
    assert_eq!(game.knight_retreats, 2);
    assert_eq!(game.knight_stunned, 0);
}

#[test]
fn test_knightfall_eating_food_stuns_the_knights() {
    let mut game = knightfall_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 }; // the snake eats this tick
    game.auto_pilot = false;
    game.state = GameState::Playing;
    place_knights(&mut game, &[Point { x: 20, y: 20 }]);
    game.knight_targets[0] = Some(Point { x: 21, y: 22 });

    game.tick_counter = 0; // tick 1: no telegraph or leap
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert_eq!(game.knight_stuns, 1, "eating food must stun the knights");
    assert_eq!(game.knight_stunned, Game::KNIGHT_STUN_TICKS);
    assert_eq!(
        game.knight_targets[0], None,
        "a stun cancels every telegraphed leap"
    );

    // While stunned, the warning tick telegraphs nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = 5; // tick 6 would normally telegraph
    game.update();
    assert_eq!(game.knight_targets[0], None, "stunned knights do not warn");
    assert_eq!(game.knight_stunned, Game::KNIGHT_STUN_TICKS - 1);
}

#[test]
fn test_knightfall_bot_never_enters_a_knight() {
    let mut game = knightfall_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.knights.contains(&head),
                "the autopilot must never stand on a knight (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects knights and landing cells outright.
    // (Clear any invincibility the autopilot picked up on the way:
    // an invincible snake legitimately treats knights as safe.)
    game.power_up = None;
    game.coilcraft.reset();
    let knight = Point { x: 5, y: 5 };
    let target = Point { x: 6, y: 7 };
    place_knights(&mut game, &[knight]);
    game.knight_targets[0] = Some(target);
    assert!(
        !game.is_safe_final_p(knight, 0, 0),
        "is_safe_final_p must reject a knight cell"
    );
    assert!(
        !game.is_safe_final_p(target, 0, 0),
        "is_safe_final_p must reject a telegraphed landing cell"
    );
}

#[test]
fn test_knightfall_persists_through_history_rewind() {
    let mut game = knightfall_game(30, 30);
    place_knights(&mut game, &[Point { x: 12, y: 12 }]);
    game.knight_targets[0] = Some(Point { x: 13, y: 14 });
    game.knight_warnings = 4;
    game.knight_leaps = 3;
    game.knight_spawns = 5;
    game.knight_stuns = 2;
    game.knight_stunned = 9;
    game.knight_retreats = 1;
    game.save_history_state();
    place_knights(&mut game, &[]);
    game.knight_warnings = 0;
    game.knight_leaps = 0;
    game.knight_spawns = 0;
    game.knight_stuns = 0;
    game.knight_stunned = 0;
    game.knight_retreats = 0;

    game.rewind_time();

    assert_eq!(game.knights, vec![Point { x: 12, y: 12 }]);
    assert_eq!(game.knight_targets, vec![Some(Point { x: 13, y: 14 })]);
    assert_eq!(game.knight_warnings, 4);
    assert_eq!(game.knight_leaps, 3);
    assert_eq!(game.knight_spawns, 5);
    assert_eq!(game.knight_stuns, 2);
    assert_eq!(game.knight_stunned, 9);
    assert_eq!(game.knight_retreats, 1);
}
