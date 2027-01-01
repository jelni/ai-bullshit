//! Tasmanian Devil Engine tests: den ground,
//! night-first activity with day denning,
//! carcass call and scent plume, communal
//! feeding under a hierarchy (dominant
//! crunches, subordinates circle/yawn/screech,
//! a bigger devil makes the feeder yield),
//! carcasses ripening, rotting, appearing, and
//! cleaned to bones, fat banking, the
//! scatter-to-dens (crowding pays nothing,
//! re-emerge resumes), witness-the-feast
//! (pays, anti-farm gate), den-shade heat and
//! frost huddle recovery, the joey pouch,
//! determinism, and game-layer integration.

use snake_game::game::{
    DEVIL_JOEY_TICKS, DEVIL_JUVENILE_TICKS, DevilBehavior,
    DevilCoat, DevilEngine, DevilEvent, DevilFields, DevilStage,
    Difficulty, Front, Game, GameMode, GameState, SunPhase, Theme,
    devil_activity_permille, devil_alarm, devil_carcass_call,
    devil_cooling_rate, devil_habitat_strength,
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

    fn view(&self) -> DevilFields<'_> {
        DevilFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> DevilEngine {
    let mut engine = DevilEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults ringed around a ripe carcass
/// (the rank-9 dominant a broad white blaze),
/// three more rich carcasses, home dens under
/// the first three adults, two young-at-foot,
/// two joeys: a mob already able to feast.
fn mob() -> DevilEngine {
    let mut engine = bare();
    engine.add_carcass(pt(20, 10), 9);
    engine.add_ripeness(pt(20, 10), 8);
    for site in [pt(24, 10), pt(16, 10), pt(20, 14)] {
        engine.add_carcass(site, 8);
        engine.add_ripeness(site, 6);
    }
    let adults = [
        pt(19, 10),
        pt(21, 10),
        pt(20, 9),
        pt(20, 11),
        pt(19, 9),
        pt(21, 11),
    ];
    for (i, pos) in adults.into_iter().enumerate() {
        let coat = if i == 0 {
            DevilCoat::WhiteBlaze
        } else {
            DevilCoat::JetBlack
        };
        engine.add_ranked(
            pos,
            coat,
            DevilStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        if i < 3 {
            engine.add_home_den(pos, 8);
        } else {
            engine.add_den(pos, 6);
        }
    }
    engine.add(
        pt(19, 11),
        DevilCoat::ChestBlaze,
        DevilStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        DevilCoat::ChestBlaze,
        DevilStage::Juvenile,
    );
    engine.add(pt(20, 12), DevilCoat::JetBlack, DevilStage::Joey);
    engine.add(pt(19, 12), DevilCoat::JetBlack, DevilStage::Joey);
    engine
}

fn run(
    engine: &mut DevilEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<DevilEvent> {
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
fn witness_run(engine: &mut DevilEngine, ticks: u32) {
    let fields = Fields::new();
    for _ in 0..ticks {
        let head = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Night,
            Front::Clear,
            &fields.view(),
        );
    }
}

#[test]
fn habitat_is_den_ground() {
    assert!(devil_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(devil_habitat_strength(2, 1, 4, 0), 0);
    assert_eq!(devil_habitat_strength(0, 1, 4, 1), 0);
}

#[test]
fn activity_is_night_first_and_frost_shuts_down() {
    let night = devil_activity_permille(SunPhase::Night, Front::Clear);
    let dusk = devil_activity_permille(SunPhase::Dusk, Front::Clear);
    let dawn = devil_activity_permille(SunPhase::Dawn, Front::Clear);
    let day = devil_activity_permille(SunPhase::Day, Front::Clear);
    assert!(night > dusk && dusk > dawn && dawn > day);
    assert!(day < 300, "the day is for denning");
    assert_eq!(
        devil_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(devil_cooling_rate() > 0);
}

#[test]
fn ripe_carcass_out_calls_a_fresh_one() {
    // Ripeness beats distance: the ripe
    // carcass further off calls louder.
    assert!(
        devil_carcass_call(8, 9, 10) > devil_carcass_call(8, 1, 2)
    );
    assert!(
        devil_carcass_call(9, 5, 5) > devil_carcass_call(3, 5, 5)
    );
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(devil_alarm(5, true));
    assert!(!devil_alarm(6, true));
    assert!(devil_alarm(2, false));
    assert!(!devil_alarm(3, false));
    assert!(!devil_alarm(7, false));
}

#[test]
fn founders_seed_a_mob_with_carcasses_and_pouches() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(engine.adults >= 5, "adults {}", engine.adults);
    assert!(engine.carcass_cells >= 1);
    assert!(engine.home_dens >= 1);
    assert!(engine.scent_cells >= 1, "plumes thrown");
    assert!(engine.out_count >= 1, "mob out at night");
    assert!(engine.pouch_count >= 1, "joeys in pouches");
}

#[test]
fn scent_plume_spreads_downwind_and_ripens() {
    let mut engine = bare();
    engine.add_carcass(pt(10, 10), 9);
    engine.add_ripeness(pt(10, 10), 8);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        5,
    );
    assert!(engine.scent_at(pt(10, 10)) >= 5);
    assert!(
        engine.scent_at(pt(14, 10)) > engine.scent_at(pt(6, 10)),
        "downwind {} vs upwind {}",
        engine.scent_at(pt(14, 10)),
        engine.scent_at(pt(6, 10))
    );
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('✜'));
    // Ripening: half-ripe today, riper later.
    let mut engine = bare();
    engine.add_carcass(pt(10, 10), 9);
    engine.add_ripeness(pt(10, 10), 4);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        100,
    );
    assert!(engine.ripeness_at(pt(10, 10)) > 4);
}

#[test]
fn uneaten_carcass_rots_and_fresh_ones_appear() {
    let mut engine = bare();
    engine.add_carcass(pt(10, 10), 9);
    engine.add_ripeness(pt(10, 10), 9);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        301,
    );
    assert!(
        engine.carcass_at(pt(10, 10)) < 9,
        "fully ripe and uneaten, it rots"
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        500,
    );
    assert!(
        engine.carcasses_appeared >= 1,
        "a fresh carcass appeared"
    );
}

#[test]
fn dominant_feeds_first_while_others_circle_and_display() {
    let mut engine = mob();
    let fields = Fields::new();
    let mut first_feeder = None;
    for _ in 0..500 {
        let events = engine.on_tick(
            pt(0, 0),
            false,
            SunPhase::Night,
            Front::Clear,
            &fields.view(),
        );
        let mut feeding_at: Vec<Point> = engine
            .population
            .iter()
            .filter(|d| d.behavior == DevilBehavior::Feeding)
            .map(|d| d.target)
            .collect();
        feeding_at.sort_by_key(|p| (p.x, p.y));
        feeding_at.dedup();
        assert_eq!(
            feeding_at.len(),
            engine.feeding_count as usize,
            "one dominant per carcass"
        );
        for event in events {
            if first_feeder.is_none()
                && let DevilEvent::FeedingStarted { coat } = event
            {
                first_feeder = Some(coat);
            }
        }
    }
    assert_eq!(
        first_feeder,
        Some(DevilCoat::WhiteBlaze),
        "the rank-9 dominant feeds first"
    );
    assert!(engine.crunch_bouts >= 1);
    assert!(engine.crunches_taken >= 5);
    assert!(
        engine.displays >= 1,
        "subordinates displayed while waiting"
    );
    assert_eq!(engine.screeches + engine.yawns, engine.displays);
    assert!(engine.circling_ticks > 0);
    assert!(engine.gatherings >= 1, "mob out together");
}

#[test]
fn bigger_devil_makes_the_feeder_yield() {
    let mut engine = bare();
    engine.add_carcass(pt(20, 10), 9);
    engine.add_ripeness(pt(20, 10), 8);
    engine.add_home_den(pt(19, 10), 8);
    engine.add_ranked(
        pt(19, 10),
        DevilCoat::JetBlack,
        DevilStage::Adult,
        false,
        5,
    );
    engine.population[0].bout_timer = 0;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert_eq!(engine.feeding_count, 1, "low rank feeding");
    // The big one arrives hungry.
    engine.add_ranked(
        pt(21, 10),
        DevilCoat::WhiteBlaze,
        DevilStage::Adult,
        false,
        9,
    );
    let last = engine.population.len() - 1;
    engine.population[last].bout_timer = 0;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    assert!(engine.yields >= 1, "the feeder yielded");
}

#[test]
fn crunching_cleans_a_carcass_to_bones() {
    let mut engine = bare();
    engine.add_carcass(pt(20, 10), 2);
    engine.add_ripeness(pt(20, 10), 8);
    engine.add_home_den(pt(19, 10), 8);
    engine.add_ranked(
        pt(19, 10),
        DevilCoat::JetBlack,
        DevilStage::Adult,
        false,
        9,
    );
    engine.population[0].bout_timer = 0;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    assert!(engine.carcasses_cleaned >= 1);
    assert_eq!(engine.carcass_at(pt(20, 10)), 0);
    assert!(engine.bones_at(pt(20, 10)) >= 5);
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('☠'));
}

