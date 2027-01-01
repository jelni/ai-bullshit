//! Numbat Engine tests: dry-woodland
//! habitat, diurnal activity following the
//! termites (surface activity rises by day,
//! sinks at night/frost/midday heat), mound
//! call, digging a sealed mound open then
//! tongue-licking with one feeder per mound
//! and waiters at spacing, breaches resealing
//! and mounds regrowing, fat banking, night
//! sheltering in hollow logs (vanished), cold
//! basking before foraging, midday log shade,
//! the alarm dash (crowding pays nothing,
//! re-emerge resumes), witness-the-licking
//! (pays, anti-farm gate), clinging joeys
//! inheriting stripes, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    NUMBAT_BREACH_OPEN, NUMBAT_JOEY_TICKS,
    NUMBAT_JUVENILE_TICKS, NUMBAT_WARMTH_MIN, NumbatBehavior,
    NumbatCoat, NumbatEngine, NumbatEvent, NumbatFields,
    NumbatStage, SunPhase, Theme, numbat_activity_permille,
    numbat_alarm, numbat_cooling_rate, numbat_habitat_strength,
    numbat_mound_call, numbat_termite_target,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Dry open woodland everywhere.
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
            density: vec![4; 40 * 20],
            moisture: vec![1; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> NumbatFields<'_> {
        NumbatFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> NumbatEngine {
    let mut engine = NumbatEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults around an active mound (the
/// rank-9 leader a white rump stripe), three
/// more rich mounds, home logs under the
/// first three adults, two young-at-foot,
/// two clinging joeys: a drove ready to dig.
fn drove() -> NumbatEngine {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 9);
    engine.add_termite_activity(pt(20, 10), 8);
    for site in [pt(24, 10), pt(16, 10), pt(20, 14)] {
        engine.add_mound(site, 8);
        engine.add_termite_activity(site, 7);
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
            NumbatCoat::WhiteRumpStripe
        } else {
            NumbatCoat::ChestnutStripe
        };
        engine.add_ranked(
            pos,
            coat,
            NumbatStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        if i < 3 {
            engine.add_home_log(pos, 8);
        } else {
            engine.add_log(pos, 6);
        }
    }
    engine.add(
        pt(19, 11),
        NumbatCoat::RussetStripe,
        NumbatStage::Juvenile,
    );
    engine.add(
        pt(21, 9),
        NumbatCoat::RussetStripe,
        NumbatStage::Juvenile,
    );
    engine.add(
        pt(20, 12),
        NumbatCoat::ChestnutStripe,
        NumbatStage::Joey,
    );
    engine.add(
        pt(19, 12),
        NumbatCoat::ChestnutStripe,
        NumbatStage::Joey,
    );
    engine
}

fn run(
    engine: &mut NumbatEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<NumbatEvent> {
    let fields = Fields::new();
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            &fields.view(),
        ));
    }
    events
}

/// Witness head five cells east of the
/// centroid, following as it drifts.
fn witness_run(engine: &mut NumbatEngine, ticks: u32) {
    let fields = Fields::new();
    for _ in 0..ticks {
        let head = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        );
    }
}

#[test]
fn habitat_is_dry_open_woodland() {
    assert!(numbat_habitat_strength(0, 1, 4, 0) >= 4);
    assert_eq!(numbat_habitat_strength(0, 1, 4, 1), 0);
    assert_eq!(numbat_habitat_strength(2, 1, 4, 0), 0);
    // Wet ground is worse than dry.
    assert!(
        numbat_habitat_strength(0, 8, 4, 0)
            < numbat_habitat_strength(0, 0, 4, 0)
    );
}

#[test]
fn activity_is_day_first_and_frost_basks() {
    let day = numbat_activity_permille(SunPhase::Day, Front::Clear);
    let dawn =
        numbat_activity_permille(SunPhase::Dawn, Front::Clear);
    let dusk =
        numbat_activity_permille(SunPhase::Dusk, Front::Clear);
    let night =
        numbat_activity_permille(SunPhase::Night, Front::Clear);
    assert!(day > dawn && dawn > dusk && dusk > night);
    assert!(night < 300, "night is for hollow logs");
    assert_eq!(
        numbat_activity_permille(SunPhase::Day, Front::Frost),
        0
    );
    assert!(numbat_cooling_rate() > 0);
}

