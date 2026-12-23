use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn express_train_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::ExpressTrain;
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

fn warn_lane(game: &mut Game, lane: u16, timer: u32) {
    game.obstacles.clear();
    game.train_cars.clear();
    game.train_horizontal = true;
    game.train_lane = Some(lane);
    game.train_forward = true;
    game.train_warning = (0..game.width).map(|x| Point { x, y: lane }).collect();
    game.train_timer = timer;
}

fn place_train(game: &mut Game, lane: u16, cars: &[Point], forward: bool) {
    game.obstacles.clear();
    game.train_warning.clear();
    game.train_horizontal = true;
    game.train_lane = Some(lane);
    game.train_forward = forward;
    game.train_timer = 0;
    game.train_cars = cars.to_vec();
    game.train_length = u32::try_from(cars.len()).unwrap_or(0);
    game.train_spawned = game.train_length;
    for car in cars {
        game.obstacles.insert(*car);
    }
}

#[test]
fn test_express_train_reset_starts_an_idle_schedule() {
    let game = express_train_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert!(game.train_cars.is_empty());
    assert!(game.train_warning.is_empty());
    assert!(game.train_horizontal, "the first train runs horizontally");
    assert_eq!(game.train_lane, None);
    assert_eq!(game.train_timer, Game::TRAIN_PERIOD);
    assert_eq!(game.train_warnings, 0);
    assert_eq!(game.train_arrivals, 0);
    assert_eq!(game.train_departures, 0);
    assert_eq!(game.train_delays, 0);
    assert_eq!(game.train_brakes, 0);
    assert_eq!(game.train_cancellations, 0);
}

#[test]
fn test_express_train_telegraphs_a_fair_crossing_lane() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 15, 15);
    game.obstacles.clear();
    game.train_timer = 1; // the next tick rings the crossing bells

    game.tick_counter = 0;
    game.update();

    let lane = game.train_lane.expect("a crossing lane must be telegraphed");
    assert!(game.train_horizontal);
    assert!(
        lane.abs_diff(15) >= 3,
        "the lane must keep its distance from the head: lane {lane}"
    );
    assert_ne!(lane, game.food.y, "the lane must never hold the food");
    assert_eq!(game.train_warning.len(), usize::from(game.width));
    assert!(game.train_warning.iter().all(|p| p.y == lane));
    assert_eq!(game.train_timer, Game::TRAIN_WARN_TICKS);
    assert_eq!(game.train_warnings, 1);
    assert!(game.train_cars.is_empty(), "a warning is not a train yet");
    for p in &game.train_warning {
        assert!(
            !game.obstacles.contains(p),
            "a telegraphed lane is not lethal until the train arrives: {p:?}"
        );
    }
}

#[test]
fn test_express_train_arrives_and_rolls_onto_the_board() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    warn_lane(&mut game, 10, 1); // the warning expires this tick

    game.tick_counter = 0;
    game.update();

    assert!(game.train_warning.is_empty(), "the warning is spent");
    assert_eq!(game.train_arrivals, 1);
    assert_eq!(game.train_length, 10, "clamp(30 / 3, 3, 10) cars");
    assert_eq!(
        game.train_cars,
        vec![Point { x: 1, y: 10 }, Point { x: 0, y: 10 }],
        "the train enters at TRAIN_SPEED cells per tick"
    );
    assert_eq!(game.train_spawned, 2);
    for car in &game.train_cars {
        assert!(
            game.obstacles.contains(car),
            "a car must be mirrored into obstacles: {car:?}"
        );
    }
}

#[test]
fn test_express_train_entering_a_car_kills() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    // The train runs left, brakes before the snake, and stays on (11, 10).
    place_train(
        &mut game,
        10,
        &[Point { x: 11, y: 10 }, Point { x: 12, y: 10 }],
        false,
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a car must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(game.train_brakes >= 1, "the train braked rather than ram");
}

#[test]
fn test_express_train_brakes_rather_than_run_over_the_snake() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 10); // sitting on the tracks
    place_train(
        &mut game,
        10,
        &[Point { x: 18, y: 10 }, Point { x: 17, y: 10 }],
        true,
    );
    let lives = game.lives;

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.train_cars.first(),
        Some(&Point { x: 19, y: 10 }),
        "the locomotive stops one cell short of the snake"
    );
    assert_eq!(game.train_brakes, 1);
    assert_eq!(game.lives, lives, "braking must never cheap-kill");
}

#[test]
fn test_express_train_brakes_for_food_on_the_tracks() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    game.food = Point { x: 20, y: 10 };
    place_train(
        &mut game,
        10,
        &[Point { x: 18, y: 10 }, Point { x: 17, y: 10 }],
        true,
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(game.train_cars.first(), Some(&Point { x: 19, y: 10 }));
    assert_eq!(game.train_brakes, 1);
    assert_eq!(game.food, Point { x: 20, y: 10 }, "the food survives");
}

