//! Biome Engine: the world itself migrates while you play.
//!
//! Playtest evidence (2026-12-27, headless autopilot, 8000 ticks x
//! 3 seeds): long runs are visually and mechanically static between
//! arena shifts — the same theme palette, the same empty floor, food
//! gaps up to 1305 ticks with nothing on the board worth routing
//! for. The arena changed the architecture and contracts changed
//! the objective, but the *world* never changed: food #1 and food
//! #200 happen in the same place.
//!
//! The biome director fixes that vertically, for every supported
//! mode at once. Every [`FOOD_PER_BIOME`] food the world migrates
//! through a five-biome cycle — Meadow, Frostfall, Ember Wastes,
//! Abyssal Deep, Crystal Cavern — and each biome is a real place,
//! not a recolor:
//!
//! * **Identity.** Each biome carries its own palette stops; the
//!   render scene blends floor/border/accent from the previous
//!   biome to the new one over [`TRANSITION_TICKS`] ticks, so the
//!   migration is seen, not snapped. The Abyssal Deep also drops
//!   ambient light to near-darkness (food and glowshrooms become
//!   the light sources).
//! * **Terrain.** Each biome scatters its own terrain tiles on the
//!   board — blooms, frost shards, ember vents, glowshrooms,
//!   crystals — placed with spacing, off every occupied cell, from
//!   the director's private RNG stream (never `Game::rng`, so
//!   seeded runs stay seeded). Tiles respawn as they are used, so
//!   there is always something worth routing for between foods.
//! * **Mechanics.** Blooms refresh the combo window; frost shards
//!   freeze it outright; ember vents telegraph then erupt (caught
//!   on one: combo lost, score singed — never a life, the telegraph
//!   is the fairness); glowshrooms flare the darkness back for a
//!   while; crystals chain for escalating points. Riskier biomes
//!   pay a per-food bonus, so the deep places are worth surviving.
//! * **Weather of place.** Ambient particles follow the biome:
//!   petals, snowfall, rising embers, drifting spores, crystal
//!   sparkles — the air itself tells you where you are.
//!
//! Cycles escalate: each full loop through the five biomes scatters
//! denser terrain and pays richer food bonuses, so a long run keeps
//! deepening instead of plateauing.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::GameMode;
use crate::color::Color;
use crate::snake::Point;

/// Food eaten in one biome before the world migrates.
pub const FOOD_PER_BIOME: u32 = 15;
/// Ticks the palette blend from old biome to new one takes.
pub const TRANSITION_TICKS: u32 = 50;
/// Ember-vent cycle length in ticks (dormant -> warning -> erupt).
pub const VENT_PERIOD_TICKS: u32 = 260;
/// Ticks a vent spends erupting at the start of its cycle.
pub const VENT_ERUPT_TICKS: u32 = 24;
/// Ticks a vent telegraphs before erupting.
pub const VENT_WARN_TICKS: u32 = 70;
/// Score singed off when caught on an erupting vent.
pub const VENT_PENALTY: u32 = 30;
/// Ticks a frost shard freezes the combo window.
pub const COMBO_FREEZE_TICKS: u32 = 90;
/// Ticks a glowshroom flares the Abyssal darkness back.
pub const LIGHT_FLARE_TICKS: u32 = 180;
/// Ticks to reach the next crystal before the chain resets.
pub const CRYSTAL_CHAIN_TICKS: u32 = 120;
/// Minimum Manhattan spacing between terrain tiles.
pub const TILE_SPACING: u16 = 3;

/// The five places a run migrates through, in cycle order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Biome {
    #[default]
    Meadow,
    Frostfall,
    EmberWastes,
    AbyssalDeep,
    CrystalCavern,
}

/// Palette stops a biome blends into the theme palette. Kept as raw
/// RGB triples so this module stays render-agnostic; the scene
/// converts and blends.
#[derive(Clone, Copy, Debug)]
pub struct BiomePalette {
    pub floor_deep: (u8, u8, u8),
    pub floor_light: (u8, u8, u8),
    pub border_a: (u8, u8, u8),
    pub border_b: (u8, u8, u8),
    pub accent: (u8, u8, u8),
    /// How strongly this biome overrides the theme palette (0..=1).
    pub strength: f32,
    /// Ambient-light multiplier while in this biome.
    pub ambient: f32,
}

