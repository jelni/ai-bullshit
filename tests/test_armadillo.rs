//! Armadillo Engine tests: habitat, nocturnal
//! activity, lifecycle, quadruplet pups by the
//! burrow, roll, forage-digging and burrow
//! mouths, leap-then-roll defence (grace
//! window, crowding resets the unroll timer,
//! startle cooldown), respect payout and
//! anti-farm gates, escort, frost torpor with
//! long recovery, tracks, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, ArmadilloEngine,
    ArmadilloEvent, ArmadilloFields, ArmadilloSpecies,
    ArmadilloStage, SunPhase, Theme, armadillo_activity_permille,
    armadillo_habitat_strength, ARMADILLO_ROLL_MIN,
    ARMADILLO_TRACK_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Night woods: a pond in the west with a
/// shallow rim, dense flora everywhere else.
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
                    0..=6 => 3,
                    7 => 1,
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

    fn view(&self) -> ArmadilloFields<'_> {
        ArmadilloFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> ArmadilloEngine {
    let mut engine = ArmadilloEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// One staged adult, no founders: `add` marks
/// the engine generated, so the board stays
/// controlled.
fn lone_adult() -> ArmadilloEngine {
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        ArmadilloSpecies::NineBanded,
        ArmadilloStage::Adult,
    );
    engine
}

fn run(
    engine: &mut ArmadilloEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<ArmadilloEvent> {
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

fn adult_pos(engine: &ArmadilloEngine) -> Point {
    engine
        .population
        .iter()
        .find(|o| o.stage == ArmadilloStage::Adult)
        .map(|o| o.pos)
        .unwrap_or(pt(20, 10))
}

/// Sprint at the adult until it leaps, then
/// keep crowding through the grace window
/// until it rolls shut.
fn startle(engine: &mut ArmadilloEngine, fields: &Fields) {
    for _ in 0..40 {
        let pos = adult_pos(engine);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.rolled_count > 0 {
            break;
        }
    }
    assert!(engine.rolled_count > 0, "adult rolled shut");
}

/// Wait quietly four cells east of the rolled
/// adult until it unrolls.
fn respect_until_unroll(
    engine: &mut ArmadilloEngine,
    fields: &Fields,
) -> Vec<ArmadilloEvent> {
    let mut events = Vec::new();
    for _ in 0..600 {
        let target = engine
            .population
            .iter()
            .find(|o| o.rolled > 0)
            .map(|o| pt(o.pos.x.saturating_add(4).min(38), o.pos.y))
            .unwrap_or(pt(39, 19));
        events.extend(engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        ));
        if engine.rolled_count == 0 {
            break;
        }
    }
    events
}

#[test]
fn habitat_rewards_moist_cover_and_rejects_water_flame() {
    assert!(armadillo_habitat_strength(0, 7, 6, 0) >= 5);
    assert!(
        armadillo_habitat_strength(1, 7, 6, 0)
            < armadillo_habitat_strength(0, 7, 6, 0)
    );
    assert_eq!(armadillo_habitat_strength(3, 7, 6, 0), 0);
    assert_eq!(armadillo_habitat_strength(0, 7, 6, 2), 0);
    assert!(armadillo_habitat_strength(0, 0, 0, 0) <= 1);
    // Moist soil matters as much as cover:
    // dry dense cover and bare wet ground both
    // score middling, neither is home.
    assert!(armadillo_habitat_strength(0, 0, 6, 0) <= 3);
    assert!(armadillo_habitat_strength(0, 7, 0, 0) <= 3);
    assert!(
        armadillo_habitat_strength(0, 7, 6, 0)
            > armadillo_habitat_strength(0, 0, 6, 0)
    );
}

#[test]
fn activity_is_nocturnal_and_torpor_in_frost() {
    assert_eq!(
        armadillo_activity_permille(SunPhase::Night, Front::LeafFall),
        1_000
    );
    assert!(
        armadillo_activity_permille(SunPhase::Night, Front::LeafFall)
            > armadillo_activity_permille(
                SunPhase::Dusk,
                Front::LeafFall
            )
    );
    assert!(
        armadillo_activity_permille(SunPhase::Dawn, Front::LeafFall)
            > armadillo_activity_permille(
                SunPhase::Day,
                Front::LeafFall
            )
    );
    assert_eq!(
        armadillo_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
}

#[test]
fn species_are_five_with_rare_pink_fairy_worth_most() {
    assert_eq!(ArmadilloSpecies::ALL.len(), 5);
    assert!(
        ArmadilloSpecies::PinkFairy.respect_points()
            > ArmadilloSpecies::NineBanded.respect_points()
    );
    assert!(
        ArmadilloSpecies::PinkFairy
            .name()
            .contains("pink fairy")
    );
    // The PinkFairy is the rarest roll.
    let rare = (0..200u64)
        .filter(|&r| {
            ArmadilloSpecies::from_roll(r)
                == ArmadilloSpecies::PinkFairy
        })
        .count();
    let common = (0..200u64)
        .filter(|&r| {
            ArmadilloSpecies::from_roll(r)
                == ArmadilloSpecies::NineBanded
        })
        .count();
    assert!(rare < common);
}

#[test]
fn founders_seed_every_stage_and_form_a_roll() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.rolls > 0);
    assert!(engine.peak_foraging >= ARMADILLO_ROLL_MIN - 1);
}

