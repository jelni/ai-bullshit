//! Quoll Engine tests: broken-cover habitat,
//! nocturnal activity, prey and carrion calls
//! net of devil pressure, pounce chance and
//! the boldness rule, den-hopping between
//! addresses, latrine claim marking and fading
//! (faster under devil scent), stalking and
//! pouncing, carrion feeding with one feeder
//! and waiters at spacing, yielding to devil
//! pressure, day denning (vanished), heatwave
//! den shade, frost huddle, the alarm flight
//! (crowding pays nothing, re-emerge resumes),
//! witness-the-pounce (pays, anti-farm gate),
//! pouch young inheriting spots, determinism,
//! and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    QUOLL_JOEY_TICKS, QUOLL_JUVENILE_TICKS, QuollBehavior,
    QuollCoat, QuollEngine, QuollFields, QuollStage, SunPhase,
    Theme, quoll_activity_permille, quoll_alarm,
    quoll_carrion_call, quoll_devil_target,
    quoll_habitat_strength, quoll_pounce_chance,
    quoll_prefers_prey, quoll_prey_call, quoll_yield_threshold,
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

    fn view(&self) -> QuollFields<'_> {
        QuollFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> QuollEngine {
    let mut engine = QuollEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults around a prey run and a carcass
/// (the rank-9 leader white-on-black), claimed
/// latrines, home dens under the first three
/// adults, two young-at-foot, two pouch
/// joeys: hunters ready for the night.
fn hunters() -> QuollEngine {
    let mut engine = bare();
    engine.add_prey(pt(20, 10), 9);
    engine.add_carrion(pt(20, 14), 8);
    for site in [pt(24, 10), pt(16, 10), pt(20, 6)] {
        engine.add_prey(site, 8);
    }
    for site in [pt(18, 12), pt(22, 12), pt(20, 16)] {
        engine.add_latrine(site, 7);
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
            QuollCoat::WhiteOnBlack
        } else {
            QuollCoat::FawnSpots
        };
        #[expect(
            clippy::cast_possible_truncation,
            reason = "founder index fits u8"
        )]
        let rank = 9u8.saturating_sub(i as u8);
        engine.add_ranked(
            pos,
            coat,
            QuollStage::Adult,
            i % 3 == 2,
            rank,
        );
        if i < 3 {
            engine.add_home_den(pos, 8);
        } else {
            engine.add_den(pos, 7);
        }
        if let Some(quoll) = engine.population.last_mut() {
            quoll.den = pos;
            quoll.dens_used = 1;
            quoll.stamina = 85;
            quoll.belly = 4;
        }
    }
    engine.add(pt(18, 10), QuollCoat::RufousSpots, QuollStage::Juvenile);
    engine.add(pt(22, 10), QuollCoat::GreySpots, QuollStage::Juvenile);
    engine.add(pt(19, 10), QuollCoat::WhiteOnBlack, QuollStage::Joey);
    engine.add(pt(21, 10), QuollCoat::FawnSpots, QuollStage::Joey);
    for quoll in &mut engine.population {
        if quoll.stage == QuollStage::Joey {
            quoll.behavior = QuollBehavior::Pouch;
        }
    }
    engine
}

