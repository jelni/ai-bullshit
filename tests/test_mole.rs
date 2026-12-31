//! Mole Engine tests: nest founding, main
//! runs and feeding grounds by worm kind, the
//! digging year (spring pups, summer shifts,
//! autumn hauling, winter larder meals and
//! deep work), soil moisture, flooding and
//! collapse, deep dive, scatters, witness /
//! heave / run / tour verbs, weather gating,
//! determinism, and game integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, MOLE_SIGN_FRESH,
    MOLE_WORM_BRANDLING, MOLE_WORM_LOB, MOLE_WORM_REDHEAD,
    MoleEngine, MoleEngineState, MoleEvent, MoleFields, SaveState,
    Season, SunPhase, Theme, WormState, mole_dig_ticks, mole_digs,
    mole_family, mole_heave_holds, mole_run_points, mole_speed,
    mole_worm_name, mole_worm_rate,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Rich moist pasture: thick flora, raised
/// ground to the north, a wet strip east.
struct Meadow {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
}

impl Meadow {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(12 - y / 2).unwrap_or(0);
                if x >= 36 {
                    depth[y * 40 + x] = 1;
                }
            }
        }
        Self {
            flora: vec![8; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
        }
    }

    fn fields(&self) -> MoleFields<'_> {
        MoleFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
        }
    }
}

fn bare() -> MoleEngine {
    let mut engine = MoleEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut MoleEngine,
    meadow: &Meadow,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<MoleEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        meadow.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

fn ring_of(center: Point) -> Point {
    pt(
        if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        center.y.min(18),
    )
}

fn run(
    engine: &mut MoleEngine,
    meadow: &Meadow,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        tick(engine, meadow, corner(), false, phase, season, front);
    }
}

fn run_ring(
    engine: &mut MoleEngine,
    meadow: &Meadow,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        let head = ring_of(engine.resident_pos());
        tick(engine, meadow, head, false, phase, season, front);
    }
}

#[test]
fn weather_and_soil_helpers() {
    assert!(mole_digs(Front::Rain));
    assert!(mole_digs(Front::Clear));
    assert!(!mole_digs(Front::Storm));
    assert!(mole_heave_holds(Front::Fog));
    assert!(mole_heave_holds(Front::Rain));
    assert!(mole_heave_holds(Front::Snowfall));
    assert!(!mole_heave_holds(Front::Heatwave));
    // Moist loam digs fastest; baked and
    // flooded soil fight back.
    assert!(mole_dig_ticks(5) < mole_dig_ticks(0));
    assert!(mole_dig_ticks(5) < mole_dig_ticks(9));
    assert_eq!(mole_speed(5, 0), 2);
    assert_eq!(mole_speed(0, 0), 1);
    assert_eq!(mole_speed(5, 5), 1);
    assert!(mole_worm_rate(Season::Spring) > 100);
    assert!(mole_worm_rate(Season::Winter) < 50);
    assert_eq!(mole_worm_name(MOLE_WORM_LOB), "lob worm");
    assert_eq!(
        mole_worm_name(MOLE_WORM_BRANDLING),
        "brandling"
    );
    assert_eq!(mole_worm_name(MOLE_WORM_REDHEAD), "redhead");
    assert_eq!(mole_run_points(8, 6), 10);
    assert_eq!(mole_run_points(200, 9), 30);
}

#[test]
fn family_shape_by_season() {
    let (resident, mate, pups, juveniles) =
        mole_family(42, Season::Spring);
    assert_eq!(resident, 1);
    assert_eq!(mate, 1);
    assert!((2..=4).contains(&pups));
    assert_eq!(juveniles, 0);
    let (_, mate, pups, juveniles) =
        mole_family(42, Season::Autumn);
    assert_eq!(mate, 0);
    assert_eq!(pups, 0);
    assert!((1..=3).contains(&juveniles));
    let (_, mate, pups, juveniles) =
        mole_family(42, Season::Winter);
    assert_eq!((mate, pups, juveniles), (0, 0, 0));
}

