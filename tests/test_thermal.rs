//! Thermal Engine tests: ambient field from season, front,
//! sun, elevation, canopy, water, and wind chill; body
//! temperature with inertia; zones, basking, sweet bonus,
//! digestion rates, and game-layer integration.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, Difficulty,
    FloraEngine, Front, Game, GameState, Season, SWEET_BONUS_CAP,
    SWEET_MIN_STREAK, TerrainEngine, Theme, ThermalEngine,
    ThermalEvent, ThermalZone, WaterEngine, front_delta_milli,
    season_base_milli,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Flat board: shaping is then purely season/front/sun.
fn flat(
    season: Season,
    front: Front,
    sun: u8,
) -> ThermalEngine {
    let levels = vec![4u8; 40 * 20];
    let density = vec![0u8; 40 * 20];
    let depth = vec![0u8; 40 * 20];
    let sun_map = vec![sun; 40 * 20];
    let mut thermal = ThermalEngine::default();
    thermal.reset(7, 40, 20, &levels, &density, &depth);
    thermal.shape(
        season,
        front,
        1,
        &levels,
        &density,
        &depth,
        false,
        &sun_map,
        &[],
    );
    thermal
}

#[test]
fn season_and_front_order_the_heat() {
    assert!(
        season_base_milli(Season::Summer)
            > season_base_milli(Season::Spring)
    );
    assert!(
        season_base_milli(Season::Spring)
            > season_base_milli(Season::Winter)
    );
    assert!(
        front_delta_milli(Front::Heatwave, 1)
            > front_delta_milli(Front::Clear, 1)
    );
    assert!(
        front_delta_milli(Front::Clear, 1)
            > front_delta_milli(Front::Frost, 1)
    );
    assert!(
        front_delta_milli(Front::Frost, 3)
            < front_delta_milli(Front::Frost, 1),
        "intensity deepens the bite"
    );
    let heat = flat(Season::Summer, Front::Heatwave, 255);
    let frost = flat(Season::Winter, Front::Frost, 0);
    assert!(heat.mean_ambient_milli() > 38_000);
    assert!(frost.mean_ambient_milli() < 0);
}

#[test]
fn sun_bakes_and_shade_stays_cool() {
    let sunny = flat(Season::Spring, Front::Clear, 255);
    let shaded = flat(Season::Spring, Front::Clear, 0);
    let diff = sunny.mean_ambient_milli()
        - shaded.mean_ambient_milli();
    assert!(diff >= 11_000, "solar gain is real: {diff}");
    assert_eq!(
        ThermalZone::of(sunny.ambient_at(pt(20, 10))),
        ThermalZone::Warm
    );
}

#[test]
fn elevation_lapse_cools_summits() {
    let mut levels = vec![0u8; 40 * 20];
    for level in &mut levels[..40 * 10] {
        *level = 9;
    }
    let density = vec![0u8; 40 * 20];
    let depth = vec![0u8; 40 * 20];
    let sun = vec![255u8; 40 * 20];
    let mut thermal = ThermalEngine::default();
    thermal.reset(7, 40, 20, &levels, &density, &depth);
    thermal.shape(
        Season::Summer,
        Front::Clear,
        1,
        &levels,
        &density,
        &depth,
        false,
        &sun,
        &[],
    );
    let summit = thermal.ambient_at(pt(20, 5));
    let valley = thermal.ambient_at(pt(20, 15));
    assert!(
        valley - summit >= 6_000,
        "lapse: valley {valley} summit {summit}"
    );
}

#[test]
fn canopy_and_water_and_wind_chill_cool() {
    let levels = vec![4u8; 40 * 20];
    let sun = vec![255u8; 40 * 20];
    let mut density = vec![0u8; 40 * 20];
    let mut depth = vec![0u8; 40 * 20];
    let mut wind = vec![0u8; 40 * 20];
    // Canopy patch, river patch, windy patch.
    density[10 * 40 + 10] = 9;
    depth[10 * 40 + 20] = 4;
    wind[10 * 40 + 30] = 9;
    let mut thermal = ThermalEngine::default();
    thermal.reset(7, 40, 20, &levels, &density, &depth);
    thermal.shape(
        Season::Summer,
        Front::Heatwave,
        1,
        &levels,
        &density,
        &depth,
        false,
        &sun,
        &wind,
    );
    let open = thermal.ambient_at(pt(5, 10));
    assert!(thermal.ambient_at(pt(10, 10)) < open - 3_000);
    assert!(
        thermal.ambient_at(pt(20, 10)) < 20_000,
        "river pulls toward water temperature"
    );
    assert!(thermal.ambient_at(pt(30, 10)) < open);
    // Frozen water is ice.
    thermal.shape(
        Season::Winter,
        Front::Frost,
        1,
        &levels,
        &density,
        &depth,
        true,
        &sun,
        &wind,
    );
    assert!(thermal.ambient_at(pt(20, 10)) < 5_000);
}

