use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn trencher_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Trencher;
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

fn place_trenchers(
    game: &mut Game,
    trenchers: &[(Point, Direction)],
    trenches: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.trenchers = trenchers.iter().map(|(p, _)| *p).collect();
    game.trencher_dirs = trenchers.iter().map(|(_, d)| *d).collect();
    game.trencher_trenches = trenches.iter().map(|(p, _)| *p).collect();
    game.trencher_trench_ttls = trenches.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in trenchers {
        game.obstacles.insert(*p);
    }
    for (p, _) in trenches {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_trencher_reset_seeds_trenchers_fairly() {
    let game = trencher_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.trenchers.len(), 2, "reset must seed two trenchers");
    assert_eq!(game.trencher_dirs.len(), 2);
    assert!(game.trencher_trenches.is_empty(), "the site starts trench-free");
    assert_eq!(game.trencher_spawns, 2);
    assert_eq!(game.trencher_drives, 0);
    assert_eq!(game.trencher_turns, 0);
    assert_eq!(game.trencher_drops, 0);
    assert_eq!(game.trencher_trench_expiries, 0);
    assert_eq!(game.trencher_chain_stops, 0);
    assert_eq!(game.trencher_paused, 0);
    assert_eq!(game.trencher_ditch_runs, 0);
    assert_eq!(game.trencher_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for trencher in &game.trenchers {
        assert!(
            game.obstacles.contains(trencher),
            "a trencher must be mirrored into obstacles: {trencher:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(trencher),
            "a trencher must never sit on the snake: {trencher:?}"
        );
        assert_ne!(*trencher, game.food, "a trencher must never sit on the food");
        assert!(
            trencher
                .x
                .abs_diff(spawn.x)
                .saturating_add(trencher.y.abs_diff(spawn.y))
                >= 6,
            "a seeded trencher must keep its distance from the spawn: {trencher:?}"
        );
    }
}

#[test]
fn test_trencher_drives_in_its_heading() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_trenchers(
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

    game.tick_counter = Game::TRENCHER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.trenchers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.trencher_dirs[0], Direction::Right);
    assert_eq!(game.trencher_drives, 1);
    assert_eq!(game.trencher_turns, 0);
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
fn test_trencher_blocked_turns_counter_clockwise() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_trenchers(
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

    game.tick_counter = Game::TRENCHER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.trenchers[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked trencher turns counter-clockwise and drives that way"
    );
    assert_eq!(game.trencher_dirs[0], Direction::Up);
    assert_eq!(game.trencher_drives, 1);
    assert_eq!(game.trencher_turns, 1);
}

#[test]
fn test_trencher_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_trenchers(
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

    game.tick_counter = Game::TRENCHER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.trenchers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.trencher_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.trencher_drives, 0);
    assert_eq!(game.trencher_turns, 1);
}

#[test]
fn test_trencher_never_drives_onto_the_next_head_cell() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_trenchers(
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

    game.tick_counter = Game::TRENCHER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.trenchers[0],
        Point {
            x: 22,
            y: 21
        },
        "a trencher must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.trencher_dirs[0], Direction::Down);
    assert_eq!(game.trencher_turns, 1);
}

#[test]
fn test_trencher_cuts_a_trench_behind_itself() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_trenchers(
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

    game.tick_counter = Game::TRENCHER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.trenchers[0],
        Point {
            x: 10,
            y: 10
        },
        "the trencher does not drive on the drop tick"
    );
    assert_eq!(
        game.trencher_trenches,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it cuts a trench behind itself"
    );
    assert_eq!(game.trencher_trench_ttls, vec![Game::TRENCHER_TRENCH_TTL]);
    assert_eq!(game.trencher_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a open trench must be mirrored into obstacles"
    );
}

