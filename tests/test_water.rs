//! Water Engine tests: flow-accumulation drainage over the
//! heightmap, currents and surge, springs, flood/drought/
//! freeze, prey deep-water avoidance, scent washing, and
//! game-layer integration.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, Difficulty, Game,
    GameState, HuntEngine, MAX_DEPTH, ScentChannel, ScentEngine,
    TerrainEngine, Theme, WaterEngine, WaterEvent, Weather,
};
use snake_game::snake::{Direction, Point};

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn routed(seed: u64) -> (TerrainEngine, WaterEngine) {
    let mut terrain = TerrainEngine::default();
    terrain.reset(seed, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(seed, 40, 20, &terrain.levels);
    (terrain, water)
}

/// A hand-staged river: row 10 is depth-3 water flowing east,
/// everything else dry. Current logic is tested against this
/// without depending on where a seed happens to put its river.
fn staged_river() -> WaterEngine {
    let (_, mut water) = routed(7);
    water.depth.fill(0);
    water.flow.fill(0);
    water.springs.clear();
    for x in 5..35u16 {
        let idx = 10 * 40 + usize::from(x);
        water.depth[idx] = 3;
        water.flow[idx] = 2; // east
    }
    water
}

#[test]
fn drainage_is_seeded_and_deterministic() {
    let (_, a) = routed(42);
    let (_, b) = routed(42);
    let (_, c) = routed(43);
    assert_eq!(a.depth, b.depth, "same seed, same rivers");
    assert_eq!(a.flow, b.flow);
    assert_eq!(a.springs, b.springs);
    assert_ne!(a.depth, c.depth, "different seed, different rivers");
    assert_eq!(a.depth.len(), 40 * 20);
    assert!(a.depth.iter().all(|d| *d <= MAX_DEPTH));
}

#[test]
fn every_seed_gathers_real_water() {
    for seed in 1..=8u64 {
        let (_, water) = routed(seed);
        let coverage = water.coverage_percent();
        assert!(
            (5..=45).contains(&coverage),
            "seed {seed}: {coverage}% wet"
        );
        assert!(
            water.deepest() >= 3,
            "seed {seed}: a river or lake exists"
        );
        assert!(
            water.depth.contains(&2),
            "seed {seed}: streams exist"
        );
        assert!(
            !water.springs.is_empty(),
            "seed {seed}: springs exist"
        );
    }
}

#[test]
fn flow_always_runs_downhill() {
    let (terrain, water) = routed(42);
    for y in 0..20u16 {
        for x in 0..40u16 {
            let point = pt(x, y);
            if let Some(flow) = water.flow_at(point) {
                let next = match flow {
                    Direction::Up => pt(x, y - 1),
                    Direction::Right => pt(x + 1, y),
                    Direction::Down => pt(x, y + 1),
                    Direction::Left => pt(x - 1, y),
                };
                assert!(
                    terrain.level_at(next)
                        <= terrain.level_at(point),
                    "flow at {point:?} climbs to {next:?}"
                );
            }
        }
    }
}

#[test]
fn springs_are_high_stream_heads() {
    let (terrain, water) = routed(42);
    for spring in &water.springs {
        assert!(water.depth_at(*spring) >= 1, "spring is wet");
        assert!(
            terrain.level_at(*spring) >= 3,
            "spring {spring:?} sits on high ground"
        );
    }
}

#[test]
fn riding_the_current_builds_a_surge_that_pays_on_eating() {
    let mut water = staged_river();
    let mut events = water.on_head(pt(10, 10), false, Weather::Clear);
    for x in 11..=16u16 {
        events = water.on_head(pt(x, 10), false, Weather::Clear);
    }
    assert_eq!(water.with_steps, 6);
    assert_eq!(water.last_current, 3, "carried by deep water");
    assert_eq!(water.surge_streak, 6);
    assert_eq!(events, Vec::new(), "no payout before eating");
    let events = water.on_head(pt(17, 10), true, Weather::Clear);
    assert!(
        events.iter().any(|event| matches!(
            event,
            WaterEvent::SurgeBonus { streak: 7, points: 28 }
        )),
        "surge pays on eating: {events:?}"
    );
    assert_eq!(water.surge_streak, 0, "streak spent");
    assert_eq!(water.best_surge, 7);
}

#[test]
fn fighting_the_current_warns_and_breaks_the_streak() {
    let mut water = staged_river();
    water.on_head(pt(20, 10), false, Weather::Clear);
    water.on_head(pt(21, 10), false, Weather::Clear);
    assert_eq!(water.surge_streak, 1);
    let events = water.on_head(pt(20, 10), false, Weather::Clear);
    assert_eq!(water.last_current, -3, "against deep water");
    assert_eq!(water.against_steps, 1);
    assert_eq!(water.surge_streak, 0);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, WaterEvent::StrongCurrent { depth: 3 })),
        "strong current warns: {events:?}"
    );
}

