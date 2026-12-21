# Testing

The project has two test layers: unit tests inside the crate and a large integration
suite in `tests/` (161 files).

## Running

```bash
cargo test                 # everything (default `cli` feature)
cargo test --features wasm # wasm-related targets where applicable
./clippy.sh                # cargo clippy -- -D warnings (pedantic + nursery are warn-level in Cargo.toml)
```

Randomness in tests uses `rand::rngs::StdRng` with fixed seeds (per AGENTS.md), which
keeps challenge modes (Daily/Weekly/…/Eon) deterministic and reproducible.

## Unit tests — `src/game/tests.rs`

Compiled under `#[cfg(test)]` and re-exported from `game/mod.rs`. Covers in-engine
behavior: multiplayer bot spawning, bot wall death, artifact effects, boss attacks,
A* portal usage, laser/portal safety checks, dungeon generation/loading, companions,
boss illusions, fog weather, boss path avoidance of lightning/meteors/turrets, bot
autopilot vs turrets, and more.

## Integration tests — `tests/`

Each file exercises the public `snake_game` library API (`Game`, modes, bots). Grouped
by theme:

- **Game modes:** `test_<mode>_mode.rs` for the hazard modes (acid rain, asteroids,
  avalanche, blizzard, … zombie, plus `test_game_mode.rs`, `test_sandbox_mode.rs`,
  `test_mirror_mode.rs`, `test_chaos_mode.rs`, `test_flood_mode.rs`, …).
- **Bosses:** `test_boss_*.rs` (behemoth, kraken, leviathan, mecha, phantom, timeweaver,
  engineer, trapper, glitch, variants, rage phase, wrap mode, …) and
  `test_multiple_bosses.rs`.
- **Autopilot / pathfinding:** `test_astar_*.rs`, `test_flow_field*.rs`,
  `test_bot_*.rs` (rival prediction, contested targets, cutoff hunting, tail chase,
  trap avoidance, zone awareness, space awareness, turret/lightning/black-hole/
  phantom avoidance, dungeon crawler, capture-the-flag, turf war, …),
  `test_dynamic_avoid*.rs`, `test_is_safe_final_p*.rs`, `test_mmo*.rs`.
- **Power-ups & items:** `test_emp_powerup.rs`, `test_nuke_powerup.rs`,
  `test_invisibility_powerup.rs`, `test_time_freeze.rs`, `test_poison_food.rs`,
  `test_decoy.rs`, `test_mitosis.rs`, `test_artifact_*.rs` (in unit tests too).
- **Meta systems:** `test_tournament_mode.rs`, `test_elo_integration.rs`,
  `test_battle_pass.rs`, `test_stock_market.rs`, `test_save_integrity.rs`,
  `test_ghost_replay.rs`, `test_king_of_the_hill.rs`, `test_capture_the_flag.rs`,
  `test_turf_war*.rs`, `test_zombie_mode.rs`, `test_pacman_mode.rs`,
  `test_bullet_hell.rs`, `test_dodgeball_mode.rs`, `test_miner_mode.rs`.
- **Classes:** `test_ninja_class.rs`, `test_ranger_class.rs`.

Every mode in `GameMode` and every major system has at least one dedicated test file.

## Autopilot meteor regressions and benchmarks

`tests/test_bot_path_verification.rs` covers vertical meteors hitting a moving body,
verified multi-tick Battle Royale escape routes, and the requirement that weighted A*
costs never substitute for actual arrival ticks. `tests/test_bot_zone_aware.rs` also
runs the fixed-seed 150-tick Battle Royale survival regression while asserting that
the head never leaves the safe zone. Its harness suppresses unrelated ambient hazards
with inert out-of-zone sentinels, and a separate fixed-body test proves that ambient
meteors never spawn on a body or next-head column.

```bash
cargo test --test test_bot_path_verification
cargo test --test test_bot_zone_aware
cargo bench --bench simulation_logic -- simulation/autopilot_meteor_safety
```

The Criterion group measures full vertical-meteor body replay and prioritized
Battle Royale escape selection separately from game setup.
