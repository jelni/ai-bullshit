//! Burrow Engine: the soil finally moves.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! 1,500 ticks x seeds): the board now grows flora,
//! runs rivers, burns, fruits, flowers, and flies a
//! flock over all of it — and the ground itself is
//! still inert. `mole`, `worm`, `frog`, and `ant`
//! appear in zero source files. Decay fertility piles
//! up with nothing eating it, mycelium webs spread
//! with nothing grazing them, prey flee across open
//! ground with nowhere to dive, and a torpid snake
//! (body 5 degrees in the seed-1 run) has no refuge
//! warmer than the weather. The meadow has a sky, a
//! garden, and an underground fungus — but no tenants.
//!
//! The Burrow Engine puts the missing tenants in:
//!
//! * **Moles are agents.** Deterministic burrow
//!   systems are founded in soft, damp, grassy soil
//!   (best-site fallback so any board gets tenants),
//!   each kept by a mole that digs a real tunnel
//!   network cell by cell toward worm-rich ground,
//!   pushes up molehills that bury flora and leave
//!   fertile castings, eats the worms it finds, and
//!   stores food when leaf-fall says winter is
//!   coming. Moles work dawn, dusk, and night, sleep
//!   through midday and frost, and feel the head
//!   coming through the ground: a sprinting snake
//!   is a drum, a concealed one is a rumour.
//! * **Worms are the soil's engine.** A worm field
//!   grows where moisture, decay fertility, and
//!   mycelium say the soil is rich, and dense worm
//!   ground aerates: flora capacity and fertility
//!   climb where worms work. Rain and storm drive
//!   worms to the surface in a feast the head can
//!   eat; heatwave, frost, flame, and flood drive
//!   them deep or kill them where they lie.
//! * **Burrows are verbs for everyone.** A head on a
//!   tunnel or entrance is sheltered: stamina
//!   returns and a cold body warms toward burrow
//!   temperature, so the tunnels are a refuge in
//!   frost and heat alike. Prey that reach an
//!   entrance with the head close behind dive down
//!   it and are gone — hunting near burrows costs
//!   catches. A concealed head that reaches a mole
//!   catches it; an empty system is recolonized in
//!   time if the entrance stands.
//! * **Water and flame edit the map.** Flooded
//!   tunnels collapse, a drowned entrance sends its
//!   mole digging for high ground, and flame
//!   scorches mounds and drives the tenant deep.
//! * **Visible.** Moles, entrances, molehills,
//!   surface worms, and tunnel traces paint in
//!   terminal, web, and screenshot; `}` toggles
//!   them, and the HUD segment reports the tenants
//!   live.
//!
//! Pure arithmetic over flora kind/density, moisture,
//! water depth, flame, decay fertility, mycelium
//! hyphae, terrain level, front, and sun phase: the
//! same meadow always raises the same tenants, and
//! they dig the same tunnels in terminal, web,
//! screenshot, and replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks between mole movement/digging steps.
pub const MOLE_STEP_TICKS: u64 = 3;
/// Most moles on the board at once.
pub const MOLE_CAP: usize = 6;
/// Strongest a tunnel cell gets.
pub const TUNNEL_MAX: u8 = 9;
/// Strongest a molehill gets.
pub const MOUND_MAX: u8 = 9;
/// Densest worm ground gets.
pub const WORM_MAX: u8 = 9;
/// Worm density that reads as surface feast in rain.
pub const WORM_SURFACE_MIN: u8 = 5;
/// Tunnel strength that shelters a head.
pub const SHELTER_TUNNEL_MIN: u8 = 4;
/// Points a caught mole pays.
pub const MOLE_CATCH_POINTS: u32 = 40;
/// Stamina a caught mole restores.
pub const MOLE_CATCH_STAMINA: f32 = 12.0;
/// Points one surface worm pays.
pub const WORM_POINTS: u32 = 3;
/// Stamina one surface worm restores.
pub const WORM_STAMINA: f32 = 1.5;
/// Radius a mole feels an unconcealed head.
pub const MOLE_FEEL_RADIUS: u16 = 5;
/// Radius a mole feels a sprinting head (vibration).
pub const MOLE_DRUM_RADIUS: u16 = 8;
/// Ticks between mole-fled announcements.
pub const FLEE_COOLDOWN_TICKS: u32 = 120;
/// Ticks an empty system waits for a new tenant.
pub const RECOLONIZE_TICKS: u32 = 900;
/// Ticks between prey burrow escapes.
pub const PREY_ESCAPE_COOLDOWN: u32 = 600;
/// Dug cells between molehills.
pub const DIGS_PER_MOUND: u32 = 18;

/// What a mole is doing. Hours and nerve differ.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum MoleState {
    /// Digging tunnel toward worm ground.
    #[default]
    Digging,
    /// On the surface near home, vulnerable.
    Foraging,
    /// Asleep in the system (midday, frost).
    Sleeping,
    /// Bolting for the entrance.
    Fleeing,
}

impl MoleState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Digging => "digging",
            Self::Foraging => "foraging",
            Self::Sleeping => "sleeping",
            Self::Fleeing => "fleeing",
        }
    }

    /// Board glyph; shape carries the state.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Digging => 'M',
            Self::Foraging => 'm',
            Self::Sleeping => 'z',
            Self::Fleeing => '!',
        }
    }
}

/// Whether worms come up: rain and storm drown them
/// out, night and dawn tempt them.
#[must_use]
pub const fn worms_surface(front: Front, phase: SunPhase) -> bool {
    matches!(front, Front::Rain | Front::Storm)
        || matches!(phase, SunPhase::Night | SunPhase::Dawn)
}

