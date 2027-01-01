//! Hedgehog Engine tests: habitat, dusk activity,
//! lifecycle, snuffle, amble, curl, hibernation,
//! rustles, determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, HedgehogEngine, HedgehogEvent,
    HEDGEHOG_ANOINT_POINTS, HEDGEHOG_GROUND_SLUG,
    HEDGEHOG_GROUND_WORM, HEDGEHOG_SIGN_POINTS,
    HEDGEHOG_TOUR_POINTS, HEDGEHOG_TRAIN_POINTS, HedgehogFields,
    HedgehogResidentState, HedgehogRole, HedgehogSpecies,
    HedgehogStage, Season, SunPhase, hedgehog_catch_chance,
    hedgehog_family, hedgehog_ground_name, hedgehog_ground_open,
    hedgehog_prey_name, hedgehog_run_points, Theme,
    hedgehog_activity_permille, hedgehog_habitat_strength,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A damp meadow: a pond in the west, wet flora
/// everywhere else.
struct Fields {
    depth: Vec<u8>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    flame: Vec<u8>,
    worm: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        let mut depth = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
            }
        }
        Self {
            depth,
            density: vec![6; 40 * 20],
            moisture: vec![7; 40 * 20],
            flame: vec![0; 40 * 20],
            worm: vec![6; 40 * 20],
        }
    }

    fn view(&self) -> HedgehogFields<'_> {
        HedgehogFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
            worm: &self.worm,
        }
    }
}

fn bare() -> HedgehogEngine {
    let mut engine = HedgehogEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut HedgehogEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<HedgehogEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            Season::Summer,
            front,
            &[],
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_damp_flora_and_rejects_water_flame_dry() {
    // Damp and vegetated: home.
    assert!(hedgehog_habitat_strength(0, 7, 6, 0) >= 6);
    // Shallow edge is worse than damp soil.
    assert!(
        hedgehog_habitat_strength(0, 7, 6, 0)
            > hedgehog_habitat_strength(1, 7, 6, 0)
    );
    // Open water is never home.
    assert_eq!(hedgehog_habitat_strength(3, 7, 6, 0), 0);
    // Flame is never home.
    assert_eq!(hedgehog_habitat_strength(0, 7, 6, 3), 0);
    // Dry bare ground: poor.
    assert!(hedgehog_habitat_strength(0, 1, 1, 0) <= 1);
}

#[test]
fn activity_loves_dusk_and_leaf_fall_hibernates_in_frost() {
    // Leaf-fall at night: the full ramble, fattening.
    assert_eq!(
        hedgehog_activity_permille(SunPhase::Night, Front::LeafFall),
        1_000
    );
    // Rain dampens the ramble but does not stop it.
    assert!(
        hedgehog_activity_permille(SunPhase::Night, Front::Rain)
            < hedgehog_activity_permille(SunPhase::Night, Front::Clear)
    );
    assert!(
        hedgehog_activity_permille(SunPhase::Night, Front::Rain) >= 300
    );
    // Midday is for sleeping, whatever the sky.
    assert!(
        hedgehog_activity_permille(SunPhase::Day, Front::Clear) < 300
    );
    // Dusk beats midday under the same sky.
    assert!(
        hedgehog_activity_permille(SunPhase::Dusk, Front::Clear)
            > hedgehog_activity_permille(SunPhase::Day, Front::Clear)
    );
    // Frost seals everyone, whatever the hour.
    assert_eq!(
        hedgehog_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    // Heatwave midday is nearly as bad.
    assert!(
        hedgehog_activity_permille(SunPhase::Day, Front::Heatwave)
            < 150
    );
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(HedgehogSpecies::from_roll(0), HedgehogSpecies::Brandts);
    assert_eq!(HedgehogSpecies::from_roll(20), HedgehogSpecies::Brandts);
    assert_eq!(HedgehogSpecies::from_roll(19), HedgehogSpecies::Common);
    assert!(
        HedgehogSpecies::Brandts.amble_points()
            > HedgehogSpecies::Common.amble_points()
    );
    assert!(
        HedgehogSpecies::Brandts.snuffle_note()
            < HedgehogSpecies::Desert.snuffle_note()
    );
    for species in HedgehogSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.amble_points() * 2
        );
        assert!(!species.name().is_empty());
    }
}

#[test]
fn founding_population_seeds_every_stage() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.juveniles > 0);
    assert!(engine.hoglets > 0);
    assert!(engine.nests > 0);
    assert!(engine.habitat_cells > 0);
}

