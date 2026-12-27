//! Snake Academy: nine lessons teaching the systems the help
//! screen never mentioned, on the real board with real objectives.

use snake_game::game::{
    AcademyInput, AcademyProgress, Difficulty, Game, GameMode, GameState, Lesson, Theme,
};
use snake_game::snake::Direction;

fn game() -> Game {
    Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal)
}

/// Mark every lesson before `lesson` cleared so it unlocks.
fn unlock_through(game: &mut Game, lesson: Lesson) {
    for earlier in Lesson::ALL {
        if earlier.index() < lesson.index() {
            game.stats.academy.record_clear(earlier, 2, 500);
        }
    }
}

#[test]
fn lessons_are_in_teaching_order_with_unique_seeds() {
    let mut seeds = std::collections::HashSet::new();
    for (index, lesson) in Lesson::ALL.iter().enumerate() {
        assert_eq!(lesson.index(), index);
        let def = lesson.def();
        assert_eq!(def.lesson, *lesson);
        assert!(def.target > 0 && def.par_ticks > 0 && def.reward_coins > 0);
        assert!(seeds.insert(def.seed), "duplicate lesson seed");
    }
    // Rewards and pars grow as systems stack up.
    assert!(
        Lesson::Graduation.def().reward_coins > Lesson::FirstBites.def().reward_coins
    );
}

#[test]
fn lessons_unlock_in_order_and_stay_open() {
    let mut progress = AcademyProgress::default();
    assert!(progress.unlocked(Lesson::FirstBites));
    assert!(!progress.unlocked(Lesson::TurnQueue));
    assert!(!progress.unlocked(Lesson::Graduation));
    assert_eq!(progress.next_lesson(), Lesson::FirstBites);

    assert!(progress.record_clear(Lesson::FirstBites, 3, 200));
    assert!(progress.unlocked(Lesson::FirstBites), "replays stay open");
    assert!(progress.unlocked(Lesson::TurnQueue));
    assert!(!progress.unlocked(Lesson::ComboChain));
    assert_eq!(progress.next_lesson(), Lesson::TurnQueue);
    assert_eq!(progress.total_stars(), 3);

    // A worse replay keeps the best stars and ticks, pays token.
    assert!(!progress.record_clear(Lesson::FirstBites, 1, 900));
    assert_eq!(progress.stars_for(Lesson::FirstBites), 3);
    assert_eq!(progress.best_ticks_for(Lesson::FirstBites), 200);
}

#[test]
fn star_rating_uses_par_and_deaths() {
    let lesson = Lesson::FirstBites;
    let par = lesson.def().par_ticks;
    assert_eq!(AcademyProgress::stars_for_clear(lesson, par, 0), 3);
    assert_eq!(AcademyProgress::stars_for_clear(lesson, par, 1), 2);
    assert_eq!(AcademyProgress::stars_for_clear(lesson, par * 2, 1), 2);
    assert_eq!(AcademyProgress::stars_for_clear(lesson, par * 2 + 1, 0), 1);
    assert_eq!(AcademyProgress::stars_for_clear(lesson, par, 2), 1);
}

#[test]
fn locked_lesson_refuses_to_start_with_a_reason() {
    let mut game = game();
    game.open_academy();
    assert_eq!(game.state, GameState::Academy);
    game.academy.selection = Lesson::RivalRace.index();
    game.handle_academy_input(AcademyInput::Activate);
    assert_eq!(game.state, GameState::Academy);
    assert!(!game.academy.is_active());
    assert!(
        game.academy
            .last_result
            .as_deref()
            .is_some_and(|text| text.contains("locked"))
    );
}

#[test]
fn first_lesson_suppresses_untaught_systems_and_locks_seed() {
    let mut game = game();
    game.start_lesson(Lesson::FirstBites);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.mode, GameMode::SinglePlayer);
    assert!(game.seed_locked);
    assert_eq!(game.run_seed, Lesson::FirstBites.def().seed);
    assert_eq!(game.arena.next_phase_food, u32::MAX, "arena not taught yet");
    assert_eq!(game.contracts.cooldown_ticks, u32::MAX);
    assert!(game.rivals.suppressed);
    assert!(game.ghost.best.is_none(), "no stored ghost races lesson 1");
    assert_eq!(
        game.academy.hud_label().as_deref(),
        Some("Academy 1/9 First Bites 0/3")
    );
}

