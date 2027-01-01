//! Axolotl Engine tests: still-water
//! habitat, crepuscular activity, regrowth
//! that a startle knocks down and still
//! water rebuilds (witnessed completion
//! pays), the gill-flare aim and witnessed
//! gulp (witness pays, crowding pays
//! nothing, anti-farm gate), jelly eggs
//! hatched to larvae, beds that thin and
//! recover, frost/heat torpor with long
//! recovery, determinism, and game-layer
//! integration.

use snake_game::game::{
    AxolotlEngine, AxolotlEvent, AxolotlFields,
    AxolotlSpecies, AxolotlStage, Difficulty, Front, Game,
    GameMode, GameState, SunPhase, Theme,
    axolotl_activity_permille, axolotl_startles,
    axolotl_habitat_strength, AXOLOTL_GATHERING_MIN,
    AXOLOTL_TRACE_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Still water everywhere.
struct Fields {
    depth: Vec<u8>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    flame: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        Self {
            depth: vec![2; 40 * 20],
            density: vec![7; 40 * 20],
            moisture: vec![6; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> AxolotlFields<'_> {
        AxolotlFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> AxolotlEngine {
    let mut engine = AxolotlEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn lone_female() -> AxolotlEngine {
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Adult,
    );
    engine
}

fn run(
    engine: &mut AxolotlEngine,
    fields: &Fields,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<AxolotlEvent> {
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
fn habitat_rewards_still_water_rejects_dust_and_flame() {
    assert!(axolotl_habitat_strength(2, 6, 7, 0) >= 5);
    assert_eq!(axolotl_habitat_strength(0, 0, 0, 0), 0);
    assert_eq!(axolotl_habitat_strength(2, 6, 7, 3), 0);
    assert!(
        axolotl_habitat_strength(1, 6, 7, 0)
            > axolotl_habitat_strength(0, 6, 7, 0)
    );
}

#[test]
fn activity_is_crepuscular_and_torpor_in_frost_and_heat() {
    assert!(
        axolotl_activity_permille(SunPhase::Dusk, Front::Bloom)
            >= 700
    );
    assert!(
        axolotl_activity_permille(SunPhase::Night, Front::Bloom)
            > axolotl_activity_permille(SunPhase::Day, Front::Bloom)
    );
    assert!(
        axolotl_activity_permille(SunPhase::Day, Front::Bloom)
            < 200
    );
    assert_eq!(
        axolotl_activity_permille(SunPhase::Dusk, Front::Frost),
        0
    );
    assert!(
        axolotl_activity_permille(SunPhase::Dusk, Front::Heatwave)
            < 100
    );
    assert!(
        axolotl_activity_permille(SunPhase::Dusk, Front::Clear)
            > axolotl_activity_permille(SunPhase::Dawn, Front::Clear)
    );
}

#[test]
fn morphs_are_five_with_rare_copper_worth_most() {
    assert_eq!(AxolotlSpecies::ALL.len(), 5);
    let leaf = AxolotlSpecies::Copper.gulp_points();
    for species in AxolotlSpecies::ALL {
        assert!(leaf >= species.gulp_points());
        assert!(!species.name().is_empty());
    }
    // The leaf is the rare roll.
    let coppers = (0..200)
        .filter(|&r| {
            AxolotlSpecies::from_roll(r)
                == AxolotlSpecies::Copper
        })
        .count();
    assert!(coppers <= 15, "copper too common: {coppers}");
}

#[test]
fn founders_seed_every_stage_reedbeds_and_gathering() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        30,
    );
    assert!(engine.adults >= 3, "adults {}", engine.adults);
    assert!(engine.juveniles >= 1);
    assert!(engine.larvae >= 1);
    assert!(engine.eggs >= 1);
    assert!(engine.reedbed_cells >= 3);
    assert!(engine.bed_cells >= 3);
    assert!(engine.out_count >= AXOLOTL_GATHERING_MIN);
    assert!(engine.gatherings >= 1);
}

#[test]
fn regrowth_rebuilds_after_startle_and_witness_pays() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_reedbed(pt(20, 10), 9);
    // Crowd it: gills clamp, regrowth knocked down.
    run(
        &mut engine,
        &fields,
        pt(20, 11),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        3,
    );
    let knocked = engine
        .population
        .iter()
        .find(|s| s.stage == AxolotlStage::Adult)
        .unwrap()
        .regrowth;
    assert!(knocked <= 2, "regrowth knocked to {knocked}");
    // Stay beside it in still water (following
    // at a respectful three cells as it settles):
    // regrowth completes under witness and pays.
    let mut events = Vec::new();
    for _ in 0..60 {
        let pos = engine
            .population
            .iter()
            .find(|s| s.stage == AxolotlStage::Adult)
            .unwrap()
            .pos;
        let head = pt((pos.x + 3).min(38), pos.y);
        events.extend(run(
            &mut engine,
            &fields,
            head,
            false,
            SunPhase::Dusk,
            Front::Bloom,
            10,
        ));
    }
    let after = engine
        .population
        .iter()
        .find(|s| s.stage == AxolotlStage::Adult)
        .unwrap()
        .regrowth;
    assert_eq!(after, 9);
    assert!(engine.regrown >= 1);
    assert!(engine.witnessed_regrowth >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        AxolotlEvent::Regrown {
            witnessed: true,
            points,
            ..
        } if *points > 0
    )));
    assert!(engine.mean_regrowth >= 4);
}

#[test]
fn shown_colour_shifts_with_regrowth() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        AxolotlSpecies::Leucistic,
        AxolotlStage::Adult,
    );
    // Startled: clamped and darkened.
    run(
        &mut engine,
        &fields,
        pt(20, 11),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        2,
    );
    let startled = engine
        .population
        .iter()
        .find(|s| s.stage == AxolotlStage::Adult)
        .unwrap()
        .pos;
    let flash = engine.color_at(startled).unwrap();
    assert_ne!(flash, AxolotlSpecies::Leucistic.color());
    // Settled and regrown: true morph colour.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        600,
    );
    let settled = engine
        .population
        .iter()
        .find(|s| s.stage == AxolotlStage::Adult)
        .unwrap()
        .pos;
    let matched = engine.color_at(settled).unwrap();
    assert_eq!(matched, AxolotlSpecies::Leucistic.color());
}

