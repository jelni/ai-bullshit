# Web (WASM) UI

Documentation for the browser build of the game: `src/web/`, the static host page
`index.html`, and `.github/workflows/webassembly.yml`. The browser module is compiled
only with the `wasm` feature (`wasm-bindgen`, `web-sys`, `getrandom/js`).

## `index.html`

The static host page is deployed to GitHub Pages by `.github/workflows/pages.yml` when a
PR to `main` is merged. It loads `pkg/snake_game.js`, reports initialization failures in
`#game-container`, and provides a responsive layout for desktop and mobile screens.

The canvas keeps a 600×300 backing resolution and scales with CSS while preserving its
2:1 aspect ratio, so game coordinates and rendering remain unchanged at every display
size. On-screen direction and action buttons provide touch and mouse input. All controls
have accessible labels and keyboard focus styles.

## `src/web/mod.rs` — bootstrap, input, and main loop

- **`#[wasm_bindgen(start)] pub fn run()`** installs the panic hook, creates the canvas,
  constructs the game, binds input, draws the initial state, and starts the animation
  loop. Missing DOM elements, a missing 2D context, and unavailable browser APIs return
  descriptive `JsValue` errors.
- **Shared actions:** `WebAction` and `apply_action` implement movement, start/pause,
  restart, bot toggle, and laser behavior once for both keyboard and button input.
  `key_action` maps WASD to Player 1, arrow keys to Player 2, Space to start/laser, P to
  pause, T to bot mode, R to restart, and Enter to Player 2's laser. Recognized keys call
  `prevent_default` so arrows and Space do not scroll the page.
- **Button input:** `bind_button` connects the control IDs in `index.html` to the same
  actions through click listeners. Direction buttons control Player 1.
- **`request_animation_frame`** advances the game every 100 ms while playing and renders
  through `web::ui::draw`.
- **Input tests:** the `web::tests` module covers key mapping, menu/pause/resume/game-over
  transitions, firing, bot-session accounting, restart, and Player 1/Player 2 movement.

## `src/web/ui.rs` — canvas renderer

**`pub fn draw(game: &Game, ctx: &CanvasRenderingContext2d)`** draws the whole game
state onto the 2D canvas: board cells, snake(s), food, entities, hazards, and overlays,
using theme colors. This is the web counterpart of the terminal renderer in
[`src/ui.rs`](ui/README.md); both read the same `Game` state, so gameplay is identical
across builds.

## Verification and deployment

```bash
cargo test --no-default-features --features wasm --lib web::tests
cargo check --no-default-features --features wasm --target wasm32-unknown-unknown
wasm-pack build --target web --out-dir pkg -- --no-default-features --features wasm
```

The WebAssembly workflow runs the input tests and the same `wasm-pack` build used by
Pages on every pull request, every push to `main`, and manual dispatch. This catches
renderer syntax errors and browser-only dependency or API regressions before deployment.
