//! Porcupine Engine tests: habitat, nocturnal
//! activity, lifecycle, porcupettes by the log,
//! prickle, bark gnawing, quill defence
//! (bristle, tail-first presentation, grace
//! window, shed field, regrowth), respect
//! payout and anti-farm gates, escort, torpor,
//! tracks, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, PorcupineEngine,
    PorcupineEvent, PorcupineFields, PorcupineSpecies,
    PorcupineStage, SunPhase, Theme, porcupine_activity_permille,
    porcupine_habitat_strength, PORCUPINE_PRICKLE_MIN,
    PORCUPINE_TRACK_MIN,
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

    fn view(&self) -> PorcupineFields<'_> {
        PorcupineFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> PorcupineEngine {
    let mut engine = PorcupineEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

/// One staged adult, no founders: `add` marks
/// the engine generated, so the board stays
/// controlled.
fn lone_adult() -> PorcupineEngine {
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        PorcupineSpecies::NorthAmerican,
        PorcupineStage::Adult,
    );
    engine
}

fn run(
    engine: &mut PorcupineEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<PorcupineEvent> {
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

fn adult_pos(engine: &PorcupineEngine) -> Point {
    engine
        .population
        .iter()
        .find(|o| o.stage == PorcupineStage::Adult)
        .map(|o| o.pos)
        .unwrap_or(pt(20, 10))
}

/// Sprint at the lone adult until it bristles.
fn startle(engine: &mut PorcupineEngine, fields: &Fields) {
    for _ in 0..10 {
        let pos = adult_pos(engine);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.bristled_count > 0 {
            break;
        }
    }
    assert!(engine.bristled_count > 0, "adult bristled");
}

/// Wait quietly four cells east of the bristled
/// adult until its quills lower.
fn respect_until_lowering(
    engine: &mut PorcupineEngine,
    fields: &Fields,
) -> Vec<PorcupineEvent> {
    let mut events = Vec::new();
    for _ in 0..600 {
        let target = engine
            .population
            .iter()
            .find(|o| o.bristled > 0)
            .map(|o| pt(o.pos.x.saturating_add(4).min(38), o.pos.y))
            .unwrap_or(pt(39, 19));
        events.extend(engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        ));
        if engine.bristled_count == 0 {
            break;
        }
    }
    events
}

#[test]
fn habitat_rewards_dense_flora_and_rejects_water_flame() {
    assert!(porcupine_habitat_strength(0, 7, 6, 0) >= 6);
    assert!(
        porcupine_habitat_strength(1, 7, 6, 0)
            < porcupine_habitat_strength(0, 7, 6, 0)
    );
    assert_eq!(porcupine_habitat_strength(3, 7, 6, 0), 0);
    assert_eq!(porcupine_habitat_strength(0, 7, 6, 2), 0);
    assert!(porcupine_habitat_strength(0, 0, 0, 0) <= 1);
    // Bark country: density carries the cell
    // even when the ground is dry.
    assert!(porcupine_habitat_strength(0, 0, 6, 0) >= 5);
}

#[test]
fn activity_is_nocturnal_and_torpor_in_frost() {
    assert_eq!(
        porcupine_activity_permille(SunPhase::Night, Front::LeafFall),
        1_000
    );
    assert!(
        porcupine_activity_permille(SunPhase::Night, Front::LeafFall)
            > porcupine_activity_permille(
                SunPhase::Dusk,
                Front::LeafFall
            )
    );
    assert!(
        porcupine_activity_permille(SunPhase::Dawn, Front::LeafFall)
            > porcupine_activity_permille(
                SunPhase::Day,
                Front::LeafFall
            )
    );
    assert_eq!(
        porcupine_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
}

#[test]
fn species_are_five_with_rare_philippine_worth_most() {
    assert_eq!(PorcupineSpecies::ALL.len(), 5);
    assert!(
        PorcupineSpecies::Philippine.respect_points()
            > PorcupineSpecies::NorthAmerican.respect_points()
    );
    assert!(
        PorcupineSpecies::Philippine
            .name()
            .contains("Philippine")
    );
    // The Philippine is the rarest roll.
    let rare = (0..200u64)
        .filter(|&r| {
            PorcupineSpecies::from_roll(r)
                == PorcupineSpecies::Philippine
        })
        .count();
    let common = (0..200u64)
        .filter(|&r| {
            PorcupineSpecies::from_roll(r)
                == PorcupineSpecies::NorthAmerican
        })
        .count();
    assert!(rare < common);
}

#[test]
fn founders_seed_every_stage_and_form_a_prickle() {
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
    assert!(engine.prickles > 0);
    assert!(engine.peak_foraging >= PORCUPINE_PRICKLE_MIN - 1);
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
        PorcupineSpecies::Philippine,
        PorcupineStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|o| o.species == PorcupineSpecies::Philippine)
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
fn porcupette_stays_by_the_log() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(30, 15),
        PorcupineSpecies::NorthAmerican,
        PorcupineStage::Adult,
    );
    engine.add(
        pt(10, 5),
        PorcupineSpecies::NorthAmerican,
        PorcupineStage::Porcupette,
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
    let porcupette = engine
        .population
        .iter()
        .find(|o| o.stage == PorcupineStage::Porcupette)
        .expect("a porcupette");
    let adult = adult_pos(&engine);
    let dist = u32::from(porcupette.pos.x.abs_diff(adult.x))
        + u32::from(porcupette.pos.y.abs_diff(adult.y));
    assert!(dist < before, "porcupette returned toward mother");
    assert_ne!(
        porcupette.pos, adult,
        "soft quills stay near, not on, the mother"
    );
}

#[test]
fn sprinting_close_bristles_tail_first() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    // Sprint two cells east of the adult: it
    // bristles and backs tail-first toward the
    // threat, closing one cell instead of fleeing.
    let events = run(
        &mut engine,
        1,
        pt(22, 10),
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.bristled_count > 0);
    assert!(engine.bristles > 0);
    assert!(engine.startled > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, PorcupineEvent::Bristle { .. }))
    );
    let adult = &engine.population[0];
    assert!(adult.presented, "tail-first presentation");
    assert_eq!(adult.pos, pt(21, 10), "backed toward the threat");
    // It holds its ground while bristled.
    run(
        &mut engine,
        20,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(adult_pos(&engine), pt(21, 10));
}

