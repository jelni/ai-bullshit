//! Shared keyboard input for every frontend.
//!
//! All per-state key handling lives here, once: the terminal
//! frontend converts crossterm key codes into [`Key`], the web
//! frontend converts `KeyboardEvent.key` strings, and both call
//! [`handle_key_event`]. A verb that works in the CLI therefore
//! works on the page with the same key, and vice versa.

use crate::game::{self, Game, GameState, MenuInput};
use crate::snake::Direction;

/// One key press, frontend-neutral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Backspace,
    Tab,
    F(u8),
}

impl Key {
    /// Convert a browser `KeyboardEvent.key` value.
    #[must_use]
    pub fn from_js(key: &str) -> Option<Self> {
        match key {
            "ArrowUp" => Some(Self::Up),
            "ArrowDown" => Some(Self::Down),
            "ArrowLeft" => Some(Self::Left),
            "ArrowRight" => Some(Self::Right),
            "Enter" => Some(Self::Enter),
            "Escape" => Some(Self::Esc),
            "Backspace" => Some(Self::Backspace),
            "Tab" => Some(Self::Tab),
            _ if key.len() > 1 && key.starts_with('F') => {
                key[1..].parse::<u8>().ok().map(Self::F)
            },
            single if single.chars().count() == 1 => single.chars().next().map(Self::Char),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    Continue,
    Quit,
    BossKey,
}

pub fn handle_key_event(code: Key, game: &mut Game) -> KeyAction {
    // Boss key. This used to be `b`, which silently shadowed the
    // decision-deck cycle (playing/paused) and the stock-market
    // buy verb in the terminal while the page used `b` for the
    // deck; F2 is the boss key in both frontends now.
    if code == Key::F(2) {
        return KeyAction::BossKey;
    }

    let should_continue = match game.state {
        GameState::Menu => handle_menu_input(code, game),
        GameState::Playing => handle_playing_input(code, game),
        GameState::Paused => handle_paused_input(code, game),
        GameState::GameOver | GameState::GameWon => handle_game_over_input(code, game),
        GameState::Help => handle_help_input(code, game),
        GameState::Stats => handle_stats_input(code, game),
        GameState::EnterName => handle_enter_name_input(code, game),
        GameState::Settings => handle_settings_input(code, game),
        GameState::ConfirmQuit => handle_confirm_quit_input(code, game),
        GameState::NftShop => handle_nft_shop_input(code, game),
        GameState::Achievements => handle_achievements_input(code, game),
        GameState::SkillTree => handle_skill_tree_input(code, game),
        GameState::LevelEditor => handle_level_editor_input(code, game),
        GameState::LevelUp => handle_level_up_input(code, game),
        GameState::Crafting => handle_crafting_input(code, game),
        GameState::BountyBoard => handle_bounty_board_input(code, game),
        GameState::MerchantShop => handle_merchant_shop_input(code, game),
        GameState::CompanionCamp => handle_companion_camp_input(code, game),
        GameState::ClassSelect => handle_class_select_input(code, game),
        GameState::Equipment => handle_equipment_input(code, game),
        GameState::Casino => handle_casino_input(code, game),
        GameState::StockMarket => handle_stock_market_input(code, game),
        GameState::RealEstate => handle_real_estate_input(code, game),
        GameState::VehicleGarage => handle_vehicle_garage_input(code, game),
        GameState::Fishing => handle_fishing_input(code, game),
        GameState::BattlePass => handle_battle_pass_input(code, game),
        GameState::ArtifactShrine => handle_artifact_shrine_input(code, game),
        GameState::Hatchery => handle_hatchery_input(code, game),
        GameState::SpacePort => handle_space_port_input(code, game),
        GameState::FactionBase => handle_faction_base_input(code, game),
        GameState::MagicAcademy => handle_magic_academy_input(code, game),
        GameState::QuestLog => handle_quest_log_input(code, game),
        GameState::Bestiary => handle_bestiary_input(code, game),
        GameState::Tavern => handle_tavern_input(code, game),
        GameState::BlackMarket => handle_black_market_input(code, game),
        GameState::Bank => handle_bank_input(code, game),
        GameState::AuctionHouse => handle_auction_house_input(code, game),
        GameState::Gacha => handle_gacha_input(code, game),
        GameState::ExpeditionMap => handle_expedition_input(code, game),
        GameState::ReplayTheater => handle_replay_input(code, game),
        GameState::SeedEntry => handle_seed_entry_input(code, game),
        GameState::Academy => handle_academy_input(code, game),
    };

    if should_continue {
        KeyAction::Continue
    } else {
        KeyAction::Quit
    }
}

fn handle_academy_input(code: Key, game: &mut Game) -> bool {
    use game::AcademyInput;
    let input = match code {
        Key::Up | Key::Char('w' | 'W') => Some(AcademyInput::Previous),
        Key::Down | Key::Char('s' | 'S') => Some(AcademyInput::Next),
        Key::Enter | Key::Char(' ') => Some(AcademyInput::Activate),
        Key::Esc | Key::Char('q' | 'Q') => Some(AcademyInput::Back),
        _ => None,
    };
    if let Some(input) = input {
        game.handle_academy_input(input);
    }
    true
}

fn handle_seed_entry_input(code: Key, game: &mut Game) -> bool {
    use game::SeedEntryInput;
    let input = match code {
        Key::Enter => Some(SeedEntryInput::Submit),
        Key::Esc => Some(SeedEntryInput::Back),
        Key::Backspace => Some(SeedEntryInput::Backspace),
        Key::Char(ch) => Some(SeedEntryInput::Char(ch)),
        _ => None,
    };
    if let Some(input) = input {
        game.handle_seed_entry_input(input);
    }
    true
}

fn handle_expedition_input(code: Key, game: &mut Game) -> bool {
    use game::ExpeditionInput;
    let input = match code {
        Key::Left | Key::Up | Key::Char('a' | 'A' | 'w' | 'W') => {
            Some(ExpeditionInput::Previous)
        },
        Key::Right | Key::Down | Key::Char('d' | 'D' | 's' | 'S') => {
            Some(ExpeditionInput::Next)
        },
        Key::Enter | Key::Char(' ') => Some(ExpeditionInput::Activate),
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            Some(ExpeditionInput::Back)
        },
        _ => None,
    };
    if let Some(input) = input {
        game.handle_expedition_input(input);
    }
    true
}

fn handle_replay_input(code: Key, game: &mut Game) -> bool {
    use game::ReplayInput;
    let input = match code {
        Key::Char(' ' | 'k' | 'K') | Key::Enter => {
            Some(ReplayInput::TogglePlay)
        },
        Key::Left | Key::Char('h' | 'H') => Some(ReplayInput::StepBack),
        Key::Right | Key::Char('l' | 'L') => Some(ReplayInput::StepForward),
        Key::Char(',') => Some(ReplayInput::SeekBack),
        Key::Char('.') => Some(ReplayInput::SeekForward),
        Key::Up => Some(ReplayInput::SpeedUp),
        Key::Down => Some(ReplayInput::SpeedDown),
        Key::Char('n' | 'N') => Some(ReplayInput::NextHighlight),
        Key::Char('p' | 'P') => Some(ReplayInput::PrevHighlight),
        Key::Tab => Some(ReplayInput::SwitchSlot),
        Key::Char('r' | 'R') => Some(ReplayInput::Restart),
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => Some(ReplayInput::Back),
        _ => None,
    };
    if let Some(input) = input {
        game.handle_replay_input(input);
    }
    true
}


fn handle_menu_input(code: Key, game: &mut Game) -> bool {
    let input = match code {
        Key::Up if game.menu_query.is_empty() => {
            game.menu_selection = game::menu::previous_selection(game.menu_selection);
            None
        },
        Key::Up => Some(MenuInput::Up),
        Key::Down if game.menu_query.is_empty() => {
            game.menu_selection = game::menu::next_selection(game.menu_selection);
            None
        },
        Key::Down => Some(MenuInput::Down),
        Key::Char('w' | 'W') if !game.menu_search_active && game.menu_query.is_empty() => {
            game.menu_selection = game::menu::previous_selection(game.menu_selection);
            None
        },
        Key::Char('w' | 'W') if !game.menu_search_active => Some(MenuInput::Up),
        Key::Char('s' | 'S') if !game.menu_search_active && game.menu_query.is_empty() => {
            game.menu_selection = game::menu::next_selection(game.menu_selection);
            None
        },
        Key::Char('s' | 'S') if !game.menu_search_active => Some(MenuInput::Down),
        Key::Char(' ') if game.menu_search_active => Some(MenuInput::Character(' ')),
        Key::Char(' ') | Key::Enter
            if !game.menu_search_active && game.menu_query.is_empty() =>
        {
            let _ = game::menu::activate(game, game.menu_selection);
            None
        },
        Key::Char(' ') | Key::Enter => Some(MenuInput::Activate),
        Key::Char('/') if game.menu_search_active => Some(MenuInput::Character('/')),
        Key::Char('/') => Some(MenuInput::Search),
        Key::Backspace => Some(MenuInput::Backspace),
        Key::Esc => Some(MenuInput::Escape),
        Key::Char('q' | 'Q') if !game.menu_search_active => Some(MenuInput::Quit),
        Key::Char(character) => Some(MenuInput::Character(character)),
        _ => None,
    };
    if let Some(input) = input
        && let Some(action) = game.handle_menu_input(input, false)
    {
        game.activate_menu_action(action);
    }
    true
}

fn handle_magic_academy_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            let total_options = 5;
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = total_options - 1;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            let total_options = 5;
            if game.settings_selection < total_options - 1 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            let spells = [
                crate::game::SpellType::Heal,
                crate::game::SpellType::Blink,
                crate::game::SpellType::Fireball,
                crate::game::SpellType::Shield,
                crate::game::SpellType::ChainLightning,
            ];

