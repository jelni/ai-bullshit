//! Bat Engine: the night finally has a voice.
//!
//! Playtest evidence (2026-12-30, headless
//! autopilot): the meadow's night is crowded on
//! the ground — badger clan, fox, rabbits — and
//! painted overhead by the aurora and fireflies,
//! but the air itself belongs to nobody but the
//! owl. Nothing streams out of a roost at dusk,
//! nothing hunts by sound, no sonar ring ever
//! washes over the snake, and the moths over the
//! pond are eaten by no one. "bat" as a colony,
//! echolocation, and a roost appeared in zero
//! source files.
//!
//! The Bat Engine gives the night air a colony:
//!
//! * **A roost is founded and kept.** On the
//!   first tick the colony picks the best hollow
//!   it can find — flora canopy, high ground, no
//!   water or flame — and marks drinking spots
//!   over the pond where bats swoop to drink on
//!   the wing. Generations-old flight lanes
//!   already connect roost to water.
//! * **The colony streams out at dusk.** Adults
//!   and juveniles emerge staggered, hawk the
//!   night air for moths (the insect field is
//!   read from flora, cricket song, and firefly
//!   glow, thickest over water), and stream home
//!   at dawn. Pups stay in the roost in summer
//!   and fledge one by one at dusk. Rain, storm,
//!   and gale ground the colony; clear and bloom
//!   nights are moth feasts. Winter is
//!   hibernation, broken by rare arousal nights.
//! * **Echolocation is a field.** Every flying
//!   bat pulses sonar; the expanding echo rings
//!   are painted on the board, fade unless
//!   renewed, and steer bats onto moth-rich
//!   cells. Standing quiet inside the rings lets
//!   the colony map the snake by sound.
//! * **Guano falls.** Under the roost a guano
//!   pile grows night by night — the colony's
//!   signature on the ground, and a garden the
//!   snake can read.
//! * **The verbs are watch, listen, follow,
//!   tour.** Quiet company in the watch ring
//!   witnesses the emergence; quiet company
//!   inside strong echo pays again; following a
//!   worn flight lane pays by span; visiting
//!   every drinking spot in one night completes
//!   the circuit and pays. Sprinting at the
//!   roost, an owl closing in, or flame at the
//!   hollow scatters everyone home.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same roost, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Drinking spots over the water.
pub const BAT_DRINK_SPOTS: u32 = 5;
/// Dusk ticks one pup fledging takes.
pub const BAT_FLEDGE_TICKS: u32 = 300;
/// Ticks between one bat emerging and the next.
pub const BAT_EMERGE_STAGGER: u32 = 8;
/// Sprinting head distance that scatters the colony.
pub const BAT_ALARM_RADIUS: u32 = 3;
/// Owl-at-the-roost distance that scatters.
pub const BAT_PREDATOR_RADIUS: u32 = 3;
/// Ticks the colony stays in after a scatter.
pub const BAT_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const BAT_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const BAT_WATCH_MIN: u32 = 4;
pub const BAT_WATCH_MAX: u32 = 9;
/// Quiet ticks one witnessing takes.
pub const BAT_WITNESS_TICKS: u32 = 45;
/// Points witnessing the emergence pays.
pub const BAT_WITNESS_POINTS: u32 = 8;
/// Strong-echo ticks being mapped by sonar takes.
pub const BAT_ECHO_TICKS: u32 = 30;
/// Points being echo-located pays.
pub const BAT_ECHO_POINTS: u32 = 10;
/// Echo strength that counts as inside the rings.
pub const BAT_ECHO_STRONG: u8 = 6;
/// Ticks until witnessing can be kept again.
pub const BAT_WITNESS_COOLDOWN: u32 = 600;
/// Lane wear that counts as a worn flight lane.
pub const BAT_LANE_MIN: u8 = 4;
/// Worn cells a followed lane must span to pay.
pub const BAT_LANE_FOLLOW_MIN: u32 = 8;
/// Points completing the drinking circuit pays.
pub const BAT_TOUR_POINTS: u32 = 12;
/// How far from the roost the colony hawks.
pub const BAT_TERRITORY_RADIUS: u32 = 20;
/// Ticks between one bat's sonar pulses.
pub const BAT_PULSE_EVERY: u64 = 12;

/// What the colony is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BatState {
    /// No roost founded yet.
    #[default]
    Searching,
    /// In the hollow; the roost is quiet.
    Roosting,
    /// Streaming out at dusk, one by one.
    Emerging,
    /// Out hawking moths in the night air.
    Hawking,
    /// Streaming home at dawn.
    Returning,
    /// Scattered home after an alarm.
    Scattered,
    /// Grounded by rain, storm, or gale.
    Grounded,
    /// A winter night slept through in torpor.
    Hibernating,
}

impl BatState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a hollow",
            Self::Roosting => "roosting",
            Self::Emerging => "streaming out",
            Self::Hawking => "hawking moths",
            Self::Returning => "streaming home",
            Self::Scattered => "scattered home",
            Self::Grounded => "grounded by weather",
            Self::Hibernating => "hibernating",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Roosting => "roosting",
            Self::Emerging => "emerging",
            Self::Hawking => "hawking",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Grounded => "grounded",
            Self::Hibernating => "hibernating",
        }
    }
}

