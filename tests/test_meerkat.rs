//! Meerkat Engine tests: dry-ground habitat,
//! dawn sunning and night underground, the
//! sentinel rotation (coverage, relief, the
//! well-fed volunteer), babysitter rotation,
//! typed alarm calls (aerial freeze vs
//! terrestrial bolt), witness-the-watch
//! (witness pays, crowding alarms and pays
//! nothing, anti-farm gate), grub patches
//! that thin and recover, teaching, heat
//! siesta and frost huddle, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState,
    MEERKAT_JUVENILE_TICKS, MEERKAT_PUP_TICKS, MeerkatAlarm,
    MeerkatBehavior, MeerkatCoat, MeerkatEngine, MeerkatEvent,
    MeerkatFields, MeerkatStage, SunPhase, Theme,
    meerkat_activity_permille, meerkat_alarm,
    meerkat_habitat_strength, meerkat_sentinel_target,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Dry open ground everywhere.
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
            density: vec![3; 40 * 20],
            moisture: vec![1; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> MeerkatFields<'_> {
        MeerkatFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> MeerkatEngine {
    let mut engine = MeerkatEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// Six adults, two juveniles, two pups around
/// a burrow with mounds, bolt-holes, and grub
/// patches: a mob already able to keep watch.
fn mob() -> MeerkatEngine {
    let mut engine = bare();
    let adults = [
        pt(20, 10),
        pt(21, 10),
        pt(20, 11),
        pt(21, 11),
        pt(19, 10),
        pt(22, 10),
    ];
    for (i, pos) in adults.into_iter().enumerate() {
        engine.add_ranked(
            pos,
            MeerkatCoat::Sandy,
            MeerkatStage::Adult,
            i % 3 == 2,
            9 - u8::try_from(i).unwrap_or(0),
        );
        engine.add_grub(pos, 9);
    }
    engine.add(pt(20, 9), MeerkatCoat::Pale, MeerkatStage::Juvenile);
    engine.add(pt(21, 9), MeerkatCoat::Pale, MeerkatStage::Juvenile);
    engine.add_grub(pt(20, 9), 9);
    engine.add_grub(pt(21, 9), 9);
    engine.add(pt(20, 12), MeerkatCoat::Sandy, MeerkatStage::Pup);
    engine.add(pt(21, 12), MeerkatCoat::Sandy, MeerkatStage::Pup);
    engine.add_mound(pt(18, 8), 9);
    engine.add_mound(pt(23, 12), 9);
    engine.add_bolt_hole(pt(19, 12), 9);
    engine.add_bolt_hole(pt(22, 8), 9);
    engine
}

fn run(
    engine: &mut MeerkatEngine,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    ticks: u32,
) -> Vec<MeerkatEvent> {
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

#[test]
fn habitat_is_dry_open_ground() {
    assert!(meerkat_habitat_strength(0, 1, 3, 0) >= 6);
    assert_eq!(meerkat_habitat_strength(3, 1, 3, 0), 0);
    assert_eq!(meerkat_habitat_strength(0, 1, 3, 2), 0);
    assert!(
        meerkat_habitat_strength(0, 0, 3, 0)
            > meerkat_habitat_strength(0, 9, 3, 0)
    );
    assert!(meerkat_habitat_strength(1, 1, 3, 0) < 4);
}

#[test]
fn activity_is_diurnal_and_frost_shuts_down() {
    assert_eq!(
        meerkat_activity_permille(SunPhase::Dawn, Front::Clear),
        1_000
    );
    assert_eq!(
        meerkat_activity_permille(SunPhase::Night, Front::Clear),
        0
    );
    assert_eq!(
        meerkat_activity_permille(SunPhase::Day, Front::Frost),
        0
    );
    assert!(
        meerkat_activity_permille(SunPhase::Day, Front::Clear)
            > meerkat_activity_permille(
                SunPhase::Dusk,
                Front::Clear
            )
    );
}

#[test]
fn alarm_calls_are_typed() {
    assert_eq!(
        meerkat_alarm(4, true),
        Some(MeerkatAlarm::Aerial)
    );
    assert_eq!(
        meerkat_alarm(1, false),
        Some(MeerkatAlarm::Terrestrial)
    );
    assert_eq!(meerkat_alarm(5, false), None);
    assert_eq!(meerkat_alarm(6, true), None);
    assert!(
        MeerkatAlarm::Aerial.underground_ticks()
            > MeerkatAlarm::Terrestrial.underground_ticks()
    );
}

#[test]
fn sentinel_target_scales_with_adults() {
    assert_eq!(meerkat_sentinel_target(0), 0);
    assert_eq!(meerkat_sentinel_target(3), 1);
    assert_eq!(meerkat_sentinel_target(6), 2);
    assert_eq!(meerkat_sentinel_target(12), 3);
    assert_eq!(meerkat_sentinel_target(40), 3);
}

#[test]
fn coats_roll_rare_to_common() {
    assert_eq!(MeerkatCoat::from_roll(0), MeerkatCoat::Golden);
    assert_eq!(MeerkatCoat::from_roll(19), MeerkatCoat::Sandy);
    assert!(
        MeerkatCoat::Golden.watch_points()
            > MeerkatCoat::Sandy.watch_points()
    );
    assert_eq!(MeerkatCoat::ALL.len(), 5);
}

#[test]
fn founders_seed_a_mob_under_watch() {
    let mut engine = bare();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        60,
    );
    assert!(engine.adults >= 5, "adults={}", engine.adults);
    assert!(engine.mound_cells > 0);
    assert!(engine.bolt_hole_cells > 0);
    assert!(
        engine.sentinel_count >= 1,
        "sentinels={}",
        engine.sentinel_count
    );
    assert_eq!(engine.coverage, 1_000);
    assert!(engine.babysitting_count >= 1);
    assert!(engine.foraging_count >= 3);
}

#[test]
fn dawn_is_for_sunning() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        30,
    );
    assert!(
        engine.sunning_count >= 3,
        "sunning={}",
        engine.sunning_count
    );
    assert!(engine.sentinel_count >= 1);
}

