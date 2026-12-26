//! Run Contracts: rotating timed objectives in every supported mode.
//! Regression target: playtest runs had escalation (arena) and rivalry
//! (ghost) but nothing directed to chase between foods.

use rand::SeedableRng;
use snake_game::game::contracts::ISSUE_COOLDOWN_TICKS;
use snake_game::game::{
    ContractDirector, ContractKind, ContractOutcome, ContractSnapshot, Difficulty, Game,
    GameMode, GameState, Theme,
};
use snake_game::snake::Point;

fn snap(food: u32, chain: u32, length: u32, phase: u32, deaths: u32, head: Point) -> ContractSnapshot {
    ContractSnapshot {
        food,
        chain,
        length,
        arena_phase: phase,
        deaths,
        head,
    }
}

fn base() -> ContractSnapshot {
    snap(0, 0, 3, 0, 0, Point { x: 20, y: 10 })
}

#[test]
fn feast_completes_at_target_and_pays() {
    let mut director = ContractDirector::default();
    director.issue(ContractKind::Feast, base(), None);
    let target = director.active.as_ref().unwrap().target;
    assert_eq!(target, 5);
    for food in 1..target {
        assert!(director.observe(snap(food, 0, 3, 0, 0, base().head)).is_none());
    }
    let outcome = director.observe(snap(target, 0, 3, 0, 0, base().head));
    assert!(matches!(
        outcome,
        Some(ContractOutcome::Completed {
            kind: ContractKind::Feast,
            streak: 1,
            ..
        })
    ));
    assert_eq!(director.completed, 1);
    assert!(director.coins_earned > 0);
    assert!(director.active.is_none());
    assert_eq!(director.cooldown_ticks, ISSUE_COOLDOWN_TICKS);
}

#[test]
fn contract_expires_at_deadline_and_breaks_streak() {
    let mut director = ContractDirector::default();
    director.streak = 3;
    director.issue(ContractKind::Chain, base(), None);
    let deadline = director.active.as_ref().unwrap().deadline_ticks;
    let mut outcome = None;
    for _ in 0..deadline {
        outcome = director.observe(base());
    }
    assert_eq!(
        outcome,
        Some(ContractOutcome::Failed {
            kind: ContractKind::Chain
        })
    );
    assert_eq!(director.failed, 1);
    assert_eq!(director.streak, 0);
}

#[test]
fn chain_tracks_best_not_current() {
    let mut director = ContractDirector::default();
    director.issue(ContractKind::Chain, base(), None);
    // Chain spikes to 3 then collapses; progress keeps the best.
    assert!(director.observe(snap(0, 3, 3, 0, 0, base().head)).is_none());
    assert!(director.observe(snap(0, 0, 3, 0, 0, base().head)).is_none());
    assert_eq!(director.active.as_ref().unwrap().progress, 3);
    let outcome = director.observe(snap(0, 4, 3, 0, 0, base().head));
    assert!(matches!(outcome, Some(ContractOutcome::Completed { .. })));
}

#[test]
fn beacon_deadline_scales_with_distance_and_arrival_completes() {
    let mut director = ContractDirector::default();
    let beacon = Point { x: 35, y: 10 };
    director.issue(ContractKind::Beacon, base(), Some(beacon));
    let contract = director.active.as_ref().unwrap();
    assert_eq!(contract.deadline_ticks, 15 * 4 + 120);
    assert_eq!(director.beacon(), Some(beacon));
    let label = director.hud_label(base().head).unwrap();
    assert!(label.contains("15 away"), "{label}");
    assert!(director.observe(base()).is_none());
    let outcome = director.observe(snap(0, 0, 3, 0, 0, beacon));
    assert!(matches!(
        outcome,
        Some(ContractOutcome::Completed {
            kind: ContractKind::Beacon,
            ..
        })
    ));
    assert_eq!(director.beacon(), None);
}

#[test]
fn endurance_fails_on_death_even_at_the_finish_line() {
    let mut director = ContractDirector::default();
    director.issue(ContractKind::Endurance, base(), None);
    let target = director.active.as_ref().unwrap().target;
    for _ in 1..target {
        assert!(director.observe(base()).is_none());
    }
    // The tick that would complete it, but the player died on it.
    let outcome = director.observe(snap(0, 0, 3, 0, 1, base().head));
    assert_eq!(
        outcome,
        Some(ContractOutcome::Failed {
            kind: ContractKind::Endurance
        })
    );
}

#[test]
fn endurance_completes_deathless() {
    let mut director = ContractDirector::default();
    director.issue(ContractKind::Endurance, base(), None);
    let target = director.active.as_ref().unwrap().target;
    let mut outcome = None;
    for _ in 0..target {
        outcome = director.observe(base());
    }
    assert!(matches!(outcome, Some(ContractOutcome::Completed { .. })));
}

#[test]
fn length_and_arena_progress_are_run_relative() {
    let mut director = ContractDirector::default();
    director.issue(ContractKind::Length, snap(0, 0, 20, 0, 0, base().head), None);
    assert_eq!(director.active.as_ref().unwrap().target, 25);
    assert!(director
        .observe(snap(0, 0, 24, 0, 0, base().head))
        .is_none());
    assert!(matches!(
        director.observe(snap(0, 0, 25, 0, 0, base().head)),
        Some(ContractOutcome::Completed { .. })
    ));

    director.issue(ContractKind::Arena, snap(0, 0, 25, 3, 0, base().head), None);
    assert!(director
        .observe(snap(0, 0, 25, 3, 0, base().head))
        .is_none());
    assert!(matches!(
        director.observe(snap(0, 0, 25, 4, 0, base().head)),
        Some(ContractOutcome::Completed { .. })
    ));
}

