//! Territory Engine: ink, enclosures, turf war (see
//! `src/game/territory.rs`). Regression context: playtest
//! SinglePlayer seed 7 went 405 ticks between foods and the
//! board showed nothing for all that traversal.

use std::collections::{HashSet, VecDeque};

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, HudPriority, PaintOutcome,
    TERRITORY_ENCLOSE_POINTS_CAP, TERRITORY_MILESTONES, TURF_NONE, TURF_PLAYER,
    TURF_RIVAL_BASE, Territory, Theme, enclosure_points, milestone_points,
};
use snake_game::snake::{Direction, Point};

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn board() -> Territory {
    let mut territory = Territory::default();
    territory.ensure_board(40, 20);
    territory
}

/// Ink a rectangle outline for `owner`.
fn ink_rect(territory: &mut Territory, x0: u16, y0: u16, x1: u16, y1: u16, owner: u8) {
    for x in x0..=x1 {
        territory.paint(pt(x, y0), owner);
        territory.paint(pt(x, y1), owner);
    }
    for y in y0..=y1 {
        territory.paint(pt(x0, y), owner);
        territory.paint(pt(x1, y), owner);
    }
}

/// A SinglePlayer game with the snake staged exactly.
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
    game
}

#[test]
fn paint_new_refresh_steal_and_border() {
    let mut territory = board();
    assert_eq!(territory.paint(pt(5, 5), TURF_PLAYER), PaintOutcome::New);
    assert_eq!(territory.cells_of(TURF_PLAYER), 1);
    assert_eq!(
        territory.paint(pt(5, 5), TURF_PLAYER),
        PaintOutcome::Refreshed
    );
    assert_eq!(territory.cells_of(TURF_PLAYER), 1, "refresh does not recount");
    assert_eq!(
        territory.paint(pt(5, 5), TURF_RIVAL_BASE),
        PaintOutcome::Stolen { from: TURF_PLAYER }
    );
    assert_eq!(territory.cells_of(TURF_PLAYER), 0);
    assert_eq!(territory.rival_cells(), 1);
    assert_eq!(territory.lost_to_rivals, 1);
    assert_eq!(
        territory.paint(pt(5, 5), TURF_PLAYER),
        PaintOutcome::Stolen {
            from: TURF_RIVAL_BASE
        }
    );
    assert_eq!(territory.stolen_from_rivals, 1);
    // Border ring is never paintable.
    assert_eq!(territory.paint(pt(0, 5), TURF_PLAYER), PaintOutcome::Ignored);
    assert_eq!(
        territory.paint(pt(39, 19), TURF_PLAYER),
        PaintOutcome::Ignored
    );
    assert_eq!(territory.owner_at(pt(0, 0)), TURF_NONE);
}

#[test]
fn coverage_is_share_of_interior() {
    let mut territory = board();
    assert_eq!(territory.interior_cells(), 38 * 18);
    for x in 1..=38 {
        territory.paint(pt(x, 1), TURF_PLAYER);
    }
    // 38 of 684 interior cells = 5%.
    assert_eq!(territory.coverage_percent(), 5);
    assert_eq!(territory.peak_permille, 55);
    assert!(territory.hud_label().contains("turf 5%"));
    assert!(territory.hud_label().contains("[K]"));
}

#[test]
fn paint_fades_and_expires() {
    let mut territory = board();
    territory.paint(pt(5, 5), TURF_PLAYER);
    territory.paint(pt(6, 5), TURF_RIVAL_BASE);
    assert!((territory.fade_at(pt(5, 5)) - 1.0).abs() < 0.01);
    for _ in 0..500 {
        territory.decay_tick();
    }
    assert_eq!(territory.owner_at(pt(6, 5)), TURF_NONE, "rival ink faded");
    assert_eq!(territory.owner_at(pt(5, 5)), TURF_PLAYER, "player ink lasts");
    assert!(territory.fade_at(pt(5, 5)) < 0.4);
    for _ in 0..200 {
        territory.decay_tick();
    }
    assert_eq!(territory.owner_at(pt(5, 5)), TURF_NONE);
    assert_eq!(territory.cells_of(TURF_PLAYER), 0);
    assert_eq!(territory.faded_total, 2);
}

