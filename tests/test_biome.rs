//! Biome Engine: the world migrates every 15 food through five
//! places, each with terrain, mechanics, palette identity, and
//! ambient air (see src/game/biome.rs).

use std::collections::HashSet;

use rand::SeedableRng;
use snake_game::game::{
    Biome, BiomeDirector, Difficulty, FOOD_PER_BIOME, Game, GameMode, GameState,
    TerrainTile, Theme, TileOutcome, VentState, vent_state,
};
use snake_game::snake::{Direction, Point, Snake};

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.xp_to_next_level = u32::MAX;
    game.snake = Snake::new(Point { x: 10, y: 10 });
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Right);
    game.food = Point { x: 35, y: 15 };
    game.merchant = None;
    game
}

#[test]
fn biome_cycle_visits_all_five_places_in_order() {
    let mut biome = Biome::Meadow;
    let mut seen = vec![biome];
    for _ in 0..5 {
        biome = biome.next();
        seen.push(biome);
    }
    assert_eq!(
        seen,
        vec![
            Biome::Meadow,
            Biome::Frostfall,
            Biome::EmberWastes,
            Biome::AbyssalDeep,
            Biome::CrystalCavern,
            Biome::Meadow,
        ]
    );
    // Riskier/darker places pay more per food than the Meadow.
    assert!(Biome::AbyssalDeep.food_bonus() > Biome::EmberWastes.food_bonus());
    assert!(Biome::EmberWastes.food_bonus() > Biome::Meadow.food_bonus());
    // The Abyss is actually dark; the Meadow is not.
    assert!(Biome::AbyssalDeep.palette().ambient < 0.4);
    assert!(Biome::Meadow.palette().ambient >= 1.0);
}

#[test]
fn starting_terrain_seeds_on_first_tick_and_avoids_occupied_cells() {
    let mut game = playing_game();
    assert!(game.biome.tiles.is_empty());
    game.update();
    assert!(game.biome.seeded);
    assert_eq!(game.biome.current, Biome::Meadow);
    assert!(!game.biome.tiles.is_empty(), "blooms scatter at run start");
    for tile in &game.biome.tiles {
        assert!(!game.obstacles.contains(&tile.point));
        assert!(!game.snake.body_map.contains_key(&tile.point));
        assert_ne!(tile.point, game.food);
        assert!(tile.point.x >= 1 && tile.point.x < game.width - 1);
        assert!(tile.point.y >= 1 && tile.point.y < game.height - 1);
    }
    // Tiles keep their spacing.
    for (i, a) in game.biome.tiles.iter().enumerate() {
        for b in &game.biome.tiles[i + 1..] {
            let dist = a.point.x.abs_diff(b.point.x) + a.point.y.abs_diff(b.point.y);
            assert!(dist >= 3, "tiles too close: {dist}");
        }
    }
}

#[test]
fn eating_enough_food_migrates_the_world() {
    let mut game = playing_game();
    game.update(); // seed Meadow
    game.food_eaten_session = FOOD_PER_BIOME;
    let _ = game.drain_audio_events();
    let announcements_before = game.announcer.total;
    game.update();
    assert_eq!(game.biome.current, Biome::Frostfall);
    assert_eq!(game.biome.previous, Biome::Meadow);
    assert_eq!(game.biome.shifts, 1);
    assert_eq!(game.biome.next_shift_food, FOOD_PER_BIOME * 2);
    assert!(game.biome.transition_ticks_left > 0);
    assert!(game.biome.blend() < 1.0, "palette blends, not snaps");
    assert!(!game.biome.tiles.is_empty(), "frost shards scatter");
    let events = game.drain_audio_events();
    assert!(
        events.iter().any(|e| matches!(
            e,
            snake_game::audio::AudioEvent::BiomeShift { index: 1 }
        )),
        "migration is audible: {events:?}"
    );
    assert!(
        game.announcer.total > announcements_before,
        "migration is narrated"
    );
    assert!(game.biome.hud_label(game.food_eaten_session).contains("Frostfall"));
}

