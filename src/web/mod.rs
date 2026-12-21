pub mod ui;

use crate::game::{Game, GameState};
use crate::snake::Direction;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WebAction {
    Move(Direction, u8),
    Primary,
    StartPause,
    ToggleBot,
    Restart,
    Laser(u8),
}

fn apply_action(game: &mut Game, action: WebAction) {
    match action {
        WebAction::Move(direction, player) => game.handle_input(direction, player),
        WebAction::Primary => match game.state {
            GameState::Menu => game.state = GameState::Playing,
            GameState::Playing => game.shoot_laser(1),
            _ => {},
        },
        WebAction::StartPause => match game.state {
            GameState::Menu => game.state = GameState::Playing,
            GameState::GameOver => game.reset(),
            GameState::Playing => game.state = GameState::Paused,
            GameState::Paused => game.state = GameState::Playing,
            _ => {},
        },
        WebAction::ToggleBot => {
            game.auto_pilot = !game.auto_pilot;
            if game.auto_pilot {
                game.used_bot_this_session = true;
            }
        },
        WebAction::Restart => game.reset(),
        WebAction::Laser(player) => {
            if game.state == GameState::Playing {
                game.shoot_laser(player);
            }
        },
    }
}

fn key_action(key: &str) -> Option<WebAction> {
    match key {
        "w" | "W" => Some(WebAction::Move(Direction::Up, 1)),
        "s" | "S" => Some(WebAction::Move(Direction::Down, 1)),
        "a" | "A" => Some(WebAction::Move(Direction::Left, 1)),
        "d" | "D" => Some(WebAction::Move(Direction::Right, 1)),
        "ArrowUp" => Some(WebAction::Move(Direction::Up, 2)),
        "ArrowDown" => Some(WebAction::Move(Direction::Down, 2)),
        "ArrowLeft" => Some(WebAction::Move(Direction::Left, 2)),
        "ArrowRight" => Some(WebAction::Move(Direction::Right, 2)),
        " " => Some(WebAction::Primary),
        "p" | "P" => Some(WebAction::StartPause),
        "t" | "T" => Some(WebAction::ToggleBot),
        "r" | "R" => Some(WebAction::Restart),
        "Enter" => Some(WebAction::Laser(2)),
        _ => None,
    }
}