#[test]
fn closed_loop_claims_fortified_inside() {
    let mut territory = board();
    ink_rect(&mut territory, 10, 5, 16, 10, TURF_PLAYER);
    let enclosed = territory.claim_enclosed(&HashSet::new());
    // Inside is 5 wide, 4 tall.
    assert_eq!(enclosed.len(), 20);
    assert_eq!(territory.owner_at(pt(13, 7)), TURF_PLAYER);
    assert!(territory.is_fortified(pt(13, 7)));
    assert!(!territory.is_fortified(pt(10, 5)), "the ink line itself is not fortified");
    // Claiming again finds nothing new.
    assert!(territory.claim_enclosed(&HashSet::new()).is_empty());
    let points = territory.settle_enclosure(20, 42);
    assert_eq!(points, enclosure_points(20));
    assert_eq!(territory.enclosures, 1);
    assert_eq!(territory.best_enclosure, 20);
    assert!(territory.recently_enclosed(100));
    assert!(!territory.recently_enclosed(200));
    // Payout cooldown: an immediate second enclosure claims
    // silently; after the cooldown it pays again.
    assert_eq!(territory.settle_enclosure(20, 100), 0);
    assert!(territory.settle_enclosure(20, 42 + 300) > 0);
}

#[test]
fn open_trail_encloses_nothing() {
    let mut territory = board();
    // A U shape: open at the top, flood reaches inside.
    for x in 10..=16 {
        territory.paint(pt(x, 10), TURF_PLAYER);
    }
    for y in 5..=10 {
        territory.paint(pt(10, y), TURF_PLAYER);
        territory.paint(pt(16, y), TURF_PLAYER);
    }
    assert!(territory.claim_enclosed(&HashSet::new()).is_empty());
    assert_eq!(territory.owner_at(pt(13, 7)), TURF_NONE);
}

#[test]
fn board_split_is_not_an_enclosure() {
    let mut territory = board();
    // One ink line across the whole board splits it in two;
    // the far side is over 40% and must not be claimed.
    for x in 1..=38 {
        territory.paint(pt(x, 10), TURF_PLAYER);
    }
    assert!(territory.claim_enclosed(&HashSet::new()).is_empty());
    assert_eq!(territory.owner_at(pt(20, 15)), TURF_NONE);
}

#[test]
fn enclosure_steals_rival_paint_inside() {
    let mut territory = board();
    ink_rect(&mut territory, 10, 5, 16, 10, TURF_PLAYER);
    territory.paint(pt(13, 7), TURF_RIVAL_BASE);
    territory.paint(pt(14, 7), TURF_RIVAL_BASE + 1);
    let enclosed = territory.claim_enclosed(&HashSet::new());
    assert_eq!(enclosed.len(), 20);
    assert_eq!(territory.owner_at(pt(13, 7)), TURF_PLAYER);
    assert_eq!(territory.rival_cells(), 0);
    assert_eq!(territory.stolen_from_rivals, 2);
}

#[test]
fn obstacles_help_close_a_loop_and_are_not_claimed() {
    let mut territory = board();
    // Three ink sides, obstacles as the fourth.
    for x in 10..=16 {
        territory.paint(pt(x, 5), TURF_PLAYER);
        territory.paint(pt(x, 10), TURF_PLAYER);
    }
    for y in 5..=10 {
        territory.paint(pt(10, y), TURF_PLAYER);
    }
    let blocked: HashSet<Point> = (5..=10).map(|y| pt(16, y)).collect();
    let enclosed = territory.claim_enclosed(&blocked);
    assert_eq!(enclosed.len(), 20);
    assert_eq!(territory.owner_at(pt(16, 7)), TURF_NONE, "obstacle not claimed");
}

