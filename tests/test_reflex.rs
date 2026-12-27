//! Reflex Engine: the last-instant verb (see `src/game/reflex.rs`).
//! Regression context: playtest seed 2's autopsy read "the wall
//! ahead was visible — the warning glyph means turn now, not next
//! tick"; deaths arrived one tick too late with no verb at all.

use std::collections::{HashSet, VecDeque};

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, HudPriority, REFLEX_COST, REFLEX_MAX,
    REFLEX_START, Reflex, ReflexKind, Theme, choose_dodge, dodge_points, flood_space,
    next_cell, perpendiculars,
};
use snake_game::snake::{Direction, Point};

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A SinglePlayer game with the snake staged exactly: body head
/// first, no obstacles/mines, food far away, autopilot off.
fn staged(body: &[(u16, u16)], direction: Direction) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.obstacles.clear();
    game.mines.clear();
    game.snake.body = body.iter().map(|&(x, y)| pt(x, y)).collect::<VecDeque<_>>();
    game.snake.direction = direction;
    game.snake.direction_queue.clear();
    game.snake.rebuild_map();
    game.food = pt(35, 15);
    // Earned charge, as if the run had already fed the meter:
    // exactly one dodge in the bank.
    game.reflex.meter = REFLEX_COST;
    game
}

/// Heading Right with an obstacle one cell ahead of the head.
fn wall_ahead() -> Game {
    let mut game = staged(&[(20, 10), (19, 10), (18, 10), (17, 10)], Direction::Right);
    game.obstacles.insert(pt(21, 10));
    game
}

fn close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.01
}

#[test]
fn meter_starts_empty_and_fills_cap_at_max() {
    let mut reflex = Reflex::default();
    assert!(reflex.armed, "armed by default");
    assert!(close(reflex.meter, REFLEX_START));
    assert!(!reflex.charged(), "first dodge is earned, not banked");
    assert!(!reflex.on_food(1));
    assert!(close(reflex.meter, 12.0));
    assert!(!reflex.on_graze());
    assert!(close(reflex.meter, 27.0));
    assert!(!reflex.on_escape());
    assert!(close(reflex.meter, 47.0));
    assert!(!reflex.charged(), "still 3 short of a dodge");
    assert!(!reflex.on_trailblazer());
    assert!(close(reflex.meter, 57.0));
    assert!(reflex.charged(), "one dodge earned");
    // Further fills cross full exactly once.
    assert!(!reflex.on_escape());
    assert!(close(reflex.meter, 77.0));
    assert!(!reflex.on_escape());
    assert!(close(reflex.meter, 97.0));
    assert!(reflex.on_food(1), "crossing to full chimes once");
    assert!(close(reflex.meter, REFLEX_MAX));
    assert!(!reflex.on_food(1), "already full: no second chime");
    assert!(close(reflex.meter, REFLEX_MAX), "capped");
    assert_eq!(reflex.full_charges, 1);
}

#[test]
fn danger_drip_only_feeds_on_real_danger() {
    let mut reflex = Reflex::default();
    reflex.meter = 0.0;
    assert!(!reflex.on_danger_tick(0));
    assert!(!reflex.on_danger_tick(1));
    assert!(close(reflex.meter, 0.0), "calm boards do not charge");
    for _ in 0..20 {
        reflex.on_danger_tick(2);
    }
    assert!(close(reflex.meter, 1.0), "20 danger ticks = +1 charge");
}

#[test]
fn toggle_and_reset_keep_the_preference() {
    let mut reflex = Reflex::default();
    assert!(!reflex.toggle());
    assert!(!reflex.armed);
    assert!(reflex.hud_label().contains("off"));
    reflex.meter = 90.0;
    reflex.dodges = 3;
    reflex.reset();
    assert!(!reflex.armed, "preference survives reset");
    assert!(close(reflex.meter, REFLEX_START));
    assert_eq!(reflex.dodges, 0);
    assert!(reflex.toggle());
    assert!(!reflex.ready(), "armed but uncharged after reset");
    reflex.meter = REFLEX_COST;
    assert!(reflex.ready());
}

