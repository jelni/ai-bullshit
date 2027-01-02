//! Tempo Engine: difficulty keeps its identity all run long.
//! Regression context (2027-01-02 playtest probe): the old
//! `base - 5ms/food, floor 50ms` rule converged every
//! difficulty to the identical flat 50ms tick (Normal by 20
//! food, Insane by 2), and `GodMode` slowed from 30ms to 50ms on
//! its first food because its base sat under the floor.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    ConductorSignals, Difficulty, Game, GameMode, GameState, TempoTier, Theme,
    score_signals,
};

const ALL: [Difficulty; 5] = [
    Difficulty::Easy,
    Difficulty::Normal,
    Difficulty::Hard,
    Difficulty::Insane,
    Difficulty::GodMode,
];

fn playing_game(difficulty: Difficulty) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, difficulty);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn opening_rates_are_the_historical_bases() {
    let expected = [200.0, 150.0, 100.0, 60.0, 30.0];
    for (difficulty, base) in ALL.iter().zip(expected) {
        assert_eq!(difficulty.tempo_curve().rate_ms(0), base);
        let game = playing_game(*difficulty);
        assert_eq!(game.tick_rate_ms(), base, "{difficulty:?} opens changed");
    }
}

#[test]
fn eating_never_slows_the_game() {
    for difficulty in ALL {
        let curve = difficulty.tempo_curve();
        let mut previous = curve.rate_ms(0);
        for food in 1..=300 {
            let rate = curve.rate_ms(food);
            assert!(
                rate < previous,
                "{difficulty:?} food {food}: {rate} !< {previous}"
            );
            assert!(rate > curve.floor_ms, "{difficulty:?} crossed its floor");
            previous = rate;
        }
    }
    // The headline bug: GodMode's first food used to slow it.
    let mut game = playing_game(Difficulty::GodMode);
    let opening = game.tick_rate_ms();
    game.food_eaten_session = 1;
    assert!(game.tick_rate_ms() < opening);
}

#[test]
fn difficulties_stay_separated_at_every_food_count() {
    for food in [0, 2, 5, 10, 20, 40, 80, 160, 500] {
        let rates: Vec<f64> = ALL
            .iter()
            .map(|d| d.tempo_curve().rate_ms(food))
            .collect();
        for pair in rates.windows(2) {
            assert!(
                pair[0] > pair[1] + 3.0,
                "food {food}: curves converged: {rates:?}"
            );
        }
    }
    // Easy very late is still calmer than Normal mid-run.
    assert!(
        Difficulty::Easy.tempo_curve().rate_ms(100)
            > Difficulty::Normal.tempo_curve().rate_ms(30)
    );
}

#[test]
fn speed_modifiers_never_slow_a_fast_snake() {
    // Snake skin used to clamp at 30ms, slowing a GodMode snake
    // already under it.
    let mut plain = playing_game(Difficulty::GodMode);
    plain.food_eaten_session = 60;
    let mut skinned = playing_game(Difficulty::GodMode);
    skinned.food_eaten_session = 60;
    skinned.skin = '🐍';
    assert!(skinned.tick_rate_ms() < plain.tick_rate_ms());
}

#[test]
fn tiers_mark_the_curve_and_count_down() {
    let curve = Difficulty::Normal.tempo_curve();
    assert_eq!(TempoTier::from_progress(curve.progress(0)), TempoTier::Cruise);
    // Half-life food is exactly half the curve: Swift begins.
    assert_eq!(TempoTier::from_progress(curve.progress(11)), TempoTier::Swift);
    assert_eq!(
        TempoTier::from_progress(curve.progress(200)),
        TempoTier::Terminal
    );
    let to_brisk = curve.food_to_tier(0, TempoTier::Brisk).unwrap();
    assert!(curve.progress(to_brisk) >= TempoTier::Brisk.progress_threshold());
    assert!(curve.progress(to_brisk - 1) < TempoTier::Brisk.progress_threshold());
    assert_eq!(curve.food_to_tier(to_brisk, TempoTier::Brisk), None);
}

#[test]
fn crossing_a_tier_sounds_once_and_is_narrated() {
    let mut game = playing_game(Difficulty::Normal);
    game.drain_audio_events();
    // Eat across the Brisk threshold in one step.
    let brisk_at = Difficulty::Normal
        .tempo_curve()
        .food_to_tier(0, TempoTier::Brisk)
        .unwrap();
    game.food_eaten_session = brisk_at;
    game.update_tempo(0);
    let events = game.drain_audio_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AudioEvent::TempoShift { tier: 1 })),
        "no tempo shift sounded: {events:?}"
    );
    assert_eq!(game.tempo.crossings, 1);
    assert_eq!(game.tempo.peak, TempoTier::Brisk);
    // Same tier again: silent.
    game.food_eaten_session += 1;
    game.update_tempo(brisk_at);
    assert!(
        !game
            .drain_audio_events()
            .iter()
            .any(|e| matches!(e, AudioEvent::TempoShift { .. }))
    );
    // No food gained: silent even if staged past a threshold.
    game.food_eaten_session = 200;
    game.update_tempo(200);
    assert_eq!(game.tempo.crossings, 1);
}

#[test]
fn hud_shows_tempo_and_conductor_hears_it() {
    let mut game = playing_game(Difficulty::Hard);
    game.food_eaten_session = 30;
    let segments = game.hud_segments();
    let tempo = segments
        .iter()
        .find(|s| s.key == "tempo")
        .expect("tempo segment missing");
    assert!(tempo.text.contains("Tempo"), "{}", tempo.text);
    assert!(tempo.text.contains("ms"), "{}", tempo.text);

    let calm = score_signals(&ConductorSignals::default());
    let fast = score_signals(&ConductorSignals {
        tempo_tier: 4,
        ..ConductorSignals::default()
    });
    assert!(fast.intensity > calm.intensity);
    assert_eq!(game.conductor_signals().tempo_tier, game.tempo_tier().level());
}

#[test]
fn reset_clears_tempo_bookkeeping() {
    let mut game = playing_game(Difficulty::Normal);
    game.food_eaten_session = 100;
    game.update_tempo(0);
    assert!(game.tempo.crossings > 0);
    game.reset();
    assert_eq!(game.tempo.crossings, 0);
    assert_eq!(game.tempo.announced, TempoTier::Cruise);
}
