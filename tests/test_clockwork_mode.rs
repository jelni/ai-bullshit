use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn clockwork_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Clockwork;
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
    game.portals = Some((
        Point {
            x: 27,
            y: 27,
        },
        Point {
            x: 28,
            y: 28,
        },
    ));
    game.mines.insert(Point {
        x: 23,
        y: 1,
    });
    game.mines.insert(Point {
        x: 24,
        y: 1,
    });
    game.mines.insert(Point {
        x: 25,
        y: 1,
    });
    game.mines.insert(Point {
        x: 26,
        y: 1,
    });
    game.mines.insert(Point {
        x: 27,
        y: 1,
    });
}

#[test]
fn test_clockwork_reset_seeds_gears_fairly() {
    let game = clockwork_game(30, 30);

    assert_eq!(game.clockwork_rotations, 0);
    assert_eq!(game.clockwork_jams, 0);
    assert_eq!(game.clockwork_unwinds, 0);
    assert_eq!(game.clockwork_grease, 0);
    assert_eq!(game.clockwork_retract, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let pivot = game.clockwork_pivot.expect("a hub must be seeded");
    // The snake spawns dead center, so the hub must sit in a quarter cell
    assert_ne!(
        pivot,
        Point {
            x: 15,
            y: 15
        }
    );
    assert!(game.obstacles.contains(&pivot), "the hub is solid and mirrored into obstacles");
    assert!(!game.snake.body_map.contains_key(&pivot), "the hub must never sit on the snake");
    assert_eq!(game.clockwork_arms.len(), 3, "three arms on the gear fan");
    // reach = clamp(30/6, 3, 8) = 5, so at most 3 * 5 blade cells
    assert!(!game.clockwork_blades.is_empty());
    assert!(game.clockwork_blades.len() <= 15);
    for blade in &game.clockwork_blades {
        assert!(
            game.obstacles.contains(blade),
            "every blade must be mirrored into obstacles: {blade:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(blade),
            "a blade must never sit on the snake: {blade:?}"
        );
        assert_ne!(*blade, game.food, "a blade must never sit on the food");
        assert_ne!(*blade, pivot, "a blade must never sit on the hub");
        let dist = blade.x.abs_diff(pivot.x) + blade.y.abs_diff(pivot.y);
        assert!(
            (1..=5).contains(&dist) && (blade.x == pivot.x || blade.y == pivot.y),
            "a blade must lie on an arm ray within reach 5 of the hub: {blade:?}"
        );
    }
}

#[test]
fn test_clockwork_driving_into_a_blade_kills() {
    let mut game = clockwork_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.clockwork_blades.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.snake = Snake::new(Point {
        x: 10,
        y: 10,
    });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    // A blade at (11,10) is mirrored into obstacles, so it is a wall hit
    game.clockwork_blades.insert(Point {
        x: 11,
        y: 10,
    });
    game.obstacles.insert(Point {
        x: 11,
        y: 10,
    });
    game.food = Point {
        x: 25,
        y: 25,
    };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled rotation
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "driving into a gear blade must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(game.state != GameState::Playing, "the snake must be dead after driving into a blade");
}

#[test]
fn test_clockwork_rotation_every_6_ticks_stays_fair() {
    let mut game = clockwork_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    // Hand-built gear on an empty board so the parked snake cannot hit a
    // random wall: hub at (10,10), fan arms Up/Right/Down
    game.obstacles.clear();
    game.clockwork_blades.clear();
    game.clockwork_pivot = Some(Point {
        x: 10,
        y: 10,
    });
    game.obstacles.insert(Point {
        x: 10,
        y: 10,
    });
    game.clockwork_arms = vec![Direction::Up, Direction::Right, Direction::Down];
    for p in [
        Point {
            x: 10,
            y: 8,
        },
        Point {
            x: 10,
            y: 9,
        },
        Point {
            x: 11,
            y: 10,
        },
        Point {
            x: 10,
            y: 11,
        },
    ] {
        game.clockwork_blades.insert(p);
        game.obstacles.insert(p);
    }

    // update() increments tick_counter first, so 5 makes the next update run
    // tick 6. The rotation fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [5_u32, 11, 17, 23, 29] {
        game.state = GameState::Playing;
        // Park the snake deterministically so the pre-update state is exactly
        // the state the rotation sees (the direction queue is popped first).
        game.snake = Snake::new(Point {
            x: 20,
            y: 20,
        });
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right);
        game.food = Point {
            x: 35,
            y: 35,
        };
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_next = snake_game::game::Game::calculate_next_head_dir(
            game.snake.head(),
            game.snake.direction,
        );
        let pre_food = game.food;
        let turns_before = game.clockwork_rotations + game.clockwork_jams;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert_eq!(
            game.clockwork_rotations + game.clockwork_jams,
            turns_before + 1,
            "on tick {} the gears must either turn or jam exactly once",
            tick + 1
        );
        for blade in &game.clockwork_blades {
            assert!(
                game.obstacles.contains(blade),
                "the obstacle mirror must stay consistent: {blade:?}"
            );
            assert!(
                !pre_body.contains(blade),
                "a blade must never sweep onto the snake: {blade:?}"
            );
            assert_ne!(
                *blade, pre_next,
                "a blade must never sweep onto the cell the snake is about to enter"
            );
            assert_ne!(*blade, pre_food, "a blade must never sweep onto the food");
        }
        assert!(
            !game.clockwork_blades.contains(&game.snake.head()),
            "the snake must never end a tick on a blade (head: {:?})",
            game.snake.head()
        );
        assert!(
            game.state == GameState::Playing && game.lives > 0,
            "the parked snake must survive tick {} (lives: {})",
            tick + 1,
            game.lives
        );
    }
    assert!(
        game.clockwork_rotations >= 1,
        "the gears must actually turn on most period ticks (rotations: {}, jams: {})",
        game.clockwork_rotations,
        game.clockwork_jams
    );
}

