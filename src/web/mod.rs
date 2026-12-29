pub mod audio;
pub mod ui;

use crate::game::{Game, GameState, MenuInput};
use crate::snake::Direction;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

fn handle_menu_key(event: &web_sys::KeyboardEvent, game: &mut Game) {
    let key = event.key();
    if !game.menu_search_active && matches!(key.as_str(), "y" | "Y") {
        game.open_replay_theater(GameState::Menu);
        event.prevent_default();
        return;
    }
    if !game.menu_search_active && matches!(key.as_str(), "t" | "T") {
        game.auto_pilot = !game.auto_pilot;
        if game.auto_pilot {
            game.used_bot_this_session = true;
        }
        event.prevent_default();
        return;
    }

    let input = match key.as_str() {
        "ArrowUp" => Some(MenuInput::Up),
        "ArrowDown" => Some(MenuInput::Down),
        "w" | "W" if !game.menu_search_active => Some(MenuInput::Up),
        "s" | "S" if !game.menu_search_active => Some(MenuInput::Down),
        "Enter" => Some(MenuInput::Activate),
        " " if game.menu_search_active => Some(MenuInput::Character(' ')),
        " " => Some(MenuInput::Activate),
        "/" if game.menu_search_active => Some(MenuInput::Character('/')),
        "/" => Some(MenuInput::Search),
        "Backspace" => Some(MenuInput::Backspace),
        "Escape" => Some(MenuInput::Escape),
        _ if game.menu_search_active && key.chars().count() == 1 => {
            key.chars().next().map(MenuInput::Character)
        },
        _ => None,
    };

    if let Some(input) = input {
        event.prevent_default();
        if let Some(action) = game.handle_menu_input(input, true) {
            game.activate_menu_action(action);
        }
    }
}

