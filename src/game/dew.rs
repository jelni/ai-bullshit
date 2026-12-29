//! Dew Engine: the meadow finally glistens.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! seed 1, 997 ticks to death at dusk): the board now
//! grows flora, runs rivers, burns, fruits, flowers,
//! flies a flock, and digs tenants under all of it —
//! and the air itself still does nothing overnight.
//! `dew`, `gossamer`, `hoarfrost`, and `condens*`
//! appeared in zero source files. Flora moisture was
//! a generation-time constant that never came back
//! once spent, scent confused the autopilot for 81
//! steps with nothing ever washing a trail clean,
//! the snake died torpid at -6 degrees with frost
//! nowhere on the grass to read, and dawn arrived
//! with no reason to be anywhere in particular. The
//! meadow had a sky, a garden, and tenants — but no
//! morning.
//!
//! The Dew Engine puts the missing morning in:
//!
//! * **Condensation is physics.** Every cell has a
//!   dew target from its humidity (flora moisture,
//!   nearby water, the front), its catch (flora
//!   density), its stillness (wind shelter), and its
//!   cold pooling (low terrain), gated by sun phase:
//!   dew gathers through dusk and night, holds at
//!   dawn, and burns off through the day. Gale and
//!   heatwave strip it; fog and rain saturate it;
//!   flame and open water hold none.
//! * **Frost is dew that froze.** Below freezing the
//!   same target grows hoarfrost instead, white on
//!   the grass; it bites a head that lingers, and
//!   when the morning warms it melts back into
//!   drinkable dew and soil moisture.
//! * **Fog banks pool.** Where heavy dew, still air,
//!   and low ground meet at night or dawn, fog
//!   thickens cell by cell: a head inside it is
//!   muffled (stamina returns, scent washes), and
//!   the bank thins as the sun climbs.
//! * **Gossamer catches pearls.** Deterministic web
//!   anchors in standing flora bead with dew; a head
//!   that runs a beaded web at dawn collects the
//!   pearl for points and stamina, once per beading.
//! * **Dew is a verb for everyone.** The head drinks
//!   heavy dew (stamina, a cool body pulled toward
//!   comfort), glides on a wet sprint, heavy dew
//!   washes scent trails clean and damps flame,
//!   burn-off and melt return moisture to the flora,
//!   and worm ground under heavy dew fattens.
//! * **Visible.** Dew, hoarfrost, fog, and gossamer
//!   paint in terminal, web, and screenshot; `{`
//!   toggles them, and the HUD segment reports the
//!   morning live.
//!
//! Pure arithmetic over ambient temperature, flora
//! density/moisture, water depth, flame, wind
//! shelter, terrain level, front, and sun phase: the
//! same meadow always beads the same dew, in
//! terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Strongest dew a cell holds.
pub const DEW_MAX: u8 = 9;
/// Dew that reads as heavy (drinkable, washing).
pub const DEW_HEAVY_MIN: u8 = 5;
/// Dew the head can drink from.
pub const DEW_DRINK_MIN: u8 = 4;
/// Dew a gossamer web needs to bead a pearl.
pub const PEARL_DEW_MIN: u8 = 6;
/// Strongest hoarfrost a cell holds.
pub const FROST_MAX: u8 = 9;
/// Frost that bites a lingering head.
pub const FROST_BITE_MIN: u8 = 5;
/// Strongest fog a cell holds.
pub const FOG_MAX: u8 = 9;
/// Fog that muffles the head inside it.
pub const FOG_HEAD_MIN: u8 = 4;
/// Points one drink pays.
pub const DRINK_POINTS: u32 = 2;
/// Stamina one drink restores.
pub const DRINK_STAMINA: f32 = 3.0;
/// Points one gossamer pearl pays.
pub const PEARL_POINTS: u32 = 15;
/// Stamina one gossamer pearl restores.
pub const PEARL_STAMINA: f32 = 6.0;
/// Ticks between drinks.
pub const DRINK_COOLDOWN_TICKS: u32 = 45;
/// Ambient (milli-degrees) at or below which dew
/// freezes into hoarfrost instead of beading.
pub const FREEZE_MILLI: i32 = 0;
/// Ambient (milli-degrees) above which hoarfrost
/// melts back into dew.
pub const MELT_MILLI: i32 = 2_000;

