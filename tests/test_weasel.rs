//! Weasel Engine tests: den founding,
//! hunting grounds by kind (the warren from
//! real rabbits), the household year (mate,
//! kits, dispersal), the coat moult and
//! camouflage, bounding, burrow dives,
//! war-dance, caching, weather shelter,
//! predator freeze/scatter, witness / scent /
//! run / tour verbs, determinism, and game
//! integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, SaveState, Season,
    SunPhase, Theme, WEASEL_GROUND_HEDGEROW, WEASEL_GROUND_MARSH,
    WEASEL_GROUND_MEADOW, WEASEL_GROUND_WALL,
    WEASEL_GROUND_WARREN, WEASEL_GROUND_WOODPILE, WeaselCoat,
    WeaselEngine, WeaselEngineState, WeaselEvent, WeaselFields,
    weasel_activity, weasel_camo, weasel_coat_target,
    weasel_family, weasel_ground_name, weasel_hunt_chance,
    weasel_hunts, weasel_prey_name, weasel_run_points,
};
use snake_game::keys::{Key, handle_key_event};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Rich circuit land: thick flora, a shallow
/// marsh strip east, and a rabbit colony
/// around (10, 5) for the warren ground.
struct Land {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    rabbits: Vec<u8>,
}

impl Land {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        let mut rabbits = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(10 - y / 3).unwrap_or(0);
                if x >= 34 {
                    depth[y * 40 + x] = 1;
                }
                if (8..=12).contains(&x) && (3..=7).contains(&y) {
                    rabbits[y * 40 + x] = 6;
                }
            }
        }
        Self {
            flora: vec![8; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
            rabbits,
        }
    }

    fn fields(&self) -> WeaselFields<'_> {
        WeaselFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            rabbits: &self.rabbits,
        }
    }
}

