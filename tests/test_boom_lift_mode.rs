use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn boom_lift_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::BoomLift;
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

fn place_boom_lifts(
    game: &mut Game,
    boom_lifts: &[(Point, Direction)],
    harness_kits: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.boom_lifts = boom_lifts.iter().map(|(p, _)| *p).collect();
    game.boom_lift_dirs = boom_lifts.iter().map(|(_, d)| *d).collect();
    game.boom_lift_harness_kits = harness_kits.iter().map(|(p, _)| *p).collect();
    game.boom_lift_harness_kit_ttls = harness_kits.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in boom_lifts {
        game.obstacles.insert(*p);
    }
    for (p, _) in harness_kits {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_boom_lift_reset_seeds_boom_lifts_fairly() {
    let game = boom_lift_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.boom_lifts.len(), 2, "reset must seed two boom lifts");
    assert_eq!(game.boom_lift_dirs.len(), 2);
    assert!(game.boom_lift_harness_kits.is_empty(), "the site starts harness-kit-free");
    assert_eq!(game.boom_lift_spawns, 2);
    assert_eq!(game.boom_lift_drives, 0);
    assert_eq!(game.boom_lift_turns, 0);
    assert_eq!(game.boom_lift_drops, 0);
    assert_eq!(game.boom_lift_harness_kit_expiries, 0);
    assert_eq!(game.boom_lift_basket_stops, 0);
    assert_eq!(game.boom_lift_paused, 0);
    assert_eq!(game.boom_lift_aerial_runs, 0);
    assert_eq!(game.boom_lift_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for boom_lift in &game.boom_lifts {
        assert!(
            game.obstacles.contains(boom_lift),
            "a boom lift must be mirrored into obstacles: {boom_lift:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(boom_lift),
            "a boom lift must never sit on the snake: {boom_lift:?}"
        );
        assert_ne!(*boom_lift, game.food, "a boom lift must never sit on the food");
        assert!(
            boom_lift
                .x
                .abs_diff(spawn.x)
                .saturating_add(boom_lift.y.abs_diff(spawn.y))
                >= 6,
            "a seeded boom lift must keep its distance from the spawn: {boom_lift:?}"
        );
    }
}

#[test]
fn test_boom_lift_drives_in_its_heading() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(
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

    game.tick_counter = Game::BOOM_LIFT_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.boom_lifts[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.boom_lift_dirs[0], Direction::Right);
    assert_eq!(game.boom_lift_drives, 1);
    assert_eq!(game.boom_lift_turns, 0);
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
fn test_boom_lift_blocked_turns_counter_clockwise() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(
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

    game.tick_counter = Game::BOOM_LIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.boom_lifts[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked boom lift turns counter-clockwise and drives that way"
    );
    assert_eq!(game.boom_lift_dirs[0], Direction::Up);
    assert_eq!(game.boom_lift_drives, 1);
    assert_eq!(game.boom_lift_turns, 1);
}

#[test]
fn test_boom_lift_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(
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

    game.tick_counter = Game::BOOM_LIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.boom_lifts[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.boom_lift_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.boom_lift_drives, 0);
    assert_eq!(game.boom_lift_turns, 1);
}

#[test]
fn test_boom_lift_never_drives_onto_the_next_head_cell() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_boom_lifts(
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

    game.tick_counter = Game::BOOM_LIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.boom_lifts[0],
        Point {
            x: 22,
            y: 21
        },
        "a boom lift must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.boom_lift_dirs[0], Direction::Down);
    assert_eq!(game.boom_lift_turns, 1);
}

#[test]
fn test_boom_lift_drops_a_harness_kit_behind_itself() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(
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

    game.tick_counter = Game::BOOM_LIFT_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.boom_lifts[0],
        Point {
            x: 10,
            y: 10
        },
        "the boom lift does not drive on the drop tick"
    );
    assert_eq!(
        game.boom_lift_harness_kits,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a harness kit behind itself"
    );
    assert_eq!(game.boom_lift_harness_kit_ttls, vec![Game::BOOM_LIFT_HARNESS_KIT_TTL]);
    assert_eq!(game.boom_lift_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a harness kit must be mirrored into obstacles"
    );
}

#[test]
fn test_boom_lift_harness_kits_expire_and_leave_obstacles() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(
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
        game.boom_lift_harness_kits,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent harness kit expires away, the fresh one stays"
    );
    assert_eq!(game.boom_lift_harness_kit_ttls, vec![4], "harness kits expire every tick");
    assert_eq!(game.boom_lift_harness_kit_expiries, 1);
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
fn test_boom_lift_harness_kits_stay_capped() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 harness kit cap is clamp(900/80, 8, 16) = 11.
    let harness_kits: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::BOOM_LIFT_HARNESS_KIT_TTL,
            )
        })
        .collect();
    place_boom_lifts(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &harness_kits,
    );

    game.tick_counter = Game::BOOM_LIFT_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.boom_lift_harness_kits.len(), 11, "harness kits must stay capped");
    assert_eq!(game.boom_lift_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_boom_lift_entering_a_boom_lift_kills() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_boom_lifts(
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
        "entering a boom lift must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_boom_lift_entering_a_harness_kit_kills() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_boom_lifts(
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
            Game::BOOM_LIFT_HARNESS_KIT_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a harness kit must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_boom_lift_arrivals_come_up_to_the_cap() {
    let mut game = boom_lift_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(&mut game, &[], &[]);
    game.boom_lift_spawns = 0;

    game.tick_counter = Game::BOOM_LIFT_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.boom_lifts.len(), 1, "a fresh boom lift must roll in");
    assert_eq!(game.boom_lift_spawns, 1);
    assert!(game.obstacles.contains(&game.boom_lifts[0]));

    // At the cap (40x40 -> 6) no further boom lift arrives.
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
    place_boom_lifts(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::BOOM_LIFT_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.boom_lifts.len(), 6, "boom lifts must stay capped");
    assert_eq!(game.boom_lift_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_boom_lift_tick_200_of_cycle_is_aerial_run() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_boom_lifts(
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
    game.boom_lift_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.boom_lifts.is_empty(), "every boom lift must head in");
    assert!(game.boom_lift_dirs.is_empty(), "headings go with them");
    assert!(game.boom_lift_harness_kits.is_empty(), "the site is cleared");
    assert_eq!(game.boom_lift_harness_kit_ttls.len(), 0);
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
    assert_eq!(game.boom_lift_aerial_runs, 2);
    assert_eq!(game.boom_lift_paused, 0);
}

#[test]
fn test_boom_lift_eating_food_triggers_the_basket_stop_and_clears_harness_kits() {
    let mut game = boom_lift_game(30, 30);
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
    place_boom_lifts(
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
    assert_eq!(game.boom_lift_basket_stops, 1, "eating food must trigger the basket stop");
    assert_eq!(game.boom_lift_paused, Game::BOOM_LIFT_BASKET_STOP_TICKS);
    assert!(game.boom_lift_harness_kits.is_empty(), "the basket stop clears the harness kits away");
    assert_eq!(game.boom_lift_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::BOOM_LIFT_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.boom_lifts[0],
        Point {
            x: 20,
            y: 20
        },
        "paused boom lifts do not drive"
    );
    assert!(game.boom_lift_harness_kits.is_empty(), "paused boom lifts do not drive harness kits");
    assert_eq!(game.boom_lift_paused, Game::BOOM_LIFT_BASKET_STOP_TICKS - 1);
}

#[test]
fn test_boom_lift_harness_kits_expire_while_paused() {
    let mut game = boom_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_boom_lifts(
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
    game.boom_lift_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.boom_lift_harness_kits.is_empty(), "harness kits expire even while paused");
    assert_eq!(game.boom_lift_harness_kit_expiries, 1);
    assert_eq!(game.boom_lift_paused, 4);
}

#[test]
fn test_boom_lift_bot_never_enters_a_boom_lift_or_harness_kit() {
    let mut game = boom_lift_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.boom_lifts.contains(&head),
                "the autopilot must never stand on a boom lift (head: {head:?})"
            );
            assert!(
                !game.boom_lift_harness_kits.contains(&head),
                "the autopilot must never stand on a harness kit (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects boom lift and harness kit cells outright.
    let boom_lift = Point {
        x: 5,
        y: 5,
    };
    let harness_kit_cell = Point {
        x: 6,
        y: 5,
    };
    place_boom_lifts(
        &mut game,
        &[(boom_lift, Direction::Right)],
        &[(harness_kit_cell, Game::BOOM_LIFT_HARNESS_KIT_TTL)],
    );
    assert!(
        !game.is_safe_final_p(boom_lift, 0, 0),
        "is_safe_final_p must reject a boom lift cell"
    );
    assert!(
        !game.is_safe_final_p(harness_kit_cell, 0, 0),
        "is_safe_final_p must reject a harness kit cell"
    );
}

#[test]
fn test_boom_lift_persists_through_history_rewind() {
    let mut game = boom_lift_game(30, 30);
    place_boom_lifts(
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
    game.boom_lift_drives = 7;
    game.boom_lift_turns = 3;
    game.boom_lift_spawns = 5;
    game.boom_lift_drops = 2;
    game.boom_lift_harness_kit_expiries = 1;
    game.boom_lift_basket_stops = 4;
    game.boom_lift_paused = 9;
    game.boom_lift_aerial_runs = 6;
    game.boom_lift_clears = 8;
    game.save_history_state();
    place_boom_lifts(&mut game, &[], &[]);
    game.boom_lift_drives = 0;
    game.boom_lift_turns = 0;
    game.boom_lift_spawns = 0;
    game.boom_lift_drops = 0;
    game.boom_lift_harness_kit_expiries = 0;
    game.boom_lift_basket_stops = 0;
    game.boom_lift_paused = 0;
    game.boom_lift_aerial_runs = 0;
    game.boom_lift_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.boom_lifts,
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
    assert_eq!(game.boom_lift_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.boom_lift_harness_kits,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.boom_lift_harness_kit_ttls, vec![42]);
    assert_eq!(game.boom_lift_drives, 7);
    assert_eq!(game.boom_lift_turns, 3);
    assert_eq!(game.boom_lift_spawns, 5);
    assert_eq!(game.boom_lift_drops, 2);
    assert_eq!(game.boom_lift_harness_kit_expiries, 1);
    assert_eq!(game.boom_lift_basket_stops, 4);
    assert_eq!(game.boom_lift_paused, 9);
    assert_eq!(game.boom_lift_aerial_runs, 6);
    assert_eq!(game.boom_lift_clears, 8);
}
