//! Season Engine: the year turns, fronts roll, weather is
//! banked and spent (see `src/game/season.rs`). Regression
//! context: playtest `SinglePlayer` seed 3's biome never shifted
//! in 1031 ticks and the `Weather` enum never changed in normal
//! play — the environment had no clock of its own.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    ATTUNE_COST, AttuneRefusal, Difficulty, Front, Game, GameMode,
    GameState, SEASON_LENGTH_TICKS, SEASON_SETTLING_TICKS, Season,
    SeasonEngine, SeasonEvent, Theme,
};
use snake_game::snake::Point;

fn engine() -> SeasonEngine {
    let mut season = SeasonEngine::default();
    season.reset(42);
    season
}

#[test]
fn seasons_turn_in_order_with_distinct_faces() {
    assert_eq!(Season::Spring.next(), Season::Summer);
    assert_eq!(Season::Summer.next(), Season::Autumn);
    assert_eq!(Season::Autumn.next(), Season::Winter);
    assert_eq!(Season::Winter.next(), Season::Spring);
    let glyphs: Vec<char> = Season::ALL.iter().map(|s| s.glyph()).collect();
    for (i, glyph) in glyphs.iter().enumerate() {
        assert!(!glyphs[..i].contains(glyph));
    }
}

#[test]
fn front_tables_are_seasonal() {
    let winter: Vec<Front> =
        Front::table(Season::Winter).iter().map(|(f, _)| *f).collect();
    assert!(winter.contains(&Front::Snowfall));
    assert!(winter.contains(&Front::Frost));
    assert!(!winter.contains(&Front::Heatwave));
    let summer: Vec<Front> =
        Front::table(Season::Summer).iter().map(|(f, _)| *f).collect();
    assert!(summer.contains(&Front::Heatwave));
    assert!(!summer.contains(&Front::Snowfall));
    for season in Season::ALL {
        assert!(
            Front::table(season)
                .iter()
                .any(|(front, _)| *front == Front::Clear),
            "{season:?} needs clear spells"
        );
    }
}

#[test]
fn opening_front_is_the_clear_settling_spell() {
    let season = engine();
    assert_eq!(season.front, Front::Clear);
    assert_eq!(season.front_ticks_left, SEASON_SETTLING_TICKS);
    assert_eq!(season.season_ticks_left, SEASON_LENGTH_TICKS);
    assert_eq!(season.exposure, 0.0);
    // Forecast is already rolled and seasonal.
    assert!(
        Front::table(season.season)
            .iter()
            .any(|(front, _)| *front == season.next_front)
    );
}

#[test]
fn seeded_start_is_deterministic_and_varies_by_seed() {
    let mut a = SeasonEngine::default();
    a.reset(7);
    let mut b = SeasonEngine::default();
    b.reset(7);
    assert_eq!(a.season, b.season);
    assert_eq!(a.next_front, b.next_front);
    assert_eq!(a.wind, b.wind);
    let starts: Vec<Season> = (1..=16)
        .map(|seed| {
            let mut season = SeasonEngine::default();
            season.reset(seed);
            season.season
        })
        .collect();
    assert!(starts.iter().any(|s| *s != starts[0]), "seeds vary the year");
}

#[test]
fn forecast_arrives_and_a_new_forecast_rolls() {
    let mut season = engine();
    season.next_front = Front::Rain;
    season.next_intensity = 2;
    season.front_ticks_left = 1;
    let events = season.tick();
    assert_eq!(season.front, Front::Rain);
    assert_eq!(season.intensity, 2);
    assert_eq!(season.fronts_seen, 1);
    assert!(events.iter().any(|event| matches!(
        event,
        SeasonEvent::FrontArrived {
            front: Front::Rain,
            intensity: 2
        }
    )));
    assert!(season.front_ticks_left >= 240);
}

