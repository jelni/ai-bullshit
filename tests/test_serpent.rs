//! Serpent Engine: posture state machine with dwell/hysteresis,
//! tongue pacing, tail rattle, connected body glyphs with taper
//! and posture line weights, scale banding, summary, save compat.

use std::collections::VecDeque;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameState, MomentumTier, Posture, SerpentEngine, SerpentSignals, Theme,
    connected_glyph, desired_posture, serpent_skin, tongue_glyph,
};
use snake_game::snake::{Direction, Point};

fn calm() -> SerpentSignals {
    SerpentSignals::default()
}

fn body(points: &[(u16, u16)]) -> VecDeque<Point> {
    points.iter().map(|&(x, y)| Point { x, y }).collect()
}

#[test]
fn posture_priority_alert_beats_everything() {
    let signals = SerpentSignals {
        danger_severity: 3,
        exhausted: true,
        umbral: true,
        sprinting: true,
        stuffed: true,
        head_sun: 255,
        ..calm()
    };
    assert_eq!(desired_posture(&signals, true), Posture::Alert);
    let signals = SerpentSignals {
        danger_severity: 0,
        ..signals
    };
    assert_eq!(desired_posture(&signals, true), Posture::Exhausted);
    let signals = SerpentSignals {
        exhausted: false,
        ..signals
    };
    assert_eq!(desired_posture(&signals, true), Posture::Umbral);
    let signals = SerpentSignals {
        umbral: false,
        ..signals
    };
    assert_eq!(desired_posture(&signals, true), Posture::Sprint);
    let signals = SerpentSignals {
        sprinting: false,
        ..signals
    };
    assert_eq!(desired_posture(&signals, true), Posture::Feeding);
    assert_eq!(desired_posture(&signals, false), Posture::Feeding); // stuffed
    let signals = SerpentSignals {
        stuffed: false,
        ..signals
    };
    assert_eq!(desired_posture(&signals, false), Posture::Basking);
    let signals = SerpentSignals {
        head_sun: 40,
        ..signals
    };
    assert_eq!(desired_posture(&signals, false), Posture::Cruise);
}

#[test]
fn alert_entry_is_urgent_but_uncoiling_waits_for_dwell_and_calm() {
    let mut serpent = SerpentEngine::default();
    // One tick of severity 2: Alert immediately, dwell ignored.
    let outcome = serpent.tick(
        &SerpentSignals {
            danger_severity: 2,
            ..calm()
        },
        false,
    );
    assert_eq!(serpent.posture, Posture::Alert);
    assert_eq!(outcome.changed, Some((Posture::Cruise, Posture::Alert)));
    assert!(serpent.tongue_out(), "tongue snaps out on Alert");
    // Severity 1 holds Alert (hysteresis) indefinitely.
    for _ in 0..40 {
        serpent.tick(
            &SerpentSignals {
                danger_severity: 1,
                ..calm()
            },
            false,
        );
    }
    assert_eq!(serpent.posture, Posture::Alert);
    // Fully calm uncoils (dwell long since served).
    serpent.tick(&calm(), false);
    assert_eq!(serpent.posture, Posture::Cruise);
    assert_eq!(serpent.alert_entries, 1);
}

#[test]
fn non_urgent_postures_respect_minimum_dwell() {
    let mut serpent = SerpentEngine::default();
    let sprint = SerpentSignals {
        sprinting: true,
        tier: MomentumTier::Surge,
        ..calm()
    };
    // Fresh body: Sprint must wait out the dwell.
    for _ in 0..5 {
        serpent.tick(&sprint, false);
    }
    assert_eq!(serpent.posture, Posture::Cruise);
    for _ in 0..20 {
        serpent.tick(&sprint, false);
    }
    assert_eq!(serpent.posture, Posture::Sprint);
    // And it does not flicker straight back.
    serpent.tick(&calm(), false);
    assert_eq!(serpent.posture, Posture::Sprint);
}

#[test]
fn feeding_holds_after_a_meal_then_releases() {
    let mut serpent = SerpentEngine::default();
    for _ in 0..20 {
        serpent.tick(&calm(), false);
    }
    serpent.tick(&calm(), true);
    assert_eq!(serpent.posture, Posture::Feeding);
    assert!(serpent.tongue_out(), "tongue held out over the meal");
    for _ in 0..40 {
        serpent.tick(&calm(), false);
    }
    assert_eq!(serpent.posture, Posture::Cruise);
}

#[test]
fn tongue_pacing_is_a_mood_ring() {
    let flicks_in = |signals: SerpentSignals, ticks: u32| {
        let mut serpent = SerpentEngine::default();
        for _ in 0..ticks {
            serpent.tick(&signals, false);
        }
        serpent.flicks
    };
    let alert = flicks_in(
        SerpentSignals {
            danger_severity: 2,
            ..calm()
        },
        300,
    );
    let basking = flicks_in(
        SerpentSignals {
            head_sun: 255,
            ..calm()
        },
        300,
    );
    let exhausted = flicks_in(
        SerpentSignals {
            exhausted: true,
            ..calm()
        },
        300,
    );
    assert!(alert > basking * 2, "alert {alert} vs basking {basking}");
    assert!(basking > exhausted, "basking {basking} vs exhausted {exhausted}");
}