#[test]
fn dry_board_still_seeds_from_damp_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
    fields.moisture = vec![2; 40 * 20];
    fields.density = vec![2; 40 * 20];
    // Habitat everywhere is weak, but the dampest
    // flora still stands in for the ramble ground.
    fields.moisture[10 * 40 + 20] = 9;
    fields.density[10 * 40 + 20] = 9;
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(!engine.population.is_empty());
}

#[test]
fn nest_bears_hoglet_spines_harden_juvenile_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), HedgehogSpecies::Common, HedgehogStage::Nest);
    engine.add(
        pt(24, 10),
        HedgehogSpecies::Common,
        HedgehogStage::Hoglet,
    );
    engine.add(
        pt(28, 10),
        HedgehogSpecies::Common,
        HedgehogStage::Juvenile,
    );
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.born >= 1);
    assert!(engine.spined >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        HedgehogSpecies::Brandts,
        HedgehogStage::Juvenile,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == HedgehogSpecies::Brandts)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Season::Summer,

            Front::Rain,
            &[],
            &fields.view(),
        ) {
            if let HedgehogEvent::Matured {
                witnessed, points, ..
            } = event
            {
                if witnessed {
                    paid = points;
                }
            }
        }
        if paid > 0 {
            break;
        }
    }
    assert_eq!(paid, HedgehogSpecies::Brandts.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn rainy_night_ramble_forages_and_snuffles() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.foraging >= 4);
    assert!(engine.snuffles >= 1);
    assert!(engine.forages > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "snuffle");
}

#[test]
fn frost_hibernates_the_ramble() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.foraging > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.foraging, 0);
    assert_eq!(engine.display_state(), "hibernating");
    assert!(engine.hibernations >= 1);
    assert!(engine.curled_count > 0);
}

#[test]
fn quiet_company_keeps_a_amble_that_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == HedgehogStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Season::Summer,

            Front::Rain,
            &[],
            &fields.view(),
        );
        if engine.ambles > 0 {
            break;
        }
    }
    assert!(engine.ambles >= 1);
    assert!(engine.amble_points > 0);
}

#[test]
fn sprinting_curls_adults_into_balls() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == HedgehogStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10));
    run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.curls >= 1);
    assert!(engine.curled_up >= 1);
    assert!(engine.curled_count >= 1);
}

#[test]
fn foraging_lays_rustles_that_fade_slowly() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.rustle_cells > 0);
    let rustleed = engine.rustle_cells;
    // Hibernating in frost, no new rustles are laid and
    // the leaf-litter fades away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert!(engine.rustle_cells < rustleed);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), HedgehogSpecies::Brandts, HedgehogStage::Adult);
    engine.add(
        pt(22, 10),
        HedgehogSpecies::Common,
        HedgehogStage::Juvenile,
    );
    engine.add(
        pt(24, 10),
        HedgehogSpecies::Common,
        HedgehogStage::Hoglet,
    );
    engine.add(pt(26, 10), HedgehogSpecies::Common, HedgehogStage::Nest);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('ʰ'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('h'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('·'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('◌'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(HedgehogSpecies::Brandts.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[F7]"));
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view);
    assert!(engine.toggle_view());
}

#[test]
fn deterministic_same_meadow_same_ramble() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Rain,
        &fields,
    );
    run(
        &mut b,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Rain,
        &fields,
    );
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.forages, b.forages);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.rustle, b.rustle);
    for (x, y) in a.population.iter().zip(b.population.iter()) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.stage, y.stage);
    }
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_hedgehog();
    }
    assert!(game.hedgehog.is_generated());
    assert!(!game.hedgehog.population.is_empty());
    let view = game.hedgehog.view;
    assert_eq!(game.toggle_hedgehog_view(), !view);
    assert_eq!(game.toggle_hedgehog_view(), view);
    assert!(game.hedgehog.hud_label().contains("adult"));
}

// ---- Resident layer: the hedgerow household ----

fn run_full(
    engine: &mut HedgehogEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
    threats: &[Point],
    fields: &Fields,
) -> Vec<HedgehogEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            threats,
            &fields.view(),
        ));
    }
    events
}

fn founded(season: Season) -> (HedgehogEngine, Fields) {
    let fields = Fields::new();
    let mut engine = bare();
    run_full(
        &mut engine,
        10,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        season,
        Front::Clear,
        &[],
        &fields,
    );
    (engine, fields)
}

