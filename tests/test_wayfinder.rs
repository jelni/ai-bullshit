//! Wayfinder Engine: the board shows the route, not just the
//! objectives (see `src/game/wayfinder.rs`). Regression context:
//! seed 1's longest food gap was 286 ticks and seed 2 died three
//! times in 161 ticks without foraging or reclaiming anything,
//! because nothing showed the way to any objective.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, HudPriority, ObjectiveCandidate,
    ObjectiveKind, Theme, WayBoard, WayTarget, Wayfinder, WayfinderEvent,
    WayfinderPreference, bfs_path, chevron,
};
use snake_game::snake::Point;

fn board(head: Point, blocked: HashSet<Point>) -> WayBoard {
    WayBoard {
        width: 40,
        height: 20,
        wrap: false,
        head,
        blocked,
    }
}

fn candidate(
    kind: ObjectiveKind,
    x: u16,
    y: u16,
    value: u32,
    ticks_left: Option<u32>,
) -> ObjectiveCandidate {
    ObjectiveCandidate::new(kind, Point { x, y }, value, ticks_left)
}

#[test]
fn bfs_routes_around_obstacles_through_the_gap() {
    // A wall at x=15 with one gap at y=14: the route must detour,
    // so it is longer than Manhattan and passes through the gap.
    let blocked: HashSet<Point> = (1..19)
        .filter(|y| *y != 14)
        .map(|y| Point { x: 15, y })
        .collect();
    let path = bfs_path(
        40,
        20,
        false,
        &blocked,
        Point { x: 10, y: 10 },
        Point { x: 20, y: 10 },
    )
    .expect("gap route exists");
    assert!(path.len() > 10, "detour beats Manhattan: {}", path.len());
    assert!(path.contains(&Point { x: 15, y: 14 }), "through the gap");
    assert_eq!(path.last(), Some(&Point { x: 20, y: 10 }));
    assert!(!path.iter().any(|cell| blocked.contains(cell)));
}

#[test]
fn bfs_unreachable_and_goal_cell_always_enterable() {
    // Fully walled goal: no path.
    let mut blocked = HashSet::new();
    for cell in [
        Point { x: 19, y: 10 },
        Point { x: 21, y: 10 },
        Point { x: 20, y: 9 },
        Point { x: 20, y: 11 },
    ] {
        blocked.insert(cell);
    }
    assert_eq!(
        bfs_path(
            40,
            20,
            false,
            &blocked,
            Point { x: 10, y: 10 },
            Point { x: 20, y: 10 },
        ),
        None
    );
    // An objective listed in `blocked` (under a body segment) is
    // still the destination.
    blocked.insert(Point { x: 12, y: 10 });
    let path = bfs_path(
        40,
        20,
        false,
        &blocked,
        Point { x: 10, y: 10 },
        Point { x: 12, y: 10 },
    )
    .expect("goal enterable");
    assert_eq!(path.len(), 2);
}

#[test]
fn bfs_wrap_takes_the_short_way_across_the_seam() {
    let path = bfs_path(
        40,
        20,
        true,
        &HashSet::new(),
        Point { x: 2, y: 10 },
        Point { x: 38, y: 10 },
    )
    .expect("wrap route");
    assert_eq!(path.len(), 4);
}

#[test]
fn urgency_tips_the_pick_toward_expiring_golden() {
    let head = Point { x: 10, y: 10 };
    let food = candidate(ObjectiveKind::Food, 14, 10, 30, None);
    let calm_golden =
        candidate(ObjectiveKind::GoldenForage, 24, 10, 40, Some(600));
    let expiring_golden =
        candidate(ObjectiveKind::GoldenForage, 24, 10, 40, Some(30));
    assert!(calm_golden.score(14) < food.score(4));
    assert!(expiring_golden.score(14) > food.score(4));

    let mut wayfinder = Wayfinder::default();
    wayfinder.update(&board(head, HashSet::new()), &[food, calm_golden], &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::Food)
    );

    let mut wayfinder = Wayfinder::default();
    wayfinder.update(
        &board(head, HashSet::new()),
        &[food, expiring_golden],
        &[],
    );
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::GoldenForage)
    );
    assert_eq!(wayfinder.trail.len(), 14);
}

