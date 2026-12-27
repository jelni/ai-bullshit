//! Remnant Engine: death leaves reclaimable shards, a grave, and a
//! legacy race against fading and rivals (see src/game/remnant.rs).

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, REMNANT_FADING_TICKS,
    REMNANT_FRESH_TICKS, REMNANT_GHOST_TICKS, REMNANT_GRACE_TICKS,
    REMNANT_LIFETIME_TICKS, REMNANT_MAX_SHARDS, RemnantEngine, RemnantEvent,
    RemnantFade, RemnantKind, Theme,
};
use snake_game::snake::{Direction, Point};

fn body(len: u16) -> Vec<Point> {
    (0..len)
        .map(|i| Point {
            x: 20 - (i % 20),
            y: 10 + i / 20,
        })
        .collect()
}

fn aged(engine: &mut RemnantEngine, ticks: u32) {
    for shard in &mut engine.shards {
        shard.age_ticks = ticks;
    }
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.xp_to_next_level = u32::MAX;
    game.merchant = None;
    game.obstacles.clear();
    game.snake.body = [(10, 10), (9, 10), (8, 10)]
        .iter()
        .map(|&(x, y)| Point { x, y })
        .collect();
    game.snake.rebuild_map();
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.food = Point { x: 35, y: 15 };
    game.rivals.rivals.clear();
    game
}

#[test]
fn death_crystallises_body_into_heart_soul_echo_and_a_grave() {
    let mut engine = RemnantEngine::default();
    let left = engine.on_death(&body(10), "You Died!", 7);
    assert_eq!(left, 10);
    assert_eq!(engine.shards[0].kind, RemnantKind::Heart);
    assert_eq!(engine.shards[0].point, Point { x: 20, y: 10 });
    assert_eq!(engine.shards.last().unwrap().kind, RemnantKind::Echo);
    assert!(engine.shards[1..9]
        .iter()
        .all(|shard| shard.kind == RemnantKind::Soul));
    assert_eq!(engine.graves.len(), 1);
    assert_eq!(engine.graves[0].body_len, 10);
    assert_eq!(engine.heart_point(), Some(Point { x: 20, y: 10 }));
    assert_eq!(engine.lost_chain, 7);
}

#[test]
fn short_deaths_leave_only_a_grave() {
    let mut engine = RemnantEngine::default();
    assert_eq!(engine.on_death(&body(4), "You Died!", 0), 0);
    assert_eq!(engine.shards.len(), 0);
    assert_eq!(engine.graves.len(), 1);
    assert_eq!(engine.hud_label(), "");
    assert_eq!(engine.summary_lines().len(), 0);
}

#[test]
fn very_long_bodies_are_sampled_under_the_shard_cap() {
    let mut engine = RemnantEngine::default();
    let left = engine.on_death(&body(120), "You Died!", 0);
    assert!(left <= REMNANT_MAX_SHARDS, "left {left}");
    assert_eq!(engine.shards[0].kind, RemnantKind::Heart);
    assert_eq!(engine.shards.last().unwrap().kind, RemnantKind::Echo);
}

#[test]
fn shards_fade_fresh_fading_ghost_then_dissolve() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(8), "You Died!", 0);
    assert_eq!(engine.shards[0].fade(), RemnantFade::Fresh);
    aged(&mut engine, REMNANT_FRESH_TICKS);
    assert_eq!(engine.shards[0].fade(), RemnantFade::Fading);
    aged(&mut engine, REMNANT_FRESH_TICKS + REMNANT_FADING_TICKS);
    assert_eq!(engine.shards[0].fade(), RemnantFade::Ghost);
    // Value drains with the fade.
    let fresh = RemnantKind::Heart.base_points(8);
    assert!(engine.shards[0].points() < fresh / 2);
    aged(&mut engine, REMNANT_LIFETIME_TICKS - 1);
    let events = engine.tick();
    assert_eq!(engine.shards.len(), 0);
    assert_eq!(engine.dissolved, 8);
    assert!(events.iter().any(|event| matches!(
        event,
        RemnantEvent::Dissolved { shards: 8, .. }
    )));
    let _ = REMNANT_GHOST_TICKS;
}

