//! Audio engine: synthesized SFX, adaptive music, game event queue.
//!
//! Before this subsystem the game's only sound was the terminal bell,
//! fired identically for every event and sprayed into headless stdout.
//! These tests pin the replacement: every event renders audible,
//! non-clipping PCM; eating climbs in pitch with the combo; music bars
//! are deterministic, loopable, and gain layers with intensity; the
//! game queues events instead of printing BEL bytes.

use snake_game::audio::mixer::{describe, to_wav_bytes};
use snake_game::audio::{
    AudioEvent, Layers, MusicSequencer, ThemeScore, midi_freq, run_intensity,
};
use snake_game::game::{Difficulty, Game, GameState, Theme};

const ALL_EVENTS: [AudioEvent; 15] = [
    AudioEvent::Eat { combo: 0 },
    AudioEvent::BonusEat,
    AudioEvent::Hurt,
    AudioEvent::PowerUp,
    AudioEvent::OfferBanked,
    AudioEvent::OfferOpened,
    AudioEvent::LevelUp,
    AudioEvent::Died,
    AudioEvent::GameOver,
    AudioEvent::Victory,
    AudioEvent::UiMove,
    AudioEvent::UiSelect,
    AudioEvent::UiBack,
    AudioEvent::Shoot,
    AudioEvent::Explosion,
];

#[test]
fn every_event_renders_audible_non_clipping_pcm() {
    for event in ALL_EVENTS {
        let buffer = event.render();
        assert!(
            buffer.duration_seconds() > 0.03,
            "{} too short: {}",
            event.name(),
            describe(&buffer)
        );
        assert!(
            buffer.rms() > 0.01,
            "{} inaudible: {}",
            event.name(),
            describe(&buffer)
        );
        assert!(
            buffer.peak() <= 1.0,
            "{} clips: {}",
            event.name(),
            describe(&buffer)
        );
    }
}

#[test]
fn eat_pitch_climbs_the_pentatonic_ladder_with_combo() {
    let pitch = |combo| AudioEvent::Eat { combo }.notes()[0].midi;
    assert!(pitch(1) > pitch(0));
    assert!(pitch(4) > pitch(1));
    // Wraps into the next octave after five steps.
    assert!((pitch(5) - pitch(0) - 12.0).abs() < f32::EPSILON);
    // Ladder caps instead of running off into dog-whistle territory.
    assert!((pitch(100) - pitch(24)).abs() < f32::EPSILON);
}

#[test]
fn midi_freq_anchors_a4() {
    assert!((midi_freq(69.0) - 440.0).abs() < 0.01);
    assert!((midi_freq(81.0) - 880.0).abs() < 0.01);
}

#[test]
fn music_bars_are_deterministic_and_exactly_one_bar_long() {
    let sequencer = MusicSequencer::new(Theme::Neon, 42);
    let first = sequencer.render_bar(3, 0.7);
    let second = sequencer.render_bar(3, 0.7);
    assert_eq!(first.samples, second.samples);
    let expected = sequencer.score.bar_seconds();
    assert!(
        (first.duration_seconds() - expected).abs() < 0.01,
        "bar {} vs {expected}",
        describe(&first)
    );
    assert!(first.rms() > 0.01, "bar inaudible: {}", describe(&first));
    assert!(first.peak() <= 1.0);
}

#[test]
fn intensity_adds_arrangement_layers_and_energy() {
    assert_eq!(Layers::at_intensity(0.0).count(), 1);
    assert_eq!(Layers::at_intensity(1.0).count(), 4);
    let sequencer = MusicSequencer::new(Theme::Classic, 7);
    let idle = sequencer.render_bars(0, 4, 0.1);
    let frantic = sequencer.render_bars(0, 4, 0.95);
    assert!(
        frantic.rms() > idle.rms() * 1.3,
        "frantic {} should be much denser than idle {}",
        describe(&frantic),
        describe(&idle)
    );
    assert!(sequencer.bar_notes(0, 0.95).len() > sequencer.bar_notes(0, 0.1).len());
}

#[test]
fn every_theme_has_a_distinct_score() {
    let themes = [
        Theme::Classic,
        Theme::Dark,
        Theme::Retro,
        Theme::Neon,
        Theme::Ocean,
        Theme::Matrix,
        Theme::Galactic,
        Theme::Premium,
        Theme::Cyberpunk,
        Theme::Rainbow,
        Theme::Hacker,
        Theme::Blockchain,
        Theme::Esports,
        Theme::Solar,
        Theme::Metaverse,
    ];
    let mut identities = Vec::new();
    for theme in themes {
        let score = ThemeScore::for_theme(theme);
        assert!(score.bpm >= 80.0 && score.bpm <= 150.0, "{theme:?} tempo");
        assert!(score.scale.len() >= 5);
        // Degree math wraps octaves both ways.
        let len = i32::try_from(score.scale.len()).unwrap();
        assert!((score.degree(len) - score.degree(0) - 12.0).abs() < f32::EPSILON);
        assert!((score.degree(-len) - score.degree(0) + 12.0).abs() < f32::EPSILON);
        identities.push((score.root.to_bits(), score.bpm.to_bits()));
    }
    identities.sort_unstable();
    identities.dedup();
    assert!(
        identities.len() >= 12,
        "themes should mostly sound different: {identities:?}"
    );
}

#[test]
fn run_intensity_grows_with_length_combo_and_danger() {
    let start = run_intensity(3, 0, 3);
    let grown = run_intensity(50, 10, 3);
    let last_life = run_intensity(50, 10, 1);
    assert!(grown > start + 0.3, "{start} -> {grown}");
    assert!(last_life > grown);
    assert!(run_intensity(10_000, 10_000, 1) <= 1.0);
}

#[test]
fn wav_export_has_a_valid_header_and_payload() {
    let buffer = AudioEvent::LevelUp.render();
    let bytes = to_wav_bytes(&buffer);
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(bytes.len(), 44 + buffer.frames() * 4);
}

#[test]
fn game_queues_events_instead_of_belling() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game.auto_pilot = true;
    // Drive ticks until something audible happens (eating, offers, ...).
    for _ in 0..3000 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
        if !game.audio_events.is_empty() {
            break;
        }
    }
    let events = game.drain_audio_events();
    assert!(!events.is_empty(), "a played run must queue sound events");
    assert!(game.drain_audio_events().is_empty(), "drain empties the queue");
}

#[test]
fn event_queue_is_bounded_for_headless_runs() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    for _ in 0..500 {
        game.emit_audio(AudioEvent::UiMove);
    }
    assert!(game.audio_events.len() <= 64);
}

#[test]
fn banked_offers_chime_and_opening_answers() {
    use snake_game::game::PendingInterrupt;
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.queue_interrupt(PendingInterrupt::MerchantVisit);
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    let events = game.drain_audio_events();
    assert_eq!(
        events,
        vec![AudioEvent::OfferBanked, AudioEvent::LevelUp]
    );
    assert!(game.open_next_interrupt());
    assert_eq!(
        game.drain_audio_events(),
        vec![
            AudioEvent::DecisionDeck { tier: 0 },
            AudioEvent::OfferOpened
        ],
        "opening a Fresh card plays the deck tempo tick, then the offer"
    );
}
