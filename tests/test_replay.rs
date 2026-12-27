//! Replay Theater tests (see `src/game/replay.rs`).
//!
//! Regression target: runs lasted thousands of ticks — combo
//! chains, arena shifts, rival knockouts, contract beats — then
//! collapsed into a static summary card. The ghost recording could
//! race you but could not be watched, scrubbed, or shared. Every
//! run must now record a faithful film with detected highlights,
//! play back with transport controls, persist last/best, and
//! round-trip through a checksummed share code.

use snake_game::game::{
    Difficulty, Game, GameMode, GameState, HighlightKind, ReplayAction, ReplayInput, ReplaySlot,
    ReplaySnapshot, ReplayTheater, RivalFrame, Theme, decode_share_code, encode_share_code,
    filtered_menu_items, replay_event,
};
use snake_game::snake::Point;

fn snapshot(tick: u16) -> ReplaySnapshot {
    ReplaySnapshot {
        head: Point {
            x: 5 + tick % 20,
            y: 10,
        },
        len: 6,
        food: Point { x: 30, y: 5 },
        bonus: Some(Point { x: 12, y: 15 }),
        score: u32::from(tick) * 10,
        food_eaten: u32::from(tick) / 10,
        lives: 3,
        combo: 0,
        level: 1,
        rivals: vec![RivalFrame {
            head: Point {
                x: 35 - tick % 10,
                y: 14,
            },
            len: 5,
            alive: true,
            personality: 0,
        }],
        walls: vec![Point { x: 20, y: 8 }, Point { x: 20, y: 9 }],
        events: 0,
    }
}

/// A 300-tick film with a combo peak, arena shift, rival knockout,
/// contract, near miss, and a death at the end.
fn filmed_theater() -> ReplayTheater {
    let mut theater = ReplayTheater::default();
    theater.begin(GameMode::SinglePlayer, 40, 20);
    for tick in 1..=300u16 {
        let mut snap = snapshot(tick);
        match tick {
            50 => snap.combo = 5,
            100 => snap.events = replay_event::ARENA_SHIFT,
            150 => snap.events = replay_event::RIVAL_DOWN,
            200 => snap.events = replay_event::CONTRACT,
            250 => {
                snap.combo = 4;
                snap.events = replay_event::NEAR_MISS;
            },
            300 => snap.events = replay_event::DIED,
            _ => {},
        }
        theater.record(snap);
    }
    let (recording, new_best) = theater
        .finish(3000, 30, "wall", false)
        .expect("finished film");
    assert!(new_best);
    assert_eq!(recording.frames.len(), 300);
    theater
}

#[test]
fn recording_detects_highlights_and_finishes() {
    let theater = filmed_theater();
    let recording = theater.last.as_ref().expect("last run");
    let kinds: Vec<HighlightKind> = recording.highlights.iter().map(|h| h.kind).collect();
    assert!(kinds.contains(&HighlightKind::Combo), "{kinds:?}");
    assert!(kinds.contains(&HighlightKind::ArenaShift));
    assert!(kinds.contains(&HighlightKind::RivalDown));
    assert!(kinds.contains(&HighlightKind::Contract));
    assert!(kinds.contains(&HighlightKind::NearMiss));
    assert!(kinds.contains(&HighlightKind::Death));
    assert_eq!(recording.cause, "wall");
    assert_eq!(recording.duration_label(), "0:30");
    assert!(theater.new_best);
    assert!(theater.best.is_some());
}

#[test]
fn wall_snapshots_are_deduplicated() {
    let theater = filmed_theater();
    let recording = theater.last.as_ref().expect("last run");
    // Same two walls every tick: one snapshot for the whole film.
    assert_eq!(recording.wall_snapshots.len(), 1);
    assert_eq!(recording.walls_at(123).len(), 2);
}

#[test]
fn body_rebuilds_from_head_trail_and_stops_at_teleports() {
    let mut theater = ReplayTheater::default();
    theater.begin(GameMode::SinglePlayer, 40, 20);
    for x in 10..=19u16 {
        let mut snap = snapshot(x);
        snap.head = Point { x, y: 10 };
        snap.len = 5;
        theater.record(snap);
    }
    // Respawn teleport across the board.
    let mut snap = snapshot(1);
    snap.head = Point { x: 3, y: 3 };
    snap.len = 5;
    theater.record(snap);
    theater.finish(100, 5, "self", false);
    let recording = theater.last.as_ref().expect("last run");
    let body = recording.body_at(9);
    assert_eq!(body.len(), 5);
    assert_eq!(body[0], Point { x: 19, y: 10 });
    assert_eq!(body[4], Point { x: 15, y: 10 });
    // After the teleport the trail restarts: no streak across.
    assert_eq!(recording.body_at(10), vec![Point { x: 3, y: 3 }]);
}

