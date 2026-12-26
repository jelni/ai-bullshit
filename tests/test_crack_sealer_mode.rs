use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn crack_sealer_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::CrackSealer;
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

fn place_crack_sealers(
    game: &mut Game,
    crack_sealers: &[(Point, Direction)],
    sealant_strips: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.crack_sealers = crack_sealers.iter().map(|(p, _)| *p).collect();
    game.crack_sealer_dirs = crack_sealers.iter().map(|(_, d)| *d).collect();
    game.crack_sealer_sealant_strips = sealant_strips.iter().map(|(p, _)| *p).collect();
    game.crack_sealer_sealant_strip_ttls = sealant_strips.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in crack_sealers {
        game.obstacles.insert(*p);
    }
    for (p, _) in sealant_strips {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_crack_sealer_reset_seeds_crack_sealers_fairly() {
    let game = crack_sealer_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.crack_sealers.len(), 2, "reset must seed two crack sealers");
    assert_eq!(game.crack_sealer_dirs.len(), 2);
    assert!(game.crack_sealer_sealant_strips.is_empty(), "the site starts sealant-strip-free");
    assert_eq!(game.crack_sealer_spawns, 2);
    assert_eq!(game.crack_sealer_drives, 0);
    assert_eq!(game.crack_sealer_turns, 0);
    assert_eq!(game.crack_sealer_drops, 0);
    assert_eq!(game.crack_sealer_sealant_strip_expiries, 0);
    assert_eq!(game.crack_sealer_kettle_stops, 0);
    assert_eq!(game.crack_sealer_paused, 0);
    assert_eq!(game.crack_sealer_sealing_runs, 0);
    assert_eq!(game.crack_sealer_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for crack_sealer in &game.crack_sealers {
        assert!(
            game.obstacles.contains(crack_sealer),
            "a crack sealer must be mirrored into obstacles: {crack_sealer:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(crack_sealer),
            "a crack sealer must never sit on the snake: {crack_sealer:?}"
        );
        assert_ne!(*crack_sealer, game.food, "a crack sealer must never sit on the food");
        assert!(
            crack_sealer
                .x
                .abs_diff(spawn.x)
                .saturating_add(crack_sealer.y.abs_diff(spawn.y))
                >= 6,
            "a seeded crack sealer must keep its distance from the spawn: {crack_sealer:?}"
        );
    }
}

#[test]
fn test_crack_sealer_drives_in_its_heading() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(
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

    game.tick_counter = Game::CRACK_SEALER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.crack_sealers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.crack_sealer_dirs[0], Direction::Right);
    assert_eq!(game.crack_sealer_drives, 1);
    assert_eq!(game.crack_sealer_turns, 0);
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
fn test_crack_sealer_blocked_turns_clockwise() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(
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

    game.tick_counter = Game::CRACK_SEALER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.crack_sealers[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked crack sealer turns clockwise and drives that way"
    );
    assert_eq!(game.crack_sealer_dirs[0], Direction::Down);
    assert_eq!(game.crack_sealer_drives, 1);
    assert_eq!(game.crack_sealer_turns, 1);
}

#[test]
fn test_crack_sealer_boxed_in_turns_clockwise_in_place() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(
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

    game.tick_counter = Game::CRACK_SEALER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.crack_sealers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.crack_sealer_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.crack_sealer_drives, 0);
    assert_eq!(game.crack_sealer_turns, 1);
}

#[test]
fn test_crack_sealer_never_drives_onto_the_next_head_cell() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_crack_sealers(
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

    game.tick_counter = Game::CRACK_SEALER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.crack_sealers[0],
        Point {
            x: 22,
            y: 19
        },
        "a crack sealer must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.crack_sealer_dirs[0], Direction::Up);
    assert_eq!(game.crack_sealer_turns, 1);
}

#[test]
fn test_crack_sealer_drops_a_sealant_strip_behind_itself() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(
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

    game.tick_counter = Game::CRACK_SEALER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.crack_sealers[0],
        Point {
            x: 10,
            y: 10
        },
        "the crack sealer does not drive on the drop tick"
    );
    assert_eq!(
        game.crack_sealer_sealant_strips,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a sealant strip behind itself"
    );
    assert_eq!(game.crack_sealer_sealant_strip_ttls, vec![Game::CRACK_SEALER_SEALANT_STRIP_TTL]);
    assert_eq!(game.crack_sealer_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a sealant strip must be mirrored into obstacles"
    );
}