/// Ambient-air spec for a biome: what falls/rises/drifts here.
#[derive(Clone, Copy, Debug)]
pub struct AmbientSpec {
    pub glyph: char,
    pub color: Color,
    /// Vertical velocity per tick (negative rises).
    pub vy: f32,
    /// Spawn-rate multiplier over the plain mote trickle.
    pub rate: f32,
}

impl Biome {
    pub const ALL: [Self; 5] = [
        Self::Meadow,
        Self::Frostfall,
        Self::EmberWastes,
        Self::AbyssalDeep,
        Self::CrystalCavern,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Meadow => 0,
            Self::Frostfall => 1,
            Self::EmberWastes => 2,
            Self::AbyssalDeep => 3,
            Self::CrystalCavern => 4,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Meadow => "Meadow",
            Self::Frostfall => "Frostfall",
            Self::EmberWastes => "Ember Wastes",
            Self::AbyssalDeep => "Abyssal Deep",
            Self::CrystalCavern => "Crystal Cavern",
        }
    }

    /// One-line identity shown on migration and in the HUD tooltip
    /// sense: what this place does to you.
    #[must_use]
    pub const fn tagline(self) -> &'static str {
        match self {
            Self::Meadow => "blooms refresh your combo",
            Self::Frostfall => "frost shards freeze the combo clock",
            Self::EmberWastes => "vents telegraph, then erupt",
            Self::AbyssalDeep => "darkness; glowshrooms are light",
            Self::CrystalCavern => "chain crystals for escalating points",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Meadow => '\u{2740}',        // ❀
            Self::Frostfall => '\u{2744}',     // ❄
            Self::EmberWastes => '\u{1f525}',  // 🔥
            Self::AbyssalDeep => '\u{1f30a}',  // 🌊
            Self::CrystalCavern => '\u{1f48e}', // 💎
        }
    }

    /// Terrain tile name / glyph / legacy color for this biome.
    #[must_use]
    pub const fn tile_name(self) -> &'static str {
        match self {
            Self::Meadow => "bloom",
            Self::Frostfall => "frost shard",
            Self::EmberWastes => "ember vent",
            Self::AbyssalDeep => "glowshroom",
            Self::CrystalCavern => "crystal",
        }
    }

    #[must_use]
    pub const fn tile_glyph(self) -> char {
        match self {
            Self::Meadow => '\u{273f}',       // ✿
            Self::Frostfall => '\u{2736}',    // ✶
            Self::EmberWastes => '\u{25b2}',  // ▲
            Self::AbyssalDeep => '\u{2726}',  // ✦
            Self::CrystalCavern => '\u{25c6}', // ◆
        }
    }

    #[must_use]
    pub const fn tile_color(self) -> Color {
        match self {
            Self::Meadow => Color::Magenta,
            Self::Frostfall | Self::CrystalCavern => Color::Cyan,
            Self::EmberWastes => Color::Red,
            Self::AbyssalDeep => Color::Green,
        }
    }

    /// Base points for using one terrain tile (crystals scale with
    /// the chain instead; vents pay nothing and can singe).
    #[must_use]
    pub const fn tile_points(self) -> u32 {
        match self {
            Self::Meadow => 8,
            Self::Frostfall => 15,
            Self::EmberWastes => 0,
            Self::AbyssalDeep => 25,
            Self::CrystalCavern => 10,
        }
    }

    /// Per-food bonus paid while in this biome, before cycle
    /// escalation. The dangerous/dark places pay for the risk.
    #[must_use]
    pub const fn food_bonus(self) -> u32 {
        match self {
            Self::Meadow => 0,
            Self::Frostfall => 2,
            Self::EmberWastes => 4,
            Self::AbyssalDeep => 6,
            Self::CrystalCavern => 3,
        }
    }

    #[must_use]
    pub const fn palette(self) -> BiomePalette {
        match self {
            Self::Meadow => BiomePalette {
                floor_deep: (10, 26, 12),
                floor_light: (24, 52, 26),
                border_a: (46, 120, 58),
                border_b: (140, 200, 90),
                accent: (255, 150, 200),
                strength: 0.55,
                ambient: 1.05,
            },
            Self::Frostfall => BiomePalette {
                floor_deep: (10, 18, 34),
                floor_light: (30, 52, 84),
                border_a: (90, 160, 220),
                border_b: (200, 235, 255),
                accent: (170, 225, 255),
                strength: 0.8,
                ambient: 1.0,
            },
            Self::EmberWastes => BiomePalette {
                floor_deep: (30, 10, 6),
                floor_light: (62, 24, 10),
                border_a: (200, 80, 30),
                border_b: (255, 170, 60),
                accent: (255, 120, 40),
                strength: 0.85,
                ambient: 0.9,
            },
            Self::AbyssalDeep => BiomePalette {
                floor_deep: (2, 6, 16),
                floor_light: (6, 18, 38),
                border_a: (16, 60, 110),
                border_b: (40, 140, 180),
                accent: (80, 255, 200),
                strength: 0.9,
                ambient: 0.32,
            },
            Self::CrystalCavern => BiomePalette {
                floor_deep: (18, 8, 34),
                floor_light: (42, 20, 70),
                border_a: (130, 80, 220),
                border_b: (90, 220, 255),
                accent: (200, 140, 255),
                strength: 0.85,
                ambient: 0.85,
            },
        }
    }

    #[must_use]
    pub const fn ambient_spec(self) -> AmbientSpec {
        match self {
            Self::Meadow => AmbientSpec {
                glyph: '\u{2740}',
                color: Color::Magenta,
                vy: 0.03,
                rate: 0.8,
            },
            Self::Frostfall => AmbientSpec {
                glyph: '\u{2744}',
                color: Color::White,
                vy: 0.09,
                rate: 2.2,
            },
            Self::EmberWastes => AmbientSpec {
                glyph: '\u{00b7}',
                color: Color::Yellow,
                vy: -0.11,
                rate: 2.0,
            },
            Self::AbyssalDeep => AmbientSpec {
                glyph: '\u{00b7}',
                color: Color::Cyan,
                vy: -0.02,
                rate: 1.1,
            },
            Self::CrystalCavern => AmbientSpec {
                glyph: '\u{2726}',
                color: Color::Cyan,
                vy: 0.01,
                rate: 1.4,
            },
        }
    }
}