/// Landscape snapshots one burrow tick reads. Bundled
/// so the tick signature stays honest as the stack
/// grows.
#[derive(Clone, Copy)]
pub struct BurrowFields<'a> {
    pub density: &'a [u8],
    pub kind: &'a [u8],
    pub moisture: &'a [u8],
    pub depth: &'a [u8],
    pub flame: &'a [u8],
    pub fertility: &'a [u8],
    pub hyphae: &'a [u8],
    pub level: &'a [u8],
}

impl BurrowFields<'_> {
    fn at(
        &self,
        idx: usize,
    ) -> (u8, u8, u8, u8, u8, u8, u8, u8) {
        (
            self.density.get(idx).copied().unwrap_or(0),
            self.kind.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.fertility.get(idx).copied().unwrap_or(0),
            self.hyphae.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(0),
        )
    }
}

/// One mole: a real agent with a system, a route,
/// a larder, and strong opinions about vibration.
/// Serialized with the run, so a rewind puts every
/// mole back where it was.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Mole {
    pub pos: Point,
    pub home: Point,
    pub target: Point,
    pub state: MoleState,
    /// Ticks left in the current state.
    pub state_ticks: u16,
    /// Dug cells since the last molehill.
    pub digs_since_mound: u32,
    /// Worms eaten this run.
    pub meals: u32,
    /// Cells dug this run.
    pub dug: u32,
    /// Food stored against winter.
    pub store: u32,
}

impl Default for Mole {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            home: Point::default(),
            target: Point::default(),
            state: MoleState::Digging,
            state_ticks: 0,
            digs_since_mound: 0,
            meals: 0,
            dug: 0,
            store: 0,
        }
    }
}

/// Something the burrow engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BurrowEvent {
    /// A mole pushed up a molehill at `point`:
    /// flora is buried, castings fertilize.
    MoundRaised { point: Point, total: u32 },
    /// Rain/night brought the worms up.
    WormsSurfaced { worms: u32 },
    /// The head ate a surface worm.
    WormEaten { points: u32, total: u32 },
    /// The concealed head caught a mole.
    MoleCaught { points: u32 },
    /// A mole felt the head and bolted home.
    MoleFled { point: Point },
    /// Floodwater collapsed tunnels / an entrance.
    Flooded { collapsed: u32 },
    /// A drowned-out mole founded a new entrance.
    Relocated { point: Point },
    /// The head entered shelter (tunnel/entrance).
    Sheltered { total_ticks: u32 },
    /// A new mole recolonized an empty system.
    Recolonized { moles: u32 },
}

/// The tenants' memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BurrowEngine {
    /// Burrow marks visible (`}` toggles). Survives
    /// reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Tunnel strength per cell, 0 = solid soil.
    pub tunnel: Vec<u8>,
    /// Molehill height per cell.
    pub mound: Vec<u8>,
    /// Worm density per cell.
    pub worm: Vec<u8>,
    /// Entrance strength per cell, 0 = no system.
    pub entrance: Vec<u8>,
    /// The tenants.
    pub moles: Vec<Mole>,
    /// Whether founder systems have been seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Whether the head is sheltered underground.
    pub head_sheltered: bool,
    /// Surface worm cells as of the last tick.
    pub surface_worms: u32,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Whether worms are up as of the last tick.
    pub worms_up: bool,
    // Run ledger.
    pub ticks: u64,
    pub systems_seeded: u32,
    pub tunnels_dug: u32,
    pub mounds_raised: u32,
    pub mole_meals: u32,
    pub worms_eaten: u32,
    pub worm_points: u32,
    pub caught: u32,
    pub catch_points: u32,
    pub fled: u32,
    pub flooded: u32,
    pub relocated: u32,
    pub recolonized: u32,
    pub shelter_ticks: u32,
    pub shelter_entries: u32,
    pub prey_escapes: u32,
    pub aeration_boosts: u32,
    pub peak_surface_worms: u32,
    pub toggles: u32,
    flee_cooldown: u32,
    escape_cooldown: u32,
    recolonize_ticks: u32,
    worm_eat_cooldown: u32,
    was_sheltered: bool,
    was_worms_up: bool,
}

impl Default for BurrowEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            tunnel: Vec::new(),
            mound: Vec::new(),
            worm: Vec::new(),
            entrance: Vec::new(),
            moles: Vec::new(),
            generated: false,
            head: Point::default(),
            head_sheltered: false,
            surface_worms: 0,
            phase: SunPhase::Day,
            worms_up: false,
            ticks: 0,
            systems_seeded: 0,
            tunnels_dug: 0,
            mounds_raised: 0,
            mole_meals: 0,
            worms_eaten: 0,
            worm_points: 0,
            caught: 0,
            catch_points: 0,
            fled: 0,
            flooded: 0,
            relocated: 0,
            recolonized: 0,
            shelter_ticks: 0,
            shelter_entries: 0,
            prey_escapes: 0,
            aeration_boosts: 0,
            peak_surface_worms: 0,
            toggles: 0,
            flee_cooldown: 0,
            escape_cooldown: 0,
            recolonize_ticks: 0,
            worm_eat_cooldown: 0,
            was_sheltered: false,
            was_worms_up: false,
        }
    }
}

/// Deterministic cell hash: same soil, same tenants.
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

