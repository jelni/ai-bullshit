//! Firefly Engine tests: habitat physics, emergence
//! weather, flash synchrony, glow spill, catching
//! and the lantern, scattering, dawn return,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, FireflyEngine, FireflyEvent, FireflyFields, Front,
    Game, GameState, SunPhase, Theme, emergence_permille,
    front_glow, glow_active, habitat_strength,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn bare() -> FireflyEngine {
    let mut firefly = FireflyEngine::default();
    firefly.reset(7, 40, 20);
    firefly.ensure(7, 40, 20);
    firefly
}

struct Fields {
    density: Vec<u8>,
    moisture: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    shelter: Vec<u8>,
    dew: Vec<u8>,
    fog: Vec<u8>,
    ambient: Vec<i32>,
}

impl Fields {
    fn new(density: u8, moisture: u8, ambient: i32) -> Self {
        Self {
            density: vec![density; 40 * 20],
            moisture: vec![moisture; 40 * 20],
            depth: vec![0; 40 * 20],
            flame: vec![0; 40 * 20],
            shelter: vec![7; 40 * 20],
            dew: vec![6; 40 * 20],
            fog: vec![0; 40 * 20],
            ambient: vec![ambient; 40 * 20],
        }
    }

    fn view(&self) -> FireflyFields<'_> {
        FireflyFields {
            density: &self.density,
            moisture: &self.moisture,
            depth: &self.depth,
            flame: &self.flame,
            shelter: &self.shelter,
            dew: &self.dew,
            fog: &self.fog,
            ambient_milli: &self.ambient,
        }
    }
}

fn run(
    engine: &mut FireflyEngine,
    ticks: u32,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<FireflyEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            pt(39, 19),
            false,
            false,
            phase,
            front,
            None,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn phases_and_fronts_read_honestly() {
    assert!(glow_active(SunPhase::Dusk));
    assert!(glow_active(SunPhase::Night));
    assert!(!glow_active(SunPhase::Dawn));
    assert!(!glow_active(SunPhase::Day));
    assert!(front_glow(Front::Fog) > front_glow(Front::Clear));
    assert!(front_glow(Front::Clear) > front_glow(Front::Rain));
    assert!(front_glow(Front::Storm) < 0);
    assert!(front_glow(Front::Frost) < 0);
}

#[test]
fn habitat_rewards_damp_still_flora() {
    let damp = habitat_strength(8, 8, 0, 0, 8, 8);
    let dry = habitat_strength(2, 1, 0, 0, 2, 0);
    assert!(damp >= 7, "damp still flora is larval ground: {damp}");
    assert!(dry < 4, "dry bare ground is not: {dry}");
    assert!(damp > dry);
}

#[test]
fn flame_and_open_water_hold_no_larvae() {
    assert_eq!(habitat_strength(9, 9, 0, 3, 9, 9), 0);
    assert_eq!(habitat_strength(9, 9, 4, 0, 9, 9), 0);
}

#[test]
fn emergence_needs_warmth_dark_and_fair_front() {
    let warm = emergence_permille(16_000, Front::Clear, SunPhase::Night);
    let cold = emergence_permille(-5_000, Front::Clear, SunPhase::Night);
    let day = emergence_permille(16_000, Front::Clear, SunPhase::Day);
    let storm =
        emergence_permille(16_000, Front::Storm, SunPhase::Night);
    let fog = emergence_permille(16_000, Front::Fog, SunPhase::Night);
    assert!(warm >= 800, "warm clear night rises: {warm}");
    assert_eq!(cold, 0);
    assert_eq!(day, 0);
    assert!(storm < warm);
    assert!(fog >= warm);
}

#[test]
fn warm_night_raises_a_display() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    let events = run(&mut engine, 600, SunPhase::Night, Front::Clear, &fields);
    assert!(engine.habitat_cells > 0, "habitat seeded");
    assert!(engine.flying >= 6, "display rose: {}", engine.flying);
    assert!(engine.emergences >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, FireflyEvent::Emergence { .. }))
    );
}

