//! Platypus Engine tests: creek habitat,
//! crepuscular activity, egg lifecycle with
//! one-or-two puggles, electroreception
//! patience (stillness pays, moving/sprinting
//! resets, anti-farm gate), splash-flee to the
//! burrow, venom spur telegraph and jab,
//! cheek-pouch diving and surface chewing,
//! escort, cold-water torpor with long
//! recovery, bank slides, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    PlatypusEngine, PlatypusEvent, PlatypusFields,
    PlatypusSpecies, PlatypusStage, SunPhase, Theme,
    platypus_activity_permille, platypus_habitat_strength,
    PLATYPUS_CREEK_MIN, PLATYPUS_SPUR_PENALTY,
    PLATYPUS_TRACK_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A creek down the middle: shallow channel,
/// moist vegetated banks beyond.
struct Fields {
    depth: Vec<u8>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    flame: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        let mut depth = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                depth[y * 40 + x] = match x {
                    9..=12 => 2,
                    8 | 13 => 1,
                    _ => 0,
                };
            }
        }
        Self {
            depth,
            density: vec![6; 40 * 20],
            moisture: vec![7; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> PlatypusFields<'_> {
        PlatypusFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> PlatypusEngine {
    let mut engine = PlatypusEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// One staged female adult in the creek.
fn lone_female() -> PlatypusEngine {
    let mut engine = bare();
    engine.add_sexed(
        pt(10, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
        false,
    );
    engine
}

fn run(
    engine: &mut PlatypusEngine,
    fields: &Fields,
    head: Point,
    sprinting: bool,
    ticks: u32,
) -> Vec<PlatypusEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_creek_and_bank_rejects_flame() {
    // Shallow creek over a moist bank is home.
    assert!(platypus_habitat_strength(2, 7, 6, 0) >= 7);
    assert!(platypus_habitat_strength(1, 7, 6, 0) >= 7);
    // Moist bank is burrow ground, weaker.
    let bank = platypus_habitat_strength(0, 7, 6, 0);
    assert!((2..=4).contains(&bank));
    // Deep water is crossed, not lived in.
    assert_eq!(platypus_habitat_strength(4, 7, 6, 0), 0);
    assert!(platypus_habitat_strength(3, 7, 6, 0) <= 2);
    // Flame is nothing to a platypus.
    assert_eq!(platypus_habitat_strength(2, 7, 6, 1), 0);
    // Dry bare ground holds no burrow.
    assert_eq!(platypus_habitat_strength(0, 0, 0, 0), 0);
}

#[test]
fn activity_is_crepuscular_and_torpor_in_frost() {
    let dusk = platypus_activity_permille(
        SunPhase::Dusk,
        Front::LeafFall,
    );
    let dawn = platypus_activity_permille(
        SunPhase::Dawn,
        Front::LeafFall,
    );
    let night = platypus_activity_permille(
        SunPhase::Night,
        Front::LeafFall,
    );
    let day = platypus_activity_permille(
        SunPhase::Day,
        Front::LeafFall,
    );
    assert!(dusk >= 850);
    assert!(dawn >= 800);
    assert!(night >= 600 && night < dusk);
    assert!(day < 150);
    assert_eq!(
        platypus_activity_permille(
            SunPhase::Dusk,
            Front::Frost
        ),
        0
    );
    // Rain raises the creek: better than clear.
    assert!(
        platypus_activity_permille(SunPhase::Dusk, Front::Rain)
            > platypus_activity_permille(
                SunPhase::Dusk,
                Front::Clear
            )
    );
}

#[test]
fn coats_are_five_with_rare_golden_worth_most() {
    assert_eq!(PlatypusSpecies::ALL.len(), 5);
    let golden = PlatypusSpecies::Golden;
    for species in PlatypusSpecies::ALL {
        assert!(
            golden.reading_points()
                >= species.reading_points()
        );
    }
    // Golden is the rarest roll.
    let golden_rolls = (0..200u64)
        .filter(|&r| {
            PlatypusSpecies::from_roll(r) == golden
        })
        .count();
    let chestnut_rolls = (0..200u64)
        .filter(|&r| {
            PlatypusSpecies::from_roll(r)
                == PlatypusSpecies::Chestnut
        })
        .count();
    assert!(golden_rolls < chestnut_rolls);
    assert_eq!(golden.name(), "golden platypus");
}

#[test]
fn founders_seed_every_stage_and_share_the_creek() {
    let fields = Fields::new();
    let mut engine = PlatypusEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, &fields, pt(39, 19), false, 900);
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.creek_calls > 0);
    assert!(engine.dives > 0);
    assert!(engine.chews > 0);
    assert!(engine.peak_foraging >= PLATYPUS_CREEK_MIN);
    assert!(engine.habitat_cells > 0);
    assert!(engine.track_cells > 0);
}

#[test]
fn eggs_hatch_one_or_two_puggles_never_quadruplets() {
    let fields = Fields::new();
    for seed in 0..12u64 {
        let mut engine = PlatypusEngine::default();
        engine.reset(seed, 40, 20);
        engine.ensure(seed, 40, 20);
        engine.add(
            pt(15, 10),
            PlatypusSpecies::Chestnut,
            PlatypusStage::Eggs,
        );
        engine.population[0].age = 599;
        run(&mut engine, &fields, pt(39, 19), false, 5);
        assert!(
            (1..=2).contains(&engine.hatched),
            "seed {seed}: hatched {}",
            engine.hatched
        );
        assert!((1..=2).contains(&engine.puggles));
    }
}

#[test]
fn lifecycle_matures_and_witness_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PlatypusSpecies::Golden,
        PlatypusStage::Juvenile,
    );
    engine.population[0].age = 899;
    let events = run(
        &mut engine,
        &fields,
        pt(13, 10),
        false,
        5,
    );
    assert_eq!(engine.matured, 1);
    assert_eq!(engine.witnessed, 1);
    assert!(events.iter().any(|e| matches!(
        e,
        PlatypusEvent::Matured {
            witnessed: true,
            points,
            ..
        } if *points > 0
    )));
}

