//! Conductor Engine: whole-game signal scoring, attack/release
//! smoothing, section form with hysteresis, arranged sequencer
//! layers/harmony, Calm-dial caps, HUD/summary, save compat.

use snake_game::audio::{Arrangement, AudioEvent, Layers, MusicSection, MusicSequencer};
use snake_game::game::{
    CalmMode, ConductorCause, ConductorEngine, ConductorSignals, Difficulty, Front, Game,
    GameState, MomentumTier, SunPhase, Theme, score_signals,
};

fn calm_signals() -> ConductorSignals {
    ConductorSignals::default()
}

fn dramatic_signals() -> ConductorSignals {
    ConductorSignals {
        snake_len: 60,
        combo: 18,
        lives: 1,
        danger_severity: 2,
        danger_score: 0.5,
        momentum_tier: MomentumTier::Overdrive,
        sprinting: true,
        umbral: true,
        front: Front::Storm,
        hunt_chase: true,
        boss_present: true,
        arena_phase: 6,
        ..ConductorSignals::default()
    }
}

#[test]
fn danger_is_heard_even_when_the_snake_is_short() {
    // The old formula relaxed as you died (short snake = quiet).
    let safe = score_signals(&calm_signals());
    let doomed = score_signals(&ConductorSignals {
        danger_severity: 4,
        danger_score: 1.0,
        lives: 1,
        ..calm_signals()
    });
    assert!(
        doomed.intensity > safe.intensity + 0.35,
        "doomed {} vs safe {}",
        doomed.intensity,
        safe.intensity
    );
    assert_eq!(doomed.cause, ConductorCause::Danger);
    assert!(doomed.tension > 0.8, "tension {}", doomed.tension);
}

#[test]
fn length_alone_cannot_pin_the_band() {
    let huge_safe = score_signals(&ConductorSignals {
        snake_len: 500,
        ..calm_signals()
    });
    assert!(
        huge_safe.intensity < 0.55,
        "length alone reached {}",
        huge_safe.intensity
    );
    // Several things true at once can reach the top.
    let dramatic = score_signals(&dramatic_signals());
    assert!(dramatic.intensity > 0.9, "dramatic {}", dramatic.intensity);
}

#[test]
fn every_subsystem_moves_the_score() {
    let base = score_signals(&calm_signals()).intensity;
    let variants = [
        ConductorSignals { combo: 20, ..calm_signals() },
        ConductorSignals { momentum_tier: MomentumTier::Overdrive, sprinting: true, ..calm_signals() },
        ConductorSignals { umbral: true, ..calm_signals() },
        ConductorSignals { front: Front::Storm, ..calm_signals() },
        ConductorSignals { hunt_chase: true, ..calm_signals() },
        ConductorSignals { boss_present: true, ..calm_signals() },
        ConductorSignals { lives: 1, ..calm_signals() },
        ConductorSignals { arena_phase: 10, ..calm_signals() },
    ];
    for signals in variants {
        assert!(
            score_signals(&signals).intensity > base + 0.03,
            "{signals:?} did not move the band"
        );
    }
    // Exhaustion pulls the band down.
    let tired = score_signals(&ConductorSignals {
        exhausted: true,
        snake_len: 60,
        ..calm_signals()
    });
    let fresh = score_signals(&ConductorSignals {
        snake_len: 60,
        ..calm_signals()
    });
    assert!(tired.intensity < fresh.intensity - 0.05);
}

#[test]
fn brightness_follows_the_sun_and_weather() {
    let noon = score_signals(&calm_signals()).brightness;
    let night = score_signals(&ConductorSignals {
        sun_phase: SunPhase::Night,
        head_sun: 30,
        ..calm_signals()
    })
    .brightness;
    let fog = score_signals(&ConductorSignals {
        front: Front::Fog,
        ..calm_signals()
    })
    .brightness;
    assert!(noon > night + 0.3, "noon {noon} night {night}");
    assert!(fog < noon);
}

#[test]
fn calm_dial_caps_the_arrangement() {
    let mut signals = dramatic_signals();
    signals.calm_mode = CalmMode::Calm;
    let calmed = score_signals(&signals);
    assert!(calmed.intensity <= 0.55 + f32::EPSILON);
    assert_eq!(calmed.cause, ConductorCause::CalmDial);
    signals.calm_mode = CalmMode::Minimal;
    assert!(score_signals(&signals).intensity <= 0.28 + f32::EPSILON);
}

