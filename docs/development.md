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
cargo test --no-default-features --features wasm --lib web::tests
cargo check --no-default-features --features wasm --target wasm32-unknown-unknown
wasm-pack build --target web --out-dir pkg -- --no-default-features --features wasm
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
- **`webassembly.yml`** — runs browser input tests and builds the WASM package on pull
  requests, pushes to `main`, and manual dispatches.
- **`check-merge-conflicts.yml`** — on PRs from the `google-labs-jules[bot]` user,
  rebases the branch onto `origin/main` and pushes conflict resolutions.
- **`rules-auto-merge.yml`** — auto-merge bot for PRs from `google-labs-jules[bot]`:
  waits for the `check-conflicts` job and squash-merges when it succeeds.

## Project layout

```
src/lib.rs, main.rs, snake.rs, color.rs, ui.rs   # crate root & CLI
src/game/                                        # engine (see docs/modules/)
src/web/                                         # WASM UI
tests/                                           # 161 integration test files
docs/                                            # this documentation
index.html                                       # web host page
```
