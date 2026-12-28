//! Wind Engine tests: seeded airflow shaped by terrain and
//! flora, front strengths, lee shelter, contour deflection,
//! gusts, veering, tail/headwind streaks, downwind-approach
//! bonus, prey winding, scent field advection, and
//! game-layer integration.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, Difficulty,
    DOWNWIND_BONUS_CAP, DOWNWIND_MIN_STREAK, FloraEngine,
    Front, Game, GameState, ScentChannel, ScentEngine,
    ScentSource, TerrainEngine, Theme, WaterEngine,
    WIND_ALIGN_MIN, WIND_EXPOSED_SPEED, WIND_MAX_SPEED,
    WIND_SHELTER_SPEED, WindEngine, WindEvent, compass_of,
    compass_of_vector, front_base_speed,
};
use snake_game::snake::{Direction, Point};

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn landscape(
    seed: u64,
) -> (TerrainEngine, WaterEngine, FloraEngine, WindEngine) {
    let mut terrain = TerrainEngine::default();
    terrain.reset(seed, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(seed, 40, 20, &terrain.levels);
    let mut flora = FloraEngine::default();
    flora.reset(seed, 40, 20, &terrain.levels, &water.depth);
    let mut wind = WindEngine::default();
    wind.reset(seed, 40, 20, &terrain.levels, &flora.density);
    (terrain, water, flora, wind)
}

/// Flat board, no flora: shaping is then purely the front.
fn flat(front: Front, heading: Direction) -> WindEngine {
    let levels = vec![4u8; 40 * 20];
    let density = vec![0u8; 40 * 20];
    let mut wind = WindEngine::default();
    wind.reset(7, 40, 20, &levels, &density);
    wind.shape(front, 1, heading, &levels, &density);
    wind
}

#[test]
fn field_is_seeded_and_deterministic() {
    let (_, _, _, a) = landscape(42);
    let (_, _, _, b) = landscape(42);
    let (_, _, _, c) = landscape(43);
    assert_eq!(a.vx, b.vx, "same seed, same air");
    assert_eq!(a.vy, b.vy);
    assert_eq!(a.shelter, b.shelter);
    assert_ne!(a.vx, c.vx, "different seed, different air");
    assert_eq!(a.vx.len(), 40 * 20);
    assert!(a.is_generated());
}

#[test]
fn front_strengths_order_the_air() {
    assert!(front_base_speed(Front::Fog, 1) < front_base_speed(Front::Clear, 1));
    assert!(front_base_speed(Front::Clear, 1) < front_base_speed(Front::LeafFall, 1));
    assert!(front_base_speed(Front::LeafFall, 1) < front_base_speed(Front::Storm, 1));
    assert_eq!(front_base_speed(Front::Gale, 3), WIND_MAX_SPEED);
    assert!(
        front_base_speed(Front::Rain, 3)
            > front_base_speed(Front::Rain, 1),
        "intensity stiffens the front"
    );
    let fog = flat(Front::Fog, Direction::Right);
    let gale = flat(Front::Gale, Direction::Right);
    assert!(gale.mean_speed_x10() > fog.mean_speed_x10() * 3);
}

#[test]
fn prevailing_wind_blows_the_season_heading() {
    // Veer may shift one compass point, never reverse.
    for heading in [
        Direction::Right,
        Direction::Down,
        Direction::Left,
        Direction::Up,
    ] {
        let wind = flat(Front::Gale, heading);
        let diff = (i16::from(wind.compass)
            - i16::from(compass_of(heading)))
        .rem_euclid(8);
        assert!(
            diff <= 1 || diff >= 7,
            "{heading:?} veered to compass {}",
            wind.compass
        );
        let (vx, vy) = wind.vector_at(pt(20, 10));
        assert!(vx.abs() + vy.abs() > 0, "air moves");
    }
    assert_eq!(compass_of_vector(5, 0), 0);
    assert_eq!(compass_of_vector(0, 5), 2);
    assert_eq!(compass_of_vector(-5, 0), 4);
    assert_eq!(compass_of_vector(0, -5), 6);
    assert_eq!(compass_of_vector(4, 4), 1);
}

#[test]
fn high_ground_is_exposed_and_lee_is_sheltered() {
    // A ridge wall at x=20, level 9; flat level 2 elsewhere.
    // Wind from the west: cells just east of the ridge sit
    // in its lee, the ridge crest itself is exposed.
    let mut levels = vec![2u8; 40 * 20];
    for y in 0..20usize {
        levels[y * 40 + 20] = 9;
    }
    let density = vec![0u8; 40 * 20];
    let mut wind = WindEngine::default();
    wind.reset(7, 40, 20, &levels, &density);
    // Force due-east prevailing by shaping until veer agrees
    // (seed 7 veer offset is fixed; accept east-ish and use
    // the crest/lee contrast wherever the flow crosses).
    wind.shape(Front::Gale, 1, Direction::Right, &levels, &density);
    let crest = wind.speed_at(pt(20, 10));
    let lee = wind.speed_at(pt(22, 10));
    assert!(
        wind.shelter_at(pt(22, 10)) > wind.shelter_at(pt(20, 10)),
        "lee shelters: {} vs {}",
        wind.shelter_at(pt(22, 10)),
        wind.shelter_at(pt(20, 10))
    );
    assert!(crest > lee, "crest {crest} faster than lee {lee}");
    assert!(crest >= WIND_EXPOSED_SPEED);
}

#[test]
fn dense_flora_drags_the_air_down() {
    let levels = vec![4u8; 40 * 20];
    let bare = vec![0u8; 40 * 20];
    let thicket = vec![9u8; 40 * 20];
    let mut open = WindEngine::default();
    open.reset(7, 40, 20, &levels, &bare);
    open.shape(Front::Gale, 1, Direction::Right, &levels, &bare);
    let mut wooded = WindEngine::default();
    wooded.reset(7, 40, 20, &levels, &thicket);
    wooded.shape(
        Front::Gale,
        1,
        Direction::Right,
        &levels,
        &thicket,
    );
    assert!(
        wooded.mean_speed_x10() < open.mean_speed_x10(),
        "canopy slows the air: {} vs {}",
        wooded.mean_speed_x10(),
        open.mean_speed_x10()
    );
    assert!(wooded.shelter_percent() >= open.shelter_percent());
}

#[test]
fn alignment_reads_tail_and_head_wind() {
    let wind = flat(Front::Gale, Direction::Right);
    let head = pt(20, 10);
    let (vx, _) = wind.vector_at(head);
    if vx >= WIND_ALIGN_MIN {
        assert!(wind.alignment_at(head, Direction::Right) >= WIND_ALIGN_MIN);
        assert!(wind.alignment_at(head, Direction::Left) <= -WIND_ALIGN_MIN);
        assert_eq!(
            wind.alignment_at(head, Direction::Right),
            -wind.alignment_at(head, Direction::Left)
        );
    }
}

#[test]
fn downwind_approach_pays_on_eating() {
    // Stage a strong east wind; walk west into its face.
    let mut wind = flat(Front::Gale, Direction::Right);
    // Pin the field eastward so the test is veer-proof.
    wind.vx.fill(7);
    wind.vy.fill(0);
    wind.compass = 0;
    let mut events = Vec::new();
    for x in (10..20u16).rev() {
        events = wind.on_head(pt(x, 10), Direction::Left, false);
    }
    assert!(wind.downwind_streak >= DOWNWIND_MIN_STREAK);
    assert!(wind.headwind_ticks >= DOWNWIND_MIN_STREAK);
    let eat = wind.on_head(pt(9, 10), Direction::Left, true);
    let bonus = eat.iter().find_map(|event| match event {
        WindEvent::DownwindBonus { points, .. } => Some(*points),
        _ => None,
    });
    assert!(bonus.is_some(), "approach paid: {eat:?} after {events:?}");
    assert!(bonus.unwrap() <= DOWNWIND_BONUS_CAP);
    assert_eq!(wind.downwind_bonuses, 1);
    assert_eq!(wind.downwind_streak, 0, "streak spent");
    assert_eq!(WindEngine::downwind_points(0), 0);
    assert_eq!(
        WindEngine::downwind_points(100),
        DOWNWIND_BONUS_CAP
    );
}

#[test]
fn tailwind_run_announces_at_milestone() {
    let mut wind = flat(Front::Gale, Direction::Right);
    wind.vx.fill(7);
    wind.vy.fill(0);
    let mut runs = Vec::new();
    for x in 5..25u16 {
        runs.extend(
            wind.on_head(pt(x, 10), Direction::Right, false),
        );
    }
    assert!(wind.best_tailwind >= 12);
    assert!(
        runs.iter()
            .any(|e| matches!(e, WindEvent::TailwindRun { .. })),
        "milestone announced: {runs:?}"
    );
    assert_eq!(wind.downwind_streak, 0);
}

#[test]
fn crosswind_leaks_streaks_and_wrap_breaks_them() {
    let mut wind = flat(Front::Gale, Direction::Right);
    wind.vx.fill(7);
    wind.vy.fill(0);
    for x in (12..18u16).rev() {
        wind.on_head(pt(x, 10), Direction::Left, false);
    }
    let streak = wind.downwind_streak;
    assert!(streak > 0);
    // Turn north: crosswind leaks the streak.
    wind.on_head(pt(11, 9), Direction::Up, false);
    assert!(wind.downwind_streak < streak);
    // Teleport: streaks break outright.
    wind.on_head(pt(30, 15), Direction::Left, false);
    assert_eq!(wind.downwind_streak, 0);
}

#[test]
fn gusts_roll_through_strong_fronts_only() {
    let levels = vec![9u8; 40 * 20];
    let density = vec![0u8; 40 * 20];
    let mut wind = WindEngine::default();
    wind.reset(7, 40, 20, &levels, &density);
    let mut gust_events = 0;
    for tick in 0..240u16 {
        wind.shape(
            Front::Gale,
            1,
            Direction::Right,
            &levels,
            &density,
        );
        let head = pt(5 + tick % 30, 10);
        gust_events += wind
            .on_head(head, Direction::Right, false)
            .iter()
            .filter(|e| matches!(e, WindEvent::Gust { .. }))
            .count();
    }
    assert!(wind.gust_ticks > 0, "gust bands crossed the head");
    assert!(gust_events > 0, "gusts announced");
    // Fog never gusts.
    let mut calm = flat(Front::Fog, Direction::Right);
    for x in 5..35u16 {
        calm.on_head(pt(x, 10), Direction::Right, false);
    }
    assert_eq!(calm.gust_ticks, 0);
}

#[test]
fn wind_veers_over_time() {
    let mut wind = flat(Front::Clear, Direction::Right);
    let mut veers = 0;
    for _ in 0..(snake_game::game::VEER_TICKS + 2) {
        veers += wind
            .on_head(pt(20, 10), Direction::Right, false)
            .iter()
            .filter(|e| matches!(e, WindEvent::Veer { .. }))
            .count();
    }
    assert!(veers >= 1);
    assert!(wind.veers >= 1);
}

#[test]
fn prey_downwind_winds_the_snake() {
    let mut wind = flat(Front::Gale, Direction::Right);
    wind.vx.fill(8);
    wind.vy.fill(0);
    let head = pt(10, 10);
    assert!(
        wind.prey_winds_snake(head, pt(15, 10)),
        "prey east of an east wind smells the snake"
    );
    assert!(
        !wind.prey_winds_snake(head, pt(5, 10)),
        "prey upwind smells nothing"
    );
    assert!(
        !wind.prey_winds_snake(head, pt(10, 16)),
        "prey crosswind is safe"
    );
    assert!(
        !wind.prey_winds_snake(head, pt(30, 10)),
        "too far to wind"
    );
    wind.note_prey_winded();
    assert!(
        !wind.prey_winds_snake(head, pt(15, 10)),
        "cooldown gates repeat alerts"
    );
    assert_eq!(wind.prey_winded, 1);
}

#[test]
fn scent_advects_along_the_local_field() {
    // East wind field: a source's plume stretches east,
    // not west, even with no Gale/Storm uniform gust.
    let mut scent = ScentEngine::default();
    let blocked = HashSet::new();
    let sources = [ScentSource {
        point: pt(20, 10),
        channel: ScentChannel::Food,
        amount: 120,
    }];
    let vx = vec![8i8; 40 * 20];
    let vy = vec![0i8; 40 * 20];
    for _ in 0..12 {
        scent.tick_with_wind_field(
            40,
            20,
            &blocked,
            &sources,
            pt(5, 5),
            (&vx, &vy),
            990,
            false,
        );
    }
    let east = scent.level_at(pt(26, 10), ScentChannel::Food);
    let west = scent.level_at(pt(14, 10), ScentChannel::Food);
    assert!(
        east > west,
        "plume stretches downwind: east {east} west {west}"
    );
    assert!(east > 0);
}

#[test]
fn sheltered_air_pools_scent() {
    // Same source, still air vs tearing wind: the sheltered
    // cell keeps more of its smell.
    let run = |wind_x: i8| {
        let mut scent = ScentEngine::default();
        let blocked = HashSet::new();
        let sources = [ScentSource {
            point: pt(20, 10),
            channel: ScentChannel::Prey,
            amount: 100,
        }];
        let vx = vec![wind_x; 40 * 20];
        let vy = vec![0i8; 40 * 20];
        for _ in 0..10 {
            scent.tick_with_wind_field(
                40,
                20,
                &blocked,
                &sources,
                pt(5, 5),
                (&vx, &vy),
                990,
                false,
            );
        }
        scent.level_at(pt(20, 10), ScentChannel::Prey)
    };
    assert!(run(0) > run(9), "still air pools, gale strips");
}

#[test]
fn glyphs_are_sparse_and_speed_gated() {
    let fog = flat(Front::Fog, Direction::Right);
    let mut fog_glyphs = 0;
    for y in 0..20u16 {
        for x in 0..40u16 {
            if fog.glyph_at(pt(x, y)).is_some() {
                fog_glyphs += 1;
            }
        }
    }
    assert_eq!(fog_glyphs, 0, "fog air shows no streaks");
    let gale = flat(Front::Gale, Direction::Right);
    let mut gale_glyphs = 0;
    for y in 0..20u16 {
        for x in 0..40u16 {
            if gale.glyph_at(pt(x, y)).is_some() {
                gale_glyphs += 1;
            }
        }
    }
    assert!(gale_glyphs > 20, "gale streaks ride the field");
    assert!(gale_glyphs < 400, "but stay sparse");
}

#[test]
fn hud_summary_and_rank_read_true() {
    let mut wind = flat(Front::Gale, Direction::Right);
    wind.vx.fill(7);
    wind.vy.fill(0);
    for x in (10..18u16).rev() {
        wind.on_head(pt(x, 10), Direction::Left, false);
    }
    let hud = wind.hud_label();
    assert!(hud.contains("🌬"), "{hud}");
    assert!(hud.contains("in face"), "{hud}");
    let lines = wind.summary_lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Wind:"), "{}", lines[0]);
    assert_eq!(WindEngine::default().summary_lines().len(), 0);
    assert_eq!(WindEngine::default().rank(), "Ungrown");
    assert!(wind.shelter_percent() <= 100);
    assert!(wind.windiest_cell().is_some());
    assert!(wind.speed_at(pt(20, 10)) <= WIND_MAX_SPEED);
    assert_eq!(wind.speed_at(pt(99, 99)), 0, "off-board still");
    let _ = WIND_SHELTER_SPEED;
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut wind = WindEngine::default();
    assert!(wind.view);
    assert!(!wind.toggle_view());
    assert!(wind.toggle_view());
    assert_eq!(wind.toggles, 2);
    // View preference survives reset.
    wind.toggle_view();
    let levels = vec![0u8; 40 * 20];
    let density = vec![0u8; 40 * 20];
    wind.reset(1, 40, 20, &levels, &density);
    assert!(!wind.view);
}

#[test]
fn game_tick_shapes_air_and_grades_head() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..30 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.wind.is_generated());
    assert!(game.wind.ticks > 0, "wind ticked with the game");
    assert!(game.wind.base_speed > 0);
    assert!(game.wind.hud_label().contains("🌬"));
}

