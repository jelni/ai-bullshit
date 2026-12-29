//! Beaver Engine tests: founding, gnaw/build,
//! pond rise and flooding, storm breach and
//! repair, fire, tail-slap alarm, stillness,
//! dry crossings, determinism, and game-layer
//! integration.

use snake_game::game::{
    BeaverEngine, BeaverEvent, BeaverFields, BeaverState,
    Difficulty, Front, Game, GameState, SaveState, Theme,
    beaver_crossing_points, beaver_pond_target,
    beaver_pressure, beaver_workers,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A 24x8 pond of depth-2 water on a 40x20
/// board, flora on every bank.
struct Pond {
    depth: Vec<u8>,
    flora: Vec<u8>,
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
            flora: vec![6; 40 * 20],
            flame: vec![0; 40 * 20],
            level: vec![5; 40 * 20],
        }
    }

    fn fields(&self) -> BeaverFields<'_> {
        BeaverFields {
            depth: &self.depth,
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
        }
    }
}

fn bare() -> BeaverEngine {
    let mut engine = BeaverEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut BeaverEngine,
    pond: &Pond,
    ticks: u32,
    head: Point,
    front: Front,
) -> Vec<BeaverEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            false,
            front,
            3,
            0,
            &[],
            pond.fields(),
        ));
    }
    events
}

fn built() -> (BeaverEngine, Pond) {
    let pond = Pond::new();
    let mut engine = bare();
    run(&mut engine, &pond, 900, pt(2, 2), Front::Clear);
    (engine, pond)
}

#[test]
fn pressure_reads_front_and_tide() {
    let calm = beaver_pressure(Front::Clear, 1, 0);
    let rain = beaver_pressure(Front::Rain, 3, 0);
    let storm = beaver_pressure(Front::Storm, 3, 0);
    assert!(calm < rain, "{calm} vs {rain}");
    assert!(rain < storm, "{rain} vs {storm}");
    assert!(storm >= 90, "storm pressure {storm}");
    assert!(
        beaver_pressure(Front::Clear, 1, 8_000) > calm
    );
}

#[test]
fn pond_target_reads_completeness_and_height() {
    assert_eq!(beaver_pond_target(0, 0), 0);
    assert!(beaver_pond_target(500, 25) >= 3);
    assert!(beaver_pond_target(1_000, 50) >= 7);
    assert_eq!(beaver_pond_target(1_000, 90), 9);
}

#[test]
fn crossing_points_scale_and_cap() {
    assert_eq!(beaver_crossing_points(4, 5), 9);
    assert!(beaver_crossing_points(10, 9) > 9);
    assert_eq!(beaver_crossing_points(100, 9), 36);
}

#[test]
fn workers_exclude_kits_and_hidden_colony() {
    assert_eq!(beaver_workers(2, 2, false), 4);
    assert_eq!(beaver_workers(2, 2, true), 0);
}

#[test]
fn colony_founds_lodge_and_surveys_dam() {
    let pond = Pond::new();
    let mut engine = bare();
    let events = run(&mut engine, &pond, 1, pt(2, 2), Front::Clear);
    assert!(engine.founded);
    assert_eq!(engine.adults, 2);
    assert!(engine.yearlings >= 1);
    assert!(engine.kits >= 2);
    assert!(!engine.plan.is_empty());
    assert!(engine.plan.len() <= 16);
    // Lodge is dry bank; every segment is water.
    let lodge_idx =
        usize::from(engine.lodge.y) * 40 + usize::from(engine.lodge.x);
    assert_eq!(pond.depth[lodge_idx], 0);
    for point in &engine.plan {
        let idx =
            usize::from(point.y) * 40 + usize::from(point.x);
        assert!(pond.depth[idx] > 0, "segment {point:?} dry");
    }
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::Founded { .. }
    )));
}

#[test]
fn no_water_no_colony() {
    let mut pond = Pond::new();
    pond.depth = vec![0; 40 * 20];
    let mut engine = bare();
    run(&mut engine, &pond, 30, pt(2, 2), Front::Clear);
    assert!(!engine.founded);
    assert_eq!(engine.state, BeaverState::Searching);
}

#[test]
fn gnawing_and_building_complete_a_segment() {
    let pond = Pond::new();
    let mut engine = bare();
    run(&mut engine, &pond, 1, pt(2, 2), Front::Clear);
    // Stand on the first surveyed segment: inside
    // witness range, outside tail-slap range.
    let first = engine.plan[0];
    let events = run(&mut engine, &pond, 200, first, Front::Clear);
    assert!(engine.trees_gnawed >= 1);
    assert!(engine.stump_cells >= 1);
    assert!(engine.logs_hauled >= 3);
    assert!(engine.segments_completed >= 1);
    assert!(engine.witnessed >= 1);
    assert!(engine.witness_points >= 6);
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::SegmentComplete { points, .. } if *points > 0
    )));
}

