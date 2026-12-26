use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn line_striper_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::LineStriper;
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

fn place_line_stripers(
    game: &mut Game,
    line_stripers: &[(Point, Direction)],
    paint_stripes: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.line_stripers = line_stripers.iter().map(|(p, _)| *p).collect();
    game.line_striper_dirs = line_stripers.iter().map(|(_, d)| *d).collect();
    game.line_striper_paint_stripes = paint_stripes.iter().map(|(p, _)| *p).collect();
    game.line_striper_paint_stripe_ttls = paint_stripes.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in line_stripers {
        game.obstacles.insert(*p);
    }
    for (p, _) in paint_stripes {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_line_striper_reset_seeds_line_stripers_fairly() {
    let game = line_striper_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.line_stripers.len(), 2, "reset must seed two line stripers");
    assert_eq!(game.line_striper_dirs.len(), 2);
    assert!(game.line_striper_paint_stripes.is_empty(), "the site starts paint-stripe-free");
    assert_eq!(game.line_striper_spawns, 2);
    assert_eq!(game.line_striper_drives, 0);
    assert_eq!(game.line_striper_turns, 0);
    assert_eq!(game.line_striper_drops, 0);
    assert_eq!(game.line_striper_paint_stripe_expiries, 0);
    assert_eq!(game.line_striper_spray_stops, 0);
    assert_eq!(game.line_striper_paused, 0);
    assert_eq!(game.line_striper_striping_runs, 0);
    assert_eq!(game.line_striper_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for line_striper in &game.line_stripers {
        assert!(
            game.obstacles.contains(line_striper),
            "a line striper must be mirrored into obstacles: {line_striper:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(line_striper),
            "a line striper must never sit on the snake: {line_striper:?}"
        );
        assert_ne!(*line_striper, game.food, "a line striper must never sit on the food");
        assert!(
            line_striper
                .x
                .abs_diff(spawn.x)
                .saturating_add(line_striper.y.abs_diff(spawn.y))
                >= 6,
            "a seeded line striper must keep its distance from the spawn: {line_striper:?}"
        );
    }
}

#[test]
fn test_line_striper_drives_in_its_heading() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_line_stripers(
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

    game.tick_counter = Game::LINE_STRIPER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.line_stripers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.line_striper_dirs[0], Direction::Right);
    assert_eq!(game.line_striper_drives, 1);
    assert_eq!(game.line_striper_turns, 0);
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
fn test_line_striper_blocked_turns_counter_clockwise() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_line_stripers(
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

    game.tick_counter = Game::LINE_STRIPER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.line_stripers[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked line striper turns counter-clockwise and drives that way"
    );
    assert_eq!(game.line_striper_dirs[0], Direction::Up);
    assert_eq!(game.line_striper_drives, 1);
    assert_eq!(game.line_striper_turns, 1);
}

#[test]
fn test_line_striper_boxed_in_turns_counter_clockwise_in_place() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_line_stripers(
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

    game.tick_counter = Game::LINE_STRIPER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.line_stripers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.line_striper_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.line_striper_drives, 0);
    assert_eq!(game.line_striper_turns, 1);
}

#[test]
fn test_line_striper_never_drives_onto_the_next_head_cell() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_line_stripers(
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

    game.tick_counter = Game::LINE_STRIPER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.line_stripers[0],
        Point {
            x: 22,
            y: 21
        },
        "a line striper must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.line_striper_dirs[0], Direction::Down);
    assert_eq!(game.line_striper_turns, 1);
}

#[test]
fn test_line_striper_drops_a_paint_stripe_behind_itself() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_line_stripers(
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

    game.tick_counter = Game::LINE_STRIPER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.line_stripers[0],
        Point {
            x: 10,
            y: 10
        },
        "the line striper does not drive on the drop tick"
    );
    assert_eq!(
        game.line_striper_paint_stripes,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a paint stripe behind itself"
    );
    assert_eq!(game.line_striper_paint_stripe_ttls, vec![Game::LINE_STRIPER_PAINT_STRIPE_TTL]);
    assert_eq!(game.line_striper_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a paint stripe must be mirrored into obstacles"
    );
}

