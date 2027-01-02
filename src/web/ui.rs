use crate::game::{Game, GameState};
use crate::render::Rgb;
use web_sys::CanvasRenderingContext2d;

use rand::{Rng, SeedableRng};

/// Paint the terminal renderer's frame for the current state:
/// `ui::draw` into an ANSI buffer, Framebuffer Engine parse,
/// then each styled cell onto the canvas, cropped to the used
/// bounds and scaled to fit.
fn draw_text_screen(game: &Game, ctx: &CanvasRenderingContext2d) {
    let canvas_w = f64::from(game.width) * 15.0;
    let canvas_h = f64::from(game.height) * 15.0;
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_w, canvas_h);

    let mut raw: Vec<u8> = Vec::new();
    if crate::ui::draw(game, &mut raw).is_err() {
        return;
    }
    let Some(frame) = crate::render::FrameBuffer::parse(&raw, 160, 60) else {
        return;
    };

    // Crop to the used bounds so small screens scale up legibly.
    let (mut min_x, mut min_y) = (u16::MAX, u16::MAX);
    let (mut max_x, mut max_y) = (0u16, 0u16);
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            if frame.cell(x, y).is_some_and(|c| !c.is_blank()) {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x == u16::MAX {
        return;
    }
    let cols = f64::from(max_x - min_x + 1);
    let rows = f64::from(max_y - min_y + 1);
    // Monospace advance is ~0.6em; line height 1.15em.
    let font_px = (canvas_w / (cols * 0.6)).min(canvas_h / (rows * 1.15));
    let char_w = font_px * 0.6;
    let line_h = font_px * 1.15;
    let origin_x = (canvas_w - cols * char_w) / 2.0;
    let origin_y = (canvas_h - rows * line_h) / 2.0;

    ctx.set_text_align("left");
    ctx.set_text_baseline("top");
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let Some(cell) = frame.cell(x, y) else {
                continue;
            };
            if cell.wide_continuation {
                continue;
            }
            let px = origin_x + f64::from(x - min_x) * char_w;
            let py = origin_y + f64::from(y - min_y) * line_h;
            if let Some(bg) = cell.style.bg_css() {
                ctx.set_fill_style_str(&bg);
                ctx.fill_rect(px, py, char_w * 1.02, line_h);
            }
            if cell.text.trim().is_empty() {
                continue;
            }
            let weight = if cell.style.is_bold() { "bold " } else { "" };
            ctx.set_font(&format!("{weight}{font_px:.1}px 'Courier New', Courier, monospace"));
            ctx.set_fill_style_str(cell.style.fg_css().as_deref().unwrap_or("#FFFFFF"));
            let _ = ctx.fill_text(&cell.text, px, py);
        }
    }
}

/// The boss-key fake terminal, same text as the CLI's.
pub fn draw_boss_screen(ctx: &CanvasRenderingContext2d, canvas_w: f64, canvas_h: f64) {
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_w, canvas_h);
    ctx.set_fill_style_str("#CCCCCC");
    ctx.set_font("14px 'Courier New', Courier, monospace");
    ctx.set_text_align("left");
    ctx.set_text_baseline("top");
    let lines = [
        "user@workstation:~/projects/reports$ ",
        "user@workstation:~/projects/reports$ ./compile_report.sh",
        "Compiling report... [=================>         ] 65%",
        "",
        "(press any key to return)",
    ];
    for (i, line) in lines.iter().enumerate() {
        let _ = ctx.fill_text(line, 16.0, 16.0 + i as f64 * 20.0);
    }
}

/// Death countdown overlay (3…2…1), like the terminal's.
pub fn draw_countdown_screen(
    ctx: &CanvasRenderingContext2d,
    canvas_w: f64,
    canvas_h: f64,
    count: u32,
) {
    ctx.set_fill_style_str("rgba(0,0,0,0.55)");
    ctx.fill_rect(0.0, 0.0, canvas_w, canvas_h);
    ctx.set_fill_style_str("#FFFFFF");
    ctx.set_font("bold 72px 'Courier New', Courier, monospace");
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    let _ = ctx.fill_text(&count.to_string(), canvas_w / 2.0, canvas_h / 2.0);
}

fn draw_menu_overlay(game: &Game, ctx: &CanvasRenderingContext2d, center_x: f64) {
    let canvas_width = f64::from(game.width) * 15.0;
    let canvas_height = f64::from(game.height) * 15.0;
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_width, canvas_height);
    ctx.set_text_align("center");

    ctx.set_fill_style_str("#00FF00");
    ctx.set_font("bold 20px 'Courier New', Courier, monospace");
    let _ = ctx.fill_text("SNAKE GAME", center_x, 24.0);

    let search = if game.menu_search_active {
        format!("Search: {}_", game.menu_query)
    } else if game.menu_query.is_empty() {
        "/: search | Arrows/WASD: navigate | Enter: start".to_string()
    } else {
        format!("Filter: {} (/ to edit)", game.menu_query)
    };
    let search: String = search.chars().take(52).collect();
    ctx.set_fill_style_str(if game.menu_search_active {
        "#FFFF00"
    } else {
        "#AAAAAA"
    });
    ctx.set_font("14px 'Courier New', Courier, monospace");
    let _ = ctx.fill_text(&search, center_x, 46.0);

    let page = game.menu_page(true, 8);
    ctx.set_font("16px 'Courier New', Courier, monospace");
    if page.items.is_empty() {
        ctx.set_fill_style_str("#FF0000");
        let _ = ctx.fill_text("No matching modes", center_x, 74.0);
    } else {
        for (offset, item) in page.items.iter().enumerate() {
            let selected = page.start + offset == page.selected;
            let label = if selected {
                format!("> {} <", item.label)
            } else {
                item.label.to_string()
            };
            ctx.set_fill_style_str(if selected {
                "#FFFF00"
            } else {
                "#FFFFFF"
            });
            let y = 74.0 + f64::from(u32::try_from(offset).unwrap_or(0)) * 22.0;
            let _ = ctx.fill_text(&label, center_x, y);
        }
    }

    let status = if page.total == 0 {
        "0 modes".to_string()
    } else {
        format!("{}-{} of {} modes", page.start + 1, page.end(), page.total)
    };
    ctx.set_fill_style_str("#AAAAAA");
    ctx.set_font("13px 'Courier New', Courier, monospace");
    let _ = ctx.fill_text(&status, center_x, canvas_height - 48.0);
    let controls = if game.menu_search_active {
        "Type to filter | Enter: start | Esc: clear"
    } else {
        "/: search | Enter/Space: start"
    };
    let _ = ctx.fill_text(controls, center_x, canvas_height - 28.0);
    let _ = ctx.fill_text("T: toggle bot | Y: Replay Theater", center_x, canvas_height - 8.0);
}

fn draw_academy_overlay(game: &Game, ctx: &CanvasRenderingContext2d, center_x: f64) {
    let canvas_width = f64::from(game.width) * 15.0;
    let canvas_height = f64::from(game.height) * 15.0;
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_width, canvas_height);
    ctx.set_text_align("left");
    let mut y = 26.0;
    for (index, line) in game
        .academy
        .screen_lines(&game.stats.academy)
        .iter()
        .enumerate()
    {
        if index == 0 {
            ctx.set_fill_style_str("#FFFF00");
            ctx.set_font("bold 16px 'Courier New', Courier, monospace");
        } else if line.starts_with('>') {
            ctx.set_fill_style_str("#00FFFF");
            ctx.set_font("bold 12px 'Courier New', Courier, monospace");
        } else if line.contains("locked") {
            ctx.set_fill_style_str("#888888");
            ctx.set_font("12px 'Courier New', Courier, monospace");
        } else {
            ctx.set_fill_style_str("#FFFFFF");
            ctx.set_font("12px 'Courier New', Courier, monospace");
        }
        let line: String = line.chars().take(84).collect();
        let _ = ctx.fill_text(&line, 24.0, y);
        y += 17.0;
    }
}

fn draw_seed_overlay(game: &Game, ctx: &CanvasRenderingContext2d, center_x: f64) {
    let canvas_width = f64::from(game.width) * 15.0;
    let canvas_height = f64::from(game.height) * 15.0;
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_width, canvas_height);
    ctx.set_text_align("center");
    let mut y = 30.0;
    for (index, line) in game.seed_entry.lines(&game.seed_store).iter().enumerate() {
        if index == 0 {
            ctx.set_fill_style_str("#FFFF00");
            ctx.set_font("bold 18px 'Courier New', Courier, monospace");
        } else if index == 4 {
            ctx.set_fill_style_str("#00FFFF");
            ctx.set_font("14px 'Courier New', Courier, monospace");
        } else {
            ctx.set_fill_style_str("#FFFFFF");
            ctx.set_font("12px 'Courier New', Courier, monospace");
        }
        let line: String = line.chars().take(84).collect();
        let _ = ctx.fill_text(&line, center_x, y);
        y += 20.0;
    }
}

fn draw_replay_overlay(game: &Game, ctx: &CanvasRenderingContext2d, center_x: f64) {
    let canvas_width = f64::from(game.width) * 15.0;
    let canvas_height = f64::from(game.height) * 15.0;
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_width, canvas_height);
    ctx.set_text_align("center");
    let theater = &game.replay;
    let slot = match theater.slot {
        crate::game::ReplaySlot::Last => "LAST RUN",
        crate::game::ReplaySlot::Best => "BEST RUN",
    };
    ctx.set_fill_style_str("#FFFF00");
    ctx.set_font("bold 16px 'Courier New', Courier, monospace");
    let _ = ctx.fill_text(&format!("REPLAY THEATER — {slot}"), center_x, 18.0);
    let Some(recording) = theater.current() else {
        ctx.set_fill_style_str("#FFFFFF");
        ctx.set_font("12px 'Courier New', Courier, monospace");
        let _ = ctx.fill_text("No replay recorded yet. Finish a run first.", center_x, 48.0);
        let _ = ctx.fill_text("Q: back", center_x, 70.0);
        return;
    };
    ctx.set_font("11px 'Courier New', Courier, monospace");
    ctx.set_fill_style_str("#FFFFFF");
    if let Some(line) = recording.summary_lines().into_iter().next() {
        let line: String = line.chars().take(88).collect();
        let _ = ctx.fill_text(&line, center_x, 34.0);
    }
    let index = theater.cursor_index();
    ctx.set_text_align("left");
    ctx.set_font("9px 'Courier New', Courier, monospace");
    ctx.set_fill_style_str("#00FF00");
    let board_x = (canvas_width - f64::from(recording.width) * 5.4) / 2.0;
    let mut y = 48.0;
    for line in recording.board_lines(index) {
        let _ = ctx.fill_text(&line, board_x, y);
        y += 9.5;
    }
    ctx.set_text_align("center");
    ctx.set_font("11px 'Courier New', Courier, monospace");
    ctx.set_fill_style_str("#FFFFFF");
    if let Some(frame) = recording.frame_at(index) {
        let _ = ctx.fill_text(
            &format!(
                "tick {}/{}  score {}  food {}  lives {}  combo x{}",
                index + 1,
                recording.frames.len(),
                frame.score,
                frame.food_eaten,
                frame.lives,
                frame.combo
            ),
            center_x,
            y + 4.0,
        );
    }
    ctx.set_fill_style_str("#00FFFF");
    let _ = ctx.fill_text(&recording.timeline(index, 64), center_x, y + 18.0);
    let _ = ctx.fill_text(
        &format!(
            "Space: {}  Arrows: step/speed ({}x)  ,/.: seek  N/P: highlight  Tab: last/best  Q: back",
            if theater.playing { "pause" } else { "play" },
            theater.speed()
        ),
        center_x,
        canvas_height - 6.0,
    );
}

fn draw_expedition_overlay(game: &Game, ctx: &CanvasRenderingContext2d, center_x: f64) {
    let canvas_width = f64::from(game.width) * 15.0;
    let canvas_height = f64::from(game.height) * 15.0;
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, canvas_width, canvas_height);
    ctx.set_text_align("center");
    let progress = &game.stats.expedition;
    ctx.set_fill_style_str("#FFFF00");
    ctx.set_font("bold 18px 'Courier New', Courier, monospace");
    let _ = ctx.fill_text(
        &format!("EXPEDITION CAMPAIGN — Act {}", progress.act),
        center_x,
        22.0,
    );
    ctx.set_font("12px 'Courier New', Courier, monospace");
    ctx.set_fill_style_str("#FFFFFF");
    let carried: String = progress.carried_label().chars().take(78).collect();
    let _ = ctx.fill_text(&carried, center_x, 40.0);
    let mut y = 58.0;
    if progress.outcome_pending && !progress.active {
        ctx.set_fill_style_str("#00FF00");
        for line in progress.summary_lines() {
            let line: String = line.chars().take(78).collect();
            let _ = ctx.fill_text(&line, center_x, y);
            y += 18.0;
        }
        ctx.set_fill_style_str("#00FFFF");
        let _ = ctx.fill_text("Enter: deal the next expedition   Q: menu", center_x, y + 8.0);
        return;
    }
    ctx.set_font("14px 'Courier New', Courier, monospace");
    for line in progress.map_lines() {
        let _ = ctx.fill_text(&line, center_x, y);
        y += 16.0;
    }
    ctx.set_font("12px 'Courier New', Courier, monospace");
    if !progress.pending_relics.is_empty() {
        ctx.set_fill_style_str("#FFFF00");
        let _ = ctx.fill_text("Choose a relic:", center_x, y + 4.0);
        y += 20.0;
        for (index, relic) in progress.pending_relics.iter().enumerate() {
            let marker = if index == progress.relic_selection {
                ">"
            } else {
                " "
            };
            ctx.set_fill_style_str(if index == progress.relic_selection {
                "#FFFF00"
            } else {
                "#FFFFFF"
            });
            let line = format!(
                "{marker} {} {} — {}",
                relic.glyph(),
                relic.name(),
                relic.description()
            );
            let line: String = line.chars().take(78).collect();
            let _ = ctx.fill_text(&line, center_x, y);
            y += 16.0;
        }
        ctx.set_fill_style_str("#00FFFF");
        let _ = ctx.fill_text(
            "Left/Right or A/D: choose   Enter: take relic   Q: menu",
            center_x,
            canvas_height - 8.0,
        );
    } else if let Some(node) = progress
        .selected
        .and_then(|id| progress.map().node(id).cloned())
    {
        ctx.set_fill_style_str("#FFFF00");
        let _ = ctx.fill_text(
            &format!(
                "> {} {} — {} (depth {}, danger {})",
                node.kind.glyph(),
                node.kind.name(),
                node.name,
                node.depth,
                node.danger
            ),
            center_x,
            y + 4.0,
        );
        ctx.set_fill_style_str("#FFFFFF");
        let _ = ctx.fill_text(
            &format!(
                "Objective: eat {} food · Reward: {} coins, {} XP",
                progress.adjusted_food_goal(&node),
                progress.adjusted_coins(&node),
                progress.adjusted_xp(&node),
            ),
            center_x,
            y + 22.0,
        );
        ctx.set_fill_style_str("#AAAAAA");
        let _ = ctx.fill_text(node.kind.description(), center_x, y + 40.0);
        ctx.set_fill_style_str("#00FFFF");
        let _ = ctx.fill_text(
            "Left/Right or A/D: route   Enter: enter node   Q: menu",
            center_x,
            canvas_height - 8.0,
        );
    }
}