#[test]
fn completing_a_lesson_pays_unlocks_and_returns_to_academy() {
    let mut game = game();
    let coins_before = game.stats.coins;
    game.start_lesson(Lesson::FirstBites);
    game.food_eaten_session = 3;
    game.update_academy();
    assert_eq!(game.state, GameState::Academy);
    assert!(!game.academy.is_active());
    assert_eq!(
        game.stats.coins,
        coins_before + Lesson::FirstBites.def().reward_coins
    );
    assert!(game.stats.academy.cleared(Lesson::FirstBites));
    assert!(game.stats.academy.unlocked(Lesson::TurnQueue));
    assert_eq!(game.academy.selection, Lesson::TurnQueue.index());
    assert!(
        game.academy
            .last_result
            .as_deref()
            .is_some_and(|text| text.contains("cleared"))
    );
    // The completion fanfare is queued for the frontend.
    assert!(
        game.audio_events
            .iter()
            .any(|event| matches!(event, snake_game::audio::AudioEvent::LessonComplete { .. }))
    );
}

#[test]
fn running_out_of_lives_fails_the_lesson_not_the_run() {
    let mut game = game();
    game.start_lesson(Lesson::FirstBites);
    game.food_eaten_session = 1;
    game.state = GameState::GameOver;
    game.update_academy();
    assert_eq!(game.state, GameState::Academy);
    assert!(!game.stats.academy.cleared(Lesson::FirstBites));
    assert!(
        game.academy
            .last_result
            .as_deref()
            .is_some_and(|text| text.contains("failed"))
    );
}

#[test]
fn turn_queue_lesson_counts_buffered_double_turns() {
    let mut game = game();
    unlock_through(&mut game, Lesson::TurnQueue);
    game.start_lesson(Lesson::TurnQueue);
    // Snake starts heading Up (or the reset direction); queue a
    // turn, then a second turn inside the same tick.
    let first = if game.snake.direction == Direction::Left {
        Direction::Up
    } else {
        Direction::Left
    };
    game.handle_input(first, 1);
    assert_eq!(game.academy.buffered_turns, 0, "single turn is not buffered");
    let second = if first == Direction::Left {
        Direction::Down
    } else {
        Direction::Left
    };
    game.handle_input(second, 1);
    assert_eq!(game.academy.buffered_turns, 1);
}

#[test]
fn banked_offers_lesson_primes_an_offer_and_counts_opening_it() {
    let mut game = game();
    unlock_through(&mut game, Lesson::BankedOffers);
    game.start_lesson(Lesson::BankedOffers);
    assert_eq!(game.pending_interrupts.len(), 1, "merchant offer banked");
    assert!(game.open_next_interrupt());
    assert_eq!(game.state, GameState::MerchantShop);
    assert_eq!(game.academy.offers_opened, 1);
    // Returning to the board completes the lesson on the next tick.
    game.state = GameState::Playing;
    game.update_academy();
    assert_eq!(game.state, GameState::Academy);
    assert!(game.stats.academy.cleared(Lesson::BankedOffers));
}

#[test]
fn contract_lesson_issues_a_short_feast() {
    let mut game = game();
    unlock_through(&mut game, Lesson::RunContract);
    game.start_lesson(Lesson::RunContract);
    let contract = game.contracts.active.as_ref().expect("contract issued");
    assert_eq!(contract.target, 3);
    game.contracts.completed += 1;
    game.update_academy();
    assert!(game.stats.academy.cleared(Lesson::RunContract));
}

#[test]
fn arena_lesson_shifts_early_and_needs_food_after() {
    let mut game = game();
    unlock_through(&mut game, Lesson::LivingArena);
    game.start_lesson(Lesson::LivingArena);
    assert_eq!(game.arena.next_phase_food, 2, "shift comes almost at once");
    assert!(game.rivals.suppressed, "rivals not taught yet");
    game.arena.shifts = 1;
    game.food_eaten_session = 2;
    game.update_academy();
    assert_eq!(game.academy.progress, 1, "shift survived, food still owed");
    assert_eq!(game.state, GameState::Playing);
    game.food_eaten_session = 3;
    game.update_academy();
    assert!(game.stats.academy.cleared(Lesson::LivingArena));
}

