//! Wolf Pack Engine tests: den founding,
//! dusk gather and chorus, rival answer,
//! coordinated hunts and takedowns, pup
//! feeding, scatters, chorus / marked / trail /
//! tour verbs, hunger, winter huddle, weather
//! gating, determinism, and game integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, SaveState, Season,
    SunPhase, Theme, WolfEngine, WolfEvent, WolfFields, WolfState,
    wolf_comes_out, wolf_pack, wolf_scent_carries,
    wolf_trail_points,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A prey-rich meadow: thick flora, raised
/// ground, deer and rabbits about.
struct Meadow {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    prey_animals: Vec<u8>,
}

impl Meadow {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(12 - y / 2).unwrap_or(0);
            }
        }
        Self {
            flora: vec![160; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth: vec![0; 40 * 20],
            prey_animals: vec![1; 40 * 20],
        }
    }

    fn fields(&self) -> WolfFields<'_> {
        WolfFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            prey_animals: &self.prey_animals,
        }
    }
}

fn bare() -> WolfEngine {
    let mut engine = WolfEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut WolfEngine,
    meadow: &Meadow,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<WolfEvent> {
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

/// Run a summer dusk until the pack is out.
fn gather(engine: &mut WolfEngine, meadow: &Meadow) {
    for _ in 0..300 {
        tick(
            engine,
            meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
}

#[test]
fn pack_shape_and_pure_gates() {
    let (alphas, hunters, yearlings, pups) =
        wolf_pack(42, Season::Summer);
    assert_eq!(alphas, 2, "the alpha pair always");
    assert!((2..=4).contains(&hunters));
    assert!((1..=3).contains(&yearlings));
    assert!((2..=5).contains(&pups));
    assert_eq!(wolf_pack(42, Season::Winter).3, 0);
    assert!(wolf_comes_out(Front::Rain));
    assert!(wolf_comes_out(Front::Fog));
    assert!(!wolf_comes_out(Front::Storm));
    assert!(!wolf_comes_out(Front::Gale));
    assert!(wolf_scent_carries(Front::Fog));
    assert!(!wolf_scent_carries(Front::Clear));
    assert_eq!(wolf_trail_points(8, 4), 8);
    assert_eq!(wolf_trail_points(200, 9), 30, "capped");
    assert!(WolfEngine::mode_supported(GameMode::SinglePlayer));
}

#[test]
fn founding_picks_a_den_grounds_and_posts() {
    let meadow = Meadow::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(matches!(events[0], WolfEvent::Founded { .. }));
    assert_eq!(engine.grounds.len(), 5);
    assert_eq!(engine.posts.len(), 6);
    let (alphas, hunters, yearlings, pups) = engine.pack_counts();
    assert_eq!(alphas, 2);
    assert!(hunters >= 2 && yearlings >= 1 && pups >= 2);
    assert!(engine.trail_cells() >= 20, "old trails worn");
    for post in &engine.posts {
        assert!(engine.scent_at(*post) >= 6, "posts marked");
    }
    assert_ne!(engine.den, engine.rendezvous);
}

#[test]
fn dusk_gathers_and_day_rests() {
    let meadow = Meadow::new();
    let mut engine = bare();
    gather(&mut engine, &meadow);
    assert!(engine.out >= 4, "pack out: {}", engine.out);
    assert!(engine.gathers >= 1);
    for _ in 0..400 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    // Hunters home by day; pups may still play.
    let hunters_out = engine
        .pack
        .iter()
        .filter(|w| {
            w.out && w.role != snake_game::game::WolfRole::Pup
        })
        .count();
    assert_eq!(hunters_out, 0);
    assert!(engine.outings >= 1);
}

#[test]
fn chorus_propagates_and_rival_answers() {
    let meadow = Meadow::new();
    let mut engine = bare();
    let mut saw_chorus = false;
    let mut saw_rival = false;
    for _ in 0..200 {
        let events = tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
        saw_chorus |= events
            .iter()
            .any(|e| matches!(e, WolfEvent::Chorus { .. }));
        saw_rival |= events
            .iter()
            .any(|e| matches!(e, WolfEvent::RivalAnswer { .. }));
    }
    assert!(saw_chorus && engine.choruses >= 1);
    assert!(saw_rival && engine.rival_answers >= 1);
    assert!(engine.sign_cells() > 0, "howl/scent painted");
}

#[test]
fn hunts_chase_and_takedown_feeds_hunger() {
    let meadow = Meadow::new();
    let mut engine = bare();
    engine.hunger = 90;
    for _ in 0..900 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.chases > 0, "chases ran");
    assert!(
        engine.takedowns > 0,
        "takedowns: {} escapes {}",
        engine.takedowns,
        engine.escapes
    );
    assert!(engine.hunger < 90, "fed down: {}", engine.hunger);
}

#[test]
fn pups_are_fed_at_the_rendezvous() {
    let meadow = Meadow::new();
    let mut engine = bare();
    engine.hunger = 95;
    for _ in 0..1500 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(
        engine.pup_feedings > 0,
        "feedings {} takedowns {}",
        engine.pup_feedings,
        engine.takedowns
    );
}

#[test]
fn hunger_drives_hunt_frequency() {
    let meadow = Meadow::new();
    let mut fed = bare();
    fed.hunger = 0;
    for _ in 0..120 {
        tick(
            &mut fed,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(fed.hunts, 0, "a fed pack does not hunt");
    let mut hungry = bare();
    hungry.hunger = 90;
    for _ in 0..120 {
        tick(
            &mut hungry,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(hungry.hunts >= 1);
}

#[test]
fn storm_and_gale_shelter_but_rain_is_fine() {
    let meadow = Meadow::new();
    let mut engine = bare();
    gather(&mut engine, &meadow);
    for _ in 0..200 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Storm,
        );
    }
    assert_eq!(engine.state, WolfState::Sheltering);
    assert_eq!(engine.out, 0);
    let mut rainy = bare();
    for _ in 0..300 {
        tick(
            &mut rainy,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Rain,
        );
    }
    assert!(rainy.out >= 4);
}

#[test]
fn sprint_at_the_den_scatters_the_pack() {
    let meadow = Meadow::new();
    let mut engine = bare();
    gather(&mut engine, &meadow);
    assert!(engine.out > 0);
    let den = engine.den;
    let events = tick(
        &mut engine,
        &meadow,
        den,
        true,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
    assert_eq!(engine.state, WolfState::Scattered);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, WolfEvent::Alarm { .. }))
    );
}

#[test]
fn predator_at_the_den_scatters_but_not_elsewhere() {
    let meadow = Meadow::new();
    let mut engine = bare();
    gather(&mut engine, &meadow);
    let den = engine.den;
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[corner()],
        meadow.fields(),
    );
    assert!(engine.out > 0, "far predator is scenery");
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[den],
        meadow.fields(),
    );
    assert_eq!(engine.out, 0);
}

#[test]
fn flame_at_the_den_scatters_the_pack() {
    let mut meadow = Meadow::new();
    let mut engine = bare();
    gather(&mut engine, &meadow);
    let den = engine.den;
    meadow.flame[usize::from(den.y) * 40 + usize::from(den.x)] = 5;
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.out, 0);
}