#[expect(clippy::too_many_lines)]
/// Draws the game to the given canvas context.
///
/// # Panics
///
/// Panics if the active power-up type is unwrapped but does not exist.
pub fn draw(game: &Game, ctx: &CanvasRenderingContext2d, legacy_text: bool) {
    // Screens without a dedicated canvas overlay (shops, skill
    // tree, settings, help, …) render through the exact terminal
    // screen code, parsed back into cells and painted here, so
    // the page shows every screen the CLI shows. Legacy mode
    // (`L`, like the terminal's legacy renderer) does this for
    // every state, board included.
    let canvas_state = matches!(
        game.state,
        GameState::Menu
            | GameState::Playing
            | GameState::Paused
            | GameState::GameOver
            | GameState::ExpeditionMap
            | GameState::ReplayTheater
            | GameState::SeedEntry
            | GameState::Academy
    );
    if legacy_text || !canvas_state {
        draw_text_screen(game, ctx);
        return;
    }
    let cell_size = 15.0;

    // Trauma screen shake: the whole board (not the HUD) offsets by a
    // fraction of a cell while juice is active.
    let (shake_x, shake_y) = game.anim.juice.shake_offset();
    ctx.save();
    let _ = ctx.translate(f64::from(shake_x) * cell_size, f64::from(shake_y) * cell_size);

    let is_visible = |px: f64, py: f64| -> bool {
        if game.mode == crate::game::GameMode::FogOfWar
            || game.mode == crate::game::GameMode::Sandstorm
            || game.time_of_day == crate::game::TimeOfDay::Night
            || game.weather == crate::game::Weather::Fog
            || (game.mode == crate::game::GameMode::Eclipse && game.eclipse_flare == 0)
        {
            let head = game.snake.head();
            let dx = px - f64::from(head.x);
            let dy = py - f64::from(head.y);
            f64::hypot(dx, dy) <= 6.0
        } else {
            true
        }
    };

    // Render-engine floor: gradient, checkerboard, vignette, and light
    // pools cast by the snake, food, and particles. Fogged cells sink to
    // near-black so visibility rules still hold.
    let scene = crate::render::Scene::from_game(game);
    for y in 0..game.height {
        for x in 0..game.width {
            let mut color = scene.floor_rgb(x, y);
            if !is_visible(f64::from(x), f64::from(y)) {
                color = color.scale(0.12);
            }
            ctx.set_fill_style_str(&color.to_css());
            ctx.fill_rect(
                f64::from(x) * cell_size,
                f64::from(y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Territory ink (see territory.rs): translucent owner-color
    // wash over the floor, fortified turf stronger with an inset
    // rim, alpha following paint age. Same model as screenshot.
    if game.territory.visible {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                let owner = game.territory.owner_at(point);
                if owner == crate::game::TURF_NONE
                    || !is_visible(f64::from(x), f64::from(y))
                {
                    continue;
                }
                let (r, g, b) = crate::game::Territory::color(owner);
                let color = crate::render::Rgb::new(r, g, b);
                let fade = f64::from(game.territory.fade_at(point));
                let fortified = game.territory.is_fortified(point);
                ctx.set_global_alpha(if fortified {
                    0.34f64.mul_add(fade, 0.10)
                } else {
                    0.22f64.mul_add(fade, 0.04)
                });
                ctx.set_fill_style_str(&color.to_css());
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
                if fortified {
                    ctx.set_global_alpha(0.55f64.mul_add(fade, 0.15));
                    ctx.set_stroke_style_str(&color.to_css());
                    ctx.set_line_width(1.5);
                    ctx.stroke_rect(
                        f64::from(x) * cell_size + 1.5,
                        f64::from(y) * cell_size + 1.5,
                        cell_size - 3.0,
                        cell_size - 3.0,
                    );
                }
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Terrain heightmap (see terrain.rs): hypsometric wash by
    // level under everything else, summit cells marked with a
    // bright peak dot. Same model as the screenshot rasterizer.
    if game.terrain.view && game.terrain.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let level = game.terrain.level_at(point);
                let (r, g, b) =
                    crate::game::TerrainEngine::color(level);
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(
                    f64::from(level).mul_add(0.045, 0.14),
                );
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
                if game.terrain.is_summit(point) {
                    ctx.set_global_alpha(0.85);
                    ctx.begin_path();
                    let _ = ctx.arc(
                        (f64::from(x) + 0.5) * cell_size,
                        (f64::from(y) + 0.5) * cell_size,
                        cell_size * 0.16,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Flora (see flora.rs): density-green wash over the
    // heightmap, canopy cells dotted bright, trampled trails
    // pale. Water washes over it next, so rivers still read
    // wet. Same model as the screenshot rasterizer.
    if game.flora.view && game.flora.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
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
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(
                    f64::from(density).mul_add(0.045, 0.10),
                );
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
                if kind == crate::game::FloraKind::Canopy
                    && density >= crate::game::COVER_DENSITY
                {
                    ctx.set_global_alpha(0.85);
                    ctx.begin_path();
                    let _ = ctx.arc(
                        (f64::from(x) + 0.5) * cell_size,
                        (f64::from(y) + 0.5) * cell_size,
                        cell_size * 0.20,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Water (see water.rs): depth wash over the heightmap,
    // spring cells dotted bright, frozen surface pale. Same
    // model as the screenshot rasterizer.
    if game.water.view && game.water.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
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
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(
                    f64::from(depth).mul_add(0.13, 0.22),
                );
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
                if game.water.is_spring(point) {
                    ctx.set_global_alpha(0.9);
                    ctx.begin_path();
                    let _ = ctx.arc(
                        (f64::from(x) + 0.5) * cell_size,
                        (f64::from(y) + 0.5) * cell_size,
                        cell_size * 0.18,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Wind (see wind.rs): pale streak lines ride the
    // airflow field over land and water, length and alpha
    // by local speed, sparse like the terminal arrows.
    // Same model as the screenshot rasterizer.
    if game.wind.view && game.wind.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                if game.wind.glyph_at(point).is_none() {
                    continue;
                }
                let (vx, vy) = game.wind.vector_at(point);
                let speed = game.wind.speed_at(point);
                let (r, g, b) =
                    crate::game::WindEngine::color(speed);
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_stroke_style_str(&color.to_css());
                ctx.set_global_alpha(
                    0.25 + f64::from(speed) * 0.06,
                );
                let cx = (f64::from(x) + 0.5) * cell_size;
                let cy = (f64::from(y) + 0.5) * cell_size;
                let scale = cell_size * 0.055;
                ctx.begin_path();
                ctx.move_to(
                    cx - f64::from(vx) * scale,
                    cy - f64::from(vy) * scale,
                );
                ctx.line_to(
                    cx + f64::from(vx) * scale,
                    cy + f64::from(vy) * scale,
                );
                ctx.stroke();
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Thermal (see thermal.rs): ambient wash, cold blue to
    // hot red, alpha by distance from the warm zone so
    // comfortable ground stays clear. Same model as the
    // screenshot rasterizer.
    if game.thermal.view && game.thermal.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let milli = game.thermal.ambient_at(point);
                let dist = (milli - 26_000).abs();
                if dist < 7_000 {
                    continue;
                }
                let (r, g, b) =
                    crate::game::ThermalEngine::color(milli);
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(
                    (f64::from(dist) / 60_000.0).min(0.38),
                );
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Decay (see decay.rs): ground wash — fresh scraps,
    // ripe carrion, and rich humus under everything else.
    // Same model as the screenshot rasterizer.
    if game.decay.view && game.decay.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.decay.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Fire (see fire.rs): burn wash — flame strongest,
    // smoke and scar under it. Same model as screenshot.
    if game.fire.view && game.fire.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.fire.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Mycelium (see mycelium.rs): web wash — caps
    // strongest, threads a faint violet haze. Same
    // model as screenshot.
    if game.mycelium.view && game.mycelium.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.mycelium.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Pollinator (see pollinator.rs): colony wash —
    // hives, fruit, and bees strongest, bloom a pink
    // haze. Same model as screenshot.
    if game.pollinator.view && game.pollinator.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.pollinator.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Burrow (see burrow.rs): tenant wash — moles
    // and entrances strongest, tunnel earth faint.
    // Same model as screenshot.
    if game.burrow.view && game.burrow.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.burrow.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Dew (see dew.rs): morning wash — pearls and
    // fog strongest, dew blue faint.
    // Same model as screenshot.
    if game.dew.view && game.dew.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.dew.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Firefly (see firefly.rs): living-light wash
    // — flashing flies strongest, glow spill faint.
    // Same model as screenshot.
    if game.firefly.view && game.firefly.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.firefly.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Tide (see tide.rs): flood-blue and flat-sand
    // wash — inundation strongest, mudflat faint.
    // Same model as screenshot.
    if game.tide.view && game.tide.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.tide.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Butterfly (see butterfly.rs): wing-colour
    // and gold-dust wash. Same model as screenshot.
    if game.butterfly.view && game.butterfly.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.butterfly.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Frog (see frog.rs): skin-colour and ripple
    // wash. Same model as screenshot.
    if game.frog.view && game.frog.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.frog.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Dragonfly (see dragonfly.rs): body-colour and wake
    // wash. Same model as screenshot.
    if game.dragonfly.view && game.dragonfly.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.dragonfly.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Snail (see snail.rs): shell-colour and
    // silver-trail wash. Same model as screenshot.
    if game.snail.view && game.snail.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.snail.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Hedgehog (see hedgehog.rs): spine-colour and
    // leaf-litter-rustle wash. Same model as screenshot.
    if game.hedgehog.view && game.hedgehog.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.hedgehog.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Raccoon (see raccoon.rs): mask-colour and
    // muddy paw-print wash. Same model as screenshot.
    if game.raccoon.view && game.raccoon.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.raccoon.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }


    // Skunk (see skunk.rs): stripe-colour, musk,
    // and dug-earth wash. Same model as screenshot.
    if game.skunk.view && game.skunk.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.skunk.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Opossum (see opossum.rs): coat-colour,
    // drool-scent, and snuffled-earth wash. Same
    // model as screenshot.
    if game.opossum.view && game.opossum.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.opossum.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Porcupine (see porcupine.rs): coat-colour,
    // shed-quill, and gnawed-bark wash. Same
    // model as screenshot.
    if game.porcupine.view && game.porcupine.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.porcupine.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Armadillo (see armadillo.rs): shell-colour,
    // burrow-mouth, and dug-ground wash. Same
    // model as screenshot.
    if game.armadillo.view && game.armadillo.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.armadillo.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Platypus (see platypus.rs): coat-colour,
    // burrow-mouth, and bank-slide wash. Same
    // model as screenshot.
    if game.platypus.view && game.platypus.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.platypus.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Pangolin (see pangolin.rs): scale-colour,
    // mound, and burrow-mouth wash. Same
    // model as screenshot.
    if game.pangolin.view && game.pangolin.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.pangolin.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Chameleon (see chameleon.rs): shown
    // colour (fainter the better matched),
    // swarm, and perch wash. Same model as
    // screenshot.
    if game.chameleon.view && game.chameleon.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.chameleon.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Axolotl (see axolotl.rs): shown
    // colour (paler while regrowing),
    // bed, and reedbed wash. Same model as
    // screenshot.
    if game.axolotl.view && game.axolotl.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.axolotl.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Capybara (see capybara.rs): shown
    // colour (darker wet, paler alarmed),
    // spring, and lawn wash. Same model as
    // screenshot.
    if game.capybara.view && game.capybara.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.capybara.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Meerkat (see meerkat.rs): shown
    // colour (sun-pale sentinel, paler
    // alarmed), mound, and bolt-hole wash.
    // Same model as screenshot.
    if game.meerkat.view && game.meerkat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.meerkat.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Kangaroo (see kangaroo.rs): shown
    // colour (paler staring, deeper
    // boxing), shade, lawn, and trail wash.
    // Same model as screenshot.
    if game.kangaroo.view && game.kangaroo.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.kangaroo.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Wombat (see wombat.rs): shown
    // colour (paler diving, deeper
    // marking), cube scat, burrow, post,
    // root, and digging wash. Same model
    // as screenshot.
    if game.wombat.view && game.wombat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.wombat.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Echidna (see echidna.rs): shown
    // colour (paler curled, deeper at the
    // mound), mound, cover, and dig-pit
    // wash. Same model as screenshot.
    if game.echidna.view && game.echidna.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.echidna.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Koala (see koala.rs): shown colour
    // (paler asleep or frozen, deeper at
    // the leaves), gum-tree, scent, and
    // litter wash. Same model as
    // screenshot.
    if game.koala.view && game.koala.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.koala.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Bilby (see bilby.rs): shown colour
    // (deeper digging), seed-patch, burrow
    // mouth, and pit wash; the scattered
    // and underground wash nothing —
    // vanished. Same model as screenshot.
    if game.bilby.view && game.bilby.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bilby.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Quokka (see quokka.rs): shown colour
    // (deeper browsing), leaf-shrub, cover
    // mouth, and bite wash; the scattered
    // and in cover wash nothing —
    // vanished. Same model as screenshot.
    if game.quokka.view && game.quokka.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.quokka.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Sugar glider (see sugar_glider.rs): shown
    // colour (deepest mid-glide), sap-tree, nest,
    // and weeping wash; the torpid and scattered
    // wash nothing — vanished. Same model as
    // screenshot.
    if game.sugar_glider.view
        && game.sugar_glider.is_generated()
    {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.sugar_glider.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Devil (see devil.rs): shown colour
    // (deepest mid-feast), carcass, bones,
    // den, and scent wash; the denning and
    // scattered wash nothing — vanished. Same
    // model as screenshot.
    if game.devil.view && game.devil.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.devil.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Numbat (see numbat.rs): shown colour
    // (deepest mid-lick), mound, breach,
    // hollow log, and scent wash; the
    // sheltering wash nothing — vanished. Same
    // model as screenshot.
    if game.numbat.view && game.numbat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.numbat.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Quoll (see quoll.rs): shown colour
    // (deepest mid-pounce), claimed latrine,
    // prey sign, carrion under devil pressure,
    // den, and scent wash; the denning wash
    // nothing — vanished. Same model as
    // screenshot.
    if game.quoll.view && game.quoll.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.quoll.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Bandicoot (see bandicoot.rs): shown colour
    // (deepest mid-dig), blooming pit,
    // grub sign, fungi under predator
    // pressure, nest, rich soil, and spore
    // wash; the nest-hidden wash
    // nothing — vanished. Same model as
    // screenshot.
    if game.bandicoot.view && game.bandicoot.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bandicoot.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Cricket (see cricket.rs): shell-colour and
    // song wash. Same model as screenshot.
    if game.cricket.view && game.cricket.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.cricket.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Owl (see owl.rs): shell-colour and
    // shadow wash. Same model as screenshot.
    if game.owl.view && game.owl.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.owl.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Deer (see deer.rs): coat and trail wash.
    // Same model as screenshot.
    if game.deer.view && game.deer.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.deer.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Fox (see fox.rs): coat and cache wash.
    // Same model as screenshot.
    if game.fox.view && game.fox.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.fox.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Rabbit (see rabbit.rs): coat and lawn wash.
    // Same model as screenshot.
    if game.rabbit.view && game.rabbit.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.rabbit.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Trophic (see trophic.rs): hotspot wash.
    // Same model as screenshot.
    if game.trophic.view && game.trophic.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.trophic.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Frost (see frost.rs): ice sheet, rime, and
    // breath wash. Same model as screenshot.
    if game.frost.view && game.frost.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.frost.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Aurora (see aurora.rs): curtain light
    // over the whole board. Same model as
    // screenshot.
    if game.aurora.view && game.aurora.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.aurora.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Bat (see bat.rs): sonar rings and flight
    // lanes over the board. Same model as
    // screenshot.
    if game.bat.view && game.bat.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bat.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Otter (see otter.rs): wake, ripples, and
    // swim lanes over the board. Same model as
    // screenshot.
    if game.otter.view && game.otter.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.otter.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Wolf (see wolf.rs): howl, scent, and
    // game trails over the board. Same model as
    // screenshot.
    if game.wolf.view && game.wolf.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.wolf.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Lynx (see lynx.rs): scrape scent, paw
    // tracks, and circuit paths over the
    // board. Same model as screenshot.
    if game.lynx.view && game.lynx.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.lynx.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Bear (see bear.rs): claw sign, paw
    // tracks, and foraging paths over the
    // board. Same model as screenshot.
    if game.bear.view && game.bear.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.bear.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Squirrel (see squirrel.rs): dig sign,
    // caches, saplings, and canopy routes
    // over the board. Same model as screenshot.
    if game.squirrel.view && game.squirrel.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.squirrel.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Mole (see mole.rs): molehills, heave,
    // tunnels, and flood
    // over the board. Same model as screenshot.
    if game.mole.view && game.mole.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.mole.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Crane (see crane.rs): skein shadow, roost,
    // grounds, sign, and lanes
    // over the board. Same model as screenshot.
    if game.crane.view && game.crane.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.crane.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Weasel (see weasel.rs): resident, den,
    // grounds, sign, and hunting runs
    // over the board. Same model as screenshot.
    if game.weasel.view && game.weasel.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.weasel.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Boar (see boar.rs): sounder, nest,
    // wallow, grounds, sign, and worn trails
    // over the board. Same model as screenshot.
    if game.boar.view && game.boar.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.boar.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Ant (see ant.rs): colony, mound,
    // stations, alarm, herds, seed litter,
    // and worn trails over the board. Same
    // model as screenshot.
    if game.ant.view && game.ant.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.ant.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Heron (see heron.rs): heronry, nest,
    // stations, ripple, whitewash, feather,
    // shadow, and worn flight lanes over the
    // board. Same model as screenshot.
    if game.heron.view && game.heron.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.heron.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Badger (see badger.rs): sett earth and
    // worn runs over the board. Same model as
    // screenshot.
    if game.badger.view && game.badger.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.badger.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }
    // Beaver (see beaver.rs): dam timber,
    // wetland backwater, and lodge glow. Same model as screenshot.
    if game.beaver.view && game.beaver.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.beaver.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Aviary (see aviary.rs): flock wash — birds
    // strongest, nests a twig haze. Same model as
    // screenshot.
    if game.aviary.view && game.aviary.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let Some(((r, g, b), alpha)) =
                    game.aviary.wash_at(point)
                else {
                    continue;
                };
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(f64::from(alpha));
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Echo (see echo.rs): noise-ring wash around the head,
    // alpha by heard level so the audible radius reads as a
    // gradient. Same model as the screenshot rasterizer.
    if game.echo.view && game.echo.is_generated() {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let heard = game.echo.heard_at(point);
                if heard < 6 {
                    continue;
                }
                let (r, g, b) =
                    crate::game::EchoEngine::color(heard);
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(
                    (f64::from(heard) / 160.0).min(0.42),
                );
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Scent field (see scent.rs): dominant-channel wash over the
    // floor, alpha by strength, with a brighter core on strong
    // cells so plumes read as gradients, not stains. Same model
    // as the screenshot rasterizer.
    if game.scent.view {
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                if !is_visible(f64::from(x), f64::from(y)) {
                    continue;
                }
                let point = crate::snake::Point { x, y };
                let (channel, level) = game.scent.dominant_at(point);
                if level < 18 {
                    continue;
                }
                let (r, g, b) = channel.color();
                let color = scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b));
                ctx.set_fill_style_str(&color.to_css());
                ctx.set_global_alpha(
                    0.05 + f64::from(level) / 255.0 * 0.30,
                );
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
                if level >= 110 {
                    ctx.set_global_alpha(
                        0.10 + f64::from(level) / 255.0 * 0.35,
                    );
                    ctx.begin_path();
                    let _ = ctx.arc(
                        (f64::from(x) + 0.5) * cell_size,
                        (f64::from(y) + 0.5) * cell_size,
                        cell_size * 0.30,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        ctx.set_global_alpha(1.0);
    }

    if game.mode == crate::game::GameMode::TurfWar {
        for (pt, &id) in &game.painted_tiles {
            if is_visible(f64::from(pt.x), f64::from(pt.y)) {
                if id == 1 {
                    ctx.set_fill_style_str("#000033");
                } else if id == 2 {
                    ctx.set_fill_style_str("#330033");
                } else if id == 3 {
                    ctx.set_fill_style_str("#330000");
                } else if id == 4 {
                    ctx.set_fill_style_str("#003300");
                } else {
                    ctx.set_fill_style_str("#333300");
                }
                ctx.fill_rect(
                    f64::from(pt.x) * cell_size,
                    f64::from(pt.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Gradient border sweeping the theme palette around the perimeter
    let perimeter = f64::from(game.width + game.height);
    for y in 0..game.height {
        for x in 0..game.width {
            if x == 0 || x == game.width - 1 || y == 0 || y == game.height - 1 {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Perimeter ratio is within 0.0..=1.0"
                )]
                let t = (f64::from(x + y) / perimeter) as f32;
                ctx.set_fill_style_str(&scene.border_rgb(t).to_css());
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw telegraphed meteor impact zones
    ctx.set_fill_style_str("#8B0000"); // DarkRed
    for cell in game.meteor_impact_cells() {
        if cell.x < game.width
            && cell.y < game.height
            && is_visible(f64::from(cell.x), f64::from(cell.y))
        {
            ctx.fill_rect(
                f64::from(cell.x) * cell_size,
                f64::from(cell.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw food as a pulsing orb with a halo and highlight
    if game.food.x < game.width
        && game.food.y < game.height
        && is_visible(f64::from(game.food.x), f64::from(game.food.y))
    {
        let cx = (f64::from(game.food.x) + 0.5) * cell_size;
        let cy = (f64::from(game.food.y) + 0.5) * cell_size;
        ctx.set_global_alpha(0.25);
        ctx.set_fill_style_str(&scene.palette.food.to_css());
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.95, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(&scene.food_rgb().to_css());
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.36, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_fill_style_str("#FFFFFF");
        ctx.begin_path();
        let _ = ctx.arc(
            cx - cell_size * 0.12,
            cy - cell_size * 0.12,
            cell_size * 0.11,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
    }

    // Draw obstacles as inset blocks shaded by nearby light; living
    // arena walls are amber architecture blocks.
    for obs in &game.obstacles {
        if obs.x < game.width
            && obs.y < game.height
            && is_visible(f64::from(obs.x), f64::from(obs.y))
        {
            if game.arena.walls.contains(obs) {
                ctx.set_fill_style_str("#ffaa3c");
                ctx.fill_rect(
                    f64::from(obs.x) * cell_size + 1.0,
                    f64::from(obs.y) * cell_size + 1.0,
                    cell_size - 2.0,
                    cell_size - 2.0,
                );
                continue;
            }
            ctx.set_fill_style_str(&scene.obstacle_rgb(obs.x, obs.y).to_css());
            let inset = cell_size * 0.12;
            ctx.fill_rect(
                f64::from(obs.x) * cell_size + inset,
                f64::from(obs.y) * cell_size + inset,
                cell_size - inset * 2.0,
                cell_size - inset * 2.0,
            );
        }
    }

    // Telegraph: incoming arena walls pulse as ghosts before rising.
    if game.arena.is_telegraphing() {
        let pulse = 0.25 + 0.2 * ((game.tick_counter % 6) as f64 / 6.0);
        ctx.set_global_alpha(pulse);
        ctx.set_fill_style_str("#ffd26e");
        for cell in &game.arena.telegraph {
            if cell.x < game.width && cell.y < game.height {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size + 2.0,
                    f64::from(cell.y) * cell_size + 2.0,
                    cell_size - 4.0,
                    cell_size - 4.0,
                );
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Contract beacon: pulsing golden diamond with a halo ring,
    // the cell a Beacon contract asks the player to reach in time.
    if let Some(beacon) = game.contracts.beacon()
        && is_visible(f64::from(beacon.x), f64::from(beacon.y))
    {
        let cx = (f64::from(beacon.x) + 0.5) * cell_size;
        let cy = (f64::from(beacon.y) + 0.5) * cell_size;
        let pulse = 0.75 + 0.25 * ((game.tick_counter % 8) as f64 / 8.0);
        ctx.set_global_alpha(0.35);
        ctx.set_fill_style_str("#ffd75a");
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.85 * pulse, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str("#ffd75a");
        ctx.begin_path();
        ctx.move_to(cx, cy - cell_size * 0.45);
        ctx.line_to(cx + cell_size * 0.45, cy);
        ctx.line_to(cx, cy + cell_size * 0.45);
        ctx.line_to(cx - cell_size * 0.45, cy);
        ctx.close_path();
        ctx.fill();
        ctx.set_fill_style_str("#fff3c4");
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.14, 0.0, std::f64::consts::TAU);
        ctx.fill();
    }

    // Biome terrain (see biome.rs): accent diamonds with a halo;
    // ember vents burn brighter as their cycle heats up.
    {
        let (ar, ag, ab) = game.biome.current.palette().accent;
        let accent = crate::render::Rgb::new(ar, ag, ab);
        for tile in &game.biome.tiles {
            if !is_visible(f64::from(tile.point.x), f64::from(tile.point.y)) {
                continue;
            }
            let cx = (f64::from(tile.point.x) + 0.5) * cell_size;
            let cy = (f64::from(tile.point.y) + 0.5) * cell_size;
            let (color, alpha, size) = if game.biome.current
                == crate::game::Biome::EmberWastes
            {
                match crate::game::vent_state(*tile, game.tick_counter) {
                    crate::game::VentState::Dormant => {
                        (crate::render::Rgb::new(140, 70, 40), 0.8, 0.30)
                    }
                    crate::game::VentState::Warning => {
                        (crate::render::Rgb::new(255, 170, 60), 1.0, 0.38)
                    }
                    crate::game::VentState::Erupting => {
                        (crate::render::Rgb::new(255, 70, 30), 1.0, 0.48)
                    }
                }
            } else {
                (accent, 1.0, 0.34)
            };
            ctx.set_global_alpha(0.30 * alpha);
            ctx.set_fill_style_str(&color.to_css());
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, cell_size * 0.75, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.set_global_alpha(alpha);
            ctx.begin_path();
            ctx.move_to(cx, cy - cell_size * size);
            ctx.line_to(cx + cell_size * size, cy);
            ctx.line_to(cx, cy + cell_size * size);
            ctx.line_to(cx - cell_size * size, cy);
            ctx.close_path();
            ctx.fill();
            ctx.set_global_alpha(1.0);
        }
    }

    // Wayfinder trail (see wayfinder.rs): fading breadcrumb dots
    // with direction chevrons every third cell, under the entity
    // discs drawn after this; the target gets a pulsing ring.
    // Contested turns magenta. Same model as screenshot.
    if let Some(target) = game.wayfinder.target {
        let (r, g, b) = game.wayfinder.trail_color();
        let color = crate::render::Rgb::new(r, g, b);
        let trail_len = game.wayfinder.trail.len().max(1);
        for (index, cell) in game.wayfinder.trail.iter().enumerate() {
            if *cell == target.point
                || !is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                continue;
            }
            #[expect(clippy::cast_precision_loss, reason = "trail length is board-sized")]
            let fade = 1.0 - 0.65 * (index as f64 / trail_len as f64);
            let cx = (f64::from(cell.x) + 0.5) * cell_size;
            let cy = (f64::from(cell.y) + 0.5) * cell_size;
            ctx.set_global_alpha(0.85 * fade);
            ctx.set_fill_style_str(&color.to_css());
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, cell_size * 0.13, 0.0, std::f64::consts::TAU);
            ctx.fill();
            if index % 3 == 0 {
                let next = game
                    .wayfinder
                    .trail
                    .get(index + 1)
                    .copied()
                    .unwrap_or(target.point);
                let (dx, dy) = (
                    f64::from(next.x) - f64::from(cell.x),
                    f64::from(next.y) - f64::from(cell.y),
                );
                let (px, py) = (-dy, dx);
                ctx.begin_path();
                ctx.move_to(cx + dx * cell_size * 0.34, cy + dy * cell_size * 0.34);
                ctx.line_to(
                    cx - dx * cell_size * 0.18 + px * cell_size * 0.22,
                    cy - dy * cell_size * 0.18 + py * cell_size * 0.22,
                );
                ctx.line_to(
                    cx - dx * cell_size * 0.18 - px * cell_size * 0.22,
                    cy - dy * cell_size * 0.18 - py * cell_size * 0.22,
                );
                ctx.close_path();
                ctx.fill();
            }
        }
        ctx.set_global_alpha(1.0);
        if is_visible(f64::from(target.point.x), f64::from(target.point.y)) {
            let pulse = if (game.tick_counter / 4).is_multiple_of(2) {
                0.58
            } else {
                0.48
            };
            let cx = (f64::from(target.point.x) + 0.5) * cell_size;
            let cy = (f64::from(target.point.y) + 0.5) * cell_size;
            ctx.set_global_alpha(0.9);
            ctx.set_stroke_style_str(&color.to_css());
            ctx.set_line_width(2.5);
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, cell_size * pulse, 0.0, std::f64::consts::TAU);
            ctx.stroke();
            ctx.set_global_alpha(1.0);
        }
    }

    // Reflex afterimages (see reflex.rs): fading electric discs
    // on the old head / deflection cells and a ring on the cell
    // that would have killed the snake. Same model as screenshot.
    {
        let (r, g, b) = crate::game::Reflex::color();
        let color = crate::render::Rgb::new(r, g, b);
        for image in &game.reflex.afterimages {
            let cell = image.point;
            if !is_visible(f64::from(cell.x), f64::from(cell.y)) {
                continue;
            }
            let cx = (f64::from(cell.x) + 0.5) * cell_size;
            let cy = (f64::from(cell.y) + 0.5) * cell_size;
            ctx.set_global_alpha(0.85 * f64::from(image.fade()));
            if image.fatal {
                ctx.set_stroke_style_str(&color.to_css());
                ctx.set_line_width(2.5);
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, cell_size * 0.42, 0.0, std::f64::consts::TAU);
                ctx.stroke();
            }
            ctx.set_fill_style_str(&color.to_css());
            ctx.begin_path();
            let radius = if image.fatal { 0.2 } else { 0.3 } * f64::from(image.fade());
            let _ = ctx.arc(cx, cy, cell_size * radius, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }
        ctx.set_global_alpha(1.0);
    }

    // Forage patches (see forage.rs): stage-sized discs in
    // species color with a halo; golden is biggest and brightest,
    // rotten dull. Same model as screenshot.
    for patch in &game.forage.patches {
        if !is_visible(f64::from(patch.point.x), f64::from(patch.point.y)) {
            continue;
        }
        let stage = patch.stage();
        let (r, g, b) = patch.species.color(stage);
        let color = crate::render::Rgb::new(r, g, b);
        let cx = (f64::from(patch.point.x) + 0.5) * cell_size;
        let cy = (f64::from(patch.point.y) + 0.5) * cell_size;
        let (size, alpha) = match stage {
            crate::game::ForageStage::Sprout => (0.20, 0.75),
            crate::game::ForageStage::Ripe => (0.32, 1.0),
            crate::game::ForageStage::Golden => (0.42, 1.0),
            crate::game::ForageStage::Rotten => (0.30, 0.7),
        };
        ctx.set_global_alpha(0.30 * alpha);
        ctx.set_fill_style_str(&color.to_css());
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.8, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(alpha);
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * size, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(1.0);
    }

    // Hunt prey (see hunt.rs): plumpness-sized discs in species
    // color with a halo; fleeing prey burn brighter, winded dim,
    // and scent rings (H) circle each prey's sense radius. Same
    // model as screenshot.
    for prey in &game.hunt.prey {
        if !is_visible(f64::from(prey.point.x), f64::from(prey.point.y)) {
            continue;
        }
        let (r, g, b) = prey.species.color();
        let color = crate::render::Rgb::new(r, g, b);
        let cx = (f64::from(prey.point.x) + 0.5) * cell_size;
        let cy = (f64::from(prey.point.y) + 0.5) * cell_size;
        if game.hunt.markers {
            // Segmented ring (see sightline.rs): arcs the
            // prey cannot actually see fade to a ghost, so
            // the ring reads as real sight, not a circle
            // through walls. Same model as screenshot.
            ctx.set_stroke_style_str(&color.to_css());
            let radius = f64::from(prey.species.sense_radius_in_weather(
                game.shadow.sun().phase,
                game.shadow
                    .sun_at_cell(prey.point.x, prey.point.y),
                game.season.front.senses(game.season.intensity),
            ));
            for step in 0..48 {
                let start = f64::from(step) / 48.0 * std::f64::consts::TAU;
                let end =
                    f64::from(step + 1) / 48.0 * std::f64::consts::TAU;
                let mid = (start + end) / 2.0;
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "ring cells are clamped to the board"
                )]
                let ring_cell = crate::snake::Point {
                    x: u16::try_from(
                        (i32::from(prey.point.x)
                            + (mid.cos() * radius).round() as i32)
                            .clamp(0, i32::from(game.width) - 1),
                    )
                    .unwrap_or(prey.point.x),
                    y: u16::try_from(
                        (i32::from(prey.point.y)
                            + (mid.sin() * radius).round() as i32)
                            .clamp(0, i32::from(game.height) - 1),
                    )
                    .unwrap_or(prey.point.y),
                };
                ctx.set_global_alpha(
                    if game.can_see(prey.point, ring_cell) {
                        0.28
                    } else {
                        0.06
                    },
                );
                ctx.begin_path();
                let _ = ctx.arc(
                    cx,
                    cy,
                    cell_size * radius,
                    start,
                    end,
                );
                ctx.stroke();
            }
            ctx.set_global_alpha(1.0);
        }
        let mood = prey.mood();
        let alpha = match mood {
            crate::game::PreyMood::Fleeing => 1.0,
            crate::game::PreyMood::Winded => 0.55,
            _ => 0.9,
        };
        ctx.set_global_alpha(0.32 * alpha);
        ctx.set_fill_style_str(&color.to_css());
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.85, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(alpha);
        ctx.begin_path();
        let _ = ctx.arc(
            cx,
            cy,
            cell_size * f64::from(prey.plumpness()),
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
        // The eye dot is sight itself: an unaware prey
        // (sight blocked) has none. Same model as
        // screenshot.
        if !prey.sight_blocked {
            ctx.set_global_alpha(0.85);
            ctx.set_fill_style_str("#ffffff");
            ctx.begin_path();
            let _ = ctx.arc(
                cx,
                cy,
                cell_size * 0.11,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }
        ctx.set_global_alpha(1.0);
    }

    // Season sky (see season.rs): a translucent front tint over
    // the board plus deterministic precipitation marks on empty
    // cells, density by intensity; fog thickens with distance
    // from the head. Same model as screenshot.
    {
        let (r, g, b) = game.season.front.color();
        let tint = crate::render::Rgb::new(r, g, b);
        ctx.set_global_alpha(0.07);
        ctx.set_fill_style_str(&tint.to_css());
        ctx.fill_rect(
            cell_size,
            cell_size,
            f64::from(game.width.saturating_sub(2)) * cell_size,
            f64::from(game.height.saturating_sub(2)) * cell_size,
        );
        if game.season.front.precip_glyph().is_some() {
            ctx.set_fill_style_str(&tint.to_css());
            for y in 1..game.height.saturating_sub(1) {
                for x in 1..game.width.saturating_sub(1) {
                    if !game.season.precip_at(x, y, game.tick_counter)
                        || !is_visible(f64::from(x), f64::from(y))
                    {
                        continue;
                    }
                    let head = game.snake.head();
                    let dist = f64::from(x.abs_diff(head.x))
                        + f64::from(y.abs_diff(head.y));
                    let alpha = if game.season.front
                        == crate::game::Front::Fog
                    {
                        (0.12 + dist * 0.03).min(0.75)
                    } else {
                        0.4
                    };
                    ctx.set_global_alpha(alpha);
                    ctx.begin_path();
                    let _ = ctx.arc(
                        (f64::from(x) + 0.5) * cell_size,
                        (f64::from(y) + 0.5) * cell_size,
                        cell_size * 0.09,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.fill();
                }
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Remnant graves and shards (see remnant.rs): kind-sized discs
    // with halos, draining to ghost-grey as they fade; graves are
    // dull markers under everything. Same model as screenshot.
    for grave in &game.remnant.graves {
        if !is_visible(f64::from(grave.point.x), f64::from(grave.point.y)) {
            continue;
        }
        let cx = (f64::from(grave.point.x) + 0.5) * cell_size;
        let cy = (f64::from(grave.point.y) + 0.5) * cell_size;
        ctx.set_global_alpha(0.8);
        ctx.set_fill_style_str("#9696a5");
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.22, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(1.0);
    }
    for shard in &game.remnant.shards {
        if !is_visible(f64::from(shard.point.x), f64::from(shard.point.y)) {
            continue;
        }
        let (r, g, b) = shard.kind.color(shard.fade());
        let color = crate::render::Rgb::new(r, g, b);
        let cx = (f64::from(shard.point.x) + 0.5) * cell_size;
        let cy = (f64::from(shard.point.y) + 0.5) * cell_size;
        let (size, alpha) = match shard.kind {
            crate::game::RemnantKind::Heart => (0.44, 1.0),
            crate::game::RemnantKind::Soul => (0.32, 0.95),
            crate::game::RemnantKind::Echo => (0.22, 0.85),
        };
        ctx.set_global_alpha(0.32 * alpha);
        ctx.set_fill_style_str(&color.to_css());
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.85, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(alpha);
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * size, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(1.0);
    }

    // Coilcraft husk (see coilcraft.rs): pale hollow discs where the
    // shed body was, fading with its timer (same model as screenshot).
    for part in &game.coilcraft.husk {
        if !is_visible(f64::from(part.x), f64::from(part.y)) {
            continue;
        }
        let cx = (f64::from(part.x) + 0.5) * cell_size;
        let cy = (f64::from(part.y) + 0.5) * cell_size;
        ctx.set_global_alpha(0.45);
        ctx.set_fill_style_str("#aae0b4");
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, cell_size * 0.34, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_global_alpha(1.0);
    }

    // Draw fortress walls (Fortress mode)
    if game.mode == crate::game::GameMode::Fortress {
        ctx.set_fill_style_str("#555555");
        for wall in &game.fortress_walls {
            if wall.x < game.width
                && wall.y < game.height
                && is_visible(f64::from(wall.x), f64::from(wall.y))
            {
                ctx.fill_rect(
                    f64::from(wall.x) * cell_size,
                    f64::from(wall.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw pinball bumpers (Pinball mode)
    if game.mode == crate::game::GameMode::Pinball {
        ctx.set_fill_style_str("#FF00FF");
        for bumper in &game.pinball_bumpers {
            if bumper.x < game.width
                && bumper.y < game.height
                && is_visible(f64::from(bumper.x), f64::from(bumper.y))
            {
                ctx.fill_rect(
                    f64::from(bumper.x) * cell_size,
                    f64::from(bumper.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the beacon beam (Beacon mode): telegraphed next sweep in
    // dark yellow, the lit beam in gold, and the beacon itself in yellow
    if game.mode == crate::game::GameMode::Beacon {
        ctx.set_fill_style_str("#8B8B00");
        for p in &game.beacon_next_beam {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FFD700");
        for p in &game.beacon_beam {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        if let Some(b) = game.beacon {
            ctx.set_fill_style_str("#FFFF00");
            if b.x < game.width
                && b.y < game.height
                && is_visible(f64::from(b.x), f64::from(b.y))
            {
                ctx.fill_rect(
                    f64::from(b.x) * cell_size,
                    f64::from(b.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw one-way signs (One-Way Alley mode)
    if game.mode == crate::game::GameMode::OneWay {
        ctx.set_fill_style_str("#FFFFFF");
        for (p, _dir) in &game.oneway_signs {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the windmill (Windmill mode): red blades, yellow hub
    if game.mode == crate::game::GameMode::Windmill {
        ctx.set_fill_style_str("#FF0000");
        for cell in &game.windmill_blades {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }


    // Draw the roundabout ring (Roundabout mode)
    if game.mode == crate::game::GameMode::Roundabout {
        ctx.set_fill_style_str("#00FFFF");
        for p in &game.roundabout_ring {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the clockwork gears (Clockwork mode): goldenrod blades around a yellow hub
    if game.mode == crate::game::GameMode::Clockwork {
        ctx.set_fill_style_str("#DAA520");
        for p in &game.clockwork_blades {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        if let Some(pivot) = game.clockwork_pivot
            && pivot.x < game.width
            && pivot.y < game.height
            && is_visible(f64::from(pivot.x), f64::from(pivot.y))
        {
            ctx.set_fill_style_str("#FFFF00");
            ctx.fill_rect(
                f64::from(pivot.x) * cell_size,
                f64::from(pivot.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }


    // Draw pendulums (Pendulum mode): white pivot cell, red blade cells
    if game.mode == crate::game::GameMode::Pendulum {
        ctx.set_fill_style_str("#FFFFFF");
        for pd in &game.pendulums {
            if pd.pivot.x < game.width
                && pd.pivot.y < game.height
                && is_visible(f64::from(pd.pivot.x), f64::from(pd.pivot.y))
            {
                ctx.fill_rect(
                    f64::from(pd.pivot.x) * cell_size,
                    f64::from(pd.pivot.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FF0000");
        for cell in game.pendulum_blade_cells() {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw hive bees (Hive mode)
    if game.mode == crate::game::GameMode::Hive {
        ctx.set_fill_style_str("#FFFF00");
        for p in &game.hive_bees {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }


    // Draw the searchlight tower and its beam (Searchlight mode)
    if game.mode == crate::game::GameMode::Searchlight {
        if let Some(l) = game.searchlight {
            if l.x < game.width
                && l.y < game.height
                && is_visible(f64::from(l.x), f64::from(l.y))
            {
                ctx.set_fill_style_str(if game.searchlight_dazzle > 0 {
                    "#B8860B"
                } else {
                    "#FFFF00"
                });
                ctx.fill_rect(
                    f64::from(l.x) * cell_size,
                    f64::from(l.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        if game.searchlight_dazzle == 0 {
            ctx.set_fill_style_str("#FFFF00");
            for p in game.searchlight_beam_cells() {
                if p.x < game.width
                    && p.y < game.height
                    && is_visible(f64::from(p.x), f64::from(p.y))
                {
                    ctx.fill_rect(
                        f64::from(p.x) * cell_size,
                        f64::from(p.y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
        }
    }

    // Draw portcullis gates (Portcullis mode): dark-goldenrod while open,
    // yellow while telegraphing the closing, red once slammed shut
    if game.mode == crate::game::GameMode::Portcullis {
        let closed = game.portcullis_closed();
        let warning = game.portcullis_warning();
        ctx.set_fill_style_str(if closed {
            "#FF0000"
        } else if warning {
            "#FFFF00"
        } else {
            "#B8860B"
        });
        for p in &game.portcullis_gates {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }


    // Draw the tether anchor and leash frontier (Tether mode)
    if game.mode == crate::game::GameMode::Tether {
        let a = game.tether_anchor;
        if a.x < game.width && a.y < game.height && is_visible(f64::from(a.x), f64::from(a.y)) {
            ctx.set_fill_style_str("#FFD700");
            ctx.fill_rect(
                f64::from(a.x) * cell_size,
                f64::from(a.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
        ctx.set_fill_style_str("#555555");
        for x in 0..game.width {
            for y in 0..game.height {
                let d = x.abs_diff(a.x).saturating_add(y.abs_diff(a.y));
                if d == game.tether_length.saturating_add(1)
                    && is_visible(f64::from(x), f64::from(y))
                {
                    ctx.fill_rect(
                        f64::from(x) * cell_size,
                        f64::from(y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
        }
    }

    // Draw lock gates and pressure plates (Lockgate mode)
    if game.mode == crate::game::GameMode::Lockgate {
        for (p, open) in &game.lockgates {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.set_fill_style_str(if *open { "#00FF00" } else { "#FF0000" });
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FFFF00");
        for p in game.lockplates.keys() {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw Resonance pulse rings and blasts (Resonance mode)
    if game.mode == crate::game::GameMode::Resonance {
        ctx.set_fill_style_str("#FF0000"); // Red: blasting this tick
        for p in &game.resonance_blast {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#AAAA00"); // Dark yellow: telegraphed ring
        for (center, _) in &game.resonance_pulses {
            let r = i32::from(crate::game::Game::RESONANCE_RADIUS);
            let cx = i32::from(center.x);
            let cy = i32::from(center.y);
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let x = cx + dx;
                    let y = cy + dy;
                    if x >= 0
                        && x < i32::from(game.width)
                        && y >= 0
                        && y < i32::from(game.height)
                        && !game.resonance_blast.contains(&crate::snake::Point {
                            x: u16::try_from(x).unwrap_or(0),
                            y: u16::try_from(y).unwrap_or(0),
                        })
                    {
                        ctx.fill_rect(
                            f64::from(u16::try_from(x).unwrap_or(0)) * cell_size,
                            f64::from(u16::try_from(y).unwrap_or(0)) * cell_size,
                            cell_size,
                            cell_size,
                        );
                    }
                }
            }
        }
        ctx.set_fill_style_str("#FF00FF"); // Magenta: pulse centers
        for (center, _) in &game.resonance_pulses {
            if center.x < game.width
                && center.y < game.height
                && is_visible(f64::from(center.x), f64::from(center.y))
            {
                ctx.fill_rect(
                    f64::from(center.x) * cell_size,
                    f64::from(center.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the Lighthouse tower and its telegraph / beam ray (Lighthouse mode)
    if game.mode == crate::game::GameMode::Lighthouse {
        if let Some(t) = game.lighthouse_tower
            && t.x < game.width
            && t.y < game.height
            && is_visible(f64::from(t.x), f64::from(t.y))
        {
            ctx.set_fill_style_str("#FFFFFF");
            ctx.fill_rect(
                f64::from(t.x) * cell_size,
                f64::from(t.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
        if (game.lighthouse_warn_ticks > 0 || game.lighthouse_beam_ticks > 0)
            && !game.lighthouse_cells.is_empty()
        {
            let color = if game.lighthouse_beam_ticks > 0 {
                "#FF0000" // Red: active beam
            } else {
                "#FFFF00" // Yellow: telegraph
            };
            ctx.set_fill_style_str(color);
            for p in &game.lighthouse_cells {
                if p.x < game.width
                    && p.y < game.height
                    && is_visible(f64::from(p.x), f64::from(p.y))
                {
                    ctx.fill_rect(
                        f64::from(p.x) * cell_size,
                        f64::from(p.y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
        }
    }

    // Draw drawbridge plates and gates (Drawbridge mode)
    if game.mode == crate::game::GameMode::Drawbridge {
        ctx.set_fill_style_str("#FFFF00");
        for p in &game.drawbridge_plates {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        for p in &game.drawbridge_gates {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.set_fill_style_str(if game.drawbridge_open {
                    "#00FF00"
                } else {
                    "#FF0000"
                });
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw shockwave epicenter and rings (Shockwave mode)
    if game.mode == crate::game::GameMode::Shockwave {
        for (center, radius) in &game.shock_waves {
            let r = u16::try_from(*radius).unwrap_or(u16::MAX);
            let x_hi = center.x.saturating_add(r).min(game.width - 1);
            let y_hi = center.y.saturating_add(r).min(game.height - 1);
            for px in center.x.saturating_sub(r)..=x_hi {
                for py in center.y.saturating_sub(r)..=y_hi {
                    let dist = u32::from(px.abs_diff(center.x).max(py.abs_diff(center.y)));
                    if dist != *radius {
                        continue;
                    }
                    if px < game.width
                        && py < game.height
                        && is_visible(f64::from(px), f64::from(py))
                    {
                        ctx.set_fill_style_str("#8B7500");
                        ctx.fill_rect(
                            f64::from(px) * cell_size,
                            f64::from(py) * cell_size,
                            cell_size,
                            cell_size,
                        );
                    }
                }
            }
        }
        if let Some(epi) = game.shock_epicenter {
            if epi.x < game.width
                && epi.y < game.height
                && is_visible(f64::from(epi.x), f64::from(epi.y))
            {
                ctx.set_fill_style_str("#FFD700");
                ctx.fill_rect(
                    f64::from(epi.x) * cell_size,
                    f64::from(epi.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the moat and bridges (Moat mode)
    if game.mode == crate::game::GameMode::Moat {
        ctx.set_fill_style_str("#0000FF");
        for cell in &game.moat_cells {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#DAA520");
        for cell in &game.moat_bridges {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the Hourglass walls and the telegraphed next ring (Hourglass mode)
    if game.mode == crate::game::GameMode::Hourglass {
        ctx.set_fill_style_str("#8B0000"); // Dark red closed walls
        for p in &game.hourglass_walls {
            if p.x < game.width && p.y < game.height && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#B8860B"); // Dark goldenrod telegraphed next ring
        for p in game.hourglass_warning_cells() {
            if p.x < game.width && p.y < game.height && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw saw blades (Sawmill mode): red while spinning, dark-yellow while oiled
    if game.mode == crate::game::GameMode::Sawmill {
        ctx.set_fill_style_str(if game.saw_pause > 0 {
            "#8B8000"
        } else {
            "#FF0000"
        });
        for saw in &game.saw_blades {
            if saw.position.x < game.width
                && saw.position.y < game.height
                && is_visible(f64::from(saw.position.x), f64::from(saw.position.y))
            {
                ctx.fill_rect(
                    f64::from(saw.position.x) * cell_size,
                    f64::from(saw.position.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the creeping permafrost front (Permafrost mode)
    if game.mode == crate::game::GameMode::Permafrost {
        ctx.set_fill_style_str("#7FFFD4");
        for frost in &game.frost_tiles {
            if frost.x < game.width
                && frost.y < game.height
                && is_visible(f64::from(frost.x), f64::from(frost.y))
            {
                ctx.fill_rect(
                    f64::from(frost.x) * cell_size,
                    f64::from(frost.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw pressure plates and their telegraphed cross strikes (Pressure Plates mode)
    if game.mode == crate::game::GameMode::PressurePlates {
        ctx.set_fill_style_str("#FF0000");
        for plate in game.armed_plates.keys() {
            for x in 0..game.width {
                if x.abs_diff(plate.x) == 1 {
                    continue; // the plate's own neighborhood is never struck
                }
                if x < game.width
                    && plate.y < game.height
                    && is_visible(f64::from(x), f64::from(plate.y))
                {
                    ctx.fill_rect(
                        f64::from(x) * cell_size,
                        f64::from(plate.y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
            for y in 0..game.height {
                if y.abs_diff(plate.y) == 1 {
                    continue; // the plate's own neighborhood is never struck
                }
                if plate.x < game.width
                    && y < game.height
                    && is_visible(f64::from(plate.x), f64::from(y))
                {
                    ctx.fill_rect(
                        f64::from(plate.x) * cell_size,
                        f64::from(y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
        }
        for plate in &game.plate_tiles {
            if plate.x < game.width
                && plate.y < game.height
                && is_visible(f64::from(plate.x), f64::from(plate.y))
            {
                ctx.set_fill_style_str(if game.armed_plates.contains_key(plate) {
                    "#FF0000"
                } else {
                    "#B8860B"
                });
                ctx.fill_rect(
                    f64::from(plate.x) * cell_size,
                    f64::from(plate.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the tumbleweeds (Tumbleweed mode)
    if game.mode == crate::game::GameMode::Tumbleweed {
        ctx.set_fill_style_str("#8B4513");
        for p in game.tumbleweeds.keys() {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the hornet nest and hornets (Hornet Nest mode)
    if game.mode == crate::game::GameMode::HornetNest {
        if let Some(h) = game.hornet_hive
            && h.x < game.width
            && h.y < game.height
            && is_visible(f64::from(h.x), f64::from(h.y))
        {
            ctx.set_fill_style_str("#FF0000");
            ctx.fill_rect(
                f64::from(h.x) * cell_size,
                f64::from(h.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
        ctx.set_fill_style_str("#FFFF00");
        for p in &game.hornets {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the siren perch (Siren Song mode)
    if game.mode == crate::game::GameMode::Siren
        && let Some(s) = game.siren
        && s.x < game.width
        && s.y < game.height
        && is_visible(f64::from(s.x), f64::from(s.y))
    {
        ctx.set_fill_style_str("#FF00FF");
        ctx.fill_rect(
            f64::from(s.x) * cell_size,
            f64::from(s.y) * cell_size,
            cell_size,
            cell_size,
        );
    }

    // Draw the spider and its webs (Spider Web mode)
    if game.mode == crate::game::GameMode::SpiderWeb {
        if let Some(sp) = game.spider
            && sp.x < game.width
            && sp.y < game.height
            && is_visible(f64::from(sp.x), f64::from(sp.y))
        {
            ctx.set_fill_style_str("#FF00FF");
            ctx.fill_rect(
                f64::from(sp.x) * cell_size,
                f64::from(sp.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
        ctx.set_fill_style_str("#555555");
        for p in &game.web_tiles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the rat nest and rats (Rat Nest mode)
    if game.mode == crate::game::GameMode::RatNest {
        if let Some(n) = game.rat_nest
            && n.x < game.width
            && n.y < game.height
            && is_visible(f64::from(n.x), f64::from(n.y))
        {
            ctx.set_fill_style_str("#444444");
            ctx.fill_rect(
                f64::from(n.x) * cell_size,
                f64::from(n.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
        ctx.set_fill_style_str("#666666");
        for p in &game.rats {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the locust swarm (Locust Swarm mode)
    if game.mode == crate::game::GameMode::LocustSwarm {
        ctx.set_fill_style_str("#00FF00");
        for p in &game.locusts {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw booby traps (Booby Traps mode): yellow unarmed, red while armed
    if game.mode == crate::game::GameMode::BoobyTrap {
        for p in &game.booby_tiles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.set_fill_style_str(if game.booby_armed.contains_key(p) {
                    "#FF0000"
                } else {
                    "#FFFF00"
                });
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw flux coils (Flux mode): magenta while attracting, cyan while repelling
    if game.mode == crate::game::GameMode::Flux {
        ctx.set_fill_style_str(if game.flux_attract {
            "#FF00FF"
        } else {
            "#00FFFF"
        });
        for coil in &game.flux_coils {
            if coil.x < game.width
                && coil.y < game.height
                && is_visible(f64::from(coil.x), f64::from(coil.y))
            {
                ctx.fill_rect(
                    f64::from(coil.x) * cell_size,
                    f64::from(coil.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw cracked floor and pits (Decay mode)
    if game.mode == crate::game::GameMode::Decay {
        ctx.set_fill_style_str("#8B4513"); // Brown cracks
        for crack in game.decay_cracks.keys() {
            if crack.x < game.width
                && crack.y < game.height
                && is_visible(f64::from(crack.x), f64::from(crack.y))
            {
                ctx.fill_rect(
                    f64::from(crack.x) * cell_size,
                    f64::from(crack.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#404040"); // Dark pits
        for pit in &game.decay_pits {
            if pit.x < game.width
                && pit.y < game.height
                && is_visible(f64::from(pit.x), f64::from(pit.y))
            {
                ctx.fill_rect(
                    f64::from(pit.x) * cell_size,
                    f64::from(pit.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw launch pads (Trampoline mode)
    if game.mode == crate::game::GameMode::Trampoline {
        ctx.set_fill_style_str(if game.tramp_overcharge > 0 {
            "#FFFFFF"
        } else {
            "#FFFF00"
        });
        for pad in &game.tramp_pads {
            if pad.x < game.width
                && pad.y < game.height
                && is_visible(f64::from(pad.x), f64::from(pad.y))
            {
                ctx.fill_rect(
                    f64::from(pad.x) * cell_size,
                    f64::from(pad.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw magnetic dipoles (Dipole mode)
    if game.mode == crate::game::GameMode::Dipole {
        for (dipole, pol) in &game.dipole_poles {
            if dipole.x < game.width
                && dipole.y < game.height
                && is_visible(f64::from(dipole.x), f64::from(dipole.y))
            {
                ctx.set_fill_style_str(match pol {
                    crate::game::DipolePol::Attract => "#00FF00",
                    crate::game::DipolePol::Repel => "#FF0000",
                });
                ctx.fill_rect(
                    f64::from(dipole.x) * cell_size,
                    f64::from(dipole.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the crumbling floor (Erosion mode): imminent cells telegraphed in
    // dark yellow, open holes in dark grey (over the red obstacle cells)
    if game.mode == crate::game::GameMode::Erosion {
        ctx.set_fill_style_str("#8B8B00");
        for (p, t) in &game.erode_timers {
            if *t <= crate::game::Game::ERODE_WARN
                && p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#444444");
        for hole in &game.erode_holes {
            if hole.x < game.width
                && hole.y < game.height
                && is_visible(f64::from(hole.x), f64::from(hole.y))
            {
                ctx.fill_rect(
                    f64::from(hole.x) * cell_size,
                    f64::from(hole.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw magnetic poles (Polarity mode): red while attracting, blue while repelling
    if game.mode == crate::game::GameMode::Polarity {
        ctx.set_fill_style_str(if game.polarity_attract {
            "#FF0000"
        } else {
            "#0000FF"
        });
        for pole in &game.polarity_poles {
            if pole.x < game.width
                && pole.y < game.height
                && is_visible(f64::from(pole.x), f64::from(pole.y))
            {
                ctx.fill_rect(
                    f64::from(pole.x) * cell_size,
                    f64::from(pole.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw blink pads (Blink mode)
    if game.mode == crate::game::GameMode::Blink {
        ctx.set_fill_style_str(if game.blink_overcharge > 0 {
            "#FFFFFF"
        } else {
            "#00FFFF"
        });
        for pad in &game.blink_pads {
            if pad.x < game.width
                && pad.y < game.height
                && is_visible(f64::from(pad.x), f64::from(pad.y))
            {
                ctx.fill_rect(
                    f64::from(pad.x) * cell_size,
                    f64::from(pad.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the wind compass arrow in the top-right corner (Gale mode)
    if game.mode == crate::game::GameMode::Gale {
        let arrow = match game.gale_dir {
            crate::snake::Direction::Up => "^",
            crate::snake::Direction::Down => "v",
            crate::snake::Direction::Left => "<",
            crate::snake::Direction::Right => ">",
        };
        ctx.set_fill_style_str(if game.gale_braces > 0 {
            "#FFFFFF"
        } else {
            "#008B8B"
        });
        ctx.set_font("14px 'Courier New', Courier, monospace");
        let cx = f64::from(game.width.saturating_sub(2)) * cell_size + 3.0;
        let cy = 1.0 * cell_size + cell_size - 3.0;
        let _ = ctx.fill_text(arrow, cx, cy);
    }

    // Draw cracked floor (Crumble mode)
    if game.mode == crate::game::GameMode::Crumble {
        ctx.set_fill_style_str("#CD853F"); // Peru
        for crack in &game.crumble_tiles {
            if crack.x < game.width
                && crack.y < game.height
                && is_visible(f64::from(crack.x), f64::from(crack.y))
            {
                ctx.fill_rect(
                    f64::from(crack.x) * cell_size,
                    f64::from(crack.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw loose-tar warnings and tar pits (Tar Pit mode)
    if game.mode == crate::game::GameMode::TarPit {
        ctx.set_fill_style_str("#FFFF00"); // Yellow loose-tar warnings
        for warn in &game.tar_warnings {
            if warn.x < game.width
                && warn.y < game.height
                && is_visible(f64::from(warn.x), f64::from(warn.y))
            {
                ctx.fill_rect(
                    f64::from(warn.x) * cell_size,
                    f64::from(warn.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B5A2B"); // Brown tar pits
        for cell in &game.tar_pits {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw quicksand patches (Quicksand mode)
    if game.mode == crate::game::GameMode::Quicksand {
        ctx.set_fill_style_str("#8B5A2B"); // Brown bog
        for cell in &game.quicksand {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw magnet poles (Magnet mode): attract poles cyan, repel poles red
    if game.mode == crate::game::GameMode::Magnet {
        for (pole, attract) in &game.magnet_poles {
            if pole.x < game.width
                && pole.y < game.height
                && is_visible(f64::from(pole.x), f64::from(pole.y))
            {
                ctx.set_fill_style_str(if *attract { "#00FFFF" } else { "#FF0000" });
                ctx.fill_rect(
                    f64::from(pole.x) * cell_size,
                    f64::from(pole.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw elevator shaft ends (Elevator mode): cyan, dark cyan while the
    // shaft is recharging, white while overcharged
    if game.mode == crate::game::GameMode::Elevator {
        for (idx, (a, b)) in game.elev_shafts.iter().enumerate() {
            let style = if game.elev_overcharge > 0 {
                "#FFFFFF"
            } else if game.elev_cooldowns.get(idx).copied().unwrap_or(0) > 0 {
                "#0E6E6E"
            } else {
                "#00FFFF"
            };
            ctx.set_fill_style_str(style);
            for end in [a, b] {
                if end.x < game.width
                    && end.y < game.height
                    && is_visible(f64::from(end.x), f64::from(end.y))
                {
                    ctx.fill_rect(
                        f64::from(end.x) * cell_size,
                        f64::from(end.y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
        }
    }

    // Draw mire cracks and pools (Mire mode)
    if game.mode == crate::game::GameMode::Mire {
        ctx.set_fill_style_str("#6B4F1D"); // Dark brown cracks
        for crack in &game.mire_warnings {
            if crack.x < game.width
                && crack.y < game.height
                && is_visible(f64::from(crack.x), f64::from(crack.y))
            {
                ctx.fill_rect(
                    f64::from(crack.x) * cell_size,
                    f64::from(crack.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B5A2B"); // Brown pools
        for pool in game.mire_cells.keys() {
            if pool.x < game.width
                && pool.y < game.height
                && is_visible(f64::from(pool.x), f64::from(pool.y))
            {
                ctx.fill_rect(
                    f64::from(pool.x) * cell_size,
                    f64::from(pool.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw cracked floor and pits (Faultline mode)
    if game.mode == crate::game::GameMode::Faultline {
        ctx.set_fill_style_str("#8B4513"); // Saddle-brown cracks
        for crack in game.fault_tiles.keys() {
            if crack.x < game.width
                && crack.y < game.height
                && is_visible(f64::from(crack.x), f64::from(crack.y))
            {
                ctx.fill_rect(
                    f64::from(crack.x) * cell_size,
                    f64::from(crack.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#4169E1"); // Royal-blue pits
        for pit in &game.fault_pits {
            if pit.x < game.width
                && pit.y < game.height
                && is_visible(f64::from(pit.x), f64::from(pit.y))
            {
                ctx.fill_rect(
                    f64::from(pit.x) * cell_size,
                    f64::from(pit.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw tar pools (Tar Pit mode)
    if game.mode == crate::game::GameMode::Sludge {
        ctx.set_fill_style_str("#2F4F4F"); // Dark slate gray sludge
        for t in &game.sludge_tiles {
            if t.x < game.width
                && t.y < game.height
                && is_visible(f64::from(t.x), f64::from(t.y))
            {
                ctx.fill_rect(
                    f64::from(t.x) * cell_size,
                    f64::from(t.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw magnet poles (Induction mode): north pole red, south pole cyan,
    // both white while the shield is up
    if game.mode == crate::game::GameMode::Induction {
        for (i, pole) in game.induction_poles.iter().enumerate() {
            ctx.set_fill_style_str(if game.induction_shield > 0 {
                "#FFFFFF"
            } else if i % 2 == 0 {
                "#FF0000"
            } else {
                "#00FFFF"
            });
            if pole.x < game.width
                && pole.y < game.height
                && is_visible(f64::from(pole.x), f64::from(pole.y))
            {
                ctx.fill_rect(
                    f64::from(pole.x) * cell_size,
                    f64::from(pole.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw blight (Blight mode)
    if game.mode == crate::game::GameMode::Blight {
        ctx.set_fill_style_str("#9370DB"); // Medium purple blight
        for cell in &game.blight_tiles {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the smog cloud (Smog mode)
    if game.mode == crate::game::GameMode::Smog {
        ctx.set_fill_style_str("#2E8B57"); // Sea green smog
        for cell in &game.smog_cells {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw vault doors and keys (Vault mode)
    if game.mode == crate::game::GameMode::Vault {
        ctx.set_fill_style_str("#DAA520"); // Goldenrod sealed doors
        for cell in &game.vault_doors {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FFD700"); // Gold keys
        for cell in &game.vault_keys {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw rolling boulders (Avalanche mode)
    if game.mode == crate::game::GameMode::Avalanche {
        ctx.set_fill_style_str("#DAA520"); // Goldenrod boulders
        for boulder in &game.boulders {
            if boulder.position.x < game.width
                && boulder.position.y < game.height
                && is_visible(f64::from(boulder.position.x), f64::from(boulder.position.y))
            {
                ctx.fill_rect(
                    f64::from(boulder.position.x) * cell_size,
                    f64::from(boulder.position.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the steamroller wall line (Steamroller mode)
    if game.mode == crate::game::GameMode::Steamroller {
        ctx.set_fill_style_str("#8B0000");
        for cell in &game.press_cells {
            if cell.x < game.width
                && cell.y < game.height
                && is_visible(f64::from(cell.x), f64::from(cell.y))
            {
                ctx.fill_rect(
                    f64::from(cell.x) * cell_size,
                    f64::from(cell.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw electromagnets (Electro mode): cyan while attracting, red while
    // repelling, grey while grounded
    if game.mode == crate::game::GameMode::Electro {
        for magnet in &game.electro_magnets {
            if magnet.x < game.width
                && magnet.y < game.height
                && is_visible(f64::from(magnet.x), f64::from(magnet.y))
            {
                ctx.set_fill_style_str(if game.electro_grounded.contains_key(magnet) {
                    "#555555"
                } else if game.electro_attract {
                    "#00FFFF"
                } else {
                    "#FF0000"
                });
                ctx.fill_rect(
                    f64::from(magnet.x) * cell_size,
                    f64::from(magnet.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw geyser jets and vents (Geyser mode)
    if game.mode == crate::game::GameMode::Geyser {
        ctx.set_fill_style_str("#00FFFF"); // Cyan steam jets
        for jet in game.geyser_jets.keys() {
            if !game.geyser_vents.contains(jet)
                && jet.x < game.width
                && jet.y < game.height
                && is_visible(f64::from(jet.x), f64::from(jet.y))
            {
                ctx.fill_rect(
                    f64::from(jet.x) * cell_size,
                    f64::from(jet.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#008B8B"); // Dark cyan vents
        for vent in &game.geyser_vents {
            if vent.x < game.width
                && vent.y < game.height
                && is_visible(f64::from(vent.x), f64::from(vent.y))
            {
                ctx.fill_rect(
                    f64::from(vent.x) * cell_size,
                    f64::from(vent.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw thorn briars (Thornfield mode)
    if game.mode == crate::game::GameMode::Thornfield {
        ctx.set_fill_style_str("#228B22"); // Forest green
        for thorn in &game.thorn_tiles {
            if thorn.x < game.width
                && thorn.y < game.height
                && is_visible(f64::from(thorn.x), f64::from(thorn.y))
            {
                ctx.fill_rect(
                    f64::from(thorn.x) * cell_size,
                    f64::from(thorn.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw standing dominoes (Domino mode)
    if game.mode == crate::game::GameMode::Domino {
        ctx.set_fill_style_str("#DAA520"); // Goldenrod
        for domino in &game.domino_tiles {
            if domino.x < game.width
                && domino.y < game.height
                && is_visible(f64::from(domino.x), f64::from(domino.y))
            {
                ctx.fill_rect(
                    f64::from(domino.x) * cell_size,
                    f64::from(domino.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw sinkhole warnings and pits (Sinkhole mode)
    if game.mode == crate::game::GameMode::Sinkhole {
        ctx.set_fill_style_str("#FFFF00"); // Yellow bubbling warnings
        for bubble in &game.sinkhole_warnings {
            if bubble.x < game.width
                && bubble.y < game.height
                && is_visible(f64::from(bubble.x), f64::from(bubble.y))
            {
                ctx.fill_rect(
                    f64::from(bubble.x) * cell_size,
                    f64::from(bubble.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#404040"); // Dark grey pits
        for hole in &game.sinkholes {
            if hole.x < game.width
                && hole.y < game.height
                && is_visible(f64::from(hole.x), f64::from(hole.y))
            {
                ctx.fill_rect(
                    f64::from(hole.x) * cell_size,
                    f64::from(hole.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw cascade squall warnings and flood water (Cascade mode)
    if game.mode == crate::game::GameMode::Cascade {
        ctx.set_fill_style_str("#00BFFF"); // Deep sky blue squall warnings
        for squall in &game.cascade_warnings {
            if squall.x < game.width
                && squall.y < game.height
                && is_visible(f64::from(squall.x), f64::from(squall.y))
            {
                ctx.fill_rect(
                    f64::from(squall.x) * cell_size,
                    f64::from(squall.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#1E3FDB"); // Blue flood water
        for water in game.cascade_water.keys() {
            if water.x < game.width
                && water.y < game.height
                && is_visible(f64::from(water.x), f64::from(water.y))
            {
                ctx.fill_rect(
                    f64::from(water.x) * cell_size,
                    f64::from(water.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw crusher telegraph lines and closed walls (Crusher mode)
    if game.mode == crate::game::GameMode::Crusher {
        ctx.set_fill_style_str("#B8860B"); // Dark goldenrod telegraph lines
        for warn in &game.crusher_warnings {
            if warn.x < game.width
                && warn.y < game.height
                && is_visible(f64::from(warn.x), f64::from(warn.y))
            {
                ctx.fill_rect(
                    f64::from(warn.x) * cell_size,
                    f64::from(warn.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B0000"); // Dark red closed walls
        for wall in &game.crusher_walls {
            if wall.x < game.width
                && wall.y < game.height
                && is_visible(f64::from(wall.x), f64::from(wall.y))
            {
                ctx.fill_rect(
                    f64::from(wall.x) * cell_size,
                    f64::from(wall.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw hailstorm telegraphs and landed hailstones (Hailstorm mode)
    if game.mode == crate::game::GameMode::Hailstorm {
        ctx.set_fill_style_str("#FFD700"); // Gold hail telegraphs
        for target in &game.hail_warnings {
            if target.x < game.width
                && target.y < game.height
                && is_visible(f64::from(target.x), f64::from(target.y))
            {
                ctx.fill_rect(
                    f64::from(target.x) * cell_size,
                    f64::from(target.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FFFFFF"); // White hailstones
        for hail in game.hail_tiles.keys() {
            if hail.x < game.width
                && hail.y < game.height
                && is_visible(f64::from(hail.x), f64::from(hail.y))
            {
                ctx.fill_rect(
                    f64::from(hail.x) * cell_size,
                    f64::from(hail.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw cascade squall warnings and flood water (Cascade mode)
    if game.mode == crate::game::GameMode::Cascade {
        ctx.set_fill_style_str("#00BFFF"); // Deep sky blue squall warnings
        for squall in &game.cascade_warnings {
            if squall.x < game.width
                && squall.y < game.height
                && is_visible(f64::from(squall.x), f64::from(squall.y))
            {
                ctx.fill_rect(
                    f64::from(squall.x) * cell_size,
                    f64::from(squall.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#1E3FDB"); // Blue flood water
        for water in game.cascade_water.keys() {
            if water.x < game.width
                && water.y < game.height
                && is_visible(f64::from(water.x), f64::from(water.y))
            {
                ctx.fill_rect(
                    f64::from(water.x) * cell_size,
                    f64::from(water.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw crusher telegraph lines and closed walls (Crusher mode)
    if game.mode == crate::game::GameMode::Crusher {
        ctx.set_fill_style_str("#B8860B"); // Dark goldenrod telegraph lines
        for warn in &game.crusher_warnings {
            if warn.x < game.width
                && warn.y < game.height
                && is_visible(f64::from(warn.x), f64::from(warn.y))
            {
                ctx.fill_rect(
                    f64::from(warn.x) * cell_size,
                    f64::from(warn.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B0000"); // Dark red closed walls
        for wall in &game.crusher_walls {
            if wall.x < game.width
                && wall.y < game.height
                && is_visible(f64::from(wall.x), f64::from(wall.y))
            {
                ctx.fill_rect(
                    f64::from(wall.x) * cell_size,
                    f64::from(wall.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw hailstorm telegraphs and landed hailstones (Hailstorm mode)
    if game.mode == crate::game::GameMode::Hailstorm {
        ctx.set_fill_style_str("#FFD700"); // Gold hail telegraphs
        for target in &game.hail_warnings {
            if target.x < game.width
                && target.y < game.height
                && is_visible(f64::from(target.x), f64::from(target.y))
            {
                ctx.fill_rect(
                    f64::from(target.x) * cell_size,
                    f64::from(target.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FFFFFF"); // White hailstones
        for hail in game.hail_tiles.keys() {
            if hail.x < game.width
                && hail.y < game.height
                && is_visible(f64::from(hail.x), f64::from(hail.y))
            {
                ctx.fill_rect(
                    f64::from(hail.x) * cell_size,
                    f64::from(hail.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw illusory mirage food (Mirage mode)
    if game.mode == crate::game::GameMode::Mirage {
        ctx.set_fill_style_str("#DA70D6"); // Orchid mirages
        for mirage in game.mirage_foods.keys() {
            if mirage.x < game.width
                && mirage.y < game.height
                && is_visible(f64::from(mirage.x), f64::from(mirage.y))
            {
                ctx.fill_rect(
                    f64::from(mirage.x) * cell_size,
                    f64::from(mirage.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw spike pit warnings, spikes, and vents (Spike Pit mode)
    if game.mode == crate::game::GameMode::SpikePit {
        ctx.set_fill_style_str("#FFFF00"); // Yellow cracked warnings
        for crack in &game.spike_warnings {
            if crack.x < game.width
                && crack.y < game.height
                && is_visible(f64::from(crack.x), f64::from(crack.y))
            {
                ctx.fill_rect(
                    f64::from(crack.x) * cell_size,
                    f64::from(crack.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FF0000"); // Red spikes
        for spike in game.spike_tiles.keys() {
            if spike.x < game.width
                && spike.y < game.height
                && is_visible(f64::from(spike.x), f64::from(spike.y))
            {
                ctx.fill_rect(
                    f64::from(spike.x) * cell_size,
                    f64::from(spike.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B0000"); // DarkRed vents
        for vent in &game.spike_vents {
            if vent.x < game.width
                && vent.y < game.height
                && is_visible(f64::from(vent.x), f64::from(vent.y))
            {
                ctx.fill_rect(
                    f64::from(vent.x) * cell_size,
                    f64::from(vent.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw phase gates (Phase Shift mode): solid gates purple, ghosted gates dark purple
    if game.mode == crate::game::GameMode::PhaseShift {
        ctx.set_fill_style_str(if game.phase_solid {
            "#CC00CC"
        } else {
            "#3A003A"
        });
        for gate in &game.phase_gates {
            if gate.x < game.width
                && gate.y < game.height
                && is_visible(f64::from(gate.x), f64::from(gate.y))
            {
                ctx.fill_rect(
                    f64::from(gate.x) * cell_size,
                    f64::from(gate.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw sand drifts (Sandstorm mode)
    if game.mode == crate::game::GameMode::Sandstorm {
        ctx.set_fill_style_str("#D2B48C"); // Tan
        for sand in &game.sand_tiles {
            if sand.x < game.width
                && sand.y < game.height
                && is_visible(f64::from(sand.x), f64::from(sand.y))
            {
                ctx.fill_rect(
                    f64::from(sand.x) * cell_size,
                    f64::from(sand.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw acid puddles (Acid Rain mode)
    if game.mode == crate::game::GameMode::AcidRain {
        ctx.set_fill_style_str("#00FF00"); // Green
        for puddle in &game.acid_puddles {
            if puddle.x < game.width
                && puddle.y < game.height
                && is_visible(f64::from(puddle.x), f64::from(puddle.y))
            {
                ctx.fill_rect(
                    f64::from(puddle.x) * cell_size,
                    f64::from(puddle.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw ice patches (Ice Rink mode)
    if game.mode == crate::game::GameMode::IceRink {
        ctx.set_fill_style_str("#ADD8E6"); // Light blue
        for ice in &game.ice_tiles {
            if ice.x < game.width
                && ice.y < game.height
                && is_visible(f64::from(ice.x), f64::from(ice.y))
            {
                ctx.fill_rect(
                    f64::from(ice.x) * cell_size,
                    f64::from(ice.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the bomb on the carrier's head (Bomb Tag mode)
    if game.mode == crate::game::GameMode::BombTag
        && let Some(carrier) = game.bomb_carrier
    {
        let head = if carrier == 1 {
            game.snake.head()
        } else if carrier == 2 {
            game
                .player2
                .as_ref()
                .map_or_else(|| game.snake.head(), crate::snake::Snake::head)
        } else {
            game
                .bots
                .get(usize::from(carrier.saturating_sub(3)))
                .map_or_else(|| game.snake.head(), crate::snake::Snake::head)
        };
        if head.x < game.width
            && head.y < game.height
            && is_visible(f64::from(head.x), f64::from(head.y))
        {
            ctx.set_fill_style_str("#FF0000"); // Red
            ctx.fill_rect(
                f64::from(head.x) * cell_size,
                f64::from(head.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }


    // Draw the contagion on infected heads (Infection mode)
    if game.mode == crate::game::GameMode::Infection {
        for id in &game.infected_ids {
            let head = if *id == 1 {
                game.snake.head()
            } else if *id == 2 {
                game
                    .player2
                    .as_ref()
                    .map_or_else(|| game.snake.head(), crate::snake::Snake::head)
            } else {
                game
                    .bots
                    .get(usize::from(id.saturating_sub(3)))
                    .map_or_else(|| game.snake.head(), crate::snake::Snake::head)
            };
            if head.x < game.width
                && head.y < game.height
                && is_visible(f64::from(head.x), f64::from(head.y))
            {
                ctx.set_fill_style_str("#00FF00"); // Green
                ctx.fill_rect(
                    f64::from(head.x) * cell_size,
                    f64::from(head.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the tsunami warning edge / wave front (Tsunami mode)
    if game.mode == crate::game::GameMode::Tsunami {
        let line_cells = |line: i32| -> Vec<(f64, f64)> {
            let mut cells = Vec::new();
            let l = f64::from(u16::try_from(line).unwrap_or(0));
            match game.tsunami_edge {
                0 => {
                    for x in 0..game.width {
                        cells.push((f64::from(x), l));
                    }
                },
                1 => {
                    for x in 0..game.width {
                        cells.push((f64::from(x), f64::from(game.height.saturating_sub(1)) - l));
                    }
                },
                2 => {
                    for y in 0..game.height {
                        cells.push((l, f64::from(y)));
                    }
                },
                _ => {
                    for y in 0..game.height {
                        cells.push((f64::from(game.width.saturating_sub(1)) - l, f64::from(y)));
                    }
                },
            }
            cells
        };
        let draw_cells = |cells: Vec<(f64, f64)>, color: &str| {
            ctx.set_fill_style_str(color);
            for (x, y) in cells {
                if x >= 0.0
                    && y >= 0.0
                    && x < f64::from(game.width)
                    && y < f64::from(game.height)
                    && is_visible(x, y)
                {
                    ctx.fill_rect(x * cell_size, y * cell_size, cell_size, cell_size);
                }
            }
        };
        if game.tsunami_warning > 0 {
            draw_cells(line_cells(0), "#00FFFF"); // Cyan warning edge
        }
        if game.tsunami_front >= 0 {
            draw_cells(line_cells(game.tsunami_front), "#0000FF"); // Blue wave front
        }
    }

    // Draw snow drifts (Blizzard mode)
    if game.mode == crate::game::GameMode::Blizzard {
        ctx.set_fill_style_str("#FFFFFF");
        for snow in &game.snow_tiles {
            if snow.x < game.width
                && snow.y < game.height
                && is_visible(f64::from(snow.x), f64::from(snow.y))
            {
                ctx.fill_rect(
                    f64::from(snow.x) * cell_size,
                    f64::from(snow.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw lava flows and volcano vents (Volcano mode)
    if game.mode == crate::game::GameMode::Volcano {
        ctx.set_fill_style_str("#FF4500");
        for lava in &game.lava_tiles {
            if lava.x < game.width
                && lava.y < game.height
                && is_visible(f64::from(lava.x), f64::from(lava.y))
            {
                ctx.fill_rect(
                    f64::from(lava.x) * cell_size,
                    f64::from(lava.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B0000");
        for vent in &game.volcano_vents {
            if vent.x < game.width
                && vent.y < game.height
                && is_visible(f64::from(vent.x), f64::from(vent.y))
            {
                ctx.fill_rect(
                    f64::from(vent.x) * cell_size,
                    f64::from(vent.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw burning ground and blaze sources (Firestorm mode)
    if game.mode == crate::game::GameMode::Firestorm {
        ctx.set_fill_style_str("#FFA500"); // Orange blazes
        for blaze in game.blaze_tiles.keys() {
            if blaze.x < game.width
                && blaze.y < game.height
                && is_visible(f64::from(blaze.x), f64::from(blaze.y))
            {
                ctx.fill_rect(
                    f64::from(blaze.x) * cell_size,
                    f64::from(blaze.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#8B0000"); // DarkRed blaze sources
        for source in &game.blaze_sources {
            if source.x < game.width
                && source.y < game.height
                && is_visible(f64::from(source.x), f64::from(source.y))
            {
                ctx.fill_rect(
                    f64::from(source.x) * cell_size,
                    f64::from(source.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw burning cells and ash (Wildfire mode; in Comet mode the burning
    // cells are the comets' trails)
    if matches!(
        game.mode,
        crate::game::GameMode::Wildfire | crate::game::GameMode::Comet
    ) {
        ctx.set_fill_style_str("#FF0000"); // Red
        for fire in &game.fire_tiles {
            if fire.x < game.width
                && fire.y < game.height
                && is_visible(f64::from(fire.x), f64::from(fire.y))
            {
                ctx.fill_rect(
                    f64::from(fire.x) * cell_size,
                    f64::from(fire.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#404040"); // Dark grey ash
        for ash in &game.ash_tiles {
            if ash.x < game.width
                && ash.y < game.height
                && is_visible(f64::from(ash.x), f64::from(ash.y))
            {
                ctx.fill_rect(
                    f64::from(ash.x) * cell_size,
                    f64::from(ash.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }


    // Draw inferno flames and hotspots (Inferno mode)
    if game.mode == crate::game::GameMode::Inferno {
        ctx.set_fill_style_str("#FF8C00"); // DarkOrange
        for fire in &game.inferno_tiles {
            if fire.x < game.width
                && fire.y < game.height
                && is_visible(f64::from(fire.x), f64::from(fire.y))
            {
                ctx.fill_rect(
                    f64::from(fire.x) * cell_size,
                    f64::from(fire.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FF0000"); // Red
        for hotspot in &game.inferno_hotspots {
            if hotspot.x < game.width
                && hotspot.y < game.height
                && is_visible(f64::from(hotspot.x), f64::from(hotspot.y))
            {
                ctx.fill_rect(
                    f64::from(hotspot.x) * cell_size,
                    f64::from(hotspot.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw rubble piles (Earthquake mode)
    if game.mode == crate::game::GameMode::Earthquake {
        ctx.set_fill_style_str("#8B4513"); // SaddleBrown
        for rubble in &game.rubble_tiles {
            if rubble.x < game.width
                && rubble.y < game.height
                && is_visible(f64::from(rubble.x), f64::from(rubble.y))
            {
                ctx.fill_rect(
                    f64::from(rubble.x) * cell_size,
                    f64::from(rubble.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw seismic rubble piles (Seismic mode)
    if game.mode == crate::game::GameMode::Seismic {
        ctx.set_fill_style_str("#696969");
        for rubble in &game.seismic_rubble {
            if rubble.x < game.width
                && rubble.y < game.height
                && is_visible(f64::from(rubble.x), f64::from(rubble.y))
            {
                ctx.fill_rect(
                    f64::from(rubble.x) * cell_size,
                    f64::from(rubble.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw Turrets
    ctx.set_fill_style_str("#008B8B"); // DarkCyan
    for turret in &game.turrets {
        if turret.position.x < game.width
            && turret.position.y < game.height
            && is_visible(f64::from(turret.position.x), f64::from(turret.position.y))
        {
            ctx.fill_rect(
                f64::from(turret.position.x) * cell_size,
                f64::from(turret.position.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw Mines
    ctx.set_fill_style_str("#FFA500");
    for mine in &game.mines {
        if mine.x < game.width
            && mine.y < game.height
            && is_visible(f64::from(mine.x), f64::from(mine.y))
        {
            ctx.fill_rect(
                f64::from(mine.x) * cell_size,
                f64::from(mine.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw Meteors
    ctx.set_fill_style_str("#FF8C00"); // DarkOrange
    for meteor in &game.meteors {
        if meteor.position.x < game.width
            && meteor.position.y < game.height
            && is_visible(f64::from(meteor.position.x), f64::from(meteor.position.y))
        {
            ctx.fill_rect(
                f64::from(meteor.position.x) * cell_size,
                f64::from(meteor.position.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw Comet heads (Comet mode): a gold head over its red burning trail
    ctx.set_fill_style_str("#FFD700"); // Gold
    for comet in &game.comets {
        if comet.position.x < game.width
            && comet.position.y < game.height
            && is_visible(f64::from(comet.position.x), f64::from(comet.position.y))
        {
            ctx.fill_rect(
                f64::from(comet.position.x) * cell_size,
                f64::from(comet.position.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw rolling rocks (Landslide mode)
    if game.mode == crate::game::GameMode::Landslide {
        ctx.set_fill_style_str("#FFFFFF"); // White
        for rock in &game.rocks {
            if rock.position.x < game.width
                && rock.position.y < game.height
                && is_visible(f64::from(rock.position.x), f64::from(rock.position.y))
            {
                ctx.fill_rect(
                    f64::from(rock.position.x) * cell_size,
                    f64::from(rock.position.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw Goblin
    if let Some(goblin) = game.goblin {
        ctx.set_fill_style_str("#FFD700"); // Gold
        if goblin.position.x < game.width
            && goblin.position.y < game.height
            && is_visible(f64::from(goblin.position.x), f64::from(goblin.position.y))
        {
            ctx.fill_rect(
                f64::from(goblin.position.x) * cell_size,
                f64::from(goblin.position.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw Black Hole (dark magenta while it stalks the board in Singularity mode)
    if let Some(bh) = game.black_hole {
        if game.mode == crate::game::GameMode::Singularity {
            ctx.set_fill_style_str("#8B008B"); // DarkMagenta
        } else {
            ctx.set_fill_style_str("#1A1A1A"); // DarkGrey/Blackish
        }
        if bh.x < game.width && bh.y < game.height {
            ctx.fill_rect(
                f64::from(bh.x) * cell_size,
                f64::from(bh.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw lockdown sectors (Lockdown mode)
    if game.mode == crate::game::GameMode::Lockdown {
        ctx.set_fill_style_str("#FFAA00");
        for p in game.lockdown_warnings.keys() {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#FF0000");
        for p in game.lockdown_sealed.keys() {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the overgrown vines and telegraphed sprouts (Greenhouse mode)
    if game.mode == crate::game::GameMode::Greenhouse {
        ctx.set_fill_style_str("#FFAA00");
        for p in &game.vine_sprouts {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#00AA00");
        for p in &game.vine_cells {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw overgrowth vines (Overgrowth mode)
    if game.mode == crate::game::GameMode::Overgrowth {
        ctx.set_fill_style_str("#228B22"); // Forest green
        for p in &game.vine_tiles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#006400"); // Dark green
        for p in &game.overgrowth_seeds {
            if p.x < game.width
                && p.y < game.height
                && !game.vine_tiles.contains(p)
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw knights and their telegraphed landing cells (Knightfall mode)
    if game.mode == crate::game::GameMode::Knightfall {
        ctx.set_fill_style_str("#FF4500"); // Orange-red landing warning
        for target in game.knight_targets.iter().flatten() {
            if target.x < game.width
                && target.y < game.height
                && is_visible(f64::from(target.x), f64::from(target.y))
            {
                ctx.fill_rect(
                    f64::from(target.x) * cell_size,
                    f64::from(target.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str("#C0C0C0"); // Silver knight
        for p in &game.knights {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw the telegraphed crossing lane and the train (Express Train mode)
    if game.mode == crate::game::GameMode::ExpressTrain {
        ctx.set_fill_style_str("#FFD700"); // Gold crossing warning
        for p in &game.train_warning {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        for (i, p) in game.train_cars.iter().enumerate() {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                if i == 0 {
                    ctx.set_fill_style_str("#FF0000"); // Red locomotive
                } else {
                    ctx.set_fill_style_str("#8B0000"); // Dark-red cars
                }
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw Roombas (Roomba Rampage mode): teal cells, grey while jammed
    if game.mode == crate::game::GameMode::Roomba {
        ctx.set_fill_style_str(if game.roomba_jammed > 0 {
            "#808080"
        } else {
            "#008080"
        });
        for p in &game.roombas {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw mown stripes and mowers (Lawnmower Mayhem mode): light-green
    // stripes, red mowers, grey while stalled
    if game.mode == crate::game::GameMode::Lawnmower {
        ctx.set_fill_style_str("#66BB6A");
        for p in &game.mower_stripes {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.mower_stalled > 0 {
            "#808080"
        } else {
            "#D32F2F"
        });
        for p in &game.mowers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }


    // Draw crates and forklifts (Forklift Frenzy mode): brown crates,
    // amber forklifts, grey while halted
    if game.mode == crate::game::GameMode::Forklift {
        ctx.set_fill_style_str("#8D6E63");
        for p in &game.forklift_crates {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.forklift_halted > 0 {
            "#808080"
        } else {
            "#FFB300"
        });
        for p in &game.forklifts {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw snow piles and zambonis (Zamboni Zen mode): pale snow piles,
    // cyan zambonis, grey while paused
    if game.mode == crate::game::GameMode::Zamboni {
        ctx.set_fill_style_str("#E0F7FA");
        for p in &game.zamboni_snow {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.zamboni_paused > 0 {
            "#808080"
        } else {
            "#00ACC1"
        });
        for p in &game.zambonis {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw hay bales and harvesters (Harvester Havoc mode): golden hay bales,
    // green harvesters, grey while paused
    if game.mode == crate::game::GameMode::Harvester {
        ctx.set_fill_style_str("#F9A825");
        for p in &game.harvester_bales {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.harvester_paused > 0 {
            "#808080"
        } else {
            "#2E7D32"
        });
        for p in &game.harvesters {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw rubble and bulldozers (Bulldozer Blitz mode): brown rubble,
    // yellow bulldozers, grey while paused
    if game.mode == crate::game::GameMode::Bulldozer {
        ctx.set_fill_style_str("#8D6E63");
        for p in &game.bulldozer_rubble {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.bulldozer_paused > 0 {
            "#808080"
        } else {
            "#FDD835"
        });
        for p in &game.bulldozers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw concrete and mixers (Cement Mixer Mayhem mode): grey concrete,
    // blue-grey mixers, grey while paused
    if game.mode == crate::game::GameMode::CementMixer {
        ctx.set_fill_style_str("#757575");
        for p in &game.mixer_concrete {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.mixer_paused > 0 {
            "#808080"
        } else {
            "#B0BEC5"
        });
        for p in &game.mixers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw trash and garbage trucks (Garbage Truck Tussle mode): brown trash,
    // green garbage trucks, grey while paused
    if game.mode == crate::game::GameMode::GarbageTruck {
        ctx.set_fill_style_str("#8D6E63");
        for p in &game.garbage_trash {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.garbage_paused > 0 {
            "#808080"
        } else {
            "#43A047"
        });
        for p in &game.garbage_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw dust and street sweepers (Street Sweeper Sweep mode): tan dust,
    // cyan street sweepers, grey while paused
    if game.mode == crate::game::GameMode::StreetSweeper {
        ctx.set_fill_style_str("#B0A090");
        for p in &game.sweeper_dust {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.sweeper_paused > 0 {
            "#808080"
        } else {
            "#00ACC1"
        });
        for p in &game.sweepers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw puddles and fire trucks (Fire Truck Frenzy mode): blue puddles,
    // red fire trucks, grey while paused
    if game.mode == crate::game::GameMode::FireTruck {
        ctx.set_fill_style_str("#4FC3F7");
        for p in &game.fire_truck_puddles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.fire_truck_paused > 0 {
            "#808080"
        } else {
            "#D32F2F"
        });
        for p in &game.fire_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw bandages and ambulances (Ambulance Rush mode): red bandages,
    // white ambulances, grey while paused
    if game.mode == crate::game::GameMode::Ambulance {
        ctx.set_fill_style_str("#E57373");
        for p in &game.ambulance_bandages {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.ambulance_paused > 0 {
            "#808080"
        } else {
            "#ECEFF1"
        });
        for p in &game.ambulances {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw spike strips and police cars (Police Patrol mode): yellow spike
    // strips, blue police cars, grey while paused
    if game.mode == crate::game::GameMode::PoliceCar {
        ctx.set_fill_style_str("#FFD54F");
        for p in &game.police_car_spike_strips {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.police_car_paused > 0 {
            "#808080"
        } else {
            "#5C7CFA"
        });
        for p in &game.police_cars {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw cones and ice cream trucks (Ice Cream Truck mode): cream cones,
    // pink ice cream trucks, grey while paused
    if game.mode == crate::game::GameMode::IceCreamTruck {
        ctx.set_fill_style_str("#FFF3E0");
        for p in &game.ice_cream_truck_cones {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.ice_cream_truck_paused > 0 {
            "#808080"
        } else {
            "#F48FB1"
        });
        for p in &game.ice_cream_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw parcels and mail trucks (Mail Truck mode): amber parcels,
    // postal-blue mail trucks, grey while paused
    if game.mode == crate::game::GameMode::MailTruck {
        ctx.set_fill_style_str("#FFCA28");
        for p in &game.mail_truck_parcels {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.mail_truck_paused > 0 {
            "#808080"
        } else {
            "#1565C0"
        });
        for p in &game.mail_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw hooks and tow trucks (Tow Truck mode): steel hooks,
    // orange tow trucks, grey while paused
    if game.mode == crate::game::GameMode::TowTruck {
        ctx.set_fill_style_str("#B0BEC5");
        for p in &game.tow_truck_hooks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.tow_truck_paused > 0 {
            "#808080"
        } else {
            "#FF8F00"
        });
        for p in &game.tow_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw snowbanks and snowplows (Snowplow mode): white snowbanks,
    // ice-blue snowplows, grey while paused
    if game.mode == crate::game::GameMode::Snowplow {
        ctx.set_fill_style_str("#FFFFFF");
        for p in &game.snowplow_snowbanks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.snowplow_paused > 0 {
            "#808080"
        } else {
            "#29B6F6"
        });
        for p in &game.snowplows {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw dirt piles and excavators (Excavator mode): brown dirt piles,
    // amber excavators, grey while paused
    if game.mode == crate::game::GameMode::Excavator {
        ctx.set_fill_style_str("#8D6E63");
        for p in &game.excavator_dirt_piles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.excavator_paused > 0 {
            "#808080"
        } else {
            "#FFC107"
        });
        for p in &game.excavators {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }
    // Draw steel beams and cranes (Crane mode): steel-blue steel beams,
    // orange cranes, grey while paused
    if game.mode == crate::game::GameMode::Crane {
        ctx.set_fill_style_str("#78909C");
        for p in &game.crane_steel_beams {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.crane_paused > 0 {
            "#808080"
        } else {
            "#FF9800"
        });
        for p in &game.cranes {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw gravel piles and dump trucks (Dump Truck mode): brown-grey gravel piles,
    // green dump trucks, grey while paused
    if game.mode == crate::game::GameMode::DumpTruck {
        ctx.set_fill_style_str("#A1887F");
        for p in &game.dump_truck_gravel_piles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.dump_truck_paused > 0 {
            "#808080"
        } else {
            "#66BB6A"
        });
        for p in &game.dump_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw asphalt mats and asphalt pavers (Asphalt Paver mode): slate asphalt mats,
    // amber asphalt pavers, grey while paused
    if game.mode == crate::game::GameMode::AsphaltPaver {
        ctx.set_fill_style_str("#37474F");
        for p in &game.asphalt_paver_asphalt_mats {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.asphalt_paver_paused > 0 {
            "#808080"
        } else {
            "#FFB300"
        });
        for p in &game.asphalt_pavers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw aggregate piles and wheel loaders (Wheel Loader mode): blue-grey aggregate piles,
    // pale amber wheel loaders, grey while paused
    if game.mode == crate::game::GameMode::WheelLoader {
        ctx.set_fill_style_str("#546E7A");
        for p in &game.wheel_loader_aggregate_piles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.wheel_loader_paused > 0 {
            "#808080"
        } else {
            "#FFD54F"
        });
        for p in &game.wheel_loaders {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw topsoil piles and skid steer loaders (Skid Steer Loader mode): brown topsoil piles,
    // orange skid steer loaders, grey while paused
    if game.mode == crate::game::GameMode::SkidSteerLoader {
        ctx.set_fill_style_str("#6D4C41");
        for p in &game.skid_steer_loader_topsoil_piles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.skid_steer_loader_paused > 0 {
            "#808080"
        } else {
            "#FB8C00"
        });
        for p in &game.skid_steer_loaders {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw spoil heaps and backhoe loaders (Backhoe Loader mode): tan spoil heaps,
    // amber backhoe loaders, grey while paused
    if game.mode == crate::game::GameMode::BackhoeLoader {
        ctx.set_fill_style_str("#8D6E63");
        for p in &game.backhoe_loader_spoil_heaps {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.backhoe_loader_paused > 0 {
            "#808080"
        } else {
            "#F9A825"
        });
        for p in &game.backhoe_loaders {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw windrows and motor graders (Motor Grader mode): sandy-brown windrows,
    // gold motor graders, grey while paused
    if game.mode == crate::game::GameMode::MotorGrader {
        ctx.set_fill_style_str("#A1887F");
        for p in &game.motor_grader_windrows {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.motor_grader_paused > 0 {
            "#808080"
        } else {
            "#FFC107"
        });
        for p in &game.motor_graders {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw wet patches and water trucks (Water Truck mode): pale-blue wet patches,
    // sky-blue water trucks, grey while paused
    if game.mode == crate::game::GameMode::WaterTruck {
        ctx.set_fill_style_str("#81D4FA");
        for p in &game.water_truck_wet_patches {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.water_truck_paused > 0 {
            "#808080"
        } else {
            "#29B6F6"
        });
        for p in &game.water_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw fuel slicks and fuel tankers (Fuel Tanker mode): amber fuel slicks,
    // red fuel tankers, grey while paused
    if game.mode == crate::game::GameMode::FuelTanker {
        ctx.set_fill_style_str("#FFCC80");
        for p in &game.fuel_tanker_fuel_slicks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.fuel_tanker_paused > 0 {
            "#808080"
        } else {
            "#E53935"
        });
        for p in &game.fuel_tankers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw sludge puddles and vacuum trucks (Vacuum Truck mode): lilac sludge puddles,
    // red vacuum trucks, grey while paused
    if game.mode == crate::game::GameMode::VacuumTruck {
        ctx.set_fill_style_str("#CE93D8");
        for p in &game.vacuum_truck_sludge_puddles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.vacuum_truck_paused > 0 {
            "#808080"
        } else {
            "#8E24AA"
        });
        for p in &game.vacuum_trucks {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw concrete piles and concrete pumps (Concrete Pump mode): grey concrete piles,
    // slate concrete pumps, grey while paused
    if game.mode == crate::game::GameMode::ConcretePump {
        ctx.set_fill_style_str("#9E9E9E");
        for p in &game.concrete_pump_piles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.concrete_pump_paused > 0 {
            "#808080"
        } else {
            "#546E7A"
        });
        for p in &game.concrete_pumps {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw driven stakes and pile drivers (Pile Driver mode): brown driven stakes,
    // orange pile drivers, grey while paused
    if game.mode == crate::game::GameMode::PileDriver {
        ctx.set_fill_style_str("#8D6E63");
        for p in &game.pile_driver_stakes {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.pile_driver_paused > 0 {
            "#808080"
        } else {
            "#FF8F00"
        });
        for p in &game.pile_drivers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw open trenches and trenchers (Trencher mode): brown open trenches,
    // teal trenchers, grey while paused
    if game.mode == crate::game::GameMode::Trencher {
        ctx.set_fill_style_str("#795548");
        for p in &game.trencher_trenches {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.trencher_paused > 0 {
            "#808080"
        } else {
            "#00ACC1"
        });
        for p in &game.trenchers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw scraped strips and scrapers (Scraper mode): tan scraped strips,
    // light green scrapers, grey while paused
    if game.mode == crate::game::GameMode::Scraper {
        ctx.set_fill_style_str("#D2B48C");
        for p in &game.scraper_strips {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.scraper_paused > 0 {
            "#808080"
        } else {
            "#8BC34A"
        });
        for p in &game.scrapers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw pallet stacks and telehandlers (Telehandler mode): sienna pallet stacks,
    // cyan telehandlers, grey while paused
    if game.mode == crate::game::GameMode::Telehandler {
        ctx.set_fill_style_str("#A0522D");
        for p in &game.telehandler_pallets {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.telehandler_paused > 0 {
            "#808080"
        } else {
            "#00BCD4"
        });
        for p in &game.telehandlers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw toolboxes and scissor lifts (Scissor Lift mode): dark goldenrod toolboxes,
    // cyan scissor lifts, grey while paused
    if game.mode == crate::game::GameMode::ScissorLift {
        ctx.set_fill_style_str("#B8860B");
        for p in &game.scissor_lift_toolboxes {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.scissor_lift_paused > 0 {
            "#808080"
        } else {
            "#E91E63"
        });
        for p in &game.scissor_lifts {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw harness kits and boom lifts (Boom Lift mode): forest green harness kits,
    // cyan boom lifts, grey while paused
    if game.mode == crate::game::GameMode::BoomLift {
        ctx.set_fill_style_str("#2E7D32");
        for p in &game.boom_lift_harness_kits {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.boom_lift_paused > 0 {
            "#808080"
        } else {
            "#00BCD4"
        });
        for p in &game.boom_lifts {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw hose coils and sewer jetters (Sewer Jetter mode): teal hose coils,
    // green sewer lifts, grey while paused
    if game.mode == crate::game::GameMode::SewerJetter {
        ctx.set_fill_style_str("#00897B");
        for p in &game.sewer_jetter_hose_coils {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.sewer_jetter_paused > 0 {
            "#808080"
        } else {
            "#4CAF50"
        });
        for p in &game.sewer_jetters {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw mud pits and directional drills (Directional Drill mode): brown mud pits,
    // blue directional drills, grey while paused
    if game.mode == crate::game::GameMode::DirectionalDrill {
        ctx.set_fill_style_str("#795548");
        for p in &game.directional_drill_mud_pits {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.directional_drill_paused > 0 {
            "#808080"
        } else {
            "#03A9F4"
        });
        for p in &game.directional_drills {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw slurry pits and hydro excavators (Hydro Excavator mode): slate blue slurry pits,
    // cyan hydro excavators, grey while paused
    if game.mode == crate::game::GameMode::HydroExcavator {
        ctx.set_fill_style_str("#5E35B1");
        for p in &game.hydro_excavator_slurry_pits {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.hydro_excavator_paused > 0 {
            "#808080"
        } else {
            "#00BCD4"
        });
        for p in &game.hydro_excavators {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw milled strips and cold planers (Cold Planer mode): brown milled strips,
    // magenta cold planers, grey while paused
    if game.mode == crate::game::GameMode::ColdPlaner {
        ctx.set_fill_style_str("#8D6E00");
        for p in &game.cold_planer_milled_strips {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.cold_planer_paused > 0 {
            "#808080"
        } else {
            "#E91E63"
        });
        for p in &game.cold_planers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw curb sections and slipform pavers (Slipform Paver mode): slate curb sections,
    // red slipform pavers, grey while paused
    if game.mode == crate::game::GameMode::SlipformPaver {
        ctx.set_fill_style_str("#607D8B");
        for p in &game.slipform_paver_curb_sections {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.slipform_paver_paused > 0 {
            "#808080"
        } else {
            "#F44336"
        });
        for p in &game.slipform_pavers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw paint stripes and line stripers (Line Striper mode): white paint stripes,
    // yellow line stripers, grey while paused
    if game.mode == crate::game::GameMode::LineStriper {
        ctx.set_fill_style_str("#FFFFFF");
        for p in &game.line_striper_paint_stripes {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.line_striper_paused > 0 {
            "#808080"
        } else {
            "#FFEB3B"
        });
        for p in &game.line_stripers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw rail sections and guardrail installers (Guardrail Installer mode): slate rail sections,
    // green guardrail installers, grey while paused
    if game.mode == crate::game::GameMode::GuardrailInstaller {
        ctx.set_fill_style_str("#B0BEC5");
        for p in &game.guardrail_installer_rail_sections {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.guardrail_installer_paused > 0 {
            "#808080"
        } else {
            "#4CAF50"
        });
        for p in &game.guardrail_installers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw asphalt patches and pothole patchers (Pothole Patcher mode): dark grey asphalt patches,
    // orange pothole patchers, grey while paused
    if game.mode == crate::game::GameMode::PotholePatcher {
        ctx.set_fill_style_str("#616161");
        for p in &game.pothole_patcher_asphalt_patches {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.pothole_patcher_paused > 0 {
            "#808080"
        } else {
            "#FF8C00"
        });
        for p in &game.pothole_patchers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw sealant strips and crack sealers (Crack Sealer mode): black sealant strips,
    // cyan crack sealers, grey while paused
    if game.mode == crate::game::GameMode::CrackSealer {
        ctx.set_fill_style_str("#212121");
        for p in &game.crack_sealer_sealant_strips {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
        ctx.set_fill_style_str(if game.crack_sealer_paused > 0 {
            "#808080"
        } else {
            "#00B8B8"
        });
        for p in &game.crack_sealers {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw conveyor belts (Conveyor mode)
    if game.mode == crate::game::GameMode::Conveyor {
        ctx.set_fill_style_str("#FFA500"); // Orange
        for (p, _dir) in &game.belt_tiles {
            if p.x < game.width
                && p.y < game.height
                && is_visible(f64::from(p.x), f64::from(p.y))
            {
                ctx.fill_rect(
                    f64::from(p.x) * cell_size,
                    f64::from(p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw Tornado vortex (Tornado mode)
    if let Some(t) = game.tornado
        && t.x < game.width
        && t.y < game.height
        && is_visible(f64::from(t.x), f64::from(t.y))
    {
        ctx.set_fill_style_str("#696969"); // DarkGrey
        ctx.fill_rect(
            f64::from(t.x) * cell_size,
            f64::from(t.y) * cell_size,
            cell_size,
            cell_size,
        );
    }

    // Draw the lodestone (Lodestone mode); dark red while shorted out by food
    if game.mode == crate::game::GameMode::Lodestone
        && let Some(m) = game.lodestone
        && m.x < game.width
        && m.y < game.height
        && is_visible(f64::from(m.x), f64::from(m.y))
    {
        ctx.set_fill_style_str(if game.lodestone_cooldown > 0 {
            "#8B0000" // DarkRed
        } else {
            "#FF0000" // Red
        });
        ctx.fill_rect(
            f64::from(m.x) * cell_size,
            f64::from(m.y) * cell_size,
            cell_size,
            cell_size,
        );
    }


    // Draw Maelstrom vortex (Maelstrom mode)
    if let Some(m) = game.maelstrom
        && m.x < game.width
        && m.y < game.height
        && is_visible(f64::from(m.x), f64::from(m.y))
    {
        ctx.set_fill_style_str("#0000FF"); // Blue
        ctx.fill_rect(
            f64::from(m.x) * cell_size,
            f64::from(m.y) * cell_size,
            cell_size,
            cell_size,
        );
    }

    // Draw poison food: skull glyph when glyph coding is on, so shape
    // (not just the magenta fill) separates poison from obstacles.
    if let Some((poison_p, _)) = game.poison_food {
        ctx.set_fill_style_str(
            &scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(128, 0, 128))
                .to_css(),
        );
        if poison_p.x < game.width
            && poison_p.y < game.height
            && is_visible(f64::from(poison_p.x), f64::from(poison_p.y))
        {
            if game.stats.accessibility.glyph_coding {
                ctx.set_font(&format!("{}px monospace", cell_size * 0.9));
                ctx.set_text_align("center");
                let _ = ctx.fill_text(
                    game.stats.accessibility.poison_glyph(),
                    f64::from(poison_p.x).mul_add(cell_size, cell_size / 2.0),
                    f64::from(poison_p.y).mul_add(cell_size, cell_size * 0.85),
                );
            } else {
                ctx.fill_rect(
                    f64::from(poison_p.x) * cell_size,
                    f64::from(poison_p.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw Portals
    if let Some((p1, p2)) = game.portals {
        if p1.x < game.width && p1.y < game.height && is_visible(f64::from(p1.x), f64::from(p1.y)) {
            ctx.set_fill_style_str("#00FFFF"); // Cyan
            ctx.fill_rect(
                f64::from(p1.x) * cell_size,
                f64::from(p1.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
        if p2.x < game.width && p2.y < game.height && is_visible(f64::from(p2.x), f64::from(p2.y)) {
            ctx.set_fill_style_str("#FF00FF"); // Magenta
            ctx.fill_rect(
                f64::from(p2.x) * cell_size,
                f64::from(p2.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw the telegraphed relocation targets (Warp mode)
    if game.mode == crate::game::GameMode::Warp
        && let Some((t1, t2)) = game.warp_targets
    {
        for (t, col) in [(t1, "#0000FF"), (t2, "#8B008B")] {
            if t.x < game.width
                && t.y < game.height
                && is_visible(f64::from(t.x), f64::from(t.y))
            {
                ctx.set_fill_style_str(col);
                ctx.fill_rect(
                    f64::from(t.x) * cell_size,
                    f64::from(t.y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Boss intent (see boss_scent.rs): gaze dots while
    // tracking (truncated at cover while losing the trail,
    // dashed for spectral kinds); while searching, the
    // last-seen marker, sweep ring, and next sweep cell.
    // Same model as terminal/screenshot.
    for boss in &game.bosses {
        let intent = game.boss_intent(boss);
        use crate::game::BossIntentKind as Intent;
        let (color, alpha) = match intent.kind {
            Intent::Tracking => ("#ff4040", 0.45),
            Intent::LosingTrail => ("#ffb040", 0.35),
            Intent::Spectral => ("#a0a0a0", 0.4),
            Intent::Searching => ("#ffd040", 0.5),
        };
        ctx.set_fill_style_str(color);
        for (i, cell) in intent.gaze.iter().enumerate() {
            if intent.kind == Intent::Spectral && i % 2 == 1 {
                continue;
            }
            if !is_visible(f64::from(cell.x), f64::from(cell.y)) {
                continue;
            }
            ctx.set_global_alpha(alpha);
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(cell.x) + 0.5) * cell_size,
                (f64::from(cell.y) + 0.5) * cell_size,
                cell_size * 0.09,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }
        for cell in &intent.sweep {
            if !is_visible(f64::from(cell.x), f64::from(cell.y)) {
                continue;
            }
            let is_target = intent.sweep_target == Some(*cell);
            ctx.set_global_alpha(if is_target { 0.95 } else { 0.45 });
            ctx.set_stroke_style_str(color);
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(cell.x) + 0.5) * cell_size,
                (f64::from(cell.y) + 0.5) * cell_size,
                cell_size * if is_target { 0.42 } else { 0.3 },
                0.0,
                std::f64::consts::TAU,
            );
            ctx.stroke();
        }
        if let Some(last) = intent.last_seen {
            if intent.kind == Intent::Searching
                && is_visible(f64::from(last.x), f64::from(last.y))
            {
                ctx.set_global_alpha(0.95);
                ctx.set_fill_style_str(color);
                ctx.begin_path();
                let _ = ctx.arc(
                    (f64::from(last.x) + 0.5) * cell_size,
                    (f64::from(last.y) + 0.5) * cell_size,
                    cell_size * (0.18 + 0.2 * f64::from(intent.alert)),
                    0.0,
                    std::f64::consts::TAU,
                );
                ctx.fill();
            }
        }
        ctx.set_global_alpha(1.0);
    }

    // Draw boss
    for boss in &game.bosses {
        let is_assassin_hidden = boss.kind == crate::game::BossType::Assassin && {
            let dist_x = i32::from(game.snake.head().x).abs_diff(i32::from(boss.position.x));
            let dist_y = i32::from(game.snake.head().y).abs_diff(i32::from(boss.position.y));
            dist_x + dist_y > 5
        };

        if is_assassin_hidden {
            continue;
        }

        match boss.kind {
            crate::game::BossType::Shooter => ctx.set_fill_style_str("#FF00FF"),
            crate::game::BossType::Charger => ctx.set_fill_style_str("#FF0000"),
            crate::game::BossType::Spawner => ctx.set_fill_style_str("#006400"),
            crate::game::BossType::Teleporter => ctx.set_fill_style_str("#800080"),
            crate::game::BossType::Splitter => ctx.set_fill_style_str("#FF4500"),
            crate::game::BossType::Trapper => ctx.set_fill_style_str("#8B4513"),
            crate::game::BossType::Necromancer => ctx.set_fill_style_str("#2F4F4F"),
            crate::game::BossType::ShadowClone => ctx.set_fill_style_str("#696969"),
            crate::game::BossType::Puffer => ctx.set_fill_style_str("#FFA500"),
            crate::game::BossType::Juggernaut => ctx.set_fill_style_str("#8B0000"),
            crate::game::BossType::Dragon => ctx.set_fill_style_str("#FF0000"),
            crate::game::BossType::Mage => ctx.set_fill_style_str("#0000FF"),
            crate::game::BossType::Gorgon => ctx.set_fill_style_str("#008000"),
            crate::game::BossType::VampireLord => ctx.set_fill_style_str("#FF0000"),
            crate::game::BossType::Kraken => ctx.set_fill_style_str("#00008B"),
            crate::game::BossType::Phantom => ctx.set_fill_style_str("#555555"),
            crate::game::BossType::Alchemist => ctx.set_fill_style_str("#006400"),
            crate::game::BossType::Engineer => ctx.set_fill_style_str("#FFD700"),
            crate::game::BossType::Assassin => ctx.set_fill_style_str("#A9A9A9"), // DarkGray
            crate::game::BossType::Mimic => {
                let target_pos = if let Some((decoy_pos, _)) = game.decoy {
                    decoy_pos
                } else {
                    game.snake.head()
                };
                let dist_x = i32::from(target_pos.x).abs_diff(i32::from(boss.position.x));
                let dist_y = i32::from(target_pos.y).abs_diff(i32::from(boss.position.y));
                if dist_x <= 3 && dist_y <= 3 {
                    ctx.set_fill_style_str("#8B0000"); // DarkRed
                } else {
                    ctx.set_fill_style_str("#FFFF00"); // Yellow (bonus food)
                }
            },
            crate::game::BossType::TimeWeaver => ctx.set_fill_style_str("#00FFFF"), // Cyan
            crate::game::BossType::Illusionist => ctx.set_fill_style_str("#FF00FF"), // Magenta
            crate::game::BossType::IllusionClone => ctx.set_fill_style_str("#00FFFF"), // Cyan
            crate::game::BossType::Wormhole => ctx.set_fill_style_str("#00008B"),   // DarkBlue
            crate::game::BossType::Glitch => ctx.set_fill_style_str("#FF69B4"),     // HotPink
            crate::game::BossType::Mecha => ctx.set_fill_style_str("#00FFFF"),      // Cyan
            crate::game::BossType::Leviathan => ctx.set_fill_style_str("#008080"),  // Teal
            crate::game::BossType::Behemoth => ctx.set_fill_style_str("#8B0000"),   // DarkRed
        }
        if boss.position.x < game.width
            && boss.position.y < game.height
            && is_visible(f64::from(boss.position.x), f64::from(boss.position.y))
        {
            ctx.fill_rect(
                f64::from(boss.position.x) * cell_size,
                f64::from(boss.position.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw bonus food
    if let Some((bonus_p, _)) = game.bonus_food {
        ctx.set_fill_style_str("#FFFF00");
        if bonus_p.x < game.width
            && bonus_p.y < game.height
            && is_visible(f64::from(bonus_p.x), f64::from(bonus_p.y))
        {
            ctx.fill_rect(
                f64::from(bonus_p.x) * cell_size,
                f64::from(bonus_p.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw power_up
    if game.power_up.as_ref().is_some_and(|power_up| {
        power_up.activation_time.is_none()
            && power_up.location.x < game.width
            && power_up.location.y < game.height
            && is_visible(f64::from(power_up.location.x), f64::from(power_up.location.y))
    }) {
        let power_up = game.power_up.as_ref().unwrap();
        ctx.set_fill_style_str("#00FFFF");
        ctx.fill_rect(
            f64::from(power_up.location.x) * cell_size,
            f64::from(power_up.location.y) * cell_size,
            cell_size,
            cell_size,
        );
    }

    // Draw the laser grid telegraph line (Laser Grid mode)
    if game.mode == crate::game::GameMode::LaserGrid
        && let Some((is_row, idx)) = game.laser_telegraph
    {
        ctx.set_fill_style_str("#AAAA00");
        if is_row {
            for x in 1..game.width - 1 {
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(idx) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        } else {
            for y in 1..game.height - 1 {
                ctx.fill_rect(
                    f64::from(idx) * cell_size,
                    f64::from(y) * cell_size,
                    cell_size,
                    cell_size,
                );
            }
        }
    }

    // Draw lasers
    for laser in &game.lasers {
        if laser.position.x < game.width
            && laser.position.y < game.height
            && is_visible(f64::from(laser.position.x), f64::from(laser.position.y))
        {
            if laser.player == 1 {
                ctx.set_fill_style_str("#FFFFFF");
            } else {
                ctx.set_fill_style_str("#0000FF");
            }
            ctx.fill_rect(
                f64::from(laser.position.x) * cell_size,
                f64::from(laser.position.y) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw Weather Effects
    let margin = if game.mode == crate::game::GameMode::BattleRoyale {
        game.safe_zone_margin
    } else {
        0
    };
    let mut rng =
        rand::rngs::StdRng::seed_from_u64(u64::from(game.tick_counter) * 100);

    match game.weather {
        crate::game::Weather::Rain => {
            ctx.set_fill_style_str("#00FFFF"); // Cyan
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y)) {
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, cell_size * 0.4),
                        f64::from(y) * cell_size,
                        cell_size * 0.2,
                        cell_size,
                    );
                }
            }
        },
        crate::game::Weather::Snow => {
            ctx.set_fill_style_str("#FFFFFF"); // White
            for _ in 0..10 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y)) {
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, cell_size * 0.3),
                        f64::from(y).mul_add(cell_size, cell_size * 0.3),
                        cell_size * 0.4,
                        cell_size * 0.4,
                    );
                }
            }
        },
        crate::game::Weather::Sandstorm => {
            ctx.set_fill_style_str("#DAA520"); // Goldenrod
            for _ in 0..20 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y)) {
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, cell_size * 0.2),
                        f64::from(y).mul_add(cell_size, cell_size * 0.5),
                        cell_size * 0.3,
                        cell_size * 0.1,
                    );
                }
            }
        },
        crate::game::Weather::Earthquake => {
            ctx.set_fill_style_str("#8B4513"); // SaddleBrown
            for _ in 0..10 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y)) {
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, 0.0),
                        f64::from(y).mul_add(cell_size, cell_size * 0.8),
                        cell_size,
                        cell_size * 0.2,
                    );
                }
            }
        },
        crate::game::Weather::Eclipse => {
            ctx.set_fill_style_str("#444444");
            for _ in 0..10 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if !game.obstacles.contains(&crate::snake::Point {
                    x,
                    y,
                }) {
                    ctx.fill_rect(
                        f64::from(x) * cell_size,
                        f64::from(y) * cell_size,
                        cell_size,
                        cell_size,
                    );
                }
            }
        },
        crate::game::Weather::Wildfire => {
            ctx.set_fill_style_str("#FF4500"); // OrangeRed embers
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y))
                    && !game.fire_tiles.contains(&crate::snake::Point { x, y })
                {
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, cell_size * 0.3),
                        f64::from(y).mul_add(cell_size, cell_size * 0.3),
                        cell_size * 0.4,
                        cell_size * 0.4,
                    );
                }
            }
        },
        crate::game::Weather::Fog => {
            ctx.set_fill_style_str("#888888");
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if !game.obstacles.contains(&crate::snake::Point {
                    x,
                    y,
                }) {
                    ctx.fill_rect(
                        f64::from(x) * cell_size,
                        f64::from(y) * cell_size,
                        cell_size,
                        cell_size * 0.2,
                    );
                }
            }
        },
        crate::game::Weather::Inferno => {
            for _ in 0..12 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y))
                    && !game.obstacles.contains(&crate::snake::Point { x, y })
                {
                    if rng.gen_bool(0.5) {
                        ctx.set_fill_style_str("#FF8C00"); // DarkOrange
                    } else {
                        ctx.set_fill_style_str("#FF0000"); // Red
                    }
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, cell_size * 0.3),
                        f64::from(y).mul_add(cell_size, cell_size * 0.3),
                        cell_size * 0.4,
                        cell_size * 0.4,
                    );
                }
            }
        },
        crate::game::Weather::Firestorm => {
            ctx.set_fill_style_str("#FF8C00"); // DarkOrange embers
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(f64::from(x), f64::from(y))
                    && !game.obstacles.contains(&crate::snake::Point {
                        x,
                        y,
                    })
                {
                    ctx.fill_rect(
                        f64::from(x).mul_add(cell_size, cell_size * 0.3),
                        f64::from(y).mul_add(cell_size, cell_size * 0.3),
                        cell_size * 0.4,
                        cell_size * 0.4,
                    );
                }
            }
        },
        _ => {},
    }

    // Draw Lightning Strike
    if let Some(col) = game.lightning_column {
        ctx.set_fill_style_str("#FFFF00"); // Yellow
        for y in margin + 1..game.height.saturating_sub(margin).saturating_sub(1) {
            if is_visible(f64::from(col), f64::from(y)) {
                ctx.fill_rect(
                    f64::from(col).mul_add(cell_size, cell_size * 0.4),
                    f64::from(y) * cell_size,
                    cell_size * 0.2,
                    cell_size,
                );
            }
        }
    }

    // Draw the Crossfire telegraph / beam (Crossfire mode)
    if game.mode == crate::game::GameMode::Crossfire
        && let Some((col, row)) = game.crossfire_target
    {
        let color = if game.crossfire_beam_ticks > 0 {
            "#FF0000" // Red: active beam
        } else {
            "#FFFF00" // Yellow: telegraph
        };
        ctx.set_fill_style_str(color);
        for x in margin + 1..game.width.saturating_sub(margin).saturating_sub(1) {
            if is_visible(f64::from(x), f64::from(row)) {
                ctx.fill_rect(
                    f64::from(x) * cell_size,
                    f64::from(row).mul_add(cell_size, cell_size * 0.4),
                    cell_size,
                    cell_size * 0.2,
                );
            }
        }
        for y in margin + 1..game.height.saturating_sub(margin).saturating_sub(1) {
            if is_visible(f64::from(col), f64::from(y)) {
                ctx.fill_rect(
                    f64::from(col).mul_add(cell_size, cell_size * 0.4),
                    f64::from(y) * cell_size,
                    cell_size * 0.2,
                    cell_size,
                );
            }
        }
        if is_visible(f64::from(col), f64::from(row)) {
            ctx.fill_rect(
                f64::from(col) * cell_size,
                f64::from(row) * cell_size,
                cell_size,
                cell_size,
            );
        }
    }

    // Draw particles
    for p in &game.particles {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Screen coords are within valid bounds"
        )]
        let px = p.x.round() as u16;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Screen coords are within valid bounds"
        )]
        let py = p.y.round() as u16;
        if px < game.width && py < game.height && is_visible(f64::from(px), f64::from(py)) {
            let frac = if p.max_lifetime > 0.0 {
                f64::from((p.lifetime / p.max_lifetime).clamp(0.0, 1.0))
            } else {
                0.0
            };
            ctx.set_global_alpha(0.9 * frac);
            ctx.set_fill_style_str(&scene.particle_rgb(p).to_css());
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(p.x) + 0.5) * cell_size,
                (f64::from(p.y) + 0.5) * cell_size,
                cell_size * 0.16 * frac * f64::from(p.size) + 1.0,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
            ctx.set_global_alpha(1.0);
        }
    }

    // Draw the ghost rival under the snake: translucent spectral
    // circles replaying the best recorded run, head ringed.
    {
        let ghost_body = game.ghost.ghost_body();
        let ghost_len = ghost_body.len().max(1);
        for (i, part) in ghost_body.iter().enumerate().rev() {
            if !is_visible(f64::from(part.x), f64::from(part.y)) {
                continue;
            }
            #[expect(
                clippy::cast_precision_loss,
                reason = "Segment ratio does not need exact precision"
            )]
            let t = i as f64 / ghost_len as f64;
            ctx.set_global_alpha(0.42 - 0.30 * t);
            ctx.set_fill_style_str("#7df9ff");
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(part.x) + 0.5) * cell_size,
                (f64::from(part.y) + 0.5) * cell_size,
                cell_size * (0.42 - 0.18 * t),
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }
        if let Some(head) = ghost_body.first() {
            ctx.set_global_alpha(0.85);
            ctx.set_stroke_style_str("#d8feff");
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(head.x) + 0.5) * cell_size,
                (f64::from(head.y) + 0.5) * cell_size,
                cell_size * 0.46,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.stroke();
        }
        ctx.set_global_alpha(1.0);
    }

    // Draw live rivals under the player: tapered truecolor circles
    // with a ringed head and name initial, so the race is readable
    // even when bodies cross.
    for rival in game.rivals.rivals.iter().filter(|r| r.alive) {
        let (r, g, b) = rival.personality.rgb();
        let base = scene.vision.adapt_rgb(crate::render::Rgb::new(r, g, b));
        let len = rival.body.len().max(1);
        for (i, part) in rival.body.iter().enumerate().rev() {
            if !is_visible(f64::from(part.x), f64::from(part.y)) {
                continue;
            }
            #[expect(
                clippy::cast_precision_loss,
                reason = "Segment ratio does not need exact precision"
            )]
            let t = i as f32 / len as f32;
            ctx.set_fill_style_str(&base.scale(0.5f32.mul_add(-t, 1.0)).to_css());
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(part.x) + 0.5) * cell_size,
                (f64::from(part.y) + 0.5) * cell_size,
                cell_size * f64::from(0.16f32.mul_add(-t, 0.44)),
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }
        if let Some(head) = rival.head() {
            ctx.set_stroke_style_str("#ffffff");
            ctx.begin_path();
            let _ = ctx.arc(
                (f64::from(head.x) + 0.5) * cell_size,
                (f64::from(head.y) + 0.5) * cell_size,
                cell_size * 0.48,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.stroke();
            ctx.set_fill_style_str("#ffffff");
            ctx.set_font("bold 11px 'Courier New', Courier, monospace");
            ctx.set_text_align("center");
            let _ = ctx.fill_text(
                &rival.personality.glyph().to_string(),
                (f64::from(head.x) + 0.5) * cell_size,
                (f64::from(head.y) + 0.72) * cell_size,
            );
        }
    }

    // Draw the snake as a gliding ribbon: segment positions are
    // interpolated between simulation ticks (see crate::anim), the
    // centerline is Chaikin-smoothed, and circles with a tapered radius
    // profile are stamped tail-to-head so it flows around corners
    // instead of jumping cell to cell at tick rate.
    let body: Vec<_> = game.snake.body.iter().copied().collect();
    let positions = game.anim.positions_for(&game.snake.body);
    let ribbon = crate::anim::smooth_ribbon(&positions, 2);
    let ribbon_len = ribbon.len().max(1);
    // Serpent Engine (see serpent.rs): posture girth, scale-band
    // shading under the travelling wave, whole-animal tint, and
    // a rattling tail shake on the last ribbon points.
    let (tint_r, tint_g, tint_b) = game.serpent.posture.tint();
    let rattle = f64::from(game.serpent.rattle_offset());
    for (i, pos) in ribbon.iter().enumerate().rev() {
        if !is_visible(f64::from(pos.x), f64::from(pos.y)) {
            continue;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "Ribbon index ratio does not need exact precision"
        )]
        let t = i as f32 / (ribbon_len - 1).max(1) as f32;
        #[expect(
            clippy::cast_precision_loss,
            reason = "Body index ratio does not need exact precision"
        )]
        let seg = (t * (body.len().saturating_sub(1)) as f32).round() as usize;
        let radius = f64::from(crate::anim::radius_at(t))
            * f64::from(game.serpent.posture.girth())
            * cell_size;
        let shade = game.serpent.segment_shade(seg);
        ctx.set_fill_style_str(
            &scene
                .snake_rgb(seg, body.len())
                .tint_scale(tint_r * shade, tint_g * shade, tint_b * shade)
                .to_css(),
        );
        // Tail shake: strongest at the very tip, fading forward.
        let shake = if t > 0.85 {
            rattle * f64::from(t - 0.85) / 0.15
        } else {
            0.0
        };
        ctx.begin_path();
        let _ = ctx.arc(
            (f64::from(pos.x) + 0.5 + shake) * cell_size,
            (f64::from(pos.y) + 0.5 - shake * 0.6) * cell_size,
            radius,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
    }
    // Digestion boluses (see digestion.rs): swollen discs on
    // the ribbon where meals are travelling, kind-colored and
    // sized by value; gut view rings them and names the kind.
    for bolus in &game.digestion.boluses {
        let Some(pos) = positions.get(bolus.segment(body.len())) else {
            continue;
        };
        if !is_visible(f64::from(pos.x), f64::from(pos.y)) {
            continue;
        }
        let (r, g, b) = bolus.kind.color();
        let cx = (f64::from(pos.x) + 0.5) * cell_size;
        let cy = (f64::from(pos.y) + 0.5) * cell_size;
        let radius = cell_size * f64::from(0.30 + 0.30 * bolus.swell());
        ctx.set_global_alpha(if game.digestion.gut_view { 1.0 } else { 0.9 });
        ctx.set_fill_style_str(&format!("rgb({r},{g},{b})"));
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, radius, 0.0, std::f64::consts::TAU);
        ctx.fill();
        if game.digestion.gut_view {
            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(1.5);
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, radius + 1.5, 0.0, std::f64::consts::TAU);
            ctx.stroke();
            ctx.set_fill_style_str("#10240f");
            ctx.set_font("bold 11px 'Courier New', Courier, monospace");
            ctx.set_text_align("center");
            let _ = ctx.fill_text(
                &bolus.kind.glyph().to_string(),
                cx,
                cy + cell_size * 0.18,
            );
        }
        ctx.set_global_alpha(1.0);
    }
    if let Some(head) = positions.first()
        && is_visible(f64::from(head.x), f64::from(head.y))
    {
        let (dx, dy): (f64, f64) = match game.snake.direction {
            crate::snake::Direction::Up => (0.0, -1.0),
            crate::snake::Direction::Down => (0.0, 1.0),
            crate::snake::Direction::Left => (-1.0, 0.0),
            crate::snake::Direction::Right => (1.0, 0.0),
        };
        // Squash-and-stretch head right after eating.
        let (along, across) = game.anim.juice.head_squash();
        let head_r = f64::from(crate::anim::radius_at(0.0)) * cell_size;
        ctx.set_fill_style_str(&scene.snake_rgb(0, body.len()).to_css());
        ctx.begin_path();
        let _ = ctx.ellipse(
            (f64::from(head.x) + 0.5) * cell_size,
            (f64::from(head.y) + 0.5) * cell_size,
            head_r * f64::from(along),
            head_r * f64::from(across),
            dy.atan2(dx),
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
        let cx = (f64::from(head.x) + 0.5 + dx * 0.14) * cell_size;
        let cy = (f64::from(head.y) + 0.5 + dy * 0.14) * cell_size;
        for side in [-1.0f64, 1.0] {
            let ex = cx + dy.abs() * side * cell_size * 0.18;
            let ey = cy + dx.abs() * side * cell_size * 0.18;
            ctx.set_fill_style_str("#FFFFFF");
            ctx.begin_path();
            let _ = ctx.arc(ex, ey, cell_size * 0.13, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.set_fill_style_str("#000000");
            ctx.begin_path();
            // Pupils dilate with the posture: wide when Alert or
            // Umbral, pinpoints while basking.
            let pupil = match game.serpent.posture {
                crate::game::Posture::Alert | crate::game::Posture::Umbral => 0.095,
                crate::game::Posture::Basking | crate::game::Posture::Exhausted => 0.045,
                _ => 0.07,
            };
            let _ = ctx.arc(
                ex + dx * cell_size * 0.05,
                ey + dy * cell_size * 0.05,
                cell_size * pupil,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }
        // Tongue flick (see serpent.rs): a forked red tongue
        // tasting the cell ahead, paced by posture.
        if game.serpent.tongue_out() {
            let base_x = (f64::from(head.x) + 0.5 + dx * 0.42) * cell_size;
            let base_y = (f64::from(head.y) + 0.5 + dy * 0.42) * cell_size;
            let tip_x = (f64::from(head.x) + 0.5 + dx * 0.95) * cell_size;
            let tip_y = (f64::from(head.y) + 0.5 + dy * 0.95) * cell_size;
            ctx.set_stroke_style_str("#eb465a");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(base_x, base_y);
            ctx.line_to(tip_x, tip_y);
            for side in [-1.0f64, 1.0] {
                ctx.move_to(tip_x, tip_y);
                ctx.line_to(
                    tip_x + (dx * 0.16 + dy.abs() * side * 0.13) * cell_size,
                    tip_y + (dy * 0.16 + dx.abs() * side * 0.13) * cell_size,
                );
            }
            ctx.stroke();
        }
    }

    // Coilcraft guard/phase ring around the head: cyan armour while
    // the guard holds, pale green while phasing (see coilcraft.rs).
    if (game.coilcraft.guard_active() || game.coilcraft.phase_active())
        && let Some(head) = positions.first()
        && is_visible(f64::from(head.x), f64::from(head.y))
    {
        ctx.set_global_alpha(0.85);
        ctx.set_stroke_style_str(if game.coilcraft.guard_active() {
            "#5fd4ff"
        } else {
            "#aef2bc"
        });
        ctx.set_line_width(2.5);
        ctx.begin_path();
        let _ = ctx.arc(
            (f64::from(head.x) + 0.5) * cell_size,
            (f64::from(head.y) + 0.5) * cell_size,
            cell_size * 0.62,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.stroke();
        ctx.set_global_alpha(1.0);
    }

    // Rising score popups, anchored where the event happened.
    for popup in &game.anim.juice.popups {
        let pos = popup.position();
        ctx.set_global_alpha(f64::from(popup.alpha()));
        ctx.set_fill_style_str(&popup.color.to_css());
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Popup font size is a small pixel count"
        )]
        let font_px = (13.0 * popup.scale()).round() as i32;
        ctx.set_font(&format!("bold {font_px}px 'Courier New', Courier, monospace"));
        ctx.set_text_align("center");
        let _ = ctx.fill_text(
            &popup.text,
            (f64::from(pos.x) + 0.5) * cell_size,
            (f64::from(pos.y) + 0.5) * cell_size,
        );
    }
    ctx.set_global_alpha(1.0);

    // Draw player2 in an accent gradient
    if let Some(p2) = &game.player2 {
        let p2_len = p2.body.len();
        for (i, part) in p2.body.iter().enumerate() {
            if part.x < game.width
                && part.y < game.height
                && is_visible(f64::from(part.x), f64::from(part.y))
            {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Segment ratio does not need exact precision"
                )]
                let t = if p2_len > 1 {
                    i as f32 / (p2_len - 1) as f32
                } else {
                    0.0
                };
                let color = scene.palette.accent.lerp(scene.palette.border_a, t);
                ctx.set_fill_style_str(&color.to_css());
                let inset = cell_size * 0.08;
                ctx.fill_rect(
                    f64::from(part.x) * cell_size + inset,
                    f64::from(part.y) * cell_size + inset,
                    cell_size - inset * 2.0,
                    cell_size - inset * 2.0,
                );
            }
        }
    }

    ctx.restore();

    // Full-board flash (damage/level-up/victory), above the board but
    // below the HUD text.
    if let Some(flash) = &game.anim.juice.flash {
        ctx.set_global_alpha(f64::from(flash.strength()));
        ctx.set_fill_style_str(&flash.color.to_css());
        ctx.fill_rect(
            0.0,
            0.0,
            f64::from(game.width) * cell_size,
            f64::from(game.height) * cell_size,
        );
        ctx.set_global_alpha(1.0);
    }

    // Draw overlays and texts
    ctx.set_fill_style_str("#FFFFFF");
    ctx.set_font("16px 'Courier New', Courier, monospace");
    ctx.set_text_align("left");

    // Focus HUD (see `hud_focus.rs`): prioritised segments inside
    // an 80-column budget on their own lines, instead of one
    // concatenated strip running off the canvas. Tab cycles
    // Focus/Full/Minimal.
    let hud_strip = game
        .hud_focus
        .layout_for_display(
            &game.hud_segments(),
            crate::game::HUD_DEFAULT_BUDGET,
            game.sim_tick,
        )
        .lines;
    let _ = ctx.fill_text(
        &format!("Score: {}  Lives: {}", game.score, game.lives),
        cell_size,
        cell_size * 1.5,
    );
    if !hud_strip.is_empty() {
        ctx.set_font("12px 'Courier New', Courier, monospace");
        for (index, line) in hud_strip.iter().enumerate() {
            let _ = ctx.fill_text(
                line,
                cell_size,
                cell_size * (2.6 + index as f64 * 1.1),
            );
        }
        ctx.set_font("16px 'Courier New', Courier, monospace");
    }
    if game.stats.accessibility.narration
        && let Some(ticker) = game.announcer.hud_label()
    {
        ctx.set_font("12px 'Courier New', Courier, monospace");
        let _ = ctx.fill_text(&ticker, cell_size, cell_size * 4.8);
        ctx.set_font("16px 'Courier New', Courier, monospace");
    }

    ctx.set_text_align("center");
    let center_x = (f64::from(game.width) * cell_size) / 2.0;
    let center_y = (f64::from(game.height) * cell_size) / 2.0;

    match game.state {
        GameState::Menu => draw_menu_overlay(game, ctx, center_x),
        GameState::ExpeditionMap => draw_expedition_overlay(game, ctx, center_x),
        GameState::ReplayTheater => draw_replay_overlay(game, ctx, center_x),
        GameState::SeedEntry => draw_seed_overlay(game, ctx, center_x),
        GameState::Academy => draw_academy_overlay(game, ctx, center_x),
        GameState::Paused => {
            let _ = ctx.fill_text("--- PAUSED ---", center_x, center_y - 10.0);
            let _ = ctx.fill_text("Press 'p' to Resume", center_x, center_y + 10.0);
        },
        GameState::GameOver => {
            // Chronicle debrief (see chronicle.rs): one bounded
            // page in a panel; `C` turns it. The old summary wall
            // overran the fixed retry hint after eight lines.
            let details = game.chronicle_detail_lines();
            let pages = game
                .chronicle
                .page_count(&details, crate::game::PAGE_WIDTH);
            let lines = game
                .chronicle
                .page_lines(&details, crate::game::PAGE_WIDTH);
            let panel_x = center_x - 230.0;
            let panel_y = center_y - 144.0;
            ctx.set_fill_style_str("rgba(8,10,18,0.92)");
            ctx.fill_rect(panel_x, panel_y, 460.0, 288.0);
            ctx.set_stroke_style_str("#E8C766");
            ctx.stroke_rect(panel_x, panel_y, 460.0, 288.0);
            ctx.set_text_align("left");
            ctx.set_fill_style_str("#FF5555");
            ctx.set_font("bold 18px 'Courier New', Courier, monospace");
            let _ = ctx.fill_text("GAME OVER", panel_x + 16.0, panel_y + 26.0);
            ctx.set_fill_style_str("#FFFFFF");
            ctx.set_font("14px 'Courier New', Courier, monospace");
            let cause = crate::game::truncate_to_width(&game.death_message, 34);
            let _ = ctx.fill_text(&cause, panel_x + 140.0, panel_y + 26.0);
            for (i, line) in lines.iter().take(12).enumerate() {
                ctx.set_fill_style_str(if i == 0 {
                    "#7DE8FF"
                } else if i <= 2 {
                    "#FFFFFF"
                } else {
                    "#C9CED6"
                });
                let offset = 52.0 + f64::from(u16::try_from(i).unwrap_or(0)) * 17.0;
                let _ = ctx.fill_text(line, panel_x + 16.0, panel_y + offset);
            }
            ctx.set_fill_style_str("#7DE8FF");
            let _ = ctx.fill_text(
                &format!(
                    "c page {}/{} · r retry · n new · t replay",
                    game.chronicle.page + 1,
                    pages
                ),
                panel_x + 16.0,
                panel_y + 272.0,
            );
            ctx.set_text_align("center");
        },
        _ => {},
    }
}