/// One terrain tile. `phase_seed` staggers vent cycles (and is
/// harmless decoration for the other biomes).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TerrainTile {
    pub point: Point,
    pub phase_seed: u32,
}

/// Where an ember vent is in its cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VentState {
    Dormant,
    Warning,
    Erupting,
}

#[must_use]
pub const fn vent_state(tile: TerrainTile, tick: u32) -> VentState {
    let phase = tick.wrapping_add(tile.phase_seed) % VENT_PERIOD_TICKS;
    if phase < VENT_ERUPT_TICKS {
        VentState::Erupting
    } else if phase >= VENT_PERIOD_TICKS - VENT_WARN_TICKS {
        VentState::Warning
    } else {
        VentState::Dormant
    }
}

/// What using a terrain tile did, reported to `Game` so it can pay
/// score, fire feedback, and narrate without this module reaching
/// into run state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileOutcome {
    Bloom { points: u32 },
    FrostShard { points: u32 },
    VentBurst { penalty: u32 },
    Glowshroom { points: u32 },
    Crystal { points: u32, chain: u32 },
}

/// Per-run biome state. Owned by `Game`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BiomeDirector {
    pub current: Biome,
    /// Biome being blended away from during a transition.
    pub previous: Biome,
    pub transition_ticks_left: u32,
    /// Completed migrations this run.
    pub shifts: u32,
    /// `food_eaten_session` value that triggers the next migration.
    pub next_shift_food: u32,
    pub tiles: Vec<TerrainTile>,
    /// Terrain has been scattered for the starting biome.
    pub seeded: bool,
    pub collected_total: u32,
    pub collected_this_biome: u32,
    pub vent_hits: u32,
    pub bonus_points_total: u32,
    pub crystal_chain: u32,
    pub crystal_chain_ticks: u32,
    pub combo_freeze_ticks: u32,
    pub light_flare_ticks: u32,
    /// Private splitmix stream; never `Game::rng`.
    rng_state: u64,
}

