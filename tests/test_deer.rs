//! Deer Engine tests: habitat, crepuscular activity,
//! lifecycle, herd, company, startle, bedding, trails,
//! alertness by owls overhead, antlers, determinism,
//! and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, DeerEngine, DeerEvent,
    DeerFields, DeerSpecies, DeerStage, SunPhase, Theme,
    deer_activity_permille, deer_alert_permille,
    deer_antler_points, deer_habitat_strength,
    deer_owls_overhead,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A grazing meadow: a pond in the west, dry flora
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

    fn view(&self) -> DeerFields<'_> {
        DeerFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> DeerEngine {
    let mut engine = DeerEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut DeerEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<DeerEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            0,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_flora_edge_and_rejects_water_flame_sodden() {
    // Dry and vegetated: home.
    assert!(deer_habitat_strength(0, 4, 6, 0) >= 6);
    // Sodden ground holds no bedding.
    assert!(
        deer_habitat_strength(0, 4, 6, 0)
            > deer_habitat_strength(0, 9, 6, 0)
    );
    // Shallow edge is worse than dry soil.
    assert!(
        deer_habitat_strength(0, 4, 6, 0)
            > deer_habitat_strength(1, 4, 6, 0)
    );
    // Open water is never home.
    assert_eq!(deer_habitat_strength(3, 4, 6, 0), 0);
    // Flame is never home.
    assert_eq!(deer_habitat_strength(0, 4, 6, 3), 0);
    // Bare sodden ground: poor.
    assert!(deer_habitat_strength(0, 9, 1, 0) <= 1);
}

#[test]
fn activity_is_crepuscular_and_beds_at_midday() {
    // Clear dawn: the full herd out grazing.
    assert_eq!(
        deer_activity_permille(SunPhase::Dawn, Front::Clear),
        1_000
    );
    // Dusk nearly as strong; night wary; midday bedded.
    assert!(
        deer_activity_permille(SunPhase::Dusk, Front::Clear)
            > deer_activity_permille(SunPhase::Night, Front::Clear)
    );
    assert!(
        deer_activity_permille(SunPhase::Night, Front::Clear)
            > deer_activity_permille(SunPhase::Day, Front::Clear)
    );
    assert!(
        deer_activity_permille(SunPhase::Day, Front::Clear) < 300
    );
    // Storm beds everyone, even at dawn.
    assert!(
        deer_activity_permille(SunPhase::Dawn, Front::Storm) < 300
    );
    // Heatwave sends the herd to shade.
    assert!(
        deer_activity_permille(SunPhase::Dawn, Front::Heatwave)
            < deer_activity_permille(SunPhase::Dawn, Front::Clear)
    );
    // Frost still grazes at dawn.
    assert!(
        deer_activity_permille(SunPhase::Dawn, Front::Frost) >= 600
    );
}

#[test]
fn alertness_sharpens_with_owls_overhead() {
    // A quiet sky is easy grazing.
    assert_eq!(deer_alert_permille(0), 150);
    assert_eq!(deer_alert_permille(-3), 150);
    // Owls overhead: heads up.
    assert_eq!(deer_alert_permille(3), 660);
    assert_eq!(deer_alert_permille(5), 1_000);
    // And it caps rather than panicking.
    assert_eq!(deer_alert_permille(99), 1_000);
    // The HUD reports whole hunting owls.
    assert_eq!(deer_owls_overhead(5), 5);
    assert_eq!(deer_owls_overhead(-2), 0);
}

#[test]
fn antlers_grow_shed_and_regrow() {
    // A young adult's rack is still growing.
    assert_eq!(deer_antler_points(DeerSpecies::Red, 0), 0);
    assert!(
        deer_antler_points(DeerSpecies::Red, 450)
            < deer_antler_points(DeerSpecies::Red, 900)
    );
    // Full rack, species by species.
    assert_eq!(deer_antler_points(DeerSpecies::Red, 900), 7);
    assert_eq!(deer_antler_points(DeerSpecies::Roe, 900), 3);
    assert_eq!(deer_antler_points(DeerSpecies::Muntjac, 900), 1);
    // Shed season: bare pedicles.
    assert_eq!(deer_antler_points(DeerSpecies::Red, 1_850), 0);
    // Then the next season grows again.
    assert_eq!(deer_antler_points(DeerSpecies::Red, 2_400 + 900), 7);
}

#[test]
fn frost_dawn_still_grazes_under_owls() {
    let fields = Fields::new();
    let mut engine = bare();
    for _ in 0..300 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Dawn,
            Front::Frost,
            5,
            &fields.view(),
        );
    }
    assert!(engine.adults > 0);
    assert!(engine.grazing > 0);
    // Five owls overhead: full alert, head-ups logged.
    assert_eq!(engine.alert_permille, 1_000);
    assert!(engine.head_ups > 0);
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(DeerSpecies::from_roll(0), DeerSpecies::Red);
    assert_eq!(DeerSpecies::from_roll(20), DeerSpecies::Red);
    assert_eq!(DeerSpecies::from_roll(19), DeerSpecies::Roe);
    assert!(
        DeerSpecies::Red.company_points()
            > DeerSpecies::Roe.company_points()
    );
    assert!(
        DeerSpecies::Red.call_note()
            < DeerSpecies::Fallow.call_note()
    );
    for species in DeerSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.company_points() * 2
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
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.yearlings > 0);
    assert!(engine.fawns > 0);
    assert!(engine.hidden_fawns > 0);
    assert!(engine.habitat_cells > 0);
}

