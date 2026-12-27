//! Calm Engine: sensory-priority arbitration (see
//! `src/game/calm.rs`). Regression context: playtest
//! `SinglePlayer` seed 1 (679 ticks) spawned 6225 particles,
//! peaked at 10 popups, sounded 214 audio events, and narrated
//! 140 lines — every subsystem at full volume, critical signals
//! drowning in routine noise.

use snake_game::accessibility::AnnouncementKind;
use snake_game::anim::{FPos, Juice};
use snake_game::audio::AudioEvent;
use snake_game::color::Color;
use snake_game::game::{
    CalmEngine, CalmMode, CalmPriority, Difficulty, Game, GameMode, GameState, HudPriority,
    Lesson, ParticleEngine, Theme, audio_kind_key, audio_priority, narration_priority,
};
use snake_game::snake::Point;

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn critical_signals_are_classified_critical() {
    for event in [
        AudioEvent::Died,
        AudioEvent::GameOver,
        AudioEvent::Victory,
        AudioEvent::Reflex { moment: 1, detail: 2 },
        AudioEvent::Forage { stage: 2 },
        AudioEvent::DecisionDeck { tier: 2 },
        AudioEvent::Remnant { kind: 0, legacy: false },
        AudioEvent::Remnant { kind: 1, legacy: true },
    ] {
        assert_eq!(audio_priority(event), CalmPriority::Critical, "{event:?}");
    }
    assert_eq!(
        narration_priority(AnnouncementKind::Death),
        CalmPriority::Critical
    );
}

#[test]
fn core_verb_and_refusals_are_high_routine_chatter_is_low() {
    for event in [
        AudioEvent::Eat { combo: 1 },
        AudioEvent::BonusEat,
        AudioEvent::LevelUp,
        AudioEvent::Coilcraft { ability: 0, success: false },
        AudioEvent::Season { moment: 3, detail: 0 },
        AudioEvent::Calm { mode: 3 },
    ] {
        assert_eq!(audio_priority(event), CalmPriority::High, "{event:?}");
    }
    for event in [
        AudioEvent::GhostSplit { delta_ticks: 3 },
        AudioEvent::Digestion { moment: 0, detail: 0 },
        AudioEvent::UiMove,
        AudioEvent::BiomeTile { index: 0 },
        AudioEvent::Forage { stage: 0 },
    ] {
        assert_eq!(audio_priority(event), CalmPriority::Low, "{event:?}");
    }
}

#[test]
fn dial_cycles_and_budgets_tighten_monotonically() {
    assert_eq!(CalmMode::default(), CalmMode::Balanced);
    let mut mode = CalmMode::Balanced;
    let order: Vec<CalmMode> = (0..4)
        .map(|_| {
            mode = mode.next();
            mode
        })
        .collect();
    assert_eq!(
        order,
        [
            CalmMode::Calm,
            CalmMode::Minimal,
            CalmMode::Full,
            CalmMode::Balanced
        ]
    );
    let caps: Vec<usize> = CalmMode::ALL.iter().map(|m| m.popup_cap()).collect();
    assert_eq!(caps, [12, 6, 4, 3]);
    assert!(CalmMode::Balanced.particle_density() < CalmMode::Full.particle_density());
    assert!(CalmMode::Minimal.particle_density() < CalmMode::Calm.particle_density());
    assert!(
        CalmMode::Minimal.audio_coalesce_window() > CalmMode::Balanced.audio_coalesce_window()
    );
}

#[test]
fn full_mode_never_suppresses_anything() {
    let mut calm = CalmEngine::default();
    for tick in 0..50 {
        assert!(calm.admit_audio(
            AudioEvent::GhostSplit { delta_ticks: 1 },
            tick,
            CalmMode::Full
        ));
        assert!(calm.admit_narration(
            AnnouncementKind::Ghost,
            "Ghost split",
            tick,
            CalmMode::Full
        ));
    }
    assert_eq!(calm.hushed_total(), 0);
}

