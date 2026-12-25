use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn skid_steer_loader_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::SkidSteerLoader;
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

fn place_skid_steer_loaders(
    game: &mut Game,
    skid_steer_loaders: &[(Point, Direction)],
    topsoil_piles: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.skid_steer_loaders = skid_steer_loaders.iter().map(|(p, _)| *p).collect();
    game.skid_steer_loader_dirs = skid_steer_loaders.iter().map(|(_, d)| *d).collect();
    game.skid_steer_loader_topsoil_piles = topsoil_piles.iter().map(|(p, _)| *p).collect();
    game.skid_steer_loader_topsoil_pile_ttls = topsoil_piles.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in skid_steer_loaders {
        game.obstacles.insert(*p);
    }
    for (p, _) in topsoil_piles {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_skid_steer_loader_reset_seeds_skid_steer_loaders_fairly() {
    let game = skid_steer_loader_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.skid_steer_loaders.len(), 2, "reset must seed two skid_steer_loaders");
    assert_eq!(game.skid_steer_loader_dirs.len(), 2);
    assert!(game.skid_steer_loader_topsoil_piles.is_empty(), "the site starts topsoil-pile-free");
    assert_eq!(game.skid_steer_loader_spawns, 2);
    assert_eq!(game.skid_steer_loader_drives, 0);
    assert_eq!(game.skid_steer_loader_turns, 0);
    assert_eq!(game.skid_steer_loader_drops, 0);
    assert_eq!(game.skid_steer_loader_topsoil_pile_expiries, 0);
    assert_eq!(game.skid_steer_loader_arm_stops, 0);
    assert_eq!(game.skid_steer_loader_paused, 0);
    assert_eq!(game.skid_steer_loader_landscaping_runs, 0);
    assert_eq!(game.skid_steer_loader_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for skid_steer_loader in &game.skid_steer_loaders {
        assert!(
            game.obstacles.contains(skid_steer_loader),
            "a skid steer loader must be mirrored into obstacles: {skid_steer_loader:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(skid_steer_loader),
            "a skid steer loader must never sit on the snake: {skid_steer_loader:?}"
        );
        assert_ne!(*skid_steer_loader, game.food, "a skid steer loader must never sit on the food");
        assert!(
            skid_steer_loader
                .x
                .abs_diff(spawn.x)
                .saturating_add(skid_steer_loader.y.abs_diff(spawn.y))
                >= 6,
            "a seeded skid steer loader must keep its distance from the spawn: {skid_steer_loader:?}"
        );
    }
}

#[test]
fn test_skid_steer_loader_drives_in_its_heading() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(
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

    game.tick_counter = Game::SKID_STEER_LOADER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.skid_steer_loaders[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.skid_steer_loader_dirs[0], Direction::Right);
    assert_eq!(game.skid_steer_loader_drives, 1);
    assert_eq!(game.skid_steer_loader_turns, 0);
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
fn test_skid_steer_loader_blocked_turns_counter_clockwise() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(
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

    game.tick_counter = Game::SKID_STEER_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.skid_steer_loaders[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked skid steer loader turns counter-clockwise and drives that way"
    );
    assert_eq!(game.skid_steer_loader_dirs[0], Direction::Up);
    assert_eq!(game.skid_steer_loader_drives, 1);
    assert_eq!(game.skid_steer_loader_turns, 1);
}

#[test]
fn test_skid_steer_loader_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(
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

    game.tick_counter = Game::SKID_STEER_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.skid_steer_loaders[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.skid_steer_loader_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.skid_steer_loader_drives, 0);
    assert_eq!(game.skid_steer_loader_turns, 1);
}

#[test]
fn test_skid_steer_loader_never_drives_onto_the_next_head_cell() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_skid_steer_loaders(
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

    game.tick_counter = Game::SKID_STEER_LOADER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.skid_steer_loaders[0],
        Point {
            x: 22,
            y: 21
        },
        "a skid steer loader must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.skid_steer_loader_dirs[0], Direction::Down);
    assert_eq!(game.skid_steer_loader_turns, 1);
}

#[test]
fn test_skid_steer_loader_drops_a_topsoil_pile_behind_itself() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(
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

    game.tick_counter = Game::SKID_STEER_LOADER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.skid_steer_loaders[0],
        Point {
            x: 10,
            y: 10
        },
        "the skid steer loader does not drive on the drop tick"
    );
    assert_eq!(
        game.skid_steer_loader_topsoil_piles,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a topsoil pile behind itself"
    );
    assert_eq!(game.skid_steer_loader_topsoil_pile_ttls, vec![Game::SKID_STEER_LOADER_TOPSOIL_PILE_TTL]);
    assert_eq!(game.skid_steer_loader_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a topsoil pile must be mirrored into obstacles"
    );
}

#[test]
fn test_skid_steer_loader_topsoil_piles_expire_and_leave_obstacles() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(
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
        game.skid_steer_loader_topsoil_piles,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent topsoil pile expires away, the fresh one stays"
    );
    assert_eq!(game.skid_steer_loader_topsoil_pile_ttls, vec![4], "topsoil piles expire every tick");
    assert_eq!(game.skid_steer_loader_topsoil_pile_expiries, 1);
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
fn test_skid_steer_loader_topsoil_piles_stay_capped() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 topsoil pile cap is clamp(900/80, 8, 16) = 11.
    let topsoil_piles: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::SKID_STEER_LOADER_TOPSOIL_PILE_TTL,
            )
        })
        .collect();
    place_skid_steer_loaders(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &topsoil_piles,
    );

    game.tick_counter = Game::SKID_STEER_LOADER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.skid_steer_loader_topsoil_piles.len(), 11, "topsoil piles must stay capped");
    assert_eq!(game.skid_steer_loader_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_skid_steer_loader_entering_a_skid_steer_loader_kills() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_skid_steer_loaders(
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
        "entering a skid steer loader must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_skid_steer_loader_entering_a_topsoil_pile_kills() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_skid_steer_loaders(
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
            Game::SKID_STEER_LOADER_TOPSOIL_PILE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a topsoil pile must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_skid_steer_loader_arrivals_come_up_to_the_cap() {
    let mut game = skid_steer_loader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(&mut game, &[], &[]);
    game.skid_steer_loader_spawns = 0;

    game.tick_counter = Game::SKID_STEER_LOADER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.skid_steer_loaders.len(), 1, "a fresh skid steer loader must roll in");
    assert_eq!(game.skid_steer_loader_spawns, 1);
    assert!(game.obstacles.contains(&game.skid_steer_loaders[0]));

    // At the cap (40x40 -> 6) no further skid steer loader arrives.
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
    place_skid_steer_loaders(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::SKID_STEER_LOADER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.skid_steer_loaders.len(), 6, "skid_steer_loaders must stay capped");
    assert_eq!(game.skid_steer_loader_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_skid_steer_loader_tick_200_of_cycle_is_landscaping_run() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_skid_steer_loaders(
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
    game.skid_steer_loader_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.skid_steer_loaders.is_empty(), "every skid steer loader must head in");
    assert!(game.skid_steer_loader_dirs.is_empty(), "headings go with them");
    assert!(game.skid_steer_loader_topsoil_piles.is_empty(), "the site is cleared");
    assert_eq!(game.skid_steer_loader_topsoil_pile_ttls.len(), 0);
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
    assert_eq!(game.skid_steer_loader_landscaping_runs, 2);
    assert_eq!(game.skid_steer_loader_paused, 0);
}

#[test]
fn test_skid_steer_loader_eating_food_triggers_the_arm_stop_and_clears_topsoil_piles() {
    let mut game = skid_steer_loader_game(30, 30);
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
    place_skid_steer_loaders(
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
    assert_eq!(game.skid_steer_loader_arm_stops, 1, "eating food must trigger the arm stop");
    assert_eq!(game.skid_steer_loader_paused, Game::SKID_STEER_LOADER_ARM_STOP_TICKS);
    assert!(game.skid_steer_loader_topsoil_piles.is_empty(), "the arm stop clears the topsoil piles away");
    assert_eq!(game.skid_steer_loader_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::SKID_STEER_LOADER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.skid_steer_loaders[0],
        Point {
            x: 20,
            y: 20
        },
        "paused skid steer loaders do not drive"
    );
    assert!(game.skid_steer_loader_topsoil_piles.is_empty(), "paused skid steer loaders do not drop topsoil piles");
    assert_eq!(game.skid_steer_loader_paused, Game::SKID_STEER_LOADER_ARM_STOP_TICKS - 1);
}

#[test]
fn test_skid_steer_loader_topsoil_piles_expire_while_paused() {
    let mut game = skid_steer_loader_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_skid_steer_loaders(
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
    game.skid_steer_loader_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.skid_steer_loader_topsoil_piles.is_empty(), "topsoil piles expire even while paused");
    assert_eq!(game.skid_steer_loader_topsoil_pile_expiries, 1);
    assert_eq!(game.skid_steer_loader_paused, 4);
}

#[test]
fn test_skid_steer_loader_bot_never_enters_a_skid_steer_loader_or_topsoil_pile() {
    let mut game = skid_steer_loader_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.skid_steer_loaders.contains(&head),
                "the autopilot must never stand on a skid steer loader (head: {head:?})"
            );
            assert!(
                !game.skid_steer_loader_topsoil_piles.contains(&head),
                "the autopilot must never stand on a topsoil pile (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects skid steer loader and topsoil-pile cells outright.
    let skid_steer_loader = Point {
        x: 5,
        y: 5,
    };
    let topsoil_pile_cell = Point {
        x: 6,
        y: 5,
    };
    place_skid_steer_loaders(
        &mut game,
        &[(skid_steer_loader, Direction::Right)],
        &[(topsoil_pile_cell, Game::SKID_STEER_LOADER_TOPSOIL_PILE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(skid_steer_loader, 0, 0),
        "is_safe_final_p must reject a skid steer loader cell"
    );
    assert!(
        !game.is_safe_final_p(topsoil_pile_cell, 0, 0),
        "is_safe_final_p must reject a topsoil-pile cell"
    );
}

#[test]
fn test_skid_steer_loader_persists_through_history_rewind() {
    let mut game = skid_steer_loader_game(30, 30);
    place_skid_steer_loaders(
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
    game.skid_steer_loader_drives = 7;
    game.skid_steer_loader_turns = 3;
    game.skid_steer_loader_spawns = 5;
    game.skid_steer_loader_drops = 2;
    game.skid_steer_loader_topsoil_pile_expiries = 1;
    game.skid_steer_loader_arm_stops = 4;
    game.skid_steer_loader_paused = 9;
    game.skid_steer_loader_landscaping_runs = 6;
    game.skid_steer_loader_clears = 8;
    game.save_history_state();
    place_skid_steer_loaders(&mut game, &[], &[]);
    game.skid_steer_loader_drives = 0;
    game.skid_steer_loader_turns = 0;
    game.skid_steer_loader_spawns = 0;
    game.skid_steer_loader_drops = 0;
    game.skid_steer_loader_topsoil_pile_expiries = 0;
    game.skid_steer_loader_arm_stops = 0;
    game.skid_steer_loader_paused = 0;
    game.skid_steer_loader_landscaping_runs = 0;
    game.skid_steer_loader_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.skid_steer_loaders,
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
    assert_eq!(game.skid_steer_loader_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.skid_steer_loader_topsoil_piles,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.skid_steer_loader_topsoil_pile_ttls, vec![42]);
    assert_eq!(game.skid_steer_loader_drives, 7);
    assert_eq!(game.skid_steer_loader_turns, 3);
    assert_eq!(game.skid_steer_loader_spawns, 5);
    assert_eq!(game.skid_steer_loader_drops, 2);
    assert_eq!(game.skid_steer_loader_topsoil_pile_expiries, 1);
    assert_eq!(game.skid_steer_loader_arm_stops, 4);
    assert_eq!(game.skid_steer_loader_paused, 9);
    assert_eq!(game.skid_steer_loader_landscaping_runs, 6);
    assert_eq!(game.skid_steer_loader_clears, 8);
}