#[test]
fn board_lines_render_the_recorded_moment() {
    let theater = filmed_theater();
    let recording = theater.last.as_ref().expect("last run");
    let lines = recording.board_lines(60);
    assert_eq!(lines.len(), 20);
    assert!(lines.iter().all(|line| line.chars().count() == 40));
    let joined = lines.join("\n");
    assert!(joined.contains('@'), "player head");
    assert!(joined.contains('*'), "food");
    assert!(joined.contains('$'), "bonus");
    assert!(joined.contains('V'), "rival Vex");
    assert!(joined.contains('#'), "border/walls");
}

#[test]
fn timeline_marks_highlights_and_playhead() {
    let theater = filmed_theater();
    let recording = theater.last.as_ref().expect("last run");
    let bar = recording.timeline(150, 64);
    assert_eq!(bar.chars().count(), 64);
    assert!(bar.contains('|'));
    assert!(bar.contains('X'), "death marker: {bar}");
}

#[test]
fn transport_controls_seek_step_and_change_speed() {
    let mut theater = filmed_theater();
    theater.open(GameState::Menu);
    assert!(theater.playing);
    assert_eq!(theater.cursor_index(), 0);
    theater.handle_input(ReplayInput::SeekForward);
    assert_eq!(theater.cursor_index(), 100);
    theater.handle_input(ReplayInput::SeekBack);
    assert_eq!(theater.cursor_index(), 0);
    theater.handle_input(ReplayInput::TogglePlay);
    assert!(!theater.playing);
    theater.handle_input(ReplayInput::StepForward);
    assert_eq!(theater.cursor_index(), 1);
    theater.handle_input(ReplayInput::StepBack);
    assert_eq!(theater.cursor_index(), 0);
    assert_eq!(theater.speed(), 1.0);
    theater.handle_input(ReplayInput::SpeedUp);
    assert_eq!(theater.speed(), 2.0);
    theater.handle_input(ReplayInput::SpeedDown);
    theater.handle_input(ReplayInput::SpeedDown);
    assert_eq!(theater.speed(), 0.5);
    // Playback advance scales with speed and stops at the end.
    theater.handle_input(ReplayInput::Restart);
    theater.advance(10.0);
    assert_eq!(theater.cursor_index(), 5);
    theater.advance(100_000.0);
    assert!(!theater.playing);
    assert_eq!(theater.cursor_index(), 299);
    // Play at the end rewinds.
    theater.handle_input(ReplayInput::TogglePlay);
    assert!(theater.playing);
    assert_eq!(theater.cursor_index(), 0);
}

#[test]
fn highlight_jumps_land_on_detected_moments() {
    let mut theater = filmed_theater();
    theater.open(GameState::Menu);
    let action = theater.handle_input(ReplayInput::NextHighlight);
    let ReplayAction::Highlight(highlight) = action else {
        panic!("expected highlight jump, got {action:?}");
    };
    assert_eq!(highlight.kind, HighlightKind::Combo);
    assert_eq!(theater.cursor_index(), 49);
    let action = theater.handle_input(ReplayInput::NextHighlight);
    assert!(matches!(action, ReplayAction::Highlight(h) if h.kind == HighlightKind::ArenaShift));
    let action = theater.handle_input(ReplayInput::PrevHighlight);
    assert!(matches!(action, ReplayAction::Highlight(h) if h.kind == HighlightKind::Combo));
}

#[test]
fn advance_reports_crossed_highlights() {
    let mut theater = filmed_theater();
    theater.open(GameState::Menu);
    theater.handle_input(ReplayInput::SeekForward); // tick 101, past arena shift
    theater.cursor = 98.0;
    let crossed = theater.advance(5.0).expect("crossed arena shift");
    assert_eq!(crossed.kind, HighlightKind::ArenaShift);
}

