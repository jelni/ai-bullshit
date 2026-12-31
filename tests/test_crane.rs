//! Crane Migration Engine tests: roost
//! founding, staging grounds by kind, the
//! migration year (spring arrival in V
//! formation, summer colts and dance, autumn
//! staging and departure, winter absence),
//! weather delays, wind on the crossing,
//! vigilance and flush, witness / feather /
//! lane / tour verbs, determinism, and game
//! integration.

use snake_game::game::{
    CRANE_GROUND_MARSH, CRANE_GROUND_MEADOW, CRANE_GROUND_STUBBLE,
    CraneEngine, CraneEngineState, CraneEvent, CraneFields,
    Difficulty, Front, Game, GameState, SaveState, Season,
    SunPhase, Theme, crane_bugle_carries, crane_family,
    crane_feed_rate, crane_flies, crane_flight_gap,
    crane_flight_speed, crane_ground_name, crane_lane_points,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Rich wetland: thick flora, a shallow
/// strip east for the roost, still air.
struct Wetland {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    wind_x: Vec<i8>,
    wind_y: Vec<i8>,
}

impl Wetland {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(10 - y / 3).unwrap_or(0);
                if x >= 32 {
                    depth[y * 40 + x] = 1;
                }
            }
        }
        Self {
            flora: vec![8; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
            wind_x: vec![0; 40 * 20],
            wind_y: vec![0; 40 * 20],
        }
    }

    fn fields(&self) -> CraneFields<'_> {
        CraneFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            wind_x: &self.wind_x,
            wind_y: &self.wind_y,
        }
    }
}

fn bare() -> CraneEngine {
    let mut engine = CraneEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut CraneEngine,
    wetland: &Wetland,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<CraneEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        wetland.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

fn ring_of(center: Point) -> Point {
    pt(
        if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        center.y.min(18),
    )
}

fn run(
    engine: &mut CraneEngine,
    wetland: &Wetland,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        tick(engine, wetland, corner(), false, phase, season, front);
    }
}

fn run_ring(
    engine: &mut CraneEngine,
    wetland: &Wetland,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        let head = ring_of(engine.center);
        tick(engine, wetland, head, false, phase, season, front);
    }
}

#[test]
fn weather_and_wind_helpers() {
    assert!(crane_flies(Front::Rain));
    assert!(crane_flies(Front::Clear));
    assert!(!crane_flies(Front::Storm));
    assert!(!crane_flies(Front::Gale));
    assert!(crane_bugle_carries(Front::Fog));
    assert!(crane_bugle_carries(Front::Clear));
    assert!(!crane_bugle_carries(Front::Gale));
    // Tailwind hurries, headwind labours.
    assert!(crane_flight_gap(6) < crane_flight_gap(0));
    assert!(crane_flight_gap(-6) > crane_flight_gap(0));
    assert!(crane_flight_speed(6) > crane_flight_speed(-6));
    assert!(crane_feed_rate(Season::Autumn) > 100);
    assert_eq!(crane_feed_rate(Season::Winter), 0);
    assert_eq!(
        crane_ground_name(CRANE_GROUND_STUBBLE),
        "grain stubble"
    );
    assert_eq!(
        crane_ground_name(CRANE_GROUND_MARSH),
        "shallow marsh"
    );
    assert_eq!(
        crane_ground_name(CRANE_GROUND_MEADOW),
        "meadow gleaning"
    );
    assert_eq!(crane_lane_points(8, 6), 10);
    assert_eq!(crane_lane_points(200, 9), 30);
}

#[test]
fn family_shape_by_season() {
    let (adults, juveniles, colts) =
        crane_family(42, Season::Spring);
    assert!((6..=9).contains(&adults));
    assert!((2..=4).contains(&juveniles));
    assert_eq!(colts, 0);
    let (_, _, colts) = crane_family(42, Season::Summer);
    assert!((1..=2).contains(&colts));
    assert_eq!(crane_family(42, Season::Winter), (0, 0, 0));
}