#[test]
fn next_cell_border_wrap_and_perpendiculars() {
    assert_eq!(next_cell(pt(20, 10), Direction::Right, 40, 20, false), Some(pt(21, 10)));
    assert_eq!(next_cell(pt(38, 10), Direction::Right, 40, 20, false), None, "border is wall");
    assert_eq!(next_cell(pt(39, 10), Direction::Right, 40, 20, true), Some(pt(0, 10)));
    assert_eq!(next_cell(pt(1, 10), Direction::Left, 40, 20, false), None);
    assert_eq!(
        perpendiculars(Direction::Right),
        [Direction::Up, Direction::Down],
        "left-hand turn first: the deterministic tie-break"
    );
}

#[test]
fn choose_dodge_picks_the_roomier_turn() {
    // Obstacle ahead; the Up cell is a one-cell pocket, Down is
    // open floor. The dodge must choose Down despite Up being the
    // tie-break favourite.
    let mut lethal = HashSet::new();
    for cell in [pt(21, 10), pt(20, 10), pt(19, 9), pt(21, 9), pt(20, 8)] {
        lethal.insert(cell);
    }
    assert_eq!(flood_space(pt(20, 9), 40, 20, false, &lethal, 200), 1);
    let (turn, cell, space) =
        choose_dodge(pt(20, 10), Direction::Right, 40, 20, false, &lethal)
            .expect("a safe turn exists");
    assert_eq!(turn, Direction::Down);
    assert_eq!(cell, pt(20, 11));
    assert!(space > 100);
    // Equal space: the turn that can keep going straight wins
    // over the left-hand tie-break. Up from (20,10) hits a wall
    // of lethal at (20,8) two cells on; Down runs clear, but the
    // flood spaces are equal because both sides connect around.
    let mut lethal = HashSet::new();
    lethal.insert(pt(21, 10));
    lethal.insert(pt(20, 8));
    let (turn, _, _) =
        choose_dodge(pt(20, 10), Direction::Right, 40, 20, false, &lethal)
            .expect("a safe turn exists");
    assert_eq!(turn, Direction::Down, "straight-clear beats tie-break");
    // Both turns lethal: no dodge at any price.
    lethal.insert(pt(20, 11));
    lethal.insert(pt(20, 9));
    assert_eq!(
        choose_dodge(pt(20, 10), Direction::Right, 40, 20, false, &lethal),
        None
    );
}

#[test]
fn dodge_deflects_obstacle_death_and_spends_charge() {
    let mut game = wall_ahead();
    let score_before = game.score;
    game.update();
    assert_eq!(game.reflex.dodges, 1);
    assert_eq!(game.reflex.avoided_hazard, 1);
    assert_eq!(game.snake.direction, Direction::Up, "tie-break turn");
    assert_eq!(game.snake.head(), pt(20, 9), "deflected, not dead");
    assert!(game.reflex.meter < 1.0, "cost spent: {}", game.reflex.meter);
    assert_eq!(game.reflex.points_total, 10);
    assert!(game.score >= score_before + 10);
    assert!(game.reflex.cooldown_ticks > 0);
    // Afterimage triple, fatal cell marked.
    assert_eq!(game.reflex.afterimages.len(), 3);
    assert!(
        game.reflex
            .afterimages
            .iter()
            .any(|image| image.fatal && image.point == pt(21, 10))
    );
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::Reflex { moment: 1, .. }))
    );
}

#[test]
fn dodge_deflects_border_wall_and_own_body() {
    // Border wall.
    let mut game = staged(&[(38, 10), (37, 10), (36, 10), (35, 10)], Direction::Right);
    game.update();
    assert_eq!(game.reflex.dodges, 1);
    assert_eq!(game.reflex.avoided_wall, 1);
    assert_eq!(game.snake.head(), pt(38, 9));

    // Own body ahead, Down turn also body: only Up is safe.
    let mut game = staged(
        &[(20, 10), (19, 10), (19, 11), (20, 11), (21, 11), (21, 10), (21, 9)],
        Direction::Right,
    );
    game.update();
    assert_eq!(game.reflex.dodges, 1);
    assert_eq!(game.reflex.avoided_body, 1);
    assert_eq!(game.snake.direction, Direction::Up);
}

