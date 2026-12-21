use super::{Game, GameMode, GameState};
use crate::snake::Point;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Start(GameMode),
    LoadGame,
    Open(GameState),
    LevelEditor,
    Fishing,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    pub label: &'static str,
    pub action: MenuAction,
    reset_selection: bool,
}

impl MenuEntry {
    const fn new(label: &'static str, action: MenuAction) -> Self {
        Self {
            label,
            action,
            reset_selection: false,
        }
    }

    const fn fresh(label: &'static str, action: MenuAction) -> Self {
        Self {
            label,
            action,
            reset_selection: true,
        }
    }
}

const fn mode(label: &'static str, mode: GameMode) -> MenuEntry {
    MenuEntry::new(label, MenuAction::Start(mode))
}

const fn screen(label: &'static str, state: GameState) -> MenuEntry {
    MenuEntry::new(label, MenuAction::Open(state))
}

const fn fresh_screen(label: &'static str, state: GameState) -> MenuEntry {
    MenuEntry::fresh(label, MenuAction::Open(state))
}

pub const MENU_ENTRIES: &[MenuEntry] = &[
    mode("Single Player", GameMode::SinglePlayer),
    mode("Secondly Challenge", GameMode::SecondlyChallenge),
    mode("Minutely Challenge", GameMode::MinutelyChallenge),
    mode("Hourly Challenge", GameMode::HourlyChallenge),
    mode("Daily Challenge", GameMode::DailyChallenge),
    mode("Weekly Challenge", GameMode::WeeklyChallenge),
    mode("Monthly Challenge", GameMode::MonthlyChallenge),
    mode("Yearly Challenge", GameMode::YearlyChallenge),
    mode("Decade Challenge", GameMode::DecadeChallenge),
    mode("Century Challenge", GameMode::CenturyChallenge),
    mode("Millennium Challenge", GameMode::MillenniumChallenge),
    mode("Eon Challenge", GameMode::EonChallenge),
    mode("Campaign Mode", GameMode::Campaign),
    mode("Local Multiplayer", GameMode::LocalMultiplayer),
    mode("Online Multiplayer", GameMode::OnlineMultiplayer),
    mode("Tournament", GameMode::Tournament),
    mode("Player vs Bot", GameMode::PlayerVsBot),
    mode("Bot vs Bot", GameMode::BotVsBot),
    mode("Battle Royale", GameMode::BattleRoyale),
    mode("Time Attack", GameMode::TimeAttack),
    mode("Survival Mode", GameMode::Survival),
    mode("Zen Mode", GameMode::Zen),
    mode("Maze Mode", GameMode::Maze),
    mode("Cave Mode", GameMode::Cave),
    mode("Dungeon Mode", GameMode::Dungeon),
    mode("Speedrun Mode", GameMode::Speedrun),
    mode("Fog Of War Mode", GameMode::FogOfWar),
    mode("Evolution Mode", GameMode::Evolution),
    mode("Boss Rush Mode", GameMode::BossRush),
    mode("Massive Multiplayer", GameMode::MassiveMultiplayer),
    mode("Mirror Mode", GameMode::Mirror),
    mode("Flood Mode", GameMode::Flood),
    mode("Vampire Mode", GameMode::Vampire),
    mode("Gravity Mode", GameMode::Gravity),
    mode("Tron Mode", GameMode::Tron),
    mode("Zombie Mode", GameMode::Zombie),
    mode("Farmstead Mode", GameMode::Farmstead),
    mode("PacMan Mode", GameMode::PacMan),
    mode("Capture The Flag Mode", GameMode::CaptureTheFlag),
    mode("Bullet Hell Mode", GameMode::BulletHell),
    mode("Snake Survivor Mode", GameMode::SnakeSurvivor),
    mode("King Of The Hill Mode", GameMode::KingOfTheHill),
    mode("Dodgeball Mode", GameMode::Dodgeball),
    mode("Dungeon Crawler Mode", GameMode::DungeonCrawler),
    mode("Chaos Mode", GameMode::Chaos),
    mode("Miner Mode", GameMode::Miner),
    mode("Turf War Mode", GameMode::TurfWar),
    mode("Asteroids Mode", GameMode::Asteroids),
    mode("Sandbox Mode", GameMode::Sandbox),
    mode("Blizzard Mode", GameMode::Blizzard),
    mode("Storm Mode", GameMode::Storm),
    mode("Quake Mode", GameMode::Quake),
    mode("Volcano Mode", GameMode::Volcano),
    mode("Tornado Mode", GameMode::Tornado),
    mode("Earthquake Mode", GameMode::Earthquake),
    mode("Meteor Shower Mode", GameMode::MeteorShower),
    mode("Seismic Mode", GameMode::Seismic),
    mode("Eclipse Mode", GameMode::Eclipse),
    mode("Sandstorm Mode", GameMode::Sandstorm),
    mode("Bomb Tag", GameMode::BombTag),
    mode("Acid Rain Mode", GameMode::AcidRain),
    mode("Monsoon Mode", GameMode::Monsoon),
    mode("Singularity Mode", GameMode::Singularity),
    mode("Wildfire Mode", GameMode::Wildfire),
    mode("Event Horizon Mode", GameMode::EventHorizon),
    mode("Infection", GameMode::Infection),
    mode("Inferno Mode", GameMode::Inferno),
    mode("Minefield Mode", GameMode::Minefield),
    mode("Laser Grid", GameMode::LaserGrid),
    mode("Tsunami Mode", GameMode::Tsunami),
    mode("Warp Mode", GameMode::Warp),
    mode("Gravity Well", GameMode::GravityWell),
    mode("Conveyor Mode", GameMode::Conveyor),
    mode("Firestorm Mode", GameMode::Firestorm),
    mode("Ice Rink", GameMode::IceRink),
    mode("Black Hole", GameMode::BlackHole),
    mode("Ricochet Mode", GameMode::Ricochet),
    mode("Turret Battery Mode", GameMode::TurretBattery),
    mode("Fortress Mode", GameMode::Fortress),
    mode("Spike Pit Mode", GameMode::SpikePit),
    mode("Geyser Mode", GameMode::Geyser),
    mode("Thornfield Mode", GameMode::Thornfield),
    mode("Mirage Mode", GameMode::Mirage),
    mode("Pinball Mode", GameMode::Pinball),
    mode("Phase Shift Mode", GameMode::PhaseShift),
    mode("Trampoline Mode", GameMode::Trampoline),
    mode("Polarity Mode", GameMode::Polarity),
    mode("Blink Mode", GameMode::Blink),
    mode("Crumble Mode", GameMode::Crumble),
    mode("Lodestone Mode", GameMode::Lodestone),
    MenuEntry::new("Load Game", MenuAction::LoadGame),
    screen("Settings", GameState::Settings),
    screen("NFT Shop", GameState::NftShop),
    screen("Upgrades", GameState::SkillTree),
    screen("Statistics", GameState::Stats),
    screen("Achievements", GameState::Achievements),
    screen("Help", GameState::Help),
    mode("Play Custom Level", GameMode::CustomLevel),
    MenuEntry::new("Level Editor", MenuAction::LevelEditor),
    fresh_screen("Crafting", GameState::Crafting),
    fresh_screen("Bounty Board", GameState::BountyBoard),
    fresh_screen("Companion Camp", GameState::CompanionCamp),
    fresh_screen("Class Select", GameState::ClassSelect),
    fresh_screen("Equipment", GameState::Equipment),
    fresh_screen("Casino", GameState::Casino),
    fresh_screen("Stock Market", GameState::StockMarket),
    fresh_screen("Real Estate Office", GameState::RealEstate),
    fresh_screen("Vehicle Garage", GameState::VehicleGarage),
    MenuEntry::fresh("Fishing Pond", MenuAction::Fishing),
    fresh_screen("Battle Pass", GameState::BattlePass),
    screen("Artifact Shrine", GameState::ArtifactShrine),
    fresh_screen("Pet Hatchery", GameState::Hatchery),
    fresh_screen("Space Port", GameState::SpacePort),
    fresh_screen("Faction Base", GameState::FactionBase),
    fresh_screen("Magic Academy", GameState::MagicAcademy),
    screen("Quest Log", GameState::QuestLog),
    fresh_screen("Bestiary", GameState::Bestiary),
    fresh_screen("Tavern", GameState::Tavern),
    fresh_screen("Black Market", GameState::BlackMarket),
    fresh_screen("Bank", GameState::Bank),
    fresh_screen("Auction House", GameState::AuctionHouse),
    fresh_screen("Gacha", GameState::Gacha),
    mode("Avalanche Mode", GameMode::Avalanche),
    mode("Steamroller Mode", GameMode::Steamroller),
    mode("Landslide Mode", GameMode::Landslide),
    mode("Crossfire Mode", GameMode::Crossfire),
    mode("Quicksand Mode", GameMode::Quicksand),
    mode("Domino Mode", GameMode::Domino),
    mode("Magnet Mode", GameMode::Magnet),
    mode("Gale Mode", GameMode::Gale),
    mode("Comet Mode", GameMode::Comet),
    mode("Elevator Mode", GameMode::Elevator),
    mode("Mire Mode", GameMode::Mire),
    mode("Tar Pit Mode", GameMode::TarPit),
    mode("Faultline Mode", GameMode::Faultline),
    mode("Electro Mode", GameMode::Electro),
    mode("Sludge Mode", GameMode::Sludge),
    mode("Flux Mode", GameMode::Flux),
    mode("Maelstrom Mode", GameMode::Maelstrom),
    mode("Decay Mode", GameMode::Decay),
    mode("Erosion Mode", GameMode::Erosion),
    mode("Induction Mode", GameMode::Induction),
    mode("Sinkhole Mode", GameMode::Sinkhole),
    mode("Dipole Mode", GameMode::Dipole),
    mode("Blight Mode", GameMode::Blight),
    mode("One-Way Alley", GameMode::OneWay),
    mode("Smog Mode", GameMode::Smog),
    mode("Revolve Mode", GameMode::Revolve),
    mode("Resonance Mode", GameMode::Resonance),
    mode("Drawbridge", GameMode::Drawbridge),
    mode("Lighthouse Mode", GameMode::Lighthouse),
    mode("Lockgate Mode", GameMode::Lockgate),
    mode("Shockwave Mode", GameMode::Shockwave),
    mode("Moat Mode", GameMode::Moat),
    mode("Tether Mode", GameMode::Tether),
    mode("Portcullis Mode", GameMode::Portcullis),
    mode("Hourglass Mode", GameMode::Hourglass),
    mode("Searchlight Mode", GameMode::Searchlight),
    mode("Hive Mode", GameMode::Hive),
    mode("Sawmill Mode", GameMode::Sawmill),
    mode("Permafrost Mode", GameMode::Permafrost),
    mode("Beacon Mode", GameMode::Beacon),
    mode("Lockdown Mode", GameMode::Lockdown),
    mode("Pendulum Mode", GameMode::Pendulum),
    mode("Clockwork Mode", GameMode::Clockwork),
    mode("Vault Mode", GameMode::Vault),
    mode("Pressure Plates", GameMode::PressurePlates),
    mode("Roundabout Mode", GameMode::Roundabout),
    mode("Cascade Mode", GameMode::Cascade),
    mode("Windmill Mode", GameMode::Windmill),
    mode("Booby Traps", GameMode::BoobyTrap),
    mode("Hornet Nest", GameMode::HornetNest),
    MenuEntry::new("Quit", MenuAction::Quit),
];