#[test]
fn founding_autumn_roost_grounds_and_lanes() {
    let wetland = Wetland::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(matches!(
        events.first(),
        Some(CraneEvent::Founded { .. })
    ));
    assert_eq!(engine.grounds.len(), 6);
    assert_eq!(engine.grounds_of_kind(CRANE_GROUND_STUBBLE), 2);
    assert_eq!(engine.grounds_of_kind(CRANE_GROUND_MARSH), 2);
    assert_eq!(engine.grounds_of_kind(CRANE_GROUND_MEADOW), 2);
    assert!(engine.here);
    assert!(engine.present >= 8);
    assert!(engine.lane_cells() > 40, "lanes {}", engine.lane_cells());
    assert_eq!(engine.state, CraneEngineState::Staging);
}

#[test]
fn spring_arrival_flies_in_and_lands() {
    let wetland = Wetland::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, CraneEvent::ArrivalBegun { .. }))
    );
    assert_eq!(engine.state, CraneEngineState::Arriving);
    assert!(engine.airborne >= 8);
    // The skein enters from the south.
    assert!(engine.center.y >= 15);
    run_ring(
        &mut engine,
        &wetland,
        900,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.arrivals, 1);
    assert_eq!(engine.airborne, 0);
    assert_eq!(engine.center, engine.roost);
    assert!(engine.skein_witnesses >= 1, "crossing witnessed");
}

#[test]
fn v_formation_arms_trail_the_leader() {
    let wetland = Wetland::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    let leader = engine
        .flock
        .iter()
        .find(|bird| bird.slot == 0)
        .unwrap();
    assert_eq!(leader.pos, engine.center);
    // Heading north: every other bird trails
    // south of the leader, on a V arm.
    for bird in &engine.flock {
        if bird.slot > 0 {
            assert!(
                bird.pos.y >= engine.center.y,
                "slot {} at {:?} centre {:?}",
                bird.slot,
                bird.pos,
                engine.center
            );
        }
    }
    let mut slots: Vec<u8> =
        engine.flock.iter().map(|bird| bird.slot).collect();
    slots.sort_unstable();
    slots.dedup();
    assert_eq!(slots.len(), engine.flock.len());
}

#[test]
fn winter_founding_is_absence() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        300,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert!(!engine.here);
    assert!(engine.present <= 1, "present {}", engine.present);
    assert_eq!(engine.flock_counts().0, 0);
    // Feather sign remains at the empty roost.
    assert!(engine.feather_cells() > 0);
}

#[test]
fn summer_colts_and_dawn_dance() {
    let wetland = Wetland::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.flock_counts().2 >= 1, "colts at nest");
    // Dawn: the unison dance, witnessed.
    run_ring(
        &mut engine,
        &wetland,
        200,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.dances >= 1);
    assert!(engine.dance_witnesses >= 1);
    assert!(engine.imitations >= 1, "colt imitates");
}

#[test]
fn feeding_circuit_gleans_and_fattens() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        2400,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.feeds > 0, "feeds {}", engine.feeds);
    assert!(engine.gleaned > 0, "gleaned {}", engine.gleaned);
    assert!(!engine.pending_glean.is_empty() || engine.gleaned > 1);
    assert!(engine.fat > 55, "fat {}", engine.fat);
}

#[test]
fn autumn_staging_then_departure() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        4200,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.departures, 1);
    assert!(!engine.here);
    assert_eq!(engine.present, 0);
    assert!(engine.circles >= 1, "circled before leaving");
    assert!(engine.rotations >= 1, "lead rotated");
    assert_eq!(engine.state, CraneEngineState::Absent);
}

#[test]
fn winter_absence_then_spring_return() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        4200,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.departures, 1);
    run(
        &mut engine,
        &wetland,
        900,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.flock_counts().0, 0, "no adults in winter");
    run(
        &mut engine,
        &wetland,
        1200,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.here, "the skein came home");
    assert!(engine.arrivals >= 1);
    assert!(engine.present >= 8);
}

#[test]
fn storm_delays_departure_until_it_clears() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        2800,
        SunPhase::Day,
        Season::Autumn,
        Front::Storm,
    );
    assert!(engine.delays >= 1, "delays {}", engine.delays);
    assert_eq!(engine.departures, 0);
    assert!(engine.here);
    run(
        &mut engine,
        &wetland,
        900,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.departures, 1);
}

