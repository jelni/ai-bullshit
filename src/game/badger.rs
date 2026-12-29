//! Badger Engine: the meadow finally has a clan.
//!
//! Playtest evidence (2026-12-29, headless
//! autopilot): the meadow now has a herd, a
//! skulk, a colony, a parliament, and a beaver
//! lodge on the pond — and dusk still belongs
//! to nobody. The fox hunts, the owl hunts,
//! the rabbits graze, the moles dig, but no
//! animal keeps a home the snake can learn:
//! no sett to watch at dusk, no worn paths to
//! follow, no territory boundary to read, no
//! cubs playing outside the hole while the
//! adults are still deciding. "badger"
//! appeared in zero source files.
//!
//! The Badger Engine gives dusk a clan:
//!
//! * **A sett is founded and kept.** On the
//!   first tick the clan picks the best dry,
//!   flora-rich bank it can find (best-site
//!   fallback so any board gets a sett), digs
//!   its entrances, heaps spoil beside them,
//!   and marks a ring of latrine pits on its
//!   territory boundary. Generations-old runs
//!   already wear faint paths from the sett
//!   to every latrine.
//! * **The clan is nocturnal.** A boar, a sow,
//!   yearlings, and (in spring and summer)
//!   cubs emerge staggered at dusk, forage
//!   the night away, and file home at dawn.
//!   Winter nights are slept through half the
//!   time; rainy nights are earthworm feasts
//!   and the whole clan grazes twice as fast
//!   on the Burrow Engine's worm field,
//!   wearing real paths cell by cell and
//!   grazing pasture down until it recovers.
//! * **Territory is written in musk.** The
//!   boar patrols the latrine ring first each
//!   night and refreshes the boundary; musk
//!   fades unless it is renewed, so the ring
//!   the snake reads is the ring the clan
//!   still claims.
//! * **The sett grows.** A yearling digs at
//!   dusk, and every finished dig opens a new
//!   entrance and raises the spoil heaps —
//!   the home visibly deepens over a run.
//! * **The verbs are watch, follow, tour.**
//!   Quiet company in the dusk ring witnesses
//!   the emergence; quiet company while cubs
//!   play pays again; following a worn run
//!   streak pays by span; visiting every
//!   latrine in one night completes the ring
//!   and pays. Sprinting at the clan, a fox
//!   or owl closing in, or flame near the
//!   sett bolts everyone underground.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same sett, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Entrances a sett starts with.
pub const BADGER_ENTRANCES_START: u32 = 3;
/// Entrances a sett can grow to.
pub const BADGER_ENTRANCES_MAX: u32 = 7;
/// Latrine pits on the territory boundary.
pub const BADGER_LATRINES: u32 = 6;
/// Dusk dig ticks one new entrance takes.
pub const BADGER_DIG_TICKS: u32 = 240;
/// Ticks between one badger emerging and the next.
pub const BADGER_EMERGE_STAGGER: u32 = 15;
/// Sprinting head distance that bolts the clan.
pub const BADGER_ALARM_RADIUS: u32 = 3;
/// Predator distance that bolts the clan.
pub const BADGER_PREDATOR_RADIUS: u32 = 3;
/// Ticks the clan stays underground after a bolt.
pub const BADGER_HIDE_TICKS: u32 = 120;
/// Ticks between alarm announcements.
pub const BADGER_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const BADGER_WATCH_MIN: u32 = 4;
pub const BADGER_WATCH_MAX: u32 = 9;
/// Quiet ticks one witnessing takes.
pub const BADGER_WITNESS_TICKS: u32 = 45;
/// Points witnessing an emergence pays.
pub const BADGER_WITNESS_POINTS: u32 = 8;
/// Points quiet cub-play company pays.
pub const BADGER_PLAY_POINTS: u32 = 8;
/// Ticks until witnessing can be kept again.
pub const BADGER_WITNESS_COOLDOWN: u32 = 600;
/// Path wear that counts as a worn run.
pub const BADGER_PATH_MIN: u8 = 4;
/// Worn cells a followed run must span to pay.
pub const BADGER_PATH_FOLLOW_MIN: u32 = 8;
/// Points completing the latrine ring pays.
pub const BADGER_TOUR_POINTS: u32 = 12;
/// How far from the sett the clan forages.
pub const BADGER_TERRITORY_RADIUS: u32 = 16;
/// Musk strength a fresh boundary mark carries.
pub const BADGER_MUSK_MAX: u8 = 9;

/// What the clan is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BadgerState {
    /// No sett founded yet.
    #[default]
    Searching,
    /// Below ground; the sett is quiet.
    Underground,
    /// Filing out at dusk, one by one.
    Emerging,
    /// Out on the pasture, grazing worms.
    Foraging,
    /// Cubs tumbling outside the sett.
    Playing,
    /// Filing home at dawn.
    Returning,
    /// Bolted underground after an alarm.
    Hidden,
    /// A winter night slept through.
    Wintering,
}