/// A colony member's place in the roost.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BatRole {
    #[default]
    Adult,
    Juvenile,
    Pup,
}

impl BatRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Adult => "adult",
            Self::Juvenile => "juvenile",
            Self::Pup => "pup",
        }
    }
}

/// One bat: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bat {
    pub role: BatRole,
    pub pos: Point,
    pub target: Point,
    /// On the wing right now.
    pub flying: bool,
    /// Ticks left hawking the current patch.
    pub hawk_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for Bat {
    fn default() -> Self {
        Self {
            role: BatRole::Adult,
            pos: Point::default(),
            target: Point::default(),
            flying: false,
            hawk_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one bat tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct BatFields<'a> {
    /// Water depth per cell (moths over the pond).
    pub depth: &'a [u8],
    /// Flora density per cell (canopy and insects).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (a hollow up high).
    pub level: &'a [u8],
    /// Cricket song per cell (insects singing).
    pub song: &'a [u8],
    /// Firefly glow per cell (insects shining).
    pub glow: &'a [u8],
}

impl BatFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8) {
        (
            self.depth.get(idx).copied().unwrap_or(0),
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.song.get(idx).copied().unwrap_or(0),
            self.glow.get(idx).copied().unwrap_or(0),
        )
    }

    /// Insect density a cell offers the colony:
    /// canopy, singing and shining insects, and
    /// the moths that gather over open water.
    fn insects(&self, idx: usize) -> u32 {
        let (depth, flora, _flame, _level, song, glow) = self.at(idx);
        u32::from(flora) / 2
            + u32::from(song)
            + u32::from(glow) / 2
            + if depth > 0 { 48 } else { 0 }
    }
}

/// Whether the colony flies in this weather:
/// rain, storm, gale, and snowfall ground bats.
#[must_use]
pub const fn bat_flies(front: Front) -> bool {
    !matches!(
        front,
        Front::Rain | Front::Storm | Front::Gale | Front::Snowfall
    )
}

/// Whether tonight is a moth feast: clear and
/// bloom nights bring the moths up in clouds.
#[must_use]
pub const fn bat_feast(front: Front) -> bool {
    matches!(front, Front::Clear | Front::Bloom)
}

/// Whether the colony comes out tonight at all:
/// winter is hibernation, broken by a rare
/// arousal night, deterministically by seed
/// and day.
#[must_use]
pub const fn bat_comes_out(seed: u64, day: u64, season: Season) -> bool {
    match season {
        Season::Winter => hash(seed ^ day, 5).is_multiple_of(4),
        _ => true,
    }
}

/// Points for following a worn flight lane:
/// span, plus the deepest wear trusted, capped
/// so one long lane cannot outpay a level.
#[must_use]
pub const fn bat_lane_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Colony shape for a seed and season: a real
/// colony of adults, juveniles by seed, and
/// pups only in the maternity summer.
#[must_use]
pub const fn bat_colony(seed: u64, season: Season) -> (u8, u8, u8) {
    let adults = 6 + (hash(seed, 13) % 4) as u8;
    let juveniles = 2 + (hash(seed, 17) % 3) as u8;
    let pups = match season {
        Season::Summer => 2 + (hash(seed, 19) % 3) as u8,
        Season::Spring | Season::Autumn | Season::Winter => 0,
    };
    (adults, juveniles, pups)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the colony's
/// only dice: same hollow, same roost.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the bat engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatEvent {
    /// The colony founded its roost.
    Founded {
        adults: u8,
        juveniles: u8,
        pups: u8,
    },
    /// The colony streamed out at dusk.
    Emergence { flying: u32 },
    /// A clear night brought the moths up.
    Feast { moths: u32 },
    /// A pup fledged and joined the stream.
    Fledged { flying: u32 },
    /// The colony scattered home.
    Alarm { alarms: u32 },
    /// Quiet dusk company witnessed the stream.
    Witness { points: u32, total: u32 },
    /// Quiet company inside the sonar rings:
    /// the colony mapped the snake by sound.
    EchoLocated { points: u32, total: u32 },
    /// A worn flight lane followed and paid.
    LaneFollowed {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// Every drinking spot visited in one night.
    DrinkTour { points: u32, total: u32 },
    /// The colony streamed home at dawn.
    Returned { nights: u32 },
}

/// The colony's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/emergence/feast latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BatEngine {
    /// Bat marks visible (`>` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the roost has been founded.
    pub founded: bool,
    /// The roost hollow cell.
    pub roost: Point,
    /// Drinking spots over the water.
    pub drinks: Vec<Point>,
    /// The colony itself.
    pub colony: Vec<Bat>,
    /// Flight-lane wear 0..=9 per cell.
    pub lane: Vec<u8>,
    /// Sonar echo strength 0..=9 per cell.
    pub echo: Vec<u8>,
    /// Moth density 0..=255 per cell.
    pub moth: Vec<u8>,
    /// Guano depth per cell under the roost.
    pub guano: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The colony's state as of the last tick.
    pub state: BatState,
    /// Bats on the wing as of the last tick.
    pub flying: u32,
    /// Dusk progress toward the next fledging.
    pub fledge_progress: u32,
    /// Ticks the colony stays in after a scatter.
    pub hide_ticks: u32,
    /// Whether tonight is a moth feast.
    pub feast: bool,
    /// Echo strength on the head last tick.
    pub head_echo: u8,
    /// Quiet watch ticks kept in the dusk ring.
    pub watch_ticks: u32,
    /// Strong-echo ticks kept inside the rings.
    pub echo_ticks: u32,
    /// Worn cells spanned by the current lane
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Drinking spots visited tonight, as a bitmask.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub nights_out: u32,
    pub emergences: u32,
    pub feasts: u32,
    pub fledges: u32,
    pub alarms: u32,
    pub moths_eaten: u64,
    pub buzzes: u64,
    pub drinks_taken: u64,
    pub pulses: u64,
    pub witnesses: u32,
    pub witness_points: u32,
    pub echo_located: u32,
    pub echo_points: u32,
    pub lane_follows: u32,
    pub lane_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_flying: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    phase_ticks: u32,
    emerged_latched: bool,
    feast_latched: bool,
    witness_cooldown: u32,
    echo_cooldown: u32,
    alarm_cooldown: u32,
}

