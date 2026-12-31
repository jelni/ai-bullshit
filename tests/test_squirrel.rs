//! Squirrel Engine tests: drey founding,
//! mast-tree circuit by kind, the scatter-
//! hoard year (spring kits and sprouting,
//! summer foraging, autumn hyper-hoarding,
//! winter dig-ups, forgetting, and theft),
//! alarm bark, scatters, witness / sign /
//! route / tour verbs, weather gating,
//! determinism, and game integration.

use snake_game::game::{
    CacheState, Difficulty, Front, Game, GameState,
    SQUIRREL_MAST_ACORN, SQUIRREL_MAST_HAZEL,
    SQUIRREL_MAST_PINECONE, SQUIRREL_SIGN_FRESH, SaveState,
    Season, SquirrelEngine, SquirrelEvent, SquirrelFields,
    SquirrelState, SunPhase, Theme, squirrel_comes_out,
    squirrel_dig_holds, squirrel_family, squirrel_gather_ticks,
    squirrel_mast_name, squirrel_mast_rate, squirrel_route_points,
    squirrel_speed,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A rich wood: thick flora, raised dry
/// ground to the north, a wet strip east.
struct Wood {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
}

impl Wood {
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

    fn fields(&self) -> SquirrelFields<'_> {
        SquirrelFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
        }
    }
}

fn bare() -> SquirrelEngine {
    let mut engine = SquirrelEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut SquirrelEngine,
    wood: &Wood,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<SquirrelEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        wood.fields(),
    )
}

fn tick_predators(
    engine: &mut SquirrelEngine,
    wood: &Wood,
    head: Point,
    season: Season,
    predators: &[Point],
) -> Vec<SquirrelEvent> {
    engine.on_tick(
        head,
        false,
        SunPhase::Day,
        season,
        Front::Clear,
        1,
        predators,
        wood.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

fn run(
    engine: &mut SquirrelEngine,
    wood: &Wood,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        tick(engine, wood, corner(), false, phase, season, front);
    }
}

/// A head cell in the watch ring of `center`.
fn ring_of(center: Point) -> Point {
    let x = if center.x <= 31 {
        center.x + 7
    } else {
        center.x - 7
    };
    pt(x, center.y.min(18))
}

#[test]
fn family_shape_and_pure_gates() {
    let (resident, kits, juveniles) =
        squirrel_family(42, Season::Spring);
    assert_eq!(resident, 1, "one resident adult");
    assert!((2..=4).contains(&kits), "spring kits {kits}");
    assert_eq!(juveniles, 0);
    assert!((2..=4).contains(&squirrel_family(42, Season::Summer).1));
    assert_eq!(squirrel_family(42, Season::Autumn).1, 0);
    assert!((1..=3).contains(&squirrel_family(42, Season::Autumn).2));
    assert_eq!(squirrel_family(42, Season::Winter).1, 0);
    assert_eq!(squirrel_family(42, Season::Winter).2, 0);
    // The hoarding year in pure functions.
    assert!(
        squirrel_gather_ticks(Season::Autumn)
            < squirrel_gather_ticks(Season::Summer)
    );
    assert!(
        squirrel_gather_ticks(Season::Summer)
            < squirrel_gather_ticks(Season::Spring)
    );
    assert!(
        squirrel_mast_rate(Season::Autumn)
            > squirrel_mast_rate(Season::Summer)
    );
    assert!(
        squirrel_mast_rate(Season::Winter)
            < squirrel_mast_rate(Season::Spring)
    );
    assert!(!squirrel_comes_out(Front::Storm));
    assert!(!squirrel_comes_out(Front::Gale));
    assert!(squirrel_comes_out(Front::Rain));
    assert!(squirrel_dig_holds(Front::Rain));
    assert!(squirrel_dig_holds(Front::Fog));
    assert!(!squirrel_dig_holds(Front::Clear));
    assert_eq!(squirrel_speed(0, Front::Clear), 2);
    assert_eq!(squirrel_speed(5, Front::Clear), 1);
    assert_eq!(squirrel_speed(0, Front::Snowfall), 1);
    assert_eq!(squirrel_mast_name(SQUIRREL_MAST_ACORN), "acorn");
    assert_eq!(squirrel_mast_name(SQUIRREL_MAST_HAZEL), "hazelnut");
    assert_eq!(
        squirrel_mast_name(SQUIRREL_MAST_PINECONE),
        "pinecone"
    );
    assert_eq!(squirrel_route_points(100, 9), 30, "capped");
    assert!(squirrel_route_points(16, 5) > 8);
}

#[test]
fn founding_picks_drey_perch_and_mixed_trees() {
    let wood = Wood::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &wood,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(events.iter().any(|event| matches!(
        event,
        SquirrelEvent::Founded { .. }
    )));
    assert_eq!(engine.trees.len(), 8, "canopy circuit");
    assert!(engine.trees_of_kind(SQUIRREL_MAST_ACORN) >= 2);
    assert!(engine.trees_of_kind(SQUIRREL_MAST_HAZEL) >= 2);
    assert!(engine.trees_of_kind(SQUIRREL_MAST_PINECONE) >= 2);
    assert!(engine.route_cells() > 20, "canopy routes worn");
    assert!(engine.is_drey(engine.drey));
    assert!(engine.is_perch(engine.perch));
    assert_ne!(engine.drey, engine.perch);
    let (resident, kits, juveniles) = engine.family_counts();
    assert_eq!(resident, 1);
    assert!((2..=4).contains(&kits));
    assert_eq!(juveniles, 0);
    assert!(engine.hud_label().contains("[8]"));
}

#[test]
fn autumn_hyper_hoarding_buries_many_scattered_caches() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        2400,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(
        engine.buried >= 20,
        "autumn buries many, got {}",
        engine.buried
    );
    assert!(engine.stores() >= 12, "stores {}", engine.stores());
    // Scattered, not clustered: holes spread
    // across the board and across mast kinds.
    let buried: Vec<_> = engine
        .caches
        .iter()
        .filter(|cache| cache.state == CacheState::Buried)
        .collect();
    let kinds: std::collections::HashSet<u8> =
        buried.iter().map(|cache| cache.kind).collect();
    assert_eq!(kinds.len(), 3, "all mast kinds hoarded");
    let xs: Vec<u16> = buried.iter().map(|cache| cache.pos.x).collect();
    let span = xs.iter().max().unwrap() - xs.iter().min().unwrap();
    assert!(span >= 12, "cache x-span {span} is scattered");
    for (i, a) in buried.iter().enumerate() {
        for b in &buried[i + 1..] {
            let dist = u32::from(a.pos.x.abs_diff(b.pos.x))
                + u32::from(a.pos.y.abs_diff(b.pos.y));
            assert!(dist >= 3, "no two holes crowd: {dist}");
        }
    }
    // Six caches were seeded at founding;
    // the rest were gathered this autumn.
    assert!(engine.gathered + 6 >= engine.buried);
}

