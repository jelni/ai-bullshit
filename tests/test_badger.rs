//! Badger Engine tests: sett founding, dusk
//! emergence, night foraging, dawn return,
//! digging, alarms, witness / play / path /
//! tour verbs, feast and winter gating,
//! determinism, and game-layer integration.

use snake_game::game::{
    BadgerEngine, BadgerEvent, BadgerFields, BadgerState,
    Difficulty, Front, Game, GameState, SaveState, Season,
    SunPhase, Theme, badger_clan, badger_comes_out,
    badger_feast, badger_path_points,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A dry, flora-rich, worm-rich bank board.
struct Bank {
    depth: Vec<u8>,
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    worm: Vec<u8>,
}

impl Bank {
    fn new() -> Self {
        Self {
            depth: vec![0; 40 * 20],
            flora: vec![120; 40 * 20],
            flame: vec![0; 40 * 20],
            level: vec![6; 40 * 20],
            worm: vec![160; 40 * 20],
        }
    }

    fn fields(&self) -> BadgerFields<'_> {
        BadgerFields {
            depth: &self.depth,
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            worm: &self.worm,
        }
    }
}

fn bare() -> BadgerEngine {
    let mut engine = BadgerEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut BadgerEngine,
    bank: &Bank,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<BadgerEvent> {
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

/// Run dusk until the whole clan is out.
fn emerge(engine: &mut BadgerEngine, bank: &Bank) {
    for _ in 0..300 {
        tick(
            engine,
            bank,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Clear,
        );
    }
}

#[test]
fn clan_shape_and_pure_gates() {
    let (adults, yearlings, cubs) =
        badger_clan(42, Season::Spring);
    assert_eq!(adults, 2);
    assert!((1..=3).contains(&yearlings));
    assert!((2..=3).contains(&cubs));
    assert_eq!(badger_clan(42, Season::Winter).2, 0);
    assert!(badger_feast(Front::Rain));
    assert!(badger_feast(Front::Storm));
    assert!(!badger_feast(Front::Clear));
    assert!(badger_comes_out(42, 0, Season::Spring));
    // Winter nights are slept through sometimes.
    let winter: Vec<bool> = (0..14)
        .map(|day| badger_comes_out(42, day, Season::Winter))
        .collect();
    assert!(winter.contains(&true));
    assert!(winter.contains(&false));
    assert_eq!(badger_path_points(8, 4), 8);
    assert_eq!(badger_path_points(200, 9), 30);
}

#[test]
fn sett_is_founded_with_entrances_and_latrines() {
    let bank = Bank::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &bank,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(matches!(
        events.first(),
        Some(BadgerEvent::Founded { .. })
    ));
    assert_eq!(engine.entrances.len(), 3);
    assert_eq!(engine.latrines.len(), 6);
    let (adults, _yearlings, cubs) = engine.clan_counts();
    assert_eq!(adults, 2);
    assert!(cubs >= 2);
    // Generations-old runs already wear paths.
    assert!(engine.path_cells() > 0);
    assert!(engine.musk_at(engine.latrines[0]) > 0);
}

#[test]
fn day_is_underground_and_quiet() {
    let bank = Bank::new();
    let mut engine = bare();
    for _ in 0..120 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Day,
            Season::Spring,
            Front::Clear,
        );
    }
    assert_eq!(engine.surfaced, 0);
    assert_eq!(engine.state, BadgerState::Underground);
}

#[test]
fn dusk_emergence_is_staggered_and_complete() {
    let bank = Bank::new();
    let mut engine = bare();
    let mut saw_emergence = false;
    for _ in 0..300 {
        let events = tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Clear,
        );
        saw_emergence |= events
            .iter()
            .any(|e| matches!(e, BadgerEvent::Emergence { .. }));
    }
    assert!(saw_emergence);
    assert_eq!(engine.emergences, 1);
    assert_eq!(
        engine.surfaced,
        u32::try_from(engine.clan.len()).unwrap()
    );
    assert_eq!(engine.state, BadgerState::Playing);
}

#[test]
fn night_foraging_eats_worms_and_wears_paths() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let paths_before = engine.path_cells();
    for _ in 0..900 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    assert!(engine.worms_eaten > 0);
    assert!(engine.path_cells() >= paths_before);
    assert_eq!(engine.state, BadgerState::Foraging);
}

#[test]
fn dawn_files_the_clan_home() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    for _ in 0..300 {
        tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    let mut returned = false;
    for _ in 0..600 {
        let events = tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
        );
        returned |= events
            .iter()
            .any(|e| matches!(e, BadgerEvent::Returned { .. }));
    }
    assert!(returned);
    assert_eq!(engine.nights_out, 1);
    assert_eq!(engine.surfaced, 0);
}

#[test]
fn dusk_digging_opens_a_new_entrance() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    assert!(engine.digs >= 1);
    assert!(engine.entrances.len() > 3);
}

#[test]
fn sprinting_at_the_sett_bolts_the_clan() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let sett = engine.sett;
    let events = tick(
        &mut engine,
        &bank,
        sett,
        true,
        SunPhase::Night,
        Season::Spring,
        Front::Clear,
    );
    assert!(events
        .iter()
        .any(|e| matches!(e, BadgerEvent::Alarm { .. })));
    assert_eq!(engine.surfaced, 0);
    assert_eq!(engine.alarms, 1);
    assert_eq!(engine.state, BadgerState::Hidden);
}

