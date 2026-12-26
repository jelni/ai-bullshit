//! Ghost Rival: recording, racing, splits, pace, persistence shape.

use snake_game::game::ghost::{GhostFrame, GhostRival, GhostRun, GhostStore};
use snake_game::game::{Difficulty, Game, GameMode, Theme};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A recorded run sweeping right along y=10, growing and scoring.
fn sample_run(score: u32, ticks: u32) -> GhostRun {
    let frames = (0..ticks)
        .map(|t| {
            GhostFrame(
                u16::try_from(5 + t).unwrap_or(39),
                10,
                u16::try_from(3 + t / 5).unwrap_or(20),
                t * 10,
                t / 5,
            )
        })
        .collect();
    GhostRun {
        mode: GameMode::SinglePlayer,
        width: 40,
        height: 20,
        score,
        food: ticks / 5,
        ticks,
        frames,
        splits: (1..=ticks / 5).map(|i| i * 5).collect(),
    }
}

#[test]
fn recording_captures_frames_and_splits() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, None);
    for t in 0..12u16 {
        ghost.record(pt(5 + t, 10), 3, u32::from(t) * 10, u32::from(t) / 5);
    }
    assert_eq!(ghost.tick, 12);
    assert_eq!(ghost.frames.len(), 12);
    assert_eq!(ghost.splits, vec![6, 11]);
    assert!(ghost.best.is_none());
    assert!(ghost.hud_label(100, 2).is_none());
}

#[test]
fn unsupported_modes_never_record() {
    for mode in [
        GameMode::LocalMultiplayer,
        GameMode::BattleRoyale,
        GameMode::Campaign,
        GameMode::Zen,
        GameMode::Sandbox,
    ] {
        let mut ghost = GhostRival::default();
        ghost.begin(mode, 40, 20, Some(sample_run(500, 50)));
        assert!(!ghost.active, "{mode:?}");
        assert!(ghost.best.is_none(), "{mode:?}");
        assert!(ghost.record(pt(5, 5), 3, 0, 0).is_none());
        assert_eq!(ghost.tick, 0);
    }
    assert!(GhostRival::mode_supported(GameMode::Speedrun));
    assert!(GhostRival::mode_supported(GameMode::SinglePlayer));
}

#[test]
fn ghost_body_replays_recorded_length() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    for t in 0..21u16 {
        ghost.record(pt(5, 5 + t.min(10)), 3, 0, 0);
    }
    let body = ghost.ghost_body();
    // Frame 20 recorded length 3 + 20/5 = 7, head at x=25.
    assert_eq!(body.len(), 7);
    assert_eq!(body[0], pt(25, 10));
    assert_eq!(body[6], pt(19, 10));
}

#[test]
fn ghost_body_stops_at_respawn_teleport() {
    let mut run = sample_run(500, 30);
    // Teleport the trail at frame 15 (respawn across the board).
    for frame in &mut run.frames[15..] {
        frame.0 -= 12;
        frame.1 = 3;
    }
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(run));
    for _ in 0..20 {
        ghost.record(pt(5, 5), 3, 0, 0);
    }
    let body = ghost.ghost_body();
    assert!(body.iter().all(|p| p.y == 3), "no streaking: {body:?}");
    assert!(body.len() <= 5);
}

#[test]
fn splits_compare_against_ghost_splits() {
    let mut ghost = GhostRival::default();
    // Ghost ate food 1 at tick 5, food 2 at tick 10.
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    let mut split = None;
    for t in 1..=3 {
        split = ghost.record(pt(5 + t, 5), 3, 10, u32::from(t == 3));
    }
    let split = split.expect("food 1 split");
    assert_eq!(split.food, 1);
    assert_eq!(split.delta_ticks, 2); // ghost tick 5, player tick 3
    assert!(split.ahead());
    assert_eq!(ghost.last_split, Some(split));
}

#[test]
fn pace_and_hud_track_the_race() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    for _ in 0..11 {
        ghost.record(pt(5, 5), 3, 200, 3);
    }
    // Ghost frame 10: score 100, food 2.
    let pace = ghost.pace(200, 3).expect("pace");
    assert_eq!(pace.score_delta, 100);
    assert_eq!(pace.food_delta, 1);
    assert!(!pace.ghost_done);
    assert_eq!(ghost.hud_label(200, 3).unwrap(), "Ghost +100 (+1 food)");
    assert_eq!(ghost.hud_label(50, 2).unwrap(), "Ghost -50");
}

