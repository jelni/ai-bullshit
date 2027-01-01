//! Sugar Glider Engine tests: canopy ground,
//! night-first activity with day torpor, home
//! tree homing, the climb-and-glide (height
//! traded for distance, landing accuracy),
//! sap-licking bouts tapping trees that
//! recover rested and weeping-richer, bark
//! stripping when sap is thin, the heat/torpor
//! economy and the dusk rewarm, nest lining
//! and decay, the freeze-scatter (crowding
//! scatters and pays nothing, re-emerge
//! resumes), witness-the-glide (pays, anti-farm
//! gate), nest-shade heat and frost torpor
//! recovery, the joey pouch, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    SUGAR_GLIDER_JOEY_TICKS, SUGAR_GLIDER_JUVENILE_TICKS,
    SugarGliderBehavior, SugarGliderCoat, SugarGliderEngine,
    SugarGliderEvent, SugarGliderFields, SugarGliderStage,
    SunPhase, Theme, sugar_glider_activity_permille,
    sugar_glider_alarm, sugar_glider_cooling_rate,
    sugar_glider_habitat_strength, sugar_glider_sap_tree_call,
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

    fn view(&self) -> SugarGliderFields<'_> {
        SugarGliderFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> SugarGliderEngine {
    let mut engine = SugarGliderEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two young-at-foot, two joeys,
/// rich sap trees underfoot (the first three
/// home trees, nests lined): a colony already
/// able to lick and glide.
fn canopy() -> SugarGliderEngine {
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
            SugarGliderCoat::Grey,
            SugarGliderStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        if i < 3 {
            engine.add_home_tree(pos, 9);
            engine.add_nest(pos, 6);
        } else {
            engine.add_sap_tree(pos, 9);
        }
    }
    engine.add(
        pt(20, 9),
        SugarGliderCoat::Cream,
        SugarGliderStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        SugarGliderCoat::Cream,
        SugarGliderStage::Juvenile,
    );
    engine.add_sap_tree(pt(20, 9), 9);
    engine.add_sap_tree(pt(21, 9), 9);
    engine.add(
        pt(20, 12),
        SugarGliderCoat::Grey,
        SugarGliderStage::Joey,
    );
    engine.add(
        pt(21, 12),
        SugarGliderCoat::Grey,
        SugarGliderStage::Joey,
    );
    engine
}

