use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn bulldozer_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Bulldozer;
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

fn place_bulldozers(
    game: &mut Game,
    bulldozers: &[(Point, Direction)],
    rubble: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.bulldozers = bulldozers.iter().map(|(p, _)| *p).collect();
    game.bulldozer_dirs = bulldozers.iter().map(|(_, d)| *d).collect();
    game.bulldozer_rubble = rubble.iter().map(|(p, _)| *p).collect();
    game.bulldozer_rubble_ttls = rubble.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in bulldozers {
        game.obstacles.insert(*p);
    }
    for (p, _) in rubble {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_bulldozer_reset_seeds_bulldozers_fairly() {
    let game = bulldozer_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.bulldozers.len(), 2, "reset must seed two bulldozers");
    assert_eq!(game.bulldozer_dirs.len(), 2);
    assert!(game.bulldozer_rubble.is_empty(), "the site starts rubble-free");
    assert_eq!(game.bulldozer_spawns, 2);
    assert_eq!(game.bulldozer_drives, 0);
    assert_eq!(game.bulldozer_turns, 0);
    assert_eq!(game.bulldozer_drops, 0);
    assert_eq!(game.bulldozer_rubble_expiries, 0);
    assert_eq!(game.bulldozer_whistles, 0);
    assert_eq!(game.bulldozer_paused, 0);
    assert_eq!(game.bulldozer_knockoffs, 0);
    assert_eq!(game.bulldozer_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for bulldozer in &game.bulldozers {
        assert!(
            game.obstacles.contains(bulldozer),
            "a bulldozer must be mirrored into obstacles: {bulldozer:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(bulldozer),
            "a bulldozer must never sit on the snake: {bulldozer:?}"
        );
        assert_ne!(*bulldozer, game.food, "a bulldozer must never sit on the food");
        assert!(
            bulldozer
                .x
                .abs_diff(spawn.x)
                .saturating_add(bulldozer.y.abs_diff(spawn.y))
                >= 6,
            "a seeded bulldozer must keep its distance from the spawn: {bulldozer:?}"
        );
    }
}

#[test]
fn test_bulldozer_drives_in_its_heading() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_bulldozers(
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

    game.tick_counter = Game::BULLDOZER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.bulldozers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.bulldozer_dirs[0], Direction::Right);
    assert_eq!(game.bulldozer_drives, 1);
    assert_eq!(game.bulldozer_turns, 0);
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
fn test_bulldozer_blocked_turns_counterclockwise() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_bulldozers(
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

    game.tick_counter = Game::BULLDOZER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.bulldozers[0],
        Point {
            x: 10,
            y: 9
        },
        "a blocked bulldozer turns counter-clockwise and drives that way"
    );
    assert_eq!(game.bulldozer_dirs[0], Direction::Up);
    assert_eq!(game.bulldozer_drives, 1);
    assert_eq!(game.bulldozer_turns, 1);
}

#[test]
fn test_bulldozer_boxed_in_turns_counterclockwise_in_place() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_bulldozers(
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

    game.tick_counter = Game::BULLDOZER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.bulldozers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.bulldozer_dirs[0], Direction::Up, "but it turns counter-clockwise");
    assert_eq!(game.bulldozer_drives, 0);
    assert_eq!(game.bulldozer_turns, 1);
}

#[test]
fn test_bulldozer_never_drives_onto_the_next_head_cell() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_bulldozers(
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

    game.tick_counter = Game::BULLDOZER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.bulldozers[0],
        Point {
            x: 22,
            y: 21
        },
        "a bulldozer must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.bulldozer_dirs[0], Direction::Down);
    assert_eq!(game.bulldozer_turns, 1);
}

#[test]
fn test_bulldozer_dumps_rubble_behind_itself() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_bulldozers(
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

    game.tick_counter = Game::BULLDOZER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.bulldozers[0],
        Point {
            x: 10,
            y: 10
        },
        "the bulldozer does not drive on the drop tick"
    );
    assert_eq!(
        game.bulldozer_rubble,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a rubble behind itself"
    );
    assert_eq!(game.bulldozer_rubble_ttls, vec![Game::BULLDOZER_RUBBLE_TTL]);
    assert_eq!(game.bulldozer_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a rubble must be mirrored into obstacles"
    );
}

