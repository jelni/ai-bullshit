//! Bear Engine tests: den founding, feeding
//! grounds by kind, the fat year (spring
//! emergence, summer foraging, autumn
//! hyperphagia, winter hibernation, stir and
//! wake), dominance at the food, scatters,
//! witness / sign / path / tour verbs, weather
//! gating, determinism, and game integration.

use snake_game::game::{
    BEAR_GROUND_BERRY, BEAR_GROUND_DIGGING, BEAR_GROUND_FISHING,
    BearEngine, BearEvent, BearFields, BearMood, BearState,
    Difficulty, Front, Game, GameState, SaveState, Season,
    SunPhase, Theme, bear_comes_out, bear_family, bear_fat_gain,
    bear_feed_ticks, bear_mild, bear_path_points, bear_sign_holds,
    bear_starting_fat,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A rich meadow: thick berry flora, raised
/// dry ground to the north, a shallow fishing
/// strip to the east, rabbits and deer about.
struct Meadow {
    flora: Vec<u8>,
    flame: Vec<u8>,
    level: Vec<u8>,
    ice: Vec<u8>,
    depth: Vec<u8>,
    forage_animals: Vec<u8>,
}

impl Meadow {
    fn new() -> Self {
        let mut level = vec![0u8; 40 * 20];
        let mut depth = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                level[y * 40 + x] =
                    u8::try_from(12 - y / 2).unwrap_or(0);
                if x >= 34 {
                    depth[y * 40 + x] = 1;
                }
            }
        }
        Self {
            flora: vec![160; 40 * 20],
            flame: vec![0; 40 * 20],
            level,
            ice: vec![0; 40 * 20],
            depth,
            forage_animals: vec![1; 40 * 20],
        }
    }

    fn fields(&self) -> BearFields<'_> {
        BearFields {
            flora: &self.flora,
            flame: &self.flame,
            level: &self.level,
            ice: &self.ice,
            depth: &self.depth,
            forage_animals: &self.forage_animals,
        }
    }
}

fn bare() -> BearEngine {
    let mut engine = BearEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine
}

fn tick(
    engine: &mut BearEngine,
    meadow: &Meadow,
    head: Point,
    sprinting: bool,
    phase: SunPhase,
    season: Season,
    front: Front,
) -> Vec<BearEvent> {
    engine.on_tick(
        head,
        sprinting,
        phase,
        season,
        front,
        1,
        &[],
        &[],
        meadow.fields(),
    )
}

fn corner() -> Point {
    pt(1, 18)
}

