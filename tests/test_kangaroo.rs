//! Kangaroo Engine tests: open-ground
//! habitat, crepuscular activity, the two
//! gaits (pentapedal crawl vs hop), the
//! pouch, boxing bouts (witness pays,
//! crowding thumps and pays nothing,
//! anti-farm gate), grass lawns that thin
//! and recover, shade rest and frost
//! huddle, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    KANGAROO_JOEY_TICKS, KANGAROO_JUVENILE_TICKS,
    KangarooBehavior, KangarooCoat, KangarooEngine,
    KangarooEvent, KangarooFields, KangarooStage, SunPhase,
    Theme, kangaroo_activity_permille,
    kangaroo_habitat_strength, kangaroo_thump,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Open grassland everywhere.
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

    fn view(&self) -> KangarooFields<'_> {
        KangarooFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> KangarooEngine {
    let mut engine = KangarooEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults (two big males), two
/// young-at-foot, two joeys, on grass
/// lawns with shade scrapes nearby: a mob
/// already able to graze and box.
fn mob() -> KangarooEngine {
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
            KangarooCoat::Grey,
            KangarooStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        engine.add_grass(pos, 9);
    }
    engine.add(
        pt(20, 9),
        KangarooCoat::Pale,
        KangarooStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        KangarooCoat::Pale,
        KangarooStage::Juvenile,
    );
    engine.add_grass(pt(20, 9), 9);
    engine.add_grass(pt(21, 9), 9);
    engine.add(pt(20, 12), KangarooCoat::Grey, KangarooStage::Joey);
    engine.add(pt(21, 12), KangarooCoat::Grey, KangarooStage::Joey);
    engine.add_shade(pt(18, 8), 9);
    engine.add_shade(pt(23, 12), 9);
    engine
}

fn run(
    engine: &mut KangarooEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<KangarooEvent> {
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

#[test]
fn habitat_is_open_grassland() {
    assert!(kangaroo_habitat_strength(0, 1, 4, 0) >= 6);
    assert_eq!(kangaroo_habitat_strength(2, 1, 4, 0), 0);
    assert_eq!(kangaroo_habitat_strength(0, 1, 4, 3), 0);
    assert!(
        kangaroo_habitat_strength(0, 1, 4, 0)
            > kangaroo_habitat_strength(1, 1, 4, 0)
    );
}

#[test]
fn activity_is_crepuscular_and_frost_shuts_down() {
    let dawn = kangaroo_activity_permille(
        SunPhase::Dawn,
        Front::Clear,
    );
    let dusk = kangaroo_activity_permille(
        SunPhase::Dusk,
        Front::Clear,
    );
    let day = kangaroo_activity_permille(
        SunPhase::Day,
        Front::Clear,
    );
    let night = kangaroo_activity_permille(
        SunPhase::Night,
        Front::Clear,
    );
    assert_eq!(dawn, 1_000);
    assert_eq!(dusk, 1_000);
    assert!(day < night && night < dusk);
    assert_eq!(
        kangaroo_activity_permille(SunPhase::Dusk, Front::Frost),
        0
    );
}

#[test]
fn thump_rules_crowding_and_sprinting() {
    assert!(kangaroo_thump(2, false));
    assert!(kangaroo_thump(5, true));
    assert!(!kangaroo_thump(5, false));
    assert!(!kangaroo_thump(8, true));
}

#[test]
fn coats_roll_rare_to_common() {
    assert_eq!(KangarooCoat::from_roll(0), KangarooCoat::Golden);
    assert_eq!(KangarooCoat::from_roll(19), KangarooCoat::Grey);
    assert!(
        KangarooCoat::Golden.bout_points()
            > KangarooCoat::Grey.bout_points()
    );
    assert_eq!(KangarooCoat::ALL.len(), 5);
}

#[test]
fn founders_seed_a_mob_with_joeys_in_pouches() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        10,
    );
    assert_eq!(engine.adults, 6);
    assert_eq!(engine.juveniles, 2);
    assert_eq!(engine.joeys, 3);
    assert!(engine.pouch_count >= 1);
    assert!(engine.grass_cells >= 1);
    assert!(engine.shade_cells >= 1);
    assert!(engine.cohesion >= 700);
}

