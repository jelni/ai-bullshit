//! Otter Engine tests: holt founding, dawn/dusk
//! romp, swimming and diving, mud slide, ice
//! locking, scatters, witness / splash / lane /
//! tour verbs, weather gating, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, OtterEngine,
    OtterEvent, OtterFields, OtterState, SaveState, Season,
    SunPhase, Theme, otter_comes_out, otter_family,
    otter_lane_points, otter_rain_bonus,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A flora bank over a fishy pond strip, with a
/// slope running down to the water.
struct Bank {
    depth: Vec<u8>,
    flow: Vec<i8>,
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    frogs: Vec<u8>,
}

impl Bank {
    fn new() -> Self {
        let mut depth = vec![0; 40 * 20];
        for y in 14..18usize {
            for x in 4..36usize {
                depth[y * 40 + x] = 3;
            }
        }
        let mut level = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(20 - y).unwrap_or(0);
            }
        }
        Self {
            depth,
            flow: vec![1; 40 * 20],
            flora: vec![140; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            frogs: vec![1; 40 * 20],
        }
    }

    fn fields(&self) -> OtterFields<'_> {
        OtterFields {
            depth: &self.depth,
            flow: &self.flow,
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            frogs: &self.frogs,
        }
    }

    fn depth_at(&self, point: Point) -> u8 {
        self.depth[usize::from(point.y) * 40 + usize::from(point.x)]
    }
}

fn bare() -> OtterEngine {
    let mut engine = OtterEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut OtterEngine,
    bank: &Bank,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<OtterEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        bank.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

/// Run a summer dawn until the family is out.
fn romp(engine: &mut OtterEngine, bank: &Bank) {
    for _ in 0..300 {
        tick(
            engine,
            bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
}

#[test]
fn family_shape_and_pure_gates() {
    let (adults, yearlings, pups) = otter_family(42, Season::Summer);
    assert!((2..=3).contains(&adults));
    assert!((1..=3).contains(&yearlings));
    assert!((2..=4).contains(&pups));
    assert_eq!(otter_family(42, Season::Winter).2, 0);
    assert!(otter_rain_bonus(Front::Rain));
    assert!(!otter_rain_bonus(Front::Clear));
    assert!(otter_comes_out(Front::Rain));
    assert!(otter_comes_out(Front::Snowfall));
    assert!(!otter_comes_out(Front::Storm));
    assert!(!otter_comes_out(Front::Gale));
    assert_eq!(otter_lane_points(8, 4), 8);
    assert_eq!(otter_lane_points(200, 9), 30);
    assert!(OtterEngine::mode_supported(GameMode::SinglePlayer));
    assert!(!OtterEngine::mode_supported(GameMode::Campaign));
}

#[test]
fn founding_picks_a_bank_holt_holes_and_slide() {
    let bank = Bank::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &bank,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(matches!(events[0], OtterEvent::Founded { .. }));
    assert!(engine.founded);
    // The holt is dry bank near the water.
    assert_eq!(bank.depth_at(engine.holt), 0);
    assert!(engine.holt.y >= 10 && engine.holt.y <= 15);
    // Every fishing hole is over the pond.
    assert_eq!(engine.holes.len(), 5);
    for hole in &engine.holes {
        assert!(bank.depth_at(*hole) > 0);
    }
    // The slide is dry, its foot in the water.
    assert_eq!(bank.depth_at(engine.slide), 0);
    assert!(bank.depth_at(engine.slide_foot) > 0);
    assert!(engine.mud_at(engine.slide) >= 3);
    // Swim lanes already connect holt to holes.
    assert!(engine.lane_cells() >= 8);
    let (adults, yearlings, pups) = engine.family_counts();
    assert!(adults >= 2 && yearlings >= 1 && pups >= 2);
}

#[test]
fn dawn_romps_and_midday_rests() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    assert!(engine.out > 0);
    assert!(engine.romps >= 1);
    assert!(matches!(
        engine.state,
        OtterState::Romping | OtterState::Fishing
    ));
    for _ in 0..600 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.out, 0);
    assert_eq!(engine.state, OtterState::Resting);
    assert!(engine.outings >= 1);
}

#[test]
fn fishing_dives_catch_and_paint_wake() {
    let bank = Bank::new();
    let mut engine = bare();
    for _ in 0..900 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Rain,
        );
    }
    assert!(engine.dives > 0);
    assert!(engine.fish_caught > 0);
    assert!(engine.splashes_made > 0);
    assert!(engine.rain_runs >= 1);
    assert!(engine.lane_cells() >= 8);
}

