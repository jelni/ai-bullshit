use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn hydro_excavator_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::HydroExcavator;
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

fn place_hydro_excavators(
    game: &mut Game,
    hydro_excavators: &[(Point, Direction)],
    slurry_pits: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.hydro_excavators = hydro_excavators.iter().map(|(p, _)| *p).collect();
    game.hydro_excavator_dirs = hydro_excavators.iter().map(|(_, d)| *d).collect();
    game.hydro_excavator_slurry_pits = slurry_pits.iter().map(|(p, _)| *p).collect();
    game.hydro_excavator_slurry_pit_ttls = slurry_pits.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in hydro_excavators {
        game.obstacles.insert(*p);
    }
    for (p, _) in slurry_pits {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_hydro_excavator_reset_seeds_hydro_excavators_fairly() {
    let game = hydro_excavator_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.hydro_excavators.len(), 2, "reset must seed two hydro excavators");
    assert_eq!(game.hydro_excavator_dirs.len(), 2);
    assert!(game.hydro_excavator_slurry_pits.is_empty(), "the site starts mud-pit-free");
    assert_eq!(game.hydro_excavator_spawns, 2);
    assert_eq!(game.hydro_excavator_drives, 0);
    assert_eq!(game.hydro_excavator_turns, 0);
    assert_eq!(game.hydro_excavator_drops, 0);
    assert_eq!(game.hydro_excavator_slurry_pit_expiries, 0);
    assert_eq!(game.hydro_excavator_wand_stops, 0);
    assert_eq!(game.hydro_excavator_paused, 0);
    assert_eq!(game.hydro_excavator_excavation_runs, 0);
    assert_eq!(game.hydro_excavator_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for hydro_excavator in &game.hydro_excavators {
        assert!(
            game.obstacles.contains(hydro_excavator),
            "a hydro excavator must be mirrored into obstacles: {hydro_excavator:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(hydro_excavator),
            "a hydro excavator must never sit on the snake: {hydro_excavator:?}"
        );
        assert_ne!(*hydro_excavator, game.food, "a hydro excavator must never sit on the food");
        assert!(
            hydro_excavator
                .x
                .abs_diff(spawn.x)
                .saturating_add(hydro_excavator.y.abs_diff(spawn.y))
                >= 6,
            "a seeded hydro excavator must keep its distance from the spawn: {hydro_excavator:?}"
        );
    }
}

#[test]
fn test_hydro_excavator_drives_in_its_heading() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(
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

    game.tick_counter = Game::HYDRO_EXCAVATOR_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.hydro_excavators[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.hydro_excavator_dirs[0], Direction::Right);
    assert_eq!(game.hydro_excavator_drives, 1);
    assert_eq!(game.hydro_excavator_turns, 0);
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
fn test_hydro_excavator_blocked_turns_clockwise() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(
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

    game.tick_counter = Game::HYDRO_EXCAVATOR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.hydro_excavators[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked hydro excavator turns clockwise and drives that way"
    );
    assert_eq!(game.hydro_excavator_dirs[0], Direction::Down);
    assert_eq!(game.hydro_excavator_drives, 1);
    assert_eq!(game.hydro_excavator_turns, 1);
}

#[test]
fn test_hydro_excavator_boxed_in_turns_clockwise_in_place() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(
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

    game.tick_counter = Game::HYDRO_EXCAVATOR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.hydro_excavators[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.hydro_excavator_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.hydro_excavator_drives, 0);
    assert_eq!(game.hydro_excavator_turns, 1);
}

#[test]
fn test_hydro_excavator_never_drives_onto_the_next_head_cell() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_hydro_excavators(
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

    game.tick_counter = Game::HYDRO_EXCAVATOR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.hydro_excavators[0],
        Point {
            x: 22,
            y: 19
        },
        "a hydro excavator must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.hydro_excavator_dirs[0], Direction::Up);
    assert_eq!(game.hydro_excavator_turns, 1);
}

#[test]
fn test_hydro_excavator_drops_a_slurry_pit_behind_itself() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(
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

    game.tick_counter = Game::HYDRO_EXCAVATOR_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.hydro_excavators[0],
        Point {
            x: 10,
            y: 10
        },
        "the hydro excavator does not drive on the drop tick"
    );
    assert_eq!(
        game.hydro_excavator_slurry_pits,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a slurry pit behind itself"
    );
    assert_eq!(game.hydro_excavator_slurry_pit_ttls, vec![Game::HYDRO_EXCAVATOR_SLURRY_PIT_TTL]);
    assert_eq!(game.hydro_excavator_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a slurry pit must be mirrored into obstacles"
    );
}

#[test]
fn test_hydro_excavator_slurry_pits_expire_and_leave_obstacles() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(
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
        game.hydro_excavator_slurry_pits,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent slurry pit expires away, the fresh one stays"
    );
    assert_eq!(game.hydro_excavator_slurry_pit_ttls, vec![4], "slurry pits expire every tick");
    assert_eq!(game.hydro_excavator_slurry_pit_expiries, 1);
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
fn test_hydro_excavator_slurry_pits_stay_capped() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 slurry pit cap is clamp(900/80, 8, 16) = 11.
    let slurry_pits: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::HYDRO_EXCAVATOR_SLURRY_PIT_TTL,
            )
        })
        .collect();
    place_hydro_excavators(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &slurry_pits,
    );

    game.tick_counter = Game::HYDRO_EXCAVATOR_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.hydro_excavator_slurry_pits.len(), 11, "slurry pits must stay capped");
    assert_eq!(game.hydro_excavator_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_hydro_excavator_entering_a_hydro_excavator_kills() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_hydro_excavators(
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
        "entering a hydro excavator must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_hydro_excavator_entering_a_slurry_pit_kills() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_hydro_excavators(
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
            Game::HYDRO_EXCAVATOR_SLURRY_PIT_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a slurry pit must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_hydro_excavator_arrivals_come_up_to_the_cap() {
    let mut game = hydro_excavator_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(&mut game, &[], &[]);
    game.hydro_excavator_spawns = 0;

    game.tick_counter = Game::HYDRO_EXCAVATOR_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.hydro_excavators.len(), 1, "a fresh hydro excavator must roll in");
    assert_eq!(game.hydro_excavator_spawns, 1);
    assert!(game.obstacles.contains(&game.hydro_excavators[0]));

    // At the cap (40x40 -> 6) no further hydro excavator arrives.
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
    place_hydro_excavators(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::HYDRO_EXCAVATOR_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.hydro_excavators.len(), 6, "hydro excavators must stay capped");
    assert_eq!(game.hydro_excavator_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_hydro_excavator_tick_200_of_cycle_is_excavation_run() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_hydro_excavators(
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
    game.hydro_excavator_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.hydro_excavators.is_empty(), "every hydro excavator must head in");
    assert!(game.hydro_excavator_dirs.is_empty(), "headings go with them");
    assert!(game.hydro_excavator_slurry_pits.is_empty(), "the site is cleared");
    assert_eq!(game.hydro_excavator_slurry_pit_ttls.len(), 0);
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
    assert_eq!(game.hydro_excavator_excavation_runs, 2);
    assert_eq!(game.hydro_excavator_paused, 0);
}

#[test]
fn test_hydro_excavator_eating_food_triggers_the_wand_stop_and_clears_slurry_pits() {
    let mut game = hydro_excavator_game(30, 30);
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
    place_hydro_excavators(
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
    assert_eq!(game.hydro_excavator_wand_stops, 1, "eating food must trigger the wand stop");
    assert_eq!(game.hydro_excavator_paused, Game::HYDRO_EXCAVATOR_WAND_STOP_TICKS);
    assert!(game.hydro_excavator_slurry_pits.is_empty(), "the wand stop clears the slurry pits away");
    assert_eq!(game.hydro_excavator_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::HYDRO_EXCAVATOR_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.hydro_excavators[0],
        Point {
            x: 20,
            y: 20
        },
        "paused hydro excavators do not drive"
    );
    assert!(game.hydro_excavator_slurry_pits.is_empty(), "paused hydro excavators do not drive slurry pits");
    assert_eq!(game.hydro_excavator_paused, Game::HYDRO_EXCAVATOR_WAND_STOP_TICKS - 1);
}

#[test]
fn test_hydro_excavator_slurry_pits_expire_while_paused() {
    let mut game = hydro_excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_hydro_excavators(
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
    game.hydro_excavator_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.hydro_excavator_slurry_pits.is_empty(), "slurry pits expire even while paused");
    assert_eq!(game.hydro_excavator_slurry_pit_expiries, 1);
    assert_eq!(game.hydro_excavator_paused, 4);
}

#[test]
fn test_hydro_excavator_bot_never_enters_a_hydro_excavator_or_slurry_pit() {
    let mut game = hydro_excavator_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.hydro_excavators.contains(&head),
                "the autopilot must never stand on a hydro excavator (head: {head:?})"
            );
            assert!(
                !game.hydro_excavator_slurry_pits.contains(&head),
                "the autopilot must never stand on a slurry pit (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects hydro excavator and slurry pit cells outright.
    let hydro_excavator = Point {
        x: 5,
        y: 5,
    };
    let slurry_pit_cell = Point {
        x: 6,
        y: 5,
    };
    place_hydro_excavators(
        &mut game,
        &[(hydro_excavator, Direction::Right)],
        &[(slurry_pit_cell, Game::HYDRO_EXCAVATOR_SLURRY_PIT_TTL)],
    );
    assert!(
        !game.is_safe_final_p(hydro_excavator, 0, 0),
        "is_safe_final_p must reject a hydro excavator cell"
    );
    assert!(
        !game.is_safe_final_p(slurry_pit_cell, 0, 0),
        "is_safe_final_p must reject a slurry pit cell"
    );
}

#[test]
fn test_hydro_excavator_persists_through_history_rewind() {
    let mut game = hydro_excavator_game(30, 30);
    place_hydro_excavators(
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
    game.hydro_excavator_drives = 7;
    game.hydro_excavator_turns = 3;
    game.hydro_excavator_spawns = 5;
    game.hydro_excavator_drops = 2;
    game.hydro_excavator_slurry_pit_expiries = 1;
    game.hydro_excavator_wand_stops = 4;
    game.hydro_excavator_paused = 9;
    game.hydro_excavator_excavation_runs = 6;
    game.hydro_excavator_clears = 8;
    game.save_history_state();
    place_hydro_excavators(&mut game, &[], &[]);
    game.hydro_excavator_drives = 0;
    game.hydro_excavator_turns = 0;
    game.hydro_excavator_spawns = 0;
    game.hydro_excavator_drops = 0;
    game.hydro_excavator_slurry_pit_expiries = 0;
    game.hydro_excavator_wand_stops = 0;
    game.hydro_excavator_paused = 0;
    game.hydro_excavator_excavation_runs = 0;
    game.hydro_excavator_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.hydro_excavators,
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
    assert_eq!(game.hydro_excavator_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.hydro_excavator_slurry_pits,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.hydro_excavator_slurry_pit_ttls, vec![42]);
    assert_eq!(game.hydro_excavator_drives, 7);
    assert_eq!(game.hydro_excavator_turns, 3);
    assert_eq!(game.hydro_excavator_spawns, 5);
    assert_eq!(game.hydro_excavator_drops, 2);
    assert_eq!(game.hydro_excavator_slurry_pit_expiries, 1);
    assert_eq!(game.hydro_excavator_wand_stops, 4);
    assert_eq!(game.hydro_excavator_paused, 9);
    assert_eq!(game.hydro_excavator_excavation_runs, 6);
    assert_eq!(game.hydro_excavator_clears, 8);
}
