# User Interface

The game ships two renderers over the same `Game` state:

- **Terminal UI** — `src/ui.rs` (feature `cli`), built on `crossterm`.
- **Web UI** — `src/web/ui.rs` (feature `wasm`), drawn on an HTML canvas. See
  [Web UI](../web-ui.md).

## Terminal UI (`src/ui.rs`)

All drawing goes through `pub fn draw<W: Write>(game: &Game, stdout: &mut W)`, which
dispatches on `game.state` to the current screen. Style comes from `src/color.rs`
(`Color` enum with `Theme`-driven palettes).

### Screens & overlays

- **Board rendering:** `draw_game`, `draw_background`, `draw_borders`, `draw_entities`
  (the big per-cell renderer for every entity/hazard type), `draw_status`,
  `draw_base_status`, `draw_powerup_status`, `draw_overlays`, `draw_countdown`.
- **Menus:** `draw_menu` (scrolling main menu backed by `MENU_ENTRIES`),
  `draw_settings`, `draw_help`, `draw_enter_name`, `draw_confirm_quit`, `draw_chat`.
- **Meta screens:** `draw_achievements`, `draw_stats`, `draw_nft_shop`,
  `draw_skill_tree`, `draw_level_up`, `draw_level_editor`, `draw_bounty_board`,
  `draw_crafting`, `draw_merchant_shop`, `draw_companion_camp`, `draw_class_select`,
  `draw_equipment`, `draw_real_estate`, `draw_fishing`, `draw_battle_pass`,
  `draw_artifact_shrine`, `draw_faction_base`, `draw_quest_log`.
- **Mini-game boards:** `draw_space_port`, `draw_magic_academy`, `draw_hatchery`,
  `draw_vehicle_garage`, `draw_stock_market`, `draw_casino`.

Input handling (raw-mode keyboard events) lives in `src/main.rs`'s `run_game` loop.
Menu input delegates to the shared `Game` navigation and activation methods in
`src/game/menu.rs`; `draw_menu` uses `menu_window_start` to render at most eight rows
around the selection instead of drawing the full registry off-screen.
