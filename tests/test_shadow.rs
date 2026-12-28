//! Shadow Engine: sun cycle, occlusion shadowcasting, shade
//! meter/Umbral, shadow feasts, HUD/summary, save compat.

use std::collections::HashSet;

use snake_game::game::{
    DAY_CYCLE_TICKS, Difficulty, Game, GameState, ShadowEngine, ShadowEvent, SunPhase, Theme,
    sun_at,
};
use snake_game::snake::Point;

fn wall_column(x: u16) -> HashSet<Point> {
    (4..16).map(|y| Point { x, y }).collect()
}

#[test]
fn sun_cycle_visits_all_phases_in_order() {
    let mut phases = Vec::new();
    for tick in (0..DAY_CYCLE_TICKS).step_by(20) {
        let phase = sun_at(tick).phase;
        if phases.last() != Some(&phase) {
            phases.push(phase);
        }
    }
    assert_eq!(
        phases,
        vec![
            SunPhase::Dawn,
            SunPhase::Day,
            SunPhase::Dusk,
            SunPhase::Night
        ]
    );
}

#[test]
fn noon_sun_is_stronger_and_shadows_shorter_than_dusk() {
    let noon = sun_at(720);
    let dusk = sun_at(1250);
    assert_eq!(noon.phase, SunPhase::Day);
    assert_eq!(dusk.phase, SunPhase::Dusk);
    assert!(noon.strength > dusk.strength);
    assert!(noon.shadow_length < dusk.shadow_length);
    // Morning sun in the east half, evening sun in the west half.
    assert!(sun_at(200).toward.0 >= 0);
    assert!(dusk.toward.0 < 0);
}

#[test]
fn night_is_moonlit_not_black() {
    let night = sun_at(1900);
    assert_eq!(night.phase, SunPhase::Night);
    assert!(night.strength > 0 && night.strength < 100);
}

#[test]
fn wall_casts_a_shadow_on_its_dark_side_only() {
    let mut engine = ShadowEngine::default();
    engine.cycle_tick = 1250; // dusk, sun west-southwest
    engine.compute_map(40, 20, &wall_column(24));
    // East of the wall (away from the setting sun): deep shade.
    let dark = engine.sun_at_cell(26, 8);
    // West of the wall, facing the sun: lit.
    let lit = engine.sun_at_cell(20, 8);
    assert!(dark < engine.deep_threshold(), "dark={dark}");
    assert!(lit >= engine.feast_threshold(), "lit={lit}");
    assert!(engine.shadow_cells > 0);
    assert!(engine.coverage_percent() < 50);
}

#[test]
fn no_occluders_no_shadow_even_at_dusk() {
    // Shade means shadowed, not merely dim: an empty board at
    // dusk has zero feast cells.
    let mut engine = ShadowEngine::default();
    engine.cycle_tick = 1250;
    engine.compute_map(40, 20, &HashSet::new());
    assert_eq!(engine.shadow_cells, 0);
    assert_eq!(engine.coverage_percent(), 0);
    assert!(engine.note_eat(Point { x: 5, y: 5 }).is_none());
}

#[test]
fn shadow_feast_pays_by_darkness_and_only_in_shade() {
    let mut engine = ShadowEngine::default();
    engine.cycle_tick = 1250;
    engine.compute_map(40, 20, &wall_column(24));
    let feast = engine
        .note_eat(Point { x: 26, y: 8 })
        .expect("eating in the wall's shadow pays");
    assert!(feast.bonus >= 10);
    assert!(!feast.umbral);
    assert_eq!(engine.feasts, 1);
    assert_eq!(engine.feast_points, feast.bonus);
    assert!(engine.note_eat(Point { x: 10, y: 8 }).is_none());
}

