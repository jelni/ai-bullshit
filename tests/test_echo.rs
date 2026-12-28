//! Echo Engine tests: emission from speed, brush, water,
//! slope, and meals; masking from fronts and wind;
//! propagation with listener muffling and wind carry; prey
//! hearing and sense bending; silent-catch bonus; and
//! game-layer integration.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, Difficulty,
    EchoEngine, EchoEvent, Front, Game, GameState, HuntEngine,
    NoiseZone, PREY_NOISE_ALERT, PREY_NOISE_BOLT, PreyMood,
    PreySpecies, QUIET_MAX, SILENT_BONUS_CAP, SILENT_MIN_STREAK,
    Theme, front_masking,
};
use snake_game::snake::Point;
use std::collections::HashSet;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Flat, empty board shaped under `front`.
fn shaped(front: Front, intensity: u8) -> EchoEngine {
    let mut echo = EchoEngine::default();
    echo.reset(7, 40, 20);
    let zeros = vec![0u8; 40 * 20];
    let calm = vec![0i8; 40 * 20];
    echo.shape(front, intensity, &zeros, &zeros, &calm, &calm);
    echo
}

fn tick(
    echo: &mut EchoEngine,
    sprinting: bool,
    moved: bool,
) -> Vec<EchoEvent> {
    echo.on_tick(
        pt(20, 10),
        sprinting,
        moved,
        0,
        0,
        false,
        0,
        8,
        false,
        0,
    )
}

#[test]
fn zones_cover_the_spectrum() {
    assert_eq!(NoiseZone::of(0), NoiseZone::Silent);
    assert_eq!(NoiseZone::of(19), NoiseZone::Silent);
    assert_eq!(NoiseZone::of(20), NoiseZone::Soft);
    assert_eq!(NoiseZone::of(40), NoiseZone::Audible);
    assert_eq!(NoiseZone::of(60), NoiseZone::Loud);
    assert_eq!(NoiseZone::of(80), NoiseZone::Deafening);
    assert_eq!(NoiseZone::of(200), NoiseZone::Deafening);
}

#[test]
fn sprinting_is_loud_cruising_is_quiet_still_is_silent() {
    let mut echo = shaped(Front::Clear, 1);
    tick(&mut echo, false, true);
    assert!(
        echo.effective <= QUIET_MAX,
        "cruise {} should be quiet",
        echo.effective
    );
    assert_eq!(echo.sense_adjustment(), (2, 0));
    tick(&mut echo, true, true);
    assert!(
        echo.effective >= 50,
        "sprint {} should be loud",
        echo.effective
    );
    assert_eq!(echo.sense_adjustment(), (0, 2));
    tick(&mut echo, false, false);
    assert_eq!(echo.zone, NoiseZone::Silent);
}

#[test]
fn brush_water_slope_and_meals_all_make_noise() {
    let base =
        EchoEngine::emission_for(false, true, 0, 0, false, 0, 8, false);
    let brush =
        EchoEngine::emission_for(false, true, 9, 0, false, 0, 8, false);
    let river =
        EchoEngine::emission_for(false, true, 0, 4, false, 0, 8, false);
    let ice =
        EchoEngine::emission_for(false, true, 0, 2, true, 0, 8, false);
    let scramble =
        EchoEngine::emission_for(false, true, 0, 0, false, 3, 8, false);
    let crunch =
        EchoEngine::emission_for(false, true, 0, 0, false, 0, 8, true);
    let long =
        EchoEngine::emission_for(false, true, 0, 0, false, 0, 200, false);
    assert!(brush > base + 20, "brush {brush} vs {base}");
    assert!(river > base + 20, "river {river} vs {base}");
    assert!(ice > base + 15, "ice {ice} vs {base}");
    assert!(scramble > base, "scramble {scramble} vs {base}");
    assert!(crunch > base + 10, "crunch {crunch} vs {base}");
    assert!(long > base, "long {long} vs {base}");
    // Stillness ignores the ground it rests on.
    let still =
        EchoEngine::emission_for(false, false, 9, 4, true, 3, 8, false);
    assert!(still < base, "still {still} vs {base}");
}

#[test]
fn storms_cover_you_frost_does_not() {
    assert!(front_masking(Front::Storm, 3) > 24);
    assert!(front_masking(Front::Rain, 1) > front_masking(Front::Clear, 1));
    assert!(front_masking(Front::Frost, 1) < front_masking(Front::Rain, 1));
    // The same sprint is far quieter under a storm.
    let mut clear = shaped(Front::Clear, 1);
    tick(&mut clear, true, true);
    let mut storm = shaped(Front::Storm, 3);
    tick(&mut storm, true, true);
    assert!(
        storm.effective + 15 <= clear.effective,
        "storm {} vs clear {}",
        storm.effective,
        clear.effective
    );
}