#[test]
fn small_pockets_claim_without_points() {
    let mut territory = board();
    ink_rect(&mut territory, 10, 5, 12, 7, TURF_PLAYER);
    let enclosed = territory.claim_enclosed(&HashSet::new());
    assert_eq!(enclosed.len(), 1);
    assert_eq!(territory.settle_enclosure(1, 1), 0, "sub-threshold: no points");
    assert_eq!(territory.enclosures, 1);
    assert_eq!(enclosure_points(1000), TERRITORY_ENCLOSE_POINTS_CAP);
}

#[test]
fn milestones_pay_once_each() {
    let mut territory = board();
    // Paint 30% of the interior: crosses 10 and 25.
    let target = territory.interior_cells() * 30 / 100;
    let mut painted = 0;
    'outer: for y in 1..19 {
        for x in 1..39 {
            territory.paint(pt(x, y), TURF_PLAYER);
            painted += 1;
            if painted >= target {
                break 'outer;
            }
        }
    }
    let paid = territory.take_milestones();
    assert_eq!(
        paid,
        vec![(10, milestone_points(10)), (25, milestone_points(25))]
    );
    assert!(territory.take_milestones().is_empty(), "never paid twice");
    assert_eq!(TERRITORY_MILESTONES.len(), 6);
    assert!(milestone_points(85) > milestone_points(10));
}

#[test]
fn head_inks_its_path_in_a_real_update() {
    let mut game = staged(
        &[(20, 10), (19, 10), (18, 10), (17, 10), (16, 10), (15, 10)],
        Direction::Right,
    );
    let score_before = game.score;
    for _ in 0..5 {
        game.update();
    }
    assert!(game.territory.cells_of(TURF_PLAYER) >= 5);
    assert_eq!(game.territory.owner_at(game.snake.head()), TURF_PLAYER);
    assert_eq!(game.score, score_before, "plain painting pays nothing");
}

#[test]
fn closing_a_loop_in_game_pays_and_announces() {
    // Snake length 8 heading Right, one cell from closing a
    // rectangle inked around a 5x4 inside.
    let mut game = staged(
        &[
            (16, 5),
            (15, 5),
            (14, 5),
            (13, 5),
            (12, 5),
            (11, 5),
            (10, 5),
            (10, 6),
        ],
        Direction::Right,
    );
    game.territory.ensure_board(game.width, game.height);
    ink_rect(&mut game.territory, 10, 5, 17, 10, TURF_PLAYER);
    // Open the loop at the head's next cell so this update
    // closes it.
    game.territory.owners[5 * 40 + 17] = TURF_NONE;
    game.territory.counts[TURF_PLAYER as usize] -= 1;
    let score_before = game.score;
    game.update();
    assert_eq!(game.territory.enclosures, 1);
    assert!(game.territory.enclosed_cells_total >= 20);
    assert!(game.score > score_before, "enclosure paid");
    assert!(game.territory.is_fortified(pt(13, 7)));
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::Territory { moment: 1, .. })),
        "enclosure sang"
    );
}

#[test]
fn short_snake_claims_without_cartography_points() {
    let mut game = staged(&[(16, 5), (15, 5), (14, 5)], Direction::Right);
    game.territory.ensure_board(game.width, game.height);
    ink_rect(&mut game.territory, 10, 5, 17, 10, TURF_PLAYER);
    game.territory.owners[5 * 40 + 17] = TURF_NONE;
    game.territory.counts[TURF_PLAYER as usize] -= 1;
    let score_before = game.score;
    game.update();
    assert_eq!(game.territory.enclosures, 1, "still claimed");
    assert_eq!(game.score, score_before, "but no points yet");
}

#[test]
fn toggle_overlay_and_reset_keep_preference() {
    let mut game = staged(&[(20, 10), (19, 10), (18, 10)], Direction::Right);
    assert!(game.territory.visible);
    assert!(!game.toggle_territory());
    assert!(game.territory.hud_label().contains("off"));
    game.reset();
    assert!(!game.territory.visible, "preference survives reset");
    assert_eq!(game.territory.cells_of(TURF_PLAYER), 0);
    assert!(game.toggle_territory());
}