#[test]
fn night_is_underground() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Clear,
        30,
    );
    assert_eq!(engine.activity, 0);
    assert_eq!(engine.out_count, 0);
    assert_eq!(
        engine.display_state(),
        "underground for the night"
    );
}

#[test]
fn sentinel_relief_rotates_the_watch() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        500,
    );
    assert!(engine.reliefs >= 1, "reliefs={}", engine.reliefs);
    assert!(events
        .iter()
        .any(|e| matches!(e, MeerkatEvent::Relief { .. })));
    // More than one adult has stood watch.
    let served = engine
        .population
        .iter()
        .filter(|s| s.sentinel_total > 0)
        .count();
    assert!(served >= 3, "served={served}");
    assert_eq!(engine.coverage, 1_000);
}

#[test]
fn babysitting_rotates_to_least_served() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        700,
    );
    let sitters = engine
        .population
        .iter()
        .filter(|s| s.babysit_total > 0)
        .count();
    assert!(sitters >= 2, "sitters={sitters}");
    assert!(engine.babysit_ticks > 0);
}

#[test]
fn witness_the_watch_pays() {
    let mut engine = mob();
    // Five cells from the centroid, quiet.
    let events = run(
        &mut engine,
        pt(15, 10),
        false,
        SunPhase::Day,
        Front::Clear,
        120,
    );
    assert!(
        engine.witnessed_watches >= 1,
        "witnessed={} watches={} settle={} sentinels={} foragers={} out={}",
        engine.witnessed_watches,
        engine.watches,
        engine.settle_ticks,
        engine.sentinel_count,
        engine.foraging_count,
        engine.out_count
    );
    assert!(engine.watch_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        MeerkatEvent::WatchWitnessed { .. }
    )));
}

#[test]
fn crowding_calls_terrestrial_and_pays_nothing() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        10,
    );
    let events = run(
        &mut engine,
        pt(19, 10),
        false,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    assert!(events.iter().any(|e| matches!(
        e,
        MeerkatEvent::Alarm {
            kind: MeerkatAlarm::Terrestrial,
            ..
        }
    )));
    assert_eq!(engine.terrestrial_alarms, 1);
    assert_eq!(engine.witnessed_watches, 0);
    assert_eq!(engine.watch_points, 0);
}

