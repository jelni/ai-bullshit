use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn wheel_loader_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::WheelLoader;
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

fn place_wheel_loaders(
    game: &mut Game,
    wheel_loaders: &[(Point, Direction)],
    aggregate_piles: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.wheel_loaders = wheel_loaders.iter().map(|(p, _)| *p).collect();
    game.wheel_loader_dirs = wheel_loaders.iter().map(|(_, d)| *d).collect();
    game.wheel_loader_aggregate_piles = aggregate_piles.iter().map(|(p, _)| *p).collect();
    game.wheel_loader_aggregate_pile_ttls = aggregate_piles.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in wheel_loaders {
        game.obstacles.insert(*p);
    }
    for (p, _) in aggregate_piles {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_wheel_loader_reset_seeds_wheel_loaders_fairly() {
    let game = wheel_loader_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.wheel_loaders.len(), 2, "reset must seed two wheel_loaders");
    assert_eq!(game.wheel_loader_dirs.len(), 2);
    assert!(game.wheel_loader_aggregate_piles.is_empty(), "the road starts aggregate-pile-free");
    assert_eq!(game.wheel_loader_spawns, 2);
    assert_eq!(game.wheel_loader_drives, 0);
    assert_eq!(game.wheel_loader_turns, 0);
    assert_eq!(game.wheel_loader_drops, 0);
    assert_eq!(game.wheel_loader_aggregate_pile_expiries, 0);
    assert_eq!(game.wheel_loader_bucket_stops, 0);
    assert_eq!(game.wheel_loader_paused, 0);
    assert_eq!(game.wheel_loader_stockpile_runs, 0);
    assert_eq!(game.wheel_loader_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for wheel_loader in &game.wheel_loaders {
        assert!(
            game.obstacles.contains(wheel_loader),
            "a wheel loader must be mirrored into obstacles: {wheel_loader:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(wheel_loader),
            "a wheel loader must never sit on the snake: {wheel_loader:?}"
        );
        assert_ne!(*wheel_loader, game.food, "a wheel loader must never sit on the food");
        assert!(
            wheel_loader
                .x
                .abs_diff(spawn.x)
                .saturating_add(wheel_loader.y.abs_diff(spawn.y))
                >= 6,
            "a seeded wheel loader must keep its distance from the spawn: {wheel_loader:?}"
        );
    }
}

#[test]
fn test_wheel_loader_drives_in_its_heading() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &[],
    );

    game.tick_counter = Game::WHEEL_LOADER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.wheel_loaders[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.wheel_loader_dirs[0], Direction::Right);
    assert_eq!(game.wheel_loader_drives, 1);
    assert_eq!(game.wheel_loader_turns, 0);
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
}

#[test]
fn test_wheel_loader_blocked_turns_clockwise() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &[],
    );
    game.obstacles.insert(Point {
        x: 11,
        y: 10,
    }); // boards dead ahead

    game.tick_counter = Game::WHEEL_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.wheel_loaders[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked wheel loader turns clockwise and drives that way"
    );
    assert_eq!(game.wheel_loader_dirs[0], Direction::Down);
    assert_eq!(game.wheel_loader_drives, 1);
    assert_eq!(game.wheel_loader_turns, 1);
}

#[test]
fn test_wheel_loader_boxed_in_turns_clockwise_in_place() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &[],
    );
    for p in [
        Point {
            x: 11,
            y: 10,
        },
        Point {
            x: 9,
            y: 10,
        },
        Point {
            x: 10,
            y: 9,
        },
        Point {
            x: 10,
            y: 11,
        },
    ] {
        game.obstacles.insert(p);
    }

    game.tick_counter = Game::WHEEL_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.wheel_loaders[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.wheel_loader_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.wheel_loader_drives, 0);
    assert_eq!(game.wheel_loader_turns, 1);
}

#[test]
fn test_wheel_loader_never_drives_onto_the_next_head_cell() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 22,
                y: 20,
            },
            Direction::Left,
        )],
        &[],
    );

    game.tick_counter = Game::WHEEL_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.wheel_loaders[0],
        Point {
            x: 22,
            y: 19
        },
        "a wheel loader must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.wheel_loader_dirs[0], Direction::Up);
    assert_eq!(game.wheel_loader_turns, 1);
}