#[test]
fn winter_retrieval_digs_up_remembered_caches() {
    let wood = Wood::new();
    let mut engine = bare();
    // Found in winter: a remembered store
    // (and some already forgotten) is seeded.
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    let stores_before = engine.stores();
    assert!(stores_before >= 5, "seeded stores {stores_before}");
    run(
        &mut engine,
        &wood,
        2400,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert!(
        engine.retrieved >= 3,
        "winter dig-ups {}",
        engine.retrieved
    );
    assert!(engine.eaten >= engine.retrieved);
    assert!(
        engine.stores() < stores_before,
        "stores drawn down {} -> {}",
        stores_before,
        engine.stores()
    );
}

#[test]
fn winter_forgets_and_spring_sprouts() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        1800,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    let stores_autumn = engine.stores();
    assert!(stores_autumn >= 10);
    // Winter turn: memory leaks.
    tick(
        &mut engine,
        &wood,
        corner(),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    let forgotten = engine.caches_in(CacheState::Forgotten);
    assert!(forgotten >= 1, "some caches forgotten");
    assert!(engine.forgotten >= 1);
    // Spring turn: forgotten sprout, kits born.
    let saplings_before = engine.sapling_cells();
    let events = tick(
        &mut engine,
        &wood,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert!(events.iter().any(|event| matches!(
        event,
        SquirrelEvent::Sprouted { .. }
    )));
    assert!(engine.sprouted >= u64::from(forgotten));
    assert!(engine.sapling_cells() > saplings_before);
    assert!(
        !engine.pending_sprouts.is_empty(),
        "sprouts queue for the flora"
    );
    assert_eq!(engine.caches_in(CacheState::Forgotten), 0);
    let (_r, kits, juveniles) = engine.family_counts();
    assert!((2..=4).contains(&kits), "spring kits {kits}");
    assert_eq!(juveniles, 0, "juveniles dispersed");
}

#[test]
fn thieves_rob_the_hoard() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        3600,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert!(
        engine.stolen >= 1,
        "jays rob caches over a winter, got {}",
        engine.stolen
    );
    assert!(engine.caches_in(CacheState::Stolen) >= 1);
}

#[test]
fn spring_kits_play_and_resident_forages() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        900,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.kit_plays >= 1, "kits play at the drey");
    assert!(engine.gathered >= 3, "resident forages");
    assert!(engine.eaten >= 1);
    assert_eq!(engine.buried, 0, "spring eats, does not hoard");
}

