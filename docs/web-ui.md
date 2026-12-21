# Web (WASM) UI

Documentation for the browser build of the game: `src/web/` and the static host page
`index.html`. Compiled only with the `wasm` feature (`wasm-bindgen`, `web-sys`,
`getrandom/js`).

## `index.html`

Static host page for GitHub Pages (deployed by `.github/workflows/pages.yml` when a PR
to `main` is merged). Dark-themed page with a `#game-container` div that the WASM app
replaces with a `<canvas>`.

## `src/web/mod.rs` — bootstrap & main loop

- **`#[wasm_bindgen(start)] pub fn run()`**: entry point invoked when the WASM module
  loads. It installs `console_error_panic_hook`, grabs `window`/`document`, creates a
  40x20-cell canvas (15 px per cell) inside `#game-container`, constructs a
  `Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal)`, and wraps game,
  canvas context, and document in `Rc<RefCell<_>>` for the closures.
- **Keyboard input:** in the menu, W/S or the up/down arrows navigate the shared registry
  and Space/Enter calls `game.activate_menu_selection()`. During play, the listener maps
  `WASD`/arrow keys to `game.handle_input(Direction, player)` (arrows drive player 2).
- **`request_animation_frame`**: drives the loop; each frame advances the game with
  `game.update()` on a fixed tick and renders via `web::ui::draw`.

## `src/web/menu.rs` — playable menu policy

Filters `MENU_ENTRIES` down to playable modes and provides wraparound navigation that
skips terminal-only actions. Its unit test covers filtered navigation and window bounds;
run it with `cargo test --features wasm --lib web::menu::tests`.

## `src/web/ui.rs` — canvas renderer

**`pub fn draw(game: &Game, ctx: &CanvasRenderingContext2d)`** — draws the whole game
state onto the 2D canvas: board cells, snake(s), food, entities, hazards, and overlays,
using theme colors. The menu state renders a nine-row scrolling view of the playable
entries from `MENU_ENTRIES` and returns before board rendering. Terminal-only shop and
settings actions are excluded through `playable_menu_entries`. This is the web counterpart
of the terminal renderer in [`src/ui.rs`](ui/README.md); both read the same `Game` state
and shared menu registry, so gameplay and playable-mode activation are identical across
builds.
