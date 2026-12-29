//! Owl Engine tests: habitat, dusk activity,
//! lifecycle, parliament, watch, flush, silence, shadows,
//! hearing by prey noise, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, OwlEngine, OwlEvent,
    OwlFields, OwlSpecies, OwlStage, SunPhase, Theme,
    owl_activity_permille, owl_hearing_permille,
    owl_prey_noise, owl_habitat_strength,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A roost meadow: a pond in the west, dry flora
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
            moisture: vec![4; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> OwlFields<'_> {
        OwlFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> OwlEngine {
    let mut engine = OwlEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut OwlEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<OwlEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            5,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_flora_edge_and_rejects_water_flame_sodden() {
    // Dry and vegetated: home.
    assert!(owl_habitat_strength(0, 4, 6, 0) >= 6);
    // Sodden ground muffles the shadow.
    assert!(
        owl_habitat_strength(0, 4, 6, 0)
            > owl_habitat_strength(0, 9, 6, 0)
    );
    // Shallow edge is worse than dry soil.
    assert!(
        owl_habitat_strength(0, 4, 6, 0)
            > owl_habitat_strength(1, 4, 6, 0)
    );
    // Open water is never home.
    assert_eq!(owl_habitat_strength(3, 4, 6, 0), 0);
    // Flame is never home.
    assert_eq!(owl_habitat_strength(0, 4, 6, 3), 0);
    // Bare sodden ground: poor.
    assert!(owl_habitat_strength(0, 9, 1, 0) <= 1);
}

#[test]
fn activity_loves_clear_nights_and_hunts_through_frost() {
    // Clear night: the full parliament.
    assert_eq!(
        owl_activity_permille(SunPhase::Night, Front::Clear),
        1_000
    );
    // Rain grounds most of the parliament.
    assert!(
        owl_activity_permille(SunPhase::Night, Front::Rain)
            < owl_activity_permille(SunPhase::Night, Front::Clear)
    );
    assert!(
        owl_activity_permille(SunPhase::Night, Front::Rain) < 300
    );
    // Midday is quiet, whatever the sky.
    assert!(
        owl_activity_permille(SunPhase::Day, Front::Clear) < 300
    );
    // Dusk beats midday under the same sky.
    assert!(
        owl_activity_permille(SunPhase::Dusk, Front::Clear)
            > owl_activity_permille(SunPhase::Day, Front::Clear)
    );
    // Frost is hunting weather: winter nights
    // keep the parliament out.
    assert!(
        owl_activity_permille(SunPhase::Night, Front::Frost) >= 800
    );
    // Even a heatwave midday barely stirs.
    assert!(
        owl_activity_permille(SunPhase::Day, Front::Heatwave)
            <= 150
    );
}

#[test]
fn hearing_sharpens_with_prey_noise() {
    // A silent meadow is still huntable by ear.
    assert_eq!(owl_hearing_permille(0), 400);
    assert_eq!(owl_hearing_permille(-3), 400);
    // Singing prey is a map: full noise, full hearing.
    assert_eq!(owl_hearing_permille(3), 760);
    assert_eq!(owl_hearing_permille(5), 1_000);
    // And it caps rather than screaming.
    assert_eq!(owl_hearing_permille(99), 1_000);
    // The HUD reports whole singing crickets.
    assert_eq!(owl_prey_noise(5), 5);
    assert_eq!(owl_prey_noise(-2), 0);
}

#[test]
fn frost_night_still_hunts_by_ear() {
    let fields = Fields::new();
    let mut engine = bare();
    for _ in 0..300 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::Frost,
            0,
            &fields.view(),
        );
    }
    assert!(engine.adults > 0);
    assert!(engine.hunting > 0);
    assert_eq!(engine.hearing_permille, 400);
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(OwlSpecies::from_roll(0), OwlSpecies::Eagle);
    assert_eq!(OwlSpecies::from_roll(20), OwlSpecies::Eagle);
    assert_eq!(OwlSpecies::from_roll(19), OwlSpecies::Tawny);
    assert!(
        OwlSpecies::Eagle.watch_points()
            > OwlSpecies::Tawny.watch_points()
    );
    assert!(
        OwlSpecies::Eagle.hoot_note()
            < OwlSpecies::Barn.hoot_note()
    );
    for species in OwlSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.watch_points() * 2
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
        Front::Heatwave,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.fledglings > 0);
    assert!(engine.owlets > 0);
    assert!(engine.eggs > 0);
    assert!(engine.habitat_cells > 0);
}