#[test]
fn attack_is_fast_release_is_slow() {
    let mut engine = ConductorEngine::default();
    let start = engine.intensity;
    for _ in 0..5 {
        engine.tick(&dramatic_signals());
    }
    let risen = engine.intensity;
    assert!(risen > start + 0.3, "attack {start} -> {risen} in 5 ticks");
    for _ in 0..5 {
        engine.tick(&calm_signals());
    }
    assert!(
        engine.intensity > risen - 0.1,
        "release dropped too fast: {risen} -> {}",
        engine.intensity
    );
}

#[test]
fn dread_takes_the_podium_immediately_and_releases_after() {
    let mut engine = ConductorEngine::default();
    // Settle in Drift first.
    for _ in 0..60 {
        engine.tick(&calm_signals());
    }
    assert_eq!(engine.section, MusicSection::Drift);
    let doomed = ConductorSignals {
        danger_severity: 4,
        danger_score: 1.0,
        ..calm_signals()
    };
    let event = engine.tick(&doomed);
    assert_eq!(engine.section, MusicSection::Dread, "event {event:?}");
    assert_eq!(engine.dread_entries, 1);
    // Survive: danger clears, energy falls, the drop arrives.
    let mut saw_release = false;
    for _ in 0..400 {
        engine.tick(&calm_signals());
        if engine.section == MusicSection::Release {
            saw_release = true;
            break;
        }
    }
    assert!(saw_release, "no Release after Dread, stuck in {:?}", engine.section);
    assert!(engine.releases >= 1);
}

#[test]
fn climax_needs_sustained_drama_and_holds_with_hysteresis() {
    let mut engine = ConductorEngine::default();
    let mut saw_climax = false;
    for _ in 0..300 {
        engine.tick(&dramatic_signals());
        if engine.section == MusicSection::Climax {
            saw_climax = true;
            break;
        }
    }
    assert!(saw_climax, "never climaxed, section {:?}", engine.section);
    assert!(engine.climax_entries >= 1);
    assert!(engine.peak_intensity() > 0.72);
    // A brief dip does not drop the section instantly.
    let milder = ConductorSignals {
        danger_severity: 0,
        danger_score: 0.0,
        ..dramatic_signals()
    };
    for _ in 0..10 {
        engine.tick(&milder);
    }
    assert_eq!(engine.section, MusicSection::Climax);
}

#[test]
fn night_settles_into_nocturne_unless_umbral() {
    let mut engine = ConductorEngine::default();
    let night = ConductorSignals {
        sun_phase: SunPhase::Night,
        head_sun: 25,
        ..calm_signals()
    };
    for _ in 0..200 {
        engine.tick(&night);
    }
    assert_eq!(engine.section, MusicSection::Nocturne);
    let umbral_night = ConductorSignals {
        umbral: true,
        ..night
    };
    for _ in 0..200 {
        engine.tick(&umbral_night);
    }
    assert_ne!(engine.section, MusicSection::Nocturne);
}

#[test]
fn minimal_calm_holds_a_whisper() {
    let mut engine = ConductorEngine::default();
    let mut signals = dramatic_signals();
    signals.calm_mode = CalmMode::Minimal;
    for _ in 0..300 {
        engine.tick(&signals);
    }
    assert!(matches!(
        engine.section,
        MusicSection::Drift | MusicSection::Nocturne
    ));
    assert!(engine.intensity <= 0.3);
}

#[test]
fn sections_are_arrangement_decisions_not_volume() {
    let release = Arrangement::new(MusicSection::Release, 0.95, 0.1, 0.6, 0.18);
    let layers = Layers::for_arrangement(&release);
    assert!(layers.pad() && layers.bass());
    assert!(!layers.kick() && !layers.hats() && !layers.lead() && !layers.arp());

    let climax = Arrangement::new(MusicSection::Climax, 0.9, 0.4, 0.8, 0.12);
    let layers = Layers::for_arrangement(&climax);
    assert_eq!(layers.count(), 7, "climax layers {}", layers.names());
    assert!(layers.lead() && layers.kick() && layers.shaker());

    let dread = Arrangement::new(MusicSection::Dread, 0.6, 0.9, 0.3, 0.04);
    let layers = Layers::for_arrangement(&dread);
    assert!(layers.kick() && layers.lead() && !layers.arp() && !layers.shaker());
}