/// Whether dew gathers in this phase (dusk onward)
/// rather than burning off.
#[must_use]
pub const fn dew_gathers(phase: SunPhase) -> bool {
    matches!(
        phase,
        SunPhase::Dusk | SunPhase::Night | SunPhase::Dawn
    )
}

/// Humidity the front itself carries, -4..=+4.
#[must_use]
pub const fn front_humidity(front: Front) -> i32 {
    match front {
        Front::Fog => 4,
        Front::Rain => 3,
        Front::Storm => 2,
        Front::Bloom | Front::Snowfall => 1,
        Front::Clear | Front::LeafFall => 0,
        Front::Frost => -1,
        Front::Gale => -3,
        Front::Heatwave => -4,
    }
}

/// Landscape snapshots one dew tick reads. Bundled so
/// the tick signature stays honest as the stack
/// grows.
#[derive(Clone, Copy)]
pub struct DewFields<'a> {
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub depth: &'a [u8],
    pub flame: &'a [u8],
    pub shelter: &'a [u8],
    pub level: &'a [u8],
    pub ambient_milli: &'a [i32],
}

impl DewFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8, i32) {
        (
            self.density.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.shelter.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ambient_milli.get(idx).copied().unwrap_or(15_000),
        )
    }
}

/// The dew target of one cell: how much water the
/// night air owes this exact patch of grass. Pure,
/// so tests and staged playtests can reason about a
/// single cell without a board.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "one cell's physics, spelled out"
)]
pub fn dew_target(
    density: u8,
    moisture: u8,
    depth: u8,
    flame: u8,
    shelter: u8,
    level: u8,
    ambient_milli: i32,
    front: Front,
    phase: SunPhase,
) -> u8 {
    // Flame and open water hold no dew.
    if flame > 0 || depth > 0 {
        return 0;
    }
    // Baseline -2: only genuinely damp, still,
    // low, grassy cells bead heavy; the rest of the
    // meadow merely dampens.
    let mut target = i32::from(moisture) / 3
        + front_humidity(front)
        + i32::from(density) / 4
        + i32::from(shelter) / 4
        // Cold air pools in the hollows.
        + (9 - i32::from(level.min(9))) / 4
        - 2;
    target += match phase {
        SunPhase::Night => 3,
        SunPhase::Dawn => 2,
        SunPhase::Dusk => 1,
        // The sun takes it back.
        SunPhase::Day => -5,
    };
    // Hot air holds its water; near-freezing air
    // gives it up eagerly (as frost, below).
    if ambient_milli > 26_000 {
        target -= 3;
    } else if ambient_milli > 20_000 {
        target -= 1;
    }
    u8::try_from(target.clamp(0, i32::from(DEW_MAX)))
        .unwrap_or(DEW_MAX)
}

/// Something the dew engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DewEvent {
    /// Dew settled over the board.
    Dewfall { cells: u32 },
    /// Hoarfrost whitened the grass.
    Hoarfrost { cells: u32 },
    /// The sun burned the dew off.
    BurnOff { cells: u32 },
    /// Frost melted back into dew.
    Melt { cells: u32 },
    /// A fog bank pooled in the hollows.
    FogBank { cells: u32 },
    /// The head drank heavy dew.
    Drank { points: u32, total: u32 },
    /// The head collected a gossamer pearl.
    Pearl { points: u32, total: u32 },
    /// Frost bit a lingering head.
    Frostbite { total: u32 },
}

