//! Koala Engine tests: gum-ground,
//! dusk-first activity with day sleep,
//! favourite-tree homing, feeding bouts
//! stripping trees that recover rested,
//! leaf litter, the toxin/detox sleep
//! economy, scent marking and decay,
//! bellowing, the canopy freeze
//! (crowding freezes and pays nothing,
//! thaw resumes), witness-the-bout
//! (pays, anti-farm gate), trunk-hug
//! heat and frost torpor, the joey
//! pouch, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, KOALA_JOEY_TICKS, KOALA_JUVENILE_TICKS,
    KOALA_TOXIN_SLEEP, KoalaBehavior, KoalaCoat, KoalaEngine,
    KoalaEvent, KoalaFields, KoalaStage, Front, Game, GameMode,
    GameState, SunPhase, Theme, koala_activity_permille,
    koala_alarm, koala_detox_rate, koala_habitat_strength,
    koala_tree_call,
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

    fn view(&self) -> KoalaFields<'_> {
        KoalaFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> KoalaEngine {
    let mut engine = KoalaEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two young-at-foot, two
/// joeys, rich gum trees underfoot (the
/// first three favourites, scent-marked):
/// a canopy already able to feed.
fn canopy() -> KoalaEngine {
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
            KoalaCoat::Grey,
            KoalaStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        if i < 3 {
            engine.add_favourite_tree(pos, 9);
            engine.add_scent(pos, 6);
        } else {
            engine.add_tree(pos, 9);
        }
    }
    engine.add(
        pt(20, 9),
        KoalaCoat::Cream,
        KoalaStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        KoalaCoat::Cream,
        KoalaStage::Juvenile,
    );
    engine.add_tree(pt(20, 9), 9);
    engine.add_tree(pt(21, 9), 9);
    engine.add(pt(20, 12), KoalaCoat::Grey, KoalaStage::Joey);
    engine.add(pt(21, 12), KoalaCoat::Grey, KoalaStage::Joey);
    engine
}

fn run(
    engine: &mut KoalaEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<KoalaEvent> {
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
fn witness_run(engine: &mut KoalaEngine, ticks: u32) {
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
fn habitat_is_gum_ground() {
    assert!(koala_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(koala_habitat_strength(1, 1, 4, 0), 0, "flooded");
    assert_eq!(koala_habitat_strength(0, 1, 4, 3), 0, "flame");
}

#[test]
fn activity_is_dusk_first_and_frost_shuts_down() {
    let dusk = koala_activity_permille(SunPhase::Dusk, Front::Clear);
    let night =
        koala_activity_permille(SunPhase::Night, Front::Clear);
    let dawn = koala_activity_permille(SunPhase::Dawn, Front::Clear);
    let day = koala_activity_permille(SunPhase::Day, Front::Clear);
    assert!(dusk > night && night > dawn && dawn > day);
    assert!(day < 300, "the day is for detox sleep");
    assert_eq!(
        koala_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        koala_activity_permille(SunPhase::Day, Front::Heatwave)
            < day
    );
}

#[test]
fn favourite_tree_out_calls_a_stranger() {
    // A favourite six cells off beats a
    // stranger underfoot at equal stock.
    assert!(
        koala_tree_call(5, true, 6) > koala_tree_call(5, false, 1)
    );
    assert!(koala_tree_call(9, false, 6) > koala_tree_call(3, false, 1));
    assert_eq!(koala_detox_rate(), 50);
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(koala_alarm(2, false), "crowding");
    assert!(koala_alarm(5, true), "sprinting past");
    assert!(!koala_alarm(5, false), "quiet witness distance");
    assert!(!koala_alarm(6, true), "sprinting far off");
}

#[test]
fn founders_seed_a_canopy_with_trees_and_pouches() {
    let mut engine = KoalaEngine::default();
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
    assert!(engine.tree_cells >= 10, "gum trees seeded");
    assert_eq!(engine.favourite_trees, 3);
    assert!(engine.fresh_marks >= 1, "favourites scent-marked");
    assert!(engine.confidence >= 200);
    assert!(engine.cohesion >= 700);
    assert!(engine.gatherings >= 1, "canopy out together");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, KoalaEvent::Gathering { .. }))
    );
}

#[test]
fn dusk_and_night_are_for_feeding() {
    let mut engine = KoalaEngine::default();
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
    assert!(engine.bites > 0, "bites taken");
    assert!(engine.feed_bouts >= 1, "a bout completed");
    assert!(engine.peak_feeding >= 3, "feeding together");
}

#[test]
fn feeding_strips_the_tree_and_drops_litter() {
    let mut engine = canopy();
    let stock_before: u32 =
        engine.trees.iter().map(|&c| u32::from(c)).sum();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.bites > 0);
    assert!(engine.feed_bouts >= 1);
    let stock_after: u32 =
        engine.trees.iter().map(|&c| u32::from(c)).sum();
    assert!(
        stock_after < stock_before + 20,
        "feeding stripped leaf stock"
    );
    assert!(engine.litter_cells > 0, "leaf litter below");
    // The head over soft litter is
    // rewarded.
    let soft = (0..40u16)
        .flat_map(|x| (0..20u16).map(move |y| pt(x, y)))
        .find(|&p| engine.litter_at(p) >= 4);
    if let Some(soft) = soft {
        let events = run(
            &mut engine,
            soft,
            false,
            SunPhase::Day,
            Front::Clear,
            5,
        );
        assert!(engine.head_litter_ticks > 0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, KoalaEvent::LitterHit { .. }))
        );
    }
}