fn bind_button(
    document: &web_sys::Document,
    id: &str,
    game: &Rc<RefCell<Game>>,
    action: WebAction,
) -> Result<(), JsValue> {
    let button = document
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("missing #{id}")))?;
    let game = game.clone();
    let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::Event| {
        event.prevent_default();
        apply_action(&mut game.borrow_mut(), action);
    });
    button.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())?;
    closure.forget();
    Ok(())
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

    let canvas = document.create_element("canvas")?.dyn_into::<web_sys::HtmlCanvasElement>()?;
    canvas.set_id("game-canvas");
    canvas.set_attribute("aria-label", "Snake game board")?;
    canvas.set_width(40 * 15);
    canvas.set_height(20 * 15);

    container.set_inner_html("");
    container.append_child(&canvas)?;

    let ctx = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("canvas 2D context is unavailable"))?
        .dyn_into::<web_sys::CanvasRenderingContext2d>()?;

    let game =
        Game::new(40, 20, false, 'O', crate::game::Theme::Classic, crate::game::Difficulty::Normal);
    let game = Rc::new(RefCell::new(game));

    for (id, action) in [
        ("control-up", WebAction::Move(Direction::Up, 1)),
        ("control-down", WebAction::Move(Direction::Down, 1)),
        ("control-left", WebAction::Move(Direction::Left, 1)),
        ("control-right", WebAction::Move(Direction::Right, 1)),
        ("control-start", WebAction::StartPause),
        ("control-laser", WebAction::Laser(1)),
        ("control-bot", WebAction::ToggleBot),
        ("control-restart", WebAction::Restart),
    ] {
        bind_button(&document, id, &game, action)?;
    }

    {
        let game = game.clone();
        let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::KeyboardEvent| {
            let key = event.key();
            if let Some(action) = key_action(&key) {
                event.prevent_default();
                apply_action(&mut game.borrow_mut(), action);
            }
        });
        document.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())?;
        closure.forget();
    }

    ui::draw(&game.borrow(), &ctx);

    let f = Rc::new(RefCell::new(None));
    let g = f.clone();
    let mut last_time = window
        .performance()
        .ok_or_else(|| JsValue::from_str("performance API is unavailable"))?
        .now();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move |time: f64| {
        let mut game_ref = game.borrow_mut();
        let delta = time - last_time;
        if delta > 100.0 {
            if game_ref.state == GameState::Playing {
                game_ref.update();
            }
            ui::draw(&game_ref, &ctx);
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

#[cfg(test)]
mod tests {
    use super::{WebAction, apply_action, key_action};
    use crate::game::{Difficulty, Game, GameState, Theme};
    use crate::snake::{Direction, Point, Snake};

    fn test_game() -> Game {
        let mut game = Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal);
        game.state = GameState::Menu;
        game
    }

    #[test]
    fn keyboard_mapping_covers_both_players_and_actions() {
        assert_eq!(key_action("w"), Some(WebAction::Move(Direction::Up, 1)));
        assert_eq!(key_action("ArrowLeft"), Some(WebAction::Move(Direction::Left, 2)));
        assert_eq!(key_action(" "), Some(WebAction::Primary));
        assert_eq!(key_action("p"), Some(WebAction::StartPause));
        assert_eq!(key_action("t"), Some(WebAction::ToggleBot));
        assert_eq!(key_action("r"), Some(WebAction::Restart));
        assert_eq!(key_action("Enter"), Some(WebAction::Laser(2)));
        assert_eq!(key_action("unknown"), None);
    }

    #[test]
    fn start_pause_supports_menu_pause_resume_and_game_over() {
        let mut game = test_game();
        apply_action(&mut game, WebAction::StartPause);
        assert!(game.state == GameState::Playing);
        apply_action(&mut game, WebAction::StartPause);
        assert!(game.state == GameState::Paused);
        apply_action(&mut game, WebAction::StartPause);
        assert!(game.state == GameState::Playing);
        game.state = GameState::GameOver;
        apply_action(&mut game, WebAction::StartPause);
        assert!(game.state == GameState::Playing);
    }

    #[test]
    fn primary_action_starts_then_fires() {
        let mut game = test_game();
        apply_action(&mut game, WebAction::Primary);
        assert!(game.state == GameState::Playing);
        assert!(game.lasers.is_empty());
        apply_action(&mut game, WebAction::Primary);
        assert_eq!(game.lasers.len(), 1);
        assert_eq!(game.lasers[0].player, 1);
    }

    #[test]
    fn laser_action_only_fires_during_active_play() {
        let mut game = test_game();
        apply_action(&mut game, WebAction::Laser(1));
        assert!(game.lasers.is_empty());
        apply_action(&mut game, WebAction::StartPause);
        apply_action(&mut game, WebAction::Laser(1));
        assert_eq!(game.lasers.len(), 1);
        apply_action(&mut game, WebAction::StartPause);
        apply_action(&mut game, WebAction::Laser(1));
        assert_eq!(game.lasers.len(), 1);
    }

    #[test]
    fn bot_action_marks_the_session_as_bot_assisted() {
        let mut game = test_game();
        apply_action(&mut game, WebAction::ToggleBot);
        assert!(game.auto_pilot);
        assert!(game.used_bot_this_session);
        apply_action(&mut game, WebAction::StartPause);
        assert!(game.state == GameState::Playing);
        assert!(game.auto_pilot);
        apply_action(&mut game, WebAction::ToggleBot);
        assert!(!game.auto_pilot);
        assert!(game.used_bot_this_session);
    }

    #[test]
    fn restart_resets_the_current_run() {
        let mut game = test_game();
        game.state = GameState::Paused;
        game.score = 500;
        apply_action(&mut game, WebAction::Restart);
        assert!(game.state == GameState::Playing);
        assert_eq!(game.score, 0);
    }

    #[test]
    fn move_actions_reach_the_requested_player() {
        let mut game = test_game();
        game.player2 = Some(Snake::new(Point {
            x: 5,
            y: 5,
        }));
        apply_action(&mut game, WebAction::Move(Direction::Left, 1));
        apply_action(&mut game, WebAction::Move(Direction::Right, 2));
        assert_eq!(game.snake.direction_queue.back(), Some(&Direction::Left));
        assert_eq!(
            game.player2.as_ref().and_then(|player| player.direction_queue.back()),
            Some(&Direction::Right)
        );
    }
}