#[test]
fn founding_autumn_nest_runs_and_larder() {
    let meadow = Meadow::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    assert!(engine.founded);
    assert!(matches!(
        events.first(),
        Some(MoleEvent::Founded { .. })
    ));
    assert_eq!(engine.grounds.len(), 6);
    assert_eq!(engine.grounds_of_kind(MOLE_WORM_LOB), 2);
    assert_eq!(engine.grounds_of_kind(MOLE_WORM_BRANDLING), 2);
    assert_eq!(engine.grounds_of_kind(MOLE_WORM_REDHEAD), 2);
    // Nest interior, larder beside it, both deep.
    assert!(engine.nest.x > 0 && engine.nest.x < 39);
    assert!(engine.nest.y > 0 && engine.nest.y < 19);
    assert_eq!(engine.tunnel_at(engine.nest), 9);
    assert!(engine.tunnel_at(engine.larder) >= 8);
    // Main runs reach every ground.
    for ground in &engine.grounds {
        assert!(engine.tunnel_at(*ground) >= 4);
    }
    assert!(engine.tunnel_cells() > 40);
    assert!(engine.run_cells() > 30);
    assert!(engine.hill_cells() >= 6);
    // Autumn larder starts laden; juveniles home.
    assert_eq!(engine.stores(), 26);
    assert!(engine.family_counts().3 >= 1);
    // Founding spoil is not run ledger.
    assert_eq!(engine.dug_cells, 0);
    assert_eq!(engine.hills_raised, 0);
}

#[test]
fn founding_spring_mate_and_pups() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        1,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    let (resident, mate, pups, juveniles) =
        engine.family_counts();
    assert_eq!(resident, 1);
    assert_eq!(mate, 1);
    assert!((2..=4).contains(&pups));
    assert_eq!(juveniles, 0);
    assert_eq!(engine.stores(), 4);
    assert_eq!(engine.litters, 1);
}

#[test]
fn founding_winter_lean_and_alone() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        1,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.family_counts(), (1, 0, 0, 0));
    assert_eq!(engine.stores(), 18);
    assert!(engine.working_deep);
}

#[test]
fn founding_is_deterministic() {
    let meadow = Meadow::new();
    let mut a = bare();
    let mut b = bare();
    run_ring(
        &mut a,
        &meadow,
        1200,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    run_ring(
        &mut b,
        &meadow,
        1200,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    assert_eq!(a.nest, b.nest);
    assert_eq!(a.larder, b.larder);
    assert_eq!(a.grounds, b.grounds);
    assert_eq!(a.tunnels, b.tunnels);
    assert_eq!(a.caught, b.caught);
    assert_eq!(a.stores(), b.stores());
}

#[test]
fn autumn_dawn_digs_hills_and_hauls() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run_ring(
        &mut engine,
        &meadow,
        3600,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    assert!(
        engine.dug_cells > 20,
        "feeding runs dug: {}",
        engine.dug_cells
    );
    assert!(
        engine.hills_raised >= 3,
        "hills erupted: {}",
        engine.hills_raised
    );
    assert!(
        engine.caught > 0,
        "worms caught: {}",
        engine.caught
    );
    assert!(
        engine.stored + engine.eaten > 0,
        "caught worms stored or eaten"
    );
    assert!(engine.heave_cells() > 0 || engine.hill_cells() > 0);
    assert!(
        engine.hill_witnesses + engine.haul_witnesses >= 1,
        "ring company witnessed hill {} / haul {}",
        engine.hill_witnesses,
        engine.haul_witnesses
    );
}

#[test]
fn midday_is_nest_rest() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.out > 0);
    run(
        &mut engine,
        &meadow,
        600,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
    assert!(matches!(
        engine.state,
        MoleEngineState::Resting | MoleEngineState::Wintering
    ));
}

#[test]
fn night_shift_works() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        1800,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.dug_cells > 0);
    assert!(engine.shifts + u32::from(engine.out > 0) >= 1);
}

