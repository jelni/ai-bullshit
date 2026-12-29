//! Frost Engine tests: skin temperature, ice
//! growth and melt, load/crack/breakthrough,
//! slide lag, crossings, rime, refreeze, thaw,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, FrostEngine, FrostEvent, FrostFields,
    FrostState, Game, GameState, IceClass, SaveState,
    Season, Theme,
    frost_crossing_points, frost_load_stress,
    frost_skin_milli,
};
use snake_game::snake::{Direction, Point};

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A 24x8 pond of depth-2 water on a 40x20 board.
struct Pond {
    depth: Vec<u8>,
    sun: Vec<u8>,
    dew_frost: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
}

impl Pond {
    fn new() -> Self {
        let mut depth = vec![0u8; 40 * 20];
        for y in 6..14 {
            for x in 8..32 {
                depth[y * 40 + x] = 2;
            }
        }
        Self {
            depth,
            sun: vec![90; 40 * 20],
            dew_frost: vec![3; 40 * 20],
            flame: vec![0; 40 * 20],
            level: vec![5; 40 * 20],
        }
    }

    fn fields(&self) -> FrostFields<'_> {
        FrostFields {
            depth: &self.depth,
            sun: &self.sun,
            dew_frost: &self.dew_frost,
            flame: &self.flame,
            level: &self.level,
        }
    }
}

fn bare() -> FrostEngine {
    let mut engine = FrostEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn winter(
    engine: &mut FrostEngine,
    pond: &Pond,
    ticks: u32,
    head: Point,
) -> Vec<FrostEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        ));
    }
    events
}

#[test]
fn skin_temperature_reads_season_front_and_depth() {
    let winter = frost_skin_milli(
        Season::Winter,
        Front::Frost,
        2,
        2,
        90,
        3,
        5,
    );
    let summer = frost_skin_milli(
        Season::Summer,
        Front::Heatwave,
        2,
        2,
        90,
        3,
        5,
    );
    assert!(winter < 0, "winter skin {winter}");
    assert!(summer > 20_000, "summer skin {summer}");
    // Shallows freeze first; sun and depth warm.
    let shallow = frost_skin_milli(
        Season::Winter,
        Front::Clear,
        1,
        1,
        90,
        0,
        5,
    );
    let deep = frost_skin_milli(
        Season::Winter,
        Front::Clear,
        1,
        4,
        90,
        0,
        5,
    );
    assert!(shallow < deep);
    let sunny = frost_skin_milli(
        Season::Winter,
        Front::Clear,
        1,
        2,
        255,
        0,
        5,
    );
    let shaded = frost_skin_milli(
        Season::Winter,
        Front::Clear,
        1,
        2,
        0,
        0,
        5,
    );
    assert!(sunny > shaded);
}

#[test]
fn ice_classes_ladder_by_thickness() {
    assert_eq!(IceClass::of(0, false), IceClass::Open);
    assert_eq!(IceClass::of(1, false), IceClass::Skin);
    assert_eq!(IceClass::of(3, false), IceClass::Thin);
    assert_eq!(IceClass::of(5, false), IceClass::Bearing);
    assert_eq!(IceClass::of(9, false), IceClass::Thick);
    assert_eq!(IceClass::of(1, true), IceClass::Hole);
    assert_eq!(IceClass::of(4, true), IceClass::Bearing);
}

#[test]
fn load_stress_punishes_thin_sprint_and_weight() {
    assert_eq!(frost_load_stress(0, true, 40), 0);
    assert_eq!(frost_load_stress(2, false, 12), 2);
    assert_eq!(frost_load_stress(2, true, 40), 4);
    assert_eq!(frost_load_stress(3, false, 12), 1);
    assert_eq!(frost_load_stress(5, false, 12), 0);
    assert_eq!(frost_load_stress(5, true, 40), 1);
    assert_eq!(frost_load_stress(9, true, 12), 0);
    assert_eq!(frost_load_stress(9, true, 40), 1);
}

#[test]
fn crossing_points_scale_and_cap() {
    assert_eq!(frost_crossing_points(6, 3), 6);
    assert_eq!(frost_crossing_points(24, 9), 21);
    assert_eq!(frost_crossing_points(200, 9), 40);
}

