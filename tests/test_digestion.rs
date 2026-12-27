//! Digestion Engine: meals travel the body and digest at the
//! tail (see `src/game/digestion.rs`). Regression context:
//! playtest `SinglePlayer` seed 1 paid 81 food-ledger points of
//! 1075 while pickups paid 516 — eating was ~7% of the score
//! and invisible on the body.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BolusKind, CoilAbility, DIGESTION_BONUS_MIN_BODY,
    DIGESTION_CHAIN_BONUS_AT, DIGESTION_CHAIN_WINDOW_TICKS, Difficulty,
    DigestionEngine, Game, GameMode, GameState, MomentumTier,
    PERISTALSIS_BASE_MILLI, PERISTALSIS_OVERDRIVE_MILLI,
    PERISTALSIS_SPRINT_MILLI, PERISTALSIS_SURGE_MILLI, Theme,
};
use snake_game::snake::Point;

fn engine() -> DigestionEngine {
    DigestionEngine::default()
}

/// Tick `engine` at cruise until `count` digestions land or the
/// budget runs out; returns every digestion seen.
fn run_until_digested(
    digestion: &mut DigestionEngine,
    body_len: usize,
    count: usize,
    budget: u32,
) -> Vec<snake_game::game::Digested> {
    let mut seen = Vec::new();
    for _ in 0..budget {
        seen.extend(digestion.tick(body_len, false, MomentumTier::Cruise));
        if seen.len() >= count {
            break;
        }
    }
    seen
}

#[test]
fn kinds_have_distinct_faces() {
    let glyphs: Vec<char> =
        BolusKind::ALL.iter().map(|kind| kind.glyph()).collect();
    for (i, glyph) in glyphs.iter().enumerate() {
        assert!(!glyphs[..i].contains(glyph), "glyph {glyph} repeats");
    }
    let colors: Vec<(u8, u8, u8)> =
        BolusKind::ALL.iter().map(|kind| kind.color()).collect();
    for (i, color) in colors.iter().enumerate() {
        assert!(!colors[..i].contains(color), "color {color:?} repeats");
    }
}

#[test]
fn swallow_enters_at_the_neck_and_counts_by_kind() {
    let mut digestion = engine();
    let swallow = digestion.swallow(BolusKind::Golden, 70, 12);
    assert_eq!(swallow.bolus.segment(12), 1, "fresh meal at the neck");
    assert_eq!(swallow.gut, 1);
    assert!(!swallow.stuffed);
    digestion.swallow(BolusKind::Food, 4, 12);
    digestion.swallow(BolusKind::Prey, 90, 12);
    assert_eq!(digestion.eaten, 3);
    assert_eq!(digestion.eaten_golden, 1);
    assert_eq!(digestion.eaten_food, 1);
    assert_eq!(digestion.eaten_prey, 1);
    assert_eq!(digestion.peak_gut, 3);
}

#[test]
fn bolus_travels_tail_ward_and_digests_at_the_tail() {
    let mut digestion = engine();
    digestion.swallow(BolusKind::Food, 4, 10);
    // One tick: exactly one peristalsis step deeper.
    let finished = digestion.tick(10, false, MomentumTier::Cruise);
    assert_eq!(finished.len(), 0);
    assert_eq!(digestion.boluses[0].age_milli, PERISTALSIS_BASE_MILLI);
    // A 10-long body: journey is 9 segments x 7 ticks.
    let seen = run_until_digested(&mut digestion, 10, 1, 200);
    assert_eq!(seen.len(), 1, "the meal finished its journey");
    assert_eq!(seen[0].chain, 1);
    assert_eq!(seen[0].bonus, 0, "first link pays no bonus");
    assert!(seen[0].stamina > 0.0, "digestion refuels");
    assert!(seen[0].reflex > 0.0, "digestion charges Reflex");
    assert_eq!(digestion.boluses.len(), 0);
    assert_eq!(digestion.digested, 1);
}