#[test]
fn heard_level_falls_with_distance() {
    let mut echo = shaped(Front::Clear, 1);
    tick(&mut echo, true, true);
    let near = echo.heard_at(pt(22, 10));
    let mid = echo.heard_at(pt(27, 10));
    let far = echo.heard_at(pt(35, 10));
    assert!(near >= PREY_NOISE_BOLT, "near {near}");
    assert!(mid >= PREY_NOISE_ALERT, "mid {mid}");
    assert_eq!(far, 0);
    assert!(echo.audible_radius() >= 6);
    assert_eq!(echo.glyph_at(pt(21, 10)), Some('◉'));
    assert_eq!(echo.glyph_at(pt(39, 19)), None);
}

#[test]
fn brush_and_river_muffle_the_listener() {
    let mut echo = EchoEngine::default();
    echo.reset(7, 40, 20);
    let mut density = vec![0u8; 40 * 20];
    let mut depth = vec![0u8; 40 * 20];
    density[10 * 40 + 26] = 9; // listener in thick brush
    depth[10 * 40 + 14] = 4; // listener beside deep water
    let calm = vec![0i8; 40 * 20];
    echo.shape(
        Front::Clear,
        1,
        &density,
        &depth,
        &calm,
        &calm,
    );
    tick(&mut echo, true, true);
    let open = echo.heard_at(pt(20, 4));
    let brush = echo.heard_at(pt(26, 10));
    let river = echo.heard_at(pt(14, 10));
    assert!(brush + 10 <= open, "brush {brush} vs open {open}");
    assert!(river + 10 <= open, "river {river} vs open {open}");
}

#[test]
fn wind_carries_sound_downwind() {
    let mut echo = EchoEngine::default();
    echo.reset(7, 40, 20);
    let zeros = vec![0u8; 40 * 20];
    let east = vec![6i8; 40 * 20];
    let still = vec![0i8; 40 * 20];
    echo.shape(Front::Clear, 1, &zeros, &zeros, &east, &still);
    tick(&mut echo, true, true);
    let downwind = echo.heard_at(pt(28, 10));
    let upwind = echo.heard_at(pt(12, 10));
    assert!(
        downwind > upwind + 8,
        "downwind {downwind} vs upwind {upwind}"
    );
}

#[test]
fn quiet_streak_builds_and_silent_catch_pays() {
    let mut echo = shaped(Front::Rain, 2);
    for _ in 0..130 {
        tick(&mut echo, false, true);
    }
    assert!(echo.quiet_streak >= 120);
    assert_eq!(echo.quiet_runs, 1);
    assert!(echo.best_quiet_streak >= 120);
    let (streak, points) =
        echo.note_catch().expect("silent catch pays");
    assert!(streak >= SILENT_MIN_STREAK);
    assert!(points > 0 && points <= SILENT_BONUS_CAP);
    assert_eq!(echo.silent_catches, 1);
    assert_eq!(echo.silent_points, points);
    // The meal spends half the streak.
    assert!(echo.quiet_streak < streak);
    assert_eq!(EchoEngine::silent_points(10), 0);
    assert_eq!(
        EchoEngine::silent_points(10_000),
        SILENT_BONUS_CAP
    );
}

#[test]
fn deafening_warns_once_per_cooldown() {
    let mut echo = shaped(Front::Clear, 1);
    let mut warnings = 0;
    for _ in 0..50 {
        // Sprint through brush, splashing, crunching.
        let events = echo.on_tick(
            pt(20, 10),
            true,
            true,
            9,
            3,
            false,
            3,
            60,
            true,
            0,
        );
        warnings += events
            .iter()
            .filter(|e| {
                matches!(e, EchoEvent::LoudWarning { .. })
            })
            .count();
    }
    assert_eq!(warnings, 1);
    assert_eq!(echo.zone, NoiseZone::Deafening);
    assert_eq!(echo.loud_warnings, 1);
    assert!(echo.peak_effective >= 80);
}

