use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn guardrail_installer_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::GuardrailInstaller;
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

fn place_guardrail_installers(
    game: &mut Game,
    guardrail_installers: &[(Point, Direction)],
    rail_sections: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.guardrail_installers = guardrail_installers.iter().map(|(p, _)| *p).collect();
    game.guardrail_installer_dirs = guardrail_installers.iter().map(|(_, d)| *d).collect();
    game.guardrail_installer_rail_sections = rail_sections.iter().map(|(p, _)| *p).collect();
    game.guardrail_installer_rail_section_ttls = rail_sections.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in guardrail_installers {
        game.obstacles.insert(*p);
    }
    for (p, _) in rail_sections {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_guardrail_installer_reset_seeds_guardrail_installers_fairly() {
    let game = guardrail_installer_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.guardrail_installers.len(), 2, "reset must seed two guardrail installers");
    assert_eq!(game.guardrail_installer_dirs.len(), 2);
    assert!(game.guardrail_installer_rail_sections.is_empty(), "the site starts rail-section-free");
    assert_eq!(game.guardrail_installer_spawns, 2);
    assert_eq!(game.guardrail_installer_drives, 0);
    assert_eq!(game.guardrail_installer_turns, 0);
    assert_eq!(game.guardrail_installer_drops, 0);
    assert_eq!(game.guardrail_installer_rail_section_expiries, 0);
    assert_eq!(game.guardrail_installer_post_stops, 0);
    assert_eq!(game.guardrail_installer_paused, 0);
    assert_eq!(game.guardrail_installer_fitting_runs, 0);
    assert_eq!(game.guardrail_installer_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for guardrail_installer in &game.guardrail_installers {
        assert!(
            game.obstacles.contains(guardrail_installer),
            "a guardrail installer must be mirrored into obstacles: {guardrail_installer:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(guardrail_installer),
            "a guardrail installer must never sit on the snake: {guardrail_installer:?}"
        );
        assert_ne!(*guardrail_installer, game.food, "a guardrail installer must never sit on the food");
        assert!(
            guardrail_installer
                .x
                .abs_diff(spawn.x)
                .saturating_add(guardrail_installer.y.abs_diff(spawn.y))
                >= 6,
            "a seeded guardrail installer must keep its distance from the spawn: {guardrail_installer:?}"
        );
    }
}

#[test]
fn test_guardrail_installer_drives_in_its_heading() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(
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

    game.tick_counter = Game::GUARDRAIL_INSTALLER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.guardrail_installers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.guardrail_installer_dirs[0], Direction::Right);
    assert_eq!(game.guardrail_installer_drives, 1);
    assert_eq!(game.guardrail_installer_turns, 0);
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
fn test_guardrail_installer_blocked_turns_clockwise() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(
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

    game.tick_counter = Game::GUARDRAIL_INSTALLER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.guardrail_installers[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked guardrail installer turns clockwise and drives that way"
    );
    assert_eq!(game.guardrail_installer_dirs[0], Direction::Down);
    assert_eq!(game.guardrail_installer_drives, 1);
    assert_eq!(game.guardrail_installer_turns, 1);
}

#[test]
fn test_guardrail_installer_boxed_in_turns_clockwise_in_place() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(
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

    game.tick_counter = Game::GUARDRAIL_INSTALLER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.guardrail_installers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.guardrail_installer_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.guardrail_installer_drives, 0);
    assert_eq!(game.guardrail_installer_turns, 1);
}

#[test]
fn test_guardrail_installer_never_drives_onto_the_next_head_cell() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_guardrail_installers(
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

    game.tick_counter = Game::GUARDRAIL_INSTALLER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.guardrail_installers[0],
        Point {
            x: 22,
            y: 19
        },
        "a guardrail installer must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.guardrail_installer_dirs[0], Direction::Up);
    assert_eq!(game.guardrail_installer_turns, 1);
}

#[test]
fn test_guardrail_installer_drops_a_rail_section_behind_itself() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(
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

    game.tick_counter = Game::GUARDRAIL_INSTALLER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.guardrail_installers[0],
        Point {
            x: 10,
            y: 10
        },
        "the guardrail installer does not drive on the drop tick"
    );
    assert_eq!(
        game.guardrail_installer_rail_sections,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a rail section behind itself"
    );
    assert_eq!(game.guardrail_installer_rail_section_ttls, vec![Game::GUARDRAIL_INSTALLER_RAIL_SECTION_TTL]);
    assert_eq!(game.guardrail_installer_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a rail section must be mirrored into obstacles"
    );
}

