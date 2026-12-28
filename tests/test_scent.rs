//! Scent Engine tests: diffusion, wind, walls, tongue sampling,
//! tracking, prey smell, and game-layer integration.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, Difficulty, Game, GameState,
    HuntEngine, Prey, PreyMood, PreySpecies, ScentChannel, ScentEngine,
    ScentEvent, ScentSource, Theme,
};
use snake_game::snake::{Direction, Point};

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn source(point: Point, channel: ScentChannel, amount: u8) -> ScentSource {
    ScentSource {
        point,
        channel,
        amount,
    }
}

/// Run the field with one food emitter at (30, 10), head parked
/// far away so sampling never interferes.
fn fed_engine(ticks: u32, wind: Option<(Direction, u8)>) -> ScentEngine {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [source(pt(30, 10), ScentChannel::Food, 200)];
    for _ in 0..ticks {
        engine.tick(
            40,
            20,
            &blocked,
            &sources,
            pt(2, 2),
            wind,
            990,
            false,
        );
    }
    engine
}

#[test]
fn scent_diffuses_into_a_gradient() {
    let engine = fed_engine(120, None);
    let at_source = engine.level_at(pt(30, 10), ScentChannel::Food);
    let near = engine.level_at(pt(26, 10), ScentChannel::Food);
    let far = engine.level_at(pt(18, 10), ScentChannel::Food);
    let corner = engine.level_at(pt(1, 1), ScentChannel::Food);
    assert!(at_source > near, "{at_source} > {near}");
    assert!(near > far, "{near} > {far}");
    assert!(far > corner, "{far} > {corner}");
    assert!(engine.scented_cells > 40);
    assert!(engine.coverage_percent() > 5);
}

#[test]
fn walls_block_diffusion() {
    let mut engine = ScentEngine::default();
    // A full vertical wall at x=20 with food east of it.
    let blocked: HashSet<Point> = (0..20).map(|y| pt(20, y)).collect();
    let sources = [source(pt(30, 10), ScentChannel::Food, 220)];
    for _ in 0..200 {
        engine.tick(
            40,
            20,
            &blocked,
            &sources,
            pt(2, 2),
            None,
            996,
            false,
        );
    }
    assert!(engine.level_at(pt(24, 10), ScentChannel::Food) > 5);
    assert_eq!(engine.level_at(pt(20, 10), ScentChannel::Food), 0);
    assert_eq!(engine.level_at(pt(16, 10), ScentChannel::Food), 0);
    assert_eq!(engine.level_at(pt(4, 10), ScentChannel::Food), 0);
}

#[test]
fn wind_stretches_the_plume_downwind() {
    let calm = fed_engine(160, None);
    let windy = fed_engine(160, Some((Direction::Right, 3)));
    // East (downwind) smells stronger with wind, west weaker.
    assert!(
        windy.level_at(pt(36, 10), ScentChannel::Food)
            > calm.level_at(pt(36, 10), ScentChannel::Food),
        "downwind {} vs calm {}",
        windy.level_at(pt(36, 10), ScentChannel::Food),
        calm.level_at(pt(36, 10), ScentChannel::Food)
    );
    assert!(
        windy.level_at(pt(24, 10), ScentChannel::Food)
            < calm.level_at(pt(24, 10), ScentChannel::Food),
        "upwind {} vs calm {}",
        windy.level_at(pt(24, 10), ScentChannel::Food),
        calm.level_at(pt(24, 10), ScentChannel::Food)
    );
    assert_eq!(windy.last_wind, Some(Direction::Right));
}

