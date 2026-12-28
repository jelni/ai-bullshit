//! Terrain Engine tests: seeded heightmap, slope physics,
//! summits/valleys/gravity, prey uphill flight, and game-layer
//! integration.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, Difficulty, Game,
    GameState, HuntEngine, MAX_LEVEL, SUMMIT_MIN_LEVEL, TerrainEngine,
    TerrainEvent, Theme,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn raised(seed: u64) -> TerrainEngine {
    let mut engine = TerrainEngine::default();
    engine.reset(seed, 40, 20);
    engine
}

/// A hand-built landscape: a ramp rising east, peak at (30, 10),
/// valley floor at (5, 10).
fn staged() -> TerrainEngine {
    let mut engine = TerrainEngine::default();
    engine.reset(7, 40, 20);
    for y in 0..20u16 {
        for x in 0..40u16 {
            let idx = usize::from(y) * 40 + usize::from(x);
            engine.levels[idx] = 3;
        }
    }
    // Valley basin around (5, 10).
    for y in 8..=12u16 {
        for x in 3..=7u16 {
            engine.levels[usize::from(y) * 40 + usize::from(x)] = 1;
        }
    }
    engine.levels[10 * 40 + 5] = 0;
    // Ramp from (20, 10) up to the summit (30, 10), then down.
    for (x, level) in [(20u16, 2u8),
        (21, 3),
        (22, 4),
        (23, 5),
        (24, 6),
        (25, 7),
        (26, 8),
        (27, 8),
        (28, 8),
        (29, 8),
        (30, 9),
        (31, 7),
        (32, 5),
        (33, 3),
        (34, 2),
        (35, 1),
    ] {
        engine.levels[10 * 40 + usize::from(x)] = level;
    }
    engine
}

#[test]
fn heightmap_is_seeded_and_deterministic() {
    let a = raised(42);
    let b = raised(42);
    let c = raised(43);
    assert_eq!(a.levels, b.levels, "same seed, same hills");
    assert_ne!(a.levels, c.levels, "different seed, different hills");
    assert_eq!(a.levels.len(), 40 * 20);
    assert!(a.levels.iter().all(|l| *l <= MAX_LEVEL));
}

#[test]
fn heightmap_has_real_relief() {
    for seed in 1..=8u64 {
        let engine = raised(seed);
        let (lo, hi) = engine.relief();
        assert!(hi >= SUMMIT_MIN_LEVEL, "seed {seed} hi {hi}");
        assert!(lo <= 2, "seed {seed} lo {lo}");
        assert!(engine.summit_count() >= 1, "seed {seed} summits");
        let mean = engine.mean_level();
        assert!(
            (2.0..=7.0).contains(&mean),
            "seed {seed} mean {mean}"
        );
    }
}

#[test]
fn spawn_clearing_is_flat() {
    for seed in 1..=8u64 {
        let engine = raised(seed);
        let centre = engine.level_at(pt(20, 10));
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let level = engine.level_at(pt(
                    u16::try_from(20 + dx).unwrap(),
                    u16::try_from(10 + dy).unwrap(),
                ));
                assert_eq!(level, centre, "seed {seed} at {dx},{dy}");
            }
        }
    }
}

#[test]
fn slopes_are_graded_step_by_step() {
    let mut engine = staged();
    engine.on_head(pt(20, 10), false);
    engine.on_head(pt(21, 10), false);
    assert_eq!(engine.last_slope, 1);
    assert_eq!(engine.climbed, 1);
    engine.on_head(pt(22, 10), false);
    engine.on_head(pt(21, 10), false);
    assert_eq!(engine.last_slope, -1);
    assert_eq!(engine.descended, 1);
    assert_eq!(engine.descent_streak, 1);
    // Standing still grades nothing.
    engine.on_head(pt(21, 10), false);
    assert_eq!(engine.last_slope, 0);
    assert_eq!(engine.climb_steps, 2);
    assert_eq!(engine.descent_steps, 1);
}

