//! Flora Engine tests: seeded niches over terrain+water,
//! living growth/wither, trampling trails, seed dispersal,
//! concealment/ambush/rustle, prey cover behaviour, forage
//! sprout bias, and game-layer integration.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    AMBUSH_BONUS_CAP, AMBUSH_MIN_STREAK, BeatKind, ChronicleEngine,
    ChronicleSignals, Difficulty, FloraEngine,
    FloraEvent, FloraKind, ForageEngine, Game, GameState,
    HuntEngine, MAX_DENSITY, TerrainEngine, Theme, WaterEngine,
    Weather,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn grown(seed: u64) -> (TerrainEngine, WaterEngine, FloraEngine) {
    let mut terrain = TerrainEngine::default();
    terrain.reset(seed, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(seed, 40, 20, &terrain.levels);
    let mut flora = FloraEngine::default();
    flora.reset(seed, 40, 20, &terrain.levels, &water.depth);
    (terrain, water, flora)
}

/// A hand-staged thicket: row 10 is density-8 brush, the
/// rest bare damp ground. Cover logic is tested against
/// this without depending on where a seed puts its meadow.
fn staged_thicket() -> FloraEngine {
    let (terrain, water, mut flora) = grown(7);
    let _ = (&terrain, &water);
    flora.density.fill(0);
    flora.flat.fill(0);
    flora.moisture.fill(6);
    flora.capacity.fill(5);
    for x in 5..25usize {
        let idx = 10 * 40 + x;
        flora.density[idx] = 8;
        flora.capacity[idx] = 9;
        flora.kind[idx] = 3; // brush
    }
    flora
}

#[test]
fn field_is_seeded_and_deterministic() {
    let (_, _, a) = grown(42);
    let (_, _, b) = grown(42);
    let (_, _, c) = grown(43);
    assert_eq!(a.density, b.density, "same seed, same meadow");
    assert_eq!(a.kind, b.kind);
    assert_eq!(a.moisture, b.moisture);
    assert_ne!(a.density, c.density, "different seed, different meadow");
    assert_eq!(a.density.len(), 40 * 20);
    assert!(a.density.iter().all(|d| *d <= MAX_DENSITY));
}

#[test]
fn every_seed_grows_a_real_meadow_with_cover() {
    for seed in 1..=8u64 {
        let (_, _, flora) = grown(seed);
        assert!(
            flora.coverage_percent() >= 20,
            "seed {seed}: only {}% vegetated",
            flora.coverage_percent()
        );
        assert!(
            flora.cover_cells() >= 20,
            "seed {seed}: only {} cover cells",
            flora.cover_cells()
        );
        assert!(flora.densest_cell().is_some());
    }
}

#[test]
fn niches_follow_water_and_height() {
    let (terrain, water, flora) = grown(42);
    let mut reeds = 0;
    let mut pine = 0;
    for y in 1..19u16 {
        for x in 1..39u16 {
            let point = pt(x, y);
            let depth = water.base_depth_at(point);
            if depth >= 3 {
                assert_eq!(
                    flora.raw_density_at(point),
                    0,
                    "deep water stays open at {point:?}"
                );
            }
            if (1..3).contains(&depth) {
                assert_eq!(
                    flora.kind_at(point),
                    FloraKind::Reeds,
                    "shallows grow reeds at {point:?}"
                );
            }
            match flora.kind_at(point) {
                FloraKind::Reeds => reeds += 1,
                FloraKind::Pine => {
                    pine += 1;
                    assert!(
                        terrain.level_at(point) >= 7,
                        "pine only up high at {point:?}"
                    );
                },
                _ => {},
            }
        }
    }
    assert!(reeds > 0, "seed 42 grows reeds somewhere");
    let _ = pine;
}

#[test]
fn spawn_clearing_is_flattened() {
    let (_, _, flora) = grown(42);
    for dy in -2..=2i32 {
        for dx in -3..=3i32 {
            #[expect(
                clippy::cast_sign_loss,
                clippy::cast_possible_truncation,
                reason = "centre offsets stay positive on 40x20"
            )]
            let point = pt((20 + dx) as u16, (10 + dy) as u16);
            assert!(
                flora.raw_density_at(point) <= 1,
                "clearing cell {point:?} too dense"
            );
        }
    }
}

