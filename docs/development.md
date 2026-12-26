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
cargo test --all-targets --no-fail-fast  # complete test and benchmark-target check
cargo test --test test_menu_registry
cargo test --test test_menu_catalog
cargo check --no-default-features --features wasm --target wasm32-unknown-unknown
./clippy.sh
cargo bench --no-run      # compile every Criterion benchmark
cargo bench               # run all Criterion benchmarks
cargo bench --bench menu_catalog  # menu filtering and pagination
cargo run --release --example playtest 5000 5  # headless autopilot playtest
cargo run --release --example screenshot -- /tmp/shot.ppm new neon  # headless render screenshot (PPM)
cargo run --release --example soundtrack -- /tmp/soundtrack.wav neon  # headless audio demo (WAV)
```

## Playtesting

`examples/playtest.rs` drives the autopilot through real games (default board,
Normal, several modes/seeds) and reports score, food, survival, deaths, and
banked offers per run, so balance/feel changes are judged on evidence. Its
first outing found every run hijacked into the merchant shop within 29-758
ticks, which led to the non-blocking interrupts subsystem
(`src/game/interrupts.rs`): merchant visits and level-up choices are banked
as offers and opened on demand with `V` instead of replacing the game
mid-run. Playtest before and after a vertical change and compare.

## Render engine

`src/render/` is the shared visual subsystem: `palette.rs` (truecolor theme
palettes), `lighting.rs` (point lights with smooth falloff, tint mixing,
vignette), `scene.rs` (per-frame shading: floor, border, snake gradient,
pulsing food), and `screenshot.rs` (software rasterizer for headless PPM
screenshots). Terminal `src/ui.rs` and web `src/web/ui.rs` ask the scene for
colors instead of hard-coding flat ones. Visual changes should ship with
before/after screenshots from `examples/screenshot.rs` (`legacy` mode
reproduces the old flat rendering for comparison).

## Audio engine

`src/audio/` is the shared sound subsystem: `synth.rs` (oscillators, ADSR
envelopes, stereo PCM rendering), `sfx.rs` (one synthesized voice per
`AudioEvent`; eating climbs a pentatonic ladder with the combo), `music.rs`
(seeded adaptive sequencer — per-theme root/scale/tempo, pad/bass/arp/hat
layers by run intensity, deterministic loopable bars), `mixer.rs` (mixing +
WAV export), and `player.rs` (terminal backend piping WAV to the system
player on a thread). The web backend (`src/web/audio.rs`) plays the same PCM
through `WebAudio`. The game only queues events (`src/game/sound.rs`,
`Game::drain_audio_events`); it never touches a device, so headless runs
stay silent — the old `beep()` terminal bell is retired. Audio changes
should ship with `examples/soundtrack.rs` level measurements.

## Repository tooling

- **`clippy.sh`**: `cargo clippy -- -D warnings` — the quality gate used by AGENTS.md.
- **Criterion benchmarks:** `benches/` covers isolated game construction, game updates,
  pathfinding, flow fields, map generation, menu catalog search, snake operations,
  serialization, and simulation logic. Benchmarks use `Game::new`, so they start from deterministic, isolated state and
  do not read or write player files.
- **`.gitignore`**: standard Rust ignores (`/target`, etc.).
- **`AGENTS.md`**: agent working principles (autonomy, TDD, `StdRng` for
  determinism, entity-aware pathfinding, `./clippy.sh` verification).

## Continuous integration (`.github/workflows/`)

- **`quality.yml`** — runs the complete test suite with `--all-targets --no-fail-fast`,
  `./clippy.sh`, all-target and benchmark compilation, and the feature-minimal WASM
  `cargo check` on pushes and PRs to `main`.
- **`pages.yml`** — builds the WASM game and deploys it to GitHub Pages when a PR
  targeting `main` is merged (or on manual dispatch).
- **`check-merge-conflicts.yml`** — on PRs from the `google-labs-jules[bot]` user,
  rebases the branch onto `origin/main` and pushes conflict resolutions.
- **`jules-auto-merge.yml`** — auto-merge bot for PRs from `google-labs-jules[bot]`:
  waits for the `check-conflicts` job and squash-merges when it succeeds.

## Project layout

```
src/lib.rs, main.rs, snake.rs, color.rs          # shared crate & CLI entry point
src/ui.rs                                        # terminal UI
src/game/                                        # engine and shared menu registry
src/game/menu.rs                                 # menu labels, actions, search, and navigation
src/web/                                         # WASM UI
benches/                                         # Criterion benchmarks
tests/                                           # 236 integration test files
docs/                                            # this documentation
index.html                                       # web host page
```