#[test]
fn scent_tracking_reaches_the_carcass() {
    let mut engine = bare();
    engine.add_carcass(pt(16, 10), 9);
    engine.add_ripeness(pt(16, 10), 8);
    engine.add_home_den(pt(10, 10), 8);
    engine.add_ranked(
        pt(10, 10),
        DevilCoat::JetBlack,
        DevilStage::Adult,
        false,
        9,
    );
    engine.population[0].bout_timer = 0;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(engine.tracking_ticks > 0);
    assert!(
        engine.crunch_bouts >= 1,
        "tracked the plume and fed"
    );
}

#[test]
fn fat_banks_when_belly_is_full() {
    let mut engine = bare();
    engine.add_carcass(pt(20, 10), 9);
    engine.add_ripeness(pt(20, 10), 8);
    engine.add_home_den(pt(19, 10), 8);
    engine.add_ranked(
        pt(19, 10),
        DevilCoat::JetBlack,
        DevilStage::Adult,
        false,
        9,
    );
    engine.population[0].bout_timer = 0;
    engine.population[0].belly = 9;
    engine.population[0].fat_reserve = 3;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert!(engine.fat_stored >= 1, "surplus banked as fat");
}

#[test]
fn day_denning_vanishes_and_night_wakes() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        300,
    );
    assert!(
        engine.denning_count >= 6,
        "denning {}",
        engine.denning_count
    );
    assert_eq!(engine.out_count, 0);
    assert!(
        engine
            .population
            .iter()
            .filter(|d| d.behavior == DevilBehavior::Denning)
            .all(|d| engine.at(d.pos).is_none_or(|shown| {
                shown.behavior != DevilBehavior::Denning
            })),
        "denning devils are not shown"
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(engine.out_count >= 3, "night wakes the mob");
}