fn run(
    engine: &mut BearEngine,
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

/// A head cell in the watch ring of `center`.
fn ring_of(center: Point) -> Point {
    pt(
        (center.x + 6).min(38),
        center.y.min(18),
    )
}

#[test]
fn family_shape_and_pure_gates() {
    let (resident, mate, cubs, yearlings) =
        bear_family(42, Season::Summer);
    assert_eq!(resident, 1, "one resident adult");
    assert_eq!(mate, 1, "summer mate");
    assert!((1..=3).contains(&cubs));
    assert_eq!(yearlings, 0);
    assert_eq!(bear_family(42, Season::Spring).1, 0);
    assert!((1..=3).contains(&bear_family(42, Season::Spring).2));
    assert!((1..=2).contains(&bear_family(42, Season::Autumn).3));
    assert!((1..=2).contains(&bear_family(42, Season::Winter).3));
    assert_eq!(bear_family(42, Season::Winter).2, 0);
    // The fat year in pure functions.
    assert!(bear_fat_gain(Season::Autumn) > bear_fat_gain(Season::Summer));
    assert!(bear_fat_gain(Season::Summer) > bear_fat_gain(Season::Spring));
    assert!(
        bear_feed_ticks(Season::Autumn)
            > bear_feed_ticks(Season::Summer),
        "hyperphagia lengthens bouts"
    );
    assert!(bear_starting_fat(Season::Winter) > 80);
    assert!(bear_starting_fat(Season::Spring) < 30, "lean emergence");
    assert!(bear_comes_out(Front::Rain), "rain is foraging weather");
    assert!(!bear_comes_out(Front::Storm));
    assert!(!bear_comes_out(Front::Gale));
    assert!(bear_sign_holds(Front::Rain));
    assert!(!bear_sign_holds(Front::Clear));
    assert!(bear_mild(Front::Clear));
    assert!(!bear_mild(Front::Snowfall));
    assert_eq!(bear_path_points(8, 4), 8);
    assert_eq!(bear_path_points(200, 9), 30, "capped");
}

#[test]
fn founding_picks_dry_den_grounds_and_rub_trees() {
    let meadow = Meadow::new();
    let mut engine = bare();
    let events = tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(engine.founded);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BearEvent::Founded { .. }))
    );
    assert_eq!(engine.rub_trees.len(), 6);
    assert_eq!(engine.grounds.len(), 6);
    assert_eq!(engine.ground_kinds.len(), 6);
    assert!(
        engine.grounds_of_kind(BEAR_GROUND_FISHING) >= 1,
        "shallows nearby mean a fishing spot: {:?}",
        engine.ground_kinds
    );
    assert!(engine.grounds_of_kind(BEAR_GROUND_BERRY) >= 1);
    let den_idx =
        usize::from(engine.den.y) * 40 + usize::from(engine.den.x);
    assert_eq!(meadow.depth[den_idx], 0, "den is dry");
    assert!(engine.path_cells() > 0, "worn paths founded");
    assert!(engine.sign_cells() > 0, "claw sign founded");
    assert_eq!(engine.fat, bear_starting_fat(Season::Summer));
    assert_eq!(engine.family_counts().0, 1);
}

#[test]
fn digging_grounds_on_bare_land() {
    let mut meadow = Meadow::new();
    meadow.flora = vec![10; 40 * 20];
    meadow.depth = vec![0; 40 * 20];
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    assert!(
        engine.grounds_of_kind(BEAR_GROUND_DIGGING) >= 1,
        "bare land digs: {:?}",
        engine.ground_kinds
    );
}

#[test]
fn summer_dusk_roams_the_round() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 900, SunPhase::Dusk, Season::Summer, Front::Clear);
    assert!(engine.outings >= 1 || engine.out > 0);
    assert!(engine.rubs > 0, "rub trees marked");
    assert!(
        engine.forage_trips > 0 || engine.rounds > 0,
        "round walked: rounds={} trips={}",
        engine.rounds,
        engine.forage_trips
    );
}

#[test]
fn summer_feeding_packs_fat() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 2_400, SunPhase::Dusk, Season::Summer, Front::Clear);
    assert!(engine.feedings > 0, "bouts happened");
    assert!(
        engine.fat > bear_starting_fat(Season::Summer),
        "fat rose: {}",
        engine.fat
    );
    assert!(engine.fat <= 100);
}

#[test]
fn autumn_hyperphagia_fattens_fast() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 720, SunPhase::Day, Season::Autumn, Front::Clear);
    assert!(engine.feedings >= 3, "bouts: {}", engine.feedings);
    assert!(
        engine.fat >= bear_starting_fat(Season::Autumn) + 16,
        "hyperphagia fat: {}",
        engine.fat
    );
}

#[test]
fn winter_hibernation_absent_and_draining() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        360,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    assert_eq!(engine.state, BearState::Hibernating);
    assert!(engine.is_hibernating());
    assert_eq!(engine.out, 0, "mostly absent");
    assert!(engine.hibernation_ticks >= 300);
    let drained = bear_starting_fat(Season::Winter) - engine.fat;
    assert!(
        (20..=40).contains(&drained),
        "fat drained ~1/12 ticks: {drained}"
    );
}

#[test]
fn mild_weather_stirs_the_sleeper() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    engine.stir_cooldown = 0;
    let events = tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Clear,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BearEvent::Stirred { .. })),
        "stirred: {events:?}"
    );
    run(&mut engine, &meadow, 5, SunPhase::Day, Season::Winter, Front::Clear);
    assert_eq!(engine.state, BearState::Stirring);
    assert!(engine.resident_out());
    // Stir over: back to sleep.
    run(
        &mut engine,
        &meadow,
        400,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    assert_eq!(engine.state, BearState::Hibernating);
    assert_eq!(engine.out, 0);
}