#[test]
fn summer_buries_every_third_nut() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        2400,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.gathered >= 9);
    assert!(engine.buried >= 2, "some summer burying");
    assert!(
        engine.buried < engine.gathered / 2,
        "summer mostly eats: {} buried of {} gathered",
        engine.buried,
        engine.gathered
    );
}

#[test]
fn alarm_bark_freezes_then_dashes_home() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.resident_out());
    let resident = engine.resident_pos();
    let predator = pt(
        (resident.x + 4).min(38),
        resident.y.min(18),
    );
    let mut barked = false;
    for _ in 0..5 {
        let events =
            tick_predators(&mut engine, &wood, corner(), Season::Summer, &[predator]);
        if events.iter().any(|event| matches!(
            event,
            SquirrelEvent::AlarmBark { .. }
        )) {
            barked = true;
        }
    }
    assert!(barked, "predator in bark range barks");
    assert_eq!(engine.state, SquirrelState::Alarmed);
    assert!(engine.barks >= 1);
    // Freeze ends, dash home, hide, then the
    // circuit resumes on its own.
    run(
        &mut engine,
        &wood,
        400,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.resident_out(), "resumes after the bark");
}

#[test]
fn bark_witness_verb_pays() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let resident = engine.resident_pos();
    let predator = pt((resident.x + 4).min(38), resident.y.min(18));
    let head = ring_of(resident);
    let mut paid = false;
    for _ in 0..5 {
        let events = tick_predators(
            &mut engine,
            &wood,
            head,
            Season::Summer,
            &[predator],
        );
        if events.iter().any(|event| matches!(
            event,
            SquirrelEvent::BarkWitness { points: 8, .. }
        )) {
            paid = true;
        }
    }
    assert!(paid, "quiet ring company hears the bark");
    assert_eq!(engine.bark_witnesses, 1);
    assert_eq!(engine.bark_points, 8);
}

#[test]
fn bury_witness_verb_pays() {
    let wood = Wood::new();
    let mut engine = bare();
    // Found first, then stand in the watch
    // ring of wherever the resident works:
    // follow it at ring distance each tick.
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    for _ in 0..2400 {
        let head = ring_of(engine.resident_pos());
        tick(
            &mut engine,
            &wood,
            head,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Clear,
        );
        if engine.bury_witnesses >= 1 {
            break;
        }
    }
    assert_eq!(engine.bury_witnesses, 1, "a bury witnessed");
    assert_eq!(engine.bury_points, 10);
}

#[test]
fn retrieval_witness_verb_pays() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    for _ in 0..3600 {
        let head = ring_of(engine.resident_pos());
        tick(
            &mut engine,
            &wood,
            head,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
        );
        if engine.retrieval_witnesses >= 1 {
            break;
        }
    }
    assert_eq!(
        engine.retrieval_witnesses, 1,
        "a dig-up witnessed"
    );
    assert_eq!(engine.retrieval_points, 12);
}

#[test]
fn fresh_dig_sign_read_verb_pays() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let spot = pt(20, 10);
    engine.set_dig(spot, 9);
    assert!(engine.dig_at(spot) >= SQUIRREL_SIGN_FRESH);
    for _ in 0..60 {
        engine.set_dig(spot, 9);
        tick(
            &mut engine,
            &wood,
            spot,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.sign_reads, 1);
    assert_eq!(engine.sign_points, 8);
}

