use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn harvester_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Harvester;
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

fn place_harvesters(
    game: &mut Game,
    harvesters: &[(Point, Direction)],
    bales: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.harvesters = harvesters.iter().map(|(p, _)| *p).collect();
    game.harvester_dirs = harvesters.iter().map(|(_, d)| *d).collect();
    game.harvester_bales = bales.iter().map(|(p, _)| *p).collect();
    game.harvester_bale_ttls = bales.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in harvesters {
        game.obstacles.insert(*p);
    }
    for (p, _) in bales {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_harvester_reset_seeds_harvesters_fairly() {
    let game = harvester_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.harvesters.len(), 3, "reset must seed three harvesters");
    assert_eq!(game.harvester_dirs.len(), 3);
    assert!(game.harvester_bales.is_empty(), "the field starts bale-free");
    assert_eq!(game.harvester_spawns, 3);
    assert_eq!(game.harvester_drives, 0);
    assert_eq!(game.harvester_turns, 0);
    assert_eq!(game.harvester_drops, 0);
    assert_eq!(game.harvester_bale_expiries, 0);
    assert_eq!(game.harvester_bells, 0);
    assert_eq!(game.harvester_paused, 0);
    assert_eq!(game.harvester_breaks, 0);
    assert_eq!(game.harvester_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for harvester in &game.harvesters {
        assert!(
            game.obstacles.contains(harvester),
            "a harvester must be mirrored into obstacles: {harvester:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(harvester),
            "a harvester must never sit on the snake: {harvester:?}"
        );
        assert_ne!(*harvester, game.food, "a harvester must never sit on the food");
        assert!(
            harvester
                .x
                .abs_diff(spawn.x)
                .saturating_add(harvester.y.abs_diff(spawn.y))
                >= 6,
            "a seeded harvester must keep its distance from the spawn: {harvester:?}"
        );
    }
}

#[test]
fn test_harvester_drives_in_its_heading() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_harvesters(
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

    game.tick_counter = Game::HARVESTER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.harvesters[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.harvester_dirs[0], Direction::Right);
    assert_eq!(game.harvester_drives, 1);
    assert_eq!(game.harvester_turns, 0);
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
fn test_harvester_blocked_turns_clockwise() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_harvesters(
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

    game.tick_counter = Game::HARVESTER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.harvesters[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked harvester turns clockwise and drives that way"
    );
    assert_eq!(game.harvester_dirs[0], Direction::Down);
    assert_eq!(game.harvester_drives, 1);
    assert_eq!(game.harvester_turns, 1);
}

#[test]
fn test_harvester_boxed_in_turns_clockwise_in_place() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_harvesters(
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

    game.tick_counter = Game::HARVESTER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.harvesters[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.harvester_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.harvester_drives, 0);
    assert_eq!(game.harvester_turns, 1);
}

#[test]
fn test_harvester_never_drives_onto_the_next_head_cell() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_harvesters(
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

    game.tick_counter = Game::HARVESTER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.harvesters[0],
        Point {
            x: 22,
            y: 19
        },
        "a harvester must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.harvester_dirs[0], Direction::Up);
    assert_eq!(game.harvester_turns, 1);
}

#[test]
fn test_harvester_drops_a_bale_behind_itself() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_harvesters(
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

    game.tick_counter = Game::HARVESTER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.harvesters[0],
        Point {
            x: 10,
            y: 10
        },
        "the harvester does not drive on the drop tick"
    );
    assert_eq!(
        game.harvester_bales,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a hay bale behind itself"
    );
    assert_eq!(game.harvester_bale_ttls, vec![Game::HARVESTER_BALE_TTL]);
    assert_eq!(game.harvester_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a hay bale must be mirrored into obstacles"
    );
}

#[test]
fn test_harvester_bales_expire_and_leave_obstacles() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_harvesters(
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
        game.harvester_bales,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent hay bale expiries away, the fresh one stays"
    );
    assert_eq!(game.harvester_bale_ttls, vec![4], "hay bales expire every tick");
    assert_eq!(game.harvester_bale_expiries, 1);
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
fn test_harvester_bales_stay_capped() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 bale cap is clamp(900/60, 10, 20) = 15.
    let bales: Vec<(Point, u32)> = (0..15)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::HARVESTER_BALE_TTL,
            )
        })
        .collect();
    place_harvesters(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &bales,
    );

    game.tick_counter = Game::HARVESTER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.harvester_bales.len(), 15, "hay bales must stay capped");
    assert_eq!(game.harvester_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_harvester_entering_a_harvester_kills() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_harvesters(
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
        "entering a harvester must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_harvester_entering_a_hay_bale_kills() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_harvesters(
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
            Game::HARVESTER_BALE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a hay bale must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_harvester_arrivals_come_up_to_the_cap() {
    let mut game = harvester_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_harvesters(&mut game, &[], &[]);
    game.harvester_spawns = 0;

    game.tick_counter = Game::HARVESTER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.harvesters.len(), 1, "a fresh harvester must rumble in");
    assert_eq!(game.harvester_spawns, 1);
    assert!(game.obstacles.contains(&game.harvesters[0]));

    // At the cap (40x40 -> 6) no further harvester arrives.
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
    place_harvesters(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::HARVESTER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.harvesters.len(), 6, "harvesters must stay capped");
    assert_eq!(game.harvester_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_harvester_tick_200_of_cycle_is_a_harvest_break() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_harvesters(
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
    game.harvester_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.harvesters.is_empty(), "every harvester must leave for break");
    assert!(game.harvester_dirs.is_empty(), "headings go with them");
    assert!(game.harvester_bales.is_empty(), "the field is cleared");
    assert_eq!(game.harvester_bale_ttls.len(), 0);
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
    assert_eq!(game.harvester_breaks, 2);
    assert_eq!(game.harvester_paused, 0);
}

#[test]
fn test_harvester_eating_food_rings_the_bell_and_clears_bales() {
    let mut game = harvester_game(30, 30);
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
    place_harvesters(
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
    assert_eq!(game.harvester_bells, 1, "eating food must ring the lunch bell");
    assert_eq!(game.harvester_paused, Game::HARVESTER_BELL_TICKS);
    assert!(game.harvester_bales.is_empty(), "the bell sweeps the hay bales away");
    assert_eq!(game.harvester_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::HARVESTER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.harvesters[0],
        Point {
            x: 20,
            y: 20
        },
        "paused harvesters do not drive"
    );
    assert!(game.harvester_bales.is_empty(), "paused harvesters do not drop");
    assert_eq!(game.harvester_paused, Game::HARVESTER_BELL_TICKS - 1);
}

#[test]
fn test_harvester_bales_expire_while_paused() {
    let mut game = harvester_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_harvesters(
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
    game.harvester_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.harvester_bales.is_empty(), "hay bales expire even while paused");
    assert_eq!(game.harvester_bale_expiries, 1);
    assert_eq!(game.harvester_paused, 4);
}

#[test]
fn test_harvester_bot_never_enters_a_harvester_or_hay_bale() {
    let mut game = harvester_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.harvesters.contains(&head),
                "the autopilot must never stand on a harvester (head: {head:?})"
            );
            assert!(
                !game.harvester_bales.contains(&head),
                "the autopilot must never stand on a hay bale (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects harvester and bales-pile cells outright.
    let harvester = Point {
        x: 5,
        y: 5,
    };
    let bale_cell = Point {
        x: 6,
        y: 5,
    };
    place_harvesters(
        &mut game,
        &[(harvester, Direction::Right)],
        &[(bale_cell, Game::HARVESTER_BALE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(harvester, 0, 0),
        "is_safe_final_p must reject a harvester cell"
    );
    assert!(
        !game.is_safe_final_p(bale_cell, 0, 0),
        "is_safe_final_p must reject a hay-bale cell"
    );
}

#[test]
fn test_harvester_persists_through_history_rewind() {
    let mut game = harvester_game(30, 30);
    place_harvesters(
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
    game.harvester_drives = 7;
    game.harvester_turns = 3;
    game.harvester_spawns = 5;
    game.harvester_drops = 2;
    game.harvester_bale_expiries = 1;
    game.harvester_bells = 4;
    game.harvester_paused = 9;
    game.harvester_breaks = 6;
    game.harvester_clears = 8;
    game.save_history_state();
    place_harvesters(&mut game, &[], &[]);
    game.harvester_drives = 0;
    game.harvester_turns = 0;
    game.harvester_spawns = 0;
    game.harvester_drops = 0;
    game.harvester_bale_expiries = 0;
    game.harvester_bells = 0;
    game.harvester_paused = 0;
    game.harvester_breaks = 0;
    game.harvester_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.harvesters,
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
    assert_eq!(game.harvester_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.harvester_bales,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.harvester_bale_ttls, vec![42]);
    assert_eq!(game.harvester_drives, 7);
    assert_eq!(game.harvester_turns, 3);
    assert_eq!(game.harvester_spawns, 5);
    assert_eq!(game.harvester_drops, 2);
    assert_eq!(game.harvester_bale_expiries, 1);
    assert_eq!(game.harvester_bells, 4);
    assert_eq!(game.harvester_paused, 9);
    assert_eq!(game.harvester_breaks, 6);
    assert_eq!(game.harvester_clears, 8);
}
