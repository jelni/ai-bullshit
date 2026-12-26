# Game Core

Reference for the heart of the engine: `src/game/mod.rs`, `src/game/game_struct.rs`, and
the state/configuration modules that define what a game *is*.

## `src/game/mod.rs` — module wiring

Declares every `game` submodule and re-exports their public types with `pub use`, so
the rest of the crate refers to e.g. `game::Game`, `game::GameMode`, `game::Point`
(`Point` comes via `crate::snake`) without deep paths. Also contains shared imports
(`rand`, `serde`, `serde_with`, `web_time::Duration/Instant`) re-exported for the
submodules. `tests` is compiled only under `#[cfg(test)]`.

## `src/game/game_struct.rs` — the `Game` struct (the engine)

The single central state object (~31k lines, the largest file in the crate). The
`pub struct Game` holds every piece of mutable state: board dimensions, `wrap_mode`,
the player `snake`, `player2` and arena `bots`, food/bonus/poison food, power-ups,
`obstacles`, portals, mines, lasers, turrets, bosses, meteors, boulders, comets,
landslide rocks, goblins, weather, lightning, the black hole, safe-zone (Battle Royale),
history deque for time rewind, particles, floating texts, XP/levels, in-game upgrades,
quests/bounties/achievements progress, tournament state, and all the per-mode hazard
fields (tar pits, smog, resonance rings, drawbridge gates, lighthouse, lockgates,
shockwaves, moat, etc.) documented in [entities](../entities/README.md) and
[mechanics](../mechanics/README.md).

Key method groups on `impl Game`:

- **Construction & lifecycle:** `new(...)` for deterministic isolated games and
  `new_with_persistence(...)` for entropy-backed frontends with player state, plus
  `reset()` and `shift_timers(delta)` for wall-clock–driven effects.
- **Persistence:** `save_game`/`save_game_to_file`/`load_game` (1579) via `SaveState`;
  high-score files (`get_high_score_filename`, `load_high_scores_from_file`,
  `save_high_score*`); stats/ELO (`save_stats`, `update_elo`); custom levels
  (`save_custom_level`, `load_custom_level`).
- **Tick simulation:** `update()` (19461) — the per-tick orchestrator; mode-specific
  managers (`manage_resonance`, `manage_drawbridge`, `manage_lighthouse`,
  `manage_shockwave`, `manage_moat`, …), obstacle generators (`generate_maze_obstacles`,
  `generate_cave_obstacles`, `generate_campaign_obstacles`, `generate_dungeon_obstacles`),
  `rise_flood`, `evolve_game_of_life`.
- **Movement & collision:** `handle_input(dir, player)` (17988),
  `handle_autopilot_moves` (18119), `shoot_laser` (17909), `apply_gravity`,
  `apply_magnet`, `rewind_time` (18451), `gain_xp` (18764).
- **AI:** `calculate_autopilot_move` (28924), `calculate_p2_autopilot_move` (29054),
  `bot_smart_pathfind` (28106), `astar_pathfind` (28134), `get_boss_path` (19850),
  `is_safe_final_p` (28150), `path_is_safe` (29560), `contested_targets` (29745),
  `astar_search_verified_contested` (29783), `turf_war_frontier_targets` (18300).
  The layered safety pipeline is documented in
  [Architecture — Autopilot Safety Pipeline](../architecture/README.md#autopilot-safety-pipeline).
- **Hazard prediction helpers** used by both the engine and the bot:
  `meteor_impact_cells`, `meteor_position_after`, `rock_position_after`,
  `comet_position_after`, `boulder_position_after`, plus per-mode danger predicates
  (`lighthouse_danger_cell`, `resonance_danger_cell`, `crossfire_danger_cell`,
  `thorn_lashes`, `within_safe_zone`, `zone_margin_at`, `travel_dist`, `get_final_p`).
- **Progression hooks:** `update_quest_progress` (26865), `update_bounty_progress`
  (26900), `check_achievements` (26932), `cast_spell`, `spawn_turret`,
  `update_stock_market` (19701), `load_dungeon_room` (19746).
- **Feedback:** `spawn_floating_text` (19121), `spawn_particles` (19138).

## `src/game/game_state.rs`

`pub enum GameState` — the high-level screen/state machine the UI switches on
(e.g. menu, playing, game over, settings, shop screens).

## `src/game/game_mode.rs`

`pub enum GameMode` — all 190 game modes (SinglePlayer, Campaign, Tournament,
challenge modes from DailyChallenge to EonChallenge, and the large hazard-mode
family: Blizzard … HornetNest, SpiderWeb, RatNest, LocustSwarm, Hailstorm, Greenhouse, Crusher, Siren, Tumbleweed, Overgrowth, Knightfall, ExpressTrain, Roomba, Lawnmower, Forklift, Zamboni, Harvester, Bulldozer, CementMixer, GarbageTruck, StreetSweeper, FireTruck, Ambulance, PoliceCar, IceCreamTruck). A declarative macro generates both the enum and
family: Blizzard … HornetNest, SpiderWeb, RatNest, LocustSwarm, Hailstorm, Greenhouse, Crusher, Siren, Tumbleweed, Overgrowth, Knightfall, ExpressTrain, Roomba, Lawnmower, Forklift, Zamboni, Harvester, Bulldozer, CementMixer, GarbageTruck, StreetSweeper, FireTruck, Ambulance, PoliceCar, IceCreamTruck, MailTruck, TowTruck, Snowplow, Excavator, Crane, DumpTruck, AsphaltPaver, WheelLoader, SkidSteerLoader, BackhoeLoader, MotorGrader, WaterTruck, FuelTanker, VacuumTruck, ConcretePump, PileDriver, Trencher, Scraper, Telehandler, ScissorLift, BoomLift, SewerJetter, DirectionalDrill, HydroExcavator, ColdPlaner). A declarative macro generates both the enum and
`GameMode::ALL`, which the menu registry tests use to detect missing entries. Each
mode's rules are documented in [mechanics](../mechanics/README.md) and verified by
the per-mode files in [tests/](../../tests/).

