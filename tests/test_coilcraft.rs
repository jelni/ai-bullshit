//! Coilcraft Engine: length is a resource, the body is a toolkit
//! (see src/game/coilcraft.rs).

use snake_game::audio::AudioEvent;
use snake_game::game::{
    CoilAbility, CoilDenial, CoilEvent, Coilcraft, Difficulty, GUARD_COOLDOWN,
    GUARD_SAVE_POINTS, GUARD_TICKS, Game, GameMode, GameState, HUSK_TICKS,
    LASH_CLEAR_POINTS, LASH_RIVAL_POINTS, PHASE_TICKS, Theme,
};
use snake_game::snake::{Direction, Point};

fn playing_game(body_len: u16) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.xp_to_next_level = u32::MAX;
    game.merchant = None;
    game.obstacles.clear();
    game.mines.clear();
    game.snake.body = (0..body_len)
        .map(|i| Point { x: 20 - i, y: 10 })
        .collect();
    game.snake.rebuild_map();
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.food = Point { x: 35, y: 15 };
    game.rivals.rivals.clear();
    game.bosses.clear();
    game
}

#[test]
fn verbs_cost_segments_and_need_body_to_spare() {
    assert_eq!(CoilAbility::CoilGuard.cost(), 2);
    assert_eq!(CoilAbility::TailLash.cost(), 1);
    assert_eq!(CoilAbility::ShedSkin.cost(), 3);
    assert_eq!(CoilAbility::CoilGuard.min_body(), 5);
    assert_eq!(CoilAbility::ShedSkin.min_body(), 6);

    let mut engine = Coilcraft::default();
    // A fresh length-3 snake cannot pay for anything.
    for ability in CoilAbility::ALL {
        assert!(matches!(
            engine.cast(ability, 3),
            Err(CoilDenial::TooShort { .. })
        ));
    }
    assert_eq!(engine.casts(), 0);
    assert_eq!(engine.segments_spent, 0);
}

#[test]
fn guard_cast_arms_timer_cooldown_and_refuses_recast() {
    let mut engine = Coilcraft::default();
    assert_eq!(engine.cast(CoilAbility::CoilGuard, 10), Ok(2));
    assert!(engine.guard_active());
    assert_eq!(engine.guard_ticks, GUARD_TICKS);
    assert_eq!(engine.cooldown_left(CoilAbility::CoilGuard), GUARD_COOLDOWN);
    assert_eq!(engine.segments_spent, 2);
    // Re-casting while armed would waste segments: refused by name.
    assert_eq!(
        engine.cast(CoilAbility::CoilGuard, 10),
        Err(CoilDenial::AlreadyGuarded)
    );
    // After the guard expires untested, the cooldown still refuses.
    for _ in 0..GUARD_TICKS {
        engine.tick();
    }
    assert!(!engine.guard_active());
    assert!(matches!(
        engine.cast(CoilAbility::CoilGuard, 10),
        Err(CoilDenial::CoolingDown { .. })
    ));
}

#[test]
fn guard_absorbs_one_fatal_blow_then_is_gone() {
    let mut engine = Coilcraft::default();
    // Unguarded: death lands.
    assert_eq!(engine.absorb_death(), None);
    engine.cast(CoilAbility::CoilGuard, 10).unwrap();
    assert_eq!(engine.absorb_death(), Some(GUARD_SAVE_POINTS));
    assert!(!engine.guard_active());
    assert_eq!(engine.guard_saves, 1);
    assert_eq!(engine.points_total, GUARD_SAVE_POINTS);
    // The recoil phases, so the escape route is open.
    assert!(engine.phase_active());
    assert_eq!(engine.phase_ticks, PHASE_TICKS);
    // One guard, one save.
    assert_eq!(engine.absorb_death(), None);
}

#[test]
fn tick_reports_expiries_and_ready_verbs() {
    let mut engine = Coilcraft::default();
    engine.cast(CoilAbility::TailLash, 10).unwrap();
    let mut ready = false;
    for _ in 0..200 {
        for event in engine.tick() {
            if event
                == (CoilEvent::AbilityReady {
                    ability: CoilAbility::TailLash,
                })
            {
                ready = true;
            }
        }
    }
    assert!(ready);
    assert_eq!(engine.cooldown_left(CoilAbility::TailLash), 0);

    engine.cast(CoilAbility::CoilGuard, 10).unwrap();
    let mut expired = false;
    for _ in 0..GUARD_TICKS {
        if engine.tick().contains(&CoilEvent::GuardExpired) {
            expired = true;
        }
    }
    assert!(expired);
}