#[test]
fn storm_and_gale_shelter_but_rain_is_fine() {
    let bank = Bank::new();
    let mut stormy = bare();
    for _ in 0..300 {
        tick(
            &mut stormy,
            &bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Storm,
        );
    }
    assert_eq!(stormy.out, 0);
    assert_eq!(stormy.state, OtterState::Sheltering);
    let mut rainy = bare();
    for _ in 0..300 {
        tick(
            &mut rainy,
            &bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Rain,
        );
    }
    assert!(rainy.out > 0);
    assert!(rainy.rain_bonus);
}

#[test]
fn sprint_at_the_holt_scatters_the_family() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    assert!(engine.out > 0);
    let holt = engine.holt;
    let events = tick(
        &mut engine,
        &bank,
        holt,
        true,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
    assert_eq!(engine.state, OtterState::Scattered);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, OtterEvent::Alarm { .. }))
    );
}

#[test]
fn predator_at_the_holt_scatters_but_not_elsewhere() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    assert!(engine.out > 0);
    // A fox far from the holt is scenery.
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[pt(38, 1)],
        bank.fields(),
    );
    assert!(engine.out > 0);
    // A fox waiting at the holt scatters them.
    let holt = engine.holt;
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[holt],
        bank.fields(),
    );
    assert_eq!(engine.out, 0);
    assert!(engine.alarms >= 1);
}

#[test]
fn flame_at_the_holt_scatters_the_family() {
    let mut bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    assert!(engine.out > 0);
    let idx = usize::from(engine.holt.y) * 40
        + usize::from(engine.holt.x);
    bank.flame[idx] = 5;
    tick(
        &mut engine,
        &bank,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
}

#[test]
fn quiet_watch_ring_witnesses_the_romp() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    let mut watch = corner();
    for y in 1..19u16 {
        for x in 1..39u16 {
            let dist = u32::from(x.abs_diff(engine.holt.x))
                + u32::from(y.abs_diff(engine.holt.y));
            if dist == 6 {
                watch = pt(x, y);
            }
        }
    }
    for _ in 0..200 {
        tick(
            &mut engine,
            &bank,
            watch,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.witnesses >= 1);
    assert!(engine.witness_points >= 8);
}

#[test]
fn standing_in_the_wake_gets_splashed() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    for _ in 0..900 {
        let head = engine
            .family
            .iter()
            .find(|o| o.out)
            .map_or_else(corner, |o| o.pos);
        tick(
            &mut engine,
            &bank,
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.splashed >= 1);
    assert!(engine.splash_points >= 10);
}

#[test]
fn following_a_worn_lane_pays_by_span() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    for x in 5..20u16 {
        engine.set_lane(pt(x, 5), 6);
    }
    for x in 5..20u16 {
        tick(
            &mut engine,
            &bank,
            pt(x, 5),
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    // Step off the lane: the follow pays out.
    tick(
        &mut engine,
        &bank,
        pt(20, 6),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.lane_follows >= 1);
    assert!(engine.lane_points > 0);
}

#[test]
fn touring_every_hole_pays_once_per_outing() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    let holes = engine.holes.clone();
    for _ in 0..2 {
        for hole in &holes {
            tick(
                &mut engine,
                &bank,
                *hole,
                false,
                SunPhase::Dawn,
                Season::Summer,
                Front::Clear,
            );
        }
    }
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
    // A new outing re-arms the circuit.
    for hole in &holes {
        tick(
            &mut engine,
            &bank,
            *hole,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 2);
}

#[test]
fn summer_pups_slide_and_wean_at_dusk() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    assert!(engine.slides >= 1);
    assert!(engine.mud_at(engine.slide) >= 4);
    let pups_before = engine.family_counts().2;
    for _ in 0..700 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.weanings >= 1);
    assert!(engine.family_counts().2 < pups_before);
}