#[test]
fn test_wheel_loader_drops_an_aggregate_pile_behind_itself() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &[],
    );

    game.tick_counter = Game::WHEEL_LOADER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.wheel_loaders[0],
        Point {
            x: 10,
            y: 10
        },
        "the wheel loader does not drive on the drop tick"
    );
    assert_eq!(
        game.wheel_loader_aggregate_piles,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops an aggregate pile behind itself"
    );
    assert_eq!(game.wheel_loader_aggregate_pile_ttls, vec![Game::WHEEL_LOADER_AGGREGATE_PILE_TTL]);
    assert_eq!(game.wheel_loader_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "an aggregate pile must be mirrored into obstacles"
    );
}

#[test]
fn test_wheel_loader_aggregate_piles_expire_and_leave_obstacles() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 8,
                y: 8,
            },
            Direction::Right,
        )],
        &[
            (
                Point {
                    x: 12,
                    y: 12,
                },
                1,
            ),
            (
                Point {
                    x: 13,
                    y: 12,
                },
                5,
            ),
        ],
    );

    game.tick_counter = 0; // tick 1: no drive, no drop
    game.update();

    assert_eq!(
        game.wheel_loader_aggregate_piles,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent aggregate pile expires away, the fresh one stays"
    );
    assert_eq!(game.wheel_loader_aggregate_pile_ttls, vec![4], "aggregate piles expire every tick");
    assert_eq!(game.wheel_loader_aggregate_pile_expiries, 1);
    assert!(!game.obstacles.contains(&Point {
        x: 12,
        y: 12
    }));
    assert!(game.obstacles.contains(&Point {
        x: 13,
        y: 12
    }));
}

#[test]
fn test_wheel_loader_aggregate_piles_stay_capped() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 aggregate pile cap is clamp(900/80, 8, 16) = 11.
    let aggregate_piles: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::WHEEL_LOADER_AGGREGATE_PILE_TTL,
            )
        })
        .collect();
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &aggregate_piles,
    );

    game.tick_counter = Game::WHEEL_LOADER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.wheel_loader_aggregate_piles.len(), 11, "aggregate piles must stay capped");
    assert_eq!(game.wheel_loader_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_wheel_loader_entering_a_wheel_loader_kills() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 11,
                y: 10,
            },
            Direction::Left,
        )],
        &[],
    );

    game.tick_counter = 0; // tick 1: no drive
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a wheel loader must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_wheel_loader_entering_an_aggregate_pile_kills() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 20,
                y: 8,
            },
            Direction::Left,
        )],
        &[(
            Point {
                x: 11,
                y: 10,
            },
            Game::WHEEL_LOADER_AGGREGATE_PILE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering an aggregate pile must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_wheel_loader_arrivals_come_up_to_the_cap() {
    let mut game = wheel_loader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(&mut game, &[], &[]);
    game.wheel_loader_spawns = 0;

    game.tick_counter = Game::WHEEL_LOADER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.wheel_loaders.len(), 1, "a fresh wheel loader must roll in");
    assert_eq!(game.wheel_loader_spawns, 1);
    assert!(game.obstacles.contains(&game.wheel_loaders[0]));

    // At the cap (40x40 -> 6) no further wheel loader arrives.
    let full: Vec<(Point, Direction)> = (0..6)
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
    place_wheel_loaders(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::WHEEL_LOADER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.wheel_loaders.len(), 6, "wheel_loaders must stay capped");
    assert_eq!(game.wheel_loader_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_wheel_loader_tick_200_of_cycle_is_stockpile_run() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_wheel_loaders(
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
        &[(
            Point {
                x: 18,
                y: 20,
            },
            50,
        )],
    );
    game.wheel_loader_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.wheel_loaders.is_empty(), "every wheel loader must head in");
    assert!(game.wheel_loader_dirs.is_empty(), "headings go with them");
    assert!(game.wheel_loader_aggregate_piles.is_empty(), "the site is cleared");
    assert_eq!(game.wheel_loader_aggregate_pile_ttls.len(), 0);
    for p in [
        Point {
            x: 20,
            y: 20,
        },
        Point {
            x: 22,
            y: 18,
        },
        Point {
            x: 18,
            y: 20,
        },
    ] {
        assert!(!game.obstacles.contains(&p), "{p:?} must leave obstacles");
    }
    assert_eq!(game.wheel_loader_stockpile_runs, 2);
    assert_eq!(game.wheel_loader_paused, 0);
}

#[test]
fn test_wheel_loader_eating_food_triggers_the_bucket_stop_and_clears_aggregate_piles() {
    let mut game = wheel_loader_game(30, 30);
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
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 20,
                y: 20,
            },
            Direction::Right,
        )],
        &[
            (
                Point {
                    x: 18,
                    y: 18,
                },
                50,
            ),
            (
                Point {
                    x: 19,
                    y: 18,
                },
                50,
            ),
        ],
    );

    game.tick_counter = 0; // tick 1: no drive, no drop
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert_eq!(game.wheel_loader_bucket_stops, 1, "eating food must trigger the bucket stop");
    assert_eq!(game.wheel_loader_paused, Game::WHEEL_LOADER_BUCKET_STOP_TICKS);
    assert!(game.wheel_loader_aggregate_piles.is_empty(), "the bucket stop clears the aggregate piles away");
    assert_eq!(game.wheel_loader_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::WHEEL_LOADER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.wheel_loaders[0],
        Point {
            x: 20,
            y: 20
        },
        "paused wheel loaders do not drive"
    );
    assert!(game.wheel_loader_aggregate_piles.is_empty(), "paused wheel loaders do not drop aggregate piles");
    assert_eq!(game.wheel_loader_paused, Game::WHEEL_LOADER_BUCKET_STOP_TICKS - 1);
}