#[test]
fn lurking_in_deep_shade_tips_into_umbral_and_doubles_feasts() {
    let mut engine = ShadowEngine::default();
    engine.cycle_tick = 1250;
    let occluders = wall_column(24);
    let mut entered = false;
    for _ in 0..200 {
        // Follow the darkest cell as the sun moves.
        engine.compute_map(40, 20, &occluders);
        let mut darkest = Point { x: 26, y: 8 };
        let mut best = 255u8;
        for y in 0..20 {
            for x in 0..40 {
                let level = engine.sun_at_cell(x, y);
                if level < best {
                    best = level;
                    darkest = Point { x, y };
                }
            }
        }
        let events = engine.tick(40, 20, &occluders, darkest);
        if events.contains(&ShadowEvent::UmbralStarted) {
            entered = true;
            let feast = engine.note_eat(darkest).expect("umbral feast");
            assert!(feast.umbral);
            assert!(feast.bonus >= 20);
            break;
        }
    }
    assert!(entered, "lurking must reach Umbral");
    assert_eq!(engine.umbral_entries, 1);
    assert!(engine.ticks_in_deep_shade > 0);
}

#[test]
fn bright_sun_drains_the_meter_and_breaks_the_streak() {
    let mut engine = ShadowEngine::default();
    engine.cycle_tick = 720; // noon
    engine.shade_meter = 50;
    engine.shade_streak = 30;
    engine.tick(40, 20, &HashSet::new(), Point { x: 5, y: 5 });
    assert!(engine.shade_meter < 50);
    assert_eq!(engine.shade_streak, 0);
}

#[test]
fn phase_change_event_fires_once() {
    let mut engine = ShadowEngine::default();
    // Just before dawn->day boundary (day_frac 0.16 of 1440).
    engine.cycle_tick = 228;
    let mut changes = 0;
    for _ in 0..10 {
        for event in engine.tick(40, 20, &HashSet::new(), Point { x: 5, y: 5 }) {
            if matches!(event, ShadowEvent::PhaseChanged(_)) {
                changes += 1;
            }
        }
    }
    assert_eq!(changes, 1);
    assert_eq!(engine.sun().phase, SunPhase::Day);
}

#[test]
fn hud_and_summary_read_like_the_board() {
    let mut engine = ShadowEngine::default();
    engine.cycle_tick = 1250;
    engine.compute_map(40, 20, &wall_column(24));
    let hud = engine.hud_label();
    assert!(hud.contains("Dusk"), "{hud}");
    assert!(hud.contains("[U]"), "{hud}");
    assert_eq!(engine.summary_lines().len(), 0);
    engine.ticks_in_shade = 90;
    engine.note_eat(Point { x: 26, y: 8 });
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Shadow"), "{}", summary[0]);
}

#[test]
fn reset_keeps_view_but_clears_the_run() {
    let mut engine = ShadowEngine::default();
    engine.view = true;
    engine.feast_points = 500;
    engine.cycle_tick = 2000;
    engine.reset();
    assert!(engine.view);
    assert_eq!(engine.feast_points, 0);
    assert_eq!(engine.sun().phase, SunPhase::Day);
}

#[test]
fn game_tick_casts_body_and_wall_shadows() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    for y in 4..16 {
        game.arena.walls.insert(Point { x: 24, y });
    }
    game.shadow.cycle_tick = 1250;
    game.update();
    assert_ne!(game.shadow.sun_map.len(), 0);
    assert!(game.shadow.shadow_cells > 0);
    assert!(game.shadow.coverage_percent() < 50);
    // HUD segment is collected.
    assert!(
        game.hud_segments()
            .iter()
            .any(|segment| segment.key == "shadow")
    );
}

#[test]
fn old_save_without_shadow_field_still_loads() {
    // The engine serializes with defaults; a pre-engine save
    // (field absent) must deserialize to a fresh morning.
    let engine: ShadowEngine =
        serde_json::from_str("{}").expect("empty object defaults");
    assert_eq!(engine.sun().phase, SunPhase::Day);
    assert_eq!(engine.feasts, 0);
}
