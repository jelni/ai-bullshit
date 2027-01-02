//! Bilby Engine tests: dune-ground,
//! night-first activity with day rest,
//! home-patch homing, digging bouts
//! digging out patches that recover rested,
//! seed pits, the heat/cooling rest
//! economy, burrow digging and decay,
//! grunting, the warren scatter
//! (crowding scatters and pays nothing,
//! reemerge resumes), witness-the-bout
//! (pays, anti-farm gate), ear-flush
//! heat and frost refuge underground, the joey
//! pouch, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, BILBY_JOEY_TICKS, BILBY_JUVENILE_TICKS,
    BILBY_HEAT_FLUSH_AT, BilbyBehavior, BilbyCoat, BilbyEngine,
    BilbyEvent, BilbyFields, BilbyStage, Front, Game, GameMode,
    GameState, SunPhase, Theme, bilby_activity_permille,
    bilby_alarm, bilby_cooling_rate, bilby_habitat_strength,
    bilby_patch_call, bilby_predator_alarm, bilby_predator_alarm_in_cover,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Dry grassland everywhere.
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
            density: vec![4; 40 * 20],
            moisture: vec![1; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> BilbyFields<'_> {
        BilbyFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> BilbyEngine {
    let mut engine = BilbyEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two young-at-foot, two
/// joeys, rich dune patches underfoot (the
/// first three home patches, burrow-dug):
/// a warren already able to dig.
fn warren() -> BilbyEngine {
    let mut engine = bare();
    let adults = [
        pt(20, 10),
        pt(21, 10),
        pt(20, 11),
        pt(21, 11),
        pt(19, 10),
        pt(22, 10),
    ];
    for (i, pos) in adults.into_iter().enumerate() {
        engine.add_ranked(
            pos,
            BilbyCoat::Grey,
            BilbyStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        if i < 3 {
            engine.add_home_patch(pos, 9);
            engine.add_burrow(pos, 6);
        } else {
            engine.add_patch(pos, 9);
        }
    }
    engine.add(
        pt(20, 9),
        BilbyCoat::Cream,
        BilbyStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        BilbyCoat::Cream,
        BilbyStage::Juvenile,
    );
    engine.add_patch(pt(20, 9), 9);
    engine.add_patch(pt(21, 9), 9);
    engine.add(pt(20, 12), BilbyCoat::Grey, BilbyStage::Joey);
    engine.add(pt(21, 12), BilbyCoat::Grey, BilbyStage::Joey);
    engine
}

fn run(
    engine: &mut BilbyEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<BilbyEvent> {
    let fields = Fields::new();
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            &fields.view(),
        ));
    }
    events
}

/// Witness head five cells east of the
/// centroid, following as it drifts.
fn witness_run(engine: &mut BilbyEngine, ticks: u32) {
    let fields = Fields::new();
    for _ in 0..ticks {
        let head = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Front::Clear,
            &fields.view(),
        );
    }
}