#[test]
fn preference_cycles_and_filters_kinds() {
    let mut preference = WayfinderPreference::Auto;
    let order = [
        WayfinderPreference::Food,
        WayfinderPreference::Forage,
        WayfinderPreference::Remnant,
        WayfinderPreference::Off,
        WayfinderPreference::Auto,
    ];
    for expected in order {
        preference = preference.cycle();
        assert_eq!(preference, expected);
    }
    assert!(WayfinderPreference::Food.allows(ObjectiveKind::BonusFood));
    assert!(!WayfinderPreference::Food.allows(ObjectiveKind::GoldenForage));
    assert!(WayfinderPreference::Forage.allows(ObjectiveKind::RipeForage));
    assert!(WayfinderPreference::Remnant.allows(ObjectiveKind::RemnantHeart));
    assert!(!WayfinderPreference::Off.allows(ObjectiveKind::Food));
    // The beacon is Auto-only.
    assert!(WayfinderPreference::Auto.allows(ObjectiveKind::ContractBeacon));
    assert!(!WayfinderPreference::Food.allows(ObjectiveKind::ContractBeacon));
}

#[test]
fn preference_restricts_the_trail_and_off_clears_it() {
    let head = Point { x: 10, y: 10 };
    let candidates = [
        candidate(ObjectiveKind::Food, 12, 10, 30, None),
        candidate(ObjectiveKind::RemnantHeart, 13, 10, 80, Some(300)),
        candidate(ObjectiveKind::RipeForage, 20, 10, 18, None),
    ];
    let mut wayfinder = Wayfinder {
        preference: WayfinderPreference::Forage,
        ..Wayfinder::default()
    };
    wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::RipeForage)
    );

    wayfinder.preference = WayfinderPreference::Remnant;
    wayfinder.target = None;
    wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::RemnantHeart)
    );

    assert_eq!(wayfinder.cycle_preference(), WayfinderPreference::Off);
    wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
    assert_eq!(wayfinder.target, None);
    assert_eq!(wayfinder.trail, Vec::<Point>::new());
    assert!(wayfinder.hud_label().contains("off (Y)"));
}

#[test]
fn following_the_trail_builds_flow_and_pays_trailblazer() {
    let mut head = Point { x: 5, y: 10 };
    let candidates = [candidate(ObjectiveKind::Food, 17, 10, 30, None)];
    let mut wayfinder = Wayfinder::default();
    let mut arrival = None;
    for _ in 0..30 {
        let events =
            wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
        for event in events {
            if let WayfinderEvent::Arrived { .. } = event {
                arrival = Some(event);
            }
        }
        if arrival.is_some() {
            break;
        }
        head = wayfinder.next_step().expect("trail step");
    }
    let Some(WayfinderEvent::Arrived {
        bonus,
        stamina,
        share_percent,
        flow,
        ..
    }) = arrival
    else {
        panic!("never arrived: {arrival:?}");
    };
    assert_eq!(share_percent, 100);
    assert!(bonus > 0, "route bonus paid");
    assert!(stamina > 0.0, "stamina refuelled");
    assert!(flow >= 8, "flow built along the trail: {flow}");
    assert_eq!(wayfinder.routes_completed, 1);
    assert_eq!(wayfinder.trailblazer_bonuses, 1);
    assert_eq!(wayfinder.bonus_points_total, bonus);
    assert!(wayfinder.summary_lines()[0].contains("Trailblazer"));
}

#[test]
fn deviating_decays_flow_gradually_and_unfollowed_routes_pay_nothing() {
    let mut head = Point { x: 5, y: 10 };
    let candidates = [candidate(ObjectiveKind::Food, 25, 10, 30, None)];
    let mut wayfinder = Wayfinder::default();
    // Follow five breadcrumbs: flow 5 (first pass only picks).
    for _ in 0..6 {
        wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
        head = wayfinder.next_step().expect("trail step");
    }
    wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
    let flow_before = wayfinder.flow;
    assert!(flow_before >= 4, "flow={flow_before}");
    // Step off the trail (north): flow decays by the per-step
    // amount, it does not reset to zero.
    head = Point {
        x: head.x,
        y: head.y - 1,
    };
    wayfinder.update(&board(head, HashSet::new()), &candidates, &[]);
    assert_eq!(wayfinder.flow, flow_before - 2);
    assert!(wayfinder.flow > 0);

    // Arrival after mostly ignoring the route pays no bonus.
    let mut wayfinder = Wayfinder {
        target: Some(WayTarget {
            kind: ObjectiveKind::Food,
            point: Point { x: 10, y: 10 },
            value: 30,
            distance: 1,
            score: 0,
        }),
        route_followed: 2,
        route_steps: 10,
        route_distance: 10,
        prev_head: Some(Point { x: 9, y: 10 }),
        ..Wayfinder::default()
    };
    let events = wayfinder.update(
        &board(Point { x: 10, y: 10 }, HashSet::new()),
        &[candidate(ObjectiveKind::Food, 30, 10, 30, None)],
        &[],
    );
    assert!(events.iter().any(|event| matches!(
        event,
        WayfinderEvent::Arrived { bonus: 0, .. }
    )));
    assert_eq!(wayfinder.trailblazer_bonuses, 0);
}

