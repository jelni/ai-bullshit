use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, SolarFlareState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn solar_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SolarFlare;
    game.reset();
    game.xp_to_next_level = u32::MAX;
    game
}

fn prepare_single_tick(game: &mut Game) {
    game.auto_pilot = false;
    game.obstacles.clear();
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
    game.food = Point {
        x: game.width - 5,
        y: game.height - 5,
    };
    game.state = GameState::Playing;
}

fn place_snake(game: &mut Game, x: u16, y: u16) {
    game.snake = Snake::new(Point {
        x,
        y,
    });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
}

fn keep_playing(game: &mut Game) {
    if game.state != GameState::Playing && game.lives > 0 {
        game.state = GameState::Playing;
    }
}

#[test]
fn reset_seeds_a_fair_core_and_clears_the_sky() {
    let game = solar_game(30, 30);
    let core = game.solar_flare.core.expect("core should be seeded");
    let spawn = Point {
        x: 15,
        y: 15,
    };

    assert_eq!(game.weather, Weather::Clear);
    assert_eq!(
        game.solar_flare,
        SolarFlareState {
            core: Some(core),
            ..SolarFlareState::default()
        }
    );
    assert!(!game.obstacles.contains(&core));
    assert!(!game.snake.body_map.contains_key(&core));
    assert_ne!(core, game.food);
    assert!(core.x.abs_diff(spawn.x) + core.y.abs_diff(spawn.y) >= 6);
}

#[test]
fn cross_geometry_covers_only_the_interior_row_and_column() {
    let mut game = solar_game(30, 30);
    let core = Point {
        x: 10,
        y: 12,
    };
    game.solar_flare.core = Some(core);

    let cells = game.solar_cross_cells(core);

    assert_eq!(cells.len(), 55);
    assert!(cells.contains(&core));
    assert!(cells.iter().all(|p| p.x == core.x || p.y == core.y));
    assert!(
        cells
            .iter()
            .all(|p| { p.x > 0 && p.x < game.width - 1 && p.y > 0 && p.y < game.height - 1 })
    );
}

#[test]
fn charge_telegraphs_for_four_ticks_then_fires_for_two_ticks() {
    let mut game = solar_game(40, 40);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 20, 20);
    game.solar_flare.core = Some(Point {
        x: 5,
        y: 5,
    });
    game.tick_counter = 15;

    game.update();
    assert_eq!(game.tick_counter, 16);
    assert_eq!(game.solar_flare.charge, 4);
    assert!(!game.solar_warning_cells().is_empty());
    assert!(game.solar_flare.blast.is_empty());

    for expected in [3, 2, 1] {
        game.update();
        assert_eq!(game.solar_flare.charge, expected);
        assert!(game.solar_flare.blast.is_empty());
    }

    game.update();
    assert_eq!(game.tick_counter, 20);
    assert_eq!(game.solar_flare.charge, 0);
    assert_eq!(game.solar_flare.flares, 1);
    assert_eq!(game.solar_flare.blast_ttl, 2);
    assert!(!game.solar_flare.blast.is_empty());

    game.update();
    assert_eq!(game.solar_flare.blast_ttl, 1);
    assert!(!game.solar_flare.blast.is_empty());
    game.update();
    assert_eq!(game.solar_flare.blast_ttl, 0);
    assert!(game.solar_flare.blast.is_empty());
}

#[test]
fn warning_cells_are_not_lethal() {
    let mut game = solar_game(30, 30);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 10, 5);
    game.solar_flare.core = Some(Point {
        x: 5,
        y: 5,
    });
    game.solar_flare.charge = 2;
    game.tick_counter = 0;
    let lives = game.lives;

    game.update();

    assert_eq!(
        game.snake.head(),
        Point {
            x: 11,
            y: 5
        }
    );
    assert_eq!(game.lives, lives);
    assert!(game.state == GameState::Playing);
    assert!(game.solar_flare.blast.is_empty());
}

#[test]
fn active_blast_kills_on_entry() {
    let mut game = solar_game(30, 30);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 10, 10);
    game.lives = 1;
    game.solar_flare.core = Some(Point {
        x: 5,
        y: 5,
    });
    game.solar_flare.blast.insert(Point {
        x: 11,
        y: 10,
    });
    game.solar_flare.blast_ttl = 2;
    game.tick_counter = 0;

    game.update();

    assert_eq!(game.lives, 0);
    assert!(game.state != GameState::Playing);
}

#[test]
fn unsafe_blast_fizzles_instead_of_overlapping_a_snake() {
    let mut game = solar_game(30, 30);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 10, 5);
    game.solar_flare.core = Some(Point {
        x: 5,
        y: 5,
    });
    game.solar_flare.charge = 1;
    game.tick_counter = 0;
    let lives = game.lives;

    game.update();

    assert_eq!(game.solar_flare.fizzles, 1);
    assert_eq!(game.solar_flare.flares, 0);
    assert!(game.solar_flare.blast.is_empty());
    assert_eq!(game.solar_flare.blast_ttl, 0);
    assert_eq!(game.lives, lives);
}

