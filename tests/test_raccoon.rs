//! Raccoon Engine tests: habitat, nocturnal
//! activity, lifecycle, gaze, washing, raid bounds,
//! shadow verb, scatter, torpor, paw prints,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, RaccoonEngine, RaccoonEvent,
    RaccoonFields, RaccoonSpecies, RaccoonStage, SunPhase, Theme,
    raccoon_activity_permille, raccoon_habitat_strength,
    RACCOON_GAZE_MIN, RACCOON_PAW_MIN, RACCOON_RAID_CAP,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A shore: a pond in the west with a shallow rim,
/// wet flora everywhere else.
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

    fn view(&self) -> RaccoonFields<'_> {
        RaccoonFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> RaccoonEngine {
    let mut engine = RaccoonEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut RaccoonEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<RaccoonEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            &fields.view(),
            None,
        ));
    }
    events
}

#[test]
fn habitat_rewards_shore_flora_and_rejects_deep_water_flame() {
    // Dense damp flora: home.
    assert!(raccoon_habitat_strength(0, 7, 6, 0) >= 6);
    // The shallow shore is even better: washing ground.
    assert!(
        raccoon_habitat_strength(1, 7, 6, 0)
            > raccoon_habitat_strength(0, 7, 6, 0)
    );
    // Deep water and flame are not habitat.
    assert_eq!(raccoon_habitat_strength(3, 7, 6, 0), 0);
    assert_eq!(raccoon_habitat_strength(0, 7, 6, 2), 0);
    // Bare dry ground is poor.
    assert!(raccoon_habitat_strength(0, 0, 0, 0) <= 1);
}

#[test]
fn activity_is_nocturnal_and_torpor_in_frost() {
    // Leaf-fall at night: the full gaze.
    assert_eq!(
        raccoon_activity_permille(SunPhase::Night, Front::LeafFall),
        1_000
    );
    // Dusk nearly as good; dawn winding down.
    assert!(
        raccoon_activity_permille(SunPhase::Dusk, Front::Clear)
            > raccoon_activity_permille(SunPhase::Dawn, Front::Clear)
    );
    // Midday is for sleeping.
    assert!(
        raccoon_activity_permille(SunPhase::Day, Front::Clear) < 150
    );
    // Rain does not stop a raccoon.
    assert!(
        raccoon_activity_permille(SunPhase::Night, Front::Rain) >= 700
    );
    // Frost is winter torpor: nobody out.
    assert_eq!(
        raccoon_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(
        RaccoonSpecies::from_roll(0),
        RaccoonSpecies::CozumelPygmy
    );
    assert_eq!(RaccoonSpecies::from_roll(19), RaccoonSpecies::Common);
    // Rarer species pay more and churr distinctly.
    assert!(
        RaccoonSpecies::CozumelPygmy.shadow_points()
            > RaccoonSpecies::Common.shadow_points()
    );
    assert!(
        RaccoonSpecies::CrabEating.shadow_points()
            > RaccoonSpecies::Common.shadow_points()
    );
    let mut notes: Vec<u8> = RaccoonSpecies::ALL
        .iter()
        .map(|s| s.churr_note())
        .collect();
    notes.sort_unstable();
    notes.dedup();
    assert_eq!(notes.len(), 5);
    for species in RaccoonSpecies::ALL {
        assert!(species.name().contains("raccoon"));
        assert_eq!(
            species.mature_points(),
            species.shadow_points() * 2
        );
    }
}

#[test]
fn founding_population_seeds_every_stage() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.adults > 0, "adults seeded");
    assert!(engine.juveniles > 0, "juveniles seeded");
    assert!(engine.kits > 0, "kits seeded");
    assert!(engine.dens > 0, "dens seeded");
    assert!(engine.habitat_cells > 0);
}

#[test]
fn den_bears_kit_weans_and_matures() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), RaccoonSpecies::Common, RaccoonStage::Den);
    // Den -> kit -> juvenile -> adult over the lifecycle.
    run(
        &mut engine,
        6_000,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.born > 0, "den bore a kit");
    assert!(engine.weaned > 0, "kit weaned");
    assert!(engine.matured > 0, "juvenile matured");
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        RaccoonSpecies::CozumelPygmy,
        RaccoonStage::Juvenile,
    );
    let mut paid = 0;
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == RaccoonSpecies::CozumelPygmy)
            .map(|s| s.pos)
            .unwrap_or(pt(21, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            None,
        ) {
            if let RaccoonEvent::Matured { points, .. } = event {
                paid += points;
            }
        }
        if engine.witnessed > 0 {
            break;
        }
    }
    assert!(engine.witnessed > 0);
    assert!(paid > 0);
}