#[test]
fn body_lags_behind_the_microclimate() {
    let mut thermal = flat(Season::Winter, Front::Frost, 0);
    thermal.body_milli = 24_000;
    // One tick in the cold barely moves a warm body.
    thermal.on_body(-5_000, -5_000, 0, 0, false, 10, false);
    assert!(thermal.body_milli > 23_000);
    assert!(thermal.trend_milli < 0);
    // Sustained cold eventually torpifies.
    let mut warned = false;
    for _ in 0..400 {
        let events =
            thermal.on_body(-5_000, -5_000, 0, 0, false, 10, false);
        if events.contains(&ThermalEvent::TorpidWarning) {
            warned = true;
        }
    }
    assert_eq!(thermal.zone, ThermalZone::Torpid);
    assert!(warned, "torpid warning fired");
    assert!(thermal.zone_ticks[0] > 0);
}

#[test]
fn basking_warms_faster_than_shade() {
    let mut basking = flat(Season::Spring, Front::Clear, 255);
    let mut shaded = flat(Season::Spring, Front::Clear, 0);
    basking.body_milli = 16_000;
    shaded.body_milli = 16_000;
    for _ in 0..60 {
        basking.on_body(30_000, 30_000, 255, 0, false, 8, false);
        shaded.on_body(30_000, 30_000, 0, 0, false, 8, false);
    }
    assert!(
        basking.body_milli > shaded.body_milli + 2_000,
        "bask {} vs shade {}",
        basking.body_milli,
        shaded.body_milli
    );
    assert!(basking.best_bask_streak >= 60);
    assert!(basking.basking_runs >= 1);
}

#[test]
fn swimming_cools_fast_and_cools_off() {
    let mut thermal = flat(Season::Summer, Front::Heatwave, 255);
    thermal.body_milli = 40_000;
    thermal.zone = ThermalZone::Overheating;
    let mut cooled = false;
    for _ in 0..200 {
        let events =
            thermal.on_body(14_000, 14_000, 100, 3, false, 8, false);
        if events.contains(&ThermalEvent::CooledOff) {
            cooled = true;
        }
    }
    assert!(thermal.body_milli < 20_000);
    assert!(cooled, "crossing back through warm announced");
    assert!(thermal.cool_offs >= 1);
}

#[test]
fn warm_streak_pays_sweet_bonus_capped() {
    assert_eq!(
        ThermalEngine::sweet_points(SWEET_MIN_STREAK - 1),
        0
    );
    assert_eq!(
        ThermalEngine::sweet_points(10_000),
        SWEET_BONUS_CAP
    );
    let mut thermal = flat(Season::Spring, Front::Clear, 255);
    thermal.body_milli = 26_000;
    for _ in 0..80 {
        thermal.on_body(26_000, 26_000, 200, 0, false, 8, false);
    }
    assert!(thermal.warm_streak >= SWEET_MIN_STREAK);
    let events =
        thermal.on_body(26_000, 26_000, 200, 0, false, 8, true);
    let bonus = events.iter().find_map(|event| match event {
        ThermalEvent::SweetBonus { points, .. } => Some(*points),
        _ => None,
    });
    assert!(bonus.is_some_and(|points| points > 0));
    assert_eq!(thermal.sweet_bonuses, 1);
}

#[test]
fn zones_drive_digestion_rates() {
    assert_eq!(ThermalZone::of(5_000), ThermalZone::Torpid);
    assert_eq!(ThermalZone::of(16_000), ThermalZone::Sluggish);
    assert_eq!(ThermalZone::of(26_000), ThermalZone::Warm);
    assert_eq!(ThermalZone::of(35_000), ThermalZone::Hot);
    assert_eq!(
        ThermalZone::of(42_000),
        ThermalZone::Overheating
    );
    assert!(
        ThermalZone::Warm.digestion_permille()
            > ThermalZone::Torpid.digestion_permille() * 3
    );
    assert!(ThermalZone::Torpid.is_extreme());
    assert!(ThermalZone::Overheating.is_extreme());
    assert!(!ThermalZone::Warm.is_extreme());
}

