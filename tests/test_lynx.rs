//! Lynx Engine tests: den founding, crepuscular
//! circuit patrol, ambush stalk and pounce, kill
//! cache feeding and raiding, snowshoe speed,
//! wolf avoidance, seasonal household (mate,
//! kittens, dispersal), scatters, witness / scrape
//! / circuit / tour verbs, weather gating,
//! determinism, and game integration.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, LynxEngine,
    LynxEvent, LynxFields, LynxState, SaveState, Season, SunPhase,
    Theme, lynx_circuit_points, lynx_comes_out, lynx_household,
    lynx_scrape_holds, lynx_snow_speed,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A prey-rich meadow: thick flora, raised
/// rocky ground, rabbits and deer about.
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

    fn snowy() -> Self {
        let mut meadow = Self::new();
        meadow.ice = vec![9; 40 * 20];
        meadow
    }

    fn fields(&self) -> LynxFields<'_> {
        LynxFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            prey_animals: &self.prey_animals,
        }
    }
}

fn bare() -> LynxEngine {
    let mut engine = LynxEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut LynxEngine,
    meadow: &Meadow,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<LynxEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        &[],
        &[],
        meadow.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

/// Run a summer dusk until the cat is out and
/// has walked its circuit.
fn outing(engine: &mut LynxEngine, meadow: &Meadow) {
    for _ in 0..600 {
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
fn household_shape_and_pure_gates() {
    let (resident, mate, kittens, dispersers) =
        lynx_household(42, Season::Summer);
    assert_eq!(resident, 1, "one resident adult");
    assert_eq!(mate, 0);
    assert!((2..=4).contains(&kittens));
    assert_eq!(dispersers, 0);
    assert_eq!(lynx_household(42, Season::Winter).1, 1);
    assert_eq!(lynx_household(42, Season::Winter).2, 0);
    assert!((1..=2).contains(&lynx_household(42, Season::Autumn).3));
    assert!(lynx_comes_out(Front::Rain));
    assert!(lynx_comes_out(Front::Snowfall));
    assert!(!lynx_comes_out(Front::Storm));
    assert!(!lynx_comes_out(Front::Gale));
    assert!(lynx_scrape_holds(Front::Fog));
    assert!(!lynx_scrape_holds(Front::Clear));
    assert_eq!(lynx_snow_speed(0, Front::Clear), 1);
    assert_eq!(lynx_snow_speed(9, Front::Clear), 2, "snowshoes");
    assert_eq!(lynx_snow_speed(0, Front::Snowfall), 2);
    assert_eq!(lynx_circuit_points(8, 4), 8);
    assert_eq!(lynx_circuit_points(200, 9), 30, "capped");
    assert!(LynxEngine::mode_supported(GameMode::SinglePlayer));
}

#[test]
fn founding_picks_a_den_lookout_coverts_and_posts() {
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
    assert!(matches!(events[0], LynxEvent::Founded { .. }));
    assert_eq!(engine.coverts.len(), 5);
    assert_eq!(engine.posts.len(), 6);
    let (resident, mate, kittens, dispersers) =
        engine.household_counts();
    assert_eq!((resident, mate, dispersers), (1, 0, 0));
    assert!(kittens >= 2);
    assert!(engine.circuit_cells() >= 20, "old paths worn");
    for post in &engine.posts {
        assert!(engine.scrape_at(*post) >= 7, "posts fresh");
    }
    assert_ne!(engine.den, engine.lookout);
}

#[test]
fn dusk_patrols_the_circuit_and_day_rests() {
    let meadow = Meadow::new();
    let mut engine = bare();
    engine.hunger = 10;
    outing(&mut engine, &meadow);
    assert!(engine.resident_out(), "cat out at dusk");
    assert!(engine.patrols >= 1, "circuit walked whole");
    assert!(engine.scrapes >= 6, "posts scraped on schedule");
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
    assert_eq!(engine.state, LynxState::Resting);
    assert_eq!(
        engine.resident_pos(),
        engine.lookout,
        "midday rest is on the lookout rock"
    );
    assert!(engine.outings >= 1);
}

#[test]
fn ambush_pounce_leaves_a_cache() {
    let meadow = Meadow::new();
    let mut engine = bare();
    engine.hunger = 95;
    for _ in 0..2_400 {
        engine.hunger = engine.hunger.max(80);
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
        if engine.kills > 0 {
            break;
        }
    }
    assert!(engine.stalks >= 1, "stalked through cover");
    assert!(engine.pounces >= 1);
    assert!(engine.kills >= 1, "a pounce landed");
    assert!(engine.cache_amount >= 2, "kill cached for nights");
    assert!(engine.is_covert(engine.cache_pos));
}

#[test]
fn cache_feeds_over_multiple_bouts() {
    let meadow = Meadow::new();
    let mut engine = bare();
    engine.hunger = 95;
    let mut saw_multi = false;
    for _ in 0..4_000 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
        );
        if engine.cache_amount >= 2 {
            saw_multi = true;
        }
        if engine.cache_feedings >= 2 {
            break;
        }
        // Keep the cat coming back hungry.
        if engine.cache_feedings >= 1 {
            engine.hunger = engine.hunger.max(70);
        }
    }
    assert!(saw_multi, "cache held several feedings");
    assert!(
        engine.cache_feedings >= 2,
        "fed from the same cache more than once"
    );
    assert!(engine.kitten_feedings >= 1, "kittens share");
}

#[test]
fn scavengers_raid_an_unattended_cache() {
    let meadow = Meadow::new();
    let mut engine = bare();
    outing(&mut engine, &meadow);
    engine.cache_pos = engine.coverts[0];
    engine.cache_amount = 3;
    // Resident far away, a fox at the cache.
    let cache = engine.cache_pos;
    let far = if cache.x > 20 { pt(1, 1) } else { pt(38, 18) };
    for lynx in &mut engine.household {
        lynx.pos = far;
    }
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[],
        &[cache],
        meadow.fields(),
    );
    assert_eq!(engine.cache_raids, 1);
    assert_eq!(engine.cache_amount, 2);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, LynxEvent::CacheRaided { .. }))
    );
}