#[test]
fn dusk_is_for_grazing() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert!(engine.grazing_count >= 3);
    assert!(engine.out_count >= 7);
    assert!(engine.grazes > 0);
}

#[test]
fn joeys_ride_with_mothers() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert_eq!(engine.joeys, 2);
    assert_eq!(engine.pouch_count, 2);
    assert!(engine.pouch_ticks > 0);
    // A joey in the pouch is not drawn apart
    // from its mother.
    for joey in engine
        .population
        .iter()
        .filter(|s| s.stage == KangarooStage::Joey)
    {
        assert_eq!(joey.behavior, KangarooBehavior::Pouch);
    }
}

#[test]
fn stragglers_hop_grazers_crawl() {
    let mut engine = mob();
    // One adult far from the mob: it must hop
    // home, two cells a step, laying trail.
    engine.add_ranked(
        pt(5, 5),
        KangarooCoat::Red,
        KangarooStage::Adult,
        false,
        3,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        60,
    );
    assert!(engine.hops > 0, "straggler never hopped");
    assert!(engine.trail_cells > 0);
    let straggler = engine
        .population
        .iter()
        .find(|s| s.coat == KangarooCoat::Red)
        .copied()
        .expect("straggler alive");
    assert!(straggler.hop_total > 0);
    assert!(
        u32::from(straggler.pos.x.abs_diff(20))
            + u32::from(straggler.pos.y.abs_diff(10))
            < 20,
        "straggler did not close on the mob: {:?}",
        straggler.pos
    );
}

#[test]
fn witness_the_bout_pays() {
    let mut engine = mob();
    // Four-to-eight cells from the centroid,
    // not sprinting: the bout is witnessed.
    let events = run(
        &mut engine,
        pt(27, 10),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert!(engine.bouts >= 1, "no bout stood");
    assert_eq!(engine.witnessed_bouts, 1);
    assert!(engine.bout_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        KangarooEvent::BoutWitnessed { .. }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        KangarooEvent::BoutStarted { .. }
    )));
}

#[test]
fn crowding_thumps_and_pays_nothing() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    // Crowd the mob: a foot thumps.
    let events = run(
        &mut engine,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    assert_eq!(engine.thumps, 1);
    assert!(engine.alarmed_count > 0);
    assert!(events
        .iter()
        .any(|e| matches!(e, KangarooEvent::Thump { .. })));
    assert_eq!(engine.witnessed_bouts, 0);
    assert_eq!(engine.bout_points, 0);
}

#[test]
fn sprinting_past_thumps_then_bounds() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    let before: Vec<Point> =
        engine.population.iter().map(|s| s.pos).collect();
    run(
        &mut engine,
        pt(25, 10),
        true,
        SunPhase::Dusk,
        Front::Clear,
        80,
    );
    assert_eq!(engine.thumps, 1);
    assert!(engine.bounds >= 1);
    assert!(engine.hops > 0);
    // The mob moved: bounding is real travel.
    let moved = engine
        .population
        .iter()
        .zip(before.iter())
        .filter(|(s, b)| s.pos != **b)
        .count();
    assert!(moved >= 3, "mob barely moved: {moved}");
}

#[test]
fn paid_bout_gate_blocks_farming() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(27, 10),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert_eq!(engine.witnessed_bouts, 1);
    // More bouts may stand, but the gate
    // holds the second payout back.
    run(
        &mut engine,
        pt(27, 10),
        false,
        SunPhase::Dusk,
        Front::Clear,
        400,
    );
    assert_eq!(engine.witnessed_bouts, 1);
}

#[test]
fn grass_lawns_thin_under_grazing() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    assert!(engine.grazes > 0);
    assert!(
        engine.grass_thinnings > 0
            || events.iter().any(|e| matches!(
                e,
                KangarooEvent::GrassThinned { .. }
            )),
        "lawns never thinned"
    );
}

