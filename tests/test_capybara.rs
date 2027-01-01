//! Capybara Engine tests: riverbank
//! habitat, dusk activity with heat-seeking
//! soaking and frost torpor, herd cohesion
//! and alignment movement, the settled bout
//! (witness pays, crowding alarms and pays
//! nothing, anti-farm gate), grazing lawns
//! that thin and recover, soaking springs,
//! bird mutualism cleaning parasites, pups
//! trailing adults, matriline ranks,
//! determinism, and game-layer integration.

use snake_game::game::{
    CAPYBARA_GATHERING_MIN, CAPYBARA_JUVENILE_TICKS,
    CAPYBARA_PUP_TICKS, CAPYBARA_TRACE_MIN, CapybaraBehavior,
    CapybaraCoat, CapybaraEngine, CapybaraEvent, CapybaraFields,
    CapybaraStage, Difficulty, Front, Game, GameMode, GameState,
    SunPhase, Theme, capybara_activity_permille, capybara_alarms,
    capybara_habitat_strength,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Moist grassy bank everywhere, dry feet.
struct Fields {
    depth: Vec<u8>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    flame: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        Self {
            depth: vec![0; 40 * 20],
            density: vec![7; 40 * 20],
            moisture: vec![6; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn shallows() -> Self {
        Self {
            depth: vec![1; 40 * 20],
            ..Self::new()
        }
    }

    fn view(&self) -> CapybaraFields<'_> {
        CapybaraFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> CapybaraEngine {
    let mut engine = CapybaraEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Four adults clustered on lawns: a herd
/// already settled enough to witness.
fn herd() -> CapybaraEngine {
    let mut engine = bare();
    for (i, pos) in
        [pt(20, 10), pt(21, 10), pt(20, 11), pt(21, 11)]
            .into_iter()
            .enumerate()
    {
        engine.add_ranked(
            pos,
            CapybaraCoat::Russet,
            CapybaraStage::Adult,
            false,
            9 - u8::try_from(i).unwrap_or(0),
        );
        engine.add_lawn(pos, 9);
    }
    engine
}

fn run(
    engine: &mut CapybaraEngine,
    fields: &Fields,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<CapybaraEvent> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        all.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            &fields.view(),
        ));
    }
    all
}

#[test]
fn habitat_rewards_bank_and_shallows_rejects_deep_and_flame() {
    assert!(capybara_habitat_strength(0, 6, 7, 0) >= 7);
    assert!(capybara_habitat_strength(1, 6, 7, 0) >= 7);
    assert!(capybara_habitat_strength(2, 6, 7, 0) >= 5);
    assert_eq!(capybara_habitat_strength(5, 6, 7, 0), 0);
    assert_eq!(capybara_habitat_strength(0, 6, 7, 3), 0);
    assert!(capybara_habitat_strength(0, 0, 0, 0) < 5);
}

#[test]
fn activity_is_dusk_led_heat_soaks_frost_shuts_down() {
    let dusk = capybara_activity_permille(
        SunPhase::Dusk,
        Front::Bloom,
    );
    let day =
        capybara_activity_permille(SunPhase::Day, Front::Bloom);
    let night = capybara_activity_permille(
        SunPhase::Night,
        Front::Bloom,
    );
    assert!(dusk > day && day > night, "{dusk} {day} {night}");
    // Heat does not stop the herd; frost does.
    assert!(
        capybara_activity_permille(
            SunPhase::Dusk,
            Front::Heatwave
        ) > 300
    );
    assert_eq!(
        capybara_activity_permille(SunPhase::Dusk, Front::Frost),
        0
    );
}

#[test]
fn coats_are_five_with_rare_golden_worth_most() {
    assert_eq!(CapybaraCoat::ALL.len(), 5);
    for coat in CapybaraCoat::ALL {
        assert!(coat.bout_points() > 0);
        assert_eq!(coat.mature_points(), coat.bout_points() * 2);
    }
    assert!(
        CapybaraCoat::Golden.bout_points()
            > CapybaraCoat::Russet.bout_points()
    );
    assert_eq!(
        CapybaraCoat::from_roll(0),
        CapybaraCoat::Golden
    );
}

#[test]
fn founders_seed_a_clustered_herd_lawns_and_springs() {
    let fields = Fields::shallows();
    let mut engine = CapybaraEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        90,
    );
    assert_eq!(engine.adults, 5, "adults {}", engine.adults);
    assert_eq!(engine.juveniles, 2);
    assert_eq!(engine.pups, 2);
    assert!(engine.lawn_cells > 0);
    assert!(engine.spring_cells > 0);
    assert!(
        engine.cohesion >= 550,
        "founders clustered, cohesion {}",
        engine.cohesion
    );
    assert!(engine.out_count >= CAPYBARA_GATHERING_MIN);
    assert!(engine.gatherings >= 1);
    assert_eq!(engine.leader_rank, 9);
}

#[test]
fn cohesion_reads_tight_herd_over_scattered() {
    let fields = Fields::new();
    let mut tight = herd();
    run(
        &mut tight,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        5,
    );
    let mut scattered = bare();
    for pos in [pt(3, 3), pt(36, 3), pt(3, 16), pt(36, 16)] {
        scattered.add(pos, CapybaraCoat::Russet, CapybaraStage::Adult);
        scattered.add_lawn(pos, 9);
    }
    run(
        &mut scattered,
        &fields,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        5,
    );
    assert!(
        tight.cohesion > scattered.cohesion + 300,
        "tight {} scattered {}",
        tight.cohesion,
        scattered.cohesion
    );
}

#[test]
fn witnessing_the_settled_bout_pays() {
    let fields = Fields::new();
    let mut engine = herd();
    // Quiet witness five cells from the centroid.
    let events = run(
        &mut engine,
        &fields,
        pt(20, 15),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        200,
    );
    assert!(engine.bouts >= 1, "bouts {}", engine.bouts);
    assert_eq!(engine.witnessed_bouts, 1);
    assert!(engine.bout_points > 0);
    assert_eq!(engine.alarms, 0);
    assert!(events.iter().any(|e| matches!(
        e,
        CapybaraEvent::BoutWitnessed { points, .. } if *points > 0
    )));
}

#[test]
fn unwitnessed_bout_pays_nothing() {
    let fields = Fields::new();
    let mut engine = herd();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        200,
    );
    assert!(engine.bouts >= 1);
    assert_eq!(engine.witnessed_bouts, 0);
    assert_eq!(engine.bout_points, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_bout() {
    let fields = Fields::new();
    let mut engine = herd();
    run(
        &mut engine,
        &fields,
        pt(20, 15),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        500,
    );
    assert!(engine.bouts >= 2, "bouts {}", engine.bouts);
    assert_eq!(engine.witnessed_bouts, 1);
}

#[test]
fn crowding_alarms_freezes_then_bolts_and_pays_nothing() {
    let fields = Fields::new();
    let mut engine = herd();
    // One cell from a herdmate: the bark goes up.
    let events = run(
        &mut engine,
        &fields,
        pt(20, 12),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        10,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.alarmed >= 1);
    assert!(
        engine
            .population
            .iter()
            .any(|s| s.behavior == CapybaraBehavior::Frozen)
    );
    assert!(events
        .iter()
        .any(|e| matches!(e, CapybaraEvent::Alarm { .. })));
    // Freeze breaks into a bolt for the water.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        60,
    );
    assert!(engine.bolts >= 1, "bolts {}", engine.bolts);
    assert_eq!(engine.witnessed_bouts, 0);
    assert_eq!(engine.bout_points, 0);
}

#[test]
fn sprinting_past_alarms_but_quiet_witness_is_tolerated() {
    assert!(capybara_alarms(2, false));
    assert!(capybara_alarms(4, true));
    assert!(!capybara_alarms(3, false));
    assert!(!capybara_alarms(5, true));
    let fields = Fields::new();
    let mut sprinted = herd();
    run(
        &mut sprinted,
        &fields,
        pt(20, 15),
        true,
        SunPhase::Dusk,
        Front::Bloom,
        10,
    );
    assert!(sprinted.alarms >= 1);
    let mut quiet = herd();
    run(
        &mut quiet,
        &fields,
        pt(20, 15),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        10,
    );
    assert_eq!(quiet.alarms, 0);
}

#[test]
fn grazing_thins_the_lawn() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), CapybaraCoat::Russet, CapybaraStage::Adult);
    engine.add_lawn(pt(20, 10), 5);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        400,
    );
    assert!(engine.grazes > 0, "grazes {}", engine.grazes);
    assert!(
        engine.lawn_at(pt(20, 10)) < 5 || engine.lawn_thinnings > 0,
        "lawn {} thinnings {}",
        engine.lawn_at(pt(20, 10)),
        engine.lawn_thinnings
    );
}