            if game.settings_selection < 5 {
                let spell = spells[game.settings_selection];
                if game.stats.unlocked_spells.contains(&spell) {
                    game.stats.equipped_spell = Some(spell);
                } else if game.stats.coins >= 1000 {
                    game.stats.coins -= 1000;
                    game.stats.unlocked_spells.push(spell);
                    game.stats.equipped_spell = Some(spell);
                }
            } else if game.settings_selection == 5 {
                game.stats.equipped_spell = None;
            }
            game.save_stats();
        },
        _ => {},
    }
    true
}

fn handle_space_port_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 3 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            let selected_planet = match game.settings_selection {
                0 => crate::game::Planet::Earth,
                1 => crate::game::Planet::Moon,
                2 => crate::game::Planet::Mars,
                _ => crate::game::Planet::Jupiter,
            };

            if game.stats.unlocked_planets.contains(&selected_planet) {
                game.current_planet = selected_planet;
                crate::game::beep();
            } else if game.stats.coins >= 50 {
                game.stats.coins -= 50;
                game.stats.unlocked_planets.push(selected_planet);
                game.current_planet = selected_planet;
                crate::game::beep();
            }
        },
        _ => {},
    }
    true
}

fn handle_hatchery_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 2;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 2 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') if game.stats.incubator.is_none() => {
            let egg_type = match game.settings_selection {
                0 => crate::game::EggType::Common,
                1 => crate::game::EggType::Rare,
                _ => crate::game::EggType::Legendary,
            };

            let count = game.stats.inventory_eggs.get(&egg_type).copied().unwrap_or(0);
            if count > 0 {
                *game.stats.inventory_eggs.get_mut(&egg_type).unwrap() -= 1;
                let timer = match egg_type {
                    crate::game::EggType::Common => 100,
                    crate::game::EggType::Rare => 250,
                    crate::game::EggType::Legendary => 500,
                };
                game.stats.incubator = Some((egg_type, timer));
                game.save_stats();
                crate::game::beep();
            }
        },
        _ => {},
    }
    true
}

fn handle_bounty_board_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.stats.active_bounty.is_none() {
                if game.settings_selection > 0 {
                    game.settings_selection -= 1;
                } else {
                    game.settings_selection = 2;
                }
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.stats.active_bounty.is_none() {
                if game.settings_selection < 2 {
                    game.settings_selection += 1;
                } else {
                    game.settings_selection = 0;
                }
            }
        },
        Key::Enter | Key::Char(' ') => {
            if game.stats.active_bounty.is_some() {
                game.stats.active_bounty = None;
            } else {
                let bounty = match game.settings_selection {
                    0 => crate::game::Bounty::new(crate::game::BountyType::KillBosses(3), 1000),
                    1 => crate::game::Bounty::new(crate::game::BountyType::SurviveTime(120), 750),
                    _ => crate::game::Bounty::new(crate::game::BountyType::EatFood(50), 500),
                };
                game.stats.active_bounty = Some(bounty);
            }
            game.save_stats();
            crate::game::beep();
        },
        _ => {},
    }
    true
}

