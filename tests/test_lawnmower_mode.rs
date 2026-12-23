use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn lawnmower_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Lawnmower;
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
    for x in 23..28 {
        game.mines.insert(Point {
            x,
            y: 1,
        });
    }
}

fn park_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point {
        x,
        y,
    });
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

fn place_mowers(game: &mut Game, mowers: &[(Point, Direction)]) {
    game.obstacles.clear();
    game.mowers = mowers.iter().map(|(p, _)| *p).collect();
    game.mower_dirs = mowers.iter().map(|(_, d)| *d).collect();
    game.mower_stripes = game.mowers.clone();
    for (p, _) in mowers {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_lawnmower_reset_seeds_mowers_fairly() {
    let game = lawnmower_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.mowers.len(), 2, "reset must seed two mowers");
    assert_eq!(game.mower_dirs.len(), 2);
    assert_eq!(game.mower_stripes.len(), 2, "each seeded mower marks a stripe");
    assert_eq!(game.mower_spawns, 2);
    assert_eq!(game.mower_mows, 0);
    assert_eq!(game.mower_turns, 0);
    assert_eq!(game.mower_shreds, 0);
    assert_eq!(game.mower_stalls, 0);
    assert_eq!(game.mower_stalled, 0);
    assert_eq!(game.mower_refuels, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for (mower, dir) in game.mowers.iter().zip(game.mower_dirs.iter()) {
        assert!(
            matches!(dir, Direction::Left | Direction::Right),
            "a mower only ever faces along its row: {dir:?}"
        );
        assert!(
            game.obstacles.contains(mower),
            "a mower must be mirrored into obstacles: {mower:?}"
        );
        assert!(game.mower_stripes.contains(mower), "a mower must sit on its stripe: {mower:?}");
        assert!(
            !game.snake.body_map.contains_key(mower),
            "a mower must never sit on the snake: {mower:?}"
        );
        assert_ne!(*mower, game.food, "a mower must never sit on the food");
        assert!(
            mower.x.abs_diff(spawn.x).saturating_add(mower.y.abs_diff(spawn.y)) >= 6,
            "a seeded mower must keep its distance from the spawn: {mower:?}"
        );
    }
}

#[test]
fn test_lawnmower_advances_along_its_row_leaving_a_stripe() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );

    game.tick_counter = Game::MOWER_MOW_PERIOD - 1; // the scheduled mow tick
    game.update();

    assert_eq!(
        game.mowers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.mower_dirs[0], Direction::Right);
    assert_eq!(game.mower_mows, 1);
    assert_eq!(game.mower_turns, 0);
    assert!(game.obstacles.contains(&Point {
        x: 11,
        y: 10
    }));
    assert!(
        !game.obstacles.contains(&Point {
            x: 10,
            y: 10
        }),
        "the vacated cell must leave obstacles"
    );
    assert!(
        game.mower_stripes.contains(&Point {
            x: 10,
            y: 10
        }) && game.mower_stripes.contains(&Point {
            x: 11,
            y: 10
        }),
        "the mower must leave a stripe over both cells"
    );
}

#[test]
fn test_lawnmower_reverses_at_the_end_of_its_row() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );
    game.obstacles.insert(Point {
        x: 11,
        y: 10,
    }); // a fence dead ahead

    game.tick_counter = Game::MOWER_MOW_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mowers[0],
        Point {
            x: 9,
            y: 10
        },
        "a blocked mower reverses and mows back along its row"
    );
    assert_eq!(game.mower_dirs[0], Direction::Left);
    assert_eq!(game.mower_mows, 1);
    assert_eq!(game.mower_turns, 1);
}

#[test]
fn test_lawnmower_boxed_in_turns_around_in_place() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );
    game.obstacles.insert(Point {
        x: 11,
        y: 10,
    });
    game.obstacles.insert(Point {
        x: 9,
        y: 10,
    });

    game.tick_counter = Game::MOWER_MOW_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mowers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.mower_dirs[0], Direction::Left, "but it turns around");
    assert_eq!(game.mower_mows, 0);
    assert_eq!(game.mower_turns, 1);
}

#[test]
fn test_lawnmower_never_advances_onto_the_next_head_cell() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 22,
                y: 20,
            },
            Direction::Left,
        )],
    );

    game.tick_counter = Game::MOWER_MOW_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mowers[0],
        Point {
            x: 23,
            y: 20
        },
        "a mower must reverse rather than roll onto the next-head cell"
    );
    assert_eq!(game.mower_dirs[0], Direction::Right);
    assert_eq!(game.mower_turns, 1);
}

#[test]
fn test_lawnmower_vertical_heading_is_normalised_to_its_row() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Up,
        )],
    );

    game.tick_counter = Game::MOWER_MOW_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mowers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.mower_dirs[0], Direction::Right);
}

#[test]
fn test_lawnmower_shreds_the_food_and_it_respawns() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    game.food = Point {
        x: 11,
        y: 10,
    };
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );

    game.tick_counter = Game::MOWER_MOW_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mowers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.mower_shreds, 1, "rolling over food shreds it");
    assert_ne!(
        game.food,
        Point {
            x: 11,
            y: 10
        },
        "the shredded food must respawn elsewhere"
    );
    assert!(!game.mowers.contains(&game.food), "respawned food never lands on a mower");
    assert!(
        !game.snake.body_map.contains_key(&game.food),
        "respawned food never lands on the snake"
    );
}

