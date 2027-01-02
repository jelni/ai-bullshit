//! The front paints the board: scene ambient and the floor
//! wash follow the effective sky (mode weather wins, else the
//! season front), the same precedence the land feels.
//! Regression context (2027-01-02 probe): ambient was 1.050
//! under every intensity-3 front and mean floor color moved
//! by at most 3/255 from Clear — a downpour painted noon.

use snake_game::game::{
    Difficulty, Front, Game, GameMode, GameState, Theme, Weather,
};
use snake_game::render::sky_paint::{PaintKind, SkyPaint};
use snake_game::render::Scene;

fn staged(front: Front, intensity: u8) -> Game {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.season.front = front;
    game.season.intensity = intensity;
    game
}

fn mean_floor(game: &Game) -> (f64, f64, f64) {
    let scene = Scene::from_game(game);
    let (mut red, mut green, mut blue, mut count) = (0f64, 0f64, 0f64, 0f64);
    for y in 1..19u16 {
        for x in 1..39u16 {
            let c = scene.floor_rgb(x, y);
            red += f64::from(c.r);
            green += f64::from(c.g);
            blue += f64::from(c.b);
            count += 1.0;
        }
    }
    (red / count, green / count, blue / count)
}

#[test]
fn ambient_follows_the_front() {
    let clear = Scene::from_game(&staged(Front::Clear, 3));
    let storm = Scene::from_game(&staged(Front::Storm, 3));
    let heat = Scene::from_game(&staged(Front::Heatwave, 3));
    let fog = Scene::from_game(&staged(Front::Fog, 3));
    assert!(storm.lighting.ambient < clear.lighting.ambient * 0.8);
    assert!(fog.lighting.ambient < clear.lighting.ambient * 0.9);
    assert!(heat.lighting.ambient > clear.lighting.ambient);
    // Intensity deepens the paint.
    let drizzle = Scene::from_game(&staged(Front::Rain, 1));
    let downpour = Scene::from_game(&staged(Front::Rain, 3));
    assert!(downpour.lighting.ambient < drizzle.lighting.ambient);
}

#[test]
fn floor_takes_the_weather() {
    let (cr, cg, cb) = mean_floor(&staged(Front::Clear, 3));
    let (rr, rg, rb) = mean_floor(&staged(Front::Rain, 3));
    let (hr, _hg, hb) = mean_floor(&staged(Front::Heatwave, 3));
    let (sr, sg, sb) = mean_floor(&staged(Front::Snowfall, 3));
    // Rain pulls the ground blue and darker than clear noon.
    assert!(rb > cb + 8.0, "rain blue {rb} vs clear {cb}");
    assert!(
        rr + rg + rb < cr + cg + cb,
        "rain floor darker overall"
    );
    // Heat warms it: red up, blue down relative to clear.
    assert!(hr > cr + 8.0, "heat red {hr} vs clear {cr}");
    assert!(
        hr / hb > (cr / cb) * 1.8,
        "heat floor far warmer: r/b {} vs {}",
        hr / hb,
        cr / cb
    );
    // Snow pales the whole board bright.
    assert!(sr + sg + sb > cr + cg + cb + 60.0);
}

#[test]
fn fog_veils_the_far_board_not_the_head() {
    let game = staged(Front::Fog, 3);
    let head = game.snake.head();
    let paint = SkyPaint::effective(
        Weather::Clear,
        Front::Fog,
        3,
        (head.x, head.y),
    );
    let (_, near) = paint.wash(head.x, head.y, 0.0);
    let (_, far) = paint.wash(1, 1, 0.0);
    assert!(near < 0.05, "head clearing stays: {near}");
    assert!(far > 0.25, "far board veiled: {far}");
}

#[test]
fn mode_weather_wins_over_the_front() {
    // Same precedence as Game::land_sky: a weather mode's sky
    // paints even while a different front rolls overhead.
    let paint = SkyPaint::effective(
        Weather::Snow,
        Front::Heatwave,
        3,
        (20, 10),
    );
    assert_eq!(paint.kind, PaintKind::Snow);
    let front = SkyPaint::effective(
        Weather::Clear,
        Front::Heatwave,
        3,
        (20, 10),
    );
    assert_eq!(front.kind, PaintKind::Heat);
    assert_eq!(front.intensity, 3);
    // Intensity clamps into 1..=3.
    assert_eq!(
        SkyPaint::effective(Weather::Clear, Front::Rain, 0, (0, 0))
            .intensity,
        1
    );
    assert_eq!(
        SkyPaint::effective(Weather::Clear, Front::Rain, 9, (0, 0))
            .intensity,
        3
    );
}

#[test]
fn clear_sky_leaves_the_floor_alone() {
    let paint =
        SkyPaint::effective(Weather::Clear, Front::Clear, 2, (20, 10));
    assert!((paint.ambient_factor() - 1.0).abs() < f32::EPSILON);
    for y in 0..20u16 {
        for x in 0..40u16 {
            assert_eq!(paint.wash(x, y, 1.5).1, 0.0);
        }
    }
}

#[test]
fn rain_streaks_drift_with_phase() {
    let paint =
        SkyPaint::effective(Weather::Clear, Front::Rain, 3, (20, 10));
    let streaks = |phase: f32| {
        (1..19u16)
            .flat_map(|y| (1..39u16).map(move |x| (x, y)))
            .filter(|&(x, y)| paint.wash(x, y, phase).1 > 0.35)
            .count()
    };
    assert!(streaks(0.0) > 40, "streak lattice present");
    // A later phase moves the lattice: some cell changes side.
    let moved = (1..19u16).any(|y| {
        (1..39u16).any(|x| {
            (paint.wash(x, y, 0.0).1 > 0.35)
                != (paint.wash(x, y, 0.75).1 > 0.35)
        })
    });
    assert!(moved, "rain falls, it does not wallpaper");
}