#[test]
fn storm_delays_spring_arrival() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        10,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    run(
        &mut engine,
        &wetland,
        400,
        SunPhase::Dawn,
        Season::Spring,
        Front::Gale,
    );
    assert!(engine.delays >= 1);
    assert!(!engine.here);
    run(
        &mut engine,
        &wetland,
        900,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.here);
    assert!(engine.arrivals >= 1);
}

#[test]
fn tailwind_speeds_the_crossing_headwind_slows_it() {
    let mut tail = Wetland::new();
    tail.wind_y = vec![-6; 40 * 20];
    let mut head_wet = Wetland::new();
    head_wet.wind_y = vec![6; 40 * 20];
    let land_ticks = |wetland: &Wetland| {
        let mut engine = bare();
        for ticks in 1..2000u32 {
            tick(
                &mut engine,
                wetland,
                corner(),
                false,
                SunPhase::Dawn,
                Season::Spring,
                Front::Clear,
            );
            if engine.arrivals >= 1 {
                return ticks;
            }
        }
        2000
    };
    let tail_ticks = land_ticks(&tail);
    let head_ticks = land_ticks(&head_wet);
    assert!(
        tail_ticks < head_ticks,
        "tailwind {tail_ticks} vs headwind {head_ticks}"
    );
}

#[test]
fn vigilance_rises_for_a_shore_predator() {
    let wetland = Wetland::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let fox = pt(
        (engine.center.x + 5).min(38),
        engine.center.y.min(18),
    );
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[fox],
        wetland.fields(),
    );
    assert!(engine.vigilance >= 4, "vigilance {}", engine.vigilance);
    assert!(engine.vigilance_raises >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, CraneEvent::Vigilance { .. }))
    );
}

#[test]
fn sprint_at_roost_flushes_the_flock() {
    let wetland = Wetland::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let roost = engine.roost;
    tick(
        &mut engine,
        &wetland,
        roost,
        true,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.alarms, 1);
    assert!(engine.airborne > 0);
    assert_eq!(engine.state, CraneEngineState::Scattered);
    // And it settles back at the roost.
    run(
        &mut engine,
        &wetland,
        600,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.airborne, 0);
    assert_eq!(engine.center, engine.roost);
}

#[test]
fn predator_at_nest_flushes_and_is_witnessed() {
    let wetland = Wetland::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let head = ring_of(engine.center);
    let nest = engine.nest;
    engine.on_tick(
        head,
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[nest],
        wetland.fields(),
    );
    assert_eq!(engine.alarms, 1);
    assert_eq!(engine.flush_witnesses, 1);
    assert!(engine.flush_points > 0);
}

#[test]
fn feather_sign_reads() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        5,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    let spot = pt(5, 5);
    for _ in 0..60 {
        engine.set_feather(spot, 9);
        tick(
            &mut engine,
            &wetland,
            spot,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
        );
    }
    assert_eq!(engine.sign_reads, 1);
    assert!(engine.sign_points > 0);
}

#[test]
fn lane_follows_pay_by_span() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        5,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    for x in 2..14u16 {
        engine.set_lane(pt(x, 5), 7);
    }
    for x in 2..14u16 {
        tick(
            &mut engine,
            &wetland,
            pt(x, 5),
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
        );
    }
    // Step off the lane: the span pays.
    engine.set_lane(pt(14, 5), 0);
    tick(
        &mut engine,
        &wetland,
        pt(14, 5),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.lane_follows, 1);
    assert!(engine.lane_points > 0);
}

#[test]
fn ground_tour_latches() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        5,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    let grounds = engine.grounds.clone();
    for ground in grounds {
        tick(
            &mut engine,
            &wetland,
            ground,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
    assert!(engine.tour_points > 0);
}

#[test]
fn bugles_echo_over_the_wetland() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        600,
        SunPhase::Night,
        Season::Summer,
        Front::Fog,
    );
    assert!(engine.bugles >= 1, "bugles {}", engine.bugles);
    assert!(engine.echo_cells() > 0);
}

#[test]
fn glyphs_color_and_wash() {
    let wetland = Wetland::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &wetland,
        corner(),
        false,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.glyph_at(engine.roost).is_some());
    assert!(engine.strong_at(engine.roost));
    assert!(engine.color_at(engine.roost).is_some());
    assert!(engine.wash_at(engine.roost).is_some());
    let ground = engine.grounds[0];
    assert!(engine.glyph_at(ground).is_some());
    assert!(engine.wash_at(ground).is_some());
}