#[test]
fn resident_founds_nest_day_nest_and_six_grounds() {
    let (engine, _fields) = founded(Season::Spring);
    assert!(engine.founded);
    assert_eq!(engine.grounds.len(), 6);
    for kind in 0..6u8 {
        assert_eq!(engine.grounds_of_kind(kind), 1, "kind {kind}");
    }
    assert_ne!(engine.nest_site, engine.day_nest);
    let pos = engine.resident_pos();
    assert!(pos.x.abs_diff(engine.nest_site.x)
        + pos.y.abs_diff(engine.nest_site.y) <= 10);
}

#[test]
fn ground_names_and_prey_are_distinct() {
    let names: Vec<_> =
        (0..6u8).map(hedgehog_ground_name).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 6);
    assert_eq!(hedgehog_prey_name(HEDGEHOG_GROUND_SLUG),
               "slugs and snails");
    assert_eq!(hedgehog_prey_name(HEDGEHOG_GROUND_WORM),
               "earthworms");
}

#[test]
fn family_by_season() {
    assert_eq!(hedgehog_family(Season::Spring), (true, 0));
    assert_eq!(hedgehog_family(Season::Summer), (false, 3));
    assert_eq!(hedgehog_family(Season::Autumn), (false, 0));
    assert_eq!(hedgehog_family(Season::Winter), (false, 0));
}

#[test]
fn rain_brings_slugs_out() {
    let dry = hedgehog_catch_chance(
        HEDGEHOG_GROUND_SLUG, Front::Clear, Season::Summer, 40);
    let wet = hedgehog_catch_chance(
        HEDGEHOG_GROUND_SLUG, Front::Rain, Season::Summer, 40);
    assert!(wet > dry + 200);
    let thin = hedgehog_catch_chance(
        HEDGEHOG_GROUND_SLUG, Front::Rain, Season::Summer, 5);
    assert!(thin < wet);
}

#[test]
fn frost_closes_grounds_snow_leaves_two() {
    for kind in 0..6u8 {
        assert!(!hedgehog_ground_open(kind, Front::Frost));
    }
    let open = (0..6u8)
        .filter(|&k| hedgehog_ground_open(k, Front::Snowfall))
        .count();
    assert_eq!(open, 2);
    assert!(hedgehog_ground_open(
        HEDGEHOG_GROUND_SLUG, Front::Rain));
}

#[test]
fn run_points_cap_span() {
    assert_eq!(hedgehog_run_points(8, 4), 5);
    assert_eq!(hedgehog_run_points(100, 9),
               hedgehog_run_points(30, 9));
    assert!(hedgehog_run_points(30, 9) > hedgehog_run_points(8, 9));
}

#[test]
fn spring_mate_and_courtship() {
    let (mut engine, fields) = founded(Season::Spring);
    assert!(engine.kin.iter()
        .any(|k| k.role == HedgehogRole::Mate));
    for _ in 0..60 {
        run_full(&mut engine, 50, pt(39, 19), false,
                 SunPhase::Dawn, Season::Spring, Front::Clear,
                 &[], &fields);
        run_full(&mut engine, 100, pt(39, 19), false,
                 SunPhase::Night, Season::Spring, Front::Clear,
                 &[], &fields);
        if engine.courtships > 0 {
            break;
        }
    }
    assert!(engine.courtships > 0);
}

#[test]
fn resident_forages_catches_and_anoints() {
    let (mut engine, fields) = founded(Season::Summer);
    run_full(&mut engine, 6_000, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Rain,
             &[], &fields);
    assert!(engine.resident_catches > 0);
    assert!(engine.anointings > 0);
    assert!(engine.ground_visits >= 3);
    assert!(engine.fat > 55);
}

#[test]
fn worm_and_slug_catches_queue_feedback() {
    let (mut engine, fields) = founded(Season::Summer);
    run_full(&mut engine, 12_000, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Rain,
             &[], &fields);
    assert!(engine.worm_catches > 0, "worm catches");
    assert!(engine.slug_catches > 0, "slug catches");
    assert!(!engine.pending_worm_dip.is_empty()
        || engine.worm_catches > 0);
}

#[test]
fn summer_hoglet_train_witnessed() {
    let (mut engine, fields) = founded(Season::Summer);
    assert_eq!(engine.hoglet_count(), 3);
    for _ in 0..4_000 {
        let pos = engine.resident_pos();
        let head = pt(pos.x.saturating_add(5).min(38), pos.y);
        engine.on_tick(head, false, SunPhase::Night,
                       Season::Summer, Front::Clear, &[],
                       &fields.view());
        if engine.train_witnesses > 0 {
            break;
        }
    }
    assert!(engine.hoglet_trains > 0);
    assert!(engine.train_witnesses > 0);
    assert!(engine.train_points >= HEDGEHOG_TRAIN_POINTS);
}