fn bare() -> WeaselEngine {
    let mut engine = WeaselEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut WeaselEngine,
    land: &Land,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<WeaselEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        0,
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
    engine: &mut WeaselEngine,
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

/// Found in summer and make the warren the
/// only rich ground, so the circuit dives.
fn warren_engine(land: &Land) -> WeaselEngine {
    let mut engine = bare();
    run(
        &mut engine,
        land,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    for (i, prey) in engine.ground_prey.iter_mut().enumerate() {
        *prey = if engine.ground_kinds[i] == WEASEL_GROUND_WARREN {
            80
        } else {
            0
        };
    }
    engine.hunger = 80;
    engine
}

#[test]
fn founding_claims_den_larder_and_six_grounds() {
    let land = Land::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &land,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(events.iter().any(|event| matches!(
        event,
        WeaselEvent::Founded { grounds: 6 }
    )));
    assert_eq!(engine.grounds.len(), 6);
    for kind in [
        WEASEL_GROUND_WARREN,
        WEASEL_GROUND_MEADOW,
        WEASEL_GROUND_HEDGEROW,
        WEASEL_GROUND_WALL,
        WEASEL_GROUND_MARSH,
        WEASEL_GROUND_WOODPILE,
    ] {
        assert_eq!(engine.grounds_of_kind(kind), 1, "kind {kind}");
    }
    assert!(engine.is_den(engine.den));
    assert!(engine.is_larder(engine.larder_pos));
    assert_ne!(engine.posts.len(), 0);
    assert!(engine.run_cells() > 10, "runs worn");
    assert!(engine.scent_cells() > 0, "posts marked");
    assert!(engine.coat_sign_cells() > 0, "hair at den");
}

#[test]
fn warren_ground_follows_the_rabbits() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let warren = engine
        .grounds
        .iter()
        .zip(&engine.ground_kinds)
        .find(|(_, kind)| **kind == WEASEL_GROUND_WARREN)
        .map(|(ground, _)| *ground)
        .expect("warren ground");
    // Inside or beside the staged colony.
    assert!(
        (6..=14).contains(&warren.x) && (1..=9).contains(&warren.y),
        "warren at ({},{})",
        warren.x,
        warren.y
    );
    assert_eq!(weasel_ground_name(WEASEL_GROUND_WARREN), "rabbit warren");
    assert_eq!(weasel_prey_name(WEASEL_GROUND_WARREN), "rabbit");
    assert_eq!(weasel_prey_name(WEASEL_GROUND_MEADOW), "vole");
}

#[test]
fn family_shape_by_season() {
    assert_eq!(weasel_family(42, Season::Spring), (1, 1, 0));
    let summer = weasel_family(42, Season::Summer);
    assert_eq!(summer.0, 1);
    assert_eq!(summer.1, 1);
    assert!((3..=5).contains(&summer.2));
    assert_eq!(weasel_family(42, Season::Autumn).1, 0);
    assert_eq!(weasel_family(42, Season::Winter), (1, 0, 0));
}

#[test]
fn coat_camo_activity_and_weather_rules() {
    assert_eq!(weasel_coat_target(Season::Winter), 100);
    assert_eq!(weasel_coat_target(Season::Summer), 0);
    assert_eq!(WeaselCoat::of_white(100), WeaselCoat::Ermine);
    assert_eq!(WeaselCoat::of_white(50), WeaselCoat::Moulting);
    assert_eq!(WeaselCoat::of_white(0), WeaselCoat::Brown);
    // Matched coats vanish; mismatched show.
    assert_eq!(weasel_camo(100, 100), 100);
    assert_eq!(weasel_camo(0, 0), 100);
    assert_eq!(weasel_camo(100, 0), 0);
    assert_eq!(weasel_camo(0, 100), 0);
    assert!(weasel_camo(90, 80) > weasel_camo(90, 20));
    // Crepuscular: dawn/dusk busiest.
    assert!(weasel_activity(SunPhase::Dawn) > weasel_activity(SunPhase::Day));
    assert!(weasel_activity(SunPhase::Dusk) > weasel_activity(SunPhase::Night));
    assert!(!weasel_hunts(Front::Storm));
    assert!(!weasel_hunts(Front::Gale));
    assert!(weasel_hunts(Front::Snowfall));
    assert!(weasel_hunts(Front::Rain));
}

#[test]
fn hunt_chance_rewards_prey_and_camo() {
    let rich = weasel_hunt_chance(WEASEL_GROUND_MEADOW, 80, 100, 0);
    let poor = weasel_hunt_chance(WEASEL_GROUND_MEADOW, 0, 0, 300);
    assert!(rich > poor);
    assert!(rich <= 920);
    let warren = weasel_hunt_chance(WEASEL_GROUND_WARREN, 80, 100, 0);
    assert!(warren < rich, "warren is the hardest hunt");
}

#[test]
fn run_points_cap() {
    assert_eq!(weasel_run_points(8, 4), 8);
    assert_eq!(weasel_run_points(200, 9), 30);
}

#[test]
fn spring_brings_mate_and_courtship() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        400,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.household_counts().0, 1);
    assert_eq!(engine.household_counts().1, 1);
    assert!(engine.courtships >= 1);
}

#[test]
fn summer_kits_in_the_den() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        200,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!((3..=5).contains(&engine.household_counts().2));
    assert!(engine.kits_raised >= 1);
}

#[test]
fn autumn_mate_leaves_and_kits_disperse() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        100,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.household_counts().2 >= 3);
    run(
        &mut engine,
        &land,
        4000,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Clear,
    );
    assert_eq!(engine.household_counts().1, 0, "mate left");
    assert!(engine.mate_departures >= 1);
    assert!(engine.dispersals >= 1, "kits dispersing");
}

#[test]
fn winter_resident_alone_in_ermine() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        100,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.household_counts(), (1, 0, 0));
    assert_eq!(engine.coat(), WeaselCoat::Ermine);
    assert!(engine.larder >= 1, "winter larder seeded");
}

#[test]
fn moult_to_ermine_through_autumn_and_winter() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        50,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.coat_white, 0);
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Dawn,
        Season::Autumn,
        Front::Clear,
    );
    assert!(engine.coat_white > 20, "moulting: {}", engine.coat_white);
    assert!(engine.moults >= 1);
    let mut ermine_event = false;
    for _ in 0..1200 {
        let events = tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Clear,
        );
        ermine_event |= events.iter().any(|event| {
            matches!(event, WeaselEvent::ErmineComplete { .. })
        });
    }
    assert_eq!(engine.coat(), WeaselCoat::Ermine);
    assert!(ermine_event, "ermine completion announced");
}

