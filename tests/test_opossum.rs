//! Opossum Engine tests: habitat, nocturnal
//! activity, lifecycle, pouch joeys, passel,
//! scavenging, thanatosis (trigger, crowd-extend,
//! sprint-through, revival), vigil payout and
//! anti-farm gate, tail-hanging, torpor, tracks,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, OpossumEngine,
    OpossumEvent, OpossumFields, OpossumSpecies, OpossumStage,
    SunPhase, Theme, opossum_activity_permille,
    opossum_habitat_strength, OPOSSUM_PASSEL_MIN,
    OPOSSUM_TRACK_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A thicket: a pond in the west with a shallow rim,
/// dense flora everywhere else.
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

    fn view(&self) -> OpossumFields<'_> {
        OpossumFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> OpossumEngine {
    let mut engine = OpossumEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// One staged adult, no founders: `add` marks the
/// engine generated, so the board stays controlled.
fn lone_adult() -> OpossumEngine {
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        OpossumSpecies::Virginia,
        OpossumStage::Adult,
    );
    engine
}

fn run(
    engine: &mut OpossumEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<OpossumEvent> {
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

fn adult_pos(engine: &OpossumEngine) -> Point {
    engine
        .population
        .iter()
        .find(|o| o.stage == OpossumStage::Adult)
        .map(|o| o.pos)
        .unwrap_or(pt(20, 10))
}

/// Sprint at the lone adult until it plays dead.
fn startle(engine: &mut OpossumEngine, fields: &Fields) {
    for _ in 0..10 {
        let pos = adult_pos(engine);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.feigning_count > 0 {
            break;
        }
    }
    assert!(engine.feigning_count > 0, "adult played dead");
}

/// Keep vigil four cells east of the playing-dead
/// adult until it revives.
fn vigil_until_revival(
    engine: &mut OpossumEngine,
    fields: &Fields,
) -> Vec<OpossumEvent> {
    let mut events = Vec::new();
    for _ in 0..600 {
        let target = engine
            .population
            .iter()
            .find(|o| o.feigning > 0)
            .map(|o| pt(o.pos.x.saturating_add(4).min(38), o.pos.y))
            .unwrap_or(pt(39, 19));
        events.extend(engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        ));
        if engine.feigning_count == 0 {
            break;
        }
    }
    events
}

#[test]
fn habitat_rewards_dense_flora_and_rejects_water_flame() {
    assert!(opossum_habitat_strength(0, 7, 6, 0) >= 6);
    assert!(
        opossum_habitat_strength(1, 7, 6, 0)
            < opossum_habitat_strength(0, 7, 6, 0)
    );
    assert_eq!(opossum_habitat_strength(3, 7, 6, 0), 0);
    assert_eq!(opossum_habitat_strength(0, 7, 6, 2), 0);
    assert!(opossum_habitat_strength(0, 0, 0, 0) <= 1);
}

#[test]
fn activity_is_nocturnal_and_torpor_in_frost() {
    assert_eq!(
        opossum_activity_permille(SunPhase::Night, Front::LeafFall),
        1_000
    );
    assert!(
        opossum_activity_permille(SunPhase::Night, Front::LeafFall)
            > opossum_activity_permille(
                SunPhase::Dusk,
                Front::LeafFall
            )
    );
    assert!(
        opossum_activity_permille(SunPhase::Dawn, Front::LeafFall)
            > opossum_activity_permille(
                SunPhase::Day,
                Front::LeafFall
            )
    );
    assert_eq!(
        opossum_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
}

#[test]
fn species_are_five_with_rare_yapok_worth_most() {
    assert_eq!(OpossumSpecies::ALL.len(), 5);
    assert!(
        OpossumSpecies::Water.vigil_points()
            > OpossumSpecies::Virginia.vigil_points()
    );
    assert!(OpossumSpecies::Water.name().contains("yapok"));
    // The yapok is the rarest roll.
    let yapoks = (0..200u64)
        .filter(|&r| {
            OpossumSpecies::from_roll(r) == OpossumSpecies::Water
        })
        .count();
    let virginias = (0..200u64)
        .filter(|&r| {
            OpossumSpecies::from_roll(r)
                == OpossumSpecies::Virginia
        })
        .count();
    assert!(yapoks < virginias);
}

#[test]
fn founders_seed_every_stage_and_form_a_passel() {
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
    assert!(engine.foraging + engine.hanging_count > 0);
    assert!(engine.passels > 0);
    assert!(engine.peak_foraging >= OPOSSUM_PASSEL_MIN - 1);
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
        OpossumSpecies::Water,
        OpossumStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|o| o.species == OpossumSpecies::Water)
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
fn joey_rides_in_the_pouch() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(30, 15),
        OpossumSpecies::Virginia,
        OpossumStage::Adult,
    );
    engine.add(
        pt(10, 5),
        OpossumSpecies::Virginia,
        OpossumStage::Joey,
    );
    run(
        &mut engine,
        3,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let joey = engine
        .population
        .iter()
        .find(|o| o.stage == OpossumStage::Joey)
        .expect("a joey");
    let adult = adult_pos(&engine);
    assert_eq!(
        joey.pos, adult,
        "joey position tracks the nearest adult"
    );
}

#[test]
fn sprinting_close_startles_into_thanatosis() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    let events = run(
        &mut engine,
        5,
        pt(20, 10),
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.feigning_count > 0);
    assert!(engine.feigns > 0);
    assert!(engine.startled > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, OpossumEvent::Feign { .. }))
    );
    // Immobile while playing dead.
    let pos = adult_pos(&engine);
    run(
        &mut engine,
        20,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(adult_pos(&engine), pos);
}

