use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn backhoe_loader_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::BackhoeLoader;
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

fn place_backhoe_loaders(
    game: &mut Game,
    backhoe_loaders: &[(Point, Direction)],
    spoil_heaps: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.backhoe_loaders = backhoe_loaders.iter().map(|(p, _)| *p).collect();
    game.backhoe_loader_dirs = backhoe_loaders.iter().map(|(_, d)| *d).collect();
    game.backhoe_loader_spoil_heaps = spoil_heaps.iter().map(|(p, _)| *p).collect();
    game.backhoe_loader_spoil_heap_ttls = spoil_heaps.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in backhoe_loaders {
        game.obstacles.insert(*p);
    }
    for (p, _) in spoil_heaps {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_backhoe_loader_reset_seeds_backhoe_loaders_fairly() {
    let game = backhoe_loader_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.backhoe_loaders.len(), 2, "reset must seed two backhoe_loaders");
    assert_eq!(game.backhoe_loader_dirs.len(), 2);
    assert!(game.backhoe_loader_spoil_heaps.is_empty(), "the site starts spoil-heap-free");
    assert_eq!(game.backhoe_loader_spawns, 2);
    assert_eq!(game.backhoe_loader_drives, 0);
    assert_eq!(game.backhoe_loader_turns, 0);
    assert_eq!(game.backhoe_loader_drops, 0);
    assert_eq!(game.backhoe_loader_spoil_heap_expiries, 0);
    assert_eq!(game.backhoe_loader_boom_stops, 0);
    assert_eq!(game.backhoe_loader_paused, 0);
    assert_eq!(game.backhoe_loader_trenching_runs, 0);
    assert_eq!(game.backhoe_loader_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for backhoe_loader in &game.backhoe_loaders {
        assert!(
            game.obstacles.contains(backhoe_loader),
            "a backhoe loader must be mirrored into obstacles: {backhoe_loader:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(backhoe_loader),
            "a backhoe loader must never sit on the snake: {backhoe_loader:?}"
        );
        assert_ne!(*backhoe_loader, game.food, "a backhoe loader must never sit on the food");
        assert!(
            backhoe_loader
                .x
                .abs_diff(spawn.x)
                .saturating_add(backhoe_loader.y.abs_diff(spawn.y))
                >= 6,
            "a seeded backhoe loader must keep its distance from the spawn: {backhoe_loader:?}"
        );
    }
}

#[test]
fn test_backhoe_loader_drives_in_its_heading() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(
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

    game.tick_counter = Game::BACKHOE_LOADER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.backhoe_loaders[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.backhoe_loader_dirs[0], Direction::Right);
    assert_eq!(game.backhoe_loader_drives, 1);
    assert_eq!(game.backhoe_loader_turns, 0);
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
fn test_backhoe_loader_blocked_turns_clockwise() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(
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

    game.tick_counter = Game::BACKHOE_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.backhoe_loaders[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked backhoe loader turns clockwise and drives that way"
    );
    assert_eq!(game.backhoe_loader_dirs[0], Direction::Down);
    assert_eq!(game.backhoe_loader_drives, 1);
    assert_eq!(game.backhoe_loader_turns, 1);
}

#[test]
fn test_backhoe_loader_boxed_in_turns_clockwise_in_place() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(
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

    game.tick_counter = Game::BACKHOE_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.backhoe_loaders[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.backhoe_loader_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.backhoe_loader_drives, 0);
    assert_eq!(game.backhoe_loader_turns, 1);
}

#[test]
fn test_backhoe_loader_never_drives_onto_the_next_head_cell() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_backhoe_loaders(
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

    game.tick_counter = Game::BACKHOE_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.backhoe_loaders[0],
        Point {
            x: 22,
            y: 19
        },
        "a backhoe loader must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.backhoe_loader_dirs[0], Direction::Up);
    assert_eq!(game.backhoe_loader_turns, 1);
}

#[test]
fn test_backhoe_loader_drops_a_spoil_heap_behind_itself() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(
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

    game.tick_counter = Game::BACKHOE_LOADER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.backhoe_loaders[0],
        Point {
            x: 10,
            y: 10
        },
        "the backhoe loader does not drive on the drop tick"
    );
    assert_eq!(
        game.backhoe_loader_spoil_heaps,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a spoil heap behind itself"
    );
    assert_eq!(game.backhoe_loader_spoil_heap_ttls, vec![Game::BACKHOE_LOADER_SPOIL_HEAP_TTL]);
    assert_eq!(game.backhoe_loader_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a spoil heap must be mirrored into obstacles"
    );
}

#[test]
fn test_backhoe_loader_spoil_heaps_expire_and_leave_obstacles() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(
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
        game.backhoe_loader_spoil_heaps,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent spoil heap expires away, the fresh one stays"
    );
    assert_eq!(game.backhoe_loader_spoil_heap_ttls, vec![4], "spoil heaps expire every tick");
    assert_eq!(game.backhoe_loader_spoil_heap_expiries, 1);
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
fn test_backhoe_loader_spoil_heaps_stay_capped() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 spoil heap cap is clamp(900/80, 8, 16) = 11.
    let spoil_heaps: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::BACKHOE_LOADER_SPOIL_HEAP_TTL,
            )
        })
        .collect();
    place_backhoe_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &spoil_heaps,
    );

    game.tick_counter = Game::BACKHOE_LOADER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.backhoe_loader_spoil_heaps.len(), 11, "spoil heaps must stay capped");
    assert_eq!(game.backhoe_loader_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_backhoe_loader_entering_a_backhoe_loader_kills() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_backhoe_loaders(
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
        "entering a backhoe loader must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_backhoe_loader_entering_a_spoil_heap_kills() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_backhoe_loaders(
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
            Game::BACKHOE_LOADER_SPOIL_HEAP_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a spoil heap must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_backhoe_loader_arrivals_come_up_to_the_cap() {
    let mut game = backhoe_loader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(&mut game, &[], &[]);
    game.backhoe_loader_spawns = 0;

    game.tick_counter = Game::BACKHOE_LOADER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.backhoe_loaders.len(), 1, "a fresh backhoe loader must roll in");
    assert_eq!(game.backhoe_loader_spawns, 1);
    assert!(game.obstacles.contains(&game.backhoe_loaders[0]));

    // At the cap (40x40 -> 6) no further backhoe loader arrives.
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
    place_backhoe_loaders(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::BACKHOE_LOADER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.backhoe_loaders.len(), 6, "backhoe_loaders must stay capped");
    assert_eq!(game.backhoe_loader_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_backhoe_loader_tick_200_of_cycle_is_trenching_run() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_backhoe_loaders(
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
    game.backhoe_loader_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.backhoe_loaders.is_empty(), "every backhoe loader must head in");
    assert!(game.backhoe_loader_dirs.is_empty(), "headings go with them");
    assert!(game.backhoe_loader_spoil_heaps.is_empty(), "the site is cleared");
    assert_eq!(game.backhoe_loader_spoil_heap_ttls.len(), 0);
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
    assert_eq!(game.backhoe_loader_trenching_runs, 2);
    assert_eq!(game.backhoe_loader_paused, 0);
}

#[test]
fn test_backhoe_loader_eating_food_triggers_the_boom_stop_and_clears_spoil_heaps() {
    let mut game = backhoe_loader_game(30, 30);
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
    place_backhoe_loaders(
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
    assert_eq!(game.backhoe_loader_boom_stops, 1, "eating food must trigger the boom stop");
    assert_eq!(game.backhoe_loader_paused, Game::BACKHOE_LOADER_BOOM_STOP_TICKS);
    assert!(game.backhoe_loader_spoil_heaps.is_empty(), "the boom stop clears the spoil heaps away");
    assert_eq!(game.backhoe_loader_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::BACKHOE_LOADER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.backhoe_loaders[0],
        Point {
            x: 20,
            y: 20
        },
        "paused backhoe loaders do not drive"
    );
    assert!(game.backhoe_loader_spoil_heaps.is_empty(), "paused backhoe loaders do not drop spoil heaps");
    assert_eq!(game.backhoe_loader_paused, Game::BACKHOE_LOADER_BOOM_STOP_TICKS - 1);
}

#[test]
fn test_backhoe_loader_spoil_heaps_expire_while_paused() {
    let mut game = backhoe_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_backhoe_loaders(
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
    game.backhoe_loader_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.backhoe_loader_spoil_heaps.is_empty(), "spoil heaps expire even while paused");
    assert_eq!(game.backhoe_loader_spoil_heap_expiries, 1);
    assert_eq!(game.backhoe_loader_paused, 4);
}

#[test]
fn test_backhoe_loader_bot_never_enters_a_backhoe_loader_or_spoil_heap() {
    let mut game = backhoe_loader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.backhoe_loaders.contains(&head),
                "the autopilot must never stand on a backhoe loader (head: {head:?})"
            );
            assert!(
                !game.backhoe_loader_spoil_heaps.contains(&head),
                "the autopilot must never stand on a spoil heap (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects backhoe loader and spoil-heap cells outright.
    let backhoe_loader = Point {
        x: 5,
        y: 5,
    };
    let spoil_heap_cell = Point {
        x: 6,
        y: 5,
    };
    place_backhoe_loaders(
        &mut game,
        &[(backhoe_loader, Direction::Right)],
        &[(spoil_heap_cell, Game::BACKHOE_LOADER_SPOIL_HEAP_TTL)],
    );
    assert!(
        !game.is_safe_final_p(backhoe_loader, 0, 0),
        "is_safe_final_p must reject a backhoe loader cell"
    );
    assert!(
        !game.is_safe_final_p(spoil_heap_cell, 0, 0),
        "is_safe_final_p must reject a spoil-heap cell"
    );
}

#[test]
fn test_backhoe_loader_persists_through_history_rewind() {
    let mut game = backhoe_loader_game(30, 30);
    place_backhoe_loaders(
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
    game.backhoe_loader_drives = 7;
    game.backhoe_loader_turns = 3;
    game.backhoe_loader_spawns = 5;
    game.backhoe_loader_drops = 2;
    game.backhoe_loader_spoil_heap_expiries = 1;
    game.backhoe_loader_boom_stops = 4;
    game.backhoe_loader_paused = 9;
    game.backhoe_loader_trenching_runs = 6;
    game.backhoe_loader_clears = 8;
    game.save_history_state();
    place_backhoe_loaders(&mut game, &[], &[]);
    game.backhoe_loader_drives = 0;
    game.backhoe_loader_turns = 0;
    game.backhoe_loader_spawns = 0;
    game.backhoe_loader_drops = 0;
    game.backhoe_loader_spoil_heap_expiries = 0;
    game.backhoe_loader_boom_stops = 0;
    game.backhoe_loader_paused = 0;
    game.backhoe_loader_trenching_runs = 0;
    game.backhoe_loader_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.backhoe_loaders,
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
    assert_eq!(game.backhoe_loader_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.backhoe_loader_spoil_heaps,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.backhoe_loader_spoil_heap_ttls, vec![42]);
    assert_eq!(game.backhoe_loader_drives, 7);
    assert_eq!(game.backhoe_loader_turns, 3);
    assert_eq!(game.backhoe_loader_spawns, 5);
    assert_eq!(game.backhoe_loader_drops, 2);
    assert_eq!(game.backhoe_loader_spoil_heap_expiries, 1);
    assert_eq!(game.backhoe_loader_boom_stops, 4);
    assert_eq!(game.backhoe_loader_paused, 9);
    assert_eq!(game.backhoe_loader_trenching_runs, 6);
    assert_eq!(game.backhoe_loader_clears, 8);
}