#[test]
fn test_wheel_loader_aggregate_piles_expire_while_paused() {
    let mut game = wheel_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_wheel_loaders(
        &mut game,
        &[(
            Point {
                x: 8,
                y: 8,
            },
            Direction::Right,
        )],
        &[(
            Point {
                x: 12,
                y: 12,
            },
            1,
        )],
    );
    game.wheel_loader_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.wheel_loader_aggregate_piles.is_empty(), "aggregate piles expire even while paused");
    assert_eq!(game.wheel_loader_aggregate_pile_expiries, 1);
    assert_eq!(game.wheel_loader_paused, 4);
}

#[test]
fn test_wheel_loader_bot_never_enters_a_wheel_loader_or_aggregate_pile() {
    let mut game = wheel_loader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.wheel_loaders.contains(&head),
                "the autopilot must never stand on a wheel loader (head: {head:?})"
            );
            assert!(
                !game.wheel_loader_aggregate_piles.contains(&head),
                "the autopilot must never stand on an aggregate pile (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects wheel loader and aggregate-pile cells outright.
    let wheel_loader = Point {
        x: 5,
        y: 5,
    };
    let aggregate_pile_cell = Point {
        x: 6,
        y: 5,
    };
    place_wheel_loaders(
        &mut game,
        &[(wheel_loader, Direction::Right)],
        &[(aggregate_pile_cell, Game::WHEEL_LOADER_AGGREGATE_PILE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(wheel_loader, 0, 0),
        "is_safe_final_p must reject a wheel loader cell"
    );
    assert!(
        !game.is_safe_final_p(aggregate_pile_cell, 0, 0),
        "is_safe_final_p must reject an aggregate-pile cell"
    );
}

#[test]
fn test_wheel_loader_persists_through_history_rewind() {
    let mut game = wheel_loader_game(30, 30);
    place_wheel_loaders(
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
                Direction::Down,
            ),
        ],
        &[(
            Point {
                x: 11,
                y: 12,
            },
            42,
        )],
    );
    game.wheel_loader_drives = 7;
    game.wheel_loader_turns = 3;
    game.wheel_loader_spawns = 5;
    game.wheel_loader_drops = 2;
    game.wheel_loader_aggregate_pile_expiries = 1;
    game.wheel_loader_bucket_stops = 4;
    game.wheel_loader_paused = 9;
    game.wheel_loader_stockpile_runs = 6;
    game.wheel_loader_clears = 8;
    game.save_history_state();
    place_wheel_loaders(&mut game, &[], &[]);
    game.wheel_loader_drives = 0;
    game.wheel_loader_turns = 0;
    game.wheel_loader_spawns = 0;
    game.wheel_loader_drops = 0;
    game.wheel_loader_aggregate_pile_expiries = 0;
    game.wheel_loader_bucket_stops = 0;
    game.wheel_loader_paused = 0;
    game.wheel_loader_stockpile_runs = 0;
    game.wheel_loader_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.wheel_loaders,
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
    assert_eq!(game.wheel_loader_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.wheel_loader_aggregate_piles,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.wheel_loader_aggregate_pile_ttls, vec![42]);
    assert_eq!(game.wheel_loader_drives, 7);
    assert_eq!(game.wheel_loader_turns, 3);
    assert_eq!(game.wheel_loader_spawns, 5);
    assert_eq!(game.wheel_loader_drops, 2);
    assert_eq!(game.wheel_loader_aggregate_pile_expiries, 1);
    assert_eq!(game.wheel_loader_bucket_stops, 4);
    assert_eq!(game.wheel_loader_paused, 9);
    assert_eq!(game.wheel_loader_stockpile_runs, 6);
    assert_eq!(game.wheel_loader_clears, 8);
}
