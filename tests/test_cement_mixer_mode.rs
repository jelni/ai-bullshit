use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn cement_mixer_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::CementMixer;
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

fn place_mixers(
    game: &mut Game,
    mixers: &[(Point, Direction)],
    concrete: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.mixers = mixers.iter().map(|(p, _)| *p).collect();
    game.mixer_dirs = mixers.iter().map(|(_, d)| *d).collect();
    game.mixer_concrete = concrete.iter().map(|(p, _)| *p).collect();
    game.mixer_concrete_ttls = concrete.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in mixers {
        game.obstacles.insert(*p);
    }
    for (p, _) in concrete {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_cement_mixer_reset_seeds_mixers_fairly() {
    let game = cement_mixer_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.mixers.len(), 2, "reset must seed two mixers");
    assert_eq!(game.mixer_dirs.len(), 2);
    assert!(game.mixer_concrete.is_empty(), "the yard starts concrete-free");
    assert_eq!(game.mixer_spawns, 2);
    assert_eq!(game.mixer_drives, 0);
    assert_eq!(game.mixer_turns, 0);
    assert_eq!(game.mixer_drops, 0);
    assert_eq!(game.mixer_concrete_expiries, 0);
    assert_eq!(game.mixer_brakes, 0);
    assert_eq!(game.mixer_paused, 0);
    assert_eq!(game.mixer_washouts, 0);
    assert_eq!(game.mixer_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for mixer in &game.mixers {
        assert!(
            game.obstacles.contains(mixer),
            "a mixer must be mirrored into obstacles: {mixer:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(mixer),
            "a mixer must never sit on the snake: {mixer:?}"
        );
        assert_ne!(*mixer, game.food, "a mixer must never sit on the food");
        assert!(
            mixer
                .x
                .abs_diff(spawn.x)
                .saturating_add(mixer.y.abs_diff(spawn.y))
                >= 6,
            "a seeded mixer must keep its distance from the spawn: {mixer:?}"
        );
    }
}

#[test]
fn test_cement_mixer_drives_in_its_heading() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mixers(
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

    game.tick_counter = Game::MIXER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.mixers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.mixer_dirs[0], Direction::Right);
    assert_eq!(game.mixer_drives, 1);
    assert_eq!(game.mixer_turns, 0);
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
fn test_cement_mixer_blocked_turns_clockwise() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mixers(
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

    game.tick_counter = Game::MIXER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mixers[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked mixer turns clockwise and drives that way"
    );
    assert_eq!(game.mixer_dirs[0], Direction::Down);
    assert_eq!(game.mixer_drives, 1);
    assert_eq!(game.mixer_turns, 1);
}

#[test]
fn test_cement_mixer_boxed_in_turns_clockwise_in_place() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mixers(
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

    game.tick_counter = Game::MIXER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mixers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.mixer_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.mixer_drives, 0);
    assert_eq!(game.mixer_turns, 1);
}

#[test]
fn test_cement_mixer_never_drives_onto_the_next_head_cell() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_mixers(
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

    game.tick_counter = Game::MIXER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.mixers[0],
        Point {
            x: 22,
            y: 19
        },
        "a mixer must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.mixer_dirs[0], Direction::Up);
    assert_eq!(game.mixer_turns, 1);
}

#[test]
fn test_cement_mixer_pours_concrete_behind_itself() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mixers(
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

    game.tick_counter = Game::MIXER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.mixers[0],
        Point {
            x: 10,
            y: 10
        },
        "the mixer does not drive on the drop tick"
    );
    assert_eq!(
        game.mixer_concrete,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a concrete behind itself"
    );
    assert_eq!(game.mixer_concrete_ttls, vec![Game::MIXER_CONCRETE_TTL]);
    assert_eq!(game.mixer_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a concrete must be mirrored into obstacles"
    );
}