/// Manhattan distance between two cells.
#[must_use]
pub const fn burrow_manhattan(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

impl BurrowEngine {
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

    /// Size the fields if the board changed. Founder
    /// systems wait for the first tick's landscape
    /// snapshot: moles dig where the soil says.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.tunnel.len() == self.cells()
            && !self.tunnel.is_empty()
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
        self.tunnel = vec![0; cells];
        self.mound = vec![0; cells];
        self.worm = vec![0; cells];
        self.entrance = vec![0; cells];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.tunnel.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn tunnel_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.tunnel.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn mound_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.mound.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn worm_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.worm.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn entrance_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.entrance.get(idx).copied())
            .unwrap_or(0)
    }

    /// The mole standing on a cell, if any.
    #[must_use]
    pub fn mole_at(&self, point: Point) -> Option<&Mole> {
        self.moles.iter().find(|mole| mole.pos == point)
    }

    /// Systems still standing.
    #[must_use]
    pub fn system_count(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.entrance.iter().filter(|&&e| e > 0).count() as u32
        }
    }

    /// Tunnel cells dug so far.
    #[must_use]
    pub fn tunnel_cells(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.tunnel.iter().filter(|&&t| t > 0).count() as u32
        }
    }

    /// Found a system directly (staged playtests) and
    /// move its mole in. Returns moles added.
    pub fn found_system(
        &mut self,
        point: Point,
        strength: u8,
    ) -> usize {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        if self.entrance[idx] > 0 || self.moles.len() >= MOLE_CAP {
            return 0;
        }
        self.entrance[idx] = strength.clamp(1, TUNNEL_MAX);
        self.tunnel[idx] = TUNNEL_MAX;
        self.mound[idx] = self.mound[idx].max(3);
        // Starter cross of tunnel so shelter and prey
        // dives work from the first tick.
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = i32::from(point.x) + dx;
            let ny = i32::from(point.y) + dy;
            if nx >= 1 && ny >= 1 {
                #[expect(
                    clippy::cast_sign_loss,
                    clippy::cast_possible_truncation,
                    reason = "checked non-negative board coords"
                )]
                let n = Point {
                    x: nx as u16,
                    y: ny as u16,
                };
                if self.interior(n)
                    && let Some(nidx) = self.index(n)
                {
                    self.tunnel[nidx] =
                        self.tunnel[nidx].max(SHELTER_TUNNEL_MIN + 1);
                }
            }
        }
        self.moles.push(Mole {
            pos: point,
            home: point,
            target: point,
            ..Mole::default()
        });
        self.systems_seeded = self.systems_seeded.saturating_add(1);
        self.generated = true;
        1
    }

    /// Soil quality for worms at one cell: damp,
    /// fertile, fungus-webbed, grassy ground feeds
    /// them; water, flame, and bare rock do not.
    fn worm_capacity(
        density: u8,
        kind: u8,
        moisture: u8,
        depth: u8,
        flame: u8,
        fertility: u8,
        hyphae: u8,
    ) -> u8 {
        if depth > 0 || flame > 0 {
            return 0;
        }
        let mut score = i32::from(moisture) * 2
            + i32::from(fertility)
            + i32::from(hyphae) / 2
            + i32::from(density) / 2;
        if matches!(kind, 1 | 3) {
            score += 4;
        }
        if kind == 0 {
            score -= 3;
        }
        #[expect(
            clippy::cast_sign_loss,
            reason = "clamped non-negative"
        )]
        {
            (score / 4).clamp(0, i32::from(WORM_MAX)) as u8
        }
    }

    /// Seed founder systems and the worm field from
    /// the first landscape snapshot.
    fn seed_founders(&mut self, fields: &BurrowFields<'_>) {
        // Worms first: the tenants dig toward them.
        for idx in 0..self.cells() {
            let (density, kind, moisture, depth, flame, fert, hyph, _) =
                fields.at(idx);
            let cap = Self::worm_capacity(
                density, kind, moisture, depth, flame, fert, hyph,
            );
            let point = self.point_of(idx);
            let jitter =
                (cell_hash(self.seed, point.x, point.y, 7) % 3) as u8;
            self.worm[idx] = cap.saturating_sub(jitter);
        }
        // Founder sites: soft damp grass/brush, dry
        // feet, spaced apart, border-averse. Fallback
        // keeps the best dry cell so any board with
        // soil gets tenants.
        let want = (self.cells() / 280).clamp(1, 4);
        let mut sites: Vec<(i32, Point)> = Vec::new();
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            if !self.interior(point) {
                continue;
            }
            let (density, kind, moisture, depth, flame, fert, _, level) =
                fields.at(idx);
            if depth > 0 || flame > 0 {
                continue;
            }
            let mut score = i32::from(self.worm[idx]) * 6
                + i32::from(fert)
                + i32::from(moisture);
            if matches!(kind, 1 | 3) {
                score += 12;
            }
            if density > 7 {
                score -= i32::from(density - 7) * 2;
            }
            // Moles drown in valleys and starve on
            // summits: mid-slope soil digs best.
            score -= (i32::from(level) - 4).abs() * 2;
            let edge = point
                .x
                .min(point.y)
                .min(self.width - 1 - point.x)
                .min(self.height - 1 - point.y);
            if edge < 3 {
                score -= (3 - i32::from(edge)) * 8;
            }
            sites.push((score, point));
        }
        sites.sort_by_key(|(score, _)| -*score);
        let mut founded = 0usize;
        for (_, point) in &sites {
            if founded >= want {
                break;
            }
            let spaced = self.moles.iter().all(|mole| {
                burrow_manhattan(mole.home, *point) >= 10
            });
            if spaced {
                founded += self.found_system(*point, 6);
            }
        }
        if founded == 0
            && let Some((_, point)) = sites.first()
        {
            self.found_system(*point, 6);
        }
        self.generated = true;
    }
}