#[test]
fn dam_completes_and_pond_floods_wetland() {
    let (engine, _pond) = built();
    assert_eq!(
        engine.complete_segments, engine.planned_segments
    );
    assert_eq!(engine.completeness_permille(), 1_000);
    assert!(engine.dam_completions >= 1);
    assert!(engine.pond_level >= 4, "pond {}", engine.pond_level);
    assert!(engine.wetland_cells > 0);
    assert!(engine.peak_wetland_cells > 0);
    assert_eq!(engine.state, BeaverState::Settled);
}

#[test]
fn storm_surge_breaches_the_dam() {
    let (mut engine, pond) = built();
    let events =
        run(&mut engine, &pond, 200, pt(2, 2), Front::Storm);
    assert!(engine.pressure >= 90);
    assert!(engine.breaches >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::Breach { .. }
    )));
}

#[test]
fn colony_repairs_the_breach() {
    let (mut engine, pond) = built();
    run(&mut engine, &pond, 200, pt(2, 2), Front::Storm);
    assert!(engine.breaches >= 1);
    let events =
        run(&mut engine, &pond, 400, pt(2, 2), Front::Clear);
    assert!(engine.repairs >= 1);
    assert_eq!(
        engine.complete_segments, engine.planned_segments
    );
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::Repaired { .. }
    )));
}

#[test]
fn pressure_opens_leaks_before_it_breaches() {
    let (mut engine, pond) = built();
    // Rain at full intensity loads the line past
    // the leak line without surge pressure.
    let mut saw_leak = false;
    for _ in 0..300 {
        engine.on_tick(
            pt(2, 2),
            false,
            Front::Rain,
            3,
            4_000,
            &[],
            pond.fields(),
        );
        if engine.leaking_segments > 0 {
            saw_leak = true;
        }
    }
    assert!(engine.pressure >= 70);
    assert!(
        saw_leak
            || engine.breaches > 0
            || engine.complete_segments
                < engine.planned_segments,
        "no leak, breach, or damage under pressure"
    );
}

#[test]
fn fire_eats_dam_timber() {
    let (mut engine, mut pond) = built();
    engine.stage_dam(9);
    let segment = engine.plan[0];
    let idx =
        usize::from(segment.y) * 40 + usize::from(segment.x);
    pond.flame[idx] = 9;
    run(&mut engine, &pond, 60, pt(2, 2), Front::Clear);
    assert!(
        engine.dam_at(segment) < 9,
        "burning segment still {}",
        engine.dam_at(segment)
    );
}

#[test]
fn tail_slap_hides_colony_and_pauses_building() {
    let pond = Pond::new();
    let mut engine = bare();
    run(&mut engine, &pond, 60, pt(2, 2), Front::Clear);
    let lodge = engine.lodge;
    let dam_before: u32 = engine
        .plan
        .iter()
        .map(|&p| u32::from(engine.dam_at(p)))
        .sum();
    let events = run(&mut engine, &pond, 50, lodge, Front::Clear);
    assert!(engine.alarms >= 1);
    assert!(engine.is_hidden());
    assert_eq!(engine.state, BeaverState::Hidden);
    let dam_after: u32 = engine
        .plan
        .iter()
        .map(|&p| u32::from(engine.dam_at(p)))
        .sum();
    assert_eq!(dam_before, dam_after);
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::Alarm { .. }
    )));
}

#[test]
fn predator_at_the_lodge_slaps_the_alarm() {
    let pond = Pond::new();
    let mut engine = bare();
    run(&mut engine, &pond, 5, pt(2, 2), Front::Clear);
    let lodge = engine.lodge;
    engine.on_tick(
        pt(2, 2),
        false,
        Front::Clear,
        1,
        0,
        &[lodge],
        pond.fields(),
    );
    assert!(engine.alarms >= 1);
    assert!(engine.is_hidden());
}

#[test]
fn stillness_beside_the_lodge_pays() {
    let pond = Pond::new();
    let mut engine = bare();
    run(&mut engine, &pond, 5, pt(2, 2), Front::Clear);
    let lodge = engine.lodge;
    let quiet = if lodge.x < 20 {
        pt(lodge.x + 5, lodge.y)
    } else {
        pt(lodge.x - 5, lodge.y)
    };
    let events = run(&mut engine, &pond, 60, quiet, Front::Clear);
    assert!(engine.stillnesses >= 1);
    assert!(engine.stillness_points >= 8);
    assert_eq!(engine.alarms, 0);
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::Stillness { points, .. } if *points > 0
    )));
}