pub const MENU_ENTRY_COUNT: usize = MENU_ENTRIES.len();

#[must_use]
pub fn menu_entry(index: usize) -> Option<&'static MenuEntry> {
    MENU_ENTRIES.get(index)
}

#[must_use]
pub const fn next_selection(current: usize) -> usize {
    if MENU_ENTRY_COUNT == 0 || current >= MENU_ENTRY_COUNT - 1 {
        0
    } else {
        current + 1
    }
}

#[must_use]
pub const fn previous_selection(current: usize) -> usize {
    if MENU_ENTRY_COUNT == 0 {
        0
    } else if current == 0 || current >= MENU_ENTRY_COUNT {
        MENU_ENTRY_COUNT - 1
    } else {
        current - 1
    }
}

#[must_use]
pub fn activate(game: &mut Game, index: usize) -> bool {
    let Some(entry) = menu_entry(index) else {
        return false;
    };
    match entry.action {
        MenuAction::Start(mode) => {
            game.mode = mode;
            game.reset();
        },
        MenuAction::LoadGame => {
            let _ = game.load_game();
        },
        MenuAction::Open(state) => {
            game.state = state;
            if entry.reset_selection {
                game.settings_selection = 0;
            }
        },
        MenuAction::LevelEditor => {
            game.state = GameState::LevelEditor;
            game.editor_cursor = Some(Point {
                x: game.width / 2,
                y: game.height / 2,
            });
            game.obstacles.clear();
        },
        MenuAction::Fishing => {
            game.state = GameState::Fishing;
            game.settings_selection = 0;
            game.is_fishing = false;
            game.fishing_progress = 0;
        },
        MenuAction::Quit => {
            game.previous_state = Some(GameState::Menu);
            game.state = GameState::ConfirmQuit;
        },
    }
    true
}
