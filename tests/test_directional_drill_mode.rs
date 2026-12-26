use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn directional_drill_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::DirectionalDrill;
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

fn place_directional_drills(
    game: &mut Game,
    directional_drills: &[(Point, Direction)],
    mud_pits: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.directional_drills = directional_drills.iter().map(|(p, _)| *p).collect();
    game.directional_drill_dirs = directional_drills.iter().map(|(_, d)| *d).collect();
    game.directional_drill_mud_pits = mud_pits.iter().map(|(p, _)| *p).collect();
    game.directional_drill_mud_pit_ttls = mud_pits.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in directional_drills {
        game.obstacles.insert(*p);
    }
    for (p, _) in mud_pits {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_directional_drill_reset_seeds_directional_drills_fairly() {
    let game = directional_drill_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.directional_drills.len(), 2, "reset must seed two directional drills");
    assert_eq!(game.directional_drill_dirs.len(), 2);
    assert!(game.directional_drill_mud_pits.is_empty(), "the site starts mud-pit-free");
    assert_eq!(game.directional_drill_spawns, 2);
    assert_eq!(game.directional_drill_drives, 0);
    assert_eq!(game.directional_drill_turns, 0);
    assert_eq!(game.directional_drill_drops, 0);
    assert_eq!(game.directional_drill_mud_pit_expiries, 0);
    assert_eq!(game.directional_drill_reamer_stops, 0);
    assert_eq!(game.directional_drill_paused, 0);
    assert_eq!(game.directional_drill_boring_runs, 0);
    assert_eq!(game.directional_drill_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for directional_drill in &game.directional_drills {
        assert!(
            game.obstacles.contains(directional_drill),
            "a directional drill must be mirrored into obstacles: {directional_drill:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(directional_drill),
            "a directional drill must never sit on the snake: {directional_drill:?}"
        );
        assert_ne!(*directional_drill, game.food, "a directional drill must never sit on the food");
        assert!(
            directional_drill
                .x
                .abs_diff(spawn.x)
                .saturating_add(directional_drill.y.abs_diff(spawn.y))
                >= 6,
            "a seeded directional drill must keep its distance from the spawn: {directional_drill:?}"
        );
    }
}

#[test]
fn test_directional_drill_drives_in_its_heading() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_directional_drills(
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

    game.tick_counter = Game::DIRECTIONAL_DRILL_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.directional_drills[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.directional_drill_dirs[0], Direction::Right);
    assert_eq!(game.directional_drill_drives, 1);
    assert_eq!(game.directional_drill_turns, 0);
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
fn test_directional_drill_blocked_turns_clockwise() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_directional_drills(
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

    game.tick_counter = Game::DIRECTIONAL_DRILL_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.directional_drills[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked directional drill turns counter-clockwise and drives that way"
    );
    assert_eq!(game.directional_drill_dirs[0], Direction::Up);
    assert_eq!(game.directional_drill_drives, 1);
    assert_eq!(game.directional_drill_turns, 1);
}

#[test]
fn test_directional_drill_boxed_in_turns_clockwise_in_place() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_directional_drills(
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

    game.tick_counter = Game::DIRECTIONAL_DRILL_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.directional_drills[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.directional_drill_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.directional_drill_drives, 0);
    assert_eq!(game.directional_drill_turns, 1);
}

#[test]
fn test_directional_drill_never_drives_onto_the_next_head_cell() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_directional_drills(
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

    game.tick_counter = Game::DIRECTIONAL_DRILL_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.directional_drills[0],
        Point {
            x: 22,
            y: 21
        },
        "a directional drill must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.directional_drill_dirs[0], Direction::Down);
    assert_eq!(game.directional_drill_turns, 1);
}

#[test]
fn test_directional_drill_drops_a_mud_pit_behind_itself() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_directional_drills(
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

    game.tick_counter = Game::DIRECTIONAL_DRILL_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.directional_drills[0],
        Point {
            x: 10,
            y: 10
        },
        "the directional drill does not drive on the drop tick"
    );
    assert_eq!(
        game.directional_drill_mud_pits,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a mud pit behind itself"
    );
    assert_eq!(game.directional_drill_mud_pit_ttls, vec![Game::DIRECTIONAL_DRILL_MUD_PIT_TTL]);
    assert_eq!(game.directional_drill_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a mud pit must be mirrored into obstacles"
    );
}

#[test]
fn test_directional_drill_mud_pits_expire_and_leave_obstacles() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_directional_drills(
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
        game.directional_drill_mud_pits,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent mud pit expires away, the fresh one stays"
    );
    assert_eq!(game.directional_drill_mud_pit_ttls, vec![4], "mud pits expire every tick");
    assert_eq!(game.directional_drill_mud_pit_expiries, 1);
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
fn test_directional_drill_mud_pits_stay_capped() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 mud pit cap is clamp(900/80, 8, 16) = 11.
    let mud_pits: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::DIRECTIONAL_DRILL_MUD_PIT_TTL,
            )
        })
        .collect();
    place_directional_drills(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &mud_pits,
    );

    game.tick_counter = Game::DIRECTIONAL_DRILL_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.directional_drill_mud_pits.len(), 11, "mud pits must stay capped");
    assert_eq!(game.directional_drill_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_directional_drill_entering_a_directional_drill_kills() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_directional_drills(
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
        "entering a directional drill must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_directional_drill_entering_a_mud_pit_kills() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_directional_drills(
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
            Game::DIRECTIONAL_DRILL_MUD_PIT_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a mud pit must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_directional_drill_arrivals_come_up_to_the_cap() {
    let mut game = directional_drill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_directional_drills(&mut game, &[], &[]);
    game.directional_drill_spawns = 0;

    game.tick_counter = Game::DIRECTIONAL_DRILL_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.directional_drills.len(), 1, "a fresh directional drill must roll in");
    assert_eq!(game.directional_drill_spawns, 1);
    assert!(game.obstacles.contains(&game.directional_drills[0]));

    // At the cap (40x40 -> 6) no further directional drill arrives.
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
    place_directional_drills(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::DIRECTIONAL_DRILL_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.directional_drills.len(), 6, "directional drills must stay capped");
    assert_eq!(game.directional_drill_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_directional_drill_tick_200_of_cycle_is_boring_run() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_directional_drills(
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
    game.directional_drill_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.directional_drills.is_empty(), "every directional drill must head in");
    assert!(game.directional_drill_dirs.is_empty(), "headings go with them");
    assert!(game.directional_drill_mud_pits.is_empty(), "the site is cleared");
    assert_eq!(game.directional_drill_mud_pit_ttls.len(), 0);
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
    assert_eq!(game.directional_drill_boring_runs, 2);
    assert_eq!(game.directional_drill_paused, 0);
}

#[test]
fn test_directional_drill_eating_food_triggers_the_reamer_stop_and_clears_mud_pits() {
    let mut game = directional_drill_game(30, 30);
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
    place_directional_drills(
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
    assert_eq!(game.directional_drill_reamer_stops, 1, "eating food must trigger the reamer stop");
    assert_eq!(game.directional_drill_paused, Game::DIRECTIONAL_DRILL_REAMER_STOP_TICKS);
    assert!(game.directional_drill_mud_pits.is_empty(), "the reamer stop clears the mud pits away");
    assert_eq!(game.directional_drill_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::DIRECTIONAL_DRILL_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.directional_drills[0],
        Point {
            x: 20,
            y: 20
        },
        "paused directional drills do not drive"
    );
    assert!(game.directional_drill_mud_pits.is_empty(), "paused directional drills do not drive mud pits");
    assert_eq!(game.directional_drill_paused, Game::DIRECTIONAL_DRILL_REAMER_STOP_TICKS - 1);
}

#[test]
fn test_directional_drill_mud_pits_expire_while_paused() {
    let mut game = directional_drill_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_directional_drills(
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
    game.directional_drill_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.directional_drill_mud_pits.is_empty(), "mud pits expire even while paused");
    assert_eq!(game.directional_drill_mud_pit_expiries, 1);
    assert_eq!(game.directional_drill_paused, 4);
}

#[test]
fn test_directional_drill_bot_never_enters_a_directional_drill_or_mud_pit() {
    let mut game = directional_drill_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.directional_drills.contains(&head),
                "the autopilot must never stand on a directional drill (head: {head:?})"
            );
            assert!(
                !game.directional_drill_mud_pits.contains(&head),
                "the autopilot must never stand on a mud pit (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects directional drill and mud pit cells outright.
    let directional_drill = Point {
        x: 5,
        y: 5,
    };
    let mud_pit_cell = Point {
        x: 6,
        y: 5,
    };
    place_directional_drills(
        &mut game,
        &[(directional_drill, Direction::Right)],
        &[(mud_pit_cell, Game::DIRECTIONAL_DRILL_MUD_PIT_TTL)],
    );
    assert!(
        !game.is_safe_final_p(directional_drill, 0, 0),
        "is_safe_final_p must reject a directional drill cell"
    );
    assert!(
        !game.is_safe_final_p(mud_pit_cell, 0, 0),
        "is_safe_final_p must reject a mud pit cell"
    );
}

#[test]
fn test_directional_drill_persists_through_history_rewind() {
    let mut game = directional_drill_game(30, 30);
    place_directional_drills(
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
    game.directional_drill_drives = 7;
    game.directional_drill_turns = 3;
    game.directional_drill_spawns = 5;
    game.directional_drill_drops = 2;
    game.directional_drill_mud_pit_expiries = 1;
    game.directional_drill_reamer_stops = 4;
    game.directional_drill_paused = 9;
    game.directional_drill_boring_runs = 6;
    game.directional_drill_clears = 8;
    game.save_history_state();
    place_directional_drills(&mut game, &[], &[]);
    game.directional_drill_drives = 0;
    game.directional_drill_turns = 0;
    game.directional_drill_spawns = 0;
    game.directional_drill_drops = 0;
    game.directional_drill_mud_pit_expiries = 0;
    game.directional_drill_reamer_stops = 0;
    game.directional_drill_paused = 0;
    game.directional_drill_boring_runs = 0;
    game.directional_drill_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.directional_drills,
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
    assert_eq!(game.directional_drill_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.directional_drill_mud_pits,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.directional_drill_mud_pit_ttls, vec![42]);
    assert_eq!(game.directional_drill_drives, 7);
    assert_eq!(game.directional_drill_turns, 3);
    assert_eq!(game.directional_drill_spawns, 5);
    assert_eq!(game.directional_drill_drops, 2);
    assert_eq!(game.directional_drill_mud_pit_expiries, 1);
    assert_eq!(game.directional_drill_reamer_stops, 4);
    assert_eq!(game.directional_drill_paused, 9);
    assert_eq!(game.directional_drill_boring_runs, 6);
    assert_eq!(game.directional_drill_clears, 8);
}