#[test]
fn quiet_watch_ring_witnesses_the_chorus() {
    let meadow = Meadow::new();
    let mut engine = bare();
    // Found first so the den is known.
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let head = pt(
        (engine.den.x + 6).min(38),
        engine.den.y,
    );
    for _ in 0..80 {
        tick(
            &mut engine,
            &meadow,
            head,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(
        engine.chorus_witnesses >= 1,
        "witnesses {} chorus_ticks {}",
        engine.chorus_witnesses,
        engine.chorus_ticks
    );
    assert!(engine.chorus_points >= 10);
}

#[test]
fn standing_in_the_scent_ring_gets_marked() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let post = engine.posts[0];
    assert!(engine.in_territory(post));
    for _ in 0..120 {
        tick(
            &mut engine,
            &meadow,
            post,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.marked >= 1, "marked {}", engine.marked);
    assert!(engine.marked_points >= 8);
}

#[test]
fn running_a_worn_trail_pays_by_span() {
    let meadow = Meadow::new();
    let mut engine = bare();
    gather(&mut engine, &meadow);
    for x in 5..20u16 {
        engine.set_trail(pt(x, 18), 8);
    }
    for x in 5..20u16 {
        tick(
            &mut engine,
            &meadow,
            pt(x, 18),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    tick(
        &mut engine,
        &meadow,
        pt(20, 17),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.trail_runs >= 1);
    assert!(engine.trail_points >= 8);
}

#[test]
fn touring_every_post_pays_once_per_outing() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    let posts = engine.posts.clone();
    for post in &posts {
        for _ in 0..3 {
            tick(
                &mut engine,
                &meadow,
                *post,
                false,
                SunPhase::Dusk,
                Season::Summer,
                Front::Clear,
            );
        }
    }
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
    // Again in the same outing: latched.
    for post in &posts {
        tick(
            &mut engine,
            &meadow,
            *post,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
}

#[test]
fn summer_pups_play_and_wean_at_dusk() {
    let meadow = Meadow::new();
    let mut engine = bare();
    for _ in 0..700 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.pup_plays > 0, "plays {}", engine.pup_plays);
    assert!(
        engine.weanings >= 1,
        "weanings {} progress {}",
        engine.weanings,
        engine.wean_progress
    );
}

#[test]
fn winter_night_huddles_when_fed() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    engine.hunger = 5;
    let mut saw_huddle = false;
    for _ in 0..300 {
        engine.hunger = engine.hunger.min(10);
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Night,
            Season::Winter,
            Front::Clear,
        );
        saw_huddle |= engine.state == WolfState::Huddling;
    }
    assert!(saw_huddle, "state {:?}", engine.state);
}

#[test]
fn same_seed_same_den() {
    let meadow = Meadow::new();
    let mut a = bare();
    let mut b = bare();
    for _ in 0..200 {
        tick(
            &mut a,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
        tick(
            &mut b,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(a.den, b.den);
    assert_eq!(a.posts, b.posts);
    assert_eq!(a.grounds, b.grounds);
    assert_eq!(a.takedowns, b.takedowns);
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn glyphs_colors_and_wash_read() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.glyph_at(engine.den), Some('⌂'));
    gather(&mut engine, &meadow);
    assert!(engine.strong_at(engine.den));
    assert!(engine.color_at(engine.den).is_some());
    assert!(engine.wash_at(engine.den).is_some());
    assert_eq!(engine.glyph_at(engine.posts[0]), Some('†'));
    assert!(engine.hud_label().contains("🐺"));
    assert!(engine.hud_label().contains("[/]"));
    assert_ne!(engine.rank(), "");
    assert!(engine.summary_lines()[0].contains("Wolf"));
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut engine = bare();
    let view = engine.view;
    assert_eq!(engine.toggle_view(), !view);
    assert_eq!(engine.toggle_view(), view);
    assert_eq!(engine.toggles, 2);
    engine.reset(7, 40, 20);
    assert_eq!(engine.view, view, "view survives reset");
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
    for _ in 0..120 {
        game.state = GameState::Playing;
        game.season.season = Season::Summer;
        game.season.front = Front::Clear;
        game.update();
    }
    assert!(game.wolf.founded);
    assert!(game.wolf.is_generated());
    let view = game.wolf.view;
    assert_eq!(game.toggle_wolf_view(), !view);
}

#[test]
fn save_state_round_trips_the_pack() {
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
    assert!(game.wolf.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_wolf_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.wolf.ticks, game.wolf.ticks);
    assert_eq!(saved.wolf.den, game.wolf.den);
    assert_eq!(saved.wolf.pack.len(), game.wolf.pack.len());
}