## `src/game/menu.rs`

The shared main-menu catalog and input model. `MENU_ITEMS` contains one entry for
every `GameMode` plus the terminal utility actions; `MENU_ENTRIES` references the
same registry, and `MenuItem` is an alias for `MenuEntry`. `MenuAction` centralizes mode
startup, loading, screen navigation, editor/fishing initialization, and quit
confirmation. `activate`, `menu_entry`, `next_selection`, and `previous_selection`
preserve the original registry API. `MenuInput`, `Game::handle_menu_input`, and
`Game::activate_menu_action` are used by both front ends, while
`filtered_menu_items` and `menu_page` implement search and bounded scrolling.
Unit tests enforce catalog uniqueness and regression-check mode mappings against
`GameMode::ALL`; `tests/test_menu_registry.rs` verifies every registration and special
screen, and `tests/test_menu_catalog.rs` exercises search, pagination, and
cross-frontend use.

## `src/game/difficulty.rs`

`pub enum Difficulty` (`Easy`, `Normal`, `Hard`, `Insane`, `GodMode`) with
`next()`/`prev()` cycling helpers; controls the base tick rate in `main.rs`.

## `src/game/save_state.rs`

`pub struct SaveState` — serializable snapshot of `Game` written as JSON by
`save_game_to_file` and restored by `load_game`. Non-string-keyed maps are serialized
through `map_as_pairs` (see below). Save format and backwards compatibility are
documented in [Architecture — Persistence](../architecture/README.md#persistence--save-format)
and covered by `tests/test_save_integrity.rs`.

## `src/game/history_state.rs`

`pub struct HistoryState` — mirrors `SaveState` fields but is pushed onto
`Game::history` (a `VecDeque`) every N ticks so `rewind_time` can restore past states.

## `src/game/game_struct_patch.rs`

Currently an empty placeholder module (kept for out-of-line `Game` impl extensions).

## `src/game/campaign_maps.rs`

`CampaignMap` struct and `get_campaign_map(level, width, height) -> HashSet<Point>`
— procedurally builds the obstacle layout for each Campaign level (~86k lines of
generated map data/logic).

## `src/game/map_as_pairs.rs`

Serde helper `serialize`/`deserialize` that converts `HashMap<K, V>` with non-string
keys into JSON arrays of `[key, value]` pairs (and accepts the legacy form on read).
Used by `SaveState`/`HistoryState` for maps like `painted_tiles`, `eggs_on_board`,
`dungeon_grid`, and `blaze_tiles`.

## `src/game/misc.rs`

Shared constant data: `AVAILABLE_ITEMS` — the 16 `(ShopItem, price)` entries of the
NFT shop.

## `src/game/class.rs`

Re-export shim: `pub mod class; pub use class::{Class, HeroClass};` — the actual
`Class` type lives alongside `HeroClass` in `hero_class.rs` (see
[content-data](content-data.md)).

## Default-value modules

Tiny `const fn` providers for initial `Game` state, each in its own file:

- `default_campaign_level.rs` → `default_campaign_level() = 1`
- `default_elo.rs` → `default_elo() = 1000`
- `default_lives.rs` → `default_lives() = 3`
- `default_skin.rs` → `default_skin() = '█'`
- `default_wrap_mode.rs` → `default_wrap_mode() = false`
- `default_unlocked_themes.rs` → `default_unlocked_themes() -> Vec<Theme>`