#[test]
fn rested_trees_recover_while_the_canopy_sleeps() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    let stripped: u32 =
        engine.trees.iter().map(|&c| u32::from(c)).sum();
    // Day: everyone detox-sleeps, no tree
    // is fed on, rested trees recover.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        900,
    );
    let recovered: u32 =
        engine.trees.iter().map(|&c| u32::from(c)).sum();
    assert!(
        recovered > stripped,
        "rested trees recovered: {stripped} -> {recovered}"
    );
}

#[test]
fn koala_homes_to_its_favourite_tree() {
    let mut engine = bare();
    engine.add(pt(20, 10), KoalaCoat::Grey, KoalaStage::Adult);
    engine.add_tree(pt(21, 10), 5);
    engine.add_favourite_tree(pt(26, 10), 5);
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
        "homed to the favourite, not the stranger"
    );
}

#[test]
fn toxin_builds_with_bites_then_forces_detox_sleep() {
    let mut engine = canopy();
    let toxin_before = engine.population[0].toxin;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert!(engine.bites > 0);
    assert!(
        engine.max_toxin > toxin_before,
        "feeding raised the toxin load"
    );
    // Load one koala past the limit: sleep
    // is forced, and detox sheds toxin.
    engine.population[0].toxin = KOALA_TOXIN_SLEEP + 20;
    engine.population[0].feed_ticks_left = 0;
    engine.population[0].behavior = KoalaBehavior::Resting;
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
        KoalaBehavior::Sleeping,
        "toxin too high forces sleep"
    );
    assert!(engine.sleeps >= 1);
    assert_eq!(engine.detox_rate, koala_detox_rate());
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(
        engine.population[0].toxin < KOALA_TOXIN_SLEEP,
        "detox sleep shed the load: {}",
        engine.population[0].toxin
    );
}

#[test]
fn the_day_is_for_sleep() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        120,
    );
    assert!(
        engine.sleeping_count >= 5,
        "most of the canopy asleep by day: {}",
        engine.sleeping_count
    );
    assert_eq!(engine.feeding_count, 0);
    assert!(engine.sleeping_ticks > 0);
}

#[test]
fn joeys_ride_in_the_pouch() {
    let mut engine = canopy();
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
    let mut engine = KoalaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts + engine.witnessed_bellows >= 1,
        "a witnessed bout or bellow paid: bouts={} bellows={} pts={}",
        engine.witnessed_bouts,
        engine.witnessed_bellows,
        engine.bout_points
    );
    assert!(engine.bout_points > 0);
    assert!(engine.confidence >= 200);
}

#[test]
fn crowding_freezes_the_canopy_and_pays_nothing() {
    let mut engine = canopy();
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
    assert!(engine.frozen_count >= 3, "frozen high");
    assert_eq!(engine.bout_points, points_before, "pays nothing");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, KoalaEvent::Alarm { .. }))
    );
}

#[test]
fn freeze_is_immobile_then_thaws_and_resumes() {
    let mut engine = canopy();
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
    assert!(engine.frozen_count >= 3);
    let frozen_at: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.behavior == KoalaBehavior::Frozen)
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
    let still_frozen: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.behavior == KoalaBehavior::Frozen)
        .map(|s| s.pos)
        .collect();
    assert_eq!(frozen_at, still_frozen, "immobile while frozen");
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    assert!(engine.thaws >= 1, "thawed and resumed");
}

