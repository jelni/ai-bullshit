//! Bandicoot Engine tests: broken-cover
//! habitat, nocturnal activity, grub and fungi
//! calls net of predator pressure, dig chance
//! and the boldness rule, litter-carrying
//! between nests, conical pit digging and
//! bloom fading (faster under predator scent),
//! pit maturation enriching soil and seeding
//! neighbouring pits, rich soil regrowing
//! grubs and fungi, snuffling and digging,
//! fungi feeding with one feeder and waiters
//! at spacing, yielding to predator pressure,
//! day nest-hidden (vanished), heatwave nest
//! shade, frost huddle, the alarm flight
//! (crowding pays nothing, re-emerge resumes),
//! witness-the-dig (pays, anti-farm gate),
//! explosive breeding in litters of three,
//! pouch young inheriting bars, determinism,
//! and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    BANDICOOT_JOEY_TICKS, BANDICOOT_JUVENILE_TICKS, BandicootBehavior,
    BandicootCoat, BandicootEngine, BandicootFields, BandicootStage, SunPhase,
    Theme, bandicoot_activity_permille, bandicoot_alarm,
    bandicoot_fungi_call, bandicoot_predator_target,
    bandicoot_habitat_strength, bandicoot_dig_chance,
    bandicoot_prefers_grubs, bandicoot_grub_call, bandicoot_yield_threshold,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Broken cover near moisture everywhere.
