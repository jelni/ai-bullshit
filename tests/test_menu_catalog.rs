use snake_game::game::{
    Difficulty, Game, GameMode, GameState, MenuAction, MenuInput, Theme, filtered_menu_items,
    menu_page,
};

fn menu_game() -> Game {
    Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal)
}

#[test]
fn public_catalog_filters_and_pages_without_losing_selection() {
    let matches = filtered_menu_items("HAZARD", false);
    assert!(!matches.is_empty());
    assert!(matches.iter().all(|item| item.keywords.contains("hazard")));

    let page = menu_page("HAZARD", usize::MAX, false, 5);
    assert_eq!(page.total, matches.len());
    assert_eq!(page.selected, matches.len() - 1);
    assert_eq!(page.end(), matches.len());
    assert!(page.items.len() <= 5);
    assert!(page.start <= page.selected && page.selected < page.end());
}

#[test]
fn public_menu_input_starts_the_searched_mode() {
    let mut game = menu_game();
    let _ = game.handle_menu_input(MenuInput::Search, true);
    for character in "hornet".chars() {
        let _ = game.handle_menu_input(MenuInput::Character(character), true);
    }

    let action = game.handle_menu_input(MenuInput::Activate, true);
    assert_eq!(action, Some(MenuAction::Start(GameMode::HornetNest)));
    game.activate_menu_action(action.expect("selected mode"));

    assert_eq!(game.mode, GameMode::HornetNest);
    assert_eq!(game.state, GameState::Playing);
    assert_eq!(game.menu_query, "");
    assert_eq!(game.menu_selection, 0);
}

#[test]
fn web_catalog_excludes_terminal_utilities() {
    assert!(filtered_menu_items("settings", true).is_empty());
    let utilities = filtered_menu_items("settings", false);
    assert_eq!(utilities.len(), 1);
    assert_eq!(utilities[0].action, MenuAction::Open(GameState::Settings));
}

#[test]
fn selection_survives_opening_a_utility_screen() {
    let mut game = menu_game();
    let _ = game.handle_menu_input(MenuInput::Search, false);
    for character in "settings".chars() {
        let _ = game.handle_menu_input(MenuInput::Character(character), false);
    }
    let action = game.handle_menu_input(MenuInput::Activate, false);
    game.activate_menu_action(action.expect("settings action"));

    assert_eq!(game.state, GameState::Settings);
    assert_eq!(game.menu_query, "settings");
    game.state = GameState::Menu;
    assert_eq!(game.selected_menu_item(false).map(|item| item.label), Some("Settings"));
}
