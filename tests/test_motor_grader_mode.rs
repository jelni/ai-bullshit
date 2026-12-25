use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn motor_grader_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::MotorGrader;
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

fn place_motor_graders(
    game: &mut Game,
    motor_graders: &[(Point, Direction)],
    windrows: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.motor_graders = motor_graders.iter().map(|(p, _)| *p).collect();
    game.motor_grader_dirs = motor_graders.iter().map(|(_, d)| *d).collect();
    game.motor_grader_windrows = windrows.iter().map(|(p, _)| *p).collect();
    game.motor_grader_windrow_ttls = windrows.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in motor_graders {
        game.obstacles.insert(*p);
    }
    for (p, _) in windrows {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_motor_grader_reset_seeds_motor_graders_fairly() {
    let game = motor_grader_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.motor_graders.len(), 2, "reset must seed two motor_graders");
    assert_eq!(game.motor_grader_dirs.len(), 2);
    assert!(game.motor_grader_windrows.is_empty(), "the site starts spoil-heap-free");
    assert_eq!(game.motor_grader_spawns, 2);
    assert_eq!(game.motor_grader_drives, 0);
    assert_eq!(game.motor_grader_turns, 0);
    assert_eq!(game.motor_grader_drops, 0);
    assert_eq!(game.motor_grader_windrow_expiries, 0);
    assert_eq!(game.motor_grader_moldboard_stops, 0);
    assert_eq!(game.motor_grader_paused, 0);
    assert_eq!(game.motor_grader_grading_runs, 0);
    assert_eq!(game.motor_grader_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for motor_grader in &game.motor_graders {
        assert!(
            game.obstacles.contains(motor_grader),
            "a motor grader must be mirrored into obstacles: {motor_grader:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(motor_grader),
            "a motor grader must never sit on the snake: {motor_grader:?}"
        );
        assert_ne!(*motor_grader, game.food, "a motor grader must never sit on the food");
        assert!(
            motor_grader
                .x
                .abs_diff(spawn.x)
                .saturating_add(motor_grader.y.abs_diff(spawn.y))
                >= 6,
            "a seeded motor grader must keep its distance from the spawn: {motor_grader:?}"
        );
    }
}

#[test]
fn test_motor_grader_drives_in_its_heading() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_motor_graders(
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

    game.tick_counter = Game::MOTOR_GRADER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.motor_graders[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.motor_grader_dirs[0], Direction::Right);
    assert_eq!(game.motor_grader_drives, 1);
    assert_eq!(game.motor_grader_turns, 0);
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
fn test_motor_grader_blocked_turns_counter_clockwise() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_motor_graders(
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

    game.tick_counter = Game::MOTOR_GRADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.motor_graders[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked motor grader turns counter-clockwise and drives that way"
    );
    assert_eq!(game.motor_grader_dirs[0], Direction::Up);
    assert_eq!(game.motor_grader_drives, 1);
    assert_eq!(game.motor_grader_turns, 1);
}

#[test]
fn test_motor_grader_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_motor_graders(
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

    game.tick_counter = Game::MOTOR_GRADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.motor_graders[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.motor_grader_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.motor_grader_drives, 0);
    assert_eq!(game.motor_grader_turns, 1);
}

#[test]
fn test_motor_grader_never_drives_onto_the_next_head_cell() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_motor_graders(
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

    game.tick_counter = Game::MOTOR_GRADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.motor_graders[0],
        Point {
            x: 22,
            y: 21
        },
        "a motor grader must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.motor_grader_dirs[0], Direction::Down);
    assert_eq!(game.motor_grader_turns, 1);
}

#[test]
fn test_motor_grader_drops_a_windrow_behind_itself() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_motor_graders(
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

    game.tick_counter = Game::MOTOR_GRADER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.motor_graders[0],
        Point {
            x: 10,
            y: 10
        },
        "the motor grader does not drive on the drop tick"
    );
    assert_eq!(
        game.motor_grader_windrows,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a windrow behind itself"
    );
    assert_eq!(game.motor_grader_windrow_ttls, vec![Game::MOTOR_GRADER_WINDROW_TTL]);
    assert_eq!(game.motor_grader_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a windrow must be mirrored into obstacles"
    );
}

#[test]
fn test_motor_grader_windrows_expire_and_leave_obstacles() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_motor_graders(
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
        game.motor_grader_windrows,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent windrow expires away, the fresh one stays"
    );
    assert_eq!(game.motor_grader_windrow_ttls, vec![4], "windrows expire every tick");
    assert_eq!(game.motor_grader_windrow_expiries, 1);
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
fn test_motor_grader_windrows_stay_capped() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 windrow cap is clamp(900/80, 8, 16) = 11.
    let windrows: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::MOTOR_GRADER_WINDROW_TTL,
            )
        })
        .collect();
    place_motor_graders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &windrows,
    );

    game.tick_counter = Game::MOTOR_GRADER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.motor_grader_windrows.len(), 11, "windrows must stay capped");
    assert_eq!(game.motor_grader_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_motor_grader_entering_a_motor_grader_kills() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_motor_graders(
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
        "entering a motor grader must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_motor_grader_entering_a_windrow_kills() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_motor_graders(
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
            Game::MOTOR_GRADER_WINDROW_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a windrow must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_motor_grader_arrivals_come_up_to_the_cap() {
    let mut game = motor_grader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_motor_graders(&mut game, &[], &[]);
    game.motor_grader_spawns = 0;

    game.tick_counter = Game::MOTOR_GRADER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.motor_graders.len(), 1, "a fresh motor grader must roll in");
    assert_eq!(game.motor_grader_spawns, 1);
    assert!(game.obstacles.contains(&game.motor_graders[0]));

    // At the cap (40x40 -> 6) no further motor grader arrives.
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
    place_motor_graders(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::MOTOR_GRADER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.motor_graders.len(), 6, "motor_graders must stay capped");
    assert_eq!(game.motor_grader_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_motor_grader_tick_200_of_cycle_is_grading_run() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_motor_graders(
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
    game.motor_grader_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.motor_graders.is_empty(), "every motor grader must head in");
    assert!(game.motor_grader_dirs.is_empty(), "headings go with them");
    assert!(game.motor_grader_windrows.is_empty(), "the site is cleared");
    assert_eq!(game.motor_grader_windrow_ttls.len(), 0);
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
    assert_eq!(game.motor_grader_grading_runs, 2);
    assert_eq!(game.motor_grader_paused, 0);
}

#[test]
fn test_motor_grader_eating_food_triggers_the_moldboard_stop_and_clears_windrows() {
    let mut game = motor_grader_game(30, 30);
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
    place_motor_graders(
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
    assert_eq!(game.motor_grader_moldboard_stops, 1, "eating food must trigger the moldboard stop");
    assert_eq!(game.motor_grader_paused, Game::MOTOR_GRADER_MOLDBOARD_STOP_TICKS);
    assert!(game.motor_grader_windrows.is_empty(), "the moldboard stop clears the windrows away");
    assert_eq!(game.motor_grader_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::MOTOR_GRADER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.motor_graders[0],
        Point {
            x: 20,
            y: 20
        },
        "paused motor graders do not drive"
    );
    assert!(game.motor_grader_windrows.is_empty(), "paused motor graders do not drop windrows");
    assert_eq!(game.motor_grader_paused, Game::MOTOR_GRADER_MOLDBOARD_STOP_TICKS - 1);
}

#[test]
fn test_motor_grader_windrows_expire_while_paused() {
    let mut game = motor_grader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_motor_graders(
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
    game.motor_grader_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.motor_grader_windrows.is_empty(), "windrows expire even while paused");
    assert_eq!(game.motor_grader_windrow_expiries, 1);
    assert_eq!(game.motor_grader_paused, 4);
}

#[test]
fn test_motor_grader_bot_never_enters_a_motor_grader_or_windrow() {
    let mut game = motor_grader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.motor_graders.contains(&head),
                "the autopilot must never stand on a motor grader (head: {head:?})"
            );
            assert!(
                !game.motor_grader_windrows.contains(&head),
                "the autopilot must never stand on a windrow (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects motor grader and spoil-heap cells outright.
    let motor_grader = Point {
        x: 5,
        y: 5,
    };
    let windrow_cell = Point {
        x: 6,
        y: 5,
    };
    place_motor_graders(
        &mut game,
        &[(motor_grader, Direction::Right)],
        &[(windrow_cell, Game::MOTOR_GRADER_WINDROW_TTL)],
    );
    assert!(
        !game.is_safe_final_p(motor_grader, 0, 0),
        "is_safe_final_p must reject a motor grader cell"
    );
    assert!(
        !game.is_safe_final_p(windrow_cell, 0, 0),
        "is_safe_final_p must reject a spoil-heap cell"
    );
}

#[test]
fn test_motor_grader_persists_through_history_rewind() {
    let mut game = motor_grader_game(30, 30);
    place_motor_graders(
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
    game.motor_grader_drives = 7;
    game.motor_grader_turns = 3;
    game.motor_grader_spawns = 5;
    game.motor_grader_drops = 2;
    game.motor_grader_windrow_expiries = 1;
    game.motor_grader_moldboard_stops = 4;
    game.motor_grader_paused = 9;
    game.motor_grader_grading_runs = 6;
    game.motor_grader_clears = 8;
    game.save_history_state();
    place_motor_graders(&mut game, &[], &[]);
    game.motor_grader_drives = 0;
    game.motor_grader_turns = 0;
    game.motor_grader_spawns = 0;
    game.motor_grader_drops = 0;
    game.motor_grader_windrow_expiries = 0;
    game.motor_grader_moldboard_stops = 0;
    game.motor_grader_paused = 0;
    game.motor_grader_grading_runs = 0;
    game.motor_grader_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.motor_graders,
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
    assert_eq!(game.motor_grader_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.motor_grader_windrows,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.motor_grader_windrow_ttls, vec![42]);
    assert_eq!(game.motor_grader_drives, 7);
    assert_eq!(game.motor_grader_turns, 3);
    assert_eq!(game.motor_grader_spawns, 5);
    assert_eq!(game.motor_grader_drops, 2);
    assert_eq!(game.motor_grader_windrow_expiries, 1);
    assert_eq!(game.motor_grader_moldboard_stops, 4);
    assert_eq!(game.motor_grader_paused, 9);
    assert_eq!(game.motor_grader_grading_runs, 6);
    assert_eq!(game.motor_grader_clears, 8);
}