#[test]
fn puggle_stays_by_the_nesting_burrow() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Eggs,
    );
    engine.add(
        pt(25, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Puggle,
    );
    run(&mut engine, &fields, pt(39, 19), false, 300);
    let puggle = engine
        .population
        .iter()
        .find(|o| o.stage == PlatypusStage::Puggle)
        .expect("puggle still present");
    let dist = u32::from(puggle.pos.x.abs_diff(15))
        + u32::from(puggle.pos.y.abs_diff(10));
    assert!(dist <= 4, "puggle wandered to {dist}");
}

#[test]
fn stillness_earns_an_electroreception_reading() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.population[0].diving = 300;
    let events = run(
        &mut engine,
        &fields,
        pt(13, 10),
        false,
        120,
    );
    assert_eq!(engine.readings, 1);
    assert!(engine.reading_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        PlatypusEvent::Reading { points, .. } if *points > 0
    )));
    assert_eq!(engine.rank(), "Field Reader");
}

#[test]
fn moving_resets_the_reading() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.population[0].diving = 600;
    for tick in 0..200 {
        let head = if tick % 2 == 0 {
            pt(13, 10)
        } else {
            pt(14, 10)
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.readings, 0);
}

#[test]
fn sprinting_through_pays_nothing_and_splash_flees() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.population[0].diving = 300;
    // Sprint past at two cells: splash-flee,
    // no reading however long the dive was.
    run(&mut engine, &fields, pt(12, 10), true, 1);
    assert!(engine.fleeing_count > 0);
    assert_eq!(engine.splash_flees, 1);
    run(&mut engine, &fields, pt(39, 19), false, 80);
    assert!(engine.burrowed > 0);
    assert_eq!(engine.readings, 0);
    assert_eq!(engine.reading_points, 0);
}

#[test]
fn crowding_a_female_splash_flees_without_a_spur() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(&mut engine, &fields, pt(11, 10), false, 1);
    assert!(engine.fleeing_count > 0);
    assert_eq!(engine.telegraphs, 0);
    assert_eq!(engine.jabs, 0);
}

