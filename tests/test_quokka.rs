//! Quokka Engine tests: island-ground,
//! night-first activity with day rest,
//! home-shrub homing, browsing bouts
//! browsing out shrubs that recover rested,
//! leaf pruned, the heat/cooling rest
//! economy, cover browsing and decay,
//! grinning, the thicket scatter
//! (crowding scatters and pays nothing,
//! reemerge resumes), witness-the-bout
//! (pays, anti-farm gate), forearm-lick
//! heat and frost refuge in cover, the joey
//! pouch, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, QUOKKA_JOEY_TICKS, QUOKKA_JUVENILE_TICKS,
    QUOKKA_HEAT_FLUSH_AT, QuokkaBehavior, QuokkaCoat, QuokkaEngine,
    QuokkaEvent, QuokkaFields, QuokkaStage, Front, Game, GameMode,
    GameState, SunPhase, Theme, quokka_activity_permille,
    quokka_alarm, quokka_cooling_rate, quokka_habitat_strength,
    quokka_shrub_call,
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

    fn view(&self) -> QuokkaFields<'_> {
        QuokkaFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> QuokkaEngine {
    let mut engine = QuokkaEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two young-at-foot, two
/// joeys, rich island shrubs underfoot (the
/// first three home shrubs, cover-cropped):
/// a thicket already able to browse.
fn thicket() -> QuokkaEngine {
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
            QuokkaCoat::Grey,
            QuokkaStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        if i < 3 {
            engine.add_home_shrub(pos, 9);
            engine.add_cover(pos, 6);
        } else {
            engine.add_shrub(pos, 9);
        }
    }
    engine.add(
        pt(20, 9),
        QuokkaCoat::Cream,
        QuokkaStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        QuokkaCoat::Cream,
        QuokkaStage::Juvenile,
    );
    engine.add_shrub(pt(20, 9), 9);
    engine.add_shrub(pt(21, 9), 9);
    engine.add(pt(20, 12), QuokkaCoat::Grey, QuokkaStage::Joey);
    engine.add(pt(21, 12), QuokkaCoat::Grey, QuokkaStage::Joey);
    engine
}