#[test]
fn test_crack_sealer_sealant_strips_expire_and_leave_obstacles() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(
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
        game.crack_sealer_sealant_strips,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent sealant strip expires away, the fresh one stays"
    );
    assert_eq!(game.crack_sealer_sealant_strip_ttls, vec![4], "sealant strips expire every tick");
    assert_eq!(game.crack_sealer_sealant_strip_expiries, 1);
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
fn test_crack_sealer_sealant_strips_stay_capped() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 sealant strip cap is clamp(900/80, 8, 16) = 11.
    let sealant_strips: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::CRACK_SEALER_SEALANT_STRIP_TTL,
            )
        })
        .collect();
    place_crack_sealers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &sealant_strips,
    );

    game.tick_counter = Game::CRACK_SEALER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.crack_sealer_sealant_strips.len(), 11, "sealant strips must stay capped");
    assert_eq!(game.crack_sealer_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_crack_sealer_entering_a_crack_sealer_kills() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_crack_sealers(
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
        "entering a crack sealer must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_crack_sealer_entering_a_sealant_strip_kills() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_crack_sealers(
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
            Game::CRACK_SEALER_SEALANT_STRIP_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a sealant strip must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_crack_sealer_arrivals_come_up_to_the_cap() {
    let mut game = crack_sealer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(&mut game, &[], &[]);
    game.crack_sealer_spawns = 0;

    game.tick_counter = Game::CRACK_SEALER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.crack_sealers.len(), 1, "a fresh crack sealer must roll in");
    assert_eq!(game.crack_sealer_spawns, 1);
    assert!(game.obstacles.contains(&game.crack_sealers[0]));

    // At the cap (40x40 -> 6) no further crack sealer arrives.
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
    place_crack_sealers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::CRACK_SEALER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.crack_sealers.len(), 6, "crack sealers must stay capped");
    assert_eq!(game.crack_sealer_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_crack_sealer_tick_200_of_cycle_is_sealing_run() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_crack_sealers(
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
    game.crack_sealer_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.crack_sealers.is_empty(), "every crack sealer must head in");
    assert!(game.crack_sealer_dirs.is_empty(), "headings go with them");
    assert!(game.crack_sealer_sealant_strips.is_empty(), "the site is cleared");
    assert_eq!(game.crack_sealer_sealant_strip_ttls.len(), 0);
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
    assert_eq!(game.crack_sealer_sealing_runs, 2);
    assert_eq!(game.crack_sealer_paused, 0);
}

#[test]
fn test_crack_sealer_eating_food_triggers_the_post_stop_and_clears_sealant_strips() {
    let mut game = crack_sealer_game(30, 30);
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
    place_crack_sealers(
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
    assert_eq!(game.crack_sealer_kettle_stops, 1, "eating food must trigger the kettle stop");
    assert_eq!(game.crack_sealer_paused, Game::CRACK_SEALER_KETTLE_STOP_TICKS);
    assert!(game.crack_sealer_sealant_strips.is_empty(), "the kettle stop clears the sealant strips away");
    assert_eq!(game.crack_sealer_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::CRACK_SEALER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.crack_sealers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused crack sealers do not drive"
    );
    assert!(game.crack_sealer_sealant_strips.is_empty(), "paused crack sealers do not drive sealant strips");
    assert_eq!(game.crack_sealer_paused, Game::CRACK_SEALER_KETTLE_STOP_TICKS - 1);
}

#[test]
fn test_crack_sealer_sealant_strips_expire_while_paused() {
    let mut game = crack_sealer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_crack_sealers(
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
    game.crack_sealer_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.crack_sealer_sealant_strips.is_empty(), "sealant strips expire even while paused");
    assert_eq!(game.crack_sealer_sealant_strip_expiries, 1);
    assert_eq!(game.crack_sealer_paused, 4);
}

#[test]
fn test_crack_sealer_bot_never_enters_a_crack_sealer_or_sealant_strip() {
    let mut game = crack_sealer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.crack_sealers.contains(&head),
                "the autopilot must never stand on a crack sealer (head: {head:?})"
            );
            assert!(
                !game.crack_sealer_sealant_strips.contains(&head),
                "the autopilot must never stand on a sealant strip (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects crack sealer and sealant strip cells outright.
    let crack_sealer = Point {
        x: 5,
        y: 5,
    };
    let sealant_strip_cell = Point {
        x: 6,
        y: 5,
    };
    place_crack_sealers(
        &mut game,
        &[(crack_sealer, Direction::Right)],
        &[(sealant_strip_cell, Game::CRACK_SEALER_SEALANT_STRIP_TTL)],
    );
    assert!(
        !game.is_safe_final_p(crack_sealer, 0, 0),
        "is_safe_final_p must reject a crack sealer cell"
    );
    assert!(
        !game.is_safe_final_p(sealant_strip_cell, 0, 0),
        "is_safe_final_p must reject a sealant strip cell"
    );
}

#[test]
fn test_crack_sealer_persists_through_history_rewind() {
    let mut game = crack_sealer_game(30, 30);
    place_crack_sealers(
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
    game.crack_sealer_drives = 7;
    game.crack_sealer_turns = 3;
    game.crack_sealer_spawns = 5;
    game.crack_sealer_drops = 2;
    game.crack_sealer_sealant_strip_expiries = 1;
    game.crack_sealer_kettle_stops = 4;
    game.crack_sealer_paused = 9;
    game.crack_sealer_sealing_runs = 6;
    game.crack_sealer_clears = 8;
    game.save_history_state();
    place_crack_sealers(&mut game, &[], &[]);
    game.crack_sealer_drives = 0;
    game.crack_sealer_turns = 0;
    game.crack_sealer_spawns = 0;
    game.crack_sealer_drops = 0;
    game.crack_sealer_sealant_strip_expiries = 0;
    game.crack_sealer_kettle_stops = 0;
    game.crack_sealer_paused = 0;
    game.crack_sealer_sealing_runs = 0;
    game.crack_sealer_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.crack_sealers,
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
    assert_eq!(game.crack_sealer_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.crack_sealer_sealant_strips,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.crack_sealer_sealant_strip_ttls, vec![42]);
    assert_eq!(game.crack_sealer_drives, 7);
    assert_eq!(game.crack_sealer_turns, 3);
    assert_eq!(game.crack_sealer_spawns, 5);
    assert_eq!(game.crack_sealer_drops, 2);
    assert_eq!(game.crack_sealer_sealant_strip_expiries, 1);
    assert_eq!(game.crack_sealer_kettle_stops, 4);
    assert_eq!(game.crack_sealer_paused, 9);
    assert_eq!(game.crack_sealer_sealing_runs, 6);
    assert_eq!(game.crack_sealer_clears, 8);
}