#[test]
fn winter_deep_no_hills_larder_meals() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        1800,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert!(engine.working_deep);
    assert_eq!(
        engine.hills_raised, 0,
        "deep winter work raises no hills"
    );
    // Hungry in the nest at midday: larder meal.
    engine.hunger = 90;
    let stores_before = engine.stores();
    run(
        &mut engine,
        &meadow,
        400,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert!(
        engine.larder_meals > 0,
        "larder meals {}",
        engine.larder_meals
    );
    assert!(engine.stores() < stores_before);
}

#[test]
fn spring_pups_play() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        1200,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.family_counts().2 >= 2);
    assert!(
        engine.pup_plays > 0,
        "pup plays {}",
        engine.pup_plays
    );
}

#[test]
fn autumn_juveniles_disperse_by_winter() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.family_counts().3 >= 1);
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.family_counts().3, 0);
    assert!(engine.dispersals >= 1);
}

#[test]
fn winter_turns_to_spring_litter() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.family_counts().2, 0);
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.family_counts().2 >= 2);
    assert_eq!(engine.family_counts().1, 1);
    assert!(engine.litters >= 1);
}

#[test]
fn lightly_bitten_worms_escape() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Clear,
    );
    for _ in 0..24 {
        engine.stock_worm(MOLE_WORM_LOB, WormState::Stored, 0);
    }
    let escaped_before = engine.worms_in(WormState::Escaped);
    // Season turn audits the larder.
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert!(
        engine.worms_in(WormState::Escaped) > escaped_before,
        "escaped {}",
        engine.worms_in(WormState::Escaped)
    );
    assert!(engine.escaped > 0);
}

#[test]
fn soil_moisture_follows_weather() {
    let meadow = Meadow::new();
    let mut wet = bare();
    let mut dry = bare();
    run(
        &mut wet,
        &meadow,
        640,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    run(
        &mut dry,
        &meadow,
        640,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Heatwave,
    );
    let wet_sum: u32 =
        wet.moisture.iter().map(|&m| u32::from(m)).sum();
    let dry_sum: u32 =
        dry.moisture.iter().map(|&m| u32::from(m)).sum();
    assert!(
        wet_sum > dry_sum,
        "rain soil {wet_sum} vs heatwave {dry_sum}"
    );
}

#[test]
fn flood_collapses_low_runs() {
    let mut meadow = Meadow::new();
    meadow.level = vec![2; 40 * 20];
    meadow.depth = vec![2; 40 * 20];
    let mut engine = bare();
    for _ in 0..2400 {
        engine.on_tick(
            corner(),
            false,
            SunPhase::Dawn,
            Season::Autumn,
            Front::Rain,
            3,
            &[],
            meadow.fields(),
        );
    }
    assert!(
        engine.flooded_cells() > 0,
        "flooded cells {}",
        engine.flooded_cells()
    );
    assert!(
        engine.collapsed > 0 || engine.drowned > 0,
        "collapsed {} drowned {}",
        engine.collapsed,
        engine.drowned
    );
}

#[test]
fn predator_drives_mole_deep() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        120,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.resident_out());
    for _ in 0..30 {
        if engine.dives > 0 {
            break;
        }
        let resident = engine.resident_pos();
        let fox = pt((resident.x + 4).min(38), resident.y.min(18));
        let head = ring_of(resident);
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[fox],
            meadow.fields(),
        );
    }
    assert!(engine.dives >= 1);
    assert!(engine.working_deep);
    assert!(
        engine.deep_witnesses >= 1,
        "ring company saw the dive"
    );
}

#[test]
fn sprint_at_nest_scatters() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        120,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.out > 0);
    let nest = engine.nest;
    tick(
        &mut engine,
        &meadow,
        nest,
        true,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
    assert!(engine.alarms >= 1);
    assert_eq!(engine.state, MoleEngineState::Scattered);
}

#[test]
fn flame_at_nest_scatters() {
    let mut meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        120,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let nest = engine.nest;
    meadow.flame[usize::from(nest.y) * 40 + usize::from(nest.x)] =
        5;
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
    assert!(engine.alarms >= 1);
}