#[test]
fn ghost_turn_is_announced_once_per_batch() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(6), "You Died!", 0);
    aged(&mut engine, REMNANT_FRESH_TICKS + REMNANT_FADING_TICKS - 1);
    let events = engine.tick();
    assert_eq!(
        events,
        vec![RemnantEvent::TurnedGhost {
            batch: 1,
            shards: 6
        }]
    );
    assert_eq!(engine.tick().len(), 0);
}

#[test]
fn grace_period_blocks_free_collection() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(8), "You Died!", 5);
    let heart = engine.heart_point().unwrap();
    assert!(engine.reclaim_at(heart).is_none());
    assert!(engine.rival_steal_at(heart).is_none());
    aged(&mut engine, REMNANT_GRACE_TICKS);
    let reclaim = engine.reclaim_at(heart).expect("heart after grace");
    assert_eq!(reclaim.shard.kind, RemnantKind::Heart);
    assert_eq!(reclaim.growth, 2);
    assert_eq!(reclaim.restore_chain, 5);
    assert!(reclaim.points >= 40);
}

#[test]
fn legacy_needs_heart_plus_half_and_pays_fragment() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(9), "You Died!", 0);
    aged(&mut engine, REMNANT_GRACE_TICKS);
    // Five of nine needed; heart last so completion is observable.
    let points: Vec<Point> = engine.shards.iter().map(|s| s.point).collect();
    for point in &points[1..5] {
        let reclaim = engine.reclaim_at(*point).unwrap();
        assert!(!reclaim.legacy_complete);
    }
    let reclaim = engine.reclaim_at(points[0]).unwrap();
    assert!(reclaim.legacy_complete);
    assert!(reclaim.legacy_bonus >= 100);
    assert_eq!(engine.legacies, 1);
    assert_eq!(engine.fragments, 1);
    assert!(!reclaim.life_mended);
}

#[test]
fn two_legacies_mend_into_an_extra_life() {
    let mut engine = RemnantEngine::default();
    let mut mended = false;
    for _ in 0..2 {
        engine.on_death(&body(6), "You Died!", 0);
        aged(&mut engine, REMNANT_GRACE_TICKS);
        let points: Vec<Point> = engine
            .shards
            .iter()
            .filter(|s| s.batch == engine.next_batch)
            .map(|s| s.point)
            .collect();
        for point in points {
            if let Some(reclaim) = engine.reclaim_at(point) {
                mended |= reclaim.life_mended;
            }
        }
        engine.shards.clear();
    }
    assert_eq!(engine.legacies, 2);
    assert!(mended);
    assert_eq!(engine.fragments, 0);
    assert_eq!(engine.best_legacy_streak, 2);
}

#[test]
fn rival_stealing_the_heart_breaks_the_legacy() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(8), "You Died!", 0);
    aged(&mut engine, REMNANT_GRACE_TICKS);
    let heart = engine.heart_point().unwrap();
    let (shard, points) = engine.rival_steal_at(heart).unwrap();
    assert_eq!(shard.kind, RemnantKind::Heart);
    assert!(points >= 40);
    assert_eq!(engine.hearts_stolen, 1);
    assert_eq!(engine.heart_point(), None);
    // Reclaiming everything else still cannot complete the legacy.
    let rest: Vec<Point> = engine.shards.iter().map(|s| s.point).collect();
    for point in rest {
        assert!(!engine.reclaim_at(point).unwrap().legacy_complete);
    }
    assert_eq!(engine.legacies, 0);
}

#[test]
fn grave_visit_pays_once_with_epitaph() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(12), "wall", 0);
    let grave = engine.visit_grave_at(Point { x: 20, y: 10 }).unwrap();
    assert_eq!(grave.body_len, 12);
    assert_eq!(grave.cause, "wall");
    assert!(engine.visit_grave_at(Point { x: 20, y: 10 }).is_none());
}

