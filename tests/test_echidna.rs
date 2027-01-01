//! Echidna Engine tests: dry mound
//! ground, night-first activity,
//! electroreception (richest mound in
//! sense range, further at night),
//! tongue-flick bouts draining mounds
//! that rebuild rested, dig pits, the
//! spine-ball curl state machine
//! (crowding curls and pays nothing,
//! uncurl resumes), witness-the-bout
//! (pays, anti-farm gate), shade rest
//! and hibernation torpor, the puggle
//! pouch, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, ECHIDNA_PUGGLE_TICKS, ECHIDNA_JUVENILE_TICKS,
    EchidnaBehavior, EchidnaCoat, EchidnaEngine, EchidnaEvent,
    EchidnaFields, EchidnaStage, Front, Game, GameMode, GameState,
    SunPhase, Theme, echidna_activity_permille, echidna_alarm,
    echidna_habitat_strength, echidna_mound_call,
    echidna_sense_range,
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

    fn view(&self) -> EchidnaFields<'_> {
        EchidnaFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> EchidnaEngine {
    let mut engine = EchidnaEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two young-at-foot, two
/// puggles, rich mounds underfoot and
/// shade cover nearby: a shuffle already
/// able to tear and tongue-flick.
fn shuffle() -> EchidnaEngine {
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
            EchidnaCoat::ShortBeaked,
            EchidnaStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        engine.add_mound(pos, 9);
    }
    engine.add(
        pt(20, 9),
        EchidnaCoat::PaleSpined,
        EchidnaStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        EchidnaCoat::PaleSpined,
        EchidnaStage::Juvenile,
    );
    engine.add_mound(pt(20, 9), 9);
    engine.add_mound(pt(21, 9), 9);
    engine.add(
        pt(20, 12),
        EchidnaCoat::ShortBeaked,
        EchidnaStage::Puggle,
    );
    engine.add(
        pt(21, 12),
        EchidnaCoat::ShortBeaked,
        EchidnaStage::Puggle,
    );
    engine.add_cover(pt(18, 8), 9);
    engine.add_cover(pt(23, 12), 9);
    engine
}

fn run(
    engine: &mut EchidnaEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<EchidnaEvent> {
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
fn witness_run(engine: &mut EchidnaEngine, ticks: u32) {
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
fn habitat_is_dry_mound_ground() {
    assert!(echidna_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(echidna_habitat_strength(1, 1, 4, 0), 0, "flooded");
    assert_eq!(echidna_habitat_strength(0, 1, 4, 3), 0, "flame");
}

#[test]
fn activity_is_night_first_and_frost_shuts_down() {
    let night =
        echidna_activity_permille(SunPhase::Night, Front::Clear);
    let day =
        echidna_activity_permille(SunPhase::Day, Front::Clear);
    assert_eq!(night, 1_000);
    assert!(day >= 300 && day < night, "cool day still shuffles");
    assert_eq!(
        echidna_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        echidna_activity_permille(SunPhase::Day, Front::Heatwave)
            < day
    );
}

#[test]
fn electroreception_reaches_furthest_at_night() {
    assert!(
        echidna_sense_range(SunPhase::Night)
            > echidna_sense_range(SunPhase::Dusk)
    );
    assert!(
        echidna_sense_range(SunPhase::Dusk)
            > echidna_sense_range(SunPhase::Day)
    );
    // A rich mound further off out-calls a
    // poor one underfoot.
    assert!(echidna_mound_call(9, 6) > echidna_mound_call(3, 0));
    assert!(echidna_mound_call(5, 1) > echidna_mound_call(5, 4));
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(echidna_alarm(2, false));
    assert!(echidna_alarm(5, true));
    assert!(!echidna_alarm(3, false));
    assert!(!echidna_alarm(6, true));
}

#[test]
fn coats_roll_rare_to_common() {
    assert_eq!(EchidnaCoat::from_roll(0), EchidnaCoat::Golden);
    assert_eq!(EchidnaCoat::from_roll(1), EchidnaCoat::PaleSpined);
    assert_eq!(
        EchidnaCoat::from_roll(19),
        EchidnaCoat::ShortBeaked
    );
    assert!(
        EchidnaCoat::Golden.bout_points()
            > EchidnaCoat::ShortBeaked.bout_points()
    );
    assert_eq!(EchidnaCoat::ALL.len(), 5);
}

#[test]
fn founders_seed_a_shuffle_with_mounds_and_pouches() {
    let mut engine = EchidnaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        20,
    );
    assert!(engine.adults >= 5, "adults={}", engine.adults);
    assert!(engine.pouch_count >= 1);
    assert!(engine.mound_cells >= 3, "mounds={}", engine.mound_cells);
    assert!(engine.cover_cells >= 1);
    assert!(engine.out_count >= 3, "out={}", engine.out_count);
}

#[test]
fn night_is_for_tearing_and_tongue_flicking() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    assert!(engine.tears >= 1, "tears={}", engine.tears);
    assert!(engine.flicks >= 1, "flicks={}", engine.flicks);
    assert!(
        engine.tongue_bouts >= 1,
        "bouts={}",
        engine.tongue_bouts
    );
    assert!(engine.pit_cells >= 1, "dig pits left behind");
}

#[test]
fn tongue_flicking_drains_the_mound() {
    let mut engine = shuffle();
    let before: u32 = engine
        .mounds
        .iter()
        .map(|&c| u32::from(c))
        .sum();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    let after: u32 =
        engine.mounds.iter().map(|&c| u32::from(c)).sum();
    assert!(engine.flicks > 0);
    assert!(
        after < before,
        "stock drained: {before} -> {after}"
    );
}

#[test]
fn rested_mounds_rebuild() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 9);
    // Drain it by hand, then leave it
    // rested with nobody working it.
    let idx = 10 * 40 + 20;
    engine.mounds[idx] = 1;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(
        engine.mound_at(pt(20, 10)) > 1,
        "rebuilt to {}",
        engine.mound_at(pt(20, 10))
    );
}

