use super::{Game, GameMode, GameState};
use crate::snake::Point;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Start(GameMode),
    LoadGame,
    Open(GameState),
    OpenResetSelection(GameState),
    LevelEditor,
    Fishing,
    Quit,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuEntry {
    pub label: &'static str,
    pub action: MenuAction,
    pub keywords: &'static str,
}

impl MenuEntry {
    #[must_use]
    pub fn matches(&self, normalized_query: &str) -> bool {
        normalized_query.is_empty()
            || self.label.to_lowercase().contains(normalized_query)
            || self.keywords.to_lowercase().contains(normalized_query)
    }

    #[must_use]
    pub const fn is_playable(&self) -> bool {
        matches!(self.action, MenuAction::Start(_))
    }
}

const fn mode(label: &'static str, mode: GameMode) -> MenuEntry {
    MenuEntry {
        label,
        action: MenuAction::Start(mode),
        keywords: "game mode",
    }
}

const fn alias(label: &'static str, mode: GameMode, keywords: &'static str) -> MenuEntry {
    MenuEntry {
        label,
        action: MenuAction::Start(mode),
        keywords,
    }
}

const fn utility(label: &'static str, action: MenuAction, keywords: &'static str) -> MenuEntry {
    MenuEntry {
        label,
        action,
        keywords,
    }
}

