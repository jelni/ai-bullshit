use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn forklift_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Forklift;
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

fn place_forklifts(
    game: &mut Game,
    forklifts: &[(Point, Direction)],
    crates: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.forklifts = forklifts.iter().map(|(p, _)| *p).collect();
    game.forklift_dirs = forklifts.iter().map(|(_, d)| *d).collect();
    game.forklift_crates = crates.iter().map(|(p, _)| *p).collect();
    game.forklift_crate_ttls = crates.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in forklifts {
        game.obstacles.insert(*p);
    }
    for (p, _) in crates {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_forklift_reset_seeds_forklifts_fairly() {
    let game = forklift_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.forklifts.len(), 3, "reset must seed three forklifts");
    assert_eq!(game.forklift_dirs.len(), 3);
    assert!(game.forklift_crates.is_empty(), "the floor starts crate-free");
    assert_eq!(game.forklift_spawns, 3);
    assert_eq!(game.forklift_drives, 0);
    assert_eq!(game.forklift_turns, 0);
    assert_eq!(game.forklift_drops, 0);
    assert_eq!(game.forklift_crate_expiries, 0);
    assert_eq!(game.forklift_honks, 0);
    assert_eq!(game.forklift_halted, 0);
    assert_eq!(game.forklift_clockouts, 0);
    assert_eq!(game.forklift_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for forklift in &game.forklifts {
        assert!(
            game.obstacles.contains(forklift),
            "a forklift must be mirrored into obstacles: {forklift:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(forklift),
            "a forklift must never sit on the snake: {forklift:?}"
        );
        assert_ne!(*forklift, game.food, "a forklift must never sit on the food");
        assert!(
            forklift
                .x
                .abs_diff(spawn.x)
                .saturating_add(forklift.y.abs_diff(spawn.y))
                >= 6,
            "a seeded forklift must keep its distance from the spawn: {forklift:?}"
        );
    }
}

#[test]
fn test_forklift_drives_in_its_heading() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_forklifts(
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

    game.tick_counter = Game::FORKLIFT_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.forklifts[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.forklift_dirs[0], Direction::Right);
    assert_eq!(game.forklift_drives, 1);
    assert_eq!(game.forklift_turns, 0);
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
fn test_forklift_blocked_turns_clockwise() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_forklifts(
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
    }); // racking dead ahead

    game.tick_counter = Game::FORKLIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.forklifts[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked forklift turns clockwise and drives that way"
    );
    assert_eq!(game.forklift_dirs[0], Direction::Down);
    assert_eq!(game.forklift_drives, 1);
    assert_eq!(game.forklift_turns, 1);
}

#[test]
fn test_forklift_boxed_in_turns_clockwise_in_place() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_forklifts(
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

    game.tick_counter = Game::FORKLIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.forklifts[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.forklift_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.forklift_drives, 0);
    assert_eq!(game.forklift_turns, 1);
}

#[test]
fn test_forklift_never_drives_onto_the_next_head_cell() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_forklifts(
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

    game.tick_counter = Game::FORKLIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.forklifts[0],
        Point {
            x: 22,
            y: 19
        },
        "a forklift must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.forklift_dirs[0], Direction::Up);
    assert_eq!(game.forklift_turns, 1);
}

#[test]
fn test_forklift_drops_a_crate_behind_itself() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_forklifts(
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

    game.tick_counter = Game::FORKLIFT_DROP_PERIOD - 1; // drive + drop tick
    game.update();

    assert_eq!(
        game.forklifts[0],
        Point {
            x: 11,
            y: 10
        },
        "the forklift drives first"
    );
    assert_eq!(
        game.forklift_crates,
        vec![Point {
            x: 10,
            y: 10
        }],
        "then sets a crate down behind itself"
    );
    assert_eq!(game.forklift_crate_ttls, vec![Game::FORKLIFT_CRATE_TTL]);
    assert_eq!(game.forklift_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 10,
            y: 10
        }),
        "a crate must be mirrored into obstacles"
    );
}