fn handle_crafting_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 3 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                // Speed Potion: 3 Wood
                let wood =
                    game.stats.inventory.get(&crate::game::Resource::Wood).copied().unwrap_or(0);
                if wood >= 3 {
                    *game.stats.inventory.entry(crate::game::Resource::Wood).or_insert(0) -= 3;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::SpeedPotion)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            1 => {
                // Iron Wall: 3 Iron
                let iron =
                    game.stats.inventory.get(&crate::game::Resource::Iron).copied().unwrap_or(0);
                if iron >= 3 {
                    *game.stats.inventory.entry(crate::game::Resource::Iron).or_insert(0) -= 3;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::IronWall)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            2 => {
                // Golden Apple: 5 Gold
                let gold =
                    game.stats.inventory.get(&crate::game::Resource::Gold).copied().unwrap_or(0);
                if gold >= 5 {
                    *game.stats.inventory.entry(crate::game::Resource::Gold).or_insert(0) -= 5;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::GoldenApple)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            3 => {
                // Diamond Sword: 1 Diamond
                let diamond =
                    game.stats.inventory.get(&crate::game::Resource::Diamond).copied().unwrap_or(0);
                if diamond >= 1 {
                    *game.stats.inventory.entry(crate::game::Resource::Diamond).or_insert(0) -= 1;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::DiamondSword)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn handle_level_editor_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc => {
            game.save_custom_level();
            game.state = GameState::Menu;
        },
        Key::Char('w' | 'W') | Key::Up => {
            if let Some(cursor) = &mut game.editor_cursor
                && cursor.y > 1
            {
                cursor.y -= 1;
            }
        },
        Key::Char('s' | 'S') | Key::Down => {
            if let Some(cursor) = &mut game.editor_cursor
                && cursor.y < game.height - 2
            {
                cursor.y += 1;
            }
        },
        Key::Char('a' | 'A') | Key::Left => {
            if game.editor_cursor.as_ref().is_some_and(|c| c.x > 1) {
                game.editor_cursor.as_mut().unwrap().x -= 1;
            }
        },
        Key::Char('d' | 'D') | Key::Right => {
            if game.editor_cursor.as_ref().is_some_and(|c| c.x < game.width - 2) {
                game.editor_cursor.as_mut().unwrap().x += 1;
            }
        },
        Key::Char(' ') => {
            if let Some(cursor) = game.editor_cursor {
                if game.obstacles.contains(&cursor) {
                    game.obstacles.remove(&cursor);
                } else {
                    game.obstacles.insert(cursor);
                }
            }
        },
        _ => {},
    }
    true
}

#[expect(clippy::too_many_lines, reason = "Game menu requires handling multiple inputs")]
fn handle_playing_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') => {
            if game.academy.is_active() {
                game.abandon_lesson();
            } else {
                game.previous_state = Some(GameState::Playing);
                game.state = GameState::ConfirmQuit;
            }
        },
        Key::Char('p' | 'P') => game.state = GameState::Paused,
        Key::Char('v' | 'V') => {
            // Open the selected Decision Deck card.
            game.open_next_interrupt();
        },
        Key::Char('b' | 'B') => {
            // Cycle the Decision Deck selection.
            game.cycle_decision_deck();
        },
        Key::Tab => {
            // Cycle Focus HUD mode (Focus/Full/Minimal).
            game.cycle_hud_mode();
        },
        Key::Char('y' | 'Y') => {
            // Cycle Wayfinder preference (Auto/Food/Forage/Remnant/Off).
            game.cycle_wayfinder();
        },
        Key::Char('r' | 'R') => {
            // Toggle the Reflex dodge armed/disarmed.
            game.toggle_reflex();
        },
        Key::Char('k' | 'K') => {
            // Toggle the Territory ink overlay.
            game.toggle_territory();
        },
        Key::Char('h' | 'H') => {
            // Toggle the Hunt scent-ring markers.
            game.toggle_hunt_markers();
        },
        Key::Char('j' | 'J') => {
            // Attune to the current weather front.
            game.attune_season();
        },
        Key::Char('o' | 'O') => {
            // Toggle the Digestion gut view.
            game.toggle_gut_view();
        },
        Key::Char('u' | 'U') => {
            // Toggle the Shadow Engine umbra view.
            game.toggle_shadow_view();
        },
        Key::Char('i' | 'I') => {
            // Cycle the Calm Engine intensity dial.
            game.cycle_calm_mode();
        },
        Key::Char('n' | 'N') => {
            // Toggle the Scent Engine overlay.
            game.toggle_scent_view();
        },
        Key::Char('`') => {
            // Toggle the Terrain Engine heightmap.
            game.toggle_terrain_view();
        },
        Key::Char('l' | 'L') => {
            // Toggle the Water Engine rivers.
            game.toggle_water_view();
        },
        Key::Char(';') => {
            // Toggle the Flora Engine vegetation.
            game.toggle_flora_view();
        },
        Key::Char('\'') => {
            // Toggle the Wind Engine airflow.
            game.toggle_wind_view();
        },
        Key::Char('.') => {
            // Toggle the Thermal Engine heat map.
            game.toggle_thermal_view();
        },
        Key::Char('\\') => {
            // Toggle the Echo Engine noise rings.
            game.toggle_echo_view();
        },
        Key::Char(',') => {
            // Toggle the Decay Engine ground marks.
            game.toggle_decay_view();
        },
        Key::Char('-') => {
            // Toggle the Fire Engine burn marks.
            game.toggle_fire_view();
        },
        Key::Char('=') => {
            // Toggle the Mycelium Engine web marks.
            game.toggle_mycelium_view();
        },
        Key::Char('[') => {
            // Toggle the Pollinator Engine colony marks.
            game.toggle_pollinator_view();
        },
        Key::Char(']') => {
            // Toggle the Aviary Engine flock marks.
            game.toggle_aviary_view();
        },
        Key::Char('}') => {
            // Toggle the Burrow Engine tenant marks.
            game.toggle_burrow_view();
        },
        Key::Char('{') => {
            // Toggle the Dew Engine morning marks.
            game.toggle_dew_view();
        },
        Key::Char('*') => {
            // Toggle the Firefly Engine glow marks.
            game.toggle_firefly_view();
        },
        Key::Char('~') => {
            // Toggle the Tide Engine shore marks.
            game.toggle_tide_view();
        },
        Key::Char('+') => {
            // Toggle the Butterfly Engine wing marks.
            game.toggle_butterfly_view();
        },
        Key::Char('(') => {
            // Toggle the Frog Engine pond marks.
            game.toggle_frog_view();
        },
        Key::Char(')') => {
            // Toggle the Dragonfly Engine patrol marks.
            game.toggle_dragonfly_view();
        },
        Key::Char('_') => {
            // Toggle the Snail Engine parade marks.
            game.toggle_snail_view();
        },
        Key::Char('!') => {
            // Toggle the Hedgehog Engine hedgerow marks.
            game.toggle_hedgehog_view();
        },
        Key::Char('@') => {
            // Toggle the Cricket Engine chorus marks.
            game.toggle_cricket_view();
        },
        Key::Char('#') => {
            // Toggle the Owl Engine parliament marks.
            game.toggle_owl_view();
        },
        Key::Char('^') => {
            // Toggle the Deer Engine herd marks.
            game.toggle_deer_view();
        },
        Key::Char('%') => {
            // Toggle the Fox Engine skulk marks.
            game.toggle_fox_view();
        },
        Key::Char('&') => {
            // Toggle the Rabbit Engine colony marks.
            game.toggle_rabbit_view();
        },
        Key::Char('$') => {
            // Toggle the Trophic Engine hotspot marks.
            game.toggle_trophic_view();
        },
        Key::Char('|') => {
            // Toggle the Frost Engine ice marks.
            game.toggle_frost_view();
        },
        Key::Char(':') => {
            // Toggle the Beaver Engine dam marks.
            game.toggle_beaver_view();
        },
        Key::Char('?') => {
            // Toggle the Aurora Engine curtain marks.
            game.toggle_aurora_view();
        },
        Key::Char('<') => {
            // Toggle the Badger Engine clan marks.
            game.toggle_badger_view();
        },
        Key::Char('>') => {
            // Toggle the Bat Engine colony marks.
            game.toggle_bat_view();
        },
        Key::Char('"') => {
            // Toggle the Otter Engine family marks.
            game.toggle_otter_view();
        },
        Key::Char('/') => {
            // Toggle the Wolf Pack Engine marks.
            game.toggle_wolf_view();
        },
        Key::Char('6') => {
            // Toggle the Lynx Engine marks.
            game.toggle_lynx_view();
        },
        Key::Char('7') => {
            // Toggle the Bear Engine marks.
            game.toggle_bear_view();
        },
        Key::Char('8') => {
            // Toggle the Squirrel Engine marks.
            game.toggle_squirrel_view();
        },
        Key::Char('9') => {
            // Toggle the Mole Engine marks.
            game.toggle_mole_view();
        },
        Key::Char('0') => {
            // Toggle the Crane Migration marks.
            game.toggle_crane_view();
        },
        Key::F(3) => {
            // Toggle the Weasel Engine marks.
            game.toggle_weasel_view();
        },
        Key::F(4) => {
            // Toggle the Boar Engine marks.
            game.toggle_boar_view();
        },
        Key::F(5) => {
            // Toggle the Ant Engine marks.
            game.toggle_ant_view();
        },
        Key::F(6) => {
            // Toggle the Heron Engine marks.
            game.toggle_heron_view();
        },
        Key::F(7) => {
            // Toggle the Hedgehog Engine marks.
            game.toggle_hedgehog_view();
        },
        Key::F(8) => {
            // Toggle the Raccoon Engine marks.
            game.toggle_raccoon_view();
        },
        Key::F(9) => {
            // Toggle the Skunk Engine marks.
            game.toggle_skunk_view();
        },
        Key::F(10) => {
            // Toggle the Opossum Engine marks.
            game.toggle_opossum_view();
        },
        Key::F(11) => {
            // Toggle the Porcupine Engine marks.
            game.toggle_porcupine_view();
        },
        Key::F(1) => {
            // Toggle the Armadillo Engine marks.
            game.toggle_armadillo_view();
        },
        Key::F(12) => {
            // Toggle the Platypus Engine marks.
            game.toggle_platypus_view();
        },
        Key::F(13) => {
            // Toggle the Pangolin Engine marks
            // (F1-F12 are all taken).
            game.toggle_pangolin_view();
        },
        Key::F(14) => {
            // Toggle the Chameleon Engine marks
            // (F1-F13 are all taken).
            game.toggle_chameleon_view();
        },
        Key::F(15) => {
            // Toggle the Axolotl Engine marks
            // (F1-F14 are all taken).
            game.toggle_axolotl_view();
        },
        Key::F(16) => {
            // Toggle the Capybara Engine marks
            // (F1-F15 are all taken).
            game.toggle_capybara_view();
        },
        Key::F(17) => {
            // Toggle the Meerkat Engine marks
            // (F1-F16 are all taken).
            game.toggle_meerkat_view();
        },
        Key::F(18) => {
            // Toggle the Kangaroo Engine marks
            // (F1-F17 are all taken).
            game.toggle_kangaroo_view();
        },
        Key::F(19) => {
            // Toggle the Wombat Engine marks
            // (F1-F18 are all taken).
            game.toggle_wombat_view();
        },
        Key::F(20) => {
            // Toggle the Echidna Engine marks
            // (F1-F19 are all taken).
            game.toggle_echidna_view();
        },
        Key::F(21) => {
            // Toggle the Koala Engine marks
            // (F1-F20 are all taken).
            game.toggle_koala_view();
        },
        Key::F(22) => {
            // Toggle the Bilby Engine marks
            // (F1-F21 are all taken).
            game.toggle_bilby_view();
        },
        Key::F(23) => {
            // Toggle the Quokka Engine marks
            // (F1-F22 are all taken).
            game.toggle_quokka_view();
        },
        Key::F(24) => {
            // Toggle the Sugar Glider Engine
            // marks (F1-F23 are all taken).
            game.toggle_sugar_glider_view();
        },
        Key::Char('m' | 'M') => {
            // Toggle the Tasmanian Devil Engine
            // marks (F1-F24 are all taken; 'm'
            // for the mob was free).
            game.toggle_devil_view();
        },
        Key::F(25) => {
            // Toggle the Numbat Engine marks
            // (every letter, symbol, and F1-F24
            // are taken; F25 was free).
            game.toggle_numbat_view();
        },
        Key::F(26) => {
            // Toggle the Quoll Engine marks
            // (every letter, symbol, and F1-F25
            // are taken; F26 was free).
            game.toggle_quoll_view();
        },
        Key::F(27) => {
            // Toggle the Bandicoot Engine marks
            // (every letter, symbol, and F1-F26
            // are taken; F27 was free).
            game.toggle_bandicoot_view();
        },
        Key::Char('f' | 'F') => {
            game.toggle_sprint();
        },
        Key::Char('g' | 'G') => {
            game.cast_coilcraft(game::CoilAbility::CoilGuard);
        },
        Key::Char('x' | 'X') => {
            game.cast_coilcraft(game::CoilAbility::TailLash);
        },
        Key::Char('c' | 'C') => {
            game.cast_coilcraft(game::CoilAbility::ShedSkin);
        },
        Key::Char('t' | 'T') => {
            game.auto_pilot = !game.auto_pilot;
            if game.auto_pilot {
                game.used_bot_this_session = true;
            }
        },
        Key::Char('w' | 'W') => {
            if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                game.handle_input(Direction::Down, 1);
            } else {
                game.handle_input(Direction::Up, 1);
            }
        },
        Key::Char('s' | 'S') => {
            if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                game.handle_input(Direction::Up, 1);
            } else {
                game.handle_input(Direction::Down, 1);
            }
        },
        Key::Char('a' | 'A') => {
            if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                game.handle_input(Direction::Right, 1);
            } else {
                game.handle_input(Direction::Left, 1);
            }
        },
        Key::Char('d' | 'D') => {
            if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                game.handle_input(Direction::Left, 1);
            } else {
                game.handle_input(Direction::Right, 1);
            }
        },
        Key::Up => {
            if game.mode == game::GameMode::SinglePlayer
                || game.mode == game::GameMode::Mirror
                || game.mode == game::GameMode::TimeAttack
                || game.mode == game::GameMode::Speedrun
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::FogOfWar
                || game.mode == game::GameMode::Evolution
                || game.mode == game::GameMode::BossRush
                || game.mode == game::GameMode::MassiveMultiplayer
                || game.mode == game::GameMode::Flood
                || game.mode == game::GameMode::Gravity
            {
                if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                    game.handle_input(Direction::Down, 1);
                } else {
                    game.handle_input(Direction::Up, 1);
                }
            } else {
                if game.is_reverse_active() {
                    game.handle_input(Direction::Down, 2);
                } else {
                    game.handle_input(Direction::Up, 2);
                }
            }
        },
        Key::Down => {
            if game.mode == game::GameMode::SinglePlayer
                || game.mode == game::GameMode::Mirror
                || game.mode == game::GameMode::TimeAttack
                || game.mode == game::GameMode::Speedrun
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::FogOfWar
                || game.mode == game::GameMode::Evolution
                || game.mode == game::GameMode::BossRush
                || game.mode == game::GameMode::MassiveMultiplayer
                || game.mode == game::GameMode::Flood
                || game.mode == game::GameMode::Gravity
            {
                if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                    game.handle_input(Direction::Up, 1);
                } else {
                    game.handle_input(Direction::Down, 1);
                }
            } else {
                if game.is_reverse_active() {
                    game.handle_input(Direction::Up, 2);
                } else {
                    game.handle_input(Direction::Down, 2);
                }
            }
        },
        Key::Left => {
            if game.mode == game::GameMode::SinglePlayer
                || game.mode == game::GameMode::Mirror
                || game.mode == game::GameMode::TimeAttack
                || game.mode == game::GameMode::Speedrun
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::FogOfWar
                || game.mode == game::GameMode::Evolution
                || game.mode == game::GameMode::BossRush
                || game.mode == game::GameMode::MassiveMultiplayer
                || game.mode == game::GameMode::Flood
                || game.mode == game::GameMode::Gravity
            {
                if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                    game.handle_input(Direction::Right, 1);
                } else {
                    game.handle_input(Direction::Left, 1);
                }
            } else {
                if game.is_reverse_active() {
                    game.handle_input(Direction::Right, 2);
                } else {
                    game.handle_input(Direction::Left, 2);
                }
            }
        },
        Key::Right => {
            if game.mode == game::GameMode::SinglePlayer
                || game.mode == game::GameMode::Mirror
                || game.mode == game::GameMode::TimeAttack
                || game.mode == game::GameMode::Speedrun
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::SecondlyChallenge
                || game.mode == game::GameMode::MinutelyChallenge
                || game.mode == game::GameMode::HourlyChallenge
                || game.mode == game::GameMode::DailyChallenge
                || game.mode == game::GameMode::WeeklyChallenge
                || game.mode == game::GameMode::MonthlyChallenge
                || game.mode == game::GameMode::YearlyChallenge
                || game.mode == game::GameMode::DecadeChallenge
                || game.mode == game::GameMode::CenturyChallenge
                || game.mode == game::GameMode::MillenniumChallenge
                || game.mode == game::GameMode::EonChallenge
                || game.mode == game::GameMode::FogOfWar
                || game.mode == game::GameMode::Evolution
                || game.mode == game::GameMode::BossRush
                || game.mode == game::GameMode::MassiveMultiplayer
                || game.mode == game::GameMode::Flood
                || game.mode == game::GameMode::Gravity
            {
                if (game.mode == game::GameMode::Mirror) ^ game.is_reverse_active() {
                    game.handle_input(Direction::Left, 1);
                } else {
                    game.handle_input(Direction::Right, 1);
                }
            } else {
                if game.is_reverse_active() {
                    game.handle_input(Direction::Left, 2);
                } else {
                    game.handle_input(Direction::Right, 2);
                }
            }
        },
        Key::Char('z' | 'Z') => {
            game.rewind_time();
        },
        Key::Char(' ') => game.shoot_laser(1),
        Key::Enter => {
            if game.mode == game::GameMode::LocalMultiplayer
                || game.mode == game::GameMode::PlayerVsBot
            {
                game.shoot_laser(2);
            }
        },
        Key::Char('1') => {
            let count = game
                .stats
                .crafted_items
                .get(&crate::game::CraftableItem::SpeedPotion)
                .copied()
                .unwrap_or(0);
            if count > 0 {
                *game
                    .stats
                    .crafted_items
                    .get_mut(&crate::game::CraftableItem::SpeedPotion)
                    .unwrap() -= 1;
                game.power_up = Some(crate::game::PowerUp {
                    p_type: crate::game::PowerUpType::SpeedBoost,
                    location: game.snake.head(),
                    activation_time: Some(
                        game.sim_now_secs(),
                    ),
                });
                crate::game::beep();
            }
        },
        Key::Char('2') => {
            let count = game
                .stats
                .crafted_items
                .get(&crate::game::CraftableItem::IronWall)
                .copied()
                .unwrap_or(0);
            if count > 0 {
                *game
                    .stats
                    .crafted_items
                    .get_mut(&crate::game::CraftableItem::IronWall)
                    .unwrap() -= 1;
                if let Some(tail) = game.snake.body.back() {
                    let mut p = *tail;
                    // Put it slightly behind
                    match game.snake.direction {
                        crate::snake::Direction::Up => p.y = p.y.saturating_add(1),
                        crate::snake::Direction::Down => p.y = p.y.saturating_sub(1),
                        crate::snake::Direction::Left => p.x = p.x.saturating_add(1),
                        crate::snake::Direction::Right => p.x = p.x.saturating_sub(1),
                    }
                    if p.x > 0 && p.x < game.width - 1 && p.y > 0 && p.y < game.height - 1 {
                        game.obstacles.insert(p);
                    }
                }
                crate::game::beep();
            }
        },
        Key::Char('3') => {
            let count = game
                .stats
                .crafted_items
                .get(&crate::game::CraftableItem::GoldenApple)
                .copied()
                .unwrap_or(0);
            if count > 0 {
                *game
                    .stats
                    .crafted_items
                    .get_mut(&crate::game::CraftableItem::GoldenApple)
                    .unwrap() -= 1;
                game.lives += 1;
                crate::game::beep();
            }
        },
        Key::Char('4') => {
            let count = game
                .stats
                .crafted_items
                .get(&crate::game::CraftableItem::DiamondSword)
                .copied()
                .unwrap_or(0);
            if count > 0 {
                *game
                    .stats
                    .crafted_items
                    .get_mut(&crate::game::CraftableItem::DiamondSword)
                    .unwrap() -= 1;
                if !game.bosses.is_empty() {
                    // Deal massive damage to the first boss
                    game.bosses[0].health = game.bosses[0].health.saturating_sub(10);
                    crate::game::beep();
                }
            }
        },
        Key::Char('e' | 'E') => {
            if let Some(spell) = game.stats.equipped_spell {
                let cost = spell.cost();
                if game.mana >= cost {
                    game.mana -= cost;
                    game.cast_spell(spell);
                }
            }
        },
        Key::Char('5')
            if game.mode == game::game_mode::GameMode::Farmstead && game.stats.coins >= 10 =>
        {
            let head = game.snake.head();
            // Plant behind the head
            let p = crate::game::Game::calculate_next_head_dir(
                head,
                match game.snake.direction {
                    crate::snake::Direction::Up => crate::snake::Direction::Down,
                    crate::snake::Direction::Down => crate::snake::Direction::Up,
                    crate::snake::Direction::Left => crate::snake::Direction::Right,
                    crate::snake::Direction::Right => crate::snake::Direction::Left,
                },
            );
            if p.x > 0
                && p.x < game.width - 1
                && p.y > 0
                && p.y < game.height - 1
                && !game.obstacles.contains(&p)
                && !game.crops.iter().any(|c| c.position == p)
            {
                game.stats.coins -= 10;
                game.crops.push(crate::game::Crop {
                    position: p,
                    growth_stage: 0,
                    timer: 0,
                });
                crate::game::beep();
            }
        },
        _ => {},
    }
    true
}

