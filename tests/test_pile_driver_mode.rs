use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn pile_driver_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::PileDriver;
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

fn place_pile_drivers(
    game: &mut Game,
    pile_drivers: &[(Point, Direction)],
    stakes: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.pile_drivers = pile_drivers.iter().map(|(p, _)| *p).collect();
    game.pile_driver_dirs = pile_drivers.iter().map(|(_, d)| *d).collect();
    game.pile_driver_stakes = stakes.iter().map(|(p, _)| *p).collect();
    game.pile_driver_stake_ttls = stakes.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in pile_drivers {
        game.obstacles.insert(*p);
    }
    for (p, _) in stakes {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_pile_driver_reset_seeds_pile_drivers_fairly() {
    let game = pile_driver_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.pile_drivers.len(), 2, "reset must seed two pile_drivers");
    assert_eq!(game.pile_driver_dirs.len(), 2);
    assert!(game.pile_driver_stakes.is_empty(), "the site starts stake-free");
    assert_eq!(game.pile_driver_spawns, 2);
    assert_eq!(game.pile_driver_drives, 0);
    assert_eq!(game.pile_driver_turns, 0);
    assert_eq!(game.pile_driver_drops, 0);
    assert_eq!(game.pile_driver_stake_expiries, 0);
    assert_eq!(game.pile_driver_hammer_stops, 0);
    assert_eq!(game.pile_driver_paused, 0);
    assert_eq!(game.pile_driver_rig_runs, 0);
    assert_eq!(game.pile_driver_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for pile_driver in &game.pile_drivers {
        assert!(
            game.obstacles.contains(pile_driver),
            "a pile driver must be mirrored into obstacles: {pile_driver:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(pile_driver),
            "a pile driver must never sit on the snake: {pile_driver:?}"
        );
        assert_ne!(*pile_driver, game.food, "a pile driver must never sit on the food");
        assert!(
            pile_driver
                .x
                .abs_diff(spawn.x)
                .saturating_add(pile_driver.y.abs_diff(spawn.y))
                >= 6,
            "a seeded pile driver must keep its distance from the spawn: {pile_driver:?}"
        );
    }
}

#[test]
fn test_pile_driver_drives_in_its_heading() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(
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

    game.tick_counter = Game::PILE_DRIVER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.pile_drivers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.pile_driver_dirs[0], Direction::Right);
    assert_eq!(game.pile_driver_drives, 1);
    assert_eq!(game.pile_driver_turns, 0);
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
fn test_pile_driver_blocked_turns_clockwise() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(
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

    game.tick_counter = Game::PILE_DRIVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.pile_drivers[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked pile driver turns clockwise and drives that way"
    );
    assert_eq!(game.pile_driver_dirs[0], Direction::Down);
    assert_eq!(game.pile_driver_drives, 1);
    assert_eq!(game.pile_driver_turns, 1);
}

#[test]
fn test_pile_driver_boxed_in_turns_clockwise_in_place() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(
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

    game.tick_counter = Game::PILE_DRIVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.pile_drivers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.pile_driver_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.pile_driver_drives, 0);
    assert_eq!(game.pile_driver_turns, 1);
}

#[test]
fn test_pile_driver_never_drives_onto_the_next_head_cell() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_pile_drivers(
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

    game.tick_counter = Game::PILE_DRIVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.pile_drivers[0],
        Point {
            x: 22,
            y: 19
        },
        "a pile driver must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.pile_driver_dirs[0], Direction::Up);
    assert_eq!(game.pile_driver_turns, 1);
}

#[test]
fn test_pile_driver_drives_a_stake_behind_itself() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(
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

    game.tick_counter = Game::PILE_DRIVER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.pile_drivers[0],
        Point {
            x: 10,
            y: 10
        },
        "the pile driver does not drive on the drop tick"
    );
    assert_eq!(
        game.pile_driver_stakes,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drives a stake behind itself"
    );
    assert_eq!(game.pile_driver_stake_ttls, vec![Game::PILE_DRIVER_STAKE_TTL]);
    assert_eq!(game.pile_driver_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a driven stake must be mirrored into obstacles"
    );
}