#[test]
fn hud_and_summary_read_the_legacy() {
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(8), "You Died!", 0);
    let hud = engine.hud_label();
    assert!(hud.contains("remnant×8"), "{hud}");
    assert!(hud.contains('♥'), "{hud}");
    aged(&mut engine, REMNANT_GRACE_TICKS);
    let heart = engine.heart_point().unwrap();
    engine.reclaim_at(heart);
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("1 of 8 shards reclaimed"), "{summary}");
}

#[test]
fn handle_death_leaves_shards_and_respawn_reclaims_them() {
    let mut game = playing_game();
    // A long snake dies: shards + grave appear, combo chain stored.
    game.snake.body = body(10).into_iter().collect();
    game.snake.rebuild_map();
    game.combo = 9;
    game.director.combo.chain = 9;
    game.director.combo.active = true;
    let lives_before = game.lives;
    game.handle_death("You Died!");
    assert_eq!(game.lives, lives_before - 1);
    assert_eq!(game.remnant.shards.len(), 10);
    assert_eq!(game.remnant.graves.len(), 1);
    assert_eq!(game.remnant.lost_chain, 9);
    assert_eq!(game.snake.body.len(), 3, "respawned short");

    // Age past grace, then walk the head onto the heart shard.
    aged(&mut game.remnant, REMNANT_GRACE_TICKS);
    let heart = game.remnant.heart_point().unwrap();
    let score_before = game.score;
    let len_before = game.snake.body.len();
    // Head one cell left of the heart, moving right onto it.
    game.snake.body = [
        Point {
            x: heart.x - 1,
            y: heart.y,
        },
        Point {
            x: heart.x - 2,
            y: heart.y,
        },
        Point {
            x: heart.x - 3,
            y: heart.y,
        },
    ]
    .into_iter()
    .collect();
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.snake.rebuild_map();
    game.state = GameState::Playing;
    game.update();
    assert!(game.score > score_before, "heart paid points");
    assert_eq!(game.remnant.hearts_reclaimed, 1);
    assert!(
        game.snake.body.len() > len_before,
        "heart regrew segments: {} -> {}",
        len_before,
        game.snake.body.len()
    );
    assert_eq!(game.combo, 9, "heart restored the broken chain");
}

#[test]
fn autopilot_routes_for_its_own_heart_first() {
    let mut game = playing_game();
    game.remnant.on_death(&body(8), "You Died!", 0);
    aged(&mut game.remnant, REMNANT_GRACE_TICKS);
    // Heart is at (20,10), due right of the head at (10,10); food is
    // far away at (35,15). The first move should head for the heart.
    let dir = game.calculate_autopilot_move();
    assert_eq!(dir, Some(Direction::Right));
}

#[test]
fn remnant_audio_event_has_notes_and_a_name() {
    let heart = AudioEvent::Remnant {
        kind: 0,
        legacy: false,
    };
    let legacy = AudioEvent::Remnant {
        kind: 1,
        legacy: true,
    };
    assert_eq!(heart.name(), "remnant");
    assert!(!heart.notes().is_empty());
    assert!(legacy.notes().len() > heart.notes().len());
}

#[test]
fn remnant_state_survives_serde_round_trip() {
    // SaveState/HistoryState embed the engine, so its serde shape is
    // the persistence contract.
    let mut engine = RemnantEngine::default();
    engine.on_death(&body(8), "You Died!", 4);
    let json = serde_json::to_string(&engine).unwrap();
    let loaded: RemnantEngine = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.shards.len(), 8);
    assert_eq!(loaded.graves.len(), 1);
    assert_eq!(loaded.lost_chain, 4);
    // Old saves without the field still load (serde default).
    let empty: RemnantEngine = serde_json::from_str("{}").unwrap();
    assert_eq!(empty.shards.len(), 0);
}