#[test]
fn forecast_warning_fires_once_inside_the_window() {
    let mut season = engine();
    season.next_front = Front::Storm;
    season.front_ticks_left = 61;
    assert!(
        !season
            .tick()
            .iter()
            .any(|e| matches!(e, SeasonEvent::ForecastWarning { .. }))
    );
    let warned = season.tick();
    assert!(warned.iter().any(|e| matches!(
        e,
        SeasonEvent::ForecastWarning {
            front: Front::Storm
        }
    )));
    assert!(
        !season
            .tick()
            .iter()
            .any(|e| matches!(e, SeasonEvent::ForecastWarning { .. })),
        "warning must not repeat"
    );
}

#[test]
fn season_turns_on_the_clock_and_counts_years() {
    let mut season = engine();
    season.season = Season::Winter;
    season.season_ticks_left = 1;
    season.front_ticks_left = 300;
    let events = season.tick();
    assert_eq!(season.season, Season::Spring);
    assert_eq!(season.seasons_turned, 1);
    assert_eq!(season.years, 1);
    assert_eq!(season.season_ticks_left, SEASON_LENGTH_TICKS);
    assert!(events.iter().any(|e| matches!(
        e,
        SeasonEvent::SeasonTurned {
            season: Season::Spring
        }
    )));
}

#[test]
fn exposure_banks_in_weather_and_decays_in_clear() {
    let mut season = engine();
    season.front = Front::Rain;
    season.intensity = 3;
    season.front_ticks_left = 300;
    for _ in 0..200 {
        season.tick();
    }
    assert!(season.exposure > ATTUNE_COST, "200t of rain banks a verb");
    assert!(season.attune_ready());
    season.front = Front::Clear;
    let banked = season.exposure;
    for _ in 0..100 {
        season.tick();
    }
    assert!(season.exposure < banked, "clear sky decays the bank");
}

#[test]
fn attune_ready_chimes_once_per_charge() {
    let mut season = engine();
    season.front = Front::Gale;
    season.intensity = 3;
    season.front_ticks_left = 300;
    season.exposure = ATTUNE_COST - 0.1;
    let first = season.tick();
    assert!(
        first
            .iter()
            .any(|e| matches!(e, SeasonEvent::AttuneReady))
    );
    let second = season.tick();
    assert!(
        !second
            .iter()
            .any(|e| matches!(e, SeasonEvent::AttuneReady))
    );
}

#[test]
fn attune_spends_exposure_and_cools_down() {
    let mut season = engine();
    season.front = Front::Storm;
    assert_eq!(
        season.attune(),
        Err(AttuneRefusal::NotEnoughExposure)
    );
    season.exposure = 80.0;
    let attunement = season.attune().expect("banked exposure attunes");
    assert_eq!(attunement.front, Front::Storm);
    assert!((season.exposure - 30.0).abs() < f32::EPSILON);
    assert_eq!(season.attunements, 1);
    season.exposure = 90.0;
    assert_eq!(season.attune(), Err(AttuneRefusal::CoolingDown));
    assert_eq!(season.refused, 2);
}

#[test]
fn precip_is_deterministic_and_scales_with_intensity() {
    let mut season = engine();
    season.front = Front::Snowfall;
    season.intensity = 1;
    let light = (1..19)
        .flat_map(|y| (1..39).map(move |x| (x, y)))
        .filter(|(x, y)| season.precip_at(*x, *y, 100))
        .count();
    season.intensity = 3;
    let heavy = (1..19)
        .flat_map(|y| (1..39).map(move |x| (x, y)))
        .filter(|(x, y)| season.precip_at(*x, *y, 100))
        .count();
    assert!(heavy > light, "intensity thickens precip: {light} -> {heavy}");
    assert!(light > 0);
    // Same cell, same tick, same answer: replays agree.
    assert_eq!(
        season.precip_at(10, 10, 100),
        season.precip_at(10, 10, 100)
    );
    season.front = Front::Clear;
    assert!(!season.precip_at(10, 10, 100));
}