#[test]
fn rain_washes_scent_out_faster_than_fog() {
    let run = |decay: u16| {
        let mut engine = ScentEngine::default();
        let blocked = HashSet::new();
        let sources = [source(pt(20, 10), ScentChannel::Food, 220)];
        for _ in 0..80 {
            engine.tick(40, 20, &blocked, &sources, pt(2, 2), None, 990, false);
        }
        // Source removed: only decay and diffusion remain.
        for _ in 0..80 {
            engine.tick(40, 20, &blocked, &[], pt(2, 2), None, decay, false);
        }
        engine.level_at(pt(20, 10), ScentChannel::Food)
    };
    assert!(run(935) < run(996), "storm {} vs fog {}", run(935), run(996));
}

#[test]
fn tongue_sample_reads_channel_and_gradient() {
    let engine = fed_engine(160, None);
    let sample = engine.sample_at(pt(25, 10));
    assert_eq!(sample.channel, ScentChannel::Food);
    assert_eq!(sample.direction, Some(Direction::Right));
    assert!(sample.strength >= 20, "strength {}", sample.strength);
    assert!(sample.gradient > 0);
    assert!(sample.confidence() > 20);
}

#[test]
fn danger_outranks_dinner_at_the_tongue() {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [
        source(pt(14, 10), ScentChannel::Food, 200),
        source(pt(26, 10), ScentChannel::Danger, 200),
    ];
    for _ in 0..160 {
        engine.tick(40, 20, &blocked, &sources, pt(2, 2), None, 990, false);
    }
    // Midway between equal emitters, danger wins the sample.
    let sample = engine.sample_at(pt(20, 10));
    assert_eq!(sample.channel, ScentChannel::Danger);
}

#[test]
fn tracking_up_gradient_pays_on_arrival() {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [source(pt(30, 10), ScentChannel::Food, 220)];
    // Prime the field, then walk east up the gradient.
    for _ in 0..160 {
        engine.tick(40, 20, &blocked, &sources, pt(18, 10), None, 990, false);
    }
    for x in 19..=28 {
        engine.tick(40, 20, &blocked, &sources, pt(x, 10), None, 990, false);
    }
    assert!(
        engine.track_steps >= 5,
        "track {} followed {}",
        engine.track_steps,
        engine.followed_steps
    );
    assert_eq!(engine.track_channel, Some(ScentChannel::Food));
    let bonus = engine.note_arrival(ScentChannel::Food).expect("bonus");
    assert!(bonus.points >= 14);
    assert_eq!(engine.bonuses, 1);
    assert_eq!(engine.track_steps, 0);
    // A second arrival with no track pays nothing.
    assert!(engine.note_arrival(ScentChannel::Food).is_none());
}

#[test]
fn walking_against_the_gradient_bleeds_the_track() {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [source(pt(30, 10), ScentChannel::Food, 220)];
    for _ in 0..160 {
        engine.tick(40, 20, &blocked, &sources, pt(24, 10), None, 990, false);
    }
    for x in (18..24).rev() {
        engine.tick(40, 20, &blocked, &sources, pt(x, 10), None, 990, false);
    }
    assert!(engine.against_steps >= 3);
    assert_eq!(engine.track_steps, 0);
    assert!(engine.note_arrival(ScentChannel::Food).is_none());
}

#[test]
fn own_trail_confuses_the_sample() {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    // Food east, but the head is swimming in its own fresh trail.
    let sources = [
        source(pt(30, 10), ScentChannel::Food, 220),
        source(pt(22, 10), ScentChannel::Own, 255),
        source(pt(23, 10), ScentChannel::Own, 255),
        source(pt(24, 10), ScentChannel::Own, 255),
    ];
    for _ in 0..160 {
        engine.tick(40, 20, &blocked, &sources, pt(22, 10), None, 990, false);
    }
    engine.track_channel = Some(ScentChannel::Food);
    engine.track_steps = 6;
    engine.tick(40, 20, &blocked, &sources, pt(23, 10), None, 990, false);
    assert!(engine.confused_steps >= 1);
    assert!(engine.track_steps < 6);
}

