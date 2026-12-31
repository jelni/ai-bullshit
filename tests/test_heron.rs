//! Heron Engine tests: site founding,
//! stations by kind (pond margin from the
//! otters' fish, frog pond from the frogs),
//! the heronry year (spring courtship and
//! nest building, summer strikes and chick
//! feeding, autumn dispersal, winter ice),
//! the statue-stalk with real fish/frog
//! feedback, the alarm flush, witness /
//! sign / lane / tour verbs, determinism,
//! and game integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, HERON_LANE_MIN,
    HERON_SIGN_FRESH, HERON_STATION_FROG, HERON_STATION_MARSH,
    HERON_STATION_MEADOW, HERON_STATION_POND, HERON_STATION_REED,
    HERON_STATION_RIFFLE, HeronEngine, HeronEngineState,
    HeronEvent, HeronFields, HeronRole, SaveState, Season,
    SunPhase, Theme, heron_activity, heron_family, heron_feeds,
    heron_lane_points, heron_patience_rate, heron_prey_name,
    heron_station_name, heron_strike_chance,
};
use snake_game::keys::{Key, handle_key_event};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Rich shallows: thick flora, a fish strip
/// east, deep water at the far edge, and a
/// frog block around (22, 12).
struct Land {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    fish: Vec<u8>,
    frogs: Vec<u8>,
    moisture: Vec<u8>,
}

impl Land {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        let mut fish = vec![0u8; 40 * 20];
        let mut frogs = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(10 - y / 3).unwrap_or(0);
                if x >= 30 {
                    depth[y * 40 + x] = 1;
                    fish[y * 40 + x] = 180;
                }
                if x >= 36 {
                    depth[y * 40 + x] = 2;
                }
                if (20..=25).contains(&x)
                    && (10..=14).contains(&y)
                {
                    depth[y * 40 + x] = 1;
                    frogs[y * 40 + x] = 9;
                }
            }
        }
        Self {
            flora: vec![8; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
            fish,
            frogs,
            moisture: vec![6; 40 * 20],
        }
    }

    fn fields(&self) -> HeronFields<'_> {
        HeronFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            fish: &self.fish,
            frogs: &self.frogs,
            moisture: &self.moisture,
        }
    }
}

fn founded(seed: u64, season: Season) -> (HeronEngine, Land) {
    let land = Land::new();
    let mut engine = HeronEngine::default();
    engine.reset(seed, 40, 20);
    engine.ensure(seed, 40, 20);
    engine.on_tick(
        pt(1, 18),
        false,
        SunPhase::Dawn,
        season,
        Front::Clear,
        1,
        &[],
        land.fields(),
    );
    (engine, land)
}

fn run(
    engine: &mut HeronEngine,
    land: &Land,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        engine.on_tick(
            pt(1, 18),
            false,
            phase,
            season,
            front,
            1,
            &[],
            land.fields(),
        );
    }
}

#[test]
fn founding_claims_nest_roost_and_six_stations() {
    let (engine, _) = founded(42, Season::Spring);
    assert!(engine.founded);
    assert_eq!(engine.stations.len(), 6);
    assert_ne!(engine.nest, engine.roost);
    assert!(engine.is_nest(engine.nest));
    assert!(engine.is_roost(engine.roost));
    assert!(engine.whitewash_at(engine.nest) >= 6);
    assert!(engine.lane_cells() >= 20, "lanes driven");
}

#[test]
fn one_station_of_each_kind() {
    let (engine, _) = founded(42, Season::Spring);
    for kind in [
        HERON_STATION_MARSH,
        HERON_STATION_REED,
        HERON_STATION_POND,
        HERON_STATION_RIFFLE,
        HERON_STATION_MEADOW,
        HERON_STATION_FROG,
    ] {
        assert_eq!(engine.stations_of_kind(kind), 1, "kind {kind}");
    }
}

#[test]
fn frog_pond_scored_from_real_frogs() {
    let (engine, land) = founded(42, Season::Summer);
    let frog_station = engine
        .stations
        .iter()
        .zip(&engine.station_kinds)
        .find(|&(_, &kind)| kind == HERON_STATION_FROG)
        .map(|(&station, _)| station)
        .expect("frog station");
    let idx =
        usize::from(frog_station.y) * 40 + usize::from(frog_station.x);
    assert!(land.frogs[idx] > 0, "frog pond on frog ground");
}