#[test]
fn slow_in_cover_hides_and_eating_pays_ambush() {
    let mut flora = staged_thicket();
    let mut hidden = false;
    for x in 5..15u16 {
        let events =
            flora.on_head(pt(x, 10), false, false, Weather::Clear);
        hidden |= events
            .iter()
            .any(|event| matches!(event, FloraEvent::Hidden { .. }));
    }
    assert!(flora.concealed);
    assert!(flora.conceal_streak >= AMBUSH_MIN_STREAK);
    assert!(hidden, "ambush-ready moment announced");
    let events = flora.on_head(pt(15, 10), true, false, Weather::Clear);
    let ambush = events.iter().find_map(|event| match event {
        FloraEvent::Ambush { streak, points } => {
            Some((*streak, *points))
        },
        _ => None,
    });
    let (streak, points) = ambush.expect("ambush paid");
    assert!(streak >= AMBUSH_MIN_STREAK);
    assert!(points > 0 && points <= AMBUSH_BONUS_CAP);
    assert_eq!(flora.ambushes, 1);
    assert_eq!(flora.conceal_streak, 0, "streak spent");
}

#[test]
fn ambush_points_are_capped_and_gated() {
    assert_eq!(FloraEngine::ambush_points(0), 0);
    assert_eq!(FloraEngine::ambush_points(AMBUSH_MIN_STREAK - 1), 0);
    assert!(FloraEngine::ambush_points(AMBUSH_MIN_STREAK) > 0);
    assert_eq!(FloraEngine::ambush_points(10_000), AMBUSH_BONUS_CAP);
}

#[test]
fn sprinting_through_cover_rustles_and_breaks_hiding() {
    let mut flora = staged_thicket();
    for x in 5..12u16 {
        flora.on_head(pt(x, 10), false, false, Weather::Clear);
    }
    assert!(flora.concealed);
    let events = flora.on_head(pt(12, 10), false, true, Weather::Clear);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, FloraEvent::Rustle { .. })),
        "sprint rustled: {events:?}"
    );
    assert!(!flora.concealed);
    assert_eq!(flora.conceal_streak, 0);
    assert_eq!(flora.rustles, 1);
}

#[test]
fn leaving_cover_leaks_the_streak() {
    let mut flora = staged_thicket();
    for x in 5..12u16 {
        flora.on_head(pt(x, 10), false, false, Weather::Clear);
    }
    let streak = flora.conceal_streak;
    assert!(streak > 0);
    // Bare ground: the streak is gone, not banked forever.
    flora.on_head(pt(30, 5), false, false, Weather::Clear);
    assert_eq!(flora.conceal_streak, 0);
    assert!(!flora.concealed);
}

#[test]
fn trampling_bends_a_trail_that_springs_back() {
    let mut flora = staged_thicket();
    for x in 5..15u16 {
        flora.on_head(pt(x, 10), false, false, Weather::Clear);
    }
    assert!(flora.tramples > 0, "trail trampled behind the head");
    let trail = pt(10, 10);
    assert!(flora.is_flattened(trail));
    assert!(
        flora.density_at(trail) < flora.raw_density_at(trail),
        "flattened growth stands shorter"
    );
    // Standing still elsewhere, the trail springs back.
    for _ in 0..200 {
        flora.on_head(pt(35, 5), false, false, Weather::Clear);
    }
    assert!(!flora.is_flattened(trail), "trail regrew");
    assert_eq!(flora.density_at(trail), flora.raw_density_at(trail));
}

#[test]
fn prey_trampling_is_counted_separately() {
    let mut flora = staged_thicket();
    assert!(flora.flatten(pt(10, 10), true));
    assert_eq!(flora.prey_tramples, 1);
    assert_eq!(flora.tramples, 0);
    // Already flat: no double count.
    assert!(!flora.flatten(pt(10, 10), true));
    assert_eq!(flora.prey_tramples, 1);
    // Sparse growth does not bend into a trail.
    assert!(!flora.flatten(pt(30, 5), true));
}

#[test]
fn seeds_are_picked_up_and_planted() {
    let mut flora = staged_thicket();
    for x in 5..25u16 {
        flora.on_head(pt(x, 10), false, false, Weather::Clear);
    }
    assert!(flora.seeds_picked > 0, "mature brush loads seeds");
    flora.seeds_carried = 8;
    let before = flora.vegetated_cells();
    for x in 25..39u16 {
        flora.on_head(pt(x, 10), false, false, Weather::Rain);
    }
    assert!(flora.seeds_planted > 0, "damp bare ground took seeds");
    assert!(flora.vegetated_cells() >= before);
}

#[test]
fn rain_grows_and_heat_withers() {
    let (_, _, base) = grown(42);
    let total = |flora: &FloraEngine| -> u32 {
        flora.density.iter().map(|d| u32::from(*d)).sum()
    };
    let mut wet = base.clone();
    for tick in 0..600u16 {
        wet.on_head(
            pt(2 + tick % 35, 2),
            false,
            false,
            Weather::Rain,
        );
    }
    assert!(wet.grown + wet.spread > 0, "rain grew the field");
    assert!(total(&wet) >= total(&base), "wet board no thinner");

    let mut scorched = base.clone();
    for tick in 0..600u16 {
        scorched.on_head(
            pt(2 + tick % 35, 2),
            false,
            false,
            Weather::Inferno,
        );
    }
    assert!(scorched.withered > 0, "heat withered the field");
    assert!(total(&scorched) < total(&base), "scorched board thinner");
}