#[wasm_bindgen(start)]
#[expect(clippy::missing_panics_doc, clippy::missing_errors_doc)]
pub fn run() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");

    let container = document
        .get_element_by_id("game-container")
        .expect("should have #game-container on the page")
        .dyn_into::<web_sys::HtmlElement>()?;

    // Create canvas
    let canvas = document.create_element("canvas")?.dyn_into::<web_sys::HtmlCanvasElement>()?;

    // Set canvas size (cell size = 15 pixels)
    canvas.set_width(40 * 15);
    canvas.set_height(20 * 15);

    container.set_inner_html(""); // Clear loading text
    container.append_child(&canvas)?;

    let ctx = canvas.get_context("2d")?.unwrap().dyn_into::<web_sys::CanvasRenderingContext2d>()?;

    let game = Game::new_with_persistence(
        40,
        20,
        false,
        'O',
        crate::game::Theme::Classic,
        crate::game::Difficulty::Normal,
    );

    let game = Rc::new(RefCell::new(game));
    let web_audio = Rc::new(RefCell::new(audio::WebAudio::new()));
    let ctx = Rc::new(RefCell::new(ctx));
    let doc = Rc::new(RefCell::new(document));

    // Setup keyboard listener
    {
        let game = game.clone();
        let web_audio = web_audio.clone();
        let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::KeyboardEvent| {
            web_audio.borrow_mut().unlock();
            let mut game = game.borrow_mut();
            if matches!(event.key().as_str(), "m" | "M")
                && matches!(game.state, GameState::Playing | GameState::Paused)
            {
                web_audio.borrow_mut().toggle_muted();
            }
            if game.state == GameState::Menu {
                handle_menu_key(&event, &mut game);
                return;
            }
            if game.state == GameState::ExpeditionMap {
                use crate::game::ExpeditionInput;
                let input = match event.key().as_str() {
                    "ArrowLeft" | "ArrowUp" | "a" | "A" | "w" | "W" => {
                        Some(ExpeditionInput::Previous)
                    },
                    "ArrowRight" | "ArrowDown" | "d" | "D" | "s" | "S" => {
                        Some(ExpeditionInput::Next)
                    },
                    "Enter" | " " => Some(ExpeditionInput::Activate),
                    "q" | "Q" | "Escape" | "Backspace" => Some(ExpeditionInput::Back),
                    _ => None,
                };
                if let Some(input) = input {
                    event.prevent_default();
                    game.handle_expedition_input(input);
                }
                return;
            }
            if game.state == GameState::Academy {
                use crate::game::AcademyInput;
                let input = match event.key().as_str() {
                    "ArrowUp" | "w" | "W" => Some(AcademyInput::Previous),
                    "ArrowDown" | "s" | "S" => Some(AcademyInput::Next),
                    "Enter" | " " => Some(AcademyInput::Activate),
                    "q" | "Q" | "Escape" => Some(AcademyInput::Back),
                    _ => None,
                };
                if let Some(input) = input {
                    event.prevent_default();
                    game.handle_academy_input(input);
                }
                return;
            }
            if game.state == GameState::SeedEntry {
                use crate::game::SeedEntryInput;
                let key = event.key();
                let input = match key.as_str() {
                    "Enter" => Some(SeedEntryInput::Submit),
                    "Escape" => Some(SeedEntryInput::Back),
                    "Backspace" => Some(SeedEntryInput::Backspace),
                    single if single.chars().count() == 1 => {
                        single.chars().next().map(SeedEntryInput::Char)
                    },
                    _ => None,
                };
                if let Some(input) = input {
                    event.prevent_default();
                    game.handle_seed_entry_input(input);
                }
                return;
            }
            if game.state == GameState::ReplayTheater {
                use crate::game::ReplayInput;
                let input = match event.key().as_str() {
                    " " | "k" | "K" | "Enter" => Some(ReplayInput::TogglePlay),
                    "ArrowLeft" | "h" | "H" => Some(ReplayInput::StepBack),
                    "ArrowRight" | "l" | "L" => Some(ReplayInput::StepForward),
                    "," => Some(ReplayInput::SeekBack),
                    "." => Some(ReplayInput::SeekForward),
                    "ArrowUp" => Some(ReplayInput::SpeedUp),
                    "ArrowDown" => Some(ReplayInput::SpeedDown),
                    "n" | "N" => Some(ReplayInput::NextHighlight),
                    "p" | "P" => Some(ReplayInput::PrevHighlight),
                    "Tab" => Some(ReplayInput::SwitchSlot),
                    "r" | "R" => Some(ReplayInput::Restart),
                    "q" | "Q" | "Escape" | "Backspace" => Some(ReplayInput::Back),
                    _ => None,
                };
                if let Some(input) = input {
                    event.prevent_default();
                    game.handle_replay_input(input);
                }
                return;
            }
            match event.key().as_str() {
                "w" | "W" => {
                    game.handle_input(Direction::Up, 1);
                },
                "s" | "S" => {
                    game.handle_input(Direction::Down, 1);
                },
                "a" | "A" => {
                    game.handle_input(Direction::Left, 1);
                },
                "d" | "D" => {
                    game.handle_input(Direction::Right, 1);
                },
                "ArrowUp" => {
                    game.handle_input(Direction::Up, 2);
                },
                "ArrowDown" => {
                    game.handle_input(Direction::Down, 2);
                },
                "ArrowLeft" => {
                    game.handle_input(Direction::Left, 2);
                },
                "ArrowRight" => {
                    game.handle_input(Direction::Right, 2);
                },
                "Enter" => {
                    game.shoot_laser(2);
                },
                " " => {
                    if game.state == GameState::Playing {
                        game.shoot_laser(1);
                    }
                },
                "t" | "T" if matches!(game.state, GameState::GameOver | GameState::GameWon) => {
                    let from = game.state;
                    game.open_replay_theater(from);
                },
                "c" | "C" if game.state == GameState::GameOver => {
                    game.cycle_chronicle_page();
                },
                "t" | "T" => {
                    game.auto_pilot = !game.auto_pilot;
                    if game.auto_pilot {
                        game.used_bot_this_session = true;
                    }
                },
                "r" | "R" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.toggle_reflex();
                    } else if game.state == GameState::GameOver {
                        if game.mode == crate::game::GameMode::Campaign
                            && !game.stats.expedition.active
                        {
                            game.open_expedition_map();
                        } else {
                            game.retry_seed();
                        }
                    }
                },
                "n" | "N" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_scent_view();
                    } else if game.state == GameState::GameOver {
                        if game.mode == crate::game::GameMode::Campaign
                            && !game.stats.expedition.active
                        {
                            game.open_expedition_map();
                        } else {
                            game.new_seed_run();
                        }
                    }
                },
                "`" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_terrain_view();
                    }
                },
                "l" | "L" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_water_view();
                    }
                },
                ";" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_flora_view();
                    }
                },
                "'" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_wind_view();
                    }
                },
                "." => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_thermal_view();
                    }
                },
                "\\" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_echo_view();
                    }
                },
                "," => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_decay_view();
                    }
                },
                "-" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_fire_view();
                    }
                },
                "=" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_mycelium_view();
                    }
                },
                "[" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_pollinator_view();
                    }
                },
                "]" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_aviary_view();
                    }
                },
                "{" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_dew_view();
                    }
                },
                "*" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_firefly_view();
                    }
                },
                "~" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_tide_view();
                    }
                },
                "+" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_butterfly_view();
                    }
                },
                "(" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_frog_view();
                    }
                },
                ")" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_dragonfly_view();
                    }
                },
                "_" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_snail_view();
                    }
                },
                "!" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_hedgehog_view();
                    }
                },
                "@" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_cricket_view();
                    }
                },
                "#" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_owl_view();
                    }
                },
                "^" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_deer_view();
                    }
                },
                "}" => {
                    if matches!(
                        game.state,
                        GameState::Playing | GameState::Paused
                    ) {
                        game.toggle_burrow_view();
                    }
                },
                "p" | "P" => {
                    if game.state == GameState::Playing {
                        game.state = GameState::Paused;
                    } else if game.state == GameState::Paused {
                        game.state = GameState::Playing;
                    }
                }
                "v" | "V" => {
                    if game.state == GameState::Playing {
                        game.open_next_interrupt();
                    }
                }
                "b" | "B" => {
                    if game.state == GameState::Playing {
                        game.cycle_decision_deck();
                    }
                }
                "Tab" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        event.prevent_default();
                        game.cycle_hud_mode();
                    }
                }
                "y" | "Y" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.cycle_wayfinder();
                    }
                }
                "k" | "K" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.toggle_territory();
                    }
                }
                "h" | "H" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.toggle_hunt_markers();
                    }
                }
                "j" | "J" => {
                    if game.state == GameState::Playing {
                        game.attune_season();
                    }
                }
                "o" | "O" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.toggle_gut_view();
                    }
                }
                "u" | "U" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.toggle_shadow_view();
                    }
                }
                "i" | "I" => {
                    if matches!(game.state, GameState::Playing | GameState::Paused) {
                        game.cycle_calm_mode();
                    }
                }
                "f" | "F" => {
                    if game.state == GameState::Playing {
                        game.toggle_sprint();
                    }
                }
                "g" | "G" => {
                    if game.state == GameState::Playing {
                        game.cast_coilcraft(crate::game::CoilAbility::CoilGuard);
                    }
                }
                "x" | "X" => {
                    if game.state == GameState::Playing {
                        game.cast_coilcraft(crate::game::CoilAbility::TailLash);
                    }
                }
                "c" | "C" => {
                    if game.state == GameState::Playing {
                        game.cast_coilcraft(crate::game::CoilAbility::ShedSkin);
                    }
                }
                "q" | "Q" => {
                    if game.state == GameState::Playing && game.academy.is_active() {
                        game.abandon_lesson();
                    }
                }
                _ => {},
            }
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

        // Fixed-timestep simulation (10 ticks/s) with interpolated
        // rendering at display rate: the snake glides between ticks
        // instead of jumping cell to cell at 10 fps.
        const TICK_MS: f64 = 100.0;
        let delta = (time - last_time).clamp(0.0, 250.0);
        last_time = time;
        if game_ref.state == GameState::ReplayTheater {
            tick_accumulator += delta;
            while tick_accumulator >= TICK_MS {
                game_ref.tick_replay();
                tick_accumulator -= TICK_MS;
            }
        }
        if game_ref.state == GameState::Playing {
            tick_accumulator += delta;
            while tick_accumulator >= TICK_MS {
                game_ref.update();
                tick_accumulator -= TICK_MS;
                if game_ref.state != GameState::Playing {
                    tick_accumulator = 0.0;
                    break;
                }
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Alpha is a 0.0..=1.0 ratio"
            )]
            {
                game_ref.anim.alpha = (tick_accumulator / TICK_MS) as f32;
            }
        } else if game_ref.state != GameState::ReplayTheater {
            tick_accumulator = 0.0;
            game_ref.anim.alpha = 1.0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Frame delta in seconds fits f32"
        )]
        game_ref.anim.advance((delta / 1000.0) as f32);
        frame_audio.borrow_mut().pump(&mut game_ref);
        ui::draw(&game_ref, &ctx_ref);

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
