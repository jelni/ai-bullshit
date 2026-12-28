# User Interface

The game ships two renderers over the same `Game` state:

- **Terminal UI** — `src/ui.rs` (feature `cli`), built on `crossterm`.
- **Web UI** — `src/web/ui.rs` (feature `wasm`), drawn on an HTML canvas. See
  [Web UI](../web-ui.md).

## Terminal UI (`src/ui.rs`)

All drawing goes through `pub fn draw<W: Write>(game: &Game, stdout: &mut W)`, which
dispatches on `game.state` to the current screen. Style comes from `src/color.rs`
(`Color` enum with `Theme`-driven palettes).

### Screens & overlays

- **Board rendering:** `draw_game`, `draw_background`, `draw_borders`, `draw_entities`
  (the big per-cell renderer for every entity/hazard type), `draw_status`,
  `draw_base_status`, `draw_powerup_status`, `draw_overlays`, `draw_countdown`.
- **Menus:** `draw_menu` (main menu), `draw_settings`, `draw_help`,
  `draw_enter_name`, `draw_confirm_quit`, `draw_chat`.
- **Meta screens:** `draw_achievements`, `draw_stats`, `draw_nft_shop`,
  `draw_skill_tree`, `draw_level_up`, `draw_level_editor`, `draw_bounty_board`,
  `draw_crafting`, `draw_merchant_shop`, `draw_companion_camp`, `draw_class_select`,
  `draw_equipment`, `draw_real_estate`, `draw_fishing`, `draw_battle_pass`,
  `draw_artifact_shrine`, `draw_faction_base`, `draw_quest_log`.
- **Mini-game boards:** `draw_space_port`, `draw_magic_academy`, `draw_hatchery`,
  `draw_vehicle_garage`, `draw_stock_market`, `draw_casino`.

Input handling (raw-mode keyboard events) lives in `src/main.rs`'s `run_game` loop.
Turn presses are governed by the **Input Engine** (`src/game/input.rs`):
a 4-deep buffer with accounted rejections (flashed at the head, never
silent), intent-preview arrows projected on the board, stale-intent
expiry, and press→applied latency accounting in the HUD and game-over
summary.

The board's light is governed by the **Shadow Engine**
(`src/game/shadow.rs`): a moving sun (Dawn/Day/Dusk/Night) casts real
occlusion shadows from walls, obstacles, and the snake's body into a
per-cell sunlight map that shades the floor in every renderer via
`render/scene.rs`. `U` toggles umbra view (sunlight map as density
glyphs); eating in shade pays shadow feasts, and lurking fills the
shade meter toward Umbral.

The music is conducted by the **Conductor Engine**
(`src/game/conductor.rs`): every subsystem's state (danger, momentum,
shadow sun, season front, hunt, boss, Calm dial) scores a target
intensity/tension/brightness, smoothed with fast attack and slow
release, and a section state machine (Drift/Groove/Build/Climax/
Dread/Release/Nocturne) decides the arrangement the sequencer plays
in both frontends. The HUD segment names the section, layers, and
the driving cause; Climax and Dread raise it to High priority.

The snake's body is governed by the **Serpent Engine**
(`src/game/serpent.rs`): a posture state machine (Cruise, Basking,
Feeding, Sprint, Alert, Umbral, Exhausted) drives connected
box-drawing body glyphs whose line weight is the posture (heavy =
Alert/gorged, thin = Sprint, dashed = Exhausted), a posture head
glyph, a posture-paced tongue flick on the cell ahead, scale
banding under a travelling wave, and a rattling tail at danger
severity 3+. Canvas renderers mirror it with ribbon girth, tint,
pupil dilation, forked tongue, and tail shake. It deliberately
adds no HUD segment — the strip is saturated; the body is the
display.

Game over is governed by the **Chronicle Engine**
(`src/game/chronicle.rs`): subsystem counters are distilled into
weighted run beats (merged, capped, pruned), score samples into an
arc sparkline, and the debrief prints as The Daily Coil — a bounded
front page (headline, grade, arc, three acts, turning point, lesson,
next-run objective) inside the 40x20 board. `C` pages through
turning points, the objective brief, and the full subsystem ledger
wrapped and paginated; the objective is carried into the next run
and tracked live. The web canvas draws the same page in a panel;
the screenshot rasterizer draws it as ink bars.

The board's smell is governed by the **Scent Engine**
(`src/game/scent.rs`): a five-channel diffusion field (food,
prey, rival, danger, own trail) emitted by every actor, decayed
by weather front, advected downwind in Gale/Storm, and blocked
by walls. The dominant channel tints the floor in every renderer
(terminal density glyphs, web/screenshot washes); `N` toggles the
overlay. The head samples the field every tick — the HUD segment
reports channel, gradient heading, strength, and track length —
tongue flicks sniff strong samples, danger scent warns and banks
Reflex charge, tracked arrivals pay a capped bonus, and hunt prey
read the player's self-scent, so downwind approaches are smelled
before they are seen.

