#![allow(clippy::struct_excessive_bools)]
use super::{
    Boss, Boulder, Comet, Companion, Deserialize, Difficulty, Direction, GameMode, Goblin, HashSet,
    InGameUpgrade, LandslideRock, Laser, Meteor, Pendulum, Point, DipolePol, PowerUp, SawBlade,
    Serialize, Snake, Theme, Tournament, Weather, default_campaign_level, default_gale_dir, default_lives,
    default_skin, default_wrap_mode,
};
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    #[serde(default)]
    pub mode: GameMode,
    pub snake: Snake,
    #[serde(default)]
    pub player2: Option<Snake>,
    #[serde(default)]
    pub bots: Vec<Snake>,
    #[serde(default)]
    pub bots_autopilot_paths: Vec<Vec<Point>>,
    pub food: Point,
    pub obstacles: HashSet<Point>,
    pub score: u32,
    #[serde(default)]
    pub bonus_food: Option<(Point, u64)>,
    #[serde(default)]
    pub poison_food: Option<(Point, u64)>,
    #[serde(default)]
    pub power_up: Option<PowerUp>,
    #[serde(default = "default_lives")]
    pub lives: u32,
    #[serde(default)]
    pub difficulty: Difficulty,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default = "default_wrap_mode")]
    pub wrap_mode: bool,
    #[serde(default = "default_skin")]
    pub skin: char,
    #[serde(default)]
    pub auto_pilot: bool,
    #[serde(default)]
    pub used_bot_this_session: bool,
    #[serde(default)]
    pub food_eaten_session: u32,
    #[serde(default = "default_campaign_level")]
    pub campaign_level: u32,
    #[serde(default)]
    pub safe_zone_margin: u16,
    #[serde(default)]
    pub combo: u32,
    #[serde(default)]
    pub director: super::RunDirector,
    #[serde(default)]
    pub arena: super::ArenaDirector,
    #[serde(default)]
    pub biome: super::BiomeDirector,
    #[serde(default)]
    pub danger: super::DangerSense,
    #[serde(default)]
    pub momentum: super::Momentum,
    #[serde(default)]
    pub tempo: super::Tempo,
    #[serde(default)]
    pub forage: super::ForageEngine,
    #[serde(default)]
    pub remnant: super::RemnantEngine,
    #[serde(default)]
    pub coilcraft: super::Coilcraft,
    #[serde(default)]
    pub decision_deck: super::DecisionDeck,
    #[serde(default)]
    pub hud_focus: super::HudFocus,
    #[serde(default)]
    pub wayfinder: super::Wayfinder,
    #[serde(default)]
    pub reflex: super::Reflex,
    #[serde(default)]
    pub territory: super::Territory,
    #[serde(default)]
    pub hunt: super::HuntEngine,
    #[serde(default)]
    pub season: super::SeasonEngine,
    #[serde(default)]
    pub digestion: super::DigestionEngine,
    #[serde(default)]
    pub calm: super::CalmEngine,
    #[serde(default)]
    pub input: super::InputEngine,
    #[serde(default)]
    pub shadow: super::ShadowEngine,
    #[serde(default)]
    pub conductor: super::ConductorEngine,
    #[serde(default)]
    pub serpent: super::SerpentEngine,
    #[serde(default)]
    pub chronicle: super::ChronicleEngine,
    #[serde(default)]
    pub scent: super::ScentEngine,
    #[serde(default)]
    pub terrain: super::TerrainEngine,
    #[serde(default)]
    pub water: super::WaterEngine,
    #[serde(default)]
    pub flora: super::FloraEngine,
    #[serde(default)]
    pub boss_scent: super::BossScent,
    #[serde(default)]
    pub wind: super::WindEngine,
    #[serde(default)]
    pub thermal: super::ThermalEngine,
    #[serde(default)]
    pub echo: super::EchoEngine,
    #[serde(default)]
    pub decay: super::DecayEngine,
    #[serde(default)]
    pub fire: super::FireEngine,
    #[serde(default)]
    pub mycelium: super::MyceliumEngine,
    #[serde(default)]
    pub pollinator: super::PollinatorEngine,
    #[serde(default)]
    pub aviary: super::AviaryEngine,
    #[serde(default)]
    pub burrow: super::BurrowEngine,
    #[serde(default)]
    pub dew: super::DewEngine,
    #[serde(default)]
    pub firefly: super::FireflyEngine,
    #[serde(default)]
    pub tide: super::TideEngine,
    #[serde(default)]
    pub butterfly: super::ButterflyEngine,
    #[serde(default)]
    pub frog: super::FrogEngine,
    #[serde(default)]
    pub dragonfly: super::DragonflyEngine,
    #[serde(default)]
    pub snail: super::SnailEngine,
    #[serde(default)]
    pub hedgehog: super::HedgehogEngine,
    #[serde(default)]
    pub raccoon: super::RaccoonEngine,
    #[serde(default)]
    pub skunk: super::SkunkEngine,
    #[serde(default)]
    pub opossum: super::OpossumEngine,
    #[serde(default)]
    pub porcupine: super::PorcupineEngine,
    #[serde(default)]
    pub armadillo: super::ArmadilloEngine,
    #[serde(default)]
    pub platypus: super::PlatypusEngine,
    #[serde(default)]
    pub pangolin: super::PangolinEngine,
    #[serde(default)]
    pub chameleon: super::ChameleonEngine,
    #[serde(default)]
    pub axolotl: super::AxolotlEngine,
    #[serde(default)]
    pub capybara: super::CapybaraEngine,
    #[serde(default)]
    pub meerkat: super::MeerkatEngine,
    #[serde(default)]
    pub kangaroo: super::KangarooEngine,
    #[serde(default)]
    pub wombat: super::WombatEngine,
    #[serde(default)]
    pub echidna: super::EchidnaEngine,
    #[serde(default)]
    pub koala: super::KoalaEngine,
    #[serde(default)]
    pub bilby: super::BilbyEngine,
    #[serde(default)]
    pub quokka: super::QuokkaEngine,
    #[serde(default)]
    pub sugar_glider: super::SugarGliderEngine,
    #[serde(default)]
    pub devil: super::DevilEngine,
    #[serde(default)]
    pub numbat: super::NumbatEngine,
    #[serde(default)]
    pub quoll: super::QuollEngine,
    #[serde(default)]
    pub bandicoot: super::BandicootEngine,
    #[serde(default)]
    pub cricket: super::CricketEngine,
    #[serde(default)]
    pub owl: super::OwlEngine,
    #[serde(default)]
    pub deer: super::DeerEngine,
    #[serde(default)]
    pub fox: super::FoxEngine,
    #[serde(default)]
    pub rabbit: super::RabbitEngine,
    #[serde(default)]
    pub trophic: super::TrophicEngine,
    #[serde(default)]
    pub frost: super::FrostEngine,
    #[serde(default)]
    pub beaver: super::BeaverEngine,
    #[serde(default)]
    pub aurora: super::AuroraEngine,
    #[serde(default)]
    pub badger: super::BadgerEngine,
    #[serde(default)]
    pub bat: super::BatEngine,
    #[serde(default)]
    pub otter: super::OtterEngine,
    #[serde(default)]
    pub wolf: super::WolfEngine,
    #[serde(default)]
    pub lynx: super::LynxEngine,
    #[serde(default)]
    pub bear: super::BearEngine,
    #[serde(default)]
    pub squirrel: super::SquirrelEngine,
    #[serde(default)]
    pub mole: super::MoleEngine,
    #[serde(default)]
    pub crane: super::CraneEngine,
    #[serde(default)]
    pub weasel: super::WeaselEngine,
    #[serde(default)]
    pub boar: super::BoarEngine,
    #[serde(default)]
    pub ant: super::AntEngine,
    #[serde(default)]
    pub heron: super::HeronEngine,
    #[serde(default)]
    pub ghost: super::GhostRival,
    #[serde(default)]
    pub contracts: super::ContractDirector,
    #[serde(default)]
    pub rivals: super::RivalDirector,
    #[serde(default)]
    pub expedition: super::ExpeditionRun,
    #[serde(default)]
    pub expedition_progress: super::ExpeditionProgress,
    #[serde(default)]
    pub last_food_time: Option<u64>,
    #[serde(default)]
    pub lasers: Vec<Laser>,
    #[serde(default)]
    pub boss: Option<Boss>,
    #[serde(default)]
    pub bosses: Vec<Boss>,
    #[serde(default)]
    pub portals: Option<(Point, Point)>,
    #[serde(default)]
    pub weather: Weather,
    #[serde(default)]
    pub lightning_column: Option<u16>,
    #[serde(default)]
    pub mines: HashSet<Point>,
    #[serde(default)]
    pub black_hole: Option<Point>,
    #[serde(default)]
    pub meteors: Vec<Meteor>,
    #[serde(default)]
    pub boulders: Vec<Boulder>,
    #[serde(default)]
    pub avalanche_rolls: u32,
    #[serde(default)]
    pub goblin: Option<Goblin>,
    #[serde(default)]
    pub xp: u32,
    #[serde(default = "default_player_level")]
    pub player_level: u32,
    #[serde(default = "default_xp_to_next_level")]
    pub xp_to_next_level: u32,
    #[serde(default)]
    pub in_game_upgrades: std::collections::HashMap<InGameUpgrade, u32>,
    #[serde(default)]
    pub level_up_options: Vec<InGameUpgrade>,
    #[serde(default)]
    pub level_up_selection: usize,
    #[serde(default)]
    pub companion: Option<Companion>,
    #[serde(default)]
    pub equipment_boxes: Vec<Point>,
    #[serde(default)]
    pub fishing_timer: u32,
    #[serde(default)]
    pub fishing_progress: u32,
    #[serde(default)]
    pub is_fishing: bool,
    #[serde(default, with = "super::map_as_pairs")]
    pub eggs_on_board: std::collections::HashMap<crate::snake::Point, crate::game::EggType>,
    #[serde(default)]
    pub paladin_life_timer: u32,
    #[serde(default)]
    pub engineer_turret_timer: u32,
    #[serde(default)]
    pub mana: u32,
    #[serde(default)]
    pub max_mana: u32,
    #[serde(default)]
    pub time_of_day: crate::game::TimeOfDay,
    #[serde(default)]
    pub tick_counter: u32,
    /// Monotonic sim tick (see `seed.rs`); older saves lack it.
    #[serde(default)]
    pub sim_tick: u64,
    #[serde(default)]
    pub p1_flag: Option<Point>,
    #[serde(default)]
    pub p2_flag: Option<Point>,
    #[serde(default)]
    pub p1_has_flag: bool,
    #[serde(default)]
    pub p2_has_flag: bool,
    #[serde(default)]
    pub p1_score: u32,
    #[serde(default)]
    pub p2_score: u32,
    pub koth_zone: Option<Point>,
    #[serde(default)]
    pub xp_gems: HashSet<Point>,
    #[serde(default, with = "super::map_as_pairs")]
    pub dungeon_grid: std::collections::HashMap<(i32, i32), crate::game::dungeon::DungeonRoom>,
    #[serde(default)]
    pub current_room_coords: (i32, i32),
    #[serde(default, with = "super::map_as_pairs")]
    pub painted_tiles: std::collections::HashMap<Point, u8>,
    #[serde(default)]
    pub match_time: u32,
    #[serde(default)]
    pub snow_tiles: HashSet<Point>,
    #[serde(default)]
    pub sand_tiles: HashSet<Point>,
    #[serde(default)]
    pub sand_drifts: u32,
    #[serde(default)]
    pub storm_strikes: u32,
    #[serde(default)]
    pub quake_count: u32,
    #[serde(default)]
    pub fortress_walls: HashSet<Point>,
    #[serde(default)]
    pub fortress_depth: u16,
    #[serde(default)]
    pub fortress_rings: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub spike_tiles: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub spike_vents: Vec<Point>,
    #[serde(default)]
    pub spike_warnings: HashSet<Point>,
    #[serde(default)]
    pub spike_eruptions: u32,
    #[serde(default)]
    pub press_cells: HashSet<Point>,
    #[serde(default)]
    pub press_pos: u16,
    #[serde(default)]
    pub press_dir: i8,
    #[serde(default)]
    pub press_moves: u32,
    #[serde(default)]
    pub pinball_bumpers: HashSet<Point>,
    #[serde(default)]
    pub pinball_bumps: u32,
    #[serde(default)]
    pub pinball_relocations: u32,
    #[serde(default)]
    pub tramp_pads: HashSet<Point>,
    #[serde(default)]
    pub tramp_flings: u32,
    #[serde(default)]
    pub tramp_shuffles: u32,
    #[serde(default)]
    pub tramp_overcharge: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub dipole_poles: std::collections::HashMap<Point, DipolePol>,
    #[serde(default)]
    pub dipole_shoves: u32,
    #[serde(default)]
    pub dipole_flips: u32,
    #[serde(default)]
    pub dipole_shifts: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub erode_timers: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub erode_holes: HashSet<Point>,
    #[serde(default)]
    pub erode_crumbles: u32,
    #[serde(default)]
    pub erode_tremors: u32,
    #[serde(default)]
    pub flux_coils: HashSet<Point>,
    #[serde(default)]
    pub flux_attract: bool,
    #[serde(default, with = "super::map_as_pairs")]
    pub oneway_signs: std::collections::HashMap<Point, Direction>,
    #[serde(default)]
    pub oneway_shuffles: u32,
    #[serde(default)]
    pub oneway_flips: u32,
    #[serde(default)]
    pub booby_tiles: HashSet<Point>,
    #[serde(default, with = "super::map_as_pairs")]
    pub booby_armed: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub booby_shuffles: u32,
    #[serde(default)]
    pub booby_blasts: u32,
    #[serde(default)]
    pub booby_disarms: u32,
    #[serde(default)]
    pub windmill_hub: Option<Point>,
    #[serde(default)]
    pub windmill_angle: u8,
    #[serde(default)]
    pub windmill_frozen: u32,
    #[serde(default)]
    pub windmill_blades: HashSet<Point>,
    #[serde(default)]
    pub windmill_rotations: u32,
    #[serde(default)]
    pub windmill_moves: u32,
    #[serde(default)]
    pub windmill_oils: u32,
    #[serde(default)]
    pub roundabout_ring: HashSet<Point>,
    #[serde(default = "default_roundabout_center")]
    pub roundabout_center: Point,
    #[serde(default)]
    pub roundabout_radius: u16,
    #[serde(default = "default_roundabout_clockwise")]
    pub roundabout_clockwise: bool,
    #[serde(default)]
    pub roundabout_flips: u32,
    #[serde(default)]
    pub hive_bees: Vec<Point>,
    #[serde(default)]
    pub hive_moves: u32,
    #[serde(default)]
    pub hive_swarms: u32,
    #[serde(default)]
    pub hive_smokes: u32,
    #[serde(default)]
    pub hive_smoke: u32,
    #[serde(default)]
    pub hornet_hive: Option<Point>,
    #[serde(default)]
    pub hornets: HashSet<Point>,
    #[serde(default)]
    pub hornet_spawns: u32,
    #[serde(default)]
    pub hornet_drifts: u32,
    #[serde(default)]
    pub hornet_smokes: u32,
    #[serde(default)]
    pub hornet_calms: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub tumbleweeds: std::collections::HashMap<Point, Direction>,
    #[serde(default)]
    pub tumbleweed_spawns: u32,
    #[serde(default)]
    pub tumbleweed_rolls: u32,
    #[serde(default)]
    pub tumbleweed_bags: u32,
    #[serde(default)]
    pub tumbleweed_calms: u32,
    #[serde(default)]
    pub spider: Option<Point>,
    #[serde(default)]
    pub web_tiles: HashSet<Point>,
    #[serde(default)]
    pub spider_drifts: u32,
    #[serde(default)]
    pub web_spins: u32,
    #[serde(default)]
    pub web_shuffles: u32,
    #[serde(default)]
    pub web_dissolves: u32,
    #[serde(default)]
    pub web_burns: u32,
    pub rat_nest: Option<Point>,
    #[serde(default)]
    pub rats: HashSet<Point>,
    #[serde(default)]
    pub rat_spawns: u32,
    #[serde(default)]
    pub rat_scampers: u32,
    #[serde(default)]
    pub rat_feasts: u32,
    #[serde(default)]
    pub rat_calms: u32,
    pub vine_cells: HashSet<Point>,
    #[serde(default)]
    pub vine_sprouts: HashSet<Point>,
    #[serde(default)]
    pub vine_seeds: u32,
    #[serde(default)]
    pub vine_grows: u32,
    #[serde(default)]
    pub vine_overgrowths: u32,
    #[serde(default)]
    pub vine_calms: u32,
    #[serde(default)]
    pub locusts: HashSet<Point>,
    #[serde(default)]
    pub locust_spawns: u32,
    #[serde(default)]
    pub locust_drifts: u32,
    #[serde(default)]
    pub locust_devours: u32,
    #[serde(default)]
    pub locust_scatters: u32,
    #[serde(default)]
    pub locust_calms: u32,
    #[serde(default)]
    pub siren: Option<Point>,
    #[serde(default)]
    pub siren_song: u32,
    #[serde(default)]
    pub siren_wax: u32,
    #[serde(default)]
    pub siren_pulls: u32,
    #[serde(default)]
    pub siren_songs: u32,
    #[serde(default)]
    pub siren_sleeps: u32,
    #[serde(default)]
    pub siren_relocs: u32,
    #[serde(default)]
    pub siren_waxes: u32,
    #[serde(default)]
    pub searchlight: Option<Point>,
    #[serde(default = "default_gale_dir")]
    pub searchlight_dir: Direction,
    #[serde(default)]
    pub searchlight_dazzle: u32,
    #[serde(default)]
    pub searchlight_sweeps: u32,
    #[serde(default)]
    pub searchlight_dazzles: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub lockgates: std::collections::HashMap<Point, bool>,
    #[serde(default, with = "super::map_as_pairs")]
    pub lockplates: std::collections::HashMap<Point, Point>,
    #[serde(default)]
    pub lock_reshuffles: u32,
    #[serde(default)]
    pub lock_toggles: u32,
    #[serde(default)]
    pub lock_unlocks: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub lockdown_warnings: std::collections::HashMap<Point, u32>,
    #[serde(default, with = "super::map_as_pairs")]
    pub lockdown_sealed: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub lockdown_sectors: u32,
    #[serde(default)]
    pub lockdown_locks: u32,
    #[serde(default)]
    pub lockdown_lifts: u32,
    #[serde(default)]
    pub lockdown_breaches: u32,
    #[serde(default)]
    pub vine_tiles: HashSet<Point>,
    #[serde(default)]
    pub overgrowth_seeds: Vec<Point>,
    #[serde(default)]
    pub overgrowth_spreads: u32,
    #[serde(default)]
    pub overgrowth_sprouts: u32,
    #[serde(default)]
    pub overgrowth_prunes: u32,
    #[serde(default)]
    pub overgrowth_withers: u32,
    #[serde(default)]