#[test]
fn crowding_startles_and_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_bed(pt(21, 10), 9);
    let events = run(
        &mut engine,
        &fields,
        pt(20, 11),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        60,
    );
    assert!(engine.startles >= 1);
    assert_eq!(engine.witnessed_gulps, 0);
    assert!(events.iter().any(|e| matches!(
        e,
        AxolotlEvent::Startled { .. }
    )));
    assert!(engine.startled_count >= 1 || engine.settles >= 1);
}

#[test]
fn sprinting_past_startles_but_quiet_witness_is_tolerated() {
    assert!(axolotl_startles(1, false));
    assert!(axolotl_startles(3, true));
    assert!(!axolotl_startles(2, false));
    assert!(!axolotl_startles(4, true));
    let fields = Fields::new();
    let mut engine = lone_female();
    run(
        &mut engine,
        &fields,
        pt(23, 10),
        true,
        SunPhase::Dusk,
        Front::Bloom,
        5,
    );
    assert!(engine.startles >= 1, "sprint past should startle");
}

#[test]
fn witnessing_the_gulp_pays() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_bed(pt(21, 10), 9);
    engine.add_reedbed(pt(20, 10), 9);
    // Two cells off, not sprinting: the
    // witness seat.
    let events = run(
        &mut engine,
        &fields,
        pt(20, 12),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        120,
    );
    assert!(
        engine.witnessed_gulps >= 1,
        "gulps {} witnessed {}",
        engine.gulps,
        engine.witnessed_gulps
    );
    assert!(engine.gulp_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        AxolotlEvent::Gulped { points, .. } if *points > 0
    )));
}

#[test]
fn unwitnessed_gulp_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_bed(pt(21, 10), 9);
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        120,
    );
    assert!(engine.gulps >= 1);
    assert_eq!(engine.witnessed_gulps, 0);
    assert_eq!(engine.gulp_points, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_gulp() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_bed(pt(21, 10), 9);
    run(
        &mut engine,
        &fields,
        pt(20, 12),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        400,
    );
    assert!(engine.gulps >= 2, "gulps {}", engine.gulps);
    assert_eq!(
        engine.witnessed_gulps, 1,
        "gate should allow one paid gulp"
    );
}

#[test]
fn gulp_thins_the_bed() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_bed(pt(21, 10), 9);
    let before = engine.bed_at(pt(21, 10));
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        200,
    );
    let after = engine.bed_at(pt(21, 10));
    assert!(
        after < before || engine.bed_thinnings >= 1,
        "bed {before} -> {after}"
    );
}

