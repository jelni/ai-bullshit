//! Dragonfly Engine tests: habitat, flight activity,
//! lifecycle, patrol joins, draft, scatter, grounding,
//! wakes, determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, DragonflyEngine, DragonflyEvent, DragonflyFields,
    DragonflySpecies, DragonflyStage, Game, GameState, SunPhase, Theme,
    dragonfly_flight_permille, dragonfly_habitat_strength,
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

    fn view(&self) -> DragonflyFields<'_> {
        DragonflyFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            bloom: &self.bloom,
            flame: &self.flame,
        }
    }
}

fn bare() -> DragonflyEngine {
    let mut engine = DragonflyEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut DragonflyEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<DragonflyEvent> {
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
fn habitat_rewards_patrol_ground_and_rejects_flame_and_dry() {
    // Shallow water, damp and vegetated: home.
    assert!(dragonfly_habitat_strength(2, 2, 7, 6, 0) >= 6);
    // Dry bank beside water still scores.
    assert!(dragonfly_habitat_strength(0, 2, 7, 6, 0) >= 4);
    // Dry ground far from water: poor.
    assert!(dragonfly_habitat_strength(0, 0, 1, 1, 0) <= 1);
    // Flame is never home.
    assert_eq!(dragonfly_habitat_strength(2, 2, 7, 6, 3), 0);
    // Deep water is worse than the shallows.
    assert!(
        dragonfly_habitat_strength(2, 2, 7, 6, 0)
            > dragonfly_habitat_strength(9, 9, 7, 6, 0)
    );
}

#[test]
fn flight_follows_sun_and_front() {
    assert_eq!(
        dragonfly_flight_permille(SunPhase::Day, Front::Clear),
        1_000
    );
    assert!(
        dragonfly_flight_permille(SunPhase::Day, Front::Clear)
            > dragonfly_flight_permille(SunPhase::Night, Front::Clear)
    );
    assert_eq!(
        dragonfly_flight_permille(SunPhase::Day, Front::Frost),
        0
    );
    assert_eq!(
        dragonfly_flight_permille(SunPhase::Day, Front::Storm),
        0
    );
    assert!(
        dragonfly_flight_permille(SunPhase::Day, Front::Clear)
            > dragonfly_flight_permille(SunPhase::Day, Front::Rain)
    );
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(DragonflySpecies::from_roll(0), DragonflySpecies::GoldenRinged);
    assert_eq!(
        DragonflySpecies::from_roll(19),
        DragonflySpecies::CommonDarter
    );
    // The golden-ringed whines highest and pays most.
    assert!(
        DragonflySpecies::GoldenRinged.wing_note()
            > DragonflySpecies::Emperor.wing_note()
    );
    assert!(
        DragonflySpecies::GoldenRinged.draft_points()
            > DragonflySpecies::CommonDarter.draft_points()
    );
    assert_eq!(
        DragonflySpecies::GoldenRinged.mature_points(),
        DragonflySpecies::GoldenRinged.draft_points() * 2
    );
    for species in DragonflySpecies::ALL {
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
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.adults > 0, "adults seeded");
    assert!(engine.emergents > 0, "emergents seeded");
    assert!(engine.nymphs > 0, "nymphs seeded");
    assert!(engine.eggs > 0, "eggs seeded");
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
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.adults > 0);
}

#[test]
fn egg_hatches_nymph_climbs_out_emergent_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(8, 10), DragonflySpecies::CommonDarter, DragonflyStage::Egg);
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.hatched > 0, "egg hatched");
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.climbed_out > 0, "nymph climbed out");
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.matured > 0, "emergent matured");
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        DragonflySpecies::GoldenRinged,
        DragonflyStage::Emergent,
    );
    let mut events = Vec::new();
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|f| f.species == DragonflySpecies::GoldenRinged)
            .map(|f| f.pos)
            .unwrap_or(pt(16, 10));
        events.extend(engine.on_tick(
            near,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        ));
        if engine.witnessed > 0 {
            break;
        }
    }
    assert!(engine.witnessed > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        DragonflyEvent::Matured {
            witnessed: true,
            points,
            ..
        } if *points > 0
    )));
}

#[test]
fn warm_day_patrol_flies_and_joins() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.flights > 0, "adults flew");
    assert!(engine.joins > 0, "neighbours joined");
    assert!(engine.peak_hawking >= 2);
}

#[test]
fn frost_and_night_ground_the_patrol() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.flights > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.display_state(), "grounded");
}

#[test]
fn quiet_company_rides_a_draft_that_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    let mut events = Vec::new();
    for _ in 0..1_500 {
        let near = engine
            .population
            .iter()
            .find(|f| f.stage == DragonflyStage::Adult)
            .map(|f| f.pos)
            .unwrap_or(pt(39, 19));
        events.extend(engine.on_tick(
            near,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        ));
        if engine.drafts > 0 {
            break;
        }
    }
    assert!(engine.drafts > 0, "draft completed");
    assert!(engine.draft_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        DragonflyEvent::Draft { points, .. } if *points > 0
    )));
}

#[test]
fn sprinting_scatters_adults_to_perches() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    let adult = engine
        .population
        .iter()
        .find(|f| f.stage == DragonflyStage::Adult)
        .map(|f| f.pos)
        .expect("an adult");
    let events = run(
        &mut engine,
        5,
        adult,
        true,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.flushes > 0);
    assert!(engine.flushed > 0);
    assert!(engine.perched > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, DragonflyEvent::Flush { .. }))
    );
}

#[test]
fn scatters_ring_wakes_that_spread_and_fade() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    let adult = engine
        .population
        .iter()
        .find(|f| f.stage == DragonflyStage::Adult)
        .map(|f| f.pos)
        .expect("an adult");
    run(
        &mut engine,
        3,
        adult,
        true,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.wake_cells > 0, "wakes on the water");
    let peak = engine.wake_cells;
    run(
        &mut engine,
        200,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert!(engine.wake_cells <= peak);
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
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    let adult = engine
        .population
        .iter()
        .find(|f| f.stage == DragonflyStage::Adult)
        .map(|f| f.pos)
        .expect("an adult");
    assert_eq!(engine.glyph_at(adult), Some('⋈'));
    assert!(engine.color_at(adult).is_some());
    assert!(engine.wash_at(adult).is_some());
    assert!(engine.hud_label().contains("⋈"));
    assert!(engine.hud_label().contains("[)]"));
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
fn deterministic_same_pond_same_patrol() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        800,
        pt(20, 10),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    run(
        &mut b,
        800,
        pt(20, 10),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert_eq!(a.flights, b.flights);
    assert_eq!(a.joins, b.joins);
    assert_eq!(a.drafts, b.drafts);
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
    game.ensure_dragonfly();
    assert!(game.dragonfly.is_generated());
    for _ in 0..120 {
        game.update_dragonfly();
    }
    assert!(game.dragonfly.ticks > 0);
    let before = game.dragonfly.view;
    game.toggle_dragonfly_view();
    assert_ne!(game.dragonfly.view, before);
}