#[test]
fn test_express_train_departs_and_alternates_orientation() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_train(&mut game, 10, &[Point { x: 29, y: 10 }], true);
    game.train_pending_delay = Game::TRAIN_DELAY_TICKS;

    game.tick_counter = 0;
    game.update();

    assert!(game.train_cars.is_empty(), "the last car has left the board");
    assert_eq!(game.train_lane, None);
    assert_eq!(game.train_departures, 1);
    assert!(
        !game.train_horizontal,
        "the next train runs vertically instead"
    );
    assert_eq!(
        game.train_timer,
        Game::TRAIN_PERIOD + Game::TRAIN_DELAY_TICKS,
        "a pending food delay lands on the next schedule"
    );
    assert_eq!(game.train_pending_delay, 0);
    assert!(!game.obstacles.contains(&Point { x: 29, y: 10 }));
}

#[test]
fn test_express_train_eating_food_cancels_a_telegraphed_train() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.food = Point { x: 11, y: 10 }; // the snake eats this tick
    warn_lane(&mut game, 20, 5);

    game.tick_counter = 0;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert!(game.train_warning.is_empty(), "the points were thrown");
    assert_eq!(game.train_lane, None);
    assert_eq!(game.train_timer, Game::TRAIN_PERIOD);
    assert_eq!(game.train_delays, 1);

    // Eating while idle slips the schedule instead.
    park_snake(&mut game, 10, 15);
    game.food = Point { x: 11, y: 15 };
    game.train_timer = 10;
    game.tick_counter = 1;
    game.update();
    assert_eq!(game.train_delays, 2);
    assert_eq!(
        game.train_timer,
        10 - 1 + Game::TRAIN_DELAY_TICKS,
        "one idle tick passed, then the food delay landed"
    );
}

#[test]
fn test_express_train_tick_200_cancels_the_last_train() {
    let mut game = express_train_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    warn_lane(&mut game, 20, 5);

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.train_warning.is_empty(), "the last train is cancelled");
    assert_eq!(game.train_lane, None);
    assert_eq!(game.train_cancellations, 1);
    assert_eq!(
        game.train_timer, 50,
        "the schedule rests until the cycle wraps"
    );
}

#[test]
fn test_express_train_bot_never_enters_a_car() {
    let mut game = express_train_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.train_cars.contains(&head),
                "the autopilot must never stand on a car (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects cars and the crossing lane outright.
    let car = Point { x: 5, y: 5 };
    place_train(&mut game, 5, &[car], true);
    game.train_warning.insert(Point { x: 6, y: 5 });
    assert!(
        !game.is_safe_final_p(car, 0, 0),
        "is_safe_final_p must reject a car"
    );
    assert!(
        !game.is_safe_final_p(Point { x: 6, y: 5 }, 0, 0),
        "is_safe_final_p must reject a telegraphed crossing cell"
    );
}

#[test]
fn test_express_train_persists_through_history_rewind() {
    let mut game = express_train_game(30, 30);
    place_train(
        &mut game,
        6,
        &[Point { x: 9, y: 6 }, Point { x: 8, y: 6 }],
        false,
    );
    game.train_warning.insert(Point { x: 0, y: 12 });
    game.train_horizontal = false;
    game.train_timer = 5;
    game.train_length = 10;
    game.train_spawned = 4;
    game.train_pending_delay = 18;
    game.train_warnings = 3;
    game.train_arrivals = 2;
    game.train_departures = 1;
    game.train_delays = 4;
    game.train_brakes = 7;
    game.train_cancellations = 1;
    game.save_history_state();
    place_train(&mut game, 6, &[], true);
    game.train_warning.clear();
    game.train_horizontal = true;
    game.train_timer = 0;
    game.train_warnings = 0;
    game.train_arrivals = 0;
    game.train_departures = 0;
    game.train_delays = 0;
    game.train_brakes = 0;
    game.train_cancellations = 0;

    game.rewind_time();

    assert_eq!(
        game.train_cars,
        vec![Point { x: 9, y: 6 }, Point { x: 8, y: 6 }]
    );
    assert!(game.train_warning.contains(&Point { x: 0, y: 12 }));
    assert!(!game.train_horizontal);
    assert_eq!(game.train_lane, Some(6));
    assert!(!game.train_forward);
    assert_eq!(game.train_timer, 5);
    assert_eq!(game.train_length, 10);
    assert_eq!(game.train_spawned, 4);
    assert_eq!(game.train_pending_delay, 18);
    assert_eq!(game.train_warnings, 3);
    assert_eq!(game.train_arrivals, 2);
    assert_eq!(game.train_departures, 1);
    assert_eq!(game.train_delays, 4);
    assert_eq!(game.train_brakes, 7);
    assert_eq!(game.train_cancellations, 1);
}