#[test]
fn quiet_approach_at_two_cells_does_not_bristle_but_crowding_does() {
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
    assert_eq!(engine.bristled_count, 0);
    assert_eq!(engine.bristles, 0);
    // Crowding it, even quietly, raises quills.
    let pos = adult_pos(&engine);
    engine.on_tick(
        pos,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields.view(),
    );
    assert!(engine.bristled_count > 0);
}

#[test]
fn crowding_past_the_grace_window_sheds_quills() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    // A brief crowd inside the grace window
    // sheds nothing yet.
    for _ in 0..10 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.sheds, 0);
    assert!(engine.bristled_count > 0);
    // Keep crowding: quills shed into the
    // surrounding cells and the bristle ends.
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
        if engine.sheds > 0 {
            break;
        }
    }
    assert_eq!(engine.sheds, 1);
    assert_eq!(engine.bristled_count, 0);
    assert!(engine.quill_cells > 0, "a shed-quill field");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, PorcupineEvent::QuillsShed { .. }))
    );
    // Standing in the fresh field registers.
    let pos = adult_pos(&engine);
    run(
        &mut engine,
        3,
        pos,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.quill_ticks > 0);
    assert_eq!(engine.respects, 0);
}

#[test]
fn respect_pays_when_quills_lower() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    let events = respect_until_lowering(&mut engine, &fields);
    assert_eq!(engine.bristled_count, 0);
    assert_eq!(engine.lowerings, 1);
    assert_eq!(engine.respects, 1);
    assert!(engine.respect_points > 0);
    assert!(events.iter().any(|e| matches!(
        e,
        PorcupineEvent::Respect { points, .. } if *points > 0
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        PorcupineEvent::Lowered { points, .. } if *points > 0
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
    // Provoked past the grace window it sheds,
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
    assert_eq!(engine.sheds, 1);
    assert_eq!(engine.respects, 0);
    assert_eq!(engine.respect_points, 0);
}

#[test]
fn anti_farm_gate_blocks_second_paid_respect() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        PorcupineSpecies::NorthAmerican,
        PorcupineStage::Adult,
    );
    engine.add(
        pt(28, 10),
        PorcupineSpecies::Crested,
        PorcupineStage::Adult,
    );
    startle(&mut engine, &fields);
    respect_until_lowering(&mut engine, &fields);
    assert_eq!(engine.respects, 1);
    // Immediately bristle the other adult and
    // keep a full respect: the gate (900 ticks)
    // is still shut.
    for _ in 0..20 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == PorcupineStage::Adult
                    && o.regrow_cooldown == 0
                    && o.bristled == 0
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
        if engine.bristled_count > 0 {
            break;
        }
    }
    assert!(engine.bristled_count > 0);
    respect_until_lowering(&mut engine, &fields);
    assert_eq!(engine.respects, 1, "one paid respect per gate");
}