#[test]
fn crowded_breeding_male_telegraphs_then_jabs() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
    );
    assert!(engine.breeding_season());
    let events = run(
        &mut engine,
        &fields,
        pt(11, 10),
        false,
        40,
    );
    assert_eq!(engine.telegraphs, 1);
    assert_eq!(engine.jabs, 1);
    assert!(events.iter().any(|e| matches!(
        e,
        PlatypusEvent::SpurTelegraph { .. }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        PlatypusEvent::SpurJab { penalty, .. }
            if *penalty == PLATYPUS_SPUR_PENALTY
    )));
    // After the jab he splash-flees.
    assert!(
        engine.fleeing_count > 0 || engine.burrowed > 0
    );
}

#[test]
fn backing_off_lowers_the_spur() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
    );
    run(&mut engine, &fields, pt(11, 10), false, 5);
    assert_eq!(engine.telegraphs, 1);
    run(&mut engine, &fields, pt(39, 19), false, 120);
    assert_eq!(engine.jabs, 0);
    assert_eq!(engine.telegraphing_count, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_reading() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.population[0].diving = 2_000;
    // Still for a long while: one paid reading
    // per 900 ticks, however patient.
    run(&mut engine, &fields, pt(13, 10), false, 400);
    assert_eq!(engine.readings, 1);
}

#[test]
fn dive_fills_the_pouch_and_surfaces_to_chew() {
    let fields = Fields::new();
    let mut engine = lone_female();
    engine.population[0].diving = 40;
    let mut saw_chewing = false;
    let mut max_pouch = 0u8;
    for _ in 0..200 {
        let events = engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if events.iter().any(|e| {
            matches!(e, PlatypusEvent::Chewing { .. })
        }) {
            saw_chewing = true;
        }
        if let Some(o) = engine.population.first() {
            max_pouch = max_pouch.max(o.pouch);
        }
        if engine.chews > 0 {
            break;
        }
    }
    assert!(max_pouch >= 4, "pouch only reached {max_pouch}");
    assert!(saw_chewing);
    assert!(engine.chews > 0);
    // Bank slides were laid while diving.
    assert!(engine.slide_at(pt(10, 10)) >= PLATYPUS_TRACK_MIN
        || engine.track_cells > 0);
}

#[test]
fn escort_pays_for_quiet_company() {
    let fields = Fields::new();
    let mut engine = PlatypusEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, &fields, pt(39, 19), false, 60);
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == PlatypusStage::Adult
                    && o.hidden == 0
                    && o.fleeing == 0
            })
            .map_or_else(|| pt(39, 19), |o| {
                pt(
                    if o.pos.x > 20 {
                        o.pos.x.saturating_sub(4).max(1)
                    } else {
                        o.pos.x.saturating_add(4).min(38)
                    },
                    o.pos.y,
                )
            });
        engine.on_tick(
            target,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.escorts > 0 {
            break;
        }
    }
    assert!(engine.escorts > 0);
    assert!(engine.escort_points > 0);
}

#[test]
fn sprinting_company_pays_no_escort() {
    let fields = Fields::new();
    let mut engine = lone_female();
    // Sprint in place four cells away: no
    // escort, no reading.
    run(&mut engine, &fields, pt(14, 10), true, 300);
    assert_eq!(engine.escorts, 0);
    assert_eq!(engine.readings, 0);
}

#[test]
fn midday_sleep_and_frost_torpor_with_long_recovery() {
    let fields = Fields::new();
    let mut engine = PlatypusEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..60 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        );
    }
    assert_eq!(engine.foraging, 0);
    run(&mut engine, &fields, pt(39, 19), false, 60);
    assert!(engine.foraging > 0);
    for _ in 0..30 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Dusk,
            Front::Frost,
            &fields.view(),
        );
    }
    assert_eq!(engine.activity, 0);
    assert_eq!(engine.display_state(), "cold-water torpor");
    assert!(engine.torpor_recovery > 0);
    // Recovery outlasts the frost.
    run(&mut engine, &fields, pt(39, 19), false, 120);
    assert!(engine.activity <= 100);
    assert!(engine.torpor_recovery > 0);
}