#[test]
fn length_is_a_thermal_flywheel() {
    let mut short = flat(Season::Winter, Front::Frost, 0);
    let mut long = flat(Season::Winter, Front::Frost, 0);
    short.body_milli = 26_000;
    long.body_milli = 26_000;
    for _ in 0..60 {
        short.on_body(0, 0, 0, 0, false, 4, false);
        long.on_body(0, 0, 0, 0, false, 60, false);
    }
    assert!(
        long.body_milli > short.body_milli,
        "long {} holds heat vs short {}",
        long.body_milli,
        short.body_milli
    );
}

#[test]
fn sprinting_makes_metabolic_heat() {
    let mut sprint = flat(Season::Spring, Front::Clear, 0);
    let mut cruise = flat(Season::Spring, Front::Clear, 0);
    sprint.body_milli = 20_000;
    cruise.body_milli = 20_000;
    for _ in 0..100 {
        sprint.on_body(20_000, 20_000, 0, 0, true, 8, false);
        cruise.on_body(20_000, 20_000, 0, 0, false, 8, false);
    }
    assert!(sprint.body_milli > cruise.body_milli + 1_000);
}

#[test]
fn landscape_field_is_deterministic_and_mixed() {
    let build = |seed: u64| {
        let mut terrain = TerrainEngine::default();
        terrain.reset(seed, 40, 20);
        let mut water = WaterEngine::default();
        water.reset(seed, 40, 20, &terrain.levels);
        let mut flora = FloraEngine::default();
        flora.reset(
            seed,
            40,
            20,
            &terrain.levels,
            &water.depth,
        );
        let mut thermal = ThermalEngine::default();
        thermal.reset(
            seed,
            40,
            20,
            &terrain.levels,
            &flora.density,
            &water.depth,
        );
        thermal.shape(
            Season::Summer,
            Front::Clear,
            1,
            &terrain.levels,
            &flora.density,
            &water.depth,
            false,
            &[],
            &[],
        );
        thermal
    };
    let a = build(42);
    let b = build(42);
    assert_eq!(a.ambient, b.ambient);
    assert!(a.is_generated());
    let warmest = a.warmest_cell().expect("warmest cell");
    let coldest = a.coldest_cell().expect("coldest cell");
    assert!(
        a.ambient_at(warmest) > a.ambient_at(coldest) + 5_000,
        "microclimates differ across the board"
    );
    assert!(a.warm_percent() > 0);
}

#[test]
fn glyphs_mark_only_extremes() {
    let mild = flat(Season::Spring, Front::Clear, 128);
    assert!(mild.glyph_at(pt(20, 10)).is_none());
    let frost = flat(Season::Winter, Front::Frost, 0);
    assert!(frost.glyph_at(pt(20, 10)).is_some());
    let heat = flat(Season::Summer, Front::Heatwave, 255);
    assert!(heat.glyph_at(pt(20, 10)).is_some());
    // Checker sparsity: neighbours alternate.
    assert!(frost.glyph_at(pt(21, 10)).is_none());
}

#[test]
fn hud_and_summary_read_true() {
    let mut thermal = flat(Season::Spring, Front::Clear, 255);
    thermal.body_milli = 26_500;
    thermal.on_body(26_000, 26_000, 200, 0, false, 8, false);
    let hud = thermal.hud_label();
    assert!(hud.contains("26°"), "{hud}");
    assert!(hud.contains("Warm"), "{hud}");
    assert!(hud.contains("[.]"), "{hud}");
    let summary = thermal.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Thermal"), "{}", summary[0]);
}

#[test]
fn game_tick_runs_thermal_and_toggle_works() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    for _ in 0..120 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.thermal.ticks > 0, "thermal ticked");
    assert!(game.thermal.is_generated());
    let view = game.toggle_thermal_view();
    assert!(!view, "overlay was on, toggle hides it");
    assert!(game.toggle_thermal_view());
}

#[test]
fn thermal_audio_and_chronicle_wired() {
    let event = AudioEvent::Thermal {
        moment: 0,
        detail: 5,
    };
    assert_eq!(event.name(), "thermal");
    assert!(!event.render().samples.is_empty());
    let mut chronicle = ChronicleEngine::default();
    let mut signals = ChronicleSignals::default();
    chronicle.observe(&signals);
    signals.thermal_sweet = 1;
    signals.thermal_best_warm = 90;
    let events = chronicle.observe(&signals);
    assert!(
        chronicle
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Thermal),
        "sweet bonus becomes a chronicle beat: {events:?}"
    );
}
