use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn snowplow_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Snowplow;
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

fn place_snowplows(
    game: &mut Game,
    snowplows: &[(Point, Direction)],
    snowbanks: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.snowplows = snowplows.iter().map(|(p, _)| *p).collect();
    game.snowplow_dirs = snowplows.iter().map(|(_, d)| *d).collect();
    game.snowplow_snowbanks = snowbanks.iter().map(|(p, _)| *p).collect();
    game.snowplow_snowbank_ttls = snowbanks.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in snowplows {
        game.obstacles.insert(*p);
    }
    for (p, _) in snowbanks {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_snowplow_reset_seeds_snowplows_fairly() {
    let game = snowplow_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.snowplows.len(), 2, "reset must seed two snowplows");
    assert_eq!(game.snowplow_dirs.len(), 2);
    assert!(game.snowplow_snowbanks.is_empty(), "the road starts snowbank-free");
    assert_eq!(game.snowplow_spawns, 2);
    assert_eq!(game.snowplow_drives, 0);
    assert_eq!(game.snowplow_turns, 0);
    assert_eq!(game.snowplow_drops, 0);
    assert_eq!(game.snowplow_snowbank_expiries, 0);
    assert_eq!(game.snowplow_blade_stops, 0);
    assert_eq!(game.snowplow_paused, 0);
    assert_eq!(game.snowplow_salt_runs, 0);
    assert_eq!(game.snowplow_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for snowplow in &game.snowplows {
        assert!(
            game.obstacles.contains(snowplow),
            "a snowplow must be mirrored into obstacles: {snowplow:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(snowplow),
            "a snowplow must never sit on the snake: {snowplow:?}"
        );
        assert_ne!(*snowplow, game.food, "a snowplow must never sit on the food");
        assert!(
            snowplow
                .x
                .abs_diff(spawn.x)
                .saturating_add(snowplow.y.abs_diff(spawn.y))
                >= 6,
            "a seeded snowplow must keep its distance from the spawn: {snowplow:?}"
        );
    }
}

#[test]
fn test_snowplow_drives_in_its_heading() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_snowplows(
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

    game.tick_counter = Game::SNOWPLOW_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.snowplows[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.snowplow_dirs[0], Direction::Right);
    assert_eq!(game.snowplow_drives, 1);
    assert_eq!(game.snowplow_turns, 0);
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
fn test_snowplow_blocked_turns_counter_clockwise() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_snowplows(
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

    game.tick_counter = Game::SNOWPLOW_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.snowplows[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked snowplow turns counter-clockwise and drives that way"
    );
    assert_eq!(game.snowplow_dirs[0], Direction::Up);
    assert_eq!(game.snowplow_drives, 1);
    assert_eq!(game.snowplow_turns, 1);
}

#[test]
fn test_snowplow_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_snowplows(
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

    game.tick_counter = Game::SNOWPLOW_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.snowplows[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.snowplow_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.snowplow_drives, 0);
    assert_eq!(game.snowplow_turns, 1);
}

#[test]
fn test_snowplow_never_drives_onto_the_next_head_cell() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_snowplows(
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

    game.tick_counter = Game::SNOWPLOW_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.snowplows[0],
        Point {
            x: 22,
            y: 21
        },
        "a snowplow must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.snowplow_dirs[0], Direction::Down);
    assert_eq!(game.snowplow_turns, 1);
}

#[test]
fn test_snowplow_drops_a_snowbank_behind_itself() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_snowplows(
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

    game.tick_counter = Game::SNOWPLOW_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.snowplows[0],
        Point {
            x: 10,
            y: 10
        },
        "the snowplow does not drive on the drop tick"
    );
    assert_eq!(
        game.snowplow_snowbanks,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a snowbank behind itself"
    );
    assert_eq!(game.snowplow_snowbank_ttls, vec![Game::SNOWPLOW_SNOWBANK_TTL]);
    assert_eq!(game.snowplow_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a snowbank must be mirrored into obstacles"
    );
}

#[test]
fn test_snowplow_snowbanks_expire_and_leave_obstacles() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_snowplows(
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
        game.snowplow_snowbanks,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent snowbank expires away, the fresh one stays"
    );
    assert_eq!(game.snowplow_snowbank_ttls, vec![4], "snowbanks expire every tick");
    assert_eq!(game.snowplow_snowbank_expiries, 1);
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
fn test_snowplow_snowbanks_stay_capped() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 snowbank cap is clamp(900/80, 8, 16) = 11.
    let snowbanks: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::SNOWPLOW_SNOWBANK_TTL,
            )
        })
        .collect();
    place_snowplows(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &snowbanks,
    );

    game.tick_counter = Game::SNOWPLOW_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.snowplow_snowbanks.len(), 11, "snowbanks must stay capped");
    assert_eq!(game.snowplow_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_snowplow_entering_a_snowplow_kills() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_snowplows(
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
        "entering a snowplow must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_snowplow_entering_a_snowbank_kills() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_snowplows(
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
            Game::SNOWPLOW_SNOWBANK_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a snowbank must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_snowplow_arrivals_come_up_to_the_cap() {
    let mut game = snowplow_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_snowplows(&mut game, &[], &[]);
    game.snowplow_spawns = 0;

    game.tick_counter = Game::SNOWPLOW_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.snowplows.len(), 1, "a fresh snowplow must roll in");
    assert_eq!(game.snowplow_spawns, 1);
    assert!(game.obstacles.contains(&game.snowplows[0]));

    // At the cap (40x40 -> 6) no further snowplow arrives.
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
    place_snowplows(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::SNOWPLOW_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.snowplows.len(), 6, "snowplows must stay capped");
    assert_eq!(game.snowplow_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_snowplow_tick_200_of_cycle_is_salt_run() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_snowplows(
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
    game.snowplow_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.snowplows.is_empty(), "every snowplow must head in");
    assert!(game.snowplow_dirs.is_empty(), "headings go with them");
    assert!(game.snowplow_snowbanks.is_empty(), "the road is salted clear");
    assert_eq!(game.snowplow_snowbank_ttls.len(), 0);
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
    assert_eq!(game.snowplow_salt_runs, 2);
    assert_eq!(game.snowplow_paused, 0);
}

#[test]
fn test_snowplow_eating_food_triggers_the_blade_stop_and_clears_snowbanks() {
    let mut game = snowplow_game(30, 30);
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
    place_snowplows(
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
    assert_eq!(game.snowplow_blade_stops, 1, "eating food must trigger the blade stop");
    assert_eq!(game.snowplow_paused, Game::SNOWPLOW_BLADE_STOP_TICKS);
    assert!(game.snowplow_snowbanks.is_empty(), "the blade stop clears the snowbanks away");
    assert_eq!(game.snowplow_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::SNOWPLOW_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.snowplows[0],
        Point {
            x: 20,
            y: 20
        },
        "paused snowplows do not drive"
    );
    assert!(game.snowplow_snowbanks.is_empty(), "paused snowplows do not drop snowbanks");
    assert_eq!(game.snowplow_paused, Game::SNOWPLOW_BLADE_STOP_TICKS - 1);
}

#[test]
fn test_snowplow_snowbanks_expire_while_paused() {
    let mut game = snowplow_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_snowplows(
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
    game.snowplow_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.snowplow_snowbanks.is_empty(), "snowbanks expire even while paused");
    assert_eq!(game.snowplow_snowbank_expiries, 1);
    assert_eq!(game.snowplow_paused, 4);
}

#[test]
fn test_snowplow_bot_never_enters_a_snowplow_or_snowbank() {
    let mut game = snowplow_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.snowplows.contains(&head),
                "the autopilot must never stand on a snowplow (head: {head:?})"
            );
            assert!(
                !game.snowplow_snowbanks.contains(&head),
                "the autopilot must never stand on a snowbanks (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects snowplow and snowbanks-pile cells outright.
    let snowplow = Point {
        x: 5,
        y: 5,
    };
    let snowbank_cell = Point {
        x: 6,
        y: 5,
    };
    place_snowplows(
        &mut game,
        &[(snowplow, Direction::Right)],
        &[(snowbank_cell, Game::SNOWPLOW_SNOWBANK_TTL)],
    );
    assert!(
        !game.is_safe_final_p(snowplow, 0, 0),
        "is_safe_final_p must reject a snowplow cell"
    );
    assert!(
        !game.is_safe_final_p(snowbank_cell, 0, 0),
        "is_safe_final_p must reject a snowbanks-snowbanks cell"
    );
}

#[test]
fn test_snowplow_persists_through_history_rewind() {
    let mut game = snowplow_game(30, 30);
    place_snowplows(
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
    game.snowplow_drives = 7;
    game.snowplow_turns = 3;
    game.snowplow_spawns = 5;
    game.snowplow_drops = 2;
    game.snowplow_snowbank_expiries = 1;
    game.snowplow_blade_stops = 4;
    game.snowplow_paused = 9;
    game.snowplow_salt_runs = 6;
    game.snowplow_clears = 8;
    game.save_history_state();
    place_snowplows(&mut game, &[], &[]);
    game.snowplow_drives = 0;
    game.snowplow_turns = 0;
    game.snowplow_spawns = 0;
    game.snowplow_drops = 0;
    game.snowplow_snowbank_expiries = 0;
    game.snowplow_blade_stops = 0;
    game.snowplow_paused = 0;
    game.snowplow_salt_runs = 0;
    game.snowplow_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.snowplows,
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
    assert_eq!(game.snowplow_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.snowplow_snowbanks,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.snowplow_snowbank_ttls, vec![42]);
    assert_eq!(game.snowplow_drives, 7);
    assert_eq!(game.snowplow_turns, 3);
    assert_eq!(game.snowplow_spawns, 5);
    assert_eq!(game.snowplow_drops, 2);
    assert_eq!(game.snowplow_snowbank_expiries, 1);
    assert_eq!(game.snowplow_blade_stops, 4);
    assert_eq!(game.snowplow_paused, 9);
    assert_eq!(game.snowplow_salt_runs, 6);
    assert_eq!(game.snowplow_clears, 8);
}