#[test]
fn running_a_canopy_route_pays_by_span() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    for x in 5..20u16 {
        engine.set_route(pt(x, 10), 8);
    }
    for x in 5..20u16 {
        tick(
            &mut engine,
            &wood,
            pt(x, 10),
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    tick(
        &mut engine,
        &wood,
        pt(20, 15),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.route_runs, 1);
    assert!(engine.route_points >= 10);
}

#[test]
fn touring_every_mast_tree_pays_once_per_outing() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let trees = engine.trees.clone();
    for tree in &trees {
        tick(
            &mut engine,
            &wood,
            *tree,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
    // Latched: touring again this outing pays
    // nothing more.
    for tree in &trees {
        tick(
            &mut engine,
            &wood,
            *tree,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
}

#[test]
fn sprint_at_the_drey_scatters_the_family() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.out > 0);
    let drey = engine.drey;
    let events = tick(
        &mut engine,
        &wood,
        drey,
        true,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(events.iter().any(|event| matches!(
        event,
        SquirrelEvent::Scattered { .. }
    )));
    assert_eq!(engine.out, 0, "everyone in");
    assert_eq!(engine.state, SquirrelState::Scattered);
}

#[test]
fn predator_at_the_drey_scatters_but_not_elsewhere() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    // Far predator: no scatter (may bark).
    tick_predators(
        &mut engine,
        &wood,
        corner(),
        Season::Summer,
        &[pt(1, 1)],
    );
    assert_eq!(engine.alarms, 0);
    let drey = engine.drey;
    let events = tick_predators(
        &mut engine,
        &wood,
        corner(),
        Season::Summer,
        &[drey],
    );
    assert!(events.iter().any(|event| matches!(
        event,
        SquirrelEvent::Scattered { .. }
    )));
    assert_eq!(engine.out, 0);
}

#[test]
fn flame_at_the_drey_scatters_the_family() {
    let mut wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        60,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.out > 0);
    let drey = engine.drey;
    wood.flame[usize::from(drey.y) * 40 + usize::from(drey.x)] = 5;
    let events = tick(
        &mut engine,
        &wood,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(events.iter().any(|event| matches!(
        event,
        SquirrelEvent::Scattered { .. }
    )));
    assert_eq!(engine.out, 0);
}

#[test]
fn storm_shelters_but_rain_hoards() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        300,
        SunPhase::Day,
        Season::Autumn,
        Front::Storm,
    );
    assert_eq!(engine.out, 0, "storm shelters the drey");
    let mut rainy = bare();
    run(
        &mut rainy,
        &wood,
        1200,
        SunPhase::Day,
        Season::Autumn,
        Front::Rain,
    );
    assert!(rainy.buried > 6, "rain is hoarding weather");
}

#[test]
fn night_is_the_drey() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        120,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    run(
        &mut engine,
        &wood,
        300,
        SunPhase::Night,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.out, 0, "diurnal: night in the drey");
}

#[test]
fn full_year_turns() {
    let wood = Wood::new();
    let mut engine = bare();
    for season in [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
        Season::Spring,
    ] {
        run(
            &mut engine,
            &wood,
            900,
            SunPhase::Day,
            season,
            Front::Clear,
        );
    }
    assert!(engine.buried >= 10, "autumn hoard buried");
    assert!(engine.retrieved >= 1, "winter dig-ups");
    assert!(engine.sprouted >= 1, "spring sprouting");
    assert!(engine.litters >= 2, "two springs of kits");
    assert!(engine.dispersals >= 1);
}

#[test]
fn condition_rides_the_hoard() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        2400,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert!(
        engine.condition >= 60,
        "full hoard, good condition {}",
        engine.condition
    );
    assert!(engine.peak_caches >= 12);
}