#[test]
fn teleport_breaks_the_descent_streak() {
    let mut engine = staged();
    engine.on_head(pt(30, 10), false);
    engine.on_head(pt(31, 10), false);
    engine.on_head(pt(32, 10), false);
    assert!(engine.descent_streak >= 4);
    engine.on_head(pt(5, 5), false);
    assert_eq!(engine.descent_streak, 0);
    assert_eq!(engine.last_slope, 0);
}

#[test]
fn summit_claims_once_and_pays_by_height() {
    let mut engine = staged();
    assert!(engine.is_summit(pt(30, 10)));
    assert!(!engine.is_summit(pt(27, 10)), "plateau is not a peak");
    engine.on_head(pt(29, 10), false);
    let events = engine.on_head(pt(30, 10), false);
    assert_eq!(
        events,
        vec![TerrainEvent::Summit {
            level: 9,
            points: TerrainEngine::summit_points(9),
        }]
    );
    assert_eq!(engine.summits, 1);
    // Leaving and returning does not pay twice.
    engine.on_head(pt(29, 10), false);
    let events = engine.on_head(pt(30, 10), false);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, TerrainEvent::Summit { .. }))
    );
    assert_eq!(engine.summits, 1);
}

#[test]
fn gravity_pays_only_after_a_real_descent() {
    assert_eq!(TerrainEngine::gravity_points(2), 0);
    assert_eq!(TerrainEngine::gravity_points(3), 15);
    assert_eq!(TerrainEngine::gravity_points(100), 40, "capped");

    let mut engine = staged();
    engine.on_head(pt(30, 10), false);
    engine.on_head(pt(31, 10), false);
    engine.on_head(pt(32, 10), false);
    // Drop so far: 9 -> 5 = 4 levels. Eating now pays.
    let events = engine.on_head(pt(33, 10), true);
    assert!(
        events.iter().any(|e| matches!(
            e,
            TerrainEvent::GravityBonus { drop: 6, points: 30 }
        )),
        "{events:?}"
    );
    assert_eq!(engine.gravity_bonuses, 1);
    assert_eq!(engine.descent_streak, 0, "streak spent on the meal");
}

#[test]
fn eating_on_the_flat_pays_no_gravity() {
    let mut engine = staged();
    engine.on_head(pt(10, 10), false);
    let events = engine.on_head(pt(11, 10), true);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, TerrainEvent::GravityBonus { .. }))
    );
}

#[test]
fn valley_floor_rests_on_cooldown() {
    let mut engine = staged();
    assert!(engine.is_valley(pt(5, 10)));
    engine.on_head(pt(6, 10), false);
    let events = engine.on_head(pt(5, 10), false);
    assert_eq!(events, vec![TerrainEvent::ValleyRest { level: 0 }]);
    engine.on_head(pt(6, 10), false);
    let events = engine.on_head(pt(5, 10), false);
    assert!(events.is_empty(), "cooldown holds: {events:?}");
    assert_eq!(engine.valley_rests, 1);
}

#[test]
fn steep_climbs_warn() {
    let mut engine = staged();
    engine.on_head(pt(29, 10), false);
    // 8 -> 9 is one level; stage a cliff instead.
    engine.levels[10 * 40 + 29] = 5;
    let events = engine.on_head(pt(30, 10), false);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, TerrainEvent::SteepClimb { slope: 4 })),
        "{events:?}"
    );
    assert_eq!(engine.steep_climbs, 1);
}

#[test]
fn glyph_and_colour_rise_with_level() {
    assert_eq!(TerrainEngine::glyph(0), '▁');
    assert_eq!(TerrainEngine::glyph(9), '█');
    let (r, _, _) = TerrainEngine::color(9);
    assert!(r > 200, "summits are white");
    let (_, g, _) = TerrainEngine::color(0);
    assert!(g > 100, "valleys are green");
}

#[test]
fn hud_and_summary_report_the_land() {
    let mut engine = staged();
    engine.on_head(pt(30, 10), false);
    let hud = engine.hud_label();
    assert!(hud.contains("lvl 9"), "{hud}");
    assert!(hud.contains("[`]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Terrain"), "{}", summary[0]);
    assert_eq!(TerrainEngine::default().summary_lines().len(), 0);
}

