//! Chameleon Engine tests: canopy habitat,
//! diurnal activity, camouflage that builds
//! with stillness and breaks on a flush,
//! the aim and witnessed tongue strike
//! (witness pays, crowding pays nothing,
//! anti-farm gate), eggs buried and hatched,
//! swarms that thin and recover, cold torpor
//! with long recovery, determinism, and
//! game-layer integration.

use snake_game::game::{
    ChameleonEngine, ChameleonEvent, ChameleonFields,
    ChameleonSpecies, ChameleonStage, Difficulty, Front, Game,
    GameMode, GameState, SunPhase, Theme,
    chameleon_activity_permille, chameleon_flushes,
    chameleon_habitat_strength, CHAMELEON_GATHERING_MIN,
    CHAMELEON_SHED_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Dense canopy everywhere.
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

    fn view(&self) -> ChameleonFields<'_> {
        ChameleonFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> ChameleonEngine {
    let mut engine = ChameleonEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn lone_female() -> ChameleonEngine {
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        ChameleonSpecies::Veiled,
        ChameleonStage::Adult,
    );
    engine
}

fn run(
    engine: &mut ChameleonEngine,
    fields: &Fields,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<ChameleonEvent> {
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
fn habitat_rewards_dense_canopy_rejects_water_and_flame() {
    assert!(chameleon_habitat_strength(0, 6, 7, 0) >= 5);
    assert_eq!(chameleon_habitat_strength(2, 6, 7, 0), 0);
    assert_eq!(chameleon_habitat_strength(0, 6, 7, 3), 0);
    assert!(
        chameleon_habitat_strength(0, 6, 7, 0)
            > chameleon_habitat_strength(0, 0, 0, 0)
    );
}

#[test]
fn activity_is_diurnal_and_torpor_in_frost() {
    assert!(
        chameleon_activity_permille(SunPhase::Day, Front::Bloom)
            >= 900
    );
    assert!(
        chameleon_activity_permille(SunPhase::Night, Front::Bloom)
            < 100
    );
    assert_eq!(
        chameleon_activity_permille(SunPhase::Day, Front::Frost),
        0
    );
    assert!(
        chameleon_activity_permille(SunPhase::Dawn, Front::Clear)
            > chameleon_activity_permille(SunPhase::Dusk, Front::Clear)
    );
}

#[test]
fn species_are_five_with_rare_leaf_worth_most() {
    assert_eq!(ChameleonSpecies::ALL.len(), 5);
    let leaf = ChameleonSpecies::Leaf.strike_points();
    for species in ChameleonSpecies::ALL {
        assert!(leaf >= species.strike_points());
        assert!(!species.name().is_empty());
    }
    // The leaf is the rare roll.
    let leaves = (0..200)
        .filter(|&r| {
            ChameleonSpecies::from_roll(r)
                == ChameleonSpecies::Leaf
        })
        .count();
    assert!(leaves <= 15, "leaf too common: {leaves}");
}

#[test]
fn founders_seed_every_stage_perches_and_gathering() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        30,
    );
    assert!(engine.adults >= 3, "adults {}", engine.adults);
    assert!(engine.juveniles >= 1);
    assert!(engine.hatchlings >= 1);
    assert!(engine.eggs >= 1);
    assert!(engine.perch_cells >= 3);
    assert!(engine.swarm_cells >= 3);
    assert!(engine.perched >= CHAMELEON_GATHERING_MIN);
    assert!(engine.gatherings >= 1);
}

#[test]
fn camouflage_builds_with_stillness() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_perch(pt(20, 10), 9);
    let before = engine.at(pt(20, 10)).unwrap().camo;
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        200,
    );
    let after = engine
        .population
        .iter()
        .find(|s| s.stage == ChameleonStage::Adult)
        .unwrap()
        .camo;
    assert!(after > before, "camo {before} -> {after}");
    assert!(engine.mean_camo >= 4);
}