#[test]
fn lash_arc_is_a_radius_two_diamond_clipped_to_the_board() {
    let cells = Coilcraft::lash_cells(Point { x: 20, y: 10 }, 40, 20);
    // Manhattan radius 2 has 12 cells besides the centre.
    assert_eq!(cells.len(), 12);
    assert!(!cells.contains(&Point { x: 20, y: 10 }));
    assert!(cells.contains(&Point { x: 22, y: 10 }));
    assert!(cells.contains(&Point { x: 21, y: 11 }));
    assert!(!cells.contains(&Point { x: 22, y: 11 }));
    // Near the corner the arc clips instead of wrapping or panicking.
    let corner = Coilcraft::lash_cells(Point { x: 1, y: 1 }, 40, 20);
    assert!(corner.iter().all(|p| p.x > 0 && p.y > 0 && p.x < 39 && p.y < 19));
    assert_ne!(corner.len(), 0);
}

#[test]
fn lash_record_pays_for_clears_and_rivals() {
    let mut engine = Coilcraft::default();
    let points = engine.record_lash(2, 3, 1);
    assert_eq!(points, 2 * LASH_RIVAL_POINTS + 3 * LASH_CLEAR_POINTS);
    assert_eq!(engine.lash_rivals_hit, 2);
    assert_eq!(engine.lash_cleared, 3);
    assert_eq!(engine.lash_bosses_hit, 1);
    assert_eq!(engine.points_total, points);
}

#[test]
fn shed_leaves_a_husk_that_dissolves() {
    let mut engine = Coilcraft::default();
    engine.cast(CoilAbility::ShedSkin, 12).unwrap();
    assert!(engine.phase_active());
    // Cannot shed again mid-phase.
    assert_eq!(
        engine.cast(CoilAbility::ShedSkin, 12),
        Err(CoilDenial::AlreadyPhasing)
    );
    let body: Vec<Point> = (0..8).map(|i| Point { x: 20 - i, y: 10 }).collect();
    engine.leave_husk(&body);
    assert_eq!(engine.husk.len(), 8);
    assert_eq!(engine.husk_ticks, HUSK_TICKS);
    let mut dissolved = false;
    for _ in 0..HUSK_TICKS {
        if engine.tick().contains(&CoilEvent::HuskDissolved) {
            dissolved = true;
        }
    }
    assert!(dissolved);
    assert_eq!(engine.husk.len(), 0);
}

#[test]
fn hud_label_teaches_keys_costs_and_state() {
    let mut engine = Coilcraft::default();
    let label = engine.hud_label(10);
    assert!(label.contains("[G]coil 2seg"), "{label}");
    assert!(label.contains("[X]lash 1seg"), "{label}");
    assert!(label.contains("[C]shed 3seg"), "{label}");
    // Too short: the HUD says what length unlocks each verb.
    let short = engine.hud_label(3);
    assert!(short.contains("[G]coil len5+"), "{short}");
    assert!(short.contains("[C]shed len6+"), "{short}");
    // Armed guard is unmissable.
    engine.cast(CoilAbility::CoilGuard, 10).unwrap();
    assert!(engine.hud_label(8).contains("GUARD"), "{}", engine.hud_label(8));
}

#[test]
fn rank_and_summary_track_the_craft() {
    let mut engine = Coilcraft::default();
    assert_eq!(engine.rank(), "Uncoiled");
    assert_eq!(engine.summary_lines().len(), 0);
    engine.cast(CoilAbility::TailLash, 10).unwrap();
    assert_eq!(engine.rank(), "Novice");
    let lines = engine.summary_lines();
    assert!(lines[0].contains("Coilcraft Novice"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("Tail Lash x1")), "{lines:?}");
}

#[test]
fn game_cast_spends_tail_segments_and_announces() {
    let mut game = playing_game(10);
    assert!(game.cast_coilcraft(CoilAbility::CoilGuard));
    assert_eq!(game.snake.body.len(), 8);
    assert!(game.coilcraft.guard_active());
    assert_eq!(game.coilcraft.segments_spent, 2);
    let events = game.drain_audio_events();
    assert!(events.contains(&AudioEvent::Coilcraft {
        ability: 0,
        success: true,
    }));
    assert!(
        game.announcer
            .latest()
            .is_some_and(|a| a.text.contains("Coil Guard armed"))
    );
}

