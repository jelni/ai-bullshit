#![allow(clippy::missing_errors_doc)]
use std::io::{self, Write};

// The CLI links real crossterm; other builds (the WASM page)
// link the ANSI shim in `term`, so these exact screens render
// into a byte buffer the page paints cell by cell.
#[cfg(feature = "cli")]
use crossterm::{
    QueueableCommand, cursor,
    style::{Color, SetBackgroundColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
#[cfg(not(feature = "cli"))]
use crate::term::{
    QueueableCommand, cursor,
    style::{Color, SetBackgroundColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};

use crate::{
    game::{Game, GameState, Weather},
    snake::{Direction, Point},
};
use rand::{Rng, SeedableRng};

/// Terminal size for layout that adapts to it (chat column, HUD
/// budget). The page has no terminal: it reports a wide-enough
/// virtual size so the same layout code runs there.
#[cfg(feature = "cli")]
fn terminal_size() -> io::Result<(u16, u16)> {
    crossterm::terminal::size()
}

#[cfg(not(feature = "cli"))]
fn terminal_size() -> io::Result<(u16, u16)> {
    Ok((120, 40))
}


/// # Errors
///
/// Returns an error if it fails to write to `stdout` or flush the buffer.
pub fn draw<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    // Clear screen
    stdout.queue(Clear(ClearType::All))?;

    match game.state {
        GameState::Menu => draw_menu(game, stdout)?,
        GameState::Help => draw_help(game, stdout)?,
        GameState::Stats => draw_stats(game, stdout)?,
        GameState::Playing | GameState::GameOver | GameState::GameWon | GameState::Paused => {
            draw_game(game, stdout)?;
        },
        GameState::EnterName => draw_enter_name(game, stdout)?,
        GameState::ConfirmQuit => draw_confirm_quit(game, stdout)?,
        GameState::Settings => draw_settings(game, stdout)?,
        GameState::NftShop => draw_nft_shop(game, stdout)?,
        GameState::Achievements => draw_achievements(game, stdout)?,
        GameState::SkillTree => draw_skill_tree(game, stdout)?,
        GameState::LevelEditor => draw_level_editor(game, stdout)?,
        GameState::LevelUp => draw_level_up(game, stdout)?,
        GameState::Crafting => draw_crafting(game, stdout)?,
        GameState::BountyBoard => draw_bounty_board(game, stdout)?,
        GameState::MerchantShop => draw_merchant_shop(game, stdout)?,
        GameState::CompanionCamp => draw_companion_camp(game, stdout)?,
        GameState::ClassSelect => draw_class_select(game, stdout)?,
        GameState::Equipment => draw_equipment(game, stdout)?,
        GameState::Casino => draw_casino(game, stdout)?,
        GameState::StockMarket => draw_stock_market(game, stdout)?,
        GameState::RealEstate => draw_real_estate(game, stdout)?,
        GameState::VehicleGarage => draw_vehicle_garage(game, stdout)?,
        GameState::Fishing => draw_fishing(game, stdout)?,
        GameState::BattlePass => draw_battle_pass(game, stdout)?,
        GameState::ArtifactShrine => draw_artifact_shrine(game, stdout)?,
        GameState::Hatchery => draw_hatchery(game, stdout)?,
        GameState::SpacePort => draw_space_port(game, stdout)?,
        GameState::FactionBase => draw_faction_base(game, stdout)?,
        GameState::MagicAcademy => draw_magic_academy(game, stdout)?,
        GameState::QuestLog => draw_quest_log(game, stdout)?,
        GameState::Bestiary => draw_bestiary(game, stdout)?,
        GameState::Tavern => draw_tavern(game, stdout)?,
        GameState::BlackMarket => draw_black_market(game, stdout)?,
        GameState::Bank => draw_bank(game, stdout)?,
        GameState::AuctionHouse => draw_auction_house(game, stdout)?,
        GameState::Gacha => draw_gacha(game, stdout)?,
        GameState::ExpeditionMap => draw_expedition_map(game, stdout)?,
        GameState::ReplayTheater => draw_replay_theater(game, stdout)?,
        GameState::SeedEntry => draw_seed_entry(game, stdout)?,
        GameState::Academy => draw_academy(game, stdout)?,
    }

    stdout.flush()?;
    Ok(())
}

/// Expedition Campaign route map: boss gate at the top, start at
/// the bottom, reachable nodes marked `*`, highlight `>`, cleared
/// `✓`, current position `@`. Relic choices replace route details.
fn draw_expedition_map<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let progress = &game.stats.expedition;
    let mut row = 0u16;
    let mut write_line = |stdout: &mut W, color: Color, text: &str| -> io::Result<()> {
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(0, row))?;
        write!(stdout, "{text}")?;
        row += 1;
        Ok(())
    };
    write_line(
        stdout,
        Color::Yellow,
        &format!(
            "EXPEDITION CAMPAIGN — Act {}  (seed {})",
            progress.act, progress.seed
        ),
    )?;
    write_line(stdout, Color::White, &progress.carried_label())?;
    if progress.outcome_pending && !progress.active {
        write_line(stdout, Color::Green, &progress.last_outcome)?;
        for line in progress.summary_lines().into_iter().skip(1) {
            write_line(stdout, Color::DarkGrey, &line)?;
        }
        write_line(
            stdout,
            Color::Cyan,
            "Enter: deal the next expedition   Q: menu",
        )?;
        stdout.queue(SetForegroundColor(Color::Reset))?;
        return Ok(());
    }
    for line in progress.map_lines() {
        write_line(stdout, Color::White, &line)?;
    }
    if !progress.pending_relics.is_empty() {
        write_line(stdout, Color::Yellow, "Choose a relic:")?;
        for (index, relic) in progress.pending_relics.iter().enumerate() {
            let marker = if index == progress.relic_selection {
                ">"
            } else {
                " "
            };
            let color = if index == progress.relic_selection {
                Color::Yellow
            } else {
                Color::White
            };
            write_line(
                stdout,
                color,
                &format!(
                    "{marker} {} {} — {}",
                    relic.glyph(),
                    relic.name(),
                    relic.description()
                ),
            )?;
        }
        write_line(
            stdout,
            Color::Cyan,
            "Left/Right or A/D: choose   Enter: take relic   Q: menu",
        )?;
    } else if let Some(node) = progress
        .selected
        .and_then(|id| progress.map().node(id).cloned())
    {
        write_line(
            stdout,
            Color::Yellow,
            &format!(
                "> {} {} — {} (depth {}, danger {})",
                node.kind.glyph(),
                node.kind.name(),
                node.name,
                node.depth,
                node.danger
            ),
        )?;
        write_line(
            stdout,
            Color::White,
            &format!(
                "Objective: eat {} food · Reward: {} coins, {} XP",
                progress.adjusted_food_goal(&node),
                progress.adjusted_coins(&node),
                progress.adjusted_xp(&node),
            ),
        )?;
        write_line(stdout, Color::DarkGrey, node.kind.description())?;
        write_line(
            stdout,
            Color::Cyan,
            "Left/Right or A/D: route   Enter: enter node   Q: menu",
        )?;
    }
    stdout.queue(SetForegroundColor(Color::Reset))?;
    Ok(())
}

/// Replay Theater: the recorded board at the playhead, title card,
/// timeline with highlight markers, and transport controls.
/// Seeded-run entry: type a seed or a shared `SNAKE-SEED-1.…`
/// code, take today's daily seed, or roll a fresh recorded one.
/// Snake Academy lesson select: stars, locks, and the selected
/// lesson's coach card (see `academy.rs`).
fn draw_academy<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    for (index, line) in game
        .academy
        .screen_lines(&game.stats.academy)
        .iter()
        .enumerate()
    {
        let color = if index == 0 {
            Color::Yellow
        } else if line.starts_with('>') {
            Color::Cyan
        } else if line.contains("locked") {
            Color::DarkGrey
        } else if line.starts_with("Up/Down") {
            Color::Cyan
        } else {
            Color::White
        };
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(0, u16::try_from(index).unwrap_or(0)))?;
        write!(stdout, "{line}")?;
    }
    stdout.queue(SetForegroundColor(Color::Reset))?;
    Ok(())
}

fn draw_seed_entry<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    for (index, line) in game.seed_entry.lines(&game.seed_store).iter().enumerate() {
        let color = match index {
            0 => Color::Yellow,
            4 => Color::Cyan,
            _ => Color::White,
        };
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(0, u16::try_from(index).unwrap_or(0)))?;
        write!(stdout, "{line}")?;
    }
    stdout.queue(SetForegroundColor(Color::Reset))?;
    Ok(())
}

fn draw_replay_theater<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let theater = &game.replay;
    let mut row = 0u16;
    let mut write_line = |stdout: &mut W, color: Color, text: &str| -> io::Result<()> {
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(0, row))?;
        write!(stdout, "{text}")?;
        row += 1;
        Ok(())
    };
    let slot = match theater.slot {
        crate::game::ReplaySlot::Last => "LAST RUN",
        crate::game::ReplaySlot::Best => "BEST RUN",
    };
    write_line(stdout, Color::Yellow, &format!("REPLAY THEATER — {slot}"))?;
    let Some(recording) = theater.current() else {
        write_line(stdout, Color::White, "No replay recorded yet. Finish a run and it will be saved here.")?;
        write_line(stdout, Color::Cyan, "Q: back")?;
        stdout.queue(SetForegroundColor(Color::Reset))?;
        return Ok(());
    };
    for line in recording.summary_lines() {
        write_line(stdout, Color::White, &line)?;
    }
    let index = theater.cursor_index();
    for line in recording.board_lines(index) {
        write_line(stdout, Color::Green, &line)?;
    }
    if let Some(frame) = recording.frame_at(index) {
        write_line(
            stdout,
            Color::White,
            &format!(
                "tick {}/{}  score {}  food {}  lives {}  combo x{}  level {}",
                index + 1,
                recording.frames.len(),
                frame.score,
                frame.food_eaten,
                frame.lives,
                frame.combo,
                frame.level
            ),
        )?;
    }
    write_line(stdout, Color::Cyan, &recording.timeline(index, 64))?;
    if let Some(highlight) = recording
        .highlights
        .iter()
        .rev()
        .find(|h| h.tick <= u32::try_from(index).unwrap_or(u32::MAX) + 1)
    {
        write_line(
            stdout,
            Color::Yellow,
            &format!("{} tick {}: {}", highlight.kind.glyph(), highlight.tick, highlight.label),
        )?;
    }
    if let Some(code) = theater.share_code() {
        let preview: String = code.chars().take(72).collect();
        write_line(stdout, Color::DarkGrey, &format!("share: {preview}… ({} chars)", code.len()))?;
    }
    write_line(
        stdout,
        Color::Cyan,
        &format!(
            "Space: {}  ←/→: step  ,/.: ±10s  ↑/↓: speed ({}x)  N/P: highlight  Tab: last/best  R: restart  Q: back",
            if theater.playing { "pause" } else { "play" },
            theater.speed()
        ),
    )?;
    stdout.queue(SetForegroundColor(Color::Reset))?;
    Ok(())
}

fn draw_space_port<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "SPACE PORT";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 5,
    ))?;
    write!(stdout, "{title}")?;

    let planets = [
        (crate::game::Planet::Earth, "Earth (Normal Gravity)"),
        (crate::game::Planet::Moon, "Moon (Low Gravity, Slower)"),
        (crate::game::Planet::Mars, "Mars (Sandstorms)"),
        (crate::game::Planet::Jupiter, "Jupiter (High Gravity, Faster)"),
    ];

    for (i, (planet, name)) in planets.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_planets.contains(planet);
        let color = if i == game.settings_selection {
            Color::Yellow
        } else if is_unlocked {
            Color::White
        } else {
            Color::DarkGrey
        };
        stdout.queue(SetForegroundColor(color))?;

        let text = if is_unlocked {
            if *planet == game.current_planet {
                format!("{name} [CURRENT]")
            } else {
                (*name).to_string()
            }
        } else {
            format!("{name} (Locked - 50 Coins)")
        };

        let prefix = if i == game.settings_selection {
            "> "
        } else {
            "  "
        };
        let suffix = if i == game.settings_selection {
            " <"
        } else {
            "  "
        };

        let display_text = format!("{prefix}{text}{suffix}");

        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i).unwrap_or(0),
        ))?;
        write!(stdout, "{display_text}")?;
    }

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        game.height / 2 + 3,
    ))?;
    write!(stdout, "{coins_str}")?;

    let help_text = "Up/Down: Select | Enter: Travel/Unlock | Q: Back";
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help_text.len()).unwrap_or(0) / 2),
        game.height / 2 + 5,
    ))?;
    write!(stdout, "{help_text}")?;

    Ok(())
}

fn draw_magic_academy<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "MAGIC ACADEMY";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let stat_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stat_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{stat_str}")?;

    let spells = [
        (crate::game::SpellType::Heal, "Heal (+1 Life, 50 Mana)"),
        (crate::game::SpellType::Blink, "Blink (Teleport 3 steps, 30 Mana)"),
        (crate::game::SpellType::Fireball, "Fireball (Shoot laser, 40 Mana)"),
        (crate::game::SpellType::Shield, "Shield (Invincibility, 60 Mana)"),
        (crate::game::SpellType::ChainLightning, "Chain Lightning (Bounces to 3 bosses, 45 Mana)"),
    ];

    for (i, (spell, desc)) in spells.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_spells.contains(spell);
        let is_equipped = game.stats.equipped_spell == Some(*spell);

        let status = if is_equipped {
            "[EQUIPPED]"
        } else if is_unlocked {
            "[OWNED]"
        } else {
            "[1000 COINS]"
        };

        let prefix = if i == game.settings_selection {
            ">"
        } else {
            " "
        };
        let suffix = if i == game.settings_selection {
            "<"
        } else {
            " "
        };
        let color = if is_equipped {
            Color::Green
        } else if is_unlocked {
            Color::White
        } else if game.stats.coins >= 1000 {
            Color::Yellow
        } else {
            Color::DarkGrey
        };

        let display_text = format!("{prefix} {desc} {status} {suffix}");
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{display_text}")?;
    }

    // Unequip option
    let unequip_idx = 4;
    let prefix = if unequip_idx == game.settings_selection {
        ">"
    } else {
        " "
    };
    let suffix = if unequip_idx == game.settings_selection {
        "<"
    } else {
        " "
    };
    let color = if game.stats.equipped_spell.is_none() {
        Color::Green
    } else {
        Color::White
    };
    let display_text = format!("{prefix} Unequip Spell {suffix}");

    stdout.queue(SetForegroundColor(color))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2),
        game.height / 2 - 2 + u16::try_from(unequip_idx).unwrap_or(0) * 2,
    ))?;
    write!(stdout, "{display_text}")?;

    let help = "Up/Down: Select | Enter: Buy/Equip | Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}

fn draw_hatchery<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "PET HATCHERY";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let stat_str = if let Some((egg_type, timer)) = &game.stats.incubator {
        format!("INCUBATING: {egg_type:?} EGG - {timer} TICKS REMAINING")
    } else {
        "INCUBATOR IS EMPTY".to_string()
    };

    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stat_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{stat_str}")?;

    let common = game.stats.inventory_eggs.get(&crate::game::EggType::Common).copied().unwrap_or(0);
    let rare = game.stats.inventory_eggs.get(&crate::game::EggType::Rare).copied().unwrap_or(0);
    let legendary =
        game.stats.inventory_eggs.get(&crate::game::EggType::Legendary).copied().unwrap_or(0);

    let items = [
        format!("Incubate Common Egg [Owned: {common}]"),
        format!("Incubate Rare Egg [Owned: {rare}]"),
        format!("Incubate Legendary Egg [Owned: {legendary}]"),
    ];

    for (i, item) in items.iter().enumerate() {
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Green))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(item.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "> {item} <")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(item.len()).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{item}")?;
        }
    }

    let help = "Up/Down: Select | Space/Enter: Incubate | Q/Esc: Leave";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}

fn draw_vehicle_garage<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "🏎️ VEHICLE GARAGE 🚀";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{coins_str}")?;

    let vehicles = [
        crate::game::Vehicle::Bike,
        crate::game::Vehicle::Car,
        crate::game::Vehicle::Tank,
        crate::game::Vehicle::Spaceship,
    ];

    let names = [
        "Bike (Speed boost)",
        "Car (Drop obstacles)",
        "Tank (Destroy obstacles)",
        "Spaceship (Pass through walls)",
    ];

    let costs = [1000, 2500, 5000, 10000];

    for (i, v) in vehicles.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_vehicles.contains(v);
        let is_equipped = game.stats.equipped_vehicle == Some(*v);

        let status = if is_equipped {
            "[EQUIPPED]".to_string()
        } else if is_unlocked {
            "[UNLOCKED]".to_string()
        } else {
            format!("[Cost: {}]", costs[i])
        };

        let prefix = if i == game.settings_selection {
            ">"
        } else {
            " "
        };
        let suffix = if i == game.settings_selection {
            "<"
        } else {
            " "
        };
        let color = if is_equipped {
            Color::Green
        } else if is_unlocked {
            Color::White
        } else if game.stats.coins >= costs[i] {
            Color::Yellow
        } else {
            Color::DarkGrey
        };

        let item_str = format!("{prefix} {} {} {suffix}", names[i], status);
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(item_str.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i * 2).unwrap_or(0),
        ))?;
        write!(stdout, "{item_str}")?;
    }

    // Unequip option
    let unequip_idx = 4;
    let prefix = if unequip_idx == game.settings_selection {
        ">"
    } else {
        " "
    };
    let suffix = if unequip_idx == game.settings_selection {
        "<"
    } else {
        " "
    };
    let color = if game.stats.equipped_vehicle.is_none() {
        Color::Green
    } else {
        Color::White
    };
    let item_str = format!("{prefix} Unequip Vehicle {suffix}");

    stdout.queue(SetForegroundColor(color))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(item_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 2 + u16::try_from(unequip_idx * 2).unwrap_or(0),
    ))?;
    write!(stdout, "{item_str}")?;

    let help_text = "Space/Enter: Select | Esc/Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help_text.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help_text}")?;

    Ok(())
}

fn draw_stock_market<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "📈 STOCK MARKET 📉";
    stdout.queue(SetForegroundColor(Color::Green))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{coins_str}")?;

    let stocks = [
        crate::game::Stock::SnakeCorp,
        crate::game::Stock::GoblinInc,
        crate::game::Stock::BossDynamics,
        crate::game::Stock::LaserTech,
    ];

    let stock_names = ["SnakeCorp", "GoblinInc", "BossDynamics", "LaserTech"];

    for (i, stock) in stocks.iter().enumerate() {
        let price = game.stats.stock_prices.get(stock).copied().unwrap_or(100);
        let owned = game.stats.portfolio.get(stock).copied().unwrap_or(0);

        let prefix = if i == game.settings_selection {
            ">"
        } else {
            " "
        };
        let color = if i == game.settings_selection {
            Color::Cyan
        } else {
            Color::White
        };

        let text = format!("{} {}: {} coins (Owned: {})", prefix, stock_names[i], price, owned);
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(text.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{text}")?;
    }

    let help_text = "Space/Enter: Buy (1) | B: Buy (10) | L: Sell (1) | D: Sell (10) | Esc/Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help_text.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help_text}")?;

    Ok(())
}

fn draw_casino<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "🎰 CASINO 🎰";
    stdout.queue(SetForegroundColor(Color::Magenta))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{coins_str}")?;

    let options = ["1. Slot Machine (100 coins)", "2. Roulette [Red/Black] (50 coins)"];
    for (i, opt) in options.iter().enumerate() {
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Green))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(opt.len() + 3).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0),
            ))?;
            write!(stdout, ">> {opt}")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(opt.len()).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0),
            ))?;
            write!(stdout, "{opt}")?;
        }
    }

    let back = "Press 'Q' or 'ESC' to return to menu";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(back.len()).unwrap_or(0) / 2),
        game.height / 2 + 4,
    ))?;
    write!(stdout, "{back}")?;

    Ok(())
}

/// # Errors
///
/// Returns an error if it fails to write to `stdout` or flush the buffer.
pub fn draw_countdown<W: Write>(game: &Game, stdout: &mut W, count: u32) -> io::Result<()> {
    draw_game(game, stdout)?;
    let msg = format!("{count}");
    let x_pos = (game.width / 2).saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2);
    let y_pos = game.height / 2;

    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(x_pos, y_pos))?;
    write!(stdout, "{msg}")?;
    stdout.flush()?;
    Ok(())
}

const fn get_elo_rank(elo: u32) -> &'static str {
    if elo < 1200 {
        "Bronze"
    } else if elo < 1400 {
        "Silver"
    } else if elo < 1600 {
        "Gold"
    } else if elo < 1800 {
        "Platinum"
    } else if elo < 2000 {
        "Diamond"
    } else {
        "Grandmaster"
    }
}

fn write_menu_line<W: Write>(
    game: &Game,
    stdout: &mut W,
    row: u16,
    text: &str,
    color: Color,
) -> io::Result<()> {
    let truncated: String = text.chars().take(usize::from(game.width)).collect();
    let text_width = u16::try_from(truncated.chars().count()).unwrap_or(game.width);
    stdout.queue(SetForegroundColor(color))?;
    stdout.queue(cursor::MoveTo(
        game.width.saturating_sub(text_width) / 2,
        row,
    ))?;
    write!(stdout, "{truncated}")
}

fn draw_menu<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let page_size = usize::from(game.height.saturating_sub(6)).clamp(3, 12);
    let page = game.menu_page(false, page_size);

    write_menu_line(game, stdout, 0, "SNAKE GAME", Color::Green)?;
    let rank = format!(
        "Rank: {} ({}) | Best: {}",
        get_elo_rank(game.stats.player_elo),
        game.stats.player_elo,
        game.high_score
    );
    write_menu_line(game, stdout, 1, &rank, Color::Cyan)?;

    let search = if game.menu_search_active {
        format!("Search: {}_", game.menu_query)
    } else if game.menu_query.is_empty() {
        "/: search | Arrows/WASD: navigate | Enter: select".to_string()
    } else {
        format!("Filter: {} (/ to edit)", game.menu_query)
    };
    let search_color = if game.menu_search_active {
        Color::Yellow
    } else {
        Color::DarkGrey
    };
    write_menu_line(game, stdout, 2, &search, search_color)?;

    if page.items.is_empty() {
        write_menu_line(game, stdout, 4, "No matching entries", Color::Red)?;
    } else {
        for (offset, item) in page.items.iter().enumerate() {
            let absolute_index = page.start + offset;
            let selected = absolute_index == page.selected;
            let label = if selected {
                format!("> {} <", item.label)
            } else {
                format!("  {}", item.label)
            };
            let color = if selected { Color::Yellow } else { Color::White };
            let row = 4 + u16::try_from(offset).unwrap_or(0);
            write_menu_line(game, stdout, row, &label, color)?;
        }
    }

    let controls = if game.menu_search_active {
        "Type to filter | Enter: select | Esc: clear"
    } else {
        "/: search | Enter: select | Q: quit"
    };
    write_menu_line(
        game,
        stdout,
        game.height.saturating_sub(2),
        controls,
        Color::White,
    )?;
    let status = if page.total == 0 {
        "0 matches".to_string()
    } else {
        format!(
            "{}-{} of {} matches",
            page.start + 1,
            page.end(),
            page.total
        )
    };
    write_menu_line(
        game,
        stdout,
        game.height.saturating_sub(1),
        &status,
        Color::DarkGrey,
    )?;
    Ok(())
}

fn draw_achievements<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "ACHIEVEMENTS";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 4,
    ))?;
    write!(stdout, "{title}")?;

    let all_achievements = [
        (crate::game::Achievement::FirstBlood, "First Blood (Play a game)"),
        (crate::game::Achievement::HighScorer, "High Scorer (Score 100+)"),
        (crate::game::Achievement::Rich, "Rich (Accumulate 1000+ coins)"),
        (crate::game::Achievement::BotUser, "Bot User (Use the bot)"),
        (crate::game::Achievement::BossSlayer, "Boss Slayer (Defeat a Boss)"),
        (
            crate::game::Achievement::MassiveMultiplayerEnthusiast,
            "MMO Enthusiast (Play Massive Multiplayer)",
        ),
        (crate::game::Achievement::PoisonEater, "Poison Eater (Eat Poison Food)"),
        (
            crate::game::Achievement::TournamentChampion,
            "Tournament Champion (Win a Tournament)",
        ),
    ];

    for (i, (ach, desc)) in all_achievements.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_achievements.contains(ach);
        let prefix = if is_unlocked {
            "[X]"
        } else {
            "[ ]"
        };
        let color = if is_unlocked {
            Color::Green
        } else {
            Color::DarkGrey
        };
        let line = format!("{prefix} {desc}");
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{line}")?;
    }

    let back = "Press any key to go back";
    stdout.queue(SetForegroundColor(Color::Red))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(back.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{back}")?;

    Ok(())
}

fn draw_stats<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "STATISTICS";

    let stats = [
        format!("Games Played: {}", game.stats.games_played),
        format!("Total Score: {}", game.stats.total_score),
        format!("Total Food Eaten: {}", game.stats.total_food_eaten),
        format!("Total Time (s): {}", game.stats.total_time_s),
        format!(
            "Competitive Rank: {} ({})",
            get_elo_rank(game.stats.player_elo),
            game.stats.player_elo
        ),
        format!("Bot ELO: {}", game.stats.bot_elo),
    ];

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 5,
    ))?;
    write!(stdout, "{title}")?;

    stdout.queue(SetForegroundColor(Color::White))?;
    for (i, line) in stats.iter().enumerate() {
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i).unwrap_or(0),
        ))?;
        write!(stdout, "{line}")?;
    }

    let back = "Press any key to go back";
    stdout.queue(SetForegroundColor(Color::Red))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(back.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{back}")?;

    Ok(())
}

fn draw_help<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "HELP & CONTROLS";
    let controls = [
        "Arrow Keys / WASD: Move Snake",
        "P: Pause / Resume",
        "S: Save Game (in Pause)",
        "/: Search Menu (Type to Filter)",
        "Arrows/WASD: Navigate Menu",
        "Backspace/Esc: Edit/Clear Search",
        "Q: Quit / Back to Menu",
        "Space/Enter: Select/Start",
        "Space/Enter: Shoot Laser (P1/P2 in-game)",
        "T: Toggle Bot (Autopilot)",
        "Z: Rewind Time",
        "V: Open Banked Offer (merchant / level-up)",
        "New here? Snake Academy in the menu teaches every system:",
        "contracts, arena shifts, rivals, ghost pace, seeds, replay.",
        "Read the snake: heavy=Alert dashed=Exhausted thin=Sprint",
        "C: Chronicle debrief pages (game over)",
    ];
    let skin_line = format!("{} : Snake Body", game.skin);
    let legend = [
        "Symbols:",
        skin_line.as_str(),
        "● : Food (+1 Score)",
        "★ : Bonus Food (+5 Score)",
        "X : Obstacle (Avoid!)",
        "♥ : Extra Life",
        "W : Ghost (Pass Walls)",
        "S : Shrink",
        "B : Bomb (Clear Obstacles)",
        "$ : 2x Score",
        "T : Teleport",
        "P : Power-Up",
    ];

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        3,
    ))?;
    write!(stdout, "{title}")?;

    stdout.queue(SetForegroundColor(Color::White))?;
    for (i, line) in controls.iter().enumerate() {
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            6 + u16::try_from(i).unwrap_or(0),
        ))?;
        write!(stdout, "{line}")?;
    }

    stdout.queue(SetForegroundColor(Color::Yellow))?;
    for (i, line) in legend.iter().enumerate() {
        // String ownership issue with format!, so we reconstruct or handle differently
        // if needed. legend array constructed above creates temporaries.
        // Let's print directly.
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            14 + u16::try_from(i).unwrap_or(0),
        ))?;
        write!(stdout, "{line}")?;
    }

    let back = "Press 'q' to go back";
    stdout.queue(SetForegroundColor(Color::Red))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(back.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{back}")?;

    Ok(())
}

fn draw_enter_name<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "NEW HIGH SCORE!";
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 2,
    ))?;
    write!(stdout, "{title}")?;

    let prompt = "Enter your name:";
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(prompt.len()).unwrap_or(0) / 2),
        game.height / 2,
    ))?;
    write!(stdout, "{prompt}")?;

    let name_str = format!("> {} <", game.player_name);
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(name_str.len()).unwrap_or(0) / 2),
        game.height / 2 + 2,
    ))?;
    write!(stdout, "{name_str}")?;

    Ok(())
}

fn draw_nft_shop<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "NFT SHOP";
    let title_len = u16::try_from(title.len()).unwrap_or(0);

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout
        .queue(cursor::MoveTo((game.width / 2).saturating_sub(title_len / 2), game.height / 4))?;
    write!(stdout, "{title}")?;

    let balance_msg = format!("Coins: {}", game.stats.coins);
    let balance_len = u16::try_from(balance_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(balance_len / 2),
        game.height / 4 + 2,
    ))?;
    write!(stdout, "{balance_msg}")?;

    for (i, &(item, price)) in crate::game::AVAILABLE_ITEMS.iter().enumerate() {
        let (is_unlocked, item_msg) = match item {
            crate::game::ShopItem::Skin(skin) => {
                let unlocked = game.stats.unlocked_skins.contains(&skin);
                let passive = match skin {
                    '💎' => " [+1 Life]",
                    '👾' => " [+5 Lasers]",
                    '🐍' => " [+Speed]",
                    '🚀' => " [Start w/ SpeedBoost]",
                    '🦍' => " [Wall Smasher]",
                    '₿' => " [2x Coins]",
                    'Ξ' => " [+Portals]",
                    'Ð' => " [+Bonus Food]",
                    _ => "",
                };
                let msg = if unlocked {
                    format!("Skin '{skin}'{passive}: Owned")
                } else {
                    format!("Skin '{skin}'{passive}: {price}c")
                };
                (unlocked, msg)
            },
            crate::game::ShopItem::Theme(theme) => {
                let unlocked = game.stats.unlocked_themes.contains(&theme);
                let theme_name = format!("{theme:?}");
                let msg = if unlocked {
                    format!("Theme '{theme_name}': Owned")
                } else {
                    format!("Theme '{theme_name}': {price}c")
                };
                (unlocked, msg)
            },
        };

        let y_pos = game.height / 2 - 3 + u16::try_from(i).unwrap_or(0);

        if i == game.nft_selection {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(item_msg.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                y_pos,
            ))?;
            write!(stdout, "> {item_msg} <")?;
        } else {
            if is_unlocked {
                stdout.queue(SetForegroundColor(Color::Green))?;
            } else if game.stats.coins >= price {
                stdout.queue(SetForegroundColor(Color::White))?;
            } else {
                stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            }
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(item_msg.len()).unwrap_or(0) / 2),
                y_pos,
            ))?;
            write!(stdout, "{item_msg}")?;
        }
    }

    let help_msg = "Use UP/DOWN to select, ENTER to buy, Q to go back";
    let help_len = u16::try_from(help_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo((game.width / 2).saturating_sub(help_len / 2), game.height - 2))?;
    write!(stdout, "{help_msg}")?;

    Ok(())
}

fn draw_skill_tree<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "SKILL TREE UPGRADES";
    let title_len = u16::try_from(title.len()).unwrap_or(0);

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout
        .queue(cursor::MoveTo((game.width / 2).saturating_sub(title_len / 2), game.height / 4))?;
    write!(stdout, "{title}")?;

    let balance_msg = format!("Coins: {}", game.stats.coins);
    let balance_len = u16::try_from(balance_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(balance_len / 2),
        game.height / 4 + 2,
    ))?;
    write!(stdout, "{balance_msg}")?;

    let upgrades = [
        (
            "Power-Up Duration",
            game.stats.upgrade_powerup_duration,
            500 * (1 + u32::from(game.stats.upgrade_powerup_duration)),
        ),
        (
            "Extra Lives",
            game.stats.upgrade_extra_lives,
            1000 * (1 + u32::from(game.stats.upgrade_extra_lives)),
        ),
        (
            "Laser Capacity",
            game.stats.upgrade_laser_capacity,
            1500 * (1 + u32::from(game.stats.upgrade_laser_capacity)),
        ),
        (
            "Coin Multiplier",
            game.stats.upgrade_coin_multiplier,
            2000 * (1 + u32::from(game.stats.upgrade_coin_multiplier)),
        ),
    ];

    for (i, (name, level, cost)) in upgrades.iter().enumerate() {
        let msg = if *level >= 10 {
            format!("{name} [MAXED]")
        } else {
            format!("{name} [Lvl {level}]: {cost}c")
        };

        let y_pos = game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2;

        if i == game.skill_tree_selection {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                y_pos,
            ))?;
            write!(stdout, "> {msg} <")?;
        } else {
            if *level >= 10 {
                stdout.queue(SetForegroundColor(Color::Green))?;
            } else if game.stats.coins >= *cost {
                stdout.queue(SetForegroundColor(Color::White))?;
            } else {
                stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            }
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2),
                y_pos,
            ))?;
            write!(stdout, "{msg}")?;
        }
    }

    let help_msg = "Use UP/DOWN to select, ENTER to buy, Q to go back";
    let help_len = u16::try_from(help_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo((game.width / 2).saturating_sub(help_len / 2), game.height - 2))?;
    write!(stdout, "{help_msg}")?;

    Ok(())
}

fn draw_settings<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "SETTINGS";
    let title_len = u16::try_from(title.len()).unwrap_or(0);

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout
        .queue(cursor::MoveTo((game.width / 2).saturating_sub(title_len / 2), game.height / 4))?;
    write!(stdout, "{title}")?;

    let a11y = game.stats.accessibility;
    let on_off = |on: bool| if on { "On" } else { "Off" };
    let settings_items = [
        format!("Difficulty: {:?}", game.difficulty),
        format!("Theme: {:?}", game.theme),
        format!("Wrap Mode: {}", on_off(game.wrap_mode)),
        format!("Skin: {}", game.skin),
        format!("Vision: {}", a11y.vision.name()),
        format!("Glyph Coding: {}", on_off(a11y.glyph_coding)),
        format!("Narration: {}", on_off(a11y.narration)),
        format!("Assist Speed: {}", a11y.assist_speed.label()),
        format!("Reduced Motion: {}", on_off(a11y.reduced_motion)),
    ];

    for (i, item) in settings_items.iter().enumerate() {
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(item.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                game.height / 2 - 4 + u16::try_from(i).unwrap_or(0),
            ))?;
            write!(stdout, "> {item} <")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(item.len()).unwrap_or(0) / 2),
                game.height / 2 - 4 + u16::try_from(i).unwrap_or(0),
            ))?;
            write!(stdout, "{item}")?;
        }
    }

    let help_msg = "Use UP/DOWN to select, LEFT/RIGHT to change, Q to go back";
    let help_len = u16::try_from(help_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo((game.width / 2).saturating_sub(help_len / 2), game.height - 2))?;
    write!(stdout, "{help_msg}")?;

    Ok(())
}

fn draw_confirm_quit<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "ARE YOU SURE YOU WANT TO QUIT?";
    stdout.queue(SetForegroundColor(Color::Red))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 1,
    ))?;
    write!(stdout, "{title}")?;

    let options = "[Y]es / [N]o";
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(options.len()).unwrap_or(0) / 2),
        game.height / 2 + 1,
    ))?;
    write!(stdout, "{options}")?;

    Ok(())
}

fn draw_game<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let (_border_color, food_color, snake_color, obs_color) = match game.theme {
        crate::game::Theme::Dark => {
            (Color::DarkGrey, Color::DarkRed, Color::Green, Color::DarkMagenta)
        },
        crate::game::Theme::Retro => (Color::Green, Color::Green, Color::Green, Color::Green),
        crate::game::Theme::Neon => (Color::Cyan, Color::Magenta, Color::Yellow, Color::Red),
        crate::game::Theme::Classic => (Color::Blue, Color::Red, Color::DarkGreen, Color::Magenta),
        crate::game::Theme::Ocean => (Color::DarkBlue, Color::Yellow, Color::Cyan, Color::White),
        crate::game::Theme::Matrix => {
            (Color::DarkGreen, Color::Green, Color::Green, Color::DarkGreen)
        },
        crate::game::Theme::Galactic => {
            let elapsed = usize::try_from(game.start_time.elapsed().as_secs()).unwrap_or(0);
            let food_c = if elapsed % 2 == 0 {
                Color::White
            } else {
                Color::Yellow
            };
            (Color::DarkBlue, food_c, Color::Cyan, Color::Magenta)
        },
        crate::game::Theme::Premium => (Color::Yellow, Color::Green, Color::Cyan, Color::Red),
        crate::game::Theme::Hacker => {
            (Color::Green, Color::DarkGreen, Color::Green, Color::DarkGrey)
        },
        crate::game::Theme::Cyberpunk => (Color::Magenta, Color::Cyan, Color::Yellow, Color::Red),
        crate::game::Theme::Rainbow => {
            let elapsed = usize::try_from(game.start_time.elapsed().as_secs()).unwrap_or(0);
            let colors =
                [Color::Red, Color::Yellow, Color::Green, Color::Cyan, Color::Blue, Color::Magenta];
            let border_c = colors[elapsed % colors.len()];
            let food_c = colors[(elapsed + 1) % colors.len()];
            let snake_c = colors[(elapsed + 2) % colors.len()];
            let obs_c = colors[(elapsed + 3) % colors.len()];
            (border_c, food_c, snake_c, obs_c)
        },
        crate::game::Theme::Blockchain => {
            (Color::DarkYellow, Color::Yellow, Color::DarkGrey, Color::DarkCyan)
        },
        crate::game::Theme::Esports => (Color::Red, Color::Blue, Color::Cyan, Color::Magenta),
        crate::game::Theme::Solar => (Color::Yellow, Color::Red, Color::DarkYellow, Color::DarkRed),
        crate::game::Theme::Metaverse => {
            (Color::Magenta, Color::Cyan, Color::White, Color::DarkMagenta)
        },
    };

    draw_background(game, stdout)?;
    draw_borders(game, stdout)?;
    draw_entities(game, stdout, food_color, snake_color, obs_color)?;
    draw_juice(game, stdout)?;
    draw_status(game, stdout)?;
    draw_overlays(game, stdout)?;
    draw_chat(game, stdout)?;

    Ok(())
}


/// Animation/juice overlay for the terminal: motion-trail glyphs while
/// the snake glides between ticks, and rising score popups. The board
/// itself stays cell-discrete (that is what a terminal is), but the
/// trail density + partial-block head sell the in-between motion, and
/// popups/flash carry the event feedback.
fn draw_juice<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let alpha = game.anim.effective_alpha();
    if alpha < 1.0 {
        let positions = game.anim.positions_for(&game.snake.body);
        let scene = crate::render::Scene::from_game(game);
        // Trail: where each segment is coming *from*, fading as alpha
        // approaches the tick. Skips cells the discrete body occupies.
        let glyph = if alpha < 0.4 {
            '▒'
        } else if alpha < 0.75 {
            '░'
        } else {
            '·'
        };
        for (i, pos) in positions.iter().enumerate() {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Interpolated positions stay on the board"
            )]
            let cell = Point {
                x: pos.x.round().max(0.0) as u16,
                y: pos.y.round().max(0.0) as u16,
            };
            if cell.x > 0
                && cell.y > 0
                && cell.x < game.width - 1
                && cell.y < game.height - 1
                && !game.snake.body.contains(&cell)
            {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                stdout.queue(SetForegroundColor(
                    scene
                        .snake_rgb(i, positions.len())
                        .scale(alpha.mul_add(-0.7, 1.0))
                        .to_terminal(),
                ))?;
                write!(stdout, "{glyph}")?;
            }
        }
        // Partial-block head in the cell it is entering.
        if let Some(head) = positions.first() {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Interpolated positions stay on the board"
            )]
            let cell = Point {
                x: head.x.round().max(0.0) as u16,
                y: head.y.round().max(0.0) as u16,
            };
            if cell.x > 0 && cell.y > 0 && cell.x < game.width - 1 && cell.y < game.height - 1 {
                let block = match game.snake.direction {
                    Direction::Up => '▄',
                    Direction::Down => '▀',
                    Direction::Left => '▐',
                    Direction::Right => '▌',
                };
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                stdout.queue(SetForegroundColor(
                    scene.snake_rgb(0, positions.len()).to_terminal(),
                ))?;
                write!(stdout, "{block}")?;
            }
        }
    }

    // Rising popups ("+24", "LEVEL UP", ...).
    for popup in &game.anim.juice.popups {
        let pos = popup.position();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Popup positions stay near the board"
        )]
        let (x, y) = (
            pos.x.round().clamp(1.0, f32::from(game.width.saturating_sub(2))) as u16,
            pos.y.round().clamp(1.0, f32::from(game.height.saturating_sub(2))) as u16,
        );
        stdout.queue(cursor::MoveTo(x, y))?;
        stdout.queue(SetForegroundColor(
            popup.color.scale(popup.alpha()).to_terminal(),
        ))?;
        write!(stdout, "{}", popup.text)?;
    }
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "Drawing background requires handling many themes and modes"
)]
#[expect(
    clippy::option_if_let_else,
    reason = "floor glyph precedence ladder reads top-down"
)]
fn draw_background<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let elapsed = usize::try_from(game.start_time.elapsed().as_millis() / 100).unwrap_or(0);
    let margin = if game.mode == crate::game::GameMode::BattleRoyale {
        game.safe_zone_margin
    } else {
        0
    };

    let min_x = margin + 1;
    let max_x = (game.width - 1).saturating_sub(margin).max(min_x);
    let min_y = margin + 1;
    let max_y = (game.height - 1).saturating_sub(margin).max(min_y);

    if max_x <= min_x || max_y <= min_y {
        return Ok(());
    }

    // Render-engine floor: gradient + checkerboard + vignette, with light
    // pools cast by the snake, food, and particles shown as glyph density.
    // Painted first; theme decorations and entities draw over it.
    {
        let scene = crate::render::Scene::from_game(game);
        let foggy = game.mode == crate::game::GameMode::FogOfWar
            || game.mode == crate::game::GameMode::Sandstorm
            || game.time_of_day == crate::game::TimeOfDay::Night
            || game.weather == Weather::Fog
            || (game.mode == crate::game::GameMode::Eclipse && game.eclipse_flare == 0);
        let head = game.snake.head();
        let mut last_color: Option<crate::render::Rgb> = None;
        let mut last_bg: Option<crate::render::Rgb> = None;
        for y in min_y..max_y {
            stdout.queue(cursor::MoveTo(min_x, y))?;
            for x in min_x..max_x {
                let in_fog = foggy
                    && f32::hypot(
                        f32::from(x) - f32::from(head.x),
                        f32::from(y) - f32::from(head.y),
                    ) > 6.0;
                if in_fog {
                    // Fog is darkness, not unpainted terminal: a
                    // near-black wash (see render/calm_floor.rs).
                    let fog = crate::render::calm_floor::fog_paint(scene.floor_rgb(x, y));
                    if last_bg != Some(fog.bg) {
                        stdout.queue(SetBackgroundColor(fog.bg.to_terminal()))?;
                        last_bg = Some(fog.bg);
                    }
                    write!(stdout, " ")?;
                    continue;
                }
                // Territory ink (see territory.rs): painted floor
                // shows as a density glyph in the owner's color,
                // fortified turf denser, fading as the paint ages.
                let turf_point = crate::snake::Point { x, y };
                let turf_owner = if game.territory.visible {
                    game.territory.owner_at(turf_point)
                } else {
                    crate::game::TURF_NONE
                };
                let density = scene.light_density(x, y);
                // Umbra view (see shadow.rs): the sunlight map as
                // density glyphs, darkest where feasts pay best.
                let umbra = if game.shadow.view {
                    let sun = game.shadow.sun_at_cell(x, y);
                    if sun < crate::game::DEEP_SHADE_MAX_SUN {
                        Some(('▓', 2.2))
                    } else if sun < crate::game::SHADE_FEAST_MAX_SUN {
                        Some(('▒', 1.8))
                    } else if sun < 210 {
                        Some(('░', 1.4))
                    } else {
                        None
                    }
                } else {
                    None
                };
                // Scent field (see scent.rs): the dominant smell
                // as a density glyph in its channel color. Strong
                // smell outranks turf ink; faint smell only fills
                // unpainted floor. Umbra view still wins outright.
                let smell = if game.scent.view {
                    let (channel, level) =
                        game.scent.dominant_at(turf_point);
                    crate::game::ScentEngine::glyph(level)
                        .map(|glyph| (glyph, channel, level))
                } else {
                    None
                };
                let plume = smell.filter(|(_, _, level)| *level >= 56);
                // Terrain heightmap (see terrain.rs): the floor
                // itself rises as block-ramp glyphs in hypsometric
                // colours. Strong scent plumes and turf ink still
                // outrank the land; faint smell does not.
                let land = if game.terrain.view
                    && game.terrain.is_generated()
                {
                    Some(game.terrain.level_at(turf_point))
                } else {
                    None
                };
                // Water (see water.rs): rivers run over the land
                // as flow arrows in depth blues. Strong scent
                // plumes and turf ink still outrank the water;
                // the heightmap and faint smell do not. Frozen
                // water reads as pale ice.
                let water = if game.water.view
                    && game.water.is_generated()
                {
                    let depth = game.water.depth_at(turf_point);
                    (depth > 0).then_some(depth)
                } else {
                    None
                };
                // Flora (see flora.rs): vegetation grows over
                // the land as kind glyphs in density greens.
                // Water still outranks it on wet cells (reeds
                // read in the wash frontends), strong scent
                // plumes and turf ink outrank both, and sparse
                // growth leaves the heightmap showing through.
                let flora = if game.flora.view
                    && game.flora.is_generated()
                {
                    let density = game.flora.density_at(turf_point);
                    (density >= 3
                        || game.flora.is_flattened(turf_point))
                    .then_some(density)
                } else {
                    None
                };
                // Wind (see wind.rs): sparse streak arrows
                // ride the airflow field over the land.
                // Water, flora, turf, and strong scent still
                // outrank the air; the heightmap does not.
                let wind_streak = if game.wind.view
                    && game.wind.is_generated()
                {
                    game.wind.glyph_at(turf_point)
                } else {
                    None
                };
                // Thermal (see thermal.rs): frost and heat
                // shimmer mark the extreme cells only.
                let thermal_mark = if game.thermal.view
                    && game.thermal.is_generated()
                {
                    game.thermal.glyph_at(turf_point)
                } else {
                    None
                };
                // Echo (see echo.rs): noise rings around the
                // head — how far your sound carries right now.
                let echo_mark = if game.echo.view
                    && game.echo.is_generated()
                {
                    game.echo.glyph_at(turf_point)
                } else {
                    None
                };
                // Decay (see decay.rs): fresh and ripe
                // remains show through the brush; humus and
                // bones wait under the flora glyphs.
                let decay_mark = if game.decay.view
                    && game.decay.is_generated()
                    && matches!(
                        game.decay.stage_at(turf_point),
                        crate::game::RotStage::Fresh
                            | crate::game::RotStage::Ripe
                    )
                {
                    game.decay.glyph_at(turf_point)
                } else {
                    None
                };
                // Fire (see fire.rs): flame and smoke show
                // through everything on the ground; scar
                // and ash read where the brush is gone.
                let fire_mark = if game.fire.view
                    && game.fire.is_generated()
                {
                    game.fire.glyph_at(turf_point)
                } else {
                    None
                };
                // Mycelium (see mycelium.rs): ripe caps
                // show through the brush; threads read
                // where the flora is thin.
                let mycelium_mark = if game.mycelium.view
                    && game.mycelium.is_generated()
                {
                    game.mycelium.glyph_at(turf_point)
                } else {
                    None
                };
                // Pollinator (see pollinator.rs): hives,
                // ripe fruit, and bees show through the
                // brush; bloom reads where flora is thin.
                let pollinator_mark = if game.pollinator.view
                    && game.pollinator.is_generated()
                {
                    game.pollinator.glyph_at(turf_point)
                } else {
                    None
                };
                // Aviary (see aviary.rs): birds fly over
                // everything on the ground; nests read
                // where the canopy is thin.
                let aviary_mark = if game.aviary.view
                    && game.aviary.is_generated()
                {
                    game.aviary.glyph_at(turf_point)
                } else {
                    None
                };
                let aviary_strong =
                    game.aviary.bird_at(turf_point).is_some();
                // Burrow (see burrow.rs): moles and
                // entrances read through thin flora;
                // tunnel traces show on bare ground.
                let burrow_mark = if game.burrow.view
                    && game.burrow.is_generated()
                {
                    game.burrow.glyph_at(turf_point)
                } else {
                    None
                };
                let burrow_strong =
                    game.burrow.mole_at(turf_point).is_some()
                        || game.burrow.entrance_at(turf_point) > 0;
                // Dew (see dew.rs): pearls and fog read
                // through thin flora; dew and frost
                // show on bare ground.
                let dew_mark = if game.dew.view
                    && game.dew.is_generated()
                {
                    game.dew.glyph_at(turf_point)
                } else {
                    None
                };
                let dew_strong = game.dew.pearl_at(turf_point)
                    || game.dew.fog_at(turf_point) >= 7;
                // Firefly (see firefly.rs): flashing
                // flies and glowworms read through
                // thin flora; dark drifters show on
                // bare ground.
                let firefly_mark = if game.firefly.view
                    && game.firefly.is_generated()
                {
                    game.firefly.glyph_at(turf_point)
                } else {
                    None
                };
                let firefly_strong = game
                    .firefly
                    .fly_at(turf_point)
                    .is_some_and(|fly| fly.flashing())
                    || (game.firefly.glowworm_at(turf_point)
                        && crate::game::glow_active(
                            game.firefly.phase,
                        ));
                // Tide (see tide.rs): gifts and deep
                // inundation read through thin flora;
                // mudflat and wrack show on bare ground.
                let tide_mark = if game.tide.view
                    && game.tide.is_generated()
                {
                    game.tide.glyph_at(turf_point)
                } else {
                    None
                };
                let tide_strong = game.tide.gift_at(turf_point)
                    .is_some()
                    || game.tide.inundation_at(turf_point) >= 6
                    || game.tide.pool_at(turf_point) > 0;
                // Butterfly (see butterfly.rs): adults
                // read through flora; eggs, larvae,
                // chrysalises, and dust show on bare
                // ground.
                let butterfly_mark = if game.butterfly.view
                    && game.butterfly.is_generated()
                {
                    game.butterfly.glyph_at(turf_point)
                } else {
                    None
                };
                let butterfly_strong = game
                    .butterfly
                    .at(turf_point)
                    .is_some_and(|b| {
                        b.stage == crate::game::Stage::Adult
                    });
                // Frog (see frog.rs): adults read
                // through water and flora; spawn,
                // tadpoles, froglets, and ripples show
                // on bare ground.
                let frog_mark =
                    if game.frog.view && game.frog.is_generated() {
                        game.frog.glyph_at(turf_point)
                    } else {
                        None
                    };
                let frog_strong = game
                    .frog
                    .at(turf_point)
                    .is_some_and(|f| {
                        f.stage == crate::game::FrogStage::Adult
                    });
                // Dragonfly (see dragonfly.rs): adults
                // read through water and flora; eggs,
                // nymphs, emergents, and wakes show on
                // bare ground.
                let dragonfly_mark = if game.dragonfly.view
                    && game.dragonfly.is_generated()
                {
                    game.dragonfly.glyph_at(turf_point)
                } else {
                    None
                };
                let dragonfly_strong = game
                    .dragonfly
                    .at(turf_point)
                    .is_some_and(|d| {
                        d.stage
                            == crate::game::DragonflyStage::Adult
                    });
                // Snail (see snail.rs): adults read
                // through flora; juveniles, hatchlings,
                // eggs, and silver trails show on bare
                // ground.
                let snail_mark = if game.snail.view
                    && game.snail.is_generated()
                {
                    game.snail.glyph_at(turf_point)
                } else {
                    None
                };
                let snail_strong = game
                    .snail
                    .at(turf_point)
                    .is_some_and(|s| {
                        s.stage
                            == crate::game::SnailStage::Adult
                    });
                // Hedgehog (see hedgehog.rs): adults read
                // through flora; juveniles, hoglets,
                // nests, and leaf-litter rustles show on bare
                // ground.
                let hedgehog_mark = if game.hedgehog.view
                    && game.hedgehog.is_generated()
                {
                    game.hedgehog.glyph_at(turf_point)
                } else {
                    None
                };
                let hedgehog_strong =
                    game.hedgehog.strong_at(turf_point);
                // Raccoon (see raccoon.rs): adults read
                // through flora; juveniles, kits, dens,
                // and muddy paw prints show on bare
                // ground.
                let raccoon_mark = if game.raccoon.view
                    && game.raccoon.is_generated()
                {
                    game.raccoon.glyph_at(turf_point)
                } else {
                    None
                };
                let raccoon_strong =
                    game.raccoon.strong_at(turf_point);
                // Skunk (see skunk.rs): adults read
                // through flora; juveniles, kits, dens,
                // stamps, musk, and dug earth show on
                // bare ground.
                let skunk_mark = if game.skunk.view
                    && game.skunk.is_generated()
                {
                    game.skunk.glyph_at(turf_point)
                } else {
                    None
                };
                let skunk_strong =
                    game.skunk.strong_at(turf_point);
                // Opossum (see opossum.rs): adults read
                // through flora; juveniles, joeys, dens,
                // the playing dead, scent, and snuffled
                // earth show on bare ground.
                let opossum_mark = if game.opossum.view
                    && game.opossum.is_generated()
                {
                    game.opossum.glyph_at(turf_point)
                } else {
                    None
                };
                let opossum_strong =
                    game.opossum.strong_at(turf_point);
                // Porcupine (see porcupine.rs): adults
                // read through flora; juveniles,
                // porcupettes, dens, the bristled,
                // shed quills, and gnawed bark show on
                // bare ground.
                let porcupine_mark = if game.porcupine.view
                    && game.porcupine.is_generated()
                {
                    game.porcupine.glyph_at(turf_point)
                } else {
                    None
                };
                let porcupine_strong =
                    game.porcupine.strong_at(turf_point);
                // Armadillo (see armadillo.rs): adults
                // read through flora; juveniles, pups,
                // dens, the leaping/rolled, burrow
                // mouths, and dug ground show on bare
                // ground.
                let armadillo_mark = if game.armadillo.view
                    && game.armadillo.is_generated()
                {
                    game.armadillo.glyph_at(turf_point)
                } else {
                    None
                };
                let armadillo_strong =
                    game.armadillo.strong_at(turf_point);
                // Platypus (see platypus.rs): adults
                // read through flora; juveniles,
                // puggles, eggs, the diving/chewing,
                // burrow mouths, and bank slides
                // show on bare ground.
                let platypus_mark = if game.platypus.view
                    && game.platypus.is_generated()
                {
                    game.platypus.glyph_at(turf_point)
                } else {
                    None
                };
                let platypus_strong =
                    game.platypus.strong_at(turf_point);
                // Pangolin (see pangolin.rs): adults
                // and curled balls read through
                // flora; juveniles, riding pups,
                // the feeding, mounds, and burrow
                // mouths show on bare ground.
                let pangolin_mark = if game.pangolin.view
                    && game.pangolin.is_generated()
                {
                    game.pangolin.glyph_at(turf_point)
                } else {
                    None
                };
                let pangolin_strong =
                    game.pangolin.strong_at(turf_point);
                // Chameleon (see chameleon.rs):
                // adults and flushed flashes read
                // through flora; juveniles,
                // hatchlings, eggs, the aiming eye,
                // swarms, and perches show on bare
                // ground — camouflage is the point.
                let chameleon_mark = if game.chameleon.view
                    && game.chameleon.is_generated()
                {
                    game.chameleon.glyph_at(turf_point)
                } else {
                    None
                };
                let chameleon_strong =
                    game.chameleon.strong_at(turf_point);
                // Axolotl (see axolotl.rs):
                // adults and startled flashes read
                // through flora; juveniles,
                // larvae, jelly eggs, the gill
                // flare, beds, and reedbeds show
                // on bare ground.
                let axolotl_mark = if game.axolotl.view
                    && game.axolotl.is_generated()
                {
                    game.axolotl.glyph_at(turf_point)
                } else {
                    None
                };
                let axolotl_strong =
                    game.axolotl.strong_at(turf_point);
                // Capybara (see capybara.rs):
                // adults and alarm flashes read
                // through flora; juveniles, pups,
                // soaking, lawns, and springs
                // show on bare ground.
                let capybara_mark = if game.capybara.view
                    && game.capybara.is_generated()
                {
                    game.capybara.glyph_at(turf_point)
                } else {
                    None
                };
                let capybara_strong =
                    game.capybara.strong_at(turf_point);
                // Meerkat (see meerkat.rs):
                // sentinels, adults, and alarm
                // flashes read through flora;
                // juveniles, pups, mounds, and
                // bolt-holes show on bare ground.
                let meerkat_mark = if game.meerkat.view
                    && game.meerkat.is_generated()
                {
                    game.meerkat.glyph_at(turf_point)
                } else {
                    None
                };
                let meerkat_strong =
                    game.meerkat.strong_at(turf_point);
                // Kangaroo (see kangaroo.rs):
                // boxers, adults, and alarm
                // flashes read through flora;
                // young-at-foot, shade, and
                // lawns show on bare ground.
                let kangaroo_mark = if game.kangaroo.view
                    && game.kangaroo.is_generated()
                {
                    game.kangaroo.glyph_at(turf_point)
                } else {
                    None
                };
                let kangaroo_strong =
                    game.kangaroo.strong_at(turf_point);
                // Wombat (see wombat.rs):
                // adults, markers, and dive /
                // rump flashes read through
                // flora; young-at-foot, cube
                // scat, entrances, and posts
                // show on bare ground.
                let wombat_mark = if game.wombat.view
                    && game.wombat.is_generated()
                {
                    game.wombat.glyph_at(turf_point)
                } else {
                    None
                };
                let wombat_strong =
                    game.wombat.strong_at(turf_point);
                // Echidna (see echidna.rs):
                // adults, tearers, tongue-
                // flickers, and spine displays
                // read through flora; young-at-
                // foot, mounds, cover, and dig
                // pits show on bare ground.
                let echidna_mark = if game.echidna.view
                    && game.echidna.is_generated()
                {
                    game.echidna.glyph_at(turf_point)
                } else {
                    None
                };
                let echidna_strong =
                    game.echidna.strong_at(turf_point);
                // Koala (see koala.rs): adults,
                // feeders, bellowers, and the
                // frozen read through flora;
                // young-at-foot, gum trees,
                // scent, and litter show on bare
                // ground.
                let koala_mark = if game.koala.view
                    && game.koala.is_generated()
                {
                    game.koala.glyph_at(turf_point)
                } else {
                    None
                };
                let koala_strong =
                    game.koala.strong_at(turf_point);
                // Bilby (see bilby.rs): adults,
                // diggers, and grunters read
                // through flora; young-at-foot,
                // patches, burrow mouths, and
                // pits show on bare ground. The
                // scattered and underground are
                // vanished, not drawn.
                let bilby_mark = if game.bilby.view
                    && game.bilby.is_generated()
                {
                    game.bilby.glyph_at(turf_point)
                } else {
                    None
                };
                let bilby_strong =
                    game.bilby.strong_at(turf_point);
                // Quokka (see quokka.rs): adults,
                // diggers, and griners read
                // through flora; young-at-foot,
                // shrubs, shade hollows, and
                // pruned show on bare ground. The
                // scattered and in cover are
                // vanished, not drawn.
                let quokka_mark = if game.quokka.view
                    && game.quokka.is_generated()
                {
                    game.quokka.glyph_at(turf_point)
                } else {
                    None
                };
                let quokka_strong =
                    game.quokka.strong_at(turf_point);
                // Sugar glider (see
                // sugar_glider.rs): adults,
                // gliders, and lickers read
                // through flora; young-at-foot,
                // sap trees, nests, and weeping
                // show on bare ground. The torpid
                // and scattered are vanished, not
                // drawn.
                let sugar_glider_mark =
                    if game.sugar_glider.view
                        && game.sugar_glider.is_generated()
                    {
                        game.sugar_glider.glyph_at(turf_point)
                    } else {
                        None
                    };
                let sugar_glider_strong =
                    game.sugar_glider.strong_at(turf_point);
                // Devil (see devil.rs): adults,
                // feeders, displayers, and circlers
                // read through flora; young-at-foot,
                // carcasses, bones, dens, and scent
                // show on bare ground. The denning
                // and scattered are vanished, not
                // drawn.
                let devil_mark = if game.devil.view
                    && game.devil.is_generated()
                {
                    game.devil.glyph_at(turf_point)
                } else {
                    None
                };
                let devil_strong =
                    game.devil.strong_at(turf_point);
                // Numbat (see numbat.rs): diggers,
                // lickers, waiters, listeners,
                // baskers, and dashers read through
                // flora; young-at-foot, mounds,
                // breaches, logs, and scent show on
                // bare ground. The sheltering are
                // vanished, not drawn.
                let numbat_mark = if game.numbat.view
                    && game.numbat.is_generated()
                {
                    game.numbat.glyph_at(turf_point)
                } else {
                    None
                };
                let numbat_strong =
                    game.numbat.strong_at(turf_point);
                // Quoll (see quoll.rs): stalkers,
                // pouncers, feeders, markers,
                // hoppers, waiters, and fleeing
                // read through flora; young-at-foot,
                // latrines, prey sign, carrion,
                // dens, and scent show on bare
                // ground. The denning are
                // vanished, not drawn.
                let quoll_mark = if game.quoll.view
                    && game.quoll.is_generated()
                {
                    game.quoll.glyph_at(turf_point)
                } else {
                    None
                };
                let quoll_strong =
                    game.quoll.strong_at(turf_point);
                // Bandicoot (see bandicoot.rs):
                // snufflers, diggers, feeders,
                // pit-diggers, litter-carriers,
                // waiters, and fleeing read through
                // flora; young-at-foot, pits, grub
                // sign, fungi, nests, rich soil,
                // and spore drift show on bare
                // ground. The nest-hidden are
                // vanished, not drawn.
                let bandicoot_mark = if game.bandicoot.view
                    && game.bandicoot.is_generated()
                {
                    game.bandicoot.glyph_at(turf_point)
                } else {
                    None
                };
                let bandicoot_strong =
                    game.bandicoot.strong_at(turf_point);
                // Cricket (see cricket.rs): singing
                // adults read through flora; juveniles,
                // nymphs, eggs, and songs show on bare
                // ground.
                let cricket_mark = if game.cricket.view
                    && game.cricket.is_generated()
                {
                    game.cricket.glyph_at(turf_point)
                } else {
                    None
                };
                let cricket_strong = game
                    .cricket
                    .at(turf_point)
                    .is_some_and(|s| {
                        s.stage
                            == crate::game::CricketStage::Adult
                    });
                // Owl (see owl.rs): hunting
                // adults read through flora; fledglings,
                // owlets, eggs, and shadows show on bare
                // ground.
                let owl_mark = if game.owl.view
                    && game.owl.is_generated()
                {
                    game.owl.glyph_at(turf_point)
                } else {
                    None
                };
                let owl_strong = game
                    .owl
                    .at(turf_point)
                    .is_some_and(|s| {
                        s.stage
                            == crate::game::OwlStage::Adult
                    });
                // Deer (see deer.rs): grazing adults
                // read through flora; yearlings, fawns,
                // hidden fawns, and trails show on bare
                // ground.
                let deer_mark = if game.deer.view
                    && game.deer.is_generated()
                {
                    game.deer.glyph_at(turf_point)
                } else {
                    None
                };
                let deer_strong = game
                    .deer
                    .at(turf_point)
                    .is_some_and(|s| {
                        s.stage
                            == crate::game::DeerStage::Adult
                    });
                // Fox (see fox.rs): hunting adults
                // read through flora; youngsters, cubs,
                // earth cubs, and caches show on bare
                // ground.
                let fox_mark = if game.fox.view
                    && game.fox.is_generated()
                {
                    game.fox.glyph_at(turf_point)
                } else {
                    None
                };
                let fox_strong = game
                    .fox
                    .at(turf_point)
                    .is_some_and(|s| {
                        s.stage
                            == crate::game::FoxStage::Adult
                    });
                // Rabbit (see rabbit.rs): grazing
                // adults read through flora;
                // youngsters, kits, warren kits, and
                // lawns show on bare ground.
                let rabbit_mark = if game.rabbit.view
                    && game.rabbit.is_generated()
                {
                    game.rabbit.glyph_at(turf_point)
                } else {
                    None
                };
                let rabbit_strong = game
                    .rabbit
                    .at(turf_point)
                    .is_some_and(|s| {
                        s.stage
                            == crate::game::RabbitStage::Adult
                    });
                // Trophic (see trophic.rs): strong
                // hotspots read through flora; weak
                // meetings show on bare ground.
                let trophic_mark = if game.trophic.view
                    && game.trophic.is_generated()
                {
                    game.trophic.glyph_at(turf_point)
                } else {
                    None
                };
                let trophic_strong = game
                    .trophic
                    .hotspot_at(turf_point)
                    >= crate::game::TROPHIC_DISTURB_MIN;
                // Frost (see frost.rs): ice reads
                // through the water glyph it covers;
                // light rime shows on bare ground.
                let frost_mark = if game.frost.view
                    && game.frost.is_generated()
                {
                    game.frost.glyph_at(turf_point)
                } else {
                    None
                };
                let frost_strong =
                    game.frost.strong_at(turf_point);
                // Beaver (see beaver.rs): lodge and
                // standing dam read through the water
                // they cross; wetland shows on bare
                // ground.
                let beaver_mark = if game.beaver.view
                    && game.beaver.is_generated()
                {
                    game.beaver.glyph_at(turf_point)
                } else {
                    None
                };
                let beaver_strong =
                    game.beaver.strong_at(turf_point);
                // Aurora (see aurora.rs): bright
                // curtain reads through the ground
                // it lights; faint curtain shows on
                // bare cells.
                let aurora_mark = if game.aurora.view
                    && game.aurora.is_generated()
                {
                    game.aurora.glyph_at(turf_point)
                } else {
                    None
                };
                let aurora_strong =
                    game.aurora.strong_at(turf_point);
                // Badger (see badger.rs): the clan
                // and its sett read through the
                // ground; worn runs show on bare
                // cells.
                let badger_mark = if game.badger.view
                    && game.badger.is_generated()
                {
                    game.badger.glyph_at(turf_point)
                } else {
                    None
                };
                let badger_strong =
                    game.badger.strong_at(turf_point);
                // Bat (see bat.rs): the colony and
                // its roost read through the
                // ground; sonar rings and lanes
                // show on bare cells.
                let bat_mark = if game.bat.view
                    && game.bat.is_generated()
                {
                    game.bat.glyph_at(turf_point)
                } else {
                    None
                };
                let bat_strong = game.bat.strong_at(turf_point);
                // Otter (see otter.rs): the family
                // and its holt read through the
                // ground; wake and lanes show on
                // bare cells.
                let otter_mark = if game.otter.view
                    && game.otter.is_generated()
                {
                    game.otter.glyph_at(turf_point)
                } else {
                    None
                };
                let otter_strong =
                    game.otter.strong_at(turf_point);
                // Wolf (see wolf.rs): the pack and
                // its den read through the ground;
                // scent and trails show on bare cells.
                let wolf_mark = if game.wolf.view
                    && game.wolf.is_generated()
                {
                    game.wolf.glyph_at(turf_point)
                } else {
                    None
                };
                let wolf_strong =
                    game.wolf.strong_at(turf_point);
                // Lynx (see lynx.rs): the cat and
                // its den read through the ground;
                // scrapes and paths show on bare cells.
                let lynx_mark = if game.lynx.view
                    && game.lynx.is_generated()
                {
                    game.lynx.glyph_at(turf_point)
                } else {
                    None
                };
                let lynx_strong =
                    game.lynx.strong_at(turf_point);
                // Bear (see bear.rs): the bear and
                // its den read through the ground;
                // sign and paths show on bare cells.
                let bear_mark = if game.bear.view
                    && game.bear.is_generated()
                {
                    game.bear.glyph_at(turf_point)
                } else {
                    None
                };
                let bear_strong =
                    game.bear.strong_at(turf_point);
                // Squirrel (see squirrel.rs): the
                // squirrel and its drey read through
                // the ground; dig sign and routes
                // show on bare cells.
                let squirrel_mark = if game.squirrel.view
                    && game.squirrel.is_generated()
                {
                    game.squirrel.glyph_at(turf_point)
                } else {
                    None
                };
                let squirrel_strong =
                    game.squirrel.strong_at(turf_point);
                // Mole (see mole.rs): the mole and
                // its nest read through the ground;
                // heave and runs show on bare cells.
                let mole_mark = if game.mole.view
                    && game.mole.is_generated()
                {
                    game.mole.glyph_at(turf_point)
                } else {
                    None
                };
                let mole_strong =
                    game.mole.strong_at(turf_point);
                // Crane (see crane.rs): the skein
                // and its roost read through the
                // sky; lanes show on bare cells.
                let crane_mark = if game.crane.view
                    && game.crane.is_generated()
                {
                    game.crane.glyph_at(turf_point)
                } else {
                    None
                };
                let crane_strong =
                    game.crane.strong_at(turf_point);
                // Weasel (see weasel.rs): the
                // resident and its den read through
                // the cover; runs show on bare cells.
                let weasel_mark = if game.weasel.view
                    && game.weasel.is_generated()
                {
                    game.weasel.glyph_at(turf_point)
                } else {
                    None
                };
                let weasel_strong =
                    game.weasel.strong_at(turf_point);
                // Boar (see boar.rs): the sounder
                // and its nest read through the
                // cover; trails show on bare cells.
                let sounder_mark = if game.boar.view
                    && game.boar.is_generated()
                {
                    game.boar.glyph_at(turf_point)
                } else {
                    None
                };
                let sounder_strong =
                    game.boar.strong_at(turf_point);
                // Ant (see ant.rs): the colony and
                // its mound read through the cover;
                // trails show on bare cells.
                let colony_mark = if game.ant.view
                    && game.ant.is_generated()
                {
                    game.ant.glyph_at(turf_point)
                } else {
                    None
                };
                let colony_strong =
                    game.ant.strong_at(turf_point);
                // Heron (see heron.rs): the birds
                // and nest read through the cover;
                // lanes show on bare cells.
                let heronry_mark = if game.heron.view
                    && game.heron.is_generated()
                {
                    game.heron.glyph_at(turf_point)
                } else {
                    None
                };
                let heronry_strong =
                    game.heron.strong_at(turf_point);
                let pollinator_strong =
                    game.pollinator.hive_at(turf_point) > 0
                        || game.pollinator.fruit_at(turf_point)
                            >= crate::game::FRUIT_RIPE_MIN
                        || game.pollinator.bee_at(turf_point);
                let (glyph, brighten) = if let Some(umbra) = umbra {
                    umbra
                } else if let Some((glyph, _, _)) = plume {
                    (glyph, 1.0)
                } else if turf_owner != crate::game::TURF_NONE {
                    if game.territory.is_fortified(turf_point) {
                        ('\u{2593}', 1.0)
                    } else {
                        ('\u{2591}', 1.0)
                    }
                } else if let Some(mark) =
                    frog_mark.filter(|_| frog_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    dragonfly_mark.filter(|_| dragonfly_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    snail_mark.filter(|_| snail_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    hedgehog_mark.filter(|_| hedgehog_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    raccoon_mark.filter(|_| raccoon_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    skunk_mark.filter(|_| skunk_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    opossum_mark.filter(|_| opossum_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    porcupine_mark.filter(|_| porcupine_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    armadillo_mark.filter(|_| armadillo_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    platypus_mark.filter(|_| platypus_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    pangolin_mark.filter(|_| pangolin_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    chameleon_mark.filter(|_| chameleon_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    axolotl_mark.filter(|_| axolotl_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    capybara_mark.filter(|_| capybara_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    meerkat_mark.filter(|_| meerkat_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    kangaroo_mark.filter(|_| kangaroo_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    wombat_mark.filter(|_| wombat_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    echidna_mark.filter(|_| echidna_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    koala_mark.filter(|_| koala_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    bilby_mark.filter(|_| bilby_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    quokka_mark.filter(|_| quokka_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) = sugar_glider_mark
                    .filter(|_| sugar_glider_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    devil_mark.filter(|_| devil_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    numbat_mark.filter(|_| numbat_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    quoll_mark.filter(|_| quoll_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    bandicoot_mark.filter(|_| bandicoot_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    cricket_mark.filter(|_| cricket_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    owl_mark.filter(|_| owl_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    deer_mark.filter(|_| deer_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    fox_mark.filter(|_| fox_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    rabbit_mark.filter(|_| rabbit_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    trophic_mark.filter(|_| trophic_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    beaver_mark.filter(|_| beaver_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    bat_mark.filter(|_| bat_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    otter_mark.filter(|_| otter_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    wolf_mark.filter(|_| wolf_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    lynx_mark.filter(|_| lynx_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    bear_mark.filter(|_| bear_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    squirrel_mark.filter(|_| squirrel_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    mole_mark.filter(|_| mole_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    crane_mark.filter(|_| crane_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    weasel_mark.filter(|_| weasel_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    sounder_mark.filter(|_| sounder_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    colony_mark.filter(|_| colony_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    heronry_mark.filter(|_| heronry_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    badger_mark.filter(|_| badger_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    aurora_mark.filter(|_| aurora_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    frost_mark.filter(|_| frost_strong)
                {
                    (mark, 1.0)
                } else if let Some(depth) = water {
                    (
                        if game.water.frozen {
                            '❄'
                        } else {
                            crate::game::WaterEngine::glyph(
                                depth,
                                game.water.flow_at(turf_point),
                            )
                        },
                        1.0,
                    )
                } else if let Some(mark) = fire_mark {
                    (mark, 1.0)
                } else if let Some(mark) =
                    aviary_mark.filter(|_| aviary_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    burrow_mark.filter(|_| burrow_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    dew_mark.filter(|_| dew_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    firefly_mark.filter(|_| firefly_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    tide_mark.filter(|_| tide_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    butterfly_mark.filter(|_| butterfly_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) =
                    pollinator_mark.filter(|_| pollinator_strong)
                {
                    (mark, 1.0)
                } else if let Some(mark) = mycelium_mark.filter(|_| {
                    game.mycelium.fruit_at(turf_point)
                        >= crate::game::HARVEST_FRUIT_MIN
                }) {
                    (mark, 1.0)
                } else if let Some(mark) = decay_mark {
                    (mark, 1.0)
                } else if let Some(density) = flora {
                    (
                        game.flora.kind_at(turf_point).glyph(
                            density.max(3),
                            game.flora.is_flattened(turf_point),
                        ),
                        1.0,
                    )
                } else if let Some(mark) = aviary_mark {
                    (mark, 1.0)
                } else if let Some(mark) = burrow_mark {
                    (mark, 1.0)
                } else if let Some(mark) = dew_mark {
                    (mark, 1.0)
                } else if let Some(mark) = firefly_mark {
                    (mark, 1.0)
                } else if let Some(mark) = tide_mark {
                    (mark, 1.0)
                } else if let Some(mark) = butterfly_mark {
                    (mark, 1.0)
                } else if let Some(mark) = frog_mark {
                    (mark, 1.0)
                } else if let Some(mark) = dragonfly_mark {
                    (mark, 1.0)
                } else if let Some(mark) = snail_mark {
                    (mark, 1.0)
                } else if let Some(mark) = hedgehog_mark {
                    (mark, 1.0)
                } else if let Some(mark) = raccoon_mark {
                    (mark, 1.0)
                } else if let Some(mark) = skunk_mark {
                    (mark, 1.0)
                } else if let Some(mark) = opossum_mark {
                    (mark, 1.0)
                } else if let Some(mark) = porcupine_mark {
                    (mark, 1.0)
                } else if let Some(mark) = armadillo_mark {
                    (mark, 1.0)
                } else if let Some(mark) = platypus_mark {
                    (mark, 1.0)
                } else if let Some(mark) = pangolin_mark {
                    (mark, 1.0)
                } else if let Some(mark) = chameleon_mark {
                    (mark, 1.0)
                } else if let Some(mark) = axolotl_mark {
                    (mark, 1.0)
                } else if let Some(mark) = capybara_mark {
                    (mark, 1.0)
                } else if let Some(mark) = meerkat_mark {
                    (mark, 1.0)
                } else if let Some(mark) = kangaroo_mark {
                    (mark, 1.0)
                } else if let Some(mark) = wombat_mark {
                    (mark, 1.0)
                } else if let Some(mark) = echidna_mark {
                    (mark, 1.0)
                } else if let Some(mark) = koala_mark {
                    (mark, 1.0)
                } else if let Some(mark) = bilby_mark {
                    (mark, 1.0)
                } else if let Some(mark) = quokka_mark {
                    (mark, 1.0)
                } else if let Some(mark) = sugar_glider_mark {
                    (mark, 1.0)
                } else if let Some(mark) = devil_mark {
                    (mark, 1.0)
                } else if let Some(mark) = numbat_mark {
                    (mark, 1.0)
                } else if let Some(mark) = quoll_mark {
                    (mark, 1.0)
                } else if let Some(mark) = bandicoot_mark {
                    (mark, 1.0)
                } else if let Some(mark) = cricket_mark {
                    (mark, 1.0)
                } else if let Some(mark) = owl_mark {
                    (mark, 1.0)
                } else if let Some(mark) = deer_mark {
                    (mark, 1.0)
                } else if let Some(mark) = fox_mark {
                    (mark, 1.0)
                } else if let Some(mark) = rabbit_mark {
                    (mark, 1.0)
                } else if let Some(mark) = trophic_mark {
                    (mark, 1.0)
                } else if let Some(mark) = frost_mark {
                    (mark, 1.0)
                } else if let Some(mark) = beaver_mark {
                    (mark, 1.0)
                } else if let Some(mark) = bat_mark {
                    (mark, 1.0)
                } else if let Some(mark) = otter_mark {
                    (mark, 1.0)
                } else if let Some(mark) = wolf_mark {
                    (mark, 1.0)
                } else if let Some(mark) = lynx_mark {
                    (mark, 1.0)
                } else if let Some(mark) = bear_mark {
                    (mark, 1.0)
                } else if let Some(mark) = squirrel_mark {
                    (mark, 1.0)
                } else if let Some(mark) = mole_mark {
                    (mark, 1.0)
                } else if let Some(mark) = crane_mark {
                    (mark, 1.0)
                } else if let Some(mark) = weasel_mark {
                    (mark, 1.0)
                } else if let Some(mark) = sounder_mark {
                    (mark, 1.0)
                } else if let Some(mark) = colony_mark {
                    (mark, 1.0)
                } else if let Some(mark) = heronry_mark {
                    (mark, 1.0)
                } else if let Some(mark) = badger_mark {
                    (mark, 1.0)
                } else if let Some(mark) = aurora_mark {
                    (mark, 1.0)
                } else if let Some(mark) = pollinator_mark {
                    (mark, 1.0)
                } else if let Some(mark) = mycelium_mark {
                    (mark, 1.0)
                } else if let Some(ring) = echo_mark {
                    (ring, 1.0)
                } else if let Some(streak) = wind_streak {
                    (streak, 1.0)
                } else if let Some(mark) = thermal_mark {
                    (mark, 1.0)
                } else if let Some(level) = land {
                    (
                        crate::game::TerrainEngine::glyph(level),
                        1.0,
                    )
                } else if let Some((glyph, _, _)) = smell {
                    (glyph, 1.0)
                } else if density > 0.38 {
                    ('▒', 3.0)
                } else if density > 0.20 {
                    ('░', 2.4)
                } else if (x + y) % 2 == 0 {
                    ('·', 1.7)
                } else {
                    (' ', 1.0)
                };
                let mark_color = if glyph != ' ' {
                    Some(if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_some()
                    {
                        let depth =
                            water.expect("water glyph chosen above");
                        let (r, g, b) = if heronry_mark.is_some()
                            && heronry_strong
                        {
                            game.heron
                                .color_at(turf_point)
                                .unwrap_or((165, 175, 190))
                        } else if colony_mark.is_some()
                            && colony_strong
                        {
                            game.ant
                                .color_at(turf_point)
                                .unwrap_or((150, 95, 55))
                        } else if sounder_mark.is_some()
                            && sounder_strong
                        {
                            game.boar
                                .color_at(turf_point)
                                .unwrap_or((105, 72, 48))
                        } else if weasel_mark.is_some()
                            && weasel_strong
                        {
                            game.weasel
                                .color_at(turf_point)
                                .unwrap_or((150, 95, 55))
                        } else if crane_mark.is_some()
                            && crane_strong
                        {
                            game.crane
                                .color_at(turf_point)
                                .unwrap_or((210, 215, 225))
                        } else if mole_mark.is_some()
                            && mole_strong
                        {
                            game.mole
                                .color_at(turf_point)
                                .unwrap_or((120, 92, 78))
                        } else if squirrel_mark.is_some()
                            && squirrel_strong
                        {
                            game.squirrel
                                .color_at(turf_point)
                                .unwrap_or((205, 125, 60))
                        } else if bear_mark.is_some()
                            && bear_strong
                        {
                            game.bear
                                .color_at(turf_point)
                                .unwrap_or((165, 115, 75))
                        } else if lynx_mark.is_some()
                            && lynx_strong
                        {
                            game.lynx
                                .color_at(turf_point)
                                .unwrap_or((215, 185, 140))
                        } else if wolf_mark.is_some()
                            && wolf_strong
                        {
                            game.wolf
                                .color_at(turf_point)
                                .unwrap_or((190, 198, 215))
                        } else if otter_mark.is_some()
                            && otter_strong
                        {
                            game.otter
                                .color_at(turf_point)
                                .unwrap_or((215, 160, 105))
                        } else if bat_mark.is_some()
                            && bat_strong
                        {
                            game.bat
                                .color_at(turf_point)
                                .unwrap_or((200, 170, 255))
                        } else if badger_mark.is_some()
                            && badger_strong
                        {
                            game.badger
                                .color_at(turf_point)
                                .unwrap_or((235, 230, 220))
                        } else if aurora_mark.is_some()
                            && aurora_strong
                        {
                            game.aurora
                                .color_at(turf_point)
                                .unwrap_or((110, 235, 170))
                        } else if beaver_mark.is_some()
                            && beaver_strong
                        {
                            game.beaver
                                .color_at(turf_point)
                                .unwrap_or((150, 110, 70))
                        } else if frost_mark.is_some()
                            && frost_strong
                        {
                            game.frost
                                .color_at(turf_point)
                                .unwrap_or((190, 226, 246))
                        } else if game.water.frozen {
                            (190, 225, 240)
                        } else {
                            crate::game::WaterEngine::color(depth)
                        };
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.75)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_some()
                    {
                        let (r, g, b) = game
                            .fire
                            .color_at(turf_point)
                            .unwrap_or((255, 120, 40));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && aviary_mark.is_some()
                        && (aviary_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .aviary
                            .color_at(turf_point)
                            .unwrap_or((110, 180, 240));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && burrow_mark.is_some()
                        && (burrow_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .burrow
                            .color_at(turf_point)
                            .unwrap_or((160, 116, 72));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && dew_mark.is_some()
                        && (dew_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .dew
                            .color_at(turf_point)
                            .unwrap_or((140, 200, 240));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && firefly_mark.is_some()
                        && (firefly_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .firefly
                            .color_at(turf_point)
                            .unwrap_or((215, 255, 140));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && tide_mark.is_some()
                        && (tide_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .tide
                            .color_at(turf_point)
                            .unwrap_or((90, 170, 230));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && butterfly_mark.is_some()
                        && (butterfly_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .butterfly
                            .color_at(turf_point)
                            .unwrap_or((255, 190, 110));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && frog_mark.is_some()
                        && (frog_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .frog
                            .color_at(turf_point)
                            .unwrap_or((110, 200, 110));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && dragonfly_mark.is_some()
                        && (dragonfly_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .dragonfly
                            .color_at(turf_point)
                            .unwrap_or((80, 170, 235));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && snail_mark.is_some()
                        && (snail_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .snail
                            .color_at(turf_point)
                            .unwrap_or((170, 215, 160));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && hedgehog_mark.is_some()
                        && (hedgehog_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .hedgehog
                            .color_at(turf_point)
                            .unwrap_or((170, 215, 160));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && raccoon_mark.is_some()
                        && (raccoon_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .raccoon
                            .color_at(turf_point)
                            .unwrap_or((170, 180, 210));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && skunk_mark.is_some()
                        && (skunk_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .skunk
                            .color_at(turf_point)
                            .unwrap_or((225, 225, 215));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && opossum_mark.is_some()
                        && (opossum_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .opossum
                            .color_at(turf_point)
                            .unwrap_or((190, 185, 180));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && porcupine_mark.is_some()
                        && (porcupine_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .porcupine
                            .color_at(turf_point)
                            .unwrap_or((105, 82, 58));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && armadillo_mark.is_some()
                        && (armadillo_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .armadillo
                            .color_at(turf_point)
                            .unwrap_or((150, 125, 95));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && platypus_mark.is_some()
                        && (platypus_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .platypus
                            .color_at(turf_point)
                            .unwrap_or((140, 95, 60));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && pangolin_mark.is_some()
                        && (pangolin_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .pangolin
                            .color_at(turf_point)
                            .unwrap_or((150, 115, 80));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && chameleon_mark.is_some()
                        && (chameleon_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .chameleon
                            .color_at(turf_point)
                            .unwrap_or((90, 200, 110));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && axolotl_mark.is_some()
                        && (axolotl_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .axolotl
                            .color_at(turf_point)
                            .unwrap_or((245, 210, 215));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && capybara_mark.is_some()
                        && (capybara_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .capybara
                            .color_at(turf_point)
                            .unwrap_or((150, 105, 65));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && meerkat_mark.is_some()
                        && (meerkat_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .meerkat
                            .color_at(turf_point)
                            .unwrap_or((195, 165, 115));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
} else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && kangaroo_mark.is_some()
                        && (kangaroo_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .kangaroo
                            .color_at(turf_point)
                            .unwrap_or((175, 140, 105));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && wombat_mark.is_some()
                        && (wombat_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .wombat
                            .color_at(turf_point)
                            .unwrap_or((165, 140, 110));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && echidna_mark.is_some()
                        && (echidna_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .echidna
                            .color_at(turf_point)
                            .unwrap_or((170, 140, 105));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && koala_mark.is_some()
                        && (koala_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .koala
                            .color_at(turf_point)
                            .unwrap_or((140, 165, 150));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && bilby_mark.is_some()
                        && (bilby_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .bilby
                            .color_at(turf_point)
                            .unwrap_or((195, 165, 110));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && quokka_mark.is_some()
                        && (quokka_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .quokka
                            .color_at(turf_point)
                            .unwrap_or((170, 195, 130));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && sugar_glider_mark.is_some()
                        && (sugar_glider_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .sugar_glider
                            .color_at(turf_point)
                            .unwrap_or((215, 190, 120));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && devil_mark.is_some()
                        && (devil_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .devil
                            .color_at(turf_point)
                            .unwrap_or((200, 120, 90));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && numbat_mark.is_some()
                        && (numbat_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .numbat
                            .color_at(turf_point)
                            .unwrap_or((214, 150, 84));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && quoll_mark.is_some()
                        && (quoll_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .quoll
                            .color_at(turf_point)
                            .unwrap_or((216, 184, 96));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && bandicoot_mark.is_some()
                        && (bandicoot_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .bandicoot
                            .color_at(turf_point)
                            .unwrap_or((232, 214, 160));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && cricket_mark.is_some()
                        && (cricket_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .cricket
                            .color_at(turf_point)
                            .unwrap_or((190, 235, 170));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && cricket_mark.is_none()
                        && owl_mark.is_some()
                        && (owl_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .owl
                            .color_at(turf_point)
                            .unwrap_or((210, 180, 130));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && cricket_mark.is_none()
                        && owl_mark.is_none()
                        && deer_mark.is_some()
                        && (deer_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .deer
                            .color_at(turf_point)
                            .unwrap_or((205, 165, 115));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && cricket_mark.is_none()
                        && owl_mark.is_none()
                        && deer_mark.is_none()
                        && fox_mark.is_some()
                        && (fox_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .fox
                            .color_at(turf_point)
                            .unwrap_or((215, 125, 60));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && cricket_mark.is_none()
                        && owl_mark.is_none()
                        && deer_mark.is_none()
                        && fox_mark.is_none()
                        && rabbit_mark.is_some()
                        && (rabbit_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .rabbit
                            .color_at(turf_point)
                            .unwrap_or((185, 155, 120));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && cricket_mark.is_none()
                        && owl_mark.is_none()
                        && deer_mark.is_none()
                        && fox_mark.is_none()
                        && rabbit_mark.is_none()
                        && trophic_mark.is_some()
                        && (trophic_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .trophic
                            .color_at(turf_point)
                            .unwrap_or((150, 220, 160));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && beaver_mark.is_some()
                        && (beaver_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .beaver
                            .color_at(turf_point)
                            .unwrap_or((90, 170, 160));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && bat_mark.is_some()
                        && (bat_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .bat
                            .color_at(turf_point)
                            .unwrap_or((200, 170, 255));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && otter_mark.is_some()
                        && (otter_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .otter
                            .color_at(turf_point)
                            .unwrap_or((215, 160, 105));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && wolf_mark.is_some()
                        && (wolf_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .wolf
                            .color_at(turf_point)
                            .unwrap_or((190, 198, 215));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && lynx_mark.is_some()
                        && (lynx_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .lynx
                            .color_at(turf_point)
                            .unwrap_or((215, 185, 140));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && bear_mark.is_some()
                        && (bear_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .bear
                            .color_at(turf_point)
                            .unwrap_or((165, 115, 75));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && squirrel_mark.is_some()
                        && (squirrel_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .squirrel
                            .color_at(turf_point)
                            .unwrap_or((205, 125, 60));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && crane_mark.is_some()
                        && (crane_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .crane
                            .color_at(turf_point)
                            .unwrap_or((210, 215, 225));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && weasel_mark.is_some()
                        && (weasel_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .weasel
                            .color_at(turf_point)
                            .unwrap_or((150, 95, 55));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && heronry_mark.is_some()
                        && (heronry_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .heron
                            .color_at(turf_point)
                            .unwrap_or((165, 175, 190));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && colony_mark.is_some()
                        && (colony_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .ant
                            .color_at(turf_point)
                            .unwrap_or((150, 95, 55));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && sounder_mark.is_some()
                        && (sounder_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .boar
                            .color_at(turf_point)
                            .unwrap_or((105, 72, 48));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && mole_mark.is_some()
                        && (mole_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .mole
                            .color_at(turf_point)
                            .unwrap_or((120, 92, 78));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && badger_mark.is_some()
                        && (badger_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .badger
                            .color_at(turf_point)
                            .unwrap_or((235, 230, 220));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && aurora_mark.is_some()
                        && (aurora_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .aurora
                            .color_at(turf_point)
                            .unwrap_or((110, 235, 170));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && fire_mark.is_none()
                        && frost_mark.is_some()
                        && (frost_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .frost
                            .color_at(turf_point)
                            .unwrap_or((218, 236, 246));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && pollinator_mark.is_some()
                        && (pollinator_strong || flora.is_none())
                    {
                        let (r, g, b) = game
                            .pollinator
                            .color_at(turf_point)
                            .unwrap_or((235, 180, 60));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && fire_mark.is_none()
                        && mycelium_mark.is_some()
                        && (game.mycelium.fruit_at(turf_point)
                            >= crate::game::HARVEST_FRUIT_MIN
                            || flora.is_none())
                    {
                        let (r, g, b) = game
                            .mycelium
                            .color_at(turf_point)
                            .unwrap_or((205, 90, 70));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.95)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && decay_mark.is_some()
                    {
                        let (r, g, b) = game
                            .decay
                            .color_at(turf_point)
                            .unwrap_or((235, 160, 70));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.9)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && flora.is_some()
                    {
                        let density =
                            flora.expect("flora glyph chosen above");
                        let (r, g, b) = game
                            .flora
                            .kind_at(turf_point)
                            .color(density.max(3));
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.7)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && flora.is_none()
                        && echo_mark.is_some()
                    {
                        let (r, g, b) =
                            crate::game::EchoEngine::color(
                                game.echo.heard_at(turf_point),
                            );
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.85)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && flora.is_none()
                        && echo_mark.is_none()
                        && wind_streak.is_some()
                    {
                        let (r, g, b) = crate::game::WindEngine::color(
                            game.wind.speed_at(turf_point),
                        );
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.8)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && water.is_none()
                        && flora.is_none()
                        && echo_mark.is_none()
                        && wind_streak.is_none()
                        && thermal_mark.is_some()
                    {
                        let (r, g, b) =
                            crate::game::ThermalEngine::color(
                                game.thermal
                                    .ambient_at(turf_point),
                            );
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.85)
                            .quantized(8)
                    } else if umbra.is_none()
                        && plume.is_none()
                        && turf_owner == crate::game::TURF_NONE
                        && land.is_some()
                    {
                        let (r, g, b) =
                            crate::game::TerrainEngine::color(
                                land.expect("land glyph chosen above"),
                            );
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.55)
                            .quantized(8)
                    } else if umbra.is_none()
                        && (plume.is_some()
                            || (turf_owner == crate::game::TURF_NONE
                                && smell.is_some()))
                    {
                        let (_, channel, level) =
                            smell.expect("smell glyph chosen above");
                        let (r, g, b) = channel.color();
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale((f32::from(level) / 255.0).mul_add(0.85, 0.35))
                            .quantized(8)
                    } else if turf_owner == crate::game::TURF_NONE {
                        scene.floor_rgb(x, y).scale(brighten).quantized(8)
                    } else {
                        let (r, g, b) =
                            crate::game::Territory::color(turf_owner);
                        let fade = game.territory.fade_at(turf_point);
                        scene
                            .vision
                            .adapt_rgb(crate::render::Rgb::new(r, g, b))
                            .scale(0.65f32.mul_add(fade, 0.35))
                            .quantized(8)
                    })
                } else {
                    None
                };
                // Calm floor (see render/calm_floor.rs): the shaded
                // floor paints as a truecolor background wash, density
                // marks fold into that wash, and only symbolic marks
                // keep a foreground glyph — the board stops competing
                // with the snake for attention.
                let paint = crate::render::calm_floor::paint_at(
                    glyph,
                    mark_color,
                    scene.floor_rgb(x, y),
                    density,
                    x,
                    y,
                );
                if last_bg != Some(paint.bg) {
                    stdout.queue(SetBackgroundColor(paint.bg.to_terminal()))?;
                    last_bg = Some(paint.bg);
                }
                if let Some(fg) = paint.fg
                    && last_color != Some(fg)
                {
                    stdout.queue(SetForegroundColor(fg.to_terminal()))?;
                    last_color = Some(fg);
                }
                write!(stdout, "{}", paint.glyph)?;
            }
        }
        // Actors, borders, and status paint on the terminal default
        // background, above the floor wash.
        stdout.queue(SetBackgroundColor(Color::Reset))?;
    }

    match game.theme {
        crate::game::Theme::Matrix => {
            stdout.queue(SetForegroundColor(Color::DarkGreen))?;
            for y in min_y..max_y {
                for x in min_x..max_x {
                    // Simple deterministic pseudo-random logic
                    let noise = (x as usize * 17 + y as usize * 31 + elapsed) % 100;
                    if noise < 5 {
                        let c = u8::try_from(33 + ((x as usize * y as usize + elapsed) % 94))
                            .unwrap_or(33) as char;
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, "{c}")?;
                    }
                }
            }
        },
        crate::game::Theme::Galactic => {
            for y in min_y..max_y {
                for x in min_x..max_x {
                    let noise = (x as usize * 73 + y as usize * 11 + elapsed / 5) % 200;
                    if noise < 2 {
                        stdout.queue(SetForegroundColor(Color::White))?;
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, ".")?;
                    } else if noise == 2 {
                        stdout.queue(SetForegroundColor(Color::Yellow))?;
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, "*")?;
                    }
                }
            }
        },
        crate::game::Theme::Metaverse => {
            for y in min_y..max_y {
                for x in min_x..max_x {
                    let val = (x as usize * 29 + y as usize * 37 + elapsed) % 150;
                    if val < 2 {
                        stdout.queue(SetForegroundColor(Color::Magenta))?;
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, "✦")?;
                    } else if val < 4 {
                        stdout.queue(SetForegroundColor(Color::Cyan))?;
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, "✧")?;
                    } else if val == 4 {
                        stdout.queue(SetForegroundColor(Color::White))?;
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, "∘")?;
                    }
                }
            }
        },
        crate::game::Theme::Ocean => {
            stdout.queue(SetForegroundColor(Color::Blue))?;
            for y in min_y..max_y {
                for x in min_x..max_x {
                    let wave = (x as usize + elapsed / 2) % 20;
                    #[expect(
                        clippy::manual_is_multiple_of,
                        reason = "Using multiple_of requires unstable feature"
                    )]
                    if y as usize % 2 == 0 && wave < 3 {
                        stdout.queue(cursor::MoveTo(x, y))?;
                        write!(stdout, "~")?;
                    }
                }
            }
        },
        _ => {},
    }

    if game.mode == crate::game::GameMode::TurfWar {
        for (pt, &id) in &game.painted_tiles {
            if pt.x >= min_x && pt.x < max_x && pt.y >= min_y && pt.y < max_y {
                if id == 1 {
                    stdout.queue(SetBackgroundColor(
                        Color::DarkBlue,
                    ))?;
                } else if id == 2 {
                    stdout.queue(SetBackgroundColor(
                        Color::DarkMagenta,
                    ))?;
                } else if id == 3 {
                    stdout.queue(SetBackgroundColor(
                        Color::DarkRed,
                    ))?;
                } else if id == 4 {
                    stdout.queue(SetBackgroundColor(
                        Color::DarkGreen,
                    ))?;
                } else {
                    stdout.queue(SetBackgroundColor(
                        Color::DarkYellow,
                    ))?;
                }
                stdout.queue(cursor::MoveTo(pt.x, pt.y))?;
                write!(stdout, " ")?;
            }
        }
        stdout.queue(SetBackgroundColor(Color::Reset))?;
    }

    Ok(())
}

fn draw_chat<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    if let Ok((term_width, _term_height)) = terminal_size() {
        let required_width = game.width + 30; // Need at least 30 cols for chat
        if term_width >= required_width {
            let chat_start_x = game.width + 2;
            let chat_width = term_width.saturating_sub(chat_start_x).saturating_sub(1);

            if chat_width >= 10 {
                // Draw chat border/title
                stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                stdout.queue(cursor::MoveTo(chat_start_x, 1))?;
                write!(stdout, "=== LIVE CHAT ===")?;

                // Draw separator line
                for y in 0..game.height {
                    stdout.queue(cursor::MoveTo(game.width, y))?;
                    write!(stdout, "│")?;
                }

                // Draw chat messages
                let start_y = 3;
                for (i, (msg, color)) in game.chat_log.iter().enumerate() {
                    let y = start_y + u16::try_from(i).unwrap_or(0);
                    if y < game.height {
                        stdout.queue(SetForegroundColor((*color).into()))?;
                        stdout.queue(cursor::MoveTo(chat_start_x, y))?;
                        // Truncate message if it's too long for the chat area
                        let display_msg = if msg.len() > usize::from(chat_width) {
                            &msg[..usize::from(chat_width)]
                        } else {
                            msg
                        };
                        write!(stdout, "{display_msg}")?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn draw_level_up<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    draw_game(game, stdout)?;

    let title = "LEVEL UP!";
    let title_len = u16::try_from(title.len()).unwrap_or(0);

    // Dim the screen a bit by putting a background color over the game,
    // or we can just draw a box.
    let popup_width = 50;
    let popup_height = 12;
    let _popup_x = (game.width / 2).saturating_sub(popup_width / 2);
    let popup_y = (game.height / 2).saturating_sub(popup_height / 2);

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo((game.width / 2).saturating_sub(title_len / 2), popup_y + 1))?;
    write!(stdout, "{title}")?;

    let subtitle = "Choose an upgrade:";
    let subtitle_len = u16::try_from(subtitle.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo((game.width / 2).saturating_sub(subtitle_len / 2), popup_y + 3))?;
    write!(stdout, "{subtitle}")?;

    for (i, upgrade) in game.level_up_options.iter().enumerate() {
        let name = upgrade.name();
        let desc = upgrade.description();
        let display_text = format!("{name}: {desc}");
        let text_len = u16::try_from(display_text.len()).unwrap_or(0);
        let y_pos = popup_y + 5 + u16::try_from(i).unwrap_or(0) * 2;

        if i == game.level_up_selection {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(text_len / 2).saturating_sub(2),
                y_pos,
            ))?;
            write!(stdout, "> {display_text} <")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo((game.width / 2).saturating_sub(text_len / 2), y_pos))?;
            write!(stdout, "{display_text}")?;
        }
    }

    Ok(())
}

fn draw_level_editor<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    draw_borders(game, stdout)?;

    // Draw existing obstacles
    stdout.queue(SetForegroundColor(Color::Red))?;
    for obs in &game.obstacles {
        stdout.queue(cursor::MoveTo(obs.x, obs.y))?;
        write!(stdout, "X")?;
    }

    // Draw cursor
    if let Some(cursor) = game.editor_cursor {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        stdout.queue(cursor::MoveTo(cursor.x, cursor.y))?;
        write!(stdout, "+")?;
    }

    // Draw instructions at the bottom
    let msg = "WASD/Arrows: Move | Space: Toggle | Q/Esc: Save & Exit";
    let msg_len = u16::try_from(msg.len()).unwrap_or(0);
    let x_pos = (game.width / 2).saturating_sub(msg_len / 2);
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(x_pos, game.height))?;
    write!(stdout, "{msg}")?;

    Ok(())
}

fn draw_borders<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let margin = if game.mode == crate::game::GameMode::BattleRoyale {
        game.safe_zone_margin
    } else {
        0
    };

    if margin > 0 {
        stdout.queue(SetForegroundColor(Color::Red))?;
        for y in 0..game.height {
            for x in 0..game.width {
                if x < margin || x >= game.width - margin || y < margin || y >= game.height - margin
                {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "▒")?;
                }
            }
        }
    }

    let min_x = margin;
    let max_x = (game.width - 1).saturating_sub(margin).max(min_x);
    let min_y = margin;
    let max_y = (game.height - 1).saturating_sub(margin).max(min_y);

    if max_x > min_x && max_y > min_y {
        // Gradient border sweeping the theme palette around the perimeter;
        // a death flash overrides it in red.
        let scene = crate::render::Scene::from_game(game);
        let perimeter = f32::from(game.width + game.height);
        let border_cell = |stdout: &mut W, x: u16, y: u16, glyph: char| -> io::Result<()> {
            if game.just_died {
                stdout.queue(SetForegroundColor(Color::Red))?;
            } else {
                let t = f32::from(x + y) / perimeter;
                let mut color = scene.border_rgb(t);
                // Juice flash washes the border toward the flash color.
                if let Some(flash) = &game.anim.juice.flash {
                    color = color.lerp(flash.color, flash.strength());
                }
                stdout.queue(SetForegroundColor(color.to_terminal()))?;
            }
            stdout.queue(cursor::MoveTo(x, y))?;
            write!(stdout, "{glyph}")
        };
        for x in min_x..=max_x {
            let top = if x == min_x {
                '╔'
            } else if x == max_x {
                '╗'
            } else {
                '═'
            };
            border_cell(stdout, x, min_y, top)?;
            let bottom = if x == min_x {
                '╚'
            } else if x == max_x {
                '╝'
            } else {
                '═'
            };
            border_cell(stdout, x, max_y, bottom)?;
        }
        for y in min_y + 1..max_y {
            border_cell(stdout, min_x, y, '║')?;
            border_cell(stdout, max_x, y, '║')?;
        }
    }

    if game.mode == crate::game::GameMode::DungeonCrawler {
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        for y in 0..game.height {
            for x in 0..game.width {
                if game.is_door(crate::snake::Point {
                    x,
                    y,
                }) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, " ")?; // Show open door by blanking it
                }
            }
        }
    }

    Ok(())
}

#[expect(clippy::too_many_lines, reason = "Drawing entities involves many distinct cases")]
fn draw_entities<W: Write>(
    game: &Game,
    stdout: &mut W,
    _food_color: Color,
    _snake_color: Color,
    _obs_color: Color,
) -> io::Result<()> {
    let is_visible = |px: u16, py: u16| -> bool {
        if game.mode == crate::game::GameMode::FogOfWar
            || game.mode == crate::game::GameMode::Sandstorm
            || game.time_of_day == crate::game::TimeOfDay::Night
            || game.weather == crate::game::Weather::Fog
            || (game.mode == crate::game::GameMode::Eclipse && game.eclipse_flare == 0)
        {
            let head = game.snake.head();
            let dx = f32::from(px) - f32::from(head.x);
            let dy = f32::from(py) - f32::from(head.y);
            let mut visible = f32::hypot(dx, dy) <= 6.0;

            if !visible
                && game.player2.as_ref().is_some_and(|p2| {
                    let head2 = p2.head();
                    f32::hypot(
                        f32::from(px) - f32::from(head2.x),
                        f32::from(py) - f32::from(head2.y),
                    ) <= 6.0
                })
            {
                visible = true;
            }

            if !visible {
                for bot in &game.bots {
                    let head_b = bot.head();
                    if f32::hypot(
                        f32::from(px) - f32::from(head_b.x),
                        f32::from(py) - f32::from(head_b.y),
                    ) <= 6.0
                    {
                        visible = true;
                        break;
                    }
                }
            }

            visible
        } else {
            true
        }
    };

    // Render-engine scene: gradient snake, pulsing food, light-shaded
    // obstacles and particles, shared with the web renderer.
    let scene = crate::render::Scene::from_game(game);

    // Draw floating texts
    for t in &game.floating_texts {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Screen coords are within valid bounds"
        )]
        let px = t.x.round() as u16;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Screen coords are within valid bounds"
        )]
        let py = t.y.round() as u16;

        if px > 0 && px < game.width - 1 && py > 0 && py < game.height - 1 && is_visible(px, py) {
            stdout.queue(cursor::MoveTo(px, py))?;
            stdout.queue(SetForegroundColor(t.color.into()))?;
            write!(stdout, "{} ", t.text)?;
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

        if px > 0 && px < game.width - 1 && py > 0 && py < game.height - 1 && is_visible(px, py) {
            stdout.queue(cursor::MoveTo(px, py))?;
            stdout.queue(SetForegroundColor(scene.particle_rgb(p).to_terminal()))?;
            write!(stdout, "{}", p.symbol)?;
        }
    }

    // Draw Weather Effects
    let mut rng =
        rand::rngs::StdRng::seed_from_u64(u64::from(game.tick_counter) * 100);
    let margin = if game.mode == crate::game::GameMode::BattleRoyale {
        game.safe_zone_margin
    } else {
        0
    };
    match game.weather {
        Weather::Rain => {
            stdout.queue(SetForegroundColor(Color::Cyan))?;
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(x, y) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "|")?;
                }
            }
        },
        Weather::Snow => {
            stdout.queue(SetForegroundColor(Color::White))?;
            for _ in 0..10 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(x, y) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "*")?;
                }
            }
        },
        Weather::Tornado => {
            stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(x, y) {
                    let chars = ['@', 'S', '~', '°'];
                    let c = chars[rng.gen_range(0..chars.len())];
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "{c}")?;
                }
            }
        },
        Weather::Eclipse => {
            stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if !game.obstacles.contains(&Point {
                    x,
                    y,
                }) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "O")?;
                }
            }
        },
        Weather::Wildfire => {
            stdout.queue(SetForegroundColor(Color::DarkRed))?;
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(x, y) && !game.fire_tiles.contains(&Point { x, y }) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, ".")?;
                }
            }
        },
        Weather::Fog => {
            stdout.queue(SetForegroundColor(Color::Grey))?;
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if !game.obstacles.contains(&Point {
                    x,
                    y,
                }) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "~")?;
                }
            }
        },
        Weather::Inferno => {
            for _ in 0..12 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(x, y) && !game.obstacles.contains(&Point { x, y }) {
                    if rng.gen_bool(0.5) {
                        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                    } else {
                        stdout.queue(SetForegroundColor(Color::Red))?;
                    }
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "&")?;
                }
            }
        },
        Weather::Firestorm => {
            stdout.queue(SetForegroundColor(Color::DarkYellow))?;
            for _ in 0..15 {
                let x =
                    rng.gen_range(margin + 1..game.width.saturating_sub(margin).max(margin + 2));
                let y =
                    rng.gen_range(margin + 1..game.height.saturating_sub(margin).max(margin + 2));
                if is_visible(x, y)
                    && !game.obstacles.contains(&Point {
                        x,
                        y,
                    })
                {
                    let chars = ['*', '.', '\u{b0}'];
                    let c = chars[rng.gen_range(0..chars.len())];
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "{c}")?;
                }
            }
        },
        _ => {},
    }

    // Draw Lightning Strike
    if let Some(col) = game.lightning_column {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for y in margin + 1..game.height.saturating_sub(margin).saturating_sub(1) {
            if is_visible(col, y) {
                stdout.queue(cursor::MoveTo(col, y))?;
                write!(stdout, "|")?;
            }
        }
    }

    // Draw the Crossfire telegraph / beam (Crossfire mode)
    if game.mode == crate::game::GameMode::Crossfire
        && let Some((col, row)) = game.crossfire_target
    {
        let (color, row_char, col_char, cross_char) = if game.crossfire_beam_ticks > 0 {
            (Color::Red, "=", "|", "X")
        } else {
            (Color::Yellow, "-", "|", "+")
        };
        stdout.queue(SetForegroundColor(color))?;
        for x in margin + 1..game.width.saturating_sub(margin).saturating_sub(1) {
            if is_visible(x, row) {
                stdout.queue(cursor::MoveTo(x, row))?;
                write!(stdout, "{row_char}")?;
            }
        }
        for y in margin + 1..game.height.saturating_sub(margin).saturating_sub(1) {
            if is_visible(col, y) {
                stdout.queue(cursor::MoveTo(col, y))?;
                write!(stdout, "{col_char}")?;
            }
        }
        if is_visible(col, row) {
            stdout.queue(cursor::MoveTo(col, row))?;
            write!(stdout, "{cross_char}")?;
        }
    }

    // Draw the Lighthouse tower and its telegraph / beam ray (Lighthouse mode)
    if game.mode == crate::game::GameMode::Lighthouse {
        if let Some(t) = game.lighthouse_tower
            && is_visible(t.x, t.y)
        {
            stdout.queue(cursor::MoveTo(t.x, t.y))?;
            stdout.queue(SetForegroundColor(Color::White))?;
            write!(stdout, "L")?;
        }
        if (game.lighthouse_warn_ticks > 0 || game.lighthouse_beam_ticks > 0)
            && !game.lighthouse_cells.is_empty()
        {
            let (color, ch) = if game.lighthouse_beam_ticks > 0 {
                (Color::Red, '*')
            } else {
                (Color::Yellow, ':')
            };
            stdout.queue(SetForegroundColor(color))?;
            for p in &game.lighthouse_cells {
                if is_visible(p.x, p.y) {
                    stdout.queue(cursor::MoveTo(p.x, p.y))?;
                    write!(stdout, "{ch}")?;
                }
            }
        }
    }

    // Draw the laser grid telegraph line (Laser Grid mode)
    if game.mode == crate::game::GameMode::LaserGrid
        && let Some((is_row, idx)) = game.laser_telegraph
    {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        if is_row {
            for x in 1..game.width - 1 {
                if is_visible(x, idx) {
                    stdout.queue(cursor::MoveTo(x, idx))?;
                    write!(stdout, "-")?;
                }
            }
        } else {
            for y in 1..game.height - 1 {
                if is_visible(idx, y) {
                    stdout.queue(cursor::MoveTo(idx, y))?;
                    write!(stdout, "|")?;
                }
            }
        }
    }

    // Draw lasers
    for laser in &game.lasers {
        if is_visible(laser.position.x, laser.position.y) {
            let symbol = match laser.direction {
                crate::snake::Direction::Up | crate::snake::Direction::Down => '|',
                crate::snake::Direction::Left | crate::snake::Direction::Right => '-',
            };
            stdout.queue(cursor::MoveTo(laser.position.x, laser.position.y))?;
            if laser.player == 1 {
                stdout.queue(SetForegroundColor(
                    scene.palette.snake_head.to_terminal(),
                ))?;
            } else {
                stdout.queue(SetForegroundColor(Color::Blue))?;
            }
            write!(stdout, "{symbol}")?;
        }
    }

    // Draw equipment boxes
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    for ebox in &game.equipment_boxes {
        if is_visible(ebox.x, ebox.y) {
            stdout.queue(cursor::MoveTo(ebox.x, ebox.y))?;
            write!(stdout, "E")?;
        }
    }

    // Draw xp_gems
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    for gem in &game.xp_gems {
        if is_visible(gem.x, gem.y) {
            stdout.queue(cursor::MoveTo(gem.x, gem.y))?;
            write!(stdout, "♦")?;
        }
    }

    // Draw autopilot path
    if game.auto_pilot
        || game.mode == crate::game::GameMode::BotVsBot
        || game.mode == crate::game::GameMode::Tournament
    {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for path_point in &game.autopilot_path {
            if is_visible(path_point.x, path_point.y) {
                stdout.queue(cursor::MoveTo(path_point.x, path_point.y))?;
                write!(stdout, "·")?;
            }
        }
    }
    if game.mode == crate::game::GameMode::PlayerVsBot
        || game.mode == crate::game::GameMode::BotVsBot
        || game.mode == crate::game::GameMode::Tournament
    {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for path_point in &game.p2_autopilot_path {
            if is_visible(path_point.x, path_point.y) {
                stdout.queue(cursor::MoveTo(path_point.x, path_point.y))?;
                write!(stdout, "·")?;
            }
        }
    }

    // Draw resources
    for (pos, res) in &game.resources {
        if is_visible(pos.x, pos.y) {
            let (color, symbol) = match res {
                crate::game::Resource::Wood => (Color::Yellow, "🪵"),
                crate::game::Resource::Iron => (Color::White, "🔗"),
                crate::game::Resource::Gold => (Color::Yellow, "💰"),
                crate::game::Resource::Diamond => (Color::Cyan, "💎"),
            };
            stdout.queue(cursor::MoveTo(pos.x, pos.y))?;
            stdout.queue(SetForegroundColor(color))?;
            write!(stdout, "{symbol}")?;
        }
    }

    // Draw eggs
    for (pos, egg) in &game.eggs_on_board {
        if is_visible(pos.x, pos.y) {
            let color = match egg {
                crate::game::EggType::Common => Color::White,
                crate::game::EggType::Rare => Color::Cyan,
                crate::game::EggType::Legendary => Color::Yellow,
            };
            stdout.queue(cursor::MoveTo(pos.x, pos.y))?;
            stdout.queue(SetForegroundColor(color))?;
            write!(stdout, "🥚")?;
        }
    }

    // Draw telegraphed meteor impact zones
    for cell in game.meteor_impact_cells() {
        if is_visible(cell.x, cell.y) && !game.meteors.iter().any(|m| m.position == cell) {
            stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
            stdout.queue(SetForegroundColor(Color::DarkRed))?;
            write!(stdout, "!")?;
        }
    }

    // Draw food (pulsing render-engine color; halo is in the floor pass)
    if is_visible(game.food.x, game.food.y) {
        stdout.queue(cursor::MoveTo(game.food.x, game.food.y))?;
        stdout.queue(SetForegroundColor(scene.food_rgb().to_terminal()))?;
        write!(stdout, "●")?;
    }

    // Draw resources
    for (pos, res) in &game.resources {
        if is_visible(pos.x, pos.y) {
            stdout.queue(cursor::MoveTo(pos.x, pos.y))?;
            let (symbol, color) = match res {
                crate::game::Resource::Wood => ("🪵", Color::Yellow),
                crate::game::Resource::Iron => ("🔗", Color::White),
                crate::game::Resource::Gold => ("💰", Color::Yellow),
                crate::game::Resource::Diamond => ("💎", Color::Cyan),
            };
            stdout.queue(SetForegroundColor(color))?;
            write!(stdout, "{symbol}")?;
        }
    }

    // Draw obstacles, shaded by the light reaching each cell. Living
    // arena walls render as amber blocks so phases read as architecture,
    // not clutter.
    for obs in &game.obstacles {
        if is_visible(obs.x, obs.y) {
            stdout.queue(cursor::MoveTo(obs.x, obs.y))?;
            if game.arena.walls.contains(obs) {
                stdout.queue(SetForegroundColor(
                    scene.vision.adapt_rgb(crate::render::Rgb::new(255, 170, 60)).to_terminal(),
                ))?;
                write!(stdout, "\u{2593}")?;
            } else {
                stdout.queue(SetForegroundColor(
                    scene.obstacle_rgb(obs.x, obs.y).to_terminal(),
                ))?;
                write!(stdout, "X")?;
            }
        }
    }

    // Telegraph: incoming arena walls blink as ghosts before they rise.
    if game.arena.is_telegraphing() && (game.tick_counter / 3).is_multiple_of(2) {
        stdout.queue(SetForegroundColor(
            scene.vision.adapt_rgb(crate::render::Rgb::new(255, 210, 110)).to_terminal(),
        ))?;
        for cell in &game.arena.telegraph {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "\u{2591}")?;
            }
        }
    }

    // Contract beacon: a pulsing golden diamond the player must
    // reach before the contract deadline (see contracts.rs).
    if let Some(beacon) = game.contracts.beacon()
        && is_visible(beacon.x, beacon.y)
    {
        stdout.queue(cursor::MoveTo(beacon.x, beacon.y))?;
        let glyph = if (game.tick_counter / 3).is_multiple_of(2) {
            '\u{25c6}'
        } else {
            '\u{25c7}'
        };
        stdout.queue(SetForegroundColor(
            crate::render::Rgb::new(255, 215, 90).to_terminal(),
        ))?;
        write!(stdout, "{glyph}")?;
    }

    // Biome terrain (see biome.rs): blooms/shards/vents/
    // glowshrooms/crystals in the biome's accent. Vents read their
    // cycle: dim dormant, blinking warning, bright erupting.
    {
        let (ar, ag, ab) = game.biome.current.palette().accent;
        for tile in &game.biome.tiles {
            if !is_visible(tile.point.x, tile.point.y) {
                continue;
            }
            let (glyph, color) = if game.biome.current
                == crate::game::Biome::EmberWastes
            {
                match crate::game::vent_state(*tile, game.tick_counter) {
                    crate::game::VentState::Dormant => (
                        '\u{25b3}',
                        crate::render::Rgb::new(140, 70, 40),
                    ),
                    crate::game::VentState::Warning => {
                        if (game.tick_counter / 3).is_multiple_of(2) {
                            ('\u{25b2}', crate::render::Rgb::new(255, 170, 60))
                        } else {
                            ('\u{25b3}', crate::render::Rgb::new(200, 100, 40))
                        }
                    }
                    crate::game::VentState::Erupting => {
                        ('\u{25b2}', crate::render::Rgb::new(255, 70, 30))
                    }
                }
            } else {
                (
                    game.biome.current.tile_glyph(),
                    crate::render::Rgb::new(ar, ag, ab),
                )
            };
            stdout.queue(cursor::MoveTo(tile.point.x, tile.point.y))?;
            stdout.queue(SetForegroundColor(
                scene.vision.adapt_rgb(color).to_terminal(),
            ))?;
            write!(stdout, "{glyph}")?;
        }
    }

    // Wayfinder trail (see wayfinder.rs): dotted breadcrumbs with
    // direction chevrons fading with distance, under every entity
    // glyph drawn after this (forage, remnant, snake) and skipping
    // the food/bonus cells drawn before it. The target pulses a
    // ring glyph on alternate phases; contested turns magenta.
    if let Some(target) = game.wayfinder.target {
        let (r, g, b) = game.wayfinder.trail_color();
        let trail_len = game.wayfinder.trail.len().max(1);
        for (index, cell) in game.wayfinder.trail.iter().enumerate() {
            if !is_visible(cell.x, cell.y)
                || *cell == target.point
                || *cell == game.food
                || game.bonus_food.is_some_and(|(point, _)| point == *cell)
                || game.snake.body_map.contains_key(cell)
            {
                continue;
            }
            #[expect(clippy::cast_precision_loss, reason = "trail length is board-sized")]
            let fade = 0.65f32.mul_add(-(index as f32 / trail_len as f32), 1.0);
            let scale = |channel: u8| {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "faded channel stays inside u8"
                )]
                {
                    (f32::from(channel) * fade) as u8
                }
            };
            let glyph = if index % 3 == 0 {
                let next = game
                    .wayfinder
                    .trail
                    .get(index + 1)
                    .copied()
                    .unwrap_or(target.point);
                crate::game::chevron(*cell, next)
            } else {
                '\u{b7}'
            };
            stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
            stdout.queue(SetForegroundColor(
                scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(scale(r), scale(g), scale(b)))
                    .to_terminal(),
            ))?;
            write!(stdout, "{glyph}")?;
        }
        // Pulsing target marker: ring phase alternates with the
        // entity glyph underneath, like golden forage blinking.
        if is_visible(target.point.x, target.point.y)
            && (game.tick_counter / 4).is_multiple_of(2)
        {
            stdout.queue(cursor::MoveTo(target.point.x, target.point.y))?;
            stdout.queue(SetForegroundColor(
                scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(r, g, b))
                    .to_terminal(),
            ))?;
            write!(stdout, "\u{25ce}")?;
        }
    }

    // Reflex afterimages (see reflex.rs): the dodge leaves a
    // fading electric ghost on the old head and deflection cells,
    // and a lightning glyph on the cell that would have killed
    // the snake. Drawn under the entity glyphs that follow.
    for image in &game.reflex.afterimages {
        let cell = image.point;
        if !is_visible(cell.x, cell.y) || game.snake.body_map.contains_key(&cell) {
            continue;
        }
        let (r, g, b) = crate::game::Reflex::color();
        let fade = image.fade();
        let scale = |channel: u8| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "faded channel stays inside u8"
            )]
            {
                (f32::from(channel) * fade) as u8
            }
        };
        stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(scale(r), scale(g), scale(b)))
                .to_terminal(),
        ))?;
        write!(stdout, "{}", if image.fatal { '\u{26a1}' } else { '\u{25cc}' })?;
    }

    // Input Engine intent preview (see input.rs): queued turns
    // projected as fading arrows on the exact cells the head
    // will visit, ending in a dotted straight-ahead ghost; a
    // projection ending against a wall turns its last arrow
    // red. A rejected press flashes its reason glyph on the
    // cell it wanted, so a dropped input is never silent.
    if !game.snake.direction_queue.is_empty() {
        let preview = crate::game::InputEngine::preview(
            game.snake.head(),
            game.snake.direction,
            &game.snake.direction_queue,
            game.width,
            game.height,
            game.wrap_mode,
        );
        for cell in preview {
            if !is_visible(cell.point.x, cell.point.y)
                || game.snake.body_map.contains_key(&cell.point)
                || cell.point == game.food
            {
                continue;
            }
            #[expect(clippy::cast_precision_loss, reason = "preview depth is buffer-sized")]
            let fade = 0.18f32.mul_add(-(cell.depth as f32), 1.0);
            let (r, g, b) = if cell.blocked_next {
                (255, 70, 60)
            } else if cell.ghost {
                (110, 130, 160)
            } else {
                (90, 220, 255)
            };
            let scale = |channel: u8| {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "faded channel stays inside u8"
                )]
                {
                    (f32::from(channel) * fade) as u8
                }
            };
            stdout.queue(cursor::MoveTo(cell.point.x, cell.point.y))?;
            stdout.queue(SetForegroundColor(
                scene
                    .vision
                    .adapt_rgb(crate::render::Rgb::new(scale(r), scale(g), scale(b)))
                    .to_terminal(),
            ))?;
            write!(
                stdout,
                "{}",
                if cell.ghost {
                    '\u{b7}'
                } else {
                    crate::game::input_arrow(cell.dir)
                }
            )?;
        }
    }
    if let Some((reason, dir)) = game.input.active_reject(game.sim_tick) {
        let head = game.snake.head();
        let (dx, dy): (i32, i32) = match dir {
            crate::snake::Direction::Up => (0, -1),
            crate::snake::Direction::Down => (0, 1),
            crate::snake::Direction::Left => (-1, 0),
            crate::snake::Direction::Right => (1, 0),
        };
        let (fx, fy) = (i32::from(head.x) + dx, i32::from(head.y) + dy);
        if fx > 0 && fy > 0 && fx < i32::from(game.width) - 1 && fy < i32::from(game.height) - 1 {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "bounds-checked above"
            )]
            let cell = crate::snake::Point {
                x: fx as u16,
                y: fy as u16,
            };
            if is_visible(cell.x, cell.y) && !game.snake.body_map.contains_key(&cell) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                stdout.queue(SetForegroundColor(
                    scene
                        .vision
                        .adapt_rgb(crate::render::Rgb::new(255, 90, 70))
                        .to_terminal(),
                ))?;
                write!(stdout, "{}", reason.glyph())?;
            }
        }
    }

    // Forage patches (see forage.rs): stage glyph in species
    // color; golden pulses, rotten sits dull as a warning.
    for patch in &game.forage.patches {
        if !is_visible(patch.point.x, patch.point.y) {
            continue;
        }
        let stage = patch.stage();
        if stage == crate::game::ForageStage::Golden
            && (game.tick_counter / 3).is_multiple_of(2)
        {
            continue;
        }
        let (r, g, b) = patch.species.color(stage);
        stdout.queue(cursor::MoveTo(patch.point.x, patch.point.y))?;
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(r, g, b))
                .to_terminal(),
        ))?;
        write!(stdout, "{}", stage.glyph())?;
    }

    // Hunt prey (see hunt.rs): species glyph in species color;
    // fleeing prey flash, winded prey dim and stagger-marked,
    // and scent rings (H) dot each prey's sense radius so the
    // player can read exactly when it will bolt.
    if game.hunt.markers {
        for prey in &game.hunt.prey {
            let radius = i32::from(prey.species.sense_radius_in_weather(
                game.shadow.sun().phase,
                game.shadow
                    .sun_at_cell(prey.point.x, prey.point.y),
                game.season.front.senses(game.season.intensity),
            ));
            let (r, g, b) = prey.species.color();
            for step in 0..(radius * 4) {
                let (dx, dy) = match step / radius.max(1) {
                    0 => (step % radius.max(1), step % radius.max(1) - radius),
                    1 => (radius - step % radius.max(1), step % radius.max(1)),
                    2 => (-(step % radius.max(1)), radius - step % radius.max(1)),
                    _ => (step % radius.max(1) - radius, -(step % radius.max(1))),
                };
                let (rx, ry) = (
                    i32::from(prey.point.x) + dx,
                    i32::from(prey.point.y) + dy,
                );
                if rx <= 0
                    || ry <= 0
                    || rx >= i32::from(game.width) - 1
                    || ry >= i32::from(game.height) - 1
                {
                    continue;
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "ring cells are interior-checked above"
                )]
                let (x, y) = (rx as u16, ry as u16);
                if !is_visible(x, y)
                    || game.snake.body_map.contains_key(&crate::snake::Point { x, y })
                {
                    continue;
                }
                // Ring cells the prey cannot actually see
                // (see sightline.rs) draw dimmer and lower:
                // the ring is the animal's real sight, not
                // a circle through walls.
                let seen = game.can_see(
                    prey.point,
                    crate::snake::Point { x, y },
                );
                let (r, g, b) = if seen {
                    (r / 2, g / 2, b / 2)
                } else {
                    (r / 5, g / 5, b / 5)
                };
                stdout.queue(cursor::MoveTo(x, y))?;
                stdout.queue(SetForegroundColor(
                    scene
                        .vision
                        .adapt_rgb(crate::render::Rgb::new(r, g, b))
                        .to_terminal(),
                ))?;
                write!(stdout, "{}", if seen { '\u{b7}' } else { '\u{2cc}' })?;
            }
        }
    }
    for prey in &game.hunt.prey {
        if !is_visible(prey.point.x, prey.point.y) {
            continue;
        }
        let mood = prey.mood();
        if mood == crate::game::PreyMood::Fleeing
            && (game.tick_counter / 2).is_multiple_of(2)
        {
            continue;
        }
        let (r, g, b) = prey.species.color();
        let (r, g, b) = if mood == crate::game::PreyMood::Winded {
            (r / 2, g / 2, b / 2)
        } else {
            (r, g, b)
        };
        stdout.queue(cursor::MoveTo(prey.point.x, prey.point.y))?;
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(r, g, b))
                .to_terminal(),
        ))?;
        // An unaware prey (sight blocked, see sightline.rs)
        // wears its glyph uppercase: it cannot see you.
        let glyph = if prey.sight_blocked {
            prey.species.glyph().to_ascii_uppercase()
        } else {
            prey.species.glyph()
        };
        write!(stdout, "{glyph}")?;
    }

    // Season precipitation (see season.rs): pollen, rain,
    // leaves, snow, fog drifting over empty cells only, from
    // the deterministic cell hash, density by front intensity.
    // Drawn late but never over a body, food, obstacle, or mine.
    if let Some(glyph) = game.season.front.precip_glyph() {
        let (r, g, b) = game.season.front.color();
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(r / 2, g / 2, b / 2))
                .to_terminal(),
        ))?;
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = crate::snake::Point { x, y };
                if !game.season.precip_at(x, y, game.tick_counter)
                    || !is_visible(x, y)
                    || game.snake.body_map.contains_key(&point)
                    || game.food == point
                    || game.obstacles.contains(&point)
                    || game.mines.contains(&point)
                {
                    continue;
                }
                stdout.queue(cursor::MoveTo(x, y))?;
                write!(stdout, "{glyph}")?;
            }
        }
    }

    // Remnant graves and shards (see remnant.rs): graves sit dull
    // under everything; shards pulse by kind glyph, draining to
    // ghost-grey as they fade.
    for grave in &game.remnant.graves {
        if !is_visible(grave.point.x, grave.point.y) {
            continue;
        }
        stdout.queue(cursor::MoveTo(grave.point.x, grave.point.y))?;
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(150, 150, 165))
                .to_terminal(),
        ))?;
        write!(stdout, "\u{2020}")?;
    }
    for shard in &game.remnant.shards {
        if !is_visible(shard.point.x, shard.point.y) {
            continue;
        }
        if shard.kind == crate::game::RemnantKind::Heart
            && (game.tick_counter / 3).is_multiple_of(2)
        {
            continue;
        }
        let (r, g, b) = shard.kind.color(shard.fade());
        stdout.queue(cursor::MoveTo(shard.point.x, shard.point.y))?;
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(r, g, b))
                .to_terminal(),
        ))?;
        write!(stdout, "{}", shard.kind.glyph())?;
    }

    // Coilcraft husk (see coilcraft.rs): the shed skin sits pale and
    // hollow where the body was, fading as its timer runs down.
    for part in &game.coilcraft.husk {
        if !is_visible(part.x, part.y) {
            continue;
        }
        stdout.queue(cursor::MoveTo(part.x, part.y))?;
        stdout.queue(SetForegroundColor(
            scene
                .vision
                .adapt_rgb(crate::render::Rgb::new(170, 220, 180))
                .to_terminal(),
        ))?;
        write!(stdout, "\u{25cc}")?;
    }

    // Draw fortress walls (Fortress mode)
    if game.mode == crate::game::GameMode::Fortress {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for wall in &game.fortress_walls {
            if is_visible(wall.x, wall.y) {
                stdout.queue(cursor::MoveTo(wall.x, wall.y))?;
                write!(stdout, "#")?;
            }
        }
    }

    // Draw pinball bumpers (Pinball mode)
    if game.mode == crate::game::GameMode::Pinball {
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        for bumper in &game.pinball_bumpers {
            if is_visible(bumper.x, bumper.y) {
                stdout.queue(cursor::MoveTo(bumper.x, bumper.y))?;
                write!(stdout, "O")?;
            }
        }
    }

    // Draw flux coils (Flux mode): magenta while attracting, cyan while repelling
    if game.mode == crate::game::GameMode::Flux {
        let coil_color = if game.flux_attract {
            Color::Magenta
        } else {
            Color::Cyan
        };
        stdout.queue(SetForegroundColor(coil_color))?;
        for coil in &game.flux_coils {
            if is_visible(coil.x, coil.y) {
                stdout.queue(cursor::MoveTo(coil.x, coil.y))?;
                write!(stdout, "F")?;
}
}
}
    // Draw cracked floor and pits (Decay mode)
    if game.mode == crate::game::GameMode::Decay {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for crack in game.decay_cracks.keys() {
            if is_visible(crack.x, crack.y) {
                stdout.queue(cursor::MoveTo(crack.x, crack.y))?;
                write!(stdout, "'")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for pit in &game.decay_pits {
            if is_visible(pit.x, pit.y) {
                stdout.queue(cursor::MoveTo(pit.x, pit.y))?;
                write!(stdout, "#")?;
            }
        }
    }

    // Draw launch pads (Trampoline mode)
    if game.mode == crate::game::GameMode::Trampoline {
        let pad_color = if game.tramp_overcharge > 0 {
            Color::White
        } else {
            Color::Yellow
        };
        stdout.queue(SetForegroundColor(pad_color))?;
        for pad in &game.tramp_pads {
            if is_visible(pad.x, pad.y) {
                stdout.queue(cursor::MoveTo(pad.x, pad.y))?;
                write!(stdout, "+")?;
            }
        }
    }

    // Draw magnetic dipoles (Dipole mode)
    if game.mode == crate::game::GameMode::Dipole {
        for (dipole, pol) in &game.dipole_poles {
            if is_visible(dipole.x, dipole.y) {
                let (color, glyph) = match pol {
                    crate::game::DipolePol::Attract => (Color::Green, "A"),
                    crate::game::DipolePol::Repel => (Color::Red, "R"),
                };
                stdout.queue(SetForegroundColor(color))?;
                stdout.queue(cursor::MoveTo(dipole.x, dipole.y))?;
                write!(stdout, "{glyph}")?;
            }
        }
    }

    // Draw magnet poles (Induction mode): the north pole is a red 'N', the
    // south pole a cyan 'S', both white while the shield is up
    if game.mode == crate::game::GameMode::Induction {
        for (i, pole) in game.induction_poles.iter().enumerate() {
            if is_visible(pole.x, pole.y) {
                let pole_color = if game.induction_shield > 0 {
                    Color::White
                } else if i % 2 == 0 {
                    Color::Red
                } else {
                    Color::Cyan
                };
                stdout.queue(SetForegroundColor(pole_color))?;
                stdout.queue(cursor::MoveTo(pole.x, pole.y))?;
                let glyph = if i % 2 == 0 { "N" } else { "S" };
                write!(stdout, "{glyph}")?;
            }
        }
    }

    // Draw the crumbling floor (Erosion mode): cells about to crumble are
    // telegraphed as dark-yellow dots, open holes as dark-grey x
    if game.mode == crate::game::GameMode::Erosion {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for (p, t) in &game.erode_timers {
            if *t <= crate::game::Game::ERODE_WARN && is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for hole in &game.erode_holes {
            if is_visible(hole.x, hole.y) {
                stdout.queue(cursor::MoveTo(hole.x, hole.y))?;
                write!(stdout, "x")?;
            }
        }
    }

    // Draw mire cracks and pools (Mire mode)
    if game.mode == crate::game::GameMode::Mire {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for crack in &game.mire_warnings {
            if is_visible(crack.x, crack.y) {
                stdout.queue(cursor::MoveTo(crack.x, crack.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for pool in game.mire_cells.keys() {
            if is_visible(pool.x, pool.y) {
                stdout.queue(cursor::MoveTo(pool.x, pool.y))?;
                write!(stdout, "~")?;
            }
        }
    }

    // Draw magnetic poles (Polarity mode): red while attracting, blue while repelling
    if game.mode == crate::game::GameMode::Polarity {
        let pole_color = if game.polarity_attract {
            Color::Red
        } else {
            Color::Blue
        };
        stdout.queue(SetForegroundColor(pole_color))?;
        for pole in &game.polarity_poles {
            if is_visible(pole.x, pole.y) {
                stdout.queue(cursor::MoveTo(pole.x, pole.y))?;
                write!(stdout, "M")?;
            }
        }
    }

    // Draw blink pads (Blink mode)
    if game.mode == crate::game::GameMode::Blink {
        let pad_color = if game.blink_overcharge > 0 {
            Color::White
        } else {
            Color::Cyan
        };
        stdout.queue(SetForegroundColor(pad_color))?;
        for pad in &game.blink_pads {
            if is_visible(pad.x, pad.y) {
                stdout.queue(cursor::MoveTo(pad.x, pad.y))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw cracked floor (Crumble mode)
    if game.mode == crate::game::GameMode::Crumble {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for crack in &game.crumble_tiles {
            if is_visible(crack.x, crack.y) {
                stdout.queue(cursor::MoveTo(crack.x, crack.y))?;
                write!(stdout, ":")?;
            }
        }
    }

    // Draw loose-tar warnings and tar pits (Tar Pit mode)
    if game.mode == crate::game::GameMode::TarPit {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for warn in &game.tar_warnings {
            if is_visible(warn.x, warn.y) {
                stdout.queue(cursor::MoveTo(warn.x, warn.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for cell in &game.tar_pits {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "~")?;
            }
        }
    }

    // Draw quicksand patches (Quicksand mode)
    if game.mode == crate::game::GameMode::Quicksand {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for cell in &game.quicksand {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "~")?;
            }
        }
    }

    // Draw magnet poles (Magnet mode): attract poles as a cyan '+', repel poles as a red '-'
    if game.mode == crate::game::GameMode::Magnet {
        for (pole, attract) in &game.magnet_poles {
            if is_visible(pole.x, pole.y) {
                stdout.queue(SetForegroundColor(if *attract {
                    Color::Cyan
                } else {
                    Color::Red
                }))?;
                stdout.queue(cursor::MoveTo(pole.x, pole.y))?;
                write!(stdout, "{}", if *attract { "+" } else { "-" })?;
            }
        }
    }
    // Draw cracked floor and pits (Faultline mode)
    if game.mode == crate::game::GameMode::Faultline {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for crack in game.fault_tiles.keys() {
            if is_visible(crack.x, crack.y) {
                stdout.queue(cursor::MoveTo(crack.x, crack.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkBlue))?;
        for pit in &game.fault_pits {
            if is_visible(pit.x, pit.y) {
                stdout.queue(cursor::MoveTo(pit.x, pit.y))?;
                write!(stdout, "~")?;
            }
        }
    }

    // Draw the wind compass arrow in the top-right corner (Gale mode)
    if game.mode == crate::game::GameMode::Gale {
        let arrow = match game.gale_dir {
            Direction::Up => "^",
            Direction::Down => "v",
            Direction::Left => "<",
            Direction::Right => ">",
        };
        let cx = game.width.saturating_sub(2);
        let cy = 1;
        if is_visible(cx, cy) {
            stdout.queue(SetForegroundColor(if game.gale_braces > 0 {
                Color::White
            } else {
                Color::DarkCyan
            }))?;
            stdout.queue(cursor::MoveTo(cx, cy))?;
            write!(stdout, "{arrow}")?;
        }
    }

    // Draw elevator shaft ends (Elevator mode): cyan, dark cyan while the
    // shaft is recharging, white while overcharged
    if game.mode == crate::game::GameMode::Elevator {
        for (idx, (a, b)) in game.elev_shafts.iter().enumerate() {
            let shaft_color = if game.elev_overcharge > 0 {
                Color::White
            } else if game.elev_cooldowns.get(idx).copied().unwrap_or(0) > 0 {
                Color::DarkCyan
            } else {
                Color::Cyan
            };
            stdout.queue(SetForegroundColor(shaft_color))?;
            for end in [a, b] {
                if is_visible(end.x, end.y) {
                    stdout.queue(cursor::MoveTo(end.x, end.y))?;
                    write!(stdout, "|")?;
                }
            }
        }
    }

    // Draw electromagnets (Electro mode): cyan while attracting, red while
    // repelling, dark grey while grounded
    if game.mode == crate::game::GameMode::Electro {
        for magnet in &game.electro_magnets {
            if is_visible(magnet.x, magnet.y) {
                let color = if game.electro_grounded.contains_key(magnet) {
                    Color::DarkGrey
                } else if game.electro_attract {
                    Color::Cyan
                } else {
                    Color::Red
                };
                stdout.queue(SetForegroundColor(color))?;
                stdout.queue(cursor::MoveTo(magnet.x, magnet.y))?;
                write!(stdout, "M")?;
            }
        }
    }

    // Draw geyser jets and vents (Geyser mode)
    if game.mode == crate::game::GameMode::Geyser {
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        for jet in game.geyser_jets.keys() {
            if !game.geyser_vents.contains(jet) && is_visible(jet.x, jet.y) {
                stdout.queue(cursor::MoveTo(jet.x, jet.y))?;
                write!(stdout, "w")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkCyan))?;
        for vent in &game.geyser_vents {
            if is_visible(vent.x, vent.y) {
                stdout.queue(cursor::MoveTo(vent.x, vent.y))?;
                write!(stdout, "G")?;
            }
        }
    }

    // Draw tar pools (Tar Pit mode)
    if game.mode == crate::game::GameMode::Sludge {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for t in &game.sludge_tiles {
            if is_visible(t.x, t.y) {
                stdout.queue(cursor::MoveTo(t.x, t.y))?;
                write!(stdout, ";")?;
            }
        }
    }

    // Draw thorn briars (Thornfield mode)
    if game.mode == crate::game::GameMode::Thornfield {
        stdout.queue(SetForegroundColor(Color::DarkGreen))?;
        for thorn in &game.thorn_tiles {
            if is_visible(thorn.x, thorn.y) {
                stdout.queue(cursor::MoveTo(thorn.x, thorn.y))?;
                write!(stdout, "Y")?;
            }
        }
    }

    // Draw standing dominoes (Domino mode)
    if game.mode == crate::game::GameMode::Domino {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for domino in &game.domino_tiles {
            if is_visible(domino.x, domino.y) {
                stdout.queue(cursor::MoveTo(domino.x, domino.y))?;
                write!(stdout, "D")?;
            }
        }
    }

    // Draw sinkhole warnings and pits (Sinkhole mode)
    if game.mode == crate::game::GameMode::Sinkhole {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for bubble in &game.sinkhole_warnings {
            if is_visible(bubble.x, bubble.y) {
                stdout.queue(cursor::MoveTo(bubble.x, bubble.y))?;
                write!(stdout, ",")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for hole in &game.sinkholes {
            if is_visible(hole.x, hole.y) {
                stdout.queue(cursor::MoveTo(hole.x, hole.y))?;
                write!(stdout, "\"")?;
            }
        }
    }

    // Draw cascade squall warnings and flood water (Cascade mode)
    if game.mode == crate::game::GameMode::Cascade {
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        for squall in &game.cascade_warnings {
            if is_visible(squall.x, squall.y) {
                stdout.queue(cursor::MoveTo(squall.x, squall.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::Blue))?;
        for water in game.cascade_water.keys() {
            if is_visible(water.x, water.y) {
                stdout.queue(cursor::MoveTo(water.x, water.y))?;
                write!(stdout, "≈")?;
            }
        }
    }

    // Draw crusher telegraph lines and closed walls (Crusher mode)
    if game.mode == crate::game::GameMode::Crusher {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for warn in &game.crusher_warnings {
            if is_visible(warn.x, warn.y) {
                stdout.queue(cursor::MoveTo(warn.x, warn.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for wall in &game.crusher_walls {
            if is_visible(wall.x, wall.y) {
                stdout.queue(cursor::MoveTo(wall.x, wall.y))?;
                write!(stdout, "█")?;
            }
        }
    }

    // Draw hailstorm telegraphs and landed hailstones (Hailstorm mode)
    if game.mode == crate::game::GameMode::Hailstorm {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for target in &game.hail_warnings {
            if is_visible(target.x, target.y) {
                stdout.queue(cursor::MoveTo(target.x, target.y))?;
                write!(stdout, "+")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::White))?;
        for hail in game.hail_tiles.keys() {
            if is_visible(hail.x, hail.y) {
                stdout.queue(cursor::MoveTo(hail.x, hail.y))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw illusory mirage food (Mirage mode)
    if game.mode == crate::game::GameMode::Mirage {
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        for mirage in game.mirage_foods.keys() {
            if is_visible(mirage.x, mirage.y) {
                stdout.queue(cursor::MoveTo(mirage.x, mirage.y))?;
                write!(stdout, "?")?;
            }
        }
    }

    // Draw blight (Blight mode)
    if game.mode == crate::game::GameMode::Blight {
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        for cell in &game.blight_tiles {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "\u{2593}")?;
            }
        }
    }

    // Draw the smog cloud (Smog mode)
    if game.mode == crate::game::GameMode::Smog {
        stdout.queue(SetForegroundColor(Color::DarkGreen))?;
        for cell in &game.smog_cells {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "▒")?;
            }
        }
    }

    // Draw vault doors and keys (Vault mode)
    if game.mode == crate::game::GameMode::Vault {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for cell in &game.vault_doors {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "\u{2588}")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for cell in &game.vault_keys {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "k")?;
            }
        }
    }

    // Draw rolling boulders (Avalanche mode)
    if game.mode == crate::game::GameMode::Avalanche {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for boulder in &game.boulders {
            if is_visible(boulder.position.x, boulder.position.y) {
                stdout.queue(cursor::MoveTo(boulder.position.x, boulder.position.y))?;
                write!(stdout, "O")?;
            }
        }
    }

    // Draw the steamroller wall line (Steamroller mode)
    if game.mode == crate::game::GameMode::Steamroller {
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for cell in &game.press_cells {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "=")?;
            }
        }
    }

    // Draw spike pit warnings, spikes, and vents (Spike Pit mode)
    if game.mode == crate::game::GameMode::SpikePit {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for crack in &game.spike_warnings {
            if is_visible(crack.x, crack.y) {
                stdout.queue(cursor::MoveTo(crack.x, crack.y))?;
                write!(stdout, "'")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::Red))?;
        for spike in game.spike_tiles.keys() {
            if is_visible(spike.x, spike.y) {
                stdout.queue(cursor::MoveTo(spike.x, spike.y))?;
                write!(stdout, "^")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for vent in &game.spike_vents {
            if is_visible(vent.x, vent.y) {
                stdout.queue(cursor::MoveTo(vent.x, vent.y))?;
                write!(stdout, "V")?;
            }
        }
    }

    // Draw rolling rocks (Landslide mode); the arrow telegraphs the roll direction
    if game.mode == crate::game::GameMode::Landslide {
        for rock in &game.rocks {
            if is_visible(rock.position.x, rock.position.y) {
                stdout.queue(cursor::MoveTo(rock.position.x, rock.position.y))?;
                stdout.queue(SetForegroundColor(Color::White))?;
                let symbol = match rock.direction {
                    Direction::Up => "^",
                    Direction::Down => "v",
                    Direction::Left => "<",
                    Direction::Right => ">",
                };
                write!(stdout, "{symbol}")?;
            }
        }
    }

    // Draw phase gates (Phase Shift mode): solid gates are magenta '#',
    // ghosted gates are dark-magenta '.' so the phase is always telegraphed
    if game.mode == crate::game::GameMode::PhaseShift {
        for gate in &game.phase_gates {
            if is_visible(gate.x, gate.y) {
                if game.phase_solid {
                    stdout.queue(SetForegroundColor(Color::Magenta))?;
                    stdout.queue(cursor::MoveTo(gate.x, gate.y))?;
                    write!(stdout, "#")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::DarkMagenta))?;
                    stdout.queue(cursor::MoveTo(gate.x, gate.y))?;
                    write!(stdout, ".")?;
                }
            }
        }
    }

    // Draw snow drifts (Blizzard mode)
    if game.mode == crate::game::GameMode::Blizzard {
        stdout.queue(SetForegroundColor(Color::White))?;
        for snow in &game.snow_tiles {
            if is_visible(snow.x, snow.y) {
                stdout.queue(cursor::MoveTo(snow.x, snow.y))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw sand drifts (Sandstorm mode)
    if game.mode == crate::game::GameMode::Sandstorm {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for sand in &game.sand_tiles {
            if is_visible(sand.x, sand.y) {
                stdout.queue(cursor::MoveTo(sand.x, sand.y))?;
                write!(stdout, "%")?;
            }
        }
    }

    // Draw acid puddles (Acid Rain mode)
    if game.mode == crate::game::GameMode::AcidRain {
        stdout.queue(SetForegroundColor(Color::Green))?;
        for puddle in &game.acid_puddles {
            if is_visible(puddle.x, puddle.y) {
                stdout.queue(cursor::MoveTo(puddle.x, puddle.y))?;
                write!(stdout, "\"")?;
            }
        }
    }

    // Draw ice patches (Ice Rink mode)
    if game.mode == crate::game::GameMode::IceRink {
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        for ice in &game.ice_tiles {
            if is_visible(ice.x, ice.y) {
                stdout.queue(cursor::MoveTo(ice.x, ice.y))?;
                write!(stdout, ".")?;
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
            game.player2.as_ref().map_or_else(|| game.snake.head(), crate::snake::Snake::head)
        } else {
            game.bots
                .get(usize::from(carrier.saturating_sub(3)))
                .map_or_else(|| game.snake.head(), crate::snake::Snake::head)
        };
        if is_visible(head.x, head.y) {
            stdout.queue(SetForegroundColor(Color::Red))?;
            stdout.queue(cursor::MoveTo(head.x, head.y))?;
            write!(stdout, "!")?;
        }
    }


    // Draw the contagion on infected heads (Infection mode)
    if game.mode == crate::game::GameMode::Infection {
        for id in &game.infected_ids {
            let head = if *id == 1 {
                game.snake.head()
            } else if *id == 2 {
                game.player2.as_ref().map_or_else(|| game.snake.head(), crate::snake::Snake::head)
            } else {
                game.bots
                    .get(usize::from(id.saturating_sub(3)))
                    .map_or_else(|| game.snake.head(), crate::snake::Snake::head)
            };
            if is_visible(head.x, head.y) {
                stdout.queue(SetForegroundColor(Color::Green))?;
                stdout.queue(cursor::MoveTo(head.x, head.y))?;
                write!(stdout, "Z")?;
            }
        }
    }

    // Draw the tsunami warning edge / wave front (Tsunami mode)
    if game.mode == crate::game::GameMode::Tsunami {
        let line_cells = |line: i32| -> Vec<Point> {
            let mut cells = Vec::new();
            let l = u16::try_from(line).unwrap_or(0);
            match game.tsunami_edge {
                0 => {
                    for x in 0..game.width {
                        cells.push(Point { x, y: l });
                    }
                },
                1 => {
                    for x in 0..game.width {
                        cells.push(Point {
                            x,
                            y: game.height.saturating_sub(1).saturating_sub(l),
                        });
                    }
                },
                2 => {
                    for y in 0..game.height {
                        cells.push(Point { x: l, y });
                    }
                },
                _ => {
                    for y in 0..game.height {
                        cells.push(Point {
                            x: game.width.saturating_sub(1).saturating_sub(l),
                            y,
                        });
                    }
                },
            }
            cells
        };
        if game.tsunami_warning > 0 {
            stdout.queue(SetForegroundColor(Color::Cyan))?;
            for p in line_cells(0) {
                if is_visible(p.x, p.y) {
                    stdout.queue(cursor::MoveTo(p.x, p.y))?;
                    write!(stdout, "~")?;
                }
            }
        }
        if game.tsunami_front >= 0 {
            stdout.queue(SetForegroundColor(Color::Blue))?;
            for p in line_cells(game.tsunami_front) {
                if is_visible(p.x, p.y) {
                    stdout.queue(cursor::MoveTo(p.x, p.y))?;
                    write!(stdout, "~")?;
                }
            }
        }
    }

    // Draw lava flows and volcano vents (Volcano mode)
    if game.mode == crate::game::GameMode::Volcano {
        stdout.queue(SetForegroundColor(Color::Red))?;
        for lava in &game.lava_tiles {
            if is_visible(lava.x, lava.y) {
                stdout.queue(cursor::MoveTo(lava.x, lava.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for vent in &game.volcano_vents {
            if is_visible(vent.x, vent.y) {
                stdout.queue(cursor::MoveTo(vent.x, vent.y))?;
                write!(stdout, "V")?;
            }
        }
    }

    // Draw burning ground and blaze sources (Firestorm mode)
    if game.mode == crate::game::GameMode::Firestorm {
        stdout.queue(SetForegroundColor(Color::Red))?;
        for blaze in game.blaze_tiles.keys() {
            if is_visible(blaze.x, blaze.y) {
                stdout.queue(cursor::MoveTo(blaze.x, blaze.y))?;
                write!(stdout, "*")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for source in &game.blaze_sources {
            if is_visible(source.x, source.y) {
                stdout.queue(cursor::MoveTo(source.x, source.y))?;
                write!(stdout, "B")?;
            }
        }
    }

    // Draw burning cells and ash (Wildfire mode; in Comet mode the burning
    // cells are the comets' trails)
    if matches!(
        game.mode,
        crate::game::GameMode::Wildfire | crate::game::GameMode::Comet
    ) {
        stdout.queue(SetForegroundColor(Color::Red))?;
        for fire in &game.fire_tiles {
            if is_visible(fire.x, fire.y) {
                stdout.queue(cursor::MoveTo(fire.x, fire.y))?;
                write!(stdout, "*")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for ash in &game.ash_tiles {
            if is_visible(ash.x, ash.y) {
                stdout.queue(cursor::MoveTo(ash.x, ash.y))?;
                write!(stdout, ".")?;
            }
        }
    }


    // Draw inferno flames and hotspots (Inferno mode)
    if game.mode == crate::game::GameMode::Inferno {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for fire in &game.inferno_tiles {
            if is_visible(fire.x, fire.y) {
                stdout.queue(cursor::MoveTo(fire.x, fire.y))?;
                write!(stdout, "&")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::Red))?;
        for hotspot in &game.inferno_hotspots {
            if is_visible(hotspot.x, hotspot.y) {
                stdout.queue(cursor::MoveTo(hotspot.x, hotspot.y))?;
                write!(stdout, "&")?;
            }
        }
    }

    // Draw rubble piles (Earthquake mode)
    if game.mode == crate::game::GameMode::Earthquake {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for rubble in &game.rubble_tiles {
            if is_visible(rubble.x, rubble.y) {
                stdout.queue(cursor::MoveTo(rubble.x, rubble.y))?;
                write!(stdout, "^")?;
            }
        }
    }

    // Draw seismic rubble piles (Seismic mode)
    if game.mode == crate::game::GameMode::Seismic {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for rubble in &game.seismic_rubble {
            if is_visible(rubble.x, rubble.y) {
                stdout.queue(cursor::MoveTo(rubble.x, rubble.y))?;
                write!(stdout, "#")?;
            }
        }
    }

    for crop in &game.crops {
        stdout.queue(cursor::MoveTo(crop.position.x, crop.position.y))?;
        if crop.growth_stage == 0 {
            stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            write!(stdout, ".")?;
        } else if crop.growth_stage == 1 {
            stdout.queue(SetForegroundColor(Color::Green))?;
            write!(stdout, "v")?;
        } else {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "¥")?;
        }
    }

    // Draw Mines
    stdout.queue(SetForegroundColor(Color::Red))?;
    for mine in &game.mines {
        if is_visible(mine.x, mine.y) {
            stdout.queue(cursor::MoveTo(mine.x, mine.y))?;
            write!(stdout, "M")?;
        }
    }

    // Draw Turrets
    stdout.queue(SetForegroundColor(Color::DarkCyan))?;
    for turret in &game.turrets {
        if is_visible(turret.position.x, turret.position.y) {
            stdout.queue(cursor::MoveTo(turret.position.x, turret.position.y))?;
            write!(stdout, "T")?;
        }
    }

    // Draw Black Hole (dark magenta while it stalks the board in Singularity mode)
    if let Some(bh) = game.black_hole
        && is_visible(bh.x, bh.y)
    {
        stdout.queue(cursor::MoveTo(bh.x, bh.y))?;
        let bh_color = if game.mode == crate::game::GameMode::Singularity {
            Color::DarkMagenta
        } else {
            Color::DarkGrey
        };
        stdout.queue(SetForegroundColor(bh_color))?;
        write!(stdout, "O")?;
    }

    // Draw Tornado vortex (Tornado mode)
    if let Some(t) = game.tornado
        && is_visible(t.x, t.y)
    {
        stdout.queue(cursor::MoveTo(t.x, t.y))?;
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        write!(stdout, "@")?;
    }

    // Draw the lodestone (Lodestone mode); dark red while shorted out by food
    if game.mode == crate::game::GameMode::Lodestone
        && let Some(m) = game.lodestone
        && is_visible(m.x, m.y)
    {
        let lodestone_color = if game.lodestone_cooldown > 0 {
            Color::DarkRed
        } else {
            Color::Red
        };
        stdout.queue(cursor::MoveTo(m.x, m.y))?;
        stdout.queue(SetForegroundColor(lodestone_color))?;
        write!(stdout, "U")?;
    }


    // Draw Maelstrom vortex (Maelstrom mode)
    if let Some(m) = game.maelstrom
        && is_visible(m.x, m.y)
    {
        stdout.queue(cursor::MoveTo(m.x, m.y))?;
        stdout.queue(SetForegroundColor(Color::Blue))?;
        write!(stdout, "@")?;
    }

    // Draw the beacon beam (Beacon mode): the telegraphed next sweep in
    // dark yellow, the lit beam in yellow, and the beacon itself as a B
    if game.mode == crate::game::GameMode::Beacon {
        for p in &game.beacon_next_beam {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                write!(stdout, ".")?;
            }
        }
        let beam_char = Game::beacon_beam_char(game.beacon_dir);
        for p in &game.beacon_beam {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "{beam_char}")?;
            }
        }
        if let Some(b) = game.beacon
            && is_visible(b.x, b.y)
        {
            stdout.queue(cursor::MoveTo(b.x, b.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "B")?;
        }
    }

    // Draw one-way signs (One-Way Alley mode)
    if game.mode == crate::game::GameMode::OneWay {
        for (p, dir) in &game.oneway_signs {
            if is_visible(p.x, p.y) {
                let c = match dir {
                    Direction::Up => '^',
                    Direction::Down => 'v',
                    Direction::Left => '<',
                    Direction::Right => '>',
                };
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::White))?;
                write!(stdout, "{c}")?;
            }
        }
    }

    // Draw the roundabout ring (Roundabout mode) with its flow arrows
    if game.mode == crate::game::GameMode::Roundabout {
        for p in &game.roundabout_ring {
            if is_visible(p.x, p.y) {
                let c = match game.roundabout_tangent(*p) {
                    Some(Direction::Up) => '^',
                    Some(Direction::Down) => 'v',
                    Some(Direction::Left) => '<',
                    Some(Direction::Right) => '>',
                    None => '.',
                };
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Cyan))?;
                write!(stdout, "{c}")?;
            }
        }
    }

    // Draw pendulums (Pendulum mode): a white 'O' pivot with a red '*' blade
    if game.mode == crate::game::GameMode::Pendulum {
        for pd in &game.pendulums {
            if is_visible(pd.pivot.x, pd.pivot.y) {
                stdout.queue(cursor::MoveTo(pd.pivot.x, pd.pivot.y))?;
                stdout.queue(SetForegroundColor(Color::White))?;
                write!(stdout, "O")?;
            }
        }
        for cell in game.pendulum_blade_cells() {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw hive bees (Hive mode)
    if game.mode == crate::game::GameMode::Hive {
        for p in &game.hive_bees {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "w")?;
            }
        }
    }

    // Draw the searchlight tower and its beam (Searchlight mode)
    if game.mode == crate::game::GameMode::Searchlight {
        if let Some(l) = game.searchlight
            && is_visible(l.x, l.y)
        {
            stdout.queue(cursor::MoveTo(l.x, l.y))?;
            stdout.queue(SetForegroundColor(if game.searchlight_dazzle > 0 {
                Color::DarkYellow
            } else {
                Color::Yellow
            }))?;
            write!(stdout, "&")?;
        }
        if game.searchlight_dazzle == 0 {
            for p in game.searchlight_beam_cells() {
                if is_visible(p.x, p.y) {
                    let c = match game.searchlight_dir {
                        Direction::Left | Direction::Right => '-',
                        Direction::Up | Direction::Down => '|',
                    };
                    stdout.queue(cursor::MoveTo(p.x, p.y))?;
                    stdout.queue(SetForegroundColor(Color::Yellow))?;
                    write!(stdout, "{c}")?;
                }
            }
        }
    }


    // Draw the tether anchor and leash frontier (Tether mode)
    if game.mode == crate::game::GameMode::Tether {
        let a = game.tether_anchor;
        if is_visible(a.x, a.y) {
            stdout.queue(cursor::MoveTo(a.x, a.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "A")?;
        }
        for x in 0..game.width {
            for y in 0..game.height {
                let d = x.abs_diff(a.x).saturating_add(y.abs_diff(a.y));
                if d == game.tether_length.saturating_add(1) && is_visible(x, y) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                    write!(stdout, "\u{2591}")?;
                }
            }
        }
    }

    // Draw the windmill (Windmill mode): red blades, yellow hub
    if game.mode == crate::game::GameMode::Windmill {
        for cell in &game.windmill_blades {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "X")?;
            }
        }
        if let Some(hub) = game.windmill_hub
            && is_visible(hub.x, hub.y)
        {
            stdout.queue(cursor::MoveTo(hub.x, hub.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "W")?;
        }
    }

    // Draw lock gates and pressure plates (Lockgate mode)
    if game.mode == crate::game::GameMode::Lockgate {
        for (p, open) in &game.lockgates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                if *open {
                    stdout.queue(SetForegroundColor(Color::Green))?;
                    write!(stdout, "=")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "#")?;
                }
            }
        }
        for p in game.lockplates.keys() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "o")?;
            }
        }
    }

    // Draw portcullis gates (Portcullis mode): dark-yellow while open, yellow
    // while telegraphing the closing, red once slammed shut
    if game.mode == crate::game::GameMode::Portcullis {
        let closed = game.portcullis_closed();
        let warning = game.portcullis_warning();
        for p in &game.portcullis_gates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(if closed {
                    Color::Red
                } else if warning {
                    Color::Yellow
                } else {
                    Color::DarkYellow
                }))?;
                write!(stdout, "H")?;
            }
        }
    }

    // Draw Resonance pulse rings and blasts (Resonance mode)
    if game.mode == crate::game::GameMode::Resonance {
        for p in &game.resonance_blast {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "X")?;
            }
        }
        for (center, _) in &game.resonance_pulses {
            let r = i32::from(Game::RESONANCE_RADIUS);
            let cx = i32::from(center.x);
            let cy = i32::from(center.y);
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let x = cx + dx;
                    let y = cy + dy;
                    if let (Ok(px), Ok(py)) = (
                        u16::try_from(x),
                        u16::try_from(y),
                    ) {
                        let p = Point { x: px, y: py };
                        if px < game.width
                            && py < game.height
                            && is_visible(px, py)
                            && !game.resonance_blast.contains(&p)
                        {
                            stdout.queue(cursor::MoveTo(px, py))?;
                            stdout.queue(SetForegroundColor(Color::Yellow))?;
                            write!(stdout, "o")?;
                        }
                    }
                }
            }
            if is_visible(center.x, center.y) {
                stdout.queue(cursor::MoveTo(center.x, center.y))?;
                stdout.queue(SetForegroundColor(Color::Magenta))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw drawbridge plates and gates (Drawbridge mode)
    if game.mode == crate::game::GameMode::Drawbridge {
        for p in &game.drawbridge_plates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "o")?;
            }
        }
        for p in &game.drawbridge_gates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                if game.drawbridge_open {
                    stdout.queue(SetForegroundColor(Color::Green))?;
                    write!(stdout, ".")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "#")?;
                }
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
                    if dist != *radius && dist != radius.saturating_add(1) {
                        continue;
                    }
                    if !is_visible(px, py) {
                        continue;
                    }
                    stdout.queue(cursor::MoveTo(px, py))?;
                    if dist == *radius {
                        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                        write!(stdout, "o")?;
                    } else {
                        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                        write!(stdout, ".")?;
                    }
                }
            }
        }
        if let Some(epi) = game.shock_epicenter
            && is_visible(epi.x, epi.y)
        {
            stdout.queue(cursor::MoveTo(epi.x, epi.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "*")?;
        }
    }

    // Draw the moat and bridges (Moat mode)
    if game.mode == crate::game::GameMode::Moat {
        stdout.queue(SetForegroundColor(Color::Blue))?;
        for cell in &game.moat_cells {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for cell in &game.moat_bridges {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "=")?;
            }
        }
    }

    // Draw the clockwork gears (Clockwork mode): golden blades around the hub
    if game.mode == crate::game::GameMode::Clockwork {
        for p in &game.clockwork_blades {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                write!(stdout, "=")?;
            }
        }
        if let Some(pivot) = game.clockwork_pivot
            && is_visible(pivot.x, pivot.y)
        {
            stdout.queue(cursor::MoveTo(pivot.x, pivot.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "O")?;
        }
    }

    // Draw the tether anchor and leash frontier (Tether mode)
    if game.mode == crate::game::GameMode::Tether {
        let a = game.tether_anchor;
        if is_visible(a.x, a.y) {
            stdout.queue(cursor::MoveTo(a.x, a.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "A")?;
        }
        for x in 0..game.width {
            for y in 0..game.height {
                let d = x.abs_diff(a.x).saturating_add(y.abs_diff(a.y));
                if d == game.tether_length.saturating_add(1) && is_visible(x, y) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                    write!(stdout, "\u{2591}")?;
                }
            }
        }
    }

    // Draw lock gates and pressure plates (Lockgate mode)
    if game.mode == crate::game::GameMode::Lockgate {
        for (p, open) in &game.lockgates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                if *open {
                    stdout.queue(SetForegroundColor(Color::Green))?;
                    write!(stdout, "=")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "#")?;
                }
            }
        }
        for p in game.lockplates.keys() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "o")?;
            }
        }
    }

    // Draw portcullis gates (Portcullis mode): dark-yellow while open, yellow
    // while telegraphing the closing, red once slammed shut
    if game.mode == crate::game::GameMode::Portcullis {
        let closed = game.portcullis_closed();
        let warning = game.portcullis_warning();
        for p in &game.portcullis_gates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(if closed {
                    Color::Red
                } else if warning {
                    Color::Yellow
                } else {
                    Color::DarkYellow
                }))?;
                write!(stdout, "H")?;
            }
        }
    }

    // Draw Resonance pulse rings and blasts (Resonance mode)
    if game.mode == crate::game::GameMode::Resonance {
        for p in &game.resonance_blast {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "X")?;
            }
        }
        for (center, _) in &game.resonance_pulses {
            let r = i32::from(Game::RESONANCE_RADIUS);
            let cx = i32::from(center.x);
            let cy = i32::from(center.y);
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let x = cx + dx;
                    let y = cy + dy;
                    if let (Ok(px), Ok(py)) = (
                        u16::try_from(x),
                        u16::try_from(y),
                    ) {
                        let p = Point { x: px, y: py };
                        if px < game.width
                            && py < game.height
                            && is_visible(px, py)
                            && !game.resonance_blast.contains(&p)
                        {
                            stdout.queue(cursor::MoveTo(px, py))?;
                            stdout.queue(SetForegroundColor(Color::Yellow))?;
                            write!(stdout, "o")?;
                        }
                    }
                }
            }
            if is_visible(center.x, center.y) {
                stdout.queue(cursor::MoveTo(center.x, center.y))?;
                stdout.queue(SetForegroundColor(Color::Magenta))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw saw blades (Sawmill mode): a red spinning blade, dark-yellow while oiled
    if game.mode == crate::game::GameMode::Sawmill {
        for saw in &game.saw_blades {
            if is_visible(saw.position.x, saw.position.y) {
                stdout.queue(cursor::MoveTo(saw.position.x, saw.position.y))?;
                stdout.queue(SetForegroundColor(if game.saw_pause > 0 {
                    Color::DarkYellow
                } else {
                    Color::Red
                }))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw drawbridge plates and gates (Drawbridge mode)
    if game.mode == crate::game::GameMode::Drawbridge {
        for p in &game.drawbridge_plates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "o")?;
            }
        }
        for p in &game.drawbridge_gates {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                if game.drawbridge_open {
                    stdout.queue(SetForegroundColor(Color::Green))?;
                    write!(stdout, ".")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "#")?;
                }
    // Draw lockdown sectors (Lockdown mode)
    if game.mode == crate::game::GameMode::Lockdown {
        for p in game.lockdown_warnings.keys() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                write!(stdout, "?")?;
            }
        }
        for p in game.lockdown_sealed.keys() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "#")?;
            }
        }
    }
            }
        }
    }

    // Draw overgrowth vines (Overgrowth mode)
    if game.mode == crate::game::GameMode::Overgrowth {
        for p in &game.vine_tiles {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Green))?;
                write!(stdout, "%")?;
            }
        }
        for p in &game.overgrowth_seeds {
            if is_visible(p.x, p.y) && !game.vine_tiles.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkGreen))?;
                write!(stdout, "*")?;
            }
        }
    }

    // Draw knights and their telegraphed landing cells (Knightfall mode)
    if game.mode == crate::game::GameMode::Knightfall {
        for target in game.knight_targets.iter().flatten() {
            if is_visible(target.x, target.y) {
                stdout.queue(cursor::MoveTo(target.x, target.y))?;
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "x")?;
            }
        }
        for p in &game.knights {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::White))?;
                write!(stdout, "N")?;
            }
        }
    }

    // Draw the telegraphed crossing lane and the train (Express Train mode)
    if game.mode == crate::game::GameMode::ExpressTrain {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for p in &game.train_warning {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "{}", if game.train_horizontal { "-" } else { "|" })?;
            }
        }
        for (i, p) in game.train_cars.iter().enumerate() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                if i == 0 {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    let loco = match (game.train_horizontal, game.train_forward) {
                        (true, true) => ">",
                        (true, false) => "<",
                        (false, true) => "v",
                        (false, false) => "^",
                    };
                    write!(stdout, "{loco}")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::DarkRed))?;
                    write!(stdout, "#")?;
                }
            }
        }
    }

    // Draw Roombas (Roomba Rampage mode): cyan discs, dark grey while jammed
    if game.mode == crate::game::GameMode::Roomba {
        stdout.queue(SetForegroundColor(if game.roomba_jammed > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.roombas {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "@")?;
            }
        }
    }

    // Draw mown stripes and mowers (Lawnmower Mayhem mode): dark-green
    // stripes, red mowers, dark grey while stalled
    if game.mode == crate::game::GameMode::Lawnmower {
        stdout.queue(SetForegroundColor(Color::DarkGreen))?;
        for p in &game.mower_stripes {
            if is_visible(p.x, p.y) && !game.mowers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.mower_stalled > 0 {
            Color::DarkGrey
        } else {
            Color::Red
        }))?;
        for p in &game.mowers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "M")?;
            }
        }
    }


    // Draw crates and forklifts (Forklift Frenzy mode): dark-yellow crates,
    // yellow forklifts, dark grey while halted
    if game.mode == crate::game::GameMode::Forklift {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.forklift_crates {
            if is_visible(p.x, p.y) && !game.forklifts.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "#")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.forklift_halted > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.forklifts {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "F")?;
            }
        }
    }

    // Draw snow piles and zambonis (Zamboni Zen mode): white snow piles,
    // cyan zambonis, dark grey while paused
    if game.mode == crate::game::GameMode::Zamboni {
        stdout.queue(SetForegroundColor(Color::White))?;
        for p in &game.zamboni_snow {
            if is_visible(p.x, p.y) && !game.zambonis.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "*")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.zamboni_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.zambonis {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "Z")?;
            }
        }
    }
    // Draw hay bales and harvesters (Harvester Havoc mode): yellow hay bales,
    // green harvesters, dark grey while paused
    if game.mode == crate::game::GameMode::Harvester {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for p in &game.harvester_bales {
            if is_visible(p.x, p.y) && !game.harvesters.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "@")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.harvester_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Green
        }))?;
        for p in &game.harvesters {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "H")?;
            }
        }
    }
    // Draw rubble and bulldozers (Bulldozer Blitz mode): dark yellow rubble,
    // yellow bulldozers, dark grey while paused
    if game.mode == crate::game::GameMode::Bulldozer {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.bulldozer_rubble {
            if is_visible(p.x, p.y) && !game.bulldozers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "#")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.bulldozer_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.bulldozers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "B")?;
            }
        }
    }
    // Draw concrete and mixers (Cement Mixer Mayhem mode): dark grey concrete,
    // white mixers, dark grey while paused
    if game.mode == crate::game::GameMode::CementMixer {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.mixer_concrete {
            if is_visible(p.x, p.y) && !game.mixers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "%")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.mixer_paused > 0 {
            Color::DarkGrey
        } else {
            Color::White
        }))?;
        for p in &game.mixers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "M")?;
            }
        }
    }
    // Draw trash and garbage trucks (Garbage Truck Tussle mode): brown trash,
    // green garbage trucks, dark grey while paused
    if game.mode == crate::game::GameMode::GarbageTruck {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.garbage_trash {
            if is_visible(p.x, p.y) && !game.garbage_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "%")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.garbage_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Green
        }))?;
        for p in &game.garbage_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "G")?;
            }
        }
    }
    // Draw dust and street sweepers (Street Sweeper Sweep mode): grey dust,
    // cyan street sweepers, dark grey while paused
    if game.mode == crate::game::GameMode::StreetSweeper {
        stdout.queue(SetForegroundColor(Color::Grey))?;
        for p in &game.sweeper_dust {
            if is_visible(p.x, p.y) && !game.sweepers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ".")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.sweeper_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.sweepers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "S")?;
            }
        }
    }
    // Draw puddles and fire trucks (Fire Truck Frenzy mode): blue puddles,
    // red fire trucks, dark grey while paused
    if game.mode == crate::game::GameMode::FireTruck {
        stdout.queue(SetForegroundColor(Color::Blue))?;
        for p in &game.fire_truck_puddles {
            if is_visible(p.x, p.y) && !game.fire_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.fire_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Red
        }))?;
        for p in &game.fire_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "F")?;
            }
        }
    }
    // Draw bandages and ambulances (Ambulance Rush mode): red bandages,
    // white ambulances, dark grey while paused
    if game.mode == crate::game::GameMode::Ambulance {
        stdout.queue(SetForegroundColor(Color::Red))?;
        for p in &game.ambulance_bandages {
            if is_visible(p.x, p.y) && !game.ambulances.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "+")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.ambulance_paused > 0 {
            Color::DarkGrey
        } else {
            Color::White
        }))?;
        for p in &game.ambulances {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "A")?;
            }
        }
    }
    // Draw spike strips and police cars (Police Patrol mode): yellow spike
    // strips, blue police cars, dark grey while paused
    if game.mode == crate::game::GameMode::PoliceCar {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for p in &game.police_car_spike_strips {
            if is_visible(p.x, p.y) && !game.police_cars.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "*")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.police_car_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Blue
        }))?;
        for p in &game.police_cars {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "P")?;
            }
        }
    }
    // Draw cones and ice cream trucks (Ice Cream Truck mode): white cones,
    // magenta ice cream trucks, dark grey while paused
    if game.mode == crate::game::GameMode::IceCreamTruck {
        stdout.queue(SetForegroundColor(Color::White))?;
        for p in &game.ice_cream_truck_cones {
            if is_visible(p.x, p.y) && !game.ice_cream_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "v")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.ice_cream_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Magenta
        }))?;
        for p in &game.ice_cream_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "I")?;
            }
        }
    }
    // Draw parcels and mail trucks (Mail Truck mode): yellow parcels,
    // dark blue mail trucks, dark grey while paused
    if game.mode == crate::game::GameMode::MailTruck {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for p in &game.mail_truck_parcels {
            if is_visible(p.x, p.y) && !game.mail_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "p")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.mail_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkBlue
        }))?;
        for p in &game.mail_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "M")?;
            }
        }
    }
    // Draw hooks and tow trucks (Tow Truck mode): grey hooks,
    // dark yellow tow trucks, dark grey while paused
    if game.mode == crate::game::GameMode::TowTruck {
        stdout.queue(SetForegroundColor(Color::Grey))?;
        for p in &game.tow_truck_hooks {
            if is_visible(p.x, p.y) && !game.tow_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "j")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.tow_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkYellow
        }))?;
        for p in &game.tow_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "T")?;
            }
        }
    }
    // Draw snowbanks and snowplows (Snowplow mode): white snowbanks,
    // cyan snowplows, dark grey while paused
    if game.mode == crate::game::GameMode::Snowplow {
        stdout.queue(SetForegroundColor(Color::White))?;
        for p in &game.snowplow_snowbanks {
            if is_visible(p.x, p.y) && !game.snowplows.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "*")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.snowplow_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.snowplows {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "S")?;
            }
        }
    }
    // Draw dirt piles and excavators (Excavator mode): dark yellow dirt piles,
    // yellow excavators, dark grey while paused
    if game.mode == crate::game::GameMode::Excavator {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.excavator_dirt_piles {
            if is_visible(p.x, p.y) && !game.excavators.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "^")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.excavator_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.excavators {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "E")?;
            }
        }
    }
    // Draw steel beams and cranes (Crane mode): grey steel beams,
    // dark yellow cranes, dark grey while paused
    if game.mode == crate::game::GameMode::Crane {
        stdout.queue(SetForegroundColor(Color::Grey))?;
        for p in &game.crane_steel_beams {
            if is_visible(p.x, p.y) && !game.cranes.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "=")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.crane_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkYellow
        }))?;
        for p in &game.cranes {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "C")?;
            }
        }
    }

    // Draw gravel piles and dump trucks (Dump Truck mode): dark grey gravel piles,
    // dark green dump trucks, dark grey while paused
    if game.mode == crate::game::GameMode::DumpTruck {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.dump_truck_gravel_piles {
            if is_visible(p.x, p.y) && !game.dump_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "%")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.dump_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkGreen
        }))?;
        for p in &game.dump_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "D")?;
            }
        }
    }

    // Draw asphalt mats and asphalt pavers (Asphalt Paver mode): dark grey asphalt mats,
    // dark yellow asphalt pavers, dark grey while paused
    if game.mode == crate::game::GameMode::AsphaltPaver {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.asphalt_paver_asphalt_mats {
            if is_visible(p.x, p.y) && !game.asphalt_pavers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "=")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.asphalt_paver_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkYellow
        }))?;
        for p in &game.asphalt_pavers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "P")?;
            }
        }
    }

    // Draw aggregate piles and wheel loaders (Wheel Loader mode): dark grey aggregate piles,
    // yellow wheel loaders, dark grey while paused
    if game.mode == crate::game::GameMode::WheelLoader {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.wheel_loader_aggregate_piles {
            if is_visible(p.x, p.y) && !game.wheel_loaders.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ":")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.wheel_loader_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.wheel_loaders {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "W")?;
            }
        }
    }

    // Draw topsoil piles and skid steer loaders (Skid Steer Loader mode): dark grey topsoil piles,
    // dark yellow skid steer loaders, dark grey while paused
    if game.mode == crate::game::GameMode::SkidSteerLoader {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.skid_steer_loader_topsoil_piles {
            if is_visible(p.x, p.y) && !game.skid_steer_loaders.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ",")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.skid_steer_loader_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkYellow
        }))?;
        for p in &game.skid_steer_loaders {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "S")?;
            }
        }
    }

    // Draw spoil heaps and backhoe loaders (Backhoe Loader mode): dark grey spoil heaps,
    // yellow backhoe loaders, dark grey while paused
    if game.mode == crate::game::GameMode::BackhoeLoader {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.backhoe_loader_spoil_heaps {
            if is_visible(p.x, p.y) && !game.backhoe_loaders.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ";")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.backhoe_loader_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.backhoe_loaders {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "H")?;
            }
        }
    }

    // Draw windrows and motor graders (Motor Grader mode): dark grey windrows,
    // yellow motor graders, dark grey while paused
    if game.mode == crate::game::GameMode::MotorGrader {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.motor_grader_windrows {
            if is_visible(p.x, p.y) && !game.motor_graders.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.motor_grader_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.motor_graders {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "G")?;
            }
        }
    }

    // Draw wet patches and water trucks (Water Truck mode): dark grey wet patches,
    // blue water trucks, dark grey while paused
    if game.mode == crate::game::GameMode::WaterTruck {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.water_truck_wet_patches {
            if is_visible(p.x, p.y) && !game.water_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.water_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.water_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "G")?;
            }
        }
    }

    // Draw fuel slicks and fuel tankers (Fuel Tanker mode): dark red fuel slicks,
    // red fuel tankers, dark grey while paused
    if game.mode == crate::game::GameMode::FuelTanker {
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for p in &game.fuel_tanker_fuel_slicks {
            if is_visible(p.x, p.y) && !game.fuel_tankers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "%")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.fuel_tanker_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Red
        }))?;
        for p in &game.fuel_tankers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "F")?;
            }
        }
    }

    // Draw sludge puddles and vacuum trucks (Vacuum Truck mode): dark magenta sludge puddles,
    // red vacuum trucks, dark grey while paused
    if game.mode == crate::game::GameMode::VacuumTruck {
        stdout.queue(SetForegroundColor(Color::DarkMagenta))?;
        for p in &game.vacuum_truck_sludge_puddles {
            if is_visible(p.x, p.y) && !game.vacuum_trucks.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.vacuum_truck_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Magenta
        }))?;
        for p in &game.vacuum_trucks {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "V")?;
            }
        }
    }

    // Draw concrete piles and concrete pumps (Concrete Pump mode): dark grey concrete piles,
    // white concrete pumps, dark grey while paused
    if game.mode == crate::game::GameMode::ConcretePump {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.concrete_pump_piles {
            if is_visible(p.x, p.y) && !game.concrete_pumps.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ":")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.concrete_pump_paused > 0 {
            Color::DarkGrey
        } else {
            Color::White
        }))?;
        for p in &game.concrete_pumps {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "P")?;
            }
        }
    }

    // Draw driven stakes and pile drivers (Pile Driver mode): dark red driven stakes,
    // dark yellow pile drivers, dark grey while paused
    if game.mode == crate::game::GameMode::PileDriver {
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for p in &game.pile_driver_stakes {
            if is_visible(p.x, p.y) && !game.pile_drivers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "|")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.pile_driver_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkYellow
        }))?;
        for p in &game.pile_drivers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "D")?;
            }
        }
    }

    // Draw open trenches and trenchers (Trencher mode): dark grey open trenches,
    // dark cyan trenchers, dark grey while paused
    if game.mode == crate::game::GameMode::Trencher {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.trencher_trenches {
            if is_visible(p.x, p.y) && !game.trenchers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "=")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.trencher_paused > 0 {
            Color::DarkGrey
        } else {
            Color::DarkCyan
        }))?;
        for p in &game.trenchers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "T")?;
            }
        }
    }

    // Draw scraped strips and scrapers (Scraper mode): dark yellow scraped strips,
    // green scrapers, dark grey while paused
    if game.mode == crate::game::GameMode::Scraper {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.scraper_strips {
            if is_visible(p.x, p.y) && !game.scrapers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "-")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.scraper_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Green
        }))?;
        for p in &game.scrapers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "S")?;
            }
        }
    }

    // Draw pallet stacks and telehandlers (Telehandler mode): dark red pallet stacks,
    // cyan telehandlers, dark grey while paused
    if game.mode == crate::game::GameMode::Telehandler {
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for p in &game.telehandler_pallets {
            if is_visible(p.x, p.y) && !game.telehandlers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "#")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.telehandler_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.telehandlers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "H")?;
            }
        }
    }

    // Draw toolboxes and scissor lifts (Scissor Lift mode): dark yellow toolboxes,
    // cyan scissor lifts, dark grey while paused
    if game.mode == crate::game::GameMode::ScissorLift {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.scissor_lift_toolboxes {
            if is_visible(p.x, p.y) && !game.scissor_lifts.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "t")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.scissor_lift_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Magenta
        }))?;
        for p in &game.scissor_lifts {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "X")?;
            }
        }
    }

    // Draw harness kits and boom lifts (Boom Lift mode): dark green harness kits,
    // cyan boom lifts, dark grey while paused
    if game.mode == crate::game::GameMode::BoomLift {
        stdout.queue(SetForegroundColor(Color::DarkGreen))?;
        for p in &game.boom_lift_harness_kits {
            if is_visible(p.x, p.y) && !game.boom_lifts.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "h")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.boom_lift_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.boom_lifts {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "L")?;
            }
        }
    }

    // Draw hose coils and sewer jetters (Sewer Jetter mode): dark cyan hose coils,
    // green sewer lifts, dark grey while paused
    if game.mode == crate::game::GameMode::SewerJetter {
        stdout.queue(SetForegroundColor(Color::DarkCyan))?;
        for p in &game.sewer_jetter_hose_coils {
            if is_visible(p.x, p.y) && !game.sewer_jetters.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "o")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.sewer_jetter_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Green
        }))?;
        for p in &game.sewer_jetters {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "J")?;
            }
        }
    }

    // Draw mud pits and directional drills (Directional Drill mode): dark yellow mud pits,
    // blue directional drills, dark grey while paused
    if game.mode == crate::game::GameMode::DirectionalDrill {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.directional_drill_mud_pits {
            if is_visible(p.x, p.y) && !game.directional_drills.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "m")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.directional_drill_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Blue
        }))?;
        for p in &game.directional_drills {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "D")?;
            }
        }
    }

    // Draw slurry pits and hydro excavators (Hydro Excavator mode): dark blue slurry pits,
    // cyan hydro excavators, dark grey while paused
    if game.mode == crate::game::GameMode::HydroExcavator {
        stdout.queue(SetForegroundColor(Color::DarkBlue))?;
        for p in &game.hydro_excavator_slurry_pits {
            if is_visible(p.x, p.y) && !game.hydro_excavators.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "s")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.hydro_excavator_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.hydro_excavators {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "W")?;
            }
        }
    }

    // Draw milled strips and cold planers (Cold Planer mode): dark yellow milled strips,
    // magenta cold planers, dark grey while paused
    if game.mode == crate::game::GameMode::ColdPlaner {
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in &game.cold_planer_milled_strips {
            if is_visible(p.x, p.y) && !game.cold_planers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "m")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.cold_planer_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Magenta
        }))?;
        for p in &game.cold_planers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "P")?;
            }
        }
    }

    // Draw curb sections and slipform pavers (Slipform Paver mode): dark grey curb sections,
    // red slipform pavers, dark grey while paused
    if game.mode == crate::game::GameMode::SlipformPaver {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.slipform_paver_curb_sections {
            if is_visible(p.x, p.y) && !game.slipform_pavers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "c")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.slipform_paver_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Red
        }))?;
        for p in &game.slipform_pavers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "F")?;
            }
        }
    }

    // Draw paint stripes and line stripers (Line Striper mode): white paint stripes,
    // yellow line stripers, dark grey while paused
    if game.mode == crate::game::GameMode::LineStriper {
        stdout.queue(SetForegroundColor(Color::White))?;
        for p in &game.line_striper_paint_stripes {
            if is_visible(p.x, p.y) && !game.line_stripers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "=")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.line_striper_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Yellow
        }))?;
        for p in &game.line_stripers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "Y")?;
            }
        }
    }

    // Draw rail sections and guardrail installers (Guardrail Installer mode): slate rail sections,
    // green guardrail installers, dark grey while paused
    if game.mode == crate::game::GameMode::GuardrailInstaller {
        stdout.queue(SetForegroundColor(Color::Grey))?;
        for p in &game.guardrail_installer_rail_sections {
            if is_visible(p.x, p.y) && !game.guardrail_installers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "]")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.guardrail_installer_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Green
        }))?;
        for p in &game.guardrail_installers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "G")?;
            }
        }
    }

    // Draw asphalt patches and pothole patchers (Pothole Patcher mode): dark grey asphalt patches,
    // orange pothole patchers, dark grey while paused
    if game.mode == crate::game::GameMode::PotholePatcher {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.pothole_patcher_asphalt_patches {
            if is_visible(p.x, p.y) && !game.pothole_patchers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "#")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.pothole_patcher_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Rgb { r: 255, g: 140, b: 0 }
        }))?;
        for p in &game.pothole_patchers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "P")?;
            }
        }
    }

    // Draw sealant strips and crack sealers (Crack Sealer mode): black sealant strips,
    // cyan crack sealers, dark grey while paused
    if game.mode == crate::game::GameMode::CrackSealer {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.crack_sealer_sealant_strips {
            if is_visible(p.x, p.y) && !game.crack_sealers.contains(p) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(if game.crack_sealer_paused > 0 {
            Color::DarkGrey
        } else {
            Color::Cyan
        }))?;
        for p in &game.crack_sealers {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "C")?;
            }
        }
    }

    // Draw pressure plates and their telegraphed cross strikes (Pressure Plates mode)
    if game.mode == crate::game::GameMode::PressurePlates {
        stdout.queue(SetForegroundColor(Color::Red))?;
        for plate in game.armed_plates.keys() {
            for x in 0..game.width {
                if x.abs_diff(plate.x) == 1 {
                    continue; // the plate's own neighborhood is never struck
                }
                if is_visible(x, plate.y) {
                    stdout.queue(cursor::MoveTo(x, plate.y))?;
                    write!(stdout, "-")?;
                }
            }
            for y in 0..game.height {
                if y.abs_diff(plate.y) == 1 {
                    continue; // the plate's own neighborhood is never struck
                }
                if is_visible(plate.x, y) {
                    stdout.queue(cursor::MoveTo(plate.x, y))?;
                    write!(stdout, "|")?;
                }
            }
        }
        for plate in &game.plate_tiles {
            if is_visible(plate.x, plate.y) {
                stdout.queue(cursor::MoveTo(plate.x, plate.y))?;
                if game.armed_plates.contains_key(plate) {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "!")?;
                } else {
                    stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                    write!(stdout, "=")?;
                }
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
                    if dist != *radius && dist != radius.saturating_add(1) {
                        continue;
                    }
                    if !is_visible(px, py) {
                        continue;
                    }
                    stdout.queue(cursor::MoveTo(px, py))?;
                    if dist == *radius {
                        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                        write!(stdout, "o")?;
                    } else {
                        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                        write!(stdout, ".")?;
                    }
                }
            }
        }
        if let Some(epi) = game.shock_epicenter
            && is_visible(epi.x, epi.y)
        {
            stdout.queue(cursor::MoveTo(epi.x, epi.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "*")?;
        }
    }

    // Draw the moat and bridges (Moat mode)
    if game.mode == crate::game::GameMode::Moat {
        stdout.queue(SetForegroundColor(Color::Blue))?;
        for cell in &game.moat_cells {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "~")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for cell in &game.moat_bridges {
            if is_visible(cell.x, cell.y) {
                stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
                write!(stdout, "=")?;
            }
        }
    }

    // Draw the Hourglass walls and the telegraphed next ring (Hourglass mode)
    if game.mode == crate::game::GameMode::Hourglass {
        stdout.queue(SetForegroundColor(Color::DarkRed))?;
        for p in &game.hourglass_walls {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "\u{2588}")?;
            }
        }
        stdout.queue(SetForegroundColor(Color::DarkYellow))?;
        for p in game.hourglass_warning_cells() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, ".")?;
            }
        }
    }

    // Draw the creeping permafrost front (Permafrost mode)
    if game.mode == crate::game::GameMode::Permafrost {
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        for frost in &game.frost_tiles {
            if is_visible(frost.x, frost.y) {
                stdout.queue(cursor::MoveTo(frost.x, frost.y))?;
                write!(stdout, "#")?;
            }
        }
    }

    // Draw booby traps (Booby Traps mode): yellow '%' unarmed, red countdown digit armed
    if game.mode == crate::game::GameMode::BoobyTrap {
        for p in &game.booby_tiles {
            if is_visible(p.x, p.y) {
                let (c, color) = if let Some(&v) = game.booby_armed.get(p) {
                    (char::from_digit(v.min(9), 10).unwrap_or('!'), Color::Red)
                } else {
                    ('%', Color::Yellow)
                };
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(color))?;
                write!(stdout, "{c}")?;
            }
        }
    }

    // Draw the tumbleweeds (Tumbleweed mode)
    if game.mode == crate::game::GameMode::Tumbleweed {
        for p in game.tumbleweeds.keys() {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                write!(stdout, "&")?;
            }
        }
    }

    // Draw the hornet nest and hornets (Hornet Nest mode)
    if game.mode == crate::game::GameMode::HornetNest {
        if let Some(h) = game.hornet_hive
            && is_visible(h.x, h.y)
        {
            stdout.queue(cursor::MoveTo(h.x, h.y))?;
            stdout.queue(SetForegroundColor(Color::Red))?;
            write!(stdout, "H")?;
        }
        for p in &game.hornets {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "h")?;
            }
        }
    }

    // Draw the siren perch (Siren Song mode)
    if game.mode == crate::game::GameMode::Siren
        && let Some(s) = game.siren
        && is_visible(s.x, s.y)
    {
        stdout.queue(cursor::MoveTo(s.x, s.y))?;
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        write!(stdout, "S")?;
    }

    // Draw the spider and its webs (Spider Web mode)
    if game.mode == crate::game::GameMode::SpiderWeb {
        if let Some(sp) = game.spider
            && is_visible(sp.x, sp.y)
        {
            stdout.queue(cursor::MoveTo(sp.x, sp.y))?;
            stdout.queue(SetForegroundColor(Color::Magenta))?;
            write!(stdout, "S")?;
        }
        for p in &game.web_tiles {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                write!(stdout, "\"")?;
            }
        }
    }

    // Draw the rat nest and rats (Rat Nest mode)
    if game.mode == crate::game::GameMode::RatNest {
        if let Some(n) = game.rat_nest
            && is_visible(n.x, n.y)
        {
            stdout.queue(cursor::MoveTo(n.x, n.y))?;
            stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            write!(stdout, "N")?;
        }
        for p in &game.rats {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                write!(stdout, "r")?;
            }
        }
    }

    // Draw the locust swarm (Locust Swarm mode)
    if game.mode == crate::game::GameMode::LocustSwarm {
        for p in &game.locusts {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Green))?;
                write!(stdout, "l")?;
            }
        }
    }

    // Draw the overgrown vines and telegraphed sprouts (Greenhouse mode)
    if game.mode == crate::game::GameMode::Greenhouse {
        for p in &game.vine_sprouts {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                write!(stdout, "~")?;
            }
        }
        for p in &game.vine_cells {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Green))?;
                write!(stdout, "#")?;
            }
        }
    }

    // Draw conveyor belts (Conveyor mode)
    if game.mode == crate::game::GameMode::Conveyor {
        for (p, dir) in &game.belt_tiles {
            if is_visible(p.x, p.y) {
                let c = match dir {
                    Direction::Up => '^',
                    Direction::Down => 'v',
                    Direction::Left => '<',
                    Direction::Right => '>',
                };
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "{c}")?;
            }
        }
    }

    // Draw Portals
    if let Some((p1, p2)) = game.portals {
        if is_visible(p1.x, p1.y) {
            stdout.queue(cursor::MoveTo(p1.x, p1.y))?;
            stdout.queue(SetForegroundColor(Color::Cyan))?;
            write!(stdout, "O")?;
        }

        if is_visible(p2.x, p2.y) {
            stdout.queue(cursor::MoveTo(p2.x, p2.y))?;
            stdout.queue(SetForegroundColor(Color::Magenta))?;
            write!(stdout, "O")?;
        }
    }

    // Draw the telegraphed relocation targets (Warp mode)
    if game.mode == crate::game::GameMode::Warp
        && let Some((t1, t2)) = game.warp_targets
    {
        for (t, col) in [(t1, Color::Blue), (t2, Color::DarkMagenta)] {
            if is_visible(t.x, t.y) {
                stdout.queue(cursor::MoveTo(t.x, t.y))?;
                stdout.queue(SetForegroundColor(col))?;
                write!(stdout, "o")?;
            }
        }
    }

    // Draw Decoy
    if let Some((decoy_pos, _)) = game.decoy
        && is_visible(decoy_pos.x, decoy_pos.y)
    {
        stdout.queue(cursor::MoveTo(decoy_pos.x, decoy_pos.y))?;
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        write!(stdout, "D")?;
    }

    // Draw Meteors
    for meteor in &game.meteors {
        if is_visible(meteor.position.x, meteor.position.y) {
            stdout.queue(cursor::MoveTo(meteor.position.x, meteor.position.y))?;
            stdout.queue(SetForegroundColor(Color::DarkYellow))?;
            write!(stdout, "*")?;
        }
    }

    // Draw Comet heads (Comet mode): a bright yellow head over its red burning trail
    for comet in &game.comets {
        if is_visible(comet.position.x, comet.position.y) {
            stdout.queue(cursor::MoveTo(comet.position.x, comet.position.y))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "*")?;
        }
    }

    // Draw Goblin
    if game.goblin.is_some_and(|goblin| is_visible(goblin.position.x, goblin.position.y)) {
        let goblin = game.goblin.unwrap();
        stdout.queue(cursor::MoveTo(goblin.position.x, goblin.position.y))?;
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        write!(stdout, "G")?;
    }

    // Boss intent (see boss_scent.rs): the gaze line while
    // tracking, truncated at the cover that breaks it while
    // the trail is being lost, dashed for spectral kinds;
    // while searching, the last-seen marker, sweep ring, and
    // the cell being swept next. Same model as web/screenshot.
    for boss in &game.bosses {
        let intent = game.boss_intent(boss);
        use crate::game::BossIntentKind as Intent;
        let (glyph, color) = match intent.kind {
            Intent::Tracking => ('\u{b7}', Color::DarkRed),
            Intent::LosingTrail => ('\u{2cc}', Color::DarkYellow),
            Intent::Spectral => ('\u{b7}', Color::DarkGrey),
            Intent::Searching => ('o', Color::DarkYellow),
        };
        for (i, cell) in intent.gaze.iter().enumerate() {
            if intent.kind == Intent::Spectral && i % 2 == 1 {
                continue;
            }
            if !is_visible(cell.x, cell.y)
                || game.snake.body_map.contains_key(cell)
            {
                continue;
            }
            stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
            stdout.queue(SetForegroundColor(color))?;
            write!(stdout, "{glyph}")?;
        }
        for cell in &intent.sweep {
            if !is_visible(cell.x, cell.y)
                || game.snake.body_map.contains_key(cell)
            {
                continue;
            }
            let is_target = intent.sweep_target == Some(*cell);
            stdout.queue(cursor::MoveTo(cell.x, cell.y))?;
            stdout.queue(SetForegroundColor(if is_target {
                Color::Yellow
            } else {
                Color::DarkYellow
            }))?;
            write!(stdout, "{}", if is_target { '\u{25ce}' } else { 'o' })?;
        }
        if let Some(last) = intent.last_seen {
            if intent.kind == Intent::Searching
                && is_visible(last.x, last.y)
                && !game.snake.body_map.contains_key(&last)
            {
                stdout.queue(cursor::MoveTo(last.x, last.y))?;
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "?")?;
            }
        }
    }

    // Draw Bosses
    for boss in &game.bosses {
        let is_assassin_hidden = boss.kind == crate::game::BossType::Assassin && {
            let dist_x = i32::from(game.snake.head().x).abs_diff(i32::from(boss.position.x));
            let dist_y = i32::from(game.snake.head().y).abs_diff(i32::from(boss.position.y));
            dist_x + dist_y > 5
        };

        if is_visible(boss.position.x, boss.position.y) && !is_assassin_hidden {
            stdout.queue(cursor::MoveTo(boss.position.x, boss.position.y))?;
            match boss.kind {
                crate::game::BossType::Shooter => {
                    stdout.queue(SetForegroundColor(Color::Magenta))?;
                    write!(stdout, "B")?;
                },
                crate::game::BossType::Charger => {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "C")?;
                },
                crate::game::BossType::Spawner => {
                    stdout.queue(SetForegroundColor(Color::DarkGreen))?;
                    write!(stdout, "S")?;
                },
                crate::game::BossType::Teleporter => {
                    stdout.queue(SetForegroundColor(Color::Cyan))?;
                    write!(stdout, "T")?;
                },
                crate::game::BossType::Splitter => {
                    stdout.queue(SetForegroundColor(Color::Yellow))?;
                    write!(stdout, "P")?;
                },
                crate::game::BossType::Trapper => {
                    stdout.queue(SetForegroundColor(Color::DarkGreen))?;
                    write!(stdout, "W")?;
                },
                crate::game::BossType::Necromancer => {
                    stdout.queue(SetForegroundColor(Color::DarkMagenta))?;
                    write!(stdout, "N")?;
                },
                crate::game::BossType::ShadowClone => {
                    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                    write!(stdout, "X")?;
                },
                crate::game::BossType::Puffer => {
                    stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                    write!(stdout, "P")?;
                },
                crate::game::BossType::Juggernaut => {
                    stdout.queue(SetForegroundColor(Color::DarkRed))?;
                    write!(stdout, "J")?;
                },
                crate::game::BossType::Mimic => {
                    let target_pos = if let Some((decoy_pos, _)) = game.decoy {
                        decoy_pos
                    } else {
                        game.snake.head()
                    };
                    let dist_x = i32::from(target_pos.x).abs_diff(i32::from(boss.position.x));
                    let dist_y = i32::from(target_pos.y).abs_diff(i32::from(boss.position.y));
                    if dist_x <= 3 && dist_y <= 3 {
                        stdout.queue(SetForegroundColor(Color::DarkRed))?;
                        write!(stdout, "M")?;
                    } else {
                        stdout.queue(SetForegroundColor(Color::Yellow))?;
                        write!(stdout, "★")?;
                    }
                },
                crate::game::BossType::Dragon => {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "D")?;
                },
                crate::game::BossType::Mage | crate::game::BossType::Mecha => {
                    stdout.queue(SetForegroundColor(Color::Cyan))?;
                    write!(stdout, "M")?;
                },
                crate::game::BossType::Gorgon => {
                    stdout.queue(SetForegroundColor(Color::Green))?;
                    write!(stdout, "G")?;
                },
                crate::game::BossType::VampireLord => {
                    stdout.queue(SetForegroundColor(Color::Red))?;
                    write!(stdout, "V")?;
                },
                crate::game::BossType::Kraken => {
                    stdout.queue(SetForegroundColor(Color::DarkBlue))?;
                    write!(stdout, "K")?;
                },
                crate::game::BossType::Phantom => {
                    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                    write!(stdout, "P")?;
                },
                crate::game::BossType::Alchemist => {
                    stdout.queue(SetForegroundColor(Color::DarkGreen))?;
                    write!(stdout, "A")?;
                },
                crate::game::BossType::Engineer => {
                    stdout.queue(SetForegroundColor(Color::DarkYellow))?;
                    write!(stdout, "E")?;
                },
                crate::game::BossType::Assassin => {
                    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                    write!(stdout, "A")?;
                },
                crate::game::BossType::TimeWeaver => {
                    stdout.queue(SetForegroundColor(Color::Magenta))?;
                    write!(stdout, "W")?;
                },
                crate::game::BossType::Illusionist => {
                    stdout.queue(SetForegroundColor(Color::Cyan))?;
                    write!(stdout, "I")?;
                },
                crate::game::BossType::IllusionClone => {
                    stdout.queue(SetForegroundColor(Color::Cyan))?;
                    write!(stdout, "i")?;
                },
                crate::game::BossType::Wormhole => {
                    stdout.queue(SetForegroundColor(Color::DarkBlue))?;
                    write!(stdout, "O")?;
                },
                crate::game::BossType::Glitch => {
                    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
                    write!(stdout, "G")?;
                },
                crate::game::BossType::Leviathan => {
                    stdout.queue(SetForegroundColor(Color::DarkCyan))?;
                    write!(stdout, "L")?;
                },
                crate::game::BossType::Behemoth => {
                    stdout.queue(SetForegroundColor(Color::DarkRed))?;
                    write!(stdout, "B")?;
                },
            }
        }
    }

    // Draw merchant
    if let Some(merchant_p) = game.merchant
        && is_visible(merchant_p.x, merchant_p.y)
    {
        stdout.queue(cursor::MoveTo(merchant_p.x, merchant_p.y))?;
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        write!(stdout, "$")?;
    }

    // Draw flags for Capture The Flag mode
    if game.mode == crate::game::GameMode::CaptureTheFlag {
        if let Some(p1_flag) = game.p1_flag
            && is_visible(p1_flag.x, p1_flag.y)
        {
            stdout.queue(cursor::MoveTo(p1_flag.x, p1_flag.y))?;
            stdout.queue(SetForegroundColor(Color::Cyan))?;
            write!(stdout, "F")?;
        }
        if let Some(p2_flag) = game.p2_flag
            && is_visible(p2_flag.x, p2_flag.y)
        {
            stdout.queue(cursor::MoveTo(p2_flag.x, p2_flag.y))?;
            stdout.queue(SetForegroundColor(Color::Red))?;
            write!(stdout, "F")?;
        }
    }

    // Draw King of the Hill zone
    if game.mode == crate::game::GameMode::KingOfTheHill
        && let Some(koth_pos) = game.koth_zone
    {
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        for y in koth_pos.y.saturating_sub(1)..=koth_pos.y.saturating_add(1) {
            for x in koth_pos.x.saturating_sub(1)..=koth_pos.x.saturating_add(1) {
                if is_visible(x, y) {
                    stdout.queue(cursor::MoveTo(x, y))?;
                    write!(stdout, "▒")?;
                }
            }
        }
    }

    // Draw bonus food
    if let Some((bonus_p, _)) = game.bonus_food
        && is_visible(bonus_p.x, bonus_p.y)
    {
        stdout.queue(cursor::MoveTo(bonus_p.x, bonus_p.y))?;
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        write!(stdout, "★")?;
    }

    // Draw poison food
    if let Some((poison_p, _)) = game.poison_food
        && is_visible(poison_p.x, poison_p.y)
    {
        stdout.queue(cursor::MoveTo(poison_p.x, poison_p.y))?;
        stdout.queue(SetForegroundColor(
            game.stats
                .accessibility
                .vision
                .adapt_rgb(crate::render::legacy_rgb(crate::color::Color::DarkMagenta))
                .to_terminal(),
        ))?;
        write!(stdout, "{}", game.stats.accessibility.poison_glyph())?;
    }

    if let Some(power_up) = &game.power_up
        && power_up.activation_time.is_none()
        && is_visible(power_up.location.x, power_up.location.y)
    {
        stdout.queue(cursor::MoveTo(power_up.location.x, power_up.location.y))?;
        match power_up.p_type {
            crate::game::PowerUpType::ExtraLife => {
                stdout.queue(SetForegroundColor(Color::Magenta))?;
                write!(stdout, "♥")?;
            },
            crate::game::PowerUpType::PassThroughWalls => {
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                write!(stdout, "W")?;
            },
            crate::game::PowerUpType::Shrink => {
                stdout.queue(SetForegroundColor(Color::Cyan))?;
                write!(stdout, "S")?;
            },
            crate::game::PowerUpType::ClearObstacles => {
                stdout.queue(SetForegroundColor(Color::Red))?;
                write!(stdout, "B")?;
            },
            crate::game::PowerUpType::ScoreMultiplier => {
                stdout.queue(SetForegroundColor(Color::Green))?;
                write!(stdout, "$")?;
            },
            crate::game::PowerUpType::Teleport => {
                stdout.queue(SetForegroundColor(Color::Blue))?;
                write!(stdout, "T")?;
            },
            crate::game::PowerUpType::Reverse => {
                stdout.queue(SetForegroundColor(Color::White))?;
                write!(stdout, "R")?;
            },
            crate::game::PowerUpType::Emp => {
                stdout.queue(SetForegroundColor(Color::Cyan))?;
                write!(stdout, "E")?;
            },
            crate::game::PowerUpType::Invisibility => {
                stdout.queue(SetForegroundColor(Color::White))?;
                write!(stdout, "I")?;
            },
            _ => {
                stdout.queue(SetForegroundColor(Color::Cyan))?;
                write!(stdout, "P")?;
            },
        }
    }

    // Draw companion
    if let Some(comp) = &game.companion
        && is_visible(comp.position.x, comp.position.y)
    {
        stdout.queue(cursor::MoveTo(comp.position.x, comp.position.y))?;
        let (color, symbol) = match comp.kind {
            crate::game::CompanionType::Collector => (Color::Yellow, 'C'),
            crate::game::CompanionType::Fighter => (Color::Red, 'F'),
            crate::game::CompanionType::Healer => (Color::Green, 'H'),
            crate::game::CompanionType::Sniper => (Color::Blue, 'S'),
        };
        stdout.queue(SetForegroundColor(color))?;
        write!(stdout, "{symbol}")?;
    }

    // Draw the ghost rival: a spectral snake replaying your best
    // run, density glyphs fading toward the tail, under the real
    // snake so it never hides the player.
    {
        let ghost_body = game.ghost.ghost_body();
        let ghost_len = ghost_body.len();
        for (i, part) in ghost_body.iter().enumerate().rev() {
            if is_visible(part.x, part.y) {
                stdout.queue(cursor::MoveTo(part.x, part.y))?;
                if i == 0 {
                    stdout.queue(SetForegroundColor(Color::Cyan))?;
                    write!(stdout, "O")?;
                } else {
                    let (color, glyph) = if i * 3 < ghost_len {
                        (Color::DarkCyan, '\u{2593}')
                    } else if i * 3 < ghost_len * 2 {
                        (Color::DarkCyan, '\u{2592}')
                    } else {
                        (Color::DarkGrey, '\u{2591}')
                    };
                    stdout.queue(SetForegroundColor(color))?;
                    write!(stdout, "{glyph}")?;
                }
            }
        }
    }

    // Draw live rivals under the player: directional head, name-
    // initial body glyphs in the rival's truecolor, fading tail-ward
    // so length and identity read at a glance.
    for rival in game.rivals.rivals.iter().filter(|r| r.alive) {
        let (r, g, b) = rival.personality.rgb();
        let base = scene.vision.adapt_rgb(crate::render::Rgb::new(r, g, b));
        let len = rival.body.len().max(1);
        for (i, part) in rival.body.iter().enumerate().rev() {
            if is_visible(part.x, part.y) {
                stdout.queue(cursor::MoveTo(part.x, part.y))?;
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Segment ratio does not need exact precision"
                )]
                let fade = 0.55f32.mul_add(-(i as f32 / len as f32), 1.0);
                stdout.queue(SetForegroundColor(base.scale(fade).to_terminal()))?;
                if i == 0 {
                    let head_char = match rival.direction {
                        Direction::Up => '^',
                        Direction::Down => 'v',
                        Direction::Left => '<',
                        Direction::Right => '>',
                    };
                    write!(stdout, "{head_char}")?;
                } else {
                    write!(stdout, "{}", rival.personality.glyph())?;
                }
            }
        }
    }

    // Draw snake as a head-to-tail gradient. Digestion boluses
    // (see digestion.rs) swell their segment: kind glyph and
    // color, brighter in gut view, so a meal is visible on the
    // body that ate it. Plain skins draw as a connected serpent
    // (see serpent.rs): joined body glyphs whose line weight is
    // the posture, scale-band shading, a posture head glyph, and
    // a tongue flick on the cell ahead; purchased emoji/symbol
    // skins keep their per-segment identity glyph.
    let snake_len = game.snake.body.len();
    let serpent_body = crate::game::serpent_skin(game.skin);
    let (tint_r, tint_g, tint_b) = game.serpent.posture.tint();
    for (i, part) in game.snake.body.iter().enumerate() {
        if is_visible(part.x, part.y) {
            stdout.queue(cursor::MoveTo(part.x, part.y))?;
            let bolus = if i == 0 {
                None
            } else {
                game.digestion.bolus_at_segment(i, snake_len)
            };
            if let Some(bolus) = bolus {
                let (r, g, b) = bolus.kind.color();
                let intensity = if game.digestion.gut_view {
                    1.0
                } else {
                    0.55 + 0.45 * bolus.swell()
                };
                stdout.queue(SetForegroundColor(
                    crate::render::Rgb::new(r, g, b)
                        .scale(intensity)
                        .to_terminal(),
                ))?;
                write!(stdout, "{}", bolus.kind.glyph())?;
                continue;
            }
            let shade = game.serpent.segment_shade(i);
            stdout.queue(SetForegroundColor(
                scene
                    .snake_rgb(i, snake_len)
                    .tint_scale(tint_r * shade, tint_g * shade, tint_b * shade)
                    .to_terminal(),
            ))?;
            if i == 0 {
                // Head: the posture glyph (serpent skins) or the
                // classic direction chevron.
                let head_char = if serpent_body {
                    game.serpent.posture.head_glyph(game.snake.direction)
                } else {
                    match game.snake.direction {
                        Direction::Up => '^',
                        Direction::Down => 'v',
                        Direction::Left => '<',
                        Direction::Right => '>',
                    }
                };
                write!(stdout, "{head_char}")?;
            } else if game.coilcraft.phase_active() {
                // Phasing body: hollow, passing through the world.
                write!(stdout, "\u{25cc}")?;
            } else if game.coilcraft.guard_active() && i % 2 == 0 {
                // Armoured coil: ringed segments while the guard holds.
                write!(stdout, "\u{25ce}")?;
            } else if serpent_body {
                // Connected serpent body: joins from neighbours,
                // line weight from posture, tapered tail, and a
                // cycling rattle glyph when the tail warns.
                write!(stdout, "{}", game.serpent.body_glyph(&game.snake.body, i))?;
            } else {
                // Body
                write!(stdout, "{}", game.skin)?;
            }
        }
    }

    // Tongue flick (see serpent.rs): drawn on the cell ahead of
    // the head when it is inside the board and not the body
    // itself — tasting the air, the food, or the trap.
    if serpent_body && game.serpent.tongue_out() {
        let head = game.snake.head();
        let (dx, dy): (i32, i32) = match game.snake.direction {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let tx = i32::from(head.x) + dx;
        let ty = i32::from(head.y) + dy;
        if tx > 0
            && ty > 0
            && tx < i32::from(game.width) - 1
            && ty < i32::from(game.height) - 1
        {
            #[expect(
                clippy::cast_sign_loss,
                clippy::cast_possible_truncation,
                reason = "tongue cell bounds-checked inside the board"
            )]
            let tongue_cell = Point {
                x: tx as u16,
                y: ty as u16,
            };
            if is_visible(tongue_cell.x, tongue_cell.y)
                && !game.snake.body_map.contains_key(&tongue_cell)
            {
                stdout.queue(cursor::MoveTo(tongue_cell.x, tongue_cell.y))?;
                stdout.queue(SetForegroundColor(
                    crate::render::Rgb::new(235, 70, 90).to_terminal(),
                ))?;
                write!(
                    stdout,
                    "{}",
                    crate::game::tongue_glyph(game.snake.direction)
                )?;
            }
        }
    }

    // Draw autopilot paths
    if game.auto_pilot
        || game.mode == crate::game::GameMode::BotVsBot
        || game.mode == crate::game::GameMode::Tournament
        || game.used_bot_this_session
    {
        stdout.queue(SetForegroundColor(Color::DarkGrey))?;
        for p in &game.autopilot_path {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "·")?;
            }
        }
    }

    if game.mode == crate::game::GameMode::PlayerVsBot
        || game.mode == crate::game::GameMode::BotVsBot
        || game.mode == crate::game::GameMode::Tournament
    {
        stdout.queue(SetForegroundColor(Color::DarkMagenta))?;
        for p in &game.p2_autopilot_path {
            if is_visible(p.x, p.y) {
                stdout.queue(cursor::MoveTo(p.x, p.y))?;
                write!(stdout, "·")?;
            }
        }
    }

    // Draw bots and their paths
    if game.mode == crate::game::GameMode::MassiveMultiplayer {
        for (i, bot) in game.bots.iter().enumerate() {
            stdout.queue(SetForegroundColor(Color::DarkGrey))?;
            for p in &game.bots_autopilot_paths[i] {
                if is_visible(p.x, p.y) {
                    stdout.queue(cursor::MoveTo(p.x, p.y))?;
                    write!(stdout, "·")?;
                }
            }

            stdout.queue(SetForegroundColor(Color::Cyan))?;
            for (j, part) in bot.body.iter().enumerate() {
                if is_visible(part.x, part.y) {
                    stdout.queue(cursor::MoveTo(part.x, part.y))?;
                    if j == 0 {
                        let head_char = match bot.direction {
                            crate::snake::Direction::Up => '^',
                            crate::snake::Direction::Down => 'v',
                            crate::snake::Direction::Left => '<',
                            crate::snake::Direction::Right => '>',
                        };
                        write!(stdout, "{head_char}")?;
                    } else {
                        write!(stdout, "B")?;
                    }
                }
            }
        }
    }

    // Draw player2
    if let Some(p2) = &game.player2 {
        stdout.queue(SetForegroundColor(Color::Blue))?;
        for (i, part) in p2.body.iter().enumerate() {
            if is_visible(part.x, part.y) {
                stdout.queue(cursor::MoveTo(part.x, part.y))?;
                if i == 0 {
                    // Head
                    let head_char = match p2.direction {
                        Direction::Up => '^',
                        Direction::Down => 'v',
                        Direction::Left => '<',
                        Direction::Right => '>',
                    };
                    write!(stdout, "{head_char}")?;
                } else if serpent_body {
                    // Player 2 is a serpent too, in a neutral
                    // cruise coil (posture is the player's).
                    write!(
                        stdout,
                        "{}",
                        crate::game::connected_glyph(
                            &p2.body,
                            i,
                            crate::game::Posture::Cruise,
                        )
                    )?;
                } else {
                    // Body
                    write!(stdout, "{}", game.skin)?;
                }
            }
        }
    }

    Ok(())
}

#[expect(clippy::too_many_lines, reason = "Status rendering naturally has many elements")]
fn draw_base_status<W: Write>(
    game: &Game,
    stdout: &mut W,
    bot_str: &str,
    combo_str: &str,
) -> io::Result<()> {
    if game.mode == crate::game::GameMode::CaptureTheFlag
        || game.mode == crate::game::GameMode::KingOfTheHill
    {
        write!(
            stdout,
            "P1 Score: {} | P2 Score: {} | Mana: {}/{} | {:?}{}{}",
            game.p1_score,
            game.p2_score,
            game.mana,
            game.max_mana,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    } else if game.mode == crate::game::GameMode::DungeonCrawler {
        let room_status = game.dungeon_grid.get(&game.current_room_coords).map_or("", |room| {
            if room.cleared {
                "(Cleared)"
            } else {
                "(Uncleared)"
            }
        });
        write!(
            stdout,
            "Score: {} | Lives: {} | Room: {},{} {} | Lvl: {} | XP: {}/{} | {:?}{}{}",
            game.score,
            game.lives,
            game.current_room_coords.0,
            game.current_room_coords.1,
            room_status,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    } else if game.mode == crate::game::GameMode::Campaign {
        write!(
            stdout,
            "Score: {} | High: {} | Lives: {} | Mana: {}/{} | Lvl: {} | XP: {}/{} | Campaign Lvl: {} | {:?}{}{}",
            game.score,
            game.high_score,
            game.lives,
            game.mana,
            game.max_mana,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            game.campaign_level,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    } else if game.mode == crate::game::GameMode::BattleRoyale {
        let max_margin = (game.width.min(game.height) / 2).saturating_sub(2);
        let shrink_str = if game.safe_zone_margin < max_margin {
            let shrink_in = 100u64.saturating_sub(game.sim_tick.saturating_sub(game.last_shrink_tick)) / 10;
            format!(" | Shrink in: {shrink_in}s")
        } else {
            " | MAX SHRINK".to_string()
        };
        write!(
            stdout,
            "Score: {} | High: {} | Lives: {} | Mana: {}/{} | Lvl: {} | XP: {}/{} | {:?}{}{}{}",
            game.score,
            game.high_score,
            game.lives,
            game.mana,
            game.max_mana,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            game.difficulty,
            bot_str,
            shrink_str,
            combo_str
        )?;
    } else if game.mode == crate::game::GameMode::TimeAttack {
        let time_left = 60u64.saturating_sub(game.start_time.elapsed().as_secs());
        write!(
            stdout,
            "Score: {} | High: {} | Lives: {} | Mana: {}/{} | Lvl: {} | XP: {}/{} | Time: {}s | {:?}{}{}",
            game.score,
            game.high_score,
            game.lives,
            game.mana,
            game.max_mana,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            time_left,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    } else if game.mode == crate::game::GameMode::Speedrun {
        let elapsed = game.start_time.elapsed().as_secs();
        write!(
            stdout,
            "Score: {} | High: {} | Lives: {} | Mana: {}/{} | Lvl: {} | XP: {}/{} | Time: {}s | Food: {}/50 | {:?}{}{}",
            game.score,
            game.high_score,
            game.lives,
            game.mana,
            game.max_mana,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            elapsed,
            game.food_eaten_session,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    } else if game.mode == crate::game::GameMode::BossRush {
        write!(
            stdout,
            "Score: {} | High: {} | Lives: {} | Mana: {}/{} | Lvl: {} | XP: {}/{} | Boss Lvl: {} | {:?}{}{}",
            game.score,
            game.high_score,
            game.lives,
            game.mana,
            game.max_mana,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            game.campaign_level,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    } else {
        let level = game.score / 20 + 1;
        write!(
            stdout,
            "Score: {} | High: {} | Lives: {} | Mana: {}/{} | Lvl: {} | XP: {}/{} | Stage: {} | {:?}{}{}",
            game.score,
            game.high_score,
            game.lives,
            game.mana,
            game.max_mana,
            game.player_level,
            game.xp,
            game.xp_to_next_level,
            level,
            game.difficulty,
            bot_str,
            combo_str
        )?;
    }
    Ok(())
}

fn draw_powerup_status<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    if let Some(power_up) = &game.power_up
        && let Some(activation_time) = power_up.activation_time
    {
        let elapsed = game.sim_now_secs()
            .saturating_sub(activation_time);
        let duration = game.powerup_duration();
        if elapsed < duration {
            let remaining = duration - elapsed;
            let power_up_name = match power_up.p_type {
                crate::game::PowerUpType::SlowDown => "Slowdown",
                crate::game::PowerUpType::SpeedBoost => "Speed Boost",
                crate::game::PowerUpType::Invincibility => "Invincible",
                crate::game::PowerUpType::ExtraLife => "Extra Life",
                crate::game::PowerUpType::PassThroughWalls => "Ghost",
                crate::game::PowerUpType::Shrink => "Shrink",
                crate::game::PowerUpType::ClearObstacles => "Bomb",
                crate::game::PowerUpType::ScoreMultiplier => "2x Score",
                crate::game::PowerUpType::Teleport => "Teleport",
                crate::game::PowerUpType::Magnet => "Magnet",
                crate::game::PowerUpType::TimeFreeze => "Time Freeze",
                crate::game::PowerUpType::Reverse => "Reverse",
                crate::game::PowerUpType::Decoy => "Decoy",
                crate::game::PowerUpType::Emp => "Emp",
                crate::game::PowerUpType::Nuke => "Nuke",
                crate::game::PowerUpType::Invisibility => "Invisibility",
                crate::game::PowerUpType::Mitosis => "Mitosis",
            };
            let power_up_msg = format!(" | {power_up_name}: {remaining}s");
            write!(stdout, "{power_up_msg}")?;
        }
    }
    Ok(())
}

#[expect(clippy::too_many_lines, reason = "Status bar naturally accumulates per-mode counters")]
fn draw_status<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    stdout.queue(SetForegroundColor(Color::Reset))?;
    stdout.queue(cursor::MoveTo(0, game.height))?;
    let bot_str = if game.auto_pilot {
        " | [BOT MODE]"
    } else {
        ""
    };
    // The sun cycle is the clock the senses read (see
    // `shadow.rs`): name the real phase, not the legacy
    // binary flag.
    let sun = game.shadow.sun();
    let tod_str = format!(
        " | {} {}",
        sun.phase.glyph(),
        sun.phase.name()
    );
    let weather_str = match game.weather {
        crate::game::Weather::Clear => "",
        crate::game::Weather::Rain => " | Weather: Rain",
        crate::game::Weather::Snow => " | Weather: Snow",
        crate::game::Weather::Storm => " | Weather: Storm",
        crate::game::Weather::Tornado => " | Weather: Tornado",
        crate::game::Weather::Sandstorm => " | Weather: Sandstorm",
        crate::game::Weather::Earthquake => " | Weather: Earthquake",
        crate::game::Weather::Eclipse => " | Weather: Eclipse",
        crate::game::Weather::Fog => " | Weather: Fog",
        crate::game::Weather::Wildfire => " | Weather: Wildfire",
        crate::game::Weather::Inferno => " | Weather: Inferno",
        crate::game::Weather::Firestorm => " | Weather: Firestorm",
    };
    // Focus HUD (see `hud_focus.rs`): subsystem labels are
    // prioritised segments laid out inside the terminal width on
    // their own line below the core score line, instead of one
    // concatenated strip wrapping over the board. Tab cycles
    // Focus/Full/Minimal.
    let hud_budget = terminal_size()
        .map_or(crate::game::HUD_DEFAULT_BUDGET, |(width, _)| {
            usize::from(width).clamp(crate::game::HUD_MIN_BUDGET, 160)
        });
    let hud_strip = game
        .hud_focus
        .layout_for_display(&game.hud_segments(), hud_budget, game.sim_tick)
        .lines;
    let combo_str = String::new();
    let snow_str = if game.mode == crate::game::GameMode::Blizzard {
        format!(" | Snow: {}", game.snow_tiles.len())
    } else {
        String::new()
    };
    let strikes_str = if game.mode == crate::game::GameMode::Storm {
        format!(" | Strikes: {}", game.storm_strikes)
    } else {
        String::new()
    };
    let quakes_str = if game.mode == crate::game::GameMode::Quake {
        format!(" | Quakes: {}", game.quake_count)
    } else {
        String::new()
    };
    let lava_str = if game.mode == crate::game::GameMode::Volcano {
        format!(
            " | Lava: {} | Eruptions: {}",
            game.lava_tiles.len(),
            game.volcano_eruptions
        )
    } else {
        String::new()
    };
    let showers_str = if game.mode == crate::game::GameMode::Asteroids {
        format!(" | Showers: {}", game.meteor_showers)
    } else if game.mode == crate::game::GameMode::MeteorShower {
        format!(" | Meteors: {}", game.meteor_strikes)
    } else {
        String::new()
    };
    let impacts_str = if game.mode == crate::game::GameMode::Asteroids {
        format!(" | Impacts: {}", game.asteroid_impacts)
    } else {
        String::new()
    };
    let tournament_str = if game.mode == crate::game::GameMode::Tournament
        && let Some(tournament) = &game.tournament
    {
        format!(" | Trophy: {}", tournament.status_line())
    } else {
        String::new()
    };
    let gusts_str = if game.mode == crate::game::GameMode::Tornado {
        format!(" | Gusts: {}", game.tornado_gusts)
    } else {
        String::new()
    };
    let spins_str = if game.mode == crate::game::GameMode::Tornado {
        format!(" | Spins: {}", game.tornado_spins)
    } else {
        String::new()
    };
    let maelstrom_str = if game.mode == crate::game::GameMode::Maelstrom {
        let calm_str = if game.maelstrom_calm > 0 {
            format!(" | Calm: {}", game.maelstrom_calm)
        } else {
            String::new()
        };
        format!(
            " | Swirls: {} | Drifts: {}{calm_str}",
            game.maelstrom_swirls, game.maelstrom_drifts
        )
    } else {
        String::new()
    };
    let tremors_str = if game.mode == crate::game::GameMode::Earthquake {
        format!(" | Tremors: {}", game.tremor_count)
    } else if game.mode == crate::game::GameMode::Seismic {
        format!(" | Quakes: {}", game.seismic_quakes)
    } else {
        String::new()
    };
    let flares_str = if game.mode == crate::game::GameMode::Eclipse {
        format!(" | Flares: {}", game.eclipse_flares)
    } else {
        String::new()
    };
    let blasts_str = if game.mode == crate::game::GameMode::Sandstorm {
        format!(" | Blasts: {}", game.sand_blasts)
    } else {
        String::new()
    };
    let sand_str = if game.mode == crate::game::GameMode::Sandstorm {
        format!(
            " | Sand: {} | Drifts: {}",
            game.sand_tiles.len(),
            game.sand_drifts
        )
    } else {
        String::new()
    };
    let acid_str = if game.mode == crate::game::GameMode::AcidRain {
        format!(
            " | Acid: {} | Drops: {}",
            game.acid_puddles.len(),
            game.acid_drops
        )
    } else {
        String::new()
    };
    let puddle_str = if game.mode == crate::game::GameMode::Monsoon {
        format!(
            " | Puddles: {} | Downpours: {}",
            game.puddle_tiles.len(),
            game.monsoon_downpours
        )
    } else {
        String::new()
    };
    let well_str = if game.mode == crate::game::GameMode::GravityWell {
        format!(" | Well Surges: {}", game.gravity_well_surges)
    } else {
        String::new()
    };
    let ice_str = if game.mode == crate::game::GameMode::IceRink {
        format!(
            " | Ice: {} | Slips: {}",
            game.ice_tiles.len(),
            game.ice_slips
        )
    } else {
        String::new()
    };
    let bomb_str = if game.mode == crate::game::GameMode::BombTag {
        let carrier = match game.bomb_carrier {
            Some(1) => "You".to_string(),
            Some(2) => "Player 2".to_string(),
            Some(id) => format!("Bot {}", id.saturating_sub(2)),
            None => "-".to_string(),
        };
        format!(" | Bomb: {carrier} ({}) | Tags: {}", game.bomb_timer, game.bomb_tags)
    } else {
        String::new()
    };

    let laser_grid_str = if game.mode == crate::game::GameMode::LaserGrid {
        format!(" | Volleys: {}", game.laser_volleys)
    } else {
        String::new()
    };

    let singularity_str = if game.mode == crate::game::GameMode::Singularity {
        let shield_str = if game.singularity_shield > 0 {
            format!(" | Shield: {}", game.singularity_shield)
        } else {
            String::new()
        };
        format!(
            " | Pulses: {} | Drifts: {}{shield_str}",
            game.singularity_pulses, game.singularity_drifts
        )
    } else {
        String::new()
    };
    let fire_str = if game.mode == crate::game::GameMode::Wildfire {
        format!(
            " | Fire: {} | Ignitions: {}",
            game.fire_tiles.len(),
            game.wildfire_ignitions
        )
    } else {
        String::new()
    };
    let blaze_str = if game.mode == crate::game::GameMode::Firestorm {
        format!(
            " | Blaze: {} | Blazes: {}",
            game.blaze_tiles.len(),
            game.firestorm_blazes
        )
    } else {
        String::new()
    };
    let fortress_str = if game.mode == crate::game::GameMode::Fortress {
        format!(
            " | Walls: {} | Rings: {}",
            game.fortress_walls.len(),
            game.fortress_rings
        )
    } else {
        String::new()
    };
    let spike_str = if game.mode == crate::game::GameMode::SpikePit {
        format!(
            " | Spikes: {} | Eruptions: {}",
            game.spike_tiles.len(),
            game.spike_eruptions
        )
    } else {
        String::new()
    };
    let pinball_str = if game.mode == crate::game::GameMode::Pinball {
        format!(
            " | Bumpers: {} | Bumps: {}",
            game.pinball_bumpers.len(),
            game.pinball_bumps
        )
    } else {
        String::new()
    };
    let decay_str = if game.mode == crate::game::GameMode::Decay {
        format!(
            " | Cracks: {} | Pits: {} | Collapses: {} | Tremors: {} | Repairs: {}",
            game.decay_cracks.len(),
            game.decay_pits.len(),
            game.decay_collapses,
            game.decay_tremors,
            game.decay_repairs
        )
    } else {
        String::new()
    };
    let lodestone_str = if game.mode == crate::game::GameMode::Lodestone {
        let shorted = if game.lodestone_cooldown > 0 {
            format!(" | Shorted: {}", game.lodestone_cooldown)
        } else {
            String::new()
        };
        format!(" | Pulses: {}{shorted}", game.lodestone_pulses)
    } else {
        String::new()
    };
    let tramp_str = if game.mode == crate::game::GameMode::Trampoline {
        let overcharge = if game.tramp_overcharge > 0 {
            format!(" | Overcharged: {}", game.tramp_overcharge)
        } else {
            String::new()
        };
        format!(
            " | Pads: {} | Flings: {} | Shuffles: {}{overcharge}",
            game.tramp_pads.len(),
            game.tramp_flings,
            game.tramp_shuffles
        )
    } else {
        String::new()
    };
    let flux_str = if game.mode == crate::game::GameMode::Flux {
        let polarity = if game.flux_attract {
            "Attract"
        } else {
            "Repel"
        };
        format!(
            " | Coils: {} | Polarity: {} | Pulls: {} | Shuffles: {} | Flips: {}",
            game.flux_coils.len(),
            polarity,
            game.flux_pulls,
            game.flux_shuffles,
            game.flux_flips
        )
    } else {
        String::new()
    };
    let polarity_str = if game.mode == crate::game::GameMode::Polarity {
        let shield = if game.polarity_shield > 0 {
            format!(" | Shielded: {}", game.polarity_shield)
        } else {
            String::new()
        };
        format!(
            " | Poles: {} | Polarity: {} | Flips: {} | Shoves: {} | Shuffles: {}{shield}",
            game.polarity_poles.len(),
            if game.polarity_attract {
                "Attract"
            } else {
                "Repel"
            },
            game.polarity_flips,
            game.polarity_shoves,
            game.polarity_shuffles
        )
    } else {
        String::new()
    };
    let blink_str = if game.mode == crate::game::GameMode::Blink {
        let overcharge = if game.blink_overcharge > 0 {
            format!(" | Overcharged: {}", game.blink_overcharge)
        } else {
            String::new()
        };
        format!(
            " | Pads: {} | Blinks: {} | Shuffles: {}{overcharge}",
            game.blink_pads.len(),
            game.blink_teleports,
            game.blink_shuffles
        )
    } else {
        String::new()
    };
    let crossfire_str = if game.mode == crate::game::GameMode::Crossfire {
        if let Some((col, row)) = game.crossfire_target {
            let phase = if game.crossfire_beam_ticks > 0 {
                format!("Beam {}", game.crossfire_beam_ticks)
            } else {
                format!("Warn {}", game.crossfire_warn_ticks)
            };
            format!(
                " | Cross: C{col}/R{row} ({phase}) | Strikes: {}",
                game.crossfire_strikes
            )
        } else {
            format!(" | Crossfire | Strikes: {}", game.crossfire_strikes)
        }
    } else {
        String::new()
    };
    let lighthouse_str = if game.mode == crate::game::GameMode::Lighthouse {
        let compass = match game.lighthouse_angle % 8 {
            0 => "E",
            1 => "SE",
            2 => "S",
            3 => "SW",
            4 => "W",
            5 => "NW",
            6 => "N",
            _ => "NE",
        };
        let phase = if game.lighthouse_beam_ticks > 0 {
            format!("Beam {}", game.lighthouse_beam_ticks)
        } else if game.lighthouse_warn_ticks > 0 {
            format!("Warn {}", game.lighthouse_warn_ticks)
        } else {
            "Idle".to_string()
        };
        let dim_str = if game.lighthouse_dim > 0 {
            format!(" | Dim: {}", game.lighthouse_dim)
        } else {
            String::new()
        };
        format!(
            " | Beam: {compass} ({phase}) | Strikes: {} | Rots: {} | Fizzles: {}{dim_str}",
            game.lighthouse_strikes, game.lighthouse_rots, game.lighthouse_fizzles
        )
    } else {
        String::new()
    };
    let crumble_str = if game.mode == crate::game::GameMode::Crumble {
        format!(
            " | Cracks: {} | Collapses: {} | New: {}",
            game.crumble_tiles.len(),
            game.crumble_collapses,
            game.crumble_cracks
        )
    } else {
        String::new()
    };
    let quicksand_str = if game.mode == crate::game::GameMode::Quicksand {
        format!(
            " | Bog: {} | Spreads: {} | Sink: {}/{}",
            game.quicksand.len(),
            game.quicksand_spreads,
            game.quicksand_sink,
            crate::game::Game::QUICKSAND_SINK_TICKS
        )
    } else {
        String::new()
    };
    let tar_str = if game.mode == crate::game::GameMode::TarPit {
        format!(
            " | Tar: {} | Pits: {} | Spreads: {}",
            game.tar_pits.len(),
            game.tar_patches.len(),
            game.tar_spreads
        )
    } else {
        String::new()
    };
    let mire_bar = if game.mode == crate::game::GameMode::Mire {
        format!(
            " | Mire: {} | Waves: {}",
            game.mire_cells.len(),
            game.mire_waves
        )
    } else {
        String::new()
    };
    let magnet_str = if game.mode == crate::game::GameMode::Magnet {
        format!(
            " | Poles: {} | Pulses: {} | Relocations: {} | Flips: {}",
            game.magnet_poles.len(),
            game.magnet_pulses,
            game.magnet_relocations,
            game.magnet_flips
        )
    } else {
        String::new()
    };
    let gale_str = if game.mode == crate::game::GameMode::Gale {
        let wind = match game.gale_dir {
            Direction::Up => "Up",
            Direction::Down => "Down",
            Direction::Left => "Left",
            Direction::Right => "Right",
        };
        let brace = if game.gale_braces > 0 {
            format!(" | Braced: {}", game.gale_braces)
        } else {
            String::new()
        };
        format!(
            " | Wind: {} | Pushes: {} | Shifts: {}{brace}",
            wind, game.gale_pushes, game.gale_shifts
        )
    } else {
        String::new()
    };
    let elev_str = if game.mode == crate::game::GameMode::Elevator {
        let overcharge = if game.elev_overcharge > 0 {
            format!(" | Overcharged: {}", game.elev_overcharge)
        } else {
            String::new()
        };
        format!(
            " | Lifts: {} | Rides: {} | Shifts: {}{overcharge}",
            game.elev_shafts.len(),
            game.elev_rides,
            game.elev_shuffles
        )
    } else {
        String::new()
    };
    let fault_str = if game.mode == crate::game::GameMode::Faultline {
        format!(
            " | Cracks: {} | Pits: {} | Waves: {} | Collapses: {}",
            game.fault_tiles.len(),
            game.fault_pits.len(),
            game.fault_waves,
            game.fault_collapses,
        )
    } else {
        String::new()
    };
    let sludge_str = if game.mode == crate::game::GameMode::Sludge {
        format!(
            " | Sludge: {} | Spills: {} | Settles: {}",
            game.sludge_tiles.len(),
            game.sludge_spills,
            game.sludge_settles
        )
    } else {
        String::new()
    };
    let dipole_str = if game.mode == crate::game::GameMode::Dipole {
        format!(
            " | Poles: {} | Shoves: {} | Flips: {} | Shifts: {}",
            game.dipole_poles.len(),
            game.dipole_shoves,
            game.dipole_flips,
            game.dipole_shifts
        )
    } else {
        String::new()
    };
    let beacon_str = if game.mode == crate::game::GameMode::Beacon {
        let dark_str = if game.beacon_dark > 0 {
            format!(" | Dark: {}", game.beacon_dark)
        } else {
            String::new()
        };
        format!(
            " | Beam: {} | Sweeps: {} | Relocs: {} | Shades: {}{}",
            Game::beacon_dir_name(game.beacon_dir),
            game.beacon_sweeps,
            game.beacon_shuffles,
            game.beacon_shades,
            dark_str
        )
    } else {
        String::new()
    };
    let hornet_str = if game.mode == crate::game::GameMode::HornetNest {
        format!(
            " | Hornets: {} | Spawns: {} | Drifts: {} | Smokes: {} | Calms: {}",
            game.hornets.len(),
            game.hornet_spawns,
            game.hornet_drifts,
            game.hornet_smokes,
            game.hornet_calms
        )
    } else {
        String::new()
    };
    let siren_str = if game.mode == crate::game::GameMode::Siren {
        let wax_str = if game.siren_wax > 0 {
            format!(" | Wax: {}", game.siren_wax)
        } else {
            String::new()
        };
        format!(
            " | Song: {} | Pulls: {} | Songs: {} | Sleeps: {} | Relocs: {}{}",
            game.siren_song, game.siren_pulls, game.siren_songs, game.siren_sleeps, game.siren_relocs, wax_str
        )
    } else {
        String::new()
    };
    let tumbleweed_str = if game.mode == crate::game::GameMode::Tumbleweed {
        format!(
            " | Weeds: {} | Sprouts: {} | Rolls: {} | Bags: {} | Calms: {}",
            game.tumbleweeds.len(),
            game.tumbleweed_spawns,
            game.tumbleweed_rolls,
            game.tumbleweed_bags,
            game.tumbleweed_calms
        )
    } else {
        String::new()
    };
    let spider_str = if game.mode == crate::game::GameMode::SpiderWeb {
        format!(
            " | Webs: {} | Drifts: {} | Spins: {} | Shuffles: {} | Dissolves: {} | Burns: {}",
            game.web_tiles.len(),
            game.spider_drifts,
            game.web_spins,
            game.web_shuffles,
            game.web_dissolves,
            game.web_burns
        )
    } else {
        String::new()
    };
    let rat_str = if game.mode == crate::game::GameMode::RatNest {
        format!(
            " | Rats: {} | Spawns: {} | Scampers: {} | Feasts: {} | Calms: {}",
            game.rats.len(),
            game.rat_spawns,
            game.rat_scampers,
            game.rat_feasts,
            game.rat_calms
        )
    } else {
        String::new()
    };
    let locust_str = if game.mode == crate::game::GameMode::LocustSwarm {
        format!(
            " | Locusts: {} | Spawns: {} | Drifts: {} | Devours: {} | Scatters: {} | Calms: {}",
            game.locusts.len(),
            game.locust_spawns,
            game.locust_drifts,
            game.locust_devours,
            game.locust_scatters,
            game.locust_calms
        )
    } else {
        String::new()
    };
    let greenhouse_str = if game.mode == crate::game::GameMode::Greenhouse {
        format!(
            " | Vines: {} | Sprouts: {} | Seeds: {} | Grows: {} | Overgrowths: {} | Calms: {}",
            game.vine_cells.len(),
            game.vine_sprouts.len(),
            game.vine_seeds,
            game.vine_grows,
            game.vine_overgrowths,
            game.vine_calms
        )
    } else {
        String::new()
    };
    let oneway_str = if game.mode == crate::game::GameMode::OneWay {
        format!(
            " | Signs: {} | Shuffles: {} | Flips: {}",
            game.oneway_signs.len(),
            game.oneway_shuffles,
            game.oneway_flips
        )
    } else {
        String::new()
    };
    let booby_str = if game.mode == crate::game::GameMode::BoobyTrap {
        format!(
            " | Traps: {} | Armed: {} | Blasts: {} | Disarms: {} | Shuffles: {}",
            game.booby_tiles.len(),
            game.booby_armed.len(),
            game.booby_blasts,
            game.booby_disarms,
            game.booby_shuffles
        )
    } else {
        String::new()
    };
    let roundabout_str = if game.mode == crate::game::GameMode::Roundabout {
        format!(
            " | Ring: {} | Flow: {} | Flips: {}",
            game.roundabout_ring.len(),
            if game.roundabout_clockwise { "CW" } else { "CCW" },
            game.roundabout_flips
        )
    } else {
        String::new()
    };
    let pendulum_str = if game.mode == crate::game::GameMode::Pendulum {
        if game.pendulum_oiled > 0 {
            format!(
                " | Pivots: {} | Blades: {} | Swings: {} | Relocs: {} | Oils: {} | Oiled: {}",
                game.pendulums.len(),
                game.pendulum_blade_cells().len(),
                game.pendulum_swings,
                game.pendulum_relocs,
                game.pendulum_oils,
                game.pendulum_oiled
            )
        } else {
            format!(
                " | Pivots: {} | Blades: {} | Swings: {} | Relocs: {} | Oils: {}",
                game.pendulums.len(),
                game.pendulum_blade_cells().len(),
                game.pendulum_swings,
                game.pendulum_relocs,
                game.pendulum_oils
            )
        }
    } else {
        String::new()
    };
    let hive_str = if game.mode == crate::game::GameMode::Hive {
        let smoke_str = if game.hive_smoke > 0 {
            format!(" | Smoke: {}", game.hive_smoke)
        } else {
            String::new()
        };
        format!(
            " | Bees: {} | Moves: {} | Swarms: {} | Smokes: {}{}",
            game.hive_bees.len(),
            game.hive_moves,
            game.hive_swarms,
            game.hive_smokes,
            smoke_str
        )
    } else {
        String::new()
    };
    let hourglass_str = if game.mode == crate::game::GameMode::Hourglass {
        format!(
            " | Ring: {} | Closes: {} | Reopens: {} | Braces: {}",
            game.hourglass_ring,
            game.hourglass_closes,
            game.hourglass_reopens,
            game.hourglass_braces
        )
    } else {
        String::new()
    };
    let cascade_str = if game.mode == crate::game::GameMode::Cascade {
        format!(
            " | Water: {} | Fronts: {} | Douses: {}",
            game.cascade_water.len(),
            game.cascade_fronts,
            game.cascade_douses
        )
    } else {
        String::new()
    };
    let crusher_str = if game.mode == crate::game::GameMode::Crusher {
        let mut s = format!(
            " | Walls: {} | Depth: {} | Slams: {} | Retracts: {} | Jams: {}",
            game.crusher_walls.len(),
            game.crusher_depth,
            game.crusher_slams,
            game.crusher_retracts,
            game.crusher_jams
        );
        if game.crusher_jam > 0 {
            use std::fmt::Write as _;
            let _ = write!(s, " | Jam: {}", game.crusher_jam);
        }
        s
    } else {
        String::new()
    };
    let hail_str = if game.mode == crate::game::GameMode::Hailstorm {
        format!(
            " | Hail: {} | Volleys: {} | Strikes: {} | Sweeps: {}",
            game.hail_tiles.len(),
            game.hail_volleys,
            game.hail_strikes,
            game.hail_sweeps
        )
    } else {
        String::new()
    };
    let tether_str = if game.mode == crate::game::GameMode::Tether {
        format!(
            " | Leash: {} | Reels: {} | Extends: {}",
            game.tether_length,
            game.tether_reels,
            game.tether_extends
        )
    } else {
        String::new()
    };
    let windmill_str = if game.mode == crate::game::GameMode::Windmill {
        format!(
            " | Blades: {} | Turns: {} | Moves: {} | Oils: {}{}",
            game.windmill_blades.len(),
            game.windmill_rotations,
            game.windmill_moves,
            game.windmill_oils,
            if game.windmill_frozen > 0 {
                format!(" | Frozen: {}", game.windmill_frozen)
            } else {
                String::new()
            }
        )
    } else {
        String::new()
    };
    let lockgate_str = if game.mode == crate::game::GameMode::Lockgate {
        let open = game.lockgates.values().filter(|o| **o).count();
        format!(
            " | Gates: {open}/{} | Plates: {} | Shuffles: {} | Toggles: {} | Unlocks: {}",
            game.lockgates.len(),
            game.lockplates.len(),
            game.lock_reshuffles,
            game.lock_toggles,
            game.lock_unlocks
        )
    } else {
        String::new()
    };
    let drawbridge_str = if game.mode == crate::game::GameMode::Drawbridge {
        format!(
            " | Bridge: {} | Plates: {} | Gates: {} | Presses: {} | Toggles: {} | Lifts: {} | Saves: {}",
            if game.drawbridge_open { "OPEN" } else { "SHUT" },
            game.drawbridge_plates.len(),
            game.drawbridge_gates.len(),
            game.drawbridge_presses,
            game.drawbridge_toggles,
            game.drawbridge_lifts,
            game.drawbridge_saves
        )
    } else {
        String::new()
    };
    let portcullis_str = if game.mode == crate::game::GameMode::Portcullis {
        format!(
            " | Gates: {} | Slams: {} | Shuffles: {} | Oiled: {}",
            game.portcullis_gates.len(),
            game.portcullis_slams,
            game.portcullis_shuffles,
            game.portcullis_oil
        )
    } else {
        String::new()
    };
    let revolve_str = if game.mode == crate::game::GameMode::Revolve {
        format!(
            " | Obstacles: {} | Revolves: {} | Spins: {}",
            game.obstacles.len(),
            game.revolve_spins,
            game.revolve_flips
        )
    } else {
        String::new()
    };
    let resonance_str = if game.mode == crate::game::GameMode::Resonance {
        format!(
            " | Pulses: {} | Strikes: {} | Dampens: {}",
            game.resonance_pulses.len(),
            game.resonance_strikes,
            game.resonance_dampens
        )
    } else {
        String::new()
    };
    let shock_str = if game.mode == crate::game::GameMode::Shockwave {
        format!(
            " | Waves: {} | Shoves: {} | Relocs: {} | Braces: {}",
            game.shock_waves.len(),
            game.shock_shoves,
            game.shock_relocs,
            game.shock_braces
        )
    } else {
        String::new()
    };
    let moat_str = if game.mode == crate::game::GameMode::Moat {
        format!(
            " | Moat: {} | Bridges: {} | Swings: {} | Oils: {}",
            game.moat_cells.len(),
            game.moat_bridges.len(),
            game.moat_swings,
            game.moat_oils
        )
    } else {
        String::new()
    };
    let clockwork_str = if game.mode == crate::game::GameMode::Clockwork {
        format!(
            " | Gears: {} | Jams: {} | Unwinds: {}",
            game.clockwork_rotations, game.clockwork_jams, game.clockwork_unwinds
        )
    } else {
        String::new()
    };
    let searchlight_str = if game.mode == crate::game::GameMode::Searchlight {
        let arrow = match game.searchlight_dir {
            Direction::Up => '^',
            Direction::Down => 'v',
            Direction::Left => '<',
            Direction::Right => '>',
        };
        format!(
            " | Beam: {arrow} | Sweeps: {} | Dazzle: {} | Dazzles: {}",
            game.searchlight_sweeps, game.searchlight_dazzle, game.searchlight_dazzles
        )
    } else {
        String::new()
    };
    let saw_str = if game.mode == crate::game::GameMode::Sawmill {
        format!(
            " | Saws: {} | Jams: {} | Shifts: {} | Oils: {}",
            game.saw_blades.len(),
            game.saw_jams,
            game.saw_shifts,
            game.saw_oils
        )
    } else {
        String::new()
    };
    let lockdown_str = if game.mode == crate::game::GameMode::Lockdown {
        format!(
            " | Warned: {} | Sealed: {} | Sectors: {} | Locks: {} | Lifts: {} | Breaches: {}",
            game.lockdown_warnings.len(),
            game.lockdown_sealed.len(),
            game.lockdown_sectors,
            game.lockdown_locks,
            game.lockdown_lifts,
            game.lockdown_breaches
        )
    } else {
        String::new()
    };
    let overgrowth_str = if game.mode == crate::game::GameMode::Overgrowth {
        format!(
            " | Vines: {} | Spreads: {} | Sprouts: {} | Prunes: {} | Withers: {}",
            game.vine_tiles.len(),
            game.overgrowth_spreads,
            game.overgrowth_sprouts,
            game.overgrowth_prunes,
            game.overgrowth_withers
        )
    } else {
        String::new()
    };
    let knightfall_str = if game.mode == crate::game::GameMode::Knightfall {
        let stunned_str = if game.knight_stunned > 0 {
            format!(" | Stunned: {}", game.knight_stunned)
        } else {
            String::new()
        };
        format!(
            " | Knights: {} | Warnings: {} | Leaps: {} | Spawns: {} | Stuns: {} | Retreats: {}{}",
            game.knights.len(),
            game.knight_warnings,
            game.knight_leaps,
            game.knight_spawns,
            game.knight_stuns,
            game.knight_retreats,
            stunned_str
        )
    } else {
        String::new()
    };
    let train_str = if game.mode == crate::game::GameMode::ExpressTrain {
        let phase_str = if !game.train_warning.is_empty() {
            format!(" | Approaching: {}", game.train_timer)
        } else if game.train_lane.is_some() {
            format!(" | Cars: {}", game.train_cars.len())
        } else {
            format!(" | Next train: {}", game.train_timer)
        };
        format!(
            " | Warnings: {} | Arrivals: {} | Departures: {} | Delays: {} | Brakes: {} | Cancelled: {}{}",
            game.train_warnings,
            game.train_arrivals,
            game.train_departures,
            game.train_delays,
            game.train_brakes,
            game.train_cancellations,
            phase_str
        )
    } else {
        String::new()
    };
    let roomba_str = if game.mode == crate::game::GameMode::Roomba {
        let jammed_str = if game.roomba_jammed > 0 {
            format!(" | Jammed: {}", game.roomba_jammed)
        } else {
            String::new()
        };
        format!(
            " | Roombas: {} | Rolls: {} | Bumps: {} | Spawns: {} | Vacuumed: {} | Jams: {} | Docked: {}{}",
            game.roombas.len(),
            game.roomba_rolls,
            game.roomba_bumps,
            game.roomba_spawns,
            game.roomba_vacuums,
            game.roomba_jams,
            game.roomba_powerdowns,
            jammed_str
        )
    } else {
        String::new()
    };
    let mower_str = if game.mode == crate::game::GameMode::Lawnmower {
        let stalled_str = if game.mower_stalled > 0 {
            format!(" | Stalled: {}", game.mower_stalled)
        } else {
            String::new()
        };
        format!(
            " | Mowers: {} | Mows: {} | Turns: {} | Spawns: {} | Shredded: {} | Stalls: {} | Refueled: {}{}",
            game.mowers.len(),
            game.mower_mows,
            game.mower_turns,
            game.mower_spawns,
            game.mower_shreds,
            game.mower_stalls,
            game.mower_refuels,
            stalled_str
        )
    } else {
        String::new()
    };

    let forklift_str = if game.mode == crate::game::GameMode::Forklift {
        let halted_str = if game.forklift_halted > 0 {
            format!(" | Halted: {}", game.forklift_halted)
        } else {
            String::new()
        };
        format!(
            " | Forklifts: {} | Crates: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Honks: {} | Cleared: {} | Clocked out: {}{}",
            game.forklifts.len(),
            game.forklift_crates.len(),
            game.forklift_drives,
            game.forklift_turns,
            game.forklift_spawns,
            game.forklift_drops,
            game.forklift_crate_expiries,
            game.forklift_honks,
            game.forklift_clears,
            game.forklift_clockouts,
            halted_str
        )
    } else {
        String::new()
    };
    let zamboni_str = if game.mode == crate::game::GameMode::Zamboni {
        let paused_str = if game.zamboni_paused > 0 {
            format!(" | Paused: {}", game.zamboni_paused)
        } else {
            String::new()
        };
        format!(
            " | Zambonis: {} | Snow: {} | Drives: {} | Turns: {} | Spawns: {} | Dumps: {} | Melted: {} | Whistles: {} | Cleared: {} | Intermissions: {}{}",
            game.zambonis.len(),
            game.zamboni_snow.len(),
            game.zamboni_drives,
            game.zamboni_turns,
            game.zamboni_spawns,
            game.zamboni_dumps,
            game.zamboni_snow_melts,
            game.zamboni_whistles,
            game.zamboni_clears,
            game.zamboni_intermissions,
            paused_str
        )
    } else {
        String::new()
    };
    let harvester_str = if game.mode == crate::game::GameMode::Harvester {
        let paused_str = if game.harvester_paused > 0 {
            format!(" | Paused: {}", game.harvester_paused)
        } else {
            String::new()
        };
        format!(
            " | Harvesters: {} | Bales: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Bells: {} | Cleared: {} | Breaks: {}{}",
            game.harvesters.len(),
            game.harvester_bales.len(),
            game.harvester_drives,
            game.harvester_turns,
            game.harvester_spawns,
            game.harvester_drops,
            game.harvester_bale_expiries,
            game.harvester_bells,
            game.harvester_clears,
            game.harvester_breaks,
            paused_str
        )
    } else {
        String::new()
    };
    let bulldozer_str = if game.mode == crate::game::GameMode::Bulldozer {
        let paused_str = if game.bulldozer_paused > 0 {
            format!(" | Paused: {}", game.bulldozer_paused)
        } else {
            String::new()
        };
        format!(
            " | Bulldozers: {} | Rubble: {} | Drives: {} | Turns: {} | Spawns: {} | Dumps: {} | Expired: {} | Whistles: {} | Cleared: {} | Knockoffs: {}{}",
            game.bulldozers.len(),
            game.bulldozer_rubble.len(),
            game.bulldozer_drives,
            game.bulldozer_turns,
            game.bulldozer_spawns,
            game.bulldozer_drops,
            game.bulldozer_rubble_expiries,
            game.bulldozer_whistles,
            game.bulldozer_clears,
            game.bulldozer_knockoffs,
            paused_str
        )
    } else {
        String::new()
    };
    let mixer_str = if game.mode == crate::game::GameMode::CementMixer {
        let paused_str = if game.mixer_paused > 0 {
            format!(" | Paused: {}", game.mixer_paused)
        } else {
            String::new()
        };
        format!(
            " | Mixers: {} | Concrete: {} | Drives: {} | Turns: {} | Spawns: {} | Pours: {} | Expired: {} | Brakes: {} | Cleared: {} | Washouts: {}{}",
            game.mixers.len(),
            game.mixer_concrete.len(),
            game.mixer_drives,
            game.mixer_turns,
            game.mixer_spawns,
            game.mixer_drops,
            game.mixer_concrete_expiries,
            game.mixer_brakes,
            game.mixer_clears,
            game.mixer_washouts,
            paused_str
        )
    } else {
        String::new()
    };
    let garbage_str = if game.mode == crate::game::GameMode::GarbageTruck {
        let paused_str = if game.garbage_paused > 0 {
            format!(" | Paused: {}", game.garbage_paused)
        } else {
            String::new()
        };
        format!(
            " | Trucks: {} | Trash: {} | Drives: {} | Turns: {} | Spawns: {} | Dumps: {} | Expired: {} | Compactions: {} | Cleared: {} | Landfill runs: {}{}",
            game.garbage_trucks.len(),
            game.garbage_trash.len(),
            game.garbage_drives,
            game.garbage_turns,
            game.garbage_spawns,
            game.garbage_drops,
            game.garbage_trash_expiries,
            game.garbage_compactions,
            game.garbage_clears,
            game.garbage_landfill_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let sweeper_str = if game.mode == crate::game::GameMode::StreetSweeper {
        let paused_str = if game.sweeper_paused > 0 {
            format!(" | Paused: {}", game.sweeper_paused)
        } else {
            String::new()
        };
        format!(
            " | Sweepers: {} | Dust: {} | Drives: {} | Turns: {} | Spawns: {} | Piles: {} | Expired: {} | Brushings: {} | Cleared: {} | Depot runs: {}{}",
            game.sweepers.len(),
            game.sweeper_dust.len(),
            game.sweeper_drives,
            game.sweeper_turns,
            game.sweeper_spawns,
            game.sweeper_drops,
            game.sweeper_dust_expiries,
            game.sweeper_brushings,
            game.sweeper_clears,
            game.sweeper_depot_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let fire_truck_str = if game.mode == crate::game::GameMode::FireTruck {
        let paused_str = if game.fire_truck_paused > 0 {
            format!(" | Paused: {}", game.fire_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Fire trucks: {} | Puddles: {} | Drives: {} | Turns: {} | Spawns: {} | Splashes: {} | Expired: {} | Hookups: {} | Cleared: {} | Station calls: {}{}",
            game.fire_trucks.len(),
            game.fire_truck_puddles.len(),
            game.fire_truck_drives,
            game.fire_truck_turns,
            game.fire_truck_spawns,
            game.fire_truck_drops,
            game.fire_truck_puddle_expiries,
            game.fire_truck_hookups,
            game.fire_truck_clears,
            game.fire_truck_station_calls,
            paused_str
        )
    } else {
        String::new()
    };
    let ambulance_str = if game.mode == crate::game::GameMode::Ambulance {
        let paused_str = if game.ambulance_paused > 0 {
            format!(" | Paused: {}", game.ambulance_paused)
        } else {
            String::new()
        };
        format!(
            " | Ambulances: {} | Bandages: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Triages: {} | Cleared: {} | Hospital calls: {}{}",
            game.ambulances.len(),
            game.ambulance_bandages.len(),
            game.ambulance_drives,
            game.ambulance_turns,
            game.ambulance_spawns,
            game.ambulance_drops,
            game.ambulance_bandage_expiries,
            game.ambulance_triages,
            game.ambulance_clears,
            game.ambulance_hospital_calls,
            paused_str
        )
    } else {
        String::new()
    };
    let police_car_str = if game.mode == crate::game::GameMode::PoliceCar {
        let paused_str = if game.police_car_paused > 0 {
            format!(" | Paused: {}", game.police_car_paused)
        } else {
            String::new()
        };
        format!(
            " | Police cars: {} | Spike strips: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Checkpoints: {} | Cleared: {} | Precinct calls: {}{}",
            game.police_cars.len(),
            game.police_car_spike_strips.len(),
            game.police_car_drives,
            game.police_car_turns,
            game.police_car_spawns,
            game.police_car_drops,
            game.police_car_spike_strip_expiries,
            game.police_car_checkpoints,
            game.police_car_clears,
            game.police_car_precinct_calls,
            paused_str
        )
    } else {
        String::new()
    };
    let ice_cream_truck_str = if game.mode == crate::game::GameMode::IceCreamTruck {
        let paused_str = if game.ice_cream_truck_paused > 0 {
            format!(" | Paused: {}", game.ice_cream_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Ice cream trucks: {} | Cones: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Brain freezes: {} | Cleared: {} | Freezer restocks: {}{}",
            game.ice_cream_trucks.len(),
            game.ice_cream_truck_cones.len(),
            game.ice_cream_truck_drives,
            game.ice_cream_truck_turns,
            game.ice_cream_truck_spawns,
            game.ice_cream_truck_drops,
            game.ice_cream_truck_cone_expiries,
            game.ice_cream_truck_brain_freezes,
            game.ice_cream_truck_clears,
            game.ice_cream_truck_freezer_restocks,
            paused_str
        )
    } else {
        String::new()
    };
    let mail_truck_str = if game.mode == crate::game::GameMode::MailTruck {
        let paused_str = if game.mail_truck_paused > 0 {
            format!(" | Paused: {}", game.mail_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Mail trucks: {} | Parcels: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Mail stops: {} | Cleared: {} | Post office runs: {}{}",
            game.mail_trucks.len(),
            game.mail_truck_parcels.len(),
            game.mail_truck_drives,
            game.mail_truck_turns,
            game.mail_truck_spawns,
            game.mail_truck_drops,
            game.mail_truck_parcel_expiries,
            game.mail_truck_mail_stops,
            game.mail_truck_clears,
            game.mail_truck_post_office_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let tow_truck_str = if game.mode == crate::game::GameMode::TowTruck {
        let paused_str = if game.tow_truck_paused > 0 {
            format!(" | Paused: {}", game.tow_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Tow trucks: {} | Hooks: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Hookups: {} | Cleared: {} | Impound runs: {}{}",
            game.tow_trucks.len(),
            game.tow_truck_hooks.len(),
            game.tow_truck_drives,
            game.tow_truck_turns,
            game.tow_truck_spawns,
            game.tow_truck_drops,
            game.tow_truck_hook_expiries,
            game.tow_truck_hookups,
            game.tow_truck_clears,
            game.tow_truck_impound_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let snowplow_str = if game.mode == crate::game::GameMode::Snowplow {
        let paused_str = if game.snowplow_paused > 0 {
            format!(" | Paused: {}", game.snowplow_paused)
        } else {
            String::new()
        };
        format!(
            " | Snowplows: {} | Snowbanks: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Blade stops: {} | Cleared: {} | Salt runs: {}{}",
            game.snowplows.len(),
            game.snowplow_snowbanks.len(),
            game.snowplow_drives,
            game.snowplow_turns,
            game.snowplow_spawns,
            game.snowplow_drops,
            game.snowplow_snowbank_expiries,
            game.snowplow_blade_stops,
            game.snowplow_clears,
            game.snowplow_salt_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let excavator_str = if game.mode == crate::game::GameMode::Excavator {
        let paused_str = if game.excavator_paused > 0 {
            format!(" | Paused: {}", game.excavator_paused)
        } else {
            String::new()
        };
        format!(
            " | Excavators: {} | Dirt piles: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Dig stops: {} | Cleared: {} | Quarry runs: {}{}",
            game.excavators.len(),
            game.excavator_dirt_piles.len(),
            game.excavator_drives,
            game.excavator_turns,
            game.excavator_spawns,
            game.excavator_drops,
            game.excavator_dirt_pile_expiries,
            game.excavator_dig_stops,
            game.excavator_clears,
            game.excavator_quarry_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let crane_str = if game.mode == crate::game::GameMode::Crane {
        let paused_str = if game.crane_paused > 0 {
            format!(" | Paused: {}", game.crane_paused)
        } else {
            String::new()
        };
        format!(
            " | Cranes: {} | Steel beams: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Lift stops: {} | Cleared: {} | Yard runs: {}{}",
            game.cranes.len(),
            game.crane_steel_beams.len(),
            game.crane_drives,
            game.crane_turns,
            game.crane_spawns,
            game.crane_drops,
            game.crane_steel_beam_expiries,
            game.crane_lift_stops,
            game.crane_clears,
            game.crane_yard_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let dump_truck_str = if game.mode == crate::game::GameMode::DumpTruck {
        let paused_str = if game.dump_truck_paused > 0 {
            format!(" | Paused: {}", game.dump_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Dump trucks: {} | Gravel piles: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Tailgate stops: {} | Cleared: {} | Pit runs: {}{}",
            game.dump_trucks.len(),
            game.dump_truck_gravel_piles.len(),
            game.dump_truck_drives,
            game.dump_truck_turns,
            game.dump_truck_spawns,
            game.dump_truck_drops,
            game.dump_truck_gravel_pile_expiries,
            game.dump_truck_tailgate_stops,
            game.dump_truck_clears,
            game.dump_truck_pit_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let asphalt_paver_str = if game.mode == crate::game::GameMode::AsphaltPaver {
        let paused_str = if game.asphalt_paver_paused > 0 {
            format!(" | Paused: {}", game.asphalt_paver_paused)
        } else {
            String::new()
        };
        format!(
            " | Asphalt pavers: {} | Asphalt mats: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Screed stops: {} | Cleared: {} | Plant runs: {}{}",
            game.asphalt_pavers.len(),
            game.asphalt_paver_asphalt_mats.len(),
            game.asphalt_paver_drives,
            game.asphalt_paver_turns,
            game.asphalt_paver_spawns,
            game.asphalt_paver_drops,
            game.asphalt_paver_asphalt_mat_expiries,
            game.asphalt_paver_screed_stops,
            game.asphalt_paver_clears,
            game.asphalt_paver_plant_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let wheel_loader_str = if game.mode == crate::game::GameMode::WheelLoader {
        let paused_str = if game.wheel_loader_paused > 0 {
            format!(" | Paused: {}", game.wheel_loader_paused)
        } else {
            String::new()
        };
        format!(
            " | Wheel loaders: {} | Aggregate piles: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Bucket stops: {} | Cleared: {} | Stockpile runs: {}{}",
            game.wheel_loaders.len(),
            game.wheel_loader_aggregate_piles.len(),
            game.wheel_loader_drives,
            game.wheel_loader_turns,
            game.wheel_loader_spawns,
            game.wheel_loader_drops,
            game.wheel_loader_aggregate_pile_expiries,
            game.wheel_loader_bucket_stops,
            game.wheel_loader_clears,
            game.wheel_loader_stockpile_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let skid_steer_loader_str = if game.mode == crate::game::GameMode::SkidSteerLoader {
        let paused_str = if game.skid_steer_loader_paused > 0 {
            format!(" | Paused: {}", game.skid_steer_loader_paused)
        } else {
            String::new()
        };
        format!(
            " | Skid steer loaders: {} | Topsoil piles: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Arm stops: {} | Cleared: {} | Landscaping runs: {}{}",
            game.skid_steer_loaders.len(),
            game.skid_steer_loader_topsoil_piles.len(),
            game.skid_steer_loader_drives,
            game.skid_steer_loader_turns,
            game.skid_steer_loader_spawns,
            game.skid_steer_loader_drops,
            game.skid_steer_loader_topsoil_pile_expiries,
            game.skid_steer_loader_arm_stops,
            game.skid_steer_loader_clears,
            game.skid_steer_loader_landscaping_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let backhoe_loader_str = if game.mode == crate::game::GameMode::BackhoeLoader {
        let paused_str = if game.backhoe_loader_paused > 0 {
            format!(" | Paused: {}", game.backhoe_loader_paused)
        } else {
            String::new()
        };
        format!(
            " | Backhoe loaders: {} | Spoil heaps: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Boom stops: {} | Cleared: {} | Trenching runs: {}{}",
            game.backhoe_loaders.len(),
            game.backhoe_loader_spoil_heaps.len(),
            game.backhoe_loader_drives,
            game.backhoe_loader_turns,
            game.backhoe_loader_spawns,
            game.backhoe_loader_drops,
            game.backhoe_loader_spoil_heap_expiries,
            game.backhoe_loader_boom_stops,
            game.backhoe_loader_clears,
            game.backhoe_loader_trenching_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let motor_grader_str = if game.mode == crate::game::GameMode::MotorGrader {
        let paused_str = if game.motor_grader_paused > 0 {
            format!(" | Paused: {}", game.motor_grader_paused)
        } else {
            String::new()
        };
        format!(
            " | Motor graders: {} | Windrows: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Moldboard stops: {} | Cleared: {} | Grading runs: {}{}",
            game.motor_graders.len(),
            game.motor_grader_windrows.len(),
            game.motor_grader_drives,
            game.motor_grader_turns,
            game.motor_grader_spawns,
            game.motor_grader_drops,
            game.motor_grader_windrow_expiries,
            game.motor_grader_moldboard_stops,
            game.motor_grader_clears,
            game.motor_grader_grading_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let water_truck_str = if game.mode == crate::game::GameMode::WaterTruck {
        let paused_str = if game.water_truck_paused > 0 {
            format!(" | Paused: {}", game.water_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Water trucks: {} | Wet patches: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Spray stops: {} | Cleared: {} | Watering runs: {}{}",
            game.water_trucks.len(),
            game.water_truck_wet_patches.len(),
            game.water_truck_drives,
            game.water_truck_turns,
            game.water_truck_spawns,
            game.water_truck_drops,
            game.water_truck_wet_patch_expiries,
            game.water_truck_spray_stops,
            game.water_truck_clears,
            game.water_truck_watering_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let fuel_tanker_str = if game.mode == crate::game::GameMode::FuelTanker {
        let paused_str = if game.fuel_tanker_paused > 0 {
            format!(" | Paused: {}", game.fuel_tanker_paused)
        } else {
            String::new()
        };
        format!(
            " | Fuel tankers: {} | Fuel slicks: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Hose stops: {} | Cleared: {} | Refuel runs: {}{}",
            game.fuel_tankers.len(),
            game.fuel_tanker_fuel_slicks.len(),
            game.fuel_tanker_drives,
            game.fuel_tanker_turns,
            game.fuel_tanker_spawns,
            game.fuel_tanker_drops,
            game.fuel_tanker_fuel_slick_expiries,
            game.fuel_tanker_hose_stops,
            game.fuel_tanker_clears,
            game.fuel_tanker_refuel_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let vacuum_truck_str = if game.mode == crate::game::GameMode::VacuumTruck {
        let paused_str = if game.vacuum_truck_paused > 0 {
            format!(" | Paused: {}", game.vacuum_truck_paused)
        } else {
            String::new()
        };
        format!(
            " | Vacuum trucks: {} | Sludge puddles: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Suction stops: {} | Cleared: {} | Emptying runs: {}{}",
            game.vacuum_trucks.len(),
            game.vacuum_truck_sludge_puddles.len(),
            game.vacuum_truck_drives,
            game.vacuum_truck_turns,
            game.vacuum_truck_spawns,
            game.vacuum_truck_drops,
            game.vacuum_truck_sludge_puddle_expiries,
            game.vacuum_truck_suction_stops,
            game.vacuum_truck_clears,
            game.vacuum_truck_emptying_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let concrete_pump_str = if game.mode == crate::game::GameMode::ConcretePump {
        let paused_str = if game.concrete_pump_paused > 0 {
            format!(" | Paused: {}", game.concrete_pump_paused)
        } else {
            String::new()
        };
        format!(
            " | Concrete pumps: {} | Concrete piles: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Boom stops: {} | Cleared: {} | Hopper runs: {}{}",
            game.concrete_pumps.len(),
            game.concrete_pump_piles.len(),
            game.concrete_pump_drives,
            game.concrete_pump_turns,
            game.concrete_pump_spawns,
            game.concrete_pump_drops,
            game.concrete_pump_pile_expiries,
            game.concrete_pump_boom_stops,
            game.concrete_pump_clears,
            game.concrete_pump_hopper_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let pile_driver_str = if game.mode == crate::game::GameMode::PileDriver {
        let paused_str = if game.pile_driver_paused > 0 {
            format!(" | Paused: {}", game.pile_driver_paused)
        } else {
            String::new()
        };
        format!(
            " | Pile drivers: {} | Driven stakes: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Hammer stops: {} | Cleared: {} | Rig runs: {}{}",
            game.pile_drivers.len(),
            game.pile_driver_stakes.len(),
            game.pile_driver_drives,
            game.pile_driver_turns,
            game.pile_driver_spawns,
            game.pile_driver_drops,
            game.pile_driver_stake_expiries,
            game.pile_driver_hammer_stops,
            game.pile_driver_clears,
            game.pile_driver_rig_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let trencher_str = if game.mode == crate::game::GameMode::Trencher {
        let paused_str = if game.trencher_paused > 0 {
            format!(" | Paused: {}", game.trencher_paused)
        } else {
            String::new()
        };
        format!(
            " | Trenchers: {} | Open trenches: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Chain stops: {} | Cleared: {} | Ditch runs: {}{}",
            game.trenchers.len(),
            game.trencher_trenches.len(),
            game.trencher_drives,
            game.trencher_turns,
            game.trencher_spawns,
            game.trencher_drops,
            game.trencher_trench_expiries,
            game.trencher_chain_stops,
            game.trencher_clears,
            game.trencher_ditch_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let scraper_str = if game.mode == crate::game::GameMode::Scraper {
        let paused_str = if game.scraper_paused > 0 {
            format!(" | Paused: {}", game.scraper_paused)
        } else {
            String::new()
        };
        format!(
            " | Scrapers: {} | Scraped strips: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Bowl stops: {} | Cleared: {} | Haul runs: {}{}",
            game.scrapers.len(),
            game.scraper_strips.len(),
            game.scraper_drives,
            game.scraper_turns,
            game.scraper_spawns,
            game.scraper_drops,
            game.scraper_strip_expiries,
            game.scraper_bowl_stops,
            game.scraper_clears,
            game.scraper_haul_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let telehandler_str = if game.mode == crate::game::GameMode::Telehandler {
        let paused_str = if game.telehandler_paused > 0 {
            format!(" | Paused: {}", game.telehandler_paused)
        } else {
            String::new()
        };
        format!(
            " | Telehandlers: {} | Pallet stacks: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Fork stops: {} | Cleared: {} | Lift runs: {}{}",
            game.telehandlers.len(),
            game.telehandler_pallets.len(),
            game.telehandler_drives,
            game.telehandler_turns,
            game.telehandler_spawns,
            game.telehandler_drops,
            game.telehandler_pallet_expiries,
            game.telehandler_fork_stops,
            game.telehandler_clears,
            game.telehandler_lift_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let scissor_lift_str = if game.mode == crate::game::GameMode::ScissorLift {
        let paused_str = if game.scissor_lift_paused > 0 {
            format!(" | Paused: {}", game.scissor_lift_paused)
        } else {
            String::new()
        };
        format!(
            " | Scissor lifts: {} | Toolboxes: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Guardrail stops: {} | Cleared: {} | Platform runs: {}{}",
            game.scissor_lifts.len(),
            game.scissor_lift_toolboxes.len(),
            game.scissor_lift_drives,
            game.scissor_lift_turns,
            game.scissor_lift_spawns,
            game.scissor_lift_drops,
            game.scissor_lift_toolbox_expiries,
            game.scissor_lift_guardrail_stops,
            game.scissor_lift_clears,
            game.scissor_lift_platform_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let boom_lift_str = if game.mode == crate::game::GameMode::BoomLift {
        let paused_str = if game.boom_lift_paused > 0 {
            format!(" | Paused: {}", game.boom_lift_paused)
        } else {
            String::new()
        };
        format!(
            " | Boom lifts: {} | Harness kits: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Basket stops: {} | Cleared: {} | Aerial runs: {}{}",
            game.boom_lifts.len(),
            game.boom_lift_harness_kits.len(),
            game.boom_lift_drives,
            game.boom_lift_turns,
            game.boom_lift_spawns,
            game.boom_lift_drops,
            game.boom_lift_harness_kit_expiries,
            game.boom_lift_basket_stops,
            game.boom_lift_clears,
            game.boom_lift_aerial_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let sewer_jetter_str = if game.mode == crate::game::GameMode::SewerJetter {
        let paused_str = if game.sewer_jetter_paused > 0 {
            format!(" | Paused: {}", game.sewer_jetter_paused)
        } else {
            String::new()
        };
        format!(
            " | Sewer jetters: {} | Hose coils: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Nozzle stops: {} | Cleared: {} | Jetting runs: {}{}",
            game.sewer_jetters.len(),
            game.sewer_jetter_hose_coils.len(),
            game.sewer_jetter_drives,
            game.sewer_jetter_turns,
            game.sewer_jetter_spawns,
            game.sewer_jetter_drops,
            game.sewer_jetter_hose_coil_expiries,
            game.sewer_jetter_nozzle_stops,
            game.sewer_jetter_clears,
            game.sewer_jetter_jetting_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let directional_drill_str = if game.mode == crate::game::GameMode::DirectionalDrill {
        let paused_str = if game.directional_drill_paused > 0 {
            format!(" | Paused: {}", game.directional_drill_paused)
        } else {
            String::new()
        };
        format!(
            " | Directional drills: {} | Mud pits: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Reamer stops: {} | Cleared: {} | Boring runs: {}{}",
            game.directional_drills.len(),
            game.directional_drill_mud_pits.len(),
            game.directional_drill_drives,
            game.directional_drill_turns,
            game.directional_drill_spawns,
            game.directional_drill_drops,
            game.directional_drill_mud_pit_expiries,
            game.directional_drill_reamer_stops,
            game.directional_drill_clears,
            game.directional_drill_boring_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let hydro_excavator_str = if game.mode == crate::game::GameMode::HydroExcavator {
        let paused_str = if game.hydro_excavator_paused > 0 {
            format!(" | Paused: {}", game.hydro_excavator_paused)
        } else {
            String::new()
        };
        format!(
            " | Hydro excavators: {} | Slurry pits: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Wand stops: {} | Cleared: {} | Excavation runs: {}{}",
            game.hydro_excavators.len(),
            game.hydro_excavator_slurry_pits.len(),
            game.hydro_excavator_drives,
            game.hydro_excavator_turns,
            game.hydro_excavator_spawns,
            game.hydro_excavator_drops,
            game.hydro_excavator_slurry_pit_expiries,
            game.hydro_excavator_wand_stops,
            game.hydro_excavator_clears,
            game.hydro_excavator_excavation_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let cold_planer_str = if game.mode == crate::game::GameMode::ColdPlaner {
        let paused_str = if game.cold_planer_paused > 0 {
            format!(" | Paused: {}", game.cold_planer_paused)
        } else {
            String::new()
        };
        format!(
            " | Cold planers: {} | Milled strips: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Drum stops: {} | Cleared: {} | Milling runs: {}{}",
            game.cold_planers.len(),
            game.cold_planer_milled_strips.len(),
            game.cold_planer_drives,
            game.cold_planer_turns,
            game.cold_planer_spawns,
            game.cold_planer_drops,
            game.cold_planer_milled_strip_expiries,
            game.cold_planer_drum_stops,
            game.cold_planer_clears,
            game.cold_planer_milling_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let slipform_paver_str = if game.mode == crate::game::GameMode::SlipformPaver {
        let paused_str = if game.slipform_paver_paused > 0 {
            format!(" | Paused: {}", game.slipform_paver_paused)
        } else {
            String::new()
        };
        format!(
            " | Slipform pavers: {} | Curb sections: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Mold stops: {} | Cleared: {} | Paving runs: {}{}",
            game.slipform_pavers.len(),
            game.slipform_paver_curb_sections.len(),
            game.slipform_paver_drives,
            game.slipform_paver_turns,
            game.slipform_paver_spawns,
            game.slipform_paver_drops,
            game.slipform_paver_curb_section_expiries,
            game.slipform_paver_mold_stops,
            game.slipform_paver_clears,
            game.slipform_paver_paving_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let line_striper_str = if game.mode == crate::game::GameMode::LineStriper {
        let paused_str = if game.line_striper_paused > 0 {
            format!(" | Paused: {}", game.line_striper_paused)
        } else {
            String::new()
        };
        format!(
            " | Line stripers: {} | Paint stripes: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Spray stops: {} | Cleared: {} | Striping runs: {}{}",
            game.line_stripers.len(),
            game.line_striper_paint_stripes.len(),
            game.line_striper_drives,
            game.line_striper_turns,
            game.line_striper_spawns,
            game.line_striper_drops,
            game.line_striper_paint_stripe_expiries,
            game.line_striper_spray_stops,
            game.line_striper_clears,
            game.line_striper_striping_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let guardrail_installer_str = if game.mode == crate::game::GameMode::GuardrailInstaller {
        let paused_str = if game.guardrail_installer_paused > 0 {
            format!(" | Paused: {}", game.guardrail_installer_paused)
        } else {
            String::new()
        };
        format!(
            " | Guardrail installers: {} | Rail sections: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Post stops: {} | Cleared: {} | Fitting runs: {}{}",
            game.guardrail_installers.len(),
            game.guardrail_installer_rail_sections.len(),
            game.guardrail_installer_drives,
            game.guardrail_installer_turns,
            game.guardrail_installer_spawns,
            game.guardrail_installer_drops,
            game.guardrail_installer_rail_section_expiries,
            game.guardrail_installer_post_stops,
            game.guardrail_installer_clears,
            game.guardrail_installer_fitting_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let pothole_patcher_str = if game.mode == crate::game::GameMode::PotholePatcher {
        let paused_str = if game.pothole_patcher_paused > 0 {
            format!(" | Paused: {}", game.pothole_patcher_paused)
        } else {
            String::new()
        };
        format!(
            " | Pothole patchers: {} | Asphalt patches: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Tamp stops: {} | Cleared: {} | Patching runs: {}{}",
            game.pothole_patchers.len(),
            game.pothole_patcher_asphalt_patches.len(),
            game.pothole_patcher_drives,
            game.pothole_patcher_turns,
            game.pothole_patcher_spawns,
            game.pothole_patcher_drops,
            game.pothole_patcher_asphalt_patch_expiries,
            game.pothole_patcher_tamp_stops,
            game.pothole_patcher_clears,
            game.pothole_patcher_patching_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let crack_sealer_str = if game.mode == crate::game::GameMode::CrackSealer {
        let paused_str = if game.crack_sealer_paused > 0 {
            format!(" | Paused: {}", game.crack_sealer_paused)
        } else {
            String::new()
        };
        format!(
            " | Crack sealers: {} | Sealant strips: {} | Drives: {} | Turns: {} | Spawns: {} | Drops: {} | Expired: {} | Kettle stops: {} | Cleared: {} | Sealing runs: {}{}",
            game.crack_sealers.len(),
            game.crack_sealer_sealant_strips.len(),
            game.crack_sealer_drives,
            game.crack_sealer_turns,
            game.crack_sealer_spawns,
            game.crack_sealer_drops,
            game.crack_sealer_sealant_strip_expiries,
            game.crack_sealer_kettle_stops,
            game.crack_sealer_clears,
            game.crack_sealer_sealing_runs,
            paused_str
        )
    } else {
        String::new()
    };
    let plate_str = if game.mode == crate::game::GameMode::PressurePlates {
        format!(
            " | Plates: {} | Armed: {} | Strikes: {} | Shuffles: {} | Disarms: {}",
            game.plate_tiles.len(),
            game.armed_plates.len(),
            game.plate_strikes,
            game.plate_shuffles,
            game.plate_disarms
        )
    } else {
        String::new()
    };
    let geyser_str = if game.mode == crate::game::GameMode::Geyser {
        format!(
            " | Jets: {} | Eruptions: {}",
            game.geyser_jets.len().saturating_sub(game.geyser_vents.len()),
            game.geyser_eruptions
        )
    } else {
        String::new()
    };

    let frost_str = if game.mode == crate::game::GameMode::Permafrost {
        format!(
            " | Frost: {} | Creeps: {} | Thaws: {}",
            game.frost_tiles.len(),
            game.frost_creeps,
            game.frost_thaws
        )
    } else {
        String::new()
    };

    let thorn_str = if game.mode == crate::game::GameMode::Thornfield {
        format!(
            " | Thorns: {} | Blooms: {}",
            game.thorn_tiles.len(),
            game.thorn_blooms
        )
    } else {
        String::new()
    };
    let sinkhole_str = if game.mode == crate::game::GameMode::Sinkhole {
        format!(
            " | Pits: {} | Collapses: {}",
            game.sinkholes.len(),
            game.sinkhole_collapses
        )
    } else {
        String::new()
    };
    let domino_str = if game.mode == crate::game::GameMode::Domino {
        format!(
            " | Dominoes: {} | Waves: {} | Falls: {} | Reshuffles: {}",
            game.domino_tiles.len(),
            game.domino_waves,
            game.domino_falls,
            game.domino_reshuffles
        )
    } else {
        String::new()
    };
    let mirage_str = if game.mode == crate::game::GameMode::Mirage {
        format!(
            " | Mirage: {} | Spawns: {}",
            game.mirage_foods.len(),
            game.mirage_spawns
        )
    } else {
        String::new()
    };
    let avalanche_str = if game.mode == crate::game::GameMode::Avalanche {
        format!(
            " | Boulders: {} | Rolls: {}",
            game.boulders.len(),
            game.avalanche_rolls
        )
    } else {
        String::new()
    };
    let roller_str = if game.mode == crate::game::GameMode::Steamroller {
        let dir_arrow = if game.press_dir >= 0 { ">" } else { "<" };
        format!(
            " | Roller: {}{} | Moves: {}",
            game.press_pos, dir_arrow, game.press_moves
        )
    } else {
        String::new()
    };
    let landslide_str = if game.mode == crate::game::GameMode::Landslide {
        format!(
            " | Rocks: {} | Slides: {}",
            game.rocks.len(),
            game.landslide_rolls
        )
    } else {
        String::new()
    };
    let comet_str = if game.mode == crate::game::GameMode::Comet {
        format!(
            " | Comets: {} | Launches: {} | Deflects: {}",
            game.comets.len(),
            game.comet_launches,
            game.comet_deflections
        )
    } else {
        String::new()
    };
    let event_horizon_str = if game.mode == crate::game::GameMode::EventHorizon {
        format!(
            " | Drifts: {} | Surges: {}",
            game.event_horizon_drifts, game.event_horizon_surges
        )
    } else {
        String::new()
    };
    let infection_str = if game.mode == crate::game::GameMode::Infection {
        let names: Vec<String> = game
            .infected_ids
            .iter()
            .map(|id| {
                if *id == 1 {
                    "You".to_string()
                } else if *id == 2 {
                    "Player 2".to_string()
                } else {
                    format!("Bot {}", id.saturating_sub(2))
                }
            })
            .collect();
        format!(
            " | Infected: {} | Spreads: {}",
            if names.is_empty() {
                "-".to_string()
            } else {
                names.join(", ")
            },
            game.infection_spreads
        )
    } else {
        String::new()
    };
    let tsunami_str = if game.mode == crate::game::GameMode::Tsunami {
        if game.tsunami_warning > 0 {
            format!(" | Tsunami in {}!", game.tsunami_warning)
        } else if game.tsunami_front >= 0 {
            format!(
                " | Wave: {} | Waves: {}",
                game.tsunami_front, game.tsunami_waves
            )
        } else {
            format!(" | Waves: {}", game.tsunami_waves)
        }
    } else {
        String::new()
    };
    let belt_str = if game.mode == crate::game::GameMode::Conveyor {
        format!(
            " | Belts: {} | Shifts: {}",
            game.belt_tiles.len(),
            game.belt_shifts
        )
    } else {
        String::new()
    };
    let turret_str = if game.mode == crate::game::GameMode::TurretBattery {
        let jammed_str = if game.turret_jammed > 0 {
            format!(" | Jammed: {}", game.turret_jammed)
        } else {
            String::new()
        };
        format!(
            " | Turrets: {} | Volleys: {}{}",
            game.turrets.iter().filter(|t| t.is_enemy).count(),
            game.turret_volleys,
            jammed_str
        )
    } else {
        String::new()
    };

    let inferno_str = if game.mode == crate::game::GameMode::Inferno {
        format!(
            " | Fire: {} | Flares: {}",
            game.inferno_tiles.len(),
            game.inferno_flares
        )
    } else {
        String::new()
    };
    let mine_str = if game.mode == crate::game::GameMode::Minefield {
        format!(
            " | Mines: {} | Drops: {}",
            game.mines.len(),
            game.mine_drops
        )
    } else {
        String::new()
    };

    let warp_str = if game.mode == crate::game::GameMode::Warp {
        let reloc_str = game.warp_targets.map_or_else(String::new, |_targets| {
            format!(" | Relocate in: {}", game.warp_relocate_countdown)
        });
        format!(
            " | Warp: Relocations: {}{reloc_str}",
            game.warp_relocations
        )
    } else {
        String::new()
    };
    let hole_str = if game.mode == crate::game::GameMode::BlackHole {
        format!(
            " | Wanders: {} | Feeds: {}",
            game.singularity_wanders, game.singularity_feeds
        )
    } else {
        String::new()
    };
    let ricochet_str = if game.mode == crate::game::GameMode::Ricochet {
        format!(" | Bounces: {}", game.ricochet_bounces)
    } else {
        String::new()
    };

    let phase_str = if game.mode == crate::game::GameMode::PhaseShift {
        format!(
            " | Gates: {} | Phase: {} | Shifts: {}",
            game.phase_gates.len(),
            if game.phase_solid { "Solid" } else { "Ghost" },
            game.phase_shifts
        )
    } else {
        String::new()
    };
    draw_base_status(game, stdout, bot_str, &combo_str)?;
    for (index, line) in hud_strip.iter().enumerate() {
        let row = game.height + 1 + u16::try_from(index).unwrap_or(0);
        stdout.queue(cursor::MoveTo(0, row))?;
        write!(stdout, "{line}")?;
    }

    let electro_str = if game.mode == crate::game::GameMode::Electro {
        let electro = if game.electro_attract {
            "Attract"
        } else {
            "Repel"
        };
        let grounded = if game.electro_grounded.is_empty() {
            String::new()
        } else {
            format!(" | Grounded: {}", game.electro_grounded.len())
        };
        format!(
            " | Magnets: {} | {} | Pulses: {} | Flips: {} | Shuffles: {}{grounded}",
            game.electro_magnets.len(),
            electro,
            game.electro_pulses,
            game.electro_flips,
            game.electro_shuffles
        )
    } else {
        String::new()
    };
    let erode_str = if game.mode == crate::game::GameMode::Erosion {
        format!(
            " | Holes: {} | Crumbles: {} | Tremors: {}",
            game.erode_holes.len(),
            game.erode_crumbles,
            game.erode_tremors
        )
    } else {
        String::new()
    };
    let induction_str = if game.mode == crate::game::GameMode::Induction {
        let pull = if game.induction_attract {
            "Attract"
        } else {
            "Repel"
        };
        let shield = if game.induction_shield > 0 {
            format!(" | Shielded: {}", game.induction_shield)
        } else {
            String::new()
        };
        format!(
            " | Poles: {} | Pull: {} | Tugs: {} | Flips: {} | Relocs: {}{shield}",
            game.induction_poles.len(),
            pull,
            game.induction_tugs,
            game.induction_flips,
            game.induction_relocs
        )
    } else {
        String::new()
    };
    let blight_hud = if game.mode == crate::game::GameMode::Blight {
        format!(
            " | Blight: {} | Spreads: {} | Clears: {}",
            game.blight_tiles.len(),
            game.blight_spreads,
            game.blight_clears
        )
    } else {
        String::new()
    };
    let vault_str = if game.mode == crate::game::GameMode::Vault {
        format!(
            " | Doors: {} | Keys: {} | Unlocks: {} | Reseals: {} | Picks: {}",
            game.vault_doors.len(),
            game.vault_keys.len(),
            game.vault_unlocks,
            game.vault_reseals,
            game.vault_picks
        )
    } else {
        String::new()
    };
    let smog_str = if game.mode == crate::game::GameMode::Smog {
        format!(
            " | Smog: {} | Drifts: {} | Puffs: {} | Vents: {} | Dispersals: {}",
            game.smog_cells.len(),
            game.smog_drifts,
            game.smog_puffs,
            game.smog_vents,
            game.smog_dispersals
        )
    } else {
        String::new()
    };
    write!(
        stdout,

"{weather_str}{tod_str}{snow_str}{strikes_str}{quakes_str}{lava_str}{showers_str}{impacts_str}{tournament_str}{gusts_str}{spins_str}{tremors_str}{flares_str}{blasts_str}{sand_str}{acid_str}{puddle_str}{ice_str}{bomb_str}{singularity_str}{fire_str}{event_horizon_str}{infection_str}{inferno_str}{mine_str}{laser_grid_str}{tsunami_str}{warp_str}{well_str}{belt_str}{hole_str}{ricochet_str}{turret_str}{blaze_str}{fortress_str}{geyser_str}{thorn_str}{mirage_str}{avalanche_str}{pinball_str}{roller_str}{spike_str}{landslide_str}{phase_str}{tramp_str}{polarity_str}{blink_str}{crossfire_str}{quicksand_str}{domino_str}{magnet_str}{gale_str}{comet_str}{elev_str}{mire_bar}{tar_str}{fault_str}{electro_str}{crumble_str}{sludge_str}{flux_str}{maelstrom_str}{decay_str}{erode_str}{induction_str}{sinkhole_str}{dipole_str}{blight_hud}{lodestone_str}{oneway_str}{smog_str}{revolve_str}{resonance_str}{drawbridge_str}{lighthouse_str}{lockgate_str}{shock_str}{moat_str}{tether_str}{portcullis_str}{hourglass_str}{searchlight_str}{hive_str}{saw_str}{clockwork_str}{frost_str}{beacon_str}{pendulum_str}{vault_str}{plate_str}{roundabout_str}{cascade_str}{windmill_str}{lockdown_str}{booby_str}{hornet_str}{spider_str}{rat_str}{locust_str}{hail_str}{greenhouse_str}{crusher_str}{siren_str}{tumbleweed_str}{overgrowth_str}{knightfall_str}{train_str}{roomba_str}{mower_str}{forklift_str}{zamboni_str}{harvester_str}{bulldozer_str}{mixer_str}{garbage_str}{sweeper_str}{fire_truck_str}{ambulance_str}{police_car_str}{ice_cream_truck_str}{mail_truck_str}{tow_truck_str}{snowplow_str}{excavator_str}{crane_str}{dump_truck_str}{asphalt_paver_str}{wheel_loader_str}{skid_steer_loader_str}{backhoe_loader_str}{motor_grader_str}{water_truck_str}{fuel_tanker_str}{vacuum_truck_str}{concrete_pump_str}{pile_driver_str}{trencher_str}{scraper_str}{telehandler_str}{scissor_lift_str}{boom_lift_str}{sewer_jetter_str}{directional_drill_str}{hydro_excavator_str}{cold_planer_str}{slipform_paver_str}{line_striper_str}{guardrail_installer_str}{pothole_patcher_str}{crack_sealer_str}"
    )?;


    if !game.bosses.is_empty() {
        let total_health: u32 = game.bosses.iter().map(|b| b.health).sum();
        let total_max_health: u32 = game.bosses.iter().map(|b| b.max_health).sum();
        let boss_msg = format!(" | Bosses HP: {total_health}/{total_max_health}");
        write!(stdout, "{boss_msg}")?;
    }

    draw_powerup_status(game, stdout)?;

    let potions = game
        .stats
        .crafted_items
        .get(&crate::game::CraftableItem::SpeedPotion)
        .copied()
        .unwrap_or(0);
    let walls =
        game.stats.crafted_items.get(&crate::game::CraftableItem::IronWall).copied().unwrap_or(0);
    let apples = game
        .stats
        .crafted_items
        .get(&crate::game::CraftableItem::GoldenApple)
        .copied()
        .unwrap_or(0);
    let swords = game
        .stats
        .crafted_items
        .get(&crate::game::CraftableItem::DiamondSword)
        .copied()
        .unwrap_or(0);

    if game.stats.accessibility.narration
        && let Some(ticker) = game.announcer.hud_label()
    {
        stdout.queue(cursor::MoveTo(0, game.height + 4))?;
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        write!(stdout, "{ticker}")?;
        stdout.queue(SetForegroundColor(Color::Reset))?;
    }

    if potions > 0 || walls > 0 || apples > 0 || swords > 0 {
        stdout.queue(cursor::MoveTo(0, game.height + 3))?;
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        write!(
            stdout,
            "Items: [1]Potion: {potions} | [2]Wall: {walls} | [3]Apple: {apples} | [4]Sword: {swords}"
        )?;
    }

    Ok(())
}

fn draw_overlays<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    if game.state == GameState::GameOver {
        // Chronicle debrief (see chronicle.rs): one bounded page
        // inside the board instead of every subsystem summary
        // appended past the bottom. `C` turns the page.
        let details = game.chronicle_detail_lines();
        let pages = game
            .chronicle
            .page_count(&details, crate::game::PAGE_WIDTH);
        let lines = game
            .chronicle
            .page_lines(&details, crate::game::PAGE_WIDTH);
        let x = 1u16;
        let top = 1u16;
        let border = format!("┌{}┐", "─".repeat(38));
        let bottom = format!("└{}┘", "─".repeat(38));
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        stdout.queue(cursor::MoveTo(x, top))?;
        write!(stdout, "{border}")?;
        stdout.queue(cursor::MoveTo(x, top + 15))?;
        write!(stdout, "{bottom}")?;

        stdout.queue(SetForegroundColor(Color::Red))?;
        stdout.queue(cursor::MoveTo(x + 1, top + 1))?;
        write!(stdout, "GAME OVER")?;
        stdout.queue(SetForegroundColor(Color::White))?;
        let cause = crate::game::truncate_to_width(&game.death_message, 24);
        stdout.queue(cursor::MoveTo(x + 12, top + 1))?;
        write!(stdout, "{cause}")?;

        for row in 0..12u16 {
            stdout.queue(cursor::MoveTo(x, top + 2 + row))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "│")?;
            let line = lines
                .get(usize::from(row))
                .map_or("", String::as_str);
            stdout.queue(SetForegroundColor(if row == 0 {
                Color::Cyan
            } else if row <= 2 {
                Color::White
            } else {
                Color::Grey
            }))?;
            let padding = 38usize.saturating_sub(crate::game::display_width(line));
            write!(stdout, "{line}{}", " ".repeat(padding))?;
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            write!(stdout, "│")?;
        }

        stdout.queue(cursor::MoveTo(x, top + 14))?;
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        write!(stdout, "│")?;
        stdout.queue(SetForegroundColor(Color::Cyan))?;
        let footer = format!(
            "c page {}/{} · r retry · n new · t replay · q",
            game.chronicle.page + 1,
            pages
        );
        let padding = 38usize.saturating_sub(crate::game::display_width(&footer));
        write!(stdout, "{footer}{}", " ".repeat(padding))?;
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        write!(stdout, "│")?;
        stdout.queue(SetForegroundColor(Color::Reset))?;
    }

    if game.state == GameState::GameWon {
        let msg = "YOU WIN!";
        let msg_len = u16::try_from(msg.len()).unwrap_or(0);
        let x_pos = (game.width / 2).saturating_sub(msg_len / 2);
        let y_pos = game.height / 2;

        stdout.queue(SetForegroundColor(Color::Green))?;
        stdout.queue(cursor::MoveTo(x_pos, y_pos))?;
        write!(stdout, "{msg}")?;

        let sub_msg = "Press 'q' to quit, 'r' to restart";
        let sub_msg_len = u16::try_from(sub_msg.len()).unwrap_or(0);
        let x_sub = (game.width / 2).saturating_sub(sub_msg_len / 2);
        stdout.queue(cursor::MoveTo(x_sub, y_pos + 2))?;
        write!(stdout, "{sub_msg}")?;
        stdout.queue(SetForegroundColor(Color::Reset))?;
    }

    if game.state == GameState::Paused {
        let msg = "PAUSED";
        let msg_len = u16::try_from(msg.len()).unwrap_or(0);
        let x_pos = (game.width / 2).saturating_sub(msg_len / 2);
        let y_pos = game.height / 2;

        stdout.queue(SetForegroundColor(Color::Yellow))?;
        stdout.queue(cursor::MoveTo(x_pos, y_pos))?;
        write!(stdout, "{msg}")?;

        let sub_msg = "Press 's' to Save & Quit, 'p' to Resume";
        let sub_msg_len = u16::try_from(sub_msg.len()).unwrap_or(0);
        let x_sub = (game.width / 2).saturating_sub(sub_msg_len / 2);
        stdout.queue(cursor::MoveTo(x_sub, y_pos + 1))?;
        write!(stdout, "{sub_msg}")?;

        stdout.queue(SetForegroundColor(Color::Reset))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    fn get_expected_ansi_tail(x: u16, y: u16, msg: &str) -> String {
        let mut expected_buf = Vec::new();
        expected_buf.queue(SetForegroundColor(Color::White)).expect("Valid operation in tests");
        expected_buf.queue(cursor::MoveTo(x, y)).expect("Valid operation in tests");
        write!(expected_buf, "{msg}").expect("Valid operation in tests");
        String::from_utf8(expected_buf).expect("Valid operation in tests")
    }

    #[test]
    fn test_draw_menu() {
        let game = Game::new(
            20,
            20,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );

        let mut buf = Vec::new();
        draw_menu(&game, &mut buf).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");

        assert!(output.contains("SNAKE GAME"), "Menu should contain title");
        assert!(output.contains("> Single Player <"), "Menu should indicate selection");
        assert!(output.contains("Secondly Challenge"), "Menu should show the first page");
        assert!(!output.contains("Load Game"), "Off-screen entries should not be drawn");
        assert!(!output.contains("> Load Game <"), "Unselected items should not have brackets");
    }

    #[test]
    fn test_draw_menu_filters_entries() {
        let mut game = Game::new(
            40,
            20,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );
        game.menu_query = "hornet".to_string();
        game.menu_search_active = true;

        let mut buf = Vec::new();
        draw_menu(&game, &mut buf).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");

        assert!(output.contains("Search: hornet_"));
        assert!(output.contains("> Hornet Nest <"));
        assert!(output.contains("1-1 of 1 matches"));
        assert!(!output.contains("Single Player"));
    }

    #[test]
    fn test_draw_menu_scrolls_to_the_selection() {
        let mut game = Game::new(
            40,
            20,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );
        game.menu_selection = crate::game::MENU_ITEMS.len() - 1;

        let mut buf = Vec::new();
        draw_menu(&game, &mut buf).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");

        assert!(output.contains("> Quit <"));
        assert!(output.contains("219-230 of 230 matches"));
        assert!(!output.contains("Single Player"));
    }

    #[test]
    fn test_draw_help() {
        let game = Game::new(
            20,
            20,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );

        let mut buf = Vec::new();
        draw_help(&game, &mut buf).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");

        assert!(output.contains("HELP & CONTROLS"), "Help should contain title");
        assert!(output.contains("Arrow Keys / WASD: Move Snake"), "Help should contain controls");
        assert!(output.contains("O : Snake Body"), "Help should contain dynamic skin info");
    }

    #[test]
    fn test_draw_countdown() {
        let game = Game::new(
            20,
            20,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );

        // Test single digit (count = 3)
        let mut buf = Vec::new();
        draw_countdown(&game, &mut buf, 3).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");
        // center is width/2 (10), msg.len() is 1, so 1/2 is 0. 10 - 0 = 10.
        let expected = get_expected_ansi_tail(10, 10, "3");
        assert!(output.ends_with(&expected), "Expected output to end with drawing '3' at (10, 10)");

        // Test double digit (count = 10) to test centering subtraction
        let mut buf = Vec::new();
        draw_countdown(&game, &mut buf, 10).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");
        // msg.len() is 2, so 2/2 is 1. 10 - 1 = 9.
        let expected = get_expected_ansi_tail(9, 10, "10");
        assert!(output.ends_with(&expected), "Expected output to end with drawing '10' at (9, 10)");

        // Test count = 0
        let mut buf = Vec::new();
        draw_countdown(&game, &mut buf, 0).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");
        let expected = get_expected_ansi_tail(10, 10, "0");
        assert!(output.ends_with(&expected), "Expected output to end with drawing '0' at (10, 10)");

        // Test large width board
        let large_game = Game::new(
            100,
            100,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );
        let mut buf = Vec::new();
        draw_countdown(&large_game, &mut buf, 5).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");
        let expected = get_expected_ansi_tail(50, 50, "5");
        assert!(output.ends_with(&expected), "Expected output to center correctly on large board");

        // Test large digit (count = 12345)
        let mut buf = Vec::new();
        draw_countdown(&large_game, &mut buf, 12345).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");
        // msg.len() is 5, so 5/2 is 2. 50 - 2 = 48.
        let expected = get_expected_ansi_tail(48, 50, "12345");
        assert!(output.ends_with(&expected), "Expected output to center large digits correctly");
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn test_draw_settings() {
        let mut game = Game::new(
            40,
            20,
            false,
            '#',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );
        game.state = GameState::Settings;
        game.settings_selection = 1; // Theme selected

        let mut buf = Vec::new();
        draw_settings(&game, &mut buf).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");

        assert!(output.contains("SETTINGS"), "Settings should contain title");
        assert!(output.contains("Difficulty: Normal"), "Settings should show Difficulty");
        assert!(output.contains("> Theme: Dark <"), "Settings should indicate selected item");
        assert!(output.contains("Wrap Mode: Off"), "Settings should show Wrap Mode");
    }
}

fn draw_bounty_board<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "BOUNTY BOARD";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let stat_str = format!("Completed Bounties: {}", game.stats.completed_bounties);
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stat_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{stat_str}")?;

    if let Some(ref active) = game.stats.active_bounty {
        let active_str = format!(
            "Active Bounty: {:?} - Progress: {} / {}",
            active.b_type, active.progress, active.target
        );
        stdout.queue(SetForegroundColor(Color::Yellow))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(active_str.len()).unwrap_or(0) / 2),
            game.height / 2,
        ))?;
        write!(stdout, "{active_str}")?;

        let reward_str = format!("Reward: {} Coins", active.reward_coins);
        stdout.queue(SetForegroundColor(Color::Green))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(reward_str.len()).unwrap_or(0) / 2),
            game.height / 2 + 1,
        ))?;
        write!(stdout, "{reward_str}")?;

        let cancel_str = "Press Enter to Cancel Bounty";
        stdout.queue(SetForegroundColor(Color::Red))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(cancel_str.len()).unwrap_or(0) / 2),
            game.height / 2 + 3,
        ))?;
        write!(stdout, "{cancel_str}")?;
    } else {
        let bounties = [
            "Eat 50 Food [Reward: 500 Coins]",
            "Kill 3 Bosses [Reward: 1000 Coins]",
            "Survive 120 Seconds [Reward: 750 Coins]",
        ];

        for (i, text) in bounties.iter().enumerate() {
            if i == game.settings_selection {
                stdout.queue(SetForegroundColor(Color::Yellow))?;
                stdout.queue(cursor::MoveTo(
                    (game.width / 2)
                        .saturating_sub(u16::try_from(text.len()).unwrap_or(0) / 2)
                        .saturating_sub(2),
                    game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
                ))?;
                write!(stdout, "> {text} <")?;
            } else {
                stdout.queue(SetForegroundColor(Color::White))?;
                stdout.queue(cursor::MoveTo(
                    (game.width / 2).saturating_sub(u16::try_from(text.len()).unwrap_or(0) / 2),
                    game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
                ))?;
                write!(stdout, "{text}")?;
            }
        }
    }

    Ok(())
}

fn draw_crafting<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "CRAFTING MENU";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let wood = game.stats.inventory.get(&crate::game::Resource::Wood).copied().unwrap_or(0);
    let iron = game.stats.inventory.get(&crate::game::Resource::Iron).copied().unwrap_or(0);
    let gold = game.stats.inventory.get(&crate::game::Resource::Gold).copied().unwrap_or(0);
    let diamond = game.stats.inventory.get(&crate::game::Resource::Diamond).copied().unwrap_or(0);

    let inv_str = format!("Inventory: 🪵 {wood} | 🔗 {iron} | 💰 {gold} | 💎 {diamond}");
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(inv_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{inv_str}")?;

    let recipes = [
        (
            format!(
                "Speed Potion [3 🪵 ] (Owned: {})",
                game.stats
                    .crafted_items
                    .get(&crate::game::CraftableItem::SpeedPotion)
                    .unwrap_or(&0)
            ),
            wood >= 3,
        ),
        (
            format!(
                "Iron Wall [3 🔗 ] (Owned: {})",
                game.stats.crafted_items.get(&crate::game::CraftableItem::IronWall).unwrap_or(&0)
            ),
            iron >= 3,
        ),
        (
            format!(
                "Golden Apple [5 💰 ] (Owned: {})",
                game.stats
                    .crafted_items
                    .get(&crate::game::CraftableItem::GoldenApple)
                    .unwrap_or(&0)
            ),
            gold >= 5,
        ),
        (
            format!(
                "Diamond Sword [1 💎 ] (Owned: {})",
                game.stats
                    .crafted_items
                    .get(&crate::game::CraftableItem::DiamondSword)
                    .unwrap_or(&0)
            ),
            diamond >= 1,
        ),
    ];

    for (i, (text, can_craft)) in recipes.iter().enumerate() {
        let color = if *can_craft {
            Color::Green
        } else {
            Color::DarkGrey
        };
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(text.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "> {text} <")?;
        } else {
            stdout.queue(SetForegroundColor(color))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(text.len()).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{text}")?;
        }
    }

    let help = "Use Arrow Keys to select, SPACE to craft, Q to go back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}

fn draw_merchant_shop<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "MERCHANT SHOP";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let stat_str = format!("Your Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stat_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{stat_str}")?;

    let items = [
        "Extra Life [Cost: 500]",
        "Diamond Sword [Cost: 1000]",
        "Speed Potion [Cost: 300]",
        "Iron Wall [Cost: 100]",
    ];

    for (i, item) in items.iter().enumerate() {
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Green))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(item.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "> {item} <")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(item.len()).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{item}")?;
        }
    }

    let help = "Up/Down: Select | Space/Enter: Buy | Q/Esc: Leave";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}

fn draw_companion_camp<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "COMPANION CAMP";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let stat_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stat_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{stat_str}")?;

    let items = [
        (crate::game::CompanionType::Collector, "Collector [Collects resources/food]"),
        (crate::game::CompanionType::Fighter, "Fighter [Shoots lasers at bosses]"),
        (crate::game::CompanionType::Healer, "Healer [Drops Extra Lives periodically]"),
    ];

    for (i, (comp_type, desc)) in items.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_companions.contains(comp_type);
        let is_equipped = game.stats.equipped_companion == Some(*comp_type);

        let prefix = if is_equipped {
            "[EQUIPPED]"
        } else if is_unlocked {
            "[OWNED]"
        } else {
            "[Cost: 1000c]"
        };

        let display_text = format!("{prefix} {desc}");

        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Yellow))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2)
                    .saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2)
                    .saturating_sub(2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "> {display_text} <")?;
        } else {
            let color = if is_equipped {
                Color::Green
            } else if is_unlocked {
                Color::White
            } else {
                Color::DarkGrey
            };
            stdout.queue(SetForegroundColor(color))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{display_text}")?;
        }
    }

    let help = "Up/Down: Select | Enter: Buy/Equip | Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}

fn draw_class_select<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "CLASS SELECT";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let classes = [
        ("Warrior", crate::game::HeroClass::Warrior, "Extra Lives"),
        ("Mage", crate::game::HeroClass::Mage, "Start with Time Freeze"),
        ("Rogue", crate::game::HeroClass::Rogue, "Dodge Chance"),
        ("Paladin", crate::game::HeroClass::Paladin, "Regenerate Lives"),
        ("Necromancer", crate::game::HeroClass::Necromancer, "Resurrect dead bosses as companions"),
        ("Ranger", crate::game::HeroClass::Ranger, "Start with Sniper Companion"),
        ("Ninja", crate::game::HeroClass::Ninja, "Pass through walls"),
        (
            "Druid",
            crate::game::HeroClass::Druid,
            "Converts poison food into bonus points and ignores weather penalties",
        ),
        ("Engineer", crate::game::HeroClass::Engineer, "Periodically deploys a friendly Turret"),
    ];

    for (i, (name, class, desc)) in classes.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_classes.contains(class);
        let prefix = if game.settings_selection == i {
            ">> "
        } else {
            "   "
        };
        let status = if game.stats.equipped_class == Some(*class) {
            "[EQUIPPED]"
        } else if is_unlocked {
            "[UNLOCKED]"
        } else {
            "[500 COINS]"
        };

        let line = format!("{prefix}{name}: {desc} {status}");
        stdout.queue(SetForegroundColor(if is_unlocked {
            Color::White
        } else {
            Color::DarkGrey
        }))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            game.height / 2 - 3 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{line}")?;
    }

    let unequip_prefix = if game.settings_selection == classes.len() {
        ">> "
    } else {
        "   "
    };
    let unequip_line = format!("{unequip_prefix}Unequip Class");
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(unequip_line.len()).unwrap_or(0) / 2),
        game.height / 2 + 5,
    ))?;
    write!(stdout, "{unequip_line}")?;

    Ok(())
}

fn draw_equipment<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "EQUIPMENT";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let items = &game.stats.unlocked_equipment;
    for (i, item) in items.iter().enumerate() {
        let name = match item {
            crate::game::Equipment::SpikedHelmet => "Spiked Helmet",
            crate::game::Equipment::HeavyArmor => "Heavy Armor",
            crate::game::Equipment::SpeedTail => "Speed Tail",
            crate::game::Equipment::MagnetRing => "Magnet Ring",
        };
        let desc = match item {
            crate::game::Equipment::SpikedHelmet => "Deal 5 damage to boss & survive hit",
            crate::game::Equipment::HeavyArmor => "Ignore 1 obstacle hit per run",
            crate::game::Equipment::SpeedTail => "Faster tick rate (-10ms)",
            crate::game::Equipment::MagnetRing => "Passive Magnet effect",
        };

        let is_equipped = game.stats.equipped_gear == Some(*item);
        let prefix = if game.settings_selection == i {
            ">> "
        } else {
            "   "
        };
        let status = if is_equipped {
            "[EQUIPPED]"
        } else {
            ""
        };
        let line = format!("{prefix}{name}: {desc} {status}");

        stdout.queue(SetForegroundColor(if is_equipped {
            Color::Green
        } else {
            Color::White
        }))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            game.height / 2 - 3 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{line}")?;
    }

    let unequip_idx = items.len();
    let unequip_prefix = if game.settings_selection == unequip_idx {
        ">> "
    } else {
        "   "
    };
    let unequip_line = format!("{unequip_prefix}Unequip Gear");
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(unequip_line.len()).unwrap_or(0) / 2),
        game.height / 2 - 3 + u16::try_from(items.len()).unwrap_or(0) * 2,
    ))?;
    write!(stdout, "{unequip_line}")?;

    let help = "Up/Down: Select | Enter: Equip | Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}
fn draw_real_estate<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "REAL ESTATE OFFICE";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{coins_str}")?;

    let options = [
        ("Buy Shack (Cost: 100, Income: 1/s)", crate::game::Property::Shack),
        ("Buy Apartment (Cost: 500, Income: 6/s)", crate::game::Property::Apartment),
        ("Buy Mansion (Cost: 2000, Income: 28/s)", crate::game::Property::Mansion),
        ("Buy Skyscraper (Cost: 10000, Income: 160/s)", crate::game::Property::Skyscraper),
        ("Back", crate::game::Property::Shack),
    ];

    let start_y = game.height / 2 - 2;
    for (i, (text, prop)) in options.iter().enumerate() {
        let owned = if i < 4 {
            game.stats.properties.get(prop).copied().unwrap_or(0)
        } else {
            0
        };

        let mut display_text = if i < 4 {
            format!("{text} (Owned: {owned})")
        } else {
            text.to_string()
        };

        if i == game.settings_selection {
            display_text = format!("> {display_text} <");
            stdout.queue(SetForegroundColor(Color::Green))?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
        }

        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2),
            start_y + u16::try_from(i).unwrap_or(0),
        ))?;
        write!(stdout, "{display_text}")?;
    }
    Ok(())
}

fn draw_fishing<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "🎣 FISHING POND 🐟";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let help = if game.is_fishing {
        "Mash SPACEBAR to reel it in!"
    } else {
        "Press SPACEBAR to cast your line..."
    };
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height / 2 - 3,
    ))?;
    write!(stdout, "{help}")?;

    if game.is_fishing {
        let max_progress = 50;
        let p_bar_len = 20;
        let filled = (game.fishing_progress as usize * p_bar_len) / max_progress;
        let filled_str = "█".repeat(filled);
        let empty_str = "░".repeat(p_bar_len.saturating_sub(filled));

        let bar_str = format!("[{filled_str}{empty_str}]");

        stdout.queue(SetForegroundColor(Color::Green))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2)
                .saturating_sub(u16::try_from(bar_str.chars().count()).unwrap_or(0) / 2),
            game.height / 2 + 1,
        ))?;
        write!(stdout, "{bar_str}")?;
    } else {
        let fish_stats = format!("Caught: {:?}", game.stats.fish_caught);
        let display_len =
            u16::try_from(fish_stats.len()).unwrap_or(0).min(game.width.saturating_sub(2));
        stdout.queue(SetForegroundColor(Color::White))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(display_len / 2),
            game.height / 2 + 1,
        ))?;
        write!(stdout, "{}", &fish_stats[..display_len as usize])?;
    }

    let back = "Press 'Q' or 'ESC' to return to menu";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(back.len()).unwrap_or(0) / 2),
        game.height / 2 + 4,
    ))?;
    write!(stdout, "{back}")?;

    Ok(())
}

fn draw_battle_pass<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "BATTLE PASS";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 8,
    ))?;
    write!(stdout, "{title}")?;

    let xp_str = format!("Battle Pass XP: {}", game.stats.battle_pass_xp);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(xp_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{xp_str}")?;

    // Display 5 tiers centered around the selection
    let selection = u32::try_from(game.settings_selection).unwrap_or(0);
    let start_tier = selection.saturating_sub(2);
    let end_tier = (start_tier + 5).min(50);
    let start_tier = end_tier.saturating_sub(5); // Adjust start if at end

    for (i, tier_idx) in (start_tier..end_tier).enumerate() {
        let tier = tier_idx + 1;
        let required_xp = tier * 1000;
        let is_unlocked = game.stats.battle_pass_xp >= required_xp;
        let is_claimed = game.stats.claimed_battle_pass_tiers.contains(&tier);
        let is_selected = tier_idx == selection;

        let reward_str = if tier % 10 == 0 {
            if tier == 50 {
                "Exclusive Skin 🚀"
            } else {
                "5000 Coins"
            }
        } else if tier % 5 == 0 {
            "2000 Coins"
        } else {
            "500 Coins"
        };

        let status = if is_claimed {
            "[CLAIMED]"
        } else if is_unlocked {
            "[UNLOCKED]"
        } else {
            "[LOCKED]"
        };

        let prefix = if is_selected {
            ">> "
        } else {
            "   "
        };
        let color = if is_claimed {
            Color::DarkGrey
        } else if is_unlocked {
            if is_selected {
                Color::Cyan
            } else {
                Color::Green
            }
        } else {
            if is_selected {
                Color::White
            } else {
                Color::Red
            }
        };

        let line = format!("{prefix}Tier {tier} ({required_xp} XP) - {reward_str} {status}");
        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{line}")?;
    }

    let help_text = "Space/Enter: Claim Reward | Up/Down: Scroll | Esc/Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help_text.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help_text}")?;

    Ok(())
}

fn draw_artifact_shrine<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "ARTIFACT SHRINE";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let artifacts = [
        (crate::game::Artifact::CoinAmulet, "Coin Amulet (2x Coins)"),
        (crate::game::Artifact::LifeChalice, "Life Chalice (+1 Extra Life)"),
        (crate::game::Artifact::GhostCloak, "Ghost Cloak (10% dodge obstacle)"),
        (crate::game::Artifact::MagnetStone, "Magnet Stone"),
        (crate::game::Artifact::TimeCrystal, "Time Crystal"),
    ];

    for (i, (artifact, desc)) in artifacts.iter().enumerate() {
        let is_unlocked = game.stats.unlocked_artifacts.contains(artifact);
        let status = if is_unlocked {
            "[UNLOCKED]"
        } else {
            "[LOCKED]"
        };

        let line = format!("{desc} {status}");
        stdout.queue(SetForegroundColor(if is_unlocked {
            Color::White
        } else {
            Color::DarkGrey
        }))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(line.len()).unwrap_or(0) / 2),
            game.height / 2 - 3 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{line}")?;
    }

    let instruction = "Press ENTER to Summon (1000 Coins) - Duplicates refund 500";
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(instruction.len()).unwrap_or(0) / 2),
        game.height / 2 + 7,
    ))?;
    write!(stdout, "{instruction}")?;

    let coins = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins.len()).unwrap_or(0) / 2),
        game.height / 2 + 9,
    ))?;
    write!(stdout, "{coins}")?;

    Ok(())
}

fn draw_faction_base<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "FACTION BASE";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 6,
    ))?;
    write!(stdout, "{title}")?;

    let stat_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stat_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 4,
    ))?;
    write!(stdout, "{stat_str}")?;

    if let Some(faction) = game.stats.faction {
        let current_faction_str = format!("Current Faction: {}", faction.name());
        stdout.queue(SetForegroundColor(Color::Green))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2)
                .saturating_sub(u16::try_from(current_faction_str.len()).unwrap_or(0) / 2),
            game.height / 2 - 2,
        ))?;
        write!(stdout, "{current_faction_str}")?;

        let rep_str = format!("Reputation: {}", game.stats.faction_rep);
        stdout.queue(SetForegroundColor(Color::White))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(rep_str.len()).unwrap_or(0) / 2),
            game.height / 2,
        ))?;
        write!(stdout, "{rep_str}")?;

        let perk_str = format!("Perk: {}", faction.description());
        stdout.queue(SetForegroundColor(Color::Magenta))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(perk_str.len()).unwrap_or(0) / 2),
            game.height / 2 + 2,
        ))?;
        write!(stdout, "{perk_str}")?;

        let leave_str = "> Leave Faction <";
        stdout.queue(SetForegroundColor(Color::Red))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(leave_str.len()).unwrap_or(0) / 2),
            game.height / 2 + 5,
        ))?;
        write!(stdout, "{leave_str}")?;
    } else {
        let factions = [
            crate::game::Faction::CrimsonVipers,
            crate::game::Faction::AzureCobras,
            crate::game::Faction::EmeraldPythons,
        ];

        for (i, faction) in factions.iter().enumerate() {
            let desc = format!("{}: {}", faction.name(), faction.description());
            let prefix = if i == game.settings_selection {
                ">"
            } else {
                " "
            };
            let suffix = if i == game.settings_selection {
                "<"
            } else {
                " "
            };
            let color = if i == game.settings_selection {
                Color::Yellow
            } else {
                Color::White
            };

            let display_text = format!("{prefix} {desc} {suffix}");

            stdout.queue(SetForegroundColor(color))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(display_text.len()).unwrap_or(0) / 2),
                game.height / 2 - 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{display_text}")?;
        }
    }

    let help = "Up/Down: Select | Enter: Join/Leave | Q: Back";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help}")?;

    Ok(())
}

fn draw_quest_log<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "QUEST LOG";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        2,
    ))?;
    write!(stdout, "{title}")?;

    let mut start_y = 5;
    stdout.queue(SetForegroundColor(Color::White))?;

    if game.stats.active_quests.is_empty() {
        let msg = "No active quests.";
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2),
            start_y,
        ))?;
        write!(stdout, "{msg}")?;
        start_y += 2;
    } else {
        for quest in &game.stats.active_quests {
            let quest_str = format!(
                "{} - {} ({}/{}) - Reward: {} Coins",
                quest.name, quest.description, quest.progress, quest.target, quest.reward
            );
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(quest_str.len()).unwrap_or(0) / 2),
                start_y,
            ))?;
            write!(stdout, "{quest_str}")?;
            start_y += 1;
        }
    }

    start_y += 2;
    let completed_title = "COMPLETED QUESTS:";
    stdout.queue(SetForegroundColor(Color::Green))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(completed_title.len()).unwrap_or(0) / 2),
        start_y,
    ))?;
    write!(stdout, "{completed_title}")?;
    start_y += 1;

    if game.stats.completed_quests.is_empty() {
        let msg = "No completed quests.";
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2),
            start_y,
        ))?;
        write!(stdout, "{msg}")?;
    } else {
        for q_type in &game.stats.completed_quests {
            let msg = format!("{q_type:?}");
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2),
                start_y,
            ))?;
            write!(stdout, "{msg}")?;
            start_y += 1;
        }
    }

    let footer = "Press Q or Esc to Return";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(footer.len()).unwrap_or(0) / 2),
        game.height.saturating_sub(2),
    ))?;
    write!(stdout, "{footer}")?;

    Ok(())
}

pub fn draw_bestiary<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "BESTIARY";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        2,
    ))?;
    write!(stdout, "{title}")?;

    let bosses = [
        crate::game::BossType::Shooter,
        crate::game::BossType::Charger,
        crate::game::BossType::Spawner,
        crate::game::BossType::Teleporter,
        crate::game::BossType::Splitter,
        crate::game::BossType::Trapper,
        crate::game::BossType::Necromancer,
        crate::game::BossType::ShadowClone,
        crate::game::BossType::Mimic,
        crate::game::BossType::Puffer,
        crate::game::BossType::Juggernaut,
        crate::game::BossType::Dragon,
        crate::game::BossType::Mage,
        crate::game::BossType::Gorgon,
        crate::game::BossType::VampireLord,
        crate::game::BossType::Kraken,
        crate::game::BossType::Alchemist,
        crate::game::BossType::Phantom,
        crate::game::BossType::Engineer,
    ];

    for (i, boss) in bosses.iter().enumerate() {
        let is_selected = i == game.settings_selection;
        let kills = game.stats.bestiary.get(boss).copied().unwrap_or(0);
        let name = format!("{boss:?}");

        let color = if is_selected {
            Color::Yellow
        } else {
            Color::White
        };
        let prefix = if is_selected {
            "> "
        } else {
            "  "
        };

        let display_str = format!("{prefix}{name} - Kills: {kills}");

        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(4, 5 + u16::try_from(i).unwrap_or(0)))?;
        write!(stdout, "{display_str}")?;

        if is_selected {
            let lore = crate::game::bestiary::get_boss_lore(boss, kills);
            stdout.queue(SetForegroundColor(Color::Green))?;
            stdout.queue(cursor::MoveTo(4, 5 + u16::try_from(bosses.len()).unwrap_or(0) + 2))?;
            write!(stdout, "Lore: {lore}")?;
        }
    }

    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    let help_msg = "Press W/S to navigate | Q/Esc to go back";
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(help_msg.len()).unwrap_or(0) / 2),
        game.height - 2,
    ))?;
    write!(stdout, "{help_msg}")?;

    Ok(())
}

pub fn draw_tavern<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "THE TAVERN";
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        game.height / 2 - 5,
    ))?;
    write!(stdout, "{title}")?;

    let subtitle = "A place to rest and meet travelers";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(subtitle.len()).unwrap_or(0) / 2),
        game.height / 2 - 3,
    ))?;
    write!(stdout, "{subtitle}")?;

    let stats_str = format!("Coins: {} | Lives: {}", game.stats.coins, game.lives);
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(stats_str.len()).unwrap_or(0) / 2),
        game.height / 2 - 1,
    ))?;
    write!(stdout, "{stats_str}")?;

    // Draw recent chat logs if any
    let chat_start_y = game.height / 2 + 10;
    for (i, (msg, color)) in game.chat_log.iter().rev().take(5).enumerate() {
        let y = chat_start_y + u16::try_from(i).unwrap_or(0);
        if y < game.height {
            stdout.queue(SetForegroundColor((*color).into()))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(msg.len()).unwrap_or(0) / 2),
                y,
            ))?;
            write!(stdout, "{msg}")?;
        }
    }

    let menu_items = ["Talk to Barkeep", "Play Dice", "Rest (Restore Lives)", "Leave Tavern"];

    for (i, item) in menu_items.iter().enumerate() {
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Green))?;
            stdout.queue(cursor::MoveTo(
                game.width / 2 - 10,
                game.height / 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "> {item}")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo(
                game.width / 2 - 8,
                game.height / 2 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{item}")?;
        }
    }

    Ok(())
}

pub fn draw_black_market<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "BLACK MARKET";
    stdout.queue(SetForegroundColor(Color::DarkGrey))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        2,
    ))?;
    write!(stdout, "{title}")?;

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        4,
    ))?;
    write!(stdout, "{coins_str}")?;

    let options = [
        "1. Buy Shadow Cloak (Artifact) - 5000 Coins",
        "2. Buy Hacker Theme - 2000 Coins",
        "3. Buy Corrupted Egg - 3000 Coins",
        "4. Buy Forbidden Spell (Fireball) - 4000 Coins",
        "5. Sell Max Mana (+1000 Coins)",
        "Leave Black Market",
    ];

    for (i, option) in options.iter().enumerate() {
        let is_selected = i == game.settings_selection;
        let color = if is_selected {
            Color::Red
        } else {
            Color::DarkGrey
        };
        let prefix = if is_selected {
            "> "
        } else {
            "  "
        };

        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(option.len() + 2).unwrap_or(0) / 2),
            6 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{prefix}{option}")?;
    }

    Ok(())
}

pub fn draw_bank<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "BANK";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        2,
    ))?;
    write!(stdout, "{title}")?;

    let bank_str = format!("Bank Balance: {}", game.stats.bank_balance);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(bank_str.len()).unwrap_or(0) / 2),
        4,
    ))?;
    write!(stdout, "{bank_str}")?;

    let coins_str = format!("Coins on Hand: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::White))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        6,
    ))?;
    write!(stdout, "{coins_str}")?;

    let options = ["1. Deposit 100 Coins", "2. Withdraw 100 Coins", "Leave Bank"];

    for (i, option) in options.iter().enumerate() {
        let is_selected = i == game.settings_selection;
        let color = if is_selected {
            Color::Green
        } else {
            Color::DarkGrey
        };
        let prefix = if is_selected {
            "> "
        } else {
            "  "
        };

        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(option.len() + 2).unwrap_or(0) / 2),
            8 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{prefix}{option}")?;
    }

    Ok(())
}

pub fn draw_auction_house<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "AUCTION HOUSE";
    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(title.len()).unwrap_or(0) / 2),
        2,
    ))?;
    write!(stdout, "{title}")?;

    let coins_str = format!("Coins: {}", game.stats.coins);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(u16::try_from(coins_str.len()).unwrap_or(0) / 2),
        4,
    ))?;
    write!(stdout, "{coins_str}")?;

    let options = [
        "1. Bid on Mystery Artifact (5000 Coins)",
        "2. Bid on Rare Theme (2000 Coins)",
        "3. Bid on Epic Boss Pet (10000 Coins)",
        "Leave Auction House",
    ];

    for (i, option) in options.iter().enumerate() {
        let is_selected = i == game.settings_selection;
        let color = if is_selected {
            Color::Green
        } else {
            Color::DarkGrey
        };
        let prefix = if is_selected {
            "> "
        } else {
            "  "
        };

        stdout.queue(SetForegroundColor(color))?;
        stdout.queue(cursor::MoveTo(
            (game.width / 2).saturating_sub(u16::try_from(option.len() + 2).unwrap_or(0) / 2),
            8 + u16::try_from(i).unwrap_or(0) * 2,
        ))?;
        write!(stdout, "{prefix}{option}")?;
    }

    Ok(())
}

#[cfg(test)]
mod auction_tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn test_draw_auction_house() {
        let mut game = Game::new(
            40,
            40,
            false,
            'O',
            crate::game::Theme::Dark,
            crate::game::Difficulty::Normal,
        );
        game.settings_selection = 1;
        game.stats.coins = 9000;

        let mut buf = Vec::new();
        draw_auction_house(&game, &mut buf).expect("Valid operation in tests");
        let output = String::from_utf8(buf).expect("Valid operation in tests");

        assert!(output.contains("AUCTION HOUSE"), "Should contain title");
        assert!(output.contains("Coins: 9000"), "Should contain coins");
        assert!(output.contains("> 2. Bid on Rare Theme"), "Should highlight selected option");
    }
}

pub fn draw_gacha<W: Write>(game: &Game, stdout: &mut W) -> io::Result<()> {
    let title = "GACHA (PULL FOR RESOURCES)";
    let title_len = u16::try_from(title.len()).unwrap_or(0);

    stdout.queue(SetForegroundColor(Color::Cyan))?;
    stdout
        .queue(cursor::MoveTo((game.width / 2).saturating_sub(title_len / 2), game.height / 4))?;
    write!(stdout, "{title}")?;

    let balance_msg = format!("Coins: {}", game.stats.coins);
    let balance_len = u16::try_from(balance_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::Yellow))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(balance_len / 2),
        game.height / 4 + 2,
    ))?;
    write!(stdout, "{balance_msg}")?;

    let last_pull_msg = if game.death_message.is_empty() {
        "Press Enter to pull!".to_string()
    } else {
        format!("Last Pull: {}", game.death_message)
    };
    let last_pull_len = u16::try_from(last_pull_msg.len()).unwrap_or(0);
    stdout.queue(SetForegroundColor(Color::Magenta))?;
    stdout.queue(cursor::MoveTo(
        (game.width / 2).saturating_sub(last_pull_len / 2),
        game.height / 4 + 4,
    ))?;
    write!(stdout, "{last_pull_msg}")?;

    let options = ["1 Pull (100 Coins)", "10 Pulls (1000 Coins)", "Back to Menu"];

    for (i, opt) in options.iter().enumerate() {
        if i == game.settings_selection {
            stdout.queue(SetForegroundColor(Color::Green))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(opt.len() + 3).unwrap_or(0) / 2),
                game.height / 4 + 7 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, ">> {opt}")?;
        } else {
            stdout.queue(SetForegroundColor(Color::White))?;
            stdout.queue(cursor::MoveTo(
                (game.width / 2).saturating_sub(u16::try_from(opt.len()).unwrap_or(0) / 2),
                game.height / 4 + 7 + u16::try_from(i).unwrap_or(0) * 2,
            ))?;
            write!(stdout, "{opt}")?;
        }
    }

    Ok(())
}
