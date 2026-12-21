# Development Guide

Build, tooling, and CI reference for the repository.

## Build targets & features (`Cargo.toml`)

- Package `snake_game` 0.1.0, edition 2024.
- **Library** `src/lib.rs` built as `rlib` + `cdylib`.
- **Binary** `snake_game` (`src/main.rs`), requires the `cli` feature.
- **Features:**
  - `default = ["cli"]` — terminal binary (crossterm, clap, libc).
  - `wasm` — browser build (wasm-bindgen, web-sys, getrandom/js, …).
- **Lint config:** clippy `pedantic` and `nursery` set to `warn`, `allow_attributes`
  `warn`; `clippy.sh` escalates them with `-D warnings`.
- **Formatting:** `rustfmt.toml` (see file for the exact style knobs).
- **Dev-dependency:** `fastrand` for tests.

Typical commands:

```bash
cargo run                 # play in the terminal (default features)
cargo run -- --bot        # watch the autopilot
cargo build --features wasm --target wasm32-unknown-unknown   # web build
cargo test
cargo test --test test_menu_registry
cargo test --test test_menu_catalog
cargo bench --bench menu_catalog  # menu filtering and pagination
./clippy.sh
```

## Repository tooling

- **`clippy.sh`**: `cargo clippy -- -D warnings` — the quality gate used by AGENTS.md.
- **`.gitignore`**: standard Rust ignores (`/target`, etc.).
- **`AGENTS.md`**: agent working principles (autonomy, TDD, `StdRng` for
  determinism, entity-aware pathfinding, `./clippy.sh` verification).

## Continuous integration (`.github/workflows/`)

- **`pages.yml`** — builds the WASM game and deploys it to GitHub Pages when a PR
  targeting `main` is merged (or on manual dispatch).
- **`check-merge-conflicts.yml`** — on PRs from the `google-labs-jules[bot]` user,
  rebases the branch onto `origin/main` and pushes conflict resolutions.
- **`rules-auto-merge.yml`** — auto-merge bot for PRs from `google-labs-jules[bot]`:
  waits for the `check-conflicts` job and squash-merges when it succeeds.

## Project layout

```
src/lib.rs, main.rs, snake.rs, color.rs, ui.rs   # crate root & CLI
src/game/                                        # engine and shared menu registry
src/game/menu.rs                                 # menu labels, actions, search, and navigation
src/web/                                         # WASM UI
tests/                                           # 181 integration test files
docs/                                            # this documentation
index.html                                       # web host page
```
