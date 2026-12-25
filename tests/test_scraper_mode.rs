use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn scraper_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::Scraper;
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

fn place_scrapers(
    game: &mut Game,
    scrapers: &[(Point, Direction)],
    strips: &[(Point, u32)],
) {
    game.obstacles.clear();
    game.scrapers = scrapers.iter().map(|(p, _)| *p).collect();
    game.scraper_dirs = scrapers.iter().map(|(_, d)| *d).collect();
    game.scraper_strips = strips.iter().map(|(p, _)| *p).collect();
    game.scraper_strip_ttls = strips.iter().map(|(_, ttl)| *ttl).collect();
    for (p, _) in scrapers {
        game.obstacles.insert(*p);
    }
    for (p, _) in strips {
        game.obstacles.insert(*p);
    }
}

#[test]
fn test_scraper_reset_seeds_scrapers_fairly() {
    let game = scraper_game(30, 30);

    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    assert_eq!(game.scrapers.len(), 2, "reset must seed two scrapers");
    assert_eq!(game.scraper_dirs.len(), 2);
    assert!(game.scraper_strips.is_empty(), "the site starts strip-free");
    assert_eq!(game.scraper_spawns, 2);
    assert_eq!(game.scraper_drives, 0);
    assert_eq!(game.scraper_turns, 0);
    assert_eq!(game.scraper_drops, 0);
    assert_eq!(game.scraper_strip_expiries, 0);
    assert_eq!(game.scraper_bowl_stops, 0);
    assert_eq!(game.scraper_paused, 0);
    assert_eq!(game.scraper_haul_runs, 0);
    assert_eq!(game.scraper_clears, 0);
    let spawn = Point {
        x: 15,
        y: 15,
    };
    for scraper in &game.scrapers {
        assert!(
            game.obstacles.contains(scraper),
            "a scraper must be mirrored into obstacles: {scraper:?}"
        );
        assert!(
            !game.snake.body_map.contains_key(scraper),
            "a scraper must never sit on the snake: {scraper:?}"
        );
        assert_ne!(*scraper, game.food, "a scraper must never sit on the food");
        assert!(
            scraper
                .x
                .abs_diff(spawn.x)
                .saturating_add(scraper.y.abs_diff(spawn.y))
                >= 6,
            "a seeded scraper must keep its distance from the spawn: {scraper:?}"
        );
    }
}

#[test]
fn test_scraper_drives_in_its_heading() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scrapers(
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

    game.tick_counter = Game::SCRAPER_DRIVE_PERIOD - 1; // the scheduled drive tick
    game.update();

    assert_eq!(
        game.scrapers[0],
        Point {
            x: 11,
            y: 10
        }
    );
    assert_eq!(game.scraper_dirs[0], Direction::Right);
    assert_eq!(game.scraper_drives, 1);
    assert_eq!(game.scraper_turns, 0);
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
fn test_scraper_blocked_turns_clockwise() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scrapers(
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

    game.tick_counter = Game::SCRAPER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.scrapers[0],
        Point {
            x: 10,
            y: 11
        },
        "a blocked scraper turns clockwise and drives that way"
    );
    assert_eq!(game.scraper_dirs[0], Direction::Down);
    assert_eq!(game.scraper_drives, 1);
    assert_eq!(game.scraper_turns, 1);
}

#[test]
fn test_scraper_boxed_in_turns_clockwise_in_place() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scrapers(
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

    game.tick_counter = Game::SCRAPER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.scrapers[0],
        Point {
            x: 10,
            y: 10
        },
        "boxed in, it stays put"
    );
    assert_eq!(game.scraper_dirs[0], Direction::Down, "but it turns clockwise");
    assert_eq!(game.scraper_drives, 0);
    assert_eq!(game.scraper_turns, 1);
}

#[test]
fn test_scraper_never_drives_onto_the_next_head_cell() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20); // about to enter (21, 20)
    place_scrapers(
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

    game.tick_counter = Game::SCRAPER_DRIVE_PERIOD - 1;
    game.update();

    assert_eq!(
        game.scrapers[0],
        Point {
            x: 22,
            y: 19
        },
        "a scraper must turn rather than drive onto the next-head cell"
    );
    assert_eq!(game.scraper_dirs[0], Direction::Up);
    assert_eq!(game.scraper_turns, 1);
}