#[test]
fn test_line_striper_paint_stripes_expire_and_leave_obstacles() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_line_stripers(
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
        game.line_striper_paint_stripes,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent paint stripe expires away, the fresh one stays"
    );
    assert_eq!(game.line_striper_paint_stripe_ttls, vec![4], "paint stripes expire every tick");
    assert_eq!(game.line_striper_paint_stripe_expiries, 1);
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
fn test_line_striper_paint_stripes_stay_capped() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 paint stripe cap is clamp(900/80, 8, 16) = 11.
    let paint_stripes: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::LINE_STRIPER_PAINT_STRIPE_TTL,
            )
        })
        .collect();
    place_line_stripers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &paint_stripes,
    );

    game.tick_counter = Game::LINE_STRIPER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.line_striper_paint_stripes.len(), 11, "paint stripes must stay capped");
    assert_eq!(game.line_striper_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_line_striper_entering_a_line_striper_kills() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_line_stripers(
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
        "entering a line striper must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_line_striper_entering_a_paint_stripe_kills() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_line_stripers(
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
            Game::LINE_STRIPER_PAINT_STRIPE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a paint stripe must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_line_striper_arrivals_come_up_to_the_cap() {
    let mut game = line_striper_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_line_stripers(&mut game, &[], &[]);
    game.line_striper_spawns = 0;

    game.tick_counter = Game::LINE_STRIPER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.line_stripers.len(), 1, "a fresh line striper must roll in");
    assert_eq!(game.line_striper_spawns, 1);
    assert!(game.obstacles.contains(&game.line_stripers[0]));

    // At the cap (40x40 -> 6) no further line striper arrives.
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
    place_line_stripers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::LINE_STRIPER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.line_stripers.len(), 6, "line stripers must stay capped");
    assert_eq!(game.line_striper_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_line_striper_tick_200_of_cycle_is_striping_run() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_line_stripers(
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
    game.line_striper_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.line_stripers.is_empty(), "every line striper must head in");
    assert!(game.line_striper_dirs.is_empty(), "headings go with them");
    assert!(game.line_striper_paint_stripes.is_empty(), "the site is cleared");
    assert_eq!(game.line_striper_paint_stripe_ttls.len(), 0);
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
    assert_eq!(game.line_striper_striping_runs, 2);
    assert_eq!(game.line_striper_paused, 0);
}

#[test]
fn test_line_striper_eating_food_triggers_the_spray_stop_and_clears_paint_stripes() {
    let mut game = line_striper_game(30, 30);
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
    place_line_stripers(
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
    assert_eq!(game.line_striper_spray_stops, 1, "eating food must trigger the spray stop");
    assert_eq!(game.line_striper_paused, Game::LINE_STRIPER_SPRAY_STOP_TICKS);
    assert!(game.line_striper_paint_stripes.is_empty(), "the spray stop clears the paint stripes away");
    assert_eq!(game.line_striper_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::LINE_STRIPER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.line_stripers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused line stripers do not drive"
    );
    assert!(game.line_striper_paint_stripes.is_empty(), "paused line stripers do not drive paint stripes");
    assert_eq!(game.line_striper_paused, Game::LINE_STRIPER_SPRAY_STOP_TICKS - 1);
}

#[test]
fn test_line_striper_paint_stripes_expire_while_paused() {
    let mut game = line_striper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_line_stripers(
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
    game.line_striper_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.line_striper_paint_stripes.is_empty(), "paint stripes expire even while paused");
    assert_eq!(game.line_striper_paint_stripe_expiries, 1);
    assert_eq!(game.line_striper_paused, 4);
}

#[test]
fn test_line_striper_bot_never_enters_a_line_striper_or_paint_stripe() {
    let mut game = line_striper_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.line_stripers.contains(&head),
                "the autopilot must never stand on a line striper (head: {head:?})"
            );
            assert!(
                !game.line_striper_paint_stripes.contains(&head),
                "the autopilot must never stand on a paint stripe (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects line striper and paint stripe cells outright.
    let line_striper = Point {
        x: 5,
        y: 5,
    };
    let paint_stripe_cell = Point {
        x: 6,
        y: 5,
    };
    place_line_stripers(
        &mut game,
        &[(line_striper, Direction::Right)],
        &[(paint_stripe_cell, Game::LINE_STRIPER_PAINT_STRIPE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(line_striper, 0, 0),
        "is_safe_final_p must reject a line striper cell"
    );
    assert!(
        !game.is_safe_final_p(paint_stripe_cell, 0, 0),
        "is_safe_final_p must reject a paint stripe cell"
    );
}

#[test]
fn test_line_striper_persists_through_history_rewind() {
    let mut game = line_striper_game(30, 30);
    place_line_stripers(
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
    game.line_striper_drives = 7;
    game.line_striper_turns = 3;
    game.line_striper_spawns = 5;
    game.line_striper_drops = 2;
    game.line_striper_paint_stripe_expiries = 1;
    game.line_striper_spray_stops = 4;
    game.line_striper_paused = 9;
    game.line_striper_striping_runs = 6;
    game.line_striper_clears = 8;
    game.save_history_state();
    place_line_stripers(&mut game, &[], &[]);
    game.line_striper_drives = 0;
    game.line_striper_turns = 0;
    game.line_striper_spawns = 0;
    game.line_striper_drops = 0;
    game.line_striper_paint_stripe_expiries = 0;
    game.line_striper_spray_stops = 0;
    game.line_striper_paused = 0;
    game.line_striper_striping_runs = 0;
    game.line_striper_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.line_stripers,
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
    assert_eq!(game.line_striper_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.line_striper_paint_stripes,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.line_striper_paint_stripe_ttls, vec![42]);
    assert_eq!(game.line_striper_drives, 7);
    assert_eq!(game.line_striper_turns, 3);
    assert_eq!(game.line_striper_spawns, 5);
    assert_eq!(game.line_striper_drops, 2);
    assert_eq!(game.line_striper_paint_stripe_expiries, 1);
    assert_eq!(game.line_striper_spray_stops, 4);
    assert_eq!(game.line_striper_paused, 9);
    assert_eq!(game.line_striper_striping_runs, 6);
    assert_eq!(game.line_striper_clears, 8);
}