#[test]
fn game_refused_cast_spends_nothing_and_explains() {
    let mut game = playing_game(3);
    assert!(!game.cast_coilcraft(CoilAbility::ShedSkin));
    assert_eq!(game.snake.body.len(), 3);
    assert_eq!(game.coilcraft.casts(), 0);
    let events = game.drain_audio_events();
    assert!(events.contains(&AudioEvent::Coilcraft {
        ability: 2,
        success: false,
    }));
    assert!(
        game.announcer
            .latest()
            .is_some_and(|a| a.text.contains("needs length 6"))
    );
}

#[test]
fn armed_guard_absorbs_death_and_recoils_to_the_tail() {
    let mut game = playing_game(10);
    let lives_before = game.lives;
    assert!(game.cast_coilcraft(CoilAbility::CoilGuard));
    let old_tail = *game.snake.body.back().unwrap();
    let len_after_cast = game.snake.body.len();
    game.combo = 7;
    game.handle_death("You Died!");
    // Life, length and chain survive; the head re-formed at the tail.
    assert_eq!(game.lives, lives_before);
    assert_eq!(game.snake.body.len(), len_after_cast);
    assert_eq!(game.snake.head(), old_tail);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.coilcraft.guard_saves, 1);
    assert!(game.coilcraft.phase_active());
    assert!(!game.just_died);
}

#[test]
fn unguarded_death_still_lands() {
    let mut game = playing_game(10);
    let lives_before = game.lives;
    game.handle_death("You Died!");
    assert!(game.lives < lives_before || game.state != GameState::Playing);
    assert_eq!(game.coilcraft.guard_saves, 0);
}

#[test]
fn game_lash_shatters_obstacles_and_mines_for_points() {
    let mut game = playing_game(10);
    let tail = *game.snake.body.back().unwrap();
    // Clutter inside the tail arc, plus one far tile that must survive.
    game.obstacles.insert(Point {
        x: tail.x - 1,
        y: tail.y,
    });
    game.obstacles.insert(Point {
        x: tail.x,
        y: tail.y + 2,
    });
    game.mines.insert(Point {
        x: tail.x + 1,
        y: tail.y + 1,
    });
    game.obstacles.insert(Point { x: 35, y: 3 });
    let score_before = game.score;
    assert!(game.cast_coilcraft(CoilAbility::TailLash));
    assert_eq!(game.snake.body.len(), 9);
    assert_eq!(game.coilcraft.lash_cleared, 3);
    assert_eq!(game.obstacles.len(), 1);
    assert!(game.mines.is_empty());
    assert_eq!(game.score, score_before + 3 * LASH_CLEAR_POINTS);
}

#[test]
fn game_shed_leaves_husk_and_phases_through_the_body() {
    let mut game = playing_game(12);
    assert!(game.cast_coilcraft(CoilAbility::ShedSkin));
    assert_eq!(game.snake.body.len(), 9);
    assert_eq!(game.coilcraft.husk.len(), 12);
    assert!(game.coilcraft.phase_active());
    assert!(game.is_invincible_active());
}

#[test]
fn coilcraft_audio_event_has_notes_and_a_name() {
    for ability in 0..3 {
        let event = AudioEvent::Coilcraft {
            ability,
            success: true,
        };
        assert_eq!(event.name(), "coilcraft");
        assert!(!event.notes().is_empty());
    }
    let refused = AudioEvent::Coilcraft {
        ability: 0,
        success: false,
    };
    assert_eq!(refused.notes().len(), 1);
}

#[test]
fn coilcraft_state_survives_serde_round_trip() {
    // SaveState/HistoryState embed the engine, so its serde shape is
    // the persistence contract.
    let mut engine = Coilcraft::default();
    engine.cast(CoilAbility::CoilGuard, 10).unwrap();
    engine.leave_husk(&[Point { x: 5, y: 5 }, Point { x: 4, y: 5 }]);
    let json = serde_json::to_string(&engine).unwrap();
    let loaded: Coilcraft = serde_json::from_str(&json).unwrap();
    assert!(loaded.guard_active());
    assert_eq!(loaded.husk.len(), 2);
    assert_eq!(loaded.segments_spent, 2);
    // Old saves without the field still load (serde default).
    let empty: Coilcraft = serde_json::from_str("{}").unwrap();
    assert_eq!(empty.casts(), 0);
}