#[test]
fn lifecycle_matures_and_witness_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    engine.add(
        pt(20, 10),
        ArmadilloSpecies::PinkFairy,
        ArmadilloStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|o| o.species == ArmadilloSpecies::PinkFairy)
            .map(|o| o.pos)
            .unwrap_or(pt(21, 10));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    assert!(engine.matured > 0);
    assert!(engine.witnessed > 0);
}

#[test]
fn pup_stays_by_the_burrow() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(30, 15),
        ArmadilloSpecies::NineBanded,
        ArmadilloStage::Adult,
    );
    engine.add(
        pt(10, 5),
        ArmadilloSpecies::NineBanded,
        ArmadilloStage::Pup,
    );
    // It shuffles back toward its mother rather
    // than ranging: distance closes every step.
    let before = 30u32 - 10 + (15 - 5);
    run(
        &mut engine,
        30,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let pup = engine
        .population
        .iter()
        .find(|o| o.stage == ArmadilloStage::Pup)
        .expect("a pup");
    let adult = adult_pos(&engine);
    let dist = u32::from(pup.pos.x.abs_diff(adult.x))
        + u32::from(pup.pos.y.abs_diff(adult.y));
    assert!(dist < before, "pup returned toward mother");
    assert_ne!(
        pup.pos, adult,
        "pups stay near, not on, the mother"
    );
}

#[test]
fn sprinting_close_leaps_straight_up() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    // Sprint two cells east of the adult: it
    // leaps straight up instead of fleeing —
    // same cell, airborne.
    let events = run(
        &mut engine,
        1,
        pt(22, 10),
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.leaping_count > 0);
    assert_eq!(engine.rolled_count, 0);
    assert!(engine.leaps > 0);
    assert!(engine.startled > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ArmadilloEvent::Leap { .. }))
    );
    let adult = &engine.population[0];
    assert!(adult.leaping > 0, "hanging in the leap");
    assert_eq!(adult.pos, pt(20, 10), "straight up, not away");
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('⇈'));
    // Back off inside the grace window and it
    // lands and shuffles on, never rolling.
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(engine.leaping_count, 0);
    assert_eq!(engine.rolls_closed, 0);
    assert_eq!(engine.respects, 0);
}

#[test]
fn quiet_approach_at_two_cells_does_not_leap_but_crowding_does() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    for _ in 0..20 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pt(pos.x.saturating_add(2).min(38), pos.y),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.leaping_count, 0);
    assert_eq!(engine.leaps, 0);
    // Crowding it, even quietly, makes it leap.
    let pos = adult_pos(&engine);
    engine.on_tick(
        pos,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields.view(),
    );
    assert!(engine.leaping_count > 0);
}

#[test]
fn crowding_through_the_grace_window_rolls_shut() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    // Leap first.
    let pos = adult_pos(&engine);
    engine.on_tick(
        pos,
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields.view(),
    );
    assert!(engine.leaping_count > 0);
    // A brief crowd inside the grace window
    // rolls nothing yet.
    for _ in 0..5 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.rolls_closed, 0);
    // Keep crowding through the window: it
    // lands rolled into a closed ball.
    let mut events = Vec::new();
    for _ in 0..60 {
        let pos = adult_pos(&engine);
        events.extend(engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        ));
        if engine.rolls_closed > 0 {
            break;
        }
    }
    assert_eq!(engine.rolls_closed, 1);
    assert!(engine.rolled_count > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ArmadilloEvent::Rolled { .. }))
    );
    // Crowding keeps it shut: the unroll timer
    // resets, so it is still rolled long past
    // one roll duration of crowding.
    for _ in 0..200 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert!(engine.rolled_count > 0, "crowding resets unroll");
    assert_eq!(engine.respects, 0);
}

