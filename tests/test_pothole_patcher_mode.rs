use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn pothole_patcher_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::PotholePatcher;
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

fn place_pothole_patchers(
    game: &mut Game,
    pothole_patchers: &[(Point, Direction)],
    asphalt_patches: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.pothole_patchers = pothole_patchers.iter().map(|(p, _)| *p).collect();
    game.pothole_patcher_dirs = pothole_patchers.iter().map(|(_, d)| *d).collect();
    game.pothole_patcher_asphalt_patches = asphalt_patches.iter().map(|(p, _)| *p).collect();
    game.pothole_patcher_asphalt_patch_ttls = asphalt_patches.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in pothole_patchers {
        game.obstacles.insert(*p);
    }
    for (p, _) in asphalt_patches {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_pothole_patcher_reset_seeds_pothole_patchers_fairly() {
    let game = pothole_patcher_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.pothole_patchers.len(), 2, "reset must seed two pothole patchers");
    assert_eq!(game.pothole_patcher_dirs.len(), 2);
    assert!(game.pothole_patcher_asphalt_patches.is_empty(), "the site starts rail-section-free");
    assert_eq!(game.pothole_patcher_spawns, 2);
    assert_eq!(game.pothole_patcher_drives, 0);
    assert_eq!(game.pothole_patcher_turns, 0);
    assert_eq!(game.pothole_patcher_drops, 0);
    assert_eq!(game.pothole_patcher_asphalt_patch_expiries, 0);
    assert_eq!(game.pothole_patcher_tamp_stops, 0);
    assert_eq!(game.pothole_patcher_paused, 0);
    assert_eq!(game.pothole_patcher_patching_runs, 0);
    assert_eq!(game.pothole_patcher_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for pothole_patcher in &game.pothole_patchers {
        assert!(
            game.obstacles.contains(pothole_patcher),
            "a pothole patcher must be mirrored into obstacles: {pothole_patcher:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(pothole_patcher),
            "a pothole patcher must never sit on the snake: {pothole_patcher:?}"
        );
        assert_ne!(*pothole_patcher, game.food, "a pothole patcher must never sit on the food");
        assert!(
            pothole_patcher
                .x
                .abs_diff(spawn.x)
                .saturating_add(pothole_patcher.y.abs_diff(spawn.y))
                >= 6,
            "a seeded pothole patcher must keep its distance from the spawn: {pothole_patcher:?}"
        );
    }
}

#[test]
fn test_pothole_patcher_drives_in_its_heading() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(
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

    game.tick_counter = Game::POTHOLE_PATCHER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.pothole_patchers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.pothole_patcher_dirs[0], Direction::Right);
    assert_eq!(game.pothole_patcher_drives, 1);
    assert_eq!(game.pothole_patcher_turns, 0);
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
fn test_pothole_patcher_blocked_turns_counter_clockwise() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(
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

    game.tick_counter = Game::POTHOLE_PATCHER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.pothole_patchers[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked pothole patcher turns counter-clockwise and drives that way"
    );
    assert_eq!(game.pothole_patcher_dirs[0], Direction::Up);
    assert_eq!(game.pothole_patcher_drives, 1);
    assert_eq!(game.pothole_patcher_turns, 1);
}

#[test]
fn test_pothole_patcher_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(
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

    game.tick_counter = Game::POTHOLE_PATCHER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.pothole_patchers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.pothole_patcher_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.pothole_patcher_drives, 0);
    assert_eq!(game.pothole_patcher_turns, 1);
}

#[test]
fn test_pothole_patcher_never_drives_onto_the_next_head_cell() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_pothole_patchers(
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

    game.tick_counter = Game::POTHOLE_PATCHER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.pothole_patchers[0],
        Point {
            x: 22,
            y: 21
        },
        "a pothole patcher must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.pothole_patcher_dirs[0], Direction::Down);
    assert_eq!(game.pothole_patcher_turns, 1);
}

#[test]
fn test_pothole_patcher_drops_a_asphalt_patch_behind_itself() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(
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

    game.tick_counter = Game::POTHOLE_PATCHER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.pothole_patchers[0],
        Point {
            x: 10,
            y: 10
        },
        "the pothole patcher does not drive on the drop tick"
    );
    assert_eq!(
        game.pothole_patcher_asphalt_patches,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a asphalt patch behind itself"
    );
    assert_eq!(game.pothole_patcher_asphalt_patch_ttls, vec![Game::POTHOLE_PATCHER_ASPHALT_PATCH_TTL]);
    assert_eq!(game.pothole_patcher_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a asphalt patch must be mirrored into obstacles"
    );
}

