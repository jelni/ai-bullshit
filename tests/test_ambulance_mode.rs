use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn ambulance_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Ambulance;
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

fn place_ambulances(
    game: &mut Game,
    ambulances: &[(Point, Direction)],
    bandages: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.ambulances = ambulances.iter().map(|(p, _)| *p).collect();
    game.ambulance_dirs = ambulances.iter().map(|(_, d)| *d).collect();
    game.ambulance_bandages = bandages.iter().map(|(p, _)| *p).collect();
    game.ambulance_bandage_ttls = bandages.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in ambulances {
        game.obstacles.insert(*p);
    }
    for (p, _) in bandages {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_ambulance_reset_seeds_ambulances_fairly() {
    let game = ambulance_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.ambulances.len(), 2, "reset must seed two ambulances");
    assert_eq!(game.ambulance_dirs.len(), 2);
    assert!(game.ambulance_bandages.is_empty(), "the route starts bandage-free");
    assert_eq!(game.ambulance_spawns, 2);
    assert_eq!(game.ambulance_drives, 0);
    assert_eq!(game.ambulance_turns, 0);
    assert_eq!(game.ambulance_drops, 0);
    assert_eq!(game.ambulance_bandage_expiries, 0);
    assert_eq!(game.ambulance_triages, 0);
    assert_eq!(game.ambulance_paused, 0);
    assert_eq!(game.ambulance_hospital_calls, 0);
    assert_eq!(game.ambulance_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for ambulance in &game.ambulances {
        assert!(
            game.obstacles.contains(ambulance),
            "an ambulance must be mirrored into obstacles: {ambulance:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(ambulance),
            "an ambulance must never sit on the snake: {ambulance:?}"
        );
        assert_ne!(*ambulance, game.food, "an ambulance must never sit on the food");
        assert!(
            ambulance
                .x
                .abs_diff(spawn.x)
                .saturating_add(ambulance.y.abs_diff(spawn.y))
                >= 6,
            "a seeded ambulance must keep its distance from the spawn: {ambulance:?}"
        );
    }
}

#[test]
fn test_ambulance_drives_in_its_heading() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ambulances(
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

    game.tick_counter = Game::AMBULANCE_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.ambulances[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.ambulance_dirs[0], Direction::Right);
    assert_eq!(game.ambulance_drives, 1);
    assert_eq!(game.ambulance_turns, 0);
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
fn test_ambulance_blocked_turns_clockwise() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ambulances(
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

    game.tick_counter = Game::AMBULANCE_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.ambulances[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked ambulance turns clockwise and drives that way"
    );
    assert_eq!(game.ambulance_dirs[0], Direction::Down);
    assert_eq!(game.ambulance_drives, 1);
    assert_eq!(game.ambulance_turns, 1);
}

#[test]
fn test_ambulance_boxed_in_turns_clockwise_in_place() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ambulances(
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

    game.tick_counter = Game::AMBULANCE_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.ambulances[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.ambulance_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.ambulance_drives, 0);
    assert_eq!(game.ambulance_turns, 1);
}

#[test]
fn test_ambulance_never_drives_onto_the_next_head_cell() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_ambulances(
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

    game.tick_counter = Game::AMBULANCE_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.ambulances[0],
        Point {
            x: 22,
            y: 19
        },
        "an ambulance must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.ambulance_dirs[0], Direction::Up);
    assert_eq!(game.ambulance_turns, 1);
}

#[test]
fn test_ambulance_drops_a_bandage_behind_itself() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ambulances(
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

    game.tick_counter = Game::AMBULANCE_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.ambulances[0],
        Point {
            x: 10,
            y: 10
        },
        "the ambulance does not drive on the drop tick"
    );
    assert_eq!(
        game.ambulance_bandages,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a bandage behind itself"
    );
    assert_eq!(game.ambulance_bandage_ttls, vec![Game::AMBULANCE_BANDAGE_TTL]);
    assert_eq!(game.ambulance_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a bandage must be mirrored into obstacles"
    );
}

#[test]
fn test_ambulance_bandages_expire_and_leave_obstacles() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ambulances(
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
        game.ambulance_bandages,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent bandages expiries away, the fresh one stays"
    );
    assert_eq!(game.ambulance_bandage_ttls, vec![4], "bandages expire every tick");
    assert_eq!(game.ambulance_bandage_expiries, 1);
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
fn test_ambulance_bandages_stay_capped() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 bandages cap is clamp(900/80, 8, 16) = 11.
    let bandages: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::AMBULANCE_BANDAGE_TTL,
            )
        })
        .collect();
    place_ambulances(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &bandages,
    );

    game.tick_counter = Game::AMBULANCE_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.ambulance_bandages.len(), 11, "bandages must stay capped");
    assert_eq!(game.ambulance_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_ambulance_entering_a_ambulance_kills() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_ambulances(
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
        "entering an ambulance must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_ambulance_entering_a_bandage_kills() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_ambulances(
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
            Game::AMBULANCE_BANDAGE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a bandage must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_ambulance_arrivals_come_up_to_the_cap() {
    let mut game = ambulance_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_ambulances(&mut game, &[], &[]);
    game.ambulance_spawns = 0;

    game.tick_counter = Game::AMBULANCE_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.ambulances.len(), 1, "a fresh ambulance must roll in");
    assert_eq!(game.ambulance_spawns, 1);
    assert!(game.obstacles.contains(&game.ambulances[0]));

    // At the cap (40x40 -> 6) no further ambulance arrives.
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
    place_ambulances(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::AMBULANCE_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.ambulances.len(), 6, "ambulances must stay capped");
    assert_eq!(game.ambulance_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_ambulance_tick_200_of_cycle_is_hospital_call() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_ambulances(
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
    game.ambulance_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.ambulances.is_empty(), "every ambulance must knock off");
    assert!(game.ambulance_dirs.is_empty(), "headings go with them");
    assert!(game.ambulance_bandages.is_empty(), "the yard is hosed down");
    assert_eq!(game.ambulance_bandage_ttls.len(), 0);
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
    assert_eq!(game.ambulance_hospital_calls, 2);
    assert_eq!(game.ambulance_paused, 0);
}

#[test]
fn test_ambulance_eating_food_triggers_the_triage_stop_and_clears_bandages() {
    let mut game = ambulance_game(30, 30);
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
    place_ambulances(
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
    assert_eq!(game.ambulance_triages, 1, "eating food must trigger the triage stop");
    assert_eq!(game.ambulance_paused, Game::AMBULANCE_TRIAGE_TICKS);
    assert!(game.ambulance_bandages.is_empty(), "the triage stop drains the bandages away");
    assert_eq!(game.ambulance_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::AMBULANCE_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.ambulances[0],
        Point {
            x: 20,
            y: 20
        },
        "paused ambulances do not drive"
    );
    assert!(game.ambulance_bandages.is_empty(), "paused ambulances do not pile");
    assert_eq!(game.ambulance_paused, Game::AMBULANCE_TRIAGE_TICKS - 1);
}

#[test]
fn test_ambulance_bandages_expire_while_paused() {
    let mut game = ambulance_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ambulances(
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
    game.ambulance_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.ambulance_bandages.is_empty(), "bandages expire even while paused");
    assert_eq!(game.ambulance_bandage_expiries, 1);
    assert_eq!(game.ambulance_paused, 4);
}

#[test]
fn test_ambulance_bot_never_enters_an_ambulance_or_bandage() {
    let mut game = ambulance_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.ambulances.contains(&head),
                "the autopilot must never stand on an ambulance (head: {head:?})"
            );
            assert!(
                !game.ambulance_bandages.contains(&head),
                "the autopilot must never stand on a bandages (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects ambulance and bandages-pile cells outright.
    let ambulance = Point {
        x: 5,
        y: 5,
    };
    let bandage_cell = Point {
        x: 6,
        y: 5,
    };
    place_ambulances(
        &mut game,
        &[(ambulance, Direction::Right)],
        &[(bandage_cell, Game::AMBULANCE_BANDAGE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(ambulance, 0, 0),
        "is_safe_final_p must reject an ambulance cell"
    );
    assert!(
        !game.is_safe_final_p(bandage_cell, 0, 0),
        "is_safe_final_p must reject a bandages-bandages cell"
    );
}

#[test]
fn test_ambulance_persists_through_history_rewind() {
    let mut game = ambulance_game(30, 30);
    place_ambulances(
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
    game.ambulance_drives = 7;
    game.ambulance_turns = 3;
    game.ambulance_spawns = 5;
    game.ambulance_drops = 2;
    game.ambulance_bandage_expiries = 1;
    game.ambulance_triages = 4;
    game.ambulance_paused = 9;
    game.ambulance_hospital_calls = 6;
    game.ambulance_clears = 8;
    game.save_history_state();
    place_ambulances(&mut game, &[], &[]);
    game.ambulance_drives = 0;
    game.ambulance_turns = 0;
    game.ambulance_spawns = 0;
    game.ambulance_drops = 0;
    game.ambulance_bandage_expiries = 0;
    game.ambulance_triages = 0;
    game.ambulance_paused = 0;
    game.ambulance_hospital_calls = 0;
    game.ambulance_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.ambulances,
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
    assert_eq!(game.ambulance_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.ambulance_bandages,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.ambulance_bandage_ttls, vec![42]);
    assert_eq!(game.ambulance_drives, 7);
    assert_eq!(game.ambulance_turns, 3);
    assert_eq!(game.ambulance_spawns, 5);
    assert_eq!(game.ambulance_drops, 2);
    assert_eq!(game.ambulance_bandage_expiries, 1);
    assert_eq!(game.ambulance_triages, 4);
    assert_eq!(game.ambulance_paused, 9);
    assert_eq!(game.ambulance_hospital_calls, 6);
    assert_eq!(game.ambulance_clears, 8);
}