impl Default for BiomeDirector {
    fn default() -> Self {
        Self {
            current: Biome::Meadow,
            previous: Biome::Meadow,
            transition_ticks_left: 0,
            shifts: 0,
            next_shift_food: FOOD_PER_BIOME,
            tiles: Vec::new(),
            seeded: false,
            collected_total: 0,
            collected_this_biome: 0,
            vent_hits: 0,
            bonus_points_total: 0,
            crystal_chain: 0,
            crystal_chain_ticks: 0,
            combo_freeze_ticks: 0,
            light_flare_ticks: 0,
            rng_state: 0xB10E_5EED_0000_0001,
        }
    }
}

impl BiomeDirector {
    /// Reset for a new run, deriving the private stream from the
    /// run seed so a seeded run migrates through the same terrain.
    pub fn reset(&mut self, run_seed: u64) {
        *self = Self::default();
        self.rng_state = super::splitmix64(run_seed ^ 0xB10E_5EED_5EED_0001).max(1);
    }

    /// Same board-ownership rule as the living arena: authored,
    /// shared, or self-transforming boards keep their own world.
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Completed full loops through the five biomes; drives terrain
    /// density and bonus escalation.
    #[must_use]
    pub const fn cycle(&self) -> u32 {
        self.shifts / 5
    }

    /// Transition blend factor: 0 = previous biome, 1 = current.
    #[must_use]
    pub fn blend(&self) -> f32 {
        if self.transition_ticks_left == 0 {
            return 1.0;
        }
        let done = TRANSITION_TICKS.saturating_sub(self.transition_ticks_left);
        #[expect(clippy::cast_precision_loss, reason = "tick counts are tiny")]
        let t = done as f32 / TRANSITION_TICKS as f32;
        // Smoothstep so the migration eases in and out.
        t * t * 2.0f32.mul_add(-t, 3.0)
    }

    /// Per-food bonus right now, escalated by completed cycles.
    #[must_use]
    pub const fn food_bonus_now(&self) -> u32 {
        self.current.food_bonus() + self.cycle()
    }

    /// Terrain tiles to scatter on a board of this size right now:
    /// denser on bigger boards and later cycles, capped so terrain
    /// never becomes clutter.
    #[must_use]
    pub fn tile_target(&self, width: u16, height: u16) -> usize {
        let area = usize::from(width) * usize::from(height);
        let base = area / 90;
        let escalated = base + usize::try_from(self.cycle().min(4)).unwrap_or(4) * 2;
        escalated.clamp(4, 18)
    }

    /// HUD fragment, e.g. `❄ Frostfall · shard x3 · next 7 food`.
    #[must_use]
    pub fn hud_label(&self, food_eaten: u32) -> String {
        use std::fmt::Write as _;
        let to_next = self.next_shift_food.saturating_sub(food_eaten);
        let mut label = format!(
            "{} {}",
            self.current.glyph(),
            self.current.name()
        );
        if self.cycle() > 0 {
            let _ = write!(label, " II{}", "+".repeat(self.cycle() as usize));
        }
        if self.collected_this_biome > 0 {
            let _ = write!(
                label,
                " · {} x{}",
                self.current.tile_name(),
                self.collected_this_biome
            );
        }
        if self.combo_freeze_ticks > 0 {
            label.push_str(" · combo frozen");
        }
        if self.current == Biome::AbyssalDeep && self.light_flare_ticks > 0 {
            label.push_str(" · lit");
        }
        let _ = write!(label, " · {} in {to_next} food", self.current.next().name());
        label
    }

    const fn next_u64(&mut self) -> u64 {
        self.rng_state = super::splitmix64(self.rng_state);
        self.rng_state
    }

    const fn next_below(&mut self, bound: u64) -> u64 {
        if bound == 0 {
            return 0;
        }
        self.next_u64() % bound
    }

    /// Scatter fresh terrain for the current biome, avoiding every
    /// occupied cell and keeping tiles spaced apart. Replaces any
    /// existing tiles.
    pub fn scatter(&mut self, width: u16, height: u16, occupied: &HashSet<Point>) {
        self.tiles.clear();
        let target = self.tile_target(width, height);
        for _ in 0..target {
            if let Some(tile) = self.place_one(width, height, occupied) {
                self.tiles.push(tile);
            }
        }
        self.seeded = true;
    }