#[test]
fn termites_keep_the_hours() {
    assert_eq!(
        numbat_termite_target(SunPhase::Day, Front::Clear),
        8
    );
    assert!(
        numbat_termite_target(SunPhase::Night, Front::Clear)
            < numbat_termite_target(SunPhase::Dawn, Front::Clear)
    );
    // Midday heat and frost drive the colony
    // deep.
    assert!(
        numbat_termite_target(SunPhase::Day, Front::Heatwave)
            < numbat_termite_target(SunPhase::Day, Front::Clear)
    );
    assert_eq!(
        numbat_termite_target(SunPhase::Day, Front::Frost),
        1
    );
}

#[test]
fn active_mound_out_calls_a_rich_quiet_one() {
    // Activity dominates: a modest active
    // mound further off beats a rich quiet one
    // underfoot.
    assert!(numbat_mound_call(4, 8, 6) > numbat_mound_call(9, 1, 0));
    assert!(numbat_mound_call(9, 8, 0) > numbat_mound_call(9, 8, 5));
}

#[test]
fn alarm_rules_crowding_and_sprinting() {
    assert!(numbat_alarm(2, false));
    assert!(numbat_alarm(5, true));
    assert!(!numbat_alarm(3, false));
    assert!(!numbat_alarm(6, true));
}

#[test]
fn founders_seed_a_drove_with_mounds_and_logs() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        20,
    );
    assert!(engine.adults >= 5, "adults={}", engine.adults);
    assert!(engine.joeys >= 1);
    assert!(engine.clinging_count >= 1);
    assert!(engine.mound_cells >= 3);
    assert!(engine.home_logs >= 1);
    assert!(engine.open_logs >= 3);
    assert!(engine.out_count >= 3);
}

#[test]
fn scent_plume_spreads_from_active_mounds() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    assert!(engine.scent_cells > 0);
    assert!(engine.scent_at(pt(20, 10)) >= 3);
}

#[test]
fn termite_activity_follows_the_sky() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 9);
    engine.add_termite_activity(pt(20, 10), 8);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        300,
    );
    assert!(
        engine.termite_activity_at(pt(20, 10)) <= 2,
        "night activity={}",
        engine.termite_activity_at(pt(20, 10))
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        300,
    );
    assert!(
        engine.termite_activity_at(pt(20, 10)) >= 6,
        "day activity={}",
        engine.termite_activity_at(pt(20, 10))
    );
}

#[test]
fn digging_opens_the_breach_then_licking() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 9);
    engine.add_termite_activity(pt(20, 10), 8);
    engine.add_home_log(pt(18, 10), 8);
    engine.add(
        pt(19, 10),
        NumbatCoat::ChestnutStripe,
        NumbatStage::Adult,
    );
    let events = run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        300,
    );
    assert!(engine.dig_bouts >= 1);
    assert!(engine.breaches_opened >= 1);
    assert!(engine.breach_at(pt(20, 10)) >= NUMBAT_BREACH_OPEN);
    assert!(engine.licks_taken > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        NumbatEvent::DiggingStarted { .. }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        NumbatEvent::MoundBreached { .. }
    )));
}

#[test]
fn one_feeder_per_mound_and_waiters_keep_spacing() {
    let mut engine = drove();
    let fields = Fields::new();
    let mut saw_waiting = false;
    for _ in 0..900 {
        engine.on_tick(
            pt(0, 0),
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        );
        // Invariant: at most one digger/licker
        // per mound at any tick.
        let mut worked: Vec<Point> = Vec::new();
        for d in &engine.population {
            if matches!(
                d.behavior,
                NumbatBehavior::Digging | NumbatBehavior::Licking
            ) {
                assert!(
                    !worked.contains(&d.target),
                    "two feeders on {:?}",
                    d.target
                );
                worked.push(d.target);
            }
            if d.behavior == NumbatBehavior::Waiting {
                saw_waiting = true;
            }
        }
    }
    assert!(engine.dig_bouts >= 1);
    assert!(engine.lick_bouts >= 1);
    assert!(saw_waiting || engine.listens > 0);
}

#[test]
fn licking_hollows_a_mound_and_it_regrows() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 3);
    engine.add_termite_activity(pt(20, 10), 8);
    engine.add_breach(pt(20, 10), 9);
    engine.add_home_log(pt(18, 10), 8);
    engine.add(
        pt(19, 10),
        NumbatCoat::ChestnutStripe,
        NumbatStage::Adult,
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        400,
    );
    assert!(
        engine.mounds_hollowed >= 1 || engine.mound_at(pt(20, 10)) < 3,
        "stock={} hollowed={}",
        engine.mound_at(pt(20, 10)),
        engine.mounds_hollowed
    );
}