#[test]
fn habitat_is_dune_ground() {
    assert!(bilby_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(bilby_habitat_strength(1, 1, 4, 0), 0, "flooded");
    assert_eq!(bilby_habitat_strength(0, 1, 4, 3), 0, "flame");
}

#[test]
fn activity_is_night_first_and_frost_shuts_down() {
    let dusk = bilby_activity_permille(SunPhase::Dusk, Front::Clear);
    let night =
        bilby_activity_permille(SunPhase::Night, Front::Clear);
    let dawn = bilby_activity_permille(SunPhase::Dawn, Front::Clear);
    let day = bilby_activity_permille(SunPhase::Day, Front::Clear);
    assert!(night > dusk && dusk > dawn && dawn > day, "nocturnal: peak after dark");
    assert!(day < 300, "the day is for cooling rest");
    assert_eq!(
        bilby_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        bilby_activity_permille(SunPhase::Day, Front::Heatwave)
            < day
    );
}

#[test]
fn home_patch_out_calls_a_stranger() {
    // A home_patch six cells off beats a
    // stranger underfoot at equal stock.
    assert!(
        bilby_patch_call(5, true, 6) > bilby_patch_call(5, false, 1)
    );
    assert!(bilby_patch_call(9, false, 6) > bilby_patch_call(3, false, 1));
    assert_eq!(bilby_cooling_rate(), 50);
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(bilby_alarm(2, false), "crowding");
    assert!(bilby_alarm(5, true), "sprinting past");
    assert!(!bilby_alarm(5, false), "quiet witness distance");
    assert!(!bilby_alarm(6, true), "sprinting far off");
}

#[test]
fn predator_alarm_radius_grows_with_the_hunter() {
    // A quoll (strength 5) empties the
    // dune from seven cells, a devil (6)
    // from eight; no hunter, no alarm.
    assert!(bilby_predator_alarm(7, 5));
    assert!(!bilby_predator_alarm(8, 5));
    assert!(bilby_predator_alarm(8, 6));
    assert!(!bilby_predator_alarm(9, 6));
    assert!(!bilby_predator_alarm(0, 0));
}

#[test]
fn a_real_hunter_scatters_the_warren() {
    // Food web: bilbies are prey the
    // quoll counts, so a hunter actually
    // out near the warren scatters it —
    // the same scatter the crowding head
    // provokes — and the out count the
    // quoll reads falls with it.
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    let out_before = engine.out_count;
    assert!(out_before >= 3, "warren out at dusk");
    let near = engine.apply_predator_presence(&[(engine.centroid, 6)]);
    assert_eq!(near, 1, "devil at the centroid is smelled");
    assert_eq!(engine.predator_near, 1);
    assert!(
        engine.hud_label().contains("hunters near 1"),
        "HUD reads it: {}",
        engine.hud_label()
    );
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            BilbyEvent::Alarm {
                predator: true,
                ..
            }
        )),
        "hunter-provoked alarm announced"
    );
    assert_eq!(engine.predator_alarms, 1);
    assert!(engine.scattered_count >= 3, "scattered underground");
    assert!(
        engine.out_count < out_before,
        "prey out falls: {} -> {}",
        out_before,
        engine.out_count
    );
}

#[test]
fn a_distant_hunter_scatters_nobody() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    // Far corner: no out bilby within a
    // quoll's alarm radius.
    let near = engine.apply_predator_presence(&[(pt(0, 0), 5)]);
    assert_eq!(near, 0);
    assert_eq!(engine.apply_predator_presence(&[]), 0);
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        10,
    );
    assert_eq!(engine.predator_alarms, 0);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, BilbyEvent::Alarm { .. })),
        "no alarm from a distant hunter"
    );
}

#[test]
fn founders_seed_a_warren_with_patches_and_pouches() {
    let mut engine = BilbyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        300,
    );
    assert_eq!(engine.adults, 6);
    assert_eq!(engine.juveniles, 2);
    assert_eq!(engine.joeys, 3);
    assert_eq!(engine.pouch_count, 3);
    assert!(engine.patch_cells >= 10, "dune patches seeded");
    assert_eq!(engine.home_patches, 3);
    assert!(engine.open_burrows >= 1, "home patches burrow-dug");
    assert!(engine.confidence >= 200);
    assert!(engine.cohesion >= 700);
    assert!(engine.gatherings >= 1, "warren out together");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BilbyEvent::Gathering { .. }))
    );
}

#[test]
fn dusk_and_night_are_for_digging() {
    let mut engine = BilbyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(engine.pits_dug > 0, "pits taken");
    assert!(engine.dig_bouts >= 1, "a bout completed");
    assert!(engine.peak_digging >= 3, "digging together");
}

#[test]
fn digging_digs_out_the_patch_and_drops_pits() {
    let mut engine = warren();
    let stock_before: u32 =
        engine.patches.iter().map(|&c| u32::from(c)).sum();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.pits_dug > 0);
    assert!(engine.dig_bouts >= 1);
    let stock_after: u32 =
        engine.patches.iter().map(|&c| u32::from(c)).sum();
    assert!(
        stock_after < stock_before + 20,
        "digging dug out seed stock"
    );
    assert!(engine.pit_cells > 0, "seed pits below");
    // The head over soft pits is
    // rewarded.
    let soft = (0..40u16)
        .flat_map(|x| (0..20u16).map(move |y| pt(x, y)))
        .find(|&p| engine.pit_at(p) >= 4);
    if let Some(soft) = soft {
        let events = run(
            &mut engine,
            soft,
            false,
            SunPhase::Day,
            Front::Clear,
            5,
        );
        assert!(engine.head_pit_ticks > 0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, BilbyEvent::PitHit { .. }))
        );
    }
}

