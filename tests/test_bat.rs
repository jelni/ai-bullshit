//! Bat Engine tests: roost founding, dusk
//! emergence stream, night hawking and sonar,
//! dawn return, fledging, scatters, witness /
//! echo / lane / tour verbs, weather and winter
//! gating, determinism, and game-layer
//! integration.

use snake_game::game::{
    BatEngine, BatEvent, BatFields, BatState, Difficulty, Front,
    Game, GameState, SaveState, Season, SunPhase, Theme,
    bat_colony, bat_comes_out, bat_feast, bat_flies,
    bat_lane_points,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A canopy board over a moth-rich pond strip.
struct Hollow {
    depth: Vec<u8>,
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    song: Vec<u8>,
    glow: Vec<u8>,
}

impl Hollow {
    fn new() -> Self {
        let mut depth = vec![0; 40 * 20];
        for y in 14..18usize {
            for x in 4..36usize {
                depth[y * 40 + x] = 3;
            }
        }
        Self {
            depth,
            flora: vec![140; 40 * 20],
            flame: vec![0; 40 * 20],
            level: vec![7; 40 * 20],
            song: vec![90; 40 * 20],
            glow: vec![80; 40 * 20],
        }
    }

    fn fields(&self) -> BatFields<'_> {
        BatFields {
            depth: &self.depth,
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            song: &self.song,
            glow: &self.glow,
        }
    }
}

fn bare() -> BatEngine {
    let mut engine = BatEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut BatEngine,
    hollow: &Hollow,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<BatEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        hollow.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

/// Run dusk until the whole colony is out.
fn emerge(engine: &mut BatEngine, hollow: &Hollow) {
    for _ in 0..300 {
        tick(
            engine,
            hollow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Clear,
        );
    }
}

#[test]
fn colony_shape_and_pure_gates() {
    let (adults, juveniles, pups) = bat_colony(42, Season::Summer);
    assert!((6..=9).contains(&adults));
    assert!((2..=4).contains(&juveniles));
    assert!((2..=4).contains(&pups));
    assert_eq!(bat_colony(42, Season::Spring).2, 0);
    assert!(bat_feast(Front::Clear));
    assert!(bat_feast(Front::Bloom));
    assert!(!bat_feast(Front::Rain));
    assert!(bat_flies(Front::Clear));
    assert!(!bat_flies(Front::Rain));
    assert!(!bat_flies(Front::Storm));
    assert!(!bat_flies(Front::Gale));
    assert!(bat_comes_out(42, 0, Season::Spring));
    // Winter nights are mostly slept through.
    let winter: Vec<bool> = (0..28)
        .map(|day| bat_comes_out(42, day, Season::Winter))
        .collect();
    assert!(winter.iter().any(|&out| out));
    assert!(winter.iter().filter(|&&out| !out).count() > 14);
    assert_eq!(bat_lane_points(8, 4), 8);
    assert_eq!(bat_lane_points(200, 9), 30);
}

#[test]
fn founding_picks_a_hollow_and_drinking_spots() {
    let hollow = Hollow::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &hollow,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(matches!(events[0], BatEvent::Founded { .. }));
    assert_eq!(engine.drinks.len(), 5);
    // Drinking spots sit on the pond strip.
    for spot in &engine.drinks {
        assert!(hollow.depth[usize::from(spot.y) * 40
            + usize::from(spot.x)]
            > 0);
    }
    // Generations-old lanes already connect them.
    assert!(engine.lane_cells() >= 20);
    // The moth field is seeded from the insects.
    assert!(engine.moth_at(engine.roost) > 0);
    let (adults, juveniles, pups) = engine.colony_counts();
    assert!(adults >= 6 && juveniles >= 2 && pups == 0);
}

#[test]
fn dusk_streams_out_and_dawn_streams_home() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    assert!(engine.flying >= 8);
    assert_eq!(engine.emergences, 1);
    assert!(matches!(
        engine.state,
        BatState::Emerging | BatState::Hawking
    ));
    for _ in 0..600 {
        tick(
            &mut engine,
            &hollow,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
        );
    }
    assert_eq!(engine.flying, 0);
    assert_eq!(engine.nights_out, 1);
    // A night out leaves guano under the hollow.
    assert!(engine.guano_at(engine.roost) >= 3);
}

#[test]
fn night_hawking_eats_moths_and_pulses_sonar() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    for _ in 0..900 {
        tick(
            &mut engine,
            &hollow,
            corner(),
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    assert!(engine.moths_eaten > 0);
    assert!(engine.buzzes > 0);
    assert!(engine.pulses > 0);
    assert!(engine.drinks_taken > 0);
    assert!(engine.feasts >= 1);
}

#[test]
fn rain_grounds_the_colony() {
    let hollow = Hollow::new();
    let mut engine = bare();
    for _ in 0..300 {
        tick(
            &mut engine,
            &hollow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Rain,
        );
    }
    assert_eq!(engine.flying, 0);
    assert_eq!(engine.state, BatState::Grounded);
}

#[test]
fn sprint_at_the_roost_scatters_the_colony() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    assert!(engine.flying > 0);
    let roost = engine.roost;
    let events = tick(
        &mut engine,
        &hollow,
        roost,
        true,
        SunPhase::Night,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.flying, 0);
    assert_eq!(engine.state, BatState::Scattered);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BatEvent::Alarm { .. }))
    );
}