pub const MENU_ITEMS: &[MenuEntry] = &[
    mode("Single Player", GameMode::SinglePlayer),
    alias("Secondly Challenge", GameMode::SecondlyChallenge, "challenge timed one second"),
    alias("Minutely Challenge", GameMode::MinutelyChallenge, "challenge timed one minute"),
    alias("Hourly Challenge", GameMode::HourlyChallenge, "challenge timed one hour"),
    alias("Daily Challenge", GameMode::DailyChallenge, "challenge timed daily"),
    alias("Weekly Challenge", GameMode::WeeklyChallenge, "challenge timed weekly"),
    alias("Monthly Challenge", GameMode::MonthlyChallenge, "challenge timed monthly"),
    alias("Yearly Challenge", GameMode::YearlyChallenge, "challenge timed yearly"),
    alias("Decade Challenge", GameMode::DecadeChallenge, "challenge timed decade"),
    alias("Century Challenge", GameMode::CenturyChallenge, "challenge timed century"),
    alias("Millennium Challenge", GameMode::MillenniumChallenge, "challenge timed millennium"),
    alias("Eon Challenge", GameMode::EonChallenge, "challenge timed eon"),
    alias(
        "Campaign Mode",
        GameMode::Campaign,
        "campaign expedition roguelite route map relics",
    ),
    alias("Local Multiplayer", GameMode::LocalMultiplayer, "multiplayer local versus"),
    alias("Online Multiplayer", GameMode::OnlineMultiplayer, "multiplayer online versus"),
    mode("Tournament", GameMode::Tournament),
    alias("Player vs Bot", GameMode::PlayerVsBot, "multiplayer bot pve"),
    alias("Bot vs Bot", GameMode::BotVsBot, "multiplayer bot autopilot"),
    alias("Battle Royale", GameMode::BattleRoyale, "multiplayer arena survival zone"),
    mode("Time Attack", GameMode::TimeAttack),
    mode("Survival Mode", GameMode::Survival),
    mode("Zen Mode", GameMode::Zen),
    mode("Maze Mode", GameMode::Maze),
    mode("Cave Mode", GameMode::Cave),
    mode("Dungeon Mode", GameMode::Dungeon),
    mode("Speedrun Mode", GameMode::Speedrun),
    alias("Fog Of War Mode", GameMode::FogOfWar, "visibility dark hazard"),
    mode("Evolution Mode", GameMode::Evolution),
    alias("Boss Rush Mode", GameMode::BossRush, "boss combat campaign"),
    alias("Massive Multiplayer", GameMode::MassiveMultiplayer, "mmo multiplayer bots arena"),
    mode("Mirror Mode", GameMode::Mirror),
    alias("Flood Mode", GameMode::Flood, "water weather hazard"),
    mode("Vampire Mode", GameMode::Vampire),
    mode("Gravity Mode", GameMode::Gravity),
    alias("Tron Mode", GameMode::Tron, "multiplayer trail arena"),
    alias("Zombie Mode", GameMode::Zombie, "multiplayer infection arena"),
    mode("Farmstead Mode", GameMode::Farmstead),
    alias("PacMan Mode", GameMode::PacMan, "pac-man arcade"),
    alias("Capture The Flag Mode", GameMode::CaptureTheFlag, "ctf multiplayer arena"),
    alias("Bullet Hell Mode", GameMode::BulletHell, "laser projectile hazard"),
    mode("Snake Survivor Mode", GameMode::SnakeSurvivor),
    alias("King Of The Hill Mode", GameMode::KingOfTheHill, "koth multiplayer arena zone"),
    mode("Dodgeball Mode", GameMode::Dodgeball),
    mode("Dungeon Crawler Mode", GameMode::DungeonCrawler),
    mode("Chaos Mode", GameMode::Chaos),
    mode("Miner Mode", GameMode::Miner),
    alias("Turf War Mode", GameMode::TurfWar, "multiplayer arena painting territory"),
    alias("Asteroids Mode", GameMode::Asteroids, "meteor space hazard"),
    mode("Sandbox Mode", GameMode::Sandbox),
    alias("Blizzard Mode", GameMode::Blizzard, "snow weather hazard"),
    alias("Storm Mode", GameMode::Storm, "lightning weather hazard"),
    alias("Quake Mode", GameMode::Quake, "earthquake weather hazard"),
    alias("Volcano Mode", GameMode::Volcano, "lava weather hazard"),
    alias("Tornado Mode", GameMode::Tornado, "wind weather hazard"),
    alias("Earthquake Mode", GameMode::Earthquake, "quake weather hazard"),
    alias("Meteor Shower Mode", GameMode::MeteorShower, "asteroid space hazard"),
    alias("Seismic Mode", GameMode::Seismic, "earthquake weather hazard"),
    alias("Eclipse Mode", GameMode::Eclipse, "dark visibility weather hazard"),
    alias("Sandstorm Mode", GameMode::Sandstorm, "sand weather hazard"),
    alias("Bomb Tag", GameMode::BombTag, "multiplayer arena bomb tag"),
    alias("Acid Rain Mode", GameMode::AcidRain, "rain weather hazard"),
    alias("Monsoon Mode", GameMode::Monsoon, "rain water weather hazard"),
    alias("Singularity Mode", GameMode::Singularity, "black hole gravity hazard"),
    alias("Wildfire Mode", GameMode::Wildfire, "fire weather hazard"),
    alias("Event Horizon Mode", GameMode::EventHorizon, "black hole gravity hazard"),
    alias("Infection", GameMode::Infection, "zombie contagion multiplayer arena"),
    alias("Inferno Mode", GameMode::Inferno, "fire weather hazard"),
    alias("Minefield Mode", GameMode::Minefield, "mines hazard"),
    alias("Laser Grid", GameMode::LaserGrid, "laser beam hazard"),
    alias("Tsunami Mode", GameMode::Tsunami, "water wave weather hazard"),
    alias("Warp Mode", GameMode::Warp, "portal teleport hazard"),
    alias("Gravity Well", GameMode::GravityWell, "black hole gravity hazard"),
    alias("Conveyor Mode", GameMode::Conveyor, "belt factory hazard"),
    alias("Firestorm Mode", GameMode::Firestorm, "fire weather hazard"),
    alias("Ice Rink", GameMode::IceRink, "ice slippery hazard"),
    alias("Black Hole", GameMode::BlackHole, "singularity gravity hazard"),
    alias("Ricochet Mode", GameMode::Ricochet, "bounce wall hazard"),
    alias("Turret Battery Mode", GameMode::TurretBattery, "turret laser hazard"),
    mode("Fortress Mode", GameMode::Fortress),
    alias("Spike Pit Mode", GameMode::SpikePit, "spikes trap hazard"),
    alias("Geyser Mode", GameMode::Geyser, "water steam hazard"),
    alias("Thornfield Mode", GameMode::Thornfield, "thorn trap hazard"),
    mode("Mirage Mode", GameMode::Mirage),
    mode("Pinball Mode", GameMode::Pinball),
    alias("Phase Shift Mode", GameMode::PhaseShift, "phase gate hazard"),
    alias("Trampoline Mode", GameMode::Trampoline, "bounce launch hazard"),
    alias("Polarity Mode", GameMode::Polarity, "magnet polarity hazard"),
    alias("Blink Mode", GameMode::Blink, "teleport hazard"),
    alias("Crumble Mode", GameMode::Crumble, "falling floor hazard"),
    alias("Lodestone Mode", GameMode::Lodestone, "magnet gravity hazard"),
    utility("Load Game", MenuAction::LoadGame, "save load continue utility"),
    utility("Settings", MenuAction::Open(GameState::Settings), "options utility"),
    utility("NFT Shop", MenuAction::Open(GameState::NftShop), "shop utility"),
    utility("Upgrades", MenuAction::Open(GameState::SkillTree), "skill tree progression utility"),
    utility("Statistics", MenuAction::Open(GameState::Stats), "stats utility"),
    utility("Achievements", MenuAction::Open(GameState::Achievements), "progress utility"),
    utility("Help", MenuAction::Open(GameState::Help), "controls instructions utility"),
    alias("Play Custom Level", GameMode::CustomLevel, "custom level editor game mode"),
    utility("Level Editor", MenuAction::LevelEditor, "custom map editor utility"),
    utility("Crafting", MenuAction::OpenResetSelection(GameState::Crafting), "items utility"),
    utility(
        "Bounty Board",
        MenuAction::OpenResetSelection(GameState::BountyBoard),
        "quests utility",
    ),
    utility(
        "Companion Camp",
        MenuAction::OpenResetSelection(GameState::CompanionCamp),
        "pet utility",
    ),
    utility(
        "Class Select",
        MenuAction::OpenResetSelection(GameState::ClassSelect),
        "class hero utility",
    ),
    utility("Equipment", MenuAction::OpenResetSelection(GameState::Equipment), "inventory utility"),
    utility("Casino", MenuAction::OpenResetSelection(GameState::Casino), "gacha coins utility"),
    utility(
        "Stock Market",
        MenuAction::OpenResetSelection(GameState::StockMarket),
        "stocks utility",
    ),
    utility(
        "Real Estate Office",
        MenuAction::OpenResetSelection(GameState::RealEstate),
        "property utility",
    ),
    utility(
        "Vehicle Garage",
        MenuAction::OpenResetSelection(GameState::VehicleGarage),
        "vehicle utility",
    ),
    utility("Fishing Pond", MenuAction::Fishing, "fish minigame utility"),
    utility(
        "Battle Pass",
        MenuAction::OpenResetSelection(GameState::BattlePass),
        "progress rewards utility",
    ),
    utility("Artifact Shrine", MenuAction::Open(GameState::ArtifactShrine), "artifact utility"),
    utility(
        "Pet Hatchery",
        MenuAction::OpenResetSelection(GameState::Hatchery),
        "egg companion utility",
    ),
    utility(
        "Space Port",
        MenuAction::OpenResetSelection(GameState::SpacePort),
        "planet travel utility",
    ),
    utility(
        "Faction Base",
        MenuAction::OpenResetSelection(GameState::FactionBase),
        "faction utility",
    ),
    utility(
        "Magic Academy",
        MenuAction::OpenResetSelection(GameState::MagicAcademy),
        "spells utility",
    ),
    utility("Quest Log", MenuAction::Open(GameState::QuestLog), "quests utility"),
    utility(
        "Bestiary",
        MenuAction::OpenResetSelection(GameState::Bestiary),
        "boss monsters utility",
    ),
    utility("Tavern", MenuAction::OpenResetSelection(GameState::Tavern), "barkeep dice utility"),
    utility("Black Market", MenuAction::OpenResetSelection(GameState::BlackMarket), "shop utility"),
    utility("Bank", MenuAction::OpenResetSelection(GameState::Bank), "coins savings utility"),
    utility(
        "Auction House",
        MenuAction::OpenResetSelection(GameState::AuctionHouse),
        "market utility",
    ),
    utility("Gacha", MenuAction::OpenResetSelection(GameState::Gacha), "casino random utility"),
    alias("Avalanche Mode", GameMode::Avalanche, "snow boulder hazard"),
    alias("Steamroller Mode", GameMode::Steamroller, "wall crusher hazard"),
    alias("Landslide Mode", GameMode::Landslide, "rock falling hazard"),
    alias("Crossfire Mode", GameMode::Crossfire, "laser beam hazard"),
    alias("Quicksand Mode", GameMode::Quicksand, "sand trap hazard"),
    alias("Domino Mode", GameMode::Domino, "falling chain hazard"),
    alias("Magnet Mode", GameMode::Magnet, "magnetic hazard"),
    alias("Gale Mode", GameMode::Gale, "wind weather hazard"),
    alias("Comet Mode", GameMode::Comet, "fire space hazard"),
    alias("Elevator Mode", GameMode::Elevator, "vertical transport hazard"),
    alias("Mire Mode", GameMode::Mire, "swamp tar hazard"),
    alias("Tar Pit Mode", GameMode::TarPit, "tar trap hazard"),
    alias("Faultline Mode", GameMode::Faultline, "earthquake floor hazard"),
    alias("Electro Mode", GameMode::Electro, "electric magnet hazard"),
    alias("Sludge Mode", GameMode::Sludge, "tar poison hazard"),
    alias("Flux Mode", GameMode::Flux, "magnet polarity hazard"),
    alias("Maelstrom Mode", GameMode::Maelstrom, "whirlpool water gravity hazard"),
    alias("Decay Mode", GameMode::Decay, "crumbling floor hazard"),
    alias("Erosion Mode", GameMode::Erosion, "crumbling floor hazard"),
    alias("Induction Mode", GameMode::Induction, "magnet polarity hazard"),
    alias("Sinkhole Mode", GameMode::Sinkhole, "falling floor hazard"),
    alias("Dipole Mode", GameMode::Dipole, "magnet polarity hazard"),
    alias("Blight Mode", GameMode::Blight, "infection poison hazard"),
    alias("One-Way Alley", GameMode::OneWay, "oneway signs maze hazard"),
    alias("Smog Mode", GameMode::Smog, "cloud poison weather hazard"),
    alias("Revolve Mode", GameMode::Revolve, "rotating walls hazard"),
    alias("Resonance Mode", GameMode::Resonance, "pulse ring hazard"),
    alias("Drawbridge", GameMode::Drawbridge, "gate bridge puzzle hazard"),
    alias("Lighthouse Mode", GameMode::Lighthouse, "beam light hazard"),
    alias("Lockgate Mode", GameMode::Lockgate, "gate lock puzzle hazard"),
    alias("Shockwave Mode", GameMode::Shockwave, "ring blast hazard"),
    alias("Moat Mode", GameMode::Moat, "water bridge castle hazard"),
    alias("Tether Mode", GameMode::Tether, "leash rope hazard"),
    alias("Portcullis Mode", GameMode::Portcullis, "gate castle hazard"),
    alias("Hourglass Mode", GameMode::Hourglass, "closing walls time hazard"),
    alias("Searchlight Mode", GameMode::Searchlight, "beam light hazard"),
    alias("Hive Mode", GameMode::Hive, "bee swarm hazard"),
    alias("Sawmill Mode", GameMode::Sawmill, "saw blade hazard"),
    alias("Permafrost Mode", GameMode::Permafrost, "ice frost weather hazard"),
    alias("Beacon Mode", GameMode::Beacon, "beam light hazard"),
    alias("Lockdown Mode", GameMode::Lockdown, "quarantine sector hazard"),
    alias("Pendulum Mode", GameMode::Pendulum, "swinging blade hazard"),
    alias("Clockwork Mode", GameMode::Clockwork, "gear rotating blade hazard"),
    alias("Vault Mode", GameMode::Vault, "door key puzzle hazard"),
    alias("Pressure Plates", GameMode::PressurePlates, "plate trap hazard"),
    alias("Roundabout Mode", GameMode::Roundabout, "ring road oneway hazard"),
    alias("Cascade Mode", GameMode::Cascade, "flood water weather hazard"),
    alias("Windmill Mode", GameMode::Windmill, "rotating blade hazard"),
    alias("Booby Traps", GameMode::BoobyTrap, "bomb trap hazard"),
    alias("Hornet Nest", GameMode::HornetNest, "hornet bee swarm hazard"),
    alias("Spider Web", GameMode::SpiderWeb, "spider web snare hazard"),
    alias("Rat Nest", GameMode::RatNest, "rat sewer swarm hazard"),
    alias("Locust Swarm", GameMode::LocustSwarm, "locust food devour swarm hazard"),
    alias("Hailstorm Mode", GameMode::Hailstorm, "hailstorm hail ice weather hazard"),
    alias("Greenhouse Mode", GameMode::Greenhouse, "overgrowth vine hazard"),
    alias("Crusher Mode", GameMode::Crusher, "crusher press vise walls hazard"),
    alias("Siren Song", GameMode::Siren, "siren lure song hazard"),
    alias("Tumbleweed Mode", GameMode::Tumbleweed, "tumbleweed wind rolling hazard"),
    alias("Overgrowth Mode", GameMode::Overgrowth, "vine plant nature weed hazard"),
    alias("Knightfall Mode", GameMode::Knightfall, "knight chess leap check hazard"),
    alias("Express Train", GameMode::ExpressTrain, "train railway crossing locomotive hazard"),
    alias("Roomba Rampage", GameMode::Roomba, "roomba vacuum robot cleaning hazard"),
    alias("Lawnmower Mayhem", GameMode::Lawnmower, "lawnmower mower grass garden hazard"),
    alias("Forklift Frenzy", GameMode::Forklift, "forklift warehouse crate hazard"),
    alias("Zamboni Zen", GameMode::Zamboni, "zamboni ice rink resurfacer snow hazard"),
    alias("Harvester Havoc", GameMode::Harvester, "harvester combine wheat hay bale farm hazard"),
    alias("Bulldozer Blitz", GameMode::Bulldozer, "bulldozer construction rubble site hazard dozer"),
    alias("Cement Mixer Mayhem", GameMode::CementMixer, "cement mixer concrete pour drum construction hazard"),
    alias("Garbage Truck Tussle", GameMode::GarbageTruck, "garbage truck trash dump compactor sanitation hazard"),
    alias("Street Sweeper Sweep", GameMode::StreetSweeper, "street sweeper dust pile curb brush sanitation hazard"),
    alias("Fire Truck Frenzy", GameMode::FireTruck, "fire truck water puddle hydrant hose siren hazard"),
    alias("Ambulance Rush", GameMode::Ambulance, "ambulance bandage triage hospital siren hazard"),
    alias("Police Patrol", GameMode::PoliceCar, "police car spike strip checkpoint precinct siren hazard"),
    alias("Ice Cream Truck", GameMode::IceCreamTruck, "ice cream truck cone brain freeze freezer jingle hazard"),
    alias("Mail Truck", GameMode::MailTruck, "mail truck parcel mail stop post office postmark hazard"),
    alias("Tow Truck", GameMode::TowTruck, "tow truck hook hookup impound lot winch hazard"),
    alias("Snowplow", GameMode::Snowplow, "snowplow snowbank blade salt route winter hazard"),
    alias("Excavator", GameMode::Excavator, "excavator dirt pile dig stop quarry construction hazard"),
    alias("Crane", GameMode::Crane, "crane steel beam lift stop yard construction hazard"),
    alias("Dump Truck", GameMode::DumpTruck, "dump truck gravel pile tailgate stop pit construction hazard"),
    alias("Asphalt Paver", GameMode::AsphaltPaver, "asphalt paver asphalt mat screed stop plant construction hazard"),
    alias("Wheel Loader", GameMode::WheelLoader, "wheel loader aggregate pile bucket stop stockpile construction hazard"),
    alias("Skid Steer Loader", GameMode::SkidSteerLoader, "skid steer loader topsoil pile arm stop landscaping construction hazard"),
    alias("Backhoe Loader", GameMode::BackhoeLoader, "backhoe loader spoil heap boom stop trenching construction hazard"),
    alias("Motor Grader", GameMode::MotorGrader, "motor grader windrow moldboard stop grading construction hazard"),
    alias("Water Truck", GameMode::WaterTruck, "water truck wet patch spray stop watering construction hazard"),
    alias("Fuel Tanker", GameMode::FuelTanker, "fuel tanker fuel slick hose stop refuel construction hazard"),
    alias("Vacuum Truck", GameMode::VacuumTruck, "vacuum truck sludge puddle suction stop emptying construction hazard"),
    alias("Concrete Pump", GameMode::ConcretePump, "concrete pump concrete pile boom stop hopper construction hazard"),
    alias("Pile Driver", GameMode::PileDriver, "pile driver driven stake hammer stop rig construction hazard"),
    alias("Trencher", GameMode::Trencher, "trencher open trench chain stop ditch construction hazard"),
    alias("Scraper", GameMode::Scraper, "scraper scraped strip bowl stop haul construction hazard"),
    alias("Telehandler", GameMode::Telehandler, "telehandler pallet stack fork stop lift construction hazard"),
    alias("Scissor Lift", GameMode::ScissorLift, "scissor lift toolbox guardrail stop platform construction hazard"),
    alias("Boom Lift", GameMode::BoomLift, "boom lift harness kit basket stop aerial construction hazard"),
    alias("Sewer Jetter", GameMode::SewerJetter, "sewer jetter hose coil nozzle stop jetting municipal hazard"),
    alias("Directional Drill", GameMode::DirectionalDrill, "directional drill mud pit reamer stop boring utility hazard"),
    alias("Hydro Excavator", GameMode::HydroExcavator, "hydro excavator slurry pit wand stop excavation utility hazard"),
    alias("Cold Planer", GameMode::ColdPlaner, "cold planer milled strip drum stop milling roadworks hazard"),
    alias("Slipform Paver", GameMode::SlipformPaver, "slipform paver curb section mold stop paving roadworks hazard"),
    alias("Line Striper", GameMode::LineStriper, "line striper paint stripe spray stop striping roadworks hazard"),
    alias("Guardrail Installer", GameMode::GuardrailInstaller, "guardrail installer rail section post stop fitting roadworks hazard"),
    alias("Pothole Patcher", GameMode::PotholePatcher, "pothole patcher asphalt patch tamp stop patching roadworks hazard"),
    alias("Crack Sealer", GameMode::CrackSealer, "crack sealer sealant strip kettle stop sealing roadworks hazard"),
    utility(
        "Snake Academy",
        MenuAction::Open(GameState::Academy),
        "academy tutorial lessons learn teach onboarding help utility",
    ),
    utility(
        "Seeded Run",
        MenuAction::Open(GameState::SeedEntry),
        "seed seeded run code daily retry share deterministic utility",
    ),
    utility(
        "Replay Theater",
        MenuAction::Open(GameState::ReplayTheater),
        "replay theater watch film highlights share utility",
    ),
    utility("Quit", MenuAction::Quit, "exit confirm utility"),
];