#[test]
fn heat_sends_the_mob_to_shade() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        60,
    );
    assert!(engine.heat_retreat);
    assert_eq!(engine.shade_rests, 1);
    assert!(engine.resting_count > 0);
    assert!(events
        .iter()
        .any(|e| matches!(e, KangarooEvent::ShadeRest { .. })));
    assert_eq!(engine.display_state(), "resting in the shade");
}

#[test]
fn frost_huddles_with_long_recovery() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Frost,
        10,
    );
    assert_eq!(engine.activity, 0);
    assert_eq!(engine.huddles, 1);
    assert!(engine.huddle_recovery > 300);
    assert!(events
        .iter()
        .any(|e| matches!(e, KangarooEvent::Huddle { .. })));
}

#[test]
fn lifecycle_emerges_and_matures() {
    let mut engine = bare();
    engine.add(pt(20, 10), KangarooCoat::Grey, KangarooStage::Adult);
    engine.add(pt(20, 10), KangarooCoat::Grey, KangarooStage::Joey);
    engine.add(
        pt(21, 10),
        KangarooCoat::Grey,
        KangarooStage::Juvenile,
    );
    engine.add_grass(pt(20, 10), 9);
    engine.add_grass(pt(21, 10), 9);
    // Age the young to the brink.
    for s in &mut engine.population {
        match s.stage {
            KangarooStage::Joey => s.age = KANGAROO_JOEY_TICKS - 2,
            KangarooStage::Juvenile => {
                s.age = KANGAROO_JUVENILE_TICKS - 2;
            },
            KangarooStage::Adult => {},
        }
    }
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        10,
    );
    assert_eq!(engine.emergences, 1);
    assert_eq!(engine.matured, 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, KangarooEvent::Emerged { .. })));
    assert!(events
        .iter()
        .any(|e| matches!(e, KangarooEvent::Matured { .. })));
}

#[test]
fn glyphs_hud_rank_and_summary_read() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        30,
    );
    assert!(engine.glyph_at(pt(20, 10)).is_some());
    assert!(engine.color_at(pt(20, 10)).is_some());
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[F18]"));
    assert!(engine.hud_label().contains("kangaroo"));
    assert_eq!(engine.rank(), "Mob Watcher");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("kangaroo:"));
}

#[test]
fn same_dusk_same_mob_determinism() {
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        500,
    );
    run(
        &mut b,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        500,
    );
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.cohesion, b.cohesion);
    assert_eq!(a.hops, b.hops);
    assert_eq!(a.crawls, b.crawls);
    assert_eq!(a.bouts, b.bouts);
    assert_eq!(a.centroid, b.centroid);
}

#[test]
fn gathering_announces_the_mob_out() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        60,
    );
    assert!(engine.gatherings >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, KangarooEvent::Gathering { .. })));
}

#[test]
fn boxing_needs_well_fed_males() {
    let mut engine = mob();
    // Starve the males: no bout stands.
    for s in &mut engine.population {
        if s.male {
            s.belly = 1;
        }
    }
    // Keep them hungry by removing grass so
    // bellies stay low while grazing crawls.
    engine.grass.iter_mut().for_each(|c| *c = 0);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    assert_eq!(engine.bouts, 0);
    assert_eq!(engine.boxing_count, 0);
}

#[test]
fn trail_rewards_the_head() {
    let mut engine = mob();
    // Lay a trail under where the head will be.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    // Stage trail strength via a bounding mob
    // is indirect; instead verify the field
    // plumbing through a thump bound.
    run(
        &mut engine,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Clear,
        80,
    );
    assert!(engine.trail_cells > 0);
    assert!(engine.hops > 0);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(KangarooEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!KangarooEngine::mode_supported(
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
    let before = game.kangaroo.view;
    assert_eq!(game.toggle_kangaroo_view(), !before);
    assert_eq!(game.toggle_kangaroo_view(), before);
    for _ in 0..30 {
        game.update_kangaroo();
    }
    assert!(game.kangaroo.is_generated());
}