#[test]
fn sprinting_and_tiers_hurry_peristalsis() {
    assert_eq!(
        DigestionEngine::peristalsis_milli(false, MomentumTier::Cruise, false),
        PERISTALSIS_BASE_MILLI
    );
    assert_eq!(
        DigestionEngine::peristalsis_milli(true, MomentumTier::Cruise, false),
        PERISTALSIS_SPRINT_MILLI
    );
    assert_eq!(
        DigestionEngine::peristalsis_milli(false, MomentumTier::Surge, false),
        PERISTALSIS_SURGE_MILLI
    );
    assert_eq!(
        DigestionEngine::peristalsis_milli(
            false,
            MomentumTier::Overdrive,
            false
        ),
        PERISTALSIS_OVERDRIVE_MILLI
    );
    // A sprinting gut digests strictly sooner than a cruising one.
    let mut cruise = engine();
    cruise.swallow(BolusKind::Food, 4, 12);
    let mut sprint = engine();
    sprint.swallow(BolusKind::Food, 4, 12);
    let mut cruise_ticks = 0;
    while cruise
        .tick(12, false, MomentumTier::Cruise)
        .is_empty()
    {
        cruise_ticks += 1;
    }
    let mut sprint_ticks = 0;
    while sprint.tick(12, true, MomentumTier::Cruise).is_empty() {
        sprint_ticks += 1;
    }
    assert!(sprint_ticks < cruise_ticks);
}

#[test]
fn capacity_scales_with_length() {
    assert_eq!(DigestionEngine::capacity(3), 3);
    assert_eq!(DigestionEngine::capacity(9), 5);
    assert_eq!(DigestionEngine::capacity(24), 10);
    assert!(!DigestionEngine::is_stuffed(5, 9));
    assert!(DigestionEngine::is_stuffed(6, 9));
}

#[test]
fn gorging_stuffs_the_gut_and_slows_it() {
    let mut digestion = engine();
    // Capacity at length 9 is 5; the sixth meal stuffs.
    for _ in 0..5 {
        let swallow = digestion.swallow(BolusKind::Food, 4, 9);
        assert!(!swallow.became_stuffed);
    }
    let sixth = digestion.swallow(BolusKind::Food, 4, 9);
    assert!(sixth.became_stuffed, "transition is reported once");
    assert!(sixth.stuffed);
    let seventh = digestion.swallow(BolusKind::Food, 4, 9);
    assert!(!seventh.became_stuffed, "already stuffed: no re-warning");
    assert_eq!(digestion.stuffed_events, 1);
    // Stuffed peristalsis is halved at every effort.
    assert_eq!(
        DigestionEngine::peristalsis_milli(false, MomentumTier::Cruise, true),
        PERISTALSIS_BASE_MILLI / 2
    );
    assert!(
        DigestionEngine::peristalsis_milli(true, MomentumTier::Overdrive, true)
            < PERISTALSIS_OVERDRIVE_MILLI
    );
    digestion.tick(9, false, MomentumTier::Cruise);
    assert_eq!(digestion.stuffed_ticks, 1);
    assert!(digestion.hud_label().contains("STUFFED"));
}

#[test]
fn chain_bonus_pays_from_the_third_link_and_escalates() {
    let value = 40;
    assert_eq!(DigestionEngine::chain_bonus(1, value, 12, false), 0);
    assert_eq!(DigestionEngine::chain_bonus(2, value, 12, false), 0);
    let third =
        DigestionEngine::chain_bonus(DIGESTION_CHAIN_BONUS_AT, value, 12, false);
    let fourth = DigestionEngine::chain_bonus(4, value, 12, false);
    let fifth = DigestionEngine::chain_bonus(5, value, 12, false);
    assert!(third > 0);
    assert!(fourth > third, "links escalate");
    assert!(fifth > fourth);
    // Richer meals pay more; the cap binds a runaway chain.
    assert!(
        DigestionEngine::chain_bonus(3, 110, 12, false) > third
    );
    assert_eq!(
        DigestionEngine::chain_bonus(50, 500, 30, false),
        snake_game::game::DIGESTION_BONUS_CAP
    );
}

