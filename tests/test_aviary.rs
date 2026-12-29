//! Aviary Engine tests: founder roosts, flock
//! composition, fruit and seed foraging, digestion
//! and seed dispersal, alarm flushes and concealment,
//! the concealed catch, dawn chorus, dusk roost,
//! the night owl, murmuration, grounded weather,
//! flame eating roosts, fledging, determinism, and
//! game-layer integration.

use snake_game::game::{
    AviaryEngine, AviaryEvent, AviaryFields, BirdKind,
    BirdState, Difficulty, Front, Game, GameState,
    SunPhase, Theme, birds_fly,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Bare board, nothing seeded yet.
fn bare() -> AviaryEngine {
    let mut flock = AviaryEngine::default();
    flock.reset(7, 40, 20);
    flock.ensure(7, 40, 20);
    flock
}

/// Landscape fields for a staged flock. Kind 4 is
/// canopy (roosts), 3 brush, 1 grass.
struct Fields {
    density: Vec<u8>,
    kind: Vec<u8>,
    moisture: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    smoke: Vec<u8>,
    wind_vx: Vec<i8>,
    wind_vy: Vec<i8>,
    fruit: Vec<u8>,
}

impl Fields {
    fn new(density: u8, kind: u8, moisture: u8) -> Self {
        Self {
            density: vec![density; 40 * 20],
            kind: vec![kind; 40 * 20],
            moisture: vec![moisture; 40 * 20],
            depth: vec![0; 40 * 20],
            flame: vec![0; 40 * 20],
            smoke: vec![0; 40 * 20],
            wind_vx: vec![0; 40 * 20],
            wind_vy: vec![0; 40 * 20],
            fruit: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> AviaryFields<'_> {
        AviaryFields {
            density: &self.density,
            kind: &self.kind,
            moisture: &self.moisture,
            depth: &self.depth,
            flame: &self.flame,
            smoke: &self.smoke,
            wind_vx: &self.wind_vx,
            wind_vy: &self.wind_vy,
            fruit: &self.fruit,
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "test driver mirrors the tick signature"
)]
fn run(
    flock: &mut AviaryEngine,
    ticks: u64,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
    head: Point,
    concealed: bool,
    prey: Option<Point>,
) -> Vec<AviaryEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(flock.on_tick(
            head,
            concealed,
            phase,
            front,
            prey,
            &fields.view(),
        ));
    }
    events
}

fn day(
    flock: &mut AviaryEngine,
    ticks: u64,
    front: Front,
    fields: &Fields,
) -> Vec<AviaryEvent> {
    run(
        flock,
        ticks,
        SunPhase::Day,
        front,
        fields,
        pt(39, 19),
        false,
        None,
    )
}

#[test]
fn weather_grounds_the_flock() {
    assert!(birds_fly(Front::Clear));
    assert!(birds_fly(Front::Bloom));
    assert!(birds_fly(Front::Gale));
    assert!(birds_fly(Front::LeafFall));
    assert!(!birds_fly(Front::Rain));
    assert!(!birds_fly(Front::Storm));
    assert!(!birds_fly(Front::Snowfall));
    assert!(!birds_fly(Front::Frost));
}

#[test]
fn species_have_diets_and_nerve() {
    assert!(BirdKind::Finch.eats_seed());
    assert!(!BirdKind::Finch.eats_fruit());
    assert!(BirdKind::Songbird.eats_fruit());
    assert!(BirdKind::Crow.eats_fruit());
    assert!(BirdKind::Crow.eats_seed());
    assert!(BirdKind::Owl.nocturnal());
    assert!(
        BirdKind::Finch.flush_radius()
            > BirdKind::Crow.flush_radius()
    );
}

#[test]
fn founder_roosts_raise_a_flock_with_an_owl() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    assert!(flock.roost_count() >= 1);
    assert!(flock.birds.len() >= 6);
    assert!(
        flock
            .birds
            .iter()
            .any(|bird| bird.kind == BirdKind::Owl)
    );
    assert!(
        flock
            .birds
            .iter()
            .any(|bird| bird.kind == BirdKind::Crow)
    );
}

