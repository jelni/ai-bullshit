use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn cold_planer_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::ColdPlaner;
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

fn place_cold_planers(
    game: &mut Game,
    cold_planers: &[(Point, Direction)],
    milled_strips: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.cold_planers = cold_planers.iter().map(|(p, _)| *p).collect();
    game.cold_planer_dirs = cold_planers.iter().map(|(_, d)| *d).collect();
    game.cold_planer_milled_strips = milled_strips.iter().map(|(p, _)| *p).collect();
    game.cold_planer_milled_strip_ttls = milled_strips.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in cold_planers {
        game.obstacles.insert(*p);
    }
    for (p, _) in milled_strips {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_cold_planer_reset_seeds_cold_planers_fairly() {
    let game = cold_planer_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.cold_planers.len(), 2, "reset must seed two cold planers");
    assert_eq!(game.cold_planer_dirs.len(), 2);
    assert!(game.cold_planer_milled_strips.is_empty(), "the site starts milled-strip-free");
    assert_eq!(game.cold_planer_spawns, 2);
    assert_eq!(game.cold_planer_drives, 0);
    assert_eq!(game.cold_planer_turns, 0);
    assert_eq!(game.cold_planer_drops, 0);
    assert_eq!(game.cold_planer_milled_strip_expiries, 0);
    assert_eq!(game.cold_planer_drum_stops, 0);
    assert_eq!(game.cold_planer_paused, 0);
    assert_eq!(game.cold_planer_milling_runs, 0);
    assert_eq!(game.cold_planer_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for cold_planer in &game.cold_planers {
        assert!(
            game.obstacles.contains(cold_planer),
            "a cold planer must be mirrored into obstacles: {cold_planer:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(cold_planer),
            "a cold planer must never sit on the snake: {cold_planer:?}"
        );
        assert_ne!(*cold_planer, game.food, "a cold planer must never sit on the food");
        assert!(
            cold_planer
                .x
                .abs_diff(spawn.x)
                .saturating_add(cold_planer.y.abs_diff(spawn.y))
                >= 6,
            "a seeded cold planer must keep its distance from the spawn: {cold_planer:?}"
        );
    }
}

#[test]
fn test_cold_planer_drives_in_its_heading() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_cold_planers(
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

    game.tick_counter = Game::COLD_PLANER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.cold_planers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.cold_planer_dirs[0], Direction::Right);
    assert_eq!(game.cold_planer_drives, 1);
    assert_eq!(game.cold_planer_turns, 0);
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
fn test_cold_planer_blocked_turns_counter_clockwise() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_cold_planers(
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

    game.tick_counter = Game::COLD_PLANER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.cold_planers[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked cold planer turns counter-clockwise and drives that way"
    );
    assert_eq!(game.cold_planer_dirs[0], Direction::Up);
    assert_eq!(game.cold_planer_drives, 1);
    assert_eq!(game.cold_planer_turns, 1);
}

#[test]
fn test_cold_planer_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_cold_planers(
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

    game.tick_counter = Game::COLD_PLANER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.cold_planers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.cold_planer_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.cold_planer_drives, 0);
    assert_eq!(game.cold_planer_turns, 1);
}

#[test]
fn test_cold_planer_never_drives_onto_the_next_head_cell() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_cold_planers(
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

    game.tick_counter = Game::COLD_PLANER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.cold_planers[0],
        Point {
            x: 22,
            y: 21
        },
        "a cold planer must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.cold_planer_dirs[0], Direction::Down);
    assert_eq!(game.cold_planer_turns, 1);
}

#[test]
fn test_cold_planer_drops_a_milled_strip_behind_itself() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_cold_planers(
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

    game.tick_counter = Game::COLD_PLANER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.cold_planers[0],
        Point {
            x: 10,
            y: 10
        },
        "the cold planer does not drive on the drop tick"
    );
    assert_eq!(
        game.cold_planer_milled_strips,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a milled strip behind itself"
    );
    assert_eq!(game.cold_planer_milled_strip_ttls, vec![Game::COLD_PLANER_MILLED_STRIP_TTL]);
    assert_eq!(game.cold_planer_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a milled strip must be mirrored into obstacles"
    );
}

