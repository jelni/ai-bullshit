# Game Entities

Reference for the concrete entity structs living in `src/game/`. Gameplay behavior of
the hazards they represent is documented in [entities](../entities/README.md); this
page documents the data types and where the engine manipulates them (mostly in
`game_struct.rs`).

## Mobile / creature entities

- **`src/game/boss.rs` — `Boss`**: a boss entity (position, type, health, AI timers).
  Bosses are dynamic obstacles the autopilot must avoid; see
  `get_boss_path` and the `test_boss_*` integration tests.
- **`src/game/boss_type.rs` — `BossType`**: enum of boss archetypes (Shooter, Mage,
  Illusionist, Behemoth, Leviathan, Kraken, Mecha, Phantom, Timeweaver, Engineer,
  Trapper, Glitch, …). Lore per boss is in `bestiary.rs`.
- **`src/game/goblin.rs` — `Goblin`**: a roaming merchant/thief entity the snake can
  interact with; bots actively target it (`test_bot_targets_goblin.rs`).
- **`src/game/companion.rs` — `Companion` / `CompanionType`**: a helper creature that
  fights alongside the player (e.g. Sniper companion fires at targets).

## Projectiles & weapons

- **`src/game/laser.rs` — `Laser`**: a laser beam entity fired by `Game::shoot_laser`
  or bosses; lethal on contact, dynamic obstacle for pathfinding
  (`test_laser_death.rs`, `test_laser_dynamic.rs`).
- **`src/game/turret.rs` — `Turret`**: a stationary turret that periodically shoots;
  avoided by bots and bosses (`test_bot_avoids_turrets.rs`).

## Environmental hazards

- **`src/game/meteor.rs` — `Meteor`**: falling meteor with optional horizontal drift
  (`vx`). Predicted exactly by `meteor_position_after` / `meteor_impact_cells`.
- **`src/game/boulder.rs` — `Boulder`**: rolling boulder (Avalanche); predicted by
  `boulder_position_after`.
- **`src/game/landslide.rs` — `LandslideRock`**: Landslide-mode rolling rock, predicted
  by `rock_position_after`.
- **`src/game/comet.rs` — `Comet`**: diagonal streaking comet that leaves a burning
  trail; predicted by `comet_position_after`.

## Pickups & cosmetics

- **`src/game/power_up.rs` — `PowerUp`** and **`src/game/power_up_type.rs` —
  `PowerUpType`**: collectible power-ups (invincibility, EMP, nuke, time freeze,
  invisibility, …) with timed effects (`powerup_duration`).
- **`src/game/particle.rs` — `Particle`**: short-lived visual effect spawned by
  `spawn_particles`.
- **`src/game/floating_text.rs` — `FloatingText`**: rising damage/score text spawned
  by `spawn_floating_text`.

## World / mode structures

- **`src/game/planet.rs` — `Planet`**: selectable planet that modifies tick rate and
  weather; default unlocked planets are in `statistics.rs`.
- **`src/game/dungeon.rs` — `DungeonRoom`, `DungeonRoomType`, `generate_dungeon(...)`**:
  procedural dungeon grid (`dungeon_grid: HashMap<(i32, i32), DungeonRoom>`) used by
  Dungeon and DungeonCrawler modes; rooms are loaded via `load_dungeon_room`.
