//! Pangolin Engine tests: night-ground
//! habitat, nocturnal activity, pup riding
//! the tail base and weaning, tongue-feeding
//! that depletes mounds (and mounds that
//! recover), the curl and its guard verb
//! (downwind guard pays, crowding pays
//! nothing, anti-farm gate), smell over
//! eyesight (upwind scented at four cells,
//! downwind safe at two), cold/rain torpor
//! with long recovery, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    PangolinEngine, PangolinEvent, PangolinFields,
    PangolinSpecies, PangolinStage, SunPhase, Theme,
    pangolin_activity_permille, pangolin_habitat_strength,
    pangolin_scents_head, PANGOLIN_MEETING_MIN,
    PANGOLIN_TRACK_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Vegetated night ground everywhere.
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
            density: vec![6; 40 * 20],
            moisture: vec![6; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> PangolinFields<'_> {
        PangolinFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> PangolinEngine {
    let mut engine = PangolinEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// One staged female adult on the night ground.
fn lone_female() -> PangolinEngine {
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    engine
}

fn run(
    engine: &mut PangolinEngine,
    fields: &Fields,
    head: Point,
    sprinting: bool,
    wind: (i8, i8),
    ticks: u32,
) -> Vec<PangolinEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            SunPhase::Night,
            Front::LeafFall,
            wind,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_vegetated_ground_rejects_water_and_flame() {
    assert!(pangolin_habitat_strength(0, 6, 8, 0) >= 6);
    assert_eq!(pangolin_habitat_strength(2, 6, 8, 0), 0);
    assert_eq!(pangolin_habitat_strength(0, 6, 8, 1), 0);
    assert!(
        pangolin_habitat_strength(0, 6, 8, 0)
            > pangolin_habitat_strength(1, 6, 8, 0)
    );
}

#[test]
fn activity_is_nocturnal_and_torpor_in_frost_and_rain() {
    let night =
        pangolin_activity_permille(SunPhase::Night, Front::Clear);
    let dusk =
        pangolin_activity_permille(SunPhase::Dusk, Front::Clear);
    let dawn =
        pangolin_activity_permille(SunPhase::Dawn, Front::Clear);
    let day =
        pangolin_activity_permille(SunPhase::Day, Front::Clear);
    assert!(night > dusk && dusk > dawn && dawn > day);
    assert!(day < 150);
    assert_eq!(
        pangolin_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        pangolin_activity_permille(SunPhase::Night, Front::Rain)
            < 300
    );
}

#[test]
fn coats_are_five_with_rare_pale_worth_most() {
    assert_eq!(PangolinSpecies::ALL.len(), 5);
    assert!(
        PangolinSpecies::Pale.guard_points()
            > PangolinSpecies::Sunda.guard_points()
    );
    let pale = (0..100u64)
        .filter(|&r| {
            PangolinSpecies::from_roll(r)
                == PangolinSpecies::Pale
        })
        .count();
    assert_eq!(pale, 5);
}

#[test]
fn founders_seed_every_stage_mounds_and_meeting() {
    let fields = Fields::new();
    let mut engine = PangolinEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 900);
    assert!(engine.adults > 0, "adults {}", engine.adults);
    assert!(engine.foraging > 0);
    assert!(engine.meetings > 0);
    assert!(engine.peak_foraging >= PANGOLIN_MEETING_MIN);
    assert!(engine.mound_cells > 0);
    assert!(engine.steps > 0);
}

#[test]
fn pup_rides_the_tail_base_then_weans() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add(
        pt(15, 15),
        PangolinSpecies::Sunda,
        PangolinStage::Pup,
    );
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 10);
    let mother = engine.population[0].pos;
    let pup = engine.population[1];
    assert!(pup.riding);
    assert_eq!(engine.riding_count, 1);
    let dist = u32::from(mother.x.abs_diff(pup.pos.x))
        + u32::from(mother.y.abs_diff(pup.pos.y));
    assert!(dist <= 1, "pup {pup:?} mother {mother:?}");
    engine.population[1].age = 899;
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 5);
    assert_eq!(engine.weaned, 1);
    assert_eq!(engine.population[1].stage, PangolinStage::Juvenile);
    assert!(!engine.population[1].riding);
}