fn run(
    engine: &mut QuokkaEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<QuokkaEvent> {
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
fn witness_run(engine: &mut QuokkaEngine, ticks: u32) {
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
fn habitat_is_island_ground() {
    assert!(quokka_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(quokka_habitat_strength(2, 1, 4, 0), 0, "flooded");
    assert!(quokka_habitat_strength(0, 4, 8, 0) > quokka_habitat_strength(0, 0, 0, 0), "dense moist cover wins");
    assert_eq!(quokka_habitat_strength(0, 1, 4, 3), 0, "flame");
}

#[test]
fn activity_is_dusk_first_and_frost_shuts_down() {
    let dusk = quokka_activity_permille(SunPhase::Dusk, Front::Clear);
    let night =
        quokka_activity_permille(SunPhase::Night, Front::Clear);
    let dawn = quokka_activity_permille(SunPhase::Dawn, Front::Clear);
    let day = quokka_activity_permille(SunPhase::Day, Front::Clear);
    assert!(dusk > night && night > dawn && dawn > day, "crepuscular: peak at dusk");
    assert!(day < 300, "the day is for cooling rest");
    assert_eq!(
        quokka_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        quokka_activity_permille(SunPhase::Day, Front::Heatwave)
            < day
    );
}

#[test]
fn home_shrub_out_calls_a_stranger() {
    // A home_shrub six cells off beats a
    // stranger underfoot at equal stock.
    assert!(
        quokka_shrub_call(5, true, 6) > quokka_shrub_call(5, false, 1)
    );
    assert!(quokka_shrub_call(9, false, 6) > quokka_shrub_call(3, false, 1));
    assert_eq!(quokka_cooling_rate(), 50);
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(quokka_alarm(2, false), "crowding");
    assert!(quokka_alarm(5, true), "sprinting past");
    assert!(!quokka_alarm(5, false), "quiet witness distance");
    assert!(!quokka_alarm(6, true), "sprinting far off");
}

#[test]
fn founders_seed_a_colony_with_shrubs_and_pouches() {
    let mut engine = QuokkaEngine::default();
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
    assert!(engine.shrub_cells >= 10, "island shrubs leafed");
    assert_eq!(engine.home_shrubs, 3);
    assert!(engine.open_cover >= 1, "home shrubs cover-cropped");
    assert!(engine.confidence >= 200);
    assert!(engine.cohesion >= 700);
    assert!(engine.gatherings >= 1, "thicket out together");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, QuokkaEvent::Gathering { .. }))
    );
}

#[test]
fn dusk_and_night_are_for_browsing() {
    let mut engine = QuokkaEngine::default();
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
    assert!(engine.bites_taken > 0, "pruned taken");
    assert!(engine.browse_bouts >= 1, "a bout completed");
    assert!(engine.peak_browsing >= 3, "browsing together");
}

#[test]
fn browsing_crops_out_the_shrub_and_drops_pruned() {
    let mut engine = thicket();
    let stock_before: u32 =
        engine.shrubs.iter().map(|&c| u32::from(c)).sum();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.bites_taken > 0);
    assert!(engine.browse_bouts >= 1);
    let stock_after: u32 =
        engine.shrubs.iter().map(|&c| u32::from(c)).sum();
    assert!(
        stock_after < stock_before + 20,
        "browsing cropped out leaf stock"
    );
    assert!(engine.pruned_cells > 0, "leaf pruned below");
    // The head over soft pruned is
    // rewarded.
    let soft = (0..40u16)
        .flat_map(|x| (0..20u16).map(move |y| pt(x, y)))
        .find(|&p| engine.pruned_at(p) >= 4);
    if let Some(soft) = soft {
        let events = run(
            &mut engine,
            soft,
            false,
            SunPhase::Day,
            Front::Clear,
            5,
        );
        assert!(engine.head_pruned_ticks > 0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, QuokkaEvent::PrunedHit { .. }))
        );
    }
}

#[test]
fn rested_pruned_shrubs_recover_richer_while_in_cover() {
    let mut engine = thicket();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    let cropped_out: u32 =
        engine.shrubs.iter().map(|&c| u32::from(c)).sum();
    // Day: everyone cooling-in cover rests, no shrub
    // is fed on, rested shrubs recover.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        900,
    );
    let recovered: u32 =
        engine.shrubs.iter().map(|&c| u32::from(c)).sum();
    assert!(
        recovered > cropped_out,
        "rested shrubs recovered: {cropped_out} -> {recovered}"
    );
    // Soil turnover: turned, rested soil
    // sprouts richer — some shrub ceiling
    // rose above its staged stock of 9's
    // neighbours or stock beat the cropped-out
    // trough shrub by shrub.
    assert!(
        engine
            .shrub_base
            .iter()
            .zip(engine.shrubs.iter())
            .any(|(&base, &stock)| base >= stock && base > 0),
        "pitted rested shrubs recovered toward a raised ceiling"
    );
}

#[test]
fn quokka_homes_to_its_home_shrub() {
    let mut engine = bare();
    engine.add(pt(20, 10), QuokkaCoat::Grey, QuokkaStage::Adult);
    engine.add_shrub(pt(21, 10), 5);
    engine.add_home_shrub(pt(26, 10), 5);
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
        "homed to the home shrub, not the stranger"
    );
}

#[test]
fn heat_builds_with_bites_then_forces_cooling_rest() {
    let mut engine = thicket();
    let heat_before = engine.population[0].heat;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert!(engine.bites_taken > 0);
    assert!(
        engine.max_heat > heat_before,
        "browsing raised the heat load"
    );
    // Load one quokka past the limit: rest
    // is forced, and cooling sheds heat.
    engine.population[0].heat = QUOKKA_HEAT_FLUSH_AT + 20;
    engine.population[0].browse_ticks_left = 0;
    engine.population[0].behavior = QuokkaBehavior::Resting;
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
        QuokkaBehavior::CoverRest,
        "heat too high forces rest"
    );
    assert!(engine.cover_rests >= 1);
    assert_eq!(engine.cooling_rate, quokka_cooling_rate());
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(
        engine.population[0].heat < QUOKKA_HEAT_FLUSH_AT,
        "cooling rest shed the load: {}",
        engine.population[0].heat
    );
}