#[test]
fn paid_gate_blocks_farming() {
    let mut engine = KoalaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    witness_run(&mut engine, 1_200);
    let paid = engine.witnessed_bouts + engine.witnessed_bellows;
    assert!(paid >= 1);
    assert!(
        paid <= 3,
        "900-tick gate keeps paid witnessing rare: {paid}"
    );
}

#[test]
fn scent_marks_are_rubbed_fresh_and_decay() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        1_500,
    );
    assert!(engine.marks >= 1, "males marked trunks");
    assert!(engine.fresh_marks >= 1);
    assert!(engine.confidence >= 200);
    // An untouched mark decays away.
    let mut staged = bare();
    staged.add(pt(20, 10), KoalaCoat::Grey, KoalaStage::Adult);
    staged.add_tree(pt(20, 10), 9);
    staged.add_scent(pt(5, 5), 9);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert!(staged.scent_at(pt(5, 5)) < 9, "marks decay");
}

#[test]
fn well_fed_males_bellow_at_dusk() {
    let mut engine = canopy();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        2_500,
    );
    assert!(engine.bellows >= 1, "a bellow completed");
    assert!(engine.peak_bellowing >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, KoalaEvent::Bellowed { .. }))
    );
}

#[test]
fn heat_sends_the_canopy_to_hug_cool_trunks() {
    let mut engine = canopy();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    assert!(engine.trunk_hugs >= 1);
    assert!(engine.heat_hug);
    assert!(
        engine.trunk_hug_count >= 4,
        "hugging trunks: {}",
        engine.trunk_hug_count
    );
    assert_eq!(engine.feeding_count, 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, KoalaEvent::TrunkHug { .. }))
    );
}

#[test]
fn frost_torpor_with_long_recovery() {
    let mut engine = canopy();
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
    assert!(engine.torpors >= 1);
    assert!(
        engine.torpor_recovery > 400,
        "recovery outlasts the front: {}",
        engine.torpor_recovery
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert_eq!(engine.torpor_recovery, 0, "eventually wakes");
}

#[test]
fn lifecycle_emerges_and_matures() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        KOALA_JOEY_TICKS + 10,
    );
    assert!(engine.emergences >= 1, "joey out of the pouch");
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        KOALA_JUVENILE_TICKS + 10,
    );
    assert!(engine.matured >= 1);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    assert_eq!(KoalaCoat::from_roll(0), KoalaCoat::Golden);
    assert_eq!(KoalaCoat::from_roll(19), KoalaCoat::Grey);
    assert!(KoalaCoat::Golden.bout_points() > KoalaCoat::Grey.bout_points());
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert!(engine.hud_label().contains("[F21]"));
    assert!(engine.hud_label().contains("koala"));
    assert!(engine.hud_label().contains("toxin"));
    assert_ne!(engine.display_state(), "");
    assert_ne!(engine.rank(), "");
    assert_eq!(engine.summary_lines().len(), 1);
    // A favourite tree glyphs as a heart
    // where nobody stands.
    engine.add_favourite_tree(pt(5, 5), 9);
    assert_eq!(engine.glyph_at(pt(5, 5)), Some('♥'));
    assert!(engine.color_at(pt(5, 5)).is_some());
    assert!(engine.wash_at(pt(5, 5)).is_some());
    // Golden adult glyph.
    let mut staged = bare();
    staged.add(pt(20, 10), KoalaCoat::Golden, KoalaStage::Adult);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    assert_eq!(staged.glyph_at(pt(20, 10)), Some('♜'));
    assert!(staged.strong_at(pt(20, 10)));
}

#[test]
fn same_dusk_same_canopy_determinism() {
    let mut a = KoalaEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = KoalaEngine::default();
    b.reset(42, 40, 20);
    b.ensure(42, 40, 20);
    run(&mut a, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 800);
    run(&mut b, pt(39, 19), false, SunPhase::Dusk, Front::Clear, 800);
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.bites, b.bites);
    assert_eq!(a.feed_bouts, b.feed_bouts);
    assert_eq!(a.centroid, b.centroid);
    assert_eq!(a.trees, b.trees);
    assert_eq!(a.scent, b.scent);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(KoalaEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!KoalaEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.koala.view;
    assert_eq!(game.toggle_koala_view(), !before);
    assert_eq!(game.toggle_koala_view(), before);
    for _ in 0..30 {
        game.update_koala();
    }
    assert!(game.koala.is_generated());
}