#[test]
fn beak_homes_to_richest_mound_in_the_dark() {
    let mut engine = bare();
    engine.add_ranked(
        pt(20, 10),
        EchidnaCoat::ShortBeaked,
        EchidnaStage::Adult,
        false,
        9,
    );
    // Poor mound underfoot, rich mound six
    // cells east: at night the beak tastes
    // the rich one and shuffles to it.
    engine.add_mound(pt(20, 10), 3);
    engine.add_mound(pt(26, 10), 9);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        90,
    );
    let adult = engine
        .population
        .iter()
        .find(|s| s.stage == EchidnaStage::Adult)
        .copied()
        .expect("adult present");
    assert!(
        adult.pos.x >= 24,
        "homed east to rich mound, at {:?}",
        adult.pos
    );
}

#[test]
fn puggles_ride_in_the_pouch() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    assert!(engine.pouch_count >= 1);
    assert!(engine.pouch_ticks > 0);
    let mothers: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.stage == EchidnaStage::Adult && !s.male)
        .map(|s| s.pos)
        .collect();
    for puggle in engine
        .population
        .iter()
        .filter(|s| s.stage == EchidnaStage::Puggle)
    {
        assert_eq!(puggle.behavior, EchidnaBehavior::Pouch);
        assert!(mothers.contains(&puggle.pos));
    }
}

#[test]
fn witness_the_bout_pays() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    witness_run(&mut engine, 900);
    assert!(
        engine.witnessed_bouts >= 1,
        "witnessed={} bouts={} confidence={}",
        engine.witnessed_bouts,
        engine.tongue_bouts,
        engine.confidence
    );
    assert!(engine.bout_points > 0);
    assert_eq!(engine.alarms, 0);
}

#[test]
fn crowding_curls_into_spine_balls_and_pays_nothing() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    let points_before = engine.bout_points;
    let head = engine.centroid;
    let events = run(
        &mut engine,
        head,
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.curls >= 3);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EchidnaEvent::Alarm { .. }))
    );
    assert!(
        engine.curled_count >= 1,
        "spine balls formed: curled={}",
        engine.curled_count
    );
    assert_eq!(engine.bout_points, points_before);
    assert_eq!(engine.witnessed_bouts, 0);
}

#[test]
fn spine_ball_is_immobile_then_uncurls_and_resumes() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    let head = engine.centroid;
    run(
        &mut engine,
        head,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    assert!(engine.curled_count >= 3);
    let curled_pos: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.behavior == EchidnaBehavior::Curled)
        .map(|s| s.pos)
        .collect();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    // Still curled, still exactly where
    // they curled: the ball does not move.
    for pos in &curled_pos {
        assert!(
            engine
                .population
                .iter()
                .any(|s| s.pos == *pos
                    && s.behavior == EchidnaBehavior::Curled),
            "spine ball moved from {pos:?}"
        );
    }
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(engine.uncurls >= 3, "uncurls={}", engine.uncurls);
    assert_eq!(engine.curled_count, 0);
    assert!(engine.out_count >= 3, "foraging resumed");
}