#[test]
fn snow_holds_the_field_dormant() {
    let (_, _, mut flora) = grown(42);
    for tick in 0..300u16 {
        flora.on_head(pt(2 + tick % 35, 2), false, false, Weather::Snow);
    }
    assert_eq!(flora.grown, 0, "no growth under snow");
    assert_eq!(flora.spread, 0);
}

#[test]
fn concealed_head_is_sensed_farther_and_rustle_bolts_prey() {
    // Stock prey, then check moods: a hare 5 cells from a
    // concealed head grazes/alerts instead of bolting, and a
    // rustle alert bolts prey near the noise.
    let mut hunt = HuntEngine::default();
    hunt.reset(11);
    let occupied = HashSet::new();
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
    let head = pt(prey.x.saturating_sub(4).max(1), prey.y);
    // Exposed at flee range: bolts. Concealed: sensed
    // farther, so it does not bolt from sight alone.
    let mut exposed = hunt.clone();
    for _ in 0..8 {
        exposed.tick_with_senses(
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
        );
    }
    let mut hidden = hunt.clone();
    for _ in 0..8 {
        hidden.tick_with_senses(
            40,
            20,
            &occupied,
            &[head],
            head,
            None,
            None,
            None,
            None,
            true,
        );
    }
    assert!(
        hidden.prey[0].flee_ticks <= exposed.prey[0].flee_ticks,
        "concealment did not help: hidden {} vs exposed {}",
        hidden.prey[0].flee_ticks,
        exposed.prey[0].flee_ticks
    );
    // Rustle: prey near the noise bolts even with the head far.
    let mut rustled = hunt;
    rustled.alert_near(prey, 6);
    for _ in 0..8 {
        rustled.tick_with_senses(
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
    }
    assert_eq!(rustled.rustle_alerts, 1);
    assert!(
        rustled.prey.iter().any(|prey| prey.flee_ticks > 0),
        "rustle bolted nearby prey"
    );
}

#[test]
fn prey_flee_into_cover() {
    // Predator west, cover east: escape scoring must prefer
    // the brush over equally distant bare cells.
    let mut hunt = HuntEngine::default();
    hunt.reset(11);
    let occupied = HashSet::new();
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
    let cover = pt(prey.x + 1, prey.y);
    for _ in 0..40 {
        hunt.tick_with_senses(
            40,
            20,
            &occupied,
            &[predator],
            predator,
            None,
            None,
            None,
            Some(&|point| if point == cover { 9 } else { 0 }),
            false,
        );
        if hunt.prey[0].point == cover {
            break;
        }
    }
    assert_eq!(
        hunt.prey[0].point, cover,
        "prey fled into the cover cell"
    );
}

#[test]
fn forage_sprouts_favour_flora() {
    let mut forage = ForageEngine::default();
    forage.reset(42);
    let occupied = HashSet::new();
    // Flora only in the east half: sprouts should land there.
    forage.tick_with_flora(
        40,
        20,
        &occupied,
        pt(5, 5),
        Some(&|point| if point.x >= 20 { 8 } else { 0 }),
    );
    assert_ne!(forage.patches.len(), 0);
    let in_flora = forage
        .patches
        .iter()
        .filter(|patch| patch.point.x >= 20)
        .count();
    assert!(
        in_flora * 2 >= forage.patches.len(),
        "only {in_flora}/{} sprouts in flora",
        forage.patches.len()
    );
}

#[test]
fn glyphs_and_colours_read_by_kind_and_density() {
    assert_eq!(FloraKind::Grass.glyph(0, false), ' ');
    assert_eq!(FloraKind::Brush.glyph(8, true), ',');
    assert_ne!(
        FloraKind::Brush.glyph(8, false),
        FloraKind::Pine.glyph(8, false)
    );
    assert_ne!(
        FloraKind::Grass.color(2),
        FloraKind::Grass.color(9)
    );
    assert_ne!(
        FloraKind::Reeds.color(5),
        FloraKind::Grass.color(5)
    );
}

#[test]
fn chronicle_records_ambushes() {
    let mut engine = ChronicleEngine::default();
    let base = ChronicleSignals {
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    };
    engine.observe(&base);
    let mut later = base;
    later.tick = 200;
    later.flora_ambushes = 1;
    later.flora_best_conceal = 9;
    engine.observe(&later);
    assert!(
        engine
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Flora),
        "ambush beat recorded"
    );
}