impl Default for BatEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            roost: Point::default(),
            drinks: Vec::new(),
            colony: Vec::new(),
            lane: Vec::new(),
            echo: Vec::new(),
            moth: Vec::new(),
            guano: Vec::new(),
            generated: false,
            head: Point::default(),
            state: BatState::Searching,
            flying: 0,
            fledge_progress: 0,
            hide_ticks: 0,
            feast: false,
            head_echo: 0,
            watch_ticks: 0,
            echo_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            nights_out: 0,
            emergences: 0,
            feasts: 0,
            fledges: 0,
            alarms: 0,
            moths_eaten: 0,
            buzzes: 0,
            drinks_taken: 0,
            pulses: 0,
            witnesses: 0,
            witness_points: 0,
            echo_located: 0,
            echo_points: 0,
            lane_follows: 0,
            lane_points: 0,
            tours: 0,
            tour_points: 0,
            peak_flying: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            phase_ticks: 0,
            emerged_latched: false,
            feast_latched: false,
            witness_cooldown: 0,
            echo_cooldown: 0,
            alarm_cooldown: 0,
        }
    }
}

impl BatEngine {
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
            && self.lane.len() == self.cells()
            && !self.lane.is_empty()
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
        self.lane = vec![0; cells];
        self.echo = vec![0; cells];
        self.moth = vec![0; cells];
        self.guano = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.lane.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn lane_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.lane.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn echo_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.echo.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn moth_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.moth.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn guano_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.guano.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_roost(&self, point: Point) -> bool {
        self.founded
            && point.x == self.roost.x
            && point.y == self.roost.y
    }

    #[must_use]
    pub fn is_drink(&self, point: Point) -> bool {
        self.drinks.contains(&point)
    }

    /// The flying bat on a cell, if any.
    #[must_use]
    pub fn bat_at(&self, point: Point) -> Option<BatRole> {
        self.colony
            .iter()
            .find(|bat| bat.flying && bat.pos == point)
            .map(|bat| bat.role)
    }

    /// Adults / juveniles / pups in the colony.
    #[must_use]
    pub fn colony_counts(&self) -> (u32, u32, u32) {
        let mut counts = (0, 0, 0);
        for bat in &self.colony {
            match bat.role {
                BatRole::Adult => counts.0 += 1,
                BatRole::Juvenile => counts.1 += 1,
                BatRole::Pup => counts.2 += 1,
            }
        }
        counts
    }