#[test]
fn bloom_pays_points_refreshes_combo_and_respawns() {
    let mut game = playing_game();
    game.update();
    game.director.combo.active = true;
    game.director.combo.chain = 4;
    game.director.combo.ticks_since_eat = 30;
    // Put a bloom directly ahead of the head.
    let head = game.snake.head();
    game.biome.tiles = vec![TerrainTile {
        point: Point {
            x: head.x + 1,
            y: head.y,
        },
        phase_seed: 0,
    }];
    let score_before = game.score;
    game.update();
    assert_eq!(game.biome.collected_total, 1);
    assert!(game.score >= score_before + Biome::Meadow.tile_points());
    assert_eq!(
        game.director.combo.ticks_since_eat, 0,
        "bloom refreshes the combo window"
    );
    assert_eq!(game.biome.tiles.len(), 1, "a replacement bloom respawns");
}

#[test]
fn frost_shard_freezes_the_combo_clock() {
    let mut director = BiomeDirector::default();
    director.current = Biome::Frostfall;
    director.tiles = vec![TerrainTile {
        point: Point { x: 5, y: 5 },
        phase_seed: 0,
    }];
    let outcome = director.use_tile_at(Point { x: 5, y: 5 }, 0);
    assert_eq!(
        outcome,
        Some(TileOutcome::FrostShard {
            points: Biome::Frostfall.tile_points()
        })
    );
    assert!(director.combo_freeze_ticks > 0);
    assert_eq!(director.collected_this_biome, 1);
}

#[test]
fn vent_cycle_telegraphs_before_erupting_and_only_eruption_bites() {
    let tile = TerrainTile {
        point: Point { x: 5, y: 5 },
        phase_seed: 0,
    };
    assert_eq!(vent_state(tile, 0), VentState::Erupting);
    assert_eq!(vent_state(tile, 100), VentState::Dormant);
    assert_eq!(vent_state(tile, 220), VentState::Warning);
    assert_eq!(vent_state(tile, 259), VentState::Warning);
    assert_eq!(vent_state(tile, 260), VentState::Erupting);

    let mut director = BiomeDirector::default();
    director.current = Biome::EmberWastes;
    director.tiles = vec![tile];
    // Dormant/warning crossings are safe and keep the tile.
    assert_eq!(director.use_tile_at(tile.point, 100), None);
    assert_eq!(director.use_tile_at(tile.point, 220), None);
    assert_eq!(director.tiles.len(), 1);
    // Erupting vent bites.
    let outcome = director.use_tile_at(tile.point, 0);
    assert!(matches!(outcome, Some(TileOutcome::VentBurst { .. })));
    assert_eq!(director.vent_hits, 1);
    assert!(director.tiles.is_empty());
}

#[test]
fn vent_burst_in_game_singes_score_and_breaks_combo_not_lives() {
    let mut game = playing_game();
    game.update();
    game.biome.current = Biome::EmberWastes;
    game.biome.previous = Biome::EmberWastes;
    game.score = 200;
    game.director.combo.active = true;
    game.director.combo.chain = 6;
    let lives_before = game.lives;
    let head = game.snake.head();
    game.biome.tiles = vec![TerrainTile {
        point: Point {
            x: head.x + 1,
            y: head.y,
        },
        // Erupting on the next tick regardless of tick_counter.
        phase_seed: 260 - (game.tick_counter % 260),
    }];
    game.update();
    assert_eq!(game.biome.vent_hits, 1);
    assert!(game.score < 200, "score singed: {}", game.score);
    assert_eq!(game.director.combo.chain, 0);
    assert!(!game.director.combo.active);
    assert_eq!(game.lives, lives_before, "vents never take a life");
}

#[test]
fn glowshroom_flares_the_abyss_and_crystals_chain() {
    let mut director = BiomeDirector::default();
    director.current = Biome::AbyssalDeep;
    director.tiles = vec![TerrainTile {
        point: Point { x: 3, y: 3 },
        phase_seed: 0,
    }];
    let outcome = director.use_tile_at(Point { x: 3, y: 3 }, 0);
    assert!(matches!(outcome, Some(TileOutcome::Glowshroom { .. })));
    assert!(director.light_flare_ticks > 0);

    director.current = Biome::CrystalCavern;
    let mut points = Vec::new();
    for i in 0..3 {
        director.tiles = vec![TerrainTile {
            point: Point { x: 3 + i, y: 3 },
            phase_seed: 0,
        }];
        match director.use_tile_at(Point { x: 3 + i, y: 3 }, 0) {
            Some(TileOutcome::Crystal { points: p, chain }) => {
                assert_eq!(chain, u32::from(i) + 1);
                points.push(p);
            }
            other => panic!("expected crystal, got {other:?}"),
        }
    }
    assert_eq!(points, vec![10, 20, 30], "crystal chain escalates");
    // Chain lapses when its window drains.
    for _ in 0..200 {
        director.tick_timers();
    }
    assert_eq!(director.crystal_chain, 0);
}

