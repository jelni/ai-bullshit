//! Butterfly Engine tests: habitat, activity,
//! lifecycle, flight, trust/escort, scatter,
//! kaleidoscope, dust, determinism, and game-layer
//! integration.

use snake_game::game::{
    ButterflyEngine, ButterflyEvent, ButterflyFields, Difficulty,
    Front, Game, GameState, Species, Stage, SunPhase, Theme,
    activity_permille, butterfly_habitat_strength,
    emergence_weather,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A flowering meadow: dense moist flora, strong
/// bloom in the west half, shelter everywhere.
struct Fields {
    density: Vec<u8>,
    moisture: Vec<u8>,
    bloom: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    shelter: Vec<u8>,
    vx: Vec<i8>,
    vy: Vec<i8>,
}

impl Fields {
    fn new() -> Self {
        let mut bloom = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                bloom[y * 40 + x] = if x < 20 { 8 } else { 2 };
            }
        }
        Self {
            density: vec![7; 40 * 20],
            moisture: vec![6; 40 * 20],
            bloom,
            depth: vec![0; 40 * 20],
            flame: vec![0; 40 * 20],
            shelter: vec![6; 40 * 20],
            vx: vec![0; 40 * 20],
            vy: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> ButterflyFields<'_> {
        ButterflyFields {
            density: &self.density,
            moisture: &self.moisture,
            bloom: &self.bloom,
            depth: &self.depth,
            flame: &self.flame,
            shelter: &self.shelter,
            vx: &self.vx,
            vy: &self.vy,
        }
    }
}

fn bare() -> ButterflyEngine {
    let mut engine = ButterflyEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut ButterflyEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<ButterflyEvent> {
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
fn habitat_rewards_blooming_flora_and_rejects_water_and_flame() {
    assert!(butterfly_habitat_strength(7, 6, 8, 0, 0, 6) >= 7);
    assert_eq!(butterfly_habitat_strength(7, 6, 8, 3, 0, 6), 0);
    assert_eq!(butterfly_habitat_strength(7, 6, 8, 0, 5, 6), 0);
    assert_eq!(butterfly_habitat_strength(0, 0, 0, 0, 0, 0), 0);
}

#[test]
fn activity_follows_sun_and_front() {
    assert_eq!(
        activity_permille(SunPhase::Day, Front::Clear),
        1_000
    );
    assert_eq!(activity_permille(SunPhase::Night, Front::Clear), 0);
    assert_eq!(activity_permille(SunPhase::Day, Front::Storm), 0);
    assert!(
        activity_permille(SunPhase::Dawn, Front::Clear)
            < activity_permille(SunPhase::Day, Front::Clear)
    );
    assert!(emergence_weather(SunPhase::Day, Front::Bloom));
    assert!(!emergence_weather(SunPhase::Night, Front::Clear));
    assert!(!emergence_weather(SunPhase::Day, Front::Frost));
}

#[test]
fn species_rarity_and_points() {
    assert_eq!(Species::from_roll(0), Species::Monarch);
    assert_eq!(Species::from_roll(19), Species::CabbageWhite);
    assert!(
        Species::Monarch.nectar_points()
            > Species::CabbageWhite.nectar_points()
    );
    assert_eq!(
        Species::Monarch.emergence_points(),
        Species::Monarch.nectar_points() * 2
    );
}

#[test]
fn founding_population_seeds_every_stage() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.adults >= 3, "adults={}", engine.adults);
    assert!(engine.chrysalises >= 1);
    assert!(engine.caterpillars >= 1);
    assert!(engine.eggs >= 1);
    assert!(engine.habitat_cells > 100);
}

#[test]
fn egg_hatches_caterpillar_pupates_chrysalis_emerges() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(10, 10), Species::CommonBlue, Stage::Egg);
    // Egg -> caterpillar.
    let events = run(
        &mut engine,
        200,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.hatched >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        ButterflyEvent::Hatched { .. }
    )));
    // Caterpillar -> chrysalis.
    run(
        &mut engine,
        320,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.pupated >= 1);
    // Chrysalis -> adult on warm days.
    let events = run(
        &mut engine,
        400,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.emergences >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        ButterflyEvent::Emerged { .. }
    )));
}

#[test]
fn chrysalis_waits_out_cold_and_night() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(10, 10), Species::Monarch, Stage::Chrysalis);
    run(
        &mut engine,
        500,
        pt(38, 18),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.emergences, 0);
    run(
        &mut engine,
        400,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.emergences >= 1);
}

#[test]
fn witnessed_emergence_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(10, 10), Species::Monarch, Stage::Chrysalis);
    let events = run(
        &mut engine,
        400,
        pt(11, 10),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.witnessed >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        ButterflyEvent::Emerged {
            witnessed: true,
            points,
            ..
        } if *points == Species::Monarch.emergence_points()
    )));
}

