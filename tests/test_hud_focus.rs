//! Focus HUD: the status strip shows what matters now, not
//! everything (see `src/game/hud_focus.rs`). Regression context: the
//! concatenated subsystem labels ran to several hundred columns on
//! a 40-wide board, wrapping over it and burying urgent labels.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameState, HUD_DEFAULT_BUDGET, HUD_ROTATE_TICKS, HudFocus, HudMode,
    HudPriority, HudSegment, PendingInterrupt, Theme, display_width, truncate_to_width,
};

fn segment(key: &'static str, text: &str, priority: HudPriority) -> HudSegment {
    HudSegment::new(key, text.to_string(), priority)
}

/// A realistic crowded strip, roughly what a mid-run `SinglePlayer`
/// game collects.
fn crowded() -> Vec<HudSegment> {
    vec![
        segment("danger", "▲ CRITICAL escape 12 · exits 1 · graze x2", HudPriority::Urgent),
        segment("deck", "🃏 ▶⬆✦+70 · 🛒◐ (V open · B cycle)", HudPriority::Urgent),
        segment("remnant", "† remnant×18 ♥ 666t · frag 1/2", HudPriority::Urgent),
        segment("contract", "📜 Eat 3 food 1/3 · 42t", HudPriority::High),
        segment("momentum", "⚡ ▰▰▰▰▰▰▱▱▱▱ SPRINT +1/food", HudPriority::Normal),
        segment("forage", "🌿 ripe×3 ✦×1", HudPriority::Normal),
        segment("coilcraft", "◎ [G]coil 2seg · [X]lash 1seg · [C]shed 3seg", HudPriority::Normal),
        segment("rivals", "🏁 rivals 2 · you lead by 40", HudPriority::Normal),
        segment("ghost", "👻 ghost pace +12", HudPriority::Normal),
        segment("arena", "⚔ arena phase 2 · walls 31", HudPriority::Normal),
        segment("biome", "🌋 Ember · next shift 120t", HudPriority::Low),
        segment("seed", "🌱 seed 0001", HudPriority::Low),
    ]
}

#[test]
fn focus_layout_fits_the_budget_and_pins_urgent_first() {
    let segments = crowded();
    let layout = HudFocus::layout_pure(HudMode::Focus, &segments, HUD_DEFAULT_BUDGET, 0);
    assert!(layout.raw_width > HUD_DEFAULT_BUDGET * 2, "raw={}", layout.raw_width);
    assert!(layout.fits(), "width={} text={:?}", layout.width(), layout.text);
    assert_eq!(layout.urgent_total, 3);
    assert_eq!(layout.urgent_shown, 3, "urgent must never be hidden: {:?}", layout.text);
    // Urgent labels lead the strip, in collection order.
    assert_eq!(&layout.shown[..3], &["danger", "deck", "remnant"]);
    assert!(layout.text.starts_with("▲ CRITICAL"));
    // Whatever is hidden is counted, not wrapped.
    assert_ne!(layout.hidden, Vec::<&str>::new());
    assert!(layout.text.contains(&format!("+{} more (Tab)", layout.hidden.len())));
}

#[test]
fn urgent_is_truncated_never_dropped_at_tiny_budgets() {
    let segments = crowded();
    let layout = HudFocus::layout_pure(HudMode::Focus, &segments, 24, 0);
    assert!(layout.fits(), "width={} text={:?}", layout.width(), layout.text);
    assert!(layout.urgent_shown >= 1);
    assert!(layout.text.contains('…') || layout.shown.contains(&"danger"));
}

#[test]
fn rotating_segments_all_surface_over_time() {
    let segments = crowded();
    let mut seen = std::collections::HashSet::new();
    for window in 0..12u64 {
        let layout = HudFocus::layout_pure(
            HudMode::Focus,
            &segments,
            HUD_DEFAULT_BUDGET,
            window * HUD_ROTATE_TICKS,
        );
        assert!(layout.fits());
        seen.extend(layout.shown.iter().copied());
    }
    for key in ["momentum", "forage", "coilcraft", "rivals", "ghost", "arena", "biome", "seed"] {
        assert!(seen.contains(key), "{key} never surfaced; seen={seen:?}");
    }
}

#[test]
fn full_mode_is_the_old_concatenation() {
    let segments = crowded();
    let layout = HudFocus::layout_pure(HudMode::Full, &segments, HUD_DEFAULT_BUDGET, 0);
    assert_eq!(layout.shown.len(), segments.len());
    assert_eq!(layout.hidden, Vec::<&str>::new());
    assert_eq!(layout.width(), layout.raw_width);
    assert!(!layout.text.contains("more (Tab)"));
}