#[test]
fn test_lawnmower_entering_a_mower_kills() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 11,
                y: 10,
            },
            Direction::Left,
        )],
    );

    game.tick_counter = 0; // tick 1: no mow
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a mower must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_lawnmower_deliveries_arrive_up_to_the_cap() {
    let mut game = lawnmower_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_mowers(&mut game, &[]);
    game.mower_spawns = 0;

    game.tick_counter = Game::MOWER_SPAWN_PERIOD - 1; // the scheduled delivery
    game.update();

    assert_eq!(game.mowers.len(), 1, "a fresh mower must be delivered");
    assert_eq!(game.mower_spawns, 1);
    assert!(game.obstacles.contains(&game.mowers[0]));
    assert!(matches!(game.mower_dirs[0], Direction::Left | Direction::Right));

    // At the cap (40x40 -> 5) no further mower is delivered.
    let full: Vec<(Point, Direction)> = (0..5)
        .map(|i| {
            (
                Point {
                    x: 5 + i * 3,
                    y: 5,
                },
                Direction::Right,
            )
        })
        .collect();
    place_mowers(&mut game, &full);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::MOWER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.mowers.len(), 5, "mowers must stay capped");
    assert_eq!(game.mower_spawns, 1, "a capped delivery spawns nothing");
}

#[test]
fn test_lawnmower_tick_200_of_cycle_refuels_every_mower() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_mowers(
        &mut game,
        &[
            (
                Point {
                    x: 20,
                    y: 20,
                },
                Direction::Right,
            ),
            (
                Point {
                    x: 22,
                    y: 18,
                },
                Direction::Left,
            ),
        ],
    );
    game.mower_stalled = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.mowers.is_empty(), "every mower must go refuel");
    assert!(game.mower_dirs.is_empty(), "headings go with them");
    assert!(game.mower_stripes.is_empty(), "the stripes grow out");
    assert!(!game.obstacles.contains(&Point {
        x: 20,
        y: 20
    }));
    assert!(!game.obstacles.contains(&Point {
        x: 22,
        y: 18
    }));
    assert_eq!(game.mower_refuels, 2);
    assert_eq!(game.mower_stalled, 0);
}

#[test]
fn test_lawnmower_eating_food_stalls_the_mowers() {
    let mut game = lawnmower_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.snake = Snake::new(Point {
        x: 10,
        y: 10,
    });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point {
        x: 11,
        y: 10,
    }; // the snake eats this tick
    game.auto_pilot = false;
    game.state = GameState::Playing;
    place_mowers(
        &mut game,
        &[(
            Point {
                x: 20,
                y: 20,
            },
            Direction::Right,
        )],
    );

    game.tick_counter = 0; // tick 1: no mow
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert_eq!(game.mower_stalls, 1, "eating food must stall the mowers");
    assert_eq!(game.mower_stalled, Game::MOWER_STALL_TICKS);

    // While stalled, the mow tick moves nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::MOWER_MOW_PERIOD - 1;
    game.update();
    assert_eq!(
        game.mowers[0],
        Point {
            x: 20,
            y: 20
        },
        "stalled mowers do not mow"
    );
    assert_eq!(game.mower_stalled, Game::MOWER_STALL_TICKS - 1);
}

#[test]
fn test_lawnmower_bot_never_enters_a_mower() {
    let mut game = lawnmower_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.mowers.contains(&head),
                "the autopilot must never stand on a mower (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects mower cells outright.
    let mower = Point {
        x: 5,
        y: 5,
    };
    place_mowers(&mut game, &[(mower, Direction::Right)]);
    assert!(!game.is_safe_final_p(mower, 0, 0), "is_safe_final_p must reject a mower cell");
}

#[test]
fn test_lawnmower_persists_through_history_rewind() {
    let mut game = lawnmower_game(30, 30);
    place_mowers(
        &mut game,
        &[
            (
                Point {
                    x: 12,
                    y: 12,
                },
                Direction::Right,
            ),
            (
                Point {
                    x: 18,
                    y: 9,
                },
                Direction::Left,
            ),
        ],
    );
    game.mower_stripes = vec![
        Point {
            x: 11,
            y: 12,
        },
        Point {
            x: 12,
            y: 12,
        },
    ];
    game.mower_mows = 7;
    game.mower_turns = 3;
    game.mower_spawns = 5;
    game.mower_shreds = 2;
    game.mower_stalls = 1;
    game.mower_stalled = 9;
    game.mower_refuels = 4;
    game.save_history_state();
    place_mowers(&mut game, &[]);
    game.mower_mows = 0;
    game.mower_turns = 0;
    game.mower_spawns = 0;
    game.mower_shreds = 0;
    game.mower_stalls = 0;
    game.mower_stalled = 0;
    game.mower_refuels = 0;

    game.rewind_time();

    assert_eq!(
        game.mowers,
        vec![
            Point {
                x: 12,
                y: 12
            },
            Point {
                x: 18,
                y: 9
            }
        ]
    );
    assert_eq!(game.mower_dirs, vec![Direction::Right, Direction::Left]);
    assert_eq!(
        game.mower_stripes,
        vec![
            Point {
                x: 11,
                y: 12
            },
            Point {
                x: 12,
                y: 12
            }
        ]
    );
    assert_eq!(game.mower_mows, 7);
    assert_eq!(game.mower_turns, 3);
    assert_eq!(game.mower_spawns, 5);
    assert_eq!(game.mower_shreds, 2);
    assert_eq!(game.mower_stalls, 1);
    assert_eq!(game.mower_stalled, 9);
    assert_eq!(game.mower_refuels, 4);
}