#[test]
fn joeys_ride_in_the_pouch() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        100,
    );
    assert!(engine.pouch_count >= 1);
    assert!(engine.pouch_ticks > 0);
}

#[test]
fn witness_the_feast_pays() {
    let mut engine = mob();
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts >= 1,
        "witnessed bouts {}",
        engine.witnessed_bouts
    );
    assert!(engine.bout_points > 0);
    assert!(engine.confidence >= 200);
}

#[test]
fn crowding_scatters_the_mob_and_pays_nothing() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.scattered_count >= 1);
    assert_eq!(engine.out_count, 0, "vanished into dens");
    assert_eq!(engine.bout_points, points_before);
    assert!(engine.joey_hides >= 1, "joeys hid with mothers");
}

#[test]
fn sprinting_past_scatters_the_mob() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    let head = Point {
        x: (engine.centroid.x + 4).min(38),
        y: engine.centroid.y,
    };
    run(
        &mut engine,
        head,
        true,
        SunPhase::Night,
        Front::Clear,
        10,
    );
    assert!(engine.alarms >= 1, "sprint within five scatters");
}

#[test]
fn scatter_is_immobile_then_reemerges_and_resumes() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        10,
    );
    assert!(engine.scattered_count >= 1);
    let frozen: Vec<Point> = engine
        .population
        .iter()
        .filter(|d| d.behavior == DevilBehavior::Scattered)
        .map(|d| d.pos)
        .collect();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        50,
    );
    let still: Vec<Point> = engine
        .population
        .iter()
        .filter(|d| d.behavior == DevilBehavior::Scattered)
        .map(|d| d.pos)
        .collect();
    assert_eq!(frozen, still, "hidden in the den");
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        800,
    );
    assert!(engine.reemergences >= 1);
    assert!(engine.out_count >= 1, "resumed");
}