#[test]
fn winter_frost_freezes_the_pond_over() {
    let pond = Pond::new();
    let mut engine = bare();
    let events = winter(&mut engine, &pond, 160, pt(2, 2));
    assert!(engine.ice_cells >= 150, "{}", engine.ice_cells);
    assert_eq!(engine.water_cells, 192);
    assert!(engine.coverage_permille() >= 750);
    assert_eq!(engine.freeze_overs, 1);
    assert!(events.iter().any(|e| matches!(
        e,
        FrostEvent::FreezeOver { .. }
    )));
    assert!(matches!(
        engine.state,
        FrostState::Bearing | FrostState::Locked
    ));
    assert!(engine.thick_cells > 0);
}

#[test]
fn summer_heatwave_melts_it_back() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let peak = engine.peak_ice_cells;
    let mut hot = Pond::new();
    hot.sun = vec![255; 40 * 20];
    hot.dew_frost = vec![0; 40 * 20];
    for _ in 0..220 {
        engine.on_tick(
            pt(2, 2),
            Direction::Right,
            false,
            12,
            Season::Summer,
            Front::Heatwave,
            3,
            hot.fields(),
        );
    }
    assert!(engine.ice_cells * 2 < peak);
    assert!(engine.thaws >= 1);
}

#[test]
fn flame_eats_the_ice_edge() {
    let mut pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let before = engine.thickness_at(pt(20, 10));
    assert!(before >= 7);
    pond.flame[10 * 40 + 20] = 9;
    winter(&mut engine, &pond, 40, pt(2, 2));
    assert!(
        engine.thickness_at(pt(20, 10)) < before,
        "flame cell {} vs {before}",
        engine.thickness_at(pt(20, 10))
    );
}

#[test]
fn clean_crossing_pays_and_glide_builds() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let mut events = Vec::new();
    for x in 8..=32u16 {
        events.extend(engine.on_tick(
            pt(x, 10),
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        ));
    }
    assert_eq!(engine.crossings, 1);
    assert!(engine.crossing_points >= 15);
    assert!(engine.best_glide >= 20);
    assert!(events.iter().any(|e| matches!(
        e,
        FrostEvent::Crossing { .. }
    )));
    assert_eq!(engine.breakthroughs, 0);
}

#[test]
fn short_hop_onto_ice_pays_nothing() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    for x in [8u16, 9, 10, 7] {
        engine.on_tick(
            pt(x, 10),
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        );
    }
    assert_eq!(engine.crossings, 0);
    assert_eq!(engine.crossing_points, 0);
}

#[test]
fn slide_lag_delays_first_turn_at_speed() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    for x in 8..=14u16 {
        engine.on_tick(
            pt(x, 10),
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        );
    }
    assert!(engine.momentum >= 2);
    assert!(engine.try_slide_lag(
        pt(14, 10),
        Direction::Right,
        Direction::Up,
    ));
    // One lag per glide; straight is never lagged.
    assert!(!engine.try_slide_lag(
        pt(14, 10),
        Direction::Right,
        Direction::Up,
    ));
    assert!(!engine.try_slide_lag(
        pt(14, 10),
        Direction::Right,
        Direction::Right,
    ));
    assert_eq!(engine.slide_lags, 1);
}

#[test]
fn no_slide_lag_on_thin_ice_or_at_rest() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    engine.set_ice(pt(14, 10), 3);
    for x in 8..=14u16 {
        engine.on_tick(
            pt(x, 10),
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        );
    }
    assert!(!engine.try_slide_lag(
        pt(14, 10),
        Direction::Right,
        Direction::Up,
    ));
    let mut fresh = bare();
    assert!(!fresh.try_slide_lag(
        pt(14, 10),
        Direction::Right,
        Direction::Up,
    ));
}

#[test]
fn thin_ice_creaks_then_breaks_under_sprint() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let thin = pt(20, 7);
    engine.set_ice(thin, 2);
    let mut events = Vec::new();
    for _ in 0..4 {
        events.extend(engine.on_tick(
            thin,
            Direction::Right,
            true,
            40,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        ));
    }
    assert!(events.iter().any(|e| matches!(
        e,
        FrostEvent::Creak { .. }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        FrostEvent::Breakthrough { .. }
    )));
    assert_eq!(engine.breakthroughs, 1);
    assert!(engine.hole_at(thin));
    assert_eq!(engine.thickness_at(thin), 0);
    assert_eq!(engine.class_at(thin), IceClass::Hole);
}

#[test]
fn bearing_ice_holds_a_cruising_snake() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let spot = pt(20, 10);
    engine.set_ice(spot, 5);
    for _ in 0..30 {
        engine.on_tick(
            spot,
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        );
    }
    assert_eq!(engine.breakthroughs, 0);
    assert_eq!(engine.crack_at(spot), 0);
}

