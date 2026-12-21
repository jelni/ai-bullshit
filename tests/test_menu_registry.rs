use snake_game::game::{
    Difficulty, Game, GameMode, GameState, MENU_ENTRIES, MenuAction, MenuEntry, Theme,
    menu_window_start,
};
use snake_game::snake::Point;
use std::collections::HashSet;

fn make_game() -> Game {
    Game::new(60, 60, false, 'x', Theme::Classic, Difficulty::Normal)
}

fn entry(label: &str) -> &'static MenuEntry {
    MENU_ENTRIES
        .iter()
        .find(|entry| entry.label == label)
        .unwrap_or_else(|| panic!("missing menu entry: {label}"))
}

fn activate(label: &str, game: &mut Game) {
    game.menu_selection = MENU_ENTRIES
        .iter()
        .position(|entry| entry.label == label)
        .unwrap_or_else(|| panic!("missing menu entry: {label}"));
    game.activate_menu_selection();
}

#[test]
fn registry_labels_and_modes_are_unique() {
    let mut labels = HashSet::new();
    let mut modes = HashSet::new();
    for entry in MENU_ENTRIES {
        assert!(labels.insert(entry.label), "duplicate label: {}", entry.label);
        if let MenuAction::Mode(mode) = entry.action {
            assert!(modes.insert(mode), "duplicate mode for {}", entry.label);
        }
    }
    assert_ne!(MENU_ENTRIES, []);
}

#[test]
fn visible_labels_keep_their_intended_actions() {
    let expected = [
        ("Event Horizon Mode", MenuAction::Mode(GameMode::EventHorizon)),
        ("Infection", MenuAction::Mode(GameMode::Infection)),
        ("Inferno Mode", MenuAction::Mode(GameMode::Inferno)),
        ("Minefield Mode", MenuAction::Mode(GameMode::Minefield)),
        ("Laser Grid", MenuAction::Mode(GameMode::LaserGrid)),
        ("Tsunami Mode", MenuAction::Mode(GameMode::Tsunami)),
        ("Warp Mode", MenuAction::Mode(GameMode::Warp)),
        ("Gravity Well", MenuAction::Mode(GameMode::GravityWell)),
        ("Conveyor Mode", MenuAction::Mode(GameMode::Conveyor)),
        ("Ice Rink", MenuAction::Mode(GameMode::IceRink)),
        ("Black Hole", MenuAction::Mode(GameMode::BlackHole)),
        ("Turret Battery Mode", MenuAction::Mode(GameMode::TurretBattery)),
        ("Load Game", MenuAction::LoadGame),
        ("NFT Shop", MenuAction::OpenState(GameState::NftShop)),
        ("Lockdown Mode", MenuAction::Mode(GameMode::Lockdown)),
        ("Pendulum Mode", MenuAction::Mode(GameMode::Pendulum)),
        ("Clockwork Mode", MenuAction::Mode(GameMode::Clockwork)),
        ("Vault Mode", MenuAction::Mode(GameMode::Vault)),
        ("Pressure Plates", MenuAction::Mode(GameMode::PressurePlates)),
        ("Roundabout Mode", MenuAction::Mode(GameMode::Roundabout)),
        ("Cascade Mode", MenuAction::Mode(GameMode::Cascade)),
        ("Windmill Mode", MenuAction::Mode(GameMode::Windmill)),
        ("Hornet Nest", MenuAction::Mode(GameMode::HornetNest)),
        ("Quit", MenuAction::Quit),
    ];
    for (label, action) in expected {
        assert_eq!(entry(label).action, action, "wrong action for {label}");
    }
}

#[test]
fn every_mode_entry_activates_its_registered_mode() {
    for (index, entry) in MENU_ENTRIES.iter().enumerate() {
        let MenuAction::Mode(expected) = entry.action else {
            continue;
        };
        let mut game = make_game();
        game.menu_selection = index;
        game.activate_menu_selection();
        assert_eq!(game.mode, expected, "wrong mode for {}", entry.label);
        assert_eq!(game.state, GameState::Playing, "wrong state for {}", entry.label);
    }
}

#[test]
fn navigation_wraps_and_recovers_from_invalid_selection() {
    let mut game = make_game();
    game.select_previous_menu_entry();
    assert_eq!(game.menu_selection, MENU_ENTRIES.len() - 1);
    game.select_next_menu_entry();
    assert_eq!(game.menu_selection, 0);
    game.menu_selection = MENU_ENTRIES.len() - 1;
    game.select_next_menu_entry();
    assert_eq!(game.menu_selection, 0);
    game.menu_selection = usize::MAX;
    game.select_next_menu_entry();
    assert_eq!(game.menu_selection, 0);
    game.menu_selection = usize::MAX;
    game.select_previous_menu_entry();
    assert_eq!(game.menu_selection, MENU_ENTRIES.len() - 1);
    assert!(game.selected_menu_entry().is_some());
}

#[test]
fn state_actions_preserve_their_selection_contract() {
    let mut game = make_game();
    game.settings_selection = 7;
    activate("Settings", &mut game);
    assert_eq!(game.state, GameState::Settings);
    assert_eq!(game.settings_selection, 7);

    game.state = GameState::Menu;
    activate("Crafting", &mut game);
    assert_eq!(game.state, GameState::Crafting);
    assert_eq!(game.settings_selection, 0);

    game.state = GameState::Menu;
    game.settings_selection = 4;
    game.is_fishing = true;
    game.fishing_progress = 9;
    activate("Fishing Pond", &mut game);
    assert_eq!(game.state, GameState::Fishing);
    assert_eq!(game.settings_selection, 0);
    assert!(!game.is_fishing);
    assert_eq!(game.fishing_progress, 0);
}

#[test]
fn editor_and_quit_actions_initialize_their_state() {
    let mut game = make_game();
    game.obstacles.insert(Point {
        x: 4,
        y: 4,
    });
    activate("Level Editor", &mut game);
    assert_eq!(game.state, GameState::LevelEditor);
    assert_eq!(
        game.editor_cursor,
        Some(Point {
            x: 30,
            y: 30
        })
    );
    assert!(game.obstacles.is_empty());

    game.state = GameState::Menu;
    activate("Quit", &mut game);
    assert_eq!(game.state, GameState::ConfirmQuit);
    assert_eq!(game.previous_state, Some(GameState::Menu));
}

#[test]
fn menu_window_keeps_every_valid_selection_visible() {
    for visible in [1, 2, 8, MENU_ENTRIES.len(), MENU_ENTRIES.len() + 10] {
        for selection in [0, 1, 64, 90, 162, MENU_ENTRIES.len() - 1] {
            let start = menu_window_start(selection, visible);
            if visible < MENU_ENTRIES.len() {
                assert!(start <= selection, "start {start} hides {selection}");
                assert!(
                    selection < start + visible,
                    "window {start}..{} hides {selection}",
                    start + visible
                );
                assert!(start + visible <= MENU_ENTRIES.len());
            } else {
                assert_eq!(start, 0);
            }
        }
    }
    assert_eq!(menu_window_start(0, 0), 0);
    let start = menu_window_start(usize::MAX, 8);
    assert!(start < MENU_ENTRIES.len());
    assert!(MENU_ENTRIES.len() - 1 < start + 8);
}