#[test]
fn lifecycle_matures_and_witness_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PangolinSpecies::Indian,
        PangolinStage::Juvenile,
    );
    engine.population[0].age = 899;
    run(&mut engine, &fields, pt(13, 10), false, (0, 0), 5);
    assert_eq!(engine.matured, 1);
    assert_eq!(engine.witnessed, 1);
    assert_eq!(engine.adults, 1);
}

#[test]
fn scent_rule_upwind_scented_downwind_safe() {
    // Wind blowing head -> pangolin: scented at four.
    assert!(pangolin_scents_head(pt(10, 10), pt(14, 10), (6, 0)));
    // Wind blowing pangolin -> head: safe even at two.
    assert!(!pangolin_scents_head(pt(10, 10), pt(12, 10), (-6, 0)));
    // Weak air carries nothing.
    assert!(!pangolin_scents_head(pt(10, 10), pt(12, 10), (2, 0)));
    // Beyond the scent radius.
    assert!(!pangolin_scents_head(pt(10, 10), pt(15, 10), (6, 0)));
}

#[test]
fn upwind_approach_curls_by_scent() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(14, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    run(&mut engine, &fields, pt(10, 10), false, (6, 0), 3);
    assert_eq!(engine.curled_count, 1);
    assert!(engine.scent_curls >= 1);
    assert_eq!(engine.display_state(), "curled into a ball");
}

#[test]
fn downwind_approach_is_barely_noticed() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(12, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    // Two cells away, wind in the player's face:
    // poor eyesight, no scent, no curl.
    run(&mut engine, &fields, pt(10, 10), false, (-6, 0), 3);
    assert_eq!(engine.curled_count, 0);
    assert_eq!(engine.curls, 0);
}

#[test]
fn guarding_the_curl_from_downwind_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PangolinSpecies::Pale,
        PangolinStage::Adult,
    );
    // Startle it by crowding, then guard from
    // three cells off, downwind, not sprinting.
    run(&mut engine, &fields, pt(11, 10), false, (0, 0), 1);
    assert_eq!(engine.curled_count, 1);
    run(&mut engine, &fields, pt(13, 10), false, (0, 0), 200);
    assert_eq!(engine.uncurls, 1);
    assert_eq!(engine.guards, 1);
    assert!(engine.guard_points > 0);
    assert_eq!(engine.rank(), "Curl Watcher");
}

#[test]
fn crowding_the_ball_resets_the_guard_and_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(&mut engine, &fields, pt(11, 10), false, (0, 0), 1);
    run(&mut engine, &fields, pt(13, 10), false, (0, 0), 20);
    // Poke the ball: guard and calm both wipe.
    run(&mut engine, &fields, pt(11, 10), false, (0, 0), 5);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 200);
    assert_eq!(engine.uncurls, 1);
    assert_eq!(engine.guards, 0);
    assert_eq!(engine.guard_points, 0);
}

#[test]
fn sprinting_past_curls_the_ball() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(&mut engine, &fields, pt(12, 10), true, (0, 0), 2);
    assert_eq!(engine.curled_count, 1);
    assert_eq!(engine.scent_curls, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_guard() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    run(&mut engine, &fields, pt(11, 10), false, (0, 0), 1);
    run(&mut engine, &fields, pt(13, 10), false, (0, 0), 200);
    assert_eq!(engine.guards, 1);
    // A second ball, guarded just as well,
    // inside the paid cooldown: no second payout.
    engine.add(
        pt(25, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    run(&mut engine, &fields, pt(26, 10), false, (0, 0), 1);
    run(&mut engine, &fields, pt(28, 10), false, (0, 0), 200);
    assert_eq!(engine.guards, 1);
}

#[test]
fn tongue_feeding_depletes_the_mound() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.add_mound(pt(10, 10), 4);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 600);
    assert!(engine.feeds > 0, "feeds {}", engine.feeds);
    assert!(engine.tongue_flicks > 0);
    assert!(
        engine.mound_depletions > 0,
        "depletions {} mound {}",
        engine.mound_depletions,
        engine.mound_at(pt(10, 10))
    );
}

#[test]
fn rested_mound_recovers_its_colony() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add_mound(pt(10, 10), 2);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 200);
    assert!(engine.mound_at(pt(10, 10)) >= 3);
}