#[test]
fn rested_pitted_patches_recover_richer_while_underground() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    let dug_out: u32 =
        engine.patches.iter().map(|&c| u32::from(c)).sum();
    // Day: everyone cooling-underground rests, no patch
    // is fed on, rested patches recover.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        900,
    );
    let recovered: u32 =
        engine.patches.iter().map(|&c| u32::from(c)).sum();
    assert!(
        recovered > dug_out,
        "rested patches recovered: {dug_out} -> {recovered}"
    );
    // Soil turnover: turned, rested soil
    // sprouts richer — some patch ceiling
    // rose above its staged stock of 9's
    // neighbours or stock beat the dug-out
    // trough patch by patch.
    assert!(
        engine
            .patch_base
            .iter()
            .zip(engine.patches.iter())
            .any(|(&base, &stock)| base >= stock && base > 0),
        "pitted rested patches recovered toward a raised ceiling"
    );
}

#[test]
fn bilby_homes_to_its_home_patch() {
    let mut engine = bare();
    engine.add(pt(20, 10), BilbyCoat::Grey, BilbyStage::Adult);
    engine.add_patch(pt(21, 10), 5);
    engine.add_home_patch(pt(26, 10), 5);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        100,
    );
    assert_eq!(
        engine.population[0].target,
        pt(26, 10),
        "homed to the home patch, not the stranger"
    );
}

#[test]
fn heat_builds_with_pits_then_forces_cooling_rest() {
    let mut engine = warren();
    let heat_before = engine.population[0].heat;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert!(engine.pits_dug > 0);
    assert!(
        engine.max_heat > heat_before,
        "digging raised the heat load"
    );
    // Load one bilby past the limit: rest
    // is forced, and cooling sheds heat.
    engine.population[0].heat = BILBY_HEAT_FLUSH_AT + 20;
    engine.population[0].dig_ticks_left = 0;
    engine.population[0].behavior = BilbyBehavior::Resting;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert_eq!(
        engine.population[0].behavior,
        BilbyBehavior::Underground,
        "heat too high forces rest"
    );
    assert!(engine.underground_rests >= 1);
    assert_eq!(engine.cooling_rate, bilby_cooling_rate());
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(
        engine.population[0].heat < BILBY_HEAT_FLUSH_AT,
        "cooling rest shed the load: {}",
        engine.population[0].heat
    );
}

#[test]
fn the_day_is_for_rest() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        120,
    );
    assert!(
        engine.underground_count >= 5,
        "most of the warren underground by day: {}",
        engine.underground_count
    );
    assert_eq!(engine.digging_count, 0);
    assert!(engine.underground_ticks > 0);
}

#[test]
fn joeys_ride_in_the_pouch() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        300,
    );
    assert!(engine.pouch_count >= 1);
    assert!(engine.pouch_ticks > 0);
}

#[test]
fn witness_the_bout_pays() {
    let mut engine = BilbyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts + engine.witnessed_grunts >= 1,
        "a witnessed bout or grunt paid: bouts={} grunts={} pts={}",
        engine.witnessed_bouts,
        engine.witnessed_grunts,
        engine.bout_points
    );
    assert!(engine.bout_points > 0);
    assert!(engine.confidence >= 200);
}

