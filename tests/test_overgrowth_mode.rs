use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn overgrowth_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Overgrowth;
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
    game.food = Point { x: game.width - 3, y: game.height - 3 };
    game.auto_pilot = false;
    game.state = GameState::Playing;
}

#[test]
fn test_overgrowth_reset_seeds_vine_patches_fairly() {
    let game = overgrowth_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(
        game.vine_tiles.len(),
        2,
        "reset must seed two vine patches"
    );
    assert_eq!(game.overgrowth_seeds.len(), 2);
    assert_eq!(game.overgrowth_spreads, 0);
    assert_eq!(game.overgrowth_sprouts, 0);
    assert_eq!(game.overgrowth_prunes, 0);
    assert_eq!(game.overgrowth_withers, 0);
    let spawn = Point { x: 15, y: 15 };
    for cell in &game.vine_tiles {
        assert!(
            game.obstacles.contains(cell),
            "a vine must be mirrored into obstacles: {cell:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cell),
            "a vine must never sit on the snake: {cell:?}"
        );
        assert_ne!(*cell, game.food, "a vine must never sit on the food");
        assert!(
            cell.x.abs_diff(spawn.x).saturating_add(cell.y.abs_diff(spawn.y)) >= 6,
            "a seeded vine patch must keep its distance from the spawn: {cell:?}"
        );
    }
}

#[test]
fn test_overgrowth_entering_a_vine_kills() {
    let mut game = overgrowth_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_tiles.clear();
    game.overgrowth_seeds.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10);
    // The cell ahead is a vine and mirrored into obstacles: a wall hit
    game.vine_tiles.insert(Point { x: 11, y: 10 });
    game.obstacles.insert(Point { x: 11, y: 10 });

    game.tick_counter = 0; // tick 1: no scheduled growth
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering a vine must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_overgrowth_scheduled_growth_spreads_only_onto_fair_cells() {
    let mut game = overgrowth_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.vine_tiles.clear();
    game.overgrowth_seeds.clear();
    game.obstacles.clear();
    game.auto_pilot = false;

    // update() increments tick_counter first, so 5 makes the next update run
    // tick 6, where the scheduled growth fires.
    for tick in [5_u32, 11, 17, 23] {
        game.state = GameState::Playing;
        game.snake = Snake::new(Point { x: 20, y: 20 });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right);
        game.food = Point { x: 35, y: 35 };
        // One hand-planted vine patch in the middle of the board
        game.vine_tiles.clear();
        game.vine_tiles.insert(Point { x: 10, y: 10 });
        game.obstacles.insert(Point { x: 10, y: 10 });
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let pre_food = game.food;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.overgrowth_spreads > 0,
            "a growth must spread on tick {}",
            tick + 1
        );
        for cell in &game.vine_tiles {
            if *cell == (Point { x: 10, y: 10 }) {
                continue;
            }
            assert!(
                game.obstacles.contains(cell),
                "a grown vine must be mirrored into obstacles: {cell:?}"
            );
            assert!(
                !pre_body.contains(cell),
                "a vine must never grow onto the snake: {cell:?}"
            );
            assert_ne!(
                *cell, pre_next,
                "a vine must never grow onto the cell the snake is about to enter"
            );
            assert_ne!(*cell, pre_food, "a vine must never grow onto the food");
        }
    }
}

#[test]
fn test_overgrowth_growth_is_capped() {
    let mut game = overgrowth_game(20, 20);
    game.rng = rand::rngs::StdRng::seed_from_u64(3);
    game.auto_pilot = false;
    game.state = GameState::Playing;
    park_snake(&mut game, 2, 2);
    // Fill the vine set right up to the cap (12% of 400 = 48)
    game.vine_tiles.clear();
    game.obstacles.clear();
    for x in 0..8 {
        for y in 0..6 {
            let p = Point { x, y };
            game.vine_tiles.insert(p);
            game.obstacles.insert(p);
        }
    }
    assert_eq!(game.vine_tiles.len(), 48);
    game.tick_counter = 5; // tick 6: scheduled growth fires but is capped
    game.update();
    assert!(
        game.vine_tiles.len() <= 48,
        "vines must stay capped at 12% of the board (got {})",
        game.vine_tiles.len()
    );
    assert_eq!(game.overgrowth_spreads, 0, "a capped growth spreads nothing");
}

#[test]
fn test_overgrowth_tick_200_of_cycle_withers_everything() {
    let mut game = overgrowth_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_tiles.clear();
    game.overgrowth_seeds.clear();
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    game.vine_tiles.insert(Point { x: 20, y: 20 });
    game.vine_tiles.insert(Point { x: 21, y: 20 });
    game.obstacles.insert(Point { x: 20, y: 20 });
    game.obstacles.insert(Point { x: 21, y: 20 });
    game.overgrowth_seeds.push(Point { x: 20, y: 20 });

    game.tick_counter = 199; // update() runs tick 200: 200 % 250 == 200
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert!(
        game.vine_tiles.is_empty(),
        "the seasonal wither must clear every vine"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 20, y: 20 }),
        "withered vines must leave obstacles"
    );
    assert!(
        game.overgrowth_seeds.is_empty(),
        "withered seeds must be forgotten"
    );
    assert_eq!(game.overgrowth_withers, 2);
}

#[test]
fn test_overgrowth_eating_food_prunes_adjacent_vines() {
    let mut game = overgrowth_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.vine_tiles.clear();
    game.overgrowth_seeds.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 11, y: 10 }; // the snake eats this tick
    game.vine_tiles.insert(Point { x: 11, y: 11 }); // below the eaten cell
    game.vine_tiles.insert(Point { x: 12, y: 10 }); // right of the eaten cell
    game.obstacles.insert(Point { x: 11, y: 11 });
    game.obstacles.insert(Point { x: 12, y: 10 });
    game.overgrowth_seeds.push(Point { x: 12, y: 10 });
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled growth
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.overgrowth_prunes, 2,
        "eating food must prune both adjacent vines"
    );
    assert!(
        !game.vine_tiles.contains(&Point { x: 11, y: 11 }),
        "the pruned vine must be gone"
    );
    assert!(
        !game.vine_tiles.contains(&Point { x: 12, y: 10 }),
        "the pruned seed vine must be gone"
    );
    assert!(
        !game.obstacles.contains(&Point { x: 12, y: 10 }),
        "the pruned vine must leave obstacles"
    );
    assert!(
        game.overgrowth_seeds.is_empty(),
        "the pruned seed must be forgotten"
    );
}

#[test]
fn test_overgrowth_bot_never_enters_a_vine() {
    let mut game = overgrowth_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.vine_tiles.contains(&head),
                "the autopilot must never stand on a vine (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects a vine cell outright
    let vine = Point { x: 5, y: 5 };
    game.vine_tiles.insert(vine);
    game.obstacles.insert(vine);
    assert!(
        !game.is_safe_final_p(vine, 0, 0),
        "is_safe_final_p must reject a vine cell"
    );
}