#[test]
fn test_clockwork_jams_when_both_rotations_would_hit_the_snake() {
    let mut game = clockwork_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    game.clockwork_blades.clear();
    pin_ambient_spawners(&mut game);
    // Hand-built gear: hub at (10,10), fan arms Up/Right/Down, reach 5
    game.clockwork_pivot = Some(Point {
        x: 10,
        y: 10,
    });
    game.obstacles.insert(Point {
        x: 10,
        y: 10,
    });
    game.clockwork_arms = vec![Direction::Up, Direction::Right, Direction::Down];
    game.clockwork_blades.insert(Point {
        x: 10,
        y: 8,
    });
    game.clockwork_blades.insert(Point {
        x: 10,
        y: 9,
    });
    game.obstacles.insert(Point {
        x: 10,
        y: 8,
    });
    game.obstacles.insert(Point {
        x: 10,
        y: 9,
    });
    // The snake head sits on the Right arm ray: both the clockwise and the
    // counter-clockwise rotation would sweep a blade onto it, so the gears jam
    game.snake = Snake::new(Point {
        x: 12,
        y: 10,
    });
    game.snake.direction = Direction::Down;
    game.snake.direction_queue.push_back(Direction::Down);
    game.food = Point {
        x: 25,
        y: 25,
    };
    game.auto_pilot = false;

    game.tick_counter = 5; // tick 6: scheduled rotation
    game.state = GameState::Playing;
    let blades_before: std::collections::HashSet<Point> = game.clockwork_blades.clone();
    game.update();

    assert_eq!(game.clockwork_jams, 1, "both rotations blocked => jam");
    assert_eq!(game.clockwork_rotations, 0, "a jammed gear must not turn");
    assert_eq!(
        game.clockwork_blades, blades_before,
        "a jam must leave the blades exactly where they were"
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "a jammed gear must never kill (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_clockwork_eating_food_greases_the_gears() {
    let mut game = clockwork_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    game.clockwork_blades.clear();
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point {
        x: 10,
        y: 10,
    });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: 11,
        y: 10,
    };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled rotation
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.clockwork_grease,
        Game::CLOCKWORK_GREASE_TICKS,
        "eating food must grease the gears for CLOCKWORK_GREASE_TICKS ticks"
    );
}

#[test]
fn test_clockwork_grease_pauses_rotation() {
    let mut game = clockwork_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = false;
    // Empty board + hand-built hub so the parked snake cannot hit a random wall
    game.obstacles.clear();
    game.clockwork_blades.clear();
    game.clockwork_pivot = Some(Point {
        x: 10,
        y: 10,
    });
    game.obstacles.insert(Point {
        x: 10,
        y: 10,
    });
    game.clockwork_arms = vec![Direction::Up, Direction::Right, Direction::Down];
    game.snake = Snake::new(Point {
        x: 20,
        y: 20,
    });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: 35,
        y: 35,
    };
    game.clockwork_grease = 12;

    game.tick_counter = 5; // tick 6 would be a scheduled rotation
    game.state = GameState::Playing;
    let blades_before: std::collections::HashSet<Point> = game.clockwork_blades.clone();
    let rotations_before = game.clockwork_rotations;
    game.update();

    assert_eq!(game.tick_counter, 6);
    assert_eq!(
        game.clockwork_rotations, rotations_before,
        "greased gears must not rotate on a period tick"
    );
    assert_eq!(game.clockwork_blades, blades_before, "greased gears must not move the blades");
    assert_eq!(game.clockwork_grease, 11, "the grease timer must tick down while greased");
}