#[test]
fn pond_margin_scored_from_real_fish() {
    let (engine, land) = founded(42, Season::Summer);
    let pond = engine
        .stations
        .iter()
        .zip(&engine.station_kinds)
        .find(|&(_, &kind)| kind == HERON_STATION_POND)
        .map(|(&station, _)| station)
        .expect("pond station");
    let idx = usize::from(pond.y) * 40 + usize::from(pond.x);
    assert!(land.depth[idx] >= 1, "pond margin in water");
}

#[test]
fn founding_is_deterministic() {
    let (a, _) = founded(123, Season::Spring);
    let (b, _) = founded(123, Season::Spring);
    assert_eq!(a.nest, b.nest);
    assert_eq!(a.roost, b.roost);
    assert_eq!(a.stations, b.stations);
    assert_eq!(a.station_kinds, b.station_kinds);
}

#[test]
fn activity_peaks_at_dawn_and_dusk() {
    assert_eq!(heron_activity(SunPhase::Dawn, Season::Summer), 1000);
    assert_eq!(heron_activity(SunPhase::Dusk, Season::Summer), 1000);
    assert!(
        heron_activity(SunPhase::Day, Season::Summer)
            < heron_activity(SunPhase::Dawn, Season::Summer)
    );
    assert!(
        heron_activity(SunPhase::Night, Season::Summer)
            < heron_activity(SunPhase::Day, Season::Summer)
    );
    assert!(
        heron_activity(SunPhase::Dawn, Season::Winter)
            < heron_activity(SunPhase::Dawn, Season::Summer)
    );
}

#[test]
fn feeds_through_rain_but_not_storm() {
    assert!(heron_feeds(Front::Rain, Season::Summer));
    assert!(heron_feeds(Front::Clear, Season::Winter));
    assert!(!heron_feeds(Front::Storm, Season::Summer));
    assert!(!heron_feeds(Front::Gale, Season::Spring));
}

#[test]
fn family_shape_by_season() {
    let spring = heron_family(42, Season::Spring);
    assert_eq!(spring.0, 0);
    assert_eq!(spring.1, 1, "mate in spring");
    let summer = heron_family(42, Season::Summer);
    assert!(summer.0 >= 2, "chicks in summer");
    assert_eq!(summer.1, 1);
    let autumn = heron_family(42, Season::Autumn);
    assert_eq!(autumn.1, 0, "mate leaves");
    assert!(autumn.2 >= 2, "fledglings in autumn");
    let winter = heron_family(42, Season::Winter);
    assert_eq!(winter, (0, 0, 0, 0));
}

#[test]
fn strike_chance_rewards_stock_and_season() {
    let stocked =
        heron_strike_chance(HERON_STATION_POND, 80, Season::Summer);
    let bare =
        heron_strike_chance(HERON_STATION_POND, 0, Season::Summer);
    assert!(stocked > bare);
    assert!(stocked <= 940);
    let frog_summer =
        heron_strike_chance(HERON_STATION_FROG, 40, Season::Summer);
    let frog_winter =
        heron_strike_chance(HERON_STATION_FROG, 40, Season::Winter);
    assert!(frog_summer > frog_winter);
}

#[test]
fn lane_points_capped() {
    assert_eq!(heron_lane_points(0, 0), 0);
    assert_eq!(heron_lane_points(100, 9), 30);
    assert!(heron_lane_points(16, 6) <= 30);
}

#[test]
fn station_and_prey_names() {
    assert_eq!(heron_station_name(HERON_STATION_MARSH), "shallow marsh");
    assert_eq!(heron_station_name(HERON_STATION_FROG), "frog pond");
    assert_eq!(heron_prey_name(HERON_STATION_FROG), "frog");
    assert_eq!(heron_prey_name(HERON_STATION_POND), "fish");
}

#[test]
fn patience_rate_peaks_at_dawn() {
    assert!(
        heron_patience_rate(SunPhase::Dawn, Season::Summer, Front::Clear)
            > heron_patience_rate(
                SunPhase::Night,
                Season::Summer,
                Front::Clear
            )
    );
    assert_eq!(
        heron_patience_rate(SunPhase::Dawn, Season::Summer, Front::Storm),
        0
    );
}