fn run(
    engine: &mut QuollEngine,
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

fn witness_run(engine: &mut QuollEngine, ticks: u32) {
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
    assert!(quoll_habitat_strength(0, 3, 5, 0) >= 4);
    assert_eq!(quoll_habitat_strength(0, 3, 5, 1), 0);
    assert_eq!(quoll_habitat_strength(2, 3, 5, 0), 0);
    assert!(
        quoll_habitat_strength(0, 6, 8, 0)
            > quoll_habitat_strength(0, 0, 0, 0)
    );
}

#[test]
fn activity_is_night_first_and_frost_huddles() {
    let night =
        quoll_activity_permille(SunPhase::Night, Front::Clear);
    let dusk =
        quoll_activity_permille(SunPhase::Dusk, Front::Clear);
    let dawn =
        quoll_activity_permille(SunPhase::Dawn, Front::Clear);
    let day =
        quoll_activity_permille(SunPhase::Day, Front::Clear);
    assert!(night > dusk && dusk > dawn && dawn > day);
    assert!(day < 300);
    assert_eq!(
        quoll_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    assert!(
        quoll_activity_permille(SunPhase::Dusk, Front::Heatwave)
            < dusk
    );
}

#[test]
fn rich_prey_out_calls_thin_sign_underfoot() {
    assert!(quoll_prey_call(9, 8) > quoll_prey_call(2, 0));
    assert!(quoll_prey_call(5, 2) > quoll_prey_call(5, 9));
}

#[test]
fn devil_pressure_silences_a_rich_carcass() {
    let safe = quoll_carrion_call(9, 0, 4);
    let watched = quoll_carrion_call(9, 8, 4);
    let lean_safe = quoll_carrion_call(4, 0, 4);
    assert!(safe > lean_safe);
    assert!(watched < lean_safe);
}

#[test]
fn devil_target_follows_stock_and_dark() {
    assert_eq!(
        quoll_devil_target(0, SunPhase::Night, Front::Clear),
        0
    );
    assert!(
        quoll_devil_target(9, SunPhase::Night, Front::Clear)
            > quoll_devil_target(9, SunPhase::Day, Front::Clear)
    );
    assert!(
        quoll_devil_target(9, SunPhase::Night, Front::Frost)
            < quoll_devil_target(9, SunPhase::Night, Front::Clear)
    );
    assert!(
        quoll_devil_target(9, SunPhase::Night, Front::Clear)
            > quoll_devil_target(3, SunPhase::Night, Front::Clear)
    );
}

#[test]
fn pounce_chance_rewards_cover_stamina_and_rank() {
    let good = quoll_pounce_chance(8, 8, 90, 9, false);
    let poor = quoll_pounce_chance(2, 0, 25, 1, false);
    assert!(good > poor);
    assert!(good <= 940);
    assert!(
        quoll_pounce_chance(8, 8, 90, 9, true) < good,
        "pouch mothers pounce worse and know it"
    );
}

#[test]
fn boldness_rule_picks_live_or_carrion() {
    assert!(quoll_prefers_prey(80, 7, false, 0));
    assert!(!quoll_prefers_prey(20, 7, false, 0), "too tired");
    assert!(!quoll_prefers_prey(80, 2, false, 0), "low rank");
    assert!(
        !quoll_prefers_prey(80, 7, true, 0),
        "pouch mother takes the certain meal"
    );
    assert!(
        quoll_prefers_prey(80, 7, true, 8),
        "unless the devil has the carcass"
    );
}

#[test]
fn dominants_stand_against_devil_scent_longer() {
    assert!(quoll_yield_threshold(9) > quoll_yield_threshold(1));
    assert!(quoll_yield_threshold(9) <= 9);
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(quoll_alarm(2, false));
    assert!(quoll_alarm(5, true));
    assert!(!quoll_alarm(5, false));
    assert!(!quoll_alarm(6, true));
}

#[test]
fn founders_seed_hunters_with_dens_and_latrines() {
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
    assert!(engine.open_dens >= 6);
    assert!(engine.home_dens >= 3);
    assert!(engine.claimed_latrines >= 3);
    assert!(engine.prey_cells >= 4);
    assert!(engine.carrion_cells >= 2);
    assert!(engine.confidence >= 200);
    assert_eq!(engine.cohesion, 1_000);
}

#[test]
fn scent_spreads_from_latrines_and_devil_ground() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    assert!(engine.scent_cells > 0);
    assert!(engine.devil_cells > 0, "pressure over carrion");
}

#[test]
fn devil_pressure_builds_by_night_and_drains_by_day() {
    let mut engine = bare();
    engine.add_carrion(pt(35, 10), 9);
    engine.add(pt(10, 10), QuollCoat::FawnSpots, QuollStage::Adult);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    let night_pressure = engine.devil_pressure_at(pt(35, 10));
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
        engine.devil_pressure_at(pt(35, 10)) < night_pressure,
        "both hunters den by day"
    );
}

