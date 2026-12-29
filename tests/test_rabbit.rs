//! Rabbit Engine tests: habitat, crepuscular
//! activity, lifecycle, colony, stillness, bolt,
//! underground, thump-and-freeze alarm by foxes
//! hunting, binkies, cropped lawns, ears,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, RabbitEngine,
    RabbitEvent, RabbitFields, RabbitSpecies, RabbitStage,
    SunPhase, Theme, rabbit_activity_permille,
    rabbit_alarm_permille, rabbit_danger_foxes,
    rabbit_ear_span, rabbit_habitat_strength,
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

    fn view(&self) -> RabbitFields<'_> {
        RabbitFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> RabbitEngine {
    let mut engine = RabbitEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut RabbitEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    foxes_hunting: i32,
    fields: &Fields,
) -> Vec<RabbitEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            foxes_hunting,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_short_turf_and_rejects_water_flame_sodden() {
    // Dry short turf: home.
    assert!(rabbit_habitat_strength(0, 4, 4, 0) >= 6);
    // Sodden ground holds no warren.
    assert!(
        rabbit_habitat_strength(0, 4, 4, 0)
            > rabbit_habitat_strength(0, 9, 4, 0)
    );
    // Shallow edge is worse than dry soil.
    assert!(
        rabbit_habitat_strength(0, 4, 4, 0)
            > rabbit_habitat_strength(1, 4, 4, 0)
    );
    // Open water is never home.
    assert_eq!(rabbit_habitat_strength(3, 4, 4, 0), 0);
    // Flame is never home.
    assert_eq!(rabbit_habitat_strength(0, 4, 4, 3), 0);
    // Bare sodden ground: poor.
    assert!(rabbit_habitat_strength(0, 9, 1, 0) <= 2);
}

#[test]
fn activity_is_crepuscular_and_rests_at_midday() {
    // Clear dawn: the full colony out grazing.
    assert_eq!(
        rabbit_activity_permille(SunPhase::Dawn, Front::Clear),
        1_000
    );
    // Dusk just as strong; midday rests; night wary.
    assert_eq!(
        rabbit_activity_permille(SunPhase::Dusk, Front::Clear),
        1_000
    );
    assert!(
        rabbit_activity_permille(SunPhase::Dusk, Front::Clear)
            > rabbit_activity_permille(SunPhase::Day, Front::Clear)
    );
    assert!(
        rabbit_activity_permille(SunPhase::Day, Front::Clear)
            > rabbit_activity_permille(SunPhase::Night, Front::Clear)
    );
    // Storm sends everyone underground, even at dawn.
    assert!(
        rabbit_activity_permille(SunPhase::Dawn, Front::Storm)
            < 300
    );
    // Heatwave keeps the colony in.
    assert!(
        rabbit_activity_permille(SunPhase::Dawn, Front::Heatwave)
            < rabbit_activity_permille(SunPhase::Dawn, Front::Clear)
    );
    // Bloom brings everyone out.
    assert_eq!(
        rabbit_activity_permille(SunPhase::Dawn, Front::Bloom),
        1_000
    );
}

#[test]
fn alarm_sharpens_with_foxes_hunting() {
    // No foxes: a binky hour.
    assert_eq!(rabbit_alarm_permille(0), 0);
    assert_eq!(rabbit_alarm_permille(-3), 0);
    // Foxes hunting: feet ready to thump.
    assert_eq!(rabbit_alarm_permille(3), 480);
    assert_eq!(rabbit_alarm_permille(6), 960);
    // And it caps rather than panicking.
    assert_eq!(rabbit_alarm_permille(99), 960);
    // The HUD reports whole hunting foxes.
    assert_eq!(rabbit_danger_foxes(5), 5);
    assert_eq!(rabbit_danger_foxes(-2), 0);
}

#[test]
fn ears_grow_to_the_species_span() {
    // A young adult's ears are still growing.
    assert_eq!(rabbit_ear_span(RabbitSpecies::Marsh, 0), 0);
    assert!(
        rabbit_ear_span(RabbitSpecies::Marsh, 450)
            < rabbit_ear_span(RabbitSpecies::Marsh, 900)
    );
    // Full span, species by species.
    assert_eq!(rabbit_ear_span(RabbitSpecies::Marsh, 900), 7);
    assert_eq!(rabbit_ear_span(RabbitSpecies::Cottontail, 900), 5);
    assert_eq!(rabbit_ear_span(RabbitSpecies::Pygmy, 900), 3);
    // And they stay there, listening.
    assert_eq!(rabbit_ear_span(RabbitSpecies::Marsh, 4_000), 7);
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(
        RabbitSpecies::from_roll(0),
        RabbitSpecies::Volcano
    );
    assert_eq!(
        RabbitSpecies::from_roll(20),
        RabbitSpecies::Volcano
    );
    assert_eq!(
        RabbitSpecies::from_roll(19),
        RabbitSpecies::Cottontail
    );
    assert!(
        RabbitSpecies::Volcano.stillness_points()
            > RabbitSpecies::Cottontail.stillness_points()
    );
    assert!(
        RabbitSpecies::Volcano.thump_note()
            > RabbitSpecies::Marsh.thump_note()
    );
    for species in RabbitSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.stillness_points() * 2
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
        0,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.youngsters > 0);
    assert!(engine.kits > 0);
    assert!(engine.warren_kits > 0);
    assert!(engine.habitat_cells > 0);
}