#[test]
fn barren_board_still_gets_a_fallback_roost() {
    // Thin grass everywhere: no canopy, but the best
    // vegetated site still raises a flock.
    let fields = Fields::new(5, 1, 4);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    assert_eq!(flock.roost_count(), 1);
    assert!(!flock.birds.is_empty());
}

#[test]
fn birds_forage_fruit_and_seed_heads() {
    let mut fields = Fields::new(8, 3, 5);
    fields.fruit = vec![8; 40 * 20];
    let mut flock = bare();
    let events = day(&mut flock, 3000, Front::Clear, &fields);
    assert!(flock.meals > 0, "meals={}", flock.meals);
    assert!(
        flock.fruit_eaten > 0,
        "fruit_eaten={}",
        flock.fruit_eaten
    );
    assert!(
        flock.seed_meals > 0,
        "seed_meals={}",
        flock.seed_meals
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::FruitEaten { .. }))
    );
}

#[test]
fn digested_seed_is_dropped() {
    let mut fields = Fields::new(8, 3, 5);
    fields.fruit = vec![8; 40 * 20];
    // Sparse damp ground in the south for drops.
    for idx in 40 * 14..40 * 20 {
        fields.density[idx] = 1;
        fields.moisture[idx] = 5;
    }
    let mut flock = bare();
    let events = day(&mut flock, 6000, Front::Clear, &fields);
    assert!(
        flock.seeds_dropped > 0,
        "seeds_dropped={}",
        flock.seeds_dropped
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::SeedDropped { .. }))
    );
}

#[test]
fn close_head_flushes_and_alarms() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    // Park a finch in the open and walk at it.
    flock.birds[0].pos = pt(20, 10);
    flock.birds[0].state = BirdState::Perched;
    flock.birds[0].kind = BirdKind::Finch;
    let events = run(
        &mut flock,
        1,
        SunPhase::Day,
        Front::Clear,
        &fields,
        pt(22, 10),
        false,
        None,
    );
    assert_eq!(flock.birds[0].state, BirdState::Flushed);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::Alarm { .. }))
    );
    assert_eq!(flock.alarms, 1);
}

#[test]
fn concealment_gets_the_snake_closer() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    flock.birds[0].pos = pt(20, 10);
    flock.birds[0].state = BirdState::Perched;
    flock.birds[0].kind = BirdKind::Finch;
    // Three cells out: an open snake flushes a finch,
    // a concealed one does not.
    run(
        &mut flock,
        1,
        SunPhase::Day,
        Front::Clear,
        &fields,
        pt(23, 10),
        true,
        None,
    );
    assert_eq!(flock.birds[0].state, BirdState::Perched);
    run(
        &mut flock,
        1,
        SunPhase::Day,
        Front::Clear,
        &fields,
        pt(23, 10),
        false,
        None,
    );
    assert_eq!(flock.birds[0].state, BirdState::Flushed);
}

#[test]
fn concealed_head_catches_the_bird_it_reaches() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let before = flock.birds.len();
    flock.birds[0].pos = pt(20, 10);
    flock.birds[0].state = BirdState::Foraging;
    let events = run(
        &mut flock,
        1,
        SunPhase::Day,
        Front::Clear,
        &fields,
        pt(20, 10),
        true,
        None,
    );
    assert_eq!(flock.birds.len(), before - 1);
    assert_eq!(flock.caught, 1);
    assert!(flock.catch_points > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::Caught { .. }))
    );
}

#[test]
fn dawn_chorus_and_dusk_roost() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let events = run(
        &mut flock,
        2,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
        pt(39, 19),
        false,
        None,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::Chorus { .. }))
    );
    assert_eq!(flock.choruses, 1);
    let events = run(
        &mut flock,
        2,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
        pt(39, 19),
        false,
        None,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::RoostReturn { .. }))
    );
}