#[test]
fn winter_ice_locks_all_but_the_kept_open_hole() {
    let bank = Bank::new();
    let mut engine = bare();
    for _ in 0..900 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Clear,
        );
    }
    assert!(engine.iced);
    assert_eq!(engine.locked_holes, 4);
    let kept = engine.holes[engine.kept_open];
    assert!(!engine.hole_locked(kept, bank.fields()));
    for (idx, hole) in engine.holes.iter().enumerate() {
        if idx != engine.kept_open {
            assert!(engine.hole_locked(*hole, bank.fields()));
        }
    }
    assert!(engine.ice_dives >= 1);
    assert_eq!(engine.state, OtterState::IceFishing);
}

#[test]
fn frost_thickness_seals_holes_in_spring() {
    let mut bank = Bank::new();
    bank.ice = vec![3; 40 * 20];
    let mut engine = bare();
    for _ in 0..300 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
        );
    }
    assert!(engine.iced);
    assert_eq!(engine.locked_holes, 4);
    assert!(engine.ice_outings >= 1);
}

#[test]
fn same_seed_same_holt() {
    let bank = Bank::new();
    let mut a = bare();
    let mut b = bare();
    for _ in 0..600 {
        for engine in [&mut a, &mut b] {
            tick(
                engine,
                &bank,
                corner(),
                false,
                SunPhase::Dawn,
                Season::Summer,
                Front::Rain,
            );
        }
    }
    assert_eq!(a.holt, b.holt);
    assert_eq!(a.holes, b.holes);
    assert_eq!(a.slide, b.slide);
    assert_eq!(a.fish_caught, b.fish_caught);
    assert_eq!(a.slides, b.slides);
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn glyphs_colors_and_wash_read() {
    let bank = Bank::new();
    let mut engine = bare();
    romp(&mut engine, &bank);
    assert_eq!(engine.glyph_at(engine.holt), Some('◍'));
    assert!(engine.strong_at(engine.holt));
    assert!(engine.color_at(engine.holt).is_some());
    assert!(engine.wash_at(engine.holt).is_some());
    // The slide glyph, unless an otter is on it.
    assert!(matches!(
        engine.glyph_at(engine.slide),
        Some('╲' | '∿')
    ));
    let hole = engine.holes[0];
    assert_eq!(engine.glyph_at(hole), Some('◉'));
    assert!(engine.hud_label().contains("🦦"));
    assert!(engine.hud_label().ends_with("[\"]"));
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
    game.season.front = Front::Rain;
    for _ in 0..120 {
        game.state = GameState::Playing;
        game.season.season = Season::Summer;
        game.season.front = Front::Rain;
        game.shadow.cycle_tick = 100;
        game.update();
    }
    assert!(game.otter.founded);
    assert!(game.otter.is_generated());
    let view = game.otter.view;
    assert_eq!(game.toggle_otter_view(), !view);
}

#[test]
fn save_state_round_trips_the_family() {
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
        game.season.front = Front::Rain;
        game.season.intensity = 1;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.otter.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_otter_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.otter.ticks, game.otter.ticks);
    assert_eq!(saved.otter.holt, game.otter.holt);
    assert_eq!(saved.otter.family.len(), game.otter.family.len());
}
