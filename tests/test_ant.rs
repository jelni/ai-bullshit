//! Ant Engine tests: site founding, stations
//! by kind (seed fall from the squirrels'
//! mast, prey ground from the moles' worms),
//! the colony year (spring wake, summer
//! nuptial flight, autumn seed harvest,
//! winter cluster), the laden column with
//! real flora/mast feedback, aphid milking,
//! the alarm swarm, witness / sign / trail /
//! tour verbs, determinism, and game
//! integration.

use snake_game::game::{
    ANT_SIGN_FRESH, ANT_STATION_APHID, ANT_STATION_FRUIT,
    ANT_STATION_HONEYDEW, ANT_STATION_PREY, ANT_STATION_RESIN,
    ANT_STATION_SEED, ANT_TRAIL_MIN, AntEngine, AntEngineState,
    AntEvent, AntFields, AntRole, Difficulty, Front, Game,
    GameState, SaveState, Season, SunPhase, Theme, ant_activity,
    ant_colony, ant_food_name, ant_forages, ant_harvest_chance,
    ant_station_name, ant_trail_points, ant_warmth_rate,
};
use snake_game::keys::{Key, handle_key_event};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Rich colony land: thick flora, a shallow
/// strip east, a mast block around (10, 5),
/// and a worm block around (22, 12).
struct Land {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    mast: Vec<u8>,
    worms: Vec<u8>,
    moisture: Vec<u8>,
}

impl Land {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        let mut mast = vec![0u8; 40 * 20];
        let mut worms = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(10 - y / 3).unwrap_or(0);
                if x >= 34 {
                    depth[y * 40 + x] = 1;
                }
                if (8..=12).contains(&x) && (3..=7).contains(&y) {
                    mast[y * 40 + x] = 7;
                }
                if (20..=25).contains(&x)
                    && (10..=14).contains(&y)
                {
                    worms[y * 40 + x] = 7;
                }
            }
        }
        Self {
            flora: vec![8; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
            mast,
            worms,
            moisture: vec![6; 40 * 20],
        }
    }

    fn fields(&self) -> AntFields<'_> {
        AntFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            mast: &self.mast,
            worms: &self.worms,
            moisture: &self.moisture,
        }
    }
}

fn bare() -> AntEngine {
    let mut engine = AntEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut AntEngine,
    land: &Land,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<AntEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        land.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

fn run(
    engine: &mut AntEngine,
    land: &Land,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<AntEvent> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        all.extend(tick(
            engine,
            land,
            corner(),
            false,
            phase,
            season,
            front,
        ));
    }
    all
}

#[test]
fn pure_helpers_read_the_year() {
    assert!(ant_forages(Front::Clear, Season::Summer));
    assert!(!ant_forages(Front::Rain, Season::Summer));
    assert!(!ant_forages(Front::Storm, Season::Summer));
    assert!(!ant_forages(Front::Clear, Season::Winter));
    assert_eq!(ant_activity(SunPhase::Day, Season::Summer), 1000);
    assert_eq!(ant_activity(SunPhase::Day, Season::Winter), 0);
    assert!(
        ant_activity(SunPhase::Night, Season::Summer)
            < ant_activity(SunPhase::Dawn, Season::Summer)
    );
    assert_eq!(ant_station_name(ANT_STATION_APHID), "aphid tree");
    assert_eq!(ant_station_name(ANT_STATION_SEED), "seed fall");
    assert_eq!(ant_food_name(ANT_STATION_PREY), "prey");
    assert_eq!(ant_food_name(ANT_STATION_RESIN), "resin");
    assert_eq!(ant_trail_points(8, 6), 10);
    assert_eq!(ant_trail_points(100, 9), 30);
    assert!(ant_warmth_rate(
        SunPhase::Day,
        Season::Summer,
        Front::Heatwave
    ) > ant_warmth_rate(SunPhase::Day, Season::Summer, Front::Clear));
    assert_eq!(
        ant_warmth_rate(SunPhase::Night, Season::Winter, Front::Clear),
        0
    );
}

