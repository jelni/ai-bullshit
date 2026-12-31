//! Boar Engine tests: site founding, feeding
//! grounds by kind (mast from the squirrels'
//! field, worms from the moles'), the sounder
//! year (farrowing, file-following, weaning,
//! dispersal, rut), rooting with real flora
//! feedback, wallow-and-rub, the stand and
//! the telegraphed charge, witness / sign /
//! trail / tour verbs, determinism, and game
//! integration.

use snake_game::game::{
    BOAR_GROUND_BEECH, BOAR_GROUND_OAK, BOAR_GROUND_ORCHARD,
    BOAR_GROUND_REED, BOAR_GROUND_ROOT_MEADOW, BOAR_GROUND_WORM,
    BoarEngine, BoarEngineState, BoarEvent, BoarFields, BoarRole,
    Difficulty, Front, Game, GameState, SaveState, Season,
    SunPhase, Theme, boar_activity, boar_food_name, boar_forages,
    boar_ground_name, boar_heat_rate, boar_root_chance,
    boar_sounder, boar_trail_points,
};
use snake_game::keys::{Key, handle_key_event};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Rich sounder land: thick flora, a shallow
/// reed strip east, a mast block around
/// (10, 5), and a worm block around (22, 12).
struct Land {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    mast: Vec<u8>,
    worms: Vec<u8>,
    moisture: Vec<u8>,
}

impl Land {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        let mut mast = vec![0u8; 40 * 20];
        let mut worms = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(10 - y / 3).unwrap_or(0);
                if x >= 34 {
                    depth[y * 40 + x] = 1;
                }
                if (8..=12).contains(&x) && (3..=7).contains(&y) {
                    mast[y * 40 + x] = 7;
                }
                if (20..=25).contains(&x)
                    && (10..=14).contains(&y)
                {
                    worms[y * 40 + x] = 7;
                }
            }
        }
        Self {
            flora: vec![8; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
            mast,
            worms,
            moisture: vec![6; 40 * 20],
        }
    }

    fn fields(&self) -> BoarFields<'_> {
        BoarFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            mast: &self.mast,
            worms: &self.worms,
            moisture: &self.moisture,
        }
    }
}

fn bare() -> BoarEngine {
    let mut engine = BoarEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut BoarEngine,
    land: &Land,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<BoarEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        &[],
        land.fields(),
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
    engine: &mut BoarEngine,
    land: &Land,
    ticks: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
) {
    for _ in 0..ticks {
        tick(engine, land, corner(), false, phase, season, front);
    }
}

/// Run ring-followed until a condition holds
/// or the tick budget runs out.
fn run_until(
    engine: &mut BoarEngine,
    land: &Land,
    budget: u32,
    phase: SunPhase,
    season: Season,
    front: Front,
    done: impl Fn(&BoarEngine) -> bool,
) {
    for _ in 0..budget {
        if done(engine) {
            break;
        }
        let head = ring_of(engine.center);
        tick(engine, land, head, false, phase, season, front);
    }
}

#[test]
fn founding_claims_sites_and_six_grounds() {
    let land = Land::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(events.iter().any(|event| matches!(
        event,
        BoarEvent::Founded { grounds: 6 }
    )));
    assert_eq!(engine.grounds.len(), 6);
    for kind in [
        BOAR_GROUND_OAK,
        BOAR_GROUND_BEECH,
        BOAR_GROUND_ROOT_MEADOW,
        BOAR_GROUND_REED,
        BOAR_GROUND_ORCHARD,
        BOAR_GROUND_WORM,
    ] {
        assert_eq!(engine.grounds_of_kind(kind), 1, "kind {kind}");
    }
    assert!(engine.is_nest(engine.nest));
    assert!(engine.is_thicket(engine.thicket));
    assert!(engine.is_wallow(engine.wallow));
    assert!(!engine.rub_trees.is_empty(), "rubbing trees");
    assert!(engine.trail_cells() > 10, "trails worn");
    assert!(engine.mud_cells() > 0, "wallow mud churned");
    assert!(engine.scent_cells() > 0, "sites scented");
}

#[test]
fn mast_ground_follows_the_mast_field() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let oak = engine
        .grounds
        .iter()
        .zip(&engine.ground_kinds)
        .find(|(_, kind)| **kind == BOAR_GROUND_OAK)
        .map(|(ground, _)| *ground)
        .expect("oak ground");
    // Inside or beside the staged mast block.
    assert!(
        (5..=15).contains(&oak.x) && (1..=10).contains(&oak.y),
        "oak at ({},{})",
        oak.x,
        oak.y
    );
}