#[test]
fn loud_approach_bolts_prey_beyond_sight() {
    // A mouse 10 cells away: far beyond its sense radius 4.
    // Sound alone must bolt it; silence must not.
    let occupied = HashSet::new();
    let head = pt(10, 10);
    let mut loud = HuntEngine::default();
    loud.reset(42);
    // Seed the board, then place one mouse by hand.
    loud.tick(40, 20, &occupied, &[head], head);
    loud.prey.clear();
    loud.prey.push(snake_game::game::Prey::new(
        pt(20, 10),
        PreySpecies::Mouse,
    ));
    loud.tick_with_hearing(
        40,
        20,
        &occupied,
        &[head],
        head,
        None,
        None,
        None,
        None,
        false,
        Some(&|_| 40),
        (0, 2),
    );
    assert_eq!(loud.prey[0].mood(), PreyMood::Fleeing);
    assert_eq!(loud.noise_bolts, 1);

    let mut quiet = HuntEngine::default();
    quiet.reset(42);
    quiet.tick(40, 20, &occupied, &[head], head);
    quiet.prey.clear();
    quiet.prey.push(snake_game::game::Prey::new(
        pt(20, 10),
        PreySpecies::Mouse,
    ));
    quiet.tick_with_hearing(
        40,
        20,
        &occupied,
        &[head],
        head,
        None,
        None,
        None,
        None,
        false,
        Some(&|_| 0),
        (2, 0),
    );
    assert_eq!(quiet.prey[0].mood(), PreyMood::Grazing);
    assert_eq!(quiet.noise_bolts, 0);
}

#[test]
fn soft_sound_only_alerts() {
    let occupied = HashSet::new();
    let head = pt(10, 10);
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.tick(40, 20, &occupied, &[head], head);
    hunt.prey.clear();
    hunt.prey.push(snake_game::game::Prey::new(
        pt(20, 10),
        PreySpecies::Hare,
    ));
    hunt.tick_with_hearing(
        40,
        20,
        &occupied,
        &[head],
        head,
        None,
        None,
        None,
        None,
        false,
        Some(&|_| PREY_NOISE_ALERT),
        (0, 0),
    );
    assert_eq!(hunt.prey[0].mood(), PreyMood::Alert);
    assert_eq!(hunt.noise_alerts, 1);
    assert_eq!(hunt.noise_bolts, 0);
}

#[test]
fn quiet_head_is_sensed_late_loud_head_early() {
    // Mouse sense radius 4, flee radius 3. Head 5 away:
    // grazing normally, alert when loud (sensed at 3...
    // fleeing), still grazing when quiet (sensed at 7).
    let occupied = HashSet::new();
    let head = pt(15, 10);
    let stage = |adjustment: (u16, u16)| -> PreyMood {
        let mut hunt = HuntEngine::default();
        hunt.reset(42);
        hunt.tick(40, 20, &occupied, &[head], head);
        hunt.prey.clear();
        hunt.prey.push(snake_game::game::Prey::new(
            pt(20, 10),
            PreySpecies::Mouse,
        ));
        hunt.tick_with_hearing(
            40,
            20,
            &occupied,
            &[head],
            head,
            None,
            None,
            None,
            None,
            false,
            Some(&|_| 0),
            adjustment,
        );
        hunt.prey[0].mood()
    };
    assert_eq!(stage((0, 0)), PreyMood::Grazing);
    assert_eq!(stage((2, 0)), PreyMood::Grazing);
    assert_eq!(stage((0, 2)), PreyMood::Fleeing);
}

#[test]
fn chronicle_records_the_silent_catch() {
    let mut chronicle = ChronicleEngine::default();
    let mut next = ChronicleSignals::default();
    chronicle.observe(&next);
    next.echo_silent = 1;
    next.echo_best_quiet = 90;
    let events = chronicle.observe(&next);
    assert!(
        chronicle
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Echo),
        "silent catch becomes a chronicle beat: {events:?}"
    );
}

#[test]
fn audio_event_is_named_and_sings() {
    let event = AudioEvent::Echo {
        moment: 0,
        detail: 4,
    };
    assert_eq!(event.name(), "echo");
    assert!(!event.notes().is_empty());
    for moment in 0..=3 {
        assert!(
            !AudioEvent::Echo { moment, detail: 1 }
                .notes()
                .is_empty()
        );
    }
}

#[test]
fn game_ticks_the_echo_and_toggles_the_rings() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;
    for _ in 0..300 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(game.echo.ticks > 0, "echo ticked");
    assert!(game.echo.is_generated());
    assert_eq!(game.echo.summary_lines().len(), 1);
    assert!(game.echo.hud_label().contains("[\\]"));
    let before = game.echo.view;
    assert_eq!(game.toggle_echo_view(), !before);
    assert_eq!(game.toggle_echo_view(), before);
    // The HUD strip carries the echo segment.
    let segments = game.hud_segments();
    assert!(
        segments.iter().any(|seg| seg.key == "echo"),
        "echo segment in {:?}",
        segments.iter().map(|s| s.key).collect::<Vec<_>>()
    );
}
