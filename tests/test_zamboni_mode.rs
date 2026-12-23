use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn zamboni_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Zamboni;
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

fn place_zambonis(
    game: &mut Game,
    zambonis: &[(Point, Direction)],
    snow: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.zambonis = zambonis.iter().map(|(p, _)| *p).collect();
    game.zamboni_dirs = zambonis.iter().map(|(_, d)| *d).collect();
    game.zamboni_snow = snow.iter().map(|(p, _)| *p).collect();
    game.zamboni_snow_ttls = snow.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in zambonis {
        game.obstacles.insert(*p);
    }
    for (p, _) in snow {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_zamboni_reset_seeds_zambonis_fairly() {
    let game = zamboni_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.zambonis.len(), 2, "reset must seed two zambonis");
    assert_eq!(game.zamboni_dirs.len(), 2);
    assert!(game.zamboni_snow.is_empty(), "the rink starts snow-free");
    assert_eq!(game.zamboni_spawns, 2);
    assert_eq!(game.zamboni_drives, 0);
    assert_eq!(game.zamboni_turns, 0);
    assert_eq!(game.zamboni_dumps, 0);
    assert_eq!(game.zamboni_snow_melts, 0);
    assert_eq!(game.zamboni_whistles, 0);
    assert_eq!(game.zamboni_paused, 0);
    assert_eq!(game.zamboni_intermissions, 0);
    assert_eq!(game.zamboni_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for zamboni in &game.zambonis {
        assert!(
            game.obstacles.contains(zamboni),
            "a zamboni must be mirrored into obstacles: {zamboni:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(zamboni),
            "a zamboni must never sit on the snake: {zamboni:?}"
        );
        assert_ne!(*zamboni, game.food, "a zamboni must never sit on the food");
        assert!(
            zamboni
                .x
                .abs_diff(spawn.x)
                .saturating_add(zamboni.y.abs_diff(spawn.y))
                >= 6,
            "a seeded zamboni must keep its distance from the spawn: {zamboni:?}"
        );
    }
}

#[test]
fn test_zamboni_drives_in_its_heading() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_zambonis(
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

    game.tick_counter = Game::ZAMBONI_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.zambonis[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.zamboni_dirs[0], Direction::Right);
    assert_eq!(game.zamboni_drives, 1);
    assert_eq!(game.zamboni_turns, 0);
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
fn test_zamboni_blocked_turns_counterclockwise() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_zambonis(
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

    game.tick_counter = Game::ZAMBONI_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.zambonis[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked zamboni turns counter-clockwise and drives that way"
    );
    assert_eq!(game.zamboni_dirs[0], Direction::Up);
    assert_eq!(game.zamboni_drives, 1);
    assert_eq!(game.zamboni_turns, 1);
}

#[test]
fn test_zamboni_boxed_in_turns_counterclockwise_in_place() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_zambonis(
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

    game.tick_counter = Game::ZAMBONI_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.zambonis[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.zamboni_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.zamboni_drives, 0);
    assert_eq!(game.zamboni_turns, 1);
}

#[test]
fn test_zamboni_never_drives_onto_the_next_head_cell() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_zambonis(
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

    game.tick_counter = Game::ZAMBONI_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.zambonis[0],
        Point {
            x: 22,
            y: 21
        },
        "a zamboni must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.zamboni_dirs[0], Direction::Down);
    assert_eq!(game.zamboni_turns, 1);
}

#[test]
fn test_zamboni_dumps_snow_behind_itself() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_zambonis(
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

    game.tick_counter = Game::ZAMBONI_DUMP_PERIOD - 1; // dump tick, no drive
    game.update();

    assert_eq!(
        game.zambonis[0],
        Point {
            x: 10,
            y: 10
        },
        "the zamboni does not drive on the dump tick"
    );
    assert_eq!(
        game.zamboni_snow,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it dumps a snow pile behind itself"
    );
    assert_eq!(game.zamboni_snow_ttls, vec![Game::ZAMBONI_SNOW_TTL]);
    assert_eq!(game.zamboni_dumps, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a snow pile must be mirrored into obstacles"
    );
}

#[test]
fn test_zamboni_snow_melts_and_leaves_obstacles() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_zambonis(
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

    game.tick_counter = 0; // tick 1: no drive, no dump
    game.update();

    assert_eq!(
        game.zamboni_snow,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent snow pile melts away, the fresh one stays"
    );
    assert_eq!(game.zamboni_snow_ttls, vec![4], "snow piles melt every tick");
    assert_eq!(game.zamboni_snow_melts, 1);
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
fn test_zamboni_snow_stays_capped() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 snow cap is clamp(900/70, 8, 18) = 12.
    let snow: Vec<(Point, u32)> = (0..12)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::ZAMBONI_SNOW_TTL,
            )
        })
        .collect();
    place_zambonis(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &snow,
    );

    game.tick_counter = Game::ZAMBONI_DUMP_PERIOD - 1;
    game.update();

    assert_eq!(game.zamboni_snow.len(), 12, "snow piles must stay capped");
    assert_eq!(game.zamboni_dumps, 0, "a capped dump dumps nothing");
}