#[test]
fn test_pothole_patcher_asphalt_patches_expire_and_leave_obstacles() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(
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
        game.pothole_patcher_asphalt_patches,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent asphalt patch expires away, the fresh one stays"
    );
    assert_eq!(game.pothole_patcher_asphalt_patch_ttls, vec![4], "asphalt patches expire every tick");
    assert_eq!(game.pothole_patcher_asphalt_patch_expiries, 1);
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
fn test_pothole_patcher_asphalt_patches_stay_capped() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 asphalt patch cap is clamp(900/80, 8, 16) = 11.
    let asphalt_patches: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::POTHOLE_PATCHER_ASPHALT_PATCH_TTL,
            )
        })
        .collect();
    place_pothole_patchers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &asphalt_patches,
    );

    game.tick_counter = Game::POTHOLE_PATCHER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.pothole_patcher_asphalt_patches.len(), 11, "asphalt patches must stay capped");
    assert_eq!(game.pothole_patcher_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_pothole_patcher_entering_a_pothole_patcher_kills() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_pothole_patchers(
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
        "entering a pothole patcher must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_pothole_patcher_entering_a_asphalt_patch_kills() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_pothole_patchers(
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
            Game::POTHOLE_PATCHER_ASPHALT_PATCH_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a asphalt patch must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_pothole_patcher_arrivals_come_up_to_the_cap() {
    let mut game = pothole_patcher_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(&mut game, &[], &[]);
    game.pothole_patcher_spawns = 0;

    game.tick_counter = Game::POTHOLE_PATCHER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.pothole_patchers.len(), 1, "a fresh pothole patcher must roll in");
    assert_eq!(game.pothole_patcher_spawns, 1);
    assert!(game.obstacles.contains(&game.pothole_patchers[0]));

    // At the cap (40x40 -> 6) no further pothole patcher arrives.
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
    place_pothole_patchers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::POTHOLE_PATCHER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.pothole_patchers.len(), 6, "pothole patchers must stay capped");
    assert_eq!(game.pothole_patcher_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_pothole_patcher_tick_200_of_cycle_is_patching_run() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_pothole_patchers(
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
    game.pothole_patcher_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.pothole_patchers.is_empty(), "every pothole patcher must head in");
    assert!(game.pothole_patcher_dirs.is_empty(), "headings go with them");
    assert!(game.pothole_patcher_asphalt_patches.is_empty(), "the site is cleared");
    assert_eq!(game.pothole_patcher_asphalt_patch_ttls.len(), 0);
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
    assert_eq!(game.pothole_patcher_patching_runs, 2);
    assert_eq!(game.pothole_patcher_paused, 0);
}

#[test]
fn test_pothole_patcher_eating_food_triggers_the_post_stop_and_clears_asphalt_patches() {
    let mut game = pothole_patcher_game(30, 30);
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
    place_pothole_patchers(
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
    assert_eq!(game.pothole_patcher_tamp_stops, 1, "eating food must trigger the tamp stop");
    assert_eq!(game.pothole_patcher_paused, Game::POTHOLE_PATCHER_TAMP_STOP_TICKS);
    assert!(game.pothole_patcher_asphalt_patches.is_empty(), "the tamp stop clears the asphalt patches away");
    assert_eq!(game.pothole_patcher_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::POTHOLE_PATCHER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.pothole_patchers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused pothole patchers do not drive"
    );
    assert!(game.pothole_patcher_asphalt_patches.is_empty(), "paused pothole patchers do not drive asphalt patches");
    assert_eq!(game.pothole_patcher_paused, Game::POTHOLE_PATCHER_TAMP_STOP_TICKS - 1);
}

#[test]
fn test_pothole_patcher_asphalt_patches_expire_while_paused() {
    let mut game = pothole_patcher_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_pothole_patchers(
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
    game.pothole_patcher_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.pothole_patcher_asphalt_patches.is_empty(), "asphalt patches expire even while paused");
    assert_eq!(game.pothole_patcher_asphalt_patch_expiries, 1);
    assert_eq!(game.pothole_patcher_paused, 4);
}

#[test]
fn test_pothole_patcher_bot_never_enters_a_pothole_patcher_or_asphalt_patch() {
    let mut game = pothole_patcher_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.pothole_patchers.contains(&head),
                "the autopilot must never stand on a pothole patcher (head: {head:?})"
            );
            assert!(
                !game.pothole_patcher_asphalt_patches.contains(&head),
                "the autopilot must never stand on a asphalt patch (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects pothole patcher and asphalt patch cells outright.
    let pothole_patcher = Point {
        x: 5,
        y: 5,
    };
    let asphalt_patch_cell = Point {
        x: 6,
        y: 5,
    };
    place_pothole_patchers(
        &mut game,
        &[(pothole_patcher, Direction::Right)],
        &[(asphalt_patch_cell, Game::POTHOLE_PATCHER_ASPHALT_PATCH_TTL)],
    );
    assert!(
        !game.is_safe_final_p(pothole_patcher, 0, 0),
        "is_safe_final_p must reject a pothole patcher cell"
    );
    assert!(
        !game.is_safe_final_p(asphalt_patch_cell, 0, 0),
        "is_safe_final_p must reject a asphalt patch cell"
    );
}

#[test]
fn test_pothole_patcher_persists_through_history_rewind() {
    let mut game = pothole_patcher_game(30, 30);
    place_pothole_patchers(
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
    game.pothole_patcher_drives = 7;
    game.pothole_patcher_turns = 3;
    game.pothole_patcher_spawns = 5;
    game.pothole_patcher_drops = 2;
    game.pothole_patcher_asphalt_patch_expiries = 1;
    game.pothole_patcher_tamp_stops = 4;
    game.pothole_patcher_paused = 9;
    game.pothole_patcher_patching_runs = 6;
    game.pothole_patcher_clears = 8;
    game.save_history_state();
    place_pothole_patchers(&mut game, &[], &[]);
    game.pothole_patcher_drives = 0;
    game.pothole_patcher_turns = 0;
    game.pothole_patcher_spawns = 0;
    game.pothole_patcher_drops = 0;
    game.pothole_patcher_asphalt_patch_expiries = 0;
    game.pothole_patcher_tamp_stops = 0;
    game.pothole_patcher_paused = 0;
    game.pothole_patcher_patching_runs = 0;
    game.pothole_patcher_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.pothole_patchers,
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
    assert_eq!(game.pothole_patcher_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.pothole_patcher_asphalt_patches,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.pothole_patcher_asphalt_patch_ttls, vec![42]);
    assert_eq!(game.pothole_patcher_drives, 7);
    assert_eq!(game.pothole_patcher_turns, 3);
    assert_eq!(game.pothole_patcher_spawns, 5);
    assert_eq!(game.pothole_patcher_drops, 2);
    assert_eq!(game.pothole_patcher_asphalt_patch_expiries, 1);
    assert_eq!(game.pothole_patcher_tamp_stops, 4);
    assert_eq!(game.pothole_patcher_paused, 9);
    assert_eq!(game.pothole_patcher_patching_runs, 6);
    assert_eq!(game.pothole_patcher_clears, 8);
}