#[test]
fn biome_food_bonus_pays_in_risky_places_and_escalates_by_cycle() {
    let mut game = playing_game();
    game.update(); // seed
    game.biome.current = Biome::AbyssalDeep;
    game.biome.previous = Biome::AbyssalDeep;
    game.biome.next_shift_food = u32::MAX / 2;
    // Simulate an eat by bumping the session counter before update:
    // update_biome diffs against food_before, so place food ahead.
    let head = game.snake.head();
    game.food = Point {
        x: head.x + 1,
        y: head.y,
    };
    let bonus_before = game.biome.bonus_points_total;
    game.update();
    assert!(
        game.biome.bonus_points_total > bonus_before,
        "abyssal food pays a bonus"
    );
    // Cycle escalation: after 5 shifts the same biome pays more.
    let mut director = BiomeDirector::default();
    director.current = Biome::Frostfall;
    let base = director.food_bonus_now();
    director.shifts = 5;
    assert_eq!(director.cycle(), 1);
    assert_eq!(director.food_bonus_now(), base + 1);
    assert!(director.tile_target(40, 20) > BiomeDirector::default().tile_target(40, 20));
}

#[test]
fn authored_modes_keep_their_own_world() {
    assert!(BiomeDirector::mode_supported(GameMode::SinglePlayer));
    assert!(!BiomeDirector::mode_supported(GameMode::Campaign));
    assert!(!BiomeDirector::mode_supported(GameMode::Maze));
    assert!(!BiomeDirector::mode_supported(GameMode::Zen));
}

#[test]
fn terrain_scatter_is_deterministic_per_run_seed() {
    let occupied = HashSet::new();
    let mut a = BiomeDirector::default();
    a.reset(1234);
    a.scatter(40, 20, &occupied);
    let mut b = BiomeDirector::default();
    b.reset(1234);
    b.scatter(40, 20, &occupied);
    let points_a: Vec<Point> = a.tiles.iter().map(|t| t.point).collect();
    let points_b: Vec<Point> = b.tiles.iter().map(|t| t.point).collect();
    assert_eq!(points_a, points_b, "same seed, same terrain");
    let mut c = BiomeDirector::default();
    c.reset(999);
    c.scatter(40, 20, &occupied);
    let points_c: Vec<Point> = c.tiles.iter().map(|t| t.point).collect();
    assert_ne!(points_a, points_c, "different seed, different terrain");
}

#[test]
fn biome_state_round_trips_through_save_json() {
    let mut game = playing_game();
    game.update();
    game.biome.current = Biome::CrystalCavern;
    game.biome.shifts = 4;
    game.biome.collected_total = 9;
    let dir = std::env::temp_dir().join(format!("biome-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"biome\""), "biome persisted in SaveState");
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["biome"]["current"], "CrystalCavern");
    assert_eq!(value["biome"]["shifts"], 4);
    assert_eq!(value["biome"]["collected_total"], 9);
    // And the director itself round-trips through serde.
    let director: BiomeDirector =
        serde_json::from_value(value["biome"].clone()).unwrap();
    assert_eq!(director.current, Biome::CrystalCavern);
    assert_eq!(director.tiles.len(), game.biome.tiles.len());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn scene_palette_changes_with_biome_and_abyss_is_dark() {
    use snake_game::render::Scene;
    let mut game = playing_game();
    game.update();
    let meadow = Scene::from_game(&game);
    game.biome.previous = Biome::AbyssalDeep;
    game.biome.current = Biome::AbyssalDeep;
    game.biome.transition_ticks_left = 0;
    let abyss = Scene::from_game(&game);
    assert_ne!(
        meadow.palette.floor_deep, abyss.palette.floor_deep,
        "the place changes the palette"
    );
    assert!(
        abyss.lighting.ambient < meadow.lighting.ambient * 0.6,
        "abyss ambient {} vs meadow {}",
        abyss.lighting.ambient,
        meadow.lighting.ambient
    );
    // A glowshroom flare brings the light back.
    game.biome.light_flare_ticks = 100;
    let lit = Scene::from_game(&game);
    assert!(lit.lighting.ambient > abyss.lighting.ambient);
}