#[test]
fn disturbance_wakes_hibernating_bear() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        60,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    assert_eq!(engine.out, 0);
    let den = engine.den;
    let events = tick(
        &mut engine,
        &meadow,
        den,
        true,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            BearEvent::Alarm { woke: true, .. }
        )),
        "woke in alarm: {events:?}"
    );
    assert_eq!(engine.wake_alarms, 1);
    assert!(engine.resident_out(), "came out to the den mouth");
}

#[test]
fn lean_bear_wakes_and_forages_in_winter() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    engine.fat = 0;
    run(
        &mut engine,
        &meadow,
        600,
        SunPhase::Dusk,
        Season::Winter,
        Front::Clear,
    );
    assert!(
        engine.out > 0 || engine.forage_trips > 0,
        "lean wake forages: out={} trips={}",
        engine.out,
        engine.forage_trips
    );
}

#[test]
fn spring_emergence_with_cubs() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(
        &mut engine,
        &meadow,
        720,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
    );
    let fat_before = engine.fat;
    let events = tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BearEvent::Emerged { .. }))
    );
    assert!(engine.family_counts().2 >= 1, "cubs emerged");
    assert_eq!(engine.family_counts().3, 0, "yearlings dispersed");
    assert!(engine.dispersals >= 1);
    assert_eq!(engine.emergence_fat, fat_before);
    assert!(fat_before < 40, "emerged lean: {fat_before}");
    run(&mut engine, &meadow, 10, SunPhase::Day, Season::Spring, Front::Clear);
    assert_eq!(engine.state, BearState::Emerging);
    assert!(engine.resident_out());
}

#[test]
fn emergence_witness_verb_pays() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
    );
    let head = ring_of(engine.den);
    for _ in 0..80 {
        tick(
            &mut engine,
            &meadow,
            head,
            false,
            SunPhase::Day,
            Season::Spring,
            Front::Clear,
        );
    }
    assert_eq!(engine.emergence_witnesses, 1);
    assert_eq!(engine.emergence_points, 14);
    assert_eq!(engine.rank(), "Emergence Witness");
}

#[test]
fn cub_play_witness_verb_pays() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
    );
    let head = ring_of(engine.den);
    for _ in 0..120 {
        tick(
            &mut engine,
            &meadow,
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
        );
    }
    assert!(engine.play_witnesses >= 1, "cub play witnessed");
    assert!(engine.play_points >= 10);
}

#[test]
fn fishing_catch_witness_verb_pays() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let fishing = engine
        .grounds
        .iter()
        .zip(&engine.ground_kinds)
        .find(|(_, kind)| **kind == BEAR_GROUND_FISHING)
        .map(|(ground, _)| *ground)
        .expect("a fishing ground");
    let head = pt(fishing.x.saturating_sub(6).max(1), fishing.y);
    // Stage strikes at the shallows until one
    // lands; the witness in the ring must pay.
    for _ in 0..60 {
        if engine.fishing_witnesses > 0 {
            break;
        }
        for bear in &mut engine.family {
            if bear.role == snake_game::game::BearRole::Resident {
                bear.out = true;
                bear.pos = fishing;
                bear.target = fishing;
                bear.mood = BearMood::Waiting;
                bear.busy_ticks = 1;
            }
        }
        engine.hunger = 90;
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
    assert!(engine.fishing_catches >= 1, "a fish was caught");
    assert_eq!(engine.fishing_witnesses, 1);
    assert_eq!(engine.fishing_points, 14);
}