/// The morning's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DewEngine {
    /// Dew marks visible (`{` toggles). Survives
    /// reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Dew per cell, 0 = dry.
    pub dew: Vec<u8>,
    /// Hoarfrost per cell, 0 = none.
    pub frost: Vec<u8>,
    /// Fog thickness per cell, 0 = clear.
    pub fog: Vec<u8>,
    /// Gossamer web anchors (deterministic, in
    /// standing flora at first tick).
    pub gossamer: Vec<bool>,
    /// Whether founder anchors have been seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Dew under the head as of the last tick.
    pub head_dew: u8,
    /// Frost under the head as of the last tick.
    pub head_frost: u8,
    /// Whether the head sits in muffling fog.
    pub head_in_fog: bool,
    /// Heavy-dew cells as of the last tick.
    pub heavy_cells: u32,
    /// Frosted cells as of the last tick.
    pub frost_cells: u32,
    /// Fog cells as of the last tick.
    pub fog_cells: u32,
    /// Beaded gossamer webs as of the last tick.
    pub pearls_ready: u32,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    // Run ledger.
    pub ticks: u64,
    pub dewfalls: u32,
    pub hoarfrosts: u32,
    pub burn_offs: u32,
    pub melts: u32,
    pub fog_banks: u32,
    pub drinks: u32,
    pub drink_points: u32,
    pub pearls: u32,
    pub pearl_points: u32,
    pub frostbites: u32,
    pub fog_ticks: u32,
    pub glide_ticks: u32,
    pub scent_washed: u32,
    pub flame_damped: u32,
    pub moisture_returned: u32,
    pub peak_heavy: u32,
    pub peak_fog: u32,
    pub toggles: u32,
    drink_cooldown: u32,
    frostbite_cooldown: u32,
    melt_cooldown: u32,
    was_heavy: bool,
    was_frosted: bool,
    was_foggy: bool,
    was_burned: bool,
}

impl Default for DewEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            dew: Vec::new(),
            frost: Vec::new(),
            fog: Vec::new(),
            gossamer: Vec::new(),
            generated: false,
            head: Point::default(),
            head_dew: 0,
            head_frost: 0,
            head_in_fog: false,
            heavy_cells: 0,
            frost_cells: 0,
            fog_cells: 0,
            pearls_ready: 0,
            phase: SunPhase::Day,
            ticks: 0,
            dewfalls: 0,
            hoarfrosts: 0,
            burn_offs: 0,
            melts: 0,
            fog_banks: 0,
            drinks: 0,
            drink_points: 0,
            pearls: 0,
            pearl_points: 0,
            frostbites: 0,
            fog_ticks: 0,
            glide_ticks: 0,
            scent_washed: 0,
            flame_damped: 0,
            moisture_returned: 0,
            peak_heavy: 0,
            peak_fog: 0,
            toggles: 0,
            drink_cooldown: 0,
            frostbite_cooldown: 0,
            melt_cooldown: 0,
            was_heavy: false,
            was_frosted: false,
            was_foggy: false,
            was_burned: false,
        }
    }
}

/// Deterministic cell hash: same meadow, same webs.
fn cell_hash(seed: u64, x: u16, y: u16, salt: u64) -> u64 {
    let mut h = seed
        ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (u64::from(x) << 32)
        ^ u64::from(y);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h
}

impl DewEngine {
    /// Modes where the floor is a shared arena (same
    /// set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept, fields
    /// re-sized on the next ensure.
    pub fn reset(&mut self, seed: u64, width: u16, height: u16) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.seed = seed;
        self.width = width;
        self.height = height;
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    fn cells(&self) -> usize {
        usize::from(self.width) * usize::from(self.height)
    }