#[test]
fn paid_gate_blocks_farming() {
    let mut engine = mob();
    let mut paid_at = None;
    for tick in 0..2_400 {
        witness_run(&mut engine, 1);
        if engine.witnessed_bouts >= 1 {
            paid_at = Some(tick);
            break;
        }
    }
    assert!(paid_at.is_some(), "a witnessing paid");
    witness_run(&mut engine, 300);
    assert_eq!(
        engine.witnessed_bouts, 1,
        "900-tick gate: no second payment yet"
    );
}

#[test]
fn heat_sends_the_mob_to_den_shade() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Heatwave,
        400,
    );
    assert!(engine.shade_sessions >= 1);
    assert!(
        engine.shade_count >= 3,
        "shade-resting {}",
        engine.shade_count
    );
    assert_eq!(engine.feeding_count, 0);
}

#[test]
fn frost_huddle_recovery_outlasts_the_front() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Frost,
        100,
    );
    assert!(engine.huddles >= 1);
    assert_eq!(engine.out_count, 0);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert_eq!(
        engine.out_count, 0,
        "recovery outlasts the front"
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert!(engine.out_count >= 1, "recovered and out");
}

#[test]
fn lifecycle_emerges_and_matures_inheriting_coat() {
    let mut engine = mob();
    // A joey about to emerge.
    let joey = engine
        .population
        .iter()
        .position(|d| d.stage == DevilStage::Joey)
        .expect("a joey");
    engine.population[joey].age = DEVIL_JOEY_TICKS - 5;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        20,
    );
    assert!(engine.emergences >= 1);
    // A young-at-foot about to mature.
    let young = engine
        .population
        .iter()
        .position(|d| d.stage == DevilStage::Juvenile)
        .expect("a juvenile");
    engine.population[young].age = DEVIL_JUVENILE_TICKS - 5;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        20,
    );
    assert!(engine.matured >= 1);
    // Breeding: the rank-9 white-blaze mother
    // takes a joey inheriting coat and rank.
    let mut engine = mob();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert!(engine.births >= 1, "a joey was born in season");
    assert!(
        engine.population.iter().any(|d| {
            d.stage == DevilStage::Joey
                && d.coat == DevilCoat::WhiteBlaze
                && d.rank == 9
        }),
        "joey inherited the mother's coat and rank"
    );
}

#[test]
fn determinism_same_night_same_mob() {
    let mut a = mob();
    let mut b = mob();
    witness_run(&mut a, 800);
    witness_run(&mut b, 800);
    assert_eq!(a.crunch_bouts, b.crunch_bouts);
    assert_eq!(a.displays, b.displays);
    assert_eq!(a.bout_points, b.bout_points);
    let pos_a: Vec<Point> =
        a.population.iter().map(|d| d.pos).collect();
    let pos_b: Vec<Point> =
        b.population.iter().map(|d| d.pos).collect();
    assert_eq!(pos_a, pos_b);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    let mut engine = bare();
    engine.add_home_den(pt(20, 10), 8);
    engine.add(
        pt(20, 10),
        DevilCoat::WhiteBlaze,
        DevilStage::Adult,
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        5,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('♞'));
    assert!(engine.strong_at(pt(20, 10)));
    assert!(engine.color_at(pt(20, 10)).is_some());
    assert!(engine.wash_at(pt(20, 10)).is_some());
    let hud = engine.hud_label();
    assert!(hud.contains("devil"), "{hud}");
    assert!(hud.contains("[m]"), "{hud}");
    assert!(hud.contains("carcass"), "{hud}");
    assert_eq!(engine.rank(), "Den Stranger");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("devil:"), "{summary}");
    assert!(summary.contains("Den Stranger"), "{summary}");
    // Five coats, black to broad blaze, all
    // distinct.
    let mut colors: Vec<(u8, u8, u8)> = DevilCoat::ALL
        .iter()
        .map(|coat| coat.color())
        .collect();
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), 5);
    assert_eq!(
        DevilCoat::WhiteBlaze.name(),
        "devil with a broad white blaze"
    );
    assert!(
        DevilCoat::WhiteBlaze.bout_points()
            > DevilCoat::JetBlack.bout_points()
    );
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(DevilEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!DevilEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.devil.view;
    assert_eq!(game.toggle_devil_view(), !before);
    assert_eq!(game.toggle_devil_view(), before);
    for _ in 0..30 {
        game.update_devil();
    }
    assert!(game.devil.is_generated());
}