#[test]
fn test_clockwork_mainspring_unwinds_at_tick_200() {
    let mut game = clockwork_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(5);
    game.auto_pilot = false;
    pin_ambient_spawners(&mut game);
    // Hand-built gear on an empty board so the parked snake cannot hit a
    // random wall: hub at (7,7), fan arms Up/Right/Down, a few blade cells
    game.obstacles.clear();
    game.clockwork_blades.clear();
    game.clockwork_pivot = Some(Point {
        x: 7,
        y: 7,
    });
    game.obstacles.insert(Point {
        x: 7,
        y: 7,
    });
    game.clockwork_arms = vec![Direction::Up, Direction::Right, Direction::Down];
    for p in [
        Point {
            x: 7,
            y: 6,
        },
        Point {
            x: 7,
            y: 5,
        },
        Point {
            x: 8,
            y: 7,
        },
        Point {
            x: 9,
            y: 7,
        },
        Point {
            x: 7,
            y: 8,
        },
    ] {
        game.clockwork_blades.insert(p);
        game.obstacles.insert(p);
    }
    game.snake = Snake::new(Point {
        x: 20,
        y: 20,
    });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: 25,
        y: 25,
    };
    let blades_before: Vec<Point> = game.clockwork_blades.iter().copied().collect();
    assert!(!blades_before.is_empty());

    game.tick_counter = 199; // the next update runs tick 200
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.clockwork_unwinds, 1, "the mainspring unwinds once per cycle");
    assert!(game.clockwork_blades.is_empty(), "all blades retract when the mainspring unwinds");
    assert_eq!(
        game.clockwork_retract,
        Game::CLOCKWORK_UNWIND_TICKS,
        "the gears stay open for CLOCKWORK_UNWIND_TICKS ticks"
    );
    for p in &blades_before {
        assert!(
            !game.obstacles.contains(p),
            "retracted blades must leave the obstacle mirror: {p:?}"
        );
    }
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "the unwind must never kill (head: {:?})",
        game.snake.head()
    );

    // 50 ticks later the cycle turns over (tick_counter wraps at 250 back to
    // 0) and the gears re-engage if the arms extend fairly; simulate the
    // elapsed countdown by leaving a single retract tick
    game.clockwork_retract = 1;
    game.tick_counter = 249; // the next update runs tick 250, which wraps to 0
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.tick_counter, 0, "tick_counter wraps at 250");
    assert!(
        !game.clockwork_blades.is_empty(),
        "the gears must re-engage when the cycle turns over (retract: {})",
        game.clockwork_retract
    );
    for blade in &game.clockwork_blades {
        assert!(
            game.obstacles.contains(blade),
            "re-engaged blades must be mirrored into obstacles: {blade:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(blade),
            "re-engaged blades must never land on the snake: {blade:?}"
        );
    }
}

#[test]
fn test_clockwork_bot_survives_the_gears() {
    let mut game = clockwork_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            assert!(
                !game.clockwork_blades.contains(&game.snake.head()),
                "the autopilot must never end a tick on a blade (head: {:?})",
                game.snake.head()
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Clockwork (lives: {}, turns: {}, jams: {}, score: {})",
        game.lives,
        game.clockwork_rotations,
        game.clockwork_jams,
        game.score
    );
}

#[test]
fn test_clockwork_persists_through_history_rewind() {
    let mut game = clockwork_game(30, 30);
    game.clockwork_rotations = 7;
    game.clockwork_jams = 2;
    game.clockwork_unwinds = 1;
    game.clockwork_grease = 4;
    game.clockwork_blades.clear();
    game.clockwork_blades.insert(Point {
        x: 8,
        y: 7,
    });
    game.clockwork_pivot = Some(Point {
        x: 7,
        y: 7,
    });
    game.save_history_state();
    game.clockwork_rotations = 0;
    game.clockwork_jams = 0;
    game.clockwork_unwinds = 0;
    game.clockwork_grease = 0;
    game.clockwork_blades.clear();
    game.clockwork_pivot = None;

    game.rewind_time();

    assert_eq!(
        game.clockwork_rotations, 7,
        "clockwork_rotations must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.clockwork_jams, 2);
    assert_eq!(game.clockwork_unwinds, 1);
    assert_eq!(game.clockwork_grease, 4);
    assert_eq!(
        game.clockwork_pivot,
        Some(Point {
            x: 7,
            y: 7
        }),
        "clockwork_pivot must survive a time-rewind through HistoryState"
    );
    assert!(
        game.clockwork_blades.contains(&Point {
            x: 8,
            y: 7
        }),
        "clockwork_blades must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_clockwork_persists_in_save_file() {
    let mut game = clockwork_game(30, 30);
    game.clockwork_rotations = 9;
    game.clockwork_jams = 4;
    game.clockwork_unwinds = 2;
    let path = std::env::temp_dir().join(format!(
        "clockwork_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"clockwork_rotations\":9")
            && json.contains("\"clockwork_jams\":4")
            && json.contains("\"clockwork_unwinds\":2")
            && json.contains("\"clockwork_pivot\"")
            && json.contains("\"clockwork_blades\"")
            && json.contains("\"clockwork_arms\""),
        "SaveState JSON must contain the clockwork fields, got: {}",
        &json[..json.len().min(200)]
    );
}