#[test]
fn leaving_the_water_ends_the_ride_and_splashes_on_entry() {
    let mut water = staged_river();
    let events = water.on_head(pt(10, 9), false, Weather::Clear);
    assert_eq!(events, Vec::new());
    let events = water.on_head(pt(10, 10), false, Weather::Clear);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, WaterEvent::Splash { depth: 3 })),
        "entry splashes: {events:?}"
    );
    water.on_head(pt(11, 10), false, Weather::Clear);
    assert_eq!(water.surge_streak, 1);
    water.on_head(pt(11, 9), false, Weather::Clear);
    assert_eq!(water.surge_streak, 0, "bank ends the ride");
    assert_eq!(water.head_depth, 0);
}

#[test]
fn springs_claim_once_and_pay_by_altitude() {
    let mut water = staged_river();
    water.springs = vec![pt(12, 10)];
    water.ground[10 * 40 + 12] = 6;
    let events = water.on_head(pt(12, 10), false, Weather::Clear);
    assert!(
        events.iter().any(|event| matches!(
            event,
            WaterEvent::Spring { level: 6, points: 26 }
        )),
        "spring pays by altitude: {events:?}"
    );
    water.on_head(pt(13, 10), false, Weather::Clear);
    let events = water.on_head(pt(12, 10), false, Weather::Clear);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, WaterEvent::Spring { .. })),
        "spring pays once: {events:?}"
    );
    assert_eq!(water.springs_claimed, 1);
    assert_eq!(WaterEngine::spring_points(9), 35);
    assert_eq!(WaterEngine::surge_points(2), 0);
    assert_eq!(WaterEngine::surge_points(20), 36, "surge is capped");
}

#[test]
fn rain_raises_the_flood_and_drought_dries_the_seeps() {
    let (_, mut water) = routed(42);
    // A dry cell on the lowest ground drowns first.
    let low_dry = (0..20u16)
        .flat_map(|y| (0..40u16).map(move |x| pt(x, y)))
        .find(|point| {
            water.base_depth_at(*point) == 0
                && water.ground[usize::from(point.y) * 40
                    + usize::from(point.x)]
                    == 0
        });
    let mut flooded = false;
    for _ in 0..300 {
        let events =
            water.on_head(pt(20, 10), false, Weather::Rain);
        if events
            .iter()
            .any(|event| matches!(event, WaterEvent::Flood { level: 1 }))
        {
            flooded = true;
            break;
        }
    }
    assert!(flooded, "sustained rain raises the waterline");
    assert_eq!(water.flood, 1);
    if let Some(point) = low_dry {
        assert!(
            water.depth_at(point) >= 1,
            "low dry ground drowns shallow at flood 1"
        );
    }
    let wet_at_flood = water.wet_cells();
    for _ in 0..1100 {
        water.on_head(pt(20, 10), false, Weather::Clear);
    }
    assert_eq!(water.flood, -1, "long dry spell drops to drought");
    assert!(
        water.wet_cells() < wet_at_flood,
        "drought dries water back"
    );
}

#[test]
fn snow_freezes_the_surface_and_kills_the_current() {
    let mut water = staged_river();
    water.on_head(pt(10, 10), false, Weather::Clear);
    let events = water.on_head(pt(11, 10), false, Weather::Snow);
    assert!(water.frozen);
    assert!(
        events.contains(&WaterEvent::Freeze),
        "freeze announced: {events:?}"
    );
    assert_eq!(water.last_current, 0, "ice carries nobody");
    assert_eq!(water.surge_streak, 0);
    let events = water.on_head(pt(12, 10), false, Weather::Clear);
    assert!(!water.frozen);
    assert!(
        events.contains(&WaterEvent::Thaw),
        "thaw announced: {events:?}"
    );
    assert_eq!(water.last_current, 3, "current runs again");
}