#[test]
fn cold_night_keeps_everyone_down() {
    let fields = Fields::new(7, 7, -6_000);
    let mut engine = bare();
    run(&mut engine, 600, SunPhase::Night, Front::Frost, &fields);
    assert_eq!(engine.flying, 0);
    assert_eq!(engine.emergences, 0);
}

#[test]
fn dawn_calls_everyone_home() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    run(&mut engine, 600, SunPhase::Night, Front::Clear, &fields);
    assert!(engine.flying >= 6);
    run(&mut engine, 300, SunPhase::Dawn, Front::Clear, &fields);
    assert_eq!(engine.flying, 0);
    assert!(engine.lights_outs >= 1);
}

#[test]
fn storm_grounds_the_display() {
    let fields = Fields::new(7, 7, 16_000);
    let mut calm = bare();
    run(&mut calm, 600, SunPhase::Night, Front::Clear, &fields);
    let mut storm = bare();
    run(&mut storm, 600, SunPhase::Night, Front::Storm, &fields);
    assert!(
        storm.peak_flying < calm.peak_flying,
        "storm {} vs calm {}",
        storm.peak_flying,
        calm.peak_flying
    );
}

#[test]
fn flashing_flies_spill_glow() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    engine.add_fly(pt(20, 10), 2);
    engine.on_tick(
        pt(39, 19),
        false,
        false,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert!(engine.glow_at(pt(20, 10)) >= 5);
    assert!(engine.glow_at(pt(21, 10)) > 0, "spill reaches neighbours");
    assert_eq!(engine.glow_at(pt(2, 2)), 0, "far cells stay dark");
}

#[test]
fn glowworms_shine_steadily_at_night() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    engine.set_glowworm(pt(20, 10));
    engine.on_tick(
        pt(39, 19),
        false,
        false,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert!(engine.glow_at(pt(20, 10)) >= 5);
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('✧'));
    // By day the anchor is dark.
    engine.on_tick(
        pt(39, 19),
        false,
        false,
        SunPhase::Day,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert_eq!(engine.glow_at(pt(20, 10)), 0);
}

#[test]
fn head_catches_a_flashing_fly_and_lights_lantern() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    engine.add_fly(pt(20, 10), 1);
    let events = engine.on_tick(
        pt(20, 10),
        false,
        false,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert_eq!(engine.caught, 1);
    assert!(engine.lantern_ticks > 0);
    assert_eq!(engine.lantern_lits, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, FireflyEvent::Caught { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, FireflyEvent::LanternLit { .. }))
    );
    assert!(engine.head_in_glow, "lantern lights the head");
}

#[test]
fn dark_fly_is_not_caught() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    // Phase 30 of 48: dark.
    engine.add_fly(pt(20, 10), 30);
    engine.on_tick(
        pt(20, 10),
        false,
        false,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert_eq!(engine.caught, 0);
}

#[test]
fn sprinting_scatters_the_display_dark() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    for i in 0..6u16 {
        engine.add_fly(pt(18 + i, 10), 1);
    }
    engine.on_tick(
        pt(20, 10),
        true,
        false,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert!(engine.scattered_flies >= 3);
    assert_eq!(engine.caught, 0, "scattered dark, nothing caught");
}

#[test]
fn concealed_head_does_not_scatter() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    for i in 0..6u16 {
        engine.add_fly(pt(18 + i, 10), 30);
    }
    engine.on_tick(
        pt(20, 10),
        true,
        true,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert_eq!(engine.scattered_flies, 0);
}

#[test]
fn owl_passing_scatters_flies() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    for i in 0..6u16 {
        engine.add_fly(pt(18 + i, 10), 30);
    }
    engine.on_tick(
        pt(39, 19),
        false,
        false,
        SunPhase::Night,
        Front::Clear,
        Some(pt(20, 10)),
        &fields.view(),
    );
    assert!(engine.scattered_flies >= 3);
}