#[test]
fn owl_hunts_at_night() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let events = run(
        &mut flock,
        600,
        SunPhase::Night,
        Front::Clear,
        &fields,
        pt(39, 19),
        false,
        Some(pt(30, 10)),
    );
    assert!(
        flock.owl_strikes >= 1,
        "owl_strikes={}",
        flock.owl_strikes
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::OwlStrike { .. }))
    );
}

#[test]
fn leaf_fall_gathers_a_murmuration() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let events = day(&mut flock, 200, Front::LeafFall, &fields);
    assert!(flock.murmuring);
    assert_eq!(flock.murmurations, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::Murmuration { .. }))
    );
    assert!(flock.peak_flying > 0);
}

#[test]
fn rain_grounds_foraging() {
    let mut fields = Fields::new(8, 3, 5);
    fields.fruit = vec![8; 40 * 20];
    let mut flock = bare();
    day(&mut flock, 600, Front::Clear, &fields);
    day(&mut flock, 600, Front::Rain, &fields);
    let meals = flock.meals;
    day(&mut flock, 600, Front::Rain, &fields);
    assert_eq!(flock.meals, meals);
    assert!(flock.grounded_steps > 0);
}

#[test]
fn flame_eats_a_roost_and_the_flock_relocates() {
    let mut fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let home = flock.birds[0].home;
    let idx = usize::from(home.y) * 40 + usize::from(home.x);
    fields.flame[idx] = 6;
    let events = day(&mut flock, 2, Front::Clear, &fields);
    assert_eq!(flock.nest_at(home), 0);
    assert_eq!(flock.roosts_burned, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::RoostBurned { .. }))
    );
}

#[test]
fn strong_nest_fledges_under_a_bloom_front() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let home = flock.birds[0].home;
    let idx = usize::from(home.y) * 40 + usize::from(home.x);
    flock.nest[idx] = 9;
    let before = flock.birds.len();
    let events = run(
        &mut flock,
        2,
        SunPhase::Dawn,
        Front::Bloom,
        &fields,
        pt(39, 19),
        false,
        None,
    );
    assert_eq!(flock.birds.len(), before + 1);
    assert_eq!(flock.fledged, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AviaryEvent::Fledged { .. }))
    );
}

#[test]
fn glyphs_and_hud_read_the_flock() {
    let fields = Fields::new(8, 4, 5);
    let mut flock = bare();
    day(&mut flock, 4, Front::Clear, &fields);
    let home = flock.birds[0].home;
    assert!(flock.glyph_at(home).is_some());
    assert!(flock.color_at(home).is_some());
    assert!(flock.wash_at(home).is_some());
    assert!(flock.hud_label().contains("flock"));
    assert!(!flock.summary_lines().is_empty());
    assert!(!flock.flock_state().is_empty());
}

#[test]
fn same_meadow_same_flock() {
    let mut fields = Fields::new(8, 3, 5);
    fields.fruit = vec![8; 40 * 20];
    let mut a = bare();
    let mut b = bare();
    day(&mut a, 1500, Front::Clear, &fields);
    day(&mut b, 1500, Front::Clear, &fields);
    assert_eq!(a.meals, b.meals);
    assert_eq!(a.seeds_dropped, b.seeds_dropped);
    assert_eq!(
        a.birds.iter().map(|bird| bird.pos).collect::<Vec<_>>(),
        b.birds.iter().map(|bird| bird.pos).collect::<Vec<_>>()
    );
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut flock = bare();
    assert!(flock.view);
    assert!(!flock.toggle_view());
    assert!(flock.toggle_view());
    assert_eq!(flock.toggles, 2);
}

#[test]
fn game_layer_flies_the_flock() {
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
    game.auto_pilot = true;
    for _ in 0..600 {
        if game.state == GameState::Playing {
            game.update();
        } else {
            break;
        }
    }
    assert!(game.aviary.ticks > 0);
    assert!(game.aviary.is_generated());
    assert!(!game.aviary.birds.is_empty());
    assert!(!game.aviary.hud_label().is_empty());
    let view = game.toggle_aviary_view();
    assert!(!view);
    assert!(game.toggle_aviary_view());
}