The board's height is governed by the **Terrain Engine**
(`src/game/terrain.rs`): a seeded heightmap (levels 0–9, three
octaves of value noise hashed from the run seed, guaranteed
summits, flattened spawn clearing) rendered as a topographic
floor in every frontend — block-ramp glyphs in hypsometric
colours in the terminal, elevation washes with summit markers
on web/screenshot; backtick toggles it. Every head step is
graded: climbing drains Momentum stamina, descending refunds
it and builds a gravity streak that pays on eating, summits
claim once per run, valley floors refuel stamina, and hunt
prey flee uphill. The HUD segment reports head level, slope,
and drop streak live.

The landscape's drainage is governed by the **Water Engine**
(`src/game/water.rs`): flow-accumulation routing over the
heightmap (plateau-aware, so flats drain) gathers seeps,
streams, rivers, and sink lakes, with springs at high stream
heads — rendered as flow arrows in depth blues in the
terminal and depth washes with spring markers on
web/screenshot; `L` toggles it. Swimming with the current
refunds stamina and builds a surge streak that pays on
eating, fighting it drains, deep water taxes off-current
strokes, springs claim once for points and a drink, Rain and
Storm fronts raise the flood level, drought dries the seeps,
Snow freezes the surface walkable, swimming washes your own
scent trail out of the cell, and hunt prey avoid deep water.
The HUD segment reports depth, current, and surge streak live.

The landscape's vegetation is governed by the **Flora
Engine** (`src/game/flora.rs`): a seeded density field over
terrain and water — reeds at the water's edge, canopy in
wet lowlands, brush, grass, and pine scrub up high —
rendered as kind glyphs in density greens in the terminal
and green washes with canopy markers on web/screenshot;
`;` toggles it. Rain grows and spreads it, heat withers
it, snow holds it dormant, crossings trample visible
trails that spring back, and the snake carries seeds from
mature growth to sparse damp ground. Moving slowly through
dense flora conceals the head (prey sense it farther away)
and builds an ambush streak that pays on eating; sprinting
through cover rustles, breaks concealment, and bolts nearby
prey. Prey flee into cover and forage sprouts favour flora.
The HUD segment reports cover, concealment, and seeds live.

The landscape's air is governed by the **Wind Engine**
(`src/game/wind.rs`): a per-cell airflow field shaped by
the prevailing front wind, terrain exposure and lee
shelter, flora drag, and contour deflection, with gust
bands travelling downwind through strong fronts — sparse
streak arrows in the terminal, pale streaks on
web/screenshot; `'` toggles it. Scent plumes advect along
the local vector in every front, tailwinds refuel stamina
and headwinds drain it, a wind-in-face approach pays a
downwind bonus on eating, prey downwind wind the snake
and bolt, and strong air blows flora seeds to new ground.
The HUD segment reports compass, speed, and alignment
live.

The snake's body is governed by the **Thermal Engine**
(`src/game/thermal.rs`): a per-cell ambient temperature
field from season, front, sunlight, elevation, canopy,
water, and wind chill — frost and heat-shimmer marks in
the terminal, a blue-to-red wash on web/screenshot; `.`
toggles it. Body temperature lags behind the mean
microclimate along the snake (basking and swimming move it
fast, length slows it), and the zone — Torpid, Sluggish,
Warm, Hot, Overheating — drives stamina trickle/drain,
digestion rate, and a capped warm-streak eating bonus. The
HUD segment reports body temperature, zone, and trend
live.

Frames reach the terminal through the **Framebuffer Engine**
(`src/render/framebuffer.rs`): `ui::draw` renders into a buffer, the presenter
parses it into a styled cell grid sized to the terminal, and only changed
cells are emitted (unchanged frames emit nothing; sub-tolerance truecolor
drift does not repaint; over-long lines clip instead of wrapping; unmodelled
sequences fall back to verbatim output). `L` toggles the legacy full-repaint
renderer live, `--legacy-render` starts in it, and session byte totals print
on exit.

## Searchable main menu

`src/game/menu.rs` is the single source of truth for the main menu's 227 entries: 195
playable modes and 32 utility actions. `MenuEntry` (`MenuItem` as the search-oriented
alias) couples each label to its `MenuAction` and search aliases, so rendering and
activation cannot drift into separate lists. `MENU_ITEMS` and `MENU_ENTRIES` reference
the same registry. `filtered_menu_items` performs case-insensitive label/alias
matching, while `menu_page`
keeps the selected absolute index visible within a bounded page.

The terminal maps crossterm keys to `MenuInput` and calls `Game::handle_menu_input`;
`draw_menu` renders at most twelve rows plus query, controls, and match-count lines.
Use `/` to search, arrows/WASD to navigate, Backspace to edit, Escape to clear, and
Enter/Space to activate. Utility screens retain the current filter when returning to
the menu; starting a game or loading a save resets the catalog selection.

The web UI uses the same input model with `playable_only = true`, excluding terminal
utility screens. Its canvas overlay shows eight playable results at a time. Menu search
state is session-only and is not written to `SaveState` or `HistoryState`.