#[test]
fn moult_back_to_brown_in_spring() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        50,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert_eq!(engine.coat_white, 100);
    run(
        &mut engine,
        &land,
        1500,
        SunPhase::Dawn,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.coat_white <= 25, "white {}", engine.coat_white);
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.coat(), WeaselCoat::Brown);
}

#[test]
fn bounding_circuit_moves_and_wears_runs() {
    let land = Land::new();
    let mut engine = bare();
    let mut saw_bounding = false;
    for _ in 0..1500 {
        tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        saw_bounding |= engine.state == WeaselEngineState::Bounding;
    }
    assert!(saw_bounding);
    assert!(engine.outings >= 1);
    assert!(engine.bounds > 10, "bounds {}", engine.bounds);
    assert!(engine.hunts >= 1);
    assert!(engine.returns >= 1, "came home");
}

#[test]
fn burrow_dive_vanishes_underground_and_bolts_rabbits() {
    let land = Land::new();
    let mut engine = warren_engine(&land);
    let mut saw_underground = false;
    for _ in 0..3000 {
        tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        saw_underground |= engine.underground && engine.dives >= 1;
        if engine.dives >= 1 && engine.kills + engine.escapes >= 1 {
            break;
        }
    }
    assert!(engine.dives >= 1, "dived");
    assert!(saw_underground, "vanished underground");
    assert!(
        engine.prey_alarm_cells() > 0,
        "colony alarm spread"
    );
}

#[test]
fn dive_kill_witnessed_from_the_ring() {
    let land = Land::new();
    let mut engine = warren_engine(&land);
    for _ in 0..8000 {
        let head = ring_of(engine.center);
        tick(
            &mut engine,
            &land,
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        if engine.dive_witnesses >= 1 {
            break;
        }
    }
    assert!(engine.kills >= 1, "kills {}", engine.kills);
    assert!(engine.dive_witnesses >= 1);
    assert!(engine.dive_points >= 15);
}

#[test]
fn war_dance_after_kills_mesmerises() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    engine.ground_prey.fill(80);
    let mut saw_dance = false;
    for _ in 0..12000 {
        tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        saw_dance |= engine.state == WeaselEngineState::WarDancing;
        if engine.dances >= 1 {
            break;
        }
    }
    assert!(engine.kills >= 1);
    assert!(engine.dances >= 1, "war-dance happened");
    assert!(saw_dance);
}

#[test]
fn dance_witnessed_from_the_ring() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    engine.ground_prey.fill(80);
    for _ in 0..16000 {
        let head = ring_of(engine.center);
        tick(
            &mut engine,
            &land,
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        if engine.dance_witnesses >= 1 {
            break;
        }
    }
    assert!(engine.dance_witnesses >= 1);
    assert!(engine.dance_points >= 12);
}

#[test]
fn ermine_witnessed_in_snow() {
    let mut land = Land::new();
    land.ice = vec![3; 40 * 20];
    let mut engine = bare();
    let mut max_tracks = 0;
    for _ in 0..3000 {
        let head = ring_of(engine.center);
        tick(
            &mut engine,
            &land,
            head,
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Snowfall,
        );
        max_tracks = max_tracks.max(engine.snow_track_cells());
        if engine.ermine_witnesses >= 1 && max_tracks > 0 {
            break;
        }
    }
    assert!(engine.snow_cover >= 40, "snow {}", engine.snow_cover);
    assert!(engine.ermine_witnesses >= 1);
    assert!(engine.ermine_points >= 14);
    assert!(max_tracks > 0, "tracks in snow");
}

#[test]
fn scent_sign_reads() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    let spot = pt(5, 5);
    for _ in 0..60 {
        engine.set_scent(spot, 9);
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
    assert!(engine.sign_reads >= 1);
    assert!(engine.sign_points >= 8);
}

#[test]
fn run_follows_pay_by_span() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    for x in 5..20u16 {
        engine.set_run(pt(x, 10), 8);
    }
    for x in 5..20u16 {
        tick(
            &mut engine,
            &land,
            pt(x, 10),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
    }
    tick(
        &mut engine,
        &land,
        pt(20, 12),
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.run_follows >= 1);
    assert!(engine.run_points >= 8);
}