fn handle_paused_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') => {
            game.previous_state = Some(GameState::Paused);
            game.state = GameState::ConfirmQuit;
        },
        Key::Char('p' | 'P') => game.state = GameState::Playing,
        Key::Char('v' | 'V') => {
            game.open_next_interrupt();
        },
        Key::Char('b' | 'B') => {
            game.cycle_decision_deck();
        },
        Key::Tab => {
            game.cycle_hud_mode();
        },
        Key::Char('y' | 'Y') => {
            game.cycle_wayfinder();
        },
        Key::Char('r' | 'R') => {
            game.toggle_reflex();
        },
        Key::Char('k' | 'K') => {
            game.toggle_territory();
        },
        Key::Char('h' | 'H') => {
            game.toggle_hunt_markers();
        },
        Key::Char('o' | 'O') => {
            game.toggle_gut_view();
        },
        Key::Char('u' | 'U') => {
            game.toggle_shadow_view();
        },
        Key::Char('i' | 'I') => {
            game.cycle_calm_mode();
        },
        Key::Char('n' | 'N') => {
            game.toggle_scent_view();
        },
        Key::Char('`') => {
            game.toggle_terrain_view();
        },
        Key::Char('l' | 'L') => {
            game.toggle_water_view();
        },
        Key::Char(';') => {
            game.toggle_flora_view();
        },
        Key::Char('\'') => {
            game.toggle_wind_view();
        },
        Key::Char('.') => {
            game.toggle_thermal_view();
        },
        Key::Char('\\') => {
            game.toggle_echo_view();
        },
        Key::Char(',') => {
            game.toggle_decay_view();
        },
        Key::Char('-') => {
            game.toggle_fire_view();
        },
        Key::Char('=') => {
            game.toggle_mycelium_view();
        },
        Key::Char('[') => {
            game.toggle_pollinator_view();
        },
        Key::Char(']') => {
            game.toggle_aviary_view();
        },
        Key::Char('}') => {
            game.toggle_burrow_view();
        },
        Key::Char('{') => {
            game.toggle_dew_view();
        },
        Key::Char('*') => {
            game.toggle_firefly_view();
        },
        Key::Char('~') => {
            game.toggle_tide_view();
        },
        Key::Char('+') => {
            game.toggle_butterfly_view();
        },
        Key::Char('(') => {
            game.toggle_frog_view();
        },
        Key::Char(')') => {
            game.toggle_dragonfly_view();
        },
        Key::Char('_') => {
            game.toggle_snail_view();
        },
        Key::Char('!') | Key::F(7) => {
            game.toggle_hedgehog_view();
        },
        Key::F(8) => {
            game.toggle_raccoon_view();
        },
        Key::F(9) => {
            game.toggle_skunk_view();
        },
        Key::F(10) => {
            game.toggle_opossum_view();
        },
        Key::F(11) => {
            game.toggle_porcupine_view();
        },
        Key::F(1) => {
            game.toggle_armadillo_view();
        },
        Key::F(12) => {
            game.toggle_platypus_view();
        },
        Key::F(13) => {
            game.toggle_pangolin_view();
        },
        Key::F(14) => {
            game.toggle_chameleon_view();
        },
        Key::F(15) => {
            game.toggle_axolotl_view();
        },
        Key::F(16) => {
            game.toggle_capybara_view();
        },
        Key::F(17) => {
            game.toggle_meerkat_view();
        },
        Key::F(18) => {
            game.toggle_kangaroo_view();
        },
        Key::F(19) => {
            game.toggle_wombat_view();
        },
        Key::F(20) => {
            game.toggle_echidna_view();
        },
        Key::F(21) => {
            game.toggle_koala_view();
        },
        Key::F(22) => {
            game.toggle_bilby_view();
        },
        Key::F(23) => {
            game.toggle_quokka_view();
        },
        Key::F(24) => {
            game.toggle_sugar_glider_view();
        },
        Key::Char('m' | 'M') => {
            game.toggle_devil_view();
        },
        Key::F(25) => {
            game.toggle_numbat_view();
        },
        Key::F(26) => {
            game.toggle_quoll_view();
        },
        Key::F(27) => {
            game.toggle_bandicoot_view();
        },
        Key::Char('@') => {
            game.toggle_cricket_view();
        },
        Key::Char('#') => {
            game.toggle_owl_view();
        },
        Key::Char('^') => {
            game.toggle_deer_view();
        },
        Key::Char('%') => {
            game.toggle_fox_view();
        },
        Key::Char('&') => {
            game.toggle_rabbit_view();
        },
        Key::Char('$') => {
            game.toggle_trophic_view();
        },
        Key::Char('|') => {
            game.toggle_frost_view();
        },
        Key::Char(':') => {
            game.toggle_beaver_view();
        },
        Key::Char('?') => {
            game.toggle_aurora_view();
        },
        Key::Char('<') => {
            game.toggle_badger_view();
        },
        Key::Char('>') => {
            game.toggle_bat_view();
        },
        Key::Char('"') => {
            game.toggle_otter_view();
        },
        Key::Char('/') => {
            game.toggle_wolf_view();
        },
        Key::Char('6') => {
            game.toggle_lynx_view();
        },
        Key::Char('7') => {
            game.toggle_bear_view();
        },
        Key::Char('8') => {
            game.toggle_squirrel_view();
        },
        Key::Char('9') => {
            game.toggle_mole_view();
        },
        Key::Char('0') => {
            game.toggle_crane_view();
        },
        Key::F(3) => {
            game.toggle_weasel_view();
        },
        Key::F(4) => {
            game.toggle_boar_view();
        },
        Key::F(5) => {
            game.toggle_ant_view();
        },
        Key::F(6) => {
            game.toggle_heron_view();
        },
        Key::Char('s' | 'S') => {
            // 's' / 'S' is overloaded: moving Down vs Saving Game.
            // But since 's' triggers saving here, we can only move Down with Arrow keys.
            // We give Save game priority for 's' / 'S' in pause menu.
            game.save_game();
            game.save_stats();
            game.state = GameState::Menu;
        },
        _ => {},
    }
    true
}