struct Fields {
    depth: Vec<u8>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    flame: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        Self {
            depth: vec![0; 40 * 20],
            density: vec![5; 40 * 20],
            moisture: vec![3; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> BandicootFields<'_> {
        BandicootFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> BandicootEngine {
    let mut engine = BandicootEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults around a grubs run and a fungi patch
/// (the rank-9 leader pale-barred), blooming
/// pits, home nests under the first three
/// adults, two young-at-foot, two pouch
/// joeys: diggers ready for the night.
fn diggers() -> BandicootEngine {
    let mut engine = bare();
    engine.add_grubs(pt(20, 10), 9);
    engine.add_fungi(pt(20, 14), 8);
    for site in [pt(24, 10), pt(16, 10), pt(20, 6)] {
        engine.add_grubs(site, 8);
    }
    for site in [pt(18, 12), pt(22, 12), pt(20, 16)] {
        engine.add_pit(site, 7);
    }
    let adults = [
        pt(19, 10),
        pt(21, 10),
        pt(20, 9),
        pt(20, 11),
        pt(19, 9),
        pt(21, 11),
    ];
    for (i, pos) in adults.into_iter().enumerate() {
        let coat = if i == 0 {
            BandicootCoat::PaleBarred
        } else {
            BandicootCoat::PlainBrown
        };
        #[expect(
            clippy::cast_possible_truncation,
            reason = "founder index fits u8"
        )]
        let rank = 9u8.saturating_sub(i as u8);
        engine.add_ranked(
            pos,
            coat,
            BandicootStage::Adult,
            i % 3 == 2,
            rank,
        );
        if i < 3 {
            engine.add_home_nest(pos, 8);
        } else {
            engine.add_nest(pos, 7);
        }
        if let Some(bandicoot) = engine.population.last_mut() {
            bandicoot.nest = pos;
            bandicoot.nests_used = 1;
            bandicoot.stamina = 85;
            bandicoot.belly = 4;
        }
    }
    engine.add(pt(18, 10), BandicootCoat::BarredRump, BandicootStage::Juvenile);
    engine.add(pt(22, 10), BandicootCoat::GoldenBarred, BandicootStage::Juvenile);
    engine.add(pt(19, 10), BandicootCoat::PaleBarred, BandicootStage::Joey);
    engine.add(pt(21, 10), BandicootCoat::PlainBrown, BandicootStage::Joey);
    for bandicoot in &mut engine.population {
        if bandicoot.stage == BandicootStage::Joey {
            bandicoot.behavior = BandicootBehavior::Pouch;
        }
    }
    engine
}

fn run(
    engine: &mut BandicootEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) {
    let fields = Fields::new();
    for _ in 0..ticks {
        engine.on_tick(head, sprinting, phase, front, &fields.view());
    }
}

fn witness_run(engine: &mut BandicootEngine, ticks: u32) {
    let fields = Fields::new();
    let mut left = ticks;
    while left > 0 {
        let step = left.min(50);
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        for _ in 0..step {
            engine.on_tick(
                witness,
                false,
                SunPhase::Night,
                Front::Clear,
                &fields.view(),
            );
        }
        left -= step;
    }
}

#[test]
fn habitat_is_broken_cover_near_moisture() {
    assert!(bandicoot_habitat_strength(0, 3, 5, 0) >= 4);
    assert_eq!(bandicoot_habitat_strength(0, 3, 5, 1), 0);
    assert_eq!(bandicoot_habitat_strength(2, 3, 5, 0), 0);
    assert!(
        bandicoot_habitat_strength(0, 6, 8, 0)
            > bandicoot_habitat_strength(0, 0, 0, 0)
    );
}

#[test]
fn activity_is_night_first_and_frost_huddles() {
    let night =
        bandicoot_activity_permille(SunPhase::Night, Front::Clear);
    let dusk =
        bandicoot_activity_permille(SunPhase::Dusk, Front::Clear);
    let dawn =
        bandicoot_activity_permille(SunPhase::Dawn, Front::Clear);
    let day =
        bandicoot_activity_permille(SunPhase::Day, Front::Clear);
    assert!(night > dusk && dusk > dawn && dawn > day);
    assert!(day < 300);
    assert_eq!(
        bandicoot_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        bandicoot_activity_permille(SunPhase::Dusk, Front::Heatwave)
            < dusk
    );
}

#[test]
fn rich_grub_sign_out_calls_thin_sign_underfoot() {
    assert!(bandicoot_grub_call(9, 8) > bandicoot_grub_call(2, 0));
    assert!(bandicoot_grub_call(5, 2) > bandicoot_grub_call(5, 9));
}

#[test]
fn predator_pressure_silences_a_rich_fungi_patch() {
    let safe = bandicoot_fungi_call(9, 0, 4);
    let watched = bandicoot_fungi_call(9, 8, 4);
    let lean_safe = bandicoot_fungi_call(4, 0, 4);
    assert!(safe > lean_safe);
    assert!(watched < lean_safe);
}

#[test]
fn predator_target_follows_stock_and_dark() {
    assert_eq!(
        bandicoot_predator_target(0, SunPhase::Night, Front::Clear),
        0
    );
    assert!(
        bandicoot_predator_target(9, SunPhase::Night, Front::Clear)
            > bandicoot_predator_target(9, SunPhase::Day, Front::Clear)
    );
    assert!(
        bandicoot_predator_target(9, SunPhase::Night, Front::Frost)
            < bandicoot_predator_target(9, SunPhase::Night, Front::Clear)
    );
    assert!(
        bandicoot_predator_target(9, SunPhase::Night, Front::Clear)
            > bandicoot_predator_target(3, SunPhase::Night, Front::Clear)
    );
}

#[test]
fn dig_chance_rewards_cover_stamina_and_rank() {
    let good = bandicoot_dig_chance(8, 8, 90, 9, false);
    let poor = bandicoot_dig_chance(2, 0, 25, 1, false);
    assert!(good > poor);
    assert!(good <= 940);
    assert!(
        bandicoot_dig_chance(8, 8, 90, 9, true) < good,
        "pouch mothers dig worse and know it"
    );
}

#[test]
fn boldness_rule_picks_live_or_fungi() {
    assert!(bandicoot_prefers_grubs(80, 7, false, 0));
    assert!(!bandicoot_prefers_grubs(20, 7, false, 0), "too tired");
    assert!(!bandicoot_prefers_grubs(80, 2, false, 0), "low rank");
    assert!(
        !bandicoot_prefers_grubs(80, 7, true, 0),
        "pouch mother takes the certain meal"
    );
    assert!(
        bandicoot_prefers_grubs(80, 7, true, 8),
        "unless the predator has the fungi patch"
    );
}

#[test]
fn dominants_stand_against_predator_spores_longer() {
    assert!(bandicoot_yield_threshold(9) > bandicoot_yield_threshold(1));
    assert!(bandicoot_yield_threshold(9) <= 9);
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(bandicoot_alarm(2, false));
    assert!(bandicoot_alarm(5, true));
    assert!(!bandicoot_alarm(5, false));
    assert!(!bandicoot_alarm(6, true));
}

#[test]
fn founders_seed_diggers_with_nests_and_pits() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        20,
    );
    assert_eq!(engine.adults, 6);
    assert_eq!(engine.joeys, 3);
    assert!(engine.out_count >= 6, "out={}", engine.out_count);
    assert!(engine.open_nests >= 6);
    assert!(engine.home_nests >= 3);
    assert!(engine.blooming_pits >= 3);
    assert!(engine.grub_cells >= 4);
    assert!(engine.fungi_cells >= 2);
    assert!(engine.confidence >= 200);
    assert_eq!(engine.cohesion, 1_000);
}