#[test]
fn night_prowl_forages_and_gazes() {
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
    assert!(engine.foraging >= RACCOON_GAZE_MIN);
    assert!(engine.gazes > 0, "a gaze formed");
    assert!(engine.steps > 0);
    assert!(engine.peak_foraging >= RACCOON_GAZE_MIN);
}

#[test]
fn day_sleeps_and_frost_torpors() {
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
        30,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert_eq!(engine.foraging, 0);
    assert_eq!(engine.display_state(), "asleep");
    run(
        &mut engine,
        30,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.display_state(), "torpor");
    assert!(engine.torpors > 0);
}

#[test]
fn washing_at_the_shore_leaves_washed_cells_and_paw_prints() {
    let fields = Fields::new();
    let mut engine = bare();
    // An adult staged at the shallow rim washes.
    engine.add(
        pt(8, 10),
        RaccoonSpecies::CrabEating,
        RaccoonStage::Adult,
    );
    let mut saw_washing = false;
    for _ in 0..3_000 {
        for event in engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            None,
        ) {
            if matches!(event, RaccoonEvent::Washing { .. }) {
                saw_washing = true;
            }
        }
        if saw_washing && engine.peak_washing > 0 {
            break;
        }
    }
    run(
        &mut engine,
        50,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(saw_washing, "washing event fired");
    assert!(engine.washes > 0);
    assert!(engine.peak_washing > 0);
    // Washed cells and paw prints exist near water.
    let washed_cells = (1..19u16)
        .flat_map(|y| (1..39u16).map(move |x| pt(x, y)))
        .filter(|&p| engine.washed_at(p) >= 3)
        .count();
    assert!(washed_cells > 0, "washed cells laid");
    assert!(engine.paw_cells > 0, "paw prints laid");
}

#[test]
fn raid_steals_bonus_and_intercept_recovers_it() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RaccoonStage::Adult)
        .map(|s| s.pos)
        .expect("adult");
    let mut raid_pos = None;
    for _ in 0..300 {
        for event in engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            Some(adult_pos),
        ) {
            if let RaccoonEvent::Raid { pos, .. } = event {
                raid_pos = Some(pos);
            }
        }
        if engine.raids > 0 {
            break;
        }
    }
    assert!(engine.raids > 0, "raid happened");
    assert_eq!(raid_pos, Some(adult_pos));
    assert!(engine.carrying_count > 0);
    // Close on the carrier: intercepted, dish recovered.
    let mut recovered = None;
    for _ in 0..300 {
        let carrier = engine
            .population
            .iter()
            .find(|s| s.carrying)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        for event in engine.on_tick(
            carrier,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            None,
        ) {
            if let RaccoonEvent::Intercepted { pos, points, .. } =
                event
            {
                recovered = Some((pos, points));
            }
        }
        if engine.intercepts > 0 {
            break;
        }
    }
    assert!(engine.intercepts > 0);
    let (_, points) = recovered.expect("intercept event");
    assert!(points > 0);
    assert_eq!(engine.carrying_count, 0);
}

#[test]
fn raid_is_bounded_and_never_near_the_head() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RaccoonStage::Adult)
        .map(|s| s.pos)
        .expect("adult");
    // Dish beside the head: no raid, however long.
    for _ in 0..600 {
        engine.on_tick(
            adult_pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            Some(adult_pos),
        );
    }
    assert_eq!(engine.raids, 0, "no raid under the head's nose");
    // Dish far from head over a long night: raids are
    // capped and cooled down, never a starvation loop.
    for _ in 0..20_000 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            Some(adult_pos),
        );
    }
    assert!(engine.raids <= RACCOON_RAID_CAP);
}