#[test]
fn flashes_synchronise_into_waves() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    // Twelve flies with spread phases in one patch:
    // coupling should pull them into waves.
    for i in 0..12u16 {
        engine.add_fly(
            pt(16 + (i % 6), 8 + (i / 6)),
            i * 4 % 48,
        );
    }
    let mut peak = 0;
    for _ in 0..2_400 {
        engine.on_tick(
            pt(39, 19),
            false,
            false,
            SunPhase::Night,
            Front::Clear,
            None,
            &fields.view(),
        );
        peak = peak.max(engine.synchrony_permille);
    }
    assert!(
        peak >= 550 || engine.synchronies >= 1,
        "synchrony organised: peak {peak} permille, {} waves",
        engine.synchronies
    );
}

#[test]
fn habitat_seeds_in_damp_flora_only() {
    let fields = Fields::new(8, 8, 16_000);
    let mut engine = bare();
    run(&mut engine, 10, SunPhase::Night, Front::Clear, &fields);
    assert!(engine.habitat_cells > 20);
    let dry = Fields::new(1, 0, 16_000);
    let mut bare_engine = bare();
    run(&mut bare_engine, 10, SunPhase::Night, Front::Clear, &dry);
    assert_eq!(bare_engine.habitat_cells, 0);
}

#[test]
fn glyphs_and_wash_read_the_glow() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    engine.add_fly(pt(20, 10), 2);
    engine.on_tick(
        pt(39, 19),
        false,
        false,
        SunPhase::Night,
        Front::Clear,
        None,
        &fields.view(),
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('✨'));
    assert!(engine.color_at(pt(20, 10)).is_some());
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.wash_at(pt(2, 2)).is_none());
}

#[test]
fn deterministic_same_meadow_same_glow() {
    let fields = Fields::new(7, 7, 16_000);
    let mut a = bare();
    let mut b = bare();
    run(&mut a, 900, SunPhase::Night, Front::Clear, &fields);
    run(&mut b, 900, SunPhase::Night, Front::Clear, &fields);
    assert_eq!(a.flying, b.flying);
    assert_eq!(a.peak_flying, b.peak_flying);
    assert_eq!(a.glow, b.glow);
    assert_eq!(a.habitat, b.habitat);
}

#[test]
fn reset_keeps_view_and_clears_ledger() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    run(&mut engine, 600, SunPhase::Night, Front::Clear, &fields);
    assert!(engine.emergences >= 1);
    engine.toggle_view();
    let view = engine.view;
    engine.reset(9, 40, 20);
    assert_eq!(engine.view, view);
    assert_eq!(engine.emergences, 0);
    assert_eq!(engine.caught, 0);
    assert!(engine.flies.is_empty());
}

#[test]
fn hud_and_summary_speak() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    run(&mut engine, 600, SunPhase::Night, Front::Clear, &fields);
    assert!(engine.hud_label().contains("flying"));
    assert!(engine.hud_label().contains("[*]"));
    assert!(engine.summary_lines()[0].contains("Firefly"));
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game =
        Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.ensure_firefly();
    assert!(game.firefly.is_generated());
    let before = game.firefly.view;
    assert_eq!(game.toggle_firefly_view(), !before);
    for _ in 0..600 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(game.firefly.ticks > 0, "firefly ticked in a real game");
    assert!(game.firefly.hud_label().contains("flying"));
}

#[test]
fn firefly_engine_serde_round_trips() {
    let fields = Fields::new(7, 7, 16_000);
    let mut engine = bare();
    run(&mut engine, 300, SunPhase::Night, Front::Clear, &fields);
    let json = serde_json::to_string(&engine).expect("serialize");
    let back: FireflyEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.flying, engine.flying);
    assert_eq!(back.habitat, engine.habitat);
    assert_eq!(back.caught, engine.caught);
}