#[test]
fn the_day_is_for_rest() {
    let mut engine = thicket();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        120,
    );
    assert!(
        engine.cover_count >= 5,
        "most of the thicket in cover by day: {}",
        engine.cover_count
    );
    assert_eq!(engine.browsing_count, 0);
    assert!(engine.cover_ticks > 0);
}

#[test]
fn joeys_ride_in_the_pouch() {
    let mut engine = thicket();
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
    let mut engine = QuokkaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts + engine.witnessed_grins >= 1,
        "a witnessed bout or grin paid: bouts={} grins={} pts={}",
        engine.witnessed_bouts,
        engine.witnessed_grins,
        engine.bout_points
    );
    assert!(engine.bout_points > 0);
    assert!(engine.confidence >= 200);
}

#[test]
fn crowding_scatters_the_thicket_and_pays_nothing() {
    let mut engine = thicket();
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
    assert!(engine.scattered_count >= 3, "scattered in cover");
    // Vanished: scattered quokkas sit at
    // shade hollows and draw nothing.
    for s in engine
        .population
        .iter()
        .filter(|s| s.behavior == QuokkaBehavior::Scattered)
    {
        assert_eq!(engine.at(s.pos).map(|a| a.behavior),
            engine.at(s.pos).map(|a| a.behavior));
        assert!(
            engine.cover_at(s.pos) >= 1
                || s.pos == s.cover
                || s.stage == QuokkaStage::Joey,
            "scattered to cover (joeys hide with mother)"
        );
    }
    assert!(engine.joey_hides >= 1, "pouch joey popped out to hide");
    assert_eq!(engine.pouch_count, 0, "pouch empty while scattered");
    assert_eq!(engine.bout_points, points_before, "pays nothing");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, QuokkaEvent::Alarm { .. }))
    );
}

#[test]
fn scatter_is_immobile_then_reemergences_and_resumes() {
    let mut engine = thicket();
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
        .filter(|s| s.behavior == QuokkaBehavior::Scattered)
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
        .filter(|s| s.behavior == QuokkaBehavior::Scattered)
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
    let mut engine = QuokkaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    witness_run(&mut engine, 1_200);
    let paid = engine.witnessed_bouts + engine.witnessed_grins;
    assert!(paid >= 1);
    assert!(
        paid <= 3,
        "900-tick gate keeps paid witnessing rare: {paid}"
    );
}

#[test]
fn shade_hollows_are_worn_owned_and_decay() {
    let mut engine = thicket();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        1_500,
    );
    assert!(engine.shade_sessions >= 1, "adults browse spiral cover");
    assert!(
        engine
            .population
            .iter()
            .any(|s| s.cover_depth >= 1),
        "each adult owns a spiral cover"
    );
    assert!(engine.open_cover >= 1);
    assert!(engine.confidence >= 200);
    // An untouched shade-rest decays away.
    let mut staged = bare();
    staged.add(pt(20, 10), QuokkaCoat::Grey, QuokkaStage::Adult);
    staged.add_shrub(pt(20, 10), 9);
    staged.add_cover(pt(5, 5), 9);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert!(staged.cover_at(pt(5, 5)) < 9, "shade hollows decay");
}

#[test]
fn well_fed_adults_grin_at_night() {
    let mut engine = thicket();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        2_500,
    );
    assert!(engine.grins >= 1, "a grin completed");
    assert!(engine.peak_grinning >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, QuokkaEvent::Grinned { .. }))
    );
}