    /// Place one tile on a free, spaced interior cell, if one can
    /// be found in a bounded number of tries.
    pub fn place_one(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
    ) -> Option<TerrainTile> {
        if width < 8 || height < 8 {
            return None;
        }
        for _ in 0..96 {
            let x = 1 + u16::try_from(self.next_below(u64::from(width - 2))).unwrap_or(0);
            let y = 1 + u16::try_from(self.next_below(u64::from(height - 2))).unwrap_or(0);
            let point = Point { x, y };
            if occupied.contains(&point) {
                continue;
            }
            let too_close = self.tiles.iter().any(|tile| {
                tile.point.x.abs_diff(point.x) + tile.point.y.abs_diff(point.y) < TILE_SPACING
            });
            if too_close {
                continue;
            }
            let phase_seed =
                u32::try_from(self.next_below(u64::from(VENT_PERIOD_TICKS))).unwrap_or(0);
            return Some(TerrainTile { point, phase_seed });
        }
        None
    }

    /// Migrate to the next biome: identity, transition, fresh
    /// terrain, per-biome counters reset. Returns the new biome.
    pub fn migrate(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
    ) -> Biome {
        self.previous = self.current;
        self.current = self.current.next();
        self.shifts += 1;
        self.next_shift_food = self.next_shift_food.saturating_add(FOOD_PER_BIOME);
        self.transition_ticks_left = TRANSITION_TICKS;
        self.collected_this_biome = 0;
        self.crystal_chain = 0;
        self.crystal_chain_ticks = 0;
        self.combo_freeze_ticks = 0;
        self.light_flare_ticks = 0;
        self.scatter(width, height, occupied);
        self.current
    }

    /// Resolve the head standing on a terrain tile, if any. Used
    /// tiles are removed; the caller respawns a replacement via
    /// [`Self::place_one`] so the board stays populated. Dormant /
    /// warning vents are safe to cross and return `None`.
    pub fn use_tile_at(&mut self, head: Point, tick: u32) -> Option<TileOutcome> {
        let index = self.tiles.iter().position(|tile| tile.point == head)?;
        let tile = self.tiles[index];
        match self.current {
            Biome::EmberWastes => {
                if vent_state(tile, tick) != VentState::Erupting {
                    return None;
                }
                self.tiles.remove(index);
                self.vent_hits += 1;
                Some(TileOutcome::VentBurst {
                    penalty: VENT_PENALTY,
                })
            }
            Biome::Meadow => {
                self.tiles.remove(index);
                self.note_collected();
                Some(TileOutcome::Bloom {
                    points: self.current.tile_points(),
                })
            }
            Biome::Frostfall => {
                self.tiles.remove(index);
                self.note_collected();
                self.combo_freeze_ticks = COMBO_FREEZE_TICKS;
                Some(TileOutcome::FrostShard {
                    points: self.current.tile_points(),
                })
            }
            Biome::AbyssalDeep => {
                self.tiles.remove(index);
                self.note_collected();
                self.light_flare_ticks = LIGHT_FLARE_TICKS;
                Some(TileOutcome::Glowshroom {
                    points: self.current.tile_points(),
                })
            }
            Biome::CrystalCavern => {
                self.tiles.remove(index);
                self.note_collected();
                self.crystal_chain = if self.crystal_chain_ticks > 0 {
                    self.crystal_chain + 1
                } else {
                    1
                };
                self.crystal_chain_ticks = CRYSTAL_CHAIN_TICKS;
                let points = (self.current.tile_points() * self.crystal_chain).min(50);
                Some(TileOutcome::Crystal {
                    points,
                    chain: self.crystal_chain,
                })
            }
        }
    }

    const fn note_collected(&mut self) {
        self.collected_total += 1;
        self.collected_this_biome += 1;
    }

    /// Advance transition / freeze / flare / chain timers one tick.
    pub const fn tick_timers(&mut self) {
        self.transition_ticks_left = self.transition_ticks_left.saturating_sub(1);
        self.combo_freeze_ticks = self.combo_freeze_ticks.saturating_sub(1);
        self.light_flare_ticks = self.light_flare_ticks.saturating_sub(1);
        self.crystal_chain_ticks = self.crystal_chain_ticks.saturating_sub(1);
        if self.crystal_chain_ticks == 0 {
            self.crystal_chain = 0;
        }
    }
}
