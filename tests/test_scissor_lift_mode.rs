use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn scissor_lift_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::ScissorLift;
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

fn place_scissor_lifts(
    game: &mut Game,
    scissor_lifts: &[(Point, Direction)],
    toolboxes: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.scissor_lifts = scissor_lifts.iter().map(|(p, _)| *p).collect();
    game.scissor_lift_dirs = scissor_lifts.iter().map(|(_, d)| *d).collect();
    game.scissor_lift_toolboxes = toolboxes.iter().map(|(p, _)| *p).collect();
    game.scissor_lift_toolbox_ttls = toolboxes.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in scissor_lifts {
        game.obstacles.insert(*p);
    }
    for (p, _) in toolboxes {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_scissor_lift_reset_seeds_scissor_lifts_fairly() {
    let game = scissor_lift_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.scissor_lifts.len(), 2, "reset must seed two scissor lifts");
    assert_eq!(game.scissor_lift_dirs.len(), 2);
    assert!(game.scissor_lift_toolboxes.is_empty(), "the site starts toolbox-free");
    assert_eq!(game.scissor_lift_spawns, 2);
    assert_eq!(game.scissor_lift_drives, 0);
    assert_eq!(game.scissor_lift_turns, 0);
    assert_eq!(game.scissor_lift_drops, 0);
    assert_eq!(game.scissor_lift_toolbox_expiries, 0);
    assert_eq!(game.scissor_lift_guardrail_stops, 0);
    assert_eq!(game.scissor_lift_paused, 0);
    assert_eq!(game.scissor_lift_platform_runs, 0);
    assert_eq!(game.scissor_lift_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for scissor_lift in &game.scissor_lifts {
        assert!(
            game.obstacles.contains(scissor_lift),
            "a scissor lift must be mirrored into obstacles: {scissor_lift:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(scissor_lift),
            "a scissor lift must never sit on the snake: {scissor_lift:?}"
        );
        assert_ne!(*scissor_lift, game.food, "a scissor lift must never sit on the food");
        assert!(
            scissor_lift
                .x
                .abs_diff(spawn.x)
                .saturating_add(scissor_lift.y.abs_diff(spawn.y))
                >= 6,
            "a seeded scissor lift must keep its distance from the spawn: {scissor_lift:?}"
        );
    }
}

#[test]
fn test_scissor_lift_drives_in_its_heading() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(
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

    game.tick_counter = Game::SCISSOR_LIFT_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.scissor_lifts[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.scissor_lift_dirs[0], Direction::Right);
    assert_eq!(game.scissor_lift_drives, 1);
    assert_eq!(game.scissor_lift_turns, 0);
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
fn test_scissor_lift_blocked_turns_clockwise() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(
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

    game.tick_counter = Game::SCISSOR_LIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.scissor_lifts[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked scissor lift turns clockwise and drives that way"
    );
    assert_eq!(game.scissor_lift_dirs[0], Direction::Down);
    assert_eq!(game.scissor_lift_drives, 1);
    assert_eq!(game.scissor_lift_turns, 1);
}

#[test]
fn test_scissor_lift_boxed_in_turns_clockwise_in_place() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(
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

    game.tick_counter = Game::SCISSOR_LIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.scissor_lifts[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.scissor_lift_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.scissor_lift_drives, 0);
    assert_eq!(game.scissor_lift_turns, 1);
}

#[test]
fn test_scissor_lift_never_drives_onto_the_next_head_cell() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_scissor_lifts(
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

    game.tick_counter = Game::SCISSOR_LIFT_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.scissor_lifts[0],
        Point {
            x: 22,
            y: 19
        },
        "a scissor lift must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.scissor_lift_dirs[0], Direction::Up);
    assert_eq!(game.scissor_lift_turns, 1);
}

#[test]
fn test_scissor_lift_drops_a_toolbox_behind_itself() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(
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

    game.tick_counter = Game::SCISSOR_LIFT_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.scissor_lifts[0],
        Point {
            x: 10,
            y: 10
        },
        "the scissor lift does not drive on the drop tick"
    );
    assert_eq!(
        game.scissor_lift_toolboxes,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a toolbox behind itself"
    );
    assert_eq!(game.scissor_lift_toolbox_ttls, vec![Game::SCISSOR_LIFT_TOOLBOX_TTL]);
    assert_eq!(game.scissor_lift_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a toolbox must be mirrored into obstacles"
    );
}

#[test]
fn test_scissor_lift_toolboxes_expire_and_leave_obstacles() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(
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
        game.scissor_lift_toolboxes,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent toolbox expires away, the fresh one stays"
    );
    assert_eq!(game.scissor_lift_toolbox_ttls, vec![4], "toolboxes expire every tick");
    assert_eq!(game.scissor_lift_toolbox_expiries, 1);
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
fn test_scissor_lift_toolboxes_stay_capped() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 toolbox cap is clamp(900/80, 8, 16) = 11.
    let toolboxes: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::SCISSOR_LIFT_TOOLBOX_TTL,
            )
        })
        .collect();
    place_scissor_lifts(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &toolboxes,
    );

    game.tick_counter = Game::SCISSOR_LIFT_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.scissor_lift_toolboxes.len(), 11, "toolboxes must stay capped");
    assert_eq!(game.scissor_lift_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_scissor_lift_entering_a_scissor_lift_kills() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_scissor_lifts(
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
        "entering a scissor lift must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_scissor_lift_entering_a_toolbox_kills() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_scissor_lifts(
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
            Game::SCISSOR_LIFT_TOOLBOX_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a toolbox must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_scissor_lift_arrivals_come_up_to_the_cap() {
    let mut game = scissor_lift_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(&mut game, &[], &[]);
    game.scissor_lift_spawns = 0;

    game.tick_counter = Game::SCISSOR_LIFT_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.scissor_lifts.len(), 1, "a fresh scissor lift must roll in");
    assert_eq!(game.scissor_lift_spawns, 1);
    assert!(game.obstacles.contains(&game.scissor_lifts[0]));

    // At the cap (40x40 -> 6) no further scissor lift arrives.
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
    place_scissor_lifts(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::SCISSOR_LIFT_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.scissor_lifts.len(), 6, "scissor lifts must stay capped");
    assert_eq!(game.scissor_lift_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_scissor_lift_tick_200_of_cycle_is_platform_run() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_scissor_lifts(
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
    game.scissor_lift_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.scissor_lifts.is_empty(), "every scissor lift must head in");
    assert!(game.scissor_lift_dirs.is_empty(), "headings go with them");
    assert!(game.scissor_lift_toolboxes.is_empty(), "the site is cleared");
    assert_eq!(game.scissor_lift_toolbox_ttls.len(), 0);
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
    assert_eq!(game.scissor_lift_platform_runs, 2);
    assert_eq!(game.scissor_lift_paused, 0);
}

#[test]
fn test_scissor_lift_eating_food_triggers_the_guardrail_stop_and_clears_toolboxes() {
    let mut game = scissor_lift_game(30, 30);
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
    place_scissor_lifts(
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
    assert_eq!(game.scissor_lift_guardrail_stops, 1, "eating food must trigger the guardrail stop");
    assert_eq!(game.scissor_lift_paused, Game::SCISSOR_LIFT_GUARDRAIL_STOP_TICKS);
    assert!(game.scissor_lift_toolboxes.is_empty(), "the guardrail stop clears the toolboxes away");
    assert_eq!(game.scissor_lift_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::SCISSOR_LIFT_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.scissor_lifts[0],
        Point {
            x: 20,
            y: 20
        },
        "paused scissor lifts do not drive"
    );
    assert!(game.scissor_lift_toolboxes.is_empty(), "paused scissor lifts do not drive toolboxes");
    assert_eq!(game.scissor_lift_paused, Game::SCISSOR_LIFT_GUARDRAIL_STOP_TICKS - 1);
}

#[test]
fn test_scissor_lift_toolboxes_expire_while_paused() {
    let mut game = scissor_lift_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scissor_lifts(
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
    game.scissor_lift_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.scissor_lift_toolboxes.is_empty(), "toolboxes expire even while paused");
    assert_eq!(game.scissor_lift_toolbox_expiries, 1);
    assert_eq!(game.scissor_lift_paused, 4);
}

#[test]
fn test_scissor_lift_bot_never_enters_a_scissor_lift_or_toolbox() {
    let mut game = scissor_lift_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.scissor_lifts.contains(&head),
                "the autopilot must never stand on a scissor lift (head: {head:?})"
            );
            assert!(
                !game.scissor_lift_toolboxes.contains(&head),
                "the autopilot must never stand on a toolbox (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects scissor lift and toolbox cells outright.
    let scissor_lift = Point {
        x: 5,
        y: 5,
    };
    let toolbox_cell = Point {
        x: 6,
        y: 5,
    };
    place_scissor_lifts(
        &mut game,
        &[(scissor_lift, Direction::Right)],
        &[(toolbox_cell, Game::SCISSOR_LIFT_TOOLBOX_TTL)],
    );
    assert!(
        !game.is_safe_final_p(scissor_lift, 0, 0),
        "is_safe_final_p must reject a scissor lift cell"
    );
    assert!(
        !game.is_safe_final_p(toolbox_cell, 0, 0),
        "is_safe_final_p must reject a toolbox cell"
    );
}

#[test]
fn test_scissor_lift_persists_through_history_rewind() {
    let mut game = scissor_lift_game(30, 30);
    place_scissor_lifts(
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
    game.scissor_lift_drives = 7;
    game.scissor_lift_turns = 3;
    game.scissor_lift_spawns = 5;
    game.scissor_lift_drops = 2;
    game.scissor_lift_toolbox_expiries = 1;
    game.scissor_lift_guardrail_stops = 4;
    game.scissor_lift_paused = 9;
    game.scissor_lift_platform_runs = 6;
    game.scissor_lift_clears = 8;
    game.save_history_state();
    place_scissor_lifts(&mut game, &[], &[]);
    game.scissor_lift_drives = 0;
    game.scissor_lift_turns = 0;
    game.scissor_lift_spawns = 0;
    game.scissor_lift_drops = 0;
    game.scissor_lift_toolbox_expiries = 0;
    game.scissor_lift_guardrail_stops = 0;
    game.scissor_lift_paused = 0;
    game.scissor_lift_platform_runs = 0;
    game.scissor_lift_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.scissor_lifts,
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
    assert_eq!(game.scissor_lift_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.scissor_lift_toolboxes,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.scissor_lift_toolbox_ttls, vec![42]);
    assert_eq!(game.scissor_lift_drives, 7);
    assert_eq!(game.scissor_lift_turns, 3);
    assert_eq!(game.scissor_lift_spawns, 5);
    assert_eq!(game.scissor_lift_drops, 2);
    assert_eq!(game.scissor_lift_toolbox_expiries, 1);
    assert_eq!(game.scissor_lift_guardrail_stops, 4);
    assert_eq!(game.scissor_lift_paused, 9);
    assert_eq!(game.scissor_lift_platform_runs, 6);
    assert_eq!(game.scissor_lift_clears, 8);
}