#[test]
fn game_layer_grows_flora_and_toggles() {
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
    assert!(game.flora.is_generated());
    assert_eq!(game.flora.seed, 42);
    assert!(game.flora.coverage_percent() > 0);
    for _ in 0..240 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.flora.ticks > 0, "flora ticks with the game");
    let view = game.flora.view;
    assert_eq!(game.toggle_flora_view(), !view);
    assert_eq!(game.toggle_flora_view(), view);
    assert!(game.flora.hud_label().contains("[;]"));
    assert_ne!(game.flora.summary_lines().len(), 0);
}

#[test]
fn flora_audio_moments_have_phrases() {
    for moment in 0..=5u8 {
        let event = AudioEvent::Flora {
            moment,
            detail: 5,
        };
        assert_eq!(event.name(), "flora");
        assert!(!event.notes().is_empty(), "moment {moment}");
    }
}

#[test]
fn ensure_regrows_on_seed_or_size_change() {
    let (terrain, water, mut flora) = grown(5);
    let density = flora.density.clone();
    flora.ensure(5, 40, 20, &terrain.levels, &water.depth);
    assert_eq!(flora.density, density, "same seed/size: untouched");
    let mut other_terrain = TerrainEngine::default();
    other_terrain.reset(6, 40, 20);
    let mut other_water = WaterEngine::default();
    other_water.reset(6, 40, 20, &other_terrain.levels);
    flora.ensure(
        6,
        40,
        20,
        &other_terrain.levels,
        &other_water.depth,
    );
    assert_ne!(flora.density, density);
    let mut small_terrain = TerrainEngine::default();
    small_terrain.reset(6, 30, 15);
    let mut small_water = WaterEngine::default();
    small_water.reset(6, 30, 15, &small_terrain.levels);
    flora.ensure(
        6,
        30,
        15,
        &small_terrain.levels,
        &small_water.depth,
    );
    assert_eq!(flora.density.len(), 30 * 15);
}

#[test]
fn old_saves_without_flora_still_load() {
    let loaded: FloraEngine = serde_json::from_str("{}").unwrap();
    assert!(loaded.view);
    assert_eq!(loaded.ticks, 0);
    assert!(!loaded.is_generated());
}

#[test]
fn digger_soil_greens_the_meadow_and_raises_capacity() {
    let (_, _, mut flora) = grown(11);
    // Bare, low-capacity ground everywhere except staged soil.
    flora.density.fill(0);
    flora.flat.fill(0);
    flora.capacity.fill(2);
    flora.kind.fill(0);
    let area = flora.density.len();
    let mut soil = vec![0u8; area];
    let mut pits = vec![0u8; area];
    // A bandicoot pit field (rich soil 8) and a bilby warren
    // (turned pits 6) on disjoint ground.
    soil[200..260].fill(8);
    pits[400..440].fill(6);
    // Weak soil below the threshold does nothing.
    soil[100] = 1;
    let mut sprouted = 0;
    for _ in 0..600 {
        flora.ticks += 1;
        sprouted += flora.apply_digger_soil(&soil, &pits, Weather::Clear);
    }
    assert_eq!(flora.engineered_cells, 100);
    assert!(sprouted > 50, "digger ground sprouted only {sprouted}");
    assert_eq!(flora.digger_grown, sprouted);
    // Capacity legacy: enriched cells can now carry cover,
    // untouched ground cannot.
    assert!(flora.capacity[220] >= 7, "soil capacity {}", flora.capacity[220]);
    assert!(flora.capacity[420] >= 6, "pit capacity {}", flora.capacity[420]);
    assert_eq!(flora.capacity[100], 2, "weak soil raised capacity");
    assert_eq!(flora.capacity[0], 2);
    let dug_density: u32 = (200..260).map(|i| u32::from(flora.density[i])).sum();
    assert!(dug_density > 60, "pit field stayed bare: {dug_density}");
    assert!(flora.hud_label().contains("dug soil 100"));
    assert!(flora.digger_summary().contains("100 engineered"));
}

#[test]
fn digger_soil_is_dormant_in_fire_and_never_grows_open_water() {
    let (_, _, mut flora) = grown(12);
    flora.density.fill(0);
    flora.flat.fill(0);
    flora.capacity.fill(2);
    let area = flora.density.len();
    let mut soil = vec![0u8; area];
    soil[200..260].fill(9);
    // Open water: capacity 0 stays 0 however rich the soil.
    flora.capacity[210] = 0;
    for _ in 0..300 {
        flora.ticks += 1;
        flora.apply_digger_soil(&soil, &[], Weather::Wildfire);
    }
    assert_eq!(flora.digger_grown, 0, "fire season sprouted growth");
    assert_eq!(flora.capacity[210], 0);
    assert!(flora.density.iter().all(|d| *d == 0));
    // Empty fields (diggers not yet ticked) are a no-op.
    let (_, _, mut fresh) = grown(12);
    assert_eq!(fresh.apply_digger_soil(&[], &[], Weather::Clear), 0);
    assert_eq!(fresh.engineered_cells, 0);
}