#[test]
fn normal_repeats_coalesce_inside_the_window_then_speak_again() {
    let mut calm = CalmEngine::default();
    let event = AudioEvent::NearMiss { streak: 2 };
    assert!(calm.admit_audio(event, 100, CalmMode::Balanced));
    assert!(!calm.admit_audio(event, 103, CalmMode::Balanced), "repeat coalesces");
    assert_eq!(calm.audio.coalesced, 1);
    assert!(
        calm.admit_audio(event, 100 + CalmMode::Balanced.audio_coalesce_window() + 1, CalmMode::Balanced),
        "after the window the signal speaks again"
    );
}

#[test]
fn same_tick_duplicates_are_one_moment_not_a_repeat() {
    let mut calm = CalmEngine::default();
    let event = AudioEvent::NearMiss { streak: 2 };
    assert!(calm.admit_audio(event, 7, CalmMode::Minimal));
    assert!(calm.admit_audio(event, 7, CalmMode::Minimal));
    assert_eq!(calm.audio.coalesced, 0);
}

#[test]
fn low_audio_drops_when_intensity_is_over_budget() {
    let mut calm = CalmEngine::default();
    // Prime the meter with core-verb events (High, always admitted).
    for _ in 0..6 {
        assert!(calm.admit_audio(AudioEvent::Eat { combo: 1 }, 10, CalmMode::Balanced));
    }
    assert!(calm.intensity > CalmMode::Balanced.audio_low_budget());
    assert!(
        !calm.admit_audio(AudioEvent::GhostSplit { delta_ticks: 1 }, 11, CalmMode::Balanced),
        "ambient chatter yields to a loud board"
    );
    assert_eq!(calm.audio.suppressed, 1);
    // Decay brings the budget back.
    for _ in 0..40 {
        calm.tick();
    }
    assert!(calm.admit_audio(AudioEvent::GhostSplit { delta_ticks: 1 }, 60, CalmMode::Balanced));
}

#[test]
fn critical_and_high_survive_a_flood_in_every_mode() {
    for mode in CalmMode::ALL {
        let mut calm = CalmEngine::default();
        for tick in 0..30 {
            calm.admit_audio(AudioEvent::GhostSplit { delta_ticks: 1 }, tick, mode);
            calm.admit_audio(AudioEvent::NearMiss { streak: 1 }, tick, mode);
        }
        for event in [
            AudioEvent::Died,
            AudioEvent::GameOver,
            AudioEvent::Victory,
            AudioEvent::Reflex { moment: 1, detail: 1 },
            AudioEvent::Eat { combo: 1 },
            AudioEvent::DecisionDeck { tier: 2 },
        ] {
            assert!(calm.admit_audio(event, 31, mode), "{event:?} in {mode:?}");
            assert!(calm.admit_audio(event, 32, mode), "{event:?} repeat in {mode:?}");
        }
        assert_eq!(calm.critical_suppressed, 0);
        assert!(calm.critical_offered > 0);
    }
}

#[test]
fn coalescing_keys_separate_moments_of_one_event() {
    assert_ne!(
        audio_kind_key(AudioEvent::Digestion { moment: 0, detail: 0 }),
        audio_kind_key(AudioEvent::Digestion { moment: 1, detail: 0 })
    );
    let mut calm = CalmEngine::default();
    assert!(calm.admit_audio(
        AudioEvent::Digestion { moment: 0, detail: 0 },
        10,
        CalmMode::Balanced
    ));
    assert!(
        calm.admit_audio(
            AudioEvent::Digestion { moment: 1, detail: 0 },
            11,
            CalmMode::Balanced
        ),
        "a digestion chime is not a gulp repeat"
    );
}

#[test]
fn narration_dedups_exact_repeats_and_hushes_low_kinds() {
    let mut calm = CalmEngine::default();
    assert!(calm.admit_narration(
        AnnouncementKind::Ghost,
        "Ghost split: 3 ticks ahead",
        10,
        CalmMode::Balanced
    ));
    assert!(!calm.admit_narration(
        AnnouncementKind::Ghost,
        "Ghost split: 3 ticks ahead",
        12,
        CalmMode::Balanced
    ));
    assert_eq!(calm.narration.coalesced, 1);
    assert!(
        !calm.admit_narration(
            AnnouncementKind::Ghost,
            "Ghost split: 5 ticks ahead",
            13,
            CalmMode::Balanced
        ),
        "same Low kind inside its window hushes even with new text"
    );
    assert!(calm.admit_narration(
        AnnouncementKind::Ghost,
        "Ghost split: 5 ticks ahead",
        30,
        CalmMode::Balanced
    ));
}

