//! Accessibility Engine tests (see `src/accessibility.rs`).
//!
//! Regression target: authored palettes are a color-vision trap —
//! Retro snake/food sit 33 RGB units apart under deuteranopia
//! simulation, Neon food and border are the identical magenta — and
//! poison shared the obstacle glyph `X`. The adapted palettes must
//! keep every critical pair far apart under simulation, for every
//! vision mode and theme.

use snake_game::accessibility::{
    AccessibilitySettings, AnnouncementKind, Announcer, AssistSpeed, MAX_ANNOUNCEMENTS,
    VisionMode, rgb_distance,
};
use snake_game::game::{Difficulty, Game, GameState, Statistics, Theme};
use snake_game::render::{Rgb, ThemePalette};

const THEMES: [Theme; 15] = [
    Theme::Classic,
    Theme::Dark,
    Theme::Retro,
    Theme::Neon,
    Theme::Ocean,
    Theme::Matrix,
    Theme::Galactic,
    Theme::Premium,
    Theme::Cyberpunk,
    Theme::Rainbow,
    Theme::Hacker,
    Theme::Blockchain,
    Theme::Esports,
    Theme::Solar,
    Theme::Metaverse,
];

#[test]
fn adapted_palettes_keep_critical_pairs_apart_for_every_theme() {
    // Standard is the authored palette untouched (identity); the
    // guarantee covers every adapted mode.
    for vision in VisionMode::ALL.into_iter().skip(1) {
        for theme in THEMES {
            let authored = ThemePalette::for_theme(theme);
            let adapted = vision.adapt_palette(authored);
            let worst = vision.critical_min_distance(&adapted);
            assert!(
                worst >= 90.0,
                "{vision:?}/{theme:?} adapted critical distance {worst:.0} < 90"
            );
        }
    }
}

#[test]
fn authored_palettes_really_are_a_trap() {
    // The evidence the engine exists for: these authored palettes
    // collapse under simulation.
    let retro = ThemePalette::for_theme(Theme::Retro);
    assert!(VisionMode::Deuteranopia.critical_min_distance(&retro) < 60.0);
    let neon = ThemePalette::for_theme(Theme::Neon);
    assert!(VisionMode::Standard.critical_min_distance(&neon) < 1.0);
    let matrix = ThemePalette::for_theme(Theme::Matrix);
    assert!(VisionMode::Deuteranopia.critical_min_distance(&matrix) < 60.0);
}

#[test]
fn standard_vision_is_identity() {
    for theme in THEMES {
        let palette = ThemePalette::for_theme(theme);
        assert_eq!(VisionMode::Standard.adapt_palette(palette), palette);
    }
    let color = Rgb::new(12, 200, 99);
    assert_eq!(VisionMode::Standard.adapt_rgb(color), color);
    assert_eq!(VisionMode::Standard.simulate(color), color);
    assert_eq!(VisionMode::Standard.hud_label(), None);
}

#[test]
fn simulation_collapses_red_green_for_deuteranopia() {
    let red = Rgb::new(255, 84, 84);
    let green = Rgb::new(140, 255, 150);
    let authored = rgb_distance(red, green);
    let simulated = rgb_distance(
        VisionMode::Deuteranopia.simulate(red),
        VisionMode::Deuteranopia.simulate(green),
    );
    assert!(
        simulated < authored * 0.75,
        "deuteranopia should pull red/green together: {authored:.0} -> {simulated:.0}"
    );
}

#[test]
fn adapt_rgb_pulls_red_and_green_apart_under_simulation() {
    for vision in [VisionMode::Deuteranopia, VisionMode::Protanopia] {
        let red = Rgb::new(255, 60, 60);
        let green = Rgb::new(60, 255, 60);
        let before = rgb_distance(vision.simulate(red), vision.simulate(green));
        let after = rgb_distance(
            vision.simulate(vision.adapt_rgb(red)),
            vision.simulate(vision.adapt_rgb(green)),
        );
        assert!(
            after > before + 15.0,
            "{vision:?} adapt_rgb should separate red/green: {before:.0} -> {after:.0}"
        );
    }
}

#[test]
fn monochrome_is_pure_luminance() {
    let adapted = VisionMode::Monochrome.adapt_palette(ThemePalette::for_theme(Theme::Neon));
    for color in [
        adapted.snake_head,
        adapted.food,
        adapted.obstacle,
        adapted.border_b,
        adapted.floor_light,
    ] {
        assert_eq!(color.r, color.g);
        assert_eq!(color.g, color.b);
    }
    let grey = VisionMode::Monochrome.adapt_rgb(Rgb::new(255, 0, 0));
    assert_eq!(grey.r, grey.g);
    assert_eq!(grey.g, grey.b);
}

#[test]
fn high_contrast_floor_is_black_and_border_is_white() {
    let adapted =
        VisionMode::HighContrast.adapt_palette(ThemePalette::for_theme(Theme::Classic));
    assert_eq!(adapted.floor_deep, Rgb::BLACK);
    assert_eq!(adapted.border_b, Rgb::WHITE);
    assert!(adapted.snake_head.luminance() > 0.8);
    assert!(adapted.food.luminance() > 0.5);
}