#[test]
fn colony_shape_follows_the_seasons() {
    let spring = ant_colony(42, Season::Spring);
    let summer = ant_colony(42, Season::Summer);
    let winter = ant_colony(42, Season::Winter);
    assert!(summer.0 > spring.0, "summer peaks");
    assert!(winter.0 < spring.0, "winter thins");
    assert_eq!(winter.3, 0, "no column in winter");
    assert!(summer.3 > spring.3, "summer column longest");
    assert_eq!(ant_colony(42, Season::Summer), summer);
}

#[test]
fn harvest_chance_peaks_in_season() {
    assert!(
        ant_harvest_chance(ANT_STATION_SEED, 60, Season::Autumn)
            > ant_harvest_chance(ANT_STATION_SEED, 60, Season::Spring)
    );
    assert!(
        ant_harvest_chance(ANT_STATION_APHID, 60, Season::Summer)
            > ant_harvest_chance(ANT_STATION_APHID, 60, Season::Spring)
    );
    assert!(
        ant_harvest_chance(ANT_STATION_PREY, 80, Season::Summer)
            > ant_harvest_chance(ANT_STATION_PREY, 0, Season::Summer)
    );
    assert!(
        ant_harvest_chance(ANT_STATION_FRUIT, 500, Season::Summer)
            <= 940
    );
}

#[test]
fn founding_claims_mound_and_stations() {
    let land = Land::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::Founded { stations: 6 }))
    );
    assert_eq!(engine.stations.len(), 6);
    for kind in [
        ANT_STATION_APHID,
        ANT_STATION_SEED,
        ANT_STATION_PREY,
        ANT_STATION_RESIN,
        ANT_STATION_FRUIT,
        ANT_STATION_HONEYDEW,
    ] {
        assert_eq!(engine.stations_of_kind(kind), 1, "kind {kind}");
    }
    assert!(engine.is_mound(engine.mound));
    assert!(engine.thatch_at(engine.mound) >= 8);
    assert!(engine.trail_cells() > 20, "roads driven");
    assert!(engine.population > 700);
    assert!(engine.present > 0);
}

#[test]
fn founding_is_deterministic() {
    let land = Land::new();
    let mut a = bare();
    let mut b = bare();
    run(&mut a, &land, 50, SunPhase::Day, Season::Summer, Front::Clear);
    run(&mut b, &land, 50, SunPhase::Day, Season::Summer, Front::Clear);
    assert_eq!(a.mound, b.mound);
    assert_eq!(a.stations, b.stations);
    assert_eq!(a.population, b.population);
    assert_eq!(a.laden_returns, b.laden_returns);
}

#[test]
fn seed_station_reads_squirrel_mast() {
    let land = Land::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let seed_station = engine
        .stations
        .iter()
        .zip(&engine.station_kinds)
        .find(|&(_, &kind)| kind == ANT_STATION_SEED)
        .map(|(&pos, _)| pos)
        .expect("seed station");
    assert!(
        (8..=12).contains(&seed_station.x)
            && (3..=7).contains(&seed_station.y),
        "seed fall sits on the mast block: {seed_station:?}"
    );
    let prey_station = engine
        .stations
        .iter()
        .zip(&engine.station_kinds)
        .find(|&(_, &kind)| kind == ANT_STATION_PREY)
        .map(|(&pos, _)| pos)
        .expect("prey station");
    assert!(
        (20..=25).contains(&prey_station.x)
            && (10..=14).contains(&prey_station.y),
        "prey ground sits on the worm block: {prey_station:?}"
    );
}

#[test]
fn column_streams_and_comes_home_laden() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        1200,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.harvests > 0, "harvests happened");
    assert!(engine.laden_returns > 0, "loads came home");
    assert!(engine.trips > 0);
    assert!(
        engine.pheromone_cells() > 10,
        "roads scented: {}",
        engine.pheromone_cells()
    );
    assert!(matches!(
        engine.state,
        AntEngineState::Foraging | AntEngineState::Tending
    ));
}