#[test]
fn narration_high_and_critical_always_land() {
    let mut calm = CalmEngine::default();
    for tick in 0..20 {
        assert!(calm.admit_narration(
            AnnouncementKind::Danger,
            "Danger rising",
            tick,
            CalmMode::Minimal
        ));
        assert!(calm.admit_narration(
            AnnouncementKind::Death,
            "You died.",
            tick,
            CalmMode::Minimal
        ));
    }
}

#[test]
fn critical_popup_evicts_noise_and_low_popup_yields() {
    let head = FPos { x: 10.0, y: 10.0 };
    let mut juice = Juice::default();
    juice.calm_cap = CalmMode::Balanced.popup_cap();
    juice.calm_merge = true;
    for _ in 0..juice.calm_cap {
        juice.on_event(AudioEvent::GhostSplit { delta_ticks: 1 }, head, 0);
    }
    assert_eq!(juice.popups.len(), juice.calm_cap);
    juice.on_event(AudioEvent::DecisionDeck { tier: 2 }, head, 0);
    assert_eq!(juice.popups.len(), juice.calm_cap, "budget holds");
    assert!(
        juice.popups.iter().any(|p| p.text == "GOLDEN CARD"),
        "critical popup survives the flood: {:?}",
        juice.popups.iter().map(|p| &p.text).collect::<Vec<_>>()
    );
    assert!(juice.calm_stats().suppressed >= 1);

    // A Low popup never evicts High residents.
    let mut juice = Juice::default();
    juice.calm_cap = CalmMode::Balanced.popup_cap();
    for _ in 0..juice.calm_cap {
        juice.on_event(AudioEvent::LevelUp, head, 0);
    }
    juice.on_event(AudioEvent::GhostSplit { delta_ticks: 1 }, head, 0);
    assert!(juice.popups.iter().all(|p| p.text == "LEVEL UP"));
    assert_eq!(juice.calm_stats().suppressed, 1);
    assert!(juice.calm_popup_peak() <= CalmMode::Balanced.popup_cap());
}

#[test]
fn score_popups_merge_into_one_summed_popup() {
    let head = FPos { x: 5.0, y: 5.0 };
    let mut juice = Juice::default();
    juice.calm_cap = CalmMode::Balanced.popup_cap();
    juice.calm_merge = true;
    juice.score_popup(12, head);
    juice.score_popup(30, head);
    juice.score_popup(8, head);
    assert_eq!(juice.popups.len(), 1);
    assert_eq!(juice.popups[0].text, "+50");
    assert_eq!(juice.calm_stats().coalesced, 2);

    // Full mode keeps the legacy stack.
    let mut juice = Juice::default();
    juice.calm_merge = false;
    juice.calm_cap = CalmMode::Full.popup_cap();
    juice.score_popup(12, head);
    juice.score_popup(30, head);
    assert_eq!(juice.popups.len(), 2);
}

#[test]
fn particle_density_scales_bursts_and_counts_the_hushed() {
    let mut balanced = ParticleEngine::default();
    balanced.calm_density = CalmMode::Balanced.particle_density();
    balanced.calm_soft_cap = CalmMode::Balanced.particle_soft_cap();
    balanced.burst_legacy(10.0, 10.0, 100, Color::Yellow, '*');
    assert!(
        (40..=70).contains(&balanced.spawned_total),
        "Balanced thins a 100-burst materially: {}",
        balanced.spawned_total
    );
    assert_eq!(balanced.calm_stats().offered, 100);
    assert_eq!(
        balanced.calm_stats().suppressed,
        100 - balanced.spawned_total
    );

    let mut full = ParticleEngine::default();
    full.calm_density = CalmMode::Full.particle_density();
    full.calm_soft_cap = CalmMode::Full.particle_soft_cap();
    full.burst_legacy(10.0, 10.0, 100, Color::Yellow, '*');
    assert_eq!(full.spawned_total, 100);
    assert_eq!(full.calm_stats().suppressed, 0);
}