#[test]
fn spore_drift_spreads_from_pits_and_predator_ground() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert!(engine.spore_cells > 0);
    assert!(engine.predator_cells > 0, "pressure over fungi");
}

#[test]
fn predator_pressure_builds_by_night_and_drains_by_day() {
    let mut engine = bare();
    engine.add_fungi(pt(35, 10), 9);
    engine.add(pt(10, 10), BandicootCoat::PlainBrown, BandicootStage::Adult);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    let night_pressure = engine.predator_pressure_at(pt(35, 10));
    assert!(night_pressure >= 5, "pressure={night_pressure}");
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        400,
    );
    assert!(
        engine.predator_pressure_at(pt(35, 10)) < night_pressure,
        "both diggers nest by day"
    );
}

#[test]
fn pit_bloom_fades_faster_under_predator_spores() {
    let mut calm = bare();
    calm.add_pit(pt(20, 10), 9);
    calm.add(pt(10, 10), BandicootCoat::PlainBrown, BandicootStage::Adult);
    let mut watched = bare();
    watched.add_pit(pt(20, 10), 9);
    watched.add_fungi(pt(20, 10), 9);
    watched.add(pt(10, 10), BandicootCoat::PlainBrown, BandicootStage::Adult);
    for engine in [&mut calm, &mut watched] {
        // Keep the lone bandicoot full so it marks
        // elsewhere / rests; blooms still fade.
        if let Some(bandicoot) = engine.population.first_mut() {
            bandicoot.belly = 9;
            bandicoot.stamina = 90;
        }
        run(
            engine,
            pt(0, 0),
            false,
            SunPhase::Night,
            Front::Clear,
            480,
        );
    }
    assert!(calm.pit_at(pt(20, 10)) < 9, "blooms fade");
    assert!(
        watched.pit_at(pt(20, 10))
            <= calm.pit_at(pt(20, 10)),
        "predator spores fades bloom faster: {} vs {}",
        watched.pit_at(pt(20, 10)),
        calm.pit_at(pt(20, 10))
    );
}

#[test]
fn tired_bandicoot_litter_trips_to_a_new_address() {
    let mut engine = bare();
    engine.add_home_nest(pt(12, 10), 8);
    engine.add_nest(pt(24, 10), 7);
    engine.add_nest(pt(18, 16), 7);
    engine.add_ranked(
        pt(12, 10),
        BandicootCoat::RufousBarred,
        BandicootStage::Adult,
        false,
        7,
    );
    if let Some(bandicoot) = engine.population.first_mut() {
        bandicoot.nest = pt(12, 10);
        bandicoot.nests_used = 1;
        bandicoot.stamina = 20;
        bandicoot.bout_timer = 0;
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        220,
    );
    assert!(engine.litter_trips >= 1, "trips={}", engine.litter_trips);
    let bandicoot = engine.population[0];
    assert_ne!(bandicoot.nest, pt(12, 10), "sleeps somewhere new");
    assert!(bandicoot.nests_used.count_ones() >= 2);
    assert!(bandicoot.litter_total >= 1);
}

#[test]
fn full_bandicoot_digs_pit_and_refreshes_the_bloom() {
    let mut engine = bare();
    engine.add_home_nest(pt(18, 10), 8);
    engine.add_nest(pt(26, 10), 7);
    engine.add_pit(pt(20, 10), 2);
    engine.add_ranked(
        pt(19, 10),
        BandicootCoat::BarredRump,
        BandicootStage::Adult,
        false,
        7,
    );
    if let Some(bandicoot) = engine.population.first_mut() {
        bandicoot.nest = pt(18, 10);
        bandicoot.belly = 9;
        bandicoot.stamina = 90;
        bandicoot.bout_timer = 0;
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(
        engine.pit_bouts >= 1,
        "marks={}",
        engine.pit_bouts
    );
    assert!(
        engine.pit_at(pt(20, 10)) > 2,
        "bloom refreshed to {}",
        engine.pit_at(pt(20, 10))
    );
}

#[test]
fn snuffle_ends_in_a_dig_find_or_miss() {
    let mut engine = diggers();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        900,
    );
    assert!(engine.snuffles >= 1);
    assert!(engine.digs >= 1, "digs={}", engine.digs);
    assert_eq!(engine.finds + engine.empty_digs, engine.digs);
}

