use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn asphalt_paver_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::AsphaltPaver;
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

fn place_asphalt_pavers(
    game: &mut Game,
    asphalt_pavers: &[(Point, Direction)],
    asphalt_mats: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.asphalt_pavers = asphalt_pavers.iter().map(|(p, _)| *p).collect();
    game.asphalt_paver_dirs = asphalt_pavers.iter().map(|(_, d)| *d).collect();
    game.asphalt_paver_asphalt_mats = asphalt_mats.iter().map(|(p, _)| *p).collect();
    game.asphalt_paver_asphalt_mat_ttls = asphalt_mats.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in asphalt_pavers {
        game.obstacles.insert(*p);
    }
    for (p, _) in asphalt_mats {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_asphalt_paver_reset_seeds_asphalt_pavers_fairly() {
    let game = asphalt_paver_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.asphalt_pavers.len(), 2, "reset must seed two asphalt_pavers");
    assert_eq!(game.asphalt_paver_dirs.len(), 2);
    assert!(game.asphalt_paver_asphalt_mats.is_empty(), "the road starts asphalt-mat-free");
    assert_eq!(game.asphalt_paver_spawns, 2);
    assert_eq!(game.asphalt_paver_drives, 0);
    assert_eq!(game.asphalt_paver_turns, 0);
    assert_eq!(game.asphalt_paver_drops, 0);
    assert_eq!(game.asphalt_paver_asphalt_mat_expiries, 0);
    assert_eq!(game.asphalt_paver_screed_stops, 0);
    assert_eq!(game.asphalt_paver_paused, 0);
    assert_eq!(game.asphalt_paver_plant_runs, 0);
    assert_eq!(game.asphalt_paver_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for asphalt_paver in &game.asphalt_pavers {
        assert!(
            game.obstacles.contains(asphalt_paver),
            "an asphalt paver must be mirrored into obstacles: {asphalt_paver:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(asphalt_paver),
            "an asphalt paver must never sit on the snake: {asphalt_paver:?}"
        );
        assert_ne!(*asphalt_paver, game.food, "an asphalt paver must never sit on the food");
        assert!(
            asphalt_paver
                .x
                .abs_diff(spawn.x)
                .saturating_add(asphalt_paver.y.abs_diff(spawn.y))
                >= 6,
            "a seeded asphalt paver must keep its distance from the spawn: {asphalt_paver:?}"
        );
    }
}

#[test]
fn test_asphalt_paver_drives_in_its_heading() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(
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

    game.tick_counter = Game::ASPHALT_PAVER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.asphalt_pavers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.asphalt_paver_dirs[0], Direction::Right);
    assert_eq!(game.asphalt_paver_drives, 1);
    assert_eq!(game.asphalt_paver_turns, 0);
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
fn test_asphalt_paver_blocked_turns_counter_clockwise() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(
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

    game.tick_counter = Game::ASPHALT_PAVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.asphalt_pavers[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked asphalt paver turns counter-clockwise and drives that way"
    );
    assert_eq!(game.asphalt_paver_dirs[0], Direction::Up);
    assert_eq!(game.asphalt_paver_drives, 1);
    assert_eq!(game.asphalt_paver_turns, 1);
}

#[test]
fn test_asphalt_paver_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(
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

    game.tick_counter = Game::ASPHALT_PAVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.asphalt_pavers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.asphalt_paver_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.asphalt_paver_drives, 0);
    assert_eq!(game.asphalt_paver_turns, 1);
}

#[test]
fn test_asphalt_paver_never_drives_onto_the_next_head_cell() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_asphalt_pavers(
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

    game.tick_counter = Game::ASPHALT_PAVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.asphalt_pavers[0],
        Point {
            x: 22,
            y: 21
        },
        "an asphalt paver must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.asphalt_paver_dirs[0], Direction::Down);
    assert_eq!(game.asphalt_paver_turns, 1);
}

#[test]
fn test_asphalt_paver_drops_an_asphalt_mat_behind_itself() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(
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

    game.tick_counter = Game::ASPHALT_PAVER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.asphalt_pavers[0],
        Point {
            x: 10,
            y: 10
        },
        "the asphalt paver does not drive on the drop tick"
    );
    assert_eq!(
        game.asphalt_paver_asphalt_mats,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops an asphalt mat behind itself"
    );
    assert_eq!(game.asphalt_paver_asphalt_mat_ttls, vec![Game::ASPHALT_PAVER_ASPHALT_MAT_TTL]);
    assert_eq!(game.asphalt_paver_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "an asphalt mat must be mirrored into obstacles"
    );
}