#[test]
fn snowshoe_paws_move_fast_and_hunt_hares() {
    let meadow = Meadow::snowy();
    let mut engine = bare();
    engine.hunger = 95;
    for _ in 0..2_400 {
        engine.hunger = engine.hunger.max(80);
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Winter,
            Front::Snowfall,
        );
        if engine.snow_pounces >= 1 {
            break;
        }
    }
    assert!(engine.snowshoe, "on snowshoe ground");
    assert!(engine.snow_pounces >= 1, "deep-snow hare hunt");
    assert!(
        engine.tracks_at(engine.resident_pos()) > 0
            || engine
                .household
                .iter()
                .any(|l| engine.tracks_at(l.pos) > 0),
        "paw tracks left in snow"
    );
}

#[test]
fn wolf_near_the_cat_sends_it_home() {
    let meadow = Meadow::new();
    let mut engine = bare();
    outing(&mut engine, &meadow);
    assert!(engine.resident_out());
    let resident = engine.resident_pos();
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[resident],
        &[],
        meadow.fields(),
    );
    assert_eq!(engine.wolf_avoidances, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, LynxEvent::WolfAvoided { .. }))
    );
}

#[test]
fn storm_and_gale_shelter_but_rain_is_fine() {
    let meadow = Meadow::new();
    let mut engine = bare();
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
    assert_eq!(engine.state, LynxState::Sheltering);
    assert!(!engine.resident_out());
    let mut rainy = bare();
    for _ in 0..200 {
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
    assert!(rainy.resident_out(), "rain is hunting weather");
}

#[test]
fn sprint_at_the_den_scatters_the_household() {
    let meadow = Meadow::new();
    let mut engine = bare();
    outing(&mut engine, &meadow);
    assert!(engine.out > 0);
    let den = engine.den;
    tick(
        &mut engine,
        &meadow,
        den,
        true,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.out, 0);
    assert_eq!(engine.state, LynxState::Scattered);
}

#[test]
fn predator_at_the_den_scatters_but_not_elsewhere() {
    let meadow = Meadow::new();
    let mut engine = bare();
    outing(&mut engine, &meadow);
    let den = engine.den;
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[corner()],
        &[],
        &[],
        meadow.fields(),
    );
    assert_eq!(engine.alarms, 0, "predator elsewhere is scenery");
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[den],
        &[],
        &[],
        meadow.fields(),
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.out, 0);
}

#[test]
fn flame_at_the_den_scatters_the_household() {
    let mut meadow = Meadow::new();
    let mut engine = bare();
    outing(&mut engine, &meadow);
    let den = engine.den;
    let idx = usize::from(den.y) * 40 + usize::from(den.x);
    meadow.flame[idx] = 5;
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.out, 0);
}