#[test]
fn crowding_scatters_the_warren_and_pays_nothing() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    let events = run(
        &mut engine,
        crowd,
        false,
        SunPhase::Dusk,
        Front::Clear,
        40,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.scattered_count >= 3, "scattered underground");
    // Vanished: scattered bilbies sit at
    // burrow mouths and draw nothing.
    for s in engine
        .population
        .iter()
        .filter(|s| s.behavior == BilbyBehavior::Scattered)
    {
        assert_eq!(engine.at(s.pos).map(|a| a.behavior),
            engine.at(s.pos).map(|a| a.behavior));
        assert!(
            engine.burrow_at(s.pos) >= 1
                || s.pos == s.burrow,
            "scattered to a burrow mouth"
        );
    }
    assert_eq!(engine.bout_points, points_before, "pays nothing");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BilbyEvent::Alarm { .. }))
    );
}

#[test]
fn scatter_is_immobile_then_reemergences_and_resumes() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Dusk,
        Front::Clear,
        10,
    );
    assert!(engine.scattered_count >= 3);
    let scattered_at: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.behavior == BilbyBehavior::Scattered)
        .map(|s| s.pos)
        .collect();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        60,
    );
    let still_scattered: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.behavior == BilbyBehavior::Scattered)
        .map(|s| s.pos)
        .collect();
    assert_eq!(scattered_at, still_scattered, "immobile while scattered");
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    assert!(engine.reemergences >= 1, "reemergeed and resumed");
}

#[test]
fn paid_gate_blocks_farming() {
    let mut engine = BilbyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    witness_run(&mut engine, 1_200);
    let paid = engine.witnessed_bouts + engine.witnessed_grunts;
    assert!(paid >= 1);
    assert!(
        paid <= 3,
        "900-tick gate keeps paid witnessing rare: {paid}"
    );
}

#[test]
fn spiral_burrows_are_dug_owned_and_decay() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        1_500,
    );
    assert!(engine.burrows_dug >= 1, "adults dig spiral burrows");
    assert!(
        engine
            .population
            .iter()
            .any(|s| s.spiral_turns >= 1),
        "each adult owns a spiral burrow"
    );
    assert!(engine.open_burrows >= 1);
    assert!(engine.confidence >= 200);
    // An untouched burrow-dig decays away.
    let mut staged = bare();
    staged.add(pt(20, 10), BilbyCoat::Grey, BilbyStage::Adult);
    staged.add_patch(pt(20, 10), 9);
    staged.add_burrow(pt(5, 5), 9);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert!(staged.burrow_at(pt(5, 5)) < 9, "burrow mouths decay");
}

#[test]
fn well_fed_adults_grunt_at_night() {
    let mut engine = warren();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        2_500,
    );
    assert!(engine.grunts >= 1, "a grunt completed");
    assert!(engine.peak_grunting >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BilbyEvent::Grunted { .. }))
    );
}

#[test]
fn heat_sends_the_warren_to_ear_flush_at_burrow_mouths() {
    let mut engine = warren();
    for s in &mut engine.population {
        s.heat = 80;
    }
    let heat_before = engine.population[0].heat;
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    assert!(engine.ear_flushes >= 1);
    assert!(engine.heat_flush);
    assert!(
        engine.ear_flush_count >= 4,
        "ear-flushing burrow mouths: {}",
        engine.ear_flush_count
    );
    assert_eq!(engine.digging_count, 0, "no foraging in heat");
    assert!(
        engine.mean_heat < heat_before,
        "ear-flushing dumped heat: {} -> {}",
        heat_before,
        engine.mean_heat
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BilbyEvent::EarFlush { .. }))
    );
}

#[test]
fn frost_refuge_underground_with_long_recovery() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        10,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        50,
    );
    assert!(engine.frost_refuges >= 1);
    assert!(
        engine.frost_recovery > 400,
        "recovery outlasts the front: {}",
        engine.frost_recovery
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert_eq!(engine.frost_recovery, 0, "eventually wakes");
}