#[test]
fn bare_board_still_seeds_from_dense_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
    fields.moisture = vec![2; 40 * 20];
    fields.density = vec![2; 40 * 20];
    // Habitat everywhere is weak, but the dampest
    // flora still stands in for the grazing ground.
    fields.moisture[10 * 40 + 20] = 9;
    fields.density[10 * 40 + 20] = 9;
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(!engine.population.is_empty());
}

#[test]
fn hidden_fawn_rises_fawn_grows_yearling_joins() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), DeerSpecies::Roe, DeerStage::Hidden);
    engine.add(
        pt(24, 10),
        DeerSpecies::Roe,
        DeerStage::Fawn,
    );
    engine.add(
        pt(28, 10),
        DeerSpecies::Roe,
        DeerStage::Yearling,
    );
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(engine.born >= 1);
    assert!(engine.at_heel >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        DeerSpecies::Red,
        DeerStage::Yearling,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == DeerSpecies::Red)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            5,
            &fields.view(),
        ) {
            if let DeerEvent::Matured {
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
    assert_eq!(paid, DeerSpecies::Red.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn clear_dawn_herd_grazes() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(engine.grazing >= 4);
    assert!(engine.herds >= 1);
    assert!(engine.head_ups > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "herd");
}

#[test]
fn storm_day_beds_the_herd() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(engine.grazing > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert_eq!(engine.grazing, 0);
    assert_eq!(engine.display_state(), "bedded down");
    assert!(engine.beddings >= 1);
    assert!(engine.startled_count > 0);
}

#[test]
fn quiet_company_is_kept_and_paid() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == DeerStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            5,
            &fields.view(),
        );
        if engine.companies > 0 {
            break;
        }
    }
    assert!(engine.companies >= 1);
    assert!(engine.company_points > 0);
}

#[test]
fn sprinting_startles_adults_into_a_bound() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == DeerStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10));
    run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(engine.startles >= 1);
    assert!(engine.startled_up >= 1);
    assert!(engine.startled_count >= 1);
}

#[test]
fn grazing_lays_game_trails_that_fade_slowly() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(engine.trail_cells > 0);
    let trailed = engine.trail_cells;
    // Bedded by storm, no new trails are laid and
    // the trail fades away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert!(engine.trail_cells < trailed);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), DeerSpecies::Red, DeerStage::Adult);
    engine.add(
        pt(22, 10),
        DeerSpecies::Roe,
        DeerStage::Yearling,
    );
    engine.add(
        pt(24, 10),
        DeerSpecies::Roe,
        DeerStage::Fawn,
    );
    engine.add(pt(26, 10), DeerSpecies::Roe, DeerStage::Hidden);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('Ψ'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('Y'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('v'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('·'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(DeerSpecies::Red.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[^]"));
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
fn deterministic_same_cover_same_herd() {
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
    assert_eq!(a.head_ups, b.head_ups);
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
        game.update_deer();
    }
    assert!(game.deer.is_generated());
    assert!(!game.deer.population.is_empty());
    let view = game.deer.view;
    assert_eq!(game.toggle_deer_view(), !view);
    assert_eq!(game.toggle_deer_view(), view);
    assert!(game.deer.hud_label().contains("adult"));
}