#[test]
fn chain_bonus_gates_on_body_length_and_halves_when_stuffed() {
    // Staged short snakes keep exact scores.
    assert_eq!(
        DigestionEngine::chain_bonus(
            5,
            100,
            DIGESTION_BONUS_MIN_BODY - 1,
            false
        ),
        0
    );
    assert!(
        DigestionEngine::chain_bonus(5, 100, DIGESTION_BONUS_MIN_BODY, false)
            > 0
    );
    let full = DigestionEngine::chain_bonus(5, 100, 12, false);
    assert_eq!(DigestionEngine::chain_bonus(5, 100, 12, true), full / 2);
}

#[test]
fn digestions_in_rhythm_chain_and_pay() {
    let mut digestion = engine();
    // Three meals swallowed together travel together and finish
    // on the same tick: a chain of three, bonus on the third.
    for _ in 0..3 {
        digestion.swallow(BolusKind::Bonus, 40, 12);
    }
    let seen = run_until_digested(&mut digestion, 12, 3, 300);
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0].chain, 1);
    assert_eq!(seen[1].chain, 2);
    assert_eq!(seen[2].chain, 3);
    assert!(seen[2].bonus > 0, "third link pays");
    assert_eq!(digestion.best_chain, 3);
    assert_eq!(digestion.bonus_total, seen[2].bonus);
}

#[test]
fn chain_expires_outside_the_window() {
    let mut digestion = engine();
    digestion.swallow(BolusKind::Food, 4, 8);
    let seen = run_until_digested(&mut digestion, 8, 1, 200);
    assert_eq!(seen[0].chain, 1);
    // Wait out the window with an empty gut: the chain dies
    // where the HUD can see it.
    for _ in 0..=DIGESTION_CHAIN_WINDOW_TICKS {
        digestion.tick(8, false, MomentumTier::Cruise);
    }
    assert_eq!(digestion.chain, 0);
    assert!(!digestion.chain_live());
    digestion.swallow(BolusKind::Food, 4, 8);
    let seen = run_until_digested(&mut digestion, 8, 1, 200);
    assert_eq!(seen[0].chain, 1, "a late meal restarts the chain");
}

#[test]
fn clamp_drops_boluses_beyond_the_new_tail() {
    let mut digestion = engine();
    digestion.swallow(BolusKind::Food, 4, 12);
    digestion.swallow(BolusKind::Prey, 90, 12);
    let journey = digestion.boluses[1].journey_milli;
    digestion.boluses[1].age_milli = journey * 95 / 100;
    // A segment spend shortens 12 -> 8: the deep meal drops,
    // the neck meal survives untouched.
    let dropped = digestion.clamp_to_body(12, 8);
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].kind, BolusKind::Prey);
    assert_eq!(digestion.boluses.len(), 1);
    assert_eq!(digestion.boluses[0].age_milli, 0);
    assert_eq!(digestion.dropped, 1);
}

#[test]
fn mirror_reverses_depths_for_the_recoil() {
    let mut digestion = engine();
    digestion.swallow(BolusKind::Food, 4, 11);
    let journey = digestion.boluses[0].journey_milli;
    digestion.boluses[0].age_milli = journey * 9 / 10;
    digestion.mirror(11);
    assert_eq!(digestion.boluses[0].age_milli, journey / 10);
    digestion.mirror(11);
    assert_eq!(digestion.boluses[0].age_milli, journey * 9 / 10);
}

#[test]
fn death_spills_the_undigested_richest_first() {
    let mut digestion = engine();
    digestion.swallow(BolusKind::Food, 4, 12);
    digestion.swallow(BolusKind::Prey, 90, 12);
    digestion.swallow(BolusKind::Golden, 70, 12);
    digestion.chain = 3;
    let spill = digestion.spill();
    assert_eq!(spill.boluses.len(), 3);
    assert_eq!(spill.boluses[0].kind, BolusKind::Prey);
    assert_eq!(spill.value, 164);
    assert_eq!(digestion.boluses.len(), 0);
    assert_eq!(digestion.chain, 0, "the chain dies with the life");
    assert_eq!(digestion.spilled, 3);
    assert_eq!(digestion.spilled_value, 164);
    assert!(digestion.spill().is_empty(), "nothing left to spill");
}

