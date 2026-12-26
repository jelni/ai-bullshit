use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn slipform_paver_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::SlipformPaver;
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

fn place_slipform_pavers(
    game: &mut Game,
    slipform_pavers: &[(Point, Direction)],
    curb_sections: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.slipform_pavers = slipform_pavers.iter().map(|(p, _)| *p).collect();
    game.slipform_paver_dirs = slipform_pavers.iter().map(|(_, d)| *d).collect();
    game.slipform_paver_curb_sections = curb_sections.iter().map(|(p, _)| *p).collect();
    game.slipform_paver_curb_section_ttls = curb_sections.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in slipform_pavers {
        game.obstacles.insert(*p);
    }
    for (p, _) in curb_sections {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_slipform_paver_reset_seeds_slipform_pavers_fairly() {
    let game = slipform_paver_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.slipform_pavers.len(), 2, "reset must seed two slipform pavers");
    assert_eq!(game.slipform_paver_dirs.len(), 2);
    assert!(game.slipform_paver_curb_sections.is_empty(), "the site starts curb-section-free");
    assert_eq!(game.slipform_paver_spawns, 2);
    assert_eq!(game.slipform_paver_drives, 0);
    assert_eq!(game.slipform_paver_turns, 0);
    assert_eq!(game.slipform_paver_drops, 0);
    assert_eq!(game.slipform_paver_curb_section_expiries, 0);
    assert_eq!(game.slipform_paver_mold_stops, 0);
    assert_eq!(game.slipform_paver_paused, 0);
    assert_eq!(game.slipform_paver_paving_runs, 0);
    assert_eq!(game.slipform_paver_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for slipform_paver in &game.slipform_pavers {
        assert!(
            game.obstacles.contains(slipform_paver),
            "a slipform paver must be mirrored into obstacles: {slipform_paver:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(slipform_paver),
            "a slipform paver must never sit on the snake: {slipform_paver:?}"
        );
        assert_ne!(*slipform_paver, game.food, "a slipform paver must never sit on the food");
        assert!(
            slipform_paver
                .x
                .abs_diff(spawn.x)
                .saturating_add(slipform_paver.y.abs_diff(spawn.y))
                >= 6,
            "a seeded slipform paver must keep its distance from the spawn: {slipform_paver:?}"
        );
    }
}

#[test]
fn test_slipform_paver_drives_in_its_heading() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(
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

    game.tick_counter = Game::SLIPFORM_PAVER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.slipform_pavers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.slipform_paver_dirs[0], Direction::Right);
    assert_eq!(game.slipform_paver_drives, 1);
    assert_eq!(game.slipform_paver_turns, 0);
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
fn test_slipform_paver_blocked_turns_clockwise() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(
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

    game.tick_counter = Game::SLIPFORM_PAVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.slipform_pavers[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked slipform paver turns clockwise and drives that way"
    );
    assert_eq!(game.slipform_paver_dirs[0], Direction::Down);
    assert_eq!(game.slipform_paver_drives, 1);
    assert_eq!(game.slipform_paver_turns, 1);
}

#[test]
fn test_slipform_paver_boxed_in_turns_clockwise_in_place() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(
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

    game.tick_counter = Game::SLIPFORM_PAVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.slipform_pavers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.slipform_paver_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.slipform_paver_drives, 0);
    assert_eq!(game.slipform_paver_turns, 1);
}

#[test]
fn test_slipform_paver_never_drives_onto_the_next_head_cell() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_slipform_pavers(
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

    game.tick_counter = Game::SLIPFORM_PAVER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.slipform_pavers[0],
        Point {
            x: 22,
            y: 19
        },
        "a slipform paver must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.slipform_paver_dirs[0], Direction::Up);
    assert_eq!(game.slipform_paver_turns, 1);
}

#[test]
fn test_slipform_paver_drops_a_curb_section_behind_itself() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(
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

    game.tick_counter = Game::SLIPFORM_PAVER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.slipform_pavers[0],
        Point {
            x: 10,
            y: 10
        },
        "the slipform paver does not drive on the drop tick"
    );
    assert_eq!(
        game.slipform_paver_curb_sections,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it drops a curb section behind itself"
    );
    assert_eq!(game.slipform_paver_curb_section_ttls, vec![Game::SLIPFORM_PAVER_CURB_SECTION_TTL]);
    assert_eq!(game.slipform_paver_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a curb section must be mirrored into obstacles"
    );
}