#[test]
fn no_dodge_when_disarmed_insufficient_or_cooling_down() {
    // Disarmed: the death is entirely the player's, uncounted.
    let mut game = wall_ahead();
    game.toggle_reflex();
    let deaths = game.director.deaths;
    game.update();
    assert_eq!(game.reflex.dodges, 0);
    assert_eq!(game.reflex.missed, 0);
    assert!(game.director.deaths > deaths || game.state != GameState::Playing);

    // Insufficient charge: counted as a miss, sounded once.
    let mut game = wall_ahead();
    game.reflex.meter = REFLEX_COST - 1.0;
    game.update();
    assert_eq!(game.reflex.dodges, 0);
    assert_eq!(game.reflex.missed, 1);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::Reflex { moment: 3, detail: 0 }))
    );

    // Cooling down from a previous dodge.
    let mut game = wall_ahead();
    game.reflex.meter = REFLEX_MAX;
    game.reflex.cooldown_ticks = 30;
    game.update();
    assert_eq!(game.reflex.dodges, 0);
    assert_eq!(game.reflex.missed, 1);
    assert!(close(game.reflex.meter, REFLEX_MAX), "nothing spent");
}

#[test]
fn no_safe_turn_counts_a_no_turn_miss() {
    let mut game = wall_ahead();
    game.obstacles.insert(pt(20, 9));
    game.obstacles.insert(pt(20, 11));
    game.reflex.meter = REFLEX_MAX;
    let deaths = game.director.deaths;
    game.update();
    assert_eq!(game.reflex.dodges, 0);
    assert_eq!(game.reflex.missed, 1);
    assert_eq!(game.reflex.missed_no_turn, 1);
    assert!(game.director.deaths > deaths || game.state != GameState::Playing);
}

#[test]
fn coil_guard_absorbs_first_and_reflex_stays_unspent() {
    let mut game = wall_ahead();
    game.coilcraft.guard_ticks = 10;
    game.update();
    assert_eq!(game.reflex.dodges, 0, "guard's save, not reflex's");
    assert_eq!(game.reflex.missed, 0);
    assert!(game.reflex.meter >= REFLEX_COST, "charge unspent");
}

#[test]
fn queued_turns_are_respected_and_fatal_queues_replaced() {
    // A buffered safe turn is never second-guessed.
    let mut game = wall_ahead();
    game.snake.direction_queue.push_back(Direction::Up);
    game.update();
    assert_eq!(game.reflex.dodges, 0);
    assert_eq!(game.snake.head(), pt(20, 9));

    // A buffered fatal turn is the one deflected; queue clears.
    let mut game = staged(&[(20, 10), (20, 11), (20, 12), (20, 13)], Direction::Up);
    game.obstacles.insert(pt(21, 10));
    game.snake.direction_queue.push_back(Direction::Right);
    game.update();
    assert_eq!(game.reflex.dodges, 1);
    assert_eq!(game.snake.direction, Direction::Up);
    assert!(game.snake.direction_queue.is_empty());
}

#[test]
fn chain_escalates_inside_window_and_expires_outside() {
    let mut reflex = Reflex::default();
    reflex.meter = REFLEX_MAX;
    let (chain, points) = reflex.settle_dodge(ReflexKind::Wall, 100);
    assert_eq!((chain, points), (1, 10));
    reflex.meter = REFLEX_MAX;
    let (chain, points) = reflex.settle_dodge(ReflexKind::Body, 200);
    assert_eq!((chain, points), (2, 15));
    reflex.meter = REFLEX_MAX;
    let (chain, points) = reflex.settle_dodge(ReflexKind::Hazard, 501);
    assert_eq!((chain, points), (1, 10), "window expired: chain restarts");
    assert_eq!(reflex.best_chain, 2);
    assert_eq!(dodge_points(1), 10);
    assert_eq!(dodge_points(7), 40, "points cap");
    assert_eq!(dodge_points(20), 40);
}

#[test]
fn missed_counting_is_rate_limited() {
    let mut reflex = Reflex::default();
    assert!(reflex.record_missed(snake_game::game::ReflexMiss::Insufficient, 10));
    assert!(!reflex.record_missed(snake_game::game::ReflexMiss::Insufficient, 20));
    assert!(!reflex.record_missed(snake_game::game::ReflexMiss::NoSafeTurn, 69));
    assert!(reflex.record_missed(snake_game::game::ReflexMiss::NoSafeTurn, 70));
    assert_eq!(reflex.missed, 2);
    assert_eq!(reflex.missed_no_turn, 1);
}