#[test]
fn latrine_claim_fades_faster_under_devil_scent() {
    let mut calm = bare();
    calm.add_latrine(pt(20, 10), 9);
    calm.add(pt(10, 10), QuollCoat::FawnSpots, QuollStage::Adult);
    let mut watched = bare();
    watched.add_latrine(pt(20, 10), 9);
    watched.add_carrion(pt(20, 10), 9);
    watched.add(pt(10, 10), QuollCoat::FawnSpots, QuollStage::Adult);
    for engine in [&mut calm, &mut watched] {
        // Keep the lone quoll full so it marks
        // elsewhere / rests; claims still fade.
        if let Some(quoll) = engine.population.first_mut() {
            quoll.belly = 9;
            quoll.stamina = 90;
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
    assert!(calm.latrine_at(pt(20, 10)) < 9, "claims fade");
    assert!(
        watched.latrine_at(pt(20, 10))
            <= calm.latrine_at(pt(20, 10)),
        "devil scent fades claim faster: {} vs {}",
        watched.latrine_at(pt(20, 10)),
        calm.latrine_at(pt(20, 10))
    );
}

#[test]
fn tired_quoll_den_hops_to_a_new_address() {
    let mut engine = bare();
    engine.add_home_den(pt(12, 10), 8);
    engine.add_den(pt(24, 10), 7);
    engine.add_den(pt(18, 16), 7);
    engine.add_ranked(
        pt(12, 10),
        QuollCoat::DarkSpots,
        QuollStage::Adult,
        false,
        7,
    );
    if let Some(quoll) = engine.population.first_mut() {
        quoll.den = pt(12, 10);
        quoll.dens_used = 1;
        quoll.stamina = 20;
        quoll.bout_timer = 0;
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        400,
    );
    assert!(engine.den_hops >= 1, "hops={}", engine.den_hops);
    let quoll = engine.population[0];
    assert_ne!(quoll.den, pt(12, 10), "sleeps somewhere new");
    assert!(quoll.dens_used.count_ones() >= 2);
    assert!(quoll.hop_total >= 1);
}

#[test]
fn full_quoll_marks_and_refreshes_the_claim() {
    let mut engine = bare();
    engine.add_home_den(pt(18, 10), 8);
    engine.add_den(pt(26, 10), 7);
    engine.add_latrine(pt(20, 10), 2);
    engine.add_ranked(
        pt(19, 10),
        QuollCoat::RufousSpots,
        QuollStage::Adult,
        false,
        7,
    );
    if let Some(quoll) = engine.population.first_mut() {
        quoll.den = pt(18, 10);
        quoll.belly = 9;
        quoll.stamina = 90;
        quoll.bout_timer = 0;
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
        engine.marking_bouts >= 1,
        "marks={}",
        engine.marking_bouts
    );
    assert!(
        engine.latrine_at(pt(20, 10)) > 2,
        "claim refreshed to {}",
        engine.latrine_at(pt(20, 10))
    );
}

#[test]
fn stalk_ends_in_a_pounce_kill_or_miss() {
    let mut engine = hunters();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        900,
    );
    assert!(engine.stalks >= 1);
    assert!(engine.pounces >= 1, "pounces={}", engine.pounces);
    assert_eq!(engine.kills + engine.misses, engine.pounces);
}

#[test]
fn carrion_feeding_consumes_stock_and_fills_belly() {
    let mut engine = bare();
    engine.add_home_den(pt(18, 10), 8);
    engine.add_den(pt(26, 10), 7);
    engine.add_carrion(pt(20, 10), 9);
    engine.add_latrine(pt(18, 14), 7);
    // Low rank: takes the certain meal.
    engine.add_ranked(
        pt(19, 10),
        QuollCoat::GreySpots,
        QuollStage::Adult,
        false,
        3,
    );
    if let Some(quoll) = engine.population.first_mut() {
        quoll.den = pt(18, 10);
        quoll.belly = 3;
        quoll.stamina = 60;
        quoll.bout_timer = 0;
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
        engine.carrion_bouts >= 1,
        "bouts={}",
        engine.carrion_bouts
    );
    assert!(engine.carrion_at(pt(20, 10)) < 9);
}

#[test]
fn devil_pressure_makes_the_quoll_yield() {
    let mut engine = bare();
    engine.add_home_den(pt(18, 10), 8);
    engine.add_den(pt(26, 10), 7);
    engine.add_carrion(pt(20, 10), 9);
    engine.add_devil_pressure(pt(20, 10), 9);
    engine.add_latrine(pt(18, 14), 7);
    engine.add_ranked(
        pt(19, 10),
        QuollCoat::FawnSpots,
        QuollStage::Adult,
        false,
        5,
    );
    if let Some(quoll) = engine.population.first_mut() {
        quoll.den = pt(18, 10);
        quoll.belly = 3;
        quoll.stamina = 50;
        quoll.bout_timer = 0;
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
        engine.devil_yields >= 1,
        "yields={}",
        engine.devil_yields
    );
    assert_eq!(engine.carrion_bouts, 0, "never fed under devil");
}

#[test]
fn one_feeder_at_a_carcass_and_waiters_keep_spacing() {
    let mut engine = hunters();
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
    assert!(engine.carrion_bouts + engine.kills >= 1);
}

#[test]
fn day_denning_vanishes_and_night_wakes() {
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
    assert!(engine.denning_count >= 6);
    for quoll in &engine.population {
        if quoll.behavior == QuollBehavior::Denning {
            assert!(
                engine.at(quoll.pos).is_none(),
                "denning is vanished"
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
fn heatwave_dusk_is_den_shade() {
    let mut engine = hunters();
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
    let mut engine = hunters();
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
fn witness_the_hunt_pays_with_anti_farm_gate() {
    let mut engine = hunters();
    witness_run(&mut engine, 1_200);
    assert!(
        engine.witnessed_bouts >= 1,
        "witnessed={} kills={} carrion={} marks={}",
        engine.witnessed_bouts,
        engine.kills,
        engine.carrion_bouts,
        engine.marking_bouts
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
    let mut engine = hunters();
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
fn pouch_joey_emerges_inheriting_spots_and_rank() {
    let mut engine = hunters();
    for quoll in &mut engine.population {
        if quoll.stage == QuollStage::Joey
            && quoll.coat == QuollCoat::WhiteOnBlack
        {
            quoll.age = QUOLL_JOEY_TICKS - 1;
            quoll.rank = 9;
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
            d.stage == QuollStage::Juvenile
                && d.coat == QuollCoat::WhiteOnBlack
        })
        .expect("white-on-black young-at-foot");
    assert_eq!(emerged.rank, 9);
}

#[test]
fn juvenile_matures_and_pouch_season_births() {
    let mut engine = hunters();
    for quoll in &mut engine.population {
        if quoll.stage == QuollStage::Juvenile {
            quoll.age = QUOLL_JUVENILE_TICKS - 1;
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
    breeding.add_home_den(pt(18, 10), 8);
    breeding.add_den(pt(26, 10), 7);
    breeding.add_prey(pt(20, 10), 8);
    breeding.add_ranked(
        pt(19, 10),
        QuollCoat::DarkSpots,
        QuollStage::Adult,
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
fn determinism_same_night_same_hunters() {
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
    assert_eq!(a.kills, b.kills);
    assert_eq!(a.den_hops, b.den_hops);
    assert_eq!(a.marking_bouts, b.marking_bouts);
    assert_eq!(a.centroid, b.centroid);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    let mut engine = hunters();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        50,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("quoll"), "{hud}");
    assert!(hud.contains("[F26]"), "{hud}");
    assert!(hud.contains("latrine"), "{hud}");
    assert_eq!(bare().rank(), "Den Stranger");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("quoll:"), "{summary}");
    assert!(summary.contains("den-hop"), "{summary}");
    assert!(engine.glyph_at(pt(20, 10)).is_some());
    assert!(
        QuollCoat::WhiteOnBlack.bout_points()
            > QuollCoat::FawnSpots.bout_points()
    );
    for coat in QuollCoat::ALL {
        assert!(coat.name().contains("quoll"));
    }
    assert_eq!(
        QuollCoat::from_roll(0),
        QuollCoat::WhiteOnBlack
    );
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(QuollEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!QuollEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.quoll.view;
    assert_eq!(game.toggle_quoll_view(), !before);
    assert_eq!(game.toggle_quoll_view(), before);
    for _ in 0..30 {
        game.update_quoll();
    }
    assert!(game.quoll.is_generated());
}

#[test]
fn real_prey_abundance_hurries_the_hunters() {
    // Food web: prey actually out tonight
    // (bandicoots, bilbies) is fed in by the
    // game tick; abundant prey hurries waiting
    // adults and shows in the HUD, scarce prey
    // leaves the hunters patient.
    let mut engine = hunters();
    for q in &mut engine.population {
        q.bout_timer = 200;
    }
    engine.apply_prey_abundance(3);
    assert_eq!(engine.prey_abundance, 3);
    assert!(
        engine.population.iter().all(|q| q.bout_timer == 200),
        "scarce prey must not hurry anyone"
    );
    engine.apply_prey_abundance(11);
    assert_eq!(engine.prey_abundance, 11);
    assert!(
        engine
            .population
            .iter()
            .filter(|q| q.stage == QuollStage::Adult)
            .all(|q| q.bout_timer <= 30),
        "abundant prey hurries adult hunters"
    );
    assert!(
        engine.hud_label().contains("prey 11 out"),
        "hud {:?}",
        engine.hud_label()
    );
}
