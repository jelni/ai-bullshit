# Core Crate Files

Reference for the crate root and the top-level modules that every other part of the
codebase builds on: `src/lib.rs`, `src/main.rs`, `src/snake.rs`, and `src/color.rs`.

## `src/lib.rs` — library root

Declares the public module tree of the `snake_game` library crate:

```rust
pub mod color;
pub mod game;
pub mod snake;
#[cfg(feature = "cli")]
pub mod ui;
#[cfg(feature = "wasm")]
pub mod web;
```

- `color`, `game`, and `snake` are always compiled.
- `ui` (terminal renderer) is only compiled with the `cli` feature (default).
- `web` (WASM/canvas renderer) is only compiled with the `wasm` feature.

The crate is built as both an `rlib` (for tests and the CLI binary) and a `cdylib`
(for `wasm-bindgen`, see `Cargo.toml`).

## `src/main.rs` — CLI binary entry point

The `snake_game` binary (requires the `cli` feature). Responsibilities:

1. **Argument parsing** via `clap` (`Args` struct): `--width` (40), `--height` (20),
   `--wrap`, `--skin` (default `█`), `--theme`, `--difficulty`, and `--bot`
   (starts the game with the autopilot enabled).
2. **Validation:** board dimensions must be at least 10x10, and the terminal must be
   larger than the board; otherwise the process exits with an error message.
3. **Panic hook:** restores the terminal (raw mode off, cursor shown, alternate screen
   left) before delegating to the default hook, so a panic never leaves the terminal
   broken.
4. **Terminal setup:** enables crossterm raw mode, enters the alternate screen, and
   hides the cursor. All of this is reverted on exit, including on error paths.
5. **Main loop (`run_game`):** imports the shared `snake_game` modules, constructs
   `Game::new_with_persistence(width, height, wrap, skin, theme, difficulty)`, optionally
   enables `auto_pilot`, then loops:
   - Computes a base tick rate from `Difficulty` (Easy 200 ms … GodMode 30 ms), scaled
     by the current `Planet` (Moon ×1.5, Jupiter ×0.7, etc.) and adjusted dynamically
     by session stats (food eaten, sprinting, power-ups).
   - Polls keyboard events with crossterm and feeds directions to
     `game.handle_input(dir, player)`.
   - Advances the simulation with `game.update()` on each tick and renders every frame
     with `ui::draw(&game, stdout)`.

## `src/snake.rs` — the snake itself

- **`Direction`** enum (`Up`, `Down`, `Left`, `Right`) with `is_opposite(self, other)`
  used to reject 180° turns.
- **`Point`** struct (`x: u16`, `y: u16`) — the universal board coordinate. All board
  cells, entities, and hazards use `Point`.
- **`Snake`** struct: an ordered `Vec<Point>` of body cells (head first) plus a body
  lookup map. Methods:
  - `new(start)` — single-cell snake at `start`.
  - `head()` — current head cell.
  - `move_to(new_head, grow)` — advances the head; pops the tail unless `grow`.
  - `rebuild_map()` — rebuilds the body lookup map (used after teleports/portals).
  - `shrink_tail()` — removes the tail cell.

## `src/color.rs` — color abstraction

`Color` enum mirroring the subset of crossterm colors the game uses, with bidirectional
`From` conversions to/from `crossterm::style::Color` so the CLI renderer can emit ANSI
codes while the rest of the code (web UI, chat log, tests) stays renderer-agnostic.
