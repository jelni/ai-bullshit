//! Snail Engine tests: habitat, rain activity,
//! lifecycle, procession, pace, retreat, sealing,
//! trails, determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, SnailEngine, SnailEvent,
    SnailFields, SnailSpecies, SnailStage, SunPhase, Theme,
    snail_activity_permille, snail_habitat_strength,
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

    fn view(&self) -> SnailFields<'_> {
        SnailFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> SnailEngine {
    let mut engine = SnailEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut SnailEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<SnailEvent> {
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
    assert!(snail_habitat_strength(0, 7, 6, 0) >= 6);
    // Shallow edge is worse than damp soil.
    assert!(
        snail_habitat_strength(0, 7, 6, 0)
            > snail_habitat_strength(1, 7, 6, 0)
    );
    // Open water is never home.
    assert_eq!(snail_habitat_strength(3, 7, 6, 0), 0);
    // Flame is never home.
    assert_eq!(snail_habitat_strength(0, 7, 6, 3), 0);
    // Dry bare ground: poor.
    assert!(snail_habitat_strength(0, 1, 1, 0) <= 1);
}

#[test]
fn activity_loves_rain_and_night_seals_in_frost() {
    // Rain at night: the full parade.
    assert_eq!(
        snail_activity_permille(SunPhase::Night, Front::Rain),
        1_000
    );
    // Rain by day still beats a clear day.
    assert!(
        snail_activity_permille(SunPhase::Day, Front::Rain)
            > snail_activity_permille(SunPhase::Day, Front::Clear)
    );
    // Dusk beats midday under the same sky.
    assert!(
        snail_activity_permille(SunPhase::Dusk, Front::Clear)
            > snail_activity_permille(SunPhase::Day, Front::Clear)
    );
    // Frost seals everyone, whatever the hour.
    assert_eq!(
        snail_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    // Heatwave midday is nearly as bad.
    assert!(
        snail_activity_permille(SunPhase::Day, Front::Heatwave)
            < 150
    );
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(SnailSpecies::from_roll(0), SnailSpecies::Roman);
    assert_eq!(SnailSpecies::from_roll(20), SnailSpecies::Roman);
    assert_eq!(SnailSpecies::from_roll(19), SnailSpecies::Garden);
    assert!(
        SnailSpecies::Roman.pace_points()
            > SnailSpecies::Garden.pace_points()
    );
    assert!(
        SnailSpecies::Roman.rasp_note()
            < SnailSpecies::Glass.rasp_note()
    );
    for species in SnailSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.pace_points() * 2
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
    assert!(engine.hatchlings > 0);
    assert!(engine.eggs > 0);
    assert!(engine.habitat_cells > 0);
}

#[test]
fn dry_board_still_seeds_from_damp_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
    fields.moisture = vec![2; 40 * 20];
    fields.density = vec![2; 40 * 20];
    // Habitat everywhere is weak, but the dampest
    // flora still stands in for the parade ground.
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
fn egg_hatches_hatchling_shells_juvenile_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), SnailSpecies::Garden, SnailStage::Egg);
    engine.add(
        pt(24, 10),
        SnailSpecies::Garden,
        SnailStage::Hatchling,
    );
    engine.add(
        pt(28, 10),
        SnailSpecies::Garden,
        SnailStage::Juvenile,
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
    assert!(engine.hatched >= 1);
    assert!(engine.shelled >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        SnailSpecies::Roman,
        SnailStage::Juvenile,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == SnailSpecies::Roman)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields.view(),
        ) {
            if let SnailEvent::Matured {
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
    assert_eq!(paid, SnailSpecies::Roman.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn rainy_night_parade_grazes_and_processions() {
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
    assert!(engine.grazing >= 4);
    assert!(engine.processions >= 1);
    assert!(engine.grazes > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "procession");
}

#[test]
fn frost_and_heat_seal_the_parade() {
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
    assert!(engine.grazing > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.grazing, 0);
    assert_eq!(engine.display_state(), "sealed");
    assert!(engine.sealings >= 1);
    assert!(engine.sealed_count > 0);
}

#[test]
fn quiet_company_keeps_a_pace_that_pays() {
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
            .find(|s| s.stage == SnailStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields.view(),
        );
        if engine.paces > 0 {
            break;
        }
    }
    assert!(engine.paces >= 1);
    assert!(engine.pace_points > 0);
}

#[test]
fn sprinting_startles_adults_into_shells() {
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
        .find(|s| s.stage == SnailStage::Adult)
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
    assert!(engine.retreats >= 1);
    assert!(engine.retreated >= 1);
    assert!(engine.sealed_count >= 1);
}

#[test]
fn grazing_lays_silver_trails_that_fade_slowly() {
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
    assert!(engine.trail_cells > 0);
    let trailed = engine.trail_cells;
    // Sealed in frost, no new trails are laid and
    // the silver fades away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert!(engine.trail_cells < trailed);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), SnailSpecies::Roman, SnailStage::Adult);
    engine.add(
        pt(22, 10),
        SnailSpecies::Garden,
        SnailStage::Juvenile,
    );
    engine.add(
        pt(24, 10),
        SnailSpecies::Garden,
        SnailStage::Hatchling,
    );
    engine.add(pt(26, 10), SnailSpecies::Garden, SnailStage::Egg);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('@'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('o'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('∘'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('⁚'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(SnailSpecies::Roman.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[_]"));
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
fn deterministic_same_meadow_same_parade() {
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
    assert_eq!(a.grazes, b.grazes);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.trail, b.trail);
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
        game.update_snail();
    }
    assert!(game.snail.is_generated());
    assert!(!game.snail.population.is_empty());
    let view = game.snail.view;
    assert_eq!(game.toggle_snail_view(), !view);
    assert_eq!(game.toggle_snail_view(), view);
    assert!(game.snail.hud_label().contains("adult"));
}