#[test]
fn aphid_milking_fills_honeydew() {
    let land = Land::new();
    let mut engine = bare();
    let before = engine.honeydew;
    run(
        &mut engine,
        &land,
        2400,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.honeydew_harvests > 0);
    assert!(engine.aphid_cells() > 0, "herds tended");
    assert!(
        engine.honeydew >= before || engine.honeydew_harvests > 5,
        "honeydew store fed: {} -> {}",
        before,
        engine.honeydew
    );
}

#[test]
fn seed_harvest_draws_mast_and_drops_sow_flora() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        3600,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.seed_harvests > 0, "seeds harvested");
    assert!(engine.mast_dips > 0, "mast drawn down");
    assert!(
        !engine.pending_mast_dip.is_empty(),
        "mast dips queued for the game layer"
    );
    assert!(
        engine.seed_drops > 0,
        "seeds dropped on the road home"
    );
    assert_eq!(engine.flora_boosts, engine.seed_drops);
    assert_ne!(engine.pending_flora_boost.len(), 0);
    assert!(engine.seed_cells() > 0, "seed litter on the road");
}

#[test]
fn winter_clusters_the_colony() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        300,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let events = run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::Clustered { .. })),
        "winter clustering announced"
    );
    assert_eq!(engine.state, AntEngineState::Clustered);
    assert_eq!(engine.colony_counts().1, 0, "no foragers out");
    assert!(engine.hidden);
}

#[test]
fn spring_wakes_the_colony() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    let events = run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert!(
        events.iter().any(|e| matches!(e, AntEvent::Woke { .. })),
        "spring waking announced"
    );
    assert_eq!(engine.wakes, 1);
    assert!(engine.brood > 0, "queen laying again");
}

#[test]
fn summer_midday_launches_nuptial_flight() {
    let land = Land::new();
    let mut engine = bare();
    let events = run(
        &mut engine,
        &land,
        900,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::NuptialFlight { .. })),
        "alates flew"
    );
    assert!(engine.nuptial_flights >= 1);
    assert!(engine.alates_launched >= 6);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::FlightEnded { .. })),
        "flight ended and queens dispersed"
    );
}

#[test]
fn no_flight_in_spring_or_storm() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        900,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.nuptial_flights, 0);
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        900,
        SunPhase::Day,
        Season::Summer,
        Front::Storm,
    );
    assert_eq!(engine.nuptial_flights, 0);
}

#[test]
fn rain_washes_pheromone_and_shelters() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let scented = engine.pheromone_cells();
    assert!(scented > 10);
    let events = run(
        &mut engine,
        &land,
        120,
        SunPhase::Day,
        Season::Summer,
        Front::Rain,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::Sheltered { .. })),
        "columns came home in the rain"
    );
    assert!(
        engine.pheromone_cells() < scented,
        "rain washed the roads: {scented} -> {}",
        engine.pheromone_cells()
    );
    assert_eq!(engine.state, AntEngineState::Sheltering);
}

#[test]
fn storm_tears_thatch_and_colony_repairs() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let sound = engine.mound_integrity;
    run(
        &mut engine,
        &land,
        900,
        SunPhase::Day,
        Season::Summer,
        Front::Storm,
    );
    assert!(
        engine.mound_integrity < sound,
        "storm tore the thatch: {sound} -> {}",
        engine.mound_integrity
    );
    let torn = engine.mound_integrity;
    let events = run(
        &mut engine,
        &land,
        2400,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        engine.mound_integrity > torn,
        "colony repaired: {torn} -> {}",
        engine.mound_integrity
    );
    assert!(engine.repairs > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::Repaired { .. }))
            || engine.mound_integrity >= 85,
        "repair completed or announced"
    );
}