#[test]
fn spring_courtship_and_stick_carrying() {
    let (mut engine, land) = founded(42, Season::Spring);
    // Head in the nest watch ring.
    for _ in 0..900 {
        let nest = engine.nest;
        let head = pt(
            if nest.x <= 31 { nest.x + 7 } else { nest.x - 7 },
            nest.y,
        );
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            land.fields(),
        );
    }
    assert!(engine.courtships >= 1, "courtship stretch");
    assert!(engine.stick_trips >= 1, "sticks carried");
    assert!(engine.courtship_witnesses >= 1, "stretch witnessed");
    assert_eq!(engine.bird_counts().1, 1, "mate present");
}

#[test]
fn summer_strikes_catch_and_feed_chicks() {
    let (mut engine, land) = founded(42, Season::Spring);
    run(&mut engine, &land, 300, SunPhase::Dawn, Season::Spring, Front::Clear);
    for _ in 0..2400 {
        let pos = engine.resident_pos();
        let head = pt(
            if pos.x <= 31 { pos.x + 7 } else { pos.x - 7 },
            pos.y,
        );
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            land.fields(),
        );
    }
    assert!(engine.chicks >= 2);
    assert!(engine.stalks >= 3, "statue stalks");
    assert!(engine.strikes >= 3, "strikes uncoil");
    assert!(engine.catches >= 2, "catches land");
    assert!(engine.feedings >= 1, "chicks fed");
    assert!(engine.strike_witnesses >= 1, "strike witnessed");
    assert!(
        !engine.pending_fish_dip.is_empty()
            || !engine.pending_frog_catch.is_empty()
            || engine.fish_catches + engine.frog_catches > 0,
        "real prey feedback queued"
    );
}

#[test]
fn autumn_fledglings_disperse() {
    let (mut engine, land) = founded(42, Season::Summer);
    run(&mut engine, &land, 200, SunPhase::Dawn, Season::Summer, Front::Clear);
    run(&mut engine, &land, 800, SunPhase::Dusk, Season::Autumn, Front::Clear);
    assert!(engine.dispersals >= 2);
    assert_eq!(engine.bird_counts().1, 0, "mate gone");
    assert_eq!(engine.bird_counts().2, 0, "no chicks");
}

#[test]
fn winter_ice_closes_stations_and_leans() {
    let (mut engine, mut land) = founded(42, Season::Autumn);
    land.ice = vec![6; 40 * 20];
    run(&mut engine, &land, 300, SunPhase::Dawn, Season::Winter, Front::Frost);
    assert_eq!(engine.open_stations, 0);
    assert!(engine.ice_closures >= 1);
    assert_eq!(engine.state, HeronEngineState::Lean);
}

#[test]
fn fox_at_nest_flushes_heron() {
    let (mut engine, land) = founded(42, Season::Summer);
    let nest = engine.nest;
    let events = engine.on_tick(
        pt(1, 18),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[nest],
        land.fields(),
    );
    assert!(engine.alarms >= 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, HeronEvent::Alarm { .. }))
    );
    assert_eq!(engine.state, HeronEngineState::Alarmed);
}

#[test]
fn sprinting_head_flushes_heron() {
    let (mut engine, land) = founded(42, Season::Summer);
    let nest = engine.nest;
    engine.on_tick(
        nest,
        true,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        land.fields(),
    );
    assert!(engine.alarms >= 1);
}

#[test]
fn storm_shelters_and_tears_nest() {
    let (mut engine, land) = founded(42, Season::Summer);
    let before = engine.nest_integrity;
    for _ in 0..200 {
        engine.on_tick(
            pt(1, 18),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Storm,
            3,
            &[],
            land.fields(),
        );
    }
    assert!(engine.shelters >= 1);
    assert!(engine.nest_integrity < before);
    assert_eq!(engine.state, HeronEngineState::Sheltering);
}

#[test]
fn rain_washes_ripple_and_whitewash() {
    let (mut engine, land) = founded(42, Season::Summer);
    let nest = engine.nest;
    engine.set_sign(nest, 9);
    let whitewash_before = engine.whitewash_at(nest);
    for _ in 0..60 {
        engine.on_tick(
            pt(1, 18),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Rain,
            2,
            &[],
            land.fields(),
        );
    }
    assert!(engine.whitewash_at(nest) <= whitewash_before);
    assert_eq!(engine.ripple_cells(), 0, "rain kills ripples");
}

#[test]
fn sign_read_verb_pays() {
    let (mut engine, land) = founded(7, Season::Summer);
    let nest = engine.nest;
    for _ in 0..40 {
        engine.set_sign(nest, 9);
        engine.on_tick(
            nest,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            land.fields(),
        );
    }
    assert!(engine.sign_reads >= 1);
    assert!(engine.sign_points >= 8);
    assert!(engine.head_sign >= HERON_SIGN_FRESH);
}

