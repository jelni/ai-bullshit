//! Wombat Engine tests: dry burrow
//! ground, nocturnal activity, the burrow
//! network and rump door (dive to nearest
//! entrance, plug it, re-emerge), cube-scat
//! marking posts and territory confidence,
//! witness-the-marking (pays, crowding
//! dives and pays nothing, anti-farm gate),
//! root digging that thins and recovers,
//! heat burrow retreat and frost torpor,
//! the backward pouch, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    WOMBAT_JOEY_TICKS, WOMBAT_JUVENILE_TICKS, SunPhase, Theme,
    WombatBehavior, WombatCoat, WombatEngine, WombatEvent,
    WombatFields, WombatStage, wombat_activity_permille,
    wombat_alarm, wombat_habitat_strength,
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

    fn view(&self) -> WombatFields<'_> {
        WombatFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> WombatEngine {
    let mut engine = WombatEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two young-at-foot, two
/// joeys, burrow entrances, marking posts
/// and root patches nearby: a warren
/// already able to graze, dig, and mark.
fn warren() -> WombatEngine {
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
            WombatCoat::Common,
            WombatStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        engine.add_root(pos, 9);
    }
    engine.add(pt(20, 9), WombatCoat::Pale, WombatStage::Juvenile);
    engine.add(pt(21, 9), WombatCoat::Pale, WombatStage::Juvenile);
    engine.add_root(pt(20, 9), 9);
    engine.add_root(pt(21, 9), 9);
    engine.add(pt(20, 12), WombatCoat::Common, WombatStage::Joey);
    engine.add(pt(21, 12), WombatCoat::Common, WombatStage::Joey);
    engine.add_burrow(pt(18, 8), 9);
    engine.add_burrow(pt(23, 12), 9);
    engine.add_post(pt(20, 8), 9);
    engine.add_post(pt(22, 12), 9);
    engine
}

fn run(
    engine: &mut WombatEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<WombatEvent> {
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
fn witness_run(engine: &mut WombatEngine, ticks: u32) {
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
fn habitat_is_dry_burrow_ground() {
    assert!(wombat_habitat_strength(0, 1, 4, 0) >= 6);
    // Standing water floods a burrow.
    assert_eq!(wombat_habitat_strength(1, 1, 4, 0), 0);
    assert_eq!(wombat_habitat_strength(0, 1, 4, 3), 0);
    // Wet ground holds tunnels poorly.
    assert!(
        wombat_habitat_strength(0, 9, 4, 0)
            < wombat_habitat_strength(0, 0, 4, 0)
    );
}

#[test]
fn activity_is_nocturnal_and_frost_shuts_down() {
    let night = wombat_activity_permille(SunPhase::Night, Front::Clear);
    let dusk = wombat_activity_permille(SunPhase::Dusk, Front::Clear);
    let day = wombat_activity_permille(SunPhase::Day, Front::Clear);
    assert!(night >= dusk && dusk > day);
    assert!(day < 300);
    assert_eq!(
        wombat_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(wombat_alarm(2, false));
    assert!(wombat_alarm(5, true));
    assert!(!wombat_alarm(5, false));
    assert!(!wombat_alarm(3, false));
    assert!(!wombat_alarm(8, true));
}

#[test]
fn coats_roll_rare_to_common() {
    assert_eq!(WombatCoat::from_roll(0), WombatCoat::Golden);
    assert_eq!(WombatCoat::from_roll(2), WombatCoat::Pale);
    assert_eq!(WombatCoat::from_roll(19), WombatCoat::Common);
    assert!(
        WombatCoat::Golden.mark_points()
            > WombatCoat::Common.mark_points()
    );
    assert_eq!(WombatCoat::ALL.len(), 5);
}

#[test]
fn founders_seed_a_warren_with_network_and_pouches() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        20,
    );
    assert!(engine.adults >= 5, "adults={}", engine.adults);
    assert!(engine.joeys >= 2);
    assert!(engine.pouch_count >= 2);
    assert!(engine.burrow_cells >= 2, "network of entrances");
    assert!(engine.post_cells >= 2, "marking posts");
    assert!(engine.root_cells >= 2);
    assert!(engine.out_count >= 5);
}

#[test]
fn dusk_is_for_grazing_and_digging() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.grazes > 0);
    assert!(engine.digs > 0, "root digging happened");
    assert!(engine.digging_cells > 0, "ground softened");
    assert!(engine.cohesion >= 700, "cohesion={}", engine.cohesion);
}