#[test]
fn fungi_feeding_consumes_stock_and_fills_belly() {
    let mut engine = bare();
    engine.add_home_nest(pt(18, 10), 8);
    engine.add_nest(pt(26, 10), 7);
    engine.add_fungi(pt(20, 10), 9);
    engine.add_pit(pt(18, 14), 7);
    // Low rank: takes the certain meal.
    engine.add_ranked(
        pt(19, 10),
        BandicootCoat::GoldenBarred,
        BandicootStage::Adult,
        false,
        3,
    );
    if let Some(bandicoot) = engine.population.first_mut() {
        bandicoot.nest = pt(18, 10);
        bandicoot.belly = 3;
        bandicoot.stamina = 60;
        bandicoot.bout_timer = 0;
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        900,
    );
    assert!(
        engine.fungi_bouts >= 1,
        "bouts={}",
        engine.fungi_bouts
    );
    assert!(engine.fungi_at(pt(20, 10)) < 9);
}

#[test]
fn predator_pressure_makes_the_bandicoot_yield() {
    let mut engine = bare();
    engine.add_home_nest(pt(18, 10), 8);
    engine.add_nest(pt(26, 10), 7);
    engine.add_fungi(pt(20, 10), 9);
    engine.add_predator_pressure(pt(20, 10), 9);
    engine.add_pit(pt(18, 14), 7);
    engine.add_ranked(
        pt(19, 10),
        BandicootCoat::PlainBrown,
        BandicootStage::Adult,
        false,
        5,
    );
    if let Some(bandicoot) = engine.population.first_mut() {
        bandicoot.nest = pt(18, 10);
        bandicoot.belly = 3;
        bandicoot.stamina = 50;
        bandicoot.bout_timer = 0;
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(
        engine.predator_yields >= 1,
        "yields={}",
        engine.predator_yields
    );
    assert_eq!(engine.fungi_bouts, 0, "never fed under predator");
}

#[test]
fn one_feeder_at_a_fungi_patch_and_waiters_keep_spacing() {
    let mut engine = diggers();
    let fields = Fields::new();
    let mut max_feeding = 0;
    for _ in 0..900 {
        engine.on_tick(
            pt(0, 0),
            false,
            SunPhase::Night,
            Front::Clear,
            &fields.view(),
        );
        max_feeding = max_feeding.max(engine.feeding_count);
    }
    assert!(max_feeding <= 1, "feeding={max_feeding}");
    assert!(engine.fungi_bouts + engine.finds >= 1);
}

#[test]
fn day_nest_hidden_vanishes_and_night_wakes() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    assert!(engine.out_count > 0);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        120,
    );
    assert_eq!(engine.out_count, 0);
    assert!(engine.nest_hidden_count >= 6);
    for bandicoot in &engine.population {
        if bandicoot.behavior == BandicootBehavior::NestHidden {
            assert!(
                engine.at(bandicoot.pos).is_none(),
                "nest-hidden is vanished"
            );
        }
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        120,
    );
    assert!(engine.out_count > 0, "night wakes them");
}

#[test]
fn heatwave_dusk_is_nest_shade() {
    let mut engine = diggers();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        120,
    );
    assert!(engine.shade_count >= 6, "shade={}", engine.shade_count);
    assert_eq!(engine.feeding_count, 0);
    assert!(engine.shade_sessions >= 1);
}

#[test]
fn frost_huddle_outlasts_the_front() {
    let mut engine = diggers();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Frost,
        60,
    );
    assert!(engine.huddling_count >= 6);
    assert!(engine.huddle_sessions >= 1);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        60,
    );
    assert!(engine.frost_recovery > 0, "recovery owed");
    assert!(engine.huddling_count >= 6, "still huddling");
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        700,
    );
    assert_eq!(engine.frost_recovery, 0);
    assert!(engine.out_count > 0);
}

