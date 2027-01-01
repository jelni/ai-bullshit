pub mod audio;
pub mod ui;

use crate::audio::AudioEvent;
use crate::game::{Difficulty, Game, GameState, Theme};
use crate::keys::{Key, KeyAction, handle_key_event};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

/// Page configuration from the URL query string: the same options
/// the CLI takes as flags, e.g.
/// `?width=60&height=30&wrap=1&skin=@&theme=neon&difficulty=hard&bot=1`.
/// Accessibility env vars map to parameters of the same name
/// (`SNAKE_VISION`, `SNAKE_NARRATION`, `SNAKE_ASSIST_SPEED`,
/// `SNAKE_REDUCED_MOTION`), as does `vision` for `--vision`.
struct PageConfig {
    width: u16,
    height: u16,
    wrap: bool,
    skin: char,
    theme: Theme,
    difficulty: Difficulty,
    bot: bool,
    no_audio: bool,
    legacy_render: bool,
    params: Vec<(String, String)>,
}

impl PageConfig {
    fn from_query(search: &str) -> Self {
        let params: Vec<(String, String)> = search
            .trim_start_matches('?')
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                (key.to_string(), percent_decode(value))
            })
            .collect();
        let get = |name: &str| {
            params
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str())
        };
        let flag = |name: &str| matches!(get(name), Some("1" | "true" | "yes" | ""));
        let dimension = |name: &str, default: u16| {
            get(name)
                .and_then(|raw| raw.parse::<u16>().ok())
                .filter(|value| *value >= 10)
                .unwrap_or(default)
        };
        Self {
            width: dimension("width", 40),
            height: dimension("height", 20),
            wrap: flag("wrap"),
            skin: get("skin").and_then(|raw| raw.chars().next()).unwrap_or('█'),
            theme: get("theme").map_or(Theme::Classic, parse_theme),
            difficulty: get("difficulty").map_or(Difficulty::Normal, parse_difficulty),
            bot: flag("bot"),
            no_audio: flag("no-audio") || flag("no_audio"),
            legacy_render: flag("legacy-render") || flag("legacy_render"),
            params,
        }
    }

    fn get(&self, name: &str) -> Option<String> {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_theme(raw: &str) -> Theme {
    match raw.to_ascii_lowercase().as_str() {
        "dark" => Theme::Dark,
        "retro" => Theme::Retro,
        "neon" => Theme::Neon,
        "ocean" => Theme::Ocean,
        "matrix" => Theme::Matrix,
        "galactic" => Theme::Galactic,
        "premium" => Theme::Premium,
        "cyberpunk" => Theme::Cyberpunk,
        "rainbow" => Theme::Rainbow,
        "hacker" => Theme::Hacker,
        "blockchain" => Theme::Blockchain,
        "esports" => Theme::Esports,
        "solar" => Theme::Solar,
        "metaverse" => Theme::Metaverse,
        _ => Theme::Classic,
    }
}

fn parse_difficulty(raw: &str) -> Difficulty {
    match raw.to_ascii_lowercase().as_str() {
        "easy" => Difficulty::Easy,
        "hard" => Difficulty::Hard,
        "insane" => Difficulty::Insane,
        "god-mode" | "godmode" | "god_mode" => Difficulty::GodMode,
        _ => Difficulty::Normal,
    }
}

/// Frontend state the terminal loop keeps in locals: boss-key
/// overlay, death countdown, legacy text rendering, quit.
#[derive(Default)]
struct PageState {
    boss: bool,
    quit: bool,
    legacy_text: bool,
    countdown_until_ms: f64,
}


/// Handles the touch layer (index.html) drives: the same game,
/// page state, and audio the keyboard closure owns. Touch input
/// goes through `dispatch_key`, the exact path keyboard input
/// takes, so the shared `handle_key_event` sees no difference.
type TouchHandles = (
    Rc<RefCell<Game>>,
    Rc<RefCell<PageState>>,
    Rc<RefCell<audio::WebAudio>>,
);

thread_local! {
    static TOUCH: RefCell<Option<TouchHandles>> = const { RefCell::new(None) };
}

/// One key press from any frontend device: loop-level intercepts
/// (boss screen, J/M/L toggles, menu UI sounds) plus the shared
/// `handle_key_event`. Keyboard and touch both call this.
fn dispatch_key(
    key: Key,
    game: &Rc<RefCell<Game>>,
    page: &Rc<RefCell<PageState>>,
    web_audio: &Rc<RefCell<audio::WebAudio>>,
) {
    web_audio.borrow_mut().unlock();
    let mut page = page.borrow_mut();
    if page.quit {
        return;
    }
    if page.boss {
        // Any key returns from the boss screen, like the
        // terminal's press-enter-to-return.
        page.boss = false;
        return;
    }
    let mut game = game.borrow_mut();
    if key == Key::Char('j') || key == Key::Char('J') {
        if matches!(game.state, GameState::Playing | GameState::Paused) {
            game.anim.reduced_motion = !game.anim.reduced_motion;
            game.stats.accessibility.reduced_motion = game.anim.reduced_motion;
            game.save_stats();
            let message = if game.anim.reduced_motion {
                "Reduced motion on (J to re-enable juice)."
            } else {
                "Animation & juice on (J for reduced motion)."
            };
            game.chat_log
                .push_back((message.to_string(), crate::color::Color::Cyan));
        }
    } else if key == Key::Char('m') || key == Key::Char('M') {
        if matches!(game.state, GameState::Playing | GameState::Paused) {
            let muted = web_audio.borrow_mut().toggle_muted();
            game.chat_log.push_back((
                if muted {
                    "Audio muted (M to unmute).".to_string()
                } else {
                    "Audio on (M to mute).".to_string()
                },
                crate::color::Color::Cyan,
            ));
        }
    } else if key == Key::Char('l') || key == Key::Char('L') {
        if matches!(game.state, GameState::Playing | GameState::Paused) {
            page.legacy_text = !page.legacy_text;
            game.chat_log.push_back((
                if page.legacy_text {
                    "Legacy text rendering (L for canvas).".to_string()
                } else {
                    "Canvas rendering (L for legacy text).".to_string()
                },
                crate::color::Color::Cyan,
            ));
        }
    } else if game.state == GameState::Menu && !game.menu_search_active {
        match key {
            Key::Up | Key::Down | Key::Char('w' | 'W' | 's' | 'S') => {
                web_audio.borrow_mut().play_event(AudioEvent::UiMove);
            },
            Key::Enter | Key::Char(' ') => {
                web_audio.borrow_mut().play_event(AudioEvent::UiSelect);
            },
            Key::Esc => web_audio.borrow_mut().play_event(AudioEvent::UiBack),
            _ => {},
        }
    }
    match handle_key_event(key, &mut game) {
        KeyAction::Quit => {
            game.save_game();
            game.save_stats();
            page.quit = true;
        },
        KeyAction::BossKey => page.boss = true,
        KeyAction::Continue => {},
    }
}

/// Touch layer entry point: `key` is a `KeyboardEvent.key` value
/// (`"ArrowUp"`, `"Enter"`, `"Escape"`, `" "`, `"v"`, …), converted and
/// dispatched exactly like a physical key press.
#[wasm_bindgen]
pub fn touch_key(key: &str) {
    let Some(key) = Key::from_js(key) else {
        return;
    };
    TOUCH.with(|touch| {
        if let Some((game, page, web_audio)) = touch.borrow().as_ref() {
            dispatch_key(key, game, page, web_audio);
        }
    });
}

/// What the touch layer needs to render context-sensitive
/// controls: `State|offers=N|search=0/1|boss=0/1|quit=0/1`.
#[wasm_bindgen]
#[must_use]
pub fn touch_context() -> String {
    TOUCH.with(|touch| {
        let borrowed = touch.borrow();
        let Some((game, page, _)) = borrowed.as_ref() else {
            return "Loading|offers=0|search=0|boss=0|quit=0".to_string();
        };
        let game = game.borrow();
        let page = page.borrow();
        format!(
            "{:?}|offers={}|search={}|boss={}|quit={}",
            game.state,
            game.pending_interrupts.len(),
            u8::from(game.menu_search_active),
            u8::from(page.boss),
            u8::from(page.quit),
        )
    })
}

#[wasm_bindgen(start)]
#[expect(
    clippy::missing_panics_doc,
    clippy::missing_errors_doc,
    clippy::too_many_lines,
    reason = "Bootstrap wires config, canvas, input, and the frame loop"
)]
pub fn run() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let search = window
        .location()
        .search()
        .unwrap_or_default();
    let config = PageConfig::from_query(&search);

    let container = document
        .get_element_by_id("game-container")
        .expect("should have #game-container on the page")
        .dyn_into::<web_sys::HtmlElement>()?;

    // Create canvas (cell size = 15 CSS pixels, board from
    // config). The backing store scales with devicePixelRatio
    // (capped at 2) so the board stays sharp on phone screens;
    // CSS sizes the element responsively and the frame loop
    // applies the matching transform before drawing.
    let dpr = window.device_pixel_ratio().clamp(1.0, 2.0);
    let canvas = document.create_element("canvas")?.dyn_into::<web_sys::HtmlCanvasElement>()?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Board pixels times a clamped DPR fit u32"
    )]
    {
        canvas.set_width((f64::from(config.width) * 15.0 * dpr) as u32);
        canvas.set_height((f64::from(config.height) * 15.0 * dpr) as u32);
    }
    canvas.set_id("game-canvas");
    container.set_inner_html(""); // Clear loading text
    container.append_child(&canvas)?;

    let ctx = canvas.get_context("2d")?.unwrap().dyn_into::<web_sys::CanvasRenderingContext2d>()?;

    let mut game = Game::new_with_persistence(
        config.width,
        config.height,
        config.wrap,
        config.skin,
        config.theme,
        config.difficulty,
    );
    game.stats
        .accessibility
        .apply_env(|key| config.get(key));
    if let Some(raw) = config.get("vision") {
        if let Some(vision) = crate::accessibility::VisionMode::from_env_str(&raw) {
            game.stats.accessibility.vision = vision;
        }
    }
    game.anim.reduced_motion = game.stats.accessibility.reduced_motion;
    if config.bot {
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.state = GameState::Playing;
    }

    let game = Rc::new(RefCell::new(game));
    let web_audio = Rc::new(RefCell::new(audio::WebAudio::new()));
    if config.no_audio {
        web_audio.borrow_mut().set_muted(true);
    }
    let page = Rc::new(RefCell::new(PageState {
        legacy_text: config.legacy_render,
        ..PageState::default()
    }));
    TOUCH.with(|touch| {
        *touch.borrow_mut() = Some((game.clone(), page.clone(), web_audio.clone()));
    });
    let ctx = Rc::new(RefCell::new(ctx));
    let doc = Rc::new(RefCell::new(document));

    // Keyboard: the same shared handler the terminal uses, plus
    // the loop-level keys the terminal loop intercepts (J reduced
    // motion, M mute, L legacy renderer, menu UI sounds).
    {
        let game = game.clone();
        let web_audio = web_audio.clone();
        let page = page.clone();
        let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::KeyboardEvent| {
            let Some(key) = Key::from_js(&event.key()) else {
                return;
            };
            // F12 toggles the Platypus Engine
            // marks, F13 the Pangolin Engine
            // marks, F14 the Chameleon Engine
            // marks, F15 the Axolotl Engine
            // marks, F16 the Capybara Engine
            // marks, F17 the Meerkat Engine
            // marks, F18 the Kangaroo Engine
            // marks, F19 the Wombat Engine
            // marks, F20 the Echidna Engine
            // marks, and F21 the Koala Engine
            // marks, F22 the Bilby Engine
            // marks, F23 the Quokka Engine marks,
            // and F24 the Sugar Glider Engine
            // marks (the Devil Engine toggles on
            // 'm', the Numbat Engine on F25, the
            // Quoll Engine on F26, and the
            // Bandicoot Engine on F27, F1-F26
            // all taken), so all are
            // preventDefaulted
            // like every other game key instead
            // of opening devtools.
            event.prevent_default();
            dispatch_key(key, &game, &page, &web_audio);
        });
        doc.borrow()
            .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())?;
        closure.forget();
    }

    // Game loop
    let f = Rc::new(RefCell::new(None));
    let g = f.clone();

    let mut last_time = window.performance().unwrap().now();
    let mut tick_accumulator = 0.0f64;
    let frame_audio = web_audio.clone();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move |time: f64| {
        let mut game_ref = game.borrow_mut();
        let ctx_ref = ctx.borrow();
        let mut page_ref = page.borrow_mut();

        let delta = (time - last_time).clamp(0.0, 250.0);
        last_time = time;

        let canvas_w = f64::from(game_ref.width) * 15.0;
        let canvas_h = f64::from(game_ref.height) * 15.0;
        let _ = ctx_ref.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

        if page_ref.quit {
            ui::draw_boss_screen(&ctx_ref, canvas_w, canvas_h);
            ctx_ref.set_fill_style_str("#000000");
            ctx_ref.fill_rect(0.0, 0.0, canvas_w, canvas_h);
            ctx_ref.set_fill_style_str("#FFFFFF");
            ctx_ref.set_font("16px 'Courier New', Courier, monospace");
            ctx_ref.set_text_align("center");
            let _ = ctx_ref.fill_text(
                "Game saved. Reload the page to play again.",
                canvas_w / 2.0,
                canvas_h / 2.0,
            );
            request_animation_frame(f.borrow().as_ref().unwrap());
            return;
        }
        if page_ref.boss {
            ui::draw_boss_screen(&ctx_ref, canvas_w, canvas_h);
            request_animation_frame(f.borrow().as_ref().unwrap());
            return;
        }

        if game_ref.state != GameState::Playing {
            game_ref.shift_timers(std::time::Duration::from_secs_f64(delta / 1000.0));
        }

        // Death countdown: freeze play for 3 seconds, like the
        // terminal's blocking 3…2…1.
        if game_ref.state == GameState::Playing && game_ref.just_died {
            game_ref.just_died = false;
            page_ref.countdown_until_ms = time + 3000.0;
        }
        let counting_down = time < page_ref.countdown_until_ms;

        // Fixed-timestep simulation at the shared tick rate
        // (difficulty/planet/gear/assist aware, same as the CLI)
        // with interpolated rendering at display rate.
        let tick_ms = game_ref.tick_rate_ms();
        if !counting_down
            && matches!(
                game_ref.state,
                GameState::Playing | GameState::ReplayTheater
            )
        {
            tick_accumulator += delta;
            while tick_accumulator >= tick_ms {
                if game_ref.state == GameState::ReplayTheater {
                    game_ref.tick_replay();
                } else {
                    game_ref.update();
                }
                tick_accumulator -= tick_ms;
                if !matches!(
                    game_ref.state,
                    GameState::Playing | GameState::ReplayTheater
                ) {
                    tick_accumulator = 0.0;
                    break;
                }
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Alpha is a 0.0..=1.0 ratio"
            )]
            {
                game_ref.anim.alpha = (tick_accumulator / tick_ms) as f32;
            }
        } else {
            tick_accumulator = 0.0;
            game_ref.anim.alpha = 1.0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Frame delta in seconds fits f32"
        )]
        game_ref.anim.advance((delta / 1000.0) as f32);
        frame_audio.borrow_mut().pump(&mut game_ref);
        ui::draw(&game_ref, &ctx_ref, page_ref.legacy_text);
        if counting_down {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Countdown is 1..=3"
            )]
            let count = ((page_ref.countdown_until_ms - time) / 1000.0).ceil() as u32;
            ui::draw_countdown_screen(&ctx_ref, canvas_w, canvas_h, count.clamp(1, 3));
        }

        request_animation_frame(f.borrow().as_ref().unwrap());
    }) as Box<dyn FnMut(f64)>));

    request_animation_frame(g.borrow().as_ref().unwrap());

    Ok(())
}

fn request_animation_frame(f: &Closure<dyn FnMut(f64)>) {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register `requestAnimationFrame` OK");
}
