use super::{Game, GameMode, GameState};
use crate::snake::Point;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    Mode(GameMode),
    LoadGame,
    OpenState(GameState),
    OpenStateReset(GameState),
    LevelEditor,
    Fishing,
    Quit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MenuEntry {
    pub label: &'static str,
    pub action: MenuAction,
}

const fn mode(label: &'static str, mode: GameMode) -> MenuEntry {
    MenuEntry {
        label,
        action: MenuAction::Mode(mode),
    }
}

const fn state(label: &'static str, state: GameState) -> MenuEntry {
    MenuEntry {
        label,
        action: MenuAction::OpenState(state),
    }
}

const fn state_reset(label: &'static str, state: GameState) -> MenuEntry {
    MenuEntry {
        label,
        action: MenuAction::OpenStateReset(state),
    }
}

const fn action(label: &'static str, action: MenuAction) -> MenuEntry {
    MenuEntry {
        label,
        action,
    }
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
    action("Load Game", MenuAction::LoadGame),
    state("Settings", GameState::Settings),
    state("NFT Shop", GameState::NftShop),
    state("Upgrades", GameState::SkillTree),
    state("Statistics", GameState::Stats),
    state("Achievements", GameState::Achievements),
    state("Help", GameState::Help),
    mode("Play Custom Level", GameMode::CustomLevel),
    action("Level Editor", MenuAction::LevelEditor),
    state_reset("Crafting", GameState::Crafting),
    state_reset("Bounty Board", GameState::BountyBoard),
    state_reset("Companion Camp", GameState::CompanionCamp),
    state_reset("Class Select", GameState::ClassSelect),
    state_reset("Equipment", GameState::Equipment),
    state_reset("Casino", GameState::Casino),
    state_reset("Stock Market", GameState::StockMarket),
    state_reset("Real Estate Office", GameState::RealEstate),
    state_reset("Vehicle Garage", GameState::VehicleGarage),
    action("Fishing Pond", MenuAction::Fishing),
    state_reset("Battle Pass", GameState::BattlePass),
    state("Artifact Shrine", GameState::ArtifactShrine),
    state_reset("Pet Hatchery", GameState::Hatchery),
    state_reset("Space Port", GameState::SpacePort),
    state_reset("Faction Base", GameState::FactionBase),
    state_reset("Magic Academy", GameState::MagicAcademy),
    state("Quest Log", GameState::QuestLog),
    state_reset("Bestiary", GameState::Bestiary),
    state_reset("Tavern", GameState::Tavern),
    state_reset("Black Market", GameState::BlackMarket),
    state_reset("Bank", GameState::Bank),
    state_reset("Auction House", GameState::AuctionHouse),
    state_reset("Gacha", GameState::Gacha),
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
    action("Quit", MenuAction::Quit),
];

#[must_use]
pub const fn menu_window_start_for_len(selection: usize, visible_rows: usize, len: usize) -> usize {
    if visible_rows == 0 || len <= visible_rows {
        return 0;
    }
    let selected = if selection < len {
        selection
    } else {
        len - 1
    };
    let centered = selected.saturating_sub(visible_rows / 2);
    let max_start = len - visible_rows;
    if centered < max_start {
        centered
    } else {
        max_start
    }
}

#[must_use]
pub const fn menu_window_start(selection: usize, visible_rows: usize) -> usize {
    menu_window_start_for_len(selection, visible_rows, MENU_ENTRIES.len())
}

impl Game {
    #[must_use]
    pub fn selected_menu_entry(&self) -> Option<&'static MenuEntry> {
        MENU_ENTRIES.get(self.menu_selection)
    }

    pub const fn select_next_menu_entry(&mut self) {
        if MENU_ENTRIES.is_empty() {
            self.menu_selection = 0;
            return;
        }
        self.menu_selection = match self.menu_selection.checked_add(1) {
            Some(next) if next < MENU_ENTRIES.len() => next,
            _ => 0,
        };
    }

    pub const fn select_previous_menu_entry(&mut self) {
        if MENU_ENTRIES.is_empty() {
            self.menu_selection = 0;
            return;
        }
        self.menu_selection =
            if self.menu_selection == 0 || self.menu_selection >= MENU_ENTRIES.len() {
                MENU_ENTRIES.len() - 1
            } else {
                self.menu_selection - 1
            };
    }

    pub fn activate_menu_selection(&mut self) {
        let Some(entry) = self.selected_menu_entry().copied() else {
            return;
        };
        match entry.action {
            MenuAction::Mode(mode) => {
                self.mode = mode;
                self.reset();
            },
            MenuAction::LoadGame => {
                let _ = self.load_game();
            },
            MenuAction::OpenState(state) => {
                self.state = state;
            },
            MenuAction::OpenStateReset(state) => {
                self.state = state;
                self.settings_selection = 0;
            },
            MenuAction::LevelEditor => {
                self.state = GameState::LevelEditor;
                self.editor_cursor = Some(Point {
                    x: self.width / 2,
                    y: self.height / 2,
                });
                self.obstacles.clear();
            },
            MenuAction::Fishing => {
                self.state = GameState::Fishing;
                self.settings_selection = 0;
                self.is_fishing = false;
                self.fishing_progress = 0;
            },
            MenuAction::Quit => {
                self.previous_state = Some(GameState::Menu);
                self.state = GameState::ConfirmQuit;
            },
        }
    }
}