#[test]
fn shed_quills_must_regrow_before_rebristling() {
    let fields = Fields::new();
    let mut engine = lone_adult();
    startle(&mut engine, &fields);
    for _ in 0..60 {
        let pos = adult_pos(&engine);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.sheds > 0 {
            break;
        }
    }
    assert_eq!(engine.sheds, 1);
    // Sprinting at it now raises nothing: the
    // quills are still regrowing.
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
    assert_eq!(engine.bristled_count, 0);
    assert_eq!(engine.bristles, 1);
    // After regrowth it can bristle again.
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
    assert!(engine.bristled_count > 0);
}

#[test]
fn gnawing_bark_lays_gnawed_cells_and_tracks() {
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
    assert!(engine.gnaws > 0);
    assert!(engine.track_cells > 0);
    // Stand on gnawed bark.
    let gnawed_cell = (0..800usize)
        .find(|&idx| engine.gnawed[idx] >= PORCUPINE_TRACK_MIN)
        .map(|idx| pt((idx % 40) as u16, (idx / 40) as u16))
        .expect("a gnawed cell");
    run(
        &mut engine,
        5,
        gnawed_cell,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.gnawed_ticks > 0);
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
        PorcupineEvent::Escort { points, .. } if *points > 0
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
    assert_eq!(engine.bristled_count, 0);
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
            .any(|e| matches!(e, PorcupineEvent::Torpor { .. }))
    );
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        PorcupineSpecies::NorthAmerican,
        PorcupineStage::Adult,
    );
    engine.add(
        pt(16, 10),
        PorcupineSpecies::Crested,
        PorcupineStage::Juvenile,
    );
    engine.add(
        pt(17, 10),
        PorcupineSpecies::IndianCrested,
        PorcupineStage::Porcupette,
    );
    engine.add(
        pt(18, 10),
        PorcupineSpecies::PrehensileTailed,
        PorcupineStage::Den,
    );
    // Glyphs before any tick moves them.
    assert_eq!(engine.glyph_at(pt(15, 10)), Some('P'));
    assert_eq!(engine.glyph_at(pt(16, 10)), Some('p'));
    assert_eq!(engine.glyph_at(pt(17, 10)), Some('∴'));
    assert_eq!(engine.glyph_at(pt(18, 10)), Some('⌂'));
    assert!(engine.color_at(pt(15, 10)).is_some());
    assert!(engine.wash_at(pt(15, 10)).is_some());
    assert!(engine.strong_at(pt(15, 10)));
    // A bristled adult shows the quills-up glyph.
    let mut lone = lone_adult();
    startle(&mut lone, &fields);
    let bristled = lone
        .population
        .iter()
        .find(|o| o.bristled > 0)
        .map(|o| o.pos)
        .expect("a bristled porcupine");
    assert_eq!(lone.glyph_at(bristled), Some('✳'));
}

#[test]
fn hud_summary_and_rank_report_the_prickle() {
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
    assert!(hud.contains("porcupine"), "{hud}");
    assert!(hud.contains("adult"), "{hud}");
    assert!(hud.contains("bristled"), "{hud}");
    assert!(hud.contains("gnawing"), "{hud}");
    assert!(hud.contains("[F11]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("porcupine"), "{}", summary[0]);
    assert!(summary[0].contains(engine.rank()));
}

#[test]
fn deterministic_same_woods_same_prickle() {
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
    assert_eq!(a.prickles, b.prickles);
    assert_eq!(a.gnaws, b.gnaws);
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn save_round_trip_preserves_the_prickle() {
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
    let back: PorcupineEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.gnaws, engine.gnaws);
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.hud_label(), engine.hud_label());
    // Old saves without porcupine fields load
    // by default.
    let empty: PorcupineEngine =
        serde_json::from_str("{}").expect("default load");
    assert!(empty.view);
}

#[test]
fn game_layer_ticks_toggles_and_mode_support() {
    assert!(PorcupineEngine::mode_supported(
        GameMode::SinglePlayer
    ));
    assert!(!PorcupineEngine::mode_supported(GameMode::Campaign));
    assert!(!PorcupineEngine::mode_supported(GameMode::Maze));
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_porcupine();
    }
    assert!(game.porcupine.is_generated());
    let view = game.porcupine.view;
    assert_eq!(game.toggle_porcupine_view(), !view);
    assert_eq!(game.toggle_porcupine_view(), view);
    assert!(game.porcupine.hud_label().contains("adult"));
}