#[test]
fn respect_pays_when_it_unrolls() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    let events = respect_until_unroll(&mut engine, &fields);
    assert_eq!(engine.rolled_count, 0);
    assert_eq!(engine.unrollings, 1);
    assert_eq!(engine.respects, 1);
    assert!(engine.respect_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        ArmadilloEvent::Respect { points, .. } if *points > 0
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        ArmadilloEvent::Unrolled { points, .. } if *points > 0
    )));
}

#[test]
fn sprinting_through_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    // Build some respect, then sprint through it.
    let pos = adult_pos(&engine);
    run(
        &mut engine,
        40,
        pt(pos.x.saturating_add(4).min(38), pos.y),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.population[0].respect > 0);
    run(
        &mut engine,
        30,
        pos,
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(engine.population[0].respect, 0);
    // Provoked past the grace window it rolls_closed,
    // and no respect is ever paid.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(engine.rolls_closed, 1);
    assert_eq!(engine.respects, 0);
    assert_eq!(engine.respect_points, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_respect() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        ArmadilloSpecies::NineBanded,
        ArmadilloStage::Adult,
    );
    engine.add(
        pt(28, 10),
        ArmadilloSpecies::SixBanded,
        ArmadilloStage::Adult,
    );
    startle(&mut engine, &fields);
    respect_until_unroll(&mut engine, &fields);
    assert_eq!(engine.respects, 1);
    // Immediately leap-and-roll the other adult
    // and keep a full respect: the gate (900
    // ticks) is still shut.
    for _ in 0..60 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == ArmadilloStage::Adult
                    && o.startle_cooldown == 0
                    && o.rolled == 0
            })
            .map(|o| o.pos);
        let Some(target) = target else { break };
        engine.on_tick(
            target,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.rolled_count > 0 {
            break;
        }
    }
    assert!(engine.rolled_count > 0);
    respect_until_unroll(&mut engine, &fields);
    assert_eq!(engine.respects, 1, "one paid respect per gate");
}

#[test]
fn startle_cooldown_before_leaping_again() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    respect_until_unroll(&mut engine, &fields);
    assert_eq!(engine.rolled_count, 0);
    // Sprinting at it now raises nothing: it is
    // still recovering from the startle.
    for _ in 0..10 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.leaping_count, 0);
    assert_eq!(engine.leaps, 1);
    // After the cooldown it can leap again.
    run(
        &mut engine,
        700,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    startle(&mut engine, &fields);
    assert!(engine.rolled_count > 0);
}

#[test]
fn digging_lays_dug_cells_burrow_mouths_and_tracks() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.digs > 0);
    assert!(engine.track_cells > 0);
    // Stand on dug ground.
    let dug_cell = (0..800usize)
        .find(|&idx| engine.dug[idx] >= ARMADILLO_TRACK_MIN)
        .map(|idx| pt((idx % 40) as u16, (idx / 40) as u16))
        .expect("a dug cell");
    run(
        &mut engine,
        5,
        dug_cell,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.dug_ticks > 0);
}

#[test]
fn escort_pays_for_quiet_company() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    let mut events = Vec::new();
    for _ in 0..600 {
        let pos = adult_pos(&engine);
        events.extend(engine.on_tick(
            pt(pos.x.saturating_add(4).min(38), pos.y),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        ));
        if engine.escorts > 0 {
            break;
        }
    }
    assert_eq!(engine.escorts, 1);
    assert!(engine.escort_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        ArmadilloEvent::Escort { points, .. } if *points > 0
    )));
}

#[test]
fn sprinting_company_pays_no_escort() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    // Sprinting alongside at escort distance for
    // far longer than the escort window: company
    // is kept, not passed through.
    for _ in 0..400 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pt(pos.x.saturating_add(4).min(38), pos.y),
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.escorts, 0);
    assert_eq!(engine.escort_points, 0);
    assert_eq!(engine.rolled_count, 0);
}