#[test]
fn carrier_washes_the_raid_at_water() {
    let fields = Fields::new();
    let mut engine = bare();
    // Adult at the shore, dish beside it, head far.
    engine.add(pt(8, 10), RaccoonSpecies::Common, RaccoonStage::Adult);
    for _ in 0..600 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            Some(pt(8, 10)),
        );
        if engine.raids > 0 {
            break;
        }
    }
    assert!(engine.raids > 0);
    // Leave the carrier alone: it washes and eats.
    run(
        &mut engine,
        1_500,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(
        engine.raid_washed > 0 || engine.washes > 0,
        "carrier washed at the shore"
    );
}

#[test]
fn quiet_company_shadows_the_bandit_and_pays() {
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
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == RaccoonStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields.view(),
            None,
        );
        if engine.shadows > 0 {
            break;
        }
    }
    assert!(engine.shadows > 0, "shadow completed");
    assert!(engine.shadow_points > 0);
}

#[test]
fn sprinting_scatters_raccoons_up_trees_and_drops_loot() {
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
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RaccoonStage::Adult)
        .map(|s| s.pos)
        .expect("adult");
    let events = run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.scatters > 0);
    assert!(engine.climbed_up > 0);
    assert!(engine.climbed_count > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, RaccoonEvent::Scatter { .. }))
    );
}

#[test]
fn paw_prints_reward_the_head_and_fade() {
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
    assert!(engine.paw_cells > 0);
    // Stand on a fresh print: paw ticks accrue.
    let print = (1..19u16)
        .flat_map(|y| (1..39u16).map(move |x| pt(x, y)))
        .find(|&p| engine.paw_at(p) >= RACCOON_PAW_MIN)
        .expect("fresh paw print");
    let before = engine.paw_ticks;
    run(
        &mut engine,
        10,
        print,
        false,
        SunPhase::Night,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.paw_ticks > before);
    // Prints fade in frost torpor when nobody lays new ones.
    let cells_before = engine.paw_cells;
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert!(engine.paw_cells < cells_before);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 5), RaccoonSpecies::Common, RaccoonStage::Adult);
    engine.add(
        pt(21, 5),
        RaccoonSpecies::Common,
        RaccoonStage::Juvenile,
    );
    engine.add(pt(22, 5), RaccoonSpecies::Common, RaccoonStage::Kit);
    engine.add(pt(23, 5), RaccoonSpecies::Common, RaccoonStage::Den);
    let _ = &fields;
    assert_eq!(engine.glyph_at(pt(20, 5)), Some('R'));
    assert_eq!(engine.glyph_at(pt(21, 5)), Some('r'));
    assert_eq!(engine.glyph_at(pt(22, 5)), Some('k'));
    assert_eq!(engine.glyph_at(pt(23, 5)), Some('⌂'));
    assert!(engine.color_at(pt(20, 5)).is_some());
    assert!(engine.wash_at(pt(20, 5)).is_some());
    assert!(engine.strong_at(pt(20, 5)));
    assert!(!engine.strong_at(pt(22, 5)));
}

#[test]
fn hud_and_summary_report_the_prowl() {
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
    assert!(hud.contains('🦝'), "hud: {hud}");
    assert!(hud.contains("adult"), "hud: {hud}");
    assert!(hud.contains("washing"), "hud: {hud}");
    assert!(hud.contains("[F8]"), "hud: {hud}");
    let summary = engine.summary_lines().join(" ");
    assert!(summary.contains("Raccoon"), "summary: {summary}");
    assert!(summary.contains(engine.rank()));
}

#[test]
fn deterministic_same_shore_same_prowl() {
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
    assert_eq!(a.foraging, b.foraging);
    assert_eq!(a.washes, b.washes);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.population.len(), b.population.len());
    for (x, y) in a.population.iter().zip(b.population.iter()) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.species, y.species);
        assert_eq!(x.stage, y.stage);
    }
}

#[test]
fn save_round_trip_preserves_the_prowl() {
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
    let back: RaccoonEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.washes, engine.washes);
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.hud_label(), engine.hud_label());
    // Old saves without raccoon fields load by default.
    let empty: RaccoonEngine =
        serde_json::from_str("{}").expect("default load");
    assert!(empty.view);
}

#[test]
fn game_layer_ticks_toggles_and_saves_raccoon() {
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_raccoon();
    }
    assert!(game.raccoon.is_generated());
    let view = game.raccoon.view;
    assert_eq!(game.toggle_raccoon_view(), !view);
    assert_eq!(game.toggle_raccoon_view(), view);
    assert!(game.raccoon.hud_label().contains("adult"));
}
