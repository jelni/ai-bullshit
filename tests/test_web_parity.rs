//! CLI/page parity guards.
//!
//! The page reaches every screen and verb the terminal has by
//! construction: both frontends call `keys::handle_key_event`
//! for input and render screens through `ui::draw` (canvas
//! overlays for the board states, the parsed terminal frame for
//! everything else). These tests pin that construction down:
//! every state renders a non-blank screen, and the shared key
//! handler drives states that used to soft-lock on the page.

use snake_game::game::{Difficulty, Game, GameState, Theme};
use snake_game::keys::{Key, KeyAction, handle_key_event};

fn fresh_game() -> Game {
    let game = Game::new(40, 20, false, '█', Theme::Classic, Difficulty::Normal);
    game
}

const ALL_STATES: [GameState; 43] = [
    GameState::Menu,
    GameState::Playing,
    GameState::Paused,
    GameState::GameOver,
    GameState::GameWon,
    GameState::Help,
    GameState::Settings,
    GameState::NftShop,
    GameState::SkillTree,
    GameState::Stats,
    GameState::Achievements,
    GameState::EnterName,
    GameState::ConfirmQuit,
    GameState::LevelEditor,
    GameState::LevelUp,
    GameState::Crafting,
    GameState::BountyBoard,
    GameState::MerchantShop,
    GameState::CompanionCamp,
    GameState::ClassSelect,
    GameState::Equipment,
    GameState::Casino,
    GameState::StockMarket,
    GameState::RealEstate,
    GameState::VehicleGarage,
    GameState::Fishing,
    GameState::BattlePass,
    GameState::ArtifactShrine,
    GameState::Hatchery,
    GameState::SpacePort,
    GameState::FactionBase,
    GameState::MagicAcademy,
    GameState::QuestLog,
    GameState::Bestiary,
    GameState::Tavern,
    GameState::BlackMarket,
    GameState::Bank,
    GameState::AuctionHouse,
    GameState::Gacha,
    GameState::ExpeditionMap,
    GameState::ReplayTheater,
    GameState::SeedEntry,
    GameState::Academy,
];

#[test]
fn every_state_renders_a_non_blank_screen() {
    for state in ALL_STATES {
        let mut game = fresh_game();
        game.state = state;
        let mut raw: Vec<u8> = Vec::new();
        snake_game::ui::draw(&game, &mut raw).unwrap();
        let frame = snake_game::render::FrameBuffer::parse(&raw, 160, 60)
            .unwrap_or_else(|| panic!("{state:?} frame did not parse"));
        let non_blank = frame
            .text_lines()
            .iter()
            .filter(|line| !line.trim().is_empty())
            .count();
        assert!(non_blank >= 2, "{state:?} rendered only {non_blank} text lines");
    }
}

#[test]
fn browser_keys_convert_to_shared_keys() {
    assert_eq!(Key::from_js("ArrowUp"), Some(Key::Up));
    assert_eq!(Key::from_js("Enter"), Some(Key::Enter));
    assert_eq!(Key::from_js("Escape"), Some(Key::Esc));
    assert_eq!(Key::from_js("Backspace"), Some(Key::Backspace));
    assert_eq!(Key::from_js("Tab"), Some(Key::Tab));
    assert_eq!(Key::from_js("F2"), Some(Key::F(2)));
    assert_eq!(Key::from_js("z"), Some(Key::Char('z')));
    assert_eq!(Key::from_js("Shift"), None);
}

#[test]
fn boss_key_is_f2_and_b_reaches_the_deck() {
    let mut game = fresh_game();
    game.state = GameState::Playing;
    assert_eq!(handle_key_event(Key::F(2), &mut game), KeyAction::BossKey);
    // `b` used to be swallowed by the boss key in the terminal,
    // making the decision-deck cycle unreachable there.
    assert_eq!(handle_key_event(Key::Char('b'), &mut game), KeyAction::Continue);
}

#[test]
fn settings_screen_is_navigable_and_escapable() {
    // Settings used to soft-lock the page: no overlay, no input.
    let mut game = fresh_game();
    game.state = GameState::Settings;
    handle_key_event(Key::Down, &mut game);
    handle_key_event(Key::Enter, &mut game);
    handle_key_event(Key::Esc, &mut game);
    assert_eq!(game.state, GameState::Menu);
}

#[test]
fn help_and_stats_escape_back_to_menu() {
    for state in [GameState::Help, GameState::Stats, GameState::Achievements] {
        let mut game = fresh_game();
        game.state = state;
        handle_key_event(Key::Esc, &mut game);
        assert_eq!(game.state, GameState::Menu, "{state:?} did not escape");
    }
}

#[test]
fn tick_rate_follows_difficulty() {
    let mut game = fresh_game();
    game.difficulty = Difficulty::Easy;
    assert!((game.tick_rate_ms() - 200.0).abs() < f64::EPSILON);
    game.difficulty = Difficulty::Insane;
    assert!((game.tick_rate_ms() - 60.0).abs() < f64::EPSILON);
    game.state = GameState::ReplayTheater;
    assert!((game.tick_rate_ms() - 100.0).abs() < f64::EPSILON);
}