#[test]
fn ground_tour_latches() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
    );
    let grounds = engine.grounds.clone();
    for ground in grounds {
        tick(
            &mut engine,
            &land,
            ground,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.tours >= 1);
    assert!(engine.tour_points >= 14);
}

#[test]
fn surplus_kills_are_cached_in_the_larder() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    engine.ground_prey.fill(80);
    for ticks in 0..16000 {
        if ticks % 100 == 0 {
            engine.hunger = 20;
        }
        tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        if engine.caches >= 1 {
            break;
        }
    }
    assert!(engine.caches >= 1, "cached a surplus kill");
    assert!(engine.larder >= 1);
}

#[test]
fn larder_meal_feeds_a_hungry_resident() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    engine.larder = 2;
    engine.hunger = 85;
    run(
        &mut engine,
        &land,
        200,
        SunPhase::Dawn,
        Season::Winter,
        Front::Clear,
    );
    assert!(engine.larder_meals >= 1);
    assert!(engine.larder < 2 || engine.caches >= 1);
}

#[test]
fn predator_in_the_ring_freezes_it() {
    let land = Land::new();
    let mut engine = bare();
    // Get the resident out on the circuit.
    for _ in 0..2000 {
        tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        if !engine.underground && engine.center != engine.den {
            break;
        }
    }
    assert!(!engine.underground);
    let center = engine.center;
    let predator = if center.x <= 34 {
        pt(center.x + 4, center.y)
    } else {
        pt(center.x - 4, center.y)
    };
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[predator],
        0,
        land.fields(),
    );
    assert_eq!(engine.state, WeaselEngineState::Frozen);
    assert!(engine.freezes >= 1);
}

#[test]
fn sprint_at_den_scatters_it() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        5,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let den = engine.den;
    tick(
        &mut engine,
        &land,
        den,
        true,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.state, WeaselEngineState::Scattered);
}

#[test]
fn predator_close_scatters_it() {
    let land = Land::new();
    let mut engine = bare();
    // Get the resident out on the circuit;
    // underground in the den it is safe.
    for _ in 0..2000 {
        tick(
            &mut engine,
            &land,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
        if !engine.underground && engine.center != engine.den {
            break;
        }
    }
    assert!(!engine.underground);
    let center = engine.center;
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[center],
        0,
        land.fields(),
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.state, WeaselEngineState::Scattered);
}

#[test]
fn storm_shelters_in_the_den() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        600,
        SunPhase::Dawn,
        Season::Summer,
        Front::Storm,
    );
    assert!(engine.shelters >= 1);
    assert_eq!(engine.hunts, 0, "no hunting in a storm");
    assert_eq!(engine.state, WeaselEngineState::Sheltering);
}

#[test]
fn glyphs_color_and_wash() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        300,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.glyph_at(engine.den), Some('⌂'));
    assert!(engine.strong_at(engine.den));
    assert!(engine.color_at(engine.den).is_some());
    assert!(engine.wash_at(engine.den).is_some());
    let ground = engine.grounds[0];
    assert!(engine.glyph_at(ground).is_some());
    assert!(engine.wash_at(ground).is_some());
    // Ermine resident reads white.
    engine.set_coat_white(100);
    assert_eq!(engine.coat(), WeaselCoat::Ermine);
}

