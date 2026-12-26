use rand::SeedableRng;
use snake_game::game::{Game, Meteor};
use snake_game::snake::{Direction, Point, Snake};

#[test]
fn test_meteor_spawning_and_falling() {
    let mut game = Game::new(
        20,
        20,
        false,
        'x',
        snake_game::game::Theme::Classic,
        snake_game::game::Difficulty::Normal,
    );

    game.obstacles.clear();
    game.meteors.clear();

    // Force a meteor to spawn
    game.meteors.push(Meteor {
        position: Point {
            x: 10,
            y: 5,
        },
        timer: 0,
        vx: 0,
    });

    game.state = snake_game::game::GameState::Playing;

    // Clear meteors that spawned during update
    game.obstacles.clear();
    game.meteors.clear();
    game.meteors.push(Meteor {
        position: Point {
            x: 10,
            y: 5,
        },
        timer: 0,
        vx: 0,
    });

    // After 1 tick, timer should be 1, y should be 5
    game.update();
    // A new meteor might have spawned, find the one we inserted
    let m = game.meteors.iter().find(|m| m.position.x == 10).unwrap();
    assert_eq!(m.timer, 1);
    assert_eq!(m.position.y, 5);

    // After 2 ticks, timer resets to 0, y should be 6
    game.update();

    // Find the meteor we inserted (started at x=10)
    let m = game.meteors.iter().find(|m| m.position.x == 10).unwrap();
    assert_eq!(m.timer, 0);
    assert_eq!(m.position.y, 6);
}

#[test]
fn test_meteor_kills_snake() {
    let mut game = Game::new(
        20,
        20,
        false,
        'x',
        snake_game::game::Theme::Classic,
        snake_game::game::Difficulty::Normal,
    );

    // Place snake
    game.snake = snake_game::snake::Snake::new(Point {
        x: 10,
        y: 10,
    });
    game.snake.direction = snake_game::snake::Direction::Right; // moving to (11,10)
    game.obstacles.clear();

    // Place meteor that will hit the snake's next head position
    game.meteors.push(Meteor {
        position: Point {
            x: 11,
            y: 10,
        },
        timer: 0,
        vx: 0,
    });

    game.state = snake_game::game::GameState::Playing;

    let lives_before = game.lives;
    game.update(); // Snake moves to (11,10), colliding with meteor

    assert_eq!(game.lives, lives_before - 1, "Snake should die from meteor collision");
}

#[test]
fn test_meteor_destroys_obstacle() {
    let mut game = Game::new(
        20,
        20,
        false,
        'x',
        snake_game::game::Theme::Classic,
        snake_game::game::Difficulty::Normal,
    );

    game.obstacles.clear();
    let obs_pos = Point {
        x: 5,
        y: 5,
    };
    game.obstacles.insert(obs_pos);

    // Meteor falls exactly on the obstacle next tick
    game.meteors.push(Meteor {
        position: Point {
            x: 5,
            y: 4,
        },
        timer: 1, // Ready to move down on next update
        vx: 0,
    });

    game.state = snake_game::game::GameState::Playing;

    game.update();

    // The meteor should move down to (5,5), hit the obstacle, destroy it, and despawn itself
    assert!(!game.obstacles.contains(&obs_pos), "Meteor should destroy the obstacle");
    // Ensure the specific meteor we spawned despawned
    assert!(
        !game.meteors.iter().any(|m| m.position
            == Point {
                x: 5,
                y: 5
            }),
        "Meteor should despawn after hitting obstacle"
    );
}

#[test]
fn test_generic_meteor_spawns_avoid_snake_columns() {
    let mut game = Game::new(
        20,
        20,
        false,
        'x',
        snake_game::game::Theme::Classic,
        snake_game::game::Difficulty::Normal,
    );
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.xp_to_next_level = u32::MAX;
    let mut spawned = 0;

    // 1% generic spawn chance: run long enough that the seeded stream
    // reliably exercises spawning even as unrelated systems' RNG use shifts.
    for _ in 0..2000 {
        game.lives = 3;
        game.snake = Snake::new(Point { x: 10, y: 10 });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.push_back(Direction::Right);
        game.obstacles.clear();
        game.meteors.clear();
        game.state = snake_game::game::GameState::Playing;
        let forbidden = [10, 11];

        game.update();

        for meteor in &game.meteors {
            spawned += 1;
            assert!(
                !forbidden.contains(&meteor.position.x),
                "generic meteor spawned in a snake column: {meteor:?}"
            );
        }
    }
    assert!(spawned > 0, "the deterministic run must exercise spawning");
}
