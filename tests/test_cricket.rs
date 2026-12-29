//! Cricket Engine tests: habitat, dusk activity,
//! lifecycle, chorus, listen, hush, silence, songs,
//! Dolbear's law, determinism, and game-layer
//! integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, CricketEngine, CricketEvent,
    CricketFields, CricketSpecies, CricketStage, SunPhase, Theme,
    cricket_activity_permille, cricket_chirps_per_minute,
    cricket_dolbear_temp_c, cricket_habitat_strength,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A warm meadow: a pond in the west, dry flora
/// everywhere else.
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
                depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
            }
        }
        Self {
            depth,
            density: vec![6; 40 * 20],
            moisture: vec![4; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> CricketFields<'_> {
        CricketFields {
            depth: &self.depth,
            density: &self.density,
            moisture: &self.moisture,
            flame: &self.flame,
        }
    }
}

fn bare() -> CricketEngine {
    let mut engine = CricketEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut CricketEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<CricketEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(engine.on_tick(
            head,
            sprinting,
            phase,
            front,
            26_000,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn habitat_rewards_dry_grass_and_rejects_water_flame_sodden() {
    // Dry and vegetated: home.
    assert!(cricket_habitat_strength(0, 4, 6, 0) >= 6);
    // Sodden ground muffles the song.
    assert!(
        cricket_habitat_strength(0, 4, 6, 0)
            > cricket_habitat_strength(0, 9, 6, 0)
    );
    // Shallow edge is worse than dry soil.
    assert!(
        cricket_habitat_strength(0, 4, 6, 0)
            > cricket_habitat_strength(1, 4, 6, 0)
    );
    // Open water is never home.
    assert_eq!(cricket_habitat_strength(3, 4, 6, 0), 0);
    // Flame is never home.
    assert_eq!(cricket_habitat_strength(0, 4, 6, 3), 0);
    // Bare sodden ground: poor.
    assert!(cricket_habitat_strength(0, 9, 1, 0) <= 1);
}

#[test]
fn activity_loves_heat_and_dusk_silences_in_frost() {
    // Heatwave at night: the full chorus.
    assert_eq!(
        cricket_activity_permille(SunPhase::Night, Front::Heatwave),
        1_000
    );
    // Rain dampens the chorus but does not stop it.
    assert!(
        cricket_activity_permille(SunPhase::Night, Front::Rain)
            < cricket_activity_permille(SunPhase::Night, Front::Clear)
    );
    assert!(
        cricket_activity_permille(SunPhase::Night, Front::Rain) >= 300
    );
    // Midday is quiet, whatever the sky.
    assert!(
        cricket_activity_permille(SunPhase::Day, Front::Clear) < 300
    );
    // Dusk beats midday under the same sky.
    assert!(
        cricket_activity_permille(SunPhase::Dusk, Front::Clear)
            > cricket_activity_permille(SunPhase::Day, Front::Clear)
    );
    // Frost silences everyone, whatever the hour.
    assert_eq!(
        cricket_activity_permille(SunPhase::Night, Front::Frost),
        0
    );
    // Even a heatwave midday barely stirs.
    assert!(
        cricket_activity_permille(SunPhase::Day, Front::Heatwave)
            <= 150
    );
}

#[test]
fn dolbears_law_reads_temperature_off_the_song() {
    // Silent below ten degrees.
    assert_eq!(cricket_chirps_per_minute(5_000), 0);
    assert_eq!(cricket_chirps_per_minute(9_999), 0);
    // About seven chirps a minute per degree above.
    assert_eq!(cricket_chirps_per_minute(20_000), 70);
    assert_eq!(cricket_chirps_per_minute(26_000), 112);
    // Read backwards, the song reports the air.
    assert_eq!(cricket_dolbear_temp_c(20_000), 20);
    assert_eq!(cricket_dolbear_temp_c(26_000), 26);
    // And it caps rather than screaming.
    assert_eq!(cricket_chirps_per_minute(60_000), 210);
}

#[test]
fn cold_air_silences_even_at_dusk() {
    let fields = Fields::new();
    let mut engine = bare();
    for _ in 0..300 {
        engine.on_tick(
            pt(39, 19),
            false,
            SunPhase::Night,
            Front::Heatwave,
            5_000,
            &fields.view(),
        );
    }
    assert!(engine.adults > 0);
    assert_eq!(engine.singing, 0);
    assert_eq!(engine.choruses, 0);
    assert_eq!(engine.display_state(), "too cold to sing");
    assert_eq!(engine.chirps_per_minute, 0);
}

#[test]
fn species_rarity_pitch_and_points() {
    assert_eq!(CricketSpecies::from_roll(0), CricketSpecies::Jerusalem);
    assert_eq!(CricketSpecies::from_roll(20), CricketSpecies::Jerusalem);
    assert_eq!(CricketSpecies::from_roll(19), CricketSpecies::Field);
    assert!(
        CricketSpecies::Jerusalem.listen_points()
            > CricketSpecies::Field.listen_points()
    );
    assert!(
        CricketSpecies::Jerusalem.chirp_note()
            < CricketSpecies::SnowyTree.chirp_note()
    );
    for species in CricketSpecies::ALL {
        assert_eq!(
            species.mature_points(),
            species.listen_points() * 2
        );
        assert!(!species.name().is_empty());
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
        Front::Heatwave,
        &fields,
    );
    assert!(engine.adults > 0);
    assert!(engine.juveniles > 0);
    assert!(engine.nymphs > 0);
    assert!(engine.eggs > 0);
    assert!(engine.habitat_cells > 0);
}

#[test]
fn bare_board_still_seeds_from_dense_flora() {
    let mut fields = Fields::new();
    fields.depth = vec![0; 40 * 20];
    fields.moisture = vec![2; 40 * 20];
    fields.density = vec![2; 40 * 20];
    // Habitat everywhere is weak, but the dampest
    // flora still stands in for the singing ground.
    fields.moisture[10 * 40 + 20] = 9;
    fields.density[10 * 40 + 20] = 9;
    let mut engine = bare();
    run(
        &mut engine,
        5,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(!engine.population.is_empty());
}

#[test]
fn egg_hatches_nymph_molts_juvenile_sings() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), CricketSpecies::Field, CricketStage::Egg);
    engine.add(
        pt(24, 10),
        CricketSpecies::Field,
        CricketStage::Nymph,
    );
    engine.add(
        pt(28, 10),
        CricketSpecies::Field,
        CricketStage::Juvenile,
    );
    run(
        &mut engine,
        2_000,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.born >= 1);
    assert!(engine.molted >= 1);
    assert!(engine.matured >= 1);
}

#[test]
fn witnessed_maturation_pays() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(
        pt(20, 10),
        CricketSpecies::Jerusalem,
        CricketStage::Juvenile,
    );
    let mut paid = 0;
    for _ in 0..2_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == CricketSpecies::Jerusalem)
            .map(|s| s.pos)
            .unwrap_or(pt(20, 10));
        for event in engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Heatwave,
            26_000,
            &fields.view(),
        ) {
            if let CricketEvent::Matured {
                witnessed, points, ..
            } = event
            {
                if witnessed {
                    paid = points;
                }
            }
        }
        if paid > 0 {
            break;
        }
    }
    assert_eq!(paid, CricketSpecies::Jerusalem.mature_points());
    assert!(engine.witnessed >= 1);
}