#[test]
fn particle_soft_cap_drops_routine_but_death_shatter_always_spawns() {
    let mut engine = ParticleEngine::default();
    engine.calm_density = 1.0;
    engine.calm_soft_cap = 10;
    engine.burst_legacy(10.0, 10.0, 10, Color::Yellow, '*');
    assert_eq!(engine.len(), 10);
    engine.burst_legacy(10.0, 10.0, 10, Color::Yellow, '*');
    assert_eq!(engine.len(), 10, "routine spawns past the soft cap drop");
    assert!(engine.calm_stats().suppressed >= 10);

    let body: Vec<Point> = (0..12).map(|x| Point { x: x + 2, y: 5 }).collect();
    let before = engine.spawned_total;
    engine.death_shatter(&body, Color::Green);
    assert!(
        engine.spawned_total > before + 20,
        "death shatter spawns whole past the cap: {}",
        engine.spawned_total - before
    );
}

#[test]
fn low_particles_thin_by_the_dial() {
    let mut balanced = ParticleEngine::default();
    balanced.calm_density = CalmMode::Balanced.particle_density();
    balanced.calm_soft_cap = CalmMode::Balanced.particle_soft_cap();
    for _ in 0..100 {
        balanced.trail_ember(10.0, 10.0, 5);
    }
    assert!(
        balanced.spawned_total < 75,
        "trail embers thin under Balanced: {}",
        balanced.spawned_total
    );
    let mut full = ParticleEngine::default();
    full.calm_density = 1.0;
    full.calm_soft_cap = usize::MAX;
    for _ in 0..100 {
        full.trail_ember(10.0, 10.0, 5);
    }
    assert_eq!(full.spawned_total, 100);
}

#[test]
fn cycling_the_dial_announces_itself() {
    let mut game = playing_game();
    assert_eq!(game.calm.mode, CalmMode::Balanced);
    let mode = game.cycle_calm_mode();
    assert_eq!(mode, CalmMode::Calm);
    assert_eq!(game.anim.juice.calm_cap, CalmMode::Calm.popup_cap());
    let events = game.drain_audio_events();
    assert!(
        events.contains(&AudioEvent::Calm { mode: CalmMode::Calm.code() }),
        "dial change sounds: {events:?}"
    );
    assert!(
        game.anim.juice.popups.iter().any(|p| p.text == "CALM CALM"),
        "dial change pops"
    );
    assert!(
        game.announcer
            .latest()
            .is_some_and(|a| a.text.contains("Calm Engine Calm")),
        "dial change narrates"
    );
    // Even Minimal confirms the change.
    game.calm.mode = CalmMode::Calm;
    assert_eq!(game.cycle_calm_mode(), CalmMode::Minimal);
    assert!(
        game.drain_audio_events()
            .contains(&AudioEvent::Calm { mode: CalmMode::Minimal.code() })
    );
}

#[test]
fn hud_segment_always_present_and_raised_off_default() {
    let mut game = playing_game();
    let segments = game.hud_segments();
    let calm = segments
        .iter()
        .find(|s| s.key == "calm")
        .expect("calm segment discoverable from the first tick");
    assert!(calm.text.contains("calm Balanced"), "{}", calm.text);
    assert!(calm.text.contains("[I]"), "{}", calm.text);
    assert_eq!(calm.priority, HudPriority::Normal);

    game.calm.mode = CalmMode::Minimal;
    let segments = game.hud_segments();
    let calm = segments.iter().find(|s| s.key == "calm").expect("calm");
    assert_eq!(calm.priority, HudPriority::High);
}

#[test]
fn intensity_meter_decays_and_reads_in_pips() {
    let mut calm = CalmEngine::default();
    assert_eq!(calm.intensity_pips(), 0);
    for _ in 0..8 {
        calm.admit_audio(AudioEvent::Eat { combo: 1 }, 1, CalmMode::Balanced);
    }
    assert!(calm.intensity_pinned());
    assert_eq!(calm.intensity_pips(), 5);
    assert!(calm.peak_intensity >= calm.intensity);
    for _ in 0..200 {
        calm.tick();
    }
    assert_eq!(calm.intensity, 0.0);
    assert_eq!(calm.intensity_pips(), 0);
}