#[test]
fn rested_lawn_recovers() {
    let fields = Fields::new();
    let mut engine = herd();
    engine.add_lawn(pt(5, 5), 3);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        260,
    );
    assert!(
        engine.lawn_at(pt(5, 5)) > 3,
        "rested lawn {}",
        engine.lawn_at(pt(5, 5))
    );
}

#[test]
fn soaking_and_birds_clean_parasites() {
    let fields = Fields::shallows();
    let mut engine = herd();
    for pos in [pt(20, 10), pt(21, 10), pt(20, 11), pt(21, 11)] {
        engine.add_spring(pos, 9);
    }
    let before = engine
        .population
        .iter()
        .map(|s| u32::from(s.parasites))
        .sum::<u32>();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        700,
    );
    assert!(engine.heat_seeking);
    assert!(engine.soaks > 0, "soaks {}", engine.soaks);
    assert!(
        engine.bird_perchings > 0,
        "bird perchings {}",
        engine.bird_perchings
    );
    let after = engine
        .population
        .iter()
        .filter(|s| s.stage == CapybaraStage::Adult)
        .map(|s| u32::from(s.parasites))
        .sum::<u32>();
    assert!(after < before, "parasites {before} -> {after}");
}

#[test]
fn pups_trail_the_nearest_adult() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), CapybaraCoat::Russet, CapybaraStage::Adult);
    engine.add_lawn(pt(20, 10), 9);
    engine.add(pt(30, 10), CapybaraCoat::Russet, CapybaraStage::Pup);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        300,
    );
    let adult = engine
        .population
        .iter()
        .find(|s| s.stage == CapybaraStage::Adult)
        .unwrap()
        .pos;
    let pup = engine
        .population
        .iter()
        .find(|s| s.stage == CapybaraStage::Pup)
        .unwrap()
        .pos;
    let dist = u32::from(adult.x.abs_diff(pup.x))
        + u32::from(adult.y.abs_diff(pup.y));
    assert!(dist < 10, "pup trailed to dist {dist}");
}