#[test]
fn rested_bed_recovers() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add_bed(pt(20, 10), 3);
    // No axolotls staged, but founders seed;
    // keep the head far and check recovery of
    // a bed nobody is striking: stage it
    // after seeding instead.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        5,
    );
    engine.add_bed(pt(5, 5), 3);
    let before = engine.bed_at(pt(5, 5));
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Bloom,
        400,
    );
    assert!(engine.bed_at(pt(5, 5)) > before);
}

#[test]
fn eggs_hatch_and_lifecycle_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Egg,
    );
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        1_000,
    );
    assert!(engine.hatched >= 1);
    // Juvenile beside the head matures and pays.
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        AxolotlSpecies::Leucistic,
        AxolotlStage::Juvenile,
    );
    if let Some(j) = engine
        .population
        .iter_mut()
        .find(|s| s.stage == AxolotlStage::Juvenile)
    {
        j.age = 10_000;
    }
    let events = run(
        &mut engine,
        &fields,
        pt(22, 10),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        5,
    );
    assert!(engine.matured >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        AxolotlEvent::Matured {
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
        SunPhase::Dusk,
        Front::Bloom,
        30,
    );
    assert!(engine.out_count >= 1);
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
    assert_eq!(engine.display_state(), "cold torpor");
    // The front lifts; recovery outlasts it.
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        50,
    );
    assert!(
        engine.activity <= 100,
        "recovery should lag: {}",
        engine.activity
    );
    assert!(engine.torpor_recovery > 0);
    // Heatwave torpor too, recovery outlasting it.
    let mut hot = lone_female();
    run(
        &mut hot,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        10,
    );
    assert!(hot.activity <= 100);
    run(
        &mut hot,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        50,
    );
    assert!(hot.torpor_recovery > 0);
    assert!(hot.activity <= 100);
}

#[test]
fn bright_day_is_rest_in_the_reeds() {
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
    assert_eq!(engine.out_count, 0);
    assert_eq!(
        engine.display_state(),
        "resting in the reeds"
    );
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Adult,
    );
    engine.add(
        pt(12, 10),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Juvenile,
    );
    engine.add(
        pt(14, 10),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Larva,
    );
    engine.add(
        pt(16, 10),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Egg,
    );
    engine.add_bed(pt(18, 10), 9);
    engine.add_reedbed(pt(20, 10), 9);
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
    let _ = AXOLOTL_TRACE_MIN;
}

#[test]
fn hud_summary_and_rank_report_the_pond() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        60,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("axolotl"), "{hud}");
    assert!(hud.contains("[F15]"), "{hud}");
    assert!(hud.contains("regrowth"), "{hud}");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("axolotl:"), "{summary}");
    assert!(!engine.rank().is_empty());
}

#[test]
fn deterministic_same_dusk_same_axolotls() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        500,
    );
    run(
        &mut b,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        500,
    );
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.gulps, b.gulps);
    assert_eq!(a.mean_regrowth, b.mean_regrowth);
    for (x, y) in a.population.iter().zip(b.population.iter()) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.regrowth, y.regrowth);
    }
}

#[test]
fn save_round_trip_preserves_the_pond() {
    let fields = Fields::new();
    let mut engine = bare();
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
    let back: AxolotlEngine = serde_json::from_str(&json).unwrap();
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.gulps, engine.gulps);
    assert_eq!(back.ticks, engine.ticks);
    // Old saves without the field default in.
    let empty: AxolotlEngine =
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
            AxolotlSpecies::Wildtype,
            AxolotlStage::Adult,
        );
    }
    engine.add(
        pt(30, 15),
        AxolotlSpecies::Wildtype,
        AxolotlStage::Juvenile,
    );
    for s in &mut engine.population {
        if s.stage == AxolotlStage::Juvenile {
            s.age = 10_000;
        }
    }
    run(
        &mut engine,
        &fields,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Bloom,
        3,
    );
    assert!(engine.adults <= 6, "adults {}", engine.adults);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(AxolotlEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!AxolotlEngine::mode_supported(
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
    let before = game.axolotl.view;
    assert_eq!(game.toggle_axolotl_view(), !before);
    assert_eq!(game.toggle_axolotl_view(), before);
    for _ in 0..30 {
        game.update_axolotl();
    }
    assert!(game.axolotl.is_generated());
}