#[test]
fn relocation_moves_the_core_to_a_fair_cell() {
    let mut game = solar_game(40, 40);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 20, 20);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    let old_core = Point {
        x: 5,
        y: 5,
    };
    game.solar_flare.core = Some(old_core);
    game.solar_flare.charge = 3;
    game.tick_counter = 31;
    let head = game.snake.head();

    game.update();

    let new_core = game.solar_flare.core.expect("core should remain present");
    assert_eq!(game.tick_counter, 32);
    assert_eq!(game.solar_flare.relocations, 1);
    assert_ne!(new_core, old_core);
    assert_eq!(game.solar_flare.charge, 0);
    assert!(game.solar_flare.blast.is_empty());
    assert!(!game.snake.body_map.contains_key(&new_core));
    assert!(new_core.x.abs_diff(head.x) + new_core.y.abs_diff(head.y) >= 4);
}

#[test]
fn eating_food_cools_and_cancels_the_charge() {
    let mut game = solar_game(30, 30);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 10, 10);
    game.food = Point {
        x: 11,
        y: 10,
    };
    game.solar_flare.core = Some(Point {
        x: 5,
        y: 5,
    });
    game.solar_flare.charge = 3;
    game.tick_counter = 0;

    game.update();

    assert_eq!(game.food_eaten_session, 1);
    assert_eq!(game.solar_flare.cools, 1);
    assert_eq!(game.solar_flare.cooldown, Game::SOLAR_COOL_TICKS);
    assert_eq!(game.solar_flare.charge, 0);
    assert!(game.solar_warning_cells().is_empty());
    assert_ne!(
        game.food,
        game.solar_flare.core.unwrap_or(Point {
            x: 0,
            y: 0
        })
    );
}

#[test]
fn tick_200_calm_clears_all_active_hazard_state() {
    let mut game = solar_game(30, 30);
    prepare_single_tick(&mut game);
    place_snake(&mut game, 10, 10);
    game.solar_flare.core = Some(Point {
        x: 5,
        y: 5,
    });
    game.solar_flare.charge = 3;
    game.solar_flare.blast.insert(Point {
        x: 20,
        y: 20,
    });
    game.solar_flare.blast_ttl = 2;
    game.solar_flare.cooldown = 4;
    game.tick_counter = 199;

    game.update();

    assert_eq!(game.tick_counter, 200);
    assert_eq!(game.solar_flare.calms, 1);
    assert_eq!(game.solar_flare.charge, 0);
    assert_eq!(game.solar_flare.cooldown, 0);
    assert_eq!(game.solar_flare.blast_ttl, 0);
    assert!(game.solar_flare.blast.is_empty());
}

#[test]
fn autopilot_rejects_core_warning_and_blast_cells() {
    let mut game = solar_game(30, 30);
    game.obstacles.clear();
    let core = Point {
        x: 5,
        y: 5,
    };
    let warning = Point {
        x: 5,
        y: 10,
    };
    let blast = Point {
        x: 10,
        y: 5,
    };
    let safe = Point {
        x: 10,
        y: 10,
    };
    game.solar_flare.core = Some(core);
    game.solar_flare.charge = 3;
    game.solar_flare.blast.insert(blast);
    game.solar_flare.blast_ttl = 2;

    assert!(game.solar_blocks(core));
    assert!(game.solar_blocks(warning));
    assert!(game.solar_blocks(blast));
    assert!(!game.solar_blocks(safe));
    assert!(!game.is_safe_final_p(core, 1, 1));
    assert!(!game.is_safe_final_p(warning, 1, 1));
    assert!(!game.is_safe_final_p(blast, 1, 1));
    assert!(game.is_safe_final_p(safe, 1, 1));
}

#[test]
fn autopilot_survives_a_deterministic_session() {
    let mut game = solar_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.obstacles.clear();
    game.portals = None;
    game.mines.clear();
    game.spawn_solar_core();
    game.food = Point {
        x: 35,
        y: 35,
    };
    game.xp_to_next_level = u32::MAX;
    game.auto_pilot = true;

    for _ in 0..250 {
        game.update();
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert_ne!(game.solar_flare.core, Some(head));
            assert!(!game.solar_flare.blast.contains(&head));
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(game.lives > 0, "autopilot died with state {:?}", game.solar_flare);
    assert!(game.solar_flare.flares > 0 || game.solar_flare.fizzles > 0);
}

#[test]
fn history_rewind_restores_the_complete_solar_state() {
    let mut game = solar_game(30, 30);
    let saved = SolarFlareState {
        core: Some(Point {
            x: 6,
            y: 6,
        }),
        charge: 3,
        blast: std::iter::once(Point {
            x: 6,
            y: 9,
        })
        .collect(),
        blast_ttl: 2,
        cooldown: 4,
        flares: 7,
        relocations: 2,
        cools: 5,
        fizzles: 1,
        calms: 3,
    };
    game.solar_flare = saved.clone();
    game.save_history_state();
    game.solar_flare = SolarFlareState::default();

    game.rewind_time();

    assert_eq!(game.solar_flare, saved);
}

#[test]
fn save_file_contains_the_solar_state() {
    let mut game = solar_game(30, 30);
    game.solar_flare.core = Some(Point {
        x: 6,
        y: 6,
    });
    game.solar_flare.charge = 2;
    game.solar_flare.flares = 9;
    game.solar_flare.relocations = 4;
    let path =
        std::env::temp_dir().join(format!("solar_flare_save_test_{}.json", std::process::id()));
    let path_str = path.to_string_lossy().to_string();

    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(json.contains("\"solar_flare\""));
    assert!(json.contains("\"charge\":2"));
    assert!(json.contains("\"flares\":9"));
    assert!(json.contains("\"relocations\":4"));
}