impl BurrowEngine {
    /// One burrow tick against the final landscape.
    /// `nearest_prey` is informational for staged
    /// drivers; prey dives are settled by the game
    /// layer, which owns the hunt.
    #[expect(
        clippy::too_many_arguments,
        reason = "tick mirrors the landscape stack"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        concealed: bool,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &BurrowFields<'_>,
    ) -> Vec<BurrowEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        if !self.generated {
            self.seed_founders(fields);
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.flee_cooldown = self.flee_cooldown.saturating_sub(1);
        self.escape_cooldown =
            self.escape_cooldown.saturating_sub(1);
        self.worm_eat_cooldown =
            self.worm_eat_cooldown.saturating_sub(1);

        self.tick_worms(front, phase, fields, &mut events);
        self.tick_flood_and_fire(fields, &mut events);
        if self.ticks.is_multiple_of(MOLE_STEP_TICKS) {
            self.tick_moles(
                head,
                concealed,
                sprinting,
                phase,
                front,
                fields,
                &mut events,
            );
        }
        self.tick_head(head, &mut events);
        self.tick_recolonize(&mut events);
        events
    }

    fn tick_worms(
        &mut self,
        front: Front,
        phase: SunPhase,
        fields: &BurrowFields<'_>,
        events: &mut Vec<BurrowEvent>,
    ) {
        // Field dynamics on a slow clock; surface
        // state every tick so rain reads instantly.
        if self.ticks.is_multiple_of(8) {
            let harsh = matches!(
                front,
                Front::Heatwave | Front::Frost | Front::Snowfall
            );
            for idx in 0..self.cells() {
                let (density, kind, moisture, depth, flame, fert, hyph, _) =
                    fields.at(idx);
                if flame > 0 {
                    self.worm[idx] = 0;
                    continue;
                }
                if depth >= 2 {
                    self.worm[idx] =
                        self.worm[idx].saturating_sub(1);
                    continue;
                }
                let mut cap = Self::worm_capacity(
                    density, kind, moisture, depth, flame, fert,
                    hyph,
                );
                if matches!(front, Front::Bloom | Front::LeafFall) {
                    cap = (cap + 1).min(WORM_MAX);
                }
                if harsh {
                    cap = cap.saturating_sub(2);
                }
                if self.worm[idx] < cap {
                    // Breeding needs damp soil; dry
                    // ground only holds what it has.
                    if moisture >= 2 || fert >= 4 {
                        self.worm[idx] += 1;
                    }
                } else if self.worm[idx] > cap {
                    self.worm[idx] -= 1;
                }
            }
        }
        let up = worms_surface(front, phase)
            && !matches!(
                front,
                Front::Frost | Front::Snowfall | Front::Heatwave
            );
        self.worms_up = up;
        self.surface_worms = if up {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "board cell count fits u32"
            )]
            {
                self.worm
                    .iter()
                    .enumerate()
                    .filter(|&(idx, w)| {
                        *w >= WORM_SURFACE_MIN
                            && fields.depth.get(idx).copied().unwrap_or(0)
                                == 0
                            && fields.flame.get(idx).copied().unwrap_or(0)
                                == 0
                    })
                    .count() as u32
            }
        } else {
            0
        };
        self.peak_surface_worms =
            self.peak_surface_worms.max(self.surface_worms);
        if up && !self.was_worms_up && self.surface_worms >= 8 {
            events.push(BurrowEvent::WormsSurfaced {
                worms: self.surface_worms,
            });
        }
        self.was_worms_up = up;
    }

    fn tick_flood_and_fire(
        &mut self,
        fields: &BurrowFields<'_>,
        events: &mut Vec<BurrowEvent>,
    ) {
        // Unmaintained tunnels slump: the network is
        // what the tenants keep digging, not a
        // permanent second board.
        if self.ticks.is_multiple_of(240) {
            for idx in 0..self.cells() {
                if self.tunnel[idx] > 0 && self.entrance[idx] == 0 {
                    self.tunnel[idx] -= 1;
                }
            }
        }
        if !self.ticks.is_multiple_of(16) {
            return;
        }
        let mut collapsed = 0u32;
        for idx in 0..self.cells() {
            let depth = fields.depth.get(idx).copied().unwrap_or(0);
            let flame = fields.flame.get(idx).copied().unwrap_or(0);
            if depth >= 3 && self.tunnel[idx] > 0 {
                self.tunnel[idx] =
                    self.tunnel[idx].saturating_sub(2);
                if self.tunnel[idx] == 0 {
                    collapsed += 1;
                }
                if self.entrance[idx] > 0 {
                    self.entrance[idx] =
                        self.entrance[idx].saturating_sub(2);
                }
            }
            if flame > 0 && self.mound[idx] > 0 {
                self.mound[idx] =
                    self.mound[idx].saturating_sub(1);
            }
        }
        if collapsed > 0 {
            self.flooded = self.flooded.saturating_add(collapsed);
            events.push(BurrowEvent::Flooded { collapsed });
        }
        // A mole whose entrance drowned digs for high
        // ground: nearest dry, elevated interior cell.
        let mut relocations = Vec::new();
        for (mi, mole) in self.moles.iter().enumerate() {
            let home_depth = self
                .index(mole.home)
                .and_then(|idx| fields.depth.get(idx).copied())
                .unwrap_or(0);
            let home_gone = self.entrance_at(mole.home) == 0;
            if home_depth >= 3 || (home_gone && home_depth > 0) {
                relocations.push(mi);
            }
        }
        for mi in relocations {
            let from = self.moles[mi].home;
            let mut best: Option<(i32, Point)> = None;
            for idx in 0..self.cells() {
                let point = self.point_of(idx);
                if !self.interior(point)
                    || self.entrance[idx] > 0
                {
                    continue;
                }
                let (_, _, moisture, depth, flame, _, _, level) =
                    fields.at(idx);
                if depth > 0 || flame > 0 {
                    continue;
                }
                let score = i32::from(level) * 6
                    + i32::from(self.worm[idx]) * 3
                    + i32::from(moisture)
                    - i32::from(burrow_manhattan(from, point));
                if best.is_none_or(|(s, _)| score > s) {
                    best = Some((score, point));
                }
            }
            if let Some((_, point)) = best
                && let Some(idx) = self.index(point)
            {
                self.entrance[idx] = 5;
                self.tunnel[idx] = TUNNEL_MAX;
                self.mound[idx] = self.mound[idx].max(3);
                self.moles[mi].home = point;
                self.moles[mi].target = point;
                self.moles[mi].state = MoleState::Fleeing;
                self.relocated =
                    self.relocated.saturating_add(1);
                events.push(BurrowEvent::Relocated { point });
            }
        }
    }

    /// Best worm cell within reach of a mole's home
    /// that still needs tunnel.
    fn dig_target(
        &self,
        mole: &Mole,
        fields: &BurrowFields<'_>,
    ) -> Point {
        let mut best: Option<(i32, Point)> = None;
        for idx in 0..self.cells() {
            let point = self.point_of(idx);
            if !self.interior(point) {
                continue;
            }
            let dist_home = burrow_manhattan(mole.home, point);
            if dist_home > 14 {
                continue;
            }
            let depth = fields.depth.get(idx).copied().unwrap_or(0);
            let flame = fields.flame.get(idx).copied().unwrap_or(0);
            if depth > 0 || flame > 0 {
                continue;
            }
            let score = i32::from(self.worm[idx]) * 8
                - i32::from(self.tunnel[idx]) * 3
                - i32::from(dist_home)
                - i32::from(burrow_manhattan(mole.pos, point)) / 2;
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, point));
            }
        }
        best.map_or(mole.home, |(_, point)| point)
    }

    /// One step toward a target along a real path:
    /// BFS over dry, unburned interior cells, so a
    /// river bend never strands a mole eating in
    /// place. Existing tunnel is preferred when two
    /// routes tie. Deterministic neighbour order.
    fn step_toward(
        &self,
        from: Point,
        target: Point,
        fields: &BurrowFields<'_>,
    ) -> Point {
        if from == target {
            return from;
        }
        let cells = self.cells();
        let Some(start) = self.index(from) else {
            return from;
        };
        let Some(goal) = self.index(target) else {
            return from;
        };
        let passable = |idx: usize| -> bool {
            let point = self.point_of(idx);
            self.interior(point)
                && fields.depth.get(idx).copied().unwrap_or(0) == 0
                && fields.flame.get(idx).copied().unwrap_or(0) == 0
        };
        if !passable(goal) {
            return from;
        }
        // BFS with parent links; tunnel cells are
        // enqueued first so ties run underground.
        let mut parent = vec![usize::MAX; cells];
        let mut queue = std::collections::VecDeque::new();
        parent[start] = start;
        queue.push_back(start);
        while let Some(idx) = queue.pop_front() {
            if idx == goal {
                break;
            }
            let point = self.point_of(idx);
            let mut neighbours = Vec::new();
            for (dx, dy) in
                [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
            {
                let nx = i32::from(point.x) + dx;
                let ny = i32::from(point.y) + dy;
                if nx < 1 || ny < 1 {
                    continue;
                }
                #[expect(
                    clippy::cast_sign_loss,
                    clippy::cast_possible_truncation,
                    reason = "checked non-negative board coords"
                )]
                let next = Point {
                    x: nx as u16,
                    y: ny as u16,
                };
                if let Some(nidx) = self.index(next)
                    && parent[nidx] == usize::MAX
                    && passable(nidx)
                {
                    neighbours.push(nidx);
                }
            }
            neighbours.sort_by_key(|&nidx| {
                std::cmp::Reverse(self.tunnel[nidx])
            });
            for nidx in neighbours {
                if parent[nidx] == usize::MAX {
                    parent[nidx] = idx;
                    queue.push_back(nidx);
                }
            }
        }
        if parent[goal] == usize::MAX {
            return from;
        }
        // Walk back to the first step out of `from`.
        let mut cursor = goal;
        while parent[cursor] != start {
            cursor = parent[cursor];
        }
        self.point_of(cursor)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "mole tick mirrors the landscape stack"
    )]
    fn tick_moles(
        &mut self,
        head: Point,
        concealed: bool,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &BurrowFields<'_>,
        events: &mut Vec<BurrowEvent>,
    ) {
        let feel = if sprinting {
            MOLE_DRUM_RADIUS
        } else if concealed {
            2
        } else {
            MOLE_FEEL_RADIUS
        };
        let winter_work = front == Front::LeafFall;
        let mut caught_idx: Option<usize> = None;
        for mi in 0..self.moles.len() {
            let mole = self.moles[mi];
            let dist_head = burrow_manhattan(mole.pos, head);
            // The catch: a concealed (or sleeping-
            // mole) head that actually reaches it.
            if mole.pos == head
                && (concealed || mole.state == MoleState::Sleeping)
            {
                caught_idx = Some(mi);
                continue;
            }
            let mut mole = mole;
            // Polyphasic tenants: sleep bouts through
            // the day (offset per system), always up
            // at dawn/dusk/night, deep sleep in frost,
            // no sleep at all when leaf-fall says
            // stock the larder. A run that dies before
            // dusk still meets digging moles.
            let bout = (self.ticks / 90
                + cell_hash(self.seed, mole.home.x, mole.home.y, 11)
                    % 3)
                % 4;
            let sleepy = front == Front::Frost
                || (phase == SunPhase::Day
                    && !winter_work
                    && bout == 3);
            if dist_head <= feel
                && mole.state != MoleState::Sleeping
            {
                if mole.state != MoleState::Fleeing {
                    self.fled = self.fled.saturating_add(1);
                    if self.flee_cooldown == 0 {
                        self.flee_cooldown = FLEE_COOLDOWN_TICKS;
                        events.push(BurrowEvent::MoleFled {
                            point: mole.pos,
                        });
                    }
                }
                mole.state = MoleState::Fleeing;
                mole.state_ticks = 24;
            }
            match mole.state {
                MoleState::Fleeing => {
                    mole.pos =
                        self.step_toward(mole.pos, mole.home, fields);
                    mole.state_ticks =
                        mole.state_ticks.saturating_sub(1);
                    if mole.pos == mole.home
                        || mole.state_ticks == 0
                    {
                        mole.state = MoleState::Sleeping;
                        mole.state_ticks = 40;
                    }
                },
                MoleState::Sleeping => {
                    mole.state_ticks =
                        mole.state_ticks.saturating_sub(1);
                    if mole.state_ticks == 0 && !sleepy {
                        mole.state = MoleState::Digging;
                        mole.target = self.dig_target(&mole, fields);
                    } else if mole.state_ticks == 0 {
                        mole.state_ticks = 40;
                    }
                },
                MoleState::Digging | MoleState::Foraging => {
                    if sleepy && mole.pos == mole.home {
                        mole.state = MoleState::Sleeping;
                        mole.state_ticks = 60;
                    } else if sleepy {
                        mole.target = mole.home;
                        mole.pos = self.step_toward(
                            mole.pos, mole.home, fields,
                        );
                    } else {
                        if mole.pos == mole.target
                            || self.ticks.is_multiple_of(90)
                        {
                            mole.target =
                                self.dig_target(&mole, fields);
                        }
                        let next = self.step_toward(
                            mole.pos, mole.target, fields,
                        );
                        mole.pos = next;
                        if let Some(idx) = self.index(next) {
                            let fresh =
                                self.tunnel[idx] < SHELTER_TUNNEL_MIN;
                            self.tunnel[idx] = (self.tunnel[idx] + 2)
                                .min(TUNNEL_MAX);
                            if fresh {
                                mole.dug =
                                    mole.dug.saturating_add(1);
                                mole.digs_since_mound = mole
                                    .digs_since_mound
                                    .saturating_add(1);
                                self.tunnels_dug =
                                    self.tunnels_dug.saturating_add(1);
                            }
                            // Eat the worms the digging
                            // turns up.
                            if self.worm[idx] >= 5 {
                                self.worm[idx] -= 3;
                                mole.meals =
                                    mole.meals.saturating_add(1);
                                self.mole_meals =
                                    self.mole_meals.saturating_add(1);
                                if winter_work {
                                    mole.store =
                                        mole.store.saturating_add(1);
                                }
                            }
                            if mole.digs_since_mound
                                >= DIGS_PER_MOUND
                            {
                                mole.digs_since_mound = 0;
                                self.mound[idx] =
                                    (self.mound[idx] + 3)
                                        .min(MOUND_MAX);
                                self.mounds_raised = self
                                    .mounds_raised
                                    .saturating_add(1);
                                events.push(
                                    BurrowEvent::MoundRaised {
                                        point: next,
                                        total: self.mounds_raised,
                                    },
                                );
                            }
                        }
                        mole.state =
                            if matches!(
                                phase,
                                SunPhase::Dawn | SunPhase::Dusk
                            ) && burrow_manhattan(mole.pos, mole.home)
                                <= 3
                            {
                                MoleState::Foraging
                            } else {
                                MoleState::Digging
                            };
                    }
                },
            }
            self.moles[mi] = mole;
        }
        if let Some(mi) = caught_idx {
            self.moles.remove(mi);
            self.caught = self.caught.saturating_add(1);
            self.catch_points = self
                .catch_points
                .saturating_add(MOLE_CATCH_POINTS);
            self.recolonize_ticks = RECOLONIZE_TICKS;
            events.push(BurrowEvent::MoleCaught {
                points: MOLE_CATCH_POINTS,
            });
        }
    }

    fn tick_head(
        &mut self,
        head: Point,
        events: &mut Vec<BurrowEvent>,
    ) {
        let sheltered = self.entrance_at(head) > 0
            || self.tunnel_at(head) >= SHELTER_TUNNEL_MIN;
        self.head_sheltered = sheltered;
        if sheltered {
            self.shelter_ticks =
                self.shelter_ticks.saturating_add(1);
            if !self.was_sheltered {
                self.shelter_entries =
                    self.shelter_entries.saturating_add(1);
                events.push(BurrowEvent::Sheltered {
                    total_ticks: self.shelter_ticks,
                });
            }
        }
        self.was_sheltered = sheltered;
        // Surface worm feast under the head.
        if self.worms_up
            && self.worm_eat_cooldown == 0
            && let Some(idx) = self.index(head)
            && self.worm[idx] >= WORM_SURFACE_MIN
        {
            self.worm[idx] -= 3;
            self.worm_eat_cooldown = 6;
            self.worms_eaten = self.worms_eaten.saturating_add(1);
            self.worm_points =
                self.worm_points.saturating_add(WORM_POINTS);
            events.push(BurrowEvent::WormEaten {
                points: WORM_POINTS,
                total: self.worms_eaten,
            });
        }
    }

    fn tick_recolonize(&mut self, events: &mut Vec<BurrowEvent>) {
        if self.recolonize_ticks > 0 {
            self.recolonize_ticks -= 1;
            return;
        }
        // An entrance without a tenant invites one.
        let homes: Vec<Point> =
            self.moles.iter().map(|mole| mole.home).collect();
        let empty = (0..self.cells()).find_map(|idx| {
            if self.entrance[idx] == 0 {
                return None;
            }
            let point = self.point_of(idx);
            if homes.contains(&point) {
                None
            } else {
                Some(point)
            }
        });
        if let Some(point) = empty
            && self.moles.len() < MOLE_CAP
            && self.generated
            && self.ticks > 0
        {
            self.moles.push(Mole {
                pos: point,
                home: point,
                target: point,
                ..Mole::default()
            });
            self.recolonized = self.recolonized.saturating_add(1);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "mole cap fits u32"
            )]
            events.push(BurrowEvent::Recolonized {
                moles: self.moles.len() as u32,
            });
        }
    }

    /// Whether prey at `point` can dive: an entrance
    /// or strong tunnel, cooldown permitting. The
    /// game layer settles the escape.
    #[must_use]
    pub fn prey_can_dive(&self, point: Point) -> bool {
        self.escape_cooldown == 0
            && (self.entrance_at(point) > 0
                || self.tunnel_at(point) >= 7)
    }

    /// Record a prey dive (game layer).
    pub fn note_prey_escape(&mut self) {
        self.prey_escapes = self.prey_escapes.saturating_add(1);
        self.escape_cooldown = PREY_ESCAPE_COOLDOWN;
    }
}