#[test]
fn hud_segment_present_and_modes_gated() {
    let mut game = staged(
        &[(20, 10), (19, 10), (18, 10), (17, 10), (16, 10), (15, 10)],
        Direction::Right,
    );
    game.update();
    let segments = game.hud_segments();
    let segment = segments
        .iter()
        .find(|segment| segment.key == "territory")
        .expect("territory HUD segment");
    assert_eq!(segment.priority, HudPriority::Normal);
    assert!(Territory::mode_supported(GameMode::SinglePlayer));
    assert!(!Territory::mode_supported(GameMode::Zen));
    assert!(!Territory::mode_supported(GameMode::TurfWar));
    assert!(!Territory::mode_supported(GameMode::Campaign));
}

#[test]
fn summary_lines_report_peak_and_turf_war() {
    let mut territory = board();
    assert!(territory.summary_lines().is_empty(), "quiet run, quiet summary");
    ink_rect(&mut territory, 10, 5, 16, 10, TURF_PLAYER);
    let _ = territory.claim_enclosed(&HashSet::new());
    territory.settle_enclosure(20, 1);
    territory.paint(pt(30, 15), TURF_RIVAL_BASE);
    territory.paint(pt(30, 15), TURF_PLAYER);
    let lines = territory.summary_lines();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("1 enclosure(s)"));
    assert!(lines[1].contains("stole 1"));
    assert_eq!(territory.rank(), "Doodler");
}

#[test]
fn territory_survives_save_round_trip_and_old_saves_default() {
    let mut game = staged(
        &[(20, 10), (19, 10), (18, 10), (17, 10), (16, 10), (15, 10)],
        Direction::Right,
    );
    for _ in 0..5 {
        game.update();
    }
    let painted = game.territory.cells_of(TURF_PLAYER);
    assert!(painted >= 5);
    let dir = std::env::temp_dir().join(format!("territory-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"territory\""), "territory persisted");
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let loaded: Territory = serde_json::from_value(value["territory"].clone()).unwrap();
    assert_eq!(loaded.cells_of(TURF_PLAYER), painted);
    let legacy: Territory = serde_json::from_value(serde_json::json!({})).unwrap();
    assert!(legacy.visible);
    assert_eq!(legacy.cells_of(TURF_PLAYER), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn territory_audio_moments_all_sing() {
    for moment in 0..3u8 {
        let event = AudioEvent::Territory {
            moment,
            detail: 25,
        };
        assert_eq!(event.name(), "territory");
        assert!(!event.notes().is_empty(), "moment {moment}");
    }
    // Bigger enclosures stamp higher; later milestones fanfare higher.
    let small = AudioEvent::Territory {
        moment: 1,
        detail: 0,
    }
    .notes();
    let big = AudioEvent::Territory {
        moment: 1,
        detail: 12,
    }
    .notes();
    assert!(big[1].midi > small[1].midi);
    let early = AudioEvent::Territory {
        moment: 2,
        detail: 10,
    }
    .notes();
    let late = AudioEvent::Territory {
        moment: 2,
        detail: 85,
    }
    .notes();
    assert!(late[0].midi > early[0].midi);
}

#[test]
fn board_resize_clears_grid() {
    let mut territory = board();
    territory.paint(pt(5, 5), TURF_PLAYER);
    territory.ensure_board(20, 10);
    assert_eq!(territory.cells_of(TURF_PLAYER), 0);
    assert_eq!(territory.interior_cells(), 18 * 8);
    territory.paint(pt(5, 5), TURF_PLAYER);
    territory.ensure_board(20, 10);
    assert_eq!(territory.cells_of(TURF_PLAYER), 1, "same board keeps ink");
}

#[test]
fn autopilot_runs_are_deterministic_with_ink() {
    let run = || {
        let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
        game.mode = GameMode::SinglePlayer;
        game.set_run_seed(1);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.state = GameState::Playing;
        for _ in 0..600 {
            if game.state == GameState::Playing {
                game.update();
            } else {
                break;
            }
        }
        (
            game.score,
            game.territory.coverage_percent(),
            game.territory.enclosures,
            game.territory.points_total,
            game.snake.head(),
        )
    };
    let first = run();
    assert_eq!(first, run(), "same seed, same map");
    assert!(first.1 > 0, "autopilot actually painted: {first:?}");
}