#[test]
fn test_scraper_cuts_a_strip_behind_itself() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scrapers(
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

    game.tick_counter = Game::SCRAPER_DROP_PERIOD - 1; // drop tick, no drive
    game.update();

    assert_eq!(
        game.scrapers[0],
        Point {
            x: 10,
            y: 10
        },
        "the scraper does not drive on the drop tick"
    );
    assert_eq!(
        game.scraper_strips,
        vec![Point {
            x: 9,
            y: 10
        }],
        "it scrapes a strip behind itself"
    );
    assert_eq!(game.scraper_strip_ttls, vec![Game::SCRAPER_STRIP_TTL]);
    assert_eq!(game.scraper_drops, 1);
    assert!(
        game.obstacles.contains(&Point {
            x: 9,
            y: 10
        }),
        "a scraped strip must be mirrored into obstacles"
    );
}

#[test]
fn test_scraper_strips_expire_and_leave_obstacles() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scrapers(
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
        game.scraper_strips,
        vec![Point {
            x: 13,
            y: 12
        }],
        "the spent scraped strip expires away, the fresh one stays"
    );
    assert_eq!(game.scraper_strip_ttls, vec![4], "scraped strips expire every tick");
    assert_eq!(game.scraper_strip_expiries, 1);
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
fn test_scraper_strips_stay_capped() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    // 30x30 scraped strip cap is clamp(900/80, 8, 16) = 11.
    let strips: Vec<(Point, u32)> = (0..11)
        .map(|i| {
            (
                Point {
                    x: 3 + i,
                    y: 3,
                },
                Game::SCRAPER_STRIP_TTL,
            )
        })
        .collect();
    place_scrapers(
        &mut game,
        &[(
            Point {
                x: 10,
                y: 10,
            },
            Direction::Right,
        )],
        &strips,
    );

    game.tick_counter = Game::SCRAPER_DROP_PERIOD - 1;
    game.update();

    assert_eq!(game.scraper_strips.len(), 11, "scraped strips must stay capped");
    assert_eq!(game.scraper_drops, 0, "a capped drop drops nothing");
}

#[test]
fn test_scraper_entering_a_scraper_kills() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_scrapers(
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
        "entering a scraper must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_scraper_entering_a_strip_kills() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    park_snake(&mut game, 10, 10); // about to enter (11, 10)
    place_scrapers(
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
            Game::SCRAPER_STRIP_TTL,
        )],
    );

    game.tick_counter = 0;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a scraped strip must kill like a wall (head: {:?})",
        game.snake.head()
    );
}

#[test]
fn test_scraper_arrivals_come_up_to_the_cap() {
    let mut game = scraper_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    park_snake(&mut game, 20, 20);
    place_scrapers(&mut game, &[], &[]);
    game.scraper_spawns = 0;

    game.tick_counter = Game::SCRAPER_SPAWN_PERIOD - 1; // the scheduled arrival
    game.update();

    assert_eq!(game.scrapers.len(), 1, "a fresh scraper must roll in");
    assert_eq!(game.scraper_spawns, 1);
    assert!(game.obstacles.contains(&game.scrapers[0]));

    // At the cap (40x40 -> 6) no further scraper arrives.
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
    place_scrapers(&mut game, &full, &[]);
    park_snake(&mut game, 20, 20);
    game.tick_counter = Game::SCRAPER_SPAWN_PERIOD * 2 - 1;
    game.update();
    assert_eq!(game.scrapers.len(), 6, "scrapers must stay capped");
    assert_eq!(game.scraper_spawns, 1, "a capped arrival spawns nothing");
}

#[test]
fn test_scraper_tick_200_of_cycle_is_haul_run() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 10, 10);
    place_scrapers(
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
    game.scraper_paused = 5;

    game.tick_counter = 199; // tick 200 of the 250-tick cycle
    game.update();

    assert!(game.scrapers.is_empty(), "every scraper must head in");
    assert!(game.scraper_dirs.is_empty(), "headings go with them");
    assert!(game.scraper_strips.is_empty(), "the site is cleared");
    assert_eq!(game.scraper_strip_ttls.len(), 0);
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
    assert_eq!(game.scraper_haul_runs, 2);
    assert_eq!(game.scraper_paused, 0);
}