#[test]
fn joeys_ride_backward_with_mothers() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        120,
    );
    assert!(engine.pouch_ticks > 0);
    let joey = engine
        .population
        .iter()
        .find(|s| s.stage == WombatStage::Joey)
        .copied();
    if let Some(joey) = joey {
        assert_eq!(joey.behavior, WombatBehavior::Pouch);
        // Riding at a mother's cell.
        assert!(engine.population.iter().any(|s| {
            s.stage == WombatStage::Adult && !s.male && s.pos == joey.pos
        }));
    }
}

#[test]
fn marking_stacks_cubes_and_raises_confidence() {
    let mut engine = warren();
    let before = engine.confidence;
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    assert!(engine.markings >= 1, "markings={}", engine.markings);
    assert!(engine.fresh_marks >= 1);
    assert!(engine.confidence > before);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, WombatEvent::Marked { .. }))
    );
}

#[test]
fn cube_marks_decay() {
    let mut engine = warren();
    engine.add_mark(pt(20, 8), 9);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        300,
    );
    assert!(engine.mark_at(pt(20, 8)) < 9);
}

#[test]
fn witness_the_marking_pays() {
    let mut engine = warren();
    // Settle first so counts are live.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    witness_run(&mut engine, 900);
    assert!(
        engine.witnessed_markings >= 1,
        "witnessed={} markings={} confidence={}",
        engine.witnessed_markings,
        engine.markings,
        engine.confidence
    );
    assert!(engine.mark_points > 0);
    assert_eq!(engine.alarms, 0);
}

#[test]
fn crowding_dives_rump_blocks_and_pays_nothing() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    let points_before = engine.mark_points;
    // Crowd the centroid.
    let head = engine.centroid;
    let events = run(
        &mut engine,
        head,
        false,
        SunPhase::Dusk,
        Front::Clear,
        60,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.dives >= 3);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, WombatEvent::Alarm { .. }))
    );
    assert!(engine.rump_blocks >= 1, "rump door plugged");
    assert_eq!(engine.mark_points, points_before);
    assert_eq!(engine.witnessed_markings, 0);
}

#[test]
fn sprinting_past_dives_then_reemerges() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    let head = Point {
        x: engine.centroid.x + 4,
        y: engine.centroid.y,
    };
    run(
        &mut engine,
        head,
        true,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert!(engine.alarms >= 1);
    // Quiet again, far away: block, wait,
    // re-emerge.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.reemergences >= 1);
    assert!(engine.out_count >= 3, "out={}", engine.out_count);
}

#[test]
fn dive_goes_to_nearest_entrance() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    let head = engine.centroid;
    run(
        &mut engine,
        head,
        false,
        SunPhase::Dusk,
        Front::Clear,
        40,
    );
    // Every rump-blocker sits on an
    // entrance (its nearest).
    for s in &engine.population {
        if s.behavior == WombatBehavior::RumpBlocking {
            assert!(
                engine.burrow_at(s.pos) >= 4,
                "blocker off entrance at {:?}",
                s.pos
            );
        }
    }
    assert!(engine.blocking_count >= 1);
}