#[test]
fn hole_refreezes_until_it_bears_again() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let thin = pt(20, 7);
    engine.set_ice(thin, 2);
    for _ in 0..4 {
        engine.on_tick(
            thin,
            Direction::Right,
            true,
            40,
            Season::Winter,
            Front::Frost,
            2,
            pond.fields(),
        );
    }
    assert!(engine.hole_at(thin));
    winter(&mut engine, &pond, 300, pt(2, 2));
    assert!(!engine.hole_at(thin));
    assert!(engine.thickness_at(thin) >= 2);
    assert!(engine.refreezes >= 1);
}

#[test]
fn rime_whitens_banks_and_hoarfrost() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 200, pt(2, 2));
    assert!(engine.rime_cells > 0, "{}", engine.rime_cells);
    // The bank row above the pond whitens.
    assert!(engine.rime_at(pt(20, 5)) >= 2);
    assert!(engine.glyph_at(pt(20, 5)).is_some());
}

#[test]
fn glyphs_and_wash_read_thickness() {
    let mut engine = bare();
    engine.set_ice(pt(10, 10), 2);
    engine.set_ice(pt(11, 10), 5);
    engine.set_ice(pt(12, 10), 9);
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('◇'));
    assert_eq!(engine.glyph_at(pt(11, 10)), Some('⬡'));
    assert!(engine.glyph_at(pt(12, 10)).is_some());
    assert!(engine.strong_at(pt(11, 10)));
    let thin_alpha = engine.wash_at(pt(10, 10)).unwrap().1;
    let thick_alpha = engine.wash_at(pt(12, 10)).unwrap().1;
    assert!(thick_alpha > thin_alpha);
    assert!(engine.color_at(pt(12, 10)).is_some());
    assert_eq!(engine.glyph_at(pt(2, 2)), None);
}

#[test]
fn crack_glyph_warns_in_amber() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let thin = pt(20, 7);
    engine.set_ice(thin, 2);
    engine.on_tick(
        thin,
        Direction::Right,
        true,
        40,
        Season::Winter,
        Front::Frost,
        2,
        pond.fields(),
    );
    engine.on_tick(
        thin,
        Direction::Right,
        true,
        40,
        Season::Winter,
        Front::Frost,
        2,
        pond.fields(),
    );
    assert!(engine.crack_at(thin) >= 5);
    assert_eq!(engine.glyph_at(thin), Some('╳'));
    assert_eq!(engine.color_at(thin), Some((240, 180, 120)));
    assert!(engine.head_in_danger());
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view);
    assert_eq!(engine.ice_cells, 0);
    assert_eq!(engine.crossings, 0);
}

#[test]
fn deterministic_same_winter_same_pond() {
    let pond = Pond::new();
    let mut a = bare();
    let mut b = bare();
    winter(&mut a, &pond, 200, pt(2, 2));
    winter(&mut b, &pond, 200, pt(2, 2));
    assert_eq!(a.thickness, b.thickness);
    assert_eq!(a.rime, b.rime);
    assert_eq!(a.ice_cells, b.ice_cells);
    assert_eq!(a.state, b.state);
}

#[test]
fn hud_and_summary_name_the_pond() {
    let pond = Pond::new();
    let mut engine = bare();
    winter(&mut engine, &pond, 160, pt(2, 2));
    let hud = engine.hud_label();
    assert!(hud.contains("🧊"), "{hud}");
    assert!(hud.contains("[|]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Frost:"), "{}", summary[0]);
    assert!(!engine.rank().is_empty());
}

#[test]
fn game_layer_ticks_toggles_and_slides() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.season.season = Season::Winter;
    game.season.front = Front::Frost;
    game.season.intensity = 3;
    for _ in 0..30 {
        game.season.season = Season::Winter;
        game.season.front = Front::Frost;
        game.season.intensity = 3;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.frost.ticks > 0);
    assert!(game.frost.water_cells > 0);
    let view = game.frost.view;
    assert_eq!(game.toggle_frost_view(), !view);
    assert_eq!(game.toggle_frost_view(), view);
    // Save carries the engine.
    let path = std::env::temp_dir().join(format!(
        "snake_frost_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.frost.ticks, game.frost.ticks);
    assert_eq!(saved.frost.ice_cells, game.frost.ice_cells);
}