#[test]
fn witness_the_dig_pays_with_anti_farm_gate() {
    let mut engine = diggers();
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts >= 1,
        "witnessed={} finds={} fungi={} marks={}",
        engine.witnessed_bouts,
        engine.finds,
        engine.fungi_bouts,
        engine.pit_bouts
    );
    assert!(engine.bout_points > 0);
    assert!(
        engine.witnessed_bouts <= 3,
        "900-tick gate: {} paid in 1200 ticks",
        engine.witnessed_bouts
    );
}

#[test]
fn crowding_flees_everyone_and_pays_nothing() {
    let mut engine = diggers();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        120,
    );
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.flights >= 1);
    assert!(engine.joey_hides >= 1);
    assert_eq!(engine.bout_points, points_before);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        900,
    );
    assert!(engine.reemergences >= 1);
    assert!(engine.out_count > 0);
}

#[test]
fn pouch_joey_emerges_inheriting_bars_and_rank() {
    let mut engine = diggers();
    for bandicoot in &mut engine.population {
        if bandicoot.stage == BandicootStage::Joey
            && bandicoot.coat == BandicootCoat::PaleBarred
        {
            bandicoot.age = BANDICOOT_JOEY_TICKS - 1;
            bandicoot.rank = 9;
        }
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert!(engine.emergences >= 1);
    let emerged = engine
        .population
        .iter()
        .find(|d| {
            d.stage == BandicootStage::Juvenile
                && d.coat == BandicootCoat::PaleBarred
        })
        .expect("pale-barred young-at-foot");
    assert_eq!(emerged.rank, 9);
}

#[test]
fn juvenile_matures_and_pouch_season_births() {
    let mut engine = diggers();
    for bandicoot in &mut engine.population {
        if bandicoot.stage == BandicootStage::Juvenile {
            bandicoot.age = BANDICOOT_JUVENILE_TICKS - 1;
        }
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert!(engine.matured >= 1);

    let mut breeding = bare();
    breeding.add_home_nest(pt(18, 10), 8);
    breeding.add_nest(pt(26, 10), 7);
    breeding.add_grubs(pt(20, 10), 8);
    breeding.add_ranked(
        pt(19, 10),
        BandicootCoat::RufousBarred,
        BandicootStage::Adult,
        false,
        8,
    );
    assert!(breeding.breeding_season());
    run(
        &mut breeding,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        760,
    );
    assert!(breeding.births >= 1, "births={}", breeding.births);
    assert!(breeding.joeys >= 1);
}

#[test]
fn determinism_same_night_same_diggers() {
    let mut a = bare();
    let mut b = bare();
    for engine in [&mut a, &mut b] {
        run(
            engine,
            pt(0, 0),
            false,
            SunPhase::Night,
            Front::Clear,
            800,
        );
    }
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.out_count, b.out_count);
    assert_eq!(a.finds, b.finds);
    assert_eq!(a.litter_trips, b.litter_trips);
    assert_eq!(a.pit_bouts, b.pit_bouts);
    assert_eq!(a.centroid, b.centroid);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    let mut engine = diggers();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        50,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("bandicoot"), "{hud}");
    assert!(hud.contains("[F27]"), "{hud}");
    assert!(hud.contains("pit"), "{hud}");
    assert_eq!(bare().rank(), "Pit Stranger");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("bandicoot:"), "{summary}");
    assert!(summary.contains("litter trip"), "{summary}");
    assert!(engine.glyph_at(pt(20, 10)).is_some());
    assert!(
        BandicootCoat::PaleBarred.bout_points()
            > BandicootCoat::PlainBrown.bout_points()
    );
    for coat in BandicootCoat::ALL {
        assert!(coat.name().contains("bandicoot"));
    }
    assert_eq!(
        BandicootCoat::from_roll(0),
        BandicootCoat::PaleBarred
    );
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(BandicootEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!BandicootEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.bandicoot.view;
    assert_eq!(game.toggle_bandicoot_view(), !before);
    assert_eq!(game.toggle_bandicoot_view(), before);
    for _ in 0..30 {
        game.update_bandicoot();
    }
    assert!(game.bandicoot.is_generated());
}