#[test]
fn quiet_close_approach_does_not_startle() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    for _ in 0..20 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.feigning_count, 0);
    assert_eq!(engine.feigns, 0);
}

#[test]
fn crowding_extends_the_stupor() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    // Crowd the "corpse" far longer than the feign
    // timer: it stays dead the whole time.
    for _ in 0..400 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert!(engine.feigning_count > 0);
    assert_eq!(engine.revivals, 0);
    // Sprinting nearby (within five) also extends it.
    let pos = adult_pos(&engine);
    run(
        &mut engine,
        200,
        pt(pos.x.saturating_add(4).min(38), pos.y),
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.feigning_count > 0);
    assert_eq!(engine.revivals, 0);
    // But even a crowded opossum eventually gives
    // up the act: the stupor is capped.
    for _ in 0..600 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.revivals > 0 {
            break;
        }
    }
    assert_eq!(engine.revivals, 1);
    assert_eq!(engine.vigils, 0);
}

#[test]
fn vigil_pays_on_revival() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    let events = vigil_until_revival(&mut engine, &fields);
    assert_eq!(engine.feigning_count, 0);
    assert_eq!(engine.revivals, 1);
    assert_eq!(engine.vigils, 1);
    assert!(engine.vigil_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        OpossumEvent::Vigil { points, .. } if *points > 0
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        OpossumEvent::Revived { points, .. } if *points > 0
    )));
}

#[test]
fn sprinting_through_pays_nothing() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    // Build some vigil, then sprint through it.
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
    assert!(engine.population[0].vigil > 0);
    run(
        &mut engine,
        10,
        pos,
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(engine.population[0].vigil, 0);
    // Revival from far away pays no vigil.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(engine.revivals, 1);
    assert_eq!(engine.vigils, 0);
    assert_eq!(engine.vigil_points, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_vigil() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        OpossumSpecies::Virginia,
        OpossumStage::Adult,
    );
    engine.add(
        pt(28, 10),
        OpossumSpecies::Common,
        OpossumStage::Adult,
    );
    startle(&mut engine, &fields);
    vigil_until_revival(&mut engine, &fields);
    assert_eq!(engine.vigils, 1);
    // Immediately startle the other adult and keep a
    // full vigil: the gate (900 ticks) is still shut.
    for _ in 0..20 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == OpossumStage::Adult
                    && o.revive_cooldown == 0
                    && o.feigning == 0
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
        if engine.feigning_count > 0 {
            break;
        }
    }
    assert!(engine.feigning_count > 0);
    vigil_until_revival(&mut engine, &fields);
    assert_eq!(engine.vigils, 1, "one paid vigil per gate");
}

