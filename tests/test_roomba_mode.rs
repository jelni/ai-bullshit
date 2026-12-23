use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn roomba_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Roomba;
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
    game.mines.insert(Point {
        x: 23,
        y: 1,
    });
    game.mines.insert(Point {
        x: 24,
        y: 1,
    });
    game.mines.insert(Point {
        x: 25,
        y: 1,
    });
    game.mines.insert(Point {
        x: 26,
        y: 1,
    });
    game.mines.insert(Point {
        x: 27,
        y: 1,
    });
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

fn place_roombas(game: &mut Game, roombas: &[(Point, Direction)]) {
    game.obstacles.clear();
    game.roombas = roombas.iter().map(|(p, _)| *p).collect();
    game.roomba_dirs = roombas.iter().map(|(_, d)| *d).collect();
    for (p, _) in roombas {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_roomba_reset_seeds_roombas_fairly() {
    let game = roomba_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.roombas.len(), 3, "reset must seed three Roombas");
    assert_eq!(game.roomba_dirs.len(), 3);
    assert_eq!(game.roomba_spawns, 3);
    assert_eq!(game.roomba_rolls, 0);
    assert_eq!(game.roomba_bumps, 0);
    assert_eq!(game.roomba_vacuums, 0);
    assert_eq!(game.roomba_jams, 0);
    assert_eq!(game.roomba_jammed, 0);
    assert_eq!(game.roomba_powerdowns, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for roomba in &game.roombas {
        assert!(
            game.obstacles.contains(roomba),
            "a Roomba must be mirrored into obstacles: {roomba:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(roomba),
            "a Roomba must never sit on the snake: {roomba:?}"
        );
        assert_ne!(*roomba, game.food, "a Roomba must never sit on the food");
        assert!(
            roomba.x.abs_diff(spawn.x).saturating_add(roomba.y.abs_diff(spawn.y)) >= 6,
            "a seeded Roomba must keep its distance from the spawn: {roomba:?}"
        );
    }
}

#[test]
fn test_roomba_rolls_one_cell_in_its_heading() {
    let mut game = roomba_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_roombas(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );

    game.tick_counter = Game::ROOMBA_ROLL_PERIOD - 1; // the scheduled roll tick
    game.update();

    assert_eq!(
        game.roombas[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.roomba_dirs[0], Direction::Right);
    assert_eq!(game.roomba_rolls, 1);
    assert_eq!(game.roomba_bumps, 0);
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
fn test_roomba_bumps_clockwise_when_blocked() {
    let mut game = roomba_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_roombas(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );
    game.obstacles.insert(Point {
        x: 11,
        y: 10,
    }); // a wall dead ahead

    game.tick_counter = Game::ROOMBA_ROLL_PERIOD - 1;
    game.update();

    assert_eq!(
        game.roombas[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked Roomba bumps clockwise (Right -> Down)"
    );
    assert_eq!(game.roomba_dirs[0], Direction::Down);
    assert_eq!(game.roomba_rolls, 1);
    assert_eq!(game.roomba_bumps, 1);
}

#[test]
fn test_roomba_never_rolls_onto_the_next_head_cell() {
    let mut game = roomba_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_roombas(
        &mut game,
        &[(
            Point {
                x: 21,
                y: 19,
            },
            Direction::Down,
        )],
    );
    // Box it in on every other side so the only open cell is the next head.
    game.obstacles.insert(Point {
        x: 20,
        y: 19,
    });
    game.obstacles.insert(Point {
        x: 22,
        y: 19,
    });
    game.obstacles.insert(Point {
        x: 21,
        y: 18,
    });

    game.tick_counter = Game::ROOMBA_ROLL_PERIOD - 1;
    game.update();

    assert_eq!(
        game.roombas[0],
        Point {
            x: 21,
            y: 19
        },
        "a Roomba must never roll onto the cell a snake is about to enter"
    );
    assert_eq!(game.roomba_rolls, 0);
    assert_eq!(game.roomba_bumps, 1, "boxed in, it bump-turns instead");
    assert_eq!(game.roomba_dirs[0], Direction::Left);
}

#[test]
fn test_roomba_vacuums_the_food_and_it_respawns() {
    let mut game = roomba_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    game.food = Point {
        x: 11,
        y: 10,
    };
    place_roombas(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
    );

    game.tick_counter = Game::ROOMBA_ROLL_PERIOD - 1;
    game.update();

    assert_eq!(
        game.roombas[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.roomba_vacuums, 1, "rolling over food vacuums it up");
    assert_ne!(
        game.food,
        Point {
            x: 11,
            y: 10
        },
        "the vacuumed food must respawn elsewhere"
    );
    assert!(!game.roombas.contains(&game.food), "respawned food never lands on a Roomba");
    assert!(
        !game.snake.body_map.contains_key(&game.food),
        "respawned food never lands on the snake"
    );
}

#[test]
fn test_roomba_entering_a_roomba_kills() {
    let mut game = roomba_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_roombas(
        &mut game,
        &[(
            Point {
                x: 11,
                y: 10,
            },
            Direction::Up,
        )],
    );

    game.tick_counter = 0; // tick 1: no roll
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a Roomba must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_roomba_deliveries_arrive_up_to_the_cap() {
    let mut game = roomba_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_roombas(&mut game, &[]);
    game.roomba_spawns = 0;

    game.tick_counter = Game::ROOMBA_SPAWN_PERIOD - 1; // the scheduled delivery
    game.update();

    assert_eq!(game.roombas.len(), 1, "a fresh Roomba must be delivered");
    assert_eq!(game.roomba_spawns, 1);
    assert!(game.obstacles.contains(&game.roombas[0]));

    // At the cap (40x40 -> 6) no further Roomba is delivered.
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
    place_roombas(&mut game, &full);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::ROOMBA_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.roombas.len(), 6, "Roombas must stay capped");
    assert_eq!(game.roomba_spawns, 1, "a capped delivery spawns nothing");
}

#[test]
fn test_roomba_tick_200_of_cycle_docks_every_roomba() {
    let mut game = roomba_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_roombas(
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
                Direction::Up,
            ),
        ],
    );
    game.roomba_jammed = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.roombas.is_empty(), "every Roomba must dock");
    assert!(game.roomba_dirs.is_empty(), "headings dock with them");
    assert!(!game.obstacles.contains(&Point {
        x: 20,
        y: 20
    }));
    assert!(!game.obstacles.contains(&Point {
        x: 22,
        y: 18
    }));
    assert_eq!(game.roomba_powerdowns, 2);
    assert_eq!(game.roomba_jammed, 0);
}

#[test]
fn test_roomba_eating_food_jams_the_roombas() {
    let mut game = roomba_game(30, 30);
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
    place_roombas(
        &mut game,
        &[(
            Point {
                x: 20,
                y: 20,
            },
            Direction::Right,
        )],
    );

    game.tick_counter = 0; // tick 1: no roll
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten");
    assert_eq!(game.roomba_jams, 1, "eating food must jam the Roombas");
    assert_eq!(game.roomba_jammed, Game::ROOMBA_JAM_TICKS);

    // While jammed, the roll tick moves nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::ROOMBA_ROLL_PERIOD - 1;
    game.update();
    assert_eq!(
        game.roombas[0],
        Point {
            x: 20,
            y: 20
        },
        "jammed Roombas do not roll"
    );
    assert_eq!(game.roomba_jammed, Game::ROOMBA_JAM_TICKS - 1);
}

#[test]
fn test_roomba_bot_never_enters_a_roomba() {
    let mut game = roomba_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.roombas.contains(&head),
                "the autopilot must never stand on a Roomba (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects Roomba cells outright.
    let roomba = Point {
        x: 5,
        y: 5,
    };
    place_roombas(&mut game, &[(roomba, Direction::Right)]);
    assert!(!game.is_safe_final_p(roomba, 0, 0), "is_safe_final_p must reject a Roomba cell");
}

#[test]
fn test_roomba_persists_through_history_rewind() {
    let mut game = roomba_game(30, 30);
    place_roombas(
        &mut game,
        &[
            (
                Point {
                    x: 12,
                    y: 12,
                },
                Direction::Down,
            ),
            (
                Point {
                    x: 18,
                    y: 9,
                },
                Direction::Left,
            ),
        ],
    );
    game.roomba_rolls = 7;
    game.roomba_bumps = 3;
    game.roomba_spawns = 5;
    game.roomba_vacuums = 2;
    game.roomba_jams = 1;
    game.roomba_jammed = 9;
    game.roomba_powerdowns = 4;
    game.save_history_state();
    place_roombas(&mut game, &[]);
    game.roomba_rolls = 0;
    game.roomba_bumps = 0;
    game.roomba_spawns = 0;
    game.roomba_vacuums = 0;
    game.roomba_jams = 0;
    game.roomba_jammed = 0;
    game.roomba_powerdowns = 0;

    game.rewind_time();

    assert_eq!(
        game.roombas,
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
    assert_eq!(game.roomba_dirs, vec![Direction::Down, Direction::Left]);
    assert_eq!(game.roomba_rolls, 7);
    assert_eq!(game.roomba_bumps, 3);
    assert_eq!(game.roomba_spawns, 5);
    assert_eq!(game.roomba_vacuums, 2);
    assert_eq!(game.roomba_jams, 1);
    assert_eq!(game.roomba_jammed, 9);
    assert_eq!(game.roomba_powerdowns, 4);
}
