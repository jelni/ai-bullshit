# Web (WASM) UI

Documentation for the browser build of the game: `src/web/` and the static host page
`index.html`. Compiled only with the `wasm` feature (`wasm-bindgen`, `web-sys`,
`getrandom/js`).

## `index.html`

Static host page for GitHub Pages (deployed by `.github/workflows/pages.yml` on
every push to `main`). Dark-themed page with a `#game-container` div that the WASM app
replaces with a `<canvas>`.

## `src/web/mod.rs` — bootstrap & main loop

- **`#[wasm_bindgen(start)] pub fn run()`**: entry point invoked when the WASM module
  loads. It installs `console_error_panic_hook`, reads the URL query string, creates a
  canvas (15 px per cell, board size from config) inside `#game-container`, and
  constructs a persistent `Game`.
- **URL parameters mirror the CLI flags**: `width`, `height`, `wrap`, `skin`,
  `theme`, `difficulty`, `bot`, `no-audio`, `legacy-render`, `vision`, plus the
  accessibility env names (`SNAKE_VISION`, `SNAKE_NARRATION`, `SNAKE_ASSIST_SPEED`,
  `SNAKE_REDUCED_MOTION`). Example:
  `?width=60&height=30&wrap=1&skin=@&theme=neon&difficulty=hard`.
- **Keyboard input is shared, not reimplemented**: browser keys convert to
  `keys::Key` and go through `keys::handle_key_event`, the exact handler the
  terminal uses, so every menu, shop, and subsystem verb works on the page with
  the same key. Loop-level keys match too: `J` reduced motion, `M` mute, `L`
  legacy text rendering, `F2` boss key (any key returns), menu UI sounds, and
  quit saves the game. The death countdown freezes play for 3 s like the CLI.
- **Tick rate is shared**: `Game::tick_rate_ms()` (difficulty, planet, faction,
  food, skin, gear, vehicle, power-up, accessibility assist; Replay Theater at
  the nominal 100 ms) drives both frontends.
- **Persistence is shared**: `storage` maps the game's file names
  (`stats.json`, `savegame.json`, high scores, custom level, ghost rivals,
  replays, seed records) to `localStorage` keys on the page and atomic files
  natively, so progress survives page reloads.

## `src/web/ui.rs` — canvas renderer

**`pub fn draw(game: &Game, ctx: &CanvasRenderingContext2d, legacy_text: bool)`** —
board states (menu, playing, paused, game over, expedition map, replay theater,
seed entry, academy) draw as canvas overlays over the board. Every other state —
help, settings, shops, skill tree, casino, bank, gacha, and the rest — renders
through the exact terminal screen code (`ui::draw` into an ANSI buffer via the
`term` shim, parsed by the Framebuffer Engine, painted cell by cell), so no
screen exists in the CLI that the page cannot show. Legacy mode (`L`) uses the
text path for all states. This is the web counterpart of the terminal renderer in
[`src/ui.rs`](ui/README.md); both read the same `Game` state, so gameplay is identical
across builds. `draw_menu_overlay` renders the shared playable-mode catalog as a
searchable eight-row canvas page with selection, match counts, and control hints.