#[test]
fn arranged_bars_differ_by_section_and_stay_deterministic() {
    let sequencer = MusicSequencer::new(Theme::Classic, 0x5EED);
    let drift = Arrangement::new(MusicSection::Drift, 0.2, 0.05, 0.6, 0.14);
    let climax = Arrangement::new(MusicSection::Climax, 0.92, 0.4, 0.85, 0.12);
    let dread = Arrangement::new(MusicSection::Dread, 0.6, 0.95, 0.3, 0.04);
    let release = Arrangement::new(MusicSection::Release, 0.9, 0.05, 0.6, 0.18);

    let drift_notes = sequencer.bar_notes_arranged(0, &drift);
    let climax_notes = sequencer.bar_notes_arranged(0, &climax);
    assert!(climax_notes.len() > drift_notes.len() * 2);
    // Release at the same intensity as Climax is far sparser:
    // the drop is form, not a volume knob.
    let release_notes = sequencer.bar_notes_arranged(0, &release);
    assert!(release_notes.len() < climax_notes.len() / 2);
    // Dread's tritone color note is in the pad.
    let dread_notes = sequencer.bar_notes_arranged(0, &dread);
    let calm_dread = Arrangement::new(MusicSection::Dread, 0.6, 0.1, 0.3, 0.04);
    assert!(dread_notes.len() > sequencer.bar_notes_arranged(0, &calm_dread).len());

    let first = sequencer.render_bar_arranged(3, &climax);
    let second = sequencer.render_bar_arranged(3, &climax);
    assert_eq!(first.samples, second.samples);
    assert!(first.rms() > sequencer.render_bar_arranged(3, &drift).rms());
    assert!(first.peak() <= 1.0);
}

#[test]
fn swing_delays_offbeats() {
    let sequencer = MusicSequencer::new(Theme::Neon, 7);
    let straight = Arrangement::new(MusicSection::Groove, 0.6, 0.1, 0.7, 0.0);
    let swung = Arrangement::new(MusicSection::Groove, 0.6, 0.1, 0.7, 0.5);
    let straight_starts: Vec<f32> = sequencer
        .bar_notes_arranged(1, &straight)
        .iter()
        .map(|note| note.start)
        .collect();
    let swung_starts: Vec<f32> = sequencer
        .bar_notes_arranged(1, &swung)
        .iter()
        .map(|note| note.start)
        .collect();
    assert_eq!(straight_starts.len(), swung_starts.len());
    assert!(
        swung_starts.iter().zip(&straight_starts).any(|(a, b)| a > b),
        "swing moved nothing"
    );
    // Downbeats never move.
    assert!(swung_starts.iter().any(|&start| start == 0.0));
}

#[test]
fn conductor_event_phrases_exist_per_section() {
    for moment in 0..=6u8 {
        let event = AudioEvent::Conductor { moment, detail: 2 };
        assert_eq!(event.name(), "conductor");
        assert!(!event.notes().is_empty(), "section {moment} silent");
        assert!(event.render().rms() > 0.001);
    }
}

#[test]
fn game_ticks_the_conductor_and_hud_shows_it() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    for _ in 0..300 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
        let _ = game.drain_audio_events();
    }
    let total: u64 = game.conductor.section_ticks_total.iter().sum();
    assert!(total > 0, "conductor never ticked");
    let label = game.conductor.hud_label();
    assert!(label.contains(game.conductor.section.name()), "{label}");
    let segments = game.hud_segments();
    assert!(
        segments.iter().any(|segment| segment.key == "conductor"),
        "no conductor HUD segment"
    );
}

#[test]
fn save_round_trip_and_old_save_defaults() {
    let mut engine = ConductorEngine::default();
    for _ in 0..120 {
        engine.tick(&dramatic_signals());
    }
    let json = serde_json::to_string(&engine).expect("serialize");
    let loaded: ConductorEngine = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(loaded.section, engine.section);
    assert_eq!(loaded.transitions, engine.transitions);
    assert_eq!(loaded.section_ticks_total, engine.section_ticks_total);
    // An old save without conductor fields defaults cleanly.
    let old: ConductorEngine = serde_json::from_str("{}").expect("old save");
    assert_eq!(old.section, MusicSection::Drift);
}

#[test]
fn summary_and_rank_describe_the_form() {
    let mut engine = ConductorEngine::default();
    assert!(engine.summary_lines().is_empty());
    for _ in 0..200 {
        engine.tick(&dramatic_signals());
    }
    for _ in 0..400 {
        engine.tick(&calm_signals());
    }
    let lines = engine.summary_lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Conductor"), "{}", lines[0]);
    assert!(engine.sections_visited() >= 3, "form {:?}", engine.section_ticks_total);
    assert!(!engine.sparkline().is_empty());
    assert!(!engine.hud_label().is_empty());
}