#[test]
fn same_seed_same_drey_and_hoard() {
    let wood = Wood::new();
    let mut a = bare();
    let mut b = bare();
    for engine in [&mut a, &mut b] {
        run(
            engine,
            &wood,
            1500,
            SunPhase::Day,
            Season::Autumn,
            Front::Clear,
        );
    }
    assert_eq!(a.drey, b.drey);
    assert_eq!(a.trees, b.trees);
    assert_eq!(a.buried, b.buried);
    assert_eq!(a.caches.len(), b.caches.len());
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn glyphs_colors_and_wash_read() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        120,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.glyph_at(engine.drey), Some('⌂'));
    assert!(engine.strong_at(engine.drey));
    let tree = engine.trees[0];
    assert!(matches!(
        engine.glyph_at(tree),
        Some('♣' | '♧' | '▲')
    ));
    assert!(engine.color_at(tree).is_some());
    assert!(engine.wash_at(tree).is_some());
    let spot = pt(20, 10);
    engine.plant_cache(spot, SQUIRREL_MAST_ACORN, CacheState::Buried);
    assert_eq!(engine.glyph_at(spot), Some('•'));
    engine.plant_cache(
        pt(22, 10),
        SQUIRREL_MAST_HAZEL,
        CacheState::Forgotten,
    );
    assert_eq!(engine.glyph_at(pt(22, 10)), Some('◌'));
    assert!(engine.wash_at(spot).is_some());
    assert!(engine.summary_lines()[0].contains("Squirrel"));
    assert_eq!(engine.rank(), "Cache Stranger");
}

#[test]
fn rank_climbs_with_verbs() {
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        5,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    engine.sign_reads = 1;
    assert_eq!(engine.rank(), "Dig-Sign Reader");
    engine.bark_witnesses = 1;
    assert_eq!(engine.rank(), "Bark Listener");
    engine.bury_witnesses = 1;
    assert_eq!(engine.rank(), "Bury Witness");
    engine.retrieval_witnesses = 1;
    assert_eq!(engine.rank(), "Dig-Up Witness");
    engine.tours = 1;
    assert_eq!(engine.rank(), "Cache Keeper");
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
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.update();
    }
    assert!(game.squirrel.founded);
    assert!(game.squirrel.is_generated());
    assert_eq!(game.squirrel.trees.len(), 8);
    let view = game.squirrel.view;
    assert_eq!(game.toggle_squirrel_view(), !view);
}

#[test]
fn sprouts_feed_back_into_flora() {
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
    // One tick to found, then stage a forgotten
    // cache and turn spring: flora must rise
    // where the sapling sprouts.
    game.season.season = Season::Winter;
    game.season.front = Front::Clear;
    game.season.season_ticks_left = 100_000;
    game.season.front_ticks_left = 100_000;
    game.update();
    assert!(game.squirrel.founded);
    let spot = pt(10, 10);
    game.squirrel.plant_cache(
        spot,
        SQUIRREL_MAST_ACORN,
        CacheState::Forgotten,
    );
    let idx = 10 * 40 + 10;
    game.flora.density[idx] = 1;
    game.state = GameState::Playing;
    game.season.season = Season::Spring;
    game.update();
    assert!(
        game.flora.density[idx] >= 4,
        "sapling raised flora to {}",
        game.flora.density[idx]
    );
    assert_eq!(game.squirrel.pending_sprouts.len(), 0);
}

#[test]
fn save_state_round_trips_the_hoard() {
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
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.squirrel.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_squirrel_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.squirrel.ticks, game.squirrel.ticks);
    assert_eq!(saved.squirrel.drey, game.squirrel.drey);
    assert_eq!(saved.squirrel.caches.len(), game.squirrel.caches.len());
    assert_eq!(saved.squirrel.family.len(), game.squirrel.family.len());
}

#[test]
fn old_saves_without_squirrel_still_load() {
    // A save JSON with no squirrel field at all
    // deserializes with a default engine.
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
        "snake_squirrel_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("squirrel");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.squirrel.founded);
    assert!(saved.squirrel.view);
}

#[test]
fn camped_predator_does_not_lock_out_the_drey() {
    // A roosting owl on the same best cover
    // scatters the family once; after the hide
    // the resident works around it instead of
    // being scattered on every outing forever.
    let wood = Wood::new();
    let mut engine = bare();
    run(
        &mut engine,
        &wood,
        60,
        SunPhase::Day,
        Season::Autumn,
        Front::Clear,
    );
    let drey = engine.drey;
    for _ in 0..1800 {
        tick_predators(
            &mut engine,
            &wood,
            corner(),
            Season::Autumn,
            &[drey],
        );
    }
    assert!(engine.alarms >= 1, "camped predator scatters");
    assert!(
        engine.gathered >= 3,
        "but the hoarding resumes: gathered {}",
        engine.gathered
    );
}