#[test]
fn test_forklift_crate_expires_and_leaves_obstacles() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_forklifts(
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
        game.forklift_crates,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent crate is carted away, the fresh one stays"
    );
    assert_eq!(game.forklift_crate_ttls, vec![4], "crates age every tick");
    assert_eq!(game.forklift_crate_expiries, 1);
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
fn test_forklift_crates_stay_capped() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 crate cap is clamp(900/60, 8, 16) = 15.
    let crates: Vec<(Point, u32)> = (0..15)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::FORKLIFT_CRATE_TTL,
            )
        })
        .collect();
    place_forklifts(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &crates,
    );

    game.tick_counter = Game::FORKLIFT_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.forklift_crates.len(), 15, "crates must stay capped");
    assert_eq!(game.forklift_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_forklift_entering_a_forklift_kills() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_forklifts(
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
        "entering a forklift must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_forklift_entering_a_crate_kills() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_forklifts(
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
            Game::FORKLIFT_CRATE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a crate must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_forklift_deliveries_arrive_up_to_the_cap() {
    let mut game = forklift_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_forklifts(&mut game, &[], &[]);
    game.forklift_spawns = 0;

    game.tick_counter = Game::FORKLIFT_SPAWN_PERIOD - 1; // the scheduled delivery
    game.update();

    assert_eq!(game.forklifts.len(), 1, "a fresh forklift must be delivered");
    assert_eq!(game.forklift_spawns, 1);
    assert!(game.obstacles.contains(&game.forklifts[0]));

    // At the cap (40x40 -> 6) no further forklift is delivered.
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
    place_forklifts(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::FORKLIFT_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.forklifts.len(), 6, "forklifts must stay capped");
    assert_eq!(game.forklift_spawns, 1, "a capped delivery spawns nothing");
}

#[test]
fn test_forklift_tick_200_of_cycle_is_a_shift_change() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_forklifts(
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
    game.forklift_halted = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.forklifts.is_empty(), "every forklift must clock out");
    assert!(game.forklift_dirs.is_empty(), "headings go with them");
    assert!(game.forklift_crates.is_empty(), "the floor is cleared");
    assert_eq!(game.forklift_crate_ttls.len(), 0);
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
    assert_eq!(game.forklift_clockouts, 2);
    assert_eq!(game.forklift_halted, 0);
}

#[test]
fn test_forklift_eating_food_honks_and_clears_crates() {
    let mut game = forklift_game(30, 30);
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
    place_forklifts(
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
    assert_eq!(game.forklift_honks, 1, "eating food must honk the horn");
    assert_eq!(game.forklift_halted, Game::FORKLIFT_HONK_TICKS);
    assert!(game.forklift_crates.is_empty(), "the honk carts the crates away");
    assert_eq!(game.forklift_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While halted, the drive/drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::FORKLIFT_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.forklifts[0],
        Point {
            x: 20,
            y: 20
        },
        "halted forklifts do not drive"
    );
    assert!(game.forklift_crates.is_empty(), "halted forklifts do not drop");
    assert_eq!(game.forklift_halted, Game::FORKLIFT_HONK_TICKS - 1);
}

#[test]
fn test_forklift_crates_age_while_halted() {
    let mut game = forklift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_forklifts(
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
    game.forklift_halted = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.forklift_crates.is_empty(), "crates expire even while halted");
    assert_eq!(game.forklift_crate_expiries, 1);
    assert_eq!(game.forklift_halted, 4);
}

#[test]
fn test_forklift_bot_never_enters_a_forklift_or_crate() {
    let mut game = forklift_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.forklifts.contains(&head),
                "the autopilot must never stand on a forklift (head: {head:?})"
            );
            assert!(
                !game.forklift_crates.contains(&head),
                "the autopilot must never stand on a crate (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects forklift and crate cells outright.
    let forklift = Point {
        x: 5,
        y: 5,
    };
    let crate_cell = Point {
        x: 6,
        y: 5,
    };
    place_forklifts(
        &mut game,
        &[(forklift, Direction::Right)],
        &[(crate_cell, Game::FORKLIFT_CRATE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(forklift, 0, 0),
        "is_safe_final_p must reject a forklift cell"
    );
    assert!(
        !game.is_safe_final_p(crate_cell, 0, 0),
        "is_safe_final_p must reject a crate cell"
    );
}

#[test]
fn test_forklift_persists_through_history_rewind() {
    let mut game = forklift_game(30, 30);
    place_forklifts(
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
    game.forklift_drives = 7;
    game.forklift_turns = 3;
    game.forklift_spawns = 5;
    game.forklift_drops = 2;
    game.forklift_crate_expiries = 1;
    game.forklift_honks = 4;
    game.forklift_halted = 9;
    game.forklift_clockouts = 6;
    game.forklift_clears = 8;
    game.save_history_state();
    place_forklifts(&mut game, &[], &[]);
    game.forklift_drives = 0;
    game.forklift_turns = 0;
    game.forklift_spawns = 0;
    game.forklift_drops = 0;
    game.forklift_crate_expiries = 0;
    game.forklift_honks = 0;
    game.forklift_halted = 0;
    game.forklift_clockouts = 0;
    game.forklift_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.forklifts,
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
    assert_eq!(game.forklift_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.forklift_crates,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.forklift_crate_ttls, vec![42]);
    assert_eq!(game.forklift_drives, 7);
    assert_eq!(game.forklift_turns, 3);
    assert_eq!(game.forklift_spawns, 5);
    assert_eq!(game.forklift_drops, 2);
    assert_eq!(game.forklift_crate_expiries, 1);
    assert_eq!(game.forklift_honks, 4);
    assert_eq!(game.forklift_halted, 9);
    assert_eq!(game.forklift_clockouts, 6);
    assert_eq!(game.forklift_clears, 8);
}