#[test]
fn blooming_pit_enriches_soil_and_seeds_neighbours() {
    let mut engine = bare();
    engine.add_pit(pt(20, 10), 8);
    engine.add_pit(pt(21, 10), 2);
    engine.add_home_nest(pt(18, 10), 8);
    engine.add_ranked(
        pt(18, 10),
        BandicootCoat::PlainBrown,
        BandicootStage::Adult,
        false,
        7,
    );
    // Past several maturation steps the blooming
    // pit has enriched its soil and its spores
    // have seeded the weaker neighbour pit up.
    run(&mut engine, pt(0, 0), false, SunPhase::Night, Front::Clear, 1_000);
    assert!(engine.soil_at(pt(20, 10)) >= 3, "soil {}", engine.soil_at(pt(20, 10)));
    assert!(engine.spore_seedings > 0, "seedings {}", engine.spore_seedings);
    assert!(engine.soil_cells > 0);
}

#[test]
fn rich_soil_regrows_grubs_faster_and_coaxes_fungi() {
    let mut engine = bare();
    engine.add_grubs(pt(20, 10), 3);
    engine.add_grubs(pt(24, 10), 3);
    engine.add_fungi(pt(20, 14), 3);
    engine.add_soil(pt(20, 10), 8);
    engine.add_soil(pt(20, 14), 8);
    engine.add_home_nest(pt(18, 10), 8);
    engine.add_ranked(
        pt(18, 10),
        BandicootCoat::PlainBrown,
        BandicootStage::Adult,
        false,
        7,
    );
    run(&mut engine, pt(0, 0), false, SunPhase::Day, Front::Clear, 300);
    assert!(
        engine.grub_at(pt(20, 10)) > engine.grub_at(pt(24, 10)),
        "rich {} vs poor {}",
        engine.grub_at(pt(20, 10)),
        engine.grub_at(pt(24, 10))
    );
    assert!(engine.fungi_at(pt(20, 14)) > 3, "fungi {}", engine.fungi_at(pt(20, 14)));
    assert!(engine.rich_soil >= 2);
}

#[test]
fn explosive_breeding_litters_of_three() {
    let mut engine = diggers();
    let before = engine.births;
    // Breeding season is the first window; run
    // past the 350-tick litter gate by night.
    run(&mut engine, pt(0, 0), false, SunPhase::Night, Front::Clear, 800);
    assert!(
        engine.births >= before + 3,
        "births {} -> {}",
        before,
        engine.births
    );
    assert_eq!((engine.births - before) % 3, 0);
}

#[test]
fn litter_trip_thickens_the_nest_it_builds() {
    let mut engine = diggers();
    run(&mut engine, pt(0, 0), false, SunPhase::Night, Front::Clear, 2_400);
    assert!(engine.litter_trips > 0, "trips {}", engine.litter_trips);
    assert_eq!(engine.litter_layers, engine.litter_trips);
}

#[test]
fn real_predator_presence_lays_pressure_that_fades() {
    // Food web: a quoll actually standing on the
    // fungi patch raises predator pressure there
    // and around it, strongest underfoot; with
    // no predator applied, nothing is raised.
    let mut engine = diggers();
    let patch = pt(20, 14);
    let before = engine.predator_pressure_at(patch);
    let raised = engine.apply_predator_presence(&[(patch, 6)]);
    assert!(raised > 0, "cells raised {raised}");
    assert_eq!(engine.predator_presence_cells, raised);
    assert_eq!(engine.predator_visits, 1);
    let underfoot = engine.predator_pressure_at(patch);
    assert!(
        underfoot > before,
        "pressure {before} -> {underfoot}"
    );
    // Falloff: three cells off is weaker than
    // underfoot, and far ground is untouched.
    assert!(
        engine.predator_pressure_at(pt(23, 14)) < underfoot,
        "edge {} vs underfoot {underfoot}",
        engine.predator_pressure_at(pt(23, 14))
    );
    assert_eq!(engine.predator_pressure_at(pt(2, 2)), 0);
    // No predators, no presence.
    assert_eq!(engine.apply_predator_presence(&[]), 0);
    assert_eq!(engine.predator_presence_cells, 0);
    assert!(
        engine.hud_label().contains("predator scent 0 cell(s)"),
        "hud {:?}",
        engine.hud_label()
    );
}
