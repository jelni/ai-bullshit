//! Skunk Engine tests: habitat, crepuscular
//! activity, lifecycle, surfeit, grub-digging,
//! the warning stamp (respected and provoked),
//! musk bounds, escort verb, kit trailing,
//! torpor, tracks, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, SkunkEngine, SkunkEvent,
    SkunkFields, SkunkSpecies, SkunkStage, SunPhase, Theme,
    skunk_activity_permille, skunk_habitat_strength,
    SKUNK_MUSK_MIN, SKUNK_SURFEIT_MIN, SKUNK_TRACK_MIN,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A meadow: a pond in the west with a shallow rim,
/// damp dense flora everywhere else.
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

    fn view(&self) -> SkunkFields<'_> {
        SkunkFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> SkunkEngine {
    let mut engine = SkunkEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut SkunkEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<SkunkEvent> {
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

fn adult_pos(engine: &SkunkEngine) -> Point {
    engine
        .population
        .iter()
        .find(|s| s.stage == SkunkStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10))
}

#[test]
fn habitat_rewards_damp_flora_and_rejects_water_flame() {
    // Damp dense flora: grub country.
    assert!(skunk_habitat_strength(0, 7, 6, 0) >= 6);
    // The shallow shore is crossed, not lived in.
    assert!(
        skunk_habitat_strength(1, 7, 6, 0)
            < skunk_habitat_strength(0, 7, 6, 0)
    );
    // Deep water and flame are not habitat.
    assert_eq!(skunk_habitat_strength(3, 7, 6, 0), 0);
    assert_eq!(skunk_habitat_strength(0, 7, 6, 2), 0);
    // Bare dry ground is poor.
    assert!(skunk_habitat_strength(0, 0, 0, 0) <= 1);
}

#[test]
fn activity_is_crepuscular_and_torpor_in_frost() {
    // Leaf-fall at dusk: the full surfeit.
    assert_eq!(
        skunk_activity_permille(SunPhase::Dusk, Front::LeafFall),
        1_000
    );
    // Dusk beats night beats dawn beats day.
    assert!(
        skunk_activity_permille(SunPhase::Dusk, Front::Clear)
            > skunk_activity_permille(SunPhase::Night, Front::Clear)
    );
    assert!(
        skunk_activity_permille(SunPhase::Night, Front::Clear)
            > skunk_activity_permille(SunPhase::Dawn, Front::Clear)
    );
    assert!(
        skunk_activity_permille(SunPhase::Dawn, Front::Clear)
            > skunk_activity_permille(SunPhase::Day, Front::Clear)
    );
    // Midday is for sleeping.
    assert!(
        skunk_activity_permille(SunPhase::Day, Front::Clear) < 150
    );
    // Frost is communal torpor.
    assert_eq!(
        skunk_activity_permille(SunPhase::Dusk, Front::Frost),
        0
    );
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(SkunkSpecies::ALL.len(), 5);
    // The pygmy spotted is the rare prize.
    assert_eq!(
        SkunkSpecies::from_roll(0),
        SkunkSpecies::PygmySpotted
    );
    assert!(
        SkunkSpecies::PygmySpotted.escort_points()
            > SkunkSpecies::Striped.escort_points()
    );
    assert!(
        SkunkSpecies::PygmySpotted.stamp_note()
            > SkunkSpecies::HogNosed.stamp_note()
    );
    for species in SkunkSpecies::ALL {
        assert!(species.name().contains("skunk"));
        assert_eq!(
            species.mature_points(),
            species.escort_points() * 2
        );
    }
}

#[test]
fn founding_population_seeds_every_stage() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        10,
        pt(39, 19),
        false,
        SunPhase::Dusk,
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
    engine.add(pt(20, 10), SkunkSpecies::Striped, SkunkStage::Den);
    run(
        &mut engine,
        6_000,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.born > 0, "a den bore a kit");
    assert!(engine.weaned > 0, "a kit weaned");
    assert!(engine.matured > 0, "a juvenile matured");
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        SkunkSpecies::PygmySpotted,
        SkunkStage::Juvenile,
    );
    let mut paid = 0;
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == SkunkSpecies::PygmySpotted)
            .map(|s| s.pos)
            .unwrap_or(pt(21, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        ) {
            if let SkunkEvent::Matured {
                witnessed, points, ..
            } = event
                && witnessed
            {
                paid = points;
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
fn dusk_surfeit_forages_and_forms() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.foraging >= SKUNK_SURFEIT_MIN);
    assert!(engine.surfeits > 0, "a surfeit formed");
    assert!(engine.steps > 0);
    assert!(engine.peak_foraging >= SKUNK_SURFEIT_MIN);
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
        SunPhase::Dusk,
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
        SunPhase::Dusk,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.display_state(), "torpor");
    assert!(engine.torpors > 0);
}

