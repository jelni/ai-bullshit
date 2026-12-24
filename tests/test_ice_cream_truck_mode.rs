use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn ice_cream_truck_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::IceCreamTruck;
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

fn place_ice_cream_trucks(
    game: &mut Game,
    ice_cream_trucks: &[(Point, Direction)],
    cones: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.ice_cream_trucks = ice_cream_trucks.iter().map(|(p, _)| *p).collect();
    game.ice_cream_truck_dirs = ice_cream_trucks.iter().map(|(_, d)| *d).collect();
    game.ice_cream_truck_cones = cones.iter().map(|(p, _)| *p).collect();
    game.ice_cream_truck_cone_ttls = cones.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in ice_cream_trucks {
        game.obstacles.insert(*p);
    }
    for (p, _) in cones {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_ice_cream_truck_reset_seeds_ice_cream_trucks_fairly() {
    let game = ice_cream_truck_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.ice_cream_trucks.len(), 2, "reset must seed two ice cream trucks");
    assert_eq!(game.ice_cream_truck_dirs.len(), 2);
    assert!(game.ice_cream_truck_cones.is_empty(), "the route starts cone-free");
    assert_eq!(game.ice_cream_truck_spawns, 2);
    assert_eq!(game.ice_cream_truck_drives, 0);
    assert_eq!(game.ice_cream_truck_turns, 0);
    assert_eq!(game.ice_cream_truck_drops, 0);
    assert_eq!(game.ice_cream_truck_cone_expiries, 0);
    assert_eq!(game.ice_cream_truck_brain_freezes, 0);
    assert_eq!(game.ice_cream_truck_paused, 0);
    assert_eq!(game.ice_cream_truck_freezer_restocks, 0);
    assert_eq!(game.ice_cream_truck_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for ice_cream_truck in &game.ice_cream_trucks {
        assert!(
            game.obstacles.contains(ice_cream_truck),
            "an ice cream truck must be mirrored into obstacles: {ice_cream_truck:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(ice_cream_truck),
            "an ice cream truck must never sit on the snake: {ice_cream_truck:?}"
        );
        assert_ne!(*ice_cream_truck, game.food, "an ice cream truck must never sit on the food");
        assert!(
            ice_cream_truck
                .x
                .abs_diff(spawn.x)
                .saturating_add(ice_cream_truck.y.abs_diff(spawn.y))
                >= 6,
            "a seeded ice cream truck must keep its distance from the spawn: {ice_cream_truck:?}"
        );
    }
}

#[test]
fn test_ice_cream_truck_drives_in_its_heading() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(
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

    game.tick_counter = Game::ICE_CREAM_TRUCK_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.ice_cream_trucks[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.ice_cream_truck_dirs[0], Direction::Right);
    assert_eq!(game.ice_cream_truck_drives, 1);
    assert_eq!(game.ice_cream_truck_turns, 0);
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
fn test_ice_cream_truck_blocked_turns_clockwise() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(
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

    game.tick_counter = Game::ICE_CREAM_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.ice_cream_trucks[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked ice cream truck turns clockwise and drives that way"
    );
    assert_eq!(game.ice_cream_truck_dirs[0], Direction::Down);
    assert_eq!(game.ice_cream_truck_drives, 1);
    assert_eq!(game.ice_cream_truck_turns, 1);
}

#[test]
fn test_ice_cream_truck_boxed_in_turns_clockwise_in_place() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(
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

    game.tick_counter = Game::ICE_CREAM_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.ice_cream_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.ice_cream_truck_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.ice_cream_truck_drives, 0);
    assert_eq!(game.ice_cream_truck_turns, 1);
}

#[test]
fn test_ice_cream_truck_never_drives_onto_the_next_head_cell() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_ice_cream_trucks(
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

    game.tick_counter = Game::ICE_CREAM_TRUCK_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.ice_cream_trucks[0],
        Point {
            x: 22,
            y: 19
        },
        "an ice cream truck must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.ice_cream_truck_dirs[0], Direction::Up);
    assert_eq!(game.ice_cream_truck_turns, 1);
}

#[test]
fn test_ice_cream_truck_drops_a_cone_behind_itself() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(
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

    game.tick_counter = Game::ICE_CREAM_TRUCK_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.ice_cream_trucks[0],
        Point {
            x: 10,
            y: 10
        },
        "the ice cream truck does not drive on the drop tick"
    );
    assert_eq!(
        game.ice_cream_truck_cones,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a cone behind itself"
    );
    assert_eq!(game.ice_cream_truck_cone_ttls, vec![Game::ICE_CREAM_TRUCK_CONE_TTL]);
    assert_eq!(game.ice_cream_truck_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a cone must be mirrored into obstacles"
    );
}

#[test]
fn test_ice_cream_truck_cones_expire_and_leave_obstacles() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(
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
        game.ice_cream_truck_cones,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent cones expiries away, the fresh one stays"
    );
    assert_eq!(game.ice_cream_truck_cone_ttls, vec![4], "cones expire every tick");
    assert_eq!(game.ice_cream_truck_cone_expiries, 1);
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
fn test_ice_cream_truck_cones_stay_capped() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 cones cap is clamp(900/80, 8, 16) = 11.
    let cones: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::ICE_CREAM_TRUCK_CONE_TTL,
            )
        })
        .collect();
    place_ice_cream_trucks(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &cones,
    );

    game.tick_counter = Game::ICE_CREAM_TRUCK_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.ice_cream_truck_cones.len(), 11, "cones must stay capped");
    assert_eq!(game.ice_cream_truck_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_ice_cream_truck_entering_an_ice_cream_truck_kills() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_ice_cream_trucks(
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
        "entering an ice cream truck must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_ice_cream_truck_entering_a_cone_kills() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_ice_cream_trucks(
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
            Game::ICE_CREAM_TRUCK_CONE_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a cone must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_ice_cream_truck_arrivals_come_up_to_the_cap() {
    let mut game = ice_cream_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(&mut game, &[], &[]);
    game.ice_cream_truck_spawns = 0;

    game.tick_counter = Game::ICE_CREAM_TRUCK_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.ice_cream_trucks.len(), 1, "a fresh ice cream truck must roll in");
    assert_eq!(game.ice_cream_truck_spawns, 1);
    assert!(game.obstacles.contains(&game.ice_cream_trucks[0]));

    // At the cap (40x40 -> 6) no further ice cream truck arrives.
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
    place_ice_cream_trucks(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::ICE_CREAM_TRUCK_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.ice_cream_trucks.len(), 6, "ice cream trucks must stay capped");
    assert_eq!(game.ice_cream_truck_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_ice_cream_truck_tick_200_of_cycle_is_freezer_restock() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_ice_cream_trucks(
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
    game.ice_cream_truck_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.ice_cream_trucks.is_empty(), "every ice cream truck must knock off");
    assert!(game.ice_cream_truck_dirs.is_empty(), "headings go with them");
    assert!(game.ice_cream_truck_cones.is_empty(), "the yard is hosed down");
    assert_eq!(game.ice_cream_truck_cone_ttls.len(), 0);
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
    assert_eq!(game.ice_cream_truck_freezer_restocks, 2);
    assert_eq!(game.ice_cream_truck_paused, 0);
}

#[test]
fn test_ice_cream_truck_eating_food_triggers_the_brain_freeze_and_clears_cones() {
    let mut game = ice_cream_truck_game(30, 30);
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
    place_ice_cream_trucks(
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
    assert_eq!(game.ice_cream_truck_brain_freezes, 1, "eating food must trigger the brain freeze");
    assert_eq!(game.ice_cream_truck_paused, Game::ICE_CREAM_TRUCK_BRAIN_FREEZE_TICKS);
    assert!(game.ice_cream_truck_cones.is_empty(), "the brain freeze drains the cones away");
    assert_eq!(game.ice_cream_truck_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::ICE_CREAM_TRUCK_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.ice_cream_trucks[0],
        Point {
            x: 20,
            y: 20
        },
        "paused ice cream trucks do not drive"
    );
    assert!(game.ice_cream_truck_cones.is_empty(), "paused ice cream trucks do not pile");
    assert_eq!(game.ice_cream_truck_paused, Game::ICE_CREAM_TRUCK_BRAIN_FREEZE_TICKS - 1);
}

#[test]
fn test_ice_cream_truck_cones_expire_while_paused() {
    let mut game = ice_cream_truck_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_ice_cream_trucks(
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
    game.ice_cream_truck_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.ice_cream_truck_cones.is_empty(), "cones expire even while paused");
    assert_eq!(game.ice_cream_truck_cone_expiries, 1);
    assert_eq!(game.ice_cream_truck_paused, 4);
}

#[test]
fn test_ice_cream_truck_bot_never_enters_an_ice_cream_truck_or_cone() {
    let mut game = ice_cream_truck_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.ice_cream_trucks.contains(&head),
                "the autopilot must never stand on an ice cream truck (head: {head:?})"
            );
            assert!(
                !game.ice_cream_truck_cones.contains(&head),
                "the autopilot must never stand on a cones (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects ice cream truck and cones-pile cells outright.
    let ice_cream_truck = Point {
        x: 5,
        y: 5,
    };
    let cone_cell = Point {
        x: 6,
        y: 5,
    };
    place_ice_cream_trucks(
        &mut game,
        &[(ice_cream_truck, Direction::Right)],
        &[(cone_cell, Game::ICE_CREAM_TRUCK_CONE_TTL)],
    );
    assert!(
        !game.is_safe_final_p(ice_cream_truck, 0, 0),
        "is_safe_final_p must reject an ice cream truck cell"
    );
    assert!(
        !game.is_safe_final_p(cone_cell, 0, 0),
        "is_safe_final_p must reject a cones-cones cell"
    );
}

#[test]
fn test_ice_cream_truck_persists_through_history_rewind() {
    let mut game = ice_cream_truck_game(30, 30);
    place_ice_cream_trucks(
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
    game.ice_cream_truck_drives = 7;
    game.ice_cream_truck_turns = 3;
    game.ice_cream_truck_spawns = 5;
    game.ice_cream_truck_drops = 2;
    game.ice_cream_truck_cone_expiries = 1;
    game.ice_cream_truck_brain_freezes = 4;
    game.ice_cream_truck_paused = 9;
    game.ice_cream_truck_freezer_restocks = 6;
    game.ice_cream_truck_clears = 8;
    game.save_history_state();
    place_ice_cream_trucks(&mut game, &[], &[]);
    game.ice_cream_truck_drives = 0;
    game.ice_cream_truck_turns = 0;
    game.ice_cream_truck_spawns = 0;
    game.ice_cream_truck_drops = 0;
    game.ice_cream_truck_cone_expiries = 0;
    game.ice_cream_truck_brain_freezes = 0;
    game.ice_cream_truck_paused = 0;
    game.ice_cream_truck_freezer_restocks = 0;
    game.ice_cream_truck_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.ice_cream_trucks,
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
    assert_eq!(game.ice_cream_truck_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.ice_cream_truck_cones,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.ice_cream_truck_cone_ttls, vec![42]);
    assert_eq!(game.ice_cream_truck_drives, 7);
    assert_eq!(game.ice_cream_truck_turns, 3);
    assert_eq!(game.ice_cream_truck_spawns, 5);
    assert_eq!(game.ice_cream_truck_drops, 2);
    assert_eq!(game.ice_cream_truck_cone_expiries, 1);
    assert_eq!(game.ice_cream_truck_brain_freezes, 4);
    assert_eq!(game.ice_cream_truck_paused, 9);
    assert_eq!(game.ice_cream_truck_freezer_restocks, 6);
    assert_eq!(game.ice_cream_truck_clears, 8);
}