#[test]
fn heatwave_night_chorus_sings() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.singing >= 5);
    assert!(engine.choruses >= 1);
    assert!(engine.chirps > 0);
    assert!(engine.steps > 0);
    assert_eq!(engine.display_state(), "chorus");
}

#[test]
fn frost_silences_the_chorus() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        300,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.singing > 0);
    run(
        &mut engine,
        60,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.singing, 0);
    assert_eq!(engine.display_state(), "silent");
    assert!(engine.silences >= 1);
    assert!(engine.hushed_count > 0);
}

#[test]
fn quiet_company_listens_and_is_paid() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == CricketStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(pt(39, 19));
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Heatwave,
            26_000,
            &fields.view(),
        );
        if engine.listens > 0 {
            break;
        }
    }
    assert!(engine.listens >= 1);
    assert!(engine.listen_points > 0);
}

#[test]
fn sprinting_hushes_adults_mid_chirp() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        120,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == CricketStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(pt(20, 10));
    run(
        &mut engine,
        5,
        adult_pos,
        true,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.hushes >= 1);
    assert!(engine.hushed_up >= 1);
    assert!(engine.hushed_count >= 1);
}

#[test]
fn singing_lays_song_trails_that_fade_slowly() {
    let fields = Fields::new();
    let mut engine = bare();
    run(
        &mut engine,
        600,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Heatwave,
        &fields,
    );
    assert!(engine.song_cells > 0);
    let songed = engine.song_cells;
    // Silent in frost, no new songs are laid and
    // the song fades away.
    run(
        &mut engine,
        400,
        pt(39, 19),
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert!(engine.song_cells < songed);
}

#[test]
fn glyphs_colors_and_wash_cover_stages() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.add(pt(20, 10), CricketSpecies::Jerusalem, CricketStage::Adult);
    engine.add(
        pt(22, 10),
        CricketSpecies::Field,
        CricketStage::Juvenile,
    );
    engine.add(
        pt(24, 10),
        CricketSpecies::Field,
        CricketStage::Nymph,
    );
    engine.add(pt(26, 10), CricketSpecies::Field, CricketStage::Egg);
    run(
        &mut engine,
        2,
        pt(39, 19),
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('♪'));
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('♩'));
    assert_eq!(engine.glyph_at(pt(24, 10)), Some('·'));
    assert_eq!(engine.glyph_at(pt(26, 10)), Some('◌'));
    assert_eq!(
        engine.color_at(pt(20, 10)),
        Some(CricketSpecies::Jerusalem.color())
    );
    assert!(engine.wash_at(pt(20, 10)).is_some());
    assert!(engine.hud_label().contains("[@]"));
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view);
    assert!(engine.toggle_view());
}

#[test]
fn deterministic_same_meadow_same_chorus() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(
        &mut a,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        &fields,
    );
    run(
        &mut b,
        900,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        &fields,
    );
    assert_eq!(a.population.len(), b.population.len());
    assert_eq!(a.chirps, b.chirps);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.song, b.song);
    for (x, y) in a.population.iter().zip(b.population.iter()) {
        assert_eq!(x.pos, y.pos);
        assert_eq!(x.stage, y.stage);
    }
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.update_cricket();
    }
    assert!(game.cricket.is_generated());
    assert!(!game.cricket.population.is_empty());
    let view = game.cricket.view;
    assert_eq!(game.toggle_cricket_view(), !view);
    assert_eq!(game.toggle_cricket_view(), view);
    assert!(game.cricket.hud_label().contains("adult"));
}