#[test]
fn test_zamboni_entering_a_zamboni_kills() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_zambonis(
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
        "entering a zamboni must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_zamboni_entering_a_snow_pile_kills() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_zambonis(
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
            Game::ZAMBONI_SNOW_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a snow pile must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_zamboni_arrivals_come_up_to_the_cap() {
    let mut game = zamboni_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_zambonis(&mut game, &[], &[]);
    game.zamboni_spawns = 0;

    game.tick_counter = Game::ZAMBONI_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.zambonis.len(), 1, "a fresh zamboni must glide in");
    assert_eq!(game.zamboni_spawns, 1);
    assert!(game.obstacles.contains(&game.zambonis[0]));

    // At the cap (40x40 -> 6) no further zamboni arrives.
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
    place_zambonis(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::ZAMBONI_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.zambonis.len(), 6, "zambonis must stay capped");
    assert_eq!(game.zamboni_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_zamboni_tick_200_of_cycle_is_an_intermission() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_zambonis(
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
    game.zamboni_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.zambonis.is_empty(), "every zamboni must leave for intermission");
    assert!(game.zamboni_dirs.is_empty(), "headings go with them");
    assert!(game.zamboni_snow.is_empty(), "the rink is cleared");
    assert_eq!(game.zamboni_snow_ttls.len(), 0);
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
    assert_eq!(game.zamboni_intermissions, 2);
    assert_eq!(game.zamboni_paused, 0);
}

#[test]
fn test_zamboni_eating_food_whistles_and_clears_snow() {
    let mut game = zamboni_game(30, 30);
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
    place_zambonis(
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

    game.tick_counter = 0; // tick 1: no drive, no dump
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert_eq!(game.zamboni_whistles, 1, "eating food must blow the whistle");
    assert_eq!(game.zamboni_paused, Game::ZAMBONI_WHISTLE_TICKS);
    assert!(game.zamboni_snow.is_empty(), "the whistle sweeps the snow piles away");
    assert_eq!(game.zamboni_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the dump tick moves and dumps nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::ZAMBONI_DUMP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.zambonis[0],
        Point {
            x: 20,
            y: 20
        },
        "paused zambonis do not drive"
    );
    assert!(game.zamboni_snow.is_empty(), "paused zambonis do not dump");
    assert_eq!(game.zamboni_paused, Game::ZAMBONI_WHISTLE_TICKS - 1);
}

#[test]
fn test_zamboni_snow_melts_while_paused() {
    let mut game = zamboni_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_zambonis(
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
    game.zamboni_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.zamboni_snow.is_empty(), "snow piles melt even while paused");
    assert_eq!(game.zamboni_snow_melts, 1);
    assert_eq!(game.zamboni_paused, 4);
}

#[test]
fn test_zamboni_bot_never_enters_a_zamboni_or_snow_pile() {
    let mut game = zamboni_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.zambonis.contains(&head),
                "the autopilot must never stand on a zamboni (head: {head:?})"
            );
            assert!(
                !game.zamboni_snow.contains(&head),
                "the autopilot must never stand on a snow pile (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects zamboni and snow-pile cells outright.
    let zamboni = Point {
        x: 5,
        y: 5,
    };
    let snow_cell = Point {
        x: 6,
        y: 5,
    };
    place_zambonis(
        &mut game,
        &[(zamboni, Direction::Right)],
        &[(snow_cell, Game::ZAMBONI_SNOW_TTL)],
    );
    assert!(
        !game.is_safe_final_p(zamboni, 0, 0),
        "is_safe_final_p must reject a zamboni cell"
    );
    assert!(
        !game.is_safe_final_p(snow_cell, 0, 0),
        "is_safe_final_p must reject a snow-pile cell"
    );
}

#[test]
fn test_zamboni_persists_through_history_rewind() {
    let mut game = zamboni_game(30, 30);
    place_zambonis(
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
    game.zamboni_drives = 7;
    game.zamboni_turns = 3;
    game.zamboni_spawns = 5;
    game.zamboni_dumps = 2;
    game.zamboni_snow_melts = 1;
    game.zamboni_whistles = 4;
    game.zamboni_paused = 9;
    game.zamboni_intermissions = 6;
    game.zamboni_clears = 8;
    game.save_history_state();
    place_zambonis(&mut game, &[], &[]);
    game.zamboni_drives = 0;
    game.zamboni_turns = 0;
    game.zamboni_spawns = 0;
    game.zamboni_dumps = 0;
    game.zamboni_snow_melts = 0;
    game.zamboni_whistles = 0;
    game.zamboni_paused = 0;
    game.zamboni_intermissions = 0;
    game.zamboni_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.zambonis,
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
    assert_eq!(game.zamboni_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.zamboni_snow,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.zamboni_snow_ttls, vec![42]);
    assert_eq!(game.zamboni_drives, 7);
    assert_eq!(game.zamboni_turns, 3);
    assert_eq!(game.zamboni_spawns, 5);
    assert_eq!(game.zamboni_dumps, 2);
    assert_eq!(game.zamboni_snow_melts, 1);
    assert_eq!(game.zamboni_whistles, 4);
    assert_eq!(game.zamboni_paused, 9);
    assert_eq!(game.zamboni_intermissions, 6);
    assert_eq!(game.zamboni_clears, 8);
}