#[test]
fn breach_reseals_and_sealed_mound_regrows() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 3);
    engine.add_termite_activity(pt(20, 10), 8);
    engine.add_breach(pt(20, 10), 9);
    // Nobody working it: the colony repairs
    // the wall and the stock regrows.
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        1_200,
    );
    assert!(
        engine.breach_at(pt(20, 10)) < NUMBAT_BREACH_OPEN,
        "breach={}",
        engine.breach_at(pt(20, 10))
    );
    assert!(engine.mound_at(pt(20, 10)) > 3);
}

#[test]
fn hollowed_mound_comes_back() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 0);
    engine.add_breach(pt(20, 10), 6);
    engine.add_termite_activity(pt(20, 10), 0);
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        900,
    );
    assert!(engine.mounds_regrown >= 1);
    assert!(engine.mound_at(pt(20, 10)) >= 2);
}

#[test]
fn tracking_reaches_the_mound() {
    let mut engine = bare();
    engine.add_mound(pt(26, 10), 9);
    engine.add_termite_activity(pt(26, 10), 8);
    engine.add_home_log(pt(14, 10), 8);
    engine.add(
        pt(14, 10),
        NumbatCoat::RussetStripe,
        NumbatStage::Adult,
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        600,
    );
    assert!(engine.tracking_ticks > 0);
    assert!(engine.dig_bouts >= 1 || engine.licks_taken > 0);
}

#[test]
fn fat_banks_when_belly_is_full() {
    let mut engine = bare();
    engine.add_mound(pt(20, 10), 9);
    engine.add_termite_activity(pt(20, 10), 8);
    engine.add_breach(pt(20, 10), 9);
    engine.add_home_log(pt(18, 10), 8);
    engine.add(
        pt(19, 10),
        NumbatCoat::ChestnutStripe,
        NumbatStage::Adult,
    );
    engine.population[0].belly = 9;
    engine.population[0].fat_reserve = 0;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        300,
    );
    assert!(
        engine.fat_stored > 0 || engine.population[0].fat_reserve > 0,
        "fat_stored={}",
        engine.fat_stored
    );
}

#[test]
fn night_sheltering_vanishes_and_day_wakes() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        100,
    );
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    assert!(
        engine.sheltering_count >= 5,
        "sheltering={}",
        engine.sheltering_count
    );
    assert_eq!(engine.out_count, 0);
    // Sheltering numbats are vanished from
    // the renderers.
    for d in &engine.population {
        if d.behavior == NumbatBehavior::Sheltering {
            assert!(engine.at(d.pos).is_none_or(|shown| {
                shown.behavior != NumbatBehavior::Sheltering
            }));
        }
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        600,
    );
    assert!(engine.out_count >= 3, "out={}", engine.out_count);
}

#[test]
fn cold_numbat_basks_before_foraging() {
    let mut engine = drove();
    for d in &mut engine.population {
        d.warmth = NUMBAT_WARMTH_MIN - 15;
    }
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Dawn,
        Front::Clear,
        10,
    );
    assert!(
        engine.basking_count >= 5,
        "basking={}",
        engine.basking_count
    );
    assert_eq!(engine.digging_count, 0);
    assert_eq!(engine.licking_count, 0);
    // Basking warms: eventually foraging
    // resumes.
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        900,
    );
    assert!(engine.mean_warmth >= NUMBAT_WARMTH_MIN);
    assert!(engine.dig_bouts >= 1 || engine.lick_bouts >= 1);
}

#[test]
fn joeys_cling_to_mother() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        50,
    );
    assert!(engine.clinging_count >= 1);
    assert!(engine.clinging_ticks > 0);
    // Clinging joeys are not drawn separately.
    for d in &engine.population {
        if d.stage == NumbatStage::Joey {
            assert_eq!(d.behavior, NumbatBehavior::Clinging);
        }
    }
}

#[test]
fn witness_the_licking_pays() {
    let mut engine = drove();
    witness_run(&mut engine, 1_500);
    assert!(
        engine.witnessed_bouts >= 1,
        "bouts={} witnessed={} confidence={}",
        engine.lick_bouts,
        engine.witnessed_bouts,
        engine.confidence
    );
    assert!(engine.bout_points > 0);
}