#[test]
fn shown_colour_blends_toward_the_leaves() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        ChameleonSpecies::Panther,
        ChameleonStage::Adult,
    );
    // Flushed: full blue flash.
    run(
        &mut engine,
        &fields,
        pt(20, 11),
        false,
        SunPhase::Day,
        Front::Bloom,
        2,
    );
    let flushed = engine
        .population
        .iter()
        .find(|s| s.stage == ChameleonStage::Adult)
        .unwrap()
        .pos;
    let flash = engine.color_at(flushed).unwrap();
    assert_eq!(flash, ChameleonSpecies::Panther.color());
    // Settled and matched: greener, less blue.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        600,
    );
    let settled = engine
        .population
        .iter()
        .find(|s| s.stage == ChameleonStage::Adult)
        .unwrap()
        .pos;
    let matched = engine.color_at(settled).unwrap();
    assert!(
        matched.2 < flash.2,
        "blue should fade: {flash:?} -> {matched:?}"
    );
}

#[test]
fn crowding_flushes_and_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_swarm(pt(21, 10), 9);
    let events = run(
        &mut engine,
        &fields,
        pt(20, 11),
        false,
        SunPhase::Day,
        Front::Bloom,
        60,
    );
    assert!(engine.flushes >= 1);
    assert_eq!(engine.witnessed_strikes, 0);
    assert!(events.iter().any(|e| matches!(
        e,
        ChameleonEvent::Flushed { .. }
    )));
    assert!(engine.flushed_count >= 1 || engine.settles >= 1);
}

#[test]
fn sprinting_past_flushes_but_quiet_witness_is_tolerated() {
    assert!(chameleon_flushes(1, false));
    assert!(chameleon_flushes(3, true));
    assert!(!chameleon_flushes(2, false));
    assert!(!chameleon_flushes(4, true));
    let fields = Fields::new();
    let mut engine = lone_female();
    run(
        &mut engine,
        &fields,
        pt(23, 10),
        true,
        SunPhase::Day,
        Front::Bloom,
        5,
    );
    assert!(engine.flushes >= 1, "sprint past should flush");
}

#[test]
fn witnessing_the_strike_pays() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_swarm(pt(21, 10), 9);
    engine.add_perch(pt(20, 10), 9);
    // Two cells off, not sprinting: the
    // witness seat.
    let events = run(
        &mut engine,
        &fields,
        pt(20, 12),
        false,
        SunPhase::Day,
        Front::Bloom,
        120,
    );
    assert!(
        engine.witnessed_strikes >= 1,
        "strikes {} witnessed {}",
        engine.strikes,
        engine.witnessed_strikes
    );
    assert!(engine.strike_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        ChameleonEvent::Struck { points, .. } if *points > 0
    )));
}

#[test]
fn unwitnessed_strike_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_swarm(pt(21, 10), 9);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        120,
    );
    assert!(engine.strikes >= 1);
    assert_eq!(engine.witnessed_strikes, 0);
    assert_eq!(engine.strike_points, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_strike() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_swarm(pt(21, 10), 9);
    run(
        &mut engine,
        &fields,
        pt(20, 12),
        false,
        SunPhase::Day,
        Front::Bloom,
        400,
    );
    assert!(engine.strikes >= 2, "strikes {}", engine.strikes);
    assert_eq!(
        engine.witnessed_strikes, 1,
        "gate should allow one paid strike"
    );
}

#[test]
fn tongue_strike_thins_the_swarm() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_swarm(pt(21, 10), 9);
    let before = engine.swarm_at(pt(21, 10));
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        200,
    );
    let after = engine.swarm_at(pt(21, 10));
    assert!(
        after < before || engine.swarm_thinnings >= 1,
        "swarm {before} -> {after}"
    );
}

#[test]
fn rested_swarm_recovers() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add_swarm(pt(20, 10), 3);
    // No chameleons staged, but founders seed;
    // keep the head far and check recovery of
    // a swarm nobody is striking: stage it
    // after seeding instead.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Bloom,
        5,
    );
    engine.add_swarm(pt(5, 5), 3);
    let before = engine.swarm_at(pt(5, 5));
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Bloom,
        400,
    );
    assert!(engine.swarm_at(pt(5, 5)) > before);
}

#[test]
fn eggs_hatch_and_lifecycle_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        ChameleonSpecies::Veiled,
        ChameleonStage::Egg,
    );
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        1_000,
    );
    assert!(engine.hatched >= 1);
    // Juvenile beside the head matures and pays.
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        ChameleonSpecies::Panther,
        ChameleonStage::Juvenile,
    );
    if let Some(j) = engine
        .population
        .iter_mut()
        .find(|s| s.stage == ChameleonStage::Juvenile)
    {
        j.age = 10_000;
    }
    let events = run(
        &mut engine,
        &fields,
        pt(22, 10),
        false,
        SunPhase::Day,
        Front::Bloom,
        5,
    );
    assert!(engine.matured >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        ChameleonEvent::Matured {
            witnessed: true,
            points,
            ..
        } if *points > 0
    )));
}

