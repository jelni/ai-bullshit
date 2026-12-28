//! Chronicle Engine tests: beats, merging/pruning, arc, headline,
//! next-run objective carry-over, and bounded debrief pages.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleEvent, ChronicleObjective,
    ChronicleObjectiveKind, ChronicleSignals, Difficulty, Game, GameState,
    PAGE_WIDTH, Theme, display_width,
};

fn signals(tick: u64) -> ChronicleSignals {
    ChronicleSignals {
        tick,
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    }
}

fn played_engine() -> ChronicleEngine {
    let mut engine = ChronicleEngine::default();
    engine.observe(&signals(0));
    let mut s = signals(40);
    s.food = 1;
    s.score = 120;
    engine.observe(&s);
    s.tick = 120;
    s.food = 6;
    s.best_chain = 9;
    s.score = 640;
    s.danger_severity = 3;
    engine.observe(&s);
    s.tick = 180;
    s.deaths = 1;
    s.lives = 2;
    s.danger_severity = 0;
    engine.observe(&s);
    s.tick = 220;
    s.food = 7;
    s.score = 900;
    engine.observe(&s);
    engine
}

#[test]
fn opening_and_first_meal_are_recorded() {
    let engine = played_engine();
    assert_eq!(engine.beats[0].kind, BeatKind::Opening);
    assert!(
        engine
            .beats
            .iter()
            .any(|beat| beat.headline == "First meal")
    );
}

#[test]
fn milestones_chain_and_danger_become_beats() {
    let engine = played_engine();
    let headlines: Vec<&str> = engine
        .beats
        .iter()
        .map(|beat| beat.headline.as_str())
        .collect();
    assert!(headlines.contains(&"500 points"));
    assert!(headlines.contains(&"Chain of 8"));
    assert!(headlines.contains(&"The trap closes"));
}

#[test]
fn death_then_food_is_a_comeback() {
    let engine = played_engine();
    let kinds: Vec<BeatKind> = engine.beats.iter().map(|beat| beat.kind).collect();
    let death = kinds.iter().position(|kind| *kind == BeatKind::Death);
    let comeback = kinds.iter().position(|kind| *kind == BeatKind::Comeback);
    assert!(death.is_some() && comeback.is_some());
    assert!(death < comeback);
}

#[test]
fn routine_beats_merge_inside_the_window() {
    let mut engine = ChronicleEngine::default();
    engine.observe(&signals(0));
    for tick in [10, 20, 30] {
        let mut s = signals(tick);
        s.golden = u32::try_from(tick / 10).unwrap();
        engine.observe(&s);
    }
    let golden: Vec<_> = engine
        .beats
        .iter()
        .filter(|beat| beat.kind == BeatKind::Golden)
        .collect();
    assert_eq!(golden.len(), 1);
    assert_eq!(golden[0].merged, 3);
    assert_eq!(engine.beats_merged, 2);
}

#[test]
fn archive_prunes_weakest_and_protects_the_spine() {
    let mut engine = ChronicleEngine::default();
    engine.observe(&signals(0));
    for i in 1..=400u64 {
        let mut s = signals(i * 100);
        s.golden = u32::try_from(i).unwrap();
        s.deaths = u32::try_from(i / 100).unwrap();
        engine.observe(&s);
    }
    assert!(engine.beats.len() <= snake_game::game::MAX_BEATS);
    assert!(engine.beats_pruned > 0);
    assert_eq!(engine.beats[0].kind, BeatKind::Opening);
    assert!(
        engine
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Death)
    );
}

#[test]
fn samples_downsample_without_losing_the_arc() {
    let mut engine = ChronicleEngine::default();
    for tick in 0..20_000u64 {
        let mut s = signals(tick);
        s.score = u32::try_from(tick).unwrap();
        engine.observe(&s);
    }
    assert!(engine.samples.len() <= snake_game::game::MAX_SAMPLES + 1);
    assert_eq!(engine.samples.first().unwrap().tick, 0);
    assert_eq!(engine.samples.last().unwrap().score, 19_999);
    assert_eq!(engine.arc_line(28).chars().count(), 28);
}

#[test]
fn arc_marks_danger_and_death() {
    let mut engine = played_engine();
    let mut s = signals(679);
    s.score = 1_720;
    s.food = 12;
    s.deaths = 3;
    s.lives = 0;
    engine.finalize(&s, "You Died!", 'D');
    let arc = engine.arc_line(34);
    assert!(arc.contains('†'));
}

