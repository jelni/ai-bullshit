//! Momentum Engine: stamina-gated sprint, straight-line tiers,
//! exhaustion lockout, food/graze refuel (see src/game/momentum.rs).

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, FOOD_REFUEL, Game, GameState, MAX_STAMINA, Momentum, MomentumEvent,
    MomentumTier, OVERDRIVE_AT, RECOVER_AT, SURGE_AT, Theme,
};
use snake_game::snake::{Direction, Point};

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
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
    game
}

#[test]
fn fresh_momentum_is_full_and_can_sprint() {
    let momentum = Momentum::default();
    assert_eq!(momentum.stamina, MAX_STAMINA);
    assert!(momentum.can_sprint());
    assert_eq!(momentum.tier, MomentumTier::Cruise);
    assert!(momentum.hud_label(false).contains("[F] sprint"));
    assert!(momentum.summary_lines().is_empty());
}

#[test]
fn sprinting_drains_stamina() {
    let mut momentum = Momentum::default();
    for _ in 0..10 {
        let _ = momentum.on_sprint_tick(false);
    }
    assert!(momentum.stamina < MAX_STAMINA - 20.0);
    assert_eq!(momentum.sprint_ticks, 10);
    assert!(momentum.sprinting);
}

#[test]
fn straight_line_builds_surge_then_overdrive() {
    let mut momentum = Momentum::default();
    let mut tier_ups = Vec::new();
    for _ in 0..OVERDRIVE_AT {
        for event in momentum.on_sprint_tick(false) {
            if let MomentumEvent::TierUp { tier } = event {
                tier_ups.push(tier);
            }
        }
    }
    assert_eq!(
        tier_ups,
        vec![MomentumTier::Surge, MomentumTier::Overdrive]
    );
    assert_eq!(momentum.tier, MomentumTier::Overdrive);
    assert_eq!(momentum.peak_tier, MomentumTier::Overdrive);
    assert_eq!(momentum.best_straight, OVERDRIVE_AT);
    assert!(momentum.hud_label(true).contains("OVERDRIVE"));
}

#[test]
fn surge_threshold_is_exact() {
    let mut momentum = Momentum::default();
    for _ in 0..SURGE_AT - 1 {
        let _ = momentum.on_sprint_tick(false);
    }
    assert_eq!(momentum.tier, MomentumTier::Cruise);
    let events = momentum.on_sprint_tick(false);
    assert_eq!(
        events,
        vec![MomentumEvent::TierUp {
            tier: MomentumTier::Surge
        }]
    );
}

#[test]
fn turning_bleeds_stamina_and_resets_the_build() {
    let mut straight = Momentum::default();
    let mut turning = Momentum::default();
    for _ in 0..SURGE_AT {
        let _ = straight.on_sprint_tick(false);
        let _ = turning.on_sprint_tick(false);
    }
    let _ = straight.on_sprint_tick(false);
    let _ = turning.on_sprint_tick(true);
    assert_eq!(turning.tier, MomentumTier::Cruise);
    assert_eq!(turning.straight, SURGE_AT / 2);
    assert_eq!(turning.turns_bled, 1);
    assert!(turning.stamina < straight.stamina - 2.0);
}

#[test]
fn running_dry_exhausts_and_locks_out_until_recovery() {
    let mut momentum = Momentum::default();
    momentum.stamina = 4.0;
    let _ = momentum.on_sprint_tick(false);
    let events = momentum.on_sprint_tick(false);
    assert!(events.contains(&MomentumEvent::Exhausted));
    assert!(momentum.exhausted);
    assert!(!momentum.can_sprint());
    assert!(momentum.hud_label(true).contains("EXHAUSTED"));

    // Regen has a delay, then hysteresis: no recovery below the
    // threshold, recovery (with event) once past it.
    let mut recovered = false;
    for _ in 0..200 {
        if momentum
            .on_cruise_tick()
            .contains(&MomentumEvent::Recovered)
        {
            recovered = true;
            assert!(momentum.stamina >= RECOVER_AT);
            break;
        }
        assert!(momentum.exhausted || momentum.stamina >= RECOVER_AT);
    }
    assert!(recovered);
    assert!(momentum.can_sprint());
}

#[test]
fn regen_waits_for_the_delay() {
    let mut momentum = Momentum::default();
    momentum.stamina = 50.0;
    for _ in 0..10 {
        let _ = momentum.on_cruise_tick();
    }
    assert_eq!(momentum.stamina, 50.0);
    for _ in 0..30 {
        let _ = momentum.on_cruise_tick();
    }
    assert!(momentum.stamina > 50.0);
}