#[test]
fn hud_summary_and_rank() {
    let land = Land::new();
    let mut engine = bare();
    run(
        &mut engine,
        &land,
        300,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let hud = engine.hud_label();
    assert!(hud.contains("[F3]"), "hud {hud}");
    assert!(hud.contains("coat"));
    let summary = engine.summary_lines();
    assert_eq!(summary.len(), 1);
    assert!(summary[0].contains("Weasel:"));
    engine.kills = 0;
    assert_eq!(engine.rank(), "Hedgerow Stranger");
    engine.sign_reads = 1;
    assert_eq!(engine.rank(), "Scent Reader");
    engine.dance_witnesses = 1;
    assert_eq!(engine.rank(), "Dance Witness");
    engine.dive_witnesses = 1;
    assert_eq!(engine.rank(), "Warren Witness");
    engine.ermine_witnesses = 1;
    assert_eq!(engine.rank(), "Ermine Witness");
    engine.tours = 1;
    assert_eq!(engine.rank(), "Circuit Keeper");
}

#[test]
fn determinism_same_seed_same_den() {
    let land = Land::new();
    let mut a = bare();
    let mut b = bare();
    run(&mut a, &land, 1500, SunPhase::Dawn, Season::Summer, Front::Clear);
    run(&mut b, &land, 1500, SunPhase::Dawn, Season::Summer, Front::Clear);
    assert_eq!(a.den, b.den);
    assert_eq!(a.grounds, b.grounds);
    assert_eq!(a.household_counts(), b.household_counts());
    assert_eq!(a.kills, b.kills);
    assert_eq!(a.hunts, b.hunts);
    assert_eq!(a.bounds, b.bounds);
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
    let land = Land::new();
    let mut engine = bare();
    run(&mut engine, &land, 600, SunPhase::Dawn, Season::Summer, Front::Clear);
    engine.toggle_view();
    engine.reset(7, 40, 20);
    assert!(!engine.view);
    assert!(!engine.founded);
    assert_eq!(engine.kills, 0);
    assert_eq!(engine.seed, 7);
}

#[test]
fn bare_board_still_founds_fallback_grounds() {
    let mut land = Land::new();
    land.flora = vec![0; 40 * 20];
    land.level = vec![5; 40 * 20];
    land.depth = vec![0; 40 * 20];
    land.rabbits = vec![0; 40 * 20];
    let mut engine = bare();
    run(&mut engine, &land, 10, SunPhase::Dawn, Season::Summer, Front::Clear);
    assert!(engine.founded);
    assert_eq!(engine.grounds.len(), 6);
    assert!(engine.run_cells() > 0);
}

#[test]
fn game_layer_ticks_toggles_and_f3() {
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
        game.season.season = Season::Summer;
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 100;
        game.update();
    }
    assert!(game.weasel.founded);
    assert!(game.weasel.is_generated());
    assert_eq!(game.weasel.grounds.len(), 6);
    let view = game.weasel.view;
    assert_eq!(game.toggle_weasel_view(), !view);
    // F3 toggles in both playing and paused.
    game.state = GameState::Playing;
    let view = game.weasel.view;
    handle_key_event(Key::F(3), &mut game);
    assert_eq!(game.weasel.view, !view);
    game.state = GameState::Paused;
    handle_key_event(Key::F(3), &mut game);
    assert_eq!(game.weasel.view, view);
}

#[test]
fn burrow_dive_bolts_real_rabbits() {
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
    game.season.season = Season::Summer;
    game.season.front = Front::Clear;
    game.season.season_ticks_left = 100_000;
    game.season.front_ticks_left = 100_000;
    game.shadow.cycle_tick = 100;
    game.update();
    assert!(game.weasel.founded);
    assert!(!game.rabbit.population.is_empty());
    let spot = game.rabbit.population[0].pos;
    game.rabbit.population[0].bolted = 0;
    game.weasel.pending_rabbit_alarm.push(spot);
    game.state = GameState::Playing;
    game.update();
    assert!(
        game.rabbit.population[0].bolted > 0,
        "rabbit bolted by the dive"
    );
    assert_eq!(game.weasel.pending_rabbit_alarm.len(), 0);
}

#[test]
fn save_state_round_trips_the_household() {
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
        game.season.season = Season::Summer;
        game.season.front = Front::Clear;
        game.season.season_ticks_left = 100_000;
        game.season.front_ticks_left = 100_000;
        game.shadow.cycle_tick = 100;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.weasel.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_weasel_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.weasel.ticks, game.weasel.ticks);
    assert_eq!(saved.weasel.den, game.weasel.den);
    assert_eq!(
        saved.weasel.household.len(),
        game.weasel.household.len()
    );
    assert_eq!(saved.weasel.run_wear.len(), game.weasel.run_wear.len());
}

#[test]
fn old_saves_without_weasel_still_load() {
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
        "snake_weasel_old_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut value: serde_json::Value =
        serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().remove("weasel");
    let saved: SaveState =
        serde_json::from_value(value).unwrap();
    assert!(!saved.weasel.founded);
    assert!(saved.weasel.view);
}