#[test]
fn test_slipform_paver_curb_sections_expire_and_leave_obstacles() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(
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
        game.slipform_paver_curb_sections,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent curb section expires away, the fresh one stays"
    );
    assert_eq!(game.slipform_paver_curb_section_ttls, vec![4], "curb sections expire every tick");
    assert_eq!(game.slipform_paver_curb_section_expiries, 1);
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
fn test_slipform_paver_curb_sections_stay_capped() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 curb section cap is clamp(900/80, 8, 16) = 11.
    let curb_sections: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::SLIPFORM_PAVER_CURB_SECTION_TTL,
            )
        })
        .collect();
    place_slipform_pavers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &curb_sections,
    );

    game.tick_counter = Game::SLIPFORM_PAVER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.slipform_paver_curb_sections.len(), 11, "curb sections must stay capped");
    assert_eq!(game.slipform_paver_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_slipform_paver_entering_a_slipform_paver_kills() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_slipform_pavers(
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
        "entering a slipform paver must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_slipform_paver_entering_a_curb_section_kills() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_slipform_pavers(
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
            Game::SLIPFORM_PAVER_CURB_SECTION_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a curb section must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_slipform_paver_arrivals_come_up_to_the_cap() {
    let mut game = slipform_paver_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(&mut game, &[], &[]);
    game.slipform_paver_spawns = 0;

    game.tick_counter = Game::SLIPFORM_PAVER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.slipform_pavers.len(), 1, "a fresh slipform paver must roll in");
    assert_eq!(game.slipform_paver_spawns, 1);
    assert!(game.obstacles.contains(&game.slipform_pavers[0]));

    // At the cap (40x40 -> 6) no further slipform paver arrives.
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
    place_slipform_pavers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::SLIPFORM_PAVER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.slipform_pavers.len(), 6, "slipform pavers must stay capped");
    assert_eq!(game.slipform_paver_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_slipform_paver_tick_200_of_cycle_is_paving_run() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_slipform_pavers(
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
    game.slipform_paver_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.slipform_pavers.is_empty(), "every slipform paver must head in");
    assert!(game.slipform_paver_dirs.is_empty(), "headings go with them");
    assert!(game.slipform_paver_curb_sections.is_empty(), "the site is cleared");
    assert_eq!(game.slipform_paver_curb_section_ttls.len(), 0);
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
    assert_eq!(game.slipform_paver_paving_runs, 2);
    assert_eq!(game.slipform_paver_paused, 0);
}

#[test]
fn test_slipform_paver_eating_food_triggers_the_mold_stop_and_clears_curb_sections() {
    let mut game = slipform_paver_game(30, 30);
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
    place_slipform_pavers(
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
    assert_eq!(game.slipform_paver_mold_stops, 1, "eating food must trigger the mold stop");
    assert_eq!(game.slipform_paver_paused, Game::SLIPFORM_PAVER_MOLD_STOP_TICKS);
    assert!(game.slipform_paver_curb_sections.is_empty(), "the mold stop clears the curb sections away");
    assert_eq!(game.slipform_paver_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::SLIPFORM_PAVER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.slipform_pavers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused slipform pavers do not drive"
    );
    assert!(game.slipform_paver_curb_sections.is_empty(), "paused slipform pavers do not drive curb sections");
    assert_eq!(game.slipform_paver_paused, Game::SLIPFORM_PAVER_MOLD_STOP_TICKS - 1);
}

#[test]
fn test_slipform_paver_curb_sections_expire_while_paused() {
    let mut game = slipform_paver_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_slipform_pavers(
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
    game.slipform_paver_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.slipform_paver_curb_sections.is_empty(), "curb sections expire even while paused");
    assert_eq!(game.slipform_paver_curb_section_expiries, 1);
    assert_eq!(game.slipform_paver_paused, 4);
}

#[test]
fn test_slipform_paver_bot_never_enters_a_slipform_paver_or_curb_section() {
    let mut game = slipform_paver_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.slipform_pavers.contains(&head),
                "the autopilot must never stand on a slipform paver (head: {head:?})"
            );
            assert!(
                !game.slipform_paver_curb_sections.contains(&head),
                "the autopilot must never stand on a curb section (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects slipform paver and curb section cells outright.
    let slipform_paver = Point {
        x: 5,
        y: 5,
    };
    let curb_section_cell = Point {
        x: 6,
        y: 5,
    };
    place_slipform_pavers(
        &mut game,
        &[(slipform_paver, Direction::Right)],
        &[(curb_section_cell, Game::SLIPFORM_PAVER_CURB_SECTION_TTL)],
    );
    assert!(
        !game.is_safe_final_p(slipform_paver, 0, 0),
        "is_safe_final_p must reject a slipform paver cell"
    );
    assert!(
        !game.is_safe_final_p(curb_section_cell, 0, 0),
        "is_safe_final_p must reject a curb section cell"
    );
}

#[test]
fn test_slipform_paver_persists_through_history_rewind() {
    let mut game = slipform_paver_game(30, 30);
    place_slipform_pavers(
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
    game.slipform_paver_drives = 7;
    game.slipform_paver_turns = 3;
    game.slipform_paver_spawns = 5;
    game.slipform_paver_drops = 2;
    game.slipform_paver_curb_section_expiries = 1;
    game.slipform_paver_mold_stops = 4;
    game.slipform_paver_paused = 9;
    game.slipform_paver_paving_runs = 6;
    game.slipform_paver_clears = 8;
    game.save_history_state();
    place_slipform_pavers(&mut game, &[], &[]);
    game.slipform_paver_drives = 0;
    game.slipform_paver_turns = 0;
    game.slipform_paver_spawns = 0;
    game.slipform_paver_drops = 0;
    game.slipform_paver_curb_section_expiries = 0;
    game.slipform_paver_mold_stops = 0;
    game.slipform_paver_paused = 0;
    game.slipform_paver_paving_runs = 0;
    game.slipform_paver_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.slipform_pavers,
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
    assert_eq!(game.slipform_paver_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.slipform_paver_curb_sections,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.slipform_paver_curb_section_ttls, vec![42]);
    assert_eq!(game.slipform_paver_drives, 7);
    assert_eq!(game.slipform_paver_turns, 3);
    assert_eq!(game.slipform_paver_spawns, 5);
    assert_eq!(game.slipform_paver_drops, 2);
    assert_eq!(game.slipform_paver_curb_section_expiries, 1);
    assert_eq!(game.slipform_paver_mold_stops, 4);
    assert_eq!(game.slipform_paver_paused, 9);
    assert_eq!(game.slipform_paver_paving_runs, 6);
    assert_eq!(game.slipform_paver_clears, 8);
}