#[test]
fn hud_label_shows_gut_eta_chain_and_contents() {
    let mut digestion = engine();
    digestion.tick(12, false, MomentumTier::Cruise);
    let empty = digestion.hud_label();
    assert!(empty.contains("gut 0/6"), "{empty}");
    assert!(empty.contains("[O]"), "{empty}");
    digestion.swallow(BolusKind::Golden, 70, 12);
    digestion.chain = 2;
    let label = digestion.hud_label();
    assert!(label.contains("gut 1/6"), "{label}");
    assert!(label.contains("digest"), "{label}");
    assert!(label.contains("chain x2"), "{label}");
    assert!(digestion.next_digest_eta().is_some());
    digestion.gut_view = true;
    let detailed = digestion.hud_label();
    assert!(
        detailed.contains(BolusKind::Golden.glyph()),
        "gut view names the contents: {detailed}"
    );
}

#[test]
fn summary_and_rank_reflect_the_gut() {
    let mut digestion = engine();
    assert!(digestion.summary_lines().is_empty(), "quiet gut stays quiet");
    assert_eq!(digestion.rank(), "Empty Stomach");
    for _ in 0..3 {
        digestion.swallow(BolusKind::Bonus, 40, 12);
    }
    run_until_digested(&mut digestion, 12, 3, 300);
    let lines = digestion.summary_lines();
    assert!(lines[0].contains("3 meal(s) swallowed"), "{}", lines[0]);
    assert!(lines[0].contains("best chain x3"), "{}", lines[0]);
}

#[test]
fn reset_keeps_gut_view_and_clears_the_run() {
    let mut digestion = engine();
    digestion.gut_view = true;
    digestion.swallow(BolusKind::Food, 4, 9);
    digestion.reset();
    assert!(digestion.gut_view, "preference survives reset");
    assert_eq!(digestion.boluses.len(), 0);
    assert_eq!(digestion.eaten, 0);
}

#[test]
fn mode_support_matches_the_arena_set() {
    assert!(DigestionEngine::mode_supported(GameMode::SinglePlayer));
    assert_eq!(
        DigestionEngine::mode_supported(GameMode::SinglePlayer),
        snake_game::game::HuntEngine::mode_supported(GameMode::SinglePlayer)
    );
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

/// Grow the staged snake to `len` in a straight line behind the
/// head, keeping the head cell.
fn grow_to(game: &mut Game, len: usize) {
    let head = game.snake.head();
    game.snake.body = (0..len)
        .map(|i| Point {
            x: head.x - u16::try_from(i).unwrap_or(0),
            y: head.y,
        })
        .collect();
    game.snake.rebuild_map();
}

#[test]
fn eating_food_swallows_a_bolus_with_a_gulp() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.drain_audio_events();
    assert!(game.process_food_collision(head, false));
    assert_eq!(game.digestion.eaten_food, 1);
    assert_eq!(game.digestion.boluses.len(), 1);
    assert_eq!(game.digestion.boluses[0].kind, BolusKind::Food);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|e| matches!(e, AudioEvent::Digestion { moment: 0, .. })),
        "gulp sounded"
    );
}

#[test]
fn digestion_pays_into_the_food_ledger_and_sounds() {
    let mut game = playing_game();
    grow_to(&mut game, 12);
    // Stage a chain of two with a rich meal at the tail: the
    // next update digests it as link three and pays.
    game.digestion.chain = 2;
    game.digestion.last_digest_tick = Some(game.digestion.ticks);
    game.digestion.swallow(BolusKind::Prey, 90, 12);
    let journey = game.digestion.boluses[0].journey_milli;
    game.digestion.boluses[0].age_milli = journey - 500;
    let score_before = game.score;
    game.momentum.stamina = 40.0;
    game.drain_audio_events();
    game.update();
    assert_eq!(game.digestion.digested, 1);
    assert_eq!(game.digestion.best_chain, 3);
    assert!(game.digestion.bonus_total > 0);
    assert!(
        game.score >= score_before + game.digestion.bonus_total,
        "bonus reached the score"
    );
    assert!(game.momentum.stamina > 40.0, "digestion refuelled");
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|e| matches!(e, AudioEvent::Digestion { moment: 1, .. })),
        "digest chime sounded"
    );
}