#[test]
fn rank_and_summary_reflect_the_ledger() {
    let mut calm = CalmEngine::default();
    assert_eq!(calm.summary_lines(), Vec::<String>::new());
    for tick in 0..40 {
        calm.admit_audio(AudioEvent::GhostSplit { delta_ticks: 1 }, tick, CalmMode::Balanced);
    }
    calm.admit_audio(AudioEvent::Died, 41, CalmMode::Balanced);
    assert!(calm.hushed_percent() > 50, "{}%", calm.hushed_percent());
    assert_eq!(calm.rank(), "Zen Master");
    let lines = calm.summary_lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("critical 1/1 kept"), "{}", lines[0]);
}

#[test]
fn calm_state_round_trips_and_old_saves_default_to_balanced() {
    let mut calm = CalmEngine::default();
    calm.mode = CalmMode::Minimal;
    calm.admit_audio(AudioEvent::GhostSplit { delta_ticks: 1 }, 1, CalmMode::Minimal);
    calm.admit_audio(AudioEvent::GhostSplit { delta_ticks: 1 }, 2, CalmMode::Minimal);
    let json = serde_json::to_string(&calm).expect("serialize");
    let back: CalmEngine = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.mode, CalmMode::Minimal);
    assert_eq!(back.audio, calm.audio);

    let old: CalmEngine = serde_json::from_str("{}").expect("old save defaults");
    assert_eq!(old.mode, CalmMode::Balanced);
    assert_eq!(old.hushed_total(), 0);
}

#[test]
fn academy_lessons_run_unarbitrated() {
    let mut game = playing_game();
    game.calm.mode = CalmMode::Minimal;
    assert_eq!(game.calm_effective_mode(), CalmMode::Minimal);
    game.start_lesson(Lesson::FirstBites);
    assert_eq!(game.calm_effective_mode(), CalmMode::Full);
}

#[test]
fn reduced_motion_stacks_on_the_budgets() {
    let mut game = playing_game();
    game.anim.reduced_motion = true;
    game.cycle_calm_mode(); // Balanced -> Calm, re-asserts budgets
    assert_eq!(
        game.anim.juice.calm_cap,
        CalmMode::Calm.popup_cap() - 1,
        "reduced motion tightens the popup cap by one"
    );
}

#[test]
fn eat_and_death_stay_audible_in_minimal() {
    let mut game = playing_game();
    game.calm.mode = CalmMode::Minimal;
    for tick in 0..20u64 {
        game.sim_tick = tick;
        game.emit_audio(AudioEvent::GhostSplit { delta_ticks: 1 });
    }
    game.sim_tick = 21;
    game.emit_audio(AudioEvent::Eat { combo: 3 });
    game.emit_audio(AudioEvent::Died);
    let events = game.drain_audio_events();
    assert!(events.contains(&AudioEvent::Eat { combo: 3 }));
    assert!(events.contains(&AudioEvent::Died));
    assert_eq!(game.calm.critical_suppressed, 0);
}

#[test]
fn arbitration_is_presentation_only_same_seed_same_run() {
    fn run(mode: CalmMode) -> (u32, u32, usize, usize, u64, u64) {
        let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
        game.mode = GameMode::SinglePlayer;
        game.set_run_seed(1);
        game.calm.mode = mode;
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.state = GameState::Playing;
        let mut audio = 0usize;
        for _ in 0..400 {
            if game.state != GameState::Playing {
                break;
            }
            game.update();
            game.anim.advance(0.15);
            audio += game.drain_audio_events().len();
        }
        (
            game.score,
            game.food_eaten_session,
            game.snake.body.len(),
            audio,
            game.particles.spawned_total,
            game.calm.hushed_total(),
        )
    }
    let full = run(CalmMode::Full);
    let balanced = run(CalmMode::Balanced);
    assert_eq!(
        (full.0, full.1, full.2),
        (balanced.0, balanced.1, balanced.2),
        "same seed, same trajectory: Full {full:?} vs Balanced {balanced:?}"
    );
    assert_eq!(full.5, 0, "Full hushes nothing");
    assert!(balanced.5 > 0, "Balanced hushes routine noise");
    assert!(
        balanced.4 < full.4,
        "Balanced spawns fewer particles: {} vs {}",
        balanced.4,
        full.4
    );
    assert!(
        balanced.3 <= full.3,
        "Balanced sounds no more audio: {} vs {}",
        balanced.3,
        full.3
    );
}
