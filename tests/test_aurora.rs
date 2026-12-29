//! Aurora Engine tests: Kp forecast, visibility
//! gating, curtain painting, charge / witness /
//! crossing verbs, substorm hush, veil and fade,
//! determinism, and game-layer integration.

use snake_game::game::{
    AuroraEngine, AuroraEvent, AuroraFields, AuroraHue,
    AuroraState, Difficulty, Front, Game, GameState,
    SaveState, Season, SunPhase, Theme,
    aurora_charge_rate, aurora_crossing_points, aurora_kp,
    aurora_visibility,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A dark, flat, dry board with a pond strip.
struct Sky {
    sun: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    depth: Vec<u8>,
}

impl Sky {
    fn new() -> Self {
        let mut depth = vec![0u8; 40 * 20];
        for y in 14..18 {
            for x in 8..32 {
                depth[y * 40 + x] = 2;
            }
        }
        Self {
            sun: vec![40; 40 * 20],
            flame: vec![0; 40 * 20],
            level: vec![5; 40 * 20],
            depth,
        }
    }

    fn fields(&self) -> AuroraFields<'_> {
        AuroraFields {
            sun: &self.sun,
            flame: &self.flame,
            level: &self.level,
            depth: &self.depth,
        }
    }
}

fn bare() -> AuroraEngine {
    let mut engine = AuroraEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

/// One clear winter night tick at `head`.
fn night(
    engine: &mut AuroraEngine,
    sky: &Sky,
    head: Point,
    sprinting: bool,
) -> Vec<AuroraEvent> {
    engine.on_tick(
        head,
        sprinting,
        SunPhase::Night,
        Season::Winter,
        Front::Clear,
        1,
        sky.fields(),
    )
}

/// The brightest cell on the board right now.
fn brightest(engine: &AuroraEngine) -> Point {
    let mut best = pt(1, 1);
    let mut best_value = 0;
    for y in 1..19u16 {
        for x in 1..39u16 {
            let value = engine.intensity_at(pt(x, y));
            if value > best_value {
                best_value = value;
                best = pt(x, y);
            }
        }
    }
    best
}

#[test]
fn kp_is_bounded_deterministic_and_storms() {
    for seed in [1u64, 2, 7, 42, 99] {
        let mut peak = 0;
        for tick in 0..3_000u64 {
            let kp = aurora_kp(seed, tick);
            assert!(kp <= 9, "kp {kp} out of range");
            assert_eq!(kp, aurora_kp(seed, tick));
            peak = peak.max(kp);
        }
        assert!(peak >= 7, "seed {seed} never storms");
    }
}

#[test]
fn visibility_needs_night_and_clear_sky() {
    assert_eq!(
        aurora_visibility(
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
            1,
            9,
        ),
        0
    );
    let night_clear = aurora_visibility(
        SunPhase::Night,
        Season::Winter,
        Front::Clear,
        1,
        9,
    );
    assert_eq!(night_clear, 9);
    let dusk = aurora_visibility(
        SunPhase::Dusk,
        Season::Winter,
        Front::Clear,
        1,
        9,
    );
    assert!(dusk < night_clear && dusk > 0);
    let summer = aurora_visibility(
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        9,
    );
    assert!(summer < night_clear);
    let storm = aurora_visibility(
        SunPhase::Night,
        Season::Summer,
        Front::Storm,
        3,
        9,
    );
    assert_eq!(storm, 0);
    // A quiet magnetosphere caps the ceiling.
    let quiet = aurora_visibility(
        SunPhase::Night,
        Season::Winter,
        Front::Clear,
        1,
        0,
    );
    assert_eq!(quiet, 2);
}

#[test]
fn charge_rate_and_crossing_points() {
    assert_eq!(aurora_charge_rate(3, false), 0);
    assert_eq!(aurora_charge_rate(4, false), 1);
    assert_eq!(aurora_charge_rate(9, false), 3);
    assert_eq!(aurora_charge_rate(9, true), 6);
    assert_eq!(aurora_crossing_points(6, 5), 8);
    assert_eq!(aurora_crossing_points(200, 9), 40);
}

#[test]
fn day_is_dormant_and_dark() {
    let sky = Sky::new();
    let mut engine = bare();
    engine.on_tick(
        pt(20, 10),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
        1,
        sky.fields(),
    );
    assert_eq!(engine.state, AuroraState::Dormant);
    assert_eq!(engine.lit_cells, 0);
    assert_eq!(engine.visibility, 0);
}

#[test]
fn winter_night_paints_a_curtain() {
    let sky = Sky::new();
    let mut engine = bare();
    let mut first_light = false;
    for _ in 0..900 {
        let events = night(&mut engine, &sky, pt(2, 18), false);
        first_light |= events
            .iter()
            .any(|e| matches!(e, AuroraEvent::FirstLight { .. }));
    }
    assert!(first_light, "curtain never arrived");
    assert!(engine.displays >= 1);
    assert!(engine.lit_cells >= 24);
    assert!(engine.bright_cells > 0);
    assert!(engine.peak_kp >= 7);
    assert!(engine.is_dancing());
}

#[test]
fn flame_is_light_pollution() {
    let mut sky = Sky::new();
    let mut engine = bare();
    for _ in 0..900 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    let bright = brightest(&engine);
    assert!(engine.intensity_at(bright) >= 5);
    let idx =
        usize::from(bright.y) * 40 + usize::from(bright.x);
    sky.flame[idx] = 6;
    night(&mut engine, &sky, pt(2, 18), false);
    assert_eq!(engine.intensity_at(bright), 0);
}

#[test]
fn water_reflects_the_curtain() {
    let sky = Sky::new();
    let mut engine = bare();
    for _ in 0..900 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    assert!(
        engine.reflected_cells > 0,
        "pond never reflected the sky"
    );
}

#[test]
fn quiet_witnessing_pays_sprinting_does_not() {
    let sky = Sky::new();
    let mut engine = bare();
    for _ in 0..60 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    // Follow the brightest cell quietly.
    for _ in 0..900 {
        let head = brightest(&engine);
        night(&mut engine, &sky, head, false);
        if engine.witnesses >= 1 {
            break;
        }
    }
    assert!(engine.witnesses >= 1, "never witnessed");
    assert!(engine.witness_points >= 8);

    let mut sprinter = bare();
    for _ in 0..60 {
        night(&mut sprinter, &sky, pt(2, 18), true);
    }
    for _ in 0..200 {
        let head = brightest(&sprinter);
        night(&mut sprinter, &sky, head, true);
    }
    assert_eq!(sprinter.witnesses, 0);
}

#[test]
fn charge_discharges_under_bright_curtain() {
    let sky = Sky::new();
    let mut engine = bare();
    for _ in 0..60 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    for _ in 0..400 {
        let head = brightest(&engine);
        night(&mut engine, &sky, head, false);
        if engine.discharges >= 1 {
            break;
        }
    }
    assert!(engine.discharges >= 1, "never discharged");
    assert!(engine.discharge_points >= 15);
}

#[test]
fn crossing_a_whole_arc_pays() {
    let sky = Sky::new();
    let mut engine = bare();
    // Wait for a strong display: at low Kp the
    // visibility ceiling keeps the curtain under
    // the crossing threshold.
    for _ in 0..900 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    assert!(engine.bright_cells > 0);
    let row = brightest(&engine).y;
    for x in 1..39u16 {
        night(&mut engine, &sky, pt(x, row), false);
    }
    // Leave the arc for the dark bottom corner.
    for _ in 0..5 {
        night(&mut engine, &sky, pt(1, 19), false);
    }
    assert!(
        engine.crossings >= 1,
        "arc walk never paid (streak {})",
        engine.crossing_cells
    );
    assert!(engine.crossing_points > 0);
}

#[test]
fn substorm_hushes_the_meadow() {
    let sky = Sky::new();
    let mut engine = bare();
    let mut hushed = false;
    for _ in 0..1_500 {
        let events = night(&mut engine, &sky, pt(2, 18), false);
        if events
            .iter()
            .any(|e| matches!(e, AuroraEvent::Substorm { .. }))
        {
            hushed = engine.hush_ticks > 0;
            break;
        }
    }
    assert!(engine.substorms >= 1, "never substormed");
    assert!(hushed, "substorm did not hush");
}

#[test]
fn storm_veils_and_dawn_fades() {
    let sky = Sky::new();
    let mut engine = bare();
    for _ in 0..300 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    assert!(engine.lit_cells > 0);
    let events = engine.on_tick(
        pt(2, 18),
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Storm,
        3,
        sky.fields(),
    );
    assert_eq!(engine.lit_cells, 0);
    assert_eq!(engine.state, AuroraState::Veiled);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AuroraEvent::Veiled { .. })),
        "no veil event: {events:?}"
    );

    let mut dawn = bare();
    for _ in 0..300 {
        night(&mut dawn, &sky, pt(2, 18), false);
    }
    let events = dawn.on_tick(
        pt(2, 18),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
        1,
        sky.fields(),
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AuroraEvent::Faded { .. })),
        "no fade event: {events:?}"
    );
}