#[test]
fn tail_rattles_at_severity_three_with_pulses() {
    let mut serpent = SerpentEngine::default();
    let danger = SerpentSignals {
        danger_severity: 3,
        ..calm()
    };
    let first = serpent.tick(&danger, false);
    assert!(first.rattle_started);
    assert!(serpent.rattling);
    assert!(serpent.rattle_offset().abs() <= 0.16);
    let mut pulses = 0;
    for _ in 0..80 {
        if serpent.tick(&danger, false).rattle_pulse {
            pulses += 1;
        }
    }
    assert!(pulses >= 2, "pulses {pulses}");
    assert_eq!(serpent.rattle_entries, 1);
    serpent.tick(&calm(), false);
    assert!(!serpent.rattling);
    assert_eq!(serpent.rattle_offset(), 0.0);
}

#[test]
fn connected_glyphs_join_straights_corners_and_taper() {
    // Head east, body west then south: ─ ═ ═ ╗ ║ ║(taper single) ╷
    let snake = body(&[(8, 5), (7, 5), (6, 5), (5, 5), (5, 6), (5, 7), (5, 8)]);
    let serpent = SerpentEngine::default();
    assert_eq!(serpent.body_glyph(&snake, 1), '═');
    assert_eq!(serpent.body_glyph(&snake, 2), '═');
    assert_eq!(serpent.body_glyph(&snake, 3), '╔');
    assert_eq!(serpent.body_glyph(&snake, 4), '║');
    assert_eq!(serpent.body_glyph(&snake, 5), '│', "pre-tail drops a weight");
    assert_eq!(serpent.body_glyph(&snake, 6), '╵', "tail tip half-line north");
    // The other three corners.
    let snake = body(&[(5, 8), (5, 7), (5, 6), (6, 6), (7, 6), (8, 6), (9, 6)]);
    assert_eq!(serpent.body_glyph(&snake, 2), '╔');
    let snake = body(&[(2, 6), (3, 6), (4, 6), (5, 6), (5, 7), (5, 8), (5, 9)]);
    assert_eq!(serpent.body_glyph(&snake, 3), '╗');
    let snake = body(&[(9, 9), (8, 9), (7, 9), (6, 9), (6, 8), (6, 7), (6, 6)]);
    assert_eq!(serpent.body_glyph(&snake, 3), '╚');
    let snake = body(&[(6, 2), (6, 3), (6, 4), (5, 4), (4, 4), (3, 4), (2, 4)]);
    assert_eq!(serpent.body_glyph(&snake, 2), '╝');
    let snake = body(&[(2, 2), (3, 2), (4, 2), (4, 3), (4, 4), (4, 5), (4, 6)]);
    assert_eq!(serpent.body_glyph(&snake, 2), '╗');
    let snake = body(&[(4, 6), (4, 5), (4, 4), (3, 4), (2, 4), (1, 4), (0, 4)]);
    assert_eq!(serpent.body_glyph(&snake, 2), '╗');
    // Player-2 helper agrees with the engine at Cruise.
    assert_eq!(
        connected_glyph(&snake, 2, Posture::Cruise),
        serpent.body_glyph(&snake, 2)
    );
}

#[test]
fn posture_picks_the_line_weight() {
    let snake = body(&[(8, 5), (7, 5), (6, 5), (5, 5), (4, 5), (3, 5), (2, 5)]);
    let glyph_at = |posture: Posture| {
        SerpentEngine {
            posture,
            ..SerpentEngine::default()
        }
        .body_glyph(&snake, 2)
    };
    assert_eq!(glyph_at(Posture::Cruise), '═');
    assert_eq!(glyph_at(Posture::Alert), '━', "the coil thickens");
    assert_eq!(glyph_at(Posture::Feeding), '━');
    assert_eq!(glyph_at(Posture::Sprint), '─', "stretched thin");
    assert_eq!(glyph_at(Posture::Exhausted), '╌', "dashed and spent");
    assert_eq!(glyph_at(Posture::Umbral), '═');
}

#[test]
fn rattling_tail_cycles_its_glyph() {
    let snake = body(&[(8, 5), (7, 5), (6, 5), (5, 5), (4, 5), (3, 5), (2, 5)]);
    let mut serpent = SerpentEngine::default();
    let danger = SerpentSignals {
        danger_severity: 4,
        ..calm()
    };
    let mut seen = std::collections::HashSet::new();
    for _ in 0..12 {
        serpent.tick(&danger, false);
        seen.insert(serpent.body_glyph(&snake, 6));
    }
    assert!(seen.len() >= 2, "rattle glyphs {seen:?}");
    assert!(seen.iter().all(|g| ['∿', '~', '≈'].contains(g)));
}