impl BurrowEngine {
    /// One-line state of the tenants for HUD/narration.
    #[must_use]
    pub fn colony_state(&self) -> &'static str {
        if self.moles.is_empty() {
            return "empty";
        }
        if self
            .moles
            .iter()
            .any(|mole| mole.state == MoleState::Fleeing)
        {
            return "alarmed";
        }
        if self.worms_up && self.surface_worms >= 8 {
            return "worm feast";
        }
        if self
            .moles
            .iter()
            .all(|mole| mole.state == MoleState::Sleeping)
        {
            return "sleeping";
        }
        if self
            .moles
            .iter()
            .any(|mole| mole.state == MoleState::Foraging)
        {
            return "foraging";
        }
        "digging"
    }

    /// Board glyph at a cell: mole over entrance over
    /// molehill over surface worm over tunnel trace.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(mole) = self.mole_at(point) {
            return Some(mole.state.glyph());
        }
        if self.entrance_at(point) > 0 {
            return Some('◎');
        }
        if self.mound_at(point) >= 3 {
            return Some('∩');
        }
        if self.worms_up && self.worm_at(point) >= WORM_SURFACE_MIN {
            return Some('~');
        }
        if self.tunnel_at(point) >= 7 {
            return Some(':');
        }
        if self.tunnel_at(point) >= SHELTER_TUNNEL_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.mole_at(point).is_some() {
            return Some((196, 164, 132));
        }
        if self.entrance_at(point) > 0 {
            return Some((160, 116, 72));
        }
        if self.mound_at(point) >= 3 {
            return Some((150, 108, 66));
        }
        if self.worms_up && self.worm_at(point) >= WORM_SURFACE_MIN {
            return Some((232, 150, 160));
        }
        if self.tunnel_at(point) >= SHELTER_TUNNEL_MIN {
            return Some((122, 94, 64));
        }
        None
    }

    /// Web/screenshot wash: tunnel earth, mound
    /// humps, worm-feast pink. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if self.mole_at(point).is_some() {
            return Some(((196, 164, 132), 0.55));
        }
        if self.entrance_at(point) > 0 {
            return Some(((160, 116, 72), 0.5));
        }
        let mound = self.mound_at(point);
        if mound >= 3 {
            return Some((
                (150, 108, 66),
                0.18 + f32::from(mound) * 0.04,
            ));
        }
        if self.worms_up && self.worm_at(point) >= WORM_SURFACE_MIN {
            return Some(((232, 150, 160), 0.3));
        }
        let tunnel = self.tunnel_at(point);
        if tunnel >= SHELTER_TUNNEL_MIN {
            return Some((
                (122, 94, 64),
                0.08 + f32::from(tunnel) * 0.025,
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🦡 {} · moles {} tunnels {} worms {} [}}]",
            self.colony_state(),
            self.moles.len(),
            self.tunnel_cells(),
            if self.worms_up {
                self.surface_worms
            } else {
                0
            },
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.caught >= 2 || self.shelter_ticks >= 600 {
            "Burrow Lord"
        } else if self.caught >= 1 || self.worms_eaten >= 20 {
            "Mole Catcher"
        } else if self.shelter_ticks >= 120
            || self.worms_eaten >= 8
        {
            "Tunnel Guest"
        } else if self.mounds_raised >= 6 {
            "Soil Reader"
        } else {
            "Surface Walker"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦡 Burrow: {} system(s), {} mole(s), {} tunnel cell(s), {} molehill(s), {} worm(s) eaten, {} mole(s) caught, {} shelter tick(s), {} prey dive(s) — {}",
            self.system_count(),
            self.moles.len(),
            self.tunnel_cells(),
            self.mounds_raised,
            self.worms_eaten,
            self.caught,
            self.shelter_ticks,
            self.prey_escapes,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the burrow
    /// fields if they are stale.
    pub fn ensure_burrow(&mut self) {
        self.ensure_aviary();
        self.burrow
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the burrow marks (`}`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_burrow_view(&mut self) -> bool {
        self.ensure_burrow();
        let view = self.burrow.toggle_view();
        self.emit_audio(AudioEvent::Burrow {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Burrow,
            if view {
                format!(
                    "Burrow view on: {} mole(s) in {} system(s), {} tunnel cell(s), tenants {}; rain brings worms up to eat, tunnels shelter and warm you, prey dive down entrances, a concealed head can catch a mole",
                    self.burrow.moles.len(),
                    self.burrow.system_count(),
                    self.burrow.tunnel_cells(),
                    self.burrow.colony_state(),
                )
            } else {
                "Burrow view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Burrow: tenant marks {} (}} toggles; moles dig and raise molehills, worms aerate and surface in rain, tunnels shelter).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Burrow tick (see `burrow.rs`): dig the tenants
    /// against the final flora, water, flame,
    /// fertility, and web, and settle mounds, worm
    /// feasts, catches, shelter, and prey dives.
    /// Runs after aviary, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: moles, worms, soil"
    )]
    pub fn update_burrow(&mut self) {
        if self.state != GameState::Playing
            || !BurrowEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_burrow();
        let head = self.snake.head();
        let density = self.flora.density.clone();
        let kind = self.flora.kind.clone();
        let moisture = self.flora.moisture.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let fertility = self.decay.fertility.clone();
        let hyphae = self.mycelium.hyphae.clone();
        let level = self.terrain.levels.clone();
        let fields = BurrowFields {
            density: &density,
            kind: &kind,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            fertility: &fertility,
            hyphae: &hyphae,
            level: &level,
        };
        let events = self.burrow.on_tick(
            head,
            self.flora.concealed,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Aeration: dense worm ground works the soil
        // on a slow clock — flora capacity and decay
        // fertility climb where worms live.
        if self.burrow.ticks.is_multiple_of(30) {
            for idx in 0..self.burrow.worm.len() {
                if self.burrow.worm[idx] < 7 {
                    continue;
                }
                if let Some(cap) = self.flora.capacity.get_mut(idx)
                    && *cap < 9
                {
                    *cap += 1;
                    self.burrow.aeration_boosts = self
                        .burrow
                        .aeration_boosts
                        .saturating_add(1);
                }
                if let Some(fert) =
                    self.decay.fertility.get_mut(idx)
                    && *fert < 9
                    && self.burrow.ticks.is_multiple_of(90)
                {
                    *fert += 1;
                }
            }
        }
        // Shelter: tunnels are warm, still, and safe
        // to breathe in.
        if self.burrow.head_sheltered {
            self.momentum.stamina =
                (self.momentum.stamina + 0.08).min(100.0);
            // Burrow temperature: pull a cold (or
            // overheated) body toward 18 degrees.
            let body = self.thermal.body_milli;
            self.thermal.body_milli = if body < 18_000 {
                (body + 25).min(18_000)
            } else if body > 18_000 {
                (body - 25).max(18_000)
            } else {
                body
            };
        }
        // Prey dive: an entrance is an exit the head
        // cannot follow through in time.
        if let Some((prey, dist)) = self.hunt.nearest(head)
            && dist <= 4
            && prey.species != super::PreySpecies::Fawn
            && self.burrow.prey_can_dive(prey.point)
        {
            let point = prey.point;
            if let Some((escaped, _)) =
                self.hunt.rival_catch_at(point)
            {
                self.burrow.note_prey_escape();
                self.emit_audio(AudioEvent::Burrow {
                    moment: 1,
                    detail: 14,
                });
                self.spawn_floating_text(
                    f32::from(point.x),
                    f32::from(point.y.saturating_sub(1)),
                    "🦡 PREY DOVE".to_string(),
                    crate::color::Color::Yellow,
                );
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Burrow,
                    format!(
                        "The {} dove down a burrow entrance and is gone; hunting near tunnels costs catches",
                        escaped.species.name().to_lowercase()
                    ),
                );
            }
        }
        for event in events {
            match event {
                BurrowEvent::MoundRaised { point, total } => {
                    // Castings bury flora and feed soil.
                    let idx = usize::from(point.y)
                        * usize::from(self.width)
                        + usize::from(point.x);
                    if let Some(cell) =
                        self.flora.density.get_mut(idx)
                    {
                        *cell = cell.saturating_sub(2);
                    }
                    if let Some(cell) =
                        self.decay.fertility.get_mut(idx)
                    {
                        *cell = (*cell + 2).min(9);
                    }
                    if total == 1 || total.is_multiple_of(5) {
                        self.emit_audio(AudioEvent::Burrow {
                            moment: 2,
                            detail: u8::try_from(total.min(15))
                                .unwrap_or(15),
                        });
                    }
                    if total == 1 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Burrow,
                            "A molehill rose: the tenants are digging, burying flora and leaving fertile castings"
                                .to_string(),
                        );
                    }
                },
                BurrowEvent::WormsSurfaced { worms } => {
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 0,
                        detail: u8::try_from(worms.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🪱 WORM FEAST".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Burrow,
                        format!(
                            "Worms are up on {worms} cell(s); run the feast down before the ground dries"
                        ),
                    );
                },
                BurrowEvent::WormEaten { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + WORM_STAMINA)
                        .min(100.0);
                    if total == 1 || total.is_multiple_of(10) {
                        self.emit_audio(AudioEvent::Burrow {
                            moment: 0,
                            detail: u8::try_from(total.min(15))
                                .unwrap_or(15),
                        });
                    }
                },
                BurrowEvent::MoleCaught { points } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + MOLE_CATCH_STAMINA)
                        .min(100.0);
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 0,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦡 MOLE +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Burrow,
                        format!(
                            "Caught a mole from concealment, +{points} points; the empty system will invite a new tenant in time"
                        ),
                    );
                },
                BurrowEvent::MoleFled { point } => {
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Burrow,
                        format!(
                            "A mole felt you coming at ({}, {}) and bolted for its entrance; approach concealed, or stop sprinting",
                            point.x, point.y
                        ),
                    );
                },
                BurrowEvent::Flooded { collapsed } => {
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 1,
                        detail: u8::try_from(collapsed.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Burrow,
                        format!(
                            "Floodwater collapsed {collapsed} tunnel cell(s); the tenants dig for high ground"
                        ),
                    );
                },
                BurrowEvent::Relocated { point } => {
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 2,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Burrow,
                        format!(
                            "A drowned-out mole founded a new entrance at ({}, {})",
                            point.x, point.y
                        ),
                    );
                },
                BurrowEvent::Sheltered { total_ticks } => {
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 2,
                        detail: 12,
                    });
                    if total_ticks <= 1 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Burrow,
                            "Sheltered underground: stamina returns and the burrow warms a cold body toward 18 degrees"
                                .to_string(),
                        );
                    }
                },
                BurrowEvent::Recolonized { moles } => {
                    self.emit_audio(AudioEvent::Burrow {
                        moment: 2,
                        detail: u8::try_from(moles.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Burrow,
                        format!(
                            "A new mole recolonized the empty system; {moles} tenant(s) digging again"
                        ),
                    );
                },
            }
        }
    }
}