#[test]
fn sprinting_calls_aerial_freeze_then_bolt() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        10,
    );
    let events = run(
        &mut engine,
        pt(16, 10),
        true,
        SunPhase::Day,
        Front::Clear,
        3,
    );
    assert!(events.iter().any(|e| matches!(
        e,
        MeerkatEvent::Alarm {
            kind: MeerkatAlarm::Aerial,
            ..
        }
    )));
    assert_eq!(engine.aerial_alarms, 1);
    // Frozen first: nobody has bolted yet.
    assert!(engine
        .population
        .iter()
        .any(|s| s.behavior == MeerkatBehavior::Frozen));
    // Then the bolt, then underground, then
    // re-emergence once the long wait ends.
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        400,
    );
    assert!(engine.bolts >= 1);
    assert!(engine.emergences >= 1);
    assert!(engine.out_count >= 5);
}

#[test]
fn teaching_costs_the_teacher_belly() {
    let mut engine = mob();
    for meerkat in &mut engine.population {
        meerkat.belly = 9;
    }
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        10,
    );
    assert!(engine.teachings >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, MeerkatEvent::Teaching { .. })));
}

#[test]
fn grub_patches_thin_under_digging() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        400,
    );
    assert!(engine.digs > 0);
    assert!(
        engine.grub_thinnings >= 1,
        "thinnings={}",
        engine.grub_thinnings
    );
}

#[test]
fn heat_sends_the_mob_under_for_siesta() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Heatwave,
        30,
    );
    assert!(engine.heat_retreat);
    assert!(engine.siestas >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, MeerkatEvent::Siesta { .. })));
    assert_eq!(engine.display_state(), "siesta underground");
}

#[test]
fn frost_huddles_with_long_recovery() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        10,
    );
    assert!(engine.huddles >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, MeerkatEvent::Huddle { .. })));
    assert!(engine.huddle_recovery > 0);
}

#[test]
fn lifecycle_matures_pups_and_juveniles() {
    let mut engine = mob();
    for meerkat in &mut engine.population {
        match meerkat.stage {
            MeerkatStage::Pup => {
                meerkat.age = MEERKAT_PUP_TICKS - 1;
            },
            MeerkatStage::Juvenile => {
                meerkat.age = MEERKAT_JUVENILE_TICKS - 1;
            },
            MeerkatStage::Adult => {},
        }
    }
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    assert!(engine.matured >= 2);
    assert!(events
        .iter()
        .any(|e| matches!(e, MeerkatEvent::Matured { .. })));
}

#[test]
fn glyphs_hud_rank_and_summary_read() {
    let mut engine = mob();
    run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        30,
    );
    // A sentinel stands somewhere with the
    // sentinel glyph; mounds read as mounds.
    let sentinel = engine
        .population
        .iter()
        .find(|s| s.behavior == MeerkatBehavior::Sentinel)
        .expect("a sentinel stands");
    assert_eq!(engine.glyph_at(sentinel.pos), Some('▲'));
    assert!(engine.hud_label().contains("[F17]"));
    assert!(engine.hud_label().contains("coverage"));
    assert!(engine.summary_lines()[0].contains("meerkat:"));
    assert_ne!(engine.rank(), "");
    assert!(engine.color_at(sentinel.pos).is_some());
    assert!(engine.wash_at(sentinel.pos).is_some());
    assert!(engine.strong_at(sentinel.pos));
}

#[test]
fn same_dawn_same_mob_determinism() {
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        400,
    );
    run(
        &mut b,
        pt(39, 19),
        false,
        SunPhase::Dawn,
        Front::Clear,
        400,
    );
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.out_count, b.out_count);
    assert_eq!(a.sentinel_count, b.sentinel_count);
    assert_eq!(a.reliefs, b.reliefs);
    assert_eq!(a.centroid, b.centroid);
}

#[test]
fn gathering_announces_the_mob_out() {
    let mut engine = mob();
    let events = run(
        &mut engine,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        30,
    );
    assert!(engine.gatherings >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, MeerkatEvent::Gathering { .. })));
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(MeerkatEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!MeerkatEngine::mode_supported(
        GameMode::Campaign
    ));
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.state = GameState::Playing;
    let before = game.meerkat.view;
    assert_eq!(game.toggle_meerkat_view(), !before);
    assert_eq!(game.toggle_meerkat_view(), before);
    for _ in 0..30 {
        game.update_meerkat();
    }
    assert!(game.meerkat.is_generated());
}