#[test]
fn hidden_platypus_resurfaces_when_bank_is_quiet() {
    let fields = Fields::new();
    let mut engine = lone_female();
    run(&mut engine, &fields, pt(12, 10), true, 1);
    assert!(engine.fleeing_count > 0);
    // Crowd the burrow mouth: stays hidden.
    run(&mut engine, &fields, pt(11, 10), false, 200);
    // Leave altogether: resurfaces.
    run(&mut engine, &fields, pt(39, 19), false, 200);
    assert!(engine.resurfacings > 0);
    assert_eq!(engine.hidden_count, 0);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let mut engine = bare();
    engine.add(
        pt(10, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
    );
    engine.add(
        pt(12, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Juvenile,
    );
    engine.add(
        pt(14, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Puggle,
    );
    engine.add(
        pt(16, 10),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Eggs,
    );
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('P'));
    assert_eq!(engine.glyph_at(pt(12, 10)), Some('p'));
    assert_eq!(engine.glyph_at(pt(14, 10)), Some('∴'));
    assert_eq!(engine.glyph_at(pt(16, 10)), Some('○'));
    assert!(engine.color_at(pt(10, 10)).is_some());
    assert!(engine.wash_at(pt(10, 10)).is_some());
    assert!(engine.strong_at(pt(10, 10)));
    assert!(!engine.strong_at(pt(14, 10)));
    // Diving, chewing, and telegraph glyphs.
    engine.population[0].diving = 10;
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('◍'));
    engine.population[0].diving = 0;
    engine.population[0].chewing = 10;
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('◎'));
    engine.population[0].chewing = 0;
    engine.population[0].spur_telegraph = 3;
    assert_eq!(engine.glyph_at(pt(10, 10)), Some('⚠'));
}

#[test]
fn hud_summary_and_rank_report_the_creek() {
    let fields = Fields::new();
    let mut engine = PlatypusEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    assert_eq!(engine.rank(), "Creek Stranger");
    run(&mut engine, &fields, pt(39, 19), false, 900);
    let hud = engine.hud_label();
    assert!(hud.starts_with("platypus "), "{hud}");
    assert!(hud.contains("[F12]"), "{hud}");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("platypus:"), "{summary}");
    assert!(summary.contains(engine.rank()), "{summary}");
}

#[test]
fn deterministic_same_creek_same_platypuses() {
    let fields = Fields::new();
    let mut a = PlatypusEngine::default();
    a.reset(42, 40, 20);
    a.ensure(42, 40, 20);
    let mut b = PlatypusEngine::default();
    b.reset(42, 40, 20);
    b.ensure(42, 40, 20);
    run(&mut a, &fields, pt(39, 19), false, 900);
    run(&mut b, &fields, pt(39, 19), false, 900);
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.dives, b.dives);
    assert_eq!(a.chews, b.chews);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.population.len(), b.population.len());
    for (x, y) in a.population.iter().zip(&b.population) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.stage, y.stage);
        assert_eq!(x.male, y.male);
    }
}

#[test]
fn save_round_trip_preserves_the_creek() {
    let fields = Fields::new();
    let mut engine = PlatypusEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, &fields, pt(39, 19), false, 300);
    let json = serde_json::to_string(&engine)
        .expect("serialize platypus engine");
    let back: PlatypusEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.dives, engine.dives);
    assert_eq!(back.population.len(), engine.population.len());
    // Old saves without the field default cleanly.
    let empty: PlatypusEngine =
        serde_json::from_str("{}").expect("default");
    assert!(empty.view);
}

#[test]
fn adult_cap_counted_within_tick() {
    let fields = Fields::new();
    let mut engine = bare();
    for i in 0..6u16 {
        engine.add(
            pt(5 + i * 3, 5),
            PlatypusSpecies::Chestnut,
            PlatypusStage::Adult,
        );
    }
    engine.add(
        pt(10, 15),
        PlatypusSpecies::Chestnut,
        PlatypusStage::Juvenile,
    );
    engine.population[6].age = 899;
    run(&mut engine, &fields, pt(39, 19), false, 5);
    assert!(engine.adults <= 6);
    assert_eq!(engine.matured, 0);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(PlatypusEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!PlatypusEngine::mode_supported(
        GameMode::Campaign
    ));
    assert!(!PlatypusEngine::mode_supported(GameMode::Maze));
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_platypus();
    }
    assert!(game.platypus.is_generated());
    let view = game.platypus.view;
    assert_eq!(game.toggle_platypus_view(), !view);
    assert_eq!(game.toggle_platypus_view(), view);
    assert!(game.platypus.hud_label().contains("[F12]"));
}