#[test]
fn contested_when_a_rival_is_bfs_closer() {
    let head = Point { x: 5, y: 10 };
    let candidates = [candidate(ObjectiveKind::GoldenForage, 20, 10, 60, Some(120))];
    let mut wayfinder = Wayfinder::default();
    // Rival 3 steps from the golden patch, player 15: contested.
    let events = wayfinder.update(
        &board(head, HashSet::new()),
        &candidates,
        &[Point { x: 17, y: 10 }],
    );
    assert!(wayfinder.contested);
    assert_eq!(wayfinder.rival_distance, Some(3));
    assert!(events.iter().any(|event| matches!(
        event,
        WayfinderEvent::Contested {
            rival_distance: 3,
            ..
        }
    )));
    assert_eq!(wayfinder.contested_warnings, 1);
    assert!(wayfinder.hud_label().contains("rival 3!"));
    assert_eq!(wayfinder.trail_color(), (255, 90, 200));

    // A farther rival does not contest, and no second warning fires
    // while the same race stays contested.
    let events = wayfinder.update(
        &board(head, HashSet::new()),
        &candidates,
        &[Point { x: 17, y: 10 }],
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, WayfinderEvent::Contested { .. }))
    );
    let mut wayfinder = Wayfinder::default();
    wayfinder.update(
        &board(head, HashSet::new()),
        &candidates,
        &[Point { x: 5, y: 16 }],
    );
    assert!(!wayfinder.contested);
}

#[test]
fn blocked_best_objective_repicks_next_best_and_says_so() {
    // Heart walled in; food reachable. Trail goes to food, HUD and
    // event name the blocked heart.
    let mut blocked = HashSet::new();
    for cell in [
        Point { x: 29, y: 10 },
        Point { x: 31, y: 10 },
        Point { x: 30, y: 9 },
        Point { x: 30, y: 11 },
    ] {
        blocked.insert(cell);
    }
    let candidates = [
        candidate(ObjectiveKind::RemnantHeart, 30, 10, 80, Some(120)),
        candidate(ObjectiveKind::Food, 14, 10, 30, None),
    ];
    let mut wayfinder = Wayfinder::default();
    let events =
        wayfinder.update(&board(Point { x: 10, y: 10 }, blocked.clone()), &candidates, &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::Food)
    );
    assert_eq!(
        wayfinder.blocked.map(|target| target.kind),
        Some(ObjectiveKind::RemnantHeart)
    );
    assert!(events.iter().any(|event| matches!(
        event,
        WayfinderEvent::Blocked {
            kind: ObjectiveKind::RemnantHeart
        }
    )));
    assert!(wayfinder.hud_label().contains("heart"));
    assert_eq!(wayfinder.blocked_repicks, 1);

    // Nothing reachable at all: no lying trail, blocked state only.
    let mut wayfinder = Wayfinder::default();
    wayfinder.update(
        &board(Point { x: 10, y: 10 }, blocked),
        &[candidate(ObjectiveKind::RemnantHeart, 30, 10, 80, Some(120))],
        &[],
    );
    assert_eq!(wayfinder.target, None);
    assert_eq!(wayfinder.trail, Vec::<Point>::new());
    assert!(wayfinder.hud_label().contains("blocked"));
}

#[test]
fn current_target_keeps_trail_within_switch_margin() {
    let head = Point { x: 10, y: 10 };
    let food = candidate(ObjectiveKind::Food, 16, 10, 30, None);
    let mut wayfinder = Wayfinder::default();
    wayfinder.update(&board(head, HashSet::new()), &[food], &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::Food)
    );
    // A ripe patch a little better on paper does not steal the
    // route mid-walk; a golden jackpot does.
    let ripe = candidate(ObjectiveKind::RipeForage, 13, 10, 18, None);
    wayfinder.update(&board(head, HashSet::new()), &[food, ripe], &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::Food),
        "hysteresis keeps the route stable"
    );
    let golden =
        candidate(ObjectiveKind::GoldenForage, 15, 10, 60, Some(60));
    wayfinder.update(&board(head, HashSet::new()), &[food, golden], &[]);
    assert_eq!(
        wayfinder.target.map(|target| target.kind),
        Some(ObjectiveKind::GoldenForage)
    );
}

