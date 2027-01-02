//! Software rasterizer for headless screenshots:
//!
//! Renders a scene the way
//! the web canvas does (shaded floor, gradient rounded snake, glowing
//! food) into raw pixels, so visual work can be verified without a
//! browser or terminal. Used by `examples/screenshot.rs` and tests.

use super::palette::Rgb;
use super::scene::Scene;
use crate::game::{Game, GameState};
use crate::snake::Direction;

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<Rgb>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![Rgb::BLACK; width * height],
        }
    }

    fn blend(&mut self, x: usize, y: usize, color: Rgb, alpha: f32) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            self.pixels[idx] = self.pixels[idx].lerp(color, alpha.clamp(0.0, 1.0));
        }
    }

    fn fill_rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, color: Rgb) {
        for y in y0..y1.min(self.height) {
            for x in x0..x1.min(self.width) {
                self.pixels[y * self.width + x] = color;
            }
        }
    }

    /// Filled rounded rectangle via a signed-distance test per pixel.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Pixel coordinates are small and clamped non-negative"
    )]
    fn rounded_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, color: Rgb) {
        let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
        let (hx, hy) = ((x1 - x0) / 2.0 - radius, (y1 - y0) / 2.0 - radius);
        let min_x = x0.floor().max(0.0) as usize;
        let min_y = y0.floor().max(0.0) as usize;
        let max_x = (x1.ceil() as usize).min(self.width);
        let max_y = (y1.ceil() as usize).min(self.height);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let dx = ((x as f32 + 0.5) - cx).abs() - hx;
                let dy = ((y as f32 + 0.5) - cy).abs() - hy;
                let dist = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0);
                if dist <= radius {
                    self.pixels[y * self.width + x] = color;
                }
            }
        }
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Pixel coordinates are small and clamped non-negative"
    )]
    fn circle(&mut self, cx: f32, cy: f32, radius: f32, color: Rgb, alpha: f32) {
        let min_x = (cx - radius).floor().max(0.0) as usize;
        let min_y = (cy - radius).floor().max(0.0) as usize;
        let max_x = ((cx + radius).ceil() as usize).min(self.width);
        let max_y = ((cy + radius).ceil() as usize).min(self.height);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let dist = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                if dist <= radius {
                    self.blend(x, y, color, alpha);
                }
            }
        }
    }

    /// Radial glow: alpha falls off smoothly from center to rim.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Pixel coordinates are small and clamped non-negative"
    )]
    fn glow(&mut self, cx: f32, cy: f32, radius: f32, color: Rgb, strength: f32) {
        let min_x = (cx - radius).floor().max(0.0) as usize;
        let min_y = (cy - radius).floor().max(0.0) as usize;
        let max_x = ((cx + radius).ceil() as usize).min(self.width);
        let max_y = ((cy + radius).ceil() as usize).min(self.height);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let dist = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let t = (1.0 - dist / radius).clamp(0.0, 1.0);
                if t > 0.0 {
                    self.blend(x, y, color, strength * t * t);
                }
            }
        }
    }
}