#[test]
fn danger_scent_warns_once_per_cooldown() {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [source(pt(22, 10), ScentChannel::Danger, 240)];
    let mut warnings = 0;
    for _ in 0..60 {
        let events = engine.tick(
            40,
            20,
            &blocked,
            &sources,
            pt(20, 10),
            None,
            990,
            true,
        );
        warnings += events
            .iter()
            .filter(|event| matches!(event, ScentEvent::DangerNear { .. }))
            .count();
    }
    assert_eq!(warnings, 1);
    assert_eq!(engine.danger_warnings, 1);
}

#[test]
fn tongue_flick_sniffs_strong_scent() {
    let mut engine = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [source(pt(24, 10), ScentChannel::Prey, 220)];
    let mut sniffs = 0;
    for tick in 0..80 {
        let events = engine.tick(
            40,
            20,
            &blocked,
            &sources,
            pt(20, 10),
            None,
            990,
            tick % 12 == 0,
        );
        sniffs += events
            .iter()
            .filter(|event| matches!(event, ScentEvent::Sniffed { .. }))
            .count();
    }
    assert!(sniffs >= 1);
    assert_eq!(engine.sniffs, u32::try_from(sniffs).unwrap());
}

#[test]
fn prey_smell_the_predator_beyond_sight() {
    // A mouse 12 cells from the head is beyond sense radius and
    // grazes — until the player's scent pools on its cell.
    let mut hunt = HuntEngine::default();
    hunt.prey = vec![Prey::new(pt(22, 10), PreySpecies::Mouse)];
    hunt.seeded = true;
    let occupied = HashSet::new();
    hunt.tick_with_scent(
        40,
        20,
        &occupied,
        &[pt(10, 10)],
        pt(10, 10),
        Some(&|_| 0),
    );
    assert_eq!(hunt.prey[0].mood(), PreyMood::Grazing);

    let mut hunt = HuntEngine::default();
    hunt.prey = vec![Prey::new(pt(22, 10), PreySpecies::Mouse)];
    hunt.seeded = true;
    hunt.tick_with_scent(
        40,
        20,
        &occupied,
        &[pt(10, 10)],
        pt(10, 10),
        Some(&|_| 80),
    );
    assert_eq!(hunt.prey[0].mood(), PreyMood::Alert);

    let mut hunt = HuntEngine::default();
    hunt.prey = vec![Prey::new(pt(22, 10), PreySpecies::Mouse)];
    hunt.seeded = true;
    let events = hunt.tick_with_scent(
        40,
        20,
        &occupied,
        &[pt(10, 10)],
        pt(10, 10),
        Some(&|_| 200),
    );
    assert_eq!(hunt.prey[0].mood(), PreyMood::Fleeing);
    assert!(!events.is_empty(), "bolting prey announces itself");
}

#[test]
fn hud_label_reports_the_sample_and_toggle() {
    let mut engine = fed_engine(160, None);
    engine.sample = engine.sample_at(pt(26, 10));
    let label = engine.hud_label();
    assert!(label.contains("food"), "{label}");
    assert!(label.contains("[N]"), "{label}");
    assert!(!engine.toggle_view());
    assert!(engine.hud_label().contains("scent off"));
    assert!(engine.toggle_view());
}

#[test]
fn glyph_ladder_and_dominant_channel() {
    assert_eq!(ScentEngine::glyph(0), None);
    assert_eq!(ScentEngine::glyph(15), Some('·'));
    assert_eq!(ScentEngine::glyph(30), Some('∿'));
    assert_eq!(ScentEngine::glyph(40), Some('∿'));
    assert_eq!(ScentEngine::glyph(80), Some('≋'));
    assert_eq!(ScentEngine::glyph(150), Some('≣'));
    assert_eq!(ScentEngine::glyph(240), Some('≣'));
    let engine = fed_engine(120, None);
    let (channel, level) = engine.dominant_at(pt(29, 10));
    assert_eq!(channel, ScentChannel::Food);
    assert!(level > 80);
}