#[test]
fn fresh_claw_sign_read_verb_pays() {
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
    let tree = engine.rub_trees[0];
    for _ in 0..60 {
        tick(
            &mut engine,
            &meadow,
            tree,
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
fn running_a_worn_path_pays_by_span() {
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
        engine.set_path(pt(x, 15), 6);
    }
    for x in 5..20u16 {
        tick(
            &mut engine,
            &meadow,
            pt(x, 15),
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
        );
    }
    tick(
        &mut engine,
        &meadow,
        pt(20, 16),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
    );
    assert_eq!(engine.path_runs, 1);
    assert!(engine.path_points > 0 && engine.path_points <= 30);
}

#[test]
fn touring_every_rub_tree_pays_once_per_outing() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let trees = engine.rub_trees.clone();
    for tree in &trees {
        tick(
            &mut engine,
            &meadow,
            *tree,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1);
    assert_eq!(engine.tour_points, 12);
    for tree in &trees {
        tick(
            &mut engine,
            &meadow,
            *tree,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
        );
    }
    assert_eq!(engine.tours, 1, "latched per outing");
}

#[test]
fn sprint_at_the_den_scatters_the_family() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 300, SunPhase::Dusk, Season::Summer, Front::Clear);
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
    assert!(engine.hide_ticks > 0);
}

#[test]
fn predator_at_the_den_scatters_but_not_elsewhere() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 300, SunPhase::Dusk, Season::Summer, Front::Clear);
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
        meadow.fields(),
    );
    let alarms_before = engine.alarms;
    engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[den],
        &[],
        meadow.fields(),
    );
    assert!(engine.alarms > alarms_before);
    assert_eq!(engine.out, 0);
}

#[test]
fn flame_at_the_den_scatters_the_family() {
    let mut meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 300, SunPhase::Dusk, Season::Summer, Front::Clear);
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
    assert!(engine.alarms >= 1);
    assert_eq!(engine.out, 0);
}

#[test]
fn bear_displaces_smaller_predators_at_food() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let ground = engine.grounds[0];
    engine.patch_pos = ground;
    engine.patch_amount = 3;
    for bear in &mut engine.family {
        if bear.role == snake_game::game::BearRole::Resident {
            bear.out = true;
            bear.pos = ground;
            bear.target = ground;
            bear.mood = BearMood::Feeding;
            bear.busy_ticks = 40;
        }
    }
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[pt(ground.x + 2, ground.y)],
        meadow.fields(),
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BearEvent::Displaced { .. })),
        "displaced: {events:?}"
    );
    assert!(engine.resident_out(), "bear keeps feeding");
}

#[test]
fn whole_pack_makes_the_bear_yield() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(
        &mut engine,
        &meadow,
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
    );
    let ground = engine.grounds[0];
    engine.patch_pos = ground;
    engine.patch_amount = 3;
    for bear in &mut engine.family {
        if bear.role == snake_game::game::BearRole::Resident {
            bear.out = true;
            bear.pos = ground;
            bear.target = ground;
            bear.mood = BearMood::Feeding;
            bear.busy_ticks = 40;
        }
    }
    let pack = [
        pt(ground.x + 1, ground.y),
        pt(ground.x + 2, ground.y),
        pt(ground.x, ground.y + 1),
    ];
    let events = engine.on_tick(
        corner(),
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &pack,
        meadow.fields(),
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BearEvent::YieldedToPack { .. })),
        "yielded: {events:?}"
    );
    assert_eq!(engine.pack_yields, 1);
}

#[test]
fn storm_shelters_but_rain_forages() {
    let meadow = Meadow::new();
    let mut storm = bare();
    run(&mut storm, &meadow, 300, SunPhase::Dusk, Season::Summer, Front::Storm);
    assert_eq!(storm.out, 0, "storm keeps the bear in");
    let mut rain = bare();
    run(&mut rain, &meadow, 300, SunPhase::Dusk, Season::Summer, Front::Rain);
    assert!(
        rain.out > 0 || rain.rubs > 0,
        "rain is foraging weather"
    );
}

