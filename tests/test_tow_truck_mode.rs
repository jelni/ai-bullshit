use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn tow_truck_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::TowTruck;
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

fn place_tow_trucks(
    game: &mut Game,
    tow_trucks: &[(Point, Direction)],
    hooks: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.tow_trucks = tow_trucks.iter().map(|(p, _)| *p).collect();
    game.tow_truck_dirs = tow_trucks.iter().map(|(_, d)| *d).collect();
    game.tow_truck_hooks = hooks.iter().map(|(p, _)| *p).collect();
    game.tow_truck_hook_ttls = hooks.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in tow_trucks {
        game.obstacles.insert(*p);
    }
    for (p, _) in hooks {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_tow_truck_reset_seeds_tow_trucks_fairly() {
    let game = tow_truck_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.tow_trucks.len(), 2, "reset must seed two tow trucks");
    assert_eq!(game.tow_truck_dirs.len(), 2);
    assert!(game.tow_truck_hooks.is_empty(), "the lot starts hook-free");
    assert_eq!(game.tow_truck_spawns, 2);
    assert_eq!(game.tow_truck_drives, 0);
    assert_eq!(game.tow_truck_turns, 0);
    assert_eq!(game.tow_truck_drops, 0);
    assert_eq!(game.tow_truck_hook_expiries, 0);
    assert_eq!(game.tow_truck_hookups, 0);
    assert_eq!(game.tow_truck_paused, 0);
    assert_eq!(game.tow_truck_impound_runs, 0);
    assert_eq!(game.tow_truck_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for tow_truck in &game.tow_trucks {
        assert!(
            game.obstacles.contains(tow_truck),
            "a tow truck must be mirrored into obstacles: {tow_truck:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(tow_truck),
            "a tow truck must never sit on the snake: {tow_truck:?}"
        );
        assert_ne!(*tow_truck, game.food, "a tow truck must never sit on the food");
        assert!(
            tow_truck
                .x
                .abs_diff(spawn.x)
                .saturating_add(tow_truck.y.abs_diff(spawn.y))
                >= 6,
            "a seeded tow truck must keep its distance from the spawn: {tow_truck:?}"
        );
    }
}

#[test]
fn test_tow_truck_drives_in_its_heading() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(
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

    game.tick_counter = Game::TOW_TRUCK_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.tow_trucks[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.tow_truck_dirs[0], Direction::Right);
    assert_eq!(game.tow_truck_drives, 1);
    assert_eq!(game.tow_truck_turns, 0);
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
fn test_tow_truck_blocked_turns_clockwise() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(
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

    game.tick_counter = Game::TOW_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.tow_trucks[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked tow truck turns clockwise and drives that way"
    );
    assert_eq!(game.tow_truck_dirs[0], Direction::Down);
    assert_eq!(game.tow_truck_drives, 1);
    assert_eq!(game.tow_truck_turns, 1);
}

#[test]
fn test_tow_truck_boxed_in_turns_clockwise_in_place() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(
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

    game.tick_counter = Game::TOW_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.tow_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.tow_truck_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.tow_truck_drives, 0);
    assert_eq!(game.tow_truck_turns, 1);
}

#[test]
fn test_tow_truck_never_drives_onto_the_next_head_cell() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_tow_trucks(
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

    game.tick_counter = Game::TOW_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.tow_trucks[0],
        Point {
            x: 22,
            y: 19
        },
        "a tow truck must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.tow_truck_dirs[0], Direction::Up);
    assert_eq!(game.tow_truck_turns, 1);
}

#[test]
fn test_tow_truck_drops_a_hook_behind_itself() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(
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

    game.tick_counter = Game::TOW_TRUCK_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.tow_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "the tow truck does not drive on the drop tick"
    );
    assert_eq!(
        game.tow_truck_hooks,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a hook behind itself"
    );
    assert_eq!(game.tow_truck_hook_ttls, vec![Game::TOW_TRUCK_HOOK_TTL]);
    assert_eq!(game.tow_truck_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a hook must be mirrored into obstacles"
    );
}

#[test]
fn test_tow_truck_hooks_expire_and_leave_obstacles() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(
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
        game.tow_truck_hooks,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent hook expires away, the fresh one stays"
    );
    assert_eq!(game.tow_truck_hook_ttls, vec![4], "hooks expire every tick");
    assert_eq!(game.tow_truck_hook_expiries, 1);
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
fn test_tow_truck_hooks_stay_capped() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 hook cap is clamp(900/80, 8, 16) = 11.
    let hooks: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::TOW_TRUCK_HOOK_TTL,
            )
        })
        .collect();
    place_tow_trucks(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &hooks,
    );

    game.tick_counter = Game::TOW_TRUCK_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.tow_truck_hooks.len(), 11, "hooks must stay capped");
    assert_eq!(game.tow_truck_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_tow_truck_entering_a_tow_truck_kills() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_tow_trucks(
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
        "entering a tow truck must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_tow_truck_entering_a_hook_kills() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_tow_trucks(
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
            Game::TOW_TRUCK_HOOK_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a hook must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_tow_truck_arrivals_come_up_to_the_cap() {
    let mut game = tow_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(&mut game, &[], &[]);
    game.tow_truck_spawns = 0;

    game.tick_counter = Game::TOW_TRUCK_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.tow_trucks.len(), 1, "a fresh tow truck must roll in");
    assert_eq!(game.tow_truck_spawns, 1);
    assert!(game.obstacles.contains(&game.tow_trucks[0]));

    // At the cap (40x40 -> 6) no further tow truck arrives.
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
    place_tow_trucks(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::TOW_TRUCK_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.tow_trucks.len(), 6, "tow trucks must stay capped");
    assert_eq!(game.tow_truck_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_tow_truck_tick_200_of_cycle_is_impound_run() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_tow_trucks(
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
    game.tow_truck_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.tow_trucks.is_empty(), "every tow truck must knock off");
    assert!(game.tow_truck_dirs.is_empty(), "headings go with them");
    assert!(game.tow_truck_hooks.is_empty(), "the yard is hosed down");
    assert_eq!(game.tow_truck_hook_ttls.len(), 0);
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
    assert_eq!(game.tow_truck_impound_runs, 2);
    assert_eq!(game.tow_truck_paused, 0);
}

#[test]
fn test_tow_truck_eating_food_triggers_the_hookup_and_clears_hooks() {
    let mut game = tow_truck_game(30, 30);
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
    place_tow_trucks(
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
    assert_eq!(game.tow_truck_hookups, 1, "eating food must trigger the hookup");
    assert_eq!(game.tow_truck_paused, Game::TOW_TRUCK_HOOKUP_TICKS);
    assert!(game.tow_truck_hooks.is_empty(), "the hookup hauls the hooks away");
    assert_eq!(game.tow_truck_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::TOW_TRUCK_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.tow_trucks[0],
        Point {
            x: 20,
            y: 20
        },
        "paused tow trucks do not drive"
    );
    assert!(game.tow_truck_hooks.is_empty(), "paused tow trucks do not drop hooks");
    assert_eq!(game.tow_truck_paused, Game::TOW_TRUCK_HOOKUP_TICKS - 1);
}

#[test]
fn test_tow_truck_hooks_expire_while_paused() {
    let mut game = tow_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_tow_trucks(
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
    game.tow_truck_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.tow_truck_hooks.is_empty(), "hooks expire even while paused");
    assert_eq!(game.tow_truck_hook_expiries, 1);
    assert_eq!(game.tow_truck_paused, 4);
}

#[test]
fn test_tow_truck_bot_never_enters_a_tow_truck_or_hook() {
    let mut game = tow_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.tow_trucks.contains(&head),
                "the autopilot must never stand on a tow truck (head: {head:?})"
            );
            assert!(
                !game.tow_truck_hooks.contains(&head),
                "the autopilot must never stand on a hooks (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects tow truck and hooks-pile cells outright.
    let tow_truck = Point {
        x: 5,
        y: 5,
    };
    let hook_cell = Point {
        x: 6,
        y: 5,
    };
    place_tow_trucks(
        &mut game,
        &[(tow_truck, Direction::Right)],
        &[(hook_cell, Game::TOW_TRUCK_HOOK_TTL)],
    );
    assert!(
        !game.is_safe_final_p(tow_truck, 0, 0),
        "is_safe_final_p must reject a tow truck cell"
    );
    assert!(
        !game.is_safe_final_p(hook_cell, 0, 0),
        "is_safe_final_p must reject a hooks-hooks cell"
    );
}

#[test]
fn test_tow_truck_persists_through_history_rewind() {
    let mut game = tow_truck_game(30, 30);
    place_tow_trucks(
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
    game.tow_truck_drives = 7;
    game.tow_truck_turns = 3;
    game.tow_truck_spawns = 5;
    game.tow_truck_drops = 2;
    game.tow_truck_hook_expiries = 1;
    game.tow_truck_hookups = 4;
    game.tow_truck_paused = 9;
    game.tow_truck_impound_runs = 6;
    game.tow_truck_clears = 8;
    game.save_history_state();
    place_tow_trucks(&mut game, &[], &[]);
    game.tow_truck_drives = 0;
    game.tow_truck_turns = 0;
    game.tow_truck_spawns = 0;
    game.tow_truck_drops = 0;
    game.tow_truck_hook_expiries = 0;
    game.tow_truck_hookups = 0;
    game.tow_truck_paused = 0;
    game.tow_truck_impound_runs = 0;
    game.tow_truck_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.tow_trucks,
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
    assert_eq!(game.tow_truck_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.tow_truck_hooks,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.tow_truck_hook_ttls, vec![42]);
    assert_eq!(game.tow_truck_drives, 7);
    assert_eq!(game.tow_truck_turns, 3);
    assert_eq!(game.tow_truck_spawns, 5);
    assert_eq!(game.tow_truck_drops, 2);
    assert_eq!(game.tow_truck_hook_expiries, 1);
    assert_eq!(game.tow_truck_hookups, 4);
    assert_eq!(game.tow_truck_paused, 9);
    assert_eq!(game.tow_truck_impound_runs, 6);
    assert_eq!(game.tow_truck_clears, 8);
}