#[test]
fn frost_torpor_with_long_recovery() {
    let fields = Fields::new();
    let mut engine = PangolinEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 100);
    for _ in 0..10 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::Frost,
            (0, 0),
            &fields.view(),
        );
    }
    assert_eq!(engine.activity, 0);
    assert!(engine.torpors > 0);
    // The front lifts; torpor does not.
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 10);
    assert!(engine.activity <= 100);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 600);
    assert!(engine.activity > 300);
}

#[test]
fn cold_rain_torpor_recovery_outlasts_the_rain() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 50);
    for _ in 0..5 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::Rain,
            (0, 0),
            &fields.view(),
        );
    }
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 5);
    assert!(engine.activity <= 100);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    engine.add(
        pt(12, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Juvenile,
    );
    engine.add(
        pt(14, 10),
        PangolinSpecies::Sunda,
        PangolinStage::Pup,
    );
    engine.add_mound(pt(16, 10), 8);
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('⦿'));
    assert_eq!(engine.glyph_at(pt(12, 10)), Some('◎'));
    assert_eq!(engine.glyph_at(pt(14, 10)), Some('∘'));
    assert_eq!(engine.glyph_at(pt(16, 10)), Some('▲'));
    engine.population[0].curled_age = 5;
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('⊚'));
    engine.population[0].curled_age = 0;
    engine.population[0].feeding = 5;
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('⦾'));
    assert!(engine.color_at(pt(10, 10)).is_some());
    assert!(engine.wash_at(pt(10, 10)).is_some());
    assert!(engine.wash_at(pt(16, 10)).is_some());
    assert!(engine.strong_at(pt(10, 10)));
    let _ = PANGOLIN_TRACK_MIN;
}

#[test]
fn hud_summary_and_rank_report_the_night_ground() {
    let engine = lone_female();
    assert!(engine.hud_label().contains("[F13]"));
    assert!(engine.hud_label().contains("pangolin"));
    assert_eq!(engine.rank(), "Night Stranger");
    assert!(engine.summary_lines()[0].contains("pangolin:"));
}

#[test]
fn deterministic_same_night_same_pangolins() {
    let fields = Fields::new();
    let mut a = PangolinEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = PangolinEngine::default();
    b.reset(42, 40, 20);
    b.ensure(42, 40, 20);
    run(&mut a, &fields, pt(39, 19), false, (3, 1), 500);
    run(&mut b, &fields, pt(39, 19), false, (3, 1), 500);
    assert_eq!(a.population.len(), b.population.len());
    for (x, y) in a.population.iter().zip(&b.population) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.stage, y.stage);
        assert_eq!(x.male, y.male);
    }
    assert_eq!(a.feeds, b.feeds);
    assert_eq!(a.mound_cells, b.mound_cells);
}

#[test]
fn save_round_trip_preserves_the_night_ground() {
    let fields = Fields::new();
    let mut engine = PangolinEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 300);
    let json = serde_json::to_string(&engine)
        .expect("serialize pangolin engine");
    let back: PangolinEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.feeds, engine.feeds);
    assert_eq!(back.population.len(), engine.population.len());
    // Old saves without the field default cleanly.
    let empty: PangolinEngine =
        serde_json::from_str("{}").expect("default");
    assert!(empty.view);
}

#[test]
fn adult_cap_counted_within_tick() {
    let fields = Fields::new();
    let mut engine = bare();
    for i in 0..6u16 {
        engine.add(
            pt(5 + i * 3, 5),
            PangolinSpecies::Sunda,
            PangolinStage::Adult,
        );
    }
    engine.add(
        pt(10, 15),
        PangolinSpecies::Sunda,
        PangolinStage::Juvenile,
    );
    engine.population[6].age = 899;
    run(&mut engine, &fields, pt(39, 19), false, (0, 0), 5);
    assert!(engine.adults <= 6);
    assert_eq!(engine.matured, 0);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(PangolinEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!PangolinEngine::mode_supported(
        GameMode::Campaign
    ));
    assert!(!PangolinEngine::mode_supported(GameMode::Maze));
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_pangolin();
    }
    assert!(game.pangolin.is_generated());
    let view = game.pangolin.view;
    assert_eq!(game.toggle_pangolin_view(), !view);
    assert_eq!(game.toggle_pangolin_view(), view);
    assert!(game.pangolin.hud_label().contains("[F13]"));
}