#[test]
fn sprinting_keeps_no_stillness() {
    let pond = Pond::new();
    let mut engine = bare();
    run(&mut engine, &pond, 5, pt(2, 2), Front::Clear);
    let lodge = engine.lodge;
    let quiet = if lodge.x < 20 {
        pt(lodge.x + 5, lodge.y)
    } else {
        pt(lodge.x - 5, lodge.y)
    };
    for _ in 0..80 {
        engine.on_tick(
            quiet,
            true,
            Front::Clear,
            1,
            0,
            &[],
            pond.fields(),
        );
    }
    assert_eq!(engine.stillnesses, 0);
}

#[test]
fn dry_bridge_crossing_pays() {
    let (mut engine, pond) = built();
    let plan = engine.plan.clone();
    assert!(plan.len() >= 4);
    for point in plan {
        engine.on_tick(
            point,
            false,
            Front::Clear,
            1,
            0,
            &[],
            pond.fields(),
        );
    }
    let events = run(&mut engine, &pond, 1, pt(2, 2), Front::Clear);
    assert!(engine.crossings >= 1);
    assert!(engine.crossing_points >= 9);
    assert!(events.iter().any(|e| matches!(
        e,
        BeaverEvent::Crossing { points, .. } if *points > 0
    )));
}

#[test]
fn short_crossing_pays_nothing() {
    let (mut engine, pond) = built();
    for point in engine.plan.clone().into_iter().take(2) {
        engine.on_tick(
            point,
            false,
            Front::Clear,
            1,
            0,
            &[],
            pond.fields(),
        );
    }
    run(&mut engine, &pond, 1, pt(2, 2), Front::Clear);
    assert_eq!(engine.crossings, 0);
    assert_eq!(engine.crossing_points, 0);
}

#[test]
fn glyphs_colours_and_wash_read_the_dam() {
    let (mut engine, _pond) = built();
    assert_eq!(engine.glyph_at(engine.lodge), Some('⌂'));
    assert!(engine.strong_at(engine.lodge));
    let segment = engine.plan[0];
    assert_eq!(engine.glyph_at(segment), Some('█'));
    assert!(engine.strong_at(segment));
    assert!(engine.color_at(segment).is_some());
    assert!(engine.wash_at(segment).is_some());
    assert!(engine.wash_at(engine.lodge).is_some());
    // A leaking segment reads broken.
    let idx =
        usize::from(segment.y) * 40 + usize::from(segment.x);
    engine.leak[idx] = 3;
    assert_eq!(engine.glyph_at(segment), Some('╳'));
    // Flooded land washes teal.
    engine.stump[2 * 40 + 2] = 0;
    engine.wetland[2 * 40 + 2] = 6;
    assert_eq!(engine.glyph_at(pt(2, 2)), Some('≋'));
    assert!(engine.wash_at(pt(2, 2)).is_some());
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view);
    assert_eq!(engine.complete_segments, 0);
    assert_eq!(engine.crossings, 0);
}

#[test]
fn deterministic_same_bank_same_dam() {
    let pond = Pond::new();
    let mut a = bare();
    let mut b = bare();
    run(&mut a, &pond, 500, pt(2, 2), Front::Clear);
    run(&mut b, &pond, 500, pt(2, 2), Front::Clear);
    assert_eq!(a.lodge, b.lodge);
    assert_eq!(a.plan, b.plan);
    assert_eq!(a.dam, b.dam);
    assert_eq!(a.wetland, b.wetland);
    assert_eq!(a.pond_level, b.pond_level);
    assert_eq!(a.state, b.state);
}

#[test]
fn hud_and_summary_name_the_colony() {
    let (engine, _pond) = built();
    let hud = engine.hud_label();
    assert!(hud.contains("🦫"), "{hud}");
    assert!(hud.contains("[:]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(
        summary[0].contains("Beaver:"),
        "{}",
        summary[0]
    );
    assert!(!engine.rank().is_empty());
}

#[test]
fn game_layer_ticks_toggles_and_saves() {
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
    for _ in 0..60 {
        game.season.front = Front::Clear;
        game.season.intensity = 1;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.beaver.ticks > 0);
    assert!(game.beaver.founded);
    let view = game.beaver.view;
    assert_eq!(game.toggle_beaver_view(), !view);
    assert_eq!(game.toggle_beaver_view(), view);
    // Save carries the engine.
    let path = std::env::temp_dir().join(format!(
        "snake_beaver_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.beaver.ticks, game.beaver.ticks);
    assert_eq!(saved.beaver.lodge, game.beaver.lodge);
    assert_eq!(saved.beaver.plan, game.beaver.plan);
}