#[test]
fn rival_lesson_fields_vex_and_knockout_also_clears() {
    let mut game = game();
    unlock_through(&mut game, Lesson::RivalRace);
    game.start_lesson(Lesson::RivalRace);
    assert!(!game.rivals.suppressed);
    assert_eq!(game.rivals.entry_food_floor, 4, "Vex primed to enter");
    game.rivals.knockouts = 1;
    game.update_academy();
    assert!(game.stats.academy.cleared(Lesson::RivalRace));
}

#[test]
fn ghost_lesson_races_a_teaching_ghost_on_splits() {
    let mut game = game();
    unlock_through(&mut game, Lesson::GhostPace);
    game.start_lesson(Lesson::GhostPace);
    let best = game.ghost.best.as_ref().expect("teaching ghost fielded");
    assert_eq!(best.splits, vec![150, 300, 450, 600]);
    // Two splits beaten completes the lesson.
    game.ghost.splits = vec![90, 180];
    game.ghost.last_split = Some(snake_game::game::GhostSplit {
        food: 2,
        delta_ticks: 120,
    });
    game.update_academy();
    assert!(game.stats.academy.cleared(Lesson::GhostPace));
}

#[test]
fn graduation_turns_everything_on_and_sets_the_flag() {
    let mut game = game();
    unlock_through(&mut game, Lesson::Graduation);
    game.start_lesson(Lesson::Graduation);
    assert!(!game.rivals.suppressed);
    assert_eq!(game.arena.next_phase_food, 6);
    assert!(game.contracts.active.is_some());
    game.food_eaten_session = 10;
    game.contracts.completed = 1;
    game.arena.shifts = 1;
    game.update_academy();
    assert!(game.stats.academy.graduated);
    assert!(
        game.academy
            .last_result
            .as_deref()
            .is_some_and(|text| text.contains("GRADUATED"))
    );
}

#[test]
fn abandoning_returns_to_academy_keeping_progress() {
    let mut game = game();
    game.start_lesson(Lesson::FirstBites);
    game.abandon_lesson();
    assert_eq!(game.state, GameState::Academy);
    assert!(!game.academy.is_active());
    assert_eq!(game.stats.academy.attempts, 1);
}

#[test]
fn academy_screen_shows_stars_locks_and_coach_card() {
    let mut game = game();
    game.stats.academy.record_clear(Lesson::FirstBites, 3, 210);
    game.open_academy();
    let lines = game.academy.screen_lines(&game.stats.academy);
    let text = lines.join("\n");
    assert!(text.contains("SNAKE ACADEMY — 1/9 lessons, 3/27 stars"));
    assert!(text.contains("First Bites"));
    assert!(text.contains("★★★"));
    assert!(text.contains("locked"), "later lessons show locked");
    assert!(text.contains("The Turn Queue"), "next lesson is the coach card");
    assert!(text.contains("Enter: start lesson"));
}

#[test]
fn progress_survives_a_serde_round_trip_and_old_stats_load() {
    let mut progress = AcademyProgress::default();
    progress.record_clear(Lesson::FirstBites, 2, 400);
    progress.attempts = 3;
    let json = serde_json::to_string(&progress).expect("serialize");
    let back: AcademyProgress = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.stars_for(Lesson::FirstBites), 2);
    assert_eq!(back.attempts, 3);

    // An old stats.json without the academy field loads with a
    // fresh progress (serde default on the Statistics field).
    let old = r#"{"games_played":7,"total_score":100,"total_food_eaten":9,"total_time_s":60}"#;
    let stats: snake_game::game::Statistics =
        serde_json::from_str(old).expect("old stats load");
    assert_eq!(stats.academy.cleared_count(), 0);
    assert!(stats.academy.unlocked(Lesson::FirstBites));
}

#[test]
fn menu_offers_the_academy() {
    let entry = snake_game::game::MENU_ITEMS
        .iter()
        .find(|item| item.label == "Snake Academy")
        .expect("academy menu entry");
    assert!(entry.keywords.contains("tutorial"));
    let mut game = game();
    game.activate_menu_action(entry.action);
    assert_eq!(game.state, GameState::Academy);
}