fn run(
    engine: &mut SugarGliderEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<SugarGliderEvent> {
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
fn witness_run(engine: &mut SugarGliderEngine, ticks: u32) {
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
fn habitat_is_canopy_ground() {
    assert!(sugar_glider_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(sugar_glider_habitat_strength(2, 1, 4, 0), 0);
    assert_eq!(sugar_glider_habitat_strength(0, 1, 4, 1), 0);
    assert!(sugar_glider_habitat_strength(0, 4, 8, 0) >= 7);
}

#[test]
fn activity_is_night_first_and_frost_shuts_down() {
    let night = sugar_glider_activity_permille(
        SunPhase::Night,
        Front::Clear,
    );
    let dusk = sugar_glider_activity_permille(
        SunPhase::Dusk,
        Front::Clear,
    );
    let dawn = sugar_glider_activity_permille(
        SunPhase::Dawn,
        Front::Clear,
    );
    let day =
        sugar_glider_activity_permille(SunPhase::Day, Front::Clear);
    assert_eq!(night, 1_000);
    assert!(night > dusk && dusk > dawn && dawn > day);
    assert!(day < 300, "day is torpor, not activity");
    assert_eq!(
        sugar_glider_activity_permille(
            SunPhase::Night,
            Front::Frost
        ),
        0
    );
    assert_eq!(sugar_glider_cooling_rate(), 50);
}

#[test]
fn home_tree_out_calls_a_stranger() {
    assert!(
        sugar_glider_sap_tree_call(6, true, 8)
            > sugar_glider_sap_tree_call(6, false, 1)
    );
    assert!(
        sugar_glider_sap_tree_call(9, false, 4)
            > sugar_glider_sap_tree_call(3, false, 4)
    );
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(sugar_glider_alarm(2, false));
    assert!(sugar_glider_alarm(5, true));
    assert!(!sugar_glider_alarm(5, false));
    assert!(!sugar_glider_alarm(6, true));
}

#[test]
fn founders_seed_a_colony_with_sap_trees_and_pouches() {
    let mut engine = SugarGliderEngine::default();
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
    assert_eq!(engine.adults, 6);
    assert_eq!(engine.juveniles, 2);
    assert_eq!(engine.joeys, 3);
    assert_eq!(engine.pouch_count, 3);
    assert!(engine.tree_cells >= 10, "twelve sap trees");
    assert_eq!(engine.home_trees, 3);
    assert!(engine.rich_trees >= 10);
    assert!(engine.cohesion >= 700);
    // Same night, same colony: determinism.
    let mut twin = SugarGliderEngine::default();
    twin.reset(42, 40, 20);
    twin.ensure(42, 40, 20);
    run(
        &mut twin,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        820,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        800,
    );
    assert_eq!(engine.adults, twin.adults);
    assert_eq!(engine.licks_taken, twin.licks_taken);
    assert_eq!(engine.glides, twin.glides);
    assert_eq!(engine.centroid, twin.centroid);
    assert_eq!(engine.sap_trees, twin.sap_trees);
    assert_eq!(engine.nests, twin.nests);
}

#[test]
fn licking_taps_the_tree_and_sets_it_weeping() {
    let mut engine = canopy();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(engine.licks_taken > 0);
    assert!(engine.lick_bouts >= 1);
    assert!(
        events.iter().any(|e| matches!(
            e,
            SugarGliderEvent::LickingStarted { .. }
        )),
        "a bout started"
    );
    assert!(engine.weeping_cells >= 1, "tapped trees weep");
}

#[test]
fn rested_weeping_trees_recover_richer() {
    let mut engine = bare();
    engine.add_sap_tree(pt(20, 10), 2);
    engine.add_weeping(pt(20, 10), 8);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(
        engine.sap_at(pt(20, 10)) >= 5,
        "rested + weeping: stock {} recovered past its old ceiling",
        engine.sap_at(pt(20, 10))
    );
}

#[test]
fn glides_land_tree_to_tree() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        1_500,
    );
    assert!(engine.climbs >= 1, "launch trees climbed");
    assert!(engine.glides >= 1, "glides completed");
    assert!(engine.glide_distance_total > 0);
    assert!(
        engine.clean_landings >= 1,
        "a glide landed clean on its tree"
    );
    assert!(engine.cohesion >= 500, "cohesion held");
}

#[test]
fn climb_builds_height_then_glide_spends_it() {
    let mut engine = bare();
    engine.add_home_tree(pt(16, 10), 9);
    engine.add_nest(pt(16, 10), 6);
    engine.add_sap_tree(pt(24, 10), 9);
    engine.add_ranked(
        pt(16, 10),
        SugarGliderCoat::Golden,
        SugarGliderStage::Adult,
        false,
        9,
    );
    engine.population[0].bout_timer = 10_000;
    engine.population[0].nest_timer = 10_000;
    engine.population[0].glide_timer = 0;
    let fields = Fields::new();
    let mut max_height = 0u8;
    let mut saw_gliding = false;
    for _ in 0..300 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::Clear,
            &fields.view(),
        );
        let glider = engine.population[0];
        max_height = max_height.max(glider.height);
        saw_gliding |=
            glider.behavior == SugarGliderBehavior::Gliding;
        if engine.glides >= 1 {
            break;
        }
    }
    assert!(max_height >= 6, "height built while climbing");
    assert!(saw_gliding, "membrane spread");
    assert_eq!(engine.glides, 1);
    assert_eq!(engine.population[0].pos, pt(24, 10));
    assert_eq!(engine.population[0].landing_error, 0);
    assert_eq!(engine.population[0].glide_distance, 8);
}

#[test]
fn bark_stripping_when_sap_is_thin() {
    let mut engine = bare();
    engine.add_sap_tree(pt(20, 10), 1);
    engine.add_ranked(
        pt(20, 10),
        SugarGliderCoat::Grey,
        SugarGliderStage::Adult,
        false,
        7,
    );
    engine.population[0].bout_timer = 0;
    engine.population[0].glide_timer = 10_000;
    engine.population[0].nest_timer = 10_000;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        120,
    );
    assert!(engine.bark_sessions >= 1);
    assert!(engine.insects_taken > 0, "insects are food");
}

