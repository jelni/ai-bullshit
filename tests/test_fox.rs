//! Fox Engine tests: habitat, nocturnal activity,
//! lifecycle, skulk, shadowing, bolt, denning,
//! pounce caches, stalk by deer grazing, brush,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, FoxEngine, FoxEvent,
    FoxFields, FoxSpecies, FoxStage, SunPhase, Theme,
    fox_activity_permille, fox_stalk_permille,
    fox_brush_plume, fox_habitat_strength,
    fox_prey_deer,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A hunting meadow: a pond in the west, dry flora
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

    fn view(&self) -> FoxFields<'_> {
        FoxFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> FoxEngine {
    let mut engine = FoxEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut FoxEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<FoxEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            4,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_flora_edge_and_rejects_water_flame_sodden() {
    // Dry edge cover: home.
    assert!(fox_habitat_strength(0, 4, 6, 0) >= 6);
    // Sodden ground holds no earth.
    assert!(
        fox_habitat_strength(0, 4, 6, 0)
            > fox_habitat_strength(0, 9, 6, 0)
    );
    // Shallow edge is worse than dry soil.
    assert!(
        fox_habitat_strength(0, 4, 6, 0)
            > fox_habitat_strength(1, 4, 6, 0)
    );
    // Open water is never home.
    assert_eq!(fox_habitat_strength(3, 4, 6, 0), 0);
    // Flame is never home.
    assert_eq!(fox_habitat_strength(0, 4, 6, 3), 0);
    // Bare sodden ground: poor.
    assert!(fox_habitat_strength(0, 9, 1, 0) <= 1);
}

#[test]
fn activity_is_crepuscular_and_beds_at_midday() {
    // Clear dawn: the full skulk out hunting.
    assert_eq!(
        fox_activity_permille(SunPhase::Night, Front::Clear),
        1_000
    );
    // Dusk nearly as strong; dawn wary; midday denned.
    assert!(
        fox_activity_permille(SunPhase::Night, Front::Clear)
            > fox_activity_permille(SunPhase::Dusk, Front::Clear)
    );
    assert!(
        fox_activity_permille(SunPhase::Dusk, Front::Clear)
            > fox_activity_permille(SunPhase::Day, Front::Clear)
    );
    assert!(
        fox_activity_permille(SunPhase::Day, Front::Clear) < 300
    );
    // Storm dens everyone, even at night.
    assert!(
        fox_activity_permille(SunPhase::Night, Front::Storm) < 300
    );
    // Heatwave keeps the skulk in.
    assert!(
        fox_activity_permille(SunPhase::Night, Front::Heatwave)
            < fox_activity_permille(SunPhase::Night, Front::Clear)
    );
    // Frost is fine mousing weather.
    assert!(
        fox_activity_permille(SunPhase::Night, Front::Frost) >= 900
    );
}

#[test]
fn stalkness_sharpens_with_prey_fox() {
    // An empty edge is a dull hunt.
    assert_eq!(fox_stalk_permille(0), 120);
    assert_eq!(fox_stalk_permille(-3), 120);
    // Deer grazing: ears pricked.
    assert_eq!(fox_stalk_permille(3), 558);
    assert_eq!(fox_stalk_permille(6), 996);
    // And it caps rather than panicking.
    assert_eq!(fox_stalk_permille(99), 996);
    // The HUD reports whole grazing deer.
    assert_eq!(fox_prey_deer(5), 5);
    assert_eq!(fox_prey_deer(-2), 0);
}

#[test]
fn brush_thickens_thins_and_regrows() {
    // A young adult's brush is still thickening.
    assert_eq!(fox_brush_plume(FoxSpecies::Silver, 0), 0);
    assert!(
        fox_brush_plume(FoxSpecies::Silver, 450)
            < fox_brush_plume(FoxSpecies::Silver, 900)
    );
    // Full plume, species by species.
    assert_eq!(fox_brush_plume(FoxSpecies::Silver, 900), 7);
    assert_eq!(fox_brush_plume(FoxSpecies::Red, 900), 5);
    assert_eq!(fox_brush_plume(FoxSpecies::Fennec, 900), 3);
    // Summer: a thin brush.
    assert_eq!(fox_brush_plume(FoxSpecies::Silver, 1_850), 1);
    // Then the next winter thickens again.
    assert_eq!(fox_brush_plume(FoxSpecies::Silver, 2_400 + 900), 7);
}

#[test]
fn frost_night_still_hunts_over_deer() {
    let fields = Fields::new();
    let mut engine = bare();
    for _ in 0..300 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::Frost,
            6,
            &fields.view(),
        );
    }
    assert!(engine.adults > 0);
    assert!(engine.hunting > 0);
    // Six deer grazing: keenest stalk, ear pricks logged.
    assert_eq!(engine.stalk_permille, 996);
    assert!(engine.ear_pricks > 0);
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(FoxSpecies::from_roll(0), FoxSpecies::Silver);
    assert_eq!(FoxSpecies::from_roll(20), FoxSpecies::Silver);
    assert_eq!(FoxSpecies::from_roll(19), FoxSpecies::Red);
    assert!(
        FoxSpecies::Silver.shadow_points()
            > FoxSpecies::Red.shadow_points()
    );
    assert!(
        FoxSpecies::Silver.call_note()
            > FoxSpecies::Swift.call_note()
    );
    for species in FoxSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.shadow_points() * 2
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
        Front::Clear,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.youngsters > 0);
    assert!(engine.cubs > 0);
    assert!(engine.earth_cubs > 0);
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
        Front::Clear,
        &fields,
    );
    assert!(!engine.population.is_empty());
}