#[test]
fn autumn_dispersal_and_fattening() {
    let (mut engine, fields) = founded(Season::Summer);
    let fat_before = engine.fat;
    run_full(&mut engine, 6_000, pt(39, 19), false,
             SunPhase::Night, Season::Autumn, Front::LeafFall,
             &[], &fields);
    assert_eq!(engine.dispersals, 3);
    assert!(engine.fat > fat_before);
}

#[test]
fn winter_hibernation_drains_fat() {
    let (mut engine, fields) = founded(Season::Autumn);
    engine.fat = 90;
    run_full(&mut engine, 3_000, pt(39, 19), false,
             SunPhase::Night, Season::Winter, Front::Snowfall,
             &[], &fields);
    assert_eq!(engine.resident_state,
               HedgehogResidentState::Hibernating);
    assert!(engine.fat < 90);
    assert_eq!(engine.open_grounds, 2);
}

#[test]
fn mild_winter_wake_and_lean_emergence() {
    let (mut engine, fields) = founded(Season::Winter);
    engine.fat = 80;
    run_full(&mut engine, 3_000, pt(39, 19), false,
             SunPhase::Night, Season::Winter, Front::Clear,
             &[], &fields);
    assert!(engine.hibernation_wakes > 0);
    run_full(&mut engine, 10, pt(39, 19), false,
             SunPhase::Night, Season::Spring, Front::Clear,
             &[], &fields);
    assert_eq!(engine.emergences, 1);
    assert!(engine.fat <= 38);
}

#[test]
fn threat_curls_ball_and_witness_pays() {
    let (mut engine, fields) = founded(Season::Summer);
    run_full(&mut engine, 500, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Clear,
             &[], &fields);
    let pos = engine.resident_pos();
    let threat = [pt(pos.x.saturating_add(2), pos.y)];
    let watch = pt(pos.x.saturating_add(6).min(38), pos.y);
    run_full(&mut engine, 5, watch, false, SunPhase::Night,
             Season::Summer, Front::Clear, &threat, &fields);
    assert!(engine.curl_defences > 0);
    assert_eq!(engine.resident_state,
               HedgehogResidentState::Curled);
    assert!(engine.curl_witnesses > 0);
    // Uncurls after calm.
    run_full(&mut engine, 300, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Clear,
             &[], &fields);
    assert_ne!(engine.resident_state,
               HedgehogResidentState::Curled);
}

#[test]
fn sprint_at_resident_curls_without_witness() {
    let (mut engine, fields) = founded(Season::Summer);
    let pos = engine.resident_pos();
    run_full(&mut engine, 5, pos, true, SunPhase::Night,
             Season::Summer, Front::Clear, &[], &fields);
    assert!(engine.curl_defences > 0);
    assert_eq!(engine.curl_witnesses, 0);
}

#[test]
fn storm_shelters_in_nest() {
    let (mut engine, fields) = founded(Season::Summer);
    run_full(&mut engine, 600, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Storm,
             &[], &fields);
    assert!(engine.shelters > 0);
    assert_eq!(engine.resident_state,
               HedgehogResidentState::Sheltering);
}

#[test]
fn day_sleep_returns_to_day_nest() {
    let (mut engine, fields) = founded(Season::Summer);
    run_full(&mut engine, 2_000, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Clear,
             &[], &fields);
    run_full(&mut engine, 400, pt(39, 19), false,
             SunPhase::Day, Season::Summer, Front::Clear,
             &[], &fields);
    assert_eq!(engine.resident_state,
               HedgehogResidentState::DaySleep);
    assert_eq!(engine.resident_pos(), engine.day_nest);
}

#[test]
fn sign_read_verb_pays() {
    let (mut engine, fields) = founded(Season::Summer);
    let cell = pt(20, 10);
    engine.set_sign(cell, 9);
    run_full(&mut engine, 40, cell, false, SunPhase::Night,
             Season::Summer, Front::Clear, &[], &fields);
    assert!(engine.sign_reads > 0);
    assert!(engine.sign_points >= HEDGEHOG_SIGN_POINTS);
}