#[test]
fn hud_reports_ghost_done_and_beaten() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    for _ in 0..55 {
        ghost.record(pt(5, 5), 3, 0, 0);
    }
    assert_eq!(ghost.hud_label(400, 9).unwrap(), "Ghost done: 101 to beat");
    assert_eq!(ghost.hud_label(501, 11).unwrap(), "Ghost beaten!");
}

#[test]
fn overtakes_count_lead_changes() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    ghost.record(pt(5, 5), 3, 100, 0); // ahead of ghost frame 0 (0)
    ghost.record(pt(6, 5), 3, 0, 0); // behind frame 1 (10)
    ghost.record(pt(7, 5), 3, 100, 0); // ahead again
    assert_eq!(ghost.overtakes, 2);
    assert_eq!(ghost.ahead, Some(true));
}

#[test]
fn finish_only_promotes_qualifying_better_runs() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    for _ in 0..30 {
        ghost.record(pt(5, 5), 3, 400, 6);
    }
    assert!(ghost.finish(400, 6).is_none(), "did not beat 500");
    assert!(!ghost.new_best);

    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, Some(sample_run(500, 50)));
    for _ in 0..30 {
        ghost.record(pt(5, 5), 3, 600, 6);
    }
    let run = ghost.finish(600, 6).expect("new ghost");
    assert_eq!(run.score, 600);
    assert_eq!(run.frames.len(), 30);
    assert!(ghost.new_best);
    assert_eq!(ghost.last_run.as_ref().map(|r| r.score), Some(600));
    assert!(ghost.finish(700, 7).is_none(), "finish is once-only");
}

#[test]
fn finish_requires_minimum_food() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, None);
    for _ in 0..10 {
        ghost.record(pt(5, 5), 3, 999, 2);
    }
    assert!(ghost.finish(999, 2).is_none());
}

#[test]
fn store_keeps_best_per_mode_and_board() {
    let mut store = GhostStore::default();
    assert!(store.upsert(sample_run(500, 50)));
    assert!(!store.upsert(sample_run(400, 40)), "worse run rejected");
    assert!(store.upsert(sample_run(500, 40)), "equal score, faster wins");
    assert_eq!(
        store.get(GameMode::SinglePlayer, 40, 20).map(|r| r.ticks),
        Some(40)
    );
    assert!(store.get(GameMode::SinglePlayer, 20, 20).is_none());
    assert!(store.get(GameMode::Speedrun, 40, 20).is_none());
    // Round-trips through JSON (the on-disk format).
    let json = serde_json::to_string(&store).unwrap();
    let back: GhostStore = serde_json::from_str(&json).unwrap();
    assert_eq!(back.runs.len(), 1);
    assert_eq!(back.runs[0].frames.len(), 40);
}

#[test]
fn truncate_to_rewinds_the_recording() {
    let mut ghost = GhostRival::default();
    ghost.begin(GameMode::SinglePlayer, 40, 20, None);
    for t in 0..12u16 {
        ghost.record(pt(5 + t, 10), 3, 0, u32::from(t) / 5);
    }
    ghost.truncate_to(6);
    assert_eq!(ghost.tick, 6);
    assert_eq!(ghost.frames.len(), 6);
    assert_eq!(ghost.splits, vec![6]);
}

#[test]
fn game_records_and_races_through_update() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.reset();
    assert!(game.ghost.active);
    game.ghost.best = Some(sample_run(500, 50));
    for _ in 0..10 {
        game.update();
    }
    assert_eq!(game.ghost.tick, 10);
    assert_eq!(game.ghost.frames.len(), 10);
    assert!(!game.ghost.ghost_body().is_empty());
    assert!(game.ghost.hud_label(game.score, game.food_eaten_session).is_some());
}

#[test]
fn ghost_split_event_has_a_voice_and_popup() {
    let ahead = snake_game::audio::AudioEvent::GhostSplit { delta_ticks: 25 };
    let behind = snake_game::audio::AudioEvent::GhostSplit { delta_ticks: -25 };
    assert_eq!(ahead.name(), "ghost-split");
    assert!(!ahead.notes().is_empty());
    assert_ne!(ahead.notes()[1].midi, behind.notes()[1].midi);
}