#[test]
fn hud_segment_is_always_present_and_raised_when_stuffed() {
    let mut game = playing_game();
    let segments = game.hud_segments();
    assert!(
        segments.iter().any(|segment| segment.key == "digestion"),
        "gut segment discoverable from the first tick"
    );
    grow_to(&mut game, 9);
    for _ in 0..7 {
        game.digestion.swallow(BolusKind::Food, 4, 9);
    }
    assert!(game.digestion.stuffed);
    let segments = game.hud_segments();
    let segment = segments
        .iter()
        .find(|segment| segment.key == "digestion")
        .expect("digestion segment");
    assert!(segment.text.contains("STUFFED"), "{}", segment.text);
    assert_eq!(
        segment.priority,
        snake_game::game::HudPriority::High,
        "stuffed raises the segment"
    );
}

#[test]
fn toggle_gut_view_announces_and_sounds() {
    let mut game = playing_game();
    game.drain_audio_events();
    assert!(game.toggle_gut_view());
    assert!(!game.toggle_gut_view());
    let events = game.drain_audio_events();
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, AudioEvent::Digestion { moment: 3, .. }))
            .count(),
        2
    );
    assert!(
        game.announcer
            .latest()
            .is_some_and(|a| a.text.contains("Gut view"))
    );
}

#[test]
fn coilcraft_spend_clamps_the_gut() {
    let mut game = playing_game();
    grow_to(&mut game, 12);
    game.digestion.swallow(BolusKind::Prey, 90, 12);
    let journey = game.digestion.boluses[0].journey_milli;
    game.digestion.boluses[0].age_milli = journey * 97 / 100;
    // Tail Lash spends one segment: the meal at the old tail
    // drops instead of floating past the body.
    assert!(game.cast_coilcraft(CoilAbility::TailLash));
    assert_eq!(game.snake.body.len(), 11);
    assert_eq!(game.digestion.boluses.len(), 0);
    assert_eq!(game.digestion.dropped, 1);
}

#[test]
fn death_spills_into_remnant_shards() {
    let mut game = playing_game();
    grow_to(&mut game, 12);
    game.lives = 1;
    game.digestion.swallow(BolusKind::Prey, 90, 12);
let journey = game.digestion.boluses[0].journey_milli;
    game.digestion.boluses[0].age_milli = journey / 2;
    game.digestion.swallow(BolusKind::Golden, 70, 12);
let journey = game.digestion.boluses[1].journey_milli;
    game.digestion.boluses[1].age_milli = journey / 4;
    let shards_before = game.remnant.shards.len();
    game.handle_death("test");
    assert!(game.digestion.boluses.is_empty(), "gut emptied by death");
    assert_eq!(game.digestion.spilled, 2);
    assert!(
        game.remnant.shards.len() > shards_before,
        "the body left a legacy"
    );
    assert!(
        game.digestion.spill_shards >= 1,
        "spilled meals crystallised as extra shards"
    );
}

#[test]
fn digestion_state_round_trips_through_serde() {
    let mut digestion = engine();
    digestion.swallow(BolusKind::Golden, 70, 12);
    digestion.chain = 3;
    digestion.bonus_total = 42;
    digestion.gut_view = true;
    let json = serde_json::to_string(&digestion).expect("serialize");
    let back: DigestionEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.boluses.len(), 1);
    assert_eq!(back.boluses[0].kind, BolusKind::Golden);
    assert_eq!(back.chain, 3);
    assert_eq!(back.bonus_total, 42);
    assert!(back.gut_view);
    // Old saves without digestion fields default cleanly.
    let old: DigestionEngine = serde_json::from_str("{}").expect("default");
    assert_eq!(old.boluses.len(), 0);
    assert!(!old.gut_view);
}