#[test]
fn test_trencher_trenches_expire_and_leave_obstacles() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_trenchers(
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
        game.trencher_trenches,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent open trench expires away, the fresh one stays"
    );
    assert_eq!(game.trencher_trench_ttls, vec![4], "open trenches expire every tick");
    assert_eq!(game.trencher_trench_expiries, 1);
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
fn test_trencher_trenches_stay_capped() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 open trench cap is clamp(900/80, 8, 16) = 11.
    let trenches: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::TRENCHER_TRENCH_TTL,
            )
        })
        .collect();
    place_trenchers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &trenches,
    );

    game.tick_counter = Game::TRENCHER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.trencher_trenches.len(), 11, "open trenches must stay capped");
    assert_eq!(game.trencher_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_trencher_entering_a_trencher_kills() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_trenchers(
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
        "entering a trencher must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_trencher_entering_a_trench_kills() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_trenchers(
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
            Game::TRENCHER_TRENCH_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a open trench must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_trencher_arrivals_come_up_to_the_cap() {
    let mut game = trencher_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_trenchers(&mut game, &[], &[]);
    game.trencher_spawns = 0;

    game.tick_counter = Game::TRENCHER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.trenchers.len(), 1, "a fresh trencher must roll in");
    assert_eq!(game.trencher_spawns, 1);
    assert!(game.obstacles.contains(&game.trenchers[0]));

    // At the cap (40x40 -> 6) no further trencher arrives.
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
    place_trenchers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::TRENCHER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.trenchers.len(), 6, "trenchers must stay capped");
    assert_eq!(game.trencher_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_trencher_tick_200_of_cycle_is_ditch_run() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_trenchers(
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
    game.trencher_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.trenchers.is_empty(), "every trencher must head in");
    assert!(game.trencher_dirs.is_empty(), "headings go with them");
    assert!(game.trencher_trenches.is_empty(), "the site is cleared");
    assert_eq!(game.trencher_trench_ttls.len(), 0);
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
    assert_eq!(game.trencher_ditch_runs, 2);
    assert_eq!(game.trencher_paused, 0);
}

#[test]
fn test_trencher_eating_food_triggers_the_chain_stop_and_clears_trenches() {
    let mut game = trencher_game(30, 30);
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
    place_trenchers(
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
    assert_eq!(game.trencher_chain_stops, 1, "eating food must trigger the chain stop");
    assert_eq!(game.trencher_paused, Game::TRENCHER_CHAIN_STOP_TICKS);
    assert!(game.trencher_trenches.is_empty(), "the chain stop clears the open trenches away");
    assert_eq!(game.trencher_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::TRENCHER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.trenchers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused trenchers do not drive"
    );
    assert!(game.trencher_trenches.is_empty(), "paused trenchers do not drive trenches");
    assert_eq!(game.trencher_paused, Game::TRENCHER_CHAIN_STOP_TICKS - 1);
}

#[test]
fn test_trencher_trenches_expire_while_paused() {
    let mut game = trencher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_trenchers(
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
    game.trencher_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.trencher_trenches.is_empty(), "open trenches expire even while paused");
    assert_eq!(game.trencher_trench_expiries, 1);
    assert_eq!(game.trencher_paused, 4);
}

#[test]
fn test_trencher_bot_never_enters_a_trencher_or_trench() {
    let mut game = trencher_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.trenchers.contains(&head),
                "the autopilot must never stand on a trencher (head: {head:?})"
            );
            assert!(
                !game.trencher_trenches.contains(&head),
                "the autopilot must never stand on a open trench (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects trencher and spoil-heap cells outright.
    let trencher = Point {
        x: 5,
        y: 5,
    };
    let trench_cell = Point {
        x: 6,
        y: 5,
    };
    place_trenchers(
        &mut game,
        &[(trencher, Direction::Right)],
        &[(trench_cell, Game::TRENCHER_TRENCH_TTL)],
    );
    assert!(
        !game.is_safe_final_p(trencher, 0, 0),
        "is_safe_final_p must reject a trencher cell"
    );
    assert!(
        !game.is_safe_final_p(trench_cell, 0, 0),
        "is_safe_final_p must reject a spoil-heap cell"
    );
}

#[test]
fn test_trencher_persists_through_history_rewind() {
    let mut game = trencher_game(30, 30);
    place_trenchers(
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
    game.trencher_drives = 7;
    game.trencher_turns = 3;
    game.trencher_spawns = 5;
    game.trencher_drops = 2;
    game.trencher_trench_expiries = 1;
    game.trencher_chain_stops = 4;
    game.trencher_paused = 9;
    game.trencher_ditch_runs = 6;
    game.trencher_clears = 8;
    game.save_history_state();
    place_trenchers(&mut game, &[], &[]);
    game.trencher_drives = 0;
    game.trencher_turns = 0;
    game.trencher_spawns = 0;
    game.trencher_drops = 0;
    game.trencher_trench_expiries = 0;
    game.trencher_chain_stops = 0;
    game.trencher_paused = 0;
    game.trencher_ditch_runs = 0;
    game.trencher_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.trenchers,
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
    assert_eq!(game.trencher_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.trencher_trenches,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.trencher_trench_ttls, vec![42]);
    assert_eq!(game.trencher_drives, 7);
    assert_eq!(game.trencher_turns, 3);
    assert_eq!(game.trencher_spawns, 5);
    assert_eq!(game.trencher_drops, 2);
    assert_eq!(game.trencher_trench_expiries, 1);
    assert_eq!(game.trencher_chain_stops, 4);
    assert_eq!(game.trencher_paused, 9);
    assert_eq!(game.trencher_ditch_runs, 6);
    assert_eq!(game.trencher_clears, 8);
}