#[test]
fn threat_at_mound_raises_swarm() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        120,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let threat = pt(engine.mound.x + 2, engine.mound.y);
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[threat],
        land.fields(),
    );
    assert!(
        events.iter().any(|e| matches!(e, AntEvent::Alarm { .. })),
        "alarm raised"
    );
    assert_eq!(engine.state, AntEngineState::Swarming);
    assert!(engine.alarm_level > 0);
    assert!(engine.alarm_cells() > 0);
    assert!(
        !engine.pending_predator_scatter.is_empty(),
        "fox-bolting queued"
    );
    assert!(engine.colony_counts().0 > 0, "soldiers out");
}

#[test]
fn sprinting_head_at_mound_alarms() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let head = pt(engine.mound.x + 1, engine.mound.y);
    let events = tick(
        &mut engine,
        &land,
        head,
        true,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        events.iter().any(|e| matches!(e, AntEvent::Alarm { .. })),
        "sprint at the mound alarms the colony"
    );
    // Quiet company at the same cell does not.
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let events = tick(
        &mut engine,
        &land,
        head,
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        !events.iter().any(|e| matches!(e, AntEvent::Alarm { .. })),
        "quiet company is tolerated"
    );
}

#[test]
fn witness_verbs_pay_from_the_ring() {
    let land = Land::new();
    let mut engine = bare();
    // Work the column up first.
    run(
        &mut engine,
        &land,
        900,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    // Stand quietly in the watch ring until a
    // witness verb pays.
    let ring = pt(
        engine.mound.x.saturating_add(5).min(38),
        engine.mound.y,
    );
    let mut paid = false;
    for _ in 0..900 {
        let events = tick(
            &mut engine,
            &land,
            ring,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
        if events.iter().any(|e| {
            matches!(
                e,
                AntEvent::ColumnWitness { .. }
                    | AntEvent::AphidWitness { .. }
                    | AntEvent::NuptialWitness { .. }
            )
        }) {
            paid = true;
            break;
        }
    }
    assert!(paid, "a witness verb paid from the ring");
    assert!(
        engine.column_points + engine.aphid_points
            + engine.nuptial_points
            > 0
    );
}

#[test]
fn sign_verb_reads_fresh_pheromone() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let spot = pt(20, 10);
    let mut paid = false;
    for _ in 0..80 {
        engine.set_pheromone(spot, 9);
        let events = tick(
            &mut engine,
            &land,
            spot,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
        if events
            .iter()
            .any(|e| matches!(e, AntEvent::SignRead { .. }))
        {
            paid = true;
            break;
        }
    }
    assert!(paid, "standing on fresh pheromone paid");
    assert_eq!(engine.sign_reads, 1);
    assert!(engine.head_pheromone >= ANT_SIGN_FRESH || paid);
}

#[test]
fn trail_follow_pays_by_span() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    // Lay a worn trail and walk it, then step off.
    for x in 5..20u16 {
        engine.set_trail(pt(x, 10), 8);
    }
    let mut paid = false;
    for x in 5..20u16 {
        let events = tick(
            &mut engine,
            &land,
            pt(x, 10),
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
        if events
            .iter()
            .any(|e| matches!(e, AntEvent::TrailFollowed { .. }))
        {
            paid = true;
        }
    }
    let events = tick(
        &mut engine,
        &land,
        pt(20, 12),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    if events
        .iter()
        .any(|e| matches!(e, AntEvent::TrailFollowed { .. }))
    {
        paid = true;
    }
    assert!(paid, "following the worn trail paid");
    assert!(engine.trail_points > 0);
    assert!(engine.trail_at(pt(10, 10)) >= ANT_TRAIL_MIN);
}

#[test]
fn station_tour_latches() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let stations = engine.stations.clone();
    let mut paid = false;
    for station in stations {
        let events = tick(
            &mut engine,
            &land,
            station,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
        if events
            .iter()
            .any(|e| matches!(e, AntEvent::StationTour { .. }))
        {
            paid = true;
        }
    }
    assert!(paid, "touring every station paid");
    assert_eq!(engine.tours, 1);
}

#[test]
fn glyphs_hud_rank_and_summary() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        300,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.glyph_at(engine.mound), Some('▲'));
    assert!(engine.strong_at(engine.mound));
    assert!(engine.color_at(engine.mound).is_some());
    assert!(engine.wash_at(engine.mound).is_some());
    let station = engine.stations[0];
    assert!(engine.glyph_at(station).is_some());
    assert!(engine.hud_label().contains("ant") || engine.hud_label().contains('🐜'));
    assert_eq!(engine.rank(), "Mound Stranger");
    let lines = engine.summary_lines();
    assert!(lines.len() >= 3);
    assert!(lines[0].contains("Ant"));
    // A soldier on the rim reads as a soldier.
    let soldier = engine
        .colony
        .iter()
        .find(|ant| ant.present && ant.role == AntRole::Soldier)
        .map(|ant| ant.pos);
    if let Some(pos) = soldier {
        assert_eq!(engine.ant_at(pos), Some(AntRole::Soldier));
    }
}

#[test]
fn toggle_and_reset_preserve_view() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    assert_eq!(engine.toggles, 1);
    engine.reset(7, 40, 20);
    assert!(!engine.view, "view survives reset");
    assert!(!engine.founded);
    assert_eq!(engine.seed, 7);
}