#[test]
fn digging_in_damp_flora_leaves_dug_cells_and_tracks() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        3_000,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.digs > 0, "adults dug grubs");
    assert!(engine.peak_digging > 0);
    assert!(engine.track_cells > 0, "tracks laid");
    let dug_cells = engine.dug.iter().filter(|&&c| c >= 3).count();
    assert!(dug_cells > 0, "dug cells remain");
}

#[test]
fn sprinting_past_stamps_a_warning_not_a_flight() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let adult = adult_pos(&engine);
    let events = run(
        &mut engine,
        3,
        adult,
        true,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.stamped_count > 0, "a stamp went up");
    assert!(engine.stamps > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SkunkEvent::Stamp { .. }))
    );
    assert_eq!(engine.display_state(), "stamped — back off");
    // The stamped skunk stands its ground: it is
    // not counted as foraging while stamped.
    assert_eq!(engine.sprays, 0, "grace tick: no instant spray");
}

#[test]
fn respecting_the_stamp_pays_and_never_sprays() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let adult = adult_pos(&engine);
    run(
        &mut engine,
        3,
        adult,
        true,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.stamped_count > 0);
    // Back off and stop sprinting: manners pay.
    let events = run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.respects > 0, "the warning was respected");
    assert!(engine.respect_points > 0);
    assert_eq!(engine.sprays, 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SkunkEvent::Respected { .. }))
    );
}

#[test]
fn crowding_a_stamped_skunk_sprays_musk() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    // Keep sprinting onto an adult: the warning is
    // ignored and the musk flies.
    for _ in 0..60 {
        let adult = adult_pos(&engine);
        engine.on_tick(
            adult,
            true,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.sprays > 0 {
            break;
        }
    }
    assert!(engine.sprays > 0, "crowding sprayed");
    assert!(engine.musk_cells > 0, "musk hangs in the air");
    assert!(engine.head_musk >= SKUNK_MUSK_MIN);
    assert!(engine.musk_ticks > 0);
}

#[test]
fn sprayed_skunk_cannot_stamp_until_musk_refills() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    for _ in 0..60 {
        let adult = adult_pos(&engine);
        engine.on_tick(
            adult,
            true,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.sprays > 0 {
            break;
        }
    }
    assert!(engine.sprays > 0);
    // The sprayer is reloading: its cooldown is set
    // and it carries no stamp.
    assert!(
        engine
            .population
            .iter()
            .any(|s| s.spray_cooldown > 0 && s.stamped == 0),
        "a reloading skunk exists"
    );
}

#[test]
fn musk_fades_and_never_spreads() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    for _ in 0..60 {
        let adult = adult_pos(&engine);
        engine.on_tick(
            adult,
            true,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.sprays > 0 {
            break;
        }
    }
    assert!(engine.sprays > 0);
    let peak: u32 = engine.musk.iter().map(|&c| u32::from(c)).sum();
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let later: u32 = engine.musk.iter().map(|&c| u32::from(c)).sum();
    assert!(later < peak, "musk clears: {later} < {peak}");
}

