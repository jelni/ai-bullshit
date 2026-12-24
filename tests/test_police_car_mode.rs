use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn police_car_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::PoliceCar;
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

fn place_police_cars(
    game: &mut Game,
    police_cars: &[(Point, Direction)],
    spike_strips: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.police_cars = police_cars.iter().map(|(p, _)| *p).collect();
    game.police_car_dirs = police_cars.iter().map(|(_, d)| *d).collect();
    game.police_car_spike_strips = spike_strips.iter().map(|(p, _)| *p).collect();
    game.police_car_spike_strip_ttls = spike_strips.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in police_cars {
        game.obstacles.insert(*p);
    }
    for (p, _) in spike_strips {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_police_car_reset_seeds_police_cars_fairly() {
    let game = police_car_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.police_cars.len(), 2, "reset must seed two police cars");
    assert_eq!(game.police_car_dirs.len(), 2);
    assert!(game.police_car_spike_strips.is_empty(), "the route starts spike-strip-free");
    assert_eq!(game.police_car_spawns, 2);
    assert_eq!(game.police_car_drives, 0);
    assert_eq!(game.police_car_turns, 0);
    assert_eq!(game.police_car_drops, 0);
    assert_eq!(game.police_car_spike_strip_expiries, 0);
    assert_eq!(game.police_car_checkpoints, 0);
    assert_eq!(game.police_car_paused, 0);
    assert_eq!(game.police_car_precinct_calls, 0);
    assert_eq!(game.police_car_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for police_car in &game.police_cars {
        assert!(
            game.obstacles.contains(police_car),
            "a police car must be mirrored into obstacles: {police_car:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(police_car),
            "a police car must never sit on the snake: {police_car:?}"
        );
        assert_ne!(*police_car, game.food, "a police car must never sit on the food");
        assert!(
            police_car
                .x
                .abs_diff(spawn.x)
                .saturating_add(police_car.y.abs_diff(spawn.y))
                >= 6,
            "a seeded police car must keep its distance from the spawn: {police_car:?}"
        );
    }
}

#[test]
fn test_police_car_drives_in_its_heading() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_police_cars(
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

    game.tick_counter = Game::POLICE_CAR_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.police_cars[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.police_car_dirs[0], Direction::Right);
    assert_eq!(game.police_car_drives, 1);
    assert_eq!(game.police_car_turns, 0);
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
fn test_police_car_blocked_turns_counter_clockwise() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_police_cars(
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

    game.tick_counter = Game::POLICE_CAR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.police_cars[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked police car turns counter-clockwise and drives that way"
    );
    assert_eq!(game.police_car_dirs[0], Direction::Up);
    assert_eq!(game.police_car_drives, 1);
    assert_eq!(game.police_car_turns, 1);
}

#[test]
fn test_police_car_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_police_cars(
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

    game.tick_counter = Game::POLICE_CAR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.police_cars[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.police_car_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.police_car_drives, 0);
    assert_eq!(game.police_car_turns, 1);
}

#[test]
fn test_police_car_never_drives_onto_the_next_head_cell() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_police_cars(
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

    game.tick_counter = Game::POLICE_CAR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.police_cars[0],
        Point {
            x: 22,
            y: 21
        },
        "a police car must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.police_car_dirs[0], Direction::Down);
    assert_eq!(game.police_car_turns, 1);
}

#[test]
fn test_police_car_drops_a_spike_strip_behind_itself() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_police_cars(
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

    game.tick_counter = Game::POLICE_CAR_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.police_cars[0],
        Point {
            x: 10,
            y: 10
        },
        "the police car does not drive on the drop tick"
    );
    assert_eq!(
        game.police_car_spike_strips,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a spike strip behind itself"
    );
    assert_eq!(game.police_car_spike_strip_ttls, vec![Game::POLICE_CAR_SPIKE_STRIP_TTL]);
    assert_eq!(game.police_car_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a spike strip must be mirrored into obstacles"
    );
}

#[test]
fn test_police_car_spike_strips_expire_and_leave_obstacles() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_police_cars(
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
        game.police_car_spike_strips,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent spike strips expiries away, the fresh one stays"
    );
    assert_eq!(game.police_car_spike_strip_ttls, vec![4], "spike strips expire every tick");
    assert_eq!(game.police_car_spike_strip_expiries, 1);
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
fn test_police_car_spike_strips_stay_capped() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 spike strips cap is clamp(900/80, 8, 16) = 11.
    let spike_strips: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::POLICE_CAR_SPIKE_STRIP_TTL,
            )
        })
        .collect();
    place_police_cars(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &spike_strips,
    );

    game.tick_counter = Game::POLICE_CAR_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.police_car_spike_strips.len(), 11, "spike strips must stay capped");
    assert_eq!(game.police_car_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_police_car_entering_a_police_car_kills() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_police_cars(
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
        "entering a police car must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_police_car_entering_a_spike_strip_kills() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_police_cars(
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
            Game::POLICE_CAR_SPIKE_STRIP_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a spike strip must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_police_car_arrivals_come_up_to_the_cap() {
    let mut game = police_car_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_police_cars(&mut game, &[], &[]);
    game.police_car_spawns = 0;

    game.tick_counter = Game::POLICE_CAR_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.police_cars.len(), 1, "a fresh police car must roll in");
    assert_eq!(game.police_car_spawns, 1);
    assert!(game.obstacles.contains(&game.police_cars[0]));

    // At the cap (40x40 -> 6) no further police car arrives.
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
    place_police_cars(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::POLICE_CAR_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.police_cars.len(), 6, "police cars must stay capped");
    assert_eq!(game.police_car_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_police_car_tick_200_of_cycle_is_precinct_call() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_police_cars(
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
    game.police_car_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.police_cars.is_empty(), "every police car must knock off");
    assert!(game.police_car_dirs.is_empty(), "headings go with them");
    assert!(game.police_car_spike_strips.is_empty(), "the yard is hosed down");
    assert_eq!(game.police_car_spike_strip_ttls.len(), 0);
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
    assert_eq!(game.police_car_precinct_calls, 2);
    assert_eq!(game.police_car_paused, 0);
}

#[test]
fn test_police_car_eating_food_triggers_the_checkpoint_and_clears_spike_strips() {
    let mut game = police_car_game(30, 30);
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
    place_police_cars(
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
    assert_eq!(game.police_car_checkpoints, 1, "eating food must trigger the checkpoint");
    assert_eq!(game.police_car_paused, Game::POLICE_CAR_CHECKPOINT_TICKS);
    assert!(game.police_car_spike_strips.is_empty(), "the checkpoint drains the spike strips away");
    assert_eq!(game.police_car_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::POLICE_CAR_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.police_cars[0],
        Point {
            x: 20,
            y: 20
        },
        "paused police cars do not drive"
    );
    assert!(game.police_car_spike_strips.is_empty(), "paused police cars do not pile");
    assert_eq!(game.police_car_paused, Game::POLICE_CAR_CHECKPOINT_TICKS - 1);
}

#[test]
fn test_police_car_spike_strips_expire_while_paused() {
    let mut game = police_car_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_police_cars(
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
    game.police_car_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.police_car_spike_strips.is_empty(), "spike strips expire even while paused");
    assert_eq!(game.police_car_spike_strip_expiries, 1);
    assert_eq!(game.police_car_paused, 4);
}

#[test]
fn test_police_car_bot_never_enters_a_police_car_or_spike_strip() {
    let mut game = police_car_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.police_cars.contains(&head),
                "the autopilot must never stand on a police car (head: {head:?})"
            );
            assert!(
                !game.police_car_spike_strips.contains(&head),
                "the autopilot must never stand on a spike strips (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects police car and spike strips-pile cells outright.
    let police_car = Point {
        x: 5,
        y: 5,
    };
    let spike_strip_cell = Point {
        x: 6,
        y: 5,
    };
    place_police_cars(
        &mut game,
        &[(police_car, Direction::Right)],
        &[(spike_strip_cell, Game::POLICE_CAR_SPIKE_STRIP_TTL)],
    );
    assert!(
        !game.is_safe_final_p(police_car, 0, 0),
        "is_safe_final_p must reject a police car cell"
    );
    assert!(
        !game.is_safe_final_p(spike_strip_cell, 0, 0),
        "is_safe_final_p must reject a spike strips-spike strips cell"
    );
}

#[test]
fn test_police_car_persists_through_history_rewind() {
    let mut game = police_car_game(30, 30);
    place_police_cars(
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
    game.police_car_drives = 7;
    game.police_car_turns = 3;
    game.police_car_spawns = 5;
    game.police_car_drops = 2;
    game.police_car_spike_strip_expiries = 1;
    game.police_car_checkpoints = 4;
    game.police_car_paused = 9;
    game.police_car_precinct_calls = 6;
    game.police_car_clears = 8;
    game.save_history_state();
    place_police_cars(&mut game, &[], &[]);
    game.police_car_drives = 0;
    game.police_car_turns = 0;
    game.police_car_spawns = 0;
    game.police_car_drops = 0;
    game.police_car_spike_strip_expiries = 0;
    game.police_car_checkpoints = 0;
    game.police_car_paused = 0;
    game.police_car_precinct_calls = 0;
    game.police_car_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.police_cars,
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
    assert_eq!(game.police_car_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.police_car_spike_strips,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.police_car_spike_strip_ttls, vec![42]);
    assert_eq!(game.police_car_drives, 7);
    assert_eq!(game.police_car_turns, 3);
    assert_eq!(game.police_car_spawns, 5);
    assert_eq!(game.police_car_drops, 2);
    assert_eq!(game.police_car_spike_strip_expiries, 1);
    assert_eq!(game.police_car_checkpoints, 4);
    assert_eq!(game.police_car_paused, 9);
    assert_eq!(game.police_car_precinct_calls, 6);
    assert_eq!(game.police_car_clears, 8);
}