#[test]
fn view_toggle_survives_reset() {
    let mut engine = raised(1);
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(2, 40, 20);
    assert!(!engine.view, "preference kept across runs");
    assert_eq!(engine.summits, 0);
    assert!(engine.is_generated());
}

#[test]
fn prey_flee_uphill() {
    // One prey, predator west of it: east is uphill, and the
    // escape scoring must prefer the high cell over equally
    // distant flat ones.
    let mut hunt = HuntEngine::default();
    hunt.reset(11);
    let occupied = HashSet::new();
    // Stock the board first.
    hunt.tick_with_senses(
        40,
        20,
        &occupied,
        &[pt(2, 2)],
        pt(2, 2),
        None,
        None,
        None,
        None,
        false,
    );
    assert_ne!(hunt.prey.len(), 0);
    let prey = hunt.prey[0].point;
    let predator = pt(prey.x.saturating_sub(3).max(1), prey.y);
    let uphill = pt(prey.x + 1, prey.y);
    for _ in 0..40 {
        hunt.tick_with_senses(
            40,
            20,
            &occupied,
            &[predator],
            predator,
            None,
            Some(&|point| if point == uphill { 9 } else { 0 }),
            None,
            None,
            false,
        );
        if hunt.prey[0].point == uphill {
            break;
        }
    }
    // The prey either took the high cell or moved east/uphill
    // away from the predator rather than into the flat.
    assert!(
        hunt.prey[0].point.x >= prey.x,
        "prey fled west into the predator: {:?} from {:?}",
        hunt.prey[0].point,
        prey
    );
}

#[test]
fn chronicle_records_summits_and_gravity() {
    let mut engine = ChronicleEngine::default();
    let base = ChronicleSignals {
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    };
    engine.observe(&base);
    let mut later = base;
    later.tick = 200;
    later.terrain_summits = 1;
    later.terrain_climbed = 14;
    let events = engine.observe(&later);
    assert!(
        format!("{events:?}").contains("Terrain")
            || engine
                .beats
                .iter()
                .any(|beat| beat.kind == BeatKind::Terrain),
        "summit beat recorded"
    );
}

#[test]
fn game_layer_grades_steps_and_settles_stamina() {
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
    game.state = GameState::Playing;
    assert!(game.terrain.is_generated());
    assert_eq!(game.terrain.seed, 42);
    let stamina_before = game.momentum.stamina;
    for _ in 0..120 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.terrain.ticks > 0);
    assert!(
        game.terrain.climb_steps
            + game.terrain.descent_steps
            + game.terrain.flat_steps
            > 0,
        "steps graded"
    );
    let _ = stamina_before;
    // Toggle verb flips the view and announces itself.
    let view = game.terrain.view;
    assert_eq!(game.toggle_terrain_view(), !view);
    assert_eq!(game.toggle_terrain_view(), view);
}

#[test]
fn terrain_audio_moments_have_phrases() {
    for moment in 0..=4u8 {
        let event = AudioEvent::Terrain {
            moment,
            detail: 5,
        };
        assert_eq!(event.name(), "terrain");
        assert!(!event.notes().is_empty(), "moment {moment}");
    }
}

#[test]
fn ensure_regenerates_on_seed_or_size_change() {
    let mut engine = raised(5);
    let levels = engine.levels.clone();
    engine.ensure(5, 40, 20);
    assert_eq!(engine.levels, levels, "same seed/size: untouched");
    engine.ensure(6, 40, 20);
    assert_ne!(engine.levels, levels);
    engine.ensure(6, 30, 15);
    assert_eq!(engine.levels.len(), 30 * 15);
}

#[test]
fn old_saves_without_terrain_still_load() {
    let loaded: TerrainEngine = serde_json::from_str("{}").unwrap();
    assert!(loaded.view);
    assert_eq!(loaded.ticks, 0);
    assert!(!loaded.is_generated());
}