#[test]
fn station_tour_latches() {
    let (mut engine, land) = founded(7, Season::Summer);
    for station in engine.stations.clone() {
        engine.on_tick(
            station,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            land.fields(),
        );
    }
    assert_eq!(engine.tours, 1);
    assert!(engine.tour_points >= 14);
}

#[test]
fn lane_follow_pays_by_span() {
    let (mut engine, land) = founded(7, Season::Summer);
    // Paint a lane row and walk it.
    for x in 5..20u16 {
        engine.set_lane(pt(x, 5), 8);
    }
    assert!(engine.lane_at(pt(10, 5)) >= HERON_LANE_MIN);
    for x in 5..20u16 {
        engine.on_tick(
            pt(x, 5),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            land.fields(),
        );
    }
    // Step off the lane to cash the follow.
    engine.on_tick(
        pt(20, 8),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        land.fields(),
    );
    assert!(engine.lane_follows >= 1);
    assert!(engine.lane_points > 0 && engine.lane_points <= 30);
}

#[test]
fn glyphs_and_wash_cover_the_heronry() {
    let (mut engine, land) = founded(42, Season::Summer);
    run(&mut engine, &land, 120, SunPhase::Dawn, Season::Summer, Front::Clear);
    assert!(matches!(engine.glyph_at(engine.nest), Some('Y' | 'H' | 'h' | 'Ĥ')));
    assert!(engine.strong_at(engine.nest));
    assert!(engine.color_at(engine.nest).is_some());
    assert!(engine.wash_at(engine.nest).is_some());
    let resident = engine.resident_pos();
    assert_eq!(engine.bird_at(resident), Some(HeronRole::Resident));
}

#[test]
fn hud_rank_and_summary() {
    let (engine, _) = founded(42, Season::Spring);
    assert!(engine.hud_label().contains("heron") || engine.hud_label().contains('🪶'));
    assert_eq!(engine.rank(), "Marsh Stranger");
    let lines = engine.summary_lines();
    assert!(lines.len() >= 4);
    assert!(lines[0].contains("Heron"));
}

#[test]
fn toggle_view_flips_and_counts() {
    let (mut engine, _) = founded(42, Season::Spring);
    assert!(engine.view);
    assert!(!engine.toggle_view());
    assert!(engine.toggle_view());
    assert_eq!(engine.toggles, 2);
}

#[test]
fn reset_preserves_view() {
    let (mut engine, _) = founded(42, Season::Spring);
    engine.toggle_view();
    engine.reset(99, 40, 20);
    assert!(!engine.view, "view survives reset");
    assert!(!engine.founded);
}

#[test]
fn state_names_and_tags() {
    assert_eq!(HeronEngineState::Stalking.tag(), "stalking");
    assert!(HeronEngineState::Lean.name().contains("open water"));
    assert_eq!(HeronRole::Resident.name(), "resident");
}

#[test]
fn game_integration_ticks_and_toggles() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    game.lives = 99;
    for _ in 0..300 {
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
        game.update();
    }
    assert!(game.heron.founded, "heronry founded in game");
    assert_eq!(game.heron.stations.len(), 6);
    let before = game.heron.view;
    handle_key_event(Key::F(6), &mut game);
    assert_ne!(game.heron.view, before, "F6 toggles");
}

#[test]
fn save_state_round_trips_heron() {
    let (mut engine, land) = founded(42, Season::Summer);
    run(&mut engine, &land, 300, SunPhase::Dawn, Season::Summer, Front::Clear);
    let json = serde_json::to_string(&engine).expect("serializes");
    let back: HeronEngine =
        serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back.nest, engine.nest);
    assert_eq!(back.stations, engine.stations);
    assert_eq!(back.catches, engine.catches);
}

#[test]
fn old_save_without_heron_defaults() {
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
        "snake_heron_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("heron");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.heron.founded);
    assert!(saved.heron.view);
}

#[test]
fn audio_and_announcement_kinds_exist() {
    use snake_game::accessibility::AnnouncementKind;
    use snake_game::audio::AudioEvent;
    let event = AudioEvent::Heron {
        moment: 2,
        detail: 12,
    };
    assert_eq!(event.name(), "heron");
    assert!(!event.notes().is_empty());
    let kind = AnnouncementKind::Heron;
    assert!(matches!(kind, AnnouncementKind::Heron));
}