#[test]
fn test_scraper_eating_food_triggers_the_chain_stop_and_clears_strips() {
    let mut game = scraper_game(30, 30);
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
    place_scrapers(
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
    assert_eq!(game.scraper_bowl_stops, 1, "eating food must trigger the bowl stop");
    assert_eq!(game.scraper_paused, Game::SCRAPER_BOWL_STOP_TICKS);
    assert!(game.scraper_strips.is_empty(), "the bowl stop clears the scraped strips away");
    assert_eq!(game.scraper_clears, 2);
    assert!(!game.obstacles.contains(&Point {
        x: 18,
        y: 18
    }));

    // While paused, the drop tick moves and drops nothing.
    park_snake(&mut game, 10, 15);
    game.tick_counter = Game::SCRAPER_DROP_PERIOD - 1;
    game.update();
    assert_eq!(
        game.scrapers[0],
        Point {
            x: 20,
            y: 20
        },
        "paused scrapers do not drive"
    );
    assert!(game.scraper_strips.is_empty(), "paused scrapers do not drive strips");
    assert_eq!(game.scraper_paused, Game::SCRAPER_BOWL_STOP_TICKS - 1);
}

#[test]
fn test_scraper_strips_expire_while_paused() {
    let mut game = scraper_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    pin_ambient_spawners(&mut game);
    park_snake(&mut game, 20, 20);
    place_scrapers(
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
    game.scraper_paused = 5;

    game.tick_counter = 0;
    game.update();

    assert!(game.scraper_strips.is_empty(), "scraped strips expire even while paused");
    assert_eq!(game.scraper_strip_expiries, 1);
    assert_eq!(game.scraper_paused, 4);
}

#[test]
fn test_scraper_bot_never_enters_a_scraper_or_strip() {
    let mut game = scraper_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..300 {
        game.update();
        keep_playing(&mut game);
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                !game.scrapers.contains(&head),
                "the autopilot must never stand on a scraper (head: {head:?})"
            );
            assert!(
                !game.scraper_strips.contains(&head),
                "the autopilot must never stand on a scraped strip (head: {head:?})"
            );
        }
    }

    // The verified-safe check rejects scraper and spoil-heap cells outright.
    let scraper = Point {
        x: 5,
        y: 5,
    };
    let strip_cell = Point {
        x: 6,
        y: 5,
    };
    place_scrapers(
        &mut game,
        &[(scraper, Direction::Right)],
        &[(strip_cell, Game::SCRAPER_STRIP_TTL)],
    );
    assert!(
        !game.is_safe_final_p(scraper, 0, 0),
        "is_safe_final_p must reject a scraper cell"
    );
    assert!(
        !game.is_safe_final_p(strip_cell, 0, 0),
        "is_safe_final_p must reject a spoil-heap cell"
    );
}

#[test]
fn test_scraper_persists_through_history_rewind() {
    let mut game = scraper_game(30, 30);
    place_scrapers(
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
    game.scraper_drives = 7;
    game.scraper_turns = 3;
    game.scraper_spawns = 5;
    game.scraper_drops = 2;
    game.scraper_strip_expiries = 1;
    game.scraper_bowl_stops = 4;
    game.scraper_paused = 9;
    game.scraper_haul_runs = 6;
    game.scraper_clears = 8;
    game.save_history_state();
    place_scrapers(&mut game, &[], &[]);
    game.scraper_drives = 0;
    game.scraper_turns = 0;
    game.scraper_spawns = 0;
    game.scraper_drops = 0;
    game.scraper_strip_expiries = 0;
    game.scraper_bowl_stops = 0;
    game.scraper_paused = 0;
    game.scraper_haul_runs = 0;
    game.scraper_clears = 0;

    game.rewind_time();

    assert_eq!(
        game.scrapers,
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
    assert_eq!(game.scraper_dirs, vec![Direction::Right, Direction::Down]);
    assert_eq!(
        game.scraper_strips,
        vec![Point {
            x: 11,
            y: 12
        }]
    );
    assert_eq!(game.scraper_strip_ttls, vec![42]);
    assert_eq!(game.scraper_drives, 7);
    assert_eq!(game.scraper_turns, 3);
    assert_eq!(game.scraper_spawns, 5);
    assert_eq!(game.scraper_drops, 2);
    assert_eq!(game.scraper_strip_expiries, 1);
    assert_eq!(game.scraper_bowl_stops, 4);
    assert_eq!(game.scraper_paused, 9);
    assert_eq!(game.scraper_haul_runs, 6);
    assert_eq!(game.scraper_clears, 8);
}