#[test]
fn earth_cub_emerges_cub_disperses_youngster_joins() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), FoxSpecies::Red, FoxStage::Earth);
    engine.add(
        pt(24, 10),
        FoxSpecies::Red,
        FoxStage::Cub,
    );
    engine.add(
        pt(28, 10),
        FoxSpecies::Red,
        FoxStage::Youngster,
    );
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    assert!(engine.emerged >= 1);
    assert!(engine.dispersed >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        FoxSpecies::Silver,
        FoxStage::Youngster,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == FoxSpecies::Silver)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Clear,
            5,
            &fields.view(),
        ) {
            if let FoxEvent::Matured {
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
    assert_eq!(paid, FoxSpecies::Silver.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn clear_night_skulk_hunts() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    assert!(engine.hunting >= 3);
    assert!(engine.skulks >= 1);
    assert!(engine.ear_pricks > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "skulk");
}

#[test]
fn storm_day_dens_the_skulk() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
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
    assert_eq!(engine.display_state(), "denned up");
    assert!(engine.dennings >= 1);
    assert!(engine.bolted_count > 0);
}

#[test]
fn quiet_shadowing_is_allowed_and_paid() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == FoxStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Clear,
            5,
            &fields.view(),
        );
        if engine.shadows > 0 {
            break;
        }
    }
    assert!(engine.shadows >= 1);
    assert!(engine.shadow_points > 0);
}

#[test]
fn sprinting_bolts_adults_for_the_earth() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == FoxStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10));
    run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    assert!(engine.bolts >= 1);
    assert!(engine.bolted_up >= 1);
    assert!(engine.bolted_count >= 1);
}

#[test]
fn pounces_bury_caches_that_fade_slowly() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    assert!(engine.pounces > 0);
    assert!(engine.cache_cells > 0);
    let cacheed = engine.cache_cells;
    // Denned by storm, no new caches are buried and
    // the caches fade away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert!(engine.cache_cells < cacheed);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), FoxSpecies::Silver, FoxStage::Adult);
    engine.add(
        pt(22, 10),
        FoxSpecies::Red,
        FoxStage::Youngster,
    );
    engine.add(
        pt(24, 10),
        FoxSpecies::Red,
        FoxStage::Cub,
    );
    engine.add(pt(26, 10), FoxSpecies::Red, FoxStage::Earth);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('F'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('f'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('o'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('○'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(FoxSpecies::Silver.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[%]"));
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
fn deterministic_same_edge_same_skulk() {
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
    assert_eq!(a.ear_pricks, b.ear_pricks);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.cache, b.cache);
    assert_eq!(a.pounces, b.pounces);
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
        game.update_fox();
    }
    assert!(game.fox.is_generated());
    assert!(!game.fox.population.is_empty());
    let view = game.fox.view;
    assert_eq!(game.toggle_fox_view(), !view);
    assert_eq!(game.toggle_fox_view(), view);
    assert!(game.fox.hud_label().contains("adult"));
}