#[test]
fn hud_summary_and_rank() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        10,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("[0]"), "hud {hud}");
    assert!(hud.contains("roost"));
    assert!(hud.contains("grounds"));
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Crane:"));
    assert_eq!(engine.rank(), "Wetland Stranger");
    engine.sign_reads = 1;
    assert_eq!(engine.rank(), "Feather Reader");
    engine.dance_witnesses = 1;
    assert_eq!(engine.rank(), "Dance Witness");
    engine.skein_witnesses = 1;
    assert_eq!(engine.rank(), "Skein Witness");
    engine.tours = 1;
    assert_eq!(engine.rank(), "Flyway Keeper");
}

#[test]
fn determinism_same_seed_same_roost() {
    let wetland = Wetland::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        &wetland,
        900,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    run(
        &mut b,
        &wetland,
        900,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(a.roost, b.roost);
    assert_eq!(a.grounds, b.grounds);
    assert_eq!(a.flock_counts(), b.flock_counts());
    assert_eq!(a.feeds, b.feeds);
    assert_eq!(a.fat, b.fat);
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    assert!(engine.toggle_view());
    assert_eq!(engine.toggles, 2);
}

#[test]
fn reset_keeps_view_clears_ledger() {
    let wetland = Wetland::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        600,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    engine.toggle_view();
    engine.reset(7, 40, 20);
    assert!(!engine.view);
    assert!(!engine.founded);
    assert_eq!(engine.departures, 0);
    assert_eq!(engine.seed, 7);
}

#[test]
fn bare_board_still_founds_fallback_grounds() {
    let mut wetland = Wetland::new();
    wetland.flora = vec![0; 40 * 20];
    wetland.level = vec![5; 40 * 20];
    wetland.depth = vec![0; 40 * 20];
    let mut engine = bare();
    run(
        &mut engine,
        &wetland,
        10,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.founded);
    assert_eq!(engine.grounds.len(), 6);
    assert!(engine.lane_cells() > 0);
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..240 {
        game.state = GameState::Playing;
        game.season.season = Season::Autumn;
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 100;
        game.update();
    }
    assert!(game.crane.founded);
    assert!(game.crane.is_generated());
    assert_eq!(game.crane.grounds.len(), 6);
    let view = game.crane.view;
    assert_eq!(game.toggle_crane_view(), !view);
}

#[test]
fn gleaning_and_droppings_feed_back_into_flora() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.season.season = Season::Autumn;
    game.season.front = Front::Clear;
    game.season.season_ticks_left = 100_000;
    game.season.front_ticks_left = 100_000;
    game.shadow.cycle_tick = 100;
    game.update();
    assert!(game.crane.founded);
    let spot = pt(10, 10);
    let idx = 10 * 40 + 10;
    game.flora.density[idx] = 5;
    game.crane.pending_glean.push(spot);
    game.state = GameState::Playing;
    game.update();
    assert!(
        game.flora.density[idx] <= 4,
        "gleaned flora {}",
        game.flora.density[idx]
    );
    assert_eq!(game.crane.pending_glean.len(), 0);
    game.flora.density[idx] = 5;
    game.crane.pending_droppings.push(spot);
    game.state = GameState::Playing;
    game.update();
    assert!(
        game.flora.density[idx] >= 6,
        "enriched flora {}",
        game.flora.density[idx]
    );
    assert_eq!(game.crane.pending_droppings.len(), 0);
}

#[test]
fn save_state_round_trips_the_flock() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.season.season = Season::Autumn;
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 100;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.crane.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_crane_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.crane.ticks, game.crane.ticks);
    assert_eq!(saved.crane.roost, game.crane.roost);
    assert_eq!(saved.crane.flock.len(), game.crane.flock.len());
    assert_eq!(saved.crane.lane.len(), game.crane.lane.len());
}

#[test]
fn old_saves_without_crane_still_load() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    let path = std::env::temp_dir().join(format!(
        "snake_crane_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("crane");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.crane.founded);
    assert!(saved.crane.view);
}