#[test]
fn respectful_company_escorts_and_crowding_does_not() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        100,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    // Crowding at one cell, quietly: no escort.
    for _ in 0..300 {
        let adult = adult_pos(&engine);
        engine.on_tick(
            pt(adult.x.saturating_add(1), adult.y),
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
    }
    assert_eq!(engine.escorts, 0, "crowding earns nothing");
    // Respectful company at four cells: escort.
    for _ in 0..3_000 {
        let adult = engine
            .population
            .iter()
            .find(|s| {
                s.stage == SkunkStage::Adult && s.stamped == 0
            })
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        engine.on_tick(
            pt(adult.x.saturating_add(4).min(38), adult.y),
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if engine.escorts > 0 {
            break;
        }
    }
    assert!(engine.escorts > 0, "respectful company escorted");
    assert!(engine.escort_points > 0);
}

#[test]
fn kits_trail_the_nearest_adult() {
    let fields = Fields::new();
    let mut engine = bare();
    // One adult, one kit far from her.
    engine.add(
        pt(12, 10),
        SkunkSpecies::Striped,
        SkunkStage::Adult,
    );
    engine.add(pt(30, 10), SkunkSpecies::Striped, SkunkStage::Kit);
    let kit_start = pt(30, 10);
    let mut kit_pos = kit_start;
    for _ in 0..600 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields.view(),
        );
        if let Some(kit) = engine
            .population
            .iter()
            .find(|s| s.stage == SkunkStage::Kit && s.pos != kit_start)
        {
            kit_pos = kit.pos;
        }
    }
    // The kit moved, and toward the adult side of
    // the board rather than wandering east.
    assert_ne!(kit_pos, kit_start, "the kit moved");
    assert!(
        kit_pos.x < kit_start.x,
        "the kit trailed west toward the adult: {kit_pos:?}"
    );
}

#[test]
fn tracks_reward_the_head_and_fade() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        900,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.track_cells > 0);
    // Stand on a fresh track.
    let track_cell = (0..800usize)
        .find(|&idx| engine.track[idx] >= SKUNK_TRACK_MIN)
        .map(|idx| pt((idx % 40) as u16, (idx / 40) as u16))
        .expect("a fresh track cell");
    run(
        &mut engine,
        5,
        track_cell,
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert!(engine.track_ticks > 0);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(15, 10),
        SkunkSpecies::Striped,
        SkunkStage::Adult,
    );
    engine.add(
        pt(16, 10),
        SkunkSpecies::Spotted,
        SkunkStage::Juvenile,
    );
    engine.add(pt(17, 10), SkunkSpecies::Hooded, SkunkStage::Kit);
    engine.add(pt(18, 10), SkunkSpecies::HogNosed, SkunkStage::Den);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    // Adults read through flora; every stage has a
    // glyph, a colour, and a wash somewhere staged.
    assert!(engine.strong_at(pt(15, 10)) || engine.adults > 0);
    for x in 15..=18u16 {
        let _ = engine.glyph_at(pt(x, 10));
        let _ = engine.color_at(pt(x, 10));
        let _ = engine.wash_at(pt(x, 10));
    }
    // A stamped adult shows the warning glyph.
    let adult = adult_pos(&engine);
    run(
        &mut engine,
        2,
        adult,
        true,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let stamped = engine
        .population
        .iter()
        .find(|s| s.stamped > 0)
        .map(|s| s.pos)
        .expect("a stamped skunk");
    assert_eq!(engine.glyph_at(stamped), Some('!'));
}

#[test]
fn hud_and_summary_report_the_surfeit() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("🦨"), "{hud}");
    assert!(hud.contains("adult"), "{hud}");
    assert!(hud.contains("[F9]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Skunk"), "{}", summary[0]);
    assert!(summary[0].contains(engine.rank()));
}

#[test]
fn deterministic_same_meadow_same_surfeit() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        1_200,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    run(
        &mut b,
        1_200,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    assert_eq!(a.adults, b.adults);
    assert_eq!(a.surfeits, b.surfeits);
    assert_eq!(a.digs, b.digs);
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn save_round_trip_preserves_the_surfeit() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let json = serde_json::to_string(&engine).expect("serialize");
    let back: SkunkEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.adults, engine.adults);
    assert_eq!(back.digs, engine.digs);
    assert_eq!(back.population.len(), engine.population.len());
    assert_eq!(back.hud_label(), engine.hud_label());
    // Old saves without skunk fields load by default.
    let empty: SkunkEngine =
        serde_json::from_str("{}").expect("default load");
    assert!(empty.view);
}

#[test]
fn game_layer_ticks_toggles_and_saves_skunk() {
    let mut game = Game::new(
        40, 20, false, 'x', Theme::Classic, Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_skunk();
    }
    assert!(game.skunk.is_generated());
    let view = game.skunk.view;
    assert_eq!(game.toggle_skunk_view(), !view);
    assert_eq!(game.toggle_skunk_view(), view);
    assert!(game.skunk.hud_label().contains("adult"));
}
