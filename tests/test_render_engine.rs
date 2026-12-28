//! Render engine: palettes, lighting, scene shading, screenshot
//! rasterizer, and the terminal frame it produces.

use std::collections::{HashSet, VecDeque};

use snake_game::game::{Difficulty, Game, GameState, Theme};
use snake_game::render::lighting::{vignette, Light, Lighting};
use snake_game::render::palette::{legacy_rgb, Rgb, ThemePalette};
use snake_game::render::Scene;
use snake_game::snake::{Direction, Point};

const ALL_THEMES: [Theme; 15] = [
    Theme::Classic,
    Theme::Dark,
    Theme::Retro,
    Theme::Neon,
    Theme::Ocean,
    Theme::Matrix,
    Theme::Galactic,
    Theme::Premium,
    Theme::Cyberpunk,
    Theme::Rainbow,
    Theme::Hacker,
    Theme::Blockchain,
    Theme::Esports,
    Theme::Solar,
    Theme::Metaverse,
];

fn staged_game(theme: Theme) -> Game {
    let mut game = Game::new(40, 20, false, 'o', theme, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    let mut body = VecDeque::new();
    for x in (8..=26).rev() {
        body.push_back(Point { x, y: 6 });
    }
    for y in 7..=10 {
        body.push_back(Point { x: 8, y });
    }
    game.snake.body = body;
    game.snake.direction = Direction::Right;
    game.food = Point { x: 31, y: 5 };
    game.obstacles.insert(Point { x: 5, y: 14 });
    game
}

#[test]
fn rgb_lerp_and_scale_endpoints() {
    let a = Rgb::new(0, 100, 200);
    let b = Rgb::new(200, 100, 0);
    assert_eq!(a.lerp(b, 0.0), a);
    assert_eq!(a.lerp(b, 1.0), b);
    assert_eq!(a.lerp(b, 0.5), Rgb::new(100, 100, 100));
    assert_eq!(a.lerp(b, 5.0), b, "t clamps");
    assert_eq!(Rgb::WHITE.scale(2.0), Rgb::WHITE, "scale saturates");
    assert_eq!(a.scale(0.0), Rgb::BLACK);
    assert_eq!(Rgb::new(255, 0, 16).to_css(), "#FF0010");
}

#[test]
fn every_theme_has_a_distinct_palette() {
    let mut floors = HashSet::new();
    let mut snakes = HashSet::new();
    for theme in ALL_THEMES {
        let palette = ThemePalette::for_theme(theme);
        floors.insert((palette.floor_deep, palette.floor_light));
        snakes.insert((palette.snake_head, palette.snake_tail));
        assert_ne!(
            palette.floor_deep, palette.floor_light,
            "{theme:?} floor gradient must actually gradient"
        );
        assert_ne!(
            palette.snake_head, palette.snake_tail,
            "{theme:?} snake gradient must actually gradient"
        );
        assert!(
            palette.snake_head.luminance() > palette.floor_deep.luminance(),
            "{theme:?} snake must stand out from the floor"
        );
    }
    assert_eq!(floors.len(), ALL_THEMES.len(), "no two themes share a floor");
    assert_eq!(snakes.len(), ALL_THEMES.len(), "no two themes share a snake");
}

#[test]
fn legacy_colors_map_into_truecolor() {
    assert_eq!(
        legacy_rgb(snake_game::color::Color::Red),
        Rgb::new(255, 60, 60)
    );
    assert_ne!(
        legacy_rgb(snake_game::color::Color::Cyan),
        legacy_rgb(snake_game::color::Color::Magenta)
    );
}

#[test]
fn light_falloff_is_smooth_and_bounded() {
    let light = Light {
        x: 10.0,
        y: 10.0,
        radius: 8.0,
        intensity: 0.6,
        color: Rgb::WHITE,
    };
    assert!((light.falloff(10.0, 10.0) - 0.6).abs() < f32::EPSILON);
    assert_eq!(light.falloff(30.0, 10.0), 0.0, "zero beyond radius");
    let near = light.falloff(12.0, 10.0);
    let far = light.falloff(16.0, 10.0);
    assert!(near > far && far > 0.0, "monotonic falloff: {near} > {far}");
}

#[test]
fn overlapping_lights_mix_tints() {
    let mut lighting = Lighting::new(1.0);
    lighting.add(Light {
        x: 5.0,
        y: 5.0,
        radius: 6.0,
        intensity: 0.5,
        color: Rgb::new(255, 0, 0),
    });
    lighting.add(Light {
        x: 7.0,
        y: 5.0,
        radius: 6.0,
        intensity: 0.5,
        color: Rgb::new(0, 0, 255),
    });
    let (tint, strength) = lighting.tint_at(6.0, 5.0);
    assert!(strength > 0.0);
    assert!(tint.r > 60 && tint.b > 60, "red+blue mix, got {tint:?}");
    let (none, zero) = lighting.tint_at(100.0, 100.0);
    assert_eq!((none, zero), (Rgb::BLACK, 0.0));
}

#[test]
fn vignette_darkens_corners() {
    let center = vignette(20.0, 10.0, 40.0, 20.0);
    let corner = vignette(0.0, 0.0, 40.0, 20.0);
    assert!(center > corner, "center {center} vs corner {corner}");
    assert!(corner >= 0.4);
}

#[test]
fn scene_lights_the_board_around_head_and_food() {
    let game = staged_game(Theme::Classic);
    let scene = Scene::from_game(&game);
    let head = game.snake.head();
    let near_head = scene.floor_rgb(head.x + 2, head.y);
    let far_corner = scene.floor_rgb(38, 18);
    assert!(
        near_head.luminance() > far_corner.luminance(),
        "floor near head {near_head:?} should outshine far corner {far_corner:?}"
    );
    assert!(
        scene.light_density(game.food.x, game.food.y) > 0.3,
        "food casts a light pool"
    );
    assert!(
        scene.light_density(38, 18) < 0.05,
        "far corner stays dark"
    );
}

#[test]
fn floor_has_checkerboard_and_gradient() {
    let game = staged_game(Theme::Ocean);
    let scene = Scene::from_game(&game);
    // Two adjacent far-from-light cells differ by the checkerboard.
    let a = scene.floor_rgb(36, 16);
    let b = scene.floor_rgb(37, 16);
    assert_ne!(a, b, "checkerboard texture");
    // The floor is never the old flat black void.
    assert_ne!(scene.floor_rgb(20, 10), Rgb::BLACK);
}

#[test]
fn snake_gradient_runs_head_to_tail() {
    let game = staged_game(Theme::Neon);
    let scene = Scene::from_game(&game);
    let len = game.snake.body.len();
    let head = scene.snake_rgb(0, len);
    let mid = scene.snake_rgb(len / 2, len);
    let tail = scene.snake_rgb(len - 1, len);
    assert_ne!(head, mid);
    assert_ne!(mid, tail);
    assert_eq!(tail, scene.palette.snake_tail);
}

#[test]
fn food_pulse_varies_with_phase() {
    assert!(Scene::pulse(0.0) < Scene::pulse(0.4));
    let game = staged_game(Theme::Classic);
    let mut scene = Scene::from_game(&game);
    scene.phase = 0.0;
    let dim = scene.food_rgb();
    scene.phase = 0.4;
    let bright = scene.food_rgb();
    assert!(bright.luminance() > dim.luminance());
}

#[test]
fn border_gradient_sweeps() {
    let game = staged_game(Theme::Cyberpunk);
    let scene = Scene::from_game(&game);
    let colors: HashSet<_> = (0..20u16)
        .map(|i| scene.border_rgb(f32::from(i) / 20.0))
        .collect();
    assert!(colors.len() > 8, "border is a gradient, got {colors:?}");
}

#[test]
fn screenshot_is_a_lit_scene_not_flat_squares() {
    let game = staged_game(Theme::Classic);
    let (w, h, pixels) = snake_game::render::screenshot::render_pixels(&game, 20);
    assert_eq!((w, h), (800, 400));
    let unique: HashSet<_> = pixels.iter().collect();
    assert!(
        unique.len() > 60,
        "expected a shaded scene, got {} unique colors",
        unique.len()
    );
    let black = pixels.iter().filter(|&&p| p == (0, 0, 0)).count();
    assert!(
        black * 20 < pixels.len(),
        "board must not be a black void ({black} black px)"
    );
    // Food center carries the palette food hue, not flat green.
    let food_px = pixels[(5 * 20 + 10) * w + (31 * 20 + 10)];
    assert!(food_px.0 > 150 && food_px.1 < 160, "food px {food_px:?}");
    // Head and tail pixels differ (gradient ribbon).
    let head_px = pixels[(6 * 20 + 4) * w + (26 * 20 + 10)];
    let tail_px = pixels[(10 * 20 + 10) * w + (8 * 20 + 10)];
    assert_ne!(head_px, tail_px);
}

#[test]
fn terminal_frame_uses_truecolor_floor_and_gradient() {
    let game = staged_game(Theme::Classic);
    let mut buf: Vec<u8> = Vec::new();
    snake_game::ui::draw(&game, &mut buf).expect("draw");
    let frame = String::from_utf8_lossy(&buf);
    assert!(
        frame.contains("38;2;"),
        "terminal frame must emit truecolor escapes"
    );
    let truecolor_count = frame.matches("38;2;").count();
    assert!(
        truecolor_count > 100,
        "floor/border/snake shading expected, got {truecolor_count} truecolor cells"
    );
    // The Terrain heightmap is the floor now: block-ramp glyphs
    // rise with the land (density/checker glyphs only surface
    // when the heightmap is toggled off).
    assert!(
        ['\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}', '\u{2588}']
            .iter()
            .any(|glyph| frame.contains(*glyph)),
        "terrain heightmap glyphs render"
    );
}