#[test]
fn test_pile_driver_stakes_expire_and_leave_obstacles() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(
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
        game.pile_driver_stakes,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent driven stake expires away, the fresh one stays"
    );
    assert_eq!(game.pile_driver_stake_ttls, vec![4], "driven stakes expire every tick");
    assert_eq!(game.pile_driver_stake_expiries, 1);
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
fn test_pile_driver_stakes_stay_capped() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 driven stake cap is clamp(900/80, 8, 16) = 11.
    let stakes: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::PILE_DRIVER_STAKE_TTL,
            )
        })
        .collect();
    place_pile_drivers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &stakes,
    );

    game.tick_counter = Game::PILE_DRIVER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.pile_driver_stakes.len(), 11, "driven stakes must stay capped");
    assert_eq!(game.pile_driver_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_pile_driver_entering_a_pile_driver_kills() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_pile_drivers(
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
        "entering a pile driver must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_pile_driver_entering_a_stake_kills() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_pile_drivers(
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
            Game::PILE_DRIVER_STAKE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a driven stake must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_pile_driver_arrivals_come_up_to_the_cap() {
    let mut game = pile_driver_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(&mut game, &[], &[]);
    game.pile_driver_spawns = 0;

    game.tick_counter = Game::PILE_DRIVER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.pile_drivers.len(), 1, "a fresh pile driver must roll in");
    assert_eq!(game.pile_driver_spawns, 1);
    assert!(game.obstacles.contains(&game.pile_drivers[0]));

    // At the cap (40x40 -> 6) no further pile driver arrives.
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
    place_pile_drivers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::PILE_DRIVER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.pile_drivers.len(), 6, "pile_drivers must stay capped");
    assert_eq!(game.pile_driver_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_pile_driver_tick_200_of_cycle_is_rig_run() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_pile_drivers(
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
    game.pile_driver_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.pile_drivers.is_empty(), "every pile driver must head in");
    assert!(game.pile_driver_dirs.is_empty(), "headings go with them");
    assert!(game.pile_driver_stakes.is_empty(), "the site is cleared");
    assert_eq!(game.pile_driver_stake_ttls.len(), 0);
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
    assert_eq!(game.pile_driver_rig_runs, 2);
    assert_eq!(game.pile_driver_paused, 0);
}

#[test]
fn test_pile_driver_eating_food_triggers_the_boom_stop_and_clears_piles() {
    let mut game = pile_driver_game(30, 30);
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
    place_pile_drivers(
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
    assert_eq!(game.pile_driver_hammer_stops, 1, "eating food must trigger the hammer stop");
    assert_eq!(game.pile_driver_paused, Game::PILE_DRIVER_HAMMER_STOP_TICKS);
    assert!(game.pile_driver_stakes.is_empty(), "the hammer stop clears the driven stakes away");
    assert_eq!(game.pile_driver_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::PILE_DRIVER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.pile_drivers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused pile drivers do not drive"
    );
    assert!(game.pile_driver_stakes.is_empty(), "paused pile drivers do not drive stakes");
    assert_eq!(game.pile_driver_paused, Game::PILE_DRIVER_HAMMER_STOP_TICKS - 1);
}

#[test]
fn test_pile_driver_stakes_expire_while_paused() {
    let mut game = pile_driver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pile_drivers(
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
    game.pile_driver_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.pile_driver_stakes.is_empty(), "driven stakes expire even while paused");
    assert_eq!(game.pile_driver_stake_expiries, 1);
    assert_eq!(game.pile_driver_paused, 4);
}

#[test]
fn test_pile_driver_bot_never_enters_a_pile_driver_or_stake() {
    let mut game = pile_driver_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.pile_drivers.contains(&head),
                "the autopilot must never stand on a pile driver (head: {head:?})"
            );
            assert!(
                !game.pile_driver_stakes.contains(&head),
                "the autopilot must never stand on a driven stake (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects pile driver and spoil-heap cells outright.
    let pile_driver = Point {
        x: 5,
        y: 5,
    };
    let stake_cell = Point {
        x: 6,
        y: 5,
    };
    place_pile_drivers(
        &mut game,
        &[(pile_driver, Direction::Right)],
        &[(stake_cell, Game::PILE_DRIVER_STAKE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(pile_driver, 0, 0),
        "is_safe_final_p must reject a pile driver cell"
    );
    assert!(
        !game.is_safe_final_p(stake_cell, 0, 0),
        "is_safe_final_p must reject a spoil-heap cell"
    );
}

#[test]
fn test_pile_driver_persists_through_history_rewind() {
    let mut game = pile_driver_game(30, 30);
    place_pile_drivers(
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
    game.pile_driver_drives = 7;
    game.pile_driver_turns = 3;
    game.pile_driver_spawns = 5;
    game.pile_driver_drops = 2;
    game.pile_driver_stake_expiries = 1;
    game.pile_driver_hammer_stops = 4;
    game.pile_driver_paused = 9;
    game.pile_driver_rig_runs = 6;
    game.pile_driver_clears = 8;
    game.save_history_state();
    place_pile_drivers(&mut game, &[], &[]);
    game.pile_driver_drives = 0;
    game.pile_driver_turns = 0;
    game.pile_driver_spawns = 0;
    game.pile_driver_drops = 0;
    game.pile_driver_stake_expiries = 0;
    game.pile_driver_hammer_stops = 0;
    game.pile_driver_paused = 0;
    game.pile_driver_rig_runs = 0;
    game.pile_driver_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.pile_drivers,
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
    assert_eq!(game.pile_driver_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.pile_driver_stakes,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.pile_driver_stake_ttls, vec![42]);
    assert_eq!(game.pile_driver_drives, 7);
    assert_eq!(game.pile_driver_turns, 3);
    assert_eq!(game.pile_driver_spawns, 5);
    assert_eq!(game.pile_driver_drops, 2);
    assert_eq!(game.pile_driver_stake_expiries, 1);
    assert_eq!(game.pile_driver_hammer_stops, 4);
    assert_eq!(game.pile_driver_paused, 9);
    assert_eq!(game.pile_driver_rig_runs, 6);
    assert_eq!(game.pile_driver_clears, 8);
}
