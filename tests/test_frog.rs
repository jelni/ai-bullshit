//! Frog Engine tests: habitat, chorus activity,
//! lifecycle, call-and-answer, duet, plop, silence,
//! ripples, determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, FrogEngine, FrogEvent, FrogFields,
    FrogSpecies, FrogStage, Game, GameState, SunPhase, Theme,
    frog_chorus_permille, frog_habitat_strength,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A pond: shallows in the west, a damp bank, dry
/// meadow beyond, bloom everywhere.
struct Fields {
    depth: Vec<u8>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    bloom: Vec<u8>,
    flame: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        let mut depth = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                depth[y * 40 + x] = if x < 14 {
                    2
                } else if x < 17 {
                    1
                } else {
                    0
                };
            }
        }
        Self {
            depth,
            density: vec![6; 40 * 20],
            moisture: vec![7; 40 * 20],
            bloom: vec![6; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> FrogFields<'_> {
        FrogFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            bloom: &self.bloom,
            flame: &self.flame,
        }
    }
}

fn bare() -> FrogEngine {
    let mut engine = FrogEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut FrogEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<FrogEvent> {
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
fn habitat_rewards_shore_and_rejects_flame_and_dry() {
    // Shallow water, damp and vegetated: home.
    assert!(frog_habitat_strength(2, 2, 7, 6, 0) >= 6);
    // Dry bank beside water still scores.
    assert!(frog_habitat_strength(0, 2, 7, 6, 0) >= 4);
    // Dry ground far from water: poor.
    assert!(frog_habitat_strength(0, 0, 1, 1, 0) <= 1);
    // Flame is never home.
    assert_eq!(frog_habitat_strength(2, 2, 7, 6, 3), 0);
    // Deep water is worse than the shallows.
    assert!(
        frog_habitat_strength(2, 2, 7, 6, 0)
            > frog_habitat_strength(9, 9, 7, 6, 0)
    );
}

#[test]
fn chorus_follows_sun_and_front() {
    assert_eq!(
        frog_chorus_permille(SunPhase::Night, Front::Rain),
        1_000
    );
    assert!(
        frog_chorus_permille(SunPhase::Dusk, Front::Clear)
            > frog_chorus_permille(SunPhase::Day, Front::Clear)
    );
    assert_eq!(
        frog_chorus_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert_eq!(
        frog_chorus_permille(SunPhase::Night, Front::Storm),
        0
    );
    assert!(
        frog_chorus_permille(SunPhase::Night, Front::Rain)
            > frog_chorus_permille(SunPhase::Night, Front::Gale)
    );
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(FrogSpecies::from_roll(0), FrogSpecies::MarshFrog);
    assert_eq!(
        FrogSpecies::from_roll(19),
        FrogSpecies::CommonFrog
    );
    // The marsh frog booms lowest and pays most.
    assert!(
        FrogSpecies::MarshFrog.call_note()
            < FrogSpecies::TreeFrog.call_note()
    );
    assert!(
        FrogSpecies::MarshFrog.duet_points()
            > FrogSpecies::CommonFrog.duet_points()
    );
    assert_eq!(
        FrogSpecies::MarshFrog.mature_points(),
        FrogSpecies::MarshFrog.duet_points() * 2
    );
    for species in FrogSpecies::ALL {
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
    assert!(engine.adults > 0, "adults seeded");
    assert!(engine.froglets > 0, "froglets seeded");
    assert!(engine.tadpoles > 0, "tadpoles seeded");
    assert!(engine.spawn > 0, "spawn seeded");
    assert!(engine.habitat_cells > 0);
}

#[test]
fn dry_board_still_seeds_from_damp_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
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
}

#[test]
fn spawn_hatches_tadpole_legs_froglet_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(8, 10), FrogSpecies::CommonFrog, FrogStage::Spawn);
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.hatched > 0, "spawn hatched");
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.legged > 0, "tadpole grew legs");
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.matured > 0, "froglet matured");
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        FrogSpecies::MarshFrog,
        FrogStage::Froglet,
    );
    let mut events = Vec::new();
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|f| f.species == FrogSpecies::MarshFrog)
            .map(|f| f.pos)
            .unwrap_or(pt(16, 10));
        events.extend(engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields.view(),
        ));
        if engine.witnessed > 0 {
            break;
        }
    }
    assert!(engine.witnessed > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        FrogEvent::Matured {
            witnessed: true,
            points,
            ..
        } if *points > 0
    )));
}