pub type MenuItem = MenuEntry;
pub const MENU_ENTRIES: &[MenuEntry] = MENU_ITEMS;
pub const MENU_ENTRY_COUNT: usize = MENU_ITEMS.len();

#[must_use]
pub fn menu_entry(index: usize) -> Option<&'static MenuItem> {
    MENU_ITEMS.get(index)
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
    game.activate_menu_action(entry.action);
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuInput {
    Up,
    Down,
    Activate,
    Search,
    Backspace,
    Escape,
    Character(char),
    Quit,
}

#[derive(Clone, Debug)]
pub struct MenuPage {
    pub items: Vec<&'static MenuItem>,
    pub start: usize,
    pub selected: usize,
    pub total: usize,
}

impl MenuPage {
    #[must_use]
    pub const fn end(&self) -> usize {
        self.start + self.items.len()
    }
}

#[must_use]
pub fn filtered_menu_items(query: &str, playable_only: bool) -> Vec<&'static MenuItem> {
    let normalized_query = query.trim().to_lowercase();
    MENU_ENTRIES
        .iter()
        .filter(|item| (!playable_only || item.is_playable()) && item.matches(&normalized_query))
        .collect()
}

#[must_use]
pub fn menu_page(query: &str, selection: usize, playable_only: bool, page_size: usize) -> MenuPage {
    let all_items = filtered_menu_items(query, playable_only);
    let total = all_items.len();
    if total == 0 {
        return MenuPage {
            items: Vec::new(),
            start: 0,
            selected: 0,
            total,
        };
    }

    let page_size = page_size.max(1);
    let selected = selection.min(total - 1);
    let start = selected.saturating_sub(page_size / 2).min(total.saturating_sub(page_size));
    let end = start.saturating_add(page_size).min(total);
    MenuPage {
        items: all_items[start..end].to_vec(),
        start,
        selected,
        total,
    }
}

