//! Hedgehog Engine tests: habitat, dusk activity,
//! lifecycle, snuffle, amble, curl, hibernation,
//! rustles, determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, HedgehogEngine, HedgehogEvent,
    HedgehogFields, HedgehogSpecies, HedgehogStage, SunPhase, Theme,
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
        }
    }

    fn view(&self) -> HedgehogFields<'_> {
        HedgehogFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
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
            front,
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
            Front::Rain,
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
            Front::Rain,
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
    assert!(engine.hud_label().contains("[!]"));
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