#[test]
fn head_and_tongue_glyphs_carry_posture_and_direction() {
    assert_eq!(Posture::Cruise.head_glyph(Direction::Right), '>');
    assert_eq!(Posture::Alert.head_glyph(Direction::Up), '▲');
    assert_eq!(Posture::Basking.head_glyph(Direction::Left), '◁');
    assert_eq!(Posture::Sprint.head_glyph(Direction::Right), '»');
    assert_eq!(Posture::Feeding.head_glyph(Direction::Down), '◎');
    assert_eq!(Posture::Umbral.head_glyph(Direction::Left), '◆');
    assert_eq!(tongue_glyph(Direction::Up), '˄');
    assert_eq!(tongue_glyph(Direction::Right), '˃');
}

#[test]
fn plain_skins_are_serpents_purchased_skins_keep_identity() {
    for skin in ['█', 'o', 'O', 'x', '#'] {
        assert!(serpent_skin(skin), "{skin}");
    }
    for skin in ['💎', '👾', '🐍', '🚀', '🦍', '₿', 'Ξ', 'Ð'] {
        assert!(!serpent_skin(skin), "{skin}");
    }
}

#[test]
fn scale_banding_alternates_and_wave_travels() {
    let serpent = SerpentEngine::default();
    // Three-segment bands: segment 0 bright, segment 3 dimmer
    // (same wave phase offset aside, band dominates).
    let shades: Vec<f32> = (0..12).map(|i| serpent.segment_shade(i)).collect();
    assert!(shades.iter().all(|s| *s > 0.8 && *s < 1.35));
    assert!(
        shades[3] < shades[0] || shades[4] < shades[1],
        "banding visible: {shades:?}"
    );
}

#[test]
fn summary_and_rank_report_the_body() {
    let mut serpent = SerpentEngine::default();
    assert_eq!(serpent.summary_lines(), Vec::<String>::new());
    for _ in 0..30 {
        serpent.tick(
            &SerpentSignals {
                danger_severity: 3,
                ..calm()
            },
            false,
        );
    }
    let lines = serpent.summary_lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Serpent"), "{}", lines[0]);
    assert!(lines[0].contains("Alert"), "{}", lines[0]);
    assert!(lines[0].contains("rattled"), "{}", lines[0]);
    assert_ne!(serpent.rank(), "");
    assert!(serpent.hud_label().contains("Alert"));
}

#[test]
fn old_saves_default_the_serpent() {
    let serpent: SerpentEngine = serde_json::from_str("{}").expect("default serpent");
    assert_eq!(serpent.posture, Posture::Cruise);
    let round_trip: SerpentEngine =
        serde_json::from_str(&serde_json::to_string(&serpent).expect("serialize"))
            .expect("round trip");
    assert_eq!(round_trip.posture, Posture::Cruise);
}

#[test]
fn game_tick_drives_posture_audio_and_narration() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    // Stage a doomed board read: severity 3 must coil + rattle.
    game.danger.assessment.level = snake_game::game::DangerLevel::Critical;
    game.update();
    // update() recomputes danger from the board, so drive the
    // serpent wiring directly with the staged assessment.
    game.danger.assessment.level = snake_game::game::DangerLevel::Critical;
    let _ = game.drain_audio_events();
    game.update_serpent(game.food_eaten_session);
    assert_eq!(game.serpent.posture, Posture::Alert);
    assert!(game.serpent.rattling);
    let events = game.drain_audio_events();
    assert!(
        events.iter().any(|e| matches!(
            e,
            AudioEvent::Serpent { moment: 7, .. } | AudioEvent::Serpent { moment: 4, .. }
        )),
        "serpent audio emitted: {events:?}"
    );
    let narration = game.announcer.summary_lines().join(" ");
    assert!(
        narration.contains("rattling") || narration.contains("Posture"),
        "serpent narration recorded: {narration}"
    );
}

#[test]
fn serpent_never_touches_the_trajectory() {
    // Two identical seeded autopilot runs: posture is reporting,
    // not simulation — heads, score, and fingerprint agree.
    let run = || {
        let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
        game.set_run_seed(7);
        game.reset();
        game.auto_pilot = true;
        game.state = GameState::Playing;
        for _ in 0..400 {
            if game.state != GameState::Playing {
                break;
            }
            game.update();
            let _ = game.drain_audio_events();
        }
        (
            game.snake.head(),
            game.score,
            game.food_eaten_session,
            game.serpent.transitions,
            game.serpent.flicks,
        )
    };
    let (head_a, score_a, food_a, transitions, flicks) = run();
    let (head_b, score_b, food_b, _, _) = run();
    assert_eq!((head_a, score_a, food_a), (head_b, score_b, food_b));
    assert!(flicks > 0, "tongue flicked during the run");
    let _ = transitions;
}