impl Game {
    #[must_use]
    pub fn menu_page(&self, playable_only: bool, page_size: usize) -> MenuPage {
        menu_page(&self.menu_query, self.menu_selection, playable_only, page_size)
    }

    #[must_use]
    pub fn selected_menu_item(&self, playable_only: bool) -> Option<&'static MenuItem> {
        let items = filtered_menu_items(&self.menu_query, playable_only);
        if items.is_empty() {
            None
        } else {
            items.get(self.menu_selection.min(items.len() - 1)).copied()
        }
    }

    #[must_use]
    pub fn handle_menu_input(
        &mut self,
        input: MenuInput,
        playable_only: bool,
    ) -> Option<MenuAction> {
        match input {
            MenuInput::Up => self.move_menu_selection(true, playable_only),
            MenuInput::Down => self.move_menu_selection(false, playable_only),
            MenuInput::Activate => {
                let action = self.selected_menu_item(playable_only).map(|item| item.action);
                if action.is_some() {
                    self.menu_search_active = false;
                }
                return action;
            },
            MenuInput::Search => self.menu_search_active = true,
            MenuInput::Backspace => {
                if self.menu_search_active {
                    self.menu_query.pop();
                } else {
                    self.menu_query.clear();
                }
                self.menu_selection = 0;
            },
            MenuInput::Escape => {
                self.menu_search_active = false;
                self.menu_query.clear();
                self.menu_selection = 0;
            },
            MenuInput::Character('/') if !self.menu_search_active => {
                self.menu_search_active = true;
            },
            MenuInput::Character(character) if self.menu_search_active => {
                self.menu_query.push(character);
                self.menu_selection = 0;
            },
            MenuInput::Quit if !self.menu_search_active => return Some(MenuAction::Quit),
            MenuInput::Character(_) | MenuInput::Quit => {},
        }
        None
    }

    pub fn activate_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::Start(mode) => {
                debug_assert!(GameMode::ALL.contains(&mode), "unregistered game mode");
                if mode == GameMode::Campaign {
                    // Campaign's front door is the expedition route
                    // map; boards start from node selection.
                    self.open_expedition_map();
                } else {
                    self.mode = mode;
                    // A menu start is a fresh run; only seed entry,
                    // retry, and challenge periods lock the seed.
                    self.clear_run_seed();
                    self.reset();
                }
            },
            MenuAction::LoadGame => {
                let _ = self.load_game();
            },
            MenuAction::Open(GameState::ReplayTheater) => {
                self.open_replay_theater(GameState::Menu);
            },
            MenuAction::Open(GameState::SeedEntry) => {
                self.open_seed_entry();
            },
            MenuAction::Open(GameState::Academy) => {
                self.open_academy();
            },
            MenuAction::Open(state) => self.state = state,
            MenuAction::OpenResetSelection(state) => {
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
        self.menu_search_active = false;
        if matches!(action, MenuAction::Start(_) | MenuAction::LoadGame) {
            self.menu_query.clear();
            self.menu_selection = 0;
        }
    }

    fn move_menu_selection(&mut self, backwards: bool, playable_only: bool) {
        let item_count = filtered_menu_items(&self.menu_query, playable_only).len();
        if item_count == 0 {
            self.menu_selection = 0;
        } else if backwards {
            self.menu_selection = if self.menu_selection == 0 || self.menu_selection >= item_count {
                item_count - 1
            } else {
                self.menu_selection - 1
            };
        } else {
            self.menu_selection = if self.menu_selection >= item_count - 1 {
                0
            } else {
                self.menu_selection + 1
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::game::{Difficulty, Theme};

    fn action_for(label: &str) -> MenuAction {
        MENU_ITEMS.iter().find(|item| item.label == label).expect("catalog entry").action
    }

    fn game() -> Game {
        Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal)
    }

    fn type_query(game: &mut Game, query: &str) {
        let _ = game.handle_menu_input(MenuInput::Search, false);
        for character in query.chars() {
            let _ = game.handle_menu_input(MenuInput::Character(character), false);
        }
    }

    #[test]
    fn catalog_covers_every_entry_and_mode_exactly_once() {
        assert_eq!(MENU_ITEMS.len(), 230);
        assert_eq!(GameMode::ALL.len(), 195);
        assert_eq!(filtered_menu_items("", true).len(), GameMode::ALL.len());

        let labels: HashSet<_> = MENU_ITEMS.iter().map(|item| item.label).collect();
        assert_eq!(labels.len(), MENU_ITEMS.len());

        let mut modes = Vec::new();
        for item in MENU_ITEMS.iter().filter(|item| item.is_playable()) {
            let MenuAction::Start(mode) = item.action else {
                unreachable!();
            };
            assert!(!modes.contains(&mode), "duplicate mode: {mode:?}");
            modes.push(mode);
        }
        assert_eq!(modes.len(), GameMode::ALL.len());
        for mode in GameMode::ALL {
            assert!(modes.contains(mode), "missing menu action for {mode:?}");
        }
    }

    #[test]
    fn search_matches_labels_and_aliases_case_insensitively() {
        let hornet = filtered_menu_items("hOrNeT", false);
        assert_eq!(hornet.len(), 1);
        assert_eq!(hornet[0].label, "Hornet Nest");
        let locust = filtered_menu_items("lOcUsT", false);
        assert_eq!(locust.len(), 1);
        assert_eq!(locust[0].label, "Locust Swarm");
        assert_eq!(filtered_menu_items("koth", false)[0].label, "King Of The Hill Mode");
        assert_eq!(filtered_menu_items("mmo", false)[0].label, "Massive Multiplayer");
        assert!(filtered_menu_items("no such menu entry", false).is_empty());
    }

    #[test]
    fn playable_catalog_excludes_utilities() {
        let items = filtered_menu_items("", true);
        assert!(items.iter().all(|item| item.is_playable()));
        assert!(items.iter().any(|item| item.label == "Gravity Well"));
        assert!(items.iter().any(|item| item.label == "Play Custom Level"));
        assert!(!items.iter().any(|item| item.label == "Load Game"));
        assert!(!items.iter().any(|item| item.label == "Quit"));
    }

    #[test]
    fn pages_stay_bounded_at_both_ends() {
        let first = menu_page("", 0, false, 12);
        assert_eq!(first.start, 0);
        assert_eq!(first.selected, 0);
        assert_eq!(first.items.len(), 12);

        let last = menu_page("", usize::MAX, false, 12);
        assert_eq!(last.selected, MENU_ITEMS.len() - 1);
        assert_eq!(last.end(), MENU_ITEMS.len());
        assert!(last.start <= last.selected && last.selected < last.end());

        let empty = menu_page("no such menu entry", 50, false, 12);
        assert_eq!(empty.total, 0);
        assert!(empty.items.is_empty());
        assert_eq!(empty.end(), 0);
    }

    #[test]
    fn search_input_filters_and_escape_clears() {
        let mut game = game();
        type_query(&mut game, "hornet");
        assert!(game.menu_search_active);
        assert_eq!(game.menu_query, "hornet");
        assert_eq!(game.menu_page(false, 12).total, 1);
        assert_eq!(
            game.handle_menu_input(MenuInput::Activate, false),
            Some(MenuAction::Start(GameMode::HornetNest))
        );

        let _ = game.handle_menu_input(MenuInput::Escape, false);
        assert!(!game.menu_search_active);
        assert_eq!(game.menu_query, "");
        assert_eq!(game.menu_selection, 0);
        assert_eq!(game.menu_page(false, 12).total, MENU_ITEMS.len());
    }

    #[test]
    fn navigation_wraps_within_filtered_results() {
        let mut game = game();
        let _ = game.handle_menu_input(MenuInput::Up, false);
        assert_eq!(game.menu_selection, MENU_ITEMS.len() - 1);
        let _ = game.handle_menu_input(MenuInput::Down, false);
        assert_eq!(game.menu_selection, 0);

        type_query(&mut game, "hornet");
        let _ = game.handle_menu_input(MenuInput::Down, false);
        assert_eq!(game.menu_selection, 0);
        let _ = game.handle_menu_input(MenuInput::Backspace, false);
        assert_eq!(game.menu_query, "horne");
        assert_eq!(game.menu_selection, 0);
    }

    #[test]
    fn catalog_repairs_shifted_mode_mappings() {
        let expected = [
            ("Event Horizon Mode", GameMode::EventHorizon),
            ("Infection", GameMode::Infection),
            ("Gravity Well", GameMode::GravityWell),
            ("Conveyor Mode", GameMode::Conveyor),
            ("Ice Rink", GameMode::IceRink),
            ("Black Hole", GameMode::BlackHole),
            ("Turret Battery Mode", GameMode::TurretBattery),
            ("Lockdown Mode", GameMode::Lockdown),
            ("Pendulum Mode", GameMode::Pendulum),
            ("Clockwork Mode", GameMode::Clockwork),
            ("Hornet Nest", GameMode::HornetNest),
            ("Locust Swarm", GameMode::LocustSwarm),
            ("Greenhouse Mode", GameMode::Greenhouse),
            ("Crusher Mode", GameMode::Crusher),
            ("Tumbleweed Mode", GameMode::Tumbleweed),
            ("Overgrowth Mode", GameMode::Overgrowth),
            ("Knightfall Mode", GameMode::Knightfall),
            ("Express Train", GameMode::ExpressTrain),
            ("Roomba Rampage", GameMode::Roomba),
            ("Lawnmower Mayhem", GameMode::Lawnmower),
            ("Forklift Frenzy", GameMode::Forklift),
            ("Zamboni Zen", GameMode::Zamboni),
            ("Harvester Havoc", GameMode::Harvester),
            ("Bulldozer Blitz", GameMode::Bulldozer),
            ("Cement Mixer Mayhem", GameMode::CementMixer),
            ("Garbage Truck Tussle", GameMode::GarbageTruck),
            ("Street Sweeper Sweep", GameMode::StreetSweeper),
            ("Fire Truck Frenzy", GameMode::FireTruck),
            ("Ambulance Rush", GameMode::Ambulance),
            ("Police Patrol", GameMode::PoliceCar),
            ("Ice Cream Truck", GameMode::IceCreamTruck),
            ("Mail Truck", GameMode::MailTruck),
            ("Tow Truck", GameMode::TowTruck),
            ("Snowplow", GameMode::Snowplow),
            ("Excavator", GameMode::Excavator),
            ("Crane", GameMode::Crane),
            ("Dump Truck", GameMode::DumpTruck),
            ("Asphalt Paver", GameMode::AsphaltPaver),
            ("Wheel Loader", GameMode::WheelLoader),
            ("Skid Steer Loader", GameMode::SkidSteerLoader),
            ("Backhoe Loader", GameMode::BackhoeLoader),
            ("Motor Grader", GameMode::MotorGrader),
            ("Water Truck", GameMode::WaterTruck),
            ("Fuel Tanker", GameMode::FuelTanker),
            ("Vacuum Truck", GameMode::VacuumTruck),
            ("Concrete Pump", GameMode::ConcretePump),
            ("Pile Driver", GameMode::PileDriver),
            ("Trencher", GameMode::Trencher),
            ("Scraper", GameMode::Scraper),
            ("Telehandler", GameMode::Telehandler),
            ("Scissor Lift", GameMode::ScissorLift),
            ("Boom Lift", GameMode::BoomLift),
            ("Sewer Jetter", GameMode::SewerJetter),
            ("Directional Drill", GameMode::DirectionalDrill),
            ("Hydro Excavator", GameMode::HydroExcavator),
            ("Cold Planer", GameMode::ColdPlaner),
            ("Slipform Paver", GameMode::SlipformPaver),
            ("Line Striper", GameMode::LineStriper),
            ("Guardrail Installer", GameMode::GuardrailInstaller),
            ("Pothole Patcher", GameMode::PotholePatcher),
            ("Crack Sealer", GameMode::CrackSealer),
        ];
        for (label, mode) in expected {
            assert_eq!(action_for(label), MenuAction::Start(mode), "{label}");
        }
    }

    #[test]
    fn web_activation_uses_the_same_catalog() {
        let mut game = game();
        type_query(&mut game, "gravity well");
        let action = game.handle_menu_input(MenuInput::Activate, true);
        assert_eq!(action, Some(MenuAction::Start(GameMode::GravityWell)));
        game.activate_menu_action(action.expect("selected mode"));
        assert_eq!(game.mode, GameMode::GravityWell);
        assert_eq!(game.state, GameState::Playing);
        assert_eq!(game.menu_query, "");
        assert!(!game.menu_search_active);
    }
}