#[test]
fn vision_mode_cycles_and_parses() {
    let mut vision = VisionMode::Standard;
    for _ in 0..VisionMode::ALL.len() {
        vision = vision.next();
    }
    assert_eq!(vision, VisionMode::Standard);
    assert_eq!(VisionMode::Standard.prev(), VisionMode::HighContrast);
    assert_eq!(
        VisionMode::from_env_str("deuteranopia"),
        Some(VisionMode::Deuteranopia)
    );
    assert_eq!(
        VisionMode::from_env_str(" High-Contrast "),
        Some(VisionMode::HighContrast)
    );
    assert_eq!(VisionMode::from_env_str("ultraviolet"), None);
}

#[test]
fn assist_speed_factors_and_cycles() {
    assert!((AssistSpeed::Half.factor() - 0.5).abs() < f32::EPSILON);
    assert!((AssistSpeed::Full.factor() - 1.0).abs() < f32::EPSILON);
    assert_eq!(AssistSpeed::Full.next(), AssistSpeed::Turbo);
    assert_eq!(AssistSpeed::Half.prev(), AssistSpeed::Turbo);
    assert_eq!(
        AssistSpeed::from_env_str("0.75"),
        Some(AssistSpeed::ThreeQuarters)
    );
    assert_eq!(AssistSpeed::from_env_str("2"), None);
}

#[test]
fn settings_defaults_and_glyph_coding() {
    let settings = AccessibilitySettings::default();
    assert_eq!(settings.vision, VisionMode::Standard);
    assert!(settings.glyph_coding);
    assert!(!settings.narration);
    assert_eq!(settings.poison_glyph(), "☠");
    let legacy = AccessibilitySettings {
        glyph_coding: false,
        ..settings
    };
    assert_eq!(legacy.poison_glyph(), "X");
}

#[test]
fn settings_apply_env_overrides() {
    let mut settings = AccessibilitySettings::default();
    settings.apply_env(|key| match key {
        "SNAKE_VISION" => Some("protanopia".to_string()),
        "SNAKE_NARRATION" => Some("1".to_string()),
        "SNAKE_ASSIST_SPEED" => Some("0.5".to_string()),
        "SNAKE_REDUCED_MOTION" => Some("1".to_string()),
        _ => None,
    });
    assert_eq!(settings.vision, VisionMode::Protanopia);
    assert!(settings.narration);
    assert_eq!(settings.assist_speed, AssistSpeed::Half);
    assert!(settings.reduced_motion);

    // A typo'd vision value never silently changes the board.
    settings.apply_env(|key| (key == "SNAKE_VISION").then(|| "bogus".to_string()));
    assert_eq!(settings.vision, VisionMode::Protanopia);
}

#[test]
fn old_stats_json_without_accessibility_still_loads() {
    let json = r#"{"games_played":3,"total_score":100,"total_food_eaten":9,"total_time_s":60}"#;
    let stats: Statistics = serde_json::from_str(json).expect("old stats load");
    assert_eq!(stats.accessibility, AccessibilitySettings::default());
}

#[test]
fn accessibility_settings_round_trip_through_stats_json() {
    let mut stats = Statistics::default();
    stats.accessibility.vision = VisionMode::Tritanopia;
    stats.accessibility.narration = true;
    stats.accessibility.assist_speed = AssistSpeed::ThreeQuarters;
    let json = serde_json::to_string(&stats).expect("serialize stats");
    let loaded: Statistics = serde_json::from_str(&json).expect("deserialize stats");
    assert_eq!(loaded.accessibility, stats.accessibility);
}

#[test]
fn announcer_caps_dedupes_and_summarizes() {
    let mut announcer = Announcer::default();
    assert!(announcer.is_empty());
    assert_eq!(announcer.hud_label(), None);
    announcer.push(10, AnnouncementKind::Contract, "New contract: Feast 5".into());
    // Same text next tick is a duplicate trigger, not a new event.
    announcer.push(11, AnnouncementKind::Contract, "New contract: Feast 5".into());
    assert_eq!(announcer.total, 1);
    for tick in 0..(MAX_ANNOUNCEMENTS + 10) {
        announcer.push(
            u32::try_from(tick).unwrap_or(0) + 100,
            AnnouncementKind::Food,
            format!("event {tick}"),
        );
    }
    assert_eq!(announcer.len(), MAX_ANNOUNCEMENTS);
    assert_eq!(announcer.total, (MAX_ANNOUNCEMENTS + 11) as u64);
    assert!(announcer.hud_label().is_some_and(|l| l.starts_with('»')));
    let summary = announcer.summary_lines();
    assert!(summary[0].contains("events"));
    announcer.reset();
    assert!(announcer.is_empty());
    assert_eq!(announcer.total, 0);
}

#[test]
fn scene_uses_adapted_palette() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Retro, Difficulty::Normal);
    let authored = snake_game::render::Scene::from_game(&game);
    assert_eq!(
        authored.palette.food,
        ThemePalette::for_theme(Theme::Retro).food
    );
    game.stats.accessibility.vision = VisionMode::Deuteranopia;
    let adapted = snake_game::render::Scene::from_game(&game);
    assert_eq!(adapted.vision, VisionMode::Deuteranopia);
    assert_eq!(adapted.palette.food, Rgb::new(255, 140, 0));
    assert_eq!(adapted.palette.snake_head, Rgb::new(60, 160, 255));
}

#[test]
fn narration_records_run_events_during_play() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;
    for _ in 0..600 {
        match game.state {
            GameState::Playing => game.update(),
            GameState::LevelUp => game.state = GameState::Playing,
            _ => break,
        }
    }
    assert!(
        game.announcer.total > 0,
        "a real run should narrate at least the first contract"
    );
    assert!(
        game.announcer
            .latest()
            .is_some_and(|a| !a.text.is_empty())
    );
}