#[test]
fn heat_forces_torpor_then_it_wakes() {
    let mut engine = canopy();
    for glider in &mut engine.population {
        glider.heat = 75;
    }
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert!(engine.torpor_count >= 1, "heat forced torpor");
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        2_000,
    );
    assert!(engine.out_count >= 1, "cooled and woke");
    assert!(engine.mean_heat < 75);
}

#[test]
fn day_torpor_drops_body_temp_and_dusk_rewarms() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        100,
    );
    assert!(engine.out_count >= 3, "night is for gliding");
    assert!(engine.mean_body_temp >= 34);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        400,
    );
    assert!(engine.torpor_count >= 1, "day torpor");
    assert!(
        engine.mean_body_temp <= 24,
        "body temp genuinely dropped: {}",
        engine.mean_body_temp
    );
    assert_eq!(engine.out_count, 0);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        600,
    );
    assert!(engine.rewarm_ticks > 0, "rewarm was paid for");
    assert!(engine.mean_body_temp >= 34, "rewarmed");
    assert!(engine.out_count >= 1, "out again at dusk");
}

#[test]
fn joeys_ride_in_the_pouch() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert_eq!(engine.joeys, 2);
    assert_eq!(engine.pouch_count, 2);
    assert!(engine.pouch_ticks > 0);
}

#[test]
fn witness_the_glide_or_bout_pays() {
    let mut engine = canopy();
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts + engine.witnessed_glides >= 1,
        "witnessed bouts {} glides {}",
        engine.witnessed_bouts,
        engine.witnessed_glides
    );
    assert!(engine.bout_points > 0);
    assert!(engine.confidence >= 200);
}

#[test]
fn crowding_scatters_the_colony_and_pays_nothing() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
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
    assert_eq!(engine.out_count, 0, "vanished into nests");
    assert_eq!(engine.bout_points, points_before);
    assert!(engine.joey_hides >= 1, "joeys hid with mothers");
}

#[test]
fn scatter_is_immobile_then_reemerges_and_resumes() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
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
        .filter(|s| s.behavior == SugarGliderBehavior::Scattered)
        .map(|s| s.pos)
        .collect();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        50,
    );
    let still: Vec<Point> = engine
        .population
        .iter()
        .filter(|s| s.behavior == SugarGliderBehavior::Scattered)
        .map(|s| s.pos)
        .collect();
    assert_eq!(frozen, still, "frozen in the nest");
    run(
        &mut engine,
        pt(39, 19),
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
    let mut engine = canopy();
    let mut paid_at = None;
    for tick in 0..2_400 {
        witness_run(&mut engine, 1);
        if engine.witnessed_bouts + engine.witnessed_glides >= 1 {
            paid_at = Some(tick);
            break;
        }
    }
    assert!(paid_at.is_some(), "a witnessing paid");
    witness_run(&mut engine, 300);
    assert_eq!(
        engine.witnessed_bouts + engine.witnessed_glides,
        1,
        "900-tick gate: no second payment yet"
    );
}