#[test]
fn run_follow_verb_pays_by_span() {
    let (mut engine, fields) = founded(Season::Summer);
    for x in 10..22u16 {
        engine.set_run(pt(x, 15), 8);
    }
    for x in 10..22u16 {
        engine.on_tick(pt(x, 15), false, SunPhase::Night,
                       Season::Summer, Front::Clear, &[],
                       &fields.view());
    }
    engine.on_tick(pt(22, 16), false, SunPhase::Night,
                   Season::Summer, Front::Clear, &[],
                   &fields.view());
    assert!(engine.run_follows > 0);
    assert!(engine.run_points > 0);
}

#[test]
fn ground_tour_verb_latches() {
    let (mut engine, fields) = founded(Season::Summer);
    let grounds = engine.grounds.clone();
    for ground in &grounds {
        engine.on_tick(*ground, false, SunPhase::Night,
                       Season::Summer, Front::Clear, &[],
                       &fields.view());
    }
    assert_eq!(engine.tours, 1);
    assert!(engine.tour_points >= HEDGEHOG_TOUR_POINTS);
    // Latched: touring again pays nothing until the
    // nest is revisited.
    for ground in &grounds {
        engine.on_tick(*ground, false, SunPhase::Night,
                       Season::Summer, Front::Clear, &[],
                       &fields.view());
    }
    assert_eq!(engine.tours, 1);
}

#[test]
fn fields_decay_at_different_rates() {
    let (mut engine, fields) = founded(Season::Summer);
    run_full(&mut engine, 3_000, pt(39, 19), false,
             SunPhase::Night, Season::Summer, Front::Clear,
             &[], &fields);
    let scent_cells =
        engine.scent.iter().filter(|&&c| c >= 3).count();
    let run_cells =
        engine.run_wear.iter().filter(|&&c| c >= 4).count();
    assert!(scent_cells > 0);
    assert!(run_cells > 0);
    // Rain washes scent faster than runs fade.
    let scent_before: u32 =
        engine.scent.iter().map(|&c| u32::from(c)).sum();
    run_full(&mut engine, 200, pt(39, 19), false,
             SunPhase::Day, Season::Summer, Front::Rain,
             &[], &fields);
    let scent_after: u32 =
        engine.scent.iter().map(|&c| u32::from(c)).sum();
    assert!(scent_after < scent_before);
}

#[test]
fn resident_glyphs_and_hud() {
    let (engine, _fields) = founded(Season::Summer);
    assert_eq!(engine.glyph_at(engine.resident_pos()),
               Some('H'));
    assert_eq!(engine.glyph_at(engine.nest_site), Some('⌂'));
    assert!(engine.strong_at(engine.nest_site));
    assert!(engine.hud_label().contains("[F7]"));
    assert!(engine.hud_label().contains("fat"));
    assert_eq!(engine.rank(), "Hedge Stranger");
    assert!(engine.summary_lines().len() >= 3);
}

#[test]
fn anoint_witness_pays_from_watch_ring() {
    let (mut engine, fields) = founded(Season::Summer);
    for _ in 0..8_000 {
        let pos = engine.resident_pos();
        let head = pt(pos.x.saturating_add(5).min(38), pos.y);
        engine.on_tick(head, false, SunPhase::Night,
                       Season::Summer, Front::Rain, &[],
                       &fields.view());
        if engine.anoint_witnesses > 0 {
            break;
        }
    }
    assert!(engine.anointings > 0);
    assert!(engine.anoint_witnesses > 0);
    assert!(engine.anoint_points >= HEDGEHOG_ANOINT_POINTS);
}

#[test]
fn old_save_without_resident_fields_loads() {
    // A pre-resident save: only the old fields.
    let json = r#"{"view":true,"seed":7,"width":40,"height":20}"#;
    let engine: HedgehogEngine =
        serde_json::from_str(json).expect("old save loads");
    assert!(!engine.founded);
    assert_eq!(engine.fat, 55);
    assert!(engine.grounds.is_empty());
}

#[test]
fn resident_deterministic_same_year() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    for engine in [&mut a, &mut b] {
        run_full(engine, 4_000, pt(39, 19), false,
                 SunPhase::Night, Season::Summer, Front::Rain,
                 &[], &fields);
    }
    assert_eq!(a.resident_catches, b.resident_catches);
    assert_eq!(a.fat, b.fat);
    assert_eq!(a.resident_pos(), b.resident_pos());
    assert_eq!(a.grounds, b.grounds);
}

#[test]
fn game_layer_resident_ticks_and_f7_toggle() {
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..600 {
        game.update_hedgehog();
    }
    assert!(game.hedgehog.founded);
    assert_eq!(game.hedgehog.grounds.len(), 6);
    let view = game.hedgehog.view;
    assert_eq!(game.toggle_hedgehog_view(), !view);
}