#[test]
fn worm_ground_follows_the_worm_field() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let worm = engine
        .grounds
        .iter()
        .zip(&engine.ground_kinds)
        .find(|(_, kind)| **kind == BOAR_GROUND_WORM)
        .map(|(ground, _)| *ground)
        .expect("worm ground");
    assert!(
        (17..=28).contains(&worm.x) && (7..=17).contains(&worm.y),
        "worm pasture at ({},{})",
        worm.x,
        worm.y
    );
}

#[test]
fn sounder_shape_by_season() {
    let (sows, yearlings, piglets, boar) =
        boar_sounder(42, Season::Spring);
    assert_eq!(sows, 3);
    assert_eq!(yearlings, 2);
    assert!((4..=6).contains(&piglets));
    assert!(!boar, "no old boar in spring");
    let (_, _, winter_piglets, winter_boar) =
        boar_sounder(42, Season::Winter);
    assert_eq!(winter_piglets, 0);
    assert!(winter_boar, "old boar joins for the rut");
}

#[test]
fn spring_piglets_hidden_then_follow() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        30,
        SunPhase::Dusk,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.sounder_counts().2 >= 4, "humbugs born");
    assert!(
        !engine.piglets_following,
        "hidden in the nest first"
    );
    run_until(
        &mut engine,
        &land,
        4000,
        SunPhase::Dusk,
        Season::Spring,
        Front::Clear,
        |engine| engine.piglets_following,
    );
    assert!(engine.piglets_following, "then follow in file");
}

#[test]
fn piglet_file_witness_pays_once_per_cooldown() {
    let land = Land::new();
    let mut engine = bare();
    run_until(
        &mut engine,
        &land,
        12000,
        SunPhase::Dusk,
        Season::Spring,
        Front::Clear,
        |engine| engine.piglet_witnesses >= 1,
    );
    assert_eq!(engine.piglet_witnesses, 1);
    assert!(engine.piglet_points >= 15);
}

#[test]
fn autumn_weans_and_winter_disperses_and_ruts() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        100,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    run(
        &mut engine,
        &land,
        100,
        SunPhase::Dusk,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.weaned, "autumn weaning");
    assert_eq!(engine.weanings, 1);
    run_until(
        &mut engine,
        &land,
        12000,
        SunPhase::Dusk,
        Season::Winter,
        Front::Clear,
        |engine| engine.rut_displays >= 1,
    );
    assert_eq!(engine.sounder_counts().2, 0, "piglets graduated");
    assert_eq!(engine.sounder_counts().3, 1, "old boar present");
    assert!(engine.dispersals >= 1, "young males dispersed");
    assert!(engine.rut_displays >= 1, "rut display");
    assert!(engine.mock_charges >= 1, "mock charge in rut");
}

#[test]
fn spring_sends_old_boar_off() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        100,
        SunPhase::Dusk,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.sounder_counts().3, 1);
    run(
        &mut engine,
        &land,
        100,
        SunPhase::Dusk,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.sounder_counts().3, 0, "boar left");
    assert_eq!(engine.boar_departures, 1);
    assert!(engine.sounder_counts().2 >= 4, "new litter");
}

#[test]
fn rooting_queues_flora_dip_and_regrowth() {
    let land = Land::new();
    let mut engine = bare();
    run_until(
        &mut engine,
        &land,
        8000,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        |engine| engine.rooted_cells >= 3,
    );
    assert!(engine.root_bouts >= 1);
    assert!(engine.rooted_cells >= 3, "cells turned");
    assert!(engine.flora_dips >= 3, "dips queued");
    assert!(
        !engine.pending_flora_dip.is_empty(),
        "dip queue holds rooted cells"
    );
    assert!(engine.fresh_rooting_cells() > 0, "fresh sign");
    // Regrowth arrives after its delay.
    run(
        &mut engine,
        &land,
        2000,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.flora_boosts >= 1, "enriched regrowth queued");
    assert_ne!(engine.pending_flora_boost, [] as [Point; 0]);
}

#[test]
fn rooting_does_not_cover_the_board() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        6000,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        engine.rooting_cells() < 400,
        "rooting cells {} of 800",
        engine.rooting_cells()
    );
    assert!(engine.feeds >= 1, "rooting feeds");
}

