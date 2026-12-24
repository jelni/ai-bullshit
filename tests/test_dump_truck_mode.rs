use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn dump_truck_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::DumpTruck;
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

fn place_dump_trucks(
    game: &mut Game,
    dump_trucks: &[(Point, Direction)],
    gravel_piles: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.dump_trucks = dump_trucks.iter().map(|(p, _)| *p).collect();
    game.dump_truck_dirs = dump_trucks.iter().map(|(_, d)| *d).collect();
    game.dump_truck_gravel_piles = gravel_piles.iter().map(|(p, _)| *p).collect();
    game.dump_truck_gravel_pile_ttls = gravel_piles.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in dump_trucks {
        game.obstacles.insert(*p);
    }
    for (p, _) in gravel_piles {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_dump_truck_reset_seeds_dump_trucks_fairly() {
    let game = dump_truck_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.dump_trucks.len(), 2, "reset must seed two dump_trucks");
    assert_eq!(game.dump_truck_dirs.len(), 2);
    assert!(game.dump_truck_gravel_piles.is_empty(), "the road starts gravel-pile-free");
    assert_eq!(game.dump_truck_spawns, 2);
    assert_eq!(game.dump_truck_drives, 0);
    assert_eq!(game.dump_truck_turns, 0);
    assert_eq!(game.dump_truck_drops, 0);
    assert_eq!(game.dump_truck_gravel_pile_expiries, 0);
    assert_eq!(game.dump_truck_tailgate_stops, 0);
    assert_eq!(game.dump_truck_paused, 0);
    assert_eq!(game.dump_truck_pit_runs, 0);
    assert_eq!(game.dump_truck_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for dump_truck in &game.dump_trucks {
        assert!(
            game.obstacles.contains(dump_truck),
            "a dump truck must be mirrored into obstacles: {dump_truck:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(dump_truck),
            "a dump truck must never sit on the snake: {dump_truck:?}"
        );
        assert_ne!(*dump_truck, game.food, "a dump truck must never sit on the food");
        assert!(
            dump_truck
                .x
                .abs_diff(spawn.x)
                .saturating_add(dump_truck.y.abs_diff(spawn.y))
                >= 6,
            "a seeded dump truck must keep its distance from the spawn: {dump_truck:?}"
        );
    }
}

#[test]
fn test_dump_truck_drives_in_its_heading() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(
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

    game.tick_counter = Game::DUMP_TRUCK_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.dump_trucks[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.dump_truck_dirs[0], Direction::Right);
    assert_eq!(game.dump_truck_drives, 1);
    assert_eq!(game.dump_truck_turns, 0);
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
fn test_dump_truck_blocked_turns_clockwise() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(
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

    game.tick_counter = Game::DUMP_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.dump_trucks[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked dump truck turns clockwise and drives that way"
    );
    assert_eq!(game.dump_truck_dirs[0], Direction::Down);
    assert_eq!(game.dump_truck_drives, 1);
    assert_eq!(game.dump_truck_turns, 1);
}

#[test]
fn test_dump_truck_boxed_in_turns_clockwise_in_place() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(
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

    game.tick_counter = Game::DUMP_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.dump_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.dump_truck_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.dump_truck_drives, 0);
    assert_eq!(game.dump_truck_turns, 1);
}

#[test]
fn test_dump_truck_never_drives_onto_the_next_head_cell() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_dump_trucks(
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

    game.tick_counter = Game::DUMP_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.dump_trucks[0],
        Point {
            x: 22,
            y: 19
        },
        "a dump truck must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.dump_truck_dirs[0], Direction::Up);
    assert_eq!(game.dump_truck_turns, 1);
}

#[test]
fn test_dump_truck_drops_a_gravel_pile_behind_itself() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(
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

    game.tick_counter = Game::DUMP_TRUCK_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.dump_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "the dump truck does not drive on the drop tick"
    );
    assert_eq!(
        game.dump_truck_gravel_piles,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a gravel pile behind itself"
    );
    assert_eq!(game.dump_truck_gravel_pile_ttls, vec![Game::DUMP_TRUCK_GRAVEL_PILE_TTL]);
    assert_eq!(game.dump_truck_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a gravel pile must be mirrored into obstacles"
    );
}

#[test]
fn test_dump_truck_gravel_piles_expire_and_leave_obstacles() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(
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
        game.dump_truck_gravel_piles,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent gravel pile expires away, the fresh one stays"
    );
    assert_eq!(game.dump_truck_gravel_pile_ttls, vec![4], "gravel piles expire every tick");
    assert_eq!(game.dump_truck_gravel_pile_expiries, 1);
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
fn test_dump_truck_gravel_piles_stay_capped() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 gravel pile cap is clamp(900/80, 8, 16) = 11.
    let gravel_piles: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::DUMP_TRUCK_GRAVEL_PILE_TTL,
            )
        })
        .collect();
    place_dump_trucks(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &gravel_piles,
    );

    game.tick_counter = Game::DUMP_TRUCK_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.dump_truck_gravel_piles.len(), 11, "gravel piles must stay capped");
    assert_eq!(game.dump_truck_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_dump_truck_entering_a_dump_truck_kills() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_dump_trucks(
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
        "entering a dump truck must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_dump_truck_entering_a_gravel_pile_kills() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_dump_trucks(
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
            Game::DUMP_TRUCK_GRAVEL_PILE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a gravel pile must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_dump_truck_arrivals_come_up_to_the_cap() {
    let mut game = dump_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(&mut game, &[], &[]);
    game.dump_truck_spawns = 0;

    game.tick_counter = Game::DUMP_TRUCK_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.dump_trucks.len(), 1, "a fresh dump truck must roll in");
    assert_eq!(game.dump_truck_spawns, 1);
    assert!(game.obstacles.contains(&game.dump_trucks[0]));

    // At the cap (40x40 -> 6) no further dump truck arrives.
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
    place_dump_trucks(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::DUMP_TRUCK_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.dump_trucks.len(), 6, "dump_trucks must stay capped");
    assert_eq!(game.dump_truck_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_dump_truck_tick_200_of_cycle_is_pit_run() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_dump_trucks(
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
    game.dump_truck_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.dump_trucks.is_empty(), "every dump truck must head in");
    assert!(game.dump_truck_dirs.is_empty(), "headings go with them");
    assert!(game.dump_truck_gravel_piles.is_empty(), "the site is cleared");
    assert_eq!(game.dump_truck_gravel_pile_ttls.len(), 0);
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
    assert_eq!(game.dump_truck_pit_runs, 2);
    assert_eq!(game.dump_truck_paused, 0);
}

#[test]
fn test_dump_truck_eating_food_triggers_the_tailgate_stop_and_clears_gravel_piles() {
    let mut game = dump_truck_game(30, 30);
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
    place_dump_trucks(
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
    assert_eq!(game.dump_truck_tailgate_stops, 1, "eating food must trigger the tailgate stop");
    assert_eq!(game.dump_truck_paused, Game::DUMP_TRUCK_TAILGATE_STOP_TICKS);
    assert!(game.dump_truck_gravel_piles.is_empty(), "the tailgate stop clears the gravel piles away");
    assert_eq!(game.dump_truck_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::DUMP_TRUCK_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.dump_trucks[0],
        Point {
            x: 20,
            y: 20
        },
        "paused dump trucks do not drive"
    );
    assert!(game.dump_truck_gravel_piles.is_empty(), "paused dump trucks do not drop gravel piles");
    assert_eq!(game.dump_truck_paused, Game::DUMP_TRUCK_TAILGATE_STOP_TICKS - 1);
}

#[test]
fn test_dump_truck_gravel_piles_expire_while_paused() {
    let mut game = dump_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_dump_trucks(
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
    game.dump_truck_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.dump_truck_gravel_piles.is_empty(), "gravel piles expire even while paused");
    assert_eq!(game.dump_truck_gravel_pile_expiries, 1);
    assert_eq!(game.dump_truck_paused, 4);
}

#[test]
fn test_dump_truck_bot_never_enters_a_dump_truck_or_gravel_pile() {
    let mut game = dump_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.dump_trucks.contains(&head),
                "the autopilot must never stand on a dump truck (head: {head:?})"
            );
            assert!(
                !game.dump_truck_gravel_piles.contains(&head),
                "the autopilot must never stand on a gravel pile (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects dump truck and gravel-pile cells outright.
    let dump_truck = Point {
        x: 5,
        y: 5,
    };
    let gravel_pile_cell = Point {
        x: 6,
        y: 5,
    };
    place_dump_trucks(
        &mut game,
        &[(dump_truck, Direction::Right)],
        &[(gravel_pile_cell, Game::DUMP_TRUCK_GRAVEL_PILE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(dump_truck, 0, 0),
        "is_safe_final_p must reject a dump truck cell"
    );
    assert!(
        !game.is_safe_final_p(gravel_pile_cell, 0, 0),
        "is_safe_final_p must reject a gravel-pile cell"
    );
}

#[test]
fn test_dump_truck_persists_through_history_rewind() {
    let mut game = dump_truck_game(30, 30);
    place_dump_trucks(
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
    game.dump_truck_drives = 7;
    game.dump_truck_turns = 3;
    game.dump_truck_spawns = 5;
    game.dump_truck_drops = 2;
    game.dump_truck_gravel_pile_expiries = 1;
    game.dump_truck_tailgate_stops = 4;
    game.dump_truck_paused = 9;
    game.dump_truck_pit_runs = 6;
    game.dump_truck_clears = 8;
    game.save_history_state();
    place_dump_trucks(&mut game, &[], &[]);
    game.dump_truck_drives = 0;
    game.dump_truck_turns = 0;
    game.dump_truck_spawns = 0;
    game.dump_truck_drops = 0;
    game.dump_truck_gravel_pile_expiries = 0;
    game.dump_truck_tailgate_stops = 0;
    game.dump_truck_paused = 0;
    game.dump_truck_pit_runs = 0;
    game.dump_truck_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.dump_trucks,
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
    assert_eq!(game.dump_truck_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.dump_truck_gravel_piles,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.dump_truck_gravel_pile_ttls, vec![42]);
    assert_eq!(game.dump_truck_drives, 7);
    assert_eq!(game.dump_truck_turns, 3);
    assert_eq!(game.dump_truck_spawns, 5);
    assert_eq!(game.dump_truck_drops, 2);
    assert_eq!(game.dump_truck_gravel_pile_expiries, 1);
    assert_eq!(game.dump_truck_tailgate_stops, 4);
    assert_eq!(game.dump_truck_paused, 9);
    assert_eq!(game.dump_truck_pit_runs, 6);
    assert_eq!(game.dump_truck_clears, 8);
}