#[test]
fn targets_and_rewards_escalate_with_tier_and_streak() {
    let mut director = ContractDirector::default();
    director.issue(ContractKind::Feast, base(), None);
    let first = director.active.clone().unwrap();
    director.completed = 8;
    director.streak = 3;
    director.issue(ContractKind::Feast, base(), None);
    let later = director.active.clone().unwrap();
    assert!(later.target > first.target);
    assert!(later.reward_coins > first.reward_coins * 2);
    assert!(later.reward_score > first.reward_score);
}

#[test]
fn choose_kind_never_repeats_and_skips_arena_when_unsupported() {
    let mut director = ContractDirector::default();
    for _ in 0..200 {
        let kind = director.choose_kind(false);
        assert_ne!(kind, ContractKind::Arena);
        assert_ne!(Some(kind), director.last_kind);
        director.last_kind = Some(kind);
    }
}

#[test]
fn hud_and_summary_read_clearly() {
    let mut director = ContractDirector::default();
    assert!(director.hud_label(base().head).is_none());
    assert!(director.summary_lines().is_empty());
    director.issue(ContractKind::Feast, base(), None);
    director.observe(snap(2, 0, 3, 0, 0, base().head));
    let label = director.hud_label(base().head).unwrap();
    assert!(label.starts_with("Contract Feast 2/5 ("), "{label}");
    director.completed = 2;
    director.failed = 1;
    director.best_streak = 2;
    director.coins_earned = 90;
    assert_eq!(
        director.summary_lines(),
        vec!["Contracts: 2 done, 1 failed, best streak 2, +90 coins".to_string()]
    );
}

fn seeded_game(mode: GameMode) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.mode = mode;
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn game_issues_a_contract_on_the_first_tick() {
    let mut game = seeded_game(GameMode::SinglePlayer);
    assert!(game.contracts.active.is_none());
    game.update();
    let contract = game.contracts.active.as_ref().expect("contract issued");
    assert!(contract.deadline_ticks > 0);
    if contract.kind == ContractKind::Beacon {
        let beacon = contract.beacon.expect("beacon placed");
        let head = game.snake.head();
        assert!(beacon.x.abs_diff(head.x) + beacon.y.abs_diff(head.y) >= 10);
        assert!(!game.obstacles.contains(&beacon));
    }
}

#[test]
fn unsupported_modes_get_no_contracts() {
    for mode in [GameMode::Zen, GameMode::Sandbox, GameMode::Campaign] {
        let mut game = seeded_game(mode);
        for _ in 0..10 {
            game.update();
        }
        assert!(game.contracts.active.is_none(), "{mode:?}");
    }
}

#[test]
fn completing_a_contract_in_game_pays_coins_score_and_xp() {
    let mut game = seeded_game(GameMode::SinglePlayer);
    game.update(); // issue whatever the RNG chose
    // Replace with a feast one food from done, then eat via snapshot:
    // drive the director through the game by forcing progress.
    let snapshot = ContractSnapshot {
        food: game.food_eaten_session,
        chain: 0,
        length: 3,
        arena_phase: game.arena.phase,
        deaths: game.director.deaths,
        head: game.snake.head(),
    };
    game.contracts.issue(ContractKind::Feast, snapshot, None);
    game.food_eaten_session += 5;
    let coins_before = game.stats.coins;
    let score_before = game.score;
    game.update();
    assert_eq!(game.contracts.completed, 1);
    assert!(game.stats.coins > coins_before);
    assert!(game.score >= score_before + 15);
    assert!(
        game.drain_audio_events().iter().any(|event| matches!(
            event,
            snake_game::audio::AudioEvent::ContractComplete { .. }
        )),
        "completion must sound"
    );
}

#[test]
fn contract_audio_voices_are_distinct() {
    let done = snake_game::audio::AudioEvent::ContractComplete { streak: 1 };
    let streaky = snake_game::audio::AudioEvent::ContractComplete { streak: 6 };
    let lost = snake_game::audio::AudioEvent::ContractFailed;
    assert_eq!(done.name(), "contract-complete");
    assert_eq!(lost.name(), "contract-failed");
    assert!(done.notes().len() >= 4);
    // Streak lifts the fanfare root.
    assert!(streaky.notes()[0].midi > done.notes()[0].midi);
    assert!(!lost.notes().is_empty());
    assert!(done.render().peak() > 0.0);
}

#[test]
fn contracts_survive_save_round_trip_shape() {
    let mut director = ContractDirector::default();
    director.issue(
        ContractKind::Beacon,
        base(),
        Some(Point { x: 30, y: 15 }),
    );
    director.completed = 3;
    let json = serde_json::to_string(&director).unwrap();
    let restored: ContractDirector = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.completed, 3);
    assert_eq!(restored.beacon(), Some(Point { x: 30, y: 15 }));
}