#[test]
fn camped_predator_does_not_lock_out() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    let nest = engine.nest;
    for _ in 0..2400 {
        engine.on_tick(
            corner(),
            false,
            SunPhase::Dawn,
            Season::Autumn,
            Front::Rain,
            1,
            &[nest],
            meadow.fields(),
        );
    }
    assert!(engine.alarms >= 1);
    assert!(
        engine.dug_cells > 0,
        "digging resumes around it: {}",
        engine.dug_cells
    );
}

#[test]
fn heave_sign_read_verb() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let spot = pt(20, 10);
    for _ in 0..60 {
        engine.set_heave(spot, 9);
        tick(
            &mut engine,
            &meadow,
            spot,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.sign_reads, 1);
    assert_eq!(engine.sign_points, 8);
    assert!(engine.head_heave >= MOLE_SIGN_FRESH);
}

#[test]
fn ground_tour_verb() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let grounds = engine.grounds.clone();
    for ground in &grounds {
        tick(
            &mut engine,
            &meadow,
            *ground,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
    assert_eq!(engine.tour_mask.count_ones(), 6);
}

#[test]
fn run_follow_verb() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    for x in 5..=16u16 {
        engine.set_tunnel(pt(x, 10), 6);
    }
    for x in 5..=16u16 {
        tick(
            &mut engine,
            &meadow,
            pt(x, 10),
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    // Step off the run to bank it.
    engine.set_tunnel(pt(17, 10), 0);
    tick(
        &mut engine,
        &meadow,
        pt(17, 10),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.run_follows, 1);
    assert!(engine.run_points > 0);
}

#[test]
fn glyphs_colors_and_wash() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.glyph_at(engine.nest), Some('⌂'));
    assert_eq!(engine.glyph_at(engine.larder), Some('≋'));
    assert!(engine.strong_at(engine.nest));
    let ground = engine.grounds[0];
    assert!(engine.glyph_at(ground).is_some());
    assert!(engine.color_at(engine.nest).is_some());
    assert!(engine.wash_at(engine.nest).is_some());
    let spot = pt(20, 10);
    engine.set_hill(spot, 9);
    assert_eq!(engine.glyph_at(spot), Some('▲'));
    engine.set_hill(spot, 0);
    engine.set_heave(spot, 9);
    assert_eq!(engine.glyph_at(spot), Some('∿'));
    engine.set_heave(spot, 0);
    engine.set_tunnel(spot, 6);
    assert_eq!(engine.glyph_at(spot), Some('─'));
    engine.set_tunnel(spot, 2);
    assert_eq!(engine.glyph_at(spot), Some('·'));
    // Bare soil far from everything: no mark.
    let mut bare_spot = None;
    for y in 1..19u16 {
        for x in 1..39u16 {
            let point = pt(x, y);
            if engine.tunnel_at(point) == 0
                && engine.heave_at(point) == 0
                && engine.hill_at(point) == 0
                && !engine.is_ground(point)
            {
                bare_spot = Some(point);
            }
        }
    }
    let bare_spot = bare_spot.expect("some bare soil");
    assert_eq!(engine.glyph_at(bare_spot), None);
    assert_eq!(engine.wash_at(bare_spot), None);
}

#[test]
fn heave_weathers_down() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Day,
        Season::Summer,
        Front::Heatwave,
    );
    let spot = pt(20, 10);
    engine.set_heave(spot, 9);
    run(
        &mut engine,
        &meadow,
        300,
        SunPhase::Day,
        Season::Summer,
        Front::Heatwave,
    );
    assert!(
        engine.heave_at(spot) < 9,
        "heave faded to {}",
        engine.heave_at(spot)
    );
}

