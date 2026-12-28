//! Input Engine: governed turn buffer, accounted rejections,
//! intent preview, stale expiry, latency accounting.

use std::collections::VecDeque;

use snake_game::game::{
    Difficulty, Game, GameState, InputEngine, MAX_BUFFERED_TURNS, OfferOutcome, RejectReason,
    STALE_AFTER_TICKS, Theme,
};
use snake_game::snake::{Direction, Point};

fn queue(dirs: &[Direction]) -> VecDeque<Direction> {
    dirs.iter().copied().collect()
}

#[test]
fn fast_triple_turn_lands_whole() {
    // The pre-engine buffer capped at 2 and ate the third press.
    let mut engine = InputEngine::default();
    for (len, dir) in [Direction::Left, Direction::Down, Direction::Right]
        .into_iter()
        .enumerate()
    {
        let outcome = engine.offer(dir, Direction::Up, len, 10);
        assert!(matches!(outcome, OfferOutcome::Accepted { .. }));
    }
    assert_eq!(engine.accepted, 3);
    assert_eq!(engine.buffered_turns, 2);
    assert_eq!(engine.peak_buffer, 3);
    assert_eq!(engine.rejected(), 0);
}

#[test]
fn burst_past_capacity_is_accounted_not_silent() {
    let mut engine = InputEngine::default();
    let mut len = 0;
    let mut outcomes = Vec::new();
    for dir in [
        Direction::Left,
        Direction::Down,
        Direction::Right,
        Direction::Up,
        Direction::Left,
        Direction::Down,
    ] {
        let outcome = engine.offer(dir, Direction::Up, len, 10);
        if matches!(outcome, OfferOutcome::Accepted { .. }) {
            len += 1;
        }
        outcomes.push(outcome);
    }
    assert_eq!(len, MAX_BUFFERED_TURNS);
    assert_eq!(
        outcomes[4],
        OfferOutcome::Rejected(RejectReason::BufferFull)
    );
    assert_eq!(engine.rejected_full, 2);
    assert_eq!(engine.pressed, 6);
    // The rejection flashes, with the wanted direction attached.
    assert_eq!(
        engine.active_reject(10),
        Some((RejectReason::BufferFull, Direction::Down))
    );
    assert_eq!(engine.active_reject(10 + 6), None);
}

#[test]
fn reversal_and_same_direction_are_refused_with_reasons() {
    let mut engine = InputEngine::default();
    assert_eq!(
        engine.offer(Direction::Down, Direction::Up, 0, 0),
        OfferOutcome::Rejected(RejectReason::Opposite)
    );
    assert_eq!(
        engine.offer(Direction::Up, Direction::Up, 0, 0),
        OfferOutcome::Rejected(RejectReason::SameDirection)
    );
    // Against the queued tail, not the live direction.
    assert!(matches!(
        engine.offer(Direction::Left, Direction::Up, 0, 0),
        OfferOutcome::Accepted { .. }
    ));
    assert_eq!(
        engine.offer(Direction::Right, Direction::Up, 1, 0),
        OfferOutcome::Rejected(RejectReason::Opposite)
    );
    assert_eq!(engine.rejected_opposite, 2);
    assert_eq!(engine.rejected_same, 1);
}

#[test]
fn latency_is_measured_press_to_applied() {
    let mut engine = InputEngine::default();
    engine.offer(Direction::Left, Direction::Up, 0, 100);
    engine.offer(Direction::Down, Direction::Up, 1, 100);
    assert!(engine.note_applied(Direction::Left, 101));
    assert!(engine.note_applied(Direction::Down, 102));
    assert_eq!(engine.applied, 2);
    assert!((engine.mean_latency() - 1.5).abs() < f64::EPSILON);
    assert_eq!(engine.latency_max, 2);
}