#[test]
fn finalize_is_idempotent_and_sets_headline_and_objective() {
    let mut engine = played_engine();
    let mut s = signals(679);
    s.score = 1_720;
    s.food = 12;
    s.deaths = 3;
    s.lives = 0;
    s.longest_gap = 230;
    let events = engine.finalize(&s, "You Died!", 'D');
    assert!(events.iter().any(|e| matches!(e, ChronicleEvent::Finale)));
    assert_ne!(engine.headline, "");
    assert!(engine.verdict.contains("230 ticks without food"));
    let objective = engine.next_objective.clone().unwrap();
    assert_eq!(objective.kind, ChronicleObjectiveKind::EatFood);
    assert_eq!(objective.target, 17);
    let again = engine.finalize(&s, "You Died!", 'D');
    assert_eq!(again.len(), 0);
    assert_eq!(engine.chronicles_finished, 1);
}

#[test]
fn objective_choice_reads_the_weakness() {
    let mut fast_death = signals(103);
    fast_death.deaths = 3;
    let objective = ChronicleEngine::choose_objective(&fast_death);
    assert_eq!(objective.kind, ChronicleObjectiveKind::SurviveTicks);
    assert_eq!(objective.target, 253);

    let mut missed = signals(500);
    missed.reflex_missed = 2;
    let objective = ChronicleEngine::choose_objective(&missed);
    assert_eq!(objective.kind, ChronicleObjectiveKind::ReflexDodges);
    assert_eq!(objective.target, 2);
}

#[test]
fn objective_carries_into_the_next_run_and_completes_live() {
    let mut engine = played_engine();
    let mut s = signals(679);
    s.score = 1_720;
    s.food = 12;
    s.deaths = 3;
    s.longest_gap = 230;
    engine.finalize(&s, "You Died!", 'D');
    engine.reset_for_run();
    assert_eq!(engine.beats.len(), 0);
    assert_eq!(engine.chronicles_finished, 1);
    let active = engine.active_objective.clone().unwrap();
    assert_eq!(active.label(), "Eat 17 food");

    let events = engine.observe(&signals(0));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ChronicleEvent::ObjectiveStarted(_)))
    );
    let mut fed = signals(300);
    fed.food = 17;
    let events = engine.observe(&fed);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ChronicleEvent::ObjectiveCompleted(_)))
    );
    assert!(engine.objective_completed);
    assert_eq!(engine.objectives_completed, 1);
}

#[test]
fn unfinished_objective_survives_a_manual_reset() {
    let mut engine = ChronicleEngine::default();
    engine.active_objective = Some(ChronicleObjective {
        kind: ChronicleObjectiveKind::CatchPrey,
        target: 2,
        rationale: "the prey all escaped".to_string(),
    });
    engine.observe(&signals(0));
    engine.reset_for_run();
    assert_eq!(
        engine.active_objective.as_ref().unwrap().kind,
        ChronicleObjectiveKind::CatchPrey
    );
}

#[test]
fn front_page_fits_the_board() {
    let mut engine = played_engine();
    let mut s = signals(679);
    s.score = 1_720;
    s.food = 12;
    s.deaths = 3;
    s.longest_gap = 230;
    engine.finalize(&s, "You Died!", 'D');
    let details = vec!["x".repeat(200); 30];
    for page in 0..engine.page_count(&details, PAGE_WIDTH) {
        engine.page = page;
        let lines = engine.page_lines(&details, PAGE_WIDTH);
        assert!(lines.len() <= 12, "page {page} has {} lines", lines.len());
        for line in &lines {
            assert!(
                display_width(line) <= PAGE_WIDTH,
                "page {page} line too wide: {line:?}"
            );
        }
    }
    engine.page = 0;
    let front = engine.page_lines(&details, PAGE_WIDTH).join("\n");
    assert!(front.contains("THE DAILY COIL"));
    assert!(front.contains("next 🎯 Eat 17 food"));
}

#[test]
fn ledger_pages_wrap_and_cover_every_line() {
    let engine = played_engine();
    let details = vec![
        "Momentum: sprinted 247 ticks, peak SURGE, best straight 8, and a great deal more text besides".to_string(),
        "Calm Engine: Balanced mode, 2603 of 6855 signals hushed".to_string(),
    ];
    let count = engine.page_count(&details, PAGE_WIDTH);
    assert!(count > 3);
    let mut seen = String::new();
    for page in 3..count {
        let mut engine = engine.clone();
        engine.page = page;
        seen.push_str(&engine.page_lines(&details, PAGE_WIDTH).join(" "));
    }
    assert!(seen.contains("Momentum:"));
    assert!(seen.contains("Calm Engine:"));
}