#[test]
fn glyphs_and_colours_read_by_depth() {
    assert_eq!(WaterEngine::glyph(0, None), ' ');
    assert_eq!(WaterEngine::glyph(1, None), '~');
    assert_eq!(
        WaterEngine::glyph(2, Some(Direction::Right)),
        '→'
    );
    assert_eq!(WaterEngine::glyph(3, Some(Direction::Down)), '⇓');
    assert_eq!(WaterEngine::glyph(4, None), '█');
    assert_ne!(WaterEngine::color(1), WaterEngine::color(4));
}

#[test]
fn prey_avoid_deep_water() {
    // One prey, predator west of it, deep water east: the
    // escape scoring must not bolt into the river.
    let mut hunt = HuntEngine::default();
    hunt.reset(11);
    let occupied = HashSet::new();
    hunt.tick_with_senses(
        40,
        20,
        &occupied,
        &[pt(2, 2)],
        pt(2, 2),
        None,
        None,
        None,
        None,
        false,
    );
    assert_ne!(hunt.prey.len(), 0);
    let prey = hunt.prey[0].point;
    let predator = pt(prey.x.saturating_sub(3).max(1), prey.y);
    let deep = pt(prey.x + 1, prey.y);
    for _ in 0..40 {
        hunt.tick_with_senses(
            40,
            20,
            &occupied,
            &[predator],
            predator,
            None,
            None,
            Some(&|point| if point == deep { 4 } else { 0 }),
            None,
            false,
        );
        if hunt.prey[0].point == deep {
            break;
        }
    }
    assert_ne!(
        hunt.prey[0].point, deep,
        "prey fled into deep water"
    );
}

#[test]
fn swimming_washes_the_scent_trail() {
    let mut scent = ScentEngine::default();
    // One field tick sizes the grid; then lay the trail.
    scent.tick(
        40,
        20,
        &HashSet::new(),
        &[],
        pt(2, 2),
        None,
        990,
        false,
    );
    scent.emit(pt(10, 10), ScentChannel::Own, 200);
    let before = scent.level_at(pt(10, 10), ScentChannel::Own);
    scent.wash(pt(10, 10), ScentChannel::Own);
    let after = scent.level_at(pt(10, 10), ScentChannel::Own);
    assert!(before > 0);
    assert!(
        after <= before / 2 + 1,
        "wash halves the trail: {before} -> {after}"
    );
}

#[test]
fn chronicle_records_springs_and_surges() {
    let mut engine = ChronicleEngine::default();
    let base = ChronicleSignals {
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    };
    engine.observe(&base);
    let mut later = base;
    later.tick = 200;
    later.water_springs = 1;
    later.water_best_surge = 6;
    engine.observe(&later);
    assert!(
        engine
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Water),
        "spring beat recorded"
    );
}

#[test]
fn game_layer_routes_water_and_settles_stamina() {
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
    assert!(game.water.is_generated());
    assert_eq!(game.water.seed, 42);
    assert!(game.water.coverage_percent() > 0);
    for _ in 0..240 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.water.ticks > 0, "water ticks with the game");
    // Toggle verb flips the view and announces itself.
    let view = game.water.view;
    assert_eq!(game.toggle_water_view(), !view);
    assert_eq!(game.toggle_water_view(), view);
    assert!(game.water.hud_label().contains("[L]"));
}

#[test]
fn water_audio_moments_have_phrases() {
    for moment in 0..=6u8 {
        let event = AudioEvent::Water {
            moment,
            detail: 5,
        };
        assert_eq!(event.name(), "water");
        assert!(!event.notes().is_empty(), "moment {moment}");
    }
}

#[test]
fn ensure_reroutes_on_seed_or_size_change() {
    let (terrain, mut water) = routed(5);
    let depth = water.depth.clone();
    water.ensure(5, 40, 20, &terrain.levels);
    assert_eq!(water.depth, depth, "same seed/size: untouched");
    let mut other = TerrainEngine::default();
    other.reset(6, 40, 20);
    water.ensure(6, 40, 20, &other.levels);
    assert_ne!(water.depth, depth);
    let mut small = TerrainEngine::default();
    small.reset(6, 30, 15);
    water.ensure(6, 30, 15, &small.levels);
    assert_eq!(water.depth.len(), 30 * 15);
}

#[test]
fn old_saves_without_water_still_load() {
    let loaded: WaterEngine = serde_json::from_str("{}").unwrap();
    assert!(loaded.view);
    assert_eq!(loaded.ticks, 0);
    assert!(!loaded.is_generated());
}