#[test]
fn test_guardrail_installer_rail_sections_expire_and_leave_obstacles() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(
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
        game.guardrail_installer_rail_sections,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent rail section expires away, the fresh one stays"
    );
    assert_eq!(game.guardrail_installer_rail_section_ttls, vec![4], "rail sections expire every tick");
    assert_eq!(game.guardrail_installer_rail_section_expiries, 1);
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
fn test_guardrail_installer_rail_sections_stay_capped() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 rail section cap is clamp(900/80, 8, 16) = 11.
    let rail_sections: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::GUARDRAIL_INSTALLER_RAIL_SECTION_TTL,
            )
        })
        .collect();
    place_guardrail_installers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &rail_sections,
    );

    game.tick_counter = Game::GUARDRAIL_INSTALLER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.guardrail_installer_rail_sections.len(), 11, "rail sections must stay capped");
    assert_eq!(game.guardrail_installer_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_guardrail_installer_entering_a_guardrail_installer_kills() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_guardrail_installers(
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
        "entering a guardrail installer must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_guardrail_installer_entering_a_rail_section_kills() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_guardrail_installers(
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
            Game::GUARDRAIL_INSTALLER_RAIL_SECTION_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a rail section must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_guardrail_installer_arrivals_come_up_to_the_cap() {
    let mut game = guardrail_installer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(&mut game, &[], &[]);
    game.guardrail_installer_spawns = 0;

    game.tick_counter = Game::GUARDRAIL_INSTALLER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.guardrail_installers.len(), 1, "a fresh guardrail installer must roll in");
    assert_eq!(game.guardrail_installer_spawns, 1);
    assert!(game.obstacles.contains(&game.guardrail_installers[0]));

    // At the cap (40x40 -> 6) no further guardrail installer arrives.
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
    place_guardrail_installers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::GUARDRAIL_INSTALLER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.guardrail_installers.len(), 6, "guardrail installers must stay capped");
    assert_eq!(game.guardrail_installer_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_guardrail_installer_tick_200_of_cycle_is_fitting_run() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_guardrail_installers(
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
    game.guardrail_installer_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.guardrail_installers.is_empty(), "every guardrail installer must head in");
    assert!(game.guardrail_installer_dirs.is_empty(), "headings go with them");
    assert!(game.guardrail_installer_rail_sections.is_empty(), "the site is cleared");
    assert_eq!(game.guardrail_installer_rail_section_ttls.len(), 0);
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
    assert_eq!(game.guardrail_installer_fitting_runs, 2);
    assert_eq!(game.guardrail_installer_paused, 0);
}

#[test]
fn test_guardrail_installer_eating_food_triggers_the_post_stop_and_clears_rail_sections() {
    let mut game = guardrail_installer_game(30, 30);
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
    place_guardrail_installers(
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
    assert_eq!(game.guardrail_installer_post_stops, 1, "eating food must trigger the post stop");
    assert_eq!(game.guardrail_installer_paused, Game::GUARDRAIL_INSTALLER_POST_STOP_TICKS);
    assert!(game.guardrail_installer_rail_sections.is_empty(), "the post stop clears the rail sections away");
    assert_eq!(game.guardrail_installer_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::GUARDRAIL_INSTALLER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.guardrail_installers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused guardrail installers do not drive"
    );
    assert!(game.guardrail_installer_rail_sections.is_empty(), "paused guardrail installers do not drive rail sections");
    assert_eq!(game.guardrail_installer_paused, Game::GUARDRAIL_INSTALLER_POST_STOP_TICKS - 1);
}

#[test]
fn test_guardrail_installer_rail_sections_expire_while_paused() {
    let mut game = guardrail_installer_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_guardrail_installers(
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
    game.guardrail_installer_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.guardrail_installer_rail_sections.is_empty(), "rail sections expire even while paused");
    assert_eq!(game.guardrail_installer_rail_section_expiries, 1);
    assert_eq!(game.guardrail_installer_paused, 4);
}

#[test]
fn test_guardrail_installer_bot_never_enters_a_guardrail_installer_or_rail_section() {
    let mut game = guardrail_installer_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.guardrail_installers.contains(&head),
                "the autopilot must never stand on a guardrail installer (head: {head:?})"
            );
            assert!(
                !game.guardrail_installer_rail_sections.contains(&head),
                "the autopilot must never stand on a rail section (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects guardrail installer and rail section cells outright.
    let guardrail_installer = Point {
        x: 5,
        y: 5,
    };
    let rail_section_cell = Point {
        x: 6,
        y: 5,
    };
    place_guardrail_installers(
        &mut game,
        &[(guardrail_installer, Direction::Right)],
        &[(rail_section_cell, Game::GUARDRAIL_INSTALLER_RAIL_SECTION_TTL)],
    );
    assert!(
        !game.is_safe_final_p(guardrail_installer, 0, 0),
        "is_safe_final_p must reject a guardrail installer cell"
    );
    assert!(
        !game.is_safe_final_p(rail_section_cell, 0, 0),
        "is_safe_final_p must reject a rail section cell"
    );
}

#[test]
fn test_guardrail_installer_persists_through_history_rewind() {
    let mut game = guardrail_installer_game(30, 30);
    place_guardrail_installers(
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
    game.guardrail_installer_drives = 7;
    game.guardrail_installer_turns = 3;
    game.guardrail_installer_spawns = 5;
    game.guardrail_installer_drops = 2;
    game.guardrail_installer_rail_section_expiries = 1;
    game.guardrail_installer_post_stops = 4;
    game.guardrail_installer_paused = 9;
    game.guardrail_installer_fitting_runs = 6;
    game.guardrail_installer_clears = 8;
    game.save_history_state();
    place_guardrail_installers(&mut game, &[], &[]);
    game.guardrail_installer_drives = 0;
    game.guardrail_installer_turns = 0;
    game.guardrail_installer_spawns = 0;
    game.guardrail_installer_drops = 0;
    game.guardrail_installer_rail_section_expiries = 0;
    game.guardrail_installer_post_stops = 0;
    game.guardrail_installer_paused = 0;
    game.guardrail_installer_fitting_runs = 0;
    game.guardrail_installer_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.guardrail_installers,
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
    assert_eq!(game.guardrail_installer_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.guardrail_installer_rail_sections,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.guardrail_installer_rail_section_ttls, vec![42]);
    assert_eq!(game.guardrail_installer_drives, 7);
    assert_eq!(game.guardrail_installer_turns, 3);
    assert_eq!(game.guardrail_installer_spawns, 5);
    assert_eq!(game.guardrail_installer_drops, 2);
    assert_eq!(game.guardrail_installer_rail_section_expiries, 1);
    assert_eq!(game.guardrail_installer_post_stops, 4);
    assert_eq!(game.guardrail_installer_paused, 9);
    assert_eq!(game.guardrail_installer_fitting_runs, 6);
    assert_eq!(game.guardrail_installer_clears, 8);
}