#[test]
fn game_toggle_wind_view_announces() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    let before = game.wind.view;
    let view = game.toggle_wind_view();
    assert_eq!(view, !before);
    let events = game.drain_audio_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AudioEvent::Wind { moment: 3, .. })),
        "toggle chirps: {events:?}"
    );
}

#[test]
fn chronicle_records_downwind_beat() {
    let mut chronicle = ChronicleEngine::default();
    let mut signals = ChronicleSignals::default();
    chronicle.observe(&signals);
    signals.wind_downwind = 1;
    signals.wind_best_downwind = 9;
    signals.wind_best_tailwind = 6;
    let events = chronicle.observe(&signals);
    assert!(
        chronicle
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Wind),
        "wind beat recorded: {events:?}"
    );
}

#[test]
fn save_and_rewind_carry_the_air() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..10 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    let json = serde_json::to_string(&game.wind)
        .expect("wind serialises");
    let back: WindEngine =
        serde_json::from_str(&json).expect("wind deserialises");
    assert_eq!(back.vx, game.wind.vx);
    assert_eq!(back.compass, game.wind.compass);
}

#[test]
fn old_saves_without_wind_still_load() {
    let loaded: WindEngine = serde_json::from_str("{}").unwrap();
    assert!(loaded.view);
    assert_eq!(loaded.ticks, 0);
    assert!(!loaded.is_generated());
}