#[test]
fn matriline_rank_leads_and_subordinate_yields_cell() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add_ranked(
        pt(20, 10),
        CapybaraCoat::Golden,
        CapybaraStage::Adult,
        false,
        9,
    );
    engine.add_ranked(
        pt(20, 10),
        CapybaraCoat::Russet,
        CapybaraStage::Adult,
        true,
        3,
    );
    engine.add_lawn(pt(20, 10), 9);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        200,
    );
    assert_eq!(engine.leader_rank, 9);
    let positions: Vec<Point> =
        engine.population.iter().map(|s| s.pos).collect();
    assert!(
        positions[0] != positions[1] || engine.yields > 0,
        "subordinate yielded: {positions:?} yields {}",
        engine.yields
    );
}

#[test]
fn lifecycle_pup_to_juvenile_and_witnessed_maturation() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), CapybaraCoat::Pale, CapybaraStage::Pup);
    engine.population[0].age = CAPYBARA_PUP_TICKS - 1;
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        3,
    );
    assert_eq!(engine.population[0].stage, CapybaraStage::Juvenile);

    let mut engine = bare();
    engine.add(
        pt(20, 10),
        CapybaraCoat::Pale,
        CapybaraStage::Juvenile,
    );
    engine.add_lawn(pt(20, 10), 9);
    engine.population[0].age = CAPYBARA_JUVENILE_TICKS - 1;
    let events = run(
        &mut engine,
        &fields,
        pt(20, 14),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        3,
    );
    assert_eq!(engine.matured, 1);
    assert!(events.iter().any(|e| matches!(
        e,
        CapybaraEvent::Matured {
            witnessed: true,
            points,
            ..
        } if *points > 0
    )));
}