pub knights: Vec<Point>,
    #[serde(default)]
    pub knight_targets: Vec<Option<Point>>,
    #[serde(default)]
    pub knight_warnings: u32,
    #[serde(default)]
    pub knight_leaps: u32,
    #[serde(default)]
    pub knight_spawns: u32,
    #[serde(default)]
    pub knight_stuns: u32,
    #[serde(default)]
    pub knight_stunned: u32,
    #[serde(default)]
    pub knight_retreats: u32,
    #[serde(default)]
    pub train_cars: Vec<Point>,
    #[serde(default)]
    pub train_warning: HashSet<Point>,
    #[serde(default)]
    pub train_horizontal: bool,
    #[serde(default)]
    pub train_lane: Option<u16>,
    #[serde(default)]
    pub train_forward: bool,
    #[serde(default)]
    pub train_timer: u32,
    #[serde(default)]
    pub train_length: u32,
    #[serde(default)]
    pub train_spawned: u32,
    #[serde(default)]
    pub train_pending_delay: u32,
    #[serde(default)]
    pub train_warnings: u32,
    #[serde(default)]
    pub train_arrivals: u32,
    #[serde(default)]
    pub train_departures: u32,
    #[serde(default)]
    pub train_delays: u32,
    #[serde(default)]
    pub train_brakes: u32,
    #[serde(default)]
    pub train_cancellations: u32,
    #[serde(default)]
    pub roombas: Vec<Point>,
    #[serde(default)]
    pub roomba_dirs: Vec<Direction>,
    #[serde(default)]
    pub roomba_rolls: u32,
    #[serde(default)]
    pub roomba_bumps: u32,
    #[serde(default)]
    pub roomba_spawns: u32,
    #[serde(default)]
    pub roomba_vacuums: u32,
    #[serde(default)]
    pub roomba_jams: u32,
    #[serde(default)]
    pub roomba_jammed: u32,
    #[serde(default)]
    pub roomba_powerdowns: u32,
    #[serde(default)]
    pub mowers: Vec<Point>,
    #[serde(default)]
    pub mower_dirs: Vec<Direction>,
    #[serde(default)]
    pub mower_stripes: Vec<Point>,
    #[serde(default)]
    pub mower_mows: u32,
    #[serde(default)]
    pub mower_turns: u32,
    #[serde(default)]
    pub mower_spawns: u32,
    #[serde(default)]
    pub mower_shreds: u32,
    #[serde(default)]
    pub mower_stalls: u32,
    #[serde(default)]
    pub mower_stalled: u32,
    #[serde(default)]
    pub mower_refuels: u32,
    #[serde(default)]
    pub forklifts: Vec<Point>,
    #[serde(default)]
    pub forklift_dirs: Vec<Direction>,
    #[serde(default)]
    pub forklift_crates: Vec<Point>,
    #[serde(default)]
    pub forklift_crate_ttls: Vec<u32>,
    #[serde(default)]
    pub forklift_drives: u32,
    #[serde(default)]
    pub forklift_turns: u32,
    #[serde(default)]
    pub forklift_spawns: u32,
    #[serde(default)]
    pub forklift_drops: u32,
    #[serde(default)]
    pub forklift_crate_expiries: u32,
    #[serde(default)]
    pub forklift_honks: u32,
    #[serde(default)]
    pub forklift_halted: u32,
    #[serde(default)]
    pub forklift_clockouts: u32,
    #[serde(default)]
    pub forklift_clears: u32,
    #[serde(default)]
    pub zambonis: Vec<Point>,
    #[serde(default)]
    pub zamboni_dirs: Vec<Direction>,
    #[serde(default)]
    pub zamboni_snow: Vec<Point>,
    #[serde(default)]
    pub zamboni_snow_ttls: Vec<u32>,
    #[serde(default)]
    pub zamboni_drives: u32,
    #[serde(default)]
    pub zamboni_turns: u32,
    #[serde(default)]
    pub zamboni_spawns: u32,
    #[serde(default)]
    pub zamboni_dumps: u32,
    #[serde(default)]
    pub zamboni_snow_melts: u32,
    #[serde(default)]
    pub zamboni_whistles: u32,
    #[serde(default)]
    pub zamboni_paused: u32,
    #[serde(default)]
    pub zamboni_intermissions: u32,
    #[serde(default)]
    pub zamboni_clears: u32,
    #[serde(default)]
    pub harvesters: Vec<Point>,
    #[serde(default)]
    pub harvester_dirs: Vec<Direction>,
    #[serde(default)]
    pub harvester_bales: Vec<Point>,
    #[serde(default)]
    pub harvester_bale_ttls: Vec<u32>,
    #[serde(default)]
    pub harvester_drives: u32,
    #[serde(default)]
    pub harvester_turns: u32,
    #[serde(default)]
    pub harvester_spawns: u32,
    #[serde(default)]
    pub harvester_drops: u32,
    #[serde(default)]
    pub harvester_bale_expiries: u32,
    #[serde(default)]
    pub harvester_bells: u32,
    #[serde(default)]
    pub harvester_paused: u32,
    #[serde(default)]
    pub harvester_breaks: u32,
    #[serde(default)]
    pub harvester_clears: u32,
    #[serde(default)]
    pub bulldozers: Vec<Point>,
    #[serde(default)]
    pub bulldozer_dirs: Vec<Direction>,
    #[serde(default)]
    pub bulldozer_rubble: Vec<Point>,
    #[serde(default)]
    pub bulldozer_rubble_ttls: Vec<u32>,
    #[serde(default)]
    pub bulldozer_drives: u32,
    #[serde(default)]
    pub bulldozer_turns: u32,
    #[serde(default)]
    pub bulldozer_spawns: u32,
    #[serde(default)]
    pub bulldozer_drops: u32,
    #[serde(default)]
    pub bulldozer_rubble_expiries: u32,
    #[serde(default)]
    pub bulldozer_whistles: u32,
    #[serde(default)]
    pub bulldozer_paused: u32,
    #[serde(default)]
    pub bulldozer_knockoffs: u32,
    #[serde(default)]
    pub bulldozer_clears: u32,
    #[serde(default)]
    pub mixers: Vec<Point>,
    #[serde(default)]
    pub mixer_dirs: Vec<Direction>,
    #[serde(default)]
    pub mixer_concrete: Vec<Point>,
    #[serde(default)]
    pub mixer_concrete_ttls: Vec<u32>,
    #[serde(default)]
    pub mixer_drives: u32,
    #[serde(default)]
    pub mixer_turns: u32,
    #[serde(default)]
    pub mixer_spawns: u32,
    #[serde(default)]
    pub mixer_drops: u32,
    #[serde(default)]
    pub mixer_concrete_expiries: u32,
    #[serde(default)]
    pub mixer_brakes: u32,
    #[serde(default)]
    pub mixer_paused: u32,
    #[serde(default)]
    pub mixer_washouts: u32,
    #[serde(default)]
    pub mixer_clears: u32,
    #[serde(default)]
    pub garbage_trucks: Vec<Point>,
    #[serde(default)]
    pub garbage_dirs: Vec<Direction>,
    #[serde(default)]
    pub garbage_trash: Vec<Point>,
    #[serde(default)]
    pub garbage_trash_ttls: Vec<u32>,
    #[serde(default)]
    pub garbage_drives: u32,
    #[serde(default)]
    pub garbage_turns: u32,
    #[serde(default)]
    pub garbage_spawns: u32,
    #[serde(default)]
    pub garbage_drops: u32,
    #[serde(default)]
    pub garbage_trash_expiries: u32,
    #[serde(default)]
    pub garbage_compactions: u32,
    #[serde(default)]
    pub garbage_paused: u32,
    #[serde(default)]
    pub garbage_landfill_runs: u32,
    #[serde(default)]
    pub garbage_clears: u32,
    #[serde(default)]
    pub sweepers: Vec<Point>,
    #[serde(default)]
    pub sweeper_dirs: Vec<Direction>,
    #[serde(default)]
    pub sweeper_dust: Vec<Point>,
    #[serde(default)]
    pub sweeper_dust_ttls: Vec<u32>,
    #[serde(default)]
    pub sweeper_drives: u32,
    #[serde(default)]
    pub sweeper_turns: u32,
    #[serde(default)]
    pub sweeper_spawns: u32,
    #[serde(default)]
    pub sweeper_drops: u32,
    #[serde(default)]
    pub sweeper_dust_expiries: u32,
    #[serde(default)]
    pub sweeper_brushings: u32,
    #[serde(default)]
    pub sweeper_paused: u32,
    #[serde(default)]
    pub sweeper_depot_runs: u32,
    #[serde(default)]
    pub sweeper_clears: u32,
    #[serde(default)]
    pub fire_trucks: Vec<Point>,
    #[serde(default)]
    pub fire_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub fire_truck_puddles: Vec<Point>,
    #[serde(default)]
    pub fire_truck_puddle_ttls: Vec<u32>,
    #[serde(default)]
    pub fire_truck_drives: u32,
    #[serde(default)]
    pub fire_truck_turns: u32,
    #[serde(default)]
    pub fire_truck_spawns: u32,
    #[serde(default)]
    pub fire_truck_drops: u32,
    #[serde(default)]
    pub fire_truck_puddle_expiries: u32,
    #[serde(default)]
    pub fire_truck_hookups: u32,
    #[serde(default)]
    pub fire_truck_paused: u32,
    #[serde(default)]
    pub fire_truck_station_calls: u32,
    #[serde(default)]
    pub fire_truck_clears: u32,
    #[serde(default)]
    pub ambulances: Vec<Point>,
    #[serde(default)]
    pub ambulance_dirs: Vec<Direction>,
    #[serde(default)]
    pub ambulance_bandages: Vec<Point>,
    #[serde(default)]
    pub ambulance_bandage_ttls: Vec<u32>,
    #[serde(default)]
    pub ambulance_drives: u32,
    #[serde(default)]
    pub ambulance_turns: u32,
    #[serde(default)]
    pub ambulance_spawns: u32,
    #[serde(default)]
    pub ambulance_drops: u32,
    #[serde(default)]
    pub ambulance_bandage_expiries: u32,
    #[serde(default)]
    pub ambulance_triages: u32,
    #[serde(default)]
    pub ambulance_paused: u32,
    #[serde(default)]
    pub ambulance_hospital_calls: u32,
    #[serde(default)]
    pub ambulance_clears: u32,
    #[serde(default)]
    pub police_cars: Vec<Point>,
    #[serde(default)]
    pub police_car_dirs: Vec<Direction>,
    #[serde(default)]
    pub police_car_spike_strips: Vec<Point>,
    #[serde(default)]
    pub police_car_spike_strip_ttls: Vec<u32>,
    #[serde(default)]
    pub police_car_drives: u32,
    #[serde(default)]
    pub police_car_turns: u32,
    #[serde(default)]
    pub police_car_spawns: u32,
    #[serde(default)]
    pub police_car_drops: u32,
    #[serde(default)]
    pub police_car_spike_strip_expiries: u32,
    #[serde(default)]
    pub police_car_checkpoints: u32,
    #[serde(default)]
    pub police_car_paused: u32,
    #[serde(default)]
    pub police_car_precinct_calls: u32,
    #[serde(default)]
    pub police_car_clears: u32,
    #[serde(default)]
    pub ice_cream_trucks: Vec<Point>,
    #[serde(default)]
    pub ice_cream_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub ice_cream_truck_cones: Vec<Point>,
    #[serde(default)]
    pub ice_cream_truck_cone_ttls: Vec<u32>,
    #[serde(default)]
    pub ice_cream_truck_drives: u32,
    #[serde(default)]
    pub ice_cream_truck_turns: u32,
    #[serde(default)]
    pub ice_cream_truck_spawns: u32,
    #[serde(default)]
    pub ice_cream_truck_drops: u32,
    #[serde(default)]
    pub ice_cream_truck_cone_expiries: u32,
    #[serde(default)]
    pub ice_cream_truck_brain_freezes: u32,
    #[serde(default)]
    pub ice_cream_truck_paused: u32,
    #[serde(default)]
    pub ice_cream_truck_freezer_restocks: u32,
    #[serde(default)]
    pub ice_cream_truck_clears: u32,
    #[serde(default)]
    pub mail_trucks: Vec<Point>,
    #[serde(default)]
    pub mail_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub mail_truck_parcels: Vec<Point>,
    #[serde(default)]
    pub mail_truck_parcel_ttls: Vec<u32>,
    #[serde(default)]
    pub mail_truck_drives: u32,
    #[serde(default)]
    pub mail_truck_turns: u32,
    #[serde(default)]
    pub mail_truck_spawns: u32,
    #[serde(default)]
    pub mail_truck_drops: u32,
    #[serde(default)]
    pub mail_truck_parcel_expiries: u32,
    #[serde(default)]
    pub mail_truck_mail_stops: u32,
    #[serde(default)]
    pub mail_truck_paused: u32,
    #[serde(default)]
    pub mail_truck_post_office_runs: u32,
    #[serde(default)]
    pub mail_truck_clears: u32,
    #[serde(default)]
    pub tow_trucks: Vec<Point>,
    #[serde(default)]
    pub tow_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub tow_truck_hooks: Vec<Point>,
    #[serde(default)]
    pub tow_truck_hook_ttls: Vec<u32>,
    #[serde(default)]
    pub tow_truck_drives: u32,
    #[serde(default)]
    pub tow_truck_turns: u32,
    #[serde(default)]
    pub tow_truck_spawns: u32,
    #[serde(default)]
    pub tow_truck_drops: u32,
    #[serde(default)]
    pub tow_truck_hook_expiries: u32,
    #[serde(default)]
    pub tow_truck_hookups: u32,
    #[serde(default)]
    pub tow_truck_paused: u32,
    #[serde(default)]
    pub tow_truck_impound_runs: u32,
    #[serde(default)]
    pub tow_truck_clears: u32,
    #[serde(default)]
    pub snowplows: Vec<Point>,
    #[serde(default)]
    pub snowplow_dirs: Vec<Direction>,
    #[serde(default)]
    pub snowplow_snowbanks: Vec<Point>,
    #[serde(default)]
    pub snowplow_snowbank_ttls: Vec<u32>,
    #[serde(default)]
    pub snowplow_drives: u32,
    #[serde(default)]
    pub snowplow_turns: u32,
    #[serde(default)]
    pub snowplow_spawns: u32,
    #[serde(default)]
    pub snowplow_drops: u32,
    #[serde(default)]
    pub snowplow_snowbank_expiries: u32,
    #[serde(default)]
    pub snowplow_blade_stops: u32,
    #[serde(default)]
    pub snowplow_paused: u32,
    #[serde(default)]
    pub snowplow_salt_runs: u32,
    #[serde(default)]
    pub snowplow_clears: u32,
    #[serde(default)]
    pub excavators: Vec<Point>,
    #[serde(default)]
    pub excavator_dirs: Vec<Direction>,
    #[serde(default)]
    pub excavator_dirt_piles: Vec<Point>,
    #[serde(default)]
    pub excavator_dirt_pile_ttls: Vec<u32>,
    #[serde(default)]
    pub excavator_drives: u32,
    #[serde(default)]
    pub excavator_turns: u32,
    #[serde(default)]
    pub excavator_spawns: u32,
    #[serde(default)]
    pub excavator_drops: u32,
    #[serde(default)]
    pub excavator_dirt_pile_expiries: u32,
    #[serde(default)]
    pub excavator_dig_stops: u32,
    #[serde(default)]
    pub excavator_paused: u32,
    #[serde(default)]
    pub excavator_quarry_runs: u32,
    #[serde(default)]
    pub excavator_clears: u32,
    #[serde(default)]
    pub cranes: Vec<Point>,
    #[serde(default)]
    pub crane_dirs: Vec<Direction>,
    #[serde(default)]
    pub crane_steel_beams: Vec<Point>,
    #[serde(default)]
    pub crane_steel_beam_ttls: Vec<u32>,
    #[serde(default)]
    pub crane_drives: u32,
    #[serde(default)]
    pub crane_turns: u32,
    #[serde(default)]
    pub crane_spawns: u32,
    #[serde(default)]
    pub crane_drops: u32,
    #[serde(default)]
    pub crane_steel_beam_expiries: u32,
    #[serde(default)]
    pub crane_lift_stops: u32,
    #[serde(default)]
    pub crane_paused: u32,
    #[serde(default)]
    pub crane_yard_runs: u32,
    #[serde(default)]
    pub crane_clears: u32,
    #[serde(default)]
    pub dump_trucks: Vec<Point>,
    #[serde(default)]
    pub dump_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub dump_truck_gravel_piles: Vec<Point>,
    #[serde(default)]
    pub dump_truck_gravel_pile_ttls: Vec<u32>,
    #[serde(default)]
    pub dump_truck_drives: u32,
    #[serde(default)]
    pub dump_truck_turns: u32,
    #[serde(default)]
    pub dump_truck_spawns: u32,
    #[serde(default)]
    pub dump_truck_drops: u32,
    #[serde(default)]
    pub dump_truck_gravel_pile_expiries: u32,
    #[serde(default)]
    pub dump_truck_tailgate_stops: u32,
    #[serde(default)]
    pub dump_truck_paused: u32,
    #[serde(default)]
    pub dump_truck_pit_runs: u32,
    #[serde(default)]
    pub dump_truck_clears: u32,
    #[serde(default)]
    pub asphalt_pavers: Vec<Point>,
    #[serde(default)]
    pub asphalt_paver_dirs: Vec<Direction>,
    #[serde(default)]
    pub asphalt_paver_asphalt_mats: Vec<Point>,
    #[serde(default)]
    pub asphalt_paver_asphalt_mat_ttls: Vec<u32>,
    #[serde(default)]
    pub asphalt_paver_drives: u32,
    #[serde(default)]
    pub asphalt_paver_turns: u32,
    #[serde(default)]
    pub asphalt_paver_spawns: u32,
    #[serde(default)]
    pub asphalt_paver_drops: u32,
    #[serde(default)]
    pub asphalt_paver_asphalt_mat_expiries: u32,
    #[serde(default)]
    pub asphalt_paver_screed_stops: u32,
    #[serde(default)]
    pub asphalt_paver_paused: u32,
    #[serde(default)]
    pub asphalt_paver_plant_runs: u32,
    #[serde(default)]
    pub asphalt_paver_clears: u32,
    #[serde(default)]
    pub wheel_loaders: Vec<Point>,
    #[serde(default)]
    pub wheel_loader_dirs: Vec<Direction>,
    #[serde(default)]
    pub wheel_loader_aggregate_piles: Vec<Point>,
    #[serde(default)]
    pub wheel_loader_aggregate_pile_ttls: Vec<u32>,
    #[serde(default)]
    pub wheel_loader_drives: u32,
    #[serde(default)]
    pub wheel_loader_turns: u32,
    #[serde(default)]
    pub wheel_loader_spawns: u32,
    #[serde(default)]
    pub wheel_loader_drops: u32,
    #[serde(default)]
    pub wheel_loader_aggregate_pile_expiries: u32,
    #[serde(default)]
    pub wheel_loader_bucket_stops: u32,
    #[serde(default)]
    pub wheel_loader_paused: u32,
    #[serde(default)]
    pub wheel_loader_stockpile_runs: u32,
    #[serde(default)]
    pub wheel_loader_clears: u32,
    #[serde(default)]
    pub skid_steer_loaders: Vec<Point>,
    #[serde(default)]
    pub skid_steer_loader_dirs: Vec<Direction>,
    #[serde(default)]
    pub skid_steer_loader_topsoil_piles: Vec<Point>,
    #[serde(default)]
    pub skid_steer_loader_topsoil_pile_ttls: Vec<u32>,
    #[serde(default)]
    pub skid_steer_loader_drives: u32,
    #[serde(default)]
    pub skid_steer_loader_turns: u32,
    #[serde(default)]
    pub skid_steer_loader_spawns: u32,
    #[serde(default)]
    pub skid_steer_loader_drops: u32,
    #[serde(default)]
    pub skid_steer_loader_topsoil_pile_expiries: u32,
    #[serde(default)]
    pub skid_steer_loader_arm_stops: u32,
    #[serde(default)]
    pub skid_steer_loader_paused: u32,
    #[serde(default)]
    pub skid_steer_loader_landscaping_runs: u32,
    #[serde(default)]
    pub skid_steer_loader_clears: u32,
    #[serde(default)]
    pub backhoe_loaders: Vec<Point>,
    #[serde(default)]
    pub backhoe_loader_dirs: Vec<Direction>,
    #[serde(default)]
    pub backhoe_loader_spoil_heaps: Vec<Point>,
    #[serde(default)]
    pub backhoe_loader_spoil_heap_ttls: Vec<u32>,
    #[serde(default)]
    pub backhoe_loader_drives: u32,
    #[serde(default)]
    pub backhoe_loader_turns: u32,
    #[serde(default)]
    pub backhoe_loader_spawns: u32,
    #[serde(default)]
    pub backhoe_loader_drops: u32,
    #[serde(default)]
    pub backhoe_loader_spoil_heap_expiries: u32,
    #[serde(default)]
    pub backhoe_loader_boom_stops: u32,
    #[serde(default)]
    pub backhoe_loader_paused: u32,
    #[serde(default)]
    pub backhoe_loader_trenching_runs: u32,
    #[serde(default)]
    pub backhoe_loader_clears: u32,
    #[serde(default)]
    pub motor_graders: Vec<Point>,
    #[serde(default)]
    pub motor_grader_dirs: Vec<Direction>,
    #[serde(default)]
    pub motor_grader_windrows: Vec<Point>,
    #[serde(default)]
    pub motor_grader_windrow_ttls: Vec<u32>,
    #[serde(default)]
    pub motor_grader_drives: u32,
    #[serde(default)]
    pub motor_grader_turns: u32,
    #[serde(default)]
    pub motor_grader_spawns: u32,
    #[serde(default)]
    pub motor_grader_drops: u32,
    #[serde(default)]
    pub motor_grader_windrow_expiries: u32,
    #[serde(default)]
    pub motor_grader_moldboard_stops: u32,
    #[serde(default)]
    pub motor_grader_paused: u32,
    #[serde(default)]
    pub motor_grader_grading_runs: u32,
    #[serde(default)]
    pub motor_grader_clears: u32,
    #[serde(default)]
    pub water_trucks: Vec<Point>,
    #[serde(default)]
    pub water_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub water_truck_wet_patches: Vec<Point>,
    #[serde(default)]
    pub water_truck_wet_patch_ttls: Vec<u32>,
    #[serde(default)]
    pub water_truck_drives: u32,
    #[serde(default)]
    pub water_truck_turns: u32,
    #[serde(default)]
    pub water_truck_spawns: u32,
    #[serde(default)]
    pub water_truck_drops: u32,
    #[serde(default)]
    pub water_truck_wet_patch_expiries: u32,
    #[serde(default)]
    pub water_truck_spray_stops: u32,
    #[serde(default)]
    pub water_truck_paused: u32,
    #[serde(default)]
    pub water_truck_watering_runs: u32,
    #[serde(default)]
    pub water_truck_clears: u32,
    #[serde(default)]
    pub fuel_tankers: Vec<Point>,
    #[serde(default)]
    pub fuel_tanker_dirs: Vec<Direction>,
    #[serde(default)]
    pub fuel_tanker_fuel_slicks: Vec<Point>,
    #[serde(default)]
    pub fuel_tanker_fuel_slick_ttls: Vec<u32>,
    #[serde(default)]
    pub fuel_tanker_drives: u32,
    #[serde(default)]
    pub fuel_tanker_turns: u32,
    #[serde(default)]
    pub fuel_tanker_spawns: u32,
    #[serde(default)]
    pub fuel_tanker_drops: u32,
    #[serde(default)]
    pub fuel_tanker_fuel_slick_expiries: u32,
    #[serde(default)]
    pub fuel_tanker_hose_stops: u32,
    #[serde(default)]
    pub fuel_tanker_paused: u32,
    #[serde(default)]
    pub fuel_tanker_refuel_runs: u32,
    #[serde(default)]
    pub fuel_tanker_clears: u32,
    #[serde(default)]
    pub vacuum_trucks: Vec<Point>,
    #[serde(default)]
    pub vacuum_truck_dirs: Vec<Direction>,
    #[serde(default)]
    pub vacuum_truck_sludge_puddles: Vec<Point>,
    #[serde(default)]
    pub vacuum_truck_sludge_puddle_ttls: Vec<u32>,
    #[serde(default)]
    pub vacuum_truck_drives: u32,
    #[serde(default)]
    pub vacuum_truck_turns: u32,
    #[serde(default)]
    pub vacuum_truck_spawns: u32,
    #[serde(default)]
    pub vacuum_truck_drops: u32,
    #[serde(default)]
    pub vacuum_truck_sludge_puddle_expiries: u32,
    #[serde(default)]
    pub vacuum_truck_suction_stops: u32,
    #[serde(default)]
    pub vacuum_truck_paused: u32,
    #[serde(default)]
    pub vacuum_truck_emptying_runs: u32,
    #[serde(default)]
    pub vacuum_truck_clears: u32,
    #[serde(default)]
    pub concrete_pumps: Vec<Point>,
    #[serde(default)]
    pub concrete_pump_dirs: Vec<Direction>,
    #[serde(default)]
    pub concrete_pump_piles: Vec<Point>,
    #[serde(default)]
    pub concrete_pump_pile_ttls: Vec<u32>,
    #[serde(default)]
    pub concrete_pump_drives: u32,
    #[serde(default)]
    pub concrete_pump_turns: u32,
    #[serde(default)]
    pub concrete_pump_spawns: u32,
    #[serde(default)]
    pub concrete_pump_drops: u32,
    #[serde(default)]
    pub concrete_pump_pile_expiries: u32,
    #[serde(default)]
    pub concrete_pump_boom_stops: u32,
    #[serde(default)]
    pub concrete_pump_paused: u32,
    #[serde(default)]
    pub concrete_pump_hopper_runs: u32,
    #[serde(default)]
    pub concrete_pump_clears: u32,
    #[serde(default)]
    pub pile_drivers: Vec<Point>,
    #[serde(default)]
    pub pile_driver_dirs: Vec<Direction>,
    #[serde(default)]
    pub pile_driver_stakes: Vec<Point>,
    #[serde(default)]
    pub pile_driver_stake_ttls: Vec<u32>,
    #[serde(default)]
    pub pile_driver_drives: u32,
    #[serde(default)]
    pub pile_driver_turns: u32,
    #[serde(default)]
    pub pile_driver_spawns: u32,
    #[serde(default)]
    pub pile_driver_drops: u32,
    #[serde(default)]
    pub pile_driver_stake_expiries: u32,
    #[serde(default)]
    pub pile_driver_hammer_stops: u32,
    #[serde(default)]
    pub pile_driver_paused: u32,
    #[serde(default)]
    pub pile_driver_rig_runs: u32,
    #[serde(default)]
    pub pile_driver_clears: u32,
    #[serde(default)]
    pub trenchers: Vec<Point>,
    #[serde(default)]
    pub trencher_dirs: Vec<Direction>,
    #[serde(default)]
    pub trencher_trenches: Vec<Point>,
    #[serde(default)]
    pub trencher_trench_ttls: Vec<u32>,
    #[serde(default)]
    pub trencher_drives: u32,
    #[serde(default)]
    pub trencher_turns: u32,
    #[serde(default)]
    pub trencher_spawns: u32,
    #[serde(default)]
    pub trencher_drops: u32,
    #[serde(default)]
    pub trencher_trench_expiries: u32,
    #[serde(default)]
    pub trencher_chain_stops: u32,
    #[serde(default)]
    pub trencher_paused: u32,
    #[serde(default)]
    pub trencher_ditch_runs: u32,
    #[serde(default)]
    pub trencher_clears: u32,
    #[serde(default)]
    pub scrapers: Vec<Point>,
    #[serde(default)]
    pub scraper_dirs: Vec<Direction>,
    #[serde(default)]
    pub scraper_strips: Vec<Point>,
    #[serde(default)]
    pub scraper_strip_ttls: Vec<u32>,
    #[serde(default)]
    pub scraper_drives: u32,
    #[serde(default)]
    pub scraper_turns: u32,
    #[serde(default)]
    pub scraper_spawns: u32,
    #[serde(default)]
    pub scraper_drops: u32,
    #[serde(default)]
    pub scraper_strip_expiries: u32,
    #[serde(default)]
    pub scraper_bowl_stops: u32,
    #[serde(default)]
    pub scraper_paused: u32,
    #[serde(default)]
    pub scraper_haul_runs: u32,
    #[serde(default)]
    pub scraper_clears: u32,
    #[serde(default)]
    pub telehandlers: Vec<Point>,
    #[serde(default)]
    pub telehandler_dirs: Vec<Direction>,
    #[serde(default)]
    pub telehandler_pallets: Vec<Point>,
    #[serde(default)]
    pub telehandler_pallet_ttls: Vec<u32>,
    #[serde(default)]
    pub telehandler_drives: u32,
    #[serde(default)]
    pub telehandler_turns: u32,
    #[serde(default)]
    pub telehandler_spawns: u32,
    #[serde(default)]
    pub telehandler_drops: u32,
    #[serde(default)]
    pub telehandler_pallet_expiries: u32,
    #[serde(default)]
    pub telehandler_fork_stops: u32,
    #[serde(default)]
    pub telehandler_paused: u32,
    #[serde(default)]
    pub telehandler_lift_runs: u32,
    #[serde(default)]
    pub telehandler_clears: u32,
    #[serde(default)]
    pub scissor_lifts: Vec<Point>,
    #[serde(default)]
    pub scissor_lift_dirs: Vec<Direction>,
    #[serde(default)]
    pub scissor_lift_toolboxes: Vec<Point>,
    #[serde(default)]
    pub scissor_lift_toolbox_ttls: Vec<u32>,
    #[serde(default)]
    pub scissor_lift_drives: u32,
    #[serde(default)]
    pub scissor_lift_turns: u32,
    #[serde(default)]
    pub scissor_lift_spawns: u32,
    #[serde(default)]
    pub scissor_lift_drops: u32,
    #[serde(default)]
    pub scissor_lift_toolbox_expiries: u32,
    #[serde(default)]
    pub scissor_lift_guardrail_stops: u32,
    #[serde(default)]
    pub scissor_lift_paused: u32,
    #[serde(default)]
    pub scissor_lift_platform_runs: u32,
    #[serde(default)]
    pub scissor_lift_clears: u32,
    #[serde(default)]
    pub boom_lifts: Vec<Point>,
    #[serde(default)]
    pub boom_lift_dirs: Vec<Direction>,
    #[serde(default)]
    pub boom_lift_harness_kits: Vec<Point>,
    #[serde(default)]
    pub boom_lift_harness_kit_ttls: Vec<u32>,
    #[serde(default)]
    pub boom_lift_drives: u32,
    #[serde(default)]
    pub boom_lift_turns: u32,
    #[serde(default)]
    pub boom_lift_spawns: u32,
    #[serde(default)]
    pub boom_lift_drops: u32,
    #[serde(default)]
    pub boom_lift_harness_kit_expiries: u32,
    #[serde(default)]
    pub boom_lift_basket_stops: u32,
    #[serde(default)]
    pub boom_lift_paused: u32,
    #[serde(default)]
    pub boom_lift_aerial_runs: u32,
    #[serde(default)]
    pub boom_lift_clears: u32,
    #[serde(default)]
    pub sewer_jetters: Vec<Point>,
    #[serde(default)]
    pub sewer_jetter_dirs: Vec<Direction>,
    #[serde(default)]
    pub sewer_jetter_hose_coils: Vec<Point>,
    #[serde(default)]
    pub sewer_jetter_hose_coil_ttls: Vec<u32>,
    #[serde(default)]
    pub sewer_jetter_drives: u32,
    #[serde(default)]
    pub sewer_jetter_turns: u32,
    #[serde(default)]
    pub sewer_jetter_spawns: u32,
    #[serde(default)]
    pub sewer_jetter_drops: u32,
    #[serde(default)]
    pub sewer_jetter_hose_coil_expiries: u32,
    #[serde(default)]
    pub sewer_jetter_nozzle_stops: u32,
    #[serde(default)]
    pub sewer_jetter_paused: u32,
    #[serde(default)]
    pub sewer_jetter_jetting_runs: u32,
    #[serde(default)]
    pub sewer_jetter_clears: u32,
    #[serde(default)]
    pub directional_drills: Vec<Point>,
    #[serde(default)]
    pub directional_drill_dirs: Vec<Direction>,
    #[serde(default)]
    pub directional_drill_mud_pits: Vec<Point>,
    #[serde(default)]
    pub directional_drill_mud_pit_ttls: Vec<u32>,
    #[serde(default)]
    pub directional_drill_drives: u32,
    #[serde(default)]
    pub directional_drill_turns: u32,
    #[serde(default)]
    pub directional_drill_spawns: u32,
    #[serde(default)]
    pub directional_drill_drops: u32,
    #[serde(default)]
    pub directional_drill_mud_pit_expiries: u32,
    #[serde(default)]
    pub directional_drill_reamer_stops: u32,
    #[serde(default)]
    pub directional_drill_paused: u32,
    #[serde(default)]
    pub directional_drill_boring_runs: u32,
    #[serde(default)]
    pub directional_drill_clears: u32,
    #[serde(default)]
    pub hydro_excavators: Vec<Point>,
    #[serde(default)]
    pub hydro_excavator_dirs: Vec<Direction>,
    #[serde(default)]
    pub hydro_excavator_slurry_pits: Vec<Point>,
    #[serde(default)]
    pub hydro_excavator_slurry_pit_ttls: Vec<u32>,
    #[serde(default)]
    pub hydro_excavator_drives: u32,
    #[serde(default)]
    pub hydro_excavator_turns: u32,
    #[serde(default)]
    pub hydro_excavator_spawns: u32,
    #[serde(default)]
    pub hydro_excavator_drops: u32,
    #[serde(default)]
    pub hydro_excavator_slurry_pit_expiries: u32,
    #[serde(default)]
    pub hydro_excavator_wand_stops: u32,
    #[serde(default)]
    pub hydro_excavator_paused: u32,
    #[serde(default)]
    pub hydro_excavator_excavation_runs: u32,
    #[serde(default)]
    pub hydro_excavator_clears: u32,
    #[serde(default)]
    pub cold_planers: Vec<Point>,
    #[serde(default)]
    pub cold_planer_dirs: Vec<Direction>,
    #[serde(default)]
    pub cold_planer_milled_strips: Vec<Point>,
    #[serde(default)]
    pub cold_planer_milled_strip_ttls: Vec<u32>,
    #[serde(default)]
    pub cold_planer_drives: u32,
    #[serde(default)]
    pub cold_planer_turns: u32,
    #[serde(default)]
    pub cold_planer_spawns: u32,
    #[serde(default)]
    pub cold_planer_drops: u32,
    #[serde(default)]
    pub cold_planer_milled_strip_expiries: u32,
    #[serde(default)]
    pub cold_planer_drum_stops: u32,
    #[serde(default)]
    pub cold_planer_paused: u32,
    #[serde(default)]
    pub cold_planer_milling_runs: u32,
    #[serde(default)]
    pub cold_planer_clears: u32,
    #[serde(default)]
    pub slipform_pavers: Vec<Point>,
    #[serde(default)]
    pub slipform_paver_dirs: Vec<Direction>,
    #[serde(default)]
    pub slipform_paver_curb_sections: Vec<Point>,
    #[serde(default)]
    pub slipform_paver_curb_section_ttls: Vec<u32>,
    #[serde(default)]
    pub slipform_paver_drives: u32,
    #[serde(default)]
    pub slipform_paver_turns: u32,
    #[serde(default)]
    pub slipform_paver_spawns: u32,
    #[serde(default)]
    pub slipform_paver_drops: u32,
    #[serde(default)]
    pub slipform_paver_curb_section_expiries: u32,
    #[serde(default)]
    pub slipform_paver_mold_stops: u32,
    #[serde(default)]
    pub slipform_paver_paused: u32,
    #[serde(default)]
    pub slipform_paver_paving_runs: u32,
    #[serde(default)]
    pub slipform_paver_clears: u32,
    #[serde(default)]
    pub line_stripers: Vec<Point>,
    #[serde(default)]
    pub line_striper_dirs: Vec<Direction>,
    #[serde(default)]
    pub line_striper_paint_stripes: Vec<Point>,
    #[serde(default)]
    pub line_striper_paint_stripe_ttls: Vec<u32>,
    #[serde(default)]
    pub line_striper_drives: u32,
    #[serde(default)]
    pub line_striper_turns: u32,
    #[serde(default)]
    pub line_striper_spawns: u32,
    #[serde(default)]
    pub line_striper_drops: u32,
    #[serde(default)]
    pub line_striper_paint_stripe_expiries: u32,
    #[serde(default)]
    pub line_striper_spray_stops: u32,
    #[serde(default)]
    pub line_striper_paused: u32,
    #[serde(default)]
    pub line_striper_striping_runs: u32,
    #[serde(default)]
    pub line_striper_clears: u32,
    #[serde(default)]
    pub guardrail_installers: Vec<Point>,
    #[serde(default)]
    pub guardrail_installer_dirs: Vec<Direction>,
    #[serde(default)]
    pub guardrail_installer_rail_sections: Vec<Point>,
    #[serde(default)]
    pub guardrail_installer_rail_section_ttls: Vec<u32>,
    #[serde(default)]
    pub guardrail_installer_drives: u32,
    #[serde(default)]
    pub guardrail_installer_turns: u32,
    #[serde(default)]
    pub guardrail_installer_spawns: u32,
    #[serde(default)]
    pub guardrail_installer_drops: u32,
    #[serde(default)]
    pub guardrail_installer_rail_section_expiries: u32,
    #[serde(default)]
    pub guardrail_installer_post_stops: u32,
    #[serde(default)]
    pub guardrail_installer_paused: u32,
    #[serde(default)]
    pub guardrail_installer_fitting_runs: u32,
    #[serde(default)]
    pub guardrail_installer_clears: u32,
    #[serde(default)]
    pub pothole_patchers: Vec<Point>,
    #[serde(default)]
    pub pothole_patcher_dirs: Vec<Direction>,
    #[serde(default)]
    pub pothole_patcher_asphalt_patches: Vec<Point>,
    #[serde(default)]
    pub pothole_patcher_asphalt_patch_ttls: Vec<u32>,
    #[serde(default)]
    pub pothole_patcher_drives: u32,
    #[serde(default)]
    pub pothole_patcher_turns: u32,
    #[serde(default)]
    pub pothole_patcher_spawns: u32,
    #[serde(default)]
    pub pothole_patcher_drops: u32,
    #[serde(default)]
    pub pothole_patcher_asphalt_patch_expiries: u32,
    #[serde(default)]
    pub pothole_patcher_tamp_stops: u32,
    #[serde(default)]
    pub pothole_patcher_paused: u32,
    #[serde(default)]
    pub pothole_patcher_patching_runs: u32,
    #[serde(default)]
    pub pothole_patcher_clears: u32,
    #[serde(default)]
    pub crack_sealers: Vec<Point>,
    #[serde(default)]
    pub crack_sealer_dirs: Vec<Direction>,
    #[serde(default)]
    pub crack_sealer_sealant_strips: Vec<Point>,
    #[serde(default)]
    pub crack_sealer_sealant_strip_ttls: Vec<u32>,
    #[serde(default)]
    pub crack_sealer_drives: u32,
    #[serde(default)]
    pub crack_sealer_turns: u32,
    #[serde(default)]
    pub crack_sealer_spawns: u32,
    #[serde(default)]
    pub crack_sealer_drops: u32,
    #[serde(default)]
    pub crack_sealer_sealant_strip_expiries: u32,
    #[serde(default)]
    pub crack_sealer_kettle_stops: u32,
    #[serde(default)]
    pub crack_sealer_paused: u32,
    #[serde(default)]
    pub crack_sealer_sealing_runs: u32,
    #[serde(default)]
    pub crack_sealer_clears: u32,
    #[serde(default)]
    pub drawbridge_plates: HashSet<Point>,
    #[serde(default)]
    pub drawbridge_gates: HashSet<Point>,
    #[serde(default)]
    pub drawbridge_open: bool,
    #[serde(default)]
    pub drawbridge_lift: u32,
    #[serde(default)]
    pub drawbridge_presses: u32,
    #[serde(default)]
    pub drawbridge_toggles: u32,
    #[serde(default)]
    pub drawbridge_lifts: u32,
    #[serde(default)]
    pub drawbridge_saves: u32,
    #[serde(default)]
    pub revolve_spins: u32,
    #[serde(default)]
    pub revolve_flips: u32,
    pub resonance_pulses: Vec<(Point, u32)>,
    #[serde(default)]
    pub resonance_blast: HashSet<Point>,
    #[serde(default)]
    pub resonance_strikes: u32,
    #[serde(default)]
    pub resonance_dampens: u32,
    pub shock_epicenter: Option<Point>,
    #[serde(default)]
    pub shock_waves: Vec<(Point, u32)>,
    #[serde(default)]
    pub shock_emits: u32,
    #[serde(default)]
    pub shock_shoves: u32,
    #[serde(default)]
    pub shock_relocs: u32,
    #[serde(default)]
    pub shock_braces: u32,
    #[serde(default)]
    pub shock_brace: u32,
    pub moat_cells: HashSet<Point>,
    #[serde(default)]
    pub moat_bridges: HashSet<Point>,
    #[serde(default)]
    pub moat_swings: u32,
    #[serde(default)]
    pub moat_oils: u32,
    pub portcullis_gates: HashSet<Point>,
    #[serde(default)]
    pub portcullis_slams: u32,
    #[serde(default)]
    pub portcullis_shuffles: u32,
    #[serde(default)]
    pub portcullis_oils: u32,
    #[serde(default)]
    pub portcullis_oil: u32,
    #[serde(default)]
    pub frost_tiles: HashSet<Point>,
    #[serde(default)]
    pub frost_ring: u16,
    #[serde(default)]
    pub frost_creeps: u32,
    #[serde(default)]
    pub frost_thaws: u32,
    #[serde(default)]
    pub tether_anchor: Point,
    #[serde(default)]
    pub tether_length: u16,
    #[serde(default)]
    pub tether_reels: u32,
    #[serde(default)]
    pub tether_extends: u32,
    #[serde(default)]
    pub clockwork_pivot: Option<Point>,
    #[serde(default)]
    pub clockwork_arms: Vec<Direction>,
    #[serde(default)]
    pub clockwork_blades: HashSet<Point>,
    #[serde(default)]
    pub clockwork_rotations: u32,
    #[serde(default)]
    pub clockwork_jams: u32,
    #[serde(default)]
    pub clockwork_unwinds: u32,
    #[serde(default)]
    pub clockwork_grease: u32,
    #[serde(default)]
    pub clockwork_retract: u32,
    pub hourglass_walls: HashSet<Point>,
    #[serde(default)]
    pub hourglass_ring: u16,
    #[serde(default)]
    pub hourglass_closes: u32,
    #[serde(default)]
    pub hourglass_reopens: u32,
    #[serde(default)]
    pub hourglass_braces: u32,
    pub saw_blades: Vec<SawBlade>,
    #[serde(default)]
    pub saw_jams: u32,
    #[serde(default)]
    pub saw_shifts: u32,
    #[serde(default)]
    pub saw_oils: u32,
    #[serde(default)]
    pub saw_pause: u32,
    pub beacon: Option<Point>,
    #[serde(default)]
    pub beacon_dir: u8,
    #[serde(default)]
    pub beacon_beam: HashSet<Point>,
    #[serde(default)]
    pub beacon_next_beam: HashSet<Point>,
    #[serde(default)]
    pub beacon_dark: u32,
    #[serde(default)]
    pub beacon_sweeps: u32,
    #[serde(default)]
    pub beacon_shuffles: u32,
    #[serde(default)]
    pub beacon_shades: u32,
    #[serde(default)]
    pub pendulums: Vec<Pendulum>,
    #[serde(default)]
    pub pendulum_swings: u32,
    #[serde(default)]
    pub pendulum_relocs: u32,
    #[serde(default)]
    pub pendulum_oils: u32,
    #[serde(default)]
    pub pendulum_oiled: u32,
    #[serde(default)]
    pub plate_tiles: HashSet<Point>,
    #[serde(default, with = "super::map_as_pairs")]
    pub armed_plates: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub plate_arms: u32,
    #[serde(default)]
    pub plate_strikes: u32,
    #[serde(default)]
    pub plate_shuffles: u32,
    #[serde(default)]
    pub plate_disarms: u32,
    #[serde(default)]
    pub flux_pulls: u32,
    #[serde(default)]
    pub flux_shuffles: u32,
    #[serde(default)]
    pub flux_flips: u32,
    #[serde(default)]
    pub elev_shafts: Vec<(Point, Point)>,
    #[serde(default)]
    pub elev_cooldowns: Vec<u32>,
    #[serde(default)]
    pub elev_rides: u32,
    #[serde(default)]
    pub elev_shuffles: u32,
    #[serde(default)]
    pub elev_overcharge: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub mire_cells: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub mire_warnings: HashSet<Point>,
    #[serde(default)]
    pub mire_waves: u32,
    #[serde(default)]
    pub blight_tiles: HashSet<Point>,
    #[serde(default)]
    pub blight_spreads: u32,
    #[serde(default)]
    pub blight_clears: u32,
    #[serde(default)]
    pub vault_doors: HashSet<Point>,
    #[serde(default)]
    pub vault_keys: HashSet<Point>,
    #[serde(default)]
    pub vault_unlocks: u32,
    #[serde(default)]
    pub vault_reseals: u32,
    #[serde(default)]
    pub vault_picks: u32,
    #[serde(default)]
    pub smog_cells: HashSet<Point>,
    #[serde(default)]
    pub smog_drifts: u32,
    #[serde(default)]
    pub smog_puffs: u32,
    #[serde(default)]
    pub smog_vents: u32,
    #[serde(default)]
    pub smog_dispersals: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub magnet_poles: std::collections::HashMap<Point, bool>,
    #[serde(default)]
    pub magnet_pulses: u32,
    #[serde(default)]
    pub magnet_relocations: u32,
    #[serde(default)]
    pub magnet_flips: u32,
    #[serde(default = "default_gale_dir")]
    pub gale_dir: Direction,
    #[serde(default)]
    pub gale_pushes: u32,
    #[serde(default)]
    pub gale_shifts: u32,
    #[serde(default)]
    pub gale_braces: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub fault_tiles: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub fault_pits: HashSet<Point>,
    #[serde(default)]
    pub fault_waves: u32,
    #[serde(default)]
    pub fault_collapses: u32,
    #[serde(default)]
    pub fault_heals: u32,
    #[serde(default)]
    pub fault_repairs: u32,
    #[serde(default)]
    pub polarity_poles: HashSet<Point>,
    #[serde(default)]
    pub polarity_attract: bool,
    #[serde(default)]
    pub polarity_flips: u32,
    #[serde(default)]
    pub polarity_shuffles: u32,
    #[serde(default)]
    pub polarity_shoves: u32,
    #[serde(default)]
    pub polarity_shield: u32,
    #[serde(default)]
    pub blink_pads: HashSet<Point>,
    #[serde(default)]
    pub blink_teleports: u32,
    #[serde(default)]
    pub blink_shuffles: u32,
    #[serde(default)]
    pub blink_overcharge: u32,
    pub crossfire_target: Option<(u16, u16)>,
    #[serde(default)]
    pub crossfire_warn_ticks: u32,
    #[serde(default)]
    pub crossfire_beam_ticks: u32,
    #[serde(default)]
    pub crossfire_strikes: u32,
    #[serde(default)]
    pub lighthouse_tower: Option<Point>,
    #[serde(default)]
    pub lighthouse_angle: usize,
    #[serde(default)]
    pub lighthouse_cells: Vec<Point>,
    #[serde(default)]
    pub lighthouse_warn_ticks: u32,
    #[serde(default)]
    pub lighthouse_beam_ticks: u32,
    #[serde(default)]
    pub lighthouse_rots: u32,
    #[serde(default)]
    pub lighthouse_strikes: u32,
    #[serde(default)]
    pub lighthouse_fizzles: u32,
    #[serde(default)]
    pub lighthouse_dim: u32,
    #[serde(default)]
    pub crumble_tiles: HashSet<Point>,
    #[serde(default)]
    pub crumble_collapses: u32,
    #[serde(default)]
    pub crumble_cracks: u32,
    #[serde(default)]
    pub comets: Vec<Comet>,
    #[serde(default)]
    pub comet_launches: u32,
    #[serde(default)]
    pub comet_deflections: u32,
    #[serde(default)]
    pub electro_magnets: HashSet<Point>,
    #[serde(default)]
    pub electro_attract: bool,
    #[serde(default)]
    pub electro_pulses: u32,
    #[serde(default)]
    pub electro_flips: u32,
    #[serde(default)]
    pub electro_shuffles: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub electro_grounded: std::collections::HashMap<Point, u32>,
    pub induction_poles: Vec<Point>,
    #[serde(default = "default_induction_attract")]
    pub induction_attract: bool,
    #[serde(default)]
    pub induction_tugs: u32,
    #[serde(default)]
    pub induction_flips: u32,
    #[serde(default)]
    pub induction_relocs: u32,
    #[serde(default)]
    pub induction_shield: u32,
    #[serde(default)]
    pub sludge_tiles: HashSet<Point>,
    #[serde(default)]
    pub sludge_spills: u32,
    #[serde(default)]
    pub sludge_settles: u32,
    #[serde(default)]
    pub thorn_tiles: HashSet<Point>,
    #[serde(default)]
    pub thorn_blooms: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub mirage_foods: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub mirage_spawns: u32,
    pub rocks: Vec<LandslideRock>,
    #[serde(default)]
    pub landslide_rolls: u32,
    #[serde(default)]
    pub phase_gates: HashSet<Point>,
    #[serde(default)]
    pub phase_solid: bool,
    #[serde(default)]
    pub phase_shifts: u32,
    #[serde(default)]
    pub quicksand: HashSet<Point>,
    #[serde(default)]
    pub quicksand_spreads: u32,
    #[serde(default)]
    pub quicksand_sink: u32,
    #[serde(default)]
    pub quicksand_sink2: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub quicksand_bot_sinks: std::collections::HashMap<usize, u32>,
    pub domino_tiles: HashSet<Point>,
    #[serde(default)]
    pub domino_waves: u32,
    #[serde(default)]
    pub domino_falls: u32,
    #[serde(default)]
    pub domino_drops: u32,
    #[serde(default)]
    pub domino_reshuffles: u32,
    pub lodestone: Option<Point>,
    #[serde(default)]
    pub lodestone_pulses: u32,
    #[serde(default)]
    pub lodestone_cooldown: u32,
    #[serde(default)]
    pub tar_pits: HashSet<Point>,
    #[serde(default)]
    pub tar_patches: Vec<Point>,
    #[serde(default)]
    pub tar_warnings: HashSet<Point>,
    #[serde(default)]
    pub tar_spreads: u32,
    #[serde(default)]
    pub sinkholes: HashSet<Point>,
    #[serde(default)]
    pub sinkhole_warnings: HashSet<Point>,
    #[serde(default)]
    pub sinkhole_collapses: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub cascade_water: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub cascade_warnings: HashSet<Point>,
    #[serde(default)]
    pub cascade_fronts: u32,
    #[serde(default)]
    pub cascade_douses: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub hail_tiles: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub hail_warnings: HashSet<Point>,
    #[serde(default)]
    pub hail_volleys: u32,
    #[serde(default)]
    pub hail_strikes: u32,
    #[serde(default)]
    pub hail_sweeps: u32,
    #[serde(default)]
    pub crusher_horizontal: bool,
    #[serde(default)]
    pub crusher_depth: u32,
    #[serde(default)]
    pub crusher_walls: HashSet<Point>,
    #[serde(default)]
    pub crusher_warnings: HashSet<Point>,
    #[serde(default)]
    pub crusher_slams: u32,
    #[serde(default)]
    pub crusher_retracts: u32,
    #[serde(default)]
    pub crusher_jams: u32,
    #[serde(default)]
    pub crusher_jam: u32,
    #[serde(default)]
    pub lava_tiles: HashSet<Point>,
    #[serde(default)]
    pub volcano_vents: Vec<Point>,
    #[serde(default)]
    pub volcano_eruptions: u32,
    #[serde(default)]
    pub meteor_showers: u32,
    #[serde(default)]
    pub asteroid_impacts: u32,
    pub tournament: Option<Tournament>,
    pub tornado: Option<Point>,
    #[serde(default)]
    pub tornado_gusts: u32,
    pub maelstrom: Option<Point>,
    #[serde(default)]
    pub maelstrom_swirls: u32,
    #[serde(default)]
    pub maelstrom_drifts: u32,
    #[serde(default)]
    pub maelstrom_calm: u32,
    #[serde(default)]
    pub rubble_tiles: HashSet<Point>,
    #[serde(default)]
    pub tremor_count: u32,
    pub meteor_strikes: u32,
    pub seismic_rubble: HashSet<Point>,
    #[serde(default)]
    pub seismic_quakes: u32,
    #[serde(default)]
    pub eclipse_flares: u32,
    #[serde(default)]
    pub eclipse_flare: u32,    #[serde(default)]
    pub tornado_spins: u32,
    pub sand_blasts: u32,
    #[serde(default)]
    pub bomb_carrier: Option<u8>,
    #[serde(default)]
    pub bomb_timer: u32,
    #[serde(default)]
    pub bomb_tags: u32,
    #[serde(default)]

    pub acid_puddles: HashSet<Point>,
    #[serde(default)]
    pub acid_drops: u32,
    #[serde(default)]
    pub puddle_tiles: HashSet<Point>,
    #[serde(default)]
    pub monsoon_downpours: u32,
    #[serde(default)]
    pub singularity_pulses: u32,
    #[serde(default)]
    pub laser_volleys: u32,
    #[serde(default)]
    pub laser_telegraph: Option<(bool, u16)>,
    #[serde(default)]
    pub singularity_drifts: u32,
    #[serde(default)]
    pub singularity_shield: u32,
    #[serde(default)]
    pub fire_tiles: HashSet<Point>,
    #[serde(default, with = "super::map_as_pairs")]
    pub fire_ttl: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub ash_tiles: HashSet<Point>,
    #[serde(default)]
    pub wildfire_ignitions: u32,
    pub event_horizon_drifts: u32,
    #[serde(default)]
    pub event_horizon_surges: u32,
    pub infected_ids: Vec<u8>,
    #[serde(default)]
    pub infection_spreads: u32,

    pub inferno_tiles: HashSet<Point>,
    pub inferno_hotspots: Vec<Point>,
    #[serde(default, with = "super::map_as_pairs")]
    pub inferno_burn: std::collections::HashMap<Point, u32>,
    pub inferno_flares: u32,
    pub inferno_burned: u32,

    #[serde(default)]
    pub mine_drops: u32,
    #[serde(default)]
    pub ricochet_bounces: u32,
    pub tsunami_edge: u8,
    #[serde(default)]
    pub tsunami_front: i32,
    #[serde(default)]
    pub tsunami_depth: i32,
    #[serde(default)]
    pub tsunami_warning: u32,
    #[serde(default)]
    pub tsunami_waves: u32,
    #[serde(default)]
    pub warp_targets: Option<(Point, Point)>,
    #[serde(default)]
    pub warp_relocate_countdown: u32,
    #[serde(default)]
    pub warp_relocations: u32,
    #[serde(default)]
    pub gravity_well_surges: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub belt_tiles: std::collections::HashMap<Point, Direction>,
    #[serde(default)]
    pub belt_shifts: u32,
    pub ice_tiles: HashSet<Point>,
    #[serde(default)]
    pub ice_slips: u32,
    pub singularity_wanders: u32,
    #[serde(default)]
    pub singularity_feeds: u32,
    #[serde(default)]
    pub turret_volleys: u32,
    #[serde(default)]
    pub turret_jammed: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub blaze_tiles: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub blaze_sources: Vec<Point>,
    #[serde(default)]
    pub firestorm_blazes: u32,
    #[serde(default)]
    pub geyser_vents: Vec<Point>,
    #[serde(default, with = "super::map_as_pairs")]
    pub geyser_jets: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub geyser_eruptions: u32,
    #[serde(default, with = "super::map_as_pairs")]
    pub decay_cracks: std::collections::HashMap<Point, u32>,
    #[serde(default)]
    pub decay_pits: HashSet<Point>,
    #[serde(default)]
    pub decay_collapses: u32,
    #[serde(default)]
    pub decay_tremors: u32,
    #[serde(default)]
    pub decay_repairs: u32,
}

#[must_use]
pub const fn default_player_level() -> u32 {
    1
}

#[must_use]
pub const fn default_xp_to_next_level() -> u32 {
    5
}

#[must_use]
pub const fn default_induction_attract() -> bool {
    true
}

#[must_use]
pub const fn default_roundabout_center() -> Point {
    Point { x: 0, y: 0 }
}

#[must_use]
pub const fn default_roundabout_clockwise() -> bool {
    true
}