    fn index(&self, point: Point) -> Option<usize> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }
        Some(
            usize::from(point.y) * usize::from(self.width)
                + usize::from(point.x),
        )
    }

    fn point_of(&self, idx: usize) -> Point {
        let width = usize::from(self.width).max(1);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board coords fit u16"
        )]
        Point {
            x: (idx % width) as u16,
            y: (idx / width) as u16,
        }
    }

    fn interior(&self, point: Point) -> bool {
        point.x >= 1
            && point.y >= 1
            && point.x + 1 < self.width
            && point.y + 1 < self.height
    }

    /// Size the fields if the board changed. Gossamer
    /// anchors wait for the first tick's flora: webs
    /// hang where the grass stands.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.dew.len() == self.cells()
            && !self.dew.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        let cells = self.cells();
        self.dew = vec![0; cells];
        self.frost = vec![0; cells];
        self.fog = vec![0; cells];
        self.gossamer = vec![false; cells];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.dew.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn dew_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.dew.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn frost_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.frost.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn fog_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.fog.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether a gossamer web hangs here, beaded or
    /// not.
    #[must_use]
    pub fn gossamer_at(&self, point: Point) -> bool {
        self.index(point)
            .and_then(|idx| self.gossamer.get(idx).copied())
            .unwrap_or(false)
    }

    /// Whether the web here currently beads a pearl
    /// the head can collect.
    #[must_use]
    pub fn pearl_at(&self, point: Point) -> bool {
        self.gossamer_at(point)
            && self.dew_at(point) >= PEARL_DEW_MIN
    }

    /// Stage dew directly (staged playtests).
    pub fn set_dew(&mut self, point: Point, value: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.dew.get_mut(idx)
        {
            *cell = value.min(DEW_MAX);
        }
    }

    /// Stage a gossamer anchor directly.
    pub fn set_gossamer(&mut self, point: Point) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.gossamer.get_mut(idx)
        {
            *cell = true;
        }
    }

    fn seed_gossamer(&mut self, fields: &DewFields<'_>) {
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            if !self.interior(point) {
                continue;
            }
            let (density, ..) = fields.at(idx);
            // Webs hang in standing flora, sparsely and
            // deterministically.
            if density >= 4
                && cell_hash(self.seed, point.x, point.y, 0xDE17)
                    .is_multiple_of(23)
            {
                self.gossamer[idx] = true;
            }
        }
        self.generated = true;
    }

    /// One dew tick: condense, freeze, melt, pool
    /// fog, and settle the head's drink, pearl, and
    /// frostbite. Cells step toward their target on
    /// a hash-staggered clock so the meadow beads
    /// organically instead of in lockstep.
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &DewFields<'_>,
    ) -> Vec<DewEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        if !self.generated {
            self.seed_gossamer(fields);
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.drink_cooldown = self.drink_cooldown.saturating_sub(1);
        self.frostbite_cooldown =
            self.frostbite_cooldown.saturating_sub(1);
        self.melt_cooldown = self.melt_cooldown.saturating_sub(1);

        let mut melted = 0_u32;
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            if !self.interior(point) {
                continue;
            }
            // Stagger: each cell steps every fourth
            // tick, offset by its hash.
            let offset =
                cell_hash(self.seed, point.x, point.y, 0x57A6) % 4;
            if (self.ticks + offset) % 4 != 0 {
                continue;
            }
            let (density, moisture, depth, flame, shelter, level, ambient) =
                fields.at(idx);
            let target = dew_target(
                density, moisture, depth, flame, shelter, level,
                ambient, front, phase,
            );
            if ambient <= FREEZE_MILLI {
                // The night's water arrives as frost;
                // standing dew freezes where it lies.
                if self.dew[idx] > 0 {
                    self.frost[idx] = (self.frost[idx]
                        + self.dew[idx])
                        .min(FROST_MAX);
                    self.dew[idx] = 0;
                } else if self.frost[idx] < target {
                    self.frost[idx] += 1;
                } else if self.frost[idx] > target
                    && phase == SunPhase::Day
                {
                    self.frost[idx] -= 1;
                }
            } else {
                if ambient > MELT_MILLI && self.frost[idx] > 0 {
                    // Hoarfrost melts back into dew the
                    // head can drink.
                    self.frost[idx] -= 1;
                    self.dew[idx] =
                        (self.dew[idx] + 1).min(DEW_MAX);
                    melted += 1;
                }
                if self.dew[idx] < target {
                    self.dew[idx] += 1;
                } else if self.dew[idx] > target {
                    self.dew[idx] -= 1;
                }
            }
            // Fog pools where heavy dew, still air, and
            // low ground meet in the dark hours (or a
            // fog front forces the issue).
            let fog_target = if (self.dew[idx] >= 8
                || front == Front::Fog)
                && shelter >= 7
                && level <= 3
                && matches!(
                    phase,
                    SunPhase::Night | SunPhase::Dawn
                )
            {
                FOG_MAX
            } else {
                0
            };
            if self.fog[idx] < fog_target {
                self.fog[idx] += 1;
            } else if self.fog[idx] > fog_target {
                self.fog[idx] -= 1;
            }
        }
        if melted >= 8 && self.melt_cooldown == 0 {
            self.melt_cooldown = 240;
            self.melts = self.melts.saturating_add(1);
            events.push(DewEvent::Melt { cells: melted });
        }

        // Board tallies and threshold announcements.
        let count = |field: &[u8], min: u8| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "board cell count fits u32"
            )]
            {
                field.iter().filter(|&&v| v >= min).count() as u32
            }
        };
        self.heavy_cells = count(&self.dew, DEW_HEAVY_MIN);
        self.frost_cells = count(&self.frost, DEW_HEAVY_MIN);
        self.fog_cells = count(&self.fog, FOG_HEAD_MIN);
        self.pearls_ready = (0..self.cells())
            .filter(|&idx| {
                self.gossamer[idx] && self.dew[idx] >= PEARL_DEW_MIN
            })
            .count() as u32;
        self.peak_heavy = self.peak_heavy.max(self.heavy_cells);
        self.peak_fog = self.peak_fog.max(self.fog_cells);

        let heavy = self.heavy_cells >= 24;
        if heavy && !self.was_heavy {
            self.dewfalls = self.dewfalls.saturating_add(1);
            events.push(DewEvent::Dewfall {
                cells: self.heavy_cells,
            });
        }
        self.was_heavy = heavy;
        let frosted = self.frost_cells >= 24;
        if frosted && !self.was_frosted {
            self.hoarfrosts = self.hoarfrosts.saturating_add(1);
            events.push(DewEvent::Hoarfrost {
                cells: self.frost_cells,
            });
        }
        self.was_frosted = frosted;
        let foggy = self.fog_cells >= 16;
        if foggy && !self.was_foggy {
            self.fog_banks = self.fog_banks.saturating_add(1);
            events.push(DewEvent::FogBank {
                cells: self.fog_cells,
            });
        }
        self.was_foggy = foggy;
        // Burn-off: the day took a heavy meadow back
        // to nearly dry.
        let burned = phase == SunPhase::Day
            && self.heavy_cells < 6
            && self.peak_heavy >= 24;
        if burned && !self.was_burned {
            self.burn_offs = self.burn_offs.saturating_add(1);
            events.push(DewEvent::BurnOff {
                cells: self.peak_heavy,
            });
        }
        self.was_burned = burned;

        // The head's morning.
        self.head_dew = self.dew_at(head);
        self.head_frost = self.frost_at(head);
        self.head_in_fog = self.fog_at(head) >= FOG_HEAD_MIN;
        if self.head_in_fog {
            self.fog_ticks = self.fog_ticks.saturating_add(1);
        }
        if sprinting && self.head_dew >= 6 {
            self.glide_ticks = self.glide_ticks.saturating_add(1);
        }
        if self.pearl_at(head) {
            if let Some(idx) = self.index(head) {
                // Collecting strips the web's beading.
                self.dew[idx] = 2;
            }
            self.pearls = self.pearls.saturating_add(1);
            self.pearl_points =
                self.pearl_points.saturating_add(PEARL_POINTS);
            events.push(DewEvent::Pearl {
                points: PEARL_POINTS,
                total: self.pearls,
            });
            self.head_dew = self.dew_at(head);
        } else if self.head_dew >= DEW_DRINK_MIN
            && self.drink_cooldown == 0
        {
            if let Some(idx) = self.index(head) {
                self.dew[idx] = self.dew[idx].saturating_sub(3);
            }
            self.drinks = self.drinks.saturating_add(1);
            self.drink_points =
                self.drink_points.saturating_add(DRINK_POINTS);
            self.drink_cooldown = DRINK_COOLDOWN_TICKS;
            events.push(DewEvent::Drank {
                points: DRINK_POINTS,
                total: self.drinks,
            });
            self.head_dew = self.dew_at(head);
        }
        if self.head_frost >= FROST_BITE_MIN
            && self.frostbite_cooldown == 0
        {
            self.frostbites = self.frostbites.saturating_add(1);
            self.frostbite_cooldown = 90;
            events.push(DewEvent::Frostbite {
                total: self.frostbites,
            });
        }
        events
    }

    /// One-line state of the morning for HUD and
    /// narration.
    #[must_use]
    pub fn morning_state(&self) -> &'static str {
        if self.fog_cells >= 16 {
            return "fog bank";
        }
        if self.frost_cells >= 24 {
            return "hoarfrost";
        }
        if self.pearls_ready >= 3 {
            return "pearls beaded";
        }
        if self.heavy_cells >= 24 {
            return if self.phase == SunPhase::Day {
                "burning off"
            } else {
                "dewfall"
            };
        }
        if self.heavy_cells > 0 || self.frost_cells > 0 {
            return "damp";
        }
        "dry"
    }

    /// Board glyph at a cell: pearl over fog over
    /// frost over heavy dew over light dew.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.pearl_at(point) {
            return Some('✦');
        }
        if self.fog_at(point) >= 7 {
            return Some('≋');
        }
        if self.frost_at(point) >= DEW_HEAVY_MIN {
            return Some('❄');
        }
        if self.dew_at(point) >= 7 {
            return Some('💧');
        }
        if self.dew_at(point) >= DEW_HEAVY_MIN {
            return Some('∘');
        }
        if self.gossamer_at(point) && self.dew_at(point) >= 3 {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.pearl_at(point) {
            return Some((220, 240, 255));
        }
        if self.fog_at(point) >= 7 {
            return Some((190, 200, 215));
        }
        if self.frost_at(point) >= DEW_HEAVY_MIN {
            return Some((235, 245, 255));
        }
        if self.dew_at(point) >= DEW_HEAVY_MIN {
            return Some((140, 200, 240));
        }
        if self.gossamer_at(point) && self.dew_at(point) >= 3 {
            return Some((200, 225, 245));
        }
        None
    }

    /// Web/screenshot wash: fog grey, frost white,
    /// dew blue, pearl sparkle. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if self.pearl_at(point) {
            return Some(((220, 240, 255), 0.6));
        }
        let fog = self.fog_at(point);
        if fog >= FOG_HEAD_MIN {
            return Some((
                (190, 200, 215),
                0.12 + f32::from(fog) * 0.035,
            ));
        }
        let frost = self.frost_at(point);
        if frost >= 3 {
            return Some((
                (235, 245, 255),
                0.1 + f32::from(frost) * 0.04,
            ));
        }
        let dew = self.dew_at(point);
        if dew >= DEW_HEAVY_MIN {
            return Some((
                (140, 200, 240),
                0.06 + f32::from(dew) * 0.03,
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "💧 {} · heavy {} frost {} fog {} pearls {} [{{]",
            self.morning_state(),
            self.heavy_cells,
            self.frost_cells,
            self.fog_cells,
            self.pearls_ready,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.pearls >= 5 || self.drinks >= 12 {
            "Dawn Drinker"
        } else if self.pearls >= 2 || self.fog_ticks >= 300 {
            "Fog Walker"
        } else if self.drinks >= 4 || self.pearls >= 1 {
            "Dew Runner"
        } else if self.dewfalls >= 1 || self.hoarfrosts >= 1 {
            "Morning Reader"
        } else {
            "Dry Sleeper"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "💧 Dew: {} dewfall(s), {} hoarfrost(s), {} burn-off(s), {} melt(s), {} fog bank(s), {} drink(s), {} pearl(s), {} frostbite(s), {} fog tick(s), {} scent washed, {} flame damped — {}",
            self.dewfalls,
            self.hoarfrosts,
            self.burn_offs,
            self.melts,
            self.fog_banks,
            self.drinks,
            self.pearls,
            self.frostbites,
            self.fog_ticks,
            self.scent_washed,
            self.flame_damped,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the dew
    /// fields if they are stale.
    pub fn ensure_dew(&mut self) {
        self.ensure_burrow();
        self.dew.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the dew marks (`{`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_dew_view(&mut self) -> bool {
        self.ensure_dew();
        let view = self.dew.toggle_view();
        self.emit_audio(AudioEvent::Dew {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Dew,
            if view {
                format!(
                    "Dew view on: morning {}, {} heavy-dew cell(s), {} frost cell(s), {} fog cell(s), {} pearl(s) beaded; drink heavy dew, run beaded webs at dawn, fog muffles you, frost bites",
                    self.dew.morning_state(),
                    self.dew.heavy_cells,
                    self.dew.frost_cells,
                    self.dew.fog_cells,
                    self.dew.pearls_ready,
                )
            } else {
                "Dew view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Dew: morning marks {} ({{ toggles; dew gathers at night, frost whitens, fog pools, gossamer beads pearls).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Dew tick (see `dew.rs`): condense against the
    /// final flora, water, flame, shelter, terrain,
    /// and temperature, then settle drinking,
    /// pearls, frostbite, scent washing, flame
    /// damping, and moisture return. Runs after
    /// burrow, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: dew, frost, fog"
    )]
    pub fn update_dew(&mut self) {
        if self.state != GameState::Playing
            || !DewEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_dew();
        let head = self.snake.head();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let shelter = self.wind.shelter.clone();
        let level = self.terrain.levels.clone();
        let ambient = self.thermal.ambient.clone();
        let fields = DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        let events = self.dew.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Slow cross-system work: heavy dew washes
        // scent trails, damps flame, returns moisture
        // as it burns off, and fattens worm ground.
        if self.dew.ticks.is_multiple_of(30) {
            let channels = super::SCENT_CHANNELS;
            for idx in 0..self.dew.dew.len() {
                let dew = self.dew.dew[idx];
                if dew >= DEW_HEAVY_MIN {
                    // Scent washes out of wet grass.
                    let base = idx * channels;
                    for ch in 0..channels {
                        if let Some(cell) =
                            self.scent.cells.get_mut(base + ch)
                            && *cell > 0
                        {
                            *cell = *cell * 3 / 4;
                            self.dew.scent_washed = self
                                .dew
                                .scent_washed
                                .saturating_add(1);
                        }
                    }
                    // Wet fuel barely burns.
                    if let Some(cell) =
                        self.fire.flame.get_mut(idx)
                        && *cell > 0
                    {
                        *cell -= 1;
                        self.dew.flame_damped = self
                            .dew
                            .flame_damped
                            .saturating_add(1);
                    }
                    // Worms love a wet morning.
                    if dew >= 7
                        && let Some(cell) =
                            self.burrow.worm.get_mut(idx)
                        && *cell > 0
                        && *cell < 9
                    {
                        *cell += 1;
                    }
                }
                // Burn-off and melt hand the water back
                // to the soil the flora reads.
                if (self.dew.phase == SunPhase::Day
                    && dew >= 3)
                    && let Some(cell) =
                        self.flora.moisture.get_mut(idx)
                    && *cell < 9
                {
                    *cell += 1;
                    self.dew.moisture_returned = self
                        .dew
                        .moisture_returned
                        .saturating_add(1);
                }
            }
        }
        // Fog muffles: still, wet air is easy to
        // breathe and hard to be smelled in.
        if self.dew.head_in_fog {
            self.momentum.stamina =
                (self.momentum.stamina + 0.05).min(100.0);
        }
        // A wet sprint glides: the grass gives the
        // stamina back.
        if self.is_sprinting && self.dew.head_dew >= 6 {
            self.momentum.stamina =
                (self.momentum.stamina + 0.04).min(100.0);
        }
        for event in events {
            match event {
                DewEvent::Dewfall { cells } => {
                    self.emit_audio(AudioEvent::Dew {
                        moment: 0,
                        detail: u8::try_from(cells.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        format!(
                            "Dewfall: {cells} cell(s) beaded heavy; drink it, and watch the webs for pearls"
                        ),
                    );
                },
                DewEvent::Hoarfrost { cells } => {
                    self.emit_audio(AudioEvent::Dew {
                        moment: 1,
                        detail: u8::try_from(cells.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        format!(
                            "Hoarfrost whitened {cells} cell(s); it bites a lingering head and melts into drinkable dew by morning"
                        ),
                    );
                },
                DewEvent::BurnOff { cells } => {
                    self.emit_audio(AudioEvent::Dew {
                        moment: 2,
                        detail: u8::try_from(cells.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        "The sun burned the dew off; the moisture went back into the soil".to_string(),
                    );
                },
                DewEvent::Melt { cells } => {
                    self.emit_audio(AudioEvent::Dew {
                        moment: 2,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        format!(
                            "Hoarfrost melted on {cells} cell(s); the grass is drinkable again"
                        ),
                    );
                },
                DewEvent::FogBank { cells } => {
                    self.emit_audio(AudioEvent::Dew {
                        moment: 1,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌫 FOG BANK".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        format!(
                            "A fog bank pooled over {cells} cell(s); inside it you are muffled and hard to smell"
                        ),
                    );
                },
                DewEvent::Drank { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + DRINK_STAMINA)
                        .min(100.0);
                    // A cool drink pulls a hot body down.
                    if self.thermal.body_milli > 24_000 {
                        self.thermal.body_milli -= 150;
                    }
                    if total == 1 || total.is_multiple_of(5) {
                        self.emit_audio(AudioEvent::Dew {
                            moment: 0,
                            detail: u8::try_from(total.min(14))
                                .unwrap_or(14),
                        });
                    }
                    if total == 1 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Dew,
                            "You drank the dew off the grass; heavy dew restores stamina and cools a hot body".to_string(),
                        );
                    }
                },
                DewEvent::Pearl { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + PEARL_STAMINA)
                        .min(100.0);
                    self.emit_audio(AudioEvent::Dew {
                        moment: 0,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("✦ PEARL +{points}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        format!(
                            "Collected a gossamer pearl, +{points} points ({total} this run); webs bead again on the next dewfall"
                        ),
                    );
                },
                DewEvent::Frostbite { total } => {
                    self.momentum.stamina =
                        (self.momentum.stamina - 4.0).max(0.0);
                    self.emit_audio(AudioEvent::Dew {
                        moment: 1,
                        detail: 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Dew,
                        format!(
                            "Frost bit you ({total} time(s)); keep moving on white grass, or shelter in a burrow"
                        ),
                    );
                },
            }
        }
    }
}
