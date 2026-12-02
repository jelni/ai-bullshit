# AI & Pathfinding Modules

Reference for the two pathfinding support modules in `src/game/`. The full autopilot
decision pipeline (target selection, Hunter AI, verified-safe selection, fallbacks) is
documented in
[Architecture — Autopilot Safety Pipeline](../architecture/README.md#autopilot-safety-pipeline)
and [mechanics](../mechanics/README.md).

## `src/game/a_star_state.rs` — `AStarState`

The priority-queue node for A*: wraps a cell plus cost/heuristic fields and implements
`Ord`/`PartialOrd` (reversed, so `BinaryHeap` pops the lowest-cost node). Used by
`astar_search`, `astar_search_verified`, `get_boss_path`, and the flow-field fallback
searches in `game_struct.rs`.

## `src/game/flow_field.rs` — flow-field autopilot

- **`generate_flow_field(game, targets) -> HashMap<Point, Direction>`**: BFS from the
  target set outward, producing a direction field that leads every reachable cell to a
  target. Used by the arena bots of MassiveMultiplayer/Zombie-class modes for O(1)
  per-tick decisions.
- **`follow_flow_field(map, start)`**: walks the field from a start cell and returns
  the implied route; the caller then validates it with `path_is_safe` /
  `path_keeps_tail_reachable` and falls back to verified A* if unsafe
  (`test_flow_field*.rs`).

The main A* implementation itself (`astar_search`, `astar_search_verified`,
`path_is_safe`, `is_safe_final_p`, `trap_blocked_cells`, `reachable_space_after_path`,
`predicted_enemy_occupancy`, `rival_head_lane_mask`, …) lives in
[`game_struct.rs`](game-core.md#srcgamegame_structrs--the-game-struct-the-engine).
