use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn excavator_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Excavator;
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

fn place_excavators(
    game: &mut Game,
    excavators: &[(Point, Direction)],
    dirt_piles: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.excavators = excavators.iter().map(|(p, _)| *p).collect();
    game.excavator_dirs = excavators.iter().map(|(_, d)| *d).collect();
    game.excavator_dirt_piles = dirt_piles.iter().map(|(p, _)| *p).collect();
    game.excavator_dirt_pile_ttls = dirt_piles.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in excavators {
        game.obstacles.insert(*p);
    }
    for (p, _) in dirt_piles {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_excavator_reset_seeds_excavators_fairly() {
    let game = excavator_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.excavators.len(), 2, "reset must seed two excavators");
    assert_eq!(game.excavator_dirs.len(), 2);
    assert!(game.excavator_dirt_piles.is_empty(), "the road starts dirt-pile-free");
    assert_eq!(game.excavator_spawns, 2);
    assert_eq!(game.excavator_drives, 0);
    assert_eq!(game.excavator_turns, 0);
    assert_eq!(game.excavator_drops, 0);
    assert_eq!(game.excavator_dirt_pile_expiries, 0);
    assert_eq!(game.excavator_dig_stops, 0);
    assert_eq!(game.excavator_paused, 0);
    assert_eq!(game.excavator_quarry_runs, 0);
    assert_eq!(game.excavator_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for excavator in &game.excavators {
        assert!(
            game.obstacles.contains(excavator),
            "a excavator must be mirrored into obstacles: {excavator:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(excavator),
            "a excavator must never sit on the snake: {excavator:?}"
        );
        assert_ne!(*excavator, game.food, "a excavator must never sit on the food");
        assert!(
            excavator
                .x
                .abs_diff(spawn.x)
                .saturating_add(excavator.y.abs_diff(spawn.y))
                >= 6,
            "a seeded excavator must keep its distance from the spawn: {excavator:?}"
        );
    }
}

#[test]
fn test_excavator_drives_in_its_heading() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_excavators(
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

    game.tick_counter = Game::EXCAVATOR_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.excavators[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.excavator_dirs[0], Direction::Right);
    assert_eq!(game.excavator_drives, 1);
    assert_eq!(game.excavator_turns, 0);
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
fn test_excavator_blocked_turns_clockwise() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_excavators(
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

    game.tick_counter = Game::EXCAVATOR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.excavators[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked excavator turns clockwise and drives that way"
    );
    assert_eq!(game.excavator_dirs[0], Direction::Down);
    assert_eq!(game.excavator_drives, 1);
    assert_eq!(game.excavator_turns, 1);
}

#[test]
fn test_excavator_boxed_in_turns_clockwise_in_place() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_excavators(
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

    game.tick_counter = Game::EXCAVATOR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.excavators[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.excavator_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.excavator_drives, 0);
    assert_eq!(game.excavator_turns, 1);
}

#[test]
fn test_excavator_never_drives_onto_the_next_head_cell() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_excavators(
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

    game.tick_counter = Game::EXCAVATOR_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.excavators[0],
        Point {
            x: 22,
            y: 19
        },
        "an excavator must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.excavator_dirs[0], Direction::Up);
    assert_eq!(game.excavator_turns, 1);
}

#[test]
fn test_excavator_drops_a_dirt_pile_behind_itself() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_excavators(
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

    game.tick_counter = Game::EXCAVATOR_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.excavators[0],
        Point {
            x: 10,
            y: 10
        },
        "the excavator does not drive on the drop tick"
    );
    assert_eq!(
        game.excavator_dirt_piles,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a dirt pile behind itself"
    );
    assert_eq!(game.excavator_dirt_pile_ttls, vec![Game::EXCAVATOR_DIRT_PILE_TTL]);
    assert_eq!(game.excavator_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a dirt pile must be mirrored into obstacles"
    );
}

#[test]
fn test_excavator_dirt_piles_expire_and_leave_obstacles() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_excavators(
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
        game.excavator_dirt_piles,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent dirt pile expires away, the fresh one stays"
    );
    assert_eq!(game.excavator_dirt_pile_ttls, vec![4], "dirt piles expire every tick");
    assert_eq!(game.excavator_dirt_pile_expiries, 1);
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
fn test_excavator_dirt_piles_stay_capped() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 dirt pile cap is clamp(900/80, 8, 16) = 11.
    let dirt_piles: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::EXCAVATOR_DIRT_PILE_TTL,
            )
        })
        .collect();
    place_excavators(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &dirt_piles,
    );

    game.tick_counter = Game::EXCAVATOR_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.excavator_dirt_piles.len(), 11, "dirt piles must stay capped");
    assert_eq!(game.excavator_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_excavator_entering_a_excavator_kills() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_excavators(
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
        "entering a excavator must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_excavator_entering_a_dirt_pile_kills() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_excavators(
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
            Game::EXCAVATOR_DIRT_PILE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a dirt pile must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_excavator_arrivals_come_up_to_the_cap() {
    let mut game = excavator_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_excavators(&mut game, &[], &[]);
    game.excavator_spawns = 0;

    game.tick_counter = Game::EXCAVATOR_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.excavators.len(), 1, "a fresh excavator must roll in");
    assert_eq!(game.excavator_spawns, 1);
    assert!(game.obstacles.contains(&game.excavators[0]));

    // At the cap (40x40 -> 6) no further excavator arrives.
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
    place_excavators(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::EXCAVATOR_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.excavators.len(), 6, "excavators must stay capped");
    assert_eq!(game.excavator_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_excavator_tick_200_of_cycle_is_quarry_run() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_excavators(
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
    game.excavator_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.excavators.is_empty(), "every excavator must head in");
    assert!(game.excavator_dirs.is_empty(), "headings go with them");
    assert!(game.excavator_dirt_piles.is_empty(), "the site is cleared");
    assert_eq!(game.excavator_dirt_pile_ttls.len(), 0);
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
    assert_eq!(game.excavator_quarry_runs, 2);
    assert_eq!(game.excavator_paused, 0);
}

#[test]
fn test_excavator_eating_food_triggers_the_dig_stop_and_clears_dirt_piles() {
    let mut game = excavator_game(30, 30);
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
    place_excavators(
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
    assert_eq!(game.excavator_dig_stops, 1, "eating food must trigger the dig stop");
    assert_eq!(game.excavator_paused, Game::EXCAVATOR_DIG_STOP_TICKS);
    assert!(game.excavator_dirt_piles.is_empty(), "the dig stop clears the dirt piles away");
    assert_eq!(game.excavator_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::EXCAVATOR_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.excavators[0],
        Point {
            x: 20,
            y: 20
        },
        "paused excavators do not drive"
    );
    assert!(game.excavator_dirt_piles.is_empty(), "paused excavators do not drop dirt piles");
    assert_eq!(game.excavator_paused, Game::EXCAVATOR_DIG_STOP_TICKS - 1);
}

#[test]
fn test_excavator_dirt_piles_expire_while_paused() {
    let mut game = excavator_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_excavators(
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
    game.excavator_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.excavator_dirt_piles.is_empty(), "dirt piles expire even while paused");
    assert_eq!(game.excavator_dirt_pile_expiries, 1);
    assert_eq!(game.excavator_paused, 4);
}

#[test]
fn test_excavator_bot_never_enters_an_excavator_or_dirt_pile() {
    let mut game = excavator_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.excavators.contains(&head),
                "the autopilot must never stand on a excavator (head: {head:?})"
            );
            assert!(
                !game.excavator_dirt_piles.contains(&head),
                "the autopilot must never stand on a dirt pile (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects excavator and dirt-pile cells outright.
    let excavator = Point {
        x: 5,
        y: 5,
    };
    let dirt_pile_cell = Point {
        x: 6,
        y: 5,
    };
    place_excavators(
        &mut game,
        &[(excavator, Direction::Right)],
        &[(dirt_pile_cell, Game::EXCAVATOR_DIRT_PILE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(excavator, 0, 0),
        "is_safe_final_p must reject a excavator cell"
    );
    assert!(
        !game.is_safe_final_p(dirt_pile_cell, 0, 0),
        "is_safe_final_p must reject a dirt-pile cell"
    );
}

#[test]
fn test_excavator_persists_through_history_rewind() {
    let mut game = excavator_game(30, 30);
    place_excavators(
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
    game.excavator_drives = 7;
    game.excavator_turns = 3;
    game.excavator_spawns = 5;
    game.excavator_drops = 2;
    game.excavator_dirt_pile_expiries = 1;
    game.excavator_dig_stops = 4;
    game.excavator_paused = 9;
    game.excavator_quarry_runs = 6;
    game.excavator_clears = 8;
    game.save_history_state();
    place_excavators(&mut game, &[], &[]);
    game.excavator_drives = 0;
    game.excavator_turns = 0;
    game.excavator_spawns = 0;
    game.excavator_drops = 0;
    game.excavator_dirt_pile_expiries = 0;
    game.excavator_dig_stops = 0;
    game.excavator_paused = 0;
    game.excavator_quarry_runs = 0;
    game.excavator_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.excavators,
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
    assert_eq!(game.excavator_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.excavator_dirt_piles,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.excavator_dirt_pile_ttls, vec![42]);
    assert_eq!(game.excavator_drives, 7);
    assert_eq!(game.excavator_turns, 3);
    assert_eq!(game.excavator_spawns, 5);
    assert_eq!(game.excavator_drops, 2);
    assert_eq!(game.excavator_dirt_pile_expiries, 1);
    assert_eq!(game.excavator_dig_stops, 4);
    assert_eq!(game.excavator_paused, 9);
    assert_eq!(game.excavator_quarry_runs, 6);
    assert_eq!(game.excavator_clears, 8);
}
