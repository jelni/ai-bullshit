# Progression & Meta Systems

Reference for the modules under `src/game/` that implement quests, achievements,
tournaments, statistics, spells, classes, and dungeons — the long-term progression
layer on top of the core snake loop.

## Quests, bounties, achievements

- **`src/game/quest.rs` — `Quest`, `QuestType`, `QuestStatus`**: dynamic quests whose
  progress is advanced by `Game::update_quest_progress(q_type, amount)` (26865) and
  rendered in the quest-log screen.
- **`src/game/bounty.rs` — `Bounty`, `BountyType`**: timed bounties with coin rewards;
  `Bounty::new(b_type, reward_coins)`, `is_completed()`; progress via
  `Game::update_bounty_progress` (26900); rendered by the bounty board overlay.
- **`src/game/achievement.rs` — `Achievement`**: enum of unlockable achievements,
  checked by `Game::check_achievements` (26932) and shown on the achievements screen.

## Tournaments & ELO

- **`src/game/tournament.rs`**: full tournament engine.
  - `TournamentEntrant`, `MatchOutcome`, `TournamentResult`, `Tournament`.
  - `elo_ratings(rating_a, rating_b, score_a) -> (u32, u32)` — ELO update function.
  - `Tournament::new(rng: &mut StdRng, player_name, player_elo)` builds a bracket;
    `current_match`, `record_result`, `champion_name`, `status_line`, etc. drive the
    Tournament mode. Covered by `tests/test_tournament_mode.rs` and
    `tests/test_elo_integration.rs`.
- **`src/game/statistics.rs`**: `Statistics` struct (persistent player stats saved via
  `Game::save_stats`) plus `default_unlocked_planets() -> Vec<Planet>`.

## Classes, spells, factions, upgrades

- **`src/game/hero_class.rs` — `HeroClass`** (and `Class`, re-exported via
  `class.rs`): playable hero classes (Mage, Ranger, Ninja, Paladin, Engineer, Druid,
  …) with distinct perks (e.g. Druid ignores weather penalties; Paladin has a life
  timer; Engineer spawns turrets). Selected on the class-select screen.
- **`src/game/spell.rs` — `SpellType`**: castable spells with `cost()` in mana, applied
  by `Game::cast_spell` (413).
- **`src/game/faction.rs` — `Faction`**: joinable factions with `name()`/`description()`.
- **`src/game/in_game_upgrade.rs` — `InGameUpgrade`**: level-up upgrades with
  `name()`/`description()`; chosen from `level_up_options` on the level-up screen and
  stored in `in_game_upgrades: HashMap<InGameUpgrade, u32>`.

## Dungeons & bestiary

- **`src/game/dungeon.rs`**: see [game-entities](game-entities.md#world--mode-structures).
- **`src/game/bestiary.rs` — `get_boss_lore(boss_type, kills)`**: unlockable lore text
  per `BossType`, revealed after defeating that boss.

## Audio

- **`src/game/beep.rs` — `beep()`**: terminal bell sound effect for events.