#[test]
fn minimal_mode_shows_urgent_only() {
    let segments = crowded();
    let layout = HudFocus::layout_pure(HudMode::Minimal, &segments, HUD_DEFAULT_BUDGET, 0);
    assert_eq!(layout.urgent_shown, 3);
    assert!(layout.shown.iter().all(|k| ["danger", "deck", "remnant"].contains(k)));
    assert!(layout.fits());
}

#[test]
fn mode_cycles_focus_full_minimal() {
    let mut hud = HudFocus::new();
    assert_eq!(hud.mode, HudMode::Focus);
    assert_eq!(hud.cycle_mode(), HudMode::Full);
    assert_eq!(hud.cycle_mode(), HudMode::Minimal);
    assert_eq!(hud.cycle_mode(), HudMode::Focus);
    assert_eq!(hud.mode_cycles, 3);
    // Reset keeps the player's preference, clears statistics.
    hud.cycle_mode();
    hud.frames = 10;
    hud.reset();
    assert_eq!(hud.mode, HudMode::Full);
    assert_eq!(hud.frames, 0);
}

#[test]
fn display_width_counts_emoji_wide_and_marks_zero() {
    assert_eq!(display_width("abc"), 3);
    assert_eq!(display_width("🃏"), 2);
    assert_eq!(display_width("e\u{301}"), 1);
    assert_eq!(truncate_to_width("abcdefghij", 5), "abcd…");
    assert_eq!(truncate_to_width("abc", 5), "abc");
    assert!(display_width(&truncate_to_width("🃏🃏🃏🃏🃏", 5)) <= 5);
}

#[test]
fn layout_records_overflow_and_urgent_statistics() {
    let mut hud = HudFocus::new();
    let segments = crowded();
    for tick in 0..4u64 {
        let _ = hud.layout(&segments, HUD_DEFAULT_BUDGET, tick * HUD_ROTATE_TICKS);
    }
    assert_eq!(hud.frames, 4);
    assert_eq!(hud.overflow_frames, 4);
    assert_eq!(hud.urgent_frames, 4);
    assert_eq!(hud.urgent_shown_total, hud.urgent_total_total);
    assert!(hud.peak_raw_width > HUD_DEFAULT_BUDGET * 2);
    assert_ne!(hud.summary_lines(), Vec::<String>::new());
}

#[test]
fn game_collects_prioritised_segments_and_cycles_with_feedback() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    // A Golden deck card is Urgent; a fresh hand is not.
    game.queue_interrupt(PendingInterrupt::LevelUpChoice);
    let segments = game.hud_segments();
    let deck = segments.iter().find(|s| s.key == "deck").expect("deck segment");
    assert_eq!(deck.priority, HudPriority::Normal);
    for card in &mut game.pending_interrupts.hand {
        card.age_ticks = 400;
    }
    let segments = game.hud_segments();
    let deck = segments.iter().find(|s| s.key == "deck").expect("deck segment");
    assert_eq!(deck.priority, HudPriority::Urgent);
    // Ambient segments are Low, verbs Normal.
    assert!(segments.iter().any(|s| s.key == "seed" && s.priority == HudPriority::Low));
    assert!(segments.iter().any(|s| s.key == "coilcraft" && s.priority == HudPriority::Normal));

    let layout = game.hud_layout(HUD_DEFAULT_BUDGET);
    assert!(layout.fits(), "{:?}", layout.text);
    assert_eq!(game.hud_focus.frames, 1);

    assert_eq!(game.cycle_hud_mode(), HudMode::Full);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|e| matches!(e, AudioEvent::HudFocus { mode: 1 }))
    );
    assert_eq!(
        game.announcer.latest().map(|a| a.kind),
        Some(snake_game::accessibility::AnnouncementKind::HudFocus)
    );
}

#[test]
fn hud_mode_and_stats_survive_save_round_trip() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.cycle_hud_mode();
    game.cycle_hud_mode();
    let _ = game.hud_layout(HUD_DEFAULT_BUDGET);
    let dir = std::env::temp_dir().join(format!("hud-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"hud_focus\""), "hud persisted in SaveState");
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let hud: HudFocus = serde_json::from_value(value["hud_focus"].clone()).unwrap();
    assert_eq!(hud.mode, HudMode::Minimal);
    assert_eq!(hud.mode_cycles, 2);
    assert!(hud.frames >= 1);
    let _ = std::fs::remove_dir_all(&dir);
}