#[test]
fn frost_torpor_with_long_recovery() {
    let fields = Fields::new();
    let mut engine = herd();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        30,
    );
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Frost,
        10,
    );
    assert_eq!(engine.activity, 0);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        50,
    );
    assert!(engine.torpor_recovery > 0);
    assert!(engine.activity <= 100);
    assert_eq!(engine.display_state(), "torpor recovery");
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let mut engine = bare();
    engine.add(pt(10, 5), CapybaraCoat::Russet, CapybaraStage::Adult);
    engine.add(pt(12, 5), CapybaraCoat::Russet, CapybaraStage::Juvenile);
    engine.add(pt(14, 5), CapybaraCoat::Russet, CapybaraStage::Pup);
    engine.add_spring(pt(16, 5), 9);
    engine.add_lawn(pt(18, 5), 9);
    assert_eq!(engine.glyph_at(pt(10, 5)), Some('▬'));
    assert_eq!(engine.glyph_at(pt(12, 5)), Some('▭'));
    assert_eq!(engine.glyph_at(pt(14, 5)), Some('▪'));
    assert_eq!(engine.glyph_at(pt(16, 5)), Some('≈'));
    assert_eq!(engine.glyph_at(pt(18, 5)), Some('♣'));
    assert!(engine.color_at(pt(10, 5)).is_some());
    assert!(engine.wash_at(pt(10, 5)).is_some());
    assert!(engine.wash_at(pt(16, 5)).is_some());
    assert!(engine.strong_at(pt(10, 5)));
    assert!(!engine.strong_at(pt(14, 5)));
    let _ = CAPYBARA_TRACE_MIN;
}

#[test]
fn hud_summary_and_rank_report_the_herd() {
    let fields = Fields::new();
    let mut engine = herd();
    run(
        &mut engine,
        &fields,
        pt(20, 15),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        200,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("capybara"), "{hud}");
    assert!(hud.contains("[F16]"), "{hud}");
    assert!(hud.contains("cohesion"), "{hud}");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("capybara:"), "{summary}");
    assert!(summary.contains(engine.rank()), "{summary}");
}

#[test]
fn deterministic_same_dusk_same_herd() {
    let fields = Fields::shallows();
    let mut a = CapybaraEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = a.clone();
    for engine in [&mut a, &mut b] {
        run(
            engine,
            &fields,
            pt(39, 19),
            false,
            SunPhase::Dusk,
            Front::Bloom,
            300,
        );
    }
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.cohesion, b.cohesion);
    assert_eq!(a.bouts, b.bouts);
    for (x, y) in a.population.iter().zip(b.population.iter()) {
        assert_eq!(x.pos, y.pos);
    }
}

#[test]
fn save_round_trip_preserves_the_herd() {
    let fields = Fields::shallows();
    let mut engine = CapybaraEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        200,
    );
    let json = serde_json::to_string(&engine).unwrap();
    let back: CapybaraEngine = serde_json::from_str(&json).unwrap();
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.bouts, engine.bouts);
    assert_eq!(back.ticks, engine.ticks);
    // Old saves without the field default in.
    let empty: CapybaraEngine = serde_json::from_str("{}").unwrap();
    assert!(empty.population.is_empty());
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(CapybaraEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!CapybaraEngine::mode_supported(
        GameMode::Campaign
    ));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.capybara.view;
    assert_eq!(game.toggle_capybara_view(), !before);
    assert_eq!(game.toggle_capybara_view(), before);
    for _ in 0..30 {
        game.update_capybara();
    }
    assert!(game.capybara.is_generated());
}