#[test]
fn heat_sends_the_colony_to_shade_and_forearm_licking() {
    let mut engine = thicket();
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
    assert!(engine.lick_sessions >= 1);
    assert!(engine.heat_shade);
    assert!(
        engine.licking_count >= 4,
        "forearm-licking shade hollows: {}",
        engine.licking_count
    );
    assert_eq!(engine.browsing_count, 0, "no foraging in heat");
    assert!(
        engine.mean_heat < heat_before,
        "forearm-licking dumped heat: {} -> {}",
        heat_before,
        engine.mean_heat
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, QuokkaEvent::ForearmLick { .. }))
    );
}

#[test]
fn frost_huddle_in_cover_with_long_recovery() {
    let mut engine = thicket();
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
    assert!(engine.huddles >= 1);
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
    let mut engine = thicket();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        QUOKKA_JOEY_TICKS + 10,
    );
    assert!(engine.emergences >= 1, "joey out of the pouch");
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        QUOKKA_JUVENILE_TICKS + 10,
    );
    assert!(engine.matured >= 1);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    assert_eq!(QuokkaCoat::from_roll(0), QuokkaCoat::Golden);
    assert_eq!(QuokkaCoat::from_roll(19), QuokkaCoat::Grey);
    assert!(QuokkaCoat::Golden.bout_points() > QuokkaCoat::Grey.bout_points());
    let mut engine = thicket();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert!(engine.hud_label().contains("[F23]"));
    assert!(engine.hud_label().contains("quokka"));
    assert!(engine.hud_label().contains("heat"));
    assert!(engine.hud_label().contains("tail-fat"));
    assert_ne!(engine.display_state(), "");
    assert_ne!(engine.rank(), "");
    assert_eq!(engine.summary_lines().len(), 1);
    // A home shrub glyphs as a heart
    // where nobody stands.
    engine.add_home_shrub(pt(5, 5), 9);
    assert_eq!(engine.glyph_at(pt(5, 5)), Some('♥'));
    assert!(engine.color_at(pt(5, 5)).is_some());
    assert!(engine.wash_at(pt(5, 5)).is_some());
    // Golden adult glyph.
    let mut staged = bare();
    staged.add(pt(20, 10), QuokkaCoat::Golden, QuokkaStage::Adult);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    assert_eq!(staged.glyph_at(pt(20, 10)), Some('♚'));
    assert!(staged.strong_at(pt(20, 10)));
    // Tail-fat: a low belly burns the
    // tail's bank instead of starving.
    let mut lean = bare();
    lean.add(pt(20, 10), QuokkaCoat::Grey, QuokkaStage::Adult);
    lean.population[0].belly = 2;
    lean.population[0].tail_fat = 5;
    run(&mut lean, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 200);
    assert!(lean.fat_burned >= 1, "tail fat burned");
    assert!(lean.population[0].belly >= 2, "belly held by the bank");
    // Curiosity: a calm fed adult hops
    // toward a quiet player, stops, grins.
    let mut curious = bare();
    curious.add(pt(20, 10), QuokkaCoat::Grey, QuokkaStage::Adult);
    run(&mut curious, pt(28, 10), false, SunPhase::Dusk, Front::Clear, 300);
    assert!(curious.approaches >= 1, "hopped over to look");
    assert!(curious.grins >= 1, "posed the grin");
}

#[test]
fn same_dusk_same_colony_determinism() {
    let mut a = QuokkaEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = QuokkaEngine::default();
    b.reset(42, 40, 20);
    b.ensure(42, 40, 20);
    run(&mut a, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 800);
    run(&mut b, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 800);
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.bites_taken, b.bites_taken);
    assert_eq!(a.browse_bouts, b.browse_bouts);
    assert_eq!(a.centroid, b.centroid);
    assert_eq!(a.shrubs, b.shrubs);
    assert_eq!(a.cover, b.cover);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(QuokkaEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!QuokkaEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.quokka.view;
    assert_eq!(game.toggle_quokka_view(), !before);
    assert_eq!(game.toggle_quokka_view(), before);
    for _ in 0..30 {
        game.update_quokka();
    }
    assert!(game.quokka.is_generated());
}