#[test]
fn quiet_watch_ring_witnesses_kitten_play() {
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
    let watch = pt((engine.den.x + 6).min(38), engine.den.y);
    for _ in 0..300 {
        tick(
            &mut engine,
            &meadow,
            watch,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.kitten_plays >= 1);
    assert!(engine.play_witnesses >= 1);
    assert!(engine.play_points >= 10);
}

#[test]
fn standing_at_a_fresh_scrape_reads_the_news() {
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
    for _ in 0..80 {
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
    assert!(engine.scrape_reads >= 1);
    assert!(engine.scrape_points >= 8);
}

#[test]
fn running_a_worn_circuit_path_pays_by_span() {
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
    for x in 5..20u16 {
        engine.set_circuit(pt(x, 10), 8);
    }
    for x in 5..20u16 {
        tick(
            &mut engine,
            &meadow,
            pt(x, 10),
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    tick(
        &mut engine,
        &meadow,
        pt(20, 10),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.circuit_runs >= 1);
    assert!(engine.circuit_points >= 8);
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
    // Latched: touring again this outing pays no more.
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
fn winter_mate_visits_and_courts() {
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
    assert_eq!(engine.household_counts().1, 0);
    for _ in 0..1_200 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Winter,
            Front::Clear,
        );
    }
    assert_eq!(engine.household_counts().1, 1, "mate visiting");
    assert_eq!(engine.household_counts().2, 0, "no kittens");
    assert!(engine.mate_visits >= 1);
    assert!(engine.courtships >= 1, "courted along the circuit");
}

#[test]
fn spring_kittens_then_autumn_dispersal() {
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
    assert_eq!(engine.household_counts().1, 1);
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert_eq!(engine.household_counts().1, 0, "mate left");
    assert!(engine.household_counts().2 >= 2, "kittens born");
    assert!(engine.litters >= 1);
    for _ in 0..1_500 {
        tick(
            &mut engine,
            &meadow,
            corner(),
            false,
            SunPhase::Dusk,
            Season::Autumn,
            Front::Clear,
        );
        if engine.dispersals >= 1 {
            break;
        }
    }
    assert!(engine.dispersals >= 1, "young dispersed away");
    assert_eq!(engine.household_counts().2, 0);
}

#[test]
fn hunger_drives_hunting() {
    let meadow = Meadow::new();
    let mut fed = bare();
    fed.hunger = 0;
    for _ in 0..900 {
        fed.hunger = fed.hunger.min(10);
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
    let mut hungry = bare();
    hungry.hunger = 95;
    for _ in 0..900 {
        hungry.hunger = hungry.hunger.max(80);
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
    assert!(
        hungry.stalks > fed.stalks,
        "hungry stalks {} vs fed {}",
        hungry.stalks,
        fed.stalks
    );
}

#[test]
fn same_seed_same_den() {
    let meadow = Meadow::new();
    let mut a = bare();
    let mut b = bare();
    for _ in 0..300 {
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
    assert_eq!(a.lookout, b.lookout);
    assert_eq!(a.posts, b.posts);
    assert_eq!(a.coverts, b.coverts);
    assert_eq!(a.resident_pos(), b.resident_pos());
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn glyphs_colors_and_wash_read() {
    let meadow = Meadow::new();
    let mut engine = bare();
    outing(&mut engine, &meadow);
    // Kittens tumbling on the den cell show
    // themselves; move them off to read the den.
    for lynx in &mut engine.household {
        if lynx.pos == engine.den {
            lynx.pos = corner();
        }
    }
    assert_eq!(engine.glyph_at(engine.den), Some('▲'));
    assert!(engine.strong_at(engine.den));
    assert!(engine.color_at(engine.den).is_some());
    assert!(engine.wash_at(engine.den).is_some());
    let post = engine.posts[0];
    assert_eq!(engine.glyph_at(post), Some('‡'));
    let resident = engine.resident_pos();
    if engine.resident_out() {
        assert_eq!(engine.glyph_at(resident), Some('Ψ'));
        assert!(engine.strong_at(resident));
    }
    assert!(engine.hud_label().contains("[6]"));
    assert_ne!(engine.summary_lines().len(), 0);
    assert_ne!(engine.rank().len(), 0);
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    assert!(engine.toggle_view());
    assert_eq!(engine.toggles, 2);
    engine.reset(7, 40, 20);
    assert!(engine.view, "overlay survives reset");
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
    assert!(game.lynx.founded);
    assert!(game.lynx.is_generated());
    let view = game.lynx.view;
    assert_eq!(game.toggle_lynx_view(), !view);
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
    for _ in 0..60 {
        game.season.front = Front::Clear;
        game.season.intensity = 1;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.lynx.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_lynx_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.lynx.ticks, game.lynx.ticks);
    assert_eq!(saved.lynx.den, game.lynx.den);
    assert_eq!(
        saved.lynx.household.len(),
        game.lynx.household.len()
    );
}