#[test]
fn root_chance_rewards_moisture_and_autumn_mast() {
    let dry = boar_root_chance(
        BOAR_GROUND_ROOT_MEADOW,
        50,
        0,
        Season::Summer,
    );
    let moist = boar_root_chance(
        BOAR_GROUND_ROOT_MEADOW,
        50,
        9,
        Season::Summer,
    );
    assert!(moist > dry, "soft soil roots richer");
    let spring_oak =
        boar_root_chance(BOAR_GROUND_OAK, 50, 6, Season::Spring);
    let autumn_oak =
        boar_root_chance(BOAR_GROUND_OAK, 50, 6, Season::Autumn);
    assert!(autumn_oak > spring_oak, "mast fall feeds");
}

#[test]
fn summer_heat_wallows_then_rubs() {
    let land = Land::new();
    let mut engine = bare();
    run_until(
        &mut engine,
        &land,
        12000,
        SunPhase::Day,
        Season::Summer,
        Front::Heatwave,
        |engine| engine.rubs >= 1,
    );
    assert!(engine.wallows >= 1, "wallowed in heat");
    assert!(engine.rubs >= 1, "rubbed after");
    assert!(engine.mud_coat > 0, "mud caked");
    assert!(engine.rub_sign_cells() > 0, "rub sign left");
}

#[test]
fn wallow_rub_witness_pays() {
    let land = Land::new();
    let mut engine = bare();
    run_until(
        &mut engine,
        &land,
        12000,
        SunPhase::Day,
        Season::Summer,
        Front::Heatwave,
        |engine| engine.wallow_witnesses >= 1,
    );
    assert_eq!(engine.wallow_witnesses, 1);
    assert!(engine.wallow_points >= 14);
}

#[test]
fn heat_rate_peaks_summer_midday_heatwave() {
    assert_eq!(
        boar_heat_rate(SunPhase::Day, Season::Summer, Front::Heatwave),
        6
    );
    assert_eq!(
        boar_heat_rate(SunPhase::Night, Season::Winter, Front::Clear),
        0
    );
}

#[test]
fn lone_predator_draws_telegraphed_charge() {
    let land = Land::new();
    let mut engine = bare();
    let mut saw_telegraph = false;
    for _ in 0..6000 {
        if engine.charges >= 1
            && !engine.pending_predator_scatter.is_empty()
        {
            break;
        }
        let center = engine.center;
        let fox = pt(
            if center.x <= 36 {
                center.x + 2
            } else {
                center.x - 2
            },
            center.y,
        );
        let events = engine.on_tick(
            corner(),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[fox],
            land.fields(),
        );
        if events.iter().any(|event| {
            matches!(event, BoarEvent::ChargeTelegraph { .. })
        }) {
            saw_telegraph = true;
        }
    }
    assert!(saw_telegraph, "charge telegraphed first");
    assert!(engine.charges >= 1, "then charged");
    assert!(
        !engine.pending_predator_scatter.is_empty(),
        "rush path queued to bolt foxes"
    );
}

#[test]
fn charge_witness_pays_from_watch_ring() {
    let land = Land::new();
    let mut engine = bare();
    for _ in 0..6000 {
        if engine.charge_witnesses >= 1 {
            break;
        }
        let center = engine.center;
        let head = ring_of(center);
        let fox = pt(
            if center.x <= 36 {
                center.x + 2
            } else {
                center.x - 2
            },
            center.y,
        );
        engine.on_tick(
            head,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[fox],
            land.fields(),
        );
    }
    assert_eq!(engine.charge_witnesses, 1);
    assert!(engine.charge_points >= 16);
}

#[test]
fn wolf_pack_bunches_the_stand() {
    let land = Land::new();
    let mut engine = bare();
    for _ in 0..6000 {
        if engine.stands >= 1 {
            break;
        }
        let center = engine.center;
        let wolves = [
            pt(
                if center.x <= 32 {
                    center.x + 5
                } else {
                    center.x - 5
                },
                center.y,
            ),
            pt(
                if center.x <= 32 {
                    center.x + 6
                } else {
                    center.x - 6
                },
                center.y.min(18),
            ),
        ];
        engine.on_tick(
            corner(),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &wolves,
            &[],
            land.fields(),
        );
    }
    assert!(engine.stands >= 1, "pack answered by stand");
    assert_eq!(engine.charges, 0, "no charge at the pack");
}