#[test]
fn bare_board_still_seeds_from_dense_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
    fields.moisture = vec![2; 40 * 20];
    fields.density = vec![2; 40 * 20];
    // Habitat everywhere is weak, but the dampest
    // flora still stands in for the hunting ground.
    fields.moisture[10 * 40 + 20] = 9;
    fields.density[10 * 40 + 20] = 9;
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(!engine.population.is_empty());
}

#[test]
fn egg_hatches_owlet_branches_fledgling_hunts() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), OwlSpecies::Tawny, OwlStage::Egg);
    engine.add(
        pt(24, 10),
        OwlSpecies::Tawny,
        OwlStage::Owlet,
    );
    engine.add(
        pt(28, 10),
        OwlSpecies::Tawny,
        OwlStage::Fledgling,
    );
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.born >= 1);
    assert!(engine.branched >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        OwlSpecies::Eagle,
        OwlStage::Fledgling,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == OwlSpecies::Eagle)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Heatwave,
            5,
            &fields.view(),
        ) {
            if let OwlEvent::Matured {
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
    assert_eq!(paid, OwlSpecies::Eagle.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn clear_night_parliament_hunts() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.hunting >= 3);
    assert!(engine.parliaments >= 1);
    assert!(engine.stoops > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "parliament");
}

#[test]
fn storm_day_grounds_the_parliament() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.hunting > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert_eq!(engine.hunting, 0);
    assert_eq!(engine.display_state(), "roosting");
    assert!(engine.silences >= 1);
    assert!(engine.flushed_count > 0);
}

#[test]
fn quiet_company_watches_and_is_paid() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == OwlStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Heatwave,
            5,
            &fields.view(),
        );
        if engine.watches > 0 {
            break;
        }
    }
    assert!(engine.watches >= 1);
    assert!(engine.watch_points > 0);
}

#[test]
fn sprinting_flushes_adults_from_perches() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == OwlStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10));
    run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.flushes >= 1);
    assert!(engine.flushed_up >= 1);
    assert!(engine.flushed_count >= 1);
}

#[test]
fn hunting_lays_shadow_trails_that_fade_slowly() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.shadow_cells > 0);
    let shadowed = engine.shadow_cells;
    // Grounded by storm, no new shadows are laid and
    // the shadow fades away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert!(engine.shadow_cells < shadowed);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), OwlSpecies::Eagle, OwlStage::Adult);
    engine.add(
        pt(22, 10),
        OwlSpecies::Tawny,
        OwlStage::Fledgling,
    );
    engine.add(
        pt(24, 10),
        OwlSpecies::Tawny,
        OwlStage::Owlet,
    );
    engine.add(pt(26, 10), OwlSpecies::Tawny, OwlStage::Egg);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('◉'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('◎'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('·'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('◌'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(OwlSpecies::Eagle.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[#]"));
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
fn deterministic_same_roost_same_parliament() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        &fields,
    );
    run(
        &mut b,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        &fields,
    );
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.stoops, b.stoops);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.shadow, b.shadow);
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
        game.update_owl();
    }
    assert!(game.owl.is_generated());
    assert!(!game.owl.population.is_empty());
    let view = game.owl.view;
    assert_eq!(game.toggle_owl_view(), !view);
    assert_eq!(game.toggle_owl_view(), view);
    assert!(game.owl.hud_label().contains("adult"));
}
