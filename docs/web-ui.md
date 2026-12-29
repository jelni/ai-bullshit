# Web (WASM) UI

Documentation for the browser build of the game: `src/web/` and the static host page
`index.html`. Compiled only with the `wasm` feature (`wasm-bindgen`, `web-sys`,
`getrandom/js`).

## `index.html`

Static host page for GitHub Pages (deployed by `.github/workflows/pages.yml` on
every push to `main`). Dark-themed page with a `#game-container` div that the WASM app
replaces with a `<canvas>`. The layout is responsive: the canvas scales to the
viewport width in portrait and to the viewport height in landscape, with
safe-area insets, `touch-action: none` on the board, and no pull-to-refresh or
scroll interference during play. The canvas backing store scales with
`devicePixelRatio` (capped at 2) so the board stays sharp on phone screens.

## Mobile / touch support

The page is fully playable on a phone with no keyboard. Touch controls appear
automatically on coarse pointers (toggleable on any device, remembered in
`localStorage`) and are context-sensitive per game state, driven by the
`touch_context()` export (`State|offers=N|search=…|boss=…|quit=…`):

- **Playing**: swipe on the board to steer, or the on-screen D-pad (hold to
  repeat); verb buttons for sprint, laser, decision-deck offer (with a live
  offer-count badge) and cycle, pause, bot; a chip row for coilcraft
  guard/lash/shed, spell, rewind, items 1–4, farmstead, mute, quit; and an
  expandable Views row with every overlay toggle (HUD, wayfinder, reflex,
  territory, hunt, attune, gut, umbra, calm, and all engine view marks).
- **Menus and every other state** (settings, help, shops, skill tree, casino,
  stock market, bank, gacha, academy, expedition map, replay theater, level
  editor, game over, …): Up/Down/Left/Right + Select + Back buttons, swipe
  up/down on the board to scroll the selection, tap the board to confirm,
  plus state-specific chips (game-over retry/new-seed/replay/chronicle,
  replay transport, stock buy/sell, confirm-quit yes/no).
- **Text entry** (high-score name, seed entry, menu search) shows a real
  `<input>` so the on-screen keyboard works; keystrokes mirror into the game.

Every touch button and gesture sends the same `KeyboardEvent.key` value a
physical keyboard would, through the `touch_key()` export into the shared
`dispatch_key` path — the game cannot tell touch from keyboard, and no game
logic is forked. Desktop keyboard behavior is unchanged.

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