#[test]
fn test_cold_planer_milled_strips_expire_and_leave_obstacles() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_cold_planers(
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
        game.cold_planer_milled_strips,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent milled strip expires away, the fresh one stays"
    );
    assert_eq!(game.cold_planer_milled_strip_ttls, vec![4], "milled strips expire every tick");
    assert_eq!(game.cold_planer_milled_strip_expiries, 1);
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
fn test_cold_planer_milled_strips_stay_capped() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 milled strip cap is clamp(900/80, 8, 16) = 11.
    let milled_strips: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::COLD_PLANER_MILLED_STRIP_TTL,
            )
        })
        .collect();
    place_cold_planers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &milled_strips,
    );

    game.tick_counter = Game::COLD_PLANER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.cold_planer_milled_strips.len(), 11, "milled strips must stay capped");
    assert_eq!(game.cold_planer_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_cold_planer_entering_a_cold_planer_kills() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_cold_planers(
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
        "entering a cold planer must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_cold_planer_entering_a_milled_strip_kills() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_cold_planers(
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
            Game::COLD_PLANER_MILLED_STRIP_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a milled strip must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_cold_planer_arrivals_come_up_to_the_cap() {
    let mut game = cold_planer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_cold_planers(&mut game, &[], &[]);
    game.cold_planer_spawns = 0;

    game.tick_counter = Game::COLD_PLANER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.cold_planers.len(), 1, "a fresh cold planer must roll in");
    assert_eq!(game.cold_planer_spawns, 1);
    assert!(game.obstacles.contains(&game.cold_planers[0]));

    // At the cap (40x40 -> 6) no further cold planer arrives.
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
    place_cold_planers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::COLD_PLANER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.cold_planers.len(), 6, "cold planers must stay capped");
    assert_eq!(game.cold_planer_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_cold_planer_tick_200_of_cycle_is_milling_run() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_cold_planers(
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
    game.cold_planer_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.cold_planers.is_empty(), "every cold planer must head in");
    assert!(game.cold_planer_dirs.is_empty(), "headings go with them");
    assert!(game.cold_planer_milled_strips.is_empty(), "the site is cleared");
    assert_eq!(game.cold_planer_milled_strip_ttls.len(), 0);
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
    assert_eq!(game.cold_planer_milling_runs, 2);
    assert_eq!(game.cold_planer_paused, 0);
}

#[test]
fn test_cold_planer_eating_food_triggers_the_drum_stop_and_clears_milled_strips() {
    let mut game = cold_planer_game(30, 30);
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
    place_cold_planers(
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
    assert_eq!(game.cold_planer_drum_stops, 1, "eating food must trigger the drum stop");
    assert_eq!(game.cold_planer_paused, Game::COLD_PLANER_DRUM_STOP_TICKS);
    assert!(game.cold_planer_milled_strips.is_empty(), "the drum stop clears the milled strips away");
    assert_eq!(game.cold_planer_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::COLD_PLANER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.cold_planers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused cold planers do not drive"
    );
    assert!(game.cold_planer_milled_strips.is_empty(), "paused cold planers do not drive milled strips");
    assert_eq!(game.cold_planer_paused, Game::COLD_PLANER_DRUM_STOP_TICKS - 1);
}

#[test]
fn test_cold_planer_milled_strips_expire_while_paused() {
    let mut game = cold_planer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_cold_planers(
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
    game.cold_planer_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.cold_planer_milled_strips.is_empty(), "milled strips expire even while paused");
    assert_eq!(game.cold_planer_milled_strip_expiries, 1);
    assert_eq!(game.cold_planer_paused, 4);
}

#[test]
fn test_cold_planer_bot_never_enters_a_cold_planer_or_milled_strip() {
    let mut game = cold_planer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.cold_planers.contains(&head),
                "the autopilot must never stand on a cold planer (head: {head:?})"
            );
            assert!(
                !game.cold_planer_milled_strips.contains(&head),
                "the autopilot must never stand on a milled strip (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects cold planer and milled strip cells outright.
    let cold_planer = Point {
        x: 5,
        y: 5,
    };
    let milled_strip_cell = Point {
        x: 6,
        y: 5,
    };
    place_cold_planers(
        &mut game,
        &[(cold_planer, Direction::Right)],
        &[(milled_strip_cell, Game::COLD_PLANER_MILLED_STRIP_TTL)],
    );
    assert!(
        !game.is_safe_final_p(cold_planer, 0, 0),
        "is_safe_final_p must reject a cold planer cell"
    );
    assert!(
        !game.is_safe_final_p(milled_strip_cell, 0, 0),
        "is_safe_final_p must reject a milled strip cell"
    );
}

#[test]
fn test_cold_planer_persists_through_history_rewind() {
    let mut game = cold_planer_game(30, 30);
    place_cold_planers(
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
    game.cold_planer_drives = 7;
    game.cold_planer_turns = 3;
    game.cold_planer_spawns = 5;
    game.cold_planer_drops = 2;
    game.cold_planer_milled_strip_expiries = 1;
    game.cold_planer_drum_stops = 4;
    game.cold_planer_paused = 9;
    game.cold_planer_milling_runs = 6;
    game.cold_planer_clears = 8;
    game.save_history_state();
    place_cold_planers(&mut game, &[], &[]);
    game.cold_planer_drives = 0;
    game.cold_planer_turns = 0;
    game.cold_planer_spawns = 0;
    game.cold_planer_drops = 0;
    game.cold_planer_milled_strip_expiries = 0;
    game.cold_planer_drum_stops = 0;
    game.cold_planer_paused = 0;
    game.cold_planer_milling_runs = 0;
    game.cold_planer_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.cold_planers,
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
    assert_eq!(game.cold_planer_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.cold_planer_milled_strips,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.cold_planer_milled_strip_ttls, vec![42]);
    assert_eq!(game.cold_planer_drives, 7);
    assert_eq!(game.cold_planer_turns, 3);
    assert_eq!(game.cold_planer_spawns, 5);
    assert_eq!(game.cold_planer_drops, 2);
    assert_eq!(game.cold_planer_milled_strip_expiries, 1);
    assert_eq!(game.cold_planer_drum_stops, 4);
    assert_eq!(game.cold_planer_paused, 9);
    assert_eq!(game.cold_planer_milling_runs, 6);
    assert_eq!(game.cold_planer_clears, 8);
}
