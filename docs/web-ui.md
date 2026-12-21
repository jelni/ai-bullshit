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
- **Keyboard input:** during play, a `keydown` listener maps `WASD`/arrow keys to
  `game.handle_input(Direction, player)` (arrows drive player 2). In the menu,
  `handle_menu_key` instead drives the shared searchable catalog: `/` searches,
  arrows/WASD navigate, Enter/Space starts the selected mode, Backspace edits,
  Escape clears, and `T` toggles autopilot.
- **`request_animation_frame`**: drives the loop; each frame advances the game with
  `game.update()` on a fixed tick and renders via `web::ui::draw`.

## `src/web/ui.rs` — canvas renderer

**`pub fn draw(game: &Game, ctx: &CanvasRenderingContext2d)`** — draws the whole game
state onto the 2D canvas: board cells, snake(s), food, entities, hazards, and overlays,
using theme colors. This is the web counterpart of the terminal renderer in
[`src/ui.rs`](ui/README.md); both read the same `Game` state, so gameplay is identical
across builds. `draw_menu_overlay` renders the shared playable-mode catalog as a
searchable eight-row canvas page with selection, match counts, and control hints.