#[test]
fn frost_torpor_with_long_recovery() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        30,
    );
    assert!(engine.perched >= 1);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        10,
    );
    assert_eq!(engine.activity, 0);
    assert_eq!(engine.display_state(), "cold torpor");
    // The front lifts; recovery outlasts it.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        50,
    );
    assert!(
        engine.activity <= 100,
        "recovery should lag: {}",
        engine.activity
    );
    assert!(engine.torpor_recovery > 0);
}

#[test]
fn night_is_pale_sleep() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Bloom,
        30,
    );
    assert_eq!(engine.perched, 0);
    assert_eq!(
        engine.display_state(),
        "asleep pale on the branch"
    );
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        ChameleonSpecies::Veiled,
        ChameleonStage::Adult,
    );
    engine.add(
        pt(12, 10),
        ChameleonSpecies::Veiled,
        ChameleonStage::Juvenile,
    );
    engine.add(
        pt(14, 10),
        ChameleonSpecies::Veiled,
        ChameleonStage::Hatchling,
    );
    engine.add(
        pt(16, 10),
        ChameleonSpecies::Veiled,
        ChameleonStage::Egg,
    );
    engine.add_swarm(pt(18, 10), 9);
    engine.add_perch(pt(20, 10), 9);
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('◑'));
    assert_eq!(engine.glyph_at(pt(12, 10)), Some('◔'));
    assert_eq!(engine.glyph_at(pt(14, 10)), Some('∘'));
    assert_eq!(engine.glyph_at(pt(16, 10)), Some('◦'));
    assert_eq!(engine.glyph_at(pt(18, 10)), Some('⁚'));
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('⌒'));
    assert!(engine.color_at(pt(10, 10)).is_some());
    assert!(engine.wash_at(pt(10, 10)).is_some());
    assert!(engine.strong_at(pt(10, 10)));
    assert!(!engine.strong_at(pt(12, 10)));
    let _ = CHAMELEON_SHED_MIN;
}

#[test]
fn hud_summary_and_rank_report_the_canopy() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        60,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("chameleon"), "{hud}");
    assert!(hud.contains("[F14]"), "{hud}");
    assert!(hud.contains("camo"), "{hud}");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("chameleon:"), "{summary}");
    assert!(!engine.rank().is_empty());
}

#[test]
fn deterministic_same_day_same_chameleons() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        500,
    );
    run(
        &mut b,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        500,
    );
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.strikes, b.strikes);
    assert_eq!(a.mean_camo, b.mean_camo);
    for (x, y) in a.population.iter().zip(b.population.iter()) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.camo, y.camo);
    }
}

#[test]
fn save_round_trip_preserves_the_canopy() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        200,
    );
    let json = serde_json::to_string(&engine).unwrap();
    let back: ChameleonEngine = serde_json::from_str(&json).unwrap();
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.strikes, engine.strikes);
    assert_eq!(back.ticks, engine.ticks);
    // Old saves without the field default in.
    let empty: ChameleonEngine =
        serde_json::from_str("{}").unwrap();
    assert!(empty.population.is_empty());
}

#[test]
fn adult_cap_counted_within_tick() {
    let fields = Fields::new();
    let mut engine = bare();
    for i in 0..6u16 {
        engine.add(
            pt(5 + i * 3, 5),
            ChameleonSpecies::Veiled,
            ChameleonStage::Adult,
        );
    }
    engine.add(
        pt(30, 15),
        ChameleonSpecies::Veiled,
        ChameleonStage::Juvenile,
    );
    for s in &mut engine.population {
        if s.stage == ChameleonStage::Juvenile {
            s.age = 10_000;
        }
    }
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        3,
    );
    assert!(engine.adults <= 6, "adults {}", engine.adults);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(ChameleonEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!ChameleonEngine::mode_supported(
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
    let before = game.chameleon.view;
    assert_eq!(game.toggle_chameleon_view(), !before);
    assert_eq!(game.toggle_chameleon_view(), before);
    for _ in 0..30 {
        game.update_chameleon();
    }
    assert!(game.chameleon.is_generated());
}