impl BadgerState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a bank",
            Self::Underground => "underground",
            Self::Emerging => "emerging",
            Self::Foraging => "foraging",
            Self::Playing => "cubs playing",
            Self::Returning => "returning",
            Self::Hidden => "bolted underground",
            Self::Wintering => "wintering",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Underground => "underground",
            Self::Emerging => "emerging",
            Self::Foraging => "foraging",
            Self::Playing => "playing",
            Self::Returning => "returning",
            Self::Hidden => "hidden",
            Self::Wintering => "wintering",
        }
    }
}

/// A clan member's place in the sett.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BadgerRole {
    #[default]
    Boar,
    Sow,
    Yearling,
    Cub,
}

impl BadgerRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Boar => "boar",
            Self::Sow => "sow",
            Self::Yearling => "yearling",
            Self::Cub => "cub",
        }
    }
}

/// One badger: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Badger {
    pub role: BadgerRole,
    pub pos: Point,
    pub target: Point,
    /// Above ground right now.
    pub surfaced: bool,
    /// Ticks left grazing the current patch.
    pub graze_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for Badger {
    fn default() -> Self {
        Self {
            role: BadgerRole::Boar,
            pos: Point::default(),
            target: Point::default(),
            surfaced: false,
            graze_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one badger tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct BadgerFields<'a> {
    /// Water depth per cell (0 = dry land).
    pub depth: &'a [u8],
    /// Flora density per cell (cover and food).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (a bank, not a bog).
    pub level: &'a [u8],
    /// Earthworm density from the Burrow Engine.
    pub worm: &'a [u8],
}

impl BadgerFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8) {
        (
            self.depth.get(idx).copied().unwrap_or(0),
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.worm.get(idx).copied().unwrap_or(0),
        )
    }
}

/// Whether tonight is a worm feast: rain and
/// storm bring the worms up and the clan knows
/// it. Pure, so tests and staged playtests can
/// reason about one front.
#[must_use]
pub const fn badger_feast(front: Front) -> bool {
    matches!(front, Front::Rain | Front::Storm)
}

/// Whether the clan comes out tonight at all:
/// winter nights are slept through half the
/// time, deterministically by seed and day.
#[must_use]
pub const fn badger_comes_out(
    seed: u64,
    day: u64,
    season: Season,
) -> bool {
    match season {
        Season::Winter => {
            hash(seed ^ day, 3).is_multiple_of(2)
        },
        _ => true,
    }
}

/// Points for following a worn run: span, plus
/// the deepest wear trusted, capped so one long
/// run cannot outpay a level.
#[must_use]
pub const fn badger_path_points(
    cells: u32,
    peak_wear: u8,
) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Clan shape for a seed and season: a boar and
/// a sow always, yearlings by seed, cubs only
/// while the year is young.
#[must_use]
pub const fn badger_clan(
    seed: u64,
    season: Season,
) -> (u8, u8, u8) {
    let yearlings = 1 + (hash(seed, 7) % 3) as u8;
    let cubs = match season {
        Season::Spring | Season::Summer => {
            2 + (hash(seed, 11) % 2) as u8
        },
        Season::Autumn | Season::Winter => 0,
    };
    (2, yearlings, cubs)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x))
        + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the clan's
/// only dice: same bank, same sett.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the badger engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgerEvent {
    /// The clan founded its sett.
    Founded {
        adults: u8,
        yearlings: u8,
        cubs: u8,
    },
    /// The clan filed out at dusk.
    Emergence { surfaced: u32 },
    /// Rain brought the worms up; feast night.
    Feast { worms: u32 },
    /// A finished dig opened a new entrance.
    DigComplete { entrances: u32 },
    /// The clan bolted underground.
    Alarm { alarms: u32 },
    /// Quiet dusk company witnessed the emergence.
    Witness { points: u32, total: u32 },
    /// Quiet company while the cubs played.
    Play { points: u32, total: u32 },
    /// A worn run followed and paid.
    PathFollowed {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// Every latrine visited in one night.
    LatrineTour { points: u32, total: u32 },
    /// The clan filed home at dawn.
    Returned { nights: u32 },
}

/// The clan's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/emergence/feast latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BadgerEngine {
    /// Badger marks visible (`<` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the sett has been founded.
    pub founded: bool,
    /// The sett's heart cell.
    pub sett: Point,
    /// Entrance holes around the sett.
    pub entrances: Vec<Point>,
    /// Latrine pits on the boundary ring.
    pub latrines: Vec<Point>,
    /// The clan itself.
    pub clan: Vec<Badger>,
    /// Path wear 0..=9 per cell.
    pub path: Vec<u8>,
    /// Musk strength 0..=9 per cell.
    pub musk: Vec<u8>,
    /// Spoil heap height per cell.
    pub spoil: Vec<u8>,
    /// Grazed-down pasture memory per cell.
    pub grazed: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The clan's state as of the last tick.
    pub state: BadgerState,
    /// Badgers above ground as of the last tick.
    pub surfaced: u32,
    /// Dusk dig progress toward the next entrance.
    pub dig_progress: u32,
    /// Ticks the clan stays bolted underground.
    pub hide_ticks: u32,
    /// Whether tonight is a worm feast.
    pub feast: bool,
    /// Quiet watch ticks kept in the dusk ring.
    pub watch_ticks: u32,
    /// Worn cells spanned by the current run
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Latrines visited tonight, as a bitmask.
    pub tour_mask: u32,
    // Run ledger.
    pub ticks: u64,
    pub nights_out: u32,
    pub emergences: u32,
    pub feasts: u32,
    pub digs: u32,
    pub alarms: u32,
    pub worms_eaten: u64,
    pub witnesses: u32,
    pub witness_points: u32,
    pub plays: u32,
    pub play_points: u32,
    pub path_follows: u32,
    pub path_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_surfaced: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    phase_ticks: u32,
    emerged_latched: bool,
    feast_latched: bool,
    witness_cooldown: u32,
    alarm_cooldown: u32,
    patrol_next: usize,
}