    /// Worn flight-lane cells across the board.
    #[must_use]
    pub fn lane_cells(&self) -> u32 {
        u32::try_from(
            self.lane
                .iter()
                .filter(|&&wear| wear >= BAT_LANE_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells currently ringing with strong echo.
    #[must_use]
    pub fn echo_cells(&self) -> u32 {
        u32::try_from(
            self.echo
                .iter()
                .filter(|&&echo| echo >= BAT_ECHO_STRONG)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage lane wear directly (tests, staged
    /// playtests, screenshot).
    pub fn set_lane(&mut self, point: Point, wear: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.lane.get_mut(idx)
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

    /// Found the roost in the best hollow: flora
    /// canopy, high ground, room to stream out,
    /// and no water or flame. Drinking spots go
    /// on the best water, flight lanes already
    /// worn between them, and the moth field is
    /// seeded from the insect fields. Best-site
    /// fallback keeps any board habitable.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: hollow, drinks, lanes, moths, colony"
    )]
    fn found(&mut self, season: Season, fields: BatFields<'_>) {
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
            let (depth, flora, flame, level, _song, _glow) =
                fields.at(idx);
            let canopy = if flora >= 80 { 40 } else { 0 };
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
                + i64::from(level) * 6
                + canopy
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
        self.roost = self.point_at(best_idx);
        self.founded = true;
        // Moth field from the insect fields.
        for idx in 0..cells.min(self.moth.len()) {
            let insects = fields.insects(idx);
            self.moth[idx] =
                u8::try_from(insects.min(255)).unwrap_or(255);
        }
        // Drinking spots: the best moth-rich water
        // cells, spread apart; a ring around the
        // roost on a board with no pond.
        let mut ranked: Vec<(i64, Point)> = Vec::new();
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            let (depth, _flora, flame, _level, _song, _glow) =
                fields.at(idx);
            if depth == 0 || flame > 0 {
                continue;
            }
            let score = i64::from(fields.insects(idx))
                - i64::from(manhattan(point, self.roost)) * 2
                + i64::try_from(hash(self.seed, idx) % 23)
                    .unwrap_or(0);
            ranked.push((score, point));
        }
        ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        for &(_score, point) in &ranked {
            if self.drinks.len() >= BAT_DRINK_SPOTS as usize {
                break;
            }
            if self
                .drinks
                .iter()
                .all(|&spot| manhattan(spot, point) >= 4)
            {
                self.drinks.push(point);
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
        ];
        for &(dx, dy) in &ring {
            if self.drinks.len() >= BAT_DRINK_SPOTS as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.roost.x) + dx,
                i32::from(self.roost.y) + dy,
            );
            if !self.drinks.contains(&spot) {
                self.drinks.push(spot);
            }
        }
        // Generations-old lanes wear faintly from
        // the roost to every drinking spot, and a
        // first guano dusting lies under the hollow.
        let drinks = self.drinks.clone();
        for spot in drinks {
            self.wear_line(self.roost, spot, BAT_LANE_MIN);
        }
        if let Some(idx) = self.index(self.roost)
            && let Some(cell) = self.guano.get_mut(idx)
        {
            *cell = 2;
        }
        let (adults, juveniles, pups) = bat_colony(self.seed, season);
        let mut roles = Vec::new();
        roles.extend(std::iter::repeat_n(
            BatRole::Adult,
            usize::from(adults),
        ));
        roles.extend(std::iter::repeat_n(
            BatRole::Juvenile,
            usize::from(juveniles),
        ));
        roles.extend(std::iter::repeat_n(
            BatRole::Pup,
            usize::from(pups),
        ));
        self.colony = roles
            .into_iter()
            .map(|role| Bat {
                role,
                pos: self.roost,
                target: self.roost,
                flying: false,
                hawk_ticks: 0,
                picks: 0,
            })
            .collect();
    }

    /// Wear a straight-ish lane between two cells
    /// up to at least `wear`.
    fn wear_line(&mut self, from: Point, to: Point, wear: u8) {
        let mut pos = from;
        for _ in 0..256 {
            if let Some(idx) = self.index(pos)
                && let Some(cell) = self.lane.get_mut(idx)
            {
                *cell = (*cell).max(wear.min(9));
            }
            if pos == to {
                break;
            }
            if pos.x != to.x
                && (pos.y == to.y || (pos.x + pos.y).is_multiple_of(2))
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

    /// Paint one sonar pulse: a diamond ring of
    /// strong echo at radius 2, weaker inside.
    fn pulse(&mut self, center: Point) {
        self.pulses = self.pulses.saturating_add(1);
        for dy in -2..=2i32 {
            for dx in -2..=2i32 {
                let dist = dx.unsigned_abs() + dy.unsigned_abs();
                if dist > 2 {
                    continue;
                }
                let strength = match dist {
                    2 => 9,
                    1 => 7,
                    _ => 5,
                };
                let cell = self.clamp_interior(
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                if let Some(idx) = self.index(cell)
                    && let Some(echo) = self.echo.get_mut(idx)
                {
                    *echo = (*echo).max(strength);
                }
            }
        }
    }

    /// Pick a hawking target: moth-rich, inside
    /// the territory, no flame. Every third pick
    /// is a drinking swoop instead. Juveniles
    /// stay closer to the roost.
    fn pick_target(&self, bat: &Bat, fields: BatFields<'_>) -> Point {
        if bat.picks.is_multiple_of(3) && !self.drinks.is_empty() {
            let idx = usize::try_from(bat.picks / 3).unwrap_or(0)
                % self.drinks.len();
            return self.drinks[idx];
        }
        let reach = if bat.role == BatRole::Juvenile {
            12
        } else {
            BAT_TERRITORY_RADIUS
        };
        let mut best = self.roost;
        let mut best_score = i64::MIN;
        for sample in 0..24usize {
            let h = hash(
                self.seed
                    ^ u64::from(bat.picks).wrapping_mul(131)
                    ^ (sample as u64).wrapping_mul(17),
                usize::try_from(self.ticks / 8).unwrap_or(0) + sample,
            );
            let dx = i32::try_from(h % 41).unwrap_or(20) - 20;
            let dy = i32::try_from((h >> 8) % 41).unwrap_or(20) - 20;
            let point = self.clamp_interior(
                i32::from(self.roost.x) + dx,
                i32::from(self.roost.y) + dy,
            );
            if manhattan(point, self.roost) > reach {
                continue;
            }
            let Some(idx) = self.index(point) else {
                continue;
            };
            let (_depth, _flora, flame, _level, _song, _glow) =
                fields.at(idx);
            if flame > 0 {
                continue;
            }
            let moth = self.moth.get(idx).copied().unwrap_or(0);
            let score = i64::from(moth) * 3
                + i64::from(fields.insects(idx))
                - i64::from(manhattan(point, bat.pos)) * 2
                + i64::try_from(h % 13).unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One tick of the colony: found the roost,
    /// stream out at dusk, hawk and pulse sonar
    /// through the night, stream home at dawn,
    /// and advance the verbs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: colony, sonar, verbs"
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
        fields: BatFields<'_>,
    ) -> Vec<BatEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.lane.len() != cells {
            self.lane = vec![0; cells];
            self.echo = vec![0; cells];
            self.moth = vec![0; cells];
            self.guano = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.witness_cooldown = self.witness_cooldown.saturating_sub(1);
        self.echo_cooldown = self.echo_cooldown.saturating_sub(1);
        self.alarm_cooldown = self.alarm_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        let _ = front_intensity;

        if !self.founded {
            self.found(season, fields);
            let (adults, juveniles, pups) = self.colony_counts();
            events.push(BatEvent::Founded {
                adults: u8::try_from(adults).unwrap_or(6),
                juveniles: u8::try_from(juveniles).unwrap_or(0),
                pups: u8::try_from(pups).unwrap_or(0),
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
                    self.tour_done = false;
                },
                SunPhase::Dawn => {
                    if self.emerged_latched {
                        self.nights_out =
                            self.nights_out.saturating_add(1);
                        events.push(BatEvent::Returned {
                            nights: self.nights_out,
                        });
                        // A night out leaves its mark
                        // under the hollow.
                        let roost = self.roost;
                        if let Some(idx) = self.index(roost)
                            && let Some(cell) = self.guano.get_mut(idx)
                        {
                            *cell = cell.saturating_add(1).min(9);
                        }
                    }
                    self.tour_mask = 0;
                },
                SunPhase::Day | SunPhase::Night => {},
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        let day = self.ticks / 2_400;
        let comes_out = bat_comes_out(self.seed, day, season);
        let flies = bat_flies(front);
        self.feast = bat_feast(front)
            && matches!(phase, SunPhase::Dusk | SunPhase::Night);
        let active = comes_out
            && flies
            && self.hide_ticks == 0
            && matches!(phase, SunPhase::Dusk | SunPhase::Night);
        let returning = phase == SunPhase::Dawn
            || (phase == SunPhase::Day
                && self.colony.iter().any(|b| b.flying))
            || (!flies && self.colony.iter().any(|b| b.flying));

        // Emergence: staggered at dusk, everyone
        // who can fly out by nightfall. Pups stay
        // in the hollow until they fledge.
        if active {
            let mut newly = 0u32;
            for (i, bat) in self.colony.iter_mut().enumerate() {
                if bat.role == BatRole::Pup {
                    continue;
                }
                let due = phase == SunPhase::Night
                    || self.phase_ticks
                        >= u32::try_from(i).unwrap_or(0)
                            * BAT_EMERGE_STAGGER;
                if due && !bat.flying {
                    bat.flying = true;
                    bat.pos = self.roost;
                    bat.target = self.roost;
                    bat.hawk_ticks = 0;
                    newly += 1;
                }
            }
            if newly > 0 && !self.emerged_latched {
                self.emerged_latched = true;
                self.emergences = self.emergences.saturating_add(1);
                events.push(BatEvent::Emergence { flying: newly });
            }
            if self.feast && !self.feast_latched {
                self.feast_latched = true;
                self.feasts = self.feasts.saturating_add(1);
                let moths = u32::try_from(
                    self.moth.iter().filter(|&&m| m >= 128).count(),
                )
                .unwrap_or(0);
                events.push(BatEvent::Feast { moths });
            }
        }

        // Alarm: a sprinting head at the hollow,
        // a closing owl, or flame at the roost
        // scatters the whole colony home.
        let any_flying = self.colony.iter().any(|b| b.flying);
        let flame_near = self
            .index(self.roost)
            .map_or(0, |idx| fields.at(idx).2)
            > 0;
        let scatter = any_flying
            && (flame_near
                || (sprinting
                    && manhattan(head, self.roost) <= BAT_ALARM_RADIUS)
                || predators.iter().any(|&predator| {
                    // Bats evade owls on the wing; an
                    // owl waiting at the hollow is
                    // what scatters the stream.
                    manhattan(predator, self.roost)
                        <= BAT_PREDATOR_RADIUS
                }));
        if scatter {
            for bat in &mut self.colony {
                bat.flying = false;
                bat.pos = self.roost;
            }
            self.hide_ticks = BAT_HIDE_TICKS;
            self.watch_ticks = 0;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = BAT_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(BatEvent::Alarm {
                    alarms: self.alarms,
                });
            }
        }

        // Colony flight: bats are fast — a cell a
        // tick, swooping — hawking moths down,
        // drinking on the wing, wearing lanes,
        // and pulsing sonar as they go.
        let roost = self.roost;
        let drinks = self.drinks.clone();
        for i in 0..self.colony.len() {
            if !self.colony[i].flying {
                continue;
            }
            // Sonar: staggered pulses, so the rings
            // roll across the board instead of
            // blinking in unison.
            if (self.ticks + i as u64).is_multiple_of(BAT_PULSE_EVERY)
            {
                let pos = self.colony[i].pos;
                self.pulse(pos);
            }
            if returning {
                self.colony[i].target = roost;
            } else if self.colony[i].hawk_ticks > 0 {
                self.colony[i].hawk_ticks -= 1;
                if self.feast {
                    self.colony[i].hawk_ticks =
                        self.colony[i].hawk_ticks.saturating_sub(1);
                }
                continue;
            } else if self.colony[i].pos == self.colony[i].target {
                // Arrived: hawk the patch down (a
                // feeding buzz when moths are thick),
                // or drink if this is a drinking spot.
                let pos = self.colony[i].pos;
                if drinks.contains(&pos) {
                    self.drinks_taken =
                        self.drinks_taken.saturating_add(1);
                }
                if let Some(idx) = self.index(pos) {
                    let moth = self.moth.get(idx).copied().unwrap_or(0);
                    if moth >= 96 {
                        self.buzzes = self.buzzes.saturating_add(1);
                    }
                    let eaten = u64::from(moth / 48 + 1)
                        * if self.feast { 2 } else { 1 };
                    self.moths_eaten =
                        self.moths_eaten.saturating_add(eaten);
                    if let Some(cell) = self.moth.get_mut(idx) {
                        *cell = cell.saturating_sub(48);
                    }
                }
                self.colony[i].hawk_ticks = if self.feast { 6 } else { 12 };
                self.colony[i].picks =
                    self.colony[i].picks.saturating_add(1);
                let bat = self.colony[i];
                self.colony[i].target = self.pick_target(&bat, fields);
                continue;
            }
            let pos = self.colony[i].pos;
            let target = self.colony[i].target;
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
            self.colony[i].pos = next;
            if let Some(idx) = self.index(next)
                && let Some(cell) = self.lane.get_mut(idx)
                && (*cell > 0 || self.ticks.is_multiple_of(4))
            {
                *cell = cell.saturating_add(1).min(9);
            }
            if returning && next == roost {
                self.colony[i].flying = false;
            }
        }

        // Fledging: at dusk the nursery works —
        // a finished stretch sends a pup (or a
        // juvenile) into the stream for good.
        if active && phase == SunPhase::Dusk {
            let (_, juveniles, pups) = self.colony_counts();
            if pups > 0 || juveniles > 0 {
                self.fledge_progress =
                    self.fledge_progress.saturating_add(1);
                if self.fledge_progress >= BAT_FLEDGE_TICKS {
                    self.fledge_progress = 0;
                    self.fledges = self.fledges.saturating_add(1);
                    let from = if pups > 0 {
                        BatRole::Pup
                    } else {
                        BatRole::Juvenile
                    };
                    for bat in &mut self.colony {
                        if bat.role == from {
                            bat.role = match from {
                                BatRole::Pup => BatRole::Juvenile,
                                _ => BatRole::Adult,
                            };
                            break;
                        }
                    }
                    let flying = u32::try_from(
                        self.colony.iter().filter(|b| b.flying).count(),
                    )
                    .unwrap_or(0);
                    events.push(BatEvent::Fledged { flying });
                }
            }
        }

        // Field upkeep: echo rings fade fast, the
        // moth field regrows toward the insect
        // fields, and unworn lanes slowly grass
        // over — the old lanes never quite vanish.
        if self.ticks.is_multiple_of(4) {
            for cell in &mut self.echo {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(64) {
            for idx in 0..self.moth.len() {
                let target =
                    u8::try_from(fields.insects(idx).min(255))
                        .unwrap_or(255);
                if let Some(cell) = self.moth.get_mut(idx)
                    && *cell < target
                {
                    *cell = (*cell + 8).min(target);
                }
            }
        }
        if self.ticks.is_multiple_of(512) {
            for cell in &mut self.lane {
                if *cell > BAT_LANE_MIN {
                    *cell -= 1;
                }
            }
        }

        self.flying = u32::try_from(
            self.colony.iter().filter(|b| b.flying).count(),
        )
        .unwrap_or(0);
        self.peak_flying = self.peak_flying.max(self.flying);
        self.head_echo = self.echo_at(head);
        self.state = if !self.founded {
            BatState::Searching
        } else if self.hide_ticks > 0 {
            BatState::Scattered
        } else if returning && self.flying > 0 {
            BatState::Returning
        } else if !comes_out
            && matches!(phase, SunPhase::Dusk | SunPhase::Night)
        {
            BatState::Hibernating
        } else if !flies
            && matches!(phase, SunPhase::Dusk | SunPhase::Night)
        {
            BatState::Grounded
        } else if phase == SunPhase::Dusk && self.flying > 0 {
            BatState::Emerging
        } else if self.flying > 0 {
            BatState::Hawking
        } else {
            BatState::Roosting
        };

        // Witness: quiet company in the watch ring
        // while the colony streams out.
        let head_dist = manhattan(head, roost);
        let watching = !sprinting
            && self.flying > 0
            && (BAT_WATCH_MIN..=BAT_WATCH_MAX).contains(&head_dist)
            && self.witness_cooldown == 0;
        if watching {
            self.watch_ticks = self.watch_ticks.saturating_add(1);
            if self.watch_ticks >= BAT_WITNESS_TICKS {
                self.watch_ticks = 0;
                self.witness_cooldown = BAT_WITNESS_COOLDOWN;
                self.witnesses = self.witnesses.saturating_add(1);
                self.witness_points = self
                    .witness_points
                    .saturating_add(BAT_WITNESS_POINTS);
                events.push(BatEvent::Witness {
                    points: BAT_WITNESS_POINTS,
                    total: self.witnesses,
                });
            }
        } else if sprinting || self.flying == 0 {
            self.watch_ticks = 0;
        }

        // Echo-located: quiet company inside the
        // strong sonar rings while the colony
        // maps the snake by sound.
        let in_echo = !sprinting
            && self.flying > 0
            && self.head_echo >= BAT_ECHO_STRONG
            && self.echo_cooldown == 0;
        if in_echo {
            self.echo_ticks = self.echo_ticks.saturating_add(1);
            if self.echo_ticks >= BAT_ECHO_TICKS {
                self.echo_ticks = 0;
                self.echo_cooldown = BAT_WITNESS_COOLDOWN;
                self.echo_located =
                    self.echo_located.saturating_add(1);
                self.echo_points =
                    self.echo_points.saturating_add(BAT_ECHO_POINTS);
                events.push(BatEvent::EchoLocated {
                    points: BAT_ECHO_POINTS,
                    total: self.echo_located,
                });
            }
        } else if sprinting || self.flying == 0 {
            self.echo_ticks = 0;
        }

        // Lane following: a worn-lane streak under
        // the head, paid when the head leaves it.
        let moved = self.prev_head != Some(head);
        let wear = self.lane_at(head);
        if wear >= BAT_LANE_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= BAT_LANE_FOLLOW_MIN {
                let points =
                    bat_lane_points(self.follow_cells, self.follow_peak);
                self.lane_follows =
                    self.lane_follows.saturating_add(1);
                self.lane_points =
                    self.lane_points.saturating_add(points);
                events.push(BatEvent::LaneFollowed {
                    points,
                    cells: self.follow_cells,
                    total: self.lane_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Drinking circuit: every spot visited in
        // one night completes the tour.
        if matches!(phase, SunPhase::Dusk | SunPhase::Night)
            && !self.drinks.is_empty()
            && !self.tour_done
        {
            for (i, spot) in self.drinks.iter().enumerate() {
                if manhattan(head, *spot) <= 1 {
                    self.tour_mask |= 1 << i;
                }
            }
            let full = (1u32 << self.drinks.len()) - 1;
            if self.tour_mask == full && full > 0 {
                self.tour_mask = 0;
                self.tour_done = true;
                self.tours = self.tours.saturating_add(1);
                self.tour_points =
                    self.tour_points.saturating_add(BAT_TOUR_POINTS);
                events.push(BatEvent::DrinkTour {
                    points: BAT_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Colony glyph at a cell: the bat itself,
    /// then roost, drinking spots, echo rings,
    /// guano, and the worn lanes between them.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.bat_at(point).is_some() {
            return Some('≋');
        }
        if self.is_roost(point) {
            return Some('♣');
        }
        if self.is_drink(point) {
            return Some('◎');
        }
        if self.echo_at(point) >= 7 {
            return Some('○');
        }
        if self.guano_at(point) >= 3 {
            return Some('▂');
        }
        match self.lane_at(point) {
            7..=9 => Some('∴'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// and water glyphs (the colony and its
    /// roost do; lanes and rings do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.bat_at(point).is_some() || self.is_roost(point)
    }

    /// Glyph colour at a cell: dusk violet for
    /// the colony, canopy green for the roost,
    /// pale cyan for sonar, tan for lanes.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.bat_at(point).is_some() {
            return Some((200, 170, 255));
        }
        if self.is_roost(point) {
            return Some((120, 190, 110));
        }
        if self.is_drink(point) {
            return Some((140, 200, 230));
        }
        if self.echo_at(point) >= 7 {
            return Some((170, 230, 255));
        }
        if self.lane_at(point) >= BAT_LANE_MIN {
            return Some((165, 150, 190));
        }
        None
    }

    /// Web/screenshot wash: sonar rings and
    /// flight lanes laid over the board. Same
    /// model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.bat_at(point).is_some() {
            return Some(((200, 170, 255), 0.55));
        }
        if self.is_roost(point) {
            return Some(((90, 150, 80), 0.45));
        }
        if self.is_drink(point) {
            return Some(((110, 180, 220), 0.35));
        }
        let echo = self.echo_at(point);
        if echo >= BAT_ECHO_STRONG {
            return Some((
                (170, 230, 255),
                f32::from(echo).mul_add(0.02, 0.05),
            ));
        }
        let wear = self.lane_at(point);
        if wear >= BAT_LANE_MIN {
            return Some((
                (150, 135, 185),
                f32::from(wear).mul_add(0.015, 0.05),
            ));
        }
        let guano = self.guano_at(point);
        if guano >= 3 {
            return Some(((150, 130, 80), 0.12));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (adults, juveniles, pups) = self.colony_counts();
        format!(
            "🦇 {} · colony {}A {}J {}P flying {} · roost ({},{}) drinks {}/{} · lanes {} echo {} head-echo {} guano {} · fledge {}/{} · moths {} buzz {} sips {} pulses {} · watch {}/{} sonar {}/{} lane {} tour {:b} · nights {} fledges {} alarms {} [>]",
            self.state.tag(),
            adults,
            juveniles,
            pups,
            self.flying,
            self.roost.x,
            self.roost.y,
            self.tour_mask.count_ones(),
            self.drinks.len(),
            self.lane_cells(),
            self.echo_cells(),
            self.head_echo,
            self.guano_at(self.roost),
            self.fledge_progress,
            BAT_FLEDGE_TICKS,
            self.moths_eaten,
            self.buzzes,
            self.drinks_taken,
            self.pulses,
            self.watch_ticks,
            BAT_WITNESS_TICKS,
            self.echo_ticks,
            BAT_ECHO_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.nights_out,
            self.fledges,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.echo_located >= 1 {
            "Sonar Cartographer"
        } else if self.echo_located >= 1 {
            "Echo Located"
        } else if self.lane_follows >= 2 {
            "Lane Follower"
        } else if self.witnesses >= 2 {
            "Dusk Witness"
        } else if self.emergences >= 1 {
            "Roost Watcher"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦇 Bat: {} night(s) out, {} emergence(s), {} feast(s), {} fledge(s), {} alarm(s), {} moth(s) eaten, {} buzz(es), {} sip(s), {} pulse(s), {} witnessing(s) +{} pts, {} echo-location(s) +{} pts, {} lane(s) followed +{} pts, {} drinking tour(s) +{} pts, peak {} flying — {}",
            self.nights_out,
            self.emergences,
            self.feasts,
            self.fledges,
            self.alarms,
            self.moths_eaten,
            self.buzzes,
            self.drinks_taken,
            self.pulses,
            self.witnesses,
            self.witness_points,
            self.echo_located,
            self.echo_points,
            self.lane_follows,
            self.lane_points,
            self.tours,
            self.tour_points,
            self.peak_flying,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// bat fields if they are stale.
    pub fn ensure_bat(&mut self) {
        self.ensure_badger();
        self.bat.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the bat marks (`>`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_bat_view(&mut self) -> bool {
        self.ensure_bat();
        let view = self.bat.toggle_view();
        self.emit_audio(AudioEvent::Bat {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Bat,
            if view {
                format!(
                    "Bat view on: the colony is {}, {} flying, roost at ({}, {}) with {} drinking spots; watch the dusk stream quietly, stand inside the sonar rings, follow the flight lanes, and tour the drinking spots in one night",
                    self.bat.state.name(),
                    self.bat.flying,
                    self.bat.roost.x,
                    self.bat.roost.y,
                    self.bat.drinks.len(),
                )
            } else {
                "Bat view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Bat: colony marks {} (> toggles; watch the dusk stream, stand in the sonar, tour the drinking spots).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Bat tick (see `bat.rs`): the colony over
    /// the final water, flora, flame, terrain,
    /// cricket song, and firefly glow of the
    /// tick, after the badger clan and before
    /// the Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_bat(&mut self) {
        if self.state != GameState::Playing
            || !BatEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_bat();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        let predators: Vec<Point> = self
            .owl
            .population
            .iter()
            .map(|owl| owl.pos)
            .collect();
        let depth = self.water.depth.clone();
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let song = self.cricket.song.clone();
        let glow = self.firefly.glow.clone();
        let fields = BatFields {
            depth: &depth,
            flora: &flora,
            flame: &flame,
            level: &level,
            song: &song,
            glow: &glow,
        };
        let events = self.bat.on_tick(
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
                BatEvent::Founded {
                    adults,
                    juveniles,
                    pups,
                } => {
                    self.emit_audio(AudioEvent::Bat {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "A bat colony founded its roost in the hollow: {adults} adults, {juveniles} juveniles, {pups} pups; flight lanes already lead to the drinking spots"
                        ),
                    );
                },
                BatEvent::Emergence { flying } => {
                    self.emit_audio(AudioEvent::Bat {
                        moment: 0,
                        detail: u8::try_from(flying.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦇 EMERGENCE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "The bats are streaming out at dusk: {flying} on the wing so far; quiet company in the watch ring witnesses it"
                        ),
                    );
                },
                BatEvent::Feast { moths } => {
                    self.emit_audio(AudioEvent::Bat {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "A clear night brought the moths up ({moths} thick patches): the whole colony is feasting tonight"
                        ),
                    );
                },
                BatEvent::Fledged { flying } => {
                    self.emit_audio(AudioEvent::Bat {
                        moment: 0,
                        detail: u8::try_from(flying.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "A young bat fledged and joined the stream: {flying} on the wing now"
                        ),
                    );
                },
                BatEvent::Alarm { alarms } => {
                    self.emit_audio(AudioEvent::Bat {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦇 SCATTERED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "The colony scattered home ({alarms} alarm(s) this run); they will stream out again when it is quiet"
                        ),
                    );
                },
                BatEvent::Witness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bat {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦇 WITNESSED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "Witnessed the dusk stream in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BatEvent::EchoLocated { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bat {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦇 ECHO-LOCATED +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "The colony mapped you by sonar: +{points} points ({total} echo-location(s) this run)"
                        ),
                    );
                },
                BatEvent::LaneFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bat {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦇 LANE FOLLOWED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "Followed a worn flight lane: {cells} cells, +{points} points ({total} lane(s) this run)"
                        ),
                    );
                },
                BatEvent::DrinkTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Bat {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦇 CIRCUIT COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "Toured every drinking spot in one night: the circuit is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                BatEvent::Returned { nights } => {
                    self.emit_audio(AudioEvent::Bat {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Bat,
                        format!(
                            "The colony streamed home at dawn: {nights} night(s) out this run"
                        ),
                    );
                },
            }
        }
    }
}