#[test]
fn stale_intent_expires_instead_of_firing() {
    let mut engine = InputEngine::default();
    engine.offer(Direction::Left, Direction::Up, 0, 0);
    assert!(!engine.front_is_stale(STALE_AFTER_TICKS));
    assert!(engine.front_is_stale(STALE_AFTER_TICKS + 1));
    engine.note_expired();
    assert_eq!(engine.expired, 1);
    assert!(!engine.front_is_stale(STALE_AFTER_TICKS + 100));
}

#[test]
fn desync_resyncs_instead_of_corrupting_stats() {
    let mut engine = InputEngine::default();
    engine.offer(Direction::Left, Direction::Up, 0, 0);
    // Queue cleared elsewhere (death/reflex): next offer sees a
    // shorter queue and drops stale metadata.
    let outcome = engine.offer(Direction::Right, Direction::Up, 0, 5);
    assert!(matches!(outcome, OfferOutcome::Accepted { .. }));
    assert!(engine.note_applied(Direction::Right, 6));
    assert_eq!(engine.applied, 1);
    // Applied turn that was never offered: resync, no panic.
    assert!(!engine.note_applied(Direction::Down, 7));
}

#[test]
fn preview_projects_queued_cells_and_ghost() {
    let cells = InputEngine::preview(
        Point { x: 20, y: 10 },
        Direction::Up,
        &queue(&[Direction::Left, Direction::Down]),
        40,
        20,
        false,
    );
    assert_eq!(cells.len(), 3);
    assert_eq!(cells[0].point, Point { x: 19, y: 10 });
    assert_eq!(cells[0].dir, Direction::Left);
    assert!(!cells[0].ghost);
    assert_eq!(cells[1].point, Point { x: 19, y: 11 });
    assert_eq!(cells[2].point, Point { x: 19, y: 12 });
    assert!(cells[2].ghost);
    assert!(!cells[2].blocked_next);
}

#[test]
fn preview_marks_wall_impact_and_wraps_when_asked() {
    // Heading up two cells from the top wall, queueing straight
    // into it via a left-then-up jog.
    let cells = InputEngine::preview(
        Point { x: 5, y: 1 },
        Direction::Left,
        &queue(&[Direction::Up]),
        40,
        20,
        false,
    );
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].point, Point { x: 5, y: 0 });
    assert!(cells[0].blocked_next);

    let wrapped = InputEngine::preview(
        Point { x: 5, y: 0 },
        Direction::Up,
        &queue(&[Direction::Left]),
        40,
        20,
        true,
    );
    assert_eq!(wrapped[0].point, Point { x: 4, y: 0 });
    assert_eq!(wrapped[1].point, Point { x: 3, y: 0 });
    assert!(!wrapped[1].blocked_next);
}

#[test]
fn hud_and_summary_speak_only_after_first_press() {
    let mut engine = InputEngine::default();
    assert_eq!(engine.hud_label(&queue(&[]), 0), "");
    assert_eq!(engine.summary_lines().len(), 0);
    engine.offer(Direction::Left, Direction::Up, 0, 0);
    let label = engine.hud_label(&queue(&[Direction::Left]), 0);
    assert!(label.contains('▰'), "label: {label}");
    assert!(label.contains('←'), "label: {label}");
    engine.note_applied(Direction::Left, 1);
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("1 presses"), "summary: {summary:?}");
}

#[test]
fn game_handle_input_uses_governed_buffer() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    assert_eq!(game.snake.direction, Direction::Up);
    // A fast triple-turn inside one tick: all three land now.
    for dir in [Direction::Left, Direction::Down, Direction::Right] {
        game.handle_input(dir, 1);
    }
    assert_eq!(game.snake.direction_queue.len(), 3);
    assert_eq!(game.input.accepted, 3);
    assert_eq!(game.input.rejected(), 0);
    // Reversal of the queued tail is refused and accounted.
    game.handle_input(Direction::Left, 1);
    assert_eq!(game.snake.direction_queue.len(), 3);
    assert_eq!(game.input.rejected_opposite, 1);
    // HUD segment collection includes the input label.
    assert!(
        game.hud_segments()
            .iter()
            .any(|segment| segment.key == "input"),
        "input segment missing from HUD"
    );
}