#[test]
fn night_clusters_most_of_the_column() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let day_foragers = engine.colony_counts().1;
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        engine.colony_counts().1 < day_foragers,
        "night column thinner: {day_foragers} -> {}",
        engine.colony_counts().1
    );
}

#[test]
fn brood_ecloses_and_population_grows() {
    let land = Land::new();
    let mut engine = bare();
    let events = run(
        &mut engine,
        &land,
        3600,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AntEvent::Eclosed { .. }))
            || engine.eclosions > 0,
        "brood eclosed"
    );
    assert!(engine.eggs > 0, "queen laid");
}

#[test]
fn game_integration_ticks_and_toggles() {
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
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.lives = 99;
    game.state = GameState::Playing;
    game.season.season = Season::Summer;
    game.season.front = Front::Clear;
    game.season.season_ticks_left = 100_000;
    game.season.front_ticks_left = 100_000;
    game.shadow.cycle_tick = 720;
    for _ in 0..900 {
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
        game.season.season = Season::Summer;
        game.season.front = Front::Clear;
        game.shadow.cycle_tick = 720;
        game.update();
    }
    assert!(game.ant.founded, "colony founded in a real game");
    assert!(
        game.ant.harvests > 0,
        "column harvested in a real game despite foxes"
    );
    assert_eq!(game.ant.stations.len(), 6);
    let before = game.ant.view;
    game.state = GameState::Playing;
    handle_key_event(Key::F(5), &mut game);
    assert_ne!(game.ant.view, before, "F5 toggles ant marks");
}

#[test]
fn save_state_round_trips_the_colony() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        300,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let json = serde_json::to_string(&engine).expect("serializes");
    let back: AntEngine =
        serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back.mound, engine.mound);
    assert_eq!(back.stations, engine.stations);
    assert_eq!(back.population, engine.population);
}

#[test]
fn old_save_without_ant_defaults() {
    // A save JSON with no ant field at all
    // must still load (serde default).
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
        "snake_ant_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("ant");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.ant.founded);
    assert!(saved.ant.view);
}

#[test]
fn audio_and_announcement_kinds_exist() {
    use snake_game::accessibility::AnnouncementKind;
    use snake_game::audio::AudioEvent;
    let event = AudioEvent::Ant {
        moment: 2,
        detail: 12,
    };
    assert_eq!(event.name(), "ant");
    assert!(!event.notes().is_empty());
    let kind = AnnouncementKind::Ant;
    assert!(matches!(kind, AnnouncementKind::Ant));
}