#[test]
fn midday_sleep_and_frost_torpor() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.foraging > 0);
    run(
        &mut engine,
        10,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert_eq!(engine.foraging, 0);
    // Back out at night, then frost: torpor.
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let events = run(
        &mut engine,
        50,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert!(engine.torpors > 0);
    assert_eq!(engine.display_state(), "torpor");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ArmadilloEvent::Torpor { .. }))
    );
    // Recovery outlasts the frost: poor
    // thermoregulation means a kind night right
    // after still finds them in deep burrows.
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.torpor_recovery > 0);
    assert!(engine.activity < 300);
    assert_eq!(engine.foraging, 0);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        ArmadilloSpecies::NineBanded,
        ArmadilloStage::Adult,
    );
    engine.add(
        pt(16, 10),
        ArmadilloSpecies::SixBanded,
        ArmadilloStage::Juvenile,
    );
    engine.add(
        pt(17, 10),
        ArmadilloSpecies::SouthernThreeBanded,
        ArmadilloStage::Pup,
    );
    engine.add(
        pt(18, 10),
        ArmadilloSpecies::Giant,
        ArmadilloStage::Den,
    );
    // Glyphs before any tick moves them.
    assert_eq!(engine.glyph_at(pt(15, 10)), Some('A'));
    assert_eq!(engine.glyph_at(pt(16, 10)), Some('a'));
    assert_eq!(engine.glyph_at(pt(17, 10)), Some('∴'));
    assert_eq!(engine.glyph_at(pt(18, 10)), Some('⌂'));
    assert!(engine.color_at(pt(15, 10)).is_some());
    assert!(engine.wash_at(pt(15, 10)).is_some());
    assert!(engine.strong_at(pt(15, 10)));
    // A rolled adult shows the closed-ball glyph.
    let mut lone = lone_adult();
    startle(&mut lone, &fields);
    let rolled = lone
        .population
        .iter()
        .find(|o| o.rolled > 0)
        .map(|o| o.pos)
        .expect("a rolled armadillo");
    assert_eq!(lone.glyph_at(rolled), Some('⊚'));
}

#[test]
fn hud_summary_and_rank_report_the_roll() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("armadillo"), "{hud}");
    assert!(hud.contains("adult"), "{hud}");
    assert!(hud.contains("rolled"), "{hud}");
    assert!(hud.contains("digging"), "{hud}");
    assert!(hud.contains("[F1]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("armadillo"), "{}", summary[0]);
    assert!(summary[0].contains(engine.rank()));
}

#[test]
fn deterministic_same_ground_same_roll() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        1_200,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    run(
        &mut b,
        1_200,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.rolls, b.rolls);
    assert_eq!(a.digs, b.digs);
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn save_round_trip_preserves_the_roll() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let json = serde_json::to_string(&engine).expect("serialize");
    let back: ArmadilloEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.digs, engine.digs);
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.hud_label(), engine.hud_label());
    // Old saves without armadillo fields load
    // by default.
    let empty: ArmadilloEngine =
        serde_json::from_str("{}").expect("default load");
    assert!(empty.view);
}

#[test]
fn den_bears_identical_quadruplets() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        ArmadilloSpecies::SixBanded,
        ArmadilloStage::Den,
    );
    // Gestate: the den hatches four identical
    // pups of the same species at the same den.
    for _ in 0..2_000 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.born > 0 {
            break;
        }
    }
    assert_eq!(engine.born, 4, "quadruplets");
    let pups: Vec<_> = engine
        .population
        .iter()
        .filter(|o| o.stage == ArmadilloStage::Pup)
        .collect();
    assert_eq!(pups.len(), 4);
    assert!(
        pups.iter()
            .all(|o| o.species == ArmadilloSpecies::SixBanded)
    );
}

#[test]
fn adult_cap_counted_within_tick() {
    let fields = Fields::new();
    let mut engine = bare();
    // Stage more juveniles than the adult cap,
    // all old enough to mature at once: the cap
    // is counted within the tick, so they do
    // not mature en masse past it.
    for i in 0..12u16 {
        engine.add(
            pt(10 + i, 5),
            ArmadilloSpecies::NineBanded,
            ArmadilloStage::Juvenile,
        );
    }
    for o in &mut engine.population {
        o.age = 10_000;
    }
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(
        engine.adults
            <= u32::try_from(
                snake_game::game::ARMADILLO_ADULT_CAP
            )
            .unwrap_or(0),
        "adults {} past cap",
        engine.adults
    );
    assert!(engine.adults > 0);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(ArmadilloEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!ArmadilloEngine::mode_supported(GameMode::Campaign));
    assert!(!ArmadilloEngine::mode_supported(GameMode::Maze));
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_armadillo();
    }
    assert!(game.armadillo.is_generated());
    let view = game.armadillo.view;
    assert_eq!(game.toggle_armadillo_view(), !view);
    assert_eq!(game.toggle_armadillo_view(), view);
    assert!(game.armadillo.hud_label().contains("adult"));
}