/// Render `game` at `cell` pixels per board cell.
/// Returns `(width_px, height_px, row-major RGB pixels)`.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    reason = "Board and cell sizes are small; one pass per scene layer"
)]
pub fn render_pixels(game: &Game, cell: usize) -> (usize, usize, Vec<(u8, u8, u8)>) {
    let scene = Scene::from_game(game);
    let width = usize::from(game.width) * cell;
    let height = usize::from(game.height) * cell;
    let mut canvas = Canvas::new(width, height);
    let cellf = cell as f32;

    // Shaded floor with light pools, then the gradient border frame.
    for y in 0..game.height {
        for x in 0..game.width {
            let color = scene.floor_rgb(x, y);
            canvas.fill_rect(
                usize::from(x) * cell,
                usize::from(y) * cell,
                (usize::from(x) + 1) * cell,
                (usize::from(y) + 1) * cell,
                color,
            );
        }
    }
    // Territory ink (see territory.rs): owner-color wash blended
    // into the floor, fortified turf stronger. Same model as web.
    if game.territory.visible {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let owner = game.territory.owner_at(point);
                if owner == crate::game::TURF_NONE {
                    continue;
                }
                let (r, g, b) = crate::game::Territory::color(owner);
                let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
                let fade = game.territory.fade_at(point);
                let alpha = if game.territory.is_fortified(point) {
                    0.34f32.mul_add(fade, 0.10)
                } else {
                    0.22f32.mul_add(fade, 0.04)
                };
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Terrain heightmap (see terrain.rs): hypsometric wash by
    // level under the scent, summit cells dotted bright. Same
    // model as web.
    if game.terrain.view && game.terrain.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let level = game.terrain.level_at(point);
                let (r, g, b) =
                    crate::game::TerrainEngine::color(level);
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                let alpha = f32::from(level).mul_add(0.045, 0.14);
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
                if game.terrain.is_summit(point) {
                    canvas.circle(
                        (f32::from(x) + 0.5) * cellf,
                        (f32::from(y) + 0.5) * cellf,
                        cellf * 0.16,
                        color,
                        0.85,
                    );
                }
            }
        }
    }
    // Flora (see flora.rs): density-green wash over the
    // heightmap, canopy cells dotted bright, trampled
    // trails pale. Water blends over it next. Same model
    // as web.
    if game.flora.view && game.flora.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let density = game.flora.density_at(point);
                if density == 0 {
                    continue;
                }
                let kind = game.flora.kind_at(point);
                let (r, g, b) = if game.flora.is_flattened(point) {
                    (150, 160, 95)
                } else {
                    kind.color(density)
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                let alpha = f32::from(density).mul_add(0.045, 0.10);
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
                if kind == crate::game::FloraKind::Canopy
                    && density >= crate::game::COVER_DENSITY
                {
                    canvas.circle(
                        (f32::from(x) + 0.5) * cellf,
                        (f32::from(y) + 0.5) * cellf,
                        cellf * 0.20,
                        color,
                        0.85,
                    );
                }
            }
        }
    }
    // Water (see water.rs): depth wash over the heightmap,
    // spring cells dotted bright, frozen surface pale. Same
    // model as web.
    if game.water.view && game.water.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let depth = game.water.depth_at(point);
                if depth == 0 {
                    continue;
                }
                let (r, g, b) = if game.water.frozen {
                    (190, 225, 240)
                } else {
                    crate::game::WaterEngine::color(depth)
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                let alpha = f32::from(depth).mul_add(0.13, 0.22);
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
                if game.water.is_spring(point) {
                    canvas.circle(
                        (f32::from(x) + 0.5) * cellf,
                        (f32::from(y) + 0.5) * cellf,
                        cellf * 0.18,
                        color,
                        0.9,
                    );
                }
            }
        }
    }
    // Wind (see wind.rs): pale streak dashes ride the
    // airflow field, sparse like the terminal arrows,
    // offset along the local vector. Same model as web.
    if game.wind.view && game.wind.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                if game.wind.glyph_at(point).is_none() {
                    continue;
                }
                let (vx, vy) = game.wind.vector_at(point);
                let speed = game.wind.speed_at(point);
                let (r, g, b) =
                    crate::game::WindEngine::color(speed);
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                let alpha = f32::from(speed).mul_add(0.06, 0.25);
                for step in -2..=2i32 {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "cell-scale offsets, clamped below"
                    )]
                    let px = (f32::from(vx) * cellf * 0.055)
                        .mul_add(
                            f32::from(
                                i16::try_from(step).unwrap_or(0),
                            ),
                            (f32::from(x) + 0.5) * cellf,
                        )
                        as usize;
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "cell-scale offsets, clamped below"
                    )]
                    let py = (f32::from(vy) * cellf * 0.055)
                        .mul_add(
                            f32::from(
                                i16::try_from(step).unwrap_or(0),
                            ),
                            (f32::from(y) + 0.5) * cellf,
                        )
                        as usize;
                    canvas.blend(px, py, color, alpha);
                    canvas.blend(px + 1, py, color, alpha * 0.6);
                }
            }
        }
    }
    // Thermal (see thermal.rs): ambient wash, cold blue to
    // hot red, alpha by distance from the warm zone. Same
    // model as web.
    if game.thermal.view && game.thermal.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let milli = game.thermal.ambient_at(point);
                let dist = (milli - 26_000).abs();
                if dist < 7_000 {
                    continue;
                }
                let (r, g, b) =
                    crate::game::ThermalEngine::color(milli);
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "milli-degree distance, small"
                )]
                let alpha = (dist as f32 / 60_000.0).min(0.38);
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Decay (see decay.rs): ground wash — fresh scraps,
    // ripe carrion, and rich humus. Same model as web.
    if game.decay.view && game.decay.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.decay.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Fire (see fire.rs): burn wash — flame strongest,
    // smoke and scar under it. Same model as web.
    if game.fire.view && game.fire.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.fire.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Mycelium (see mycelium.rs): web wash — caps
    // strongest, threads a faint violet haze. Same
    // model as web.
    if game.mycelium.view && game.mycelium.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.mycelium.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Pollinator (see pollinator.rs): colony wash —
    // hives, fruit, and bees strongest, bloom a pink
    // haze. Same model as web.
    if game.pollinator.view && game.pollinator.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.pollinator.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Burrow (see burrow.rs): tenant wash — moles
    // and entrances strongest, tunnel earth faint.
    // Same model as web.
    if game.burrow.view && game.burrow.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.burrow.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Dew (see dew.rs): morning wash — pearls and
    // fog strongest, dew blue faint.
    // Same model as web.
    if game.dew.view && game.dew.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.dew.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Firefly (see firefly.rs): living-light wash
    // — flashing flies strongest, glow spill faint.
    // Same model as web.
    if game.firefly.view && game.firefly.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.firefly.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Tide (see tide.rs): flood-blue and flat-sand
    // wash — inundation strongest, mudflat faint.
    // Same model as web.
    if game.tide.view && game.tide.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.tide.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Butterfly (see butterfly.rs): wing-colour
    // and gold-dust wash. Same model as web.
    if game.butterfly.view && game.butterfly.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.butterfly.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Frog (see frog.rs): skin-colour and ripple
    // wash. Same model as web.
    if game.frog.view && game.frog.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.frog.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Dragonfly (see dragonfly.rs): body-colour and wake
    // wash. Same model as web.
    if game.dragonfly.view && game.dragonfly.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.dragonfly.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Snail (see snail.rs): shell-colour and
    // silver-trail wash. Same model as web.
    if game.snail.view && game.snail.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.snail.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Hedgehog (see hedgehog.rs): spine-colour and
    // rustle wash. Same model as web.
    if game.hedgehog.view && game.hedgehog.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.hedgehog.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Raccoon (see raccoon.rs): mask-colour and
    // paw-print wash. Same model as web.
    if game.raccoon.view && game.raccoon.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.raccoon.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Skunk (see skunk.rs): stripe-colour, musk,
    // and dug-earth wash. Same model as web.
    if game.skunk.view && game.skunk.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.skunk.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Opossum (see opossum.rs): coat-colour,
    // drool-scent, and snuffled-earth wash. Same
    // model as web.
    if game.opossum.view && game.opossum.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.opossum.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Porcupine (see porcupine.rs): coat-colour,
    // shed-quill, and gnawed-bark wash. Same
    // model as web.
    if game.porcupine.view && game.porcupine.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.porcupine.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Armadillo (see armadillo.rs): shell-colour,
    // burrow-mouth, and dug-ground wash. Same
    // model as web.
    if game.armadillo.view && game.armadillo.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.armadillo.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Platypus (see platypus.rs): coat-colour,
    // burrow-mouth, and bank-slide wash. Same
    // model as web.
    if game.platypus.view && game.platypus.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.platypus.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Pangolin (see pangolin.rs): scale-colour,
    // mound, and burrow-mouth wash. Same
    // model as web.
    if game.pangolin.view && game.pangolin.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.pangolin.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Chameleon (see chameleon.rs): shown
    // colour (fainter the better matched),
    // swarm, and perch wash. Same model as web.
    if game.chameleon.view && game.chameleon.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.chameleon.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Axolotl (see axolotl.rs): shown
    // colour (paler while regrowing),
    // bed, and reedbed wash. Same model as web.
    if game.axolotl.view && game.axolotl.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.axolotl.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Capybara (see capybara.rs): shown
    // colour (darker wet, paler alarmed),
    // spring, and lawn wash. Same model as web.
    if game.capybara.view && game.capybara.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.capybara.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Meerkat (see meerkat.rs): shown
    // colour (sun-pale sentinel, paler
    // alarmed), mound, and bolt-hole wash.
    // Same model as web.
    if game.meerkat.view && game.meerkat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.meerkat.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Kangaroo (see kangaroo.rs): shown
    // colour (paler staring, deeper
    // boxing), shade, lawn, and trail wash.
    // Same model as web.
    if game.kangaroo.view && game.kangaroo.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.kangaroo.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Wombat (see wombat.rs): shown
    // colour (paler diving, deeper
    // marking), cube scat, burrow, post,
    // root, and digging wash. Same model
    // as web.
    if game.wombat.view && game.wombat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.wombat.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Echidna (see echidna.rs): shown
    // colour (paler curled, deeper at the
    // mound), mound, cover, and dig-pit
    // wash. Same model as web.
    if game.echidna.view && game.echidna.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.echidna.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Koala (see koala.rs): shown colour
    // (paler asleep or frozen, deeper at
    // the leaves), gum-tree, scent, and
    // litter wash. Same model as web.
    if game.koala.view && game.koala.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.koala.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Bilby (see bilby.rs): shown colour
    // (deeper digging), seed-patch, burrow
    // mouth, and pit wash; the scattered
    // and underground wash nothing —
    // vanished. Same model as web.
    if game.bilby.view && game.bilby.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bilby.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Quokka (see quokka.rs): shown colour
    // (deeper browsing), leaf-shrub, cover
    // mouth, and bite wash; the scattered
    // and in cover wash nothing —
    // vanished. Same model as web.
    if game.quokka.view && game.quokka.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.quokka.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Sugar glider (see sugar_glider.rs): shown
    // colour (deepest mid-glide), sap-tree, nest,
    // and weeping wash; the torpid and scattered
    // wash nothing — vanished. Same model as web.
    if game.sugar_glider.view
        && game.sugar_glider.is_generated()
    {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.sugar_glider.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Devil (see devil.rs): shown colour
    // (deepest mid-feast), carcass, bones,
    // den, and scent wash; the denning and
    // scattered wash nothing — vanished. Same
    // model as web.
    if game.devil.view && game.devil.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.devil.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Numbat (see numbat.rs): shown colour
    // (deepest mid-lick), mound, breach,
    // hollow log, and scent wash; the
    // sheltering wash nothing — vanished. Same
    // model as web.
    if game.numbat.view && game.numbat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.numbat.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Quoll (see quoll.rs): shown colour
    // (deepest mid-pounce), claimed latrine,
    // prey sign, carrion under devil pressure,
    // den, and scent wash; the denning wash
    // nothing — vanished. Same model as web.
    if game.quoll.view && game.quoll.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.quoll.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Bandicoot (see bandicoot.rs): shown colour
    // (deepest mid-dig), blooming pit,
    // grub sign, fungi under predator
    // pressure, nest, rich soil, and spore
    // wash; the nest-hidden wash
    // nothing — vanished. Same model as web.
    if game.bandicoot.view && game.bandicoot.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bandicoot.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Cricket (see cricket.rs): shell-colour and
    // song wash. Same model as web.
    if game.cricket.view && game.cricket.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.cricket.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Owl (see owl.rs): shell-colour and
    // shadow wash. Same model as web.
    if game.owl.view && game.owl.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.owl.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }

    // Deer (see deer.rs): coat and trail wash.
    // Same model as web.
    if game.deer.view && game.deer.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.deer.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Fox (see fox.rs): coat and cache wash.
    // Same model as web.
    if game.fox.view && game.fox.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.fox.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Rabbit (see rabbit.rs): coat and lawn wash.
    // Same model as web.
    if game.rabbit.view && game.rabbit.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.rabbit.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Trophic (see trophic.rs): hotspot wash.
    // Same model as web.
    if game.trophic.view && game.trophic.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.trophic.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Frost (see frost.rs): ice sheet, rime, and
    // breath wash. Same model as web.
    if game.frost.view && game.frost.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.frost.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Aurora (see aurora.rs): curtain light
    // over the whole board. Same model as web.
    if game.aurora.view && game.aurora.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.aurora.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Bat (see bat.rs): sonar rings and flight
    // lanes over the board. Same model as web.
    if game.bat.view && game.bat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bat.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Otter (see otter.rs): wake, ripples, and
    // swim lanes over the board. Same model as web.
    if game.otter.view && game.otter.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.otter.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Wolf (see wolf.rs): howl, scent, and
    // game trails over the board. Same model as web.
    if game.wolf.view && game.wolf.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.wolf.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Lynx (see lynx.rs): scrape scent, paw
    // tracks, and circuit paths over the
    // board. Same model as web.
    if game.lynx.view && game.lynx.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.lynx.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Bear (see bear.rs): claw sign, paw
    // tracks, and foraging paths over the
    // board. Same model as web.
    if game.bear.view && game.bear.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bear.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Squirrel (see squirrel.rs): dig sign,
    // caches, saplings, and canopy routes
    // over the board. Same model as web.
    if game.squirrel.view && game.squirrel.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.squirrel.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Mole (see mole.rs): molehills, heave,
    // tunnels, and flood
    // over the board. Same model as web.
    if game.mole.view && game.mole.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.mole.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Crane (see crane.rs): skein shadow, roost,
    // grounds, sign, and lanes
    // over the board. Same model as web.
    if game.crane.view && game.crane.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.crane.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Weasel (see weasel.rs): resident, den,
    // grounds, sign, and hunting runs
    // over the board. Same model as web.
    if game.weasel.view && game.weasel.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.weasel.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Boar (see boar.rs): sounder, nest,
    // wallow, grounds, sign, and worn trails
    // over the board. Same model as web.
    if game.boar.view && game.boar.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.boar.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Ant (see ant.rs): colony, mound,
    // stations, alarm, herds, seed litter,
    // and worn trails over the board. Same
    // model as web.
    if game.ant.view && game.ant.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.ant.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Heron (see heron.rs): heronry, nest,
    // stations, ripple, whitewash, feather,
    // shadow, and worn flight lanes over the
    // board. Same model as web.
    if game.heron.view && game.heron.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.heron.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Badger (see badger.rs): sett earth and
    // worn runs over the board. Same model as web.
    if game.badger.view && game.badger.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.badger.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Beaver (see beaver.rs): dam timber,
    // wetland backwater, and lodge glow. Same model as web.
    if game.beaver.view && game.beaver.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.beaver.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Aviary (see aviary.rs): flock wash — birds
    // strongest, nests a twig haze. Same model as web.
    if game.aviary.view && game.aviary.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.aviary.wash_at(point)
                else {
                    continue;
                };
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Echo (see echo.rs): noise-ring wash around the head,
    // alpha by heard level. Same model as web.
    if game.echo.view && game.echo.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let heard = game.echo.heard_at(point);
                if heard < 6 {
                    continue;
                }
                let (r, g, b) =
                    crate::game::EchoEngine::color(heard);
                let color =
                    scene.vision.adapt_rgb(Rgb::new(r, g, b));
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "heard level is a small integer"
                )]
                let alpha = (heard as f32 / 160.0).min(0.42);
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
            }
        }
    }
    // Scent field (see scent.rs): dominant-channel wash blended
    // into the floor, alpha by strength, brighter core on strong
    // cells. Same model as web.
    if game.scent.view {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let (channel, level) = game.scent.dominant_at(point);
                if level < 18 {
                    continue;
                }
                let (r, g, b) = channel.color();
                let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
                let alpha = (f32::from(level) / 255.0).mul_add(0.30, 0.05);
                for py in usize::from(y) * cell..(usize::from(y) + 1) * cell {
                    for px in usize::from(x) * cell..(usize::from(x) + 1) * cell {
                        canvas.blend(px, py, color, alpha);
                    }
                }
                if level >= 110 {
                    canvas.circle(
                        (f32::from(x) + 0.5) * cellf,
                        (f32::from(y) + 0.5) * cellf,
                        cellf * 0.30,
                        color,
                        (f32::from(level) / 255.0).mul_add(0.35, 0.10),
                    );
                }
            }
        }
    }
    let perimeter = f32::from(game.width + game.height);
    for y in 0..game.height {
        for x in 0..game.width {
            if x == 0 || x == game.width - 1 || y == 0 || y == game.height - 1 {
                let t = f32::from(x + y) / perimeter;
                let color = scene.border_rgb(t);
                canvas.fill_rect(
                    usize::from(x) * cell,
                    usize::from(y) * cell,
                    (usize::from(x) + 1) * cell,
                    (usize::from(y) + 1) * cell,
                    color,
                );
            }
        }
    }

    // Telegraph ghosts under everything solid.
    for cell in &game.arena.telegraph {
        canvas.rounded_rect(
            f32::mul_add(f32::from(cell.x), cellf, cellf * 0.2),
            f32::mul_add(f32::from(cell.y), cellf, cellf * 0.2),
            f32::mul_add(f32::from(cell.x) + 1.0, cellf, -cellf * 0.2),
            f32::mul_add(f32::from(cell.y) + 1.0, cellf, -cellf * 0.2),
            cellf * 0.2,
            Rgb::new(255, 210, 110),
        );
    }

    // Obstacles as beveled blocks shaded by nearby light; arena walls amber.
    for obs in &game.obstacles {
        let inset = cellf * 0.12;
        canvas.rounded_rect(
            f32::mul_add(f32::from(obs.x), cellf, inset),
            f32::mul_add(f32::from(obs.y), cellf, inset),
            f32::mul_add(f32::from(obs.x) + 1.0, cellf, -inset),
            f32::mul_add(f32::from(obs.y) + 1.0, cellf, -inset),
            cellf * 0.25,
            if game.arena.walls.contains(obs) {
                Rgb::new(255, 170, 60)
            } else {
                scene.obstacle_rgb(obs.x, obs.y)
            },
        );
    }

    // Food glow first, then the pulsing core with a highlight.
    let food_center_x = (f32::from(game.food.x) + 0.5) * cellf;
    let food_center_y = (f32::from(game.food.y) + 0.5) * cellf;
    canvas.glow(food_center_x, food_center_y, cellf * 1.7, scene.palette.food, 0.55);
    canvas.circle(food_center_x, food_center_y, cellf * 0.34, scene.food_rgb(), 1.0);
    canvas.circle(
        cellf.mul_add(-0.12, food_center_x),
        cellf.mul_add(-0.12, food_center_y),
        cellf * 0.11,
        Rgb::WHITE,
        0.85,
    );

    // Biome terrain: accent diamonds with halos; vents burn by
    // cycle state (same model as web).
    {
        let (ar, ag, ab) = game.biome.current.palette().accent;
        for tile in &game.biome.tiles {
            let cx = (f32::from(tile.point.x) + 0.5) * cellf;
            let cy = (f32::from(tile.point.y) + 0.5) * cellf;
            let (color, size) = if game.biome.current
                == crate::game::Biome::EmberWastes
            {
                match crate::game::vent_state(*tile, game.tick_counter) {
                    crate::game::VentState::Dormant => {
                        (Rgb::new(140, 70, 40), 0.30)
                    }
                    crate::game::VentState::Warning => {
                        (Rgb::new(255, 170, 60), 0.38)
                    }
                    crate::game::VentState::Erupting => {
                        (Rgb::new(255, 70, 30), 0.48)
                    }
                }
            } else {
                (Rgb::new(ar, ag, ab), 0.34)
            };
            let color = scene.vision.adapt_rgb(color);
            canvas.glow(cx, cy, cellf * 1.3, color, 0.45);
            canvas.circle(cx, cy, cellf * size, color, 1.0);
            canvas.circle(cx, cy, cellf * 0.13, Rgb::WHITE, 0.9);
        }
    }

    // Wayfinder trail: fading breadcrumb dots with chevron discs
    // every third cell, under the entity discs drawn after this;
    // the target gets a pulsing ring of glow (same model as web).
    if let Some(target) = game.wayfinder.target {
        let (r, g, b) = game.wayfinder.trail_color();
        let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        let trail_len = game.wayfinder.trail.len().max(1);
        for (index, cell) in game.wayfinder.trail.iter().enumerate() {
            if *cell == target.point {
                continue;
            }
            let fade = 0.65f32.mul_add(-(index as f32 / trail_len as f32), 1.0);
            let cx = (f32::from(cell.x) + 0.5) * cellf;
            let cy = (f32::from(cell.y) + 0.5) * cellf;
            let size = if index % 3 == 0 { 0.22 } else { 0.13 };
            canvas.circle(cx, cy, cellf * size, color, 0.85 * fade);
        }
        let cx = (f32::from(target.point.x) + 0.5) * cellf;
        let cy = (f32::from(target.point.y) + 0.5) * cellf;
        let pulse = if (game.tick_counter / 4).is_multiple_of(2) {
            0.62
        } else {
            0.52
        };
        canvas.glow(cx, cy, cellf * (pulse + 0.45), color, 0.55);
        // Ring: stamp small discs around the target circumference.
        for step in 0..16 {
            let angle = step as f32 * std::f32::consts::TAU / 16.0;
            canvas.circle(
                (angle.cos() * cellf).mul_add(pulse, cx),
                (angle.sin() * cellf).mul_add(pulse, cy),
                cellf * 0.09,
                color,
                0.95,
            );
        }
    }

    // Reflex afterimages: fading electric discs, with a glowing
    // ring stamped on the would-be fatal cell (same model as web).
    {
        let (r, g, b) = crate::game::Reflex::color();
        let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        for image in &game.reflex.afterimages {
            let cell = image.point;
            let cx = (f32::from(cell.x) + 0.5) * cellf;
            let cy = (f32::from(cell.y) + 0.5) * cellf;
            let fade = image.fade();
            if image.fatal {
                canvas.glow(cx, cy, cellf * 0.9, color, 0.6 * fade);
                for step in 0..12 {
                    let angle = step as f32 * std::f32::consts::TAU / 12.0;
                    canvas.circle(
                        (angle.cos() * cellf).mul_add(0.42, cx),
                        (angle.sin() * cellf).mul_add(0.42, cy),
                        cellf * 0.08,
                        color,
                        0.95 * fade,
                    );
                }
            }
            let size = if image.fatal { 0.2 } else { 0.3 } * fade;
            canvas.circle(cx, cy, cellf * size, color, 0.85 * fade);
            canvas.circle(cx, cy, cellf * 0.1 * fade, Rgb::WHITE, 0.8 * fade);
        }
    }

    // Forage patches: stage-sized discs with halos (same model
    // as web); golden glows warm, rotten sits dull.
    for patch in &game.forage.patches {
        let stage = patch.stage();
        let (r, g, b) = patch.species.color(stage);
        let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        let cx = (f32::from(patch.point.x) + 0.5) * cellf;
        let cy = (f32::from(patch.point.y) + 0.5) * cellf;
        let (size, glow) = match stage {
            crate::game::ForageStage::Sprout => (0.20, 0.25),
            crate::game::ForageStage::Ripe => (0.32, 0.4),
            crate::game::ForageStage::Golden => (0.42, 0.75),
            crate::game::ForageStage::Rotten => (0.30, 0.15),
        };
        canvas.glow(cx, cy, cellf * 1.4, color, glow);
        canvas.circle(cx, cy, cellf * size, color, 1.0);
        canvas.circle(cx, cy, cellf * 0.11, Rgb::WHITE, 0.85);
    }

    // Season sky (see season.rs): front tint wash plus
    // deterministic precipitation dots, fog thickening away
    // from the head (same model as web).
    {
        let (r, g, b) = game.season.front.color();
        let tint = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let cx = (f32::from(x) + 0.5) * cellf;
                let cy = (f32::from(y) + 0.5) * cellf;
                canvas.circle(cx, cy, cellf * 0.5, tint, 0.05);
                if game.season.precip_at(x, y, game.tick_counter) {
                    let head = game.snake.head();
                    let dist = f32::from(x.abs_diff(head.x))
                        + f32::from(y.abs_diff(head.y));
                    let alpha = if game.season.front
                        == crate::game::Front::Fog
                    {
                        (0.15 + dist * 0.035).min(0.8)
                    } else {
                        0.55
                    };
                    canvas.circle(cx, cy, cellf * 0.1, tint, alpha);
                }
            }
        }
    }

    // Hunt prey: plumpness-sized discs with halos (same model
    // as web); fleeing prey glow warm, winded dim, scent rings
    // circle the sense radius when markers are on.
    for prey in &game.hunt.prey {
        let (r, g, b) = prey.species.color();
        let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        let cx = (f32::from(prey.point.x) + 0.5) * cellf;
        let cy = (f32::from(prey.point.y) + 0.5) * cellf;
        if game.hunt.markers {
            let sense_radius = prey.species.sense_radius_in_weather(
                game.shadow.sun().phase,
                game.shadow
                    .sun_at_cell(prey.point.x, prey.point.y),
                game.season.front.senses(game.season.intensity),
            );
            let ring = f32::from(sense_radius) * cellf;
            for step in 0..48 {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "ring step count is tiny"
                )]
                let angle = step as f32 / 48.0 * std::f32::consts::TAU;
                // Ring dots the prey cannot actually see
                // (see sightline.rs) fade to a ghost: the
                // ring is real sight, not a circle through
                // walls.
                let ring_cell = crate::snake::Point {
                    x: u16::try_from(
                        (i32::from(prey.point.x)
                            + (angle.cos()
                                * f32::from(
                                    sense_radius,
                                ))
                            .round() as i32)
                            .clamp(0, i32::from(game.width) - 1),
                    )
                    .unwrap_or(prey.point.x),
                    y: u16::try_from(
                        (i32::from(prey.point.y)
                            + (angle.sin()
                                * f32::from(
                                    sense_radius,
                                ))
                            .round() as i32)
                            .clamp(0, i32::from(game.height) - 1),
                    )
                    .unwrap_or(prey.point.y),
                };
                let alpha = if game.can_see(prey.point, ring_cell) {
                    0.35
                } else {
                    0.07
                };
                canvas.circle(
                    ring.mul_add(angle.cos(), cx),
                    ring.mul_add(angle.sin(), cy),
                    cellf * 0.06,
                    color,
                    alpha,
                );
            }
        }
        let mood = prey.mood();
        let glow = match mood {
            crate::game::PreyMood::Fleeing => 0.8,
            crate::game::PreyMood::Winded => 0.2,
            _ => 0.45,
        };
        canvas.glow(cx, cy, cellf * 1.5, color, glow);
        canvas.circle(cx, cy, cellf * prey.plumpness(), color, 1.0);
        // The eye dot is sight itself: an unaware prey
        // (sight blocked) has none.
        if !prey.sight_blocked {
            canvas.circle(cx, cy, cellf * 0.11, Rgb::WHITE, 0.85);
        }
    }

    // Bosses and their intent (see boss_scent.rs): bosses
    // were missing from screenshots entirely. Gaze dots
    // while tracking (truncated at cover while losing the
    // trail, dashed for spectral kinds); while searching,
    // the last-seen marker, sweep ring, and next sweep
    // cell; the boss itself a dark red disc with an eye
    // dot only while it can actually see the head. Same
    // model as terminal/web.
    for boss in &game.bosses {
        let intent = game.boss_intent(boss);
        use crate::game::BossIntentKind as Intent;
        let (color, alpha) = match intent.kind {
            Intent::Tracking => (Rgb::new(255, 64, 64), 0.45),
            Intent::LosingTrail => (Rgb::new(255, 176, 64), 0.35),
            Intent::Spectral => (Rgb::new(160, 160, 160), 0.4),
            Intent::Searching => (Rgb::new(255, 208, 64), 0.5),
        };
        let color = scene.vision.adapt_rgb(color);
        for (i, cell) in intent.gaze.iter().enumerate() {
            if intent.kind == Intent::Spectral && i % 2 == 1 {
                continue;
            }
            canvas.circle(
                (f32::from(cell.x) + 0.5) * cellf,
                (f32::from(cell.y) + 0.5) * cellf,
                cellf * 0.09,
                color,
                alpha,
            );
        }
        for cell in &intent.sweep {
            let is_target = intent.sweep_target == Some(*cell);
            canvas.circle(
                (f32::from(cell.x) + 0.5) * cellf,
                (f32::from(cell.y) + 0.5) * cellf,
                cellf * if is_target { 0.3 } else { 0.18 },
                color,
                if is_target { 0.95 } else { 0.45 },
            );
        }
        if let Some(last) = intent.last_seen {
            if intent.kind == Intent::Searching {
                canvas.circle(
                    (f32::from(last.x) + 0.5) * cellf,
                    (f32::from(last.y) + 0.5) * cellf,
                    cellf * (0.18 + 0.2 * intent.alert),
                    color,
                    0.95,
                );
            }
        }
        let cx = (f32::from(boss.position.x) + 0.5) * cellf;
        let cy = (f32::from(boss.position.y) + 0.5) * cellf;
        canvas.glow(cx, cy, cellf * 1.4, color, 0.5);
        canvas.circle(
            cx,
            cy,
            cellf * 0.42,
            scene.vision.adapt_rgb(Rgb::new(139, 0, 0)),
            1.0,
        );
        if intent.kind == Intent::Tracking
            || intent.kind == Intent::Spectral
        {
            canvas.circle(cx, cy, cellf * 0.13, Rgb::WHITE, 0.9);
        }
    }

    // Remnant graves and shards: kind-sized discs with halos
    // (same model as web); the heart glows rose, ghosts sit pale.
    for grave in &game.remnant.graves {
        let color = scene.vision.adapt_rgb(Rgb::new(150, 150, 165));
        let cx = (f32::from(grave.point.x) + 0.5) * cellf;
        let cy = (f32::from(grave.point.y) + 0.5) * cellf;
        canvas.circle(cx, cy, cellf * 0.22, color, 0.85);
    }
    for shard in &game.remnant.shards {
        let (r, g, b) = shard.kind.color(shard.fade());
        let color = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        let cx = (f32::from(shard.point.x) + 0.5) * cellf;
        let cy = (f32::from(shard.point.y) + 0.5) * cellf;
        let (size, glow) = match shard.kind {
            crate::game::RemnantKind::Heart => (0.44, 0.8),
            crate::game::RemnantKind::Soul => (0.32, 0.45),
            crate::game::RemnantKind::Echo => (0.22, 0.3),
        };
        canvas.glow(cx, cy, cellf * 1.5, color, glow);
        canvas.circle(cx, cy, cellf * size, color, 1.0);
        canvas.circle(cx, cy, cellf * 0.11, Rgb::WHITE, 0.85);
    }

    // Coilcraft husk: pale hollow discs where the shed body was
    // (same model as web).
    for part in &game.coilcraft.husk {
        let color = scene.vision.adapt_rgb(Rgb::new(170, 220, 180));
        let cx = (f32::from(part.x) + 0.5) * cellf;
        let cy = (f32::from(part.y) + 0.5) * cellf;
        canvas.glow(cx, cy, cellf * 1.1, color, 0.3);
        canvas.circle(cx, cy, cellf * 0.34, color, 0.5);
    }

    // Contract beacon: golden diamond with halo, same model as web.
    if let Some(beacon) = game.contracts.beacon() {
        let cx = (f32::from(beacon.x) + 0.5) * cellf;
        let cy = (f32::from(beacon.y) + 0.5) * cellf;
        canvas.glow(cx, cy, cellf * 1.6, Rgb::new(255, 215, 90), 0.6);
        canvas.circle(cx, cy, cellf * 0.42, Rgb::new(255, 215, 90), 1.0);
        canvas.circle(cx, cy, cellf * 0.18, Rgb::new(255, 243, 196), 1.0);
    }

    // Ghost rival: translucent spectral circles under the snake,
    // fading toward the tail, head glowing (same model as web).
    {
        let ghost_body = game.ghost.ghost_body();
        let ghost_len = ghost_body.len().max(1);
        for (i, part) in ghost_body.iter().enumerate().rev() {
            let t = i as f32 / ghost_len as f32;
            canvas.circle(
                (f32::from(part.x) + 0.5) * cellf,
                (f32::from(part.y) + 0.5) * cellf,
                (-0.18f32).mul_add(t, 0.42) * cellf,
                Rgb::new(125, 249, 255),
                (-0.30f32).mul_add(t, 0.42),
            );
        }
        if let Some(head) = ghost_body.first() {
            canvas.glow(
                (f32::from(head.x) + 0.5) * cellf,
                (f32::from(head.y) + 0.5) * cellf,
                cellf * 1.1,
                Rgb::new(125, 249, 255),
                0.5,
            );
        }
    }

    // Live rivals: tapered truecolor circles with glowing heads,
    // under the player (same model as web).
    for rival in game.rivals.rivals.iter().filter(|r| r.alive) {
        let (r, g, b) = rival.personality.rgb();
        let base = scene.vision.adapt_rgb(Rgb::new(r, g, b));
        let len = rival.body.len().max(1);
        for (i, part) in rival.body.iter().enumerate().rev() {
            let t = i as f32 / len as f32;
            canvas.circle(
                (f32::from(part.x) + 0.5) * cellf,
                (f32::from(part.y) + 0.5) * cellf,
                0.16f32.mul_add(-t, 0.44) * cellf,
                base.scale(0.5f32.mul_add(-t, 1.0)),
                1.0,
            );
        }
        if let Some(head) = rival.head() {
            canvas.glow(
                (f32::from(head.x) + 0.5) * cellf,
                (f32::from(head.y) + 0.5) * cellf,
                cellf * 1.2,
                base,
                0.55,
            );
            canvas.circle(
                (f32::from(head.x) + 0.5) * cellf,
                (f32::from(head.y) + 0.5) * cellf,
                cellf * 0.16,
                Rgb::WHITE,
                0.9,
            );
        }
    }

    // Snake: interpolated, smoothed ribbon (same model as the web
    // canvas) so screenshots can capture mid-glide frames, shake, and
    // squash exactly as players see them.
    let body: Vec<_> = game.snake.body.iter().copied().collect();
    let (shake_x, shake_y) = game.anim.juice.shake_offset();
    let positions = game.anim.positions_for(&game.snake.body);
    let ribbon = crate::anim::smooth_ribbon(&positions, 2);
    let ribbon_len = ribbon.len().max(1);
    // Serpent Engine (see serpent.rs): posture girth, scale-band
    // shading, whole-animal tint, rattling tail shake — the same
    // body language the web canvas draws.
    let (tint_r, tint_g, tint_b) = game.serpent.posture.tint();
    let rattle = game.serpent.rattle_offset();
    for (i, pos) in ribbon.iter().enumerate().rev() {
        let t = i as f32 / (ribbon_len - 1).max(1) as f32;
        let seg = (t * (body.len().saturating_sub(1)) as f32).round() as usize;
        let shade = game.serpent.segment_shade(seg);
        let tail_shake = if t > 0.85 {
            rattle * (t - 0.85) / 0.15
        } else {
            0.0
        };
        canvas.circle(
            (pos.x + shake_x + 0.5 + tail_shake) * cellf,
            (pos.y + shake_y + 0.5 - tail_shake * 0.6) * cellf,
            crate::anim::radius_at(t) * game.serpent.posture.girth() * cellf,
            scene.snake_rgb(seg, body.len()).tint_scale(
                tint_r * shade,
                tint_g * shade,
                tint_b * shade,
            ),
            1.0,
        );
    }

    // Digestion boluses (see digestion.rs): swollen discs where
    // meals travel the ribbon, kind-colored, sized by value,
    // with a soft glow in gut view.
    for bolus in &game.digestion.boluses {
        let Some(pos) = positions.get(bolus.segment(body.len())) else {
            continue;
        };
        let (r, g, b) = bolus.kind.color();
        let cx = (pos.x + shake_x + 0.5) * cellf;
        let cy = (pos.y + shake_y + 0.5) * cellf;
        if game.digestion.gut_view {
            canvas.glow(cx, cy, cellf * 0.85, Rgb::new(r, g, b), 0.4);
        }
        canvas.circle(
            cx,
            cy,
            cellf * (0.30 + 0.30 * bolus.swell()),
            Rgb::new(r, g, b),
            1.0,
        );
    }

    // Eyes on the (interpolated) head, offset toward travel.
    if let Some(head) = positions.first() {
        let (dx, dy) = match game.snake.direction {
            Direction::Up => (0.0, -1.0),
            Direction::Down => (0.0, 1.0),
            Direction::Left => (-1.0, 0.0),
            Direction::Right => (1.0, 0.0),
        };
        let cx = f32::mul_add(dx, 0.14, head.x + shake_x + 0.5) * cellf;
        let cy = f32::mul_add(dy, 0.14, head.y + shake_y + 0.5) * cellf;
        for side in [-1.0f32, 1.0] {
            let ex = (dy.abs() * side * cellf).mul_add(0.18, cx);
            let ey = (dx.abs() * side * cellf).mul_add(0.18, cy);
            canvas.circle(ex, ey, cellf * 0.13, Rgb::WHITE, 1.0);
            // Pupils dilate with the posture (see serpent.rs).
            let pupil = match game.serpent.posture {
                crate::game::Posture::Alert | crate::game::Posture::Umbral => 0.095,
                crate::game::Posture::Basking | crate::game::Posture::Exhausted => 0.045,
                _ => 0.07,
            };
            canvas.circle(
                (dx * cellf).mul_add(0.05, ex),
                (dy * cellf).mul_add(0.05, ey),
                cellf * pupil,
                Rgb::BLACK,
                1.0,
            );
        }
        // Tongue flick: red dots along the tongue and its fork,
        // tasting the cell ahead of the head.
        if game.serpent.tongue_out() {
            let tongue = Rgb::new(235, 70, 90);
            for step in 0..=4 {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "tongue step is at most 4"
                )]
                let along = 0.13f32.mul_add(step as f32, 0.42);
                canvas.circle(
                    dx.mul_add(along, head.x + shake_x + 0.5) * cellf,
                    dy.mul_add(along, head.y + shake_y + 0.5) * cellf,
                    cellf * 0.045,
                    tongue,
                    1.0,
                );
            }
            for side in [-1.0f32, 1.0] {
                canvas.circle(
                    (dy.abs() * side)
                        .mul_add(0.13, dx.mul_add(1.08, head.x + shake_x + 0.5))
                        * cellf,
                    (dx.abs() * side)
                        .mul_add(0.13, dy.mul_add(1.08, head.y + shake_y + 0.5))
                        * cellf,
                    cellf * 0.04,
                    tongue,
                    1.0,
                );
            }
        }
    }

    // Popups have no text rasterizer here; draw a glowing chip whose
    // width/alpha track the popup's scale/fade so juice is visible in
    // evidence shots.
    for popup in &game.anim.juice.popups {
        let pos = popup.position();
        canvas.glow(
            (pos.x + shake_x + 0.5) * cellf,
            (pos.y + shake_y + 0.5) * cellf,
            cellf * 0.9 * popup.scale(),
            popup.color,
            0.55 * popup.alpha(),
        );
    }

    // Particles as fading sparks.
    for p in &game.particles {
        let frac = if p.max_lifetime > 0.0 {
            (p.lifetime / p.max_lifetime).clamp(0.0, 1.0)
        } else {
            0.0
        };
        canvas.circle(
            (p.x + 0.5) * cellf,
            (p.y + 0.5) * cellf,
            (cellf * 0.14 * p.size).mul_add(frac, 1.0),
            scene.particle_rgb(p),
            0.9 * frac,
        );
    }

    // Full-board flash above everything, like the web canvas.
    if let Some(flash) = &game.anim.juice.flash {
        let strength = flash.strength();
        if strength > 0.0 {
            for pixel in &mut canvas.pixels {
                *pixel = pixel.lerp(flash.color, strength);
            }
        }
    }

    // Chronicle debrief (see chronicle.rs): the Daily Coil panel
    // over the finished board — masthead, headline, arc, and page
    // lines as ink bars sized by their real display width, since
    // this rasterizer has no text. The terminal frame printed by
    // the screenshot example carries the actual words.
    if game.state == GameState::GameOver && game.chronicle.finalized {
        let x0 = cell;
        let y0 = cell;
        let x1 = width.saturating_sub(cell);
        let y1 = height.saturating_sub(cell);
        canvas.fill_rect(x0, y0, x1, y1, Rgb::new(10, 12, 20));
        let gold = Rgb::new(232, 199, 102);
        canvas.fill_rect(x0, y0, x1, y0 + 3, gold);
        canvas.fill_rect(x0, y1.saturating_sub(3), x1, y1, gold);
        canvas.fill_rect(x0, y0, x0 + 3, y1, gold);
        canvas.fill_rect(x1.saturating_sub(3), y0, x1, y1, gold);
        let lines = game.chronicle_page_lines();
        for (row, line) in lines.iter().take(12).enumerate() {
            let ink = match row {
                0 => Rgb::new(125, 232, 255),
                1..=2 => Rgb::WHITE,
                _ => Rgb::new(180, 188, 200),
            };
            let bar_w = crate::game::display_width(line) * cell / 2;
            let bar_y = y0 + cell + row * cell;
            if bar_y + cell / 3 < y1 {
                canvas.fill_rect(
                    x0 + cell / 2,
                    bar_y,
                    (x0 + cell / 2 + bar_w).min(x1.saturating_sub(cell / 2)),
                    bar_y + cell / 3,
                    ink,
                );
            }
        }
    }

    let pixels = canvas.pixels.iter().map(|c| (c.r, c.g, c.b)).collect();
    (width, height, pixels)
}