#[test]
fn crowding_dashes_to_logs_and_pays_nothing() {
    let mut engine = drove();
    witness_run(&mut engine, 600);
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Day,
        Front::Clear,
        40,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.dashes >= 3);
    assert!(engine.joey_hides >= 1);
    assert_eq!(engine.bout_points, points_before);
    // Then calm: re-emergence and resumption.
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        900,
    );
    assert!(engine.reemergences >= 1);
    assert!(engine.out_count >= 3);
}

#[test]
fn sprinting_past_dashes_the_drove() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        50,
    );
    let near = Point {
        x: (engine.centroid.x + 4).min(38),
        y: engine.centroid.y,
    };
    run(
        &mut engine,
        near,
        true,
        SunPhase::Day,
        Front::Clear,
        10,
    );
    assert!(engine.alarms >= 1);
    assert!(engine.dashing_count + engine.sheltering_count >= 3);
}

#[test]
fn paid_gate_blocks_farming() {
    let mut engine = drove();
    witness_run(&mut engine, 400);
    // One paid witnessing per 900 ticks: in
    // 400 ticks at most one can pay, however
    // many bouts finish.
    assert!(engine.witnessed_bouts <= 1);
    if engine.lick_bouts >= 2 {
        assert_eq!(engine.witnessed_bouts, 1);
    }
}

#[test]
fn heat_sends_the_drove_to_log_shade() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Heatwave,
        400,
    );
    assert!(engine.shade_sessions >= 1);
    assert!(
        engine.shade_count >= 3,
        "shade={}",
        engine.shade_count
    );
    assert_eq!(engine.licking_count, 0);
}

#[test]
fn frost_bask_recovery_outlasts_the_front() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Dawn,
        Front::Frost,
        100,
    );
    assert!(engine.bask_sessions >= 1);
    assert!(engine.basking_count >= 3);
    assert!(engine.cold_recovery > 0);
}

#[test]
fn lifecycle_comes_to_foot_and_matures_inheriting_stripes() {
    let mut engine = drove();
    // Age a joey to the edge of coming to
    // foot; stripes and rank were inherited
    // at birth and stay.
    let joey = engine
        .population
        .iter_mut()
        .find(|d| d.stage == NumbatStage::Joey)
        .expect("a joey");
    joey.age = NUMBAT_JOEY_TICKS - 1;
    let coat = joey.coat;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    assert!(engine.emergences >= 1);
    assert!(engine.population.iter().any(|d| {
        d.stage == NumbatStage::Juvenile && d.coat == coat
    }));
    let juvenile = engine
        .population
        .iter_mut()
        .find(|d| d.stage == NumbatStage::Juvenile)
        .expect("a juvenile");
    juvenile.age = NUMBAT_JUVENILE_TICKS - 1;
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    assert!(engine.matured >= 1);
}

#[test]
fn determinism_same_day_same_drove() {
    let mut a = bare();
    let mut b = bare();
    for engine in [&mut a, &mut b] {
        run(
            engine,
            pt(0, 0),
            false,
            SunPhase::Day,
            Front::Clear,
            800,
        );
    }
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.out_count, b.out_count);
    assert_eq!(a.licks_taken, b.licks_taken);
    assert_eq!(a.lick_bouts, b.lick_bouts);
    assert_eq!(a.centroid, b.centroid);
}

#[test]
fn coats_glyphs_hud_rank_and_summary_read() {
    let mut engine = drove();
    run(
        &mut engine,
        pt(0, 0),
        false,
        SunPhase::Day,
        Front::Clear,
        50,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("numbat"), "{hud}");
    assert!(hud.contains("[F25]"), "{hud}");
    assert!(hud.contains("warmth"), "{hud}");
    assert_eq!(bare().rank(), "Log Stranger");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("numbat:"), "{summary}");
    assert!(summary.contains("lick"), "{summary}");
    // Mound and log glyphs read.
    assert!(engine.glyph_at(pt(20, 10)).is_some());
    assert!(
        NumbatCoat::WhiteRumpStripe.bout_points()
            > NumbatCoat::ChestnutStripe.bout_points()
    );
    for coat in NumbatCoat::ALL {
        assert!(coat.name().contains("numbat") || coat.name().contains("stripe"));
    }
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(NumbatEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!NumbatEngine::mode_supported(GameMode::Campaign));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.numbat.view;
    assert_eq!(game.toggle_numbat_view(), !before);
    assert_eq!(game.toggle_numbat_view(), before);
    for _ in 0..30 {
        game.update_numbat();
    }
    assert!(game.numbat.is_generated());
}