#[test]
fn owl_at_the_roost_scatters_the_colony() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    // An owl waiting at the hollow.
    let bat_pos = engine.roost;
    engine.on_tick(
        corner(),
        false,
        SunPhase::Night,
        Season::Spring,
        Front::Clear,
        1,
        &[bat_pos],
        hollow.fields(),
    );
    assert_eq!(engine.flying, 0);
    assert_eq!(engine.alarms, 1);
}

#[test]
fn quiet_watch_ring_witnesses_the_stream() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    let watch = pt((engine.roost.x + 6).min(38), engine.roost.y);
    for _ in 0..200 {
        tick(
            &mut engine,
            &hollow,
            watch,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    assert!(engine.witnesses >= 1);
    assert!(engine.witness_points >= 8);
}

#[test]
fn standing_in_the_sonar_gets_echo_located() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    // Follow a flying bat: stay on its cell so
    // its pulses keep washing over the head.
    for _ in 0..600 {
        let head = engine
            .colony
            .iter()
            .find(|b| b.flying)
            .map(|b| b.pos)
            .unwrap_or_else(corner);
        tick(
            &mut engine,
            &hollow,
            head,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
        if engine.echo_located >= 1 {
            break;
        }
    }
    assert!(engine.echo_located >= 1);
    assert!(engine.echo_points >= 10);
}

#[test]
fn following_a_worn_lane_pays_by_span() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    for x in 2..14u16 {
        engine.set_lane(pt(x, 2), 6);
    }
    for x in 2..14u16 {
        tick(
            &mut engine,
            &hollow,
            pt(x, 2),
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    // Step off the lane to cash the streak.
    tick(
        &mut engine,
        &hollow,
        pt(14, 5),
        false,
        SunPhase::Night,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.lane_follows >= 1);
    assert!(engine.lane_points >= 8);
}

#[test]
fn touring_every_drinking_spot_pays() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    let drinks = engine.drinks.clone();
    for spot in drinks {
        tick(
            &mut engine,
            &hollow,
            spot,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
}

#[test]
fn summer_pups_fledge_at_dusk() {
    let hollow = Hollow::new();
    let mut engine = bare();
    for _ in 0..700 {
        tick(
            &mut engine,
            &hollow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.fledges >= 1);
    let (_adults, juveniles, _pups) = engine.colony_counts();
    assert!(juveniles >= 3);
}

#[test]
fn winter_is_hibernation() {
    let hollow = Hollow::new();
    // Find a seed/day the colony sleeps through:
    // a fresh engine at tick 0 is day 0.
    let mut slept = false;
    for seed in 0..40u64 {
        if !bat_comes_out(seed, 0, Season::Winter) {
            let mut engine = BatEngine::default();
            engine.reset(seed, 40, 20);
            engine.ensure(seed, 40, 20);
            for _ in 0..120 {
                tick(
                    &mut engine,
                    &hollow,
                    corner(),
                    false,
                    SunPhase::Night,
                    Season::Winter,
                    Front::Clear,
                );
            }
            assert_eq!(engine.flying, 0);
            assert_eq!(engine.state, BatState::Hibernating);
            slept = true;
            break;
        }
    }
    assert!(slept);
}

#[test]
fn same_seed_same_roost() {
    let hollow = Hollow::new();
    let mut a = bare();
    let mut b = bare();
    for _ in 0..600 {
        for engine in [&mut a, &mut b] {
            tick(
                engine,
                &hollow,
                corner(),
                false,
                SunPhase::Night,
                Season::Spring,
                Front::Clear,
            );
        }
    }
    assert_eq!(a.roost, b.roost);
    assert_eq!(a.drinks, b.drinks);
    assert_eq!(a.moths_eaten, b.moths_eaten);
    assert_eq!(a.pulses, b.pulses);
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn glyphs_colors_and_wash_read() {
    let hollow = Hollow::new();
    let mut engine = bare();
    emerge(&mut engine, &hollow);
    assert_eq!(engine.glyph_at(engine.roost), Some('♣'));
    assert!(engine.strong_at(engine.roost));
    assert!(engine.color_at(engine.roost).is_some());
    assert!(engine.wash_at(engine.roost).is_some());
    let spot = engine.drinks[0];
    assert_eq!(engine.glyph_at(spot), Some('◎'));
    assert!(engine.hud_label().contains("🦇"));
    assert!(engine.hud_label().contains("[>]"));
    assert_ne!(engine.summary_lines()[0], "");
    assert_ne!(engine.rank(), "");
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
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.season.season = Season::Spring;
    game.season.front = Front::Clear;
    game.shadow.cycle_tick = 1_300;
    for _ in 0..120 {
        game.state = GameState::Playing;
        game.shadow.cycle_tick = 1_300;
        game.update();
    }
    assert!(game.bat.founded);
    assert!(game.bat.is_generated());
    let view = game.bat.view;
    assert_eq!(game.toggle_bat_view(), !view);
}

#[test]
fn save_state_round_trips_the_colony() {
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
    for _ in 0..60 {
        game.season.front = Front::Clear;
        game.season.intensity = 1;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.bat.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_bat_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.bat.ticks, game.bat.ticks);
    assert_eq!(saved.bat.roost, game.bat.roost);
    assert_eq!(saved.bat.colony.len(), game.bat.colony.len());
}