#[test]
fn predator_near_the_clan_bolts_it() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let sett = engine.sett;
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Night,
        Season::Spring,
        Front::Clear,
        1,
        &[sett],
        bank.fields(),
    );
    assert!(events
        .iter()
        .any(|e| matches!(e, BadgerEvent::Alarm { .. })));
    assert_eq!(engine.surfaced, 0);
}

#[test]
fn quiet_watch_ring_witnesses_sprinting_does_not() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let sett = engine.sett;
    let watch = pt(
        (sett.x + 6).min(38),
        sett.y,
    );
    // Sprinting in the ring earns nothing.
    for _ in 0..60 {
        tick(
            &mut engine,
            &bank,
            watch,
            true,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
    }
    assert_eq!(engine.witnesses, 0);
    for _ in 0..120 {
        tick(
            &mut engine,
            &bank,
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
fn cub_play_company_pays_at_dusk() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let sett = engine.sett;
    let watch = pt((sett.x + 6).min(38), sett.y);
    for _ in 0..120 {
        tick(
            &mut engine,
            &bank,
            watch,
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Clear,
        );
    }
    assert!(engine.plays >= 1);
}

#[test]
fn following_a_worn_run_pays() {
    let bank = Bank::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &bank,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    for x in 2..14u16 {
        engine.set_path(pt(x, 18), 6);
    }
    let mut paid = false;
    for x in 2..14u16 {
        let events = tick(
            &mut engine,
            &bank,
            pt(x, 18),
            false,
            SunPhase::Day,
            Season::Spring,
            Front::Clear,
        );
        paid |= events.iter().any(|e| {
            matches!(e, BadgerEvent::PathFollowed { .. })
        });
    }
    let events = tick(
        &mut engine,
        &bank,
        pt(14, 18),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    // The staged run may merge with an old run;
    // either way leaving it must have paid.
    paid |= events.iter().any(|e| {
        matches!(e, BadgerEvent::PathFollowed { .. })
    });
    assert!(paid);
    assert!(engine.path_follows >= 1);
    assert!(engine.path_points > 0);
}

#[test]
fn latrine_tour_completes_the_ring() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let latrines = engine.latrines.clone();
    let mut toured = false;
    for pit in latrines {
        let events = tick(
            &mut engine,
            &bank,
            pit,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
        );
        toured |= events.iter().any(|e| {
            matches!(e, BadgerEvent::LatrineTour { .. })
        });
    }
    assert!(toured);
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
}

#[test]
fn rainy_night_is_a_worm_feast() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    let mut feasted = false;
    for _ in 0..30 {
        let events = tick(
            &mut engine,
            &bank,
            corner(),
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Rain,
        );
        feasted |= events
            .iter()
            .any(|e| matches!(e, BadgerEvent::Feast { .. }));
    }
    assert!(feasted);
    assert_eq!(engine.feasts, 1);
    assert!(engine.feast);
}

#[test]
fn glyph_colour_and_wash_name_the_clan() {
    let bank = Bank::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &bank,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.glyph_at(engine.sett), Some('⌂'));
    assert!(engine.strong_at(engine.sett));
    assert!(engine.color_at(engine.sett).is_some());
    assert!(engine.wash_at(engine.sett).is_some());
    assert_eq!(
        engine.glyph_at(engine.entrances[0]),
        Some('◉')
    );
    assert_eq!(
        engine.glyph_at(engine.latrines[0]),
        Some('◎')
    );
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(7, 40, 20);
    assert!(!engine.view);
    assert_eq!(engine.seed, 7);
}

#[test]
fn deterministic_same_seed_same_sett() {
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
                SunPhase::Night,
                Season::Spring,
                Front::Clear,
            );
        }
    }
    assert_eq!(a.sett, b.sett);
    assert_eq!(a.worms_eaten, b.worms_eaten);
    assert_eq!(a.clan.len(), b.clan.len());
    for (x, y) in a.clan.iter().zip(&b.clan) {
        assert_eq!(x.pos, y.pos);
    }
}

#[test]
fn hud_and_summary_name_the_clan() {
    let bank = Bank::new();
    let mut engine = bare();
    emerge(&mut engine, &bank);
    assert!(engine.hud_label().contains("🦡"));
    assert!(engine.hud_label().contains("[<]"));
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("Badger"));
    assert_eq!(engine.rank(), "Territory Reader");
}

#[test]
fn game_layer_ticks_toggles_and_saves() {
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
    assert!(game.badger.ticks > 0);
    assert!(game.badger.is_generated());
    assert!(game.badger.founded);
    let view = game.badger.view;
    assert_eq!(game.toggle_badger_view(), !view);
    assert_eq!(game.toggle_badger_view(), view);
    let path = std::env::temp_dir().join(format!(
        "snake_badger_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.badger.ticks, game.badger.ticks);
    assert_eq!(saved.badger.sett, game.badger.sett);
    assert_eq!(saved.badger.clan.len(), game.badger.clan.len());
}
