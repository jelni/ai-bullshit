//! The hunt can be heard: shaking a boss, being found, a
//! searching boss sweeping close, and standing exposed all
//! have voices, and the conductor's tension follows the hunt
//! state instead of mere boss presence.
//! Regression context (2027-01-02 playtest): the last five
//! senses slices made tracking/searching real and drawn, but
//! every turning point was silent and the music only knew a
//! boss existed.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Boss, BossType, CalmPriority, ConductorSignals, Difficulty,
    Game, GameMode, GameState, Theme, audio_priority,
    score_signals,
};
use snake_game::snake::Point;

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

fn boss_at(x: u16, y: u16) -> Boss {
    Boss {
        position: Point { x, y },
        health: 10,
        max_health: 10,
        move_timer: 0,
        shoot_timer: 0,
        kind: BossType::Charger,
        state_timer: 0,
    }
}

/// Stage a searching boss `dist` cells left of the head.
fn searching_game(dist: u16) -> Game {
    let mut game = playing_game();
    let head = game.snake.head();
    game.bosses = vec![boss_at(head.x - dist, head.y)];
    game.flora.concealed = true;
    game.flora.conceal_streak = 4;
    game.update_boss_scent();
    assert!(game.boss_scent.searching());
    game.drain_audio_events();
    game
}

#[test]
fn shaking_the_boss_sounds_like_relief() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.bosses = vec![boss_at(head.x - 6, head.y)];
    game.flora.concealed = true;
    game.flora.conceal_streak = 4;
    game.update_boss_scent();
    let events = game.drain_audio_events();
    assert!(
        events.contains(&AudioEvent::BossHunt {
            moment: 0,
            detail: 1,
        }),
        "shake in flora should exhale, got {events:?}"
    );
}

#[test]
fn being_found_stings_and_outranks_the_heartbeat() {
    let mut game = searching_game(6);
    // Break cover in plain sight, inside sight radius.
    game.flora.concealed = false;
    game.flora.conceal_streak = 0;
    game.update_boss_scent();
    let events = game.drain_audio_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AudioEvent::BossHunt { moment: 1, .. })),
        "reacquire should sting, got {events:?}"
    );
    assert_eq!(
        audio_priority(AudioEvent::BossHunt {
            moment: 1,
            detail: 1,
        }),
        CalmPriority::High
    );
    assert_eq!(
        audio_priority(AudioEvent::BossHunt {
            moment: 2,
            detail: 0,
        }),
        CalmPriority::Low
    );
}

#[test]
fn searching_close_is_a_throttled_heartbeat() {
    let mut game = searching_game(4);
    let mut heartbeats = 0;
    for _ in 0..60 {
        game.update_boss_scent();
        heartbeats += game
            .drain_audio_events()
            .iter()
            .filter(|e| {
                matches!(e, AudioEvent::BossHunt { moment: 2, .. })
            })
            .count();
    }
    assert!(heartbeats >= 2, "heartbeat should repeat");
    assert!(
        heartbeats <= 8,
        "heartbeat must be throttled, got {heartbeats} in 60 ticks"
    );
    assert!(game.boss_scent.hunt_cues >= 2);
}

#[test]
fn conductor_tension_follows_the_hunt_state() {
    let tension = |level: u8| {
        score_signals(&ConductorSignals {
            boss_present: level > 0,
            boss_hunt: level,
            ..ConductorSignals::default()
        })
        .tension
    };
    assert!(tension(1) > tension(0));
    assert!(tension(2) > tension(1), "losing the trail tightens");
    assert!(tension(3) > tension(2), "searching tightens more");
    assert!(tension(4) > tension(3), "searching close tightest");
}

#[test]
fn hunt_level_reads_the_live_state() {
    let mut game = playing_game();
    assert_eq!(game.boss_hunt_level(), 0);
    let head = game.snake.head();
    game.bosses = vec![boss_at(head.x - 12, head.y)];
    assert_eq!(game.boss_hunt_level(), 1);
    let mut searching = searching_game(12);
    assert_eq!(searching.boss_hunt_level(), 3);
    searching.bosses = vec![boss_at(head.x - 4, head.y)];
    assert_eq!(searching.boss_hunt_level(), 4);
}

#[test]
fn every_hunt_moment_renders_audibly_and_distinctly() {
    let mut renders = Vec::new();
    for moment in 0..=3u8 {
        let pcm = AudioEvent::BossHunt { moment, detail: 2 }.render();
        assert!(!pcm.samples.is_empty());
        assert!(
            pcm.samples.iter().any(|s| s.abs() > 0.05),
            "moment {moment} rendered near-silent"
        );
        renders.push(pcm.samples);
    }
    for i in 0..renders.len() {
        for j in (i + 1)..renders.len() {
            assert_ne!(renders[i], renders[j]);
        }
    }
    assert_eq!(
        AudioEvent::BossHunt { moment: 0, detail: 0 }.name(),
        "boss-hunt"
    );
}