#[test]
fn bot_runs_never_take_the_best_slot() {
    let mut theater = filmed_theater();
    theater.begin(GameMode::SinglePlayer, 40, 20);
    for tick in 1..=50u16 {
        theater.record(snapshot(tick));
    }
    let (_recording, new_best) = theater
        .finish(999_999, 99, "wall", true)
        .expect("bot film");
    assert!(!new_best);
    assert_eq!(theater.best.as_ref().expect("best").score, 3000);
    assert_eq!(theater.last.as_ref().expect("last").score, 999_999);
    // Slot switching shows best, then last again.
    theater.open(GameState::Menu);
    theater.handle_input(ReplayInput::SwitchSlot);
    assert_eq!(theater.slot, ReplaySlot::Best);
    assert_eq!(theater.current().expect("current").score, 3000);
    theater.handle_input(ReplayInput::SwitchSlot);
    assert_eq!(theater.current().expect("current").score, 999_999);
}

#[test]
fn share_code_round_trips_the_whole_film() {
    let theater = filmed_theater();
    let recording = theater.last.as_ref().expect("last run");
    let code = encode_share_code(recording);
    assert!(code.starts_with("SNAKE-REPLAY-1."));
    let decoded = decode_share_code(&code).expect("decode");
    assert_eq!(&decoded, recording);
}

#[test]
fn share_code_rejects_damage_and_garbage() {
    let theater = filmed_theater();
    let code = theater.share_code().expect("code");
    assert!(decode_share_code("hello").is_err());
    assert!(decode_share_code("SNAKE-REPLAY-1.!!!").is_err());
    assert!(decode_share_code(&code[..code.len() / 2]).is_err());
    // Flip one payload character: checksum must catch it.
    let mut damaged: Vec<char> = code.chars().collect();
    let mid = damaged.len() / 2;
    damaged[mid] = if damaged[mid] == 'A' { 'B' } else { 'A' };
    let damaged: String = damaged.into_iter().collect();
    assert!(decode_share_code(&damaged).is_err());
}

#[test]
fn importing_a_share_code_cues_it_up() {
    let source = filmed_theater();
    let code = source.share_code().expect("code");
    let mut theater = ReplayTheater::default();
    assert!(!theater.has_replay());
    theater.import_share_code(&code).expect("import");
    assert!(theater.has_replay());
    assert!(theater.playing);
    assert_eq!(theater.current().expect("current").score, 3000);
    assert!(theater.import_share_code("nope").is_err());
}

#[test]
fn store_round_trips_through_json() {
    let theater = filmed_theater();
    let json = serde_json::to_string(&theater.store()).expect("serialize store");
    let mut restored = ReplayTheater::default();
    restored.load_store(serde_json::from_str(&json).expect("deserialize store"));
    assert_eq!(restored.last, theater.last);
    assert_eq!(restored.best, theater.best);
}

#[test]
fn menu_offers_the_theater() {
    let hits = filtered_menu_items("replay", false);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].label, "Replay Theater");
}

#[test]
fn real_run_records_and_plays_back_in_game() {
    let mut game = Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;
    for _ in 0..400 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(game.replay.tick > 100, "recorded {} ticks", game.replay.tick);
    // Finish the film the way run-end does, then watch it.
    game.replay.finish(game.score, game.food_eaten_session, "test", true);
    let recording = game.replay.last.as_ref().expect("film");
    assert_eq!(recording.frames.len(), game.replay.tick as usize);
    assert!(!recording.highlights.is_empty());
    game.open_replay_theater(GameState::GameOver);
    assert_eq!(game.state, GameState::ReplayTheater);
    assert!(game.replay.playing);
    for _ in 0..10 {
        game.tick_replay();
    }
    assert_eq!(game.replay.cursor_index(), 10);
    game.handle_replay_input(ReplayInput::Back);
    assert_eq!(game.state, GameState::GameOver);
    // Summary advertises the theater on the game-over card.
    assert!(
        game.replay
            .summary_lines()
            .iter()
            .any(|line| line.contains("Replay Theater"))
    );
}

#[test]
fn empty_theater_is_safe() {
    let mut game = Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal);
    game.open_replay_theater(GameState::Menu);
    assert_eq!(game.state, GameState::ReplayTheater);
    assert!(!game.replay.playing);
    game.tick_replay();
    game.handle_replay_input(ReplayInput::NextHighlight);
    game.handle_replay_input(ReplayInput::TogglePlay);
    game.handle_replay_input(ReplayInput::Back);
    assert_eq!(game.state, GameState::Menu);
}