#[test]
fn glyph_colour_and_wash_follow_intensity() {
    let mut engine = bare();
    engine.set_curtain(pt(5, 5), 9, AuroraHue::Rose);
    engine.set_curtain(pt(6, 5), 3, AuroraHue::Green);
    assert_eq!(engine.glyph_at(pt(5, 5)), Some('✦'));
    assert!(engine.strong_at(pt(5, 5)));
    assert!(!engine.strong_at(pt(6, 5)));
    assert!(engine.color_at(pt(5, 5)).is_some());
    assert!(engine.wash_at(pt(5, 5)).is_some());
    assert_eq!(engine.glyph_at(pt(7, 5)), None);
    assert_eq!(engine.hue_at(pt(5, 5)), AuroraHue::Rose);
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view);
    assert_eq!(engine.displays, 0);
    assert_eq!(engine.crossings, 0);
}

#[test]
fn deterministic_same_seed_same_sky() {
    let sky = Sky::new();
    let mut a = bare();
    let mut b = bare();
    for tick in 0..600u16 {
        let head = pt(2 + tick % 36, 10);
        night(&mut a, &sky, head, false);
        night(&mut b, &sky, head, false);
    }
    assert_eq!(a.intensity, b.intensity);
    assert_eq!(a.hue, b.hue);
    assert_eq!(a.kp, b.kp);
    assert_eq!(a.state, b.state);
    assert_eq!(a.charge, b.charge);
}

#[test]
fn hud_and_summary_name_the_sky() {
    let sky = Sky::new();
    let mut engine = bare();
    for _ in 0..300 {
        night(&mut engine, &sky, pt(2, 18), false);
    }
    let hud = engine.hud_label();
    assert!(hud.contains("🌌"), "{hud}");
    assert!(hud.contains("Kp"), "{hud}");
    assert!(hud.contains("[?]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(
        summary[0].contains("Aurora:"),
        "{}",
        summary[0]
    );
    assert_ne!(engine.rank(), "");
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
    assert!(game.aurora.ticks > 0);
    assert!(game.aurora.is_generated());
    let view = game.aurora.view;
    assert_eq!(game.toggle_aurora_view(), !view);
    assert_eq!(game.toggle_aurora_view(), view);
    // Save carries the engine.
    let path = std::env::temp_dir().join(format!(
        "snake_aurora_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.aurora.ticks, game.aurora.ticks);
    assert_eq!(saved.aurora.kp, game.aurora.kp);
    assert_eq!(saved.aurora.intensity, game.aurora.intensity);
}