#[test]
fn sprint_at_sounder_draws_charge_or_scatter() {
    let land = Land::new();
    let mut engine = bare();
    for _ in 0..6000 {
        if engine.charges >= 1 || engine.alarms >= 1 {
            break;
        }
        let center = engine.center;
        tick(
            &mut engine,
            &land,
            center,
            true,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(
        engine.charges >= 1 || engine.alarms >= 1,
        "sprint answered"
    );
}

#[test]
fn storm_shelters_without_rooting() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Dusk,
        Season::Summer,
        Front::Storm,
    );
    assert!(engine.shelters >= 1);
    assert_eq!(engine.root_bouts, 0);
    assert_eq!(engine.state, BoarEngineState::Sheltering);
}

#[test]
fn gale_also_shelters() {
    assert!(!boar_forages(Front::Gale));
    assert!(!boar_forages(Front::Storm));
    assert!(boar_forages(Front::Rain));
}

#[test]
fn activity_is_crepuscular_and_nocturnal() {
    assert!(boar_activity(SunPhase::Dusk) > boar_activity(SunPhase::Day));
    assert!(
        boar_activity(SunPhase::Night) > boar_activity(SunPhase::Day)
    );
    assert_eq!(boar_activity(SunPhase::Dusk), 1000);
}

#[test]
fn sign_read_pays_on_fresh_rooting() {
    let land = Land::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let spot = pt(5, 5);
    for _ in 0..60 {
        engine.set_rooting(spot, 9);
        tick(
            &mut engine,
            &land,
            spot,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.sign_reads, 1);
    assert!(engine.sign_points >= 8);
}

#[test]
fn trail_follow_pays_by_span_capped() {
    assert_eq!(boar_trail_points(100, 9), 30, "capped");
    assert!(boar_trail_points(16, 7) > boar_trail_points(8, 4));
    let land = Land::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    // Walk a painted trail, then step off it.
    for x in 5..=16u16 {
        engine.set_trail(pt(x, 5), 8);
    }
    for x in 5..=16u16 {
        tick(
            &mut engine,
            &land,
            pt(x, 5),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
    }
    // Step off the trail to bank the follow.
    for _ in 0..3 {
        engine.set_trail(pt(17, 5), 0);
        tick(
            &mut engine,
            &land,
            pt(17, 5),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
        if engine.trail_follows >= 1 {
            break;
        }
    }
    assert!(engine.trail_follows >= 1, "trail followed");
    assert!(engine.trail_points > 0 && engine.trail_points <= 30);
}

#[test]
fn ground_tour_latches_once_per_outing() {
    let land = Land::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let grounds = engine.grounds.clone();
    for _ in 0..2 {
        for ground in &grounds {
            tick(
                &mut engine,
                &land,
                *ground,
                false,
                SunPhase::Night,
                Season::Summer,
                Front::Clear,
            );
        }
    }
    assert_eq!(engine.tours, 1, "latched");
    assert!(engine.tour_points >= 14);
}

#[test]
fn ground_and_food_names_cover_kinds() {
    assert_eq!(boar_ground_name(BOAR_GROUND_OAK), "oak mast");
    assert_eq!(boar_ground_name(BOAR_GROUND_WORM), "earthworm pasture");
    assert_eq!(boar_food_name(BOAR_GROUND_OAK), "acorns");
    assert_eq!(boar_food_name(BOAR_GROUND_WORM), "earthworms");
}

#[test]
fn glyphs_distinguish_roles() {
    let land = Land::new();
    let mut engine = bare();
    run_until(
        &mut engine,
        &land,
        8000,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        |engine| !engine.hidden,
    );
    let mut seen = Vec::new();
    for boar in &engine.sounder {
        if boar.present
            && !boar.hidden
            && let Some(glyph) = engine.glyph_at(boar.pos)
        {
            seen.push((boar.role, glyph));
        }
    }
    assert!(
        seen.iter()
            .any(|(role, glyph)| *role == BoarRole::Matriarch
                && *glyph == 'B'),
        "matriarch glyph: {seen:?}"
    );
    assert!(
        seen.iter()
            .any(|(role, glyph)| *role == BoarRole::Piglet
                && *glyph == '≡'),
        "striped piglet glyph: {seen:?}"
    );
    assert!(engine.glyph_at(engine.nest).is_some());
    assert!(engine.glyph_at(engine.wallow).is_some());
    assert!(engine.wash_at(engine.wallow).is_some());
    assert!(engine.strong_at(engine.nest));
}

#[test]
fn hud_and_summary_and_rank_read() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        500,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("🐗"), "{hud}");
    assert!(hud.contains("[F4]"), "{hud}");
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Boar:"), "{}", summary[0]);
    assert_ne!(engine.rank(), "");
}

#[test]
fn deterministic_same_seed_same_sounder() {
    let land = Land::new();
    let mut a = bare();
    let mut b = bare();
    for engine in [&mut a, &mut b] {
        run(
            engine,
            &land,
            3000,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(a.nest, b.nest);
    assert_eq!(a.thicket, b.thicket);
    assert_eq!(a.wallow, b.wallow);
    assert_eq!(a.grounds, b.grounds);
    assert_eq!(a.rooted_cells, b.rooted_cells);
    assert_eq!(a.feeds, b.feeds);
    assert_eq!(a.center, b.center);
}

#[test]
fn reset_keeps_view_clears_ledger() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        1000,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    engine.view = false;
    engine.reset(7, 40, 20);
    assert!(!engine.view, "overlay kept");
    assert_eq!(engine.root_bouts, 0);
    assert!(!engine.founded);
    assert!(engine.toggle_view());
    assert_eq!(engine.toggles, 1);
}

#[test]
fn sparse_board_still_founds() {
    let land = Land {
        flora: vec![0; 40 * 20],
        flame: vec![0; 40 * 20],
        level: vec![5; 40 * 20],
        ice: vec![0; 40 * 20],
        depth: vec![0; 40 * 20],
        mast: vec![0; 40 * 20],
        worms: vec![0; 40 * 20],
        moisture: vec![4; 40 * 20],
    };
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        200,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert_eq!(engine.grounds.len(), 6);
    assert_ne!(engine.rub_trees, [] as [Point; 0]);
}

#[test]
fn charges_are_cooldown_gated() {
    let land = Land::new();
    let mut engine = bare();
    // A fox glued to the sounder for a long
    // stretch must not mean constant charges.
    for _ in 0..3000 {
        let center = engine.center;
        let fox = pt(
            if center.x <= 36 {
                center.x + 2
            } else {
                center.x - 2
            },
            center.y,
        );
        engine.on_tick(
            corner(),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[fox],
            land.fields(),
        );
    }
    assert!(engine.charges >= 1);
    assert!(
        engine.charges <= 5,
        "charges {} in 3000 ticks",
        engine.charges
    );
}

#[test]
fn game_integration_founds_and_roots() {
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
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.lives = 99;
    game.state = GameState::Playing;
    for _ in 0..900 {
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
        game.season.season = Season::Summer;
        game.season.front = Front::Clear;
        game.season.intensity = 1;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 1250;
        game.is_sprinting = false;
        game.update();
        if game.boar.founded && game.boar.root_bouts >= 1 {
            break;
        }
    }
    assert!(game.boar.founded, "sounder founded in game");
    assert_eq!(game.boar.grounds.len(), 6);
    assert!(game.boar.root_bouts >= 1, "rooting in game");
    assert!(game.boar.piglets_following);
}

#[test]
fn f4_toggles_boar_view_playing_and_paused() {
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
    let before = game.boar.view;
    handle_key_event(Key::F(4), &mut game);
    assert_ne!(game.boar.view, before, "F4 playing");
    game.state = GameState::Paused;
    handle_key_event(Key::F(4), &mut game);
    assert_eq!(game.boar.view, before, "F4 paused");
    assert!(game.boar.toggles >= 2);
}

#[test]
fn save_state_round_trips_boar() {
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
    for _ in 0..200 {
        game.season.season = Season::Summer;
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 1250;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.boar.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_boar_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.boar.ticks, game.boar.ticks);
    assert_eq!(saved.boar.nest, game.boar.nest);
    assert_eq!(saved.boar.sounder.len(), game.boar.sounder.len());
    assert_eq!(saved.boar.rooting.len(), game.boar.rooting.len());
}

#[test]
fn old_save_without_boar_defaults() {
    // A save JSON with no boar field at all
    // must still load (serde default).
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
        "snake_boar_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("boar");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.boar.founded);
    assert!(saved.boar.view);
}

#[test]
fn audio_and_announcement_kinds_exist() {
    use snake_game::accessibility::AnnouncementKind;
    use snake_game::audio::AudioEvent;
    let event = AudioEvent::Boar {
        moment: 2,
        detail: 12,
    };
    assert_eq!(event.name(), "boar");
    assert!(!event.notes().is_empty());
    let kind = AnnouncementKind::Boar;
    assert!(matches!(kind, AnnouncementKind::Boar));
}
