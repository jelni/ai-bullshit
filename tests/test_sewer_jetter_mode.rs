use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn sewer_jetter_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::SewerJetter;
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

fn place_sewer_jetters(
    game: &mut Game,
    sewer_jetters: &[(Point, Direction)],
    hose_coils: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.sewer_jetters = sewer_jetters.iter().map(|(p, _)| *p).collect();
    game.sewer_jetter_dirs = sewer_jetters.iter().map(|(_, d)| *d).collect();
    game.sewer_jetter_hose_coils = hose_coils.iter().map(|(p, _)| *p).collect();
    game.sewer_jetter_hose_coil_ttls = hose_coils.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in sewer_jetters {
        game.obstacles.insert(*p);
    }
    for (p, _) in hose_coils {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_sewer_jetter_reset_seeds_sewer_jetters_fairly() {
    let game = sewer_jetter_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.sewer_jetters.len(), 2, "reset must seed two sewer jetters");
    assert_eq!(game.sewer_jetter_dirs.len(), 2);
    assert!(game.sewer_jetter_hose_coils.is_empty(), "the site starts hose-coil-free");
    assert_eq!(game.sewer_jetter_spawns, 2);
    assert_eq!(game.sewer_jetter_drives, 0);
    assert_eq!(game.sewer_jetter_turns, 0);
    assert_eq!(game.sewer_jetter_drops, 0);
    assert_eq!(game.sewer_jetter_hose_coil_expiries, 0);
    assert_eq!(game.sewer_jetter_nozzle_stops, 0);
    assert_eq!(game.sewer_jetter_paused, 0);
    assert_eq!(game.sewer_jetter_jetting_runs, 0);
    assert_eq!(game.sewer_jetter_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for sewer_jetter in &game.sewer_jetters {
        assert!(
            game.obstacles.contains(sewer_jetter),
            "a sewer jetter must be mirrored into obstacles: {sewer_jetter:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(sewer_jetter),
            "a sewer jetter must never sit on the snake: {sewer_jetter:?}"
        );
        assert_ne!(*sewer_jetter, game.food, "a sewer jetter must never sit on the food");
        assert!(
            sewer_jetter
                .x
                .abs_diff(spawn.x)
                .saturating_add(sewer_jetter.y.abs_diff(spawn.y))
                >= 6,
            "a seeded sewer jetter must keep its distance from the spawn: {sewer_jetter:?}"
        );
    }
}

#[test]
fn test_sewer_jetter_drives_in_its_heading() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(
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

    game.tick_counter = Game::SEWER_JETTER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.sewer_jetters[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.sewer_jetter_dirs[0], Direction::Right);
    assert_eq!(game.sewer_jetter_drives, 1);
    assert_eq!(game.sewer_jetter_turns, 0);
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
fn test_sewer_jetter_blocked_turns_clockwise() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(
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

    game.tick_counter = Game::SEWER_JETTER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.sewer_jetters[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked sewer jetter turns clockwise and drives that way"
    );
    assert_eq!(game.sewer_jetter_dirs[0], Direction::Down);
    assert_eq!(game.sewer_jetter_drives, 1);
    assert_eq!(game.sewer_jetter_turns, 1);
}

#[test]
fn test_sewer_jetter_boxed_in_turns_clockwise_in_place() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(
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

    game.tick_counter = Game::SEWER_JETTER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.sewer_jetters[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.sewer_jetter_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.sewer_jetter_drives, 0);
    assert_eq!(game.sewer_jetter_turns, 1);
}

#[test]
fn test_sewer_jetter_never_drives_onto_the_next_head_cell() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_sewer_jetters(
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

    game.tick_counter = Game::SEWER_JETTER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.sewer_jetters[0],
        Point {
            x: 22,
            y: 19
        },
        "a sewer jetter must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.sewer_jetter_dirs[0], Direction::Up);
    assert_eq!(game.sewer_jetter_turns, 1);
}

#[test]
fn test_sewer_jetter_drops_a_hose_coil_behind_itself() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(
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

    game.tick_counter = Game::SEWER_JETTER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.sewer_jetters[0],
        Point {
            x: 10,
            y: 10
        },
        "the sewer jetter does not drive on the drop tick"
    );
    assert_eq!(
        game.sewer_jetter_hose_coils,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a hose coil behind itself"
    );
    assert_eq!(game.sewer_jetter_hose_coil_ttls, vec![Game::SEWER_JETTER_HOSE_COIL_TTL]);
    assert_eq!(game.sewer_jetter_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a hose coil must be mirrored into obstacles"
    );
}

#[test]
fn test_sewer_jetter_hose_coils_expire_and_leave_obstacles() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(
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
        game.sewer_jetter_hose_coils,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent hose coil expires away, the fresh one stays"
    );
    assert_eq!(game.sewer_jetter_hose_coil_ttls, vec![4], "hose coils expire every tick");
    assert_eq!(game.sewer_jetter_hose_coil_expiries, 1);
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
fn test_sewer_jetter_hose_coils_stay_capped() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 hose coil cap is clamp(900/80, 8, 16) = 11.
    let hose_coils: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::SEWER_JETTER_HOSE_COIL_TTL,
            )
        })
        .collect();
    place_sewer_jetters(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &hose_coils,
    );

    game.tick_counter = Game::SEWER_JETTER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.sewer_jetter_hose_coils.len(), 11, "hose coils must stay capped");
    assert_eq!(game.sewer_jetter_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_sewer_jetter_entering_a_sewer_jetter_kills() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_sewer_jetters(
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
        "entering a sewer jetter must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_sewer_jetter_entering_a_hose_coil_kills() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_sewer_jetters(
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
            Game::SEWER_JETTER_HOSE_COIL_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a hose coil must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_sewer_jetter_arrivals_come_up_to_the_cap() {
    let mut game = sewer_jetter_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(&mut game, &[], &[]);
    game.sewer_jetter_spawns = 0;

    game.tick_counter = Game::SEWER_JETTER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.sewer_jetters.len(), 1, "a fresh sewer jetter must roll in");
    assert_eq!(game.sewer_jetter_spawns, 1);
    assert!(game.obstacles.contains(&game.sewer_jetters[0]));

    // At the cap (40x40 -> 6) no further sewer jetter arrives.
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
    place_sewer_jetters(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::SEWER_JETTER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.sewer_jetters.len(), 6, "sewer jetters must stay capped");
    assert_eq!(game.sewer_jetter_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_sewer_jetter_tick_200_of_cycle_is_jetting_run() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_sewer_jetters(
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
    game.sewer_jetter_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.sewer_jetters.is_empty(), "every sewer jetter must head in");
    assert!(game.sewer_jetter_dirs.is_empty(), "headings go with them");
    assert!(game.sewer_jetter_hose_coils.is_empty(), "the site is cleared");
    assert_eq!(game.sewer_jetter_hose_coil_ttls.len(), 0);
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
    assert_eq!(game.sewer_jetter_jetting_runs, 2);
    assert_eq!(game.sewer_jetter_paused, 0);
}

#[test]
fn test_sewer_jetter_eating_food_triggers_the_nozzle_stop_and_clears_hose_coils() {
    let mut game = sewer_jetter_game(30, 30);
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
    place_sewer_jetters(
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
    assert_eq!(game.sewer_jetter_nozzle_stops, 1, "eating food must trigger the nozzle stop");
    assert_eq!(game.sewer_jetter_paused, Game::SEWER_JETTER_NOZZLE_STOP_TICKS);
    assert!(game.sewer_jetter_hose_coils.is_empty(), "the nozzle stop clears the hose coils away");
    assert_eq!(game.sewer_jetter_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::SEWER_JETTER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.sewer_jetters[0],
        Point {
            x: 20,
            y: 20
        },
        "paused sewer jetters do not drive"
    );
    assert!(game.sewer_jetter_hose_coils.is_empty(), "paused sewer jetters do not drive hose coils");
    assert_eq!(game.sewer_jetter_paused, Game::SEWER_JETTER_NOZZLE_STOP_TICKS - 1);
}

#[test]
fn test_sewer_jetter_hose_coils_expire_while_paused() {
    let mut game = sewer_jetter_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_sewer_jetters(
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
    game.sewer_jetter_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.sewer_jetter_hose_coils.is_empty(), "hose coils expire even while paused");
    assert_eq!(game.sewer_jetter_hose_coil_expiries, 1);
    assert_eq!(game.sewer_jetter_paused, 4);
}

#[test]
fn test_sewer_jetter_bot_never_enters_a_sewer_jetter_or_hose_coil() {
    let mut game = sewer_jetter_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.sewer_jetters.contains(&head),
                "the autopilot must never stand on a sewer jetter (head: {head:?})"
            );
            assert!(
                !game.sewer_jetter_hose_coils.contains(&head),
                "the autopilot must never stand on a hose coil (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects sewer jetter and hose coil cells outright.
    let sewer_jetter = Point {
        x: 5,
        y: 5,
    };
    let hose_coil_cell = Point {
        x: 6,
        y: 5,
    };
    place_sewer_jetters(
        &mut game,
        &[(sewer_jetter, Direction::Right)],
        &[(hose_coil_cell, Game::SEWER_JETTER_HOSE_COIL_TTL)],
    );
    assert!(
        !game.is_safe_final_p(sewer_jetter, 0, 0),
        "is_safe_final_p must reject a sewer jetter cell"
    );
    assert!(
        !game.is_safe_final_p(hose_coil_cell, 0, 0),
        "is_safe_final_p must reject a hose coil cell"
    );
}

#[test]
fn test_sewer_jetter_persists_through_history_rewind() {
    let mut game = sewer_jetter_game(30, 30);
    place_sewer_jetters(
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
    game.sewer_jetter_drives = 7;
    game.sewer_jetter_turns = 3;
    game.sewer_jetter_spawns = 5;
    game.sewer_jetter_drops = 2;
    game.sewer_jetter_hose_coil_expiries = 1;
    game.sewer_jetter_nozzle_stops = 4;
    game.sewer_jetter_paused = 9;
    game.sewer_jetter_jetting_runs = 6;
    game.sewer_jetter_clears = 8;
    game.save_history_state();
    place_sewer_jetters(&mut game, &[], &[]);
    game.sewer_jetter_drives = 0;
    game.sewer_jetter_turns = 0;
    game.sewer_jetter_spawns = 0;
    game.sewer_jetter_drops = 0;
    game.sewer_jetter_hose_coil_expiries = 0;
    game.sewer_jetter_nozzle_stops = 0;
    game.sewer_jetter_paused = 0;
    game.sewer_jetter_jetting_runs = 0;
    game.sewer_jetter_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.sewer_jetters,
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
    assert_eq!(game.sewer_jetter_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.sewer_jetter_hose_coils,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.sewer_jetter_hose_coil_ttls, vec![42]);
    assert_eq!(game.sewer_jetter_drives, 7);
    assert_eq!(game.sewer_jetter_turns, 3);
    assert_eq!(game.sewer_jetter_spawns, 5);
    assert_eq!(game.sewer_jetter_drops, 2);
    assert_eq!(game.sewer_jetter_hose_coil_expiries, 1);
    assert_eq!(game.sewer_jetter_nozzle_stops, 4);
    assert_eq!(game.sewer_jetter_paused, 9);
    assert_eq!(game.sewer_jetter_jetting_runs, 6);
    assert_eq!(game.sewer_jetter_clears, 8);
}
