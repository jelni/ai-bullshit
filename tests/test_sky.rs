//! The sky reaches the land: flora, water, and digger soil
//! read one `Sky` value, from a mode's fixed weather or from
//! the season engine's rolling front. Regression context
//! (2027-01-02 probe): in normal play the mode weather is
//! `Clear` all run, so 600 ticks of Rain front recorded a
//! drought (flood -1, floods 0, blooms 0), Snowfall never
//! froze the water, and 600 Heatwave ticks wilted nothing.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, Sky, Theme,
    Weather,
};

fn playing_game() -> Game {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

fn land_ticks(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.update_water(0);
        game.update_flora(0, 0);
    }
}

#[test]
fn every_front_has_a_land_sky() {
    for front in Front::ALL {
        let sky = front.sky(2);
        assert!(sky.wet <= 3 && sky.heat <= 3, "{front:?}");
    }
    assert!(Front::Rain.sky(1).wet >= 2);
    assert_eq!(Front::Rain.sky(3).wet, 3, "intense rain pours");
    assert!(Front::Rain.sky(3).grow > Front::Rain.sky(1).grow);
    assert!(Front::Storm.sky(2).wet >= 2);
    assert!(Front::Heatwave.sky(1).heat >= 2);
    assert_eq!(Front::Heatwave.sky(3).heat, 3);
    assert!(
        Front::Heatwave.sky(3).wither
            > Front::Heatwave.sky(1).wither
    );
    assert!(Front::Snowfall.sky(2).freeze);
    assert!(Front::Frost.sky(2).freeze);
    assert_eq!(Front::Bloom.sky(2).wet, 1, "bloom is damp, not rain");
    assert!(Front::Bloom.sky(2).grow > Front::Clear.sky(2).grow);
    assert!(
        Front::LeafFall.sky(2).wither > Front::Clear.sky(2).wither,
        "autumn thins the meadow"
    );
    // Intensity clamps instead of panicking.
    assert_eq!(Front::Rain.sky(0), Front::Rain.sky(1));
    assert_eq!(Front::Rain.sky(9), Front::Rain.sky(3));
}

#[test]
fn mode_weather_keeps_its_original_rates() {
    // The flora grow/wither table, unchanged.
    assert_eq!(Sky::from_weather(Weather::Clear).grow, 34);
    assert_eq!(Sky::from_weather(Weather::Rain).grow, 120);
    assert_eq!(Sky::from_weather(Weather::Storm).grow, 140);
    assert_eq!(Sky::from_weather(Weather::Wildfire).wither, 140);
    assert!(Sky::from_weather(Weather::Snow).freeze);
    assert!(Sky::from_weather(Weather::Wildfire).diggers_dormant());
    assert!(Sky::from_weather(Weather::Sandstorm).diggers_dormant());
    assert!(!Sky::from_weather(Weather::Clear).diggers_dormant());
    assert!(Front::Snowfall.sky(2).diggers_dormant());
    assert!(Front::Heatwave.sky(3).diggers_dormant());
    assert!(!Front::Heatwave.sky(1).diggers_dormant());
}

#[test]
fn land_sky_prefers_mode_weather_then_the_front() {
    let mut game = playing_game();
    assert_eq!(game.weather, Weather::Clear);
    game.season.front = Front::Rain;
    game.season.intensity = 2;
    assert_eq!(game.land_sky(), Front::Rain.sky(2));
    // A mode that sets its own weather keeps it.
    game.weather = Weather::Snow;
    assert_eq!(
        game.land_sky(),
        Sky::from_weather(Weather::Snow)
    );
}

#[test]
fn rain_front_floods_and_blooms_instead_of_drought() {
    let mut game = playing_game();
    game.season.front = Front::Rain;
    game.season.intensity = 3;
    game.season.front_ticks_left = 10_000;
    land_ticks(&mut game, 600);
    assert!(game.water.flood >= 1, "flood {}", game.water.flood);
    assert!(game.water.floods >= 1);
    assert_eq!(game.water.droughts, 0, "rain is not a drought");
    assert!(game.flora.blooms >= 1, "the meadow blooms");
    let hud = game.water.hud_label();
    assert!(
        hud.contains("flood") || hud.contains("FLOOD"),
        "{hud}"
    );
}

#[test]
fn snowfall_front_freezes_the_water() {
    let mut game = playing_game();
    game.season.front = Front::Snowfall;
    game.season.front_ticks_left = 10_000;
    land_ticks(&mut game, 10);
    assert!(game.water.frozen, "snowfall skins the water");
    assert!(game.water.frozen_ticks >= 10);
    game.season.front = Front::Clear;
    land_ticks(&mut game, 2);
    assert!(!game.water.frozen, "clear sky thaws it");
}

#[test]
fn heatwave_front_wilts_and_dries() {
    let mut game = playing_game();
    game.season.front = Front::Rain;
    game.season.intensity = 3;
    game.season.front_ticks_left = 10_000;
    land_ticks(&mut game, 600);
    let flooded = game.water.flood;
    game.season.front = Front::Heatwave;
    game.season.intensity = 3;
    land_ticks(&mut game, 600);
    assert!(game.flora.wilts >= 1, "the meadow wilts");
    assert!(game.water.droughts >= 1, "seeps dry");
    assert!(
        game.water.flood < flooded,
        "heat pulls the waterline down"
    );
}

#[test]
fn damp_bloom_grows_without_flooding_or_drying() {
    let mut bloom = playing_game();
    bloom.season.front = Front::Bloom;
    bloom.season.intensity = 3;
    bloom.season.front_ticks_left = 10_000;
    land_ticks(&mut bloom, 600);
    assert_eq!(bloom.water.flood, 0);
    assert_eq!(bloom.water.floods, 0);
    assert_eq!(bloom.water.droughts, 0);

    let mut clear = playing_game();
    clear.season.front = Front::Clear;
    clear.season.front_ticks_left = 10_000;
    land_ticks(&mut clear, 600);
    assert!(
        bloom.flora.grown > clear.flora.grown,
        "bloom {} vs clear {}",
        bloom.flora.grown,
        clear.flora.grown
    );
    // A long clear spell is a dry spell: drought is real,
    // it just needs 480 dry ticks, longer than one front.
    assert!(clear.water.droughts >= 1);
}