fn handle_game_over_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') => {
            game.previous_state = Some(GameState::GameOver);
            game.state = GameState::ConfirmQuit;
        },
        Key::Char('r' | 'R') => {
            if game.mode == game::GameMode::Campaign && !game.stats.expedition.active {
                game.open_expedition_map();
            } else {
                // Retry the exact seed that just beat you.
                game.retry_seed();
            }
        },
        Key::Char('n' | 'N') => {
            if game.mode == game::GameMode::Campaign && !game.stats.expedition.active {
                game.open_expedition_map();
            } else {
                game.new_seed_run();
            }
        },
        Key::Char('t' | 'T') => {
            let from = game.state;
            game.open_replay_theater(from);
        },
        Key::Char('c' | 'C') => {
            game.cycle_chronicle_page();
        },
        _ => {},
    }
    true
}

const fn handle_stats_input(_code: Key, game: &mut Game) -> bool {
    game.state = GameState::Menu;
    true
}

const fn handle_achievements_input(_code: Key, game: &mut Game) -> bool {
    game.state = GameState::Menu;
    true
}

const fn handle_help_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        _ => {},
    }
    true
}

fn handle_enter_name_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Enter => {
            if !game.player_name.is_empty() {
                let name = game.player_name.clone();
                let score = game.score;
                game.save_high_score(name, score);
                game.state = game.previous_state.unwrap_or(GameState::GameOver);
            }
        },
        Key::Backspace => {
            game.player_name.pop();
        },
        Key::Char(c) if game.player_name.len() < 10 && c.is_alphanumeric() => {
            game.player_name.push(c);
        },
        _ => {},
    }
    true
}

const fn handle_confirm_quit_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('y' | 'Y') => return false,
        Key::Char('n' | 'N') => {
            if let Some(state) = game.previous_state {
                game.state = state;
            }
        },
        _ => {},
    }
    true
}