#[test]
fn eating_food_charges_the_reflex_in_game() {
    let mut game = staged(&[(20, 10), (19, 10), (18, 10), (17, 10)], Direction::Right);
    game.food = pt(21, 10);
    game.reflex.meter = 0.0;
    game.update();
    assert!(game.food_eaten_session >= 1);
    assert!(
        game.reflex.meter >= 12.0,
        "food fill landed: {}",
        game.reflex.meter
    );
    assert_eq!(game.reflex.dodges, 0, "food is not fatal");
}

#[test]
fn hud_label_states_and_segment_priority() {
    let mut reflex = Reflex::default();
    assert!(reflex.hud_label().contains("reflex"));
    assert!(reflex.hud_label().contains("[R]"));
    reflex.meter = REFLEX_MAX;
    assert!(reflex.hud_label().contains('\u{25b0}'));
    reflex.chain = 3;
    assert!(reflex.hud_label().contains("x3"));
    reflex.toggle();
    assert!(reflex.hud_label().contains("off"));

    // Segment is always present in a supported mode.
    let mut game = wall_ahead();
    game.update();
    let segments = game.hud_segments();
    let segment = segments
        .iter()
        .find(|segment| segment.key == "reflex")
        .expect("reflex HUD segment");
    assert_eq!(
        segment.priority,
        HudPriority::High,
        "just dodged: priority held"
    );
    // Unsupported modes stay quiet.
    assert!(Reflex::mode_supported(GameMode::SinglePlayer));
    assert!(!Reflex::mode_supported(GameMode::Zen));
    assert!(!Reflex::mode_supported(GameMode::Campaign));
}

#[test]
fn summary_lines_report_dodges_and_misses() {
    let mut reflex = Reflex::default();
    assert!(reflex.summary_lines().is_empty(), "quiet run, quiet summary");
    reflex.meter = REFLEX_MAX;
    reflex.settle_dodge(ReflexKind::Wall, 10);
    reflex.record_missed(snake_game::game::ReflexMiss::NoSafeTurn, 200);
    let lines = reflex.summary_lines();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("1 dodge(s)"));
    assert!(lines[0].contains("wall 1"));
    assert!(lines[1].contains("missed 1"));
}

#[test]
fn reflex_survives_save_round_trip_and_old_saves_default() {
    let mut game = wall_ahead();
    game.update();
    assert_eq!(game.reflex.dodges, 1);
    let dir = std::env::temp_dir().join(format!("reflex-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"reflex\""), "reflex persisted");
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let loaded: Reflex = serde_json::from_value(value["reflex"].clone()).unwrap();
    assert_eq!(loaded.dodges, 1);
    assert_eq!(loaded.avoided_hazard, 1);
    // An old save fragment without reflex fields defaults cleanly.
    let legacy: Reflex = serde_json::from_value(serde_json::json!({})).unwrap();
    assert!(legacy.armed);
    assert!(close(legacy.meter, REFLEX_START));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reflex_audio_moments_all_sing() {
    for moment in 0..4u8 {
        let event = AudioEvent::Reflex { moment, detail: 2 };
        assert_eq!(event.name(), "reflex");
        assert!(!event.notes().is_empty(), "moment {moment}");
    }
    // Dodge pitch climbs with the chain.
    let low = AudioEvent::Reflex { moment: 1, detail: 1 }.notes();
    let high = AudioEvent::Reflex { moment: 1, detail: 6 }.notes();
    assert!(high[0].midi > low[0].midi);
}

#[test]
fn afterimages_fade_and_expire() {
    let mut reflex = Reflex::default();
    reflex.leave_afterimages(pt(20, 10), pt(21, 10), pt(20, 9));
    assert_eq!(reflex.afterimages.len(), 3);
    assert!(close(reflex.afterimages[0].fade(), 1.0));
    for _ in 0..30 {
        reflex.tick();
    }
    assert!(reflex.afterimages.is_empty());
    assert_eq!(reflex.cooldown_ticks, 0);
}

#[test]
fn autopilot_runs_are_deterministic_with_the_guard() {
    let run = || {
        let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
        game.mode = GameMode::SinglePlayer;
        game.set_run_seed(1);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.state = GameState::Playing;
        for _ in 0..400 {
            if game.state == GameState::Playing {
                game.update();
            } else {
                break;
            }
        }
        (
            game.score,
            game.reflex.dodges,
            game.reflex.missed,
            game.snake.head(),
            game.director.deaths,
        )
    };
    assert_eq!(run(), run(), "same seed, same dodges");
}