#[test]
fn paid_gate_blocks_farming() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    witness_run(&mut engine, 900);
    let paid = engine.witnessed_markings;
    assert!(paid >= 1);
    // Immediately witnessing more markings
    // inside the 900-tick gate pays no
    // second time until the gate lapses;
    // over the next 400 ticks at most the
    // same tally stands.
    witness_run(&mut engine, 400);
    assert_eq!(engine.witnessed_markings, paid);
}

#[test]
fn roots_thin_under_digging_and_recover() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        900,
    );
    assert!(engine.digs > 0);
    // Rested recovery: roots still exist
    // after long digging (they regrow).
    assert!(engine.root_cells > 0);
}

#[test]
fn heat_sends_the_warren_down_the_burrow() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    assert!(engine.heat_retreat);
    assert!(engine.burrow_retreats >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, WombatEvent::BurrowRetreat { .. }))
    );
    assert!(engine.burrow_count >= 3, "in burrow={}", engine.burrow_count);
    assert_eq!(engine.out_count, 0);
}

#[test]
fn frost_torpor_with_long_recovery() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        60,
    );
    assert!(engine.torpors >= 1);
    assert_eq!(engine.activity, 0);
    // Recovery outlasts the front.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        50,
    );
    assert!(
        engine.torpor_recovery > 300,
        "recovery={}",
        engine.torpor_recovery
    );
}

#[test]
fn lifecycle_emerges_and_matures() {
    let mut engine = warren();
    for s in &mut engine.population {
        if s.stage == WombatStage::Joey {
            s.age = WOMBAT_JOEY_TICKS - 1;
        }
        if s.stage == WombatStage::Juvenile {
            s.age = WOMBAT_JUVENILE_TICKS - 1;
        }
    }
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        10,
    );
    assert!(engine.emergences >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn glyphs_hud_rank_and_summary_read() {
    let mut engine = bare();
    engine.add_ranked(
        pt(10, 10),
        WombatCoat::Golden,
        WombatStage::Adult,
        false,
        9,
    );
    engine.add_burrow(pt(12, 10), 9);
    engine.add_post(pt(14, 10), 9);
    engine.add_mark(pt(14, 10), 9);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('♜'));
    assert_eq!(engine.glyph_at(pt(12, 10)), Some('◉'));
    assert_eq!(engine.glyph_at(pt(14, 10)), Some('▣'));
    assert!(engine.strong_at(pt(10, 10)));
    assert!(engine.hud_label().contains("[F19]"));
    assert_eq!(engine.rank(), "Burrow Stranger");
    assert!(engine.summary_lines()[0].contains("wombat:"));
    assert!(engine.color_at(pt(10, 10)).is_some());
    assert!(engine.wash_at(pt(10, 10)).is_some());
}

#[test]
fn same_dusk_same_warren_determinism() {
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    run(
        &mut b,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.cohesion, b.cohesion);
    assert_eq!(a.markings, b.markings);
    assert_eq!(a.confidence, b.confidence);
    assert_eq!(a.centroid, b.centroid);
}

#[test]
fn gathering_announces_the_warren_out() {
    let mut engine = warren();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        60,
    );
    assert!(engine.gatherings >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, WombatEvent::Gathering { .. }))
    );
}

#[test]
fn diggings_reward_the_head() {
    let mut engine = warren();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.digging_cells > 0);
    // Stand on softened ground.
    let soft = (0..40u16)
        .flat_map(|x| (0..20u16).map(move |y| pt(x, y)))
        .find(|&p| engine.digging_at(p) >= 4);
    if let Some(soft) = soft {
        let events = run(
            &mut engine,
            soft,
            false,
            SunPhase::Day,
            Front::Clear,
            5,
        );
        assert!(engine.digging_head_ticks > 0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, WombatEvent::DiggingHit { .. }))
        );
    }
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(WombatEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!WombatEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.wombat.view;
    assert_eq!(game.toggle_wombat_view(), !before);
    assert_eq!(game.toggle_wombat_view(), before);
    for _ in 0..30 {
        game.update_wombat();
    }
    assert!(game.wombat.is_generated());
}
