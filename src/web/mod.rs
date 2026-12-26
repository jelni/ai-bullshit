pub mod audio;
pub mod ui;

use crate::game::{Game, GameState, MenuInput};
use crate::snake::Direction;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

fn handle_menu_key(event: &web_sys::KeyboardEvent, game: &mut Game) {
    let key = event.key();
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
                "t" | "T" => {
                    game.auto_pilot = !game.auto_pilot;
                    if game.auto_pilot {
                        game.used_bot_this_session = true;
                    }
                },
                "r" | "R" => {
                    if game.state == GameState::GameOver {
                        game.reset();
                    }
                },
                "p" | "P" => {
                    if game.state == GameState::Playing {
                        game.state = GameState::Paused;
                    } else if game.state == GameState::Paused {
                        game.state = GameState::Playing;
                    }
                },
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
    let frame_audio = web_audio.clone();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move |time: f64| {
        let mut game_ref = game.borrow_mut();
        let ctx_ref = ctx.borrow();

        let delta = time - last_time;
        if delta > 100.0 {
            // 10 FPS
            if game_ref.state == GameState::Playing {
                game_ref.update();
            }
            frame_audio.borrow_mut().pump(&mut game_ref);
            ui::draw(&game_ref, &ctx_ref);
            last_time = time;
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
