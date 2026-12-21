# Source Module Reference

Module-by-module documentation of every file under `src/`. For gameplay rules see
[mechanics](../mechanics/README.md); for the autopilot pipeline see
[architecture](../architecture/README.md).

- [Core crate files](core.md) — `src/lib.rs`, `src/main.rs`, `src/ui.rs`, `src/snake.rs`,
  `src/color.rs`
- [Game core](game-core.md) — `src/game/mod.rs`, `game_struct.rs`, `game_state.rs`,
  `game_mode.rs`, `difficulty.rs`, `save_state.rs`, `history_state.rs`,
  `game_struct_patch.rs`, `campaign_maps.rs`, `map_as_pairs.rs`, `menu.rs`, `misc.rs`,
  `class.rs`, `default_*.rs`
- [Game entities](game-entities.md) — boss, goblin, companion, laser, turret, meteor,
  boulder, landslide, comet, power-up, particle, floating text, planet, dungeon
- [AI & pathfinding](ai-pathfinding.md) — `a_star_state.rs`, `flow_field.rs`
- [Progression & meta systems](progression.md) — quest, bounty, achievement,
  tournament, statistics, hero_class, spell, faction, in_game_upgrade, bestiary, beep
- [Content & configuration data](content-data.md) — theme, weather, time_of_day,
  shop_item, power_up_type, artifact, craftable_item, crop, egg, equipment, fish,
  real_estate, resource, stock, vehicle