#[test]
fn nests_are_lined_owned_and_decay() {
    let mut engine = bare();
    engine.add_home_tree(pt(20, 10), 9);
    engine.add_ranked(
        pt(20, 10),
        SugarGliderCoat::Grey,
        SugarGliderStage::Adult,
        false,
        7,
    );
    engine.population[0].bout_timer = 10_000;
    engine.population[0].glide_timer = 10_000;
    engine.population[0].nest_timer = 0;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    assert!(engine.nest_linings >= 1);
    assert_eq!(engine.nest_at(pt(20, 10)), 9);
    assert_eq!(engine.population[0].nest, pt(20, 10));
    let mut fading = bare();
    fading.add_nest(pt(20, 10), 9);
    run(
        &mut fading,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(fading.nest_at(pt(20, 10)) < 9, "nests decay");
}

#[test]
fn fat_banks_when_fed_and_burns_when_lean() {
    let mut engine = bare();
    engine.add_home_tree(pt(20, 10), 9);
    engine.add_ranked(
        pt(20, 10),
        SugarGliderCoat::Grey,
        SugarGliderStage::Adult,
        false,
        7,
    );
    engine.population[0].belly = 9;
    engine.population[0].fat_reserve = 0;
    engine.population[0].bout_timer = 0;
    engine.population[0].glide_timer = 10_000;
    engine.population[0].nest_timer = 10_000;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert!(engine.fat_stored > 0, "surplus banked");
    let mut lean = bare();
    lean.add_home_tree(pt(20, 10), 9);
    lean.add_ranked(
        pt(20, 10),
        SugarGliderCoat::Grey,
        SugarGliderStage::Adult,
        false,
        7,
    );
    lean.population[0].belly = 2;
    lean.population[0].fat_reserve = 3;
    lean.population[0].bout_timer = 10_000;
    lean.population[0].glide_timer = 10_000;
    lean.population[0].nest_timer = 10_000;
    run(
        &mut lean,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert!(lean.fat_burned > 0, "fat covered the shortfall");
}

#[test]
fn heat_sends_the_colony_to_nest_shade() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        100,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    assert!(engine.shade_sessions >= 1);
    assert!(engine.heat_shade);
    assert!(engine.shade_count >= 1, "in nest shade");
    assert_eq!(engine.out_count, 0);
}

#[test]
fn frost_torpor_recovery_outlasts_the_front() {
    let mut engine = canopy();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        100,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        10,
    );
    assert!(engine.huddles >= 1);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        50,
    );
    assert!(
        engine.frost_recovery > 400,
        "recovery outlasts the front: {}",
        engine.frost_recovery
    );
    assert_eq!(engine.out_count, 0);
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        900,
    );
    assert_eq!(engine.frost_recovery, 0);
    assert!(engine.out_count >= 1, "rewarmed and out");
    assert!(engine.mean_body_temp >= 34);
}

#[test]
fn lifecycle_emerges_and_matures_inheriting_coat() {
    let mut engine = bare();
    engine.add_home_tree(pt(20, 10), 9);
    engine.add_ranked(
        pt(20, 10),
        SugarGliderCoat::Golden,
        SugarGliderStage::Adult,
        false,
        9,
    );
    engine.add_ranked(
        pt(21, 10),
        SugarGliderCoat::Golden,
        SugarGliderStage::Joey,
        false,
        9,
    );
    engine.add_ranked(
        pt(22, 10),
        SugarGliderCoat::Cream,
        SugarGliderStage::Juvenile,
        true,
        8,
    );
    engine.population[1].age = SUGAR_GLIDER_JOEY_TICKS - 5;
    engine.population[2].age = SUGAR_GLIDER_JUVENILE_TICKS - 5;
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert!(engine.emergences >= 1, "joey out of the pouch");
    assert!(engine.matured >= 1, "young-at-foot matured");
    assert_eq!(engine.population[1].coat, SugarGliderCoat::Golden);
    assert_eq!(engine.population[1].rank, 9);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    let mut engine = bare();
    engine.add_home_tree(pt(20, 10), 9);
    engine.add_nest(pt(20, 10), 6);
    engine.add(
        pt(20, 10),
        SugarGliderCoat::Golden,
        SugarGliderStage::Adult,
    );
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        5,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('♚'));
    assert!(engine.strong_at(pt(20, 10)));
    assert!(engine.color_at(pt(20, 10)).is_some());
    assert!(engine.wash_at(pt(20, 10)).is_some());
    let hud = engine.hud_label();
    assert!(hud.contains("sugar glider"), "{hud}");
    assert!(hud.contains("[F24]"), "{hud}");
    assert!(hud.contains("body"), "{hud}");
    assert_eq!(engine.rank(), "Canopy Stranger");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("sugar glider:"), "{summary}");
    assert!(summary.contains("Canopy Stranger"), "{summary}");
    // Five coats, grey to golden, all distinct.
    let mut colors: Vec<(u8, u8, u8)> = SugarGliderCoat::ALL
        .iter()
        .map(|coat| coat.color())
        .collect();
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), 5);
    assert_eq!(
        SugarGliderCoat::Golden.name(),
        "golden sugar glider"
    );
    assert!(
        SugarGliderCoat::Golden.bout_points()
            > SugarGliderCoat::Grey.bout_points()
    );
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(SugarGliderEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!SugarGliderEngine::mode_supported(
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
    let before = game.sugar_glider.view;
    assert_eq!(game.toggle_sugar_glider_view(), !before);
    assert_eq!(game.toggle_sugar_glider_view(), before);
    for _ in 0..30 {
        game.update_sugar_glider();
    }
    assert!(game.sugar_glider.is_generated());
}