#[test]
fn rainy_night_chorus_calls_and_answers() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.calls > 0, "adults called");
    assert!(engine.answers > 0, "neighbours answered");
    assert!(engine.peak_calling >= 2);
}

#[test]
fn frost_and_day_silence_the_pond() {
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
    assert!(engine.calls > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.calling, 0);
    assert_eq!(engine.display_state(), "silent");
}

#[test]
fn quiet_company_completes_a_duet_that_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    let mut events = Vec::new();
    for _ in 0..1_500 {
        let near = engine
            .population
            .iter()
            .find(|f| f.stage == FrogStage::Adult)
            .map(|f| f.pos)
            .unwrap_or(pt(39, 19));
        events.extend(engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields.view(),
        ));
        if engine.duets > 0 {
            break;
        }
    }
    assert!(engine.duets > 0, "duet completed");
    assert!(engine.duet_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        FrogEvent::Duet { points, .. } if *points > 0
    )));
}

#[test]
fn sprinting_plops_adults_into_hiding() {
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
    let adult = engine
        .population
        .iter()
        .find(|f| f.stage == FrogStage::Adult)
        .map(|f| f.pos)
        .expect("an adult");
    let events = run(
        &mut engine,
        5,
        adult,
        true,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.plops > 0);
    assert!(engine.plopped > 0);
    assert!(engine.hidden > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, FrogEvent::Plop { .. }))
    );
}

#[test]
fn plops_ring_ripples_that_spread_and_fade() {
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
    let adult = engine
        .population
        .iter()
        .find(|f| f.stage == FrogStage::Adult)
        .map(|f| f.pos)
        .expect("an adult");
    run(
        &mut engine,
        3,
        adult,
        true,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert!(engine.ripple_cells > 0, "rings on the water");
    let peak = engine.ripple_cells;
    run(
        &mut engine,
        200,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert!(engine.ripple_cells <= peak);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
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
    let adult = engine
        .population
        .iter()
        .find(|f| f.stage == FrogStage::Adult)
        .map(|f| f.pos)
        .expect("an adult");
    assert_eq!(engine.glyph_at(adult), Some('🐸'));
    assert!(engine.color_at(adult).is_some());
    assert!(engine.wash_at(adult).is_some());
    assert!(engine.hud_label().contains("🐸"));
    assert!(engine.hud_label().contains("[(]"));
    assert!(!engine.summary_lines().is_empty());
    assert!(!engine.rank().is_empty());
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view, "overlay choice survives reset");
    assert!(engine.toggle_view());
}

#[test]
fn deterministic_same_pond_same_song() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        800,
        pt(20, 10),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    run(
        &mut b,
        800,
        pt(20, 10),
        false,
        SunPhase::Night,
        Front::Rain,
        &fields,
    );
    assert_eq!(a.calls, b.calls);
    assert_eq!(a.answers, b.answers);
    assert_eq!(a.duets, b.duets);
    let pos_a: Vec<Point> =
        a.population.iter().map(|f| f.pos).collect();
    let pos_b: Vec<Point> =
        b.population.iter().map(|f| f.pos).collect();
    assert_eq!(pos_a, pos_b);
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
    game.ensure_frog();
    assert!(game.frog.is_generated());
    for _ in 0..120 {
        game.update_frog();
    }
    assert!(game.frog.ticks > 0);
    let before = game.frog.view;
    game.toggle_frog_view();
    assert_ne!(game.frog.view, before);
}