impl Default for BadgerEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            sett: Point::default(),
            entrances: Vec::new(),
            latrines: Vec::new(),
            clan: Vec::new(),
            path: Vec::new(),
            musk: Vec::new(),
            spoil: Vec::new(),
            grazed: Vec::new(),
            generated: false,
            head: Point::default(),
            state: BadgerState::Searching,
            surfaced: 0,
            dig_progress: 0,
            hide_ticks: 0,
            feast: false,
            watch_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            ticks: 0,
            nights_out: 0,
            emergences: 0,
            feasts: 0,
            digs: 0,
            alarms: 0,
            worms_eaten: 0,
            witnesses: 0,
            witness_points: 0,
            plays: 0,
            play_points: 0,
            path_follows: 0,
            path_points: 0,
            tours: 0,
            tour_points: 0,
            peak_surfaced: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            phase_ticks: 0,
            emerged_latched: false,
            feast_latched: false,
            witness_cooldown: 0,
            alarm_cooldown: 0,
            patrol_next: 0,
        }
    }
}

impl BadgerEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized on the next tick.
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

    fn point_at(&self, idx: usize) -> Point {
        let width = usize::from(self.width).max(1);
        Point {
            x: u16::try_from(idx % width).unwrap_or(0),
            y: u16::try_from(idx / width).unwrap_or(0),
        }
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.path.len() == self.cells()
            && !self.path.is_empty()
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
        self.path = vec![0; cells];
        self.musk = vec![0; cells];
        self.spoil = vec![0; cells];
        self.grazed = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.path.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn path_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.path.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn musk_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.musk.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn spoil_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.spoil.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn is_sett(&self, point: Point) -> bool {
        self.founded && point == self.sett
    }

    #[must_use]
    pub fn is_entrance(&self, point: Point) -> bool {
        self.entrances.contains(&point)
    }

    #[must_use]
    pub fn is_latrine(&self, point: Point) -> bool {
        self.latrines.contains(&point)
    }

    /// The surfaced badger on a cell, if any.
    #[must_use]
    pub fn badger_at(&self, point: Point) -> Option<BadgerRole> {
        self.clan
            .iter()
            .find(|badger| badger.surfaced && badger.pos == point)
            .map(|badger| badger.role)
    }

    /// Adults / yearlings / cubs in the clan.
    #[must_use]
    pub fn clan_counts(&self) -> (u32, u32, u32) {
        let mut counts = (0, 0, 0);
        for badger in &self.clan {
            match badger.role {
                BadgerRole::Boar | BadgerRole::Sow => {
                    counts.0 += 1;
                },
                BadgerRole::Yearling => counts.1 += 1,
                BadgerRole::Cub => counts.2 += 1,
            }
        }
        counts
    }

    /// Worn path cells across the board.
    #[must_use]
    pub fn path_cells(&self) -> u32 {
        u32::try_from(
            self.path
                .iter()
                .filter(|&&wear| wear >= BADGER_PATH_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage path wear directly (tests, staged
    /// playtests, screenshot).
    pub fn set_path(&mut self, point: Point, wear: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.path.get_mut(idx)
        {
            *cell = wear.min(9);
        }
    }

    fn clamp_interior(&self, x: i32, y: i32) -> Point {
        let max_x = i32::from(self.width).saturating_sub(2).max(1);
        let max_y = i32::from(self.height).saturating_sub(2).max(1);
        Point {
            x: u16::try_from(x.clamp(1, max_x)).unwrap_or(1),
            y: u16::try_from(y.clamp(1, max_y)).unwrap_or(1),
        }
    }

    /// Found the sett on the best dry bank: flora
    /// cover, worm pasture nearby, a slope to dig
    /// into, and no water or flame. Best-site
    /// fallback keeps any board habitable.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: site, entrances, latrines, clan"
    )]
    fn found(&mut self, season: Season, fields: BadgerFields<'_>) {
        let cells = self.cells();
        let mut best_idx = cells / 2;
        let mut best_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            let (depth, flora, flame, level, worm) = fields.at(idx);
            let slope = if (4..=8).contains(&level) {
                30
            } else {
                0
            };
            // A sett wants room: entrances, spoil,
            // and a latrine ring that is a ring.
            let margin = point
                .x
                .min(point.y)
                .min(self.width - 1 - point.x)
                .min(self.height - 1 - point.y);
            let edge = if margin < 5 {
                i64::from(5 - margin) * 25
            } else {
                0
            };
            let score = i64::from(flora) * 2
                + i64::from(worm)
                + slope
                - edge
                - i64::from(depth) * 200
                - i64::from(flame) * 200
                + i64::try_from(hash(self.seed, idx) % 17)
                    .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best_idx = idx;
            }
        }
        self.sett = self.point_at(best_idx);
        self.founded = true;
        // Entrances ring the sett; spoil heaps
        // beside them; latrines mark the boundary;
        // generations-old runs wear faint paths
        // from the sett to every latrine.
        let offsets = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (2, 1),
            (-2, -1),
            (1, -2),
        ];
        for &(dx, dy) in offsets
            .iter()
            .take(BADGER_ENTRANCES_START as usize)
        {
            let hole = self.clamp_interior(
                i32::from(self.sett.x) + dx,
                i32::from(self.sett.y) + dy,
            );
            if !self.entrances.contains(&hole) {
                self.entrances.push(hole);
            }
            if let Some(idx) = self.index(hole)
                && let Some(cell) = self.spoil.get_mut(idx)
            {
                *cell = 2;
            }
        }
        let radius = i32::try_from(
            (u32::from(self.width.min(self.height)) / 3).max(4),
        )
        .unwrap_or(6);
        let ring = [
            (radius, 0),
            (radius / 2, radius),
            (-radius / 2, radius),
            (-radius, 0),
            (-radius / 2, -radius),
            (radius / 2, -radius),
        ];
        for &(dx, dy) in &ring {
            let pit = self.clamp_interior(
                i32::from(self.sett.x) + dx,
                i32::from(self.sett.y) + dy,
            );
            if !self.latrines.contains(&pit) {
                self.latrines.push(pit);
            }
            self.wear_line(self.sett, pit, BADGER_PATH_MIN);
            if let Some(idx) = self.index(pit)
                && let Some(cell) = self.musk.get_mut(idx)
            {
                *cell = BADGER_MUSK_MAX;
            }
        }
        let (adults, yearlings, cubs) =
            badger_clan(self.seed, season);
        let mut roles = vec![BadgerRole::Boar, BadgerRole::Sow];
        roles.extend(
            std::iter::repeat_n(
                BadgerRole::Yearling,
                usize::from(yearlings),
            ),
        );
        roles.extend(
            std::iter::repeat_n(
                BadgerRole::Cub,
                usize::from(cubs),
            ),
        );
        let _ = adults;
        self.clan = roles
            .into_iter()
            .map(|role| Badger {
                role,
                pos: self.sett,
                target: self.sett,
                surfaced: false,
                graze_ticks: 0,
                picks: 0,
            })
            .collect();
    }

    /// Wear a straight-ish run between two cells
    /// up to at least `wear`.
    fn wear_line(&mut self, from: Point, to: Point, wear: u8) {
        let mut pos = from;
        for _ in 0..128 {
            if let Some(idx) = self.index(pos)
                && let Some(cell) = self.path.get_mut(idx)
            {
                *cell = (*cell).max(wear.min(9));
            }
            if pos == to {
                break;
            }
            if pos.x != to.x
                && (pos.y == to.y
                    || (pos.x + pos.y).is_multiple_of(2))
            {
                pos.x = if to.x > pos.x {
                    pos.x + 1
                } else {
                    pos.x - 1
                };
            } else if pos.y != to.y {
                pos.y = if to.y > pos.y {
                    pos.y + 1
                } else {
                    pos.y - 1
                };
            }
        }
    }

    fn refresh_musk(&mut self, point: Point, strength: u8) {
        for dy in -1..=1i32 {
            for dx in -1..=1i32 {
                let cell = self.clamp_interior(
                    i32::from(point.x) + dx,
                    i32::from(point.y) + dy,
                );
                if let Some(idx) = self.index(cell)
                    && let Some(musk) = self.musk.get_mut(idx)
                {
                    *musk = (*musk).max(strength);
                }
            }
        }
    }

    /// Pick a foraging target: worm-rich, not
    /// grazed down, dry, inside the territory.
    /// Cubs stay close to the sett.
    fn pick_target(
        &self,
        badger: &Badger,
        fields: BadgerFields<'_>,
    ) -> Point {
        let reach = if badger.role == BadgerRole::Cub {
            5
        } else {
            BADGER_TERRITORY_RADIUS
        };
        let mut best = self.sett;
        let mut best_score = i64::MIN;
        for sample in 0..24usize {
            let h = hash(
                self.seed
                    ^ u64::from(badger.picks).wrapping_mul(131)
                    ^ (sample as u64).wrapping_mul(17),
                usize::try_from(self.ticks / 8).unwrap_or(0)
                    + sample,
            );
            let dx = i32::try_from(h % 33).unwrap_or(16) - 16;
            let dy =
                i32::try_from((h >> 8) % 33).unwrap_or(16) - 16;
            let point = self.clamp_interior(
                i32::from(self.sett.x) + dx,
                i32::from(self.sett.y) + dy,
            );
            if manhattan(point, self.sett) > reach {
                continue;
            }
            let Some(idx) = self.index(point) else {
                continue;
            };
            let (depth, _flora, flame, _level, worm) =
                fields.at(idx);
            if depth > 0 || flame > 0 {
                continue;
            }
            let grazed =
                self.grazed.get(idx).copied().unwrap_or(0);
            let score = i64::from(worm) * 3
                - i64::from(grazed)
                - i64::from(manhattan(point, badger.pos)) * 2
                + i64::try_from(h % 13).unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One tick of the clan: found the sett,
    /// emerge at dusk, forage the night, file
    /// home at dawn, and advance the verbs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: clan, territory, verbs"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        front_intensity: u8,
        predators: &[Point],
        fields: BadgerFields<'_>,
    ) -> Vec<BadgerEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.path.len() != cells {
            self.path = vec![0; cells];
            self.musk = vec![0; cells];
            self.spoil = vec![0; cells];
            self.grazed = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        let _ = front_intensity;

        if !self.founded {
            self.found(season, fields);
            let (adults, yearlings, cubs) = self.clan_counts();
            events.push(BadgerEvent::Founded {
                adults: u8::try_from(adults).unwrap_or(2),
                yearlings: u8::try_from(yearlings).unwrap_or(0),
                cubs: u8::try_from(cubs).unwrap_or(0),
            });
        }

        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            match phase {
                SunPhase::Dusk => {
                    self.emerged_latched = false;
                    self.feast_latched = false;
                    self.tour_mask = 0;
                },
                SunPhase::Dawn => {
                    if self.emerged_latched {
                        self.nights_out =
                            self.nights_out.saturating_add(1);
                        events.push(BadgerEvent::Returned {
                            nights: self.nights_out,
                        });
                    }
                    self.tour_mask = 0;
                },
                SunPhase::Day | SunPhase::Night => {},
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        let day = self.ticks / 2_400;
        let comes_out = badger_comes_out(self.seed, day, season);
        self.feast = badger_feast(front)
            && matches!(phase, SunPhase::Dusk | SunPhase::Night);
        let active = comes_out
            && self.hide_ticks == 0
            && matches!(phase, SunPhase::Dusk | SunPhase::Night);
        let returning = phase == SunPhase::Dawn
            || (phase == SunPhase::Day
                && self.clan.iter().any(|b| b.surfaced));

        // Emergence: staggered at dusk, everyone
        // out by nightfall. Cubs play near the
        // sett at dusk and stay close all night.
        if active {
            let mut newly = 0u32;
            for (i, badger) in self.clan.iter_mut().enumerate() {
                let due = phase == SunPhase::Night
                    || self.phase_ticks
                        >= u32::try_from(i).unwrap_or(0)
                            * BADGER_EMERGE_STAGGER;
                if due && !badger.surfaced {
                    badger.surfaced = true;
                    badger.pos = self.sett;
                    badger.target = self.sett;
                    badger.graze_ticks = 0;
                    newly += 1;
                }
            }
            if newly > 0 && !self.emerged_latched {
                self.emerged_latched = true;
                self.emergences =
                    self.emergences.saturating_add(1);
                events.push(BadgerEvent::Emergence {
                    surfaced: newly,
                });
            }
            if self.feast && !self.feast_latched {
                self.feast_latched = true;
                self.feasts = self.feasts.saturating_add(1);
                let worms = u32::try_from(
                    fields
                        .worm
                        .iter()
                        .filter(|&&w| w >= 64)
                        .count(),
                )
                .unwrap_or(0);
                events.push(BadgerEvent::Feast { worms });
            }
        }

        // Alarm: a sprinting head, a closing fox
        // or owl, or flame at the sett bolts the
        // whole clan underground.
        let any_surfaced = self.clan.iter().any(|b| b.surfaced);
        let flame_near = self
            .index(self.sett)
            .map_or(0, |idx| fields.at(idx).2)
            > 0;
        let bolt = any_surfaced
            && (flame_near
                || (sprinting
                    && (manhattan(head, self.sett)
                        <= BADGER_ALARM_RADIUS
                        || self.clan.iter().any(|b| {
                            b.surfaced
                                && manhattan(head, b.pos)
                                    <= BADGER_ALARM_RADIUS
                        })))
                || predators.iter().any(|&predator| {
                    self.clan.iter().any(|b| {
                        b.surfaced
                            && manhattan(predator, b.pos)
                                <= BADGER_PREDATOR_RADIUS
                    })
                }));
        if bolt {
            for badger in &mut self.clan {
                badger.surfaced = false;
                badger.pos = self.sett;
            }
            self.hide_ticks = BADGER_HIDE_TICKS;
            self.watch_ticks = 0;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = BADGER_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(BadgerEvent::Alarm {
                    alarms: self.alarms,
                });
            }
        }

        // Clan movement: graze, step, wear paths.
        // Badgers amble — one cell every two
        // ticks — and the boar patrols the
        // latrine ring before he grazes.
        let sett = self.sett;
        let latrines = self.latrines.clone();
        for i in 0..self.clan.len() {
            if !self.clan[i].surfaced {
                continue;
            }
            if returning {
                self.clan[i].target = sett;
            } else if self.clan[i].graze_ticks > 0 {
                self.clan[i].graze_ticks -= 1;
                if self.feast {
                    self.clan[i].graze_ticks =
                        self.clan[i].graze_ticks.saturating_sub(1);
                }
                continue;
            } else if self.clan[i].pos == self.clan[i].target {
                // Arrived: graze the patch down,
                // then pick the next one. The boar
                // refreshes latrine musk on patrol.
                let pos = self.clan[i].pos;
                if let Some(idx) = self.index(pos) {
                    let worm = fields.at(idx).4;
                    let eaten = u64::from(worm / 32 + 1)
                        * if self.feast { 2 } else { 1 };
                    self.worms_eaten =
                        self.worms_eaten.saturating_add(eaten);
                    if let Some(cell) = self.grazed.get_mut(idx) {
                        *cell = cell.saturating_add(40).min(200);
                    }
                }
                if latrines.contains(&pos) {
                    self.refresh_musk(pos, BADGER_MUSK_MAX);
                }
                self.clan[i].graze_ticks = if self.feast {
                    12
                } else {
                    24
                };
                self.clan[i].picks =
                    self.clan[i].picks.saturating_add(1);
                let badger = self.clan[i];
                self.clan[i].target = if badger.role
                    == BadgerRole::Boar
                    && !latrines.is_empty()
                    && badger.picks
                        <= u32::try_from(latrines.len())
                            .unwrap_or(6)
                {
                    let pit = latrines[self.patrol_next
                        % latrines.len()];
                    self.patrol_next =
                        self.patrol_next.saturating_add(1);
                    pit
                } else {
                    self.pick_target(&badger, fields)
                };
                continue;
            }
            if self.ticks % 2 == 1 && !returning {
                continue;
            }
            let pos = self.clan[i].pos;
            let target = self.clan[i].target;
            let mut next = pos;
            if pos.x != target.x
                && (pos.y == target.y || self.ticks % 4 < 2)
            {
                next.x = if target.x > pos.x {
                    pos.x + 1
                } else {
                    pos.x - 1
                };
            } else if pos.y != target.y {
                next.y = if target.y > pos.y {
                    pos.y + 1
                } else {
                    pos.y - 1
                };
            }
            self.clan[i].pos = next;
            if let Some(idx) = self.index(next)
                && let Some(cell) = self.path.get_mut(idx)
            {
                *cell = cell.saturating_add(1).min(9);
            }
            if manhattan(next, sett) <= 2 {
                self.refresh_musk(next, 6);
            }
            if returning && next == sett {
                self.clan[i].surfaced = false;
            }
        }

        // Digging: a yearling works the sett at
        // dusk; a finished dig opens an entrance
        // and raises the spoil heaps.
        if active
            && phase == SunPhase::Dusk
            && u32::try_from(self.entrances.len()).unwrap_or(0)
                < BADGER_ENTRANCES_MAX
        {
            self.dig_progress =
                self.dig_progress.saturating_add(1);
            if self.dig_progress >= BADGER_DIG_TICKS {
                self.dig_progress = 0;
                self.digs = self.digs.saturating_add(1);
                let offsets = [
                    (2, 1),
                    (-2, -1),
                    (1, -2),
                    (-1, 2),
                    (3, 0),
                    (0, 3),
                ];
                for &(dx, dy) in &offsets {
                    let hole = self.clamp_interior(
                        i32::from(sett.x) + dx,
                        i32::from(sett.y) + dy,
                    );
                    if !self.entrances.contains(&hole) {
                        self.entrances.push(hole);
                        if let Some(idx) = self.index(hole)
                            && let Some(cell) =
                                self.spoil.get_mut(idx)
                        {
                            *cell =
                                cell.saturating_add(2).min(9);
                        }
                        break;
                    }
                }
                events.push(BadgerEvent::DigComplete {
                    entrances: u32::try_from(
                        self.entrances.len(),
                    )
                    .unwrap_or(0),
                });
            }
        }

        // Territory upkeep: musk fades unless
        // renewed, grazed pasture recovers, and
        // unwalked runs slowly grass over.
        if self.ticks.is_multiple_of(64) {
            for cell in &mut self.musk {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(32) {
            for cell in &mut self.grazed {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(512) {
            for cell in &mut self.path {
                // Deep wear grasses over; the old
                // runs themselves never quite vanish.
                if *cell > BADGER_PATH_MIN {
                    *cell -= 1;
                }
            }
        }

        self.surfaced = u32::try_from(
            self.clan.iter().filter(|b| b.surfaced).count(),
        )
        .unwrap_or(0);
        self.peak_surfaced = self.peak_surfaced.max(self.surfaced);
        let cubs_out = self.clan.iter().any(|b| {
            b.surfaced && b.role == BadgerRole::Cub
        });
        self.state = if !self.founded {
            BadgerState::Searching
        } else if self.hide_ticks > 0 {
            BadgerState::Hidden
        } else if returning && self.surfaced > 0 {
            BadgerState::Returning
        } else if !comes_out
            && matches!(phase, SunPhase::Dusk | SunPhase::Night)
        {
            BadgerState::Wintering
        } else if phase == SunPhase::Dusk && cubs_out {
            BadgerState::Playing
        } else if phase == SunPhase::Dusk && self.surfaced > 0 {
            BadgerState::Emerging
        } else if self.surfaced > 0 {
            BadgerState::Foraging
        } else {
            BadgerState::Underground
        };

        // Witness / play: quiet company in the
        // watch ring while the clan is out.
        let head_dist = manhattan(head, sett);
        let watching = !sprinting
            && self.surfaced > 0
            && (BADGER_WATCH_MIN..=BADGER_WATCH_MAX)
                .contains(&head_dist)
            && self.witness_cooldown == 0;
        if watching {
            self.watch_ticks = self.watch_ticks.saturating_add(1);
            if self.watch_ticks >= BADGER_WITNESS_TICKS {
                self.watch_ticks = 0;
                self.witness_cooldown = BADGER_WITNESS_COOLDOWN;
                if phase == SunPhase::Dusk && cubs_out {
                    self.plays = self.plays.saturating_add(1);
                    self.play_points = self
                        .play_points
                        .saturating_add(BADGER_PLAY_POINTS);
                    events.push(BadgerEvent::Play {
                        points: BADGER_PLAY_POINTS,
                        total: self.plays,
                    });
                } else {
                    self.witnesses =
                        self.witnesses.saturating_add(1);
                    self.witness_points = self
                        .witness_points
                        .saturating_add(BADGER_WITNESS_POINTS);
                    events.push(BadgerEvent::Witness {
                        points: BADGER_WITNESS_POINTS,
                        total: self.witnesses,
                    });
                }
            }
        } else if sprinting || self.surfaced == 0 {
            self.watch_ticks = 0;
        }

        // Path following: a worn-run streak under
        // the head, paid when the head leaves it.
        let moved = self.prev_head != Some(head);
        let wear = self.path_at(head);
        if wear >= BADGER_PATH_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= BADGER_PATH_FOLLOW_MIN {
                let points = badger_path_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                self.path_follows =
                    self.path_follows.saturating_add(1);
                self.path_points =
                    self.path_points.saturating_add(points);
                events.push(BadgerEvent::PathFollowed {
                    points,
                    cells: self.follow_cells,
                    total: self.path_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Latrine tour: every boundary pit visited
        // in one night completes the ring.
        if matches!(phase, SunPhase::Dusk | SunPhase::Night)
            && !self.latrines.is_empty()
        {
            for (i, pit) in self.latrines.iter().enumerate() {
                if manhattan(head, *pit) <= 1 {
                    self.tour_mask |= 1 << i;
                }
            }
            let full = (1u32 << self.latrines.len()) - 1;
            if self.tour_mask == full && full > 0 {
                self.tour_mask = 0;
                self.tours = self.tours.saturating_add(1);
                self.tour_points = self
                    .tour_points
                    .saturating_add(BADGER_TOUR_POINTS);
                events.push(BadgerEvent::LatrineTour {
                    points: BADGER_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Clan glyph at a cell: the badger itself,
    /// then sett, entrances, latrines, spoil,
    /// and the worn runs between them.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.badger_at(point).is_some() {
            return Some('⦿');
        }
        if self.is_sett(point) {
            return Some('⌂');
        }
        if self.is_entrance(point) {
            return Some('◉');
        }
        if self.is_latrine(point) {
            return Some('◎');
        }
        if self.spoil_at(point) >= 2 {
            return Some('▂');
        }
        match self.path_at(point) {
            7..=9 => Some('∴'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// and water glyphs (the clan and its home
    /// do; worn runs do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.badger_at(point).is_some()
            || self.is_sett(point)
            || self.is_entrance(point)
    }

    /// Glyph colour at a cell: striped grey for
    /// the clan, earth for the sett, tan for runs.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.badger_at(point).is_some() {
            return Some((235, 230, 220));
        }
        if self.is_sett(point) || self.is_entrance(point) {
            return Some((190, 150, 105));
        }
        if self.is_latrine(point) {
            return Some((170, 140, 90));
        }
        if self.path_at(point) >= BADGER_PATH_MIN {
            return Some((160, 135, 95));
        }
        None
    }

    /// Web/screenshot wash: sett earth and worn
    /// runs laid over the board. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if self.badger_at(point).is_some() {
            return Some(((235, 230, 220), 0.55));
        }
        if self.is_sett(point) || self.is_entrance(point) {
            return Some(((150, 110, 70), 0.45));
        }
        if self.is_latrine(point) {
            return Some(((140, 115, 70), 0.35));
        }
        let wear = self.path_at(point);
        if wear >= BADGER_PATH_MIN {
            return Some((
                (165, 140, 100),
                f32::from(wear).mul_add(0.02, 0.06),
            ));
        }
        let musk = self.musk_at(point);
        if musk >= 6 {
            return Some(((150, 130, 80), 0.08));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (adults, yearlings, cubs) = self.clan_counts();
        format!(
            "🦡 {} · clan {}A {}Y {}C out {} · sett ({},{}) holes {} latrines {}/{} · paths {} musk {} · dig {}/{} · worms {} · watch {}/{} run {} tour {:b} · nights {} digs {} alarms {} [<]",
            self.state.tag(),
            adults,
            yearlings,
            cubs,
            self.surfaced,
            self.sett.x,
            self.sett.y,
            self.entrances.len(),
            self.tour_mask.count_ones(),
            self.latrines.len(),
            self.path_cells(),
            self.musk_at(self.sett),
            self.dig_progress,
            BADGER_DIG_TICKS,
            self.worms_eaten,
            self.watch_ticks,
            BADGER_WITNESS_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.nights_out,
            self.digs,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.path_follows >= 1 {
            "Sett Keeper"
        } else if self.plays >= 1 {
            "Cub Watcher"
        } else if self.path_follows >= 2 {
            "Path Follower"
        } else if self.witnesses >= 2 {
            "Dusk Witness"
        } else if self.emergences >= 1 {
            "Territory Reader"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦡 Badger: {} night(s) out, {} emergence(s), {} feast(s), {} dig(s), {} alarm(s), {} worm(s) eaten, {} witnessing(s) +{} pts, {} cub-play +{} pts, {} run(s) followed +{} pts, {} latrine tour(s) +{} pts, peak {} out — {}",
            self.nights_out,
            self.emergences,
            self.feasts,
            self.digs,
            self.alarms,
            self.worms_eaten,
            self.witnesses,
            self.witness_points,
            self.plays,
            self.play_points,
            self.path_follows,
            self.path_points,
            self.tours,
            self.tour_points,
            self.peak_surfaced,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// badger fields if they are stale.
    pub fn ensure_badger(&mut self) {
        self.ensure_aurora();
        self.badger
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the badger marks (`<`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_badger_view(&mut self) -> bool {
        self.ensure_badger();
        let view = self.badger.toggle_view();
        self.emit_audio(AudioEvent::Badger {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Badger,
            if view {
                format!(
                    "Badger view on: the clan is {}, {} out, sett at ({}, {}) with {} entrances and {} latrines; watch quietly from the dusk ring, follow the worn runs, and tour the boundary in one night",
                    self.badger.state.name(),
                    self.badger.surfaced,
                    self.badger.sett.x,
                    self.badger.sett.y,
                    self.badger.entrances.len(),
                    self.badger.latrines.len(),
                )
            } else {
                "Badger view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Badger: clan marks {} (< toggles; watch the dusk emergence, follow worn runs, tour the latrine ring).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Badger tick (see `badger.rs`): the clan
    /// over the final water, flora, flame,
    /// terrain, and worms of the tick, after the
    /// aurora sky and before the Chronicle
    /// distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_badger(&mut self) {
        if self.state != GameState::Playing
            || !BadgerEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_badger();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        let mut predators: Vec<Point> = self
            .fox
            .population
            .iter()
            .map(|fox| fox.pos)
            .collect();
        predators.extend(
            self.owl.population.iter().map(|owl| owl.pos),
        );
        let depth = self.water.depth.clone();
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let worm = self.burrow.worm.clone();
        let fields = BadgerFields {
            depth: &depth,
            flora: &flora,
            flame: &flame,
            level: &level,
            worm: &worm,
        };
        let events = self.badger.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            fields,
        );
        for event in events {
            match event {
                BadgerEvent::Founded {
                    adults,
                    yearlings,
                    cubs,
                } => {
                    self.emit_audio(AudioEvent::Badger {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "A badger clan founded its sett on the bank: {adults} adults, {yearlings} yearlings, {cubs} cubs; latrines mark the boundary and worn runs lead home"
                        ),
                    );
                },
                BadgerEvent::Emergence { surfaced } => {
                    self.emit_audio(AudioEvent::Badger {
                        moment: 0,
                        detail: u8::try_from(surfaced.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦡 EMERGENCE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "The badgers are emerging at dusk: {surfaced} out so far; quiet company in the watch ring witnesses it"
                        ),
                    );
                },
                BadgerEvent::Feast { worms } => {
                    self.emit_audio(AudioEvent::Badger {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "Rain brought the worms up ({worms} rich patches): the whole clan is feasting tonight"
                        ),
                    );
                },
                BadgerEvent::DigComplete { entrances } => {
                    self.emit_audio(AudioEvent::Badger {
                        moment: 0,
                        detail: u8::try_from(entrances.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "A finished dig opened a new sett entrance: {entrances} holes now, spoil heaped beside them"
                        ),
                    );
                },
                BadgerEvent::Alarm { alarms } => {
                    self.emit_audio(AudioEvent::Badger {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦡 BOLTED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "The clan bolted underground ({alarms} alarm(s) this run); they will re-emerge when it is quiet"
                        ),
                    );
                },
                BadgerEvent::Witness { points, total } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Badger {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦡 WITNESSED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "Witnessed the emergence in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BadgerEvent::Play { points, total } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Badger {
                        moment: 1,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦡 CUBS +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "Kept quiet company while the cubs played: +{points} points ({total} time(s) this run)"
                        ),
                    );
                },
                BadgerEvent::PathFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Badger {
                        moment: 0,
                        detail: u8::try_from(
                            (cells / 2).min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦡 RUN FOLLOWED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "Followed a worn badger run: {cells} cells, +{points} points ({total} run(s) this run)"
                        ),
                    );
                },
                BadgerEvent::LatrineTour { points, total } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Badger {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦡 RING COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "Toured every latrine in one night: the boundary ring is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                BadgerEvent::Returned { nights } => {
                    self.emit_audio(AudioEvent::Badger {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Badger,
                        format!(
                            "The clan filed home at dawn: {nights} night(s) out this run"
                        ),
                    );
                },
            }
        }
    }
}