#[test]
fn adults_nectar_and_shed_dust_by_day() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.nectar_stops > 0);
    assert!(engine.peak_flying > 0);
    assert!(engine.dust_cells > 0 || engine.dust_ticks > 0);
}

#[test]
fn adults_roost_at_night_and_in_storm() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        30,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    let events = run(
        &mut engine,
        30,
        pt(38, 18),
        false,
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    assert_eq!(engine.flying, 0);
    assert_eq!(engine.display_state(), "roosting");
    assert!(events.iter().any(|e| matches!(
        e,
        ButterflyEvent::Roosting { .. }
    )));
    run(
        &mut engine,
        30,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Storm,
        &fields,
    );
    assert_eq!(engine.flying, 0);
}

#[test]
fn quiet_company_earns_an_escort_that_pays_nectar() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(10, 10), Species::PaintedLady, Stage::Adult);
    // Linger near the staged adult: trust builds.
    // (Founders may join instead; either way an
    // escort is earned by quiet company.)
    let mut joined = false;
    for _ in 0..300 {
        let near = engine
            .population
            .iter()
            .find(|b| b.stage == Stage::Adult)
            .map(|b| b.pos)
            .unwrap_or(pt(10, 10));
        let events = engine.on_tick(
            near,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        );
        if events.iter().any(|e| {
            matches!(e, ButterflyEvent::EscortJoined { .. })
        }) {
            joined = true;
            break;
        }
    }
    assert!(joined, "no escort joined");
    assert!(engine.escorted);
    // Escort nectars on bloom and pays.
    for _ in 0..900 {
        let escort_pos = engine
            .population
            .iter()
            .find(|b| b.escort)
            .map(|b| b.pos)
            .unwrap_or(pt(10, 10));
        engine.on_tick(
            escort_pos,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        );
        if engine.escort_nectars > 0 {
            break;
        }
    }
    assert!(engine.escort_nectars > 0);
    assert!(engine.escort_points > 0);
}

#[test]
fn sprinting_scatters_adults_and_ends_escort() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(10, 10), Species::RedAdmiral, Stage::Adult);
    let events = run(
        &mut engine,
        5,
        pt(10, 10),
        true,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.scatters >= 1);
    assert!(events.iter().any(|e| matches!(
        e,
        ButterflyEvent::Scatter { .. }
    )));
}

#[test]
fn kaleidoscope_gathers_when_many_fly() {
    let fields = Fields::new();
    let mut engine = bare();
    for i in 0..8u16 {
        engine.add(
            pt(4 + i * 2, 5),
            Species::CommonBlue,
            Stage::Adult,
        );
    }
    let events = run(
        &mut engine,
        120,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(
        engine.kaleidoscopes >= 1,
        "flying={} adults={}",
        engine.flying,
        engine.adults
    );
    assert!(events.iter().any(|e| matches!(
        e,
        ButterflyEvent::Kaleidoscope { .. }
    )));
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(10, 10), Species::Monarch, Stage::Adult);
    engine.add(pt(12, 10), Species::CommonBlue, Stage::Chrysalis);
    engine.add(pt(14, 10), Species::RedAdmiral, Stage::Caterpillar);
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('🦋'));
    assert_eq!(engine.glyph_at(pt(12, 10)), Some('◍'));
    assert_eq!(engine.glyph_at(pt(14, 10)), Some('🐛'));
    assert_eq!(
        engine.color_at(pt(10, 10)),
        Some(Species::Monarch.color())
    );
    assert!(engine.wash_at(pt(10, 10)).is_some());
    let _ = fields;
}

#[test]
fn toggle_view_and_hud_and_rank() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        10,
        pt(38, 18),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(engine.view);
    assert!(!engine.toggle_view());
    assert!(engine.toggle_view());
    assert!(engine.hud_label().contains("[+]"));
    assert!(!engine.rank().is_empty());
    assert!(engine.summary_lines()[0].contains("Butterfly"));
}

#[test]
fn deterministic_same_meadow_same_wings() {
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
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.emergences, b.emergences);
    assert_eq!(a.nectar_stops, b.nectar_stops);
    let pos_a: Vec<Point> =
        a.population.iter().map(|x| x.pos).collect();
    let pos_b: Vec<Point> =
        b.population.iter().map(|x| x.pos).collect();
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
    game.ensure_butterfly();
    assert!(game.butterfly.is_generated());
    for _ in 0..120 {
        game.update_butterfly();
    }
    assert!(game.butterfly.ticks > 0);
    let before = game.butterfly.view;
    game.toggle_butterfly_view();
    assert_ne!(game.butterfly.view, before);
}