#[test]
fn test_cement_mixer_concrete_expire_and_leave_obstacles() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mixers(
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
        game.mixer_concrete,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent concrete expiries away, the fresh one stays"
    );
    assert_eq!(game.mixer_concrete_ttls, vec![4], "concrete expire every tick");
    assert_eq!(game.mixer_concrete_expiries, 1);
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
fn test_cement_mixer_concrete_stay_capped() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 concrete cap is clamp(900/80, 8, 16) = 11.
    let concrete: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::MIXER_CONCRETE_TTL,
            )
        })
        .collect();
    place_mixers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &concrete,
    );

    game.tick_counter = Game::MIXER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.mixer_concrete.len(), 11, "concrete must stay capped");
    assert_eq!(game.mixer_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_cement_mixer_entering_a_mixer_kills() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_mixers(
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
        "entering a mixer must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_cement_mixer_entering_a_concrete_kills() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_mixers(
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
            Game::MIXER_CONCRETE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a concrete must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_cement_mixer_arrivals_come_up_to_the_cap() {
    let mut game = cement_mixer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_mixers(&mut game, &[], &[]);
    game.mixer_spawns = 0;

    game.tick_counter = Game::MIXER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.mixers.len(), 1, "a fresh mixer must rumble in");
    assert_eq!(game.mixer_spawns, 1);
    assert!(game.obstacles.contains(&game.mixers[0]));

    // At the cap (40x40 -> 6) no further mixer arrives.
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
    place_mixers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::MIXER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.mixers.len(), 6, "mixers must stay capped");
    assert_eq!(game.mixer_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_cement_mixer_tick_200_of_cycle_is_washout() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_mixers(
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
    game.mixer_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.mixers.is_empty(), "every mixer must knock off");
    assert!(game.mixer_dirs.is_empty(), "headings go with them");
    assert!(game.mixer_concrete.is_empty(), "the yard is hosed down");
    assert_eq!(game.mixer_concrete_ttls.len(), 0);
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
    assert_eq!(game.mixer_washouts, 2);
    assert_eq!(game.mixer_paused, 0);
}

#[test]
fn test_cement_mixer_eating_food_pulls_the_drum_brake_and_clears_concrete() {
    let mut game = cement_mixer_game(30, 30);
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
    place_mixers(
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
    assert_eq!(game.mixer_brakes, 1, "eating food must blow the drum brake");
    assert_eq!(game.mixer_paused, Game::MIXER_BRAKE_TICKS);
    assert!(game.mixer_concrete.is_empty(), "the brake sweeps the concrete away");
    assert_eq!(game.mixer_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::MIXER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.mixers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused mixers do not drive"
    );
    assert!(game.mixer_concrete.is_empty(), "paused mixers do not dump");
    assert_eq!(game.mixer_paused, Game::MIXER_BRAKE_TICKS - 1);
}

#[test]
fn test_cement_mixer_concrete_expire_while_paused() {
    let mut game = cement_mixer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_mixers(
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
    game.mixer_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.mixer_concrete.is_empty(), "concrete expire even while paused");
    assert_eq!(game.mixer_concrete_expiries, 1);
    assert_eq!(game.mixer_paused, 4);
}

#[test]
fn test_cement_mixer_bot_never_enters_a_mixer_or_concrete() {
    let mut game = cement_mixer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.mixers.contains(&head),
                "the autopilot must never stand on a mixer (head: {head:?})"
            );
            assert!(
                !game.mixer_concrete.contains(&head),
                "the autopilot must never stand on a concrete (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects mixer and concrete-pile cells outright.
    let mixer = Point {
        x: 5,
        y: 5,
    };
    let concrete_cell = Point {
        x: 6,
        y: 5,
    };
    place_mixers(
        &mut game,
        &[(mixer, Direction::Right)],
        &[(concrete_cell, Game::MIXER_CONCRETE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(mixer, 0, 0),
        "is_safe_final_p must reject a mixer cell"
    );
    assert!(
        !game.is_safe_final_p(concrete_cell, 0, 0),
        "is_safe_final_p must reject a concrete-concrete cell"
    );
}

#[test]
fn test_cement_mixer_persists_through_history_rewind() {
    let mut game = cement_mixer_game(30, 30);
    place_mixers(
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
    game.mixer_drives = 7;
    game.mixer_turns = 3;
    game.mixer_spawns = 5;
    game.mixer_drops = 2;
    game.mixer_concrete_expiries = 1;
    game.mixer_brakes = 4;
    game.mixer_paused = 9;
    game.mixer_washouts = 6;
    game.mixer_clears = 8;
    game.save_history_state();
    place_mixers(&mut game, &[], &[]);
    game.mixer_drives = 0;
    game.mixer_turns = 0;
    game.mixer_spawns = 0;
    game.mixer_drops = 0;
    game.mixer_concrete_expiries = 0;
    game.mixer_brakes = 0;
    game.mixer_paused = 0;
    game.mixer_washouts = 0;
    game.mixer_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.mixers,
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
    assert_eq!(game.mixer_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.mixer_concrete,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.mixer_concrete_ttls, vec![42]);
    assert_eq!(game.mixer_drives, 7);
    assert_eq!(game.mixer_turns, 3);
    assert_eq!(game.mixer_spawns, 5);
    assert_eq!(game.mixer_drops, 2);
    assert_eq!(game.mixer_concrete_expiries, 1);
    assert_eq!(game.mixer_brakes, 4);
    assert_eq!(game.mixer_paused, 9);
    assert_eq!(game.mixer_washouts, 6);
    assert_eq!(game.mixer_clears, 8);
}