#[test]
fn hud_summary_and_rank() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Clear,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("[9]"), "hud {hud}");
    assert!(hud.contains("nest"));
    assert!(hud.contains("larder"));
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Mole:"));
    assert_eq!(engine.rank(), "Soil Stranger");
    engine.sign_reads = 1;
    assert_eq!(engine.rank(), "Heave Reader");
    engine.hill_witnesses = 1;
    assert_eq!(engine.rank(), "Hill Witness");
    engine.haul_witnesses = 1;
    assert_eq!(engine.rank(), "Haul Witness");
    engine.tours = 1;
    assert_eq!(engine.rank(), "Larder Keeper");
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    assert!(engine.toggle_view());
    assert_eq!(engine.toggles, 2);
}

#[test]
fn reset_keeps_view_clears_ledger() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run_ring(
        &mut engine,
        &meadow,
        600,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Rain,
    );
    engine.toggle_view();
    engine.reset(7, 40, 20);
    assert!(!engine.view);
    assert!(!engine.founded);
    assert_eq!(engine.caught, 0);
    assert_eq!(engine.seed, 7);
}

#[test]
fn worm_field_rich_vs_bare() {
    let meadow = Meadow::new();
    let mut rich = bare();
    run(
        &mut rich,
        &meadow,
        10,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    let rich_sum: u32 = rich
        .worm_field
        .iter()
        .map(|&w| u32::from(w))
        .sum();
    assert!(rich_sum > 0);
    let mut bare_meadow = Meadow::new();
    bare_meadow.flora = vec![0; 40 * 20];
    bare_meadow.level = vec![5; 40 * 20];
    bare_meadow.depth = vec![0; 40 * 20];
    let mut poor = bare();
    run(
        &mut poor,
        &bare_meadow,
        10,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(poor.grounds.len(), 6, "fallback grounds");
    let poor_sum: u32 = poor
        .worm_field
        .iter()
        .map(|&w| u32::from(w))
        .sum();
    assert!(poor_sum < rich_sum);
}

#[test]
fn condition_rides_the_larder() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        10,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    let before = engine.condition;
    run(
        &mut engine,
        &meadow,
        960,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(
        engine.condition > before,
        "condition {before} -> {} with {} stores",
        engine.condition,
        engine.stores()
    );
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..240 {
        game.state = GameState::Playing;
        game.season.season = Season::Autumn;
        game.season.front = Front::Rain;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 100;
        game.update();
    }
    assert!(game.mole.founded);
    assert!(game.mole.is_generated());
    assert_eq!(game.mole.grounds.len(), 6);
    let view = game.mole.view;
    assert_eq!(game.toggle_mole_view(), !view);
}

#[test]
fn aeration_feeds_back_into_flora() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.season.season = Season::Autumn;
    game.season.front = Front::Rain;
    game.season.season_ticks_left = 100_000;
    game.season.front_ticks_left = 100_000;
    game.shadow.cycle_tick = 100;
    game.update();
    assert!(game.mole.founded);
    // Founding hills queue aeration; the game
    // layer drains it into flora each tick.
    assert_eq!(game.mole.pending_aeration.len(), 0);
    let spot = pt(10, 10);
    let idx = 10 * 40 + 10;
    game.flora.density[idx] = 1;
    game.mole.pending_aeration.push(spot);
    game.state = GameState::Playing;
    game.update();
    assert!(
        game.flora.density[idx] >= 3,
        "aerated flora {}",
        game.flora.density[idx]
    );
    assert_eq!(game.mole.pending_aeration.len(), 0);
}

#[test]
fn save_state_round_trips_the_larder() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..120 {
        game.season.season = Season::Autumn;
        game.season.front = Front::Rain;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 100;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.mole.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_mole_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.mole.ticks, game.mole.ticks);
    assert_eq!(saved.mole.nest, game.mole.nest);
    assert_eq!(saved.mole.worms.len(), game.mole.worms.len());
    assert_eq!(saved.mole.family.len(), game.mole.family.len());
    assert_eq!(saved.mole.tunnels.len(), game.mole.tunnels.len());
}

#[test]
fn old_saves_without_mole_still_load() {
    let mut game = Game::new(
        40,
        20,
        false,
        'o',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    let path = std::env::temp_dir().join(format!(
        "snake_mole_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("mole");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.mole.founded);
    assert!(saved.mole.view);
}