#[test]
fn revived_opossum_cannot_feign_again_immediately() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(engine.revivals, 1);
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
    assert_eq!(engine.feigning_count, 0);
    assert_eq!(engine.feigns, 1);
}

#[test]
fn scavenging_snuffles_and_lays_tracks() {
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
    assert!(engine.snuffles > 0);
    assert!(engine.track_cells > 0);
    // Stand on a fresh tail-drag track.
    let track_cell = (0..800usize)
        .find(|&idx| engine.track[idx] >= OPOSSUM_TRACK_MIN)
        .map(|idx| pt((idx % 40) as u16, (idx / 40) as u16))
        .expect("a fresh track cell");
    run(
        &mut engine,
        5,
        track_cell,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.track_ticks > 0);
}

#[test]
fn tail_hanging_at_night_and_dropped_by_sprinter() {
    let fields = Fields::new();
    let mut engine = bare();
    for _ in 0..5_000 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.hanging_count > 0 {
            break;
        }
    }
    assert!(engine.hangs > 0);
    assert!(engine.hanging_count > 0);
    let hanging = engine
        .population
        .iter()
        .find(|o| o.hanging > 0)
        .map(|o| o.pos)
        .expect("a hanging opossum");
    assert_eq!(engine.glyph_at(hanging), Some('q'));
    engine.on_tick(
        hanging,
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields.view(),
    );
    assert!(engine.drops > 0);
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
            .any(|e| matches!(e, OpossumEvent::Torpor { .. }))
    );
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        OpossumSpecies::Virginia,
        OpossumStage::Adult,
    );
    engine.add(
        pt(16, 10),
        OpossumSpecies::Common,
        OpossumStage::Juvenile,
    );
    engine.add(
        pt(18, 10),
        OpossumSpecies::GrayFourEyed,
        OpossumStage::Den,
    );
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.strong_at(pt(15, 10)) || engine.adults > 0);
    for x in 15..=18u16 {
        let _ = engine.glyph_at(pt(x, 10));
        let _ = engine.color_at(pt(x, 10));
        let _ = engine.wash_at(pt(x, 10));
    }
    // A playing-dead adult shows the tongue-out glyph.
    let mut lone = lone_adult();
    startle(&mut lone, &fields);
    let dead = lone
        .population
        .iter()
        .find(|o| o.feigning > 0)
        .map(|o| o.pos)
        .expect("a playing-dead opossum");
    assert_eq!(lone.glyph_at(dead), Some('x'));
    assert!(lone.scent_cells > 0);
}

#[test]
fn hud_summary_and_rank_report_the_passel() {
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
    assert!(hud.contains("opossum"), "{hud}");
    assert!(hud.contains("adult"), "{hud}");
    assert!(hud.contains("playing dead"), "{hud}");
    assert!(hud.contains("[F10]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("opossum"), "{}", summary[0]);
    assert!(summary[0].contains(engine.rank()));
}

#[test]
fn deterministic_same_thicket_same_passel() {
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
    assert_eq!(a.passels, b.passels);
    assert_eq!(a.snuffles, b.snuffles);
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn save_round_trip_preserves_the_passel() {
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
    let back: OpossumEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.snuffles, engine.snuffles);
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.hud_label(), engine.hud_label());
    // Old saves without opossum fields load by default.
    let empty: OpossumEngine =
        serde_json::from_str("{}").expect("default load");
    assert!(empty.view);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(OpossumEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!OpossumEngine::mode_supported(GameMode::Campaign));
    assert!(!OpossumEngine::mode_supported(GameMode::Maze));
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_opossum();
    }
    assert!(game.opossum.is_generated());
    let view = game.opossum.view;
    assert_eq!(game.toggle_opossum_view(), !view);
    assert_eq!(game.toggle_opossum_view(), view);
    assert!(game.opossum.hud_label().contains("adult"));
}