#[test]
fn sprinting_past_curls_then_uncurls() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    let near = Point {
        x: engine.centroid.x + 4,
        y: engine.centroid.y,
    };
    run(
        &mut engine,
        near,
        true,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    assert!(engine.alarms >= 1, "sprint provoked the curl");
    assert!(engine.curled_count >= 1);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert!(engine.uncurls >= 1);
    assert_eq!(engine.curled_count, 0);
}

#[test]
fn paid_gate_blocks_farming() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    // One long witnessed stretch: bouts
    // complete repeatedly but the 900-tick
    // gate lets only a couple pay.
    witness_run(&mut engine, 1_800);
    assert!(engine.tongue_bouts >= 2);
    assert!(
        engine.witnessed_bouts <= 3,
        "gate held: witnessed={} bouts={}",
        engine.witnessed_bouts,
        engine.tongue_bouts
    );
}

#[test]
fn heat_sends_the_shuffle_to_shade() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        400,
    );
    assert!(engine.heat_shade);
    assert!(engine.shade_rests >= 1);
    assert!(
        engine.shade_count >= 1,
        "in shade: {}",
        engine.shade_count
    );
    assert_eq!(engine.flicking_count, 0);
}

#[test]
fn frost_hibernation_with_long_recovery() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        10,
    );
    assert!(engine.torpors >= 1);
    assert!(engine.torpor_recovery > 400);
    // The front passes; recovery outlasts it.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        100,
    );
    assert!(
        engine.torpor_recovery > 0,
        "still recovering after the front"
    );
    assert_eq!(engine.out_count, 0);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert_eq!(engine.torpor_recovery, 0);
    assert!(engine.out_count >= 1, "awake and shuffling");
}

#[test]
fn lifecycle_emerges_and_matures() {
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        EchidnaCoat::Golden,
        EchidnaStage::Puggle,
    );
    engine.add(
        pt(21, 10),
        EchidnaCoat::Golden,
        EchidnaStage::Adult,
    );
    engine.add_mound(pt(20, 10), 9);
    engine.add_mound(pt(21, 10), 9);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        ECHIDNA_PUGGLE_TICKS + 10,
    );
    assert!(engine.emergences >= 1);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        ECHIDNA_JUVENILE_TICKS + 10,
    );
    assert!(engine.matured >= 1);
}

#[test]
fn glyphs_hud_rank_and_summary_read() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert!(engine.hud_label().contains("[F20]"));
    assert!(engine.hud_label().contains("echidna"));
    assert_ne!(engine.display_state(), "");
    assert_ne!(engine.rank(), "");
    assert_eq!(engine.summary_lines().len(), 1);
    // A rich mound glyphs as a mound where
    // nobody stands.
    engine.add_mound(pt(5, 5), 9);
    assert_eq!(engine.glyph_at(pt(5, 5)), Some('▲'));
    assert!(engine.color_at(pt(5, 5)).is_some());
    assert!(engine.wash_at(pt(5, 5)).is_some());
    // Golden adult glyph.
    let mut staged = bare();
    staged.add(pt(20, 10), EchidnaCoat::Golden, EchidnaStage::Adult);
    run(
        &mut staged,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        5,
    );
    assert_eq!(staged.glyph_at(pt(20, 10)), Some('♞'));
    assert!(staged.strong_at(pt(20, 10)));
}

#[test]
fn same_night_same_shuffle_determinism() {
    let mut a = EchidnaEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = EchidnaEngine::default();
    b.reset(42, 40, 20);
    b.ensure(42, 40, 20);
    run(&mut a, pt(39, 19), false, SunPhase::Night, Front::Clear, 800);
    run(&mut b, pt(39, 19), false, SunPhase::Night, Front::Clear, 800);
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.flicks, b.flicks);
    assert_eq!(a.tongue_bouts, b.tongue_bouts);
    assert_eq!(a.centroid, b.centroid);
    assert_eq!(a.mounds, b.mounds);
}

#[test]
fn gathering_announces_the_shuffle_out() {
    let mut engine = shuffle();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    assert!(engine.gatherings >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, EchidnaEvent::Gathering { .. }))
    );
}

#[test]
fn dig_pits_reward_the_head() {
    let mut engine = shuffle();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(engine.pit_cells > 0);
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
                .any(|e| matches!(e, EchidnaEvent::PitHit { .. }))
        );
    }
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(EchidnaEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!EchidnaEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.echidna.view;
    assert_eq!(game.toggle_echidna_view(), !before);
    assert_eq!(game.toggle_echidna_view(), before);
    for _ in 0..30 {
        game.update_echidna();
    }
    assert!(game.echidna.is_generated());
}