#[test]
fn bare_board_still_seeds_from_dense_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
    fields.moisture = vec![2; 40 * 20];
    fields.density = vec![2; 40 * 20];
    // Habitat everywhere is weak, but the dampest
    // flora still stands in for the grazing turf.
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
        0,
        &fields,
    );
    assert!(!engine.population.is_empty());
}

#[test]
fn warren_kit_emerges_kit_disperses_youngster_joins() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        RabbitSpecies::Cottontail,
        RabbitStage::Warren,
    );
    engine.add(
        pt(24, 10),
        RabbitSpecies::Cottontail,
        RabbitStage::Kit,
    );
    engine.add(
        pt(28, 10),
        RabbitSpecies::Cottontail,
        RabbitStage::Youngster,
    );
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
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
        RabbitSpecies::Volcano,
        RabbitStage::Youngster,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == RabbitSpecies::Volcano)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields.view(),
        ) {
            if let RabbitEvent::Matured {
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
    assert_eq!(paid, RabbitSpecies::Volcano.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn clear_dawn_colony_grazes() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
        &fields,
    );
    assert!(engine.grazing >= 5);
    assert!(engine.colonies >= 1);
    assert!(engine.nibbles > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "colony out");
}

#[test]
fn storm_day_sends_the_colony_underground() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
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
        0,
        &fields,
    );
    assert_eq!(engine.grazing, 0);
    assert_eq!(engine.display_state(), "underground");
    assert!(engine.undergrounds >= 1);
    assert!(engine.bolted_count > 0);
}

#[test]
fn foxes_hunting_make_thumps_and_freezes() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::Clear,
        6,
        &fields,
    );
    // A full skulk hunting: keenest alarm, thumps
    // logged, neighbours frozen by them.
    assert_eq!(engine.alarm_permille, 960);
    assert!(engine.thumps > 0);
    assert!(engine.freezes > 0);
}

#[test]
fn no_foxes_kind_hour_binkies() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
        &fields,
    );
    assert_eq!(engine.alarm_permille, 0);
    assert_eq!(engine.thumps, 0);
    assert!(engine.binkies > 0);
}

#[test]
fn quiet_stillness_is_allowed_and_paid() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
        &fields,
    );
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == RabbitStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields.view(),
        );
        if engine.stillnesses > 0 {
            break;
        }
    }
    assert!(engine.stillnesses >= 1);
    assert!(engine.stillness_points > 0);
}

#[test]
fn sprinting_bolts_adults_for_the_warren() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RabbitStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10));
    run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Dawn,
        Front::Clear,
        0,
        &fields,
    );
    assert!(engine.bolts >= 1);
    assert!(engine.bolted_up >= 1);
    assert!(engine.bolted_count >= 1);
}

#[test]
fn grazing_crops_lawns_that_fade_slowly() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        0,
        &fields,
    );
    assert!(engine.nibbles > 0);
    assert!(engine.lawn_cells > 0);
    let lawned = engine.lawn_cells;
    // Underground by storm, no new lawn is cropped
    // and the lawns fade away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        0,
        &fields,
    );
    assert!(engine.lawn_cells < lawned);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        RabbitSpecies::Volcano,
        RabbitStage::Adult,
    );
    engine.add(
        pt(22, 10),
        RabbitSpecies::Cottontail,
        RabbitStage::Youngster,
    );
    engine.add(
        pt(24, 10),
        RabbitSpecies::Cottontail,
        RabbitStage::Kit,
    );
    engine.add(
        pt(26, 10),
        RabbitSpecies::Cottontail,
        RabbitStage::Warren,
    );
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Storm,
        0,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('R'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('r'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('o'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('○'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(RabbitSpecies::Volcano.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[&]"));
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
fn deterministic_same_turf_same_colony() {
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
        4,
        &fields,
    );
    run(
        &mut b,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        4,
        &fields,
    );
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.thumps, b.thumps);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.lawn, b.lawn);
    assert_eq!(a.nibbles, b.nibbles);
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
        game.update_rabbit();
    }
    assert!(game.rabbit.is_generated());
    assert!(!game.rabbit.population.is_empty());
    let view = game.rabbit.view;
    assert_eq!(game.toggle_rabbit_view(), !view);
    assert_eq!(game.toggle_rabbit_view(), view);
    assert!(game.rabbit.hud_label().contains("adult"));
}