#[test]
fn full_year_turns() {
    let meadow = Meadow::new();
    let mut engine = bare();
    tick(&mut engine, &meadow, corner(), false, SunPhase::Day, Season::Spring, Front::Clear);
    assert!(engine.family_counts().2 >= 1, "spring cubs");
    tick(&mut engine, &meadow, corner(), false, SunPhase::Dusk, Season::Summer, Front::Clear);
    assert_eq!(engine.family_counts().1, 1, "summer mate");
    tick(&mut engine, &meadow, corner(), false, SunPhase::Day, Season::Autumn, Front::Clear);
    assert_eq!(engine.family_counts().1, 0, "mate gone");
    assert!(engine.family_counts().3 >= 1, "yearlings");
    assert_eq!(engine.family_counts().2, 0);
    let events = tick(&mut engine, &meadow, corner(), false, SunPhase::Day, Season::Winter, Front::Snowfall);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BearEvent::HibernationBegan { .. }))
    );
    run(&mut engine, &meadow, 30, SunPhase::Day, Season::Winter, Front::Snowfall);
    assert_eq!(engine.state, BearState::Hibernating);
    tick(&mut engine, &meadow, corner(), false, SunPhase::Day, Season::Spring, Front::Clear);
    assert!(engine.emergences >= 2, "second emergence");
    assert!(engine.family_counts().2 >= 1, "new cubs");
}

#[test]
fn hunger_drives_foraging() {
    let meadow = Meadow::new();
    let mut fed = bare();
    for _ in 0..900 {
        fed.hunger = fed.hunger.min(10);
        tick(&mut fed, &meadow, corner(), false, SunPhase::Dusk, Season::Summer, Front::Clear);
    }
    let mut hungry = bare();
    for _ in 0..900 {
        hungry.hunger = hungry.hunger.max(80);
        tick(&mut hungry, &meadow, corner(), false, SunPhase::Dusk, Season::Summer, Front::Clear);
    }
    assert!(
        hungry.forage_trips > fed.forage_trips,
        "hungry trips {} vs fed {}",
        hungry.forage_trips,
        fed.forage_trips
    );
}

#[test]
fn same_seed_same_den_and_fat() {
    let meadow = Meadow::new();
    let mut a = bare();
    let mut b = bare();
    for _ in 0..600 {
        tick(&mut a, &meadow, corner(), false, SunPhase::Dusk, Season::Autumn, Front::Clear);
        tick(&mut b, &meadow, corner(), false, SunPhase::Dusk, Season::Autumn, Front::Clear);
    }
    assert_eq!(a.den, b.den);
    assert_eq!(a.daybed, b.daybed);
    assert_eq!(a.rub_trees, b.rub_trees);
    assert_eq!(a.grounds, b.grounds);
    assert_eq!(a.ground_kinds, b.ground_kinds);
    assert_eq!(a.fat, b.fat);
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn glyphs_colors_and_wash_read() {
    let meadow = Meadow::new();
    let mut engine = bare();
    run(&mut engine, &meadow, 300, SunPhase::Dusk, Season::Summer, Front::Clear);
    for bear in &mut engine.family {
        if bear.pos == engine.den {
            bear.pos = corner();
            bear.out = false;
        }
    }
    assert_eq!(engine.glyph_at(engine.den), Some('⌂'));
    assert!(engine.strong_at(engine.den));
    assert!(engine.color_at(engine.den).is_some());
    assert!(engine.wash_at(engine.den).is_some());
    let tree = engine.rub_trees[0];
    assert_eq!(engine.glyph_at(tree), Some('†'));
    assert!(engine.hud_label().contains("[7]"));
    assert!(engine.hud_label().contains("fat"));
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
    assert!(game.bear.founded);
    assert!(game.bear.is_generated());
    let view = game.bear.view;
    assert_eq!(game.toggle_bear_view(), !view);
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
        game.season.front = Front::Clear;
        game.season.intensity = 1;
        game.update();
        if game.state != GameState::Playing {
            game.state = GameState::Playing;
        }
    }
    assert!(game.bear.founded);
    let path = std::env::temp_dir().join(format!(
        "snake_bear_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().unwrap());
    let json = std::fs::read_to_string(&path).unwrap();
    let saved: SaveState = serde_json::from_str(&json).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(saved.bear.ticks, game.bear.ticks);
    assert_eq!(saved.bear.den, game.bear.den);
    assert_eq!(saved.bear.fat, game.bear.fat);
    assert_eq!(saved.bear.family.len(), game.bear.family.len());
}