#[test]
fn reset_clears_field_but_keeps_view_preference() {
    let mut engine = fed_engine(60, None);
    engine.toggle_view();
    engine.reset();
    assert!(!engine.view);
    assert_eq!(engine.ticks, 0);
    assert_eq!(engine.level_at(pt(30, 10), ScentChannel::Food), 0);
    assert!(engine.summary_lines().is_empty());
}

#[test]
fn summary_and_rank_report_the_nose() {
    let mut engine = fed_engine(60, None);
    engine.bonus_points = 150;
    engine.bonuses = 4;
    engine.best_track = 12;
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("Scent:"), "{summary}");
    assert_eq!(engine.rank(), "Bloodhound");
}

#[test]
fn scent_audio_phrases_render() {
    for moment in 0..=5 {
        let event = AudioEvent::Scent {
            moment,
            detail: 8,
        };
        assert_eq!(event.name(), "scent");
        assert!(!event.notes().is_empty());
    }
}

#[test]
fn old_saves_without_scent_still_load() {
    let loaded: ScentEngine = serde_json::from_str("{}").unwrap();
    assert!(loaded.view);
    assert_eq!(loaded.ticks, 0);
    let engine = fed_engine(30, None);
    let json = serde_json::to_string(&engine).unwrap();
    let round_trip: ScentEngine = serde_json::from_str(&json).unwrap();
    assert_eq!(
        round_trip.level_at(pt(30, 10), ScentChannel::Food),
        engine.level_at(pt(30, 10), ScentChannel::Food)
    );
}

#[test]
fn chronicle_records_tracked_arrivals() {
    let mut engine = ChronicleEngine::default();
    let base = ChronicleSignals {
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    };
    engine.observe(&base);
    let mut later = base;
    later.tick = 200;
    later.scent_bonuses = 1;
    later.scent_best_track = 9;
    engine.observe(&later);
    assert!(
        engine
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Scent),
        "beats: {:?}",
        engine.beats.iter().map(|b| &b.headline).collect::<Vec<_>>()
    );
}

fn scented_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn game_ticks_the_field_and_samples() {
    let mut game = scented_game();
    for _ in 0..30 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.scent.ticks > 0);
    assert!(game.scent.scented_cells > 0);
    assert!(game.scent.peak_strength > 50);
    // Food smells: the food cell carries food scent.
    assert!(game.scent.level_at(game.food, ScentChannel::Food) > 40);
    // The head lays its own trail.
    assert!(
        game.scent
            .level_at(game.snake.head(), ScentChannel::Own)
            > 20
    );
    let label = game.scent.hud_label();
    assert!(label.contains("[N]"), "{label}");
    // The HUD segment exists and is budgeted like the rest.
    let segments = game.hud_segments();
    assert!(segments.iter().any(|segment| segment.key == "scent"));
}

#[test]
fn game_toggle_and_rewind_restore_the_field() {
    let mut game = scented_game();
    for _ in 0..10 {
        game.update();
    }
    let ticks_before = game.scent.ticks;
    let peak_before = game.scent.peak_strength;
    game.save_history_state();
    game.scent.ticks = 999;
    game.scent.peak_strength = 1;
    game.rewind_time();
    assert_eq!(game.scent.ticks, ticks_before);
    assert_eq!(game.scent.peak_strength, peak_before);

    assert!(game.scent.view);
    assert!(!game.toggle_scent_view());
    assert!(!game.scent.view);
    assert!(game.toggle_scent_view());
}

#[test]
fn scent_persists_in_save_file() {
    let mut game = scented_game();
    for _ in 0..12 {
        game.update();
    }
    game.scent.bonus_points = 77;
    game.scent.best_track = 11;
    let path = std::env::temp_dir().join(format!(
        "scent_save_test_{}.json",
        std::process::id()
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);
    assert!(json.contains("\"scent\""), "save must carry the field");
    assert!(json.contains("\"bonus_points\":77"));
    assert!(json.contains("\"best_track\":11"));
}