fn handle_level_up_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Up | Key::Char('w' | 'W') => {
            if game.level_up_selection > 0 {
                game.level_up_selection -= 1;
            } else if !game.level_up_options.is_empty() {
                game.level_up_selection = game.level_up_options.len() - 1;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if !game.level_up_options.is_empty() {
                if game.level_up_selection < game.level_up_options.len() - 1 {
                    game.level_up_selection += 1;
                } else {
                    game.level_up_selection = 0;
                }
            }
        },
        Key::Enter | Key::Char(' ') => {
            if !game.level_up_options.is_empty()
                && game.level_up_selection < game.level_up_options.len()
            {
                let chosen_upgrade = game.level_up_options[game.level_up_selection];
                *game.in_game_upgrades.entry(chosen_upgrade).or_insert(0) += 1;
                if chosen_upgrade == crate::game::InGameUpgrade::Turret {
                    game.spawn_turret();
                }
            }
            game.state = GameState::Playing;
        },
        _ => {},
    }
    true
}

fn handle_skill_tree_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.skill_tree_selection > 0 {
                game.skill_tree_selection -= 1;
            } else {
                game.skill_tree_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.skill_tree_selection < 3 {
                game.skill_tree_selection += 1;
            } else {
                game.skill_tree_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.skill_tree_selection {
            0 => {
                let cost = 500 * (1 + u32::from(game.stats.upgrade_powerup_duration));
                if game.stats.upgrade_powerup_duration < 10 && game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    game.stats.upgrade_powerup_duration += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            1 => {
                let cost = 1000 * (1 + u32::from(game.stats.upgrade_extra_lives));
                if game.stats.upgrade_extra_lives < 10 && game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    game.stats.upgrade_extra_lives += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            3 => {
                let cost = 1500 * (1 + u32::from(game.stats.upgrade_laser_capacity));
                if game.stats.upgrade_laser_capacity < 10 && game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    game.stats.upgrade_laser_capacity += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            5 => {
                let cost = 2000 * (1 + u32::from(game.stats.upgrade_coin_multiplier));
                if game.stats.upgrade_coin_multiplier < 10 && game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    game.stats.upgrade_coin_multiplier += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn handle_nft_shop_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.nft_selection > 0 {
                game.nft_selection -= 1;
            } else {
                game.nft_selection = crate::game::AVAILABLE_ITEMS.len() - 1;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.nft_selection < crate::game::AVAILABLE_ITEMS.len() - 1 {
                game.nft_selection += 1;
            } else {
                game.nft_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            let (item, price) = crate::game::AVAILABLE_ITEMS[game.nft_selection];
            match item {
                crate::game::ShopItem::Skin(skin) => {
                    if !game.stats.unlocked_skins.contains(&skin) && game.stats.coins >= price {
                        game.stats.coins -= price;
                        game.stats.unlocked_skins.push(skin);
                        game.save_stats();
                        crate::game::beep();
                    }
                },
                crate::game::ShopItem::Theme(theme) => {
                    if !game.stats.unlocked_themes.contains(&theme) && game.stats.coins >= price {
                        game.stats.coins -= price;
                        game.stats.unlocked_themes.push(theme);
                        game.save_stats();
                        crate::game::beep();
                    }
                },
            }
        },
        _ => {},
    }
    true
}

/// Settings rows 4-8: vision mode, glyph coding, narration, assist
/// speed, reduced motion. Every change persists immediately so an
/// accessibility preference never has to be set twice.
fn adjust_accessibility_setting(game: &mut Game, selection: usize, forward: bool) {
    let settings = &mut game.stats.accessibility;
    match selection {
        4 => {
            settings.vision = if forward {
                settings.vision.next()
            } else {
                settings.vision.prev()
            };
        },
        5 => settings.glyph_coding = !settings.glyph_coding,
        6 => settings.narration = !settings.narration,
        7 => {
            settings.assist_speed = if forward {
                settings.assist_speed.next()
            } else {
                settings.assist_speed.prev()
            };
        },
        8 => {
            settings.reduced_motion = !settings.reduced_motion;
            game.anim.reduced_motion = settings.reduced_motion;
        },
        _ => return,
    }
    game.save_stats();
}

fn handle_settings_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                // Difficulty, Theme, Wrap, Skin, Vision, Glyph Coding,
                // Narration, Assist Speed, Reduced Motion
                game.settings_selection = 8;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 8 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Left | Key::Char('a' | 'A') => match game.settings_selection {
            0 => {
                game.difficulty = game.difficulty.prev();
                game.update_high_scores();
            },
            1 => {
                let themes = &game.stats.unlocked_themes;
                let current_idx = themes.iter().position(|&t| t == game.theme).unwrap_or(0);
                let prev_idx = if current_idx > 0 {
                    current_idx - 1
                } else {
                    themes.len() - 1
                };
                game.theme = themes[prev_idx];
            },
            2 => game.wrap_mode = !game.wrap_mode,
            3 => {
                let skins = &game.stats.unlocked_skins;
                let current_idx = skins.iter().position(|&c| c == game.skin).unwrap_or(0);
                let prev_idx = if current_idx > 0 {
                    current_idx - 1
                } else {
                    skins.len() - 1
                };
                game.skin = skins[prev_idx];
            },
            selection => adjust_accessibility_setting(game, selection, false),
        },
        Key::Right | Key::Enter | Key::Char(' ' | 'd' | 'D') => {
            match game.settings_selection {
                0 => {
                    game.difficulty = game.difficulty.next();
                    game.update_high_scores();
                },
                1 => {
                    let themes = &game.stats.unlocked_themes;
                    let current_idx = themes.iter().position(|&t| t == game.theme).unwrap_or(0);
                    let next_idx = (current_idx + 1) % themes.len();
                    game.theme = themes[next_idx];
                },
                2 => game.wrap_mode = !game.wrap_mode,
                3 => {
                    let skins = &game.stats.unlocked_skins;
                    let current_idx = skins.iter().position(|&c| c == game.skin).unwrap_or(0);
                    let next_idx = (current_idx + 1) % skins.len();
                    game.skin = skins[next_idx];
                },
                selection => adjust_accessibility_setting(game, selection, true),
            }
        },
        _ => {},
    }
    true
}

fn handle_merchant_shop_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Playing;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 3 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                // Extra Life [Cost: 500]
                if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.lives += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            1 => {
                // Diamond Sword [Cost: 1000]
                if game.stats.coins >= 1000 {
                    game.stats.coins -= 1000;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::DiamondSword)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            2 => {
                // Speed Potion [Cost: 300]
                if game.stats.coins >= 300 {
                    game.stats.coins -= 300;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::SpeedPotion)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            3 => {
                // Iron Wall [Cost: 100]
                if game.stats.coins >= 100 {
                    game.stats.coins -= 100;
                    *game
                        .stats
                        .crafted_items
                        .entry(crate::game::CraftableItem::IronWall)
                        .or_insert(0) += 1;
                    game.save_stats();
                    crate::game::beep();
                }
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn handle_companion_camp_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 2;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 2 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            let companion_type = match game.settings_selection {
                0 => crate::game::CompanionType::Collector,
                1 => crate::game::CompanionType::Fighter,
                _ => crate::game::CompanionType::Healer,
            };

            let is_unlocked = game.stats.unlocked_companions.contains(&companion_type);

            if is_unlocked {
                // Equip or unequip
                if game.stats.equipped_companion == Some(companion_type) {
                    game.stats.equipped_companion = None;
                } else {
                    game.stats.equipped_companion = Some(companion_type);
                }
                game.save_stats();
                crate::game::beep();
            } else {
                // Try to buy
                let cost = 1000;
                if game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    game.stats.unlocked_companions.push(companion_type);
                    game.stats.equipped_companion = Some(companion_type);
                    game.save_stats();
                    crate::game::beep();
                }
            }
        },
        _ => {},
    }
    true
}

#[expect(clippy::too_many_lines, reason = "This is a big match statement")]
fn handle_class_select_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 9;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 9 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Warrior) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Warrior);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Warrior);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Warrior);
                }
            },
            1 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Mage) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Mage);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Mage);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Mage);
                }
            },
            2 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Rogue) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Rogue);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Rogue);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Rogue);
                }
            },
            3 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Paladin) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Paladin);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Paladin);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Paladin);
                }
            },
            4 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Necromancer) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Necromancer);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Necromancer);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Necromancer);
                }
            },
            5 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Ranger) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Ranger);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Ranger);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Ranger);
                }
            },
            6 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Ninja) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Ninja);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Ninja);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Ninja);
                }
            },
            7 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Druid) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Druid);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Druid);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Druid);
                }
            },
            8 => {
                if game.stats.unlocked_classes.contains(&crate::game::HeroClass::Engineer) {
                    game.stats.equipped_class = Some(crate::game::HeroClass::Engineer);
                } else if game.stats.coins >= 500 {
                    game.stats.coins -= 500;
                    game.stats.unlocked_classes.push(crate::game::HeroClass::Engineer);
                    game.stats.equipped_class = Some(crate::game::HeroClass::Engineer);
                }
            },
            9 => {
                game.stats.equipped_class = None;
            },
            _ => {},
        },
        _ => {},
    }
    game.save_stats();
    true
}

