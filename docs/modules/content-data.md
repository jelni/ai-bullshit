# Content & Configuration Data

Reference for the enum/struct "content" modules in `src/game/` — mostly plain data
types (serde-serializable) that define themes, weather, items, and the
farm/simulation-flavored collectibles, plus the shop.

## Presentation & environment enums

- **`src/game/theme.rs` — `Theme`**: color themes (Classic, Premium, Cyberpunk, …);
  unlockable via the shop (`default_unlocked_themes` lists the starters).
- **`src/game/weather.rs` — `Weather`**: ambient weather (`Clear`, `Rain`, `Snow`,
  `Storm`, `Tornado`, `Sandstorm`, `Earthquake`, `Eclipse`, `Fog`, `Wildfire`,
  `Firestorm`). Gameplay effects are documented under
  [Weather System](../mechanics/README.md#weather-system).
- **`src/game/time_of_day.rs` — `TimeOfDay`**: day/night cycle affecting rendering and
  some mode rules.
- **`src/game/planet.rs` — `Planet`**: see [game-entities](game-entities.md).

## Shop & power-ups

- **`src/game/shop_item.rs` — `ShopItem`**: purchasable items (`Skin(char)`,
  `Theme(Theme)`, …); the 16 priced entries live in `misc.rs::AVAILABLE_ITEMS`,
  rendered by the NFT shop screen.
- **`src/game/power_up.rs` / `power_up_type.rs`**: see
  [game-entities](game-entities.md#pickups--cosmetics).

## Collectible / economy content enums

These back the various meta screens (real estate, fishing, hatchery, stock market,
casino, crafting, vehicle garage, faction base, …) drawn in `src/ui.rs`:

- **`src/game/artifact.rs` — `Artifact`**: equippable artifacts (Life Chalice, Coin
  Amulet, Ghost Cloak, …) with passive effects (`test_artifact_*`).
- **`src/game/craftable_item.rs` — `CraftableItem`**: items made at the crafting screen.
- **`src/game/crop.rs` — `Crop`**: Farmstead-mode crops grown on `Game::crops`.
- **`src/game/egg.rs` — `EggType`**: hatchery eggs (`eggs_on_board: HashMap<Point, EggType>`).
- **`src/game/equipment.rs` — `Equipment`**: equipment slots shown on the equipment screen.
- **`src/game/fish.rs` — `Fish`**: catchable fish for the fishing mini-game.
- **`src/game/real_estate.rs` — `Property`**: purchasable properties with
  `cost()` and `income_per_second()`.
- **`src/game/resource.rs` — `Resource`**: gatherable board resources
  (`resources: HashMap<Point, Resource>`).
- **`src/game/stock.rs` — `Stock`**: tradable stocks for the stock-market mini-game
  (`update_stock_market`, 19701; `test_stock_market.rs`).
- **`src/game/vehicle.rs` — `Vehicle`**: vehicles for the garage screen.
- **`src/game/companion.rs` — `Companion`/`CompanionType`**: see
  [game-entities](game-entities.md#mobile--creature-entities).