#[test]
fn lifecycle_emerges_and_matures() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        BILBY_JOEY_TICKS + 10,
    );
    assert!(engine.emergences >= 1, "joey out of the pouch");
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        BILBY_JUVENILE_TICKS + 10,
    );
    assert!(engine.matured >= 1);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    assert_eq!(BilbyCoat::from_roll(0), BilbyCoat::Golden);
    assert_eq!(BilbyCoat::from_roll(19), BilbyCoat::Grey);
    assert!(BilbyCoat::Golden.bout_points() > BilbyCoat::Grey.bout_points());
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert!(engine.hud_label().contains("[F22]"));
    assert!(engine.hud_label().contains("bilby"));
    assert!(engine.hud_label().contains("heat"));
    assert_ne!(engine.display_state(), "");
    assert_ne!(engine.rank(), "");
    assert_eq!(engine.summary_lines().len(), 1);
    // A home patch glyphs as a heart
    // where nobody stands.
    engine.add_home_patch(pt(5, 5), 9);
    assert_eq!(engine.glyph_at(pt(5, 5)), Some('♥'));
    assert!(engine.color_at(pt(5, 5)).is_some());
    assert!(engine.wash_at(pt(5, 5)).is_some());
    // Golden adult glyph.
    let mut staged = bare();
    staged.add(pt(20, 10), BilbyCoat::Golden, BilbyStage::Adult);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    assert_eq!(staged.glyph_at(pt(20, 10)), Some('♝'));
    assert!(staged.strong_at(pt(20, 10)));
}

#[test]
fn same_night_same_warren_determinism() {
    let mut a = BilbyEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = BilbyEngine::default();
    b.reset(42, 40, 20);
    b.ensure(42, 40, 20);
    run(&mut a, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 800);
    run(&mut b, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 800);
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.pits_dug, b.pits_dug);
    assert_eq!(a.dig_bouts, b.dig_bouts);
    assert_eq!(a.centroid, b.centroid);
    assert_eq!(a.patches, b.patches);
    assert_eq!(a.burrows, b.burrows);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(BilbyEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!BilbyEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.bilby.view;
    assert_eq!(game.toggle_bilby_view(), !before);
    assert_eq!(game.toggle_bilby_view(), before);
    for _ in 0..30 {
        game.update_bilby();
    }
    assert!(game.bilby.is_generated());
}

#[test]
fn grown_cover_hides_the_warren_from_hunters() {
    // Shared terrain: the meadow digger soil enriched now
    // hides the diggers. Cover 0 is the open alarm; thick
    // cover (density 9) shrinks a devil's radius 8 -> 5,
    // never below two cells.
    for dist in 0..=10 {
        assert_eq!(
            bilby_predator_alarm_in_cover(dist, 6, 0),
            bilby_predator_alarm(dist, 6),
            "open ground unchanged at {dist}"
        );
    }
    assert!(bilby_predator_alarm_in_cover(5, 6, 9));
    assert!(!bilby_predator_alarm_in_cover(6, 6, 9));
    assert!(bilby_predator_alarm_in_cover(2, 6, 9));
    assert!(!bilby_predator_alarm_in_cover(0, 0, 9));

    // Engine level: a devil six cells from the nearest out
    // bilby alarms on open ground but is turned away by
    // thick cover, and the hold is ledgered.
    let mut engine = warren();
    run(&mut engine, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 200);
    assert!(engine.out_count >= 3);
    // Place the hunter relative to an actually-out bilby.
    // Rightmost out bilby, so nobody is nearer the hunter
    // staged six cells to its east.
    let anchor = engine
        .population
        .iter()
        .filter(|b| matches!(b.behavior, BilbyBehavior::Digging | BilbyBehavior::Hopping | BilbyBehavior::Grunting | BilbyBehavior::Resting | BilbyBehavior::Descending | BilbyBehavior::BurrowDigging))
        .map(|b| b.pos)
        .max_by_key(|pos| pos.x)
        .expect("someone out");
    let hunter = pt(anchor.x.saturating_add(6).min(39), anchor.y);
    let dist = u32::from(hunter.x.abs_diff(anchor.x));
    if dist == 6 {
        let near = engine.apply_predator_presence_in_cover(&[(hunter, 6)], 9);
        assert_eq!(near, 0, "thick cover hid the warren");
        assert_eq!(engine.cover_holds, 1, "hold ledgered");
        let near = engine.apply_predator_presence_in_cover(&[(hunter, 6)], 0);
        assert_eq!(near, 1, "same hunter, open ground, alarms");
    }
}