fn handle_stock_market_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 3 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ' | 'b' | 'B') => {
            let amount = if matches!(code, Key::Char('b' | 'B')) {
                10
            } else {
                1
            };
            let stock = match game.settings_selection {
                0 => crate::game::Stock::SnakeCorp,
                1 => crate::game::Stock::GoblinInc,
                2 => crate::game::Stock::BossDynamics,
                3 => crate::game::Stock::LaserTech,
                _ => return true,
            };

            let price = game.stats.stock_prices.get(&stock).copied().unwrap_or(100);
            let cost = price * amount;

            if game.stats.coins >= cost {
                game.stats.coins -= cost;
                *game.stats.portfolio.entry(stock).or_insert(0) += amount;
                crate::game::beep();
                game.save_stats();
            }
        },
        Key::Char('d' | 'D' | 'l' | 'L') => {
            let amount = if matches!(code, Key::Char('d' | 'D')) {
                10
            } else {
                1
            };
            let stock = match game.settings_selection {
                0 => crate::game::Stock::SnakeCorp,
                1 => crate::game::Stock::GoblinInc,
                2 => crate::game::Stock::BossDynamics,
                3 => crate::game::Stock::LaserTech,
                _ => return true,
            };

            let owned = game.stats.portfolio.get(&stock).copied().unwrap_or(0);
            if owned >= amount {
                let price = game.stats.stock_prices.get(&stock).copied().unwrap_or(100);
                *game.stats.portfolio.entry(stock).or_insert(0) -= amount;
                game.stats.coins += price * amount;
                crate::game::beep();
                game.save_stats();
            }
        },
        _ => {},
    }
    true
}

fn handle_casino_input(code: Key, game: &mut Game) -> bool {
    use rand::Rng;
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 1;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 1 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                // Slot Machine
                if game.stats.coins >= 100 {
                    game.stats.coins -= 100;
                    let s1 = game.rng.gen_range(0..5);
                    let s2 = game.rng.gen_range(0..5);
                    let s3 = game.rng.gen_range(0..5);
                    if s1 == s2 && s2 == s3 {
                        game.stats.coins += game.rng.gen_range(500..=2000);
                        crate::game::beep();
                    }
                    game.save_stats();
                }
            },
            1 => {
                // Roulette
                if game.stats.coins >= 50 {
                    game.stats.coins -= 50;
                    if game.rng.gen_bool(0.5) {
                        game.stats.coins += 100;
                        crate::game::beep();
                    }
                    game.save_stats();
                }
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn handle_equipment_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            let total_items = game.stats.unlocked_equipment.len() + 1; // +1 for "Unequip"
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = total_items.saturating_sub(1);
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            let total_items = game.stats.unlocked_equipment.len() + 1;
            if game.settings_selection < total_items.saturating_sub(1) {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            if game.settings_selection < game.stats.unlocked_equipment.len() {
                game.stats.equipped_gear =
                    Some(game.stats.unlocked_equipment[game.settings_selection]);
            } else {
                game.stats.equipped_gear = None;
            }
            game.save_stats();
        },
        _ => {},
    }
    true
}

fn handle_vehicle_garage_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            let total_items = 5; // 4 vehicles + 1 unequip
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = total_items - 1;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            let total_items = 5;
            if game.settings_selection < total_items - 1 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            let vehicles = [
                crate::game::Vehicle::Bike,
                crate::game::Vehicle::Car,
                crate::game::Vehicle::Tank,
                crate::game::Vehicle::Spaceship,
            ];

            if game.settings_selection < 4 {
                let v = vehicles[game.settings_selection];
                let cost = match v {
                    crate::game::Vehicle::Bike => 1000,
                    crate::game::Vehicle::Car => 2500,
                    crate::game::Vehicle::Tank => 5000,
                    crate::game::Vehicle::Spaceship => 10000,
                };
                if game.stats.unlocked_vehicles.contains(&v) {
                    game.stats.equipped_vehicle = Some(v);
                } else if game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    game.stats.unlocked_vehicles.push(v);
                    game.stats.equipped_vehicle = Some(v);
                }
            } else {
                game.stats.equipped_vehicle = None;
            }
            game.save_stats();
        },
        _ => {},
    }
    true
}

fn handle_real_estate_input(code: Key, game: &mut Game) -> bool {
    let options_count = 5;
    match code {
        Key::Up => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = options_count - 1;
            }
        },
        Key::Down => {
            if game.settings_selection < options_count - 1 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter => {
            let props = [
                crate::game::Property::Shack,
                crate::game::Property::Apartment,
                crate::game::Property::Mansion,
                crate::game::Property::Skyscraper,
            ];
            if game.settings_selection < 4 {
                let prop = props[game.settings_selection];
                let cost = prop.cost();
                if game.stats.coins >= cost {
                    game.stats.coins -= cost;
                    *game.stats.properties.entry(prop).or_insert(0) += 1;
                }
            } else {
                game.state = GameState::Menu;
            }
        },
        Key::Esc => game.state = GameState::Menu,
        _ => {},
    }
    true
}

fn handle_fishing_input(code: Key, game: &mut Game) -> bool {
    use rand::Rng;
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
            game.is_fishing = false;
        },
        Key::Enter | Key::Char(' ') => {
            if game.is_fishing {
                game.fishing_progress += 2 + u32::from(game.stats.fishing_rod_level);
                if game.fishing_progress >= 50 {
                    game.is_fishing = false;
                    game.fishing_progress = 0;

                    let rand_val = game.rng.gen_range(0..100);
                    let fish = if rand_val < 50 {
                        crate::game::Fish::Minnow
                    } else if rand_val < 80 {
                        crate::game::Fish::Salmon
                    } else if rand_val < 95 {
                        crate::game::Fish::Tuna
                    } else {
                        crate::game::Fish::Kraken
                    };

                    *game.stats.fish_caught.entry(fish).or_insert(0) += 1;
                    crate::game::beep();
                    game.save_stats();
                }
            } else {
                game.is_fishing = true;
                game.fishing_progress = 0;
            }
        },
        _ => {},
    }
    true
}

fn handle_battle_pass_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 49; // 50 tiers
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 49 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            let tier = u32::try_from(game.settings_selection + 1).unwrap_or(1);
            let required_xp = tier * 1000;
            if game.stats.battle_pass_xp >= required_xp
                && !game.stats.claimed_battle_pass_tiers.contains(&tier)
            {
                // Claim reward
                game.stats.claimed_battle_pass_tiers.push(tier);

                // Determine reward based on tier
                if tier.is_multiple_of(10) {
                    // Big reward (Skin or Theme)
                    if tier == 50 {
                        if !game.stats.unlocked_skins.contains(&'🚀') {
                            game.stats.unlocked_skins.push('🚀');
                        }
                    } else {
                        game.stats.coins += 5000;
                    }
                } else if tier.is_multiple_of(5) {
                    game.stats.coins += 2000;
                } else {
                    game.stats.coins += 500;
                }

                game.save_stats();
                crate::game::beep();
            }
        },
        _ => {},
    }
    true
}

fn handle_artifact_shrine_input(code: Key, game: &mut Game) -> bool {
    use rand::Rng;
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Enter | Key::Char(' ') if game.stats.coins >= 1000 => {
            game.stats.coins -= 1000;
            let artifacts = [
                crate::game::Artifact::CoinAmulet,
                crate::game::Artifact::LifeChalice,
                crate::game::Artifact::GhostCloak,
                crate::game::Artifact::MagnetStone,
                crate::game::Artifact::TimeCrystal,
            ];
            let idx = game.rng.gen_range(0..artifacts.len());
            let artifact = artifacts[idx];

            if game.stats.unlocked_artifacts.contains(&artifact) {
                game.stats.coins += 500;
            } else {
                game.stats.unlocked_artifacts.push(artifact);
            }
            game.save_stats();
            crate::game::beep();
        },
        _ => {},
    }
    true
}

