use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn water_truck_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::WaterTruck;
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

fn place_water_trucks(
    game: &mut Game,
    water_trucks: &[(Point, Direction)],
    wet_patches: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.water_trucks = water_trucks.iter().map(|(p, _)| *p).collect();
    game.water_truck_dirs = water_trucks.iter().map(|(_, d)| *d).collect();
    game.water_truck_wet_patches = wet_patches.iter().map(|(p, _)| *p).collect();
    game.water_truck_wet_patch_ttls = wet_patches.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in water_trucks {
        game.obstacles.insert(*p);
    }
    for (p, _) in wet_patches {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_water_truck_reset_seeds_water_trucks_fairly() {
    let game = water_truck_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.water_trucks.len(), 2, "reset must seed two water_trucks");
    assert_eq!(game.water_truck_dirs.len(), 2);
    assert!(game.water_truck_wet_patches.is_empty(), "the site starts spoil-heap-free");
    assert_eq!(game.water_truck_spawns, 2);
    assert_eq!(game.water_truck_drives, 0);
    assert_eq!(game.water_truck_turns, 0);
    assert_eq!(game.water_truck_drops, 0);
    assert_eq!(game.water_truck_wet_patch_expiries, 0);
    assert_eq!(game.water_truck_spray_stops, 0);
    assert_eq!(game.water_truck_paused, 0);
    assert_eq!(game.water_truck_watering_runs, 0);
    assert_eq!(game.water_truck_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for water_truck in &game.water_trucks {
        assert!(
            game.obstacles.contains(water_truck),
            "a water truck must be mirrored into obstacles: {water_truck:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(water_truck),
            "a water truck must never sit on the snake: {water_truck:?}"
        );
        assert_ne!(*water_truck, game.food, "a water truck must never sit on the food");
        assert!(
            water_truck
                .x
                .abs_diff(spawn.x)
                .saturating_add(water_truck.y.abs_diff(spawn.y))
                >= 6,
            "a seeded water truck must keep its distance from the spawn: {water_truck:?}"
        );
    }
}

#[test]
fn test_water_truck_drives_in_its_heading() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_water_trucks(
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

    game.tick_counter = Game::WATER_TRUCK_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.water_trucks[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.water_truck_dirs[0], Direction::Right);
    assert_eq!(game.water_truck_drives, 1);
    assert_eq!(game.water_truck_turns, 0);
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
fn test_water_truck_blocked_turns_clockwise() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_water_trucks(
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

    game.tick_counter = Game::WATER_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.water_trucks[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked water truck turns clockwise and drives that way"
    );
    assert_eq!(game.water_truck_dirs[0], Direction::Down);
    assert_eq!(game.water_truck_drives, 1);
    assert_eq!(game.water_truck_turns, 1);
}

#[test]
fn test_water_truck_boxed_in_turns_clockwise_in_place() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_water_trucks(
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

    game.tick_counter = Game::WATER_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.water_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.water_truck_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.water_truck_drives, 0);
    assert_eq!(game.water_truck_turns, 1);
}

#[test]
fn test_water_truck_never_drives_onto_the_next_head_cell() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_water_trucks(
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

    game.tick_counter = Game::WATER_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.water_trucks[0],
        Point {
            x: 22,
            y: 19
        },
        "a water truck must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.water_truck_dirs[0], Direction::Up);
    assert_eq!(game.water_truck_turns, 1);
}

#[test]
fn test_water_truck_drops_a_wet_patch_behind_itself() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_water_trucks(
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

    game.tick_counter = Game::WATER_TRUCK_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.water_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "the water truck does not drive on the drop tick"
    );
    assert_eq!(
        game.water_truck_wet_patches,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a wet patch behind itself"
    );
    assert_eq!(game.water_truck_wet_patch_ttls, vec![Game::WATER_TRUCK_WET_PATCH_TTL]);
    assert_eq!(game.water_truck_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a wet patch must be mirrored into obstacles"
    );
}

#[test]
fn test_water_truck_wet_patches_expire_and_leave_obstacles() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_water_trucks(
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
        game.water_truck_wet_patches,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent wet patch expires away, the fresh one stays"
    );
    assert_eq!(game.water_truck_wet_patch_ttls, vec![4], "wet patches expire every tick");
    assert_eq!(game.water_truck_wet_patch_expiries, 1);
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
fn test_water_truck_wet_patches_stay_capped() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 wet patch cap is clamp(900/80, 8, 16) = 11.
    let wet_patches: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::WATER_TRUCK_WET_PATCH_TTL,
            )
        })
        .collect();
    place_water_trucks(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &wet_patches,
    );

    game.tick_counter = Game::WATER_TRUCK_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.water_truck_wet_patches.len(), 11, "wet patches must stay capped");
    assert_eq!(game.water_truck_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_water_truck_entering_a_water_truck_kills() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_water_trucks(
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
        "entering a water truck must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_water_truck_entering_a_wet_patch_kills() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_water_trucks(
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
            Game::WATER_TRUCK_WET_PATCH_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a wet patch must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_water_truck_arrivals_come_up_to_the_cap() {
    let mut game = water_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_water_trucks(&mut game, &[], &[]);
    game.water_truck_spawns = 0;

    game.tick_counter = Game::WATER_TRUCK_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.water_trucks.len(), 1, "a fresh water truck must roll in");
    assert_eq!(game.water_truck_spawns, 1);
    assert!(game.obstacles.contains(&game.water_trucks[0]));

    // At the cap (40x40 -> 6) no further water truck arrives.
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
    place_water_trucks(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::WATER_TRUCK_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.water_trucks.len(), 6, "water_trucks must stay capped");
    assert_eq!(game.water_truck_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_water_truck_tick_200_of_cycle_is_watering_run() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_water_trucks(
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
    game.water_truck_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.water_trucks.is_empty(), "every water truck must head in");
    assert!(game.water_truck_dirs.is_empty(), "headings go with them");
    assert!(game.water_truck_wet_patches.is_empty(), "the site is cleared");
    assert_eq!(game.water_truck_wet_patch_ttls.len(), 0);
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
    assert_eq!(game.water_truck_watering_runs, 2);
    assert_eq!(game.water_truck_paused, 0);
}

#[test]
fn test_water_truck_eating_food_triggers_the_spray_stop_and_clears_wet_patches() {
    let mut game = water_truck_game(30, 30);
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
    place_water_trucks(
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
    assert_eq!(game.water_truck_spray_stops, 1, "eating food must trigger the spray stop");
    assert_eq!(game.water_truck_paused, Game::WATER_TRUCK_SPRAY_STOP_TICKS);
    assert!(game.water_truck_wet_patches.is_empty(), "the spray stop clears the wet patches away");
    assert_eq!(game.water_truck_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::WATER_TRUCK_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.water_trucks[0],
        Point {
            x: 20,
            y: 20
        },
        "paused water trucks do not drive"
    );
    assert!(game.water_truck_wet_patches.is_empty(), "paused water trucks do not drop wet patches");
    assert_eq!(game.water_truck_paused, Game::WATER_TRUCK_SPRAY_STOP_TICKS - 1);
}

#[test]
fn test_water_truck_wet_patches_expire_while_paused() {
    let mut game = water_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_water_trucks(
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
    game.water_truck_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.water_truck_wet_patches.is_empty(), "wet patches expire even while paused");
    assert_eq!(game.water_truck_wet_patch_expiries, 1);
    assert_eq!(game.water_truck_paused, 4);
}

#[test]
fn test_water_truck_bot_never_enters_a_water_truck_or_wet_patch() {
    let mut game = water_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.water_trucks.contains(&head),
                "the autopilot must never stand on a water truck (head: {head:?})"
            );
            assert!(
                !game.water_truck_wet_patches.contains(&head),
                "the autopilot must never stand on a wet patch (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects water truck and spoil-heap cells outright.
    let water_truck = Point {
        x: 5,
        y: 5,
    };
    let wet_patch_cell = Point {
        x: 6,
        y: 5,
    };
    place_water_trucks(
        &mut game,
        &[(water_truck, Direction::Right)],
        &[(wet_patch_cell, Game::WATER_TRUCK_WET_PATCH_TTL)],
    );
    assert!(
        !game.is_safe_final_p(water_truck, 0, 0),
        "is_safe_final_p must reject a water truck cell"
    );
    assert!(
        !game.is_safe_final_p(wet_patch_cell, 0, 0),
        "is_safe_final_p must reject a spoil-heap cell"
    );
}

#[test]
fn test_water_truck_persists_through_history_rewind() {
    let mut game = water_truck_game(30, 30);
    place_water_trucks(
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
    game.water_truck_drives = 7;
    game.water_truck_turns = 3;
    game.water_truck_spawns = 5;
    game.water_truck_drops = 2;
    game.water_truck_wet_patch_expiries = 1;
    game.water_truck_spray_stops = 4;
    game.water_truck_paused = 9;
    game.water_truck_watering_runs = 6;
    game.water_truck_clears = 8;
    game.save_history_state();
    place_water_trucks(&mut game, &[], &[]);
    game.water_truck_drives = 0;
    game.water_truck_turns = 0;
    game.water_truck_spawns = 0;
    game.water_truck_drops = 0;
    game.water_truck_wet_patch_expiries = 0;
    game.water_truck_spray_stops = 0;
    game.water_truck_paused = 0;
    game.water_truck_watering_runs = 0;
    game.water_truck_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.water_trucks,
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
    assert_eq!(game.water_truck_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.water_truck_wet_patches,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.water_truck_wet_patch_ttls, vec![42]);
    assert_eq!(game.water_truck_drives, 7);
    assert_eq!(game.water_truck_turns, 3);
    assert_eq!(game.water_truck_spawns, 5);
    assert_eq!(game.water_truck_drops, 2);
    assert_eq!(game.water_truck_wet_patch_expiries, 1);
    assert_eq!(game.water_truck_spray_stops, 4);
    assert_eq!(game.water_truck_paused, 9);
    assert_eq!(game.water_truck_watering_runs, 6);
    assert_eq!(game.water_truck_clears, 8);
}