#[test]
fn hud_label_shows_sky_exposure_and_forecast() {
    let mut season = engine();
    season.season = Season::Winter;
    season.front = Front::Snowfall;
    season.front_ticks_left = 55;
    season.next_front = Front::Frost;
    season.exposure = 72.0;
    let label = season.hud_label();
    assert!(label.contains("Winter"), "{label}");
    assert!(label.contains("Snowfall"), "{label}");
    assert!(label.contains("next Frost 55t"), "{label}");
    assert!(label.contains("[J attune!]"), "{label}");
}

#[test]
fn summary_and_rank_reflect_the_year() {
    let mut season = engine();
    assert!(season.summary_lines().is_empty(), "quiet sky stays quiet");
    season.fronts_seen = 4;
    season.seasons_turned = 2;
    season.attunements = 3;
    season.points_total = 90;
    assert_eq!(season.rank(), "Front Runner");
    assert!(season.summary_lines()[0].contains("4 front(s)"));
}

#[test]
fn mode_support_matches_the_arena_set() {
    assert!(SeasonEngine::mode_supported(GameMode::SinglePlayer));
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn rain_attunement_washes_mines_and_pays() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.season.front = Front::Rain;
    game.season.exposure = 60.0;
    game.mines.insert(Point {
        x: head.x + 2,
        y: head.y,
    });
    game.mines.insert(Point { x: 1, y: 1 });
    let score_before = game.score;
    assert!(game.attune_season());
    assert_eq!(game.mines.len(), 1, "only the near mine washes away");
    assert!(game.score > score_before);
    assert_eq!(game.season.attunements, 1);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|e| matches!(e, AudioEvent::Season { moment: 2, .. }))
    );
}

#[test]
fn storm_attunement_shatters_obstacles() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.season.front = Front::Storm;
    game.season.exposure = 60.0;
    game.obstacles.insert(Point {
        x: head.x + 1,
        y: head.y,
    });
    assert!(game.attune_season());
    assert!(
        !game.obstacles.contains(&Point {
            x: head.x + 1,
            y: head.y
        })
    );
}

#[test]
fn refused_attunement_explains_itself() {
    let mut game = playing_game();
    game.season.exposure = 0.0;
    assert!(!game.attune_season());
    assert_eq!(game.season.refused, 1);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|e| matches!(e, AudioEvent::Season { moment: 3, .. }))
    );
    assert!(
        game.announcer
            .latest()
            .is_some_and(|a| a.text.contains("exposure"))
    );
}

#[test]
fn heatwave_drains_stamina_off_turf_only() {
    let mut game = playing_game();
    game.season.front = Front::Heatwave;
    game.season.front_ticks_left = 300;
    game.momentum.stamina = 80.0;
    // Head starts off turf: the sky bakes.
    game.update_season();
    assert!(game.momentum.stamina < 80.0);
}

#[test]
fn snowfall_freezes_ink_in_place() {
    let mut game = playing_game();
    game.season.front = Front::Snowfall;
    game.season.front_ticks_left = 300;
    game.territory.width = game.width;
    game.territory.height = game.height;
    let cells = usize::from(game.width) * usize::from(game.height);
    game.territory.owners = vec![1; cells];
    game.territory.ttl = vec![100; cells];
    game.territory.fortified = vec![false; cells];
    game.update_season();
    assert_eq!(game.territory.ttl[0], 101, "frozen ink does not fade");
}

#[test]
fn season_state_round_trips_through_serde() {
    let mut season = engine();
    season.front = Front::Gale;
    season.exposure = 33.0;
    season.attunements = 2;
    let json = serde_json::to_string(&season).expect("serialize");
    let back: SeasonEngine = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.front, Front::Gale);
    assert_eq!(back.attunements, 2);
    assert!((back.exposure - 33.0).abs() < f32::EPSILON);
    // Old saves without the field default cleanly.
    let empty: SeasonEngine =
        serde_json::from_str("{}").expect("old save defaults");
    assert_eq!(empty.front, Front::Clear);
}