#[test]
fn cycle_page_wraps() {
    let mut engine = played_engine();
    let details = vec!["detail".to_string()];
    let count = engine.page_count(&details, PAGE_WIDTH);
    for _ in 0..count {
        engine.cycle_page(&details, PAGE_WIDTH);
    }
    assert_eq!(engine.page, 0);
    assert_eq!(engine.pages_turned, u32::try_from(count).unwrap());
}

#[test]
fn turning_point_is_the_heaviest_beat() {
    let engine = played_engine();
    let turning = engine.turning_point().unwrap();
    assert_eq!(turning.kind, BeatKind::Death);
}

#[test]
fn summary_and_rank_report_the_story() {
    let mut engine = played_engine();
    let mut s = signals(679);
    s.score = 1_720;
    s.food = 12;
    s.deaths = 3;
    s.longest_gap = 230;
    engine.finalize(&s, "You Died!", 'D');
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("Chronicle:"));
    assert!(summary.contains("Eat 17 food"));
    assert_eq!(engine.rank(), "First Edition");
}

#[test]
fn chronicle_audio_phrases_render() {
    for moment in 0..=4 {
        let event = AudioEvent::Chronicle { moment, detail: 80 };
        assert_eq!(event.name(), "chronicle");
        assert!(!event.notes().is_empty());
    }
}

#[test]
fn game_finalizes_chronicle_on_game_over_and_pages() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.score = 1_720;
    game.food_eaten_session = 12;
    game.director.deaths = 3;
    game.director.longest_food_gap = 230;
    game.sim_tick = 679;
    game.death_message = "You Died!".to_string();
    game.state = GameState::GameOver;
    game.update_chronicle();
    assert!(game.chronicle.finalized);
    assert_ne!(game.chronicle.headline, "");
    let lines = game.chronicle_page_lines();
    assert!(lines.len() <= 12);
    assert!(lines.iter().all(|line| display_width(line) <= PAGE_WIDTH));
    let page = game.cycle_chronicle_page();
    assert_eq!(page, 1);
    // The objective survives into the next run.
    game.reset();
    assert_eq!(
        game.chronicle.active_objective.as_ref().unwrap().label(),
        "Eat 17 food"
    );
}

#[test]
fn old_saves_without_chronicle_still_load() {
    let json = serde_json::to_string(&ChronicleEngine::default()).unwrap();
    let loaded: ChronicleEngine = serde_json::from_str("{}").unwrap();
    assert_eq!(loaded.beats.len(), 0);
    let round_trip: ChronicleEngine = serde_json::from_str(&json).unwrap();
    assert_eq!(round_trip.page, 0);
}

#[test]
fn headline_does_not_claim_a_high_score_that_was_not_beaten() {
    let mut engine = ChronicleEngine::default();
    let mut start = signals(0);
    start.high_score = 5_000;
    engine.observe(&start);
    let mut end = signals(679);
    end.score = 1_720;
    end.high_score = 5_000;
    end.food = 12;
    end.deaths = 3;
    end.territory_peak_permille = 740;
    engine.finalize(&end, "You Died!", 'D');
    assert_eq!(engine.headline, "The whole map wore its colours");
    // The final death is the finale, not the turning point.
    assert_ne!(
        engine.turning_point().map(|beat| beat.kind),
        Some(BeatKind::Death)
    );
}

#[test]
fn objective_targets_stay_reachable_after_huge_runs() {
    let mut huge = signals(20_000);
    huge.food = 272;
    huge.longest_gap = 200;
    assert_eq!(ChronicleEngine::choose_objective(&huge).target, 30);
    let mut missed = signals(20_000);
    missed.reflex_dodges = 61;
    missed.reflex_missed = 70;
    assert_eq!(ChronicleEngine::choose_objective(&missed).target, 10);
}

#[test]
fn unfinalized_front_page_has_no_control_characters() {
    // A GameOver state reached without a finalized chronicle (the
    // framebuffer tests stage exactly that) must still render a
    // parseable page: no NUL grade, no empty headline.
    let engine = ChronicleEngine::default();
    let lines = engine.page_lines(&[], PAGE_WIDTH);
    assert!(lines.iter().all(|line| !line.contains('\0')));
    assert!(lines.join("\n").contains("Grade -"));
}