#[test]
fn test_bulldozer_rubble_expire_and_leave_obstacles() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_bulldozers(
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
        game.bulldozer_rubble,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent rubble expiries away, the fresh one stays"
    );
    assert_eq!(game.bulldozer_rubble_ttls, vec![4], "rubble expire every tick");
    assert_eq!(game.bulldozer_rubble_expiries, 1);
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
fn test_bulldozer_rubble_stay_capped() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 rubble cap is clamp(900/70, 8, 18) = 12.
    let rubble: Vec<(Point, u32)> = (0..12)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::BULLDOZER_RUBBLE_TTL,
            )
        })
        .collect();
    place_bulldozers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &rubble,
    );

    game.tick_counter = Game::BULLDOZER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.bulldozer_rubble.len(), 12, "rubble must stay capped");
    assert_eq!(game.bulldozer_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_bulldozer_entering_a_bulldozer_kills() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_bulldozers(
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
        "entering a bulldozer must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_bulldozer_entering_a_rubble_kills() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_bulldozers(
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
            Game::BULLDOZER_RUBBLE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a rubble must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_bulldozer_arrivals_come_up_to_the_cap() {
    let mut game = bulldozer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_bulldozers(&mut game, &[], &[]);
    game.bulldozer_spawns = 0;

    game.tick_counter = Game::BULLDOZER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.bulldozers.len(), 1, "a fresh bulldozer must roll in");
    assert_eq!(game.bulldozer_spawns, 1);
    assert!(game.obstacles.contains(&game.bulldozers[0]));

    // At the cap (40x40 -> 6) no further bulldozer arrives.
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
    place_bulldozers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::BULLDOZER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.bulldozers.len(), 6, "bulldozers must stay capped");
    assert_eq!(game.bulldozer_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_bulldozer_tick_200_of_cycle_is_knock_off() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_bulldozers(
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
    game.bulldozer_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.bulldozers.is_empty(), "every bulldozer must knock off");
    assert!(game.bulldozer_dirs.is_empty(), "headings go with them");
    assert!(game.bulldozer_rubble.is_empty(), "the site is cleared");
    assert_eq!(game.bulldozer_rubble_ttls.len(), 0);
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
    assert_eq!(game.bulldozer_knockoffs, 2);
    assert_eq!(game.bulldozer_paused, 0);
}

#[test]
fn test_bulldozer_eating_food_blows_the_whistle_and_clears_rubble() {
    let mut game = bulldozer_game(30, 30);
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
    place_bulldozers(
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
    assert_eq!(game.bulldozer_whistles, 1, "eating food must blow the site whistle");
    assert_eq!(game.bulldozer_paused, Game::BULLDOZER_WHISTLE_TICKS);
    assert!(game.bulldozer_rubble.is_empty(), "the whistle sweeps the rubble away");
    assert_eq!(game.bulldozer_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::BULLDOZER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.bulldozers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused bulldozers do not drive"
    );
    assert!(game.bulldozer_rubble.is_empty(), "paused bulldozers do not dump");
    assert_eq!(game.bulldozer_paused, Game::BULLDOZER_WHISTLE_TICKS - 1);
}

#[test]
fn test_bulldozer_rubble_expire_while_paused() {
    let mut game = bulldozer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_bulldozers(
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
    game.bulldozer_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.bulldozer_rubble.is_empty(), "rubble expire even while paused");
    assert_eq!(game.bulldozer_rubble_expiries, 1);
    assert_eq!(game.bulldozer_paused, 4);
}

#[test]
fn test_bulldozer_bot_never_enters_a_bulldozer_or_rubble() {
    let mut game = bulldozer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.bulldozers.contains(&head),
                "the autopilot must never stand on a bulldozer (head: {head:?})"
            );
            assert!(
                !game.bulldozer_rubble.contains(&head),
                "the autopilot must never stand on a rubble (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects bulldozer and rubble-pile cells outright.
    let bulldozer = Point {
        x: 5,
        y: 5,
    };
    let rubble_cell = Point {
        x: 6,
        y: 5,
    };
    place_bulldozers(
        &mut game,
        &[(bulldozer, Direction::Right)],
        &[(rubble_cell, Game::BULLDOZER_RUBBLE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(bulldozer, 0, 0),
        "is_safe_final_p must reject a bulldozer cell"
    );
    assert!(
        !game.is_safe_final_p(rubble_cell, 0, 0),
        "is_safe_final_p must reject a rubble-rubble cell"
    );
}

#[test]
fn test_bulldozer_persists_through_history_rewind() {
    let mut game = bulldozer_game(30, 30);
    place_bulldozers(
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
    game.bulldozer_drives = 7;
    game.bulldozer_turns = 3;
    game.bulldozer_spawns = 5;
    game.bulldozer_drops = 2;
    game.bulldozer_rubble_expiries = 1;
    game.bulldozer_whistles = 4;
    game.bulldozer_paused = 9;
    game.bulldozer_knockoffs = 6;
    game.bulldozer_clears = 8;
    game.save_history_state();
    place_bulldozers(&mut game, &[], &[]);
    game.bulldozer_drives = 0;
    game.bulldozer_turns = 0;
    game.bulldozer_spawns = 0;
    game.bulldozer_drops = 0;
    game.bulldozer_rubble_expiries = 0;
    game.bulldozer_whistles = 0;
    game.bulldozer_paused = 0;
    game.bulldozer_knockoffs = 0;
    game.bulldozer_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.bulldozers,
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
    assert_eq!(game.bulldozer_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.bulldozer_rubble,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.bulldozer_rubble_ttls, vec![42]);
    assert_eq!(game.bulldozer_drives, 7);
    assert_eq!(game.bulldozer_turns, 3);
    assert_eq!(game.bulldozer_spawns, 5);
    assert_eq!(game.bulldozer_drops, 2);
    assert_eq!(game.bulldozer_rubble_expiries, 1);
    assert_eq!(game.bulldozer_whistles, 4);
    assert_eq!(game.bulldozer_paused, 9);
    assert_eq!(game.bulldozer_knockoffs, 6);
    assert_eq!(game.bulldozer_clears, 8);
}