#[test]
fn food_refuels_and_pays_the_tier_bonus_at_speed() {
    let mut momentum = Momentum::default();
    // Cruising food: refuel only.
    momentum.stamina = 50.0;
    let (bonus, _) = momentum.on_food(1);
    assert_eq!(bonus, 0);
    assert_eq!(momentum.stamina, 50.0 + FOOD_REFUEL);

    // Overdrive food: bonus points and the stat trail.
    let mut fast = Momentum::default();
    for _ in 0..OVERDRIVE_AT {
        let _ = fast.on_sprint_tick(false);
    }
    let (bonus, _) = fast.on_food(2);
    assert_eq!(bonus, MomentumTier::Overdrive.food_bonus() * 2);
    assert_eq!(fast.food_sprinting, 2);
    assert_eq!(fast.momentum_points, bonus);
}

#[test]
fn refuel_can_clear_exhaustion() {
    let mut momentum = Momentum::default();
    momentum.stamina = 20.0;
    momentum.exhausted = true;
    let event = momentum.refuel(FOOD_REFUEL);
    assert_eq!(event, Some(MomentumEvent::Recovered));
    assert!(!momentum.exhausted);
    assert!(momentum.can_sprint());
}

#[test]
fn death_restores_a_usable_pool() {
    let mut momentum = Momentum::default();
    momentum.stamina = 0.0;
    momentum.exhausted = true;
    momentum.on_death();
    assert!(!momentum.exhausted);
    assert!(momentum.can_sprint());
    assert!(momentum.stamina >= RECOVER_AT);
}

#[test]
fn sprint_still_double_moves_and_drains_in_game() {
    let mut game = playing_game();
    game.is_sprinting = true;
    game.update();
    assert_eq!(game.snake.head(), Point { x: 12, y: 10 });
    assert!(game.momentum.sprinting);
    assert!(game.momentum.stamina < MAX_STAMINA);
}

#[test]
fn exhausted_sprint_does_not_double_move_and_toggle_is_refused() {
    let mut game = playing_game();
    game.momentum.stamina = 0.0;
    game.momentum.exhausted = true;
    assert!(!game.toggle_sprint());
    assert!(!game.is_sprinting);
    game.is_sprinting = true; // even forced intent cannot engage
    game.update();
    assert_eq!(game.snake.head(), Point { x: 11, y: 10 });
    assert!(!game.momentum.sprinting);
}

#[test]
fn exhaustion_in_game_clears_the_toggle() {
    let mut game = playing_game();
    game.momentum.stamina = 2.0;
    game.is_sprinting = true;
    game.update();
    assert!(game.momentum.exhausted);
    assert!(!game.is_sprinting);
    let events = game.drain_audio_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AudioEvent::MomentumExhausted))
    );
}

#[test]
fn eating_at_overdrive_pays_bonus_in_game() {
    let mut game = playing_game();
    for _ in 0..OVERDRIVE_AT {
        let _ = game.momentum.on_sprint_tick(false);
    }
    game.momentum.stamina = 90.0;
    // Food two cells ahead: the sprint tick lands on it.
    game.food = Point { x: 12, y: 10 };
    game.is_sprinting = true;
    let score_before = game.score;
    game.update();
    assert_eq!(game.food_eaten_session, 1);
    assert!(game.momentum.momentum_points > 0);
    assert!(game.score > score_before);
    assert!(game.momentum.food_sprinting >= 1);
}

#[test]
fn momentum_state_round_trips_through_save_json() {
    let mut game = playing_game();
    for _ in 0..SURGE_AT {
        let _ = game.momentum.on_sprint_tick(false);
    }
    let dir = std::env::temp_dir().join(format!("momentum-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let loaded: Momentum = serde_json::from_value(value["momentum"].clone()).unwrap();
    assert_eq!(loaded.tier, MomentumTier::Surge);
    assert_eq!(loaded.sprint_ticks, u64::from(SURGE_AT));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn old_saves_without_momentum_still_load() {
    // A save predating the Momentum Engine has no "momentum" key;
    // serde default must supply a fresh, full pool.
    let momentum: Momentum = serde_json::from_str("{}").unwrap();
    assert!(momentum.can_sprint());
}

#[test]
fn momentum_audio_events_have_distinct_phrases() {
    let surge = AudioEvent::MomentumTier { tier: 1 }.notes();
    let overdrive = AudioEvent::MomentumTier { tier: 2 }.notes();
    let exhausted = AudioEvent::MomentumExhausted.notes();
    let recovered = AudioEvent::MomentumRecovered.notes();
    assert!(!surge.is_empty() && !overdrive.is_empty());
    assert!(overdrive.len() > surge.len());
    assert!(!exhausted.is_empty() && !recovered.is_empty());
    assert_eq!(AudioEvent::MomentumExhausted.name(), "momentum-exhausted");
}

#[test]
fn summary_reports_how_the_run_was_run() {
    let mut momentum = Momentum::default();
    for _ in 0..OVERDRIVE_AT {
        let _ = momentum.on_sprint_tick(false);
    }
    let _ = momentum.on_food(1);
    let lines = momentum.summary_lines();
    assert!(lines[0].contains("OVERDRIVE"));
    assert!(lines.iter().any(|l| l.contains("Momentum food")));
}