#[test]
fn test_asphalt_paver_asphalt_mats_expire_and_leave_obstacles() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(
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
        game.asphalt_paver_asphalt_mats,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent asphalt mat expires away, the fresh one stays"
    );
    assert_eq!(game.asphalt_paver_asphalt_mat_ttls, vec![4], "asphalt mats expire every tick");
    assert_eq!(game.asphalt_paver_asphalt_mat_expiries, 1);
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
fn test_asphalt_paver_asphalt_mats_stay_capped() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 asphalt mat cap is clamp(900/80, 8, 16) = 11.
    let asphalt_mats: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::ASPHALT_PAVER_ASPHALT_MAT_TTL,
            )
        })
        .collect();
    place_asphalt_pavers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &asphalt_mats,
    );

    game.tick_counter = Game::ASPHALT_PAVER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.asphalt_paver_asphalt_mats.len(), 11, "asphalt mats must stay capped");
    assert_eq!(game.asphalt_paver_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_asphalt_paver_entering_an_asphalt_paver_kills() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_asphalt_pavers(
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
        "entering an asphalt paver must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_asphalt_paver_entering_an_asphalt_mat_kills() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_asphalt_pavers(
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
            Game::ASPHALT_PAVER_ASPHALT_MAT_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering an asphalt mat must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_asphalt_paver_arrivals_come_up_to_the_cap() {
    let mut game = asphalt_paver_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(&mut game, &[], &[]);
    game.asphalt_paver_spawns = 0;

    game.tick_counter = Game::ASPHALT_PAVER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.asphalt_pavers.len(), 1, "a fresh asphalt paver must roll in");
    assert_eq!(game.asphalt_paver_spawns, 1);
    assert!(game.obstacles.contains(&game.asphalt_pavers[0]));

    // At the cap (40x40 -> 6) no further asphalt paver arrives.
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
    place_asphalt_pavers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::ASPHALT_PAVER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.asphalt_pavers.len(), 6, "asphalt_pavers must stay capped");
    assert_eq!(game.asphalt_paver_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_asphalt_paver_tick_200_of_cycle_is_plant_run() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_asphalt_pavers(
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
    game.asphalt_paver_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.asphalt_pavers.is_empty(), "every asphalt paver must head in");
    assert!(game.asphalt_paver_dirs.is_empty(), "headings go with them");
    assert!(game.asphalt_paver_asphalt_mats.is_empty(), "the site is cleared");
    assert_eq!(game.asphalt_paver_asphalt_mat_ttls.len(), 0);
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
    assert_eq!(game.asphalt_paver_plant_runs, 2);
    assert_eq!(game.asphalt_paver_paused, 0);
}

#[test]
fn test_asphalt_paver_eating_food_triggers_the_screed_stop_and_clears_asphalt_mats() {
    let mut game = asphalt_paver_game(30, 30);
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
    place_asphalt_pavers(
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
    assert_eq!(game.asphalt_paver_screed_stops, 1, "eating food must trigger the screed stop");
    assert_eq!(game.asphalt_paver_paused, Game::ASPHALT_PAVER_SCREED_STOP_TICKS);
    assert!(game.asphalt_paver_asphalt_mats.is_empty(), "the screed stop clears the asphalt mats away");
    assert_eq!(game.asphalt_paver_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::ASPHALT_PAVER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.asphalt_pavers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused asphalt pavers do not drive"
    );
    assert!(game.asphalt_paver_asphalt_mats.is_empty(), "paused asphalt pavers do not drop asphalt mats");
    assert_eq!(game.asphalt_paver_paused, Game::ASPHALT_PAVER_SCREED_STOP_TICKS - 1);
}

#[test]
fn test_asphalt_paver_asphalt_mats_expire_while_paused() {
    let mut game = asphalt_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_asphalt_pavers(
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
    game.asphalt_paver_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.asphalt_paver_asphalt_mats.is_empty(), "asphalt mats expire even while paused");
    assert_eq!(game.asphalt_paver_asphalt_mat_expiries, 1);
    assert_eq!(game.asphalt_paver_paused, 4);
}

#[test]
fn test_asphalt_paver_bot_never_enters_an_asphalt_paver_or_asphalt_mat() {
    let mut game = asphalt_paver_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.asphalt_pavers.contains(&head),
                "the autopilot must never stand on an asphalt paver (head: {head:?})"
            );
            assert!(
                !game.asphalt_paver_asphalt_mats.contains(&head),
                "the autopilot must never stand on an asphalt mat (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects asphalt paver and asphalt-mat cells outright.
    let asphalt_paver = Point {
        x: 5,
        y: 5,
    };
    let asphalt_mat_cell = Point {
        x: 6,
        y: 5,
    };
    place_asphalt_pavers(
        &mut game,
        &[(asphalt_paver, Direction::Right)],
        &[(asphalt_mat_cell, Game::ASPHALT_PAVER_ASPHALT_MAT_TTL)],
    );
    assert!(
        !game.is_safe_final_p(asphalt_paver, 0, 0),
        "is_safe_final_p must reject an asphalt paver cell"
    );
    assert!(
        !game.is_safe_final_p(asphalt_mat_cell, 0, 0),
        "is_safe_final_p must reject an asphalt-mat cell"
    );
}

#[test]
fn test_asphalt_paver_persists_through_history_rewind() {
    let mut game = asphalt_paver_game(30, 30);
    place_asphalt_pavers(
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
    game.asphalt_paver_drives = 7;
    game.asphalt_paver_turns = 3;
    game.asphalt_paver_spawns = 5;
    game.asphalt_paver_drops = 2;
    game.asphalt_paver_asphalt_mat_expiries = 1;
    game.asphalt_paver_screed_stops = 4;
    game.asphalt_paver_paused = 9;
    game.asphalt_paver_plant_runs = 6;
    game.asphalt_paver_clears = 8;
    game.save_history_state();
    place_asphalt_pavers(&mut game, &[], &[]);
    game.asphalt_paver_drives = 0;
    game.asphalt_paver_turns = 0;
    game.asphalt_paver_spawns = 0;
    game.asphalt_paver_drops = 0;
    game.asphalt_paver_asphalt_mat_expiries = 0;
    game.asphalt_paver_screed_stops = 0;
    game.asphalt_paver_paused = 0;
    game.asphalt_paver_plant_runs = 0;
    game.asphalt_paver_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.asphalt_pavers,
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
    assert_eq!(game.asphalt_paver_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.asphalt_paver_asphalt_mats,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.asphalt_paver_asphalt_mat_ttls, vec![42]);
    assert_eq!(game.asphalt_paver_drives, 7);
    assert_eq!(game.asphalt_paver_turns, 3);
    assert_eq!(game.asphalt_paver_spawns, 5);
    assert_eq!(game.asphalt_paver_drops, 2);
    assert_eq!(game.asphalt_paver_asphalt_mat_expiries, 1);
    assert_eq!(game.asphalt_paver_screed_stops, 4);
    assert_eq!(game.asphalt_paver_paused, 9);
    assert_eq!(game.asphalt_paver_plant_runs, 6);
    assert_eq!(game.asphalt_paver_clears, 8);
}