#[test]
fn chevrons_point_along_the_trail() {
    assert_eq!(
        chevron(Point { x: 5, y: 5 }, Point { x: 6, y: 5 }),
        '\u{2192}'
    );
    assert_eq!(
        chevron(Point { x: 5, y: 5 }, Point { x: 4, y: 5 }),
        '\u{2190}'
    );
    assert_eq!(
        chevron(Point { x: 5, y: 5 }, Point { x: 5, y: 6 }),
        '\u{2193}'
    );
    assert_eq!(
        chevron(Point { x: 5, y: 5 }, Point { x: 5, y: 4 }),
        '\u{2191}'
    );
}

#[test]
fn mode_gating_matches_forage_and_remnant() {
    assert!(Wayfinder::mode_supported(GameMode::SinglePlayer));
    assert!(!Wayfinder::mode_supported(GameMode::Campaign));
    assert!(!Wayfinder::mode_supported(GameMode::Maze));
    assert!(!Wayfinder::mode_supported(GameMode::LocalMultiplayer));
}

#[test]
fn serde_defaults_and_round_trip() {
    // Old saves have no wayfinder fields at all.
    let fresh: Wayfinder = serde_json::from_str("{}").unwrap();
    assert_eq!(fresh.preference, WayfinderPreference::Auto);
    assert_eq!(fresh.target, None);

    let wayfinder = Wayfinder {
        preference: WayfinderPreference::Forage,
        flow: 7,
        best_flow: 11,
        trailblazer_bonuses: 3,
        ..Wayfinder::default()
    };
    let text = serde_json::to_string(&wayfinder).unwrap();
    let loaded: Wayfinder = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded.preference, WayfinderPreference::Forage);
    assert_eq!(loaded.flow, 7);
    assert_eq!(loaded.best_flow, 11);
    assert_eq!(loaded.trailblazer_bonuses, 3);
}

#[test]
fn game_integration_trail_hud_segment_and_cycle() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    game.update();
    let target = game.wayfinder.target.expect("trail picked a target");
    assert_ne!(game.wayfinder.trail, Vec::<Point>::new());
    assert_eq!(game.wayfinder.trail.last(), Some(&target.point));
    assert_eq!(
        game.wayfinder.next_step(),
        game.wayfinder.trail.first().copied()
    );
    let segments = game.hud_segments();
    let segment = segments
        .iter()
        .find(|segment| segment.key == "wayfinder")
        .expect("wayfinder HUD segment");
    assert!(matches!(
        segment.priority,
        HudPriority::Normal | HudPriority::High
    ));

    assert_eq!(game.cycle_wayfinder(), WayfinderPreference::Food);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::Wayfinder { moment: 0, .. }))
    );
    assert_eq!(
        game.announcer.latest().map(|a| a.kind),
        Some(snake_game::accessibility::AnnouncementKind::Wayfinder)
    );
    // Cycle to Off: the next tick clears the trail.
    game.cycle_wayfinder();
    game.cycle_wayfinder();
    game.cycle_wayfinder();
    assert_eq!(game.wayfinder.preference, WayfinderPreference::Off);
    game.update();
    assert_eq!(game.wayfinder.target, None);
    assert_eq!(game.wayfinder.trail, Vec::<Point>::new());
}

#[test]
fn wayfinder_survives_save_round_trip() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.cycle_wayfinder();
    game.cycle_wayfinder();
    let dir = std::env::temp_dir().join(format!("wayfinder-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"wayfinder\""), "wayfinder persisted");
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let loaded: Wayfinder =
        serde_json::from_value(value["wayfinder"].clone()).unwrap();
    assert_eq!(loaded.preference, WayfinderPreference::Forage);
    assert_eq!(loaded.preference_cycles, 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wayfinder_audio_moments_all_sing() {
    for moment in 0..4u8 {
        let event = AudioEvent::Wayfinder { moment, detail: 2 };
        assert_eq!(event.name(), "wayfinder");
        assert!(!event.notes().is_empty(), "moment {moment}");
    }
}