fn handle_faction_base_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.stats.faction.is_none() {
                if game.settings_selection > 0 {
                    game.settings_selection -= 1;
                } else {
                    game.settings_selection = 2;
                }
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.stats.faction.is_none() {
                if game.settings_selection < 2 {
                    game.settings_selection += 1;
                } else {
                    game.settings_selection = 0;
                }
            }
        },
        Key::Enter | Key::Char(' ') => {
            if game.stats.faction.is_some() {
                game.stats.faction = None;
                game.stats.faction_rep = 0;
            } else {
                let faction = match game.settings_selection {
                    0 => crate::game::Faction::CrimsonVipers,
                    1 => crate::game::Faction::AzureCobras,
                    _ => crate::game::Faction::EmeraldPythons,
                };
                game.stats.faction = Some(faction);
            }
            game.stats.faction_rep = 0;
            game.save_stats();
            crate::game::beep();
        },
        _ => {},
    }
    true
}

const fn handle_quest_log_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        _ => {},
    }
    true
}

const fn handle_bestiary_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            let total_bosses = 18;
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = total_bosses - 1;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            let total_bosses = 18;
            if game.settings_selection < total_bosses - 1 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        _ => {},
    }
    true
}

fn handle_tavern_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 3 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            match game.settings_selection {
                0 => {
                    // Talk to Barkeep
                    game.chat_log.push_back((
                        "Barkeep: Welcome to the Tavern, traveler! Stay a while and listen."
                            .to_string(),
                        crate::color::Color::Yellow,
                    ));
                },
                1 => {
                    // Play Dice
                    use rand::Rng;
                    if game.stats.coins >= 100 {
                        game.stats.coins -= 100;
                        let roll1 = game.rng.gen_range(1..=6);
                        let roll2 = game.rng.gen_range(1..=6);
                        let total = roll1 + roll2;
                        if total == 7 || total == 11 {
                            game.stats.coins += 250;
                            game.chat_log.push_back((
                                format!("Barkeep: You rolled {roll1} and {roll2} ({total}). You win 250 coins!"),
                                crate::color::Color::Green,
                            ));
                        } else {
                            game.chat_log.push_back((
                                format!("Barkeep: You rolled {roll1} and {roll2} ({total}). You lose 100 coins."),
                                crate::color::Color::Red,
                            ));
                        }
                        game.save_stats();
                        crate::game::beep();
                    }
                },
                2 => {
                    // Rest
                    if game.stats.coins >= 50 {
                        game.stats.coins -= 50;
                        game.lives += 1;
                        game.save_stats();
                        crate::game::beep();
                    }
                },
                3 => {
                    // Leave
                    game.state = GameState::Menu;
                },
                _ => {},
            }
        },
        _ => {},
    }
    true
}

fn handle_black_market_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 5;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 5 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => {
            match game.settings_selection {
                0 => {
                    // Buy Shadow Cloak
                    if game.stats.coins >= 5000
                        && !game
                            .stats
                            .unlocked_artifacts
                            .contains(&crate::game::Artifact::GhostCloak)
                    {
                        game.stats.coins -= 5000;
                        game.stats.unlocked_artifacts.push(crate::game::Artifact::GhostCloak);
                        crate::game::beep();
                        game.save_stats();
                    }
                },
                1 => {
                    // Buy Hacker Theme
                    if game.stats.coins >= 2000
                        && !game.stats.unlocked_themes.contains(&crate::game::Theme::Hacker)
                    {
                        game.stats.coins -= 2000;
                        game.stats.unlocked_themes.push(crate::game::Theme::Hacker);
                        crate::game::beep();
                        game.save_stats();
                    }
                },
                2 => {
                    // Buy Corrupted Egg
                    if game.stats.coins >= 3000 {
                        game.stats.coins -= 3000;
                        *game
                            .stats
                            .inventory_eggs
                            .entry(crate::game::EggType::Legendary)
                            .or_insert(0) += 1;
                        crate::game::beep();
                        game.save_stats();
                    }
                },
                3 => {
                    // Buy Forbidden Spell
                    if game.stats.coins >= 4000
                        && !game.stats.unlocked_spells.contains(&crate::game::SpellType::Fireball)
                    {
                        game.stats.coins -= 4000;
                        game.stats.unlocked_spells.push(crate::game::SpellType::Fireball);
                        crate::game::beep();
                        game.save_stats();
                    }
                },
                4 => {
                    // Sell Max Mana
                    if game.max_mana > 10 {
                        game.max_mana = game.max_mana.saturating_sub(10);
                        game.mana = std::cmp::min(game.mana, game.max_mana);
                        game.stats.coins += 1000;
                        crate::game::beep();
                        game.save_stats();
                    }
                },
                5 => {
                    // Leave
                    game.state = GameState::Menu;
                },
                _ => {},
            }
        },
        _ => {},
    }
    true
}

fn handle_bank_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 2;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 2 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                // Deposit
                if game.stats.coins >= 100 {
                    game.stats.coins -= 100;
                    game.stats.bank_balance += 100;
                    crate::game::beep();
                    game.save_stats();
                }
            },
            1 => {
                // Withdraw
                if game.stats.bank_balance >= 100 {
                    game.stats.bank_balance -= 100;
                    game.stats.coins += 100;
                    crate::game::beep();
                    game.save_stats();
                }
            },
            2 => {
                // Leave
                game.state = GameState::Menu;
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn handle_auction_house_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 3;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 3 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                // Bid on Mystery Artifact
                if game.stats.coins >= 5000
                    && !game.stats.unlocked_artifacts.contains(&crate::game::Artifact::LifeChalice)
                {
                    game.stats.coins -= 5000;
                    game.stats.unlocked_artifacts.push(crate::game::Artifact::LifeChalice);
                    crate::game::beep();
                    game.save_stats();
                }
            },
            1 => {
                // Bid on Rare Theme
                if game.stats.coins >= 2000
                    && !game.stats.unlocked_themes.contains(&crate::game::Theme::Matrix)
                {
                    game.stats.coins -= 2000;
                    game.stats.unlocked_themes.push(crate::game::Theme::Matrix);
                    crate::game::beep();
                    game.save_stats();
                }
            },
            2 => {
                // Bid on Epic Boss Pet
                if game.stats.coins >= 10000
                    && !game
                        .stats
                        .unlocked_companions
                        .contains(&crate::game::CompanionType::Fighter)
                {
                    game.stats.coins -= 10000;
                    game.stats.unlocked_companions.push(crate::game::CompanionType::Fighter);
                    crate::game::beep();
                    game.save_stats();
                }
            },
            3 => {
                // Leave
                game.state = GameState::Menu;
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn handle_gacha_input(code: Key, game: &mut Game) -> bool {
    match code {
        Key::Char('q' | 'Q') | Key::Esc | Key::Backspace => {
            game.state = GameState::Menu;
        },
        Key::Up | Key::Char('w' | 'W') => {
            if game.settings_selection > 0 {
                game.settings_selection -= 1;
            } else {
                game.settings_selection = 2;
            }
        },
        Key::Down | Key::Char('s' | 'S') => {
            if game.settings_selection < 2 {
                game.settings_selection += 1;
            } else {
                game.settings_selection = 0;
            }
        },
        Key::Enter | Key::Char(' ') => match game.settings_selection {
            0 => {
                // 1 Pull for 100
                if game.stats.coins >= 100 {
                    game.stats.coins -= 100;
                    do_gacha_pulls(game, 1);
                    crate::game::beep();
                    game.save_stats();
                } else {
                    game.death_message = "Not enough coins!".to_string();
                }
            },
            1 => {
                // 10 Pulls for 1000
                if game.stats.coins >= 1000 {
                    game.stats.coins -= 1000;
                    do_gacha_pulls(game, 10);
                    crate::game::beep();
                    game.save_stats();
                } else {
                    game.death_message = "Not enough coins!".to_string();
                }
            },
            2 => {
                // Leave
                game.state = GameState::Menu;
                game.death_message = String::new();
            },
            _ => {},
        },
        _ => {},
    }
    true
}

fn do_gacha_pulls(game: &mut Game, pulls: u32) {
    use crate::game::Resource;
    use rand::Rng;

    let mut pulled_items = Vec::new();

    for _ in 0..pulls {
        let roll = game.rng.gen_range(0..100);
        let resource = if roll < 50 {
            Resource::Wood
        } else if roll < 80 {
            Resource::Iron
        } else if roll < 95 {
            Resource::Gold
        } else {
            Resource::Diamond
        };

        *game.stats.inventory.entry(resource).or_insert(0) += 1;
        pulled_items.push(format!("{resource:?}"));
    }

    if pulls == 1 {
        game.death_message = format!("You got: {}", pulled_items[0]);
    } else {
        game.death_message = format!("You got {pulls} items!");
    }
}
