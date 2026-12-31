//! Otter Engine: the pond finally has a mammal.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the pond is alive — water covers
//! a good share of the board, the beaver is
//! building, frogs hide in the shallows, the
//! tide floods — but nothing fishes the pond,
//! plays in it, or slides its banks. The night
//! air just got bats; the water still belongs
//! to nobody with fur. "otter" appeared in zero
//! engine files.
//!
//! The Otter Engine gives the water a family:
//!
//! * **A holt is founded and kept.** On the
//!   first tick the family picks the best bank
//!   cell it can find — dry ground at the
//!   water's edge under flora cover, no flame —
//!   marks fishing holes over the deep water,
//!   and wears a mud slide down the bank slope
//!   into the pond. Generations-old swim lanes
//!   already connect holt to fishing holes.
//! * **The family romps at dawn and dusk.**
//!   Adults and yearlings pour out staggered,
//!   swim the lanes, dive at the fishing holes
//!   (the fish field is read from water depth
//!   and current, flora cover, and frog
//!   presence), haul out on the bank to eat
//!   what they catch, and amble home to rest
//!   through midday and night. In summer the
//!   pups queue for the mud slide, one splash
//!   after another, polishing it slick. Storm
//!   and gale send everyone into the holt;
//!   rain is a feast — otters love rain, and
//!   the fish rise to meet it.
//! * **Ice locks the pond, mostly.** Frost or
//!   winter seals the fishing holes under ice
//!   except one kept-open breathing hole near
//!   the holt, which the family keeps clear
//!   and fishes through all winter.
//! * **Wake and ripples are fields.** Swimming
//!   otters paint a fading wake behind them;
//!   every dive leaves expanding ripple rings
//!   on the surface. Both are painted on the
//!   board and fade unless renewed.
//! * **The verbs are watch, splash, follow,
//!   tour.** Quiet company in the watch ring
//!   witnesses the dawn romp; quiet company
//!   inside strong wake and ripples gets
//!   splashed and played with; following a
//!   worn swim lane pays by span; visiting
//!   every fishing hole in one outing completes
//!   the circuit and pays. Sprinting at the
//!   holt, flame at the bank, or a fox or owl
//!   waiting at the holt scatters everyone home.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same holt, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Fishing holes over the deep water.
pub const OTTER_FISHING_HOLES: u32 = 5;
/// Dusk ticks one pup weaning takes.
pub const OTTER_WEAN_TICKS: u32 = 300;
/// Ticks between one otter pouring out and the next.
pub const OTTER_ROMP_STAGGER: u32 = 8;
/// Sprinting head distance that scatters the family.
pub const OTTER_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-holt distance that scatters.
pub const OTTER_PREDATOR_RADIUS: u32 = 3;
/// Ticks the family stays in after a scatter.
pub const OTTER_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const OTTER_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const OTTER_WATCH_MIN: u32 = 4;
pub const OTTER_WATCH_MAX: u32 = 9;
/// Quiet ticks one witnessing takes.
pub const OTTER_WITNESS_TICKS: u32 = 40;
/// Points witnessing the romp pays.
pub const OTTER_WITNESS_POINTS: u32 = 8;
/// Strong-wake ticks being splashed takes.
pub const OTTER_SPLASH_TICKS: u32 = 25;
/// Points being splashed and played with pays.
pub const OTTER_SPLASH_POINTS: u32 = 10;
/// Wake/ripple strength that counts as inside it.
pub const OTTER_WAKE_STRONG: u8 = 6;
/// Ticks until witnessing can be kept again.
pub const OTTER_WITNESS_COOLDOWN: u32 = 600;
/// Lane wear that counts as a worn swim lane.
pub const OTTER_LANE_MIN: u8 = 4;
/// Worn cells a followed lane must span to pay.
pub const OTTER_LANE_FOLLOW_MIN: u32 = 8;
/// Points completing the fishing circuit pays.
pub const OTTER_TOUR_POINTS: u32 = 12;
/// How far from the holt the family fishes.
pub const OTTER_TERRITORY_RADIUS: u32 = 20;
/// Ice thickness that seals a fishing hole.
pub const OTTER_ICE_SEAL: u8 = 2;

/// What the family is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OtterState {
    /// No holt founded yet.
    #[default]
    Searching,
    /// In the holt; the bank is quiet.
    Resting,
    /// Pouring out for the dawn/dusk romp.
    Romping,
    /// Out swimming, diving, and hauling out.
    Fishing,
    /// Ambling home to rest.
    Returning,
    /// Scattered home after an alarm.
    Scattered,
    /// Sheltering in the holt from storm/gale.
    Sheltering,
    /// Fishing the one kept-open hole in the ice.
    IceFishing,
}

impl OtterState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a bank",
            Self::Resting => "resting in the holt",
            Self::Romping => "romping",
            Self::Fishing => "fishing the pond",
            Self::Returning => "ambling home",
            Self::Scattered => "scattered home",
            Self::Sheltering => "sheltering from the storm",
            Self::IceFishing => "fishing through the ice",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Resting => "resting",
            Self::Romping => "romping",
            Self::Fishing => "fishing",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Sheltering => "sheltering",
            Self::IceFishing => "ice-fishing",
        }
    }
}

/// A family member's place in the holt.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OtterRole {
    #[default]
    Adult,
    Yearling,
    Pup,
}

impl OtterRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Adult => "adult",
            Self::Yearling => "yearling",
            Self::Pup => "pup",
        }
    }
}

/// What one otter is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum OtterMood {
    /// In the holt.
    #[default]
    Home,
    /// Swimming a lane toward a fishing hole.
    Swimming,
    /// Under the surface at a fishing hole.
    Diving,
    /// Hauled out on the bank, eating a catch.
    Eating,
    /// Queueing for, or shooting down, the slide.
    Sliding,
    /// Ambling home along the bank.
    Returning,
}

/// One otter: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Otter {
    pub role: OtterRole,
    pub mood: OtterMood,
    pub pos: Point,
    pub target: Point,
    /// Out of the holt right now.
    pub out: bool,
    /// Ticks left diving, eating, or sliding.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
    /// Carrying a fish to the bank.
    pub carrying: bool,
}

impl Default for Otter {
    fn default() -> Self {
        Self {
            role: OtterRole::Adult,
            mood: OtterMood::Home,
            pos: Point::default(),
            target: Point::default(),
            out: false,
            busy_ticks: 0,
            picks: 0,
            carrying: false,
        }
    }
}

/// The landscape fields one otter tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct OtterFields<'a> {
    /// Water depth per cell (deep holes hold fish).
    pub depth: &'a [u8],
    /// Water current per cell (signed flow).
    pub flow: &'a [i8],
    /// Flora density per cell (bank cover).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (the bank slope).
    pub level: &'a [u8],
    /// Ice thickness per cell from the Frost Engine.
    pub ice: &'a [u8],
    /// Frog presence per cell (prey in the shallows).
    pub frogs: &'a [u8],
}

impl OtterFields<'_> {
    fn at(&self, idx: usize) -> (u8, i8, u8, u8, u8, u8, u8) {
        (
            self.depth.get(idx).copied().unwrap_or(0),
            self.flow.get(idx).copied().unwrap_or(0),
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.frogs.get(idx).copied().unwrap_or(0),
        )
    }

    /// Fish density a cell offers the family:
    /// deep water, a moving current, flora cover
    /// to hide in, and frogs in the shallows.
    fn fish(&self, idx: usize) -> u32 {
        let (depth, flow, flora, _flame, _level, _ice, frogs) =
            self.at(idx);
        if depth == 0 {
            return 0;
        }
        u32::from(depth) * 36
            + u32::from(flow.unsigned_abs()) * 10
            + u32::from(flora) / 3
            + u32::from(frogs) * 12
    }
}

/// Whether the family comes out in this
/// weather: storm and gale send otters into
/// the holt; rain, snow, and fog do not.
#[must_use]
pub const fn otter_comes_out(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Whether the fishing is fine: rain brings
/// the fish up and the otters out grinning.
#[must_use]
pub const fn otter_rain_bonus(front: Front) -> bool {
    matches!(front, Front::Rain)
}

/// Points for following a worn swim lane:
/// span, plus the deepest wear trusted, capped
/// so one long lane cannot outpay a level.
#[must_use]
pub const fn otter_lane_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Family shape for a seed and season: a small
/// family of adults, yearlings by seed, and
/// pups in the spring/summer nursery.
#[must_use]
pub const fn otter_family(seed: u64, season: Season) -> (u8, u8, u8) {
    let adults = 2 + (hash(seed, 13) % 2) as u8;
    let yearlings = 1 + (hash(seed, 17) % 3) as u8;
    let pups = match season {
        Season::Spring | Season::Summer => {
            2 + (hash(seed, 19) % 3) as u8
        },
        Season::Autumn | Season::Winter => 0,
    };
    (adults, yearlings, pups)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the family's
/// only dice: same bank, same holt.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the otter engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtterEvent {
    /// The family founded its holt.
    Founded {
        adults: u8,
        yearlings: u8,
        pups: u8,
    },
    /// The family poured out for a romp.
    Romp { out: u32 },
    /// Rain brought the fish up.
    RainRun { fish: u32 },
    /// Ice sealed the holes but one.
    IceLocked { locked: u32 },
    /// A pup shot the mud slide (first this outing).
    FirstSlide { slides: u32 },
    /// A pup weaned and joined the fishing.
    Weaned { out: u32 },
    /// The family scattered home.
    Alarm { alarms: u32 },
    /// Quiet watch-ring company witnessed the romp.
    Witness { points: u32, total: u32 },
    /// Quiet company inside the wake got splashed.
    Splashed { points: u32, total: u32 },
    /// A worn swim lane followed and paid.
    LaneFollowed {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// Every fishing hole visited in one outing.
    HoleTour { points: u32, total: u32 },
    /// The family ambled home to rest.
    Returned { outings: u32 },
}

/// The family's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/romp/rain/ice/slide latches, like neighbouring engines"
)]
#[serde(default)]
pub struct OtterEngine {
    /// Otter marks visible (`"` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the holt has been founded.
    pub founded: bool,
    /// The holt cell, on the bank.
    pub holt: Point,
    /// The mud slide's top, on the bank slope.
    pub slide: Point,
    /// Where the slide splashes into the water.
    pub slide_foot: Point,
    /// Fishing holes over the deep water.
    pub holes: Vec<Point>,
    /// The kept-open breathing/fishing hole
    /// (index into `holes`), clear all winter.
    pub kept_open: usize,
    /// The family itself.
    pub family: Vec<Otter>,
    /// Swim-lane wear 0..=9 per cell.
    pub lane: Vec<u8>,
    /// Wake strength 0..=9 per cell.
    pub wake: Vec<u8>,
    /// Ripple strength 0..=9 per cell.
    pub ripple: Vec<u8>,
    /// Fish density 0..=255 per cell.
    pub fish: Vec<u8>,
    /// Mud-slide polish 0..=9 per cell.
    pub mud: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The family's state as of the last tick.
    pub state: OtterState,
    /// Otters out of the holt as of the last tick.
    pub out: u32,
    /// Holes sealed by ice as of the last tick.
    pub locked_holes: u32,
    /// Whether the pond is ice-locked this outing.
    pub iced: bool,
    /// Dusk progress toward the next weaning.
    pub wean_progress: u32,
    /// Ticks the family stays in after a scatter.
    pub hide_ticks: u32,
    /// Whether rain is bringing the fish up.
    pub rain_bonus: bool,
    /// Wake/ripple strength on the head last tick.
    pub head_wake: u8,
    /// Quiet watch ticks kept in the romp ring.
    pub watch_ticks: u32,
    /// Strong-wake ticks kept inside the splash.
    pub splash_ticks: u32,
    /// Worn cells spanned by the current lane
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Fishing holes visited this outing, bitmask.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub romps: u32,
    pub rain_runs: u32,
    pub ice_outings: u32,
    pub weanings: u32,
    pub alarms: u32,
    pub fish_caught: u64,
    pub dives: u64,
    pub splashes_made: u64,
    pub slides: u64,
    pub ice_dives: u64,
    pub witnesses: u32,
    pub witness_points: u32,
    pub splashed: u32,
    pub splash_points: u32,
    pub lane_follows: u32,
    pub lane_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_out: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    phase_ticks: u32,
    romp_latched: bool,
    rain_latched: bool,
    ice_latched: bool,
    slide_latched: bool,
    witness_cooldown: u32,
    splash_cooldown: u32,
    alarm_cooldown: u32,
}

impl Default for OtterEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            holt: Point::default(),
            slide: Point::default(),
            slide_foot: Point::default(),
            holes: Vec::new(),
            kept_open: 0,
            family: Vec::new(),
            lane: Vec::new(),
            wake: Vec::new(),
            ripple: Vec::new(),
            fish: Vec::new(),
            mud: Vec::new(),
            generated: false,
            head: Point::default(),
            state: OtterState::Searching,
            out: 0,
            locked_holes: 0,
            iced: false,
            wean_progress: 0,
            hide_ticks: 0,
            rain_bonus: false,
            head_wake: 0,
            watch_ticks: 0,
            splash_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            outings: 0,
            romps: 0,
            rain_runs: 0,
            ice_outings: 0,
            weanings: 0,
            alarms: 0,
            fish_caught: 0,
            dives: 0,
            splashes_made: 0,
            slides: 0,
            ice_dives: 0,
            witnesses: 0,
            witness_points: 0,
            splashed: 0,
            splash_points: 0,
            lane_follows: 0,
            lane_points: 0,
            tours: 0,
            tour_points: 0,
            peak_out: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            phase_ticks: 0,
            romp_latched: false,
            rain_latched: false,
            ice_latched: false,
            slide_latched: false,
            witness_cooldown: 0,
            splash_cooldown: 0,
            alarm_cooldown: 0,
        }
    }
}

impl OtterEngine {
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
        self.wake = vec![0; cells];
        self.ripple = vec![0; cells];
        self.fish = vec![0; cells];
        self.mud = vec![0; cells];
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
    pub fn wake_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.wake.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn ripple_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.ripple.get(idx).copied())
            .unwrap_or(0)
    }

    /// Strongest water disturbance on a cell:
    /// wake or ripple, whichever is louder.
    #[must_use]
    pub fn disturbance_at(&self, point: Point) -> u8 {
        self.wake_at(point).max(self.ripple_at(point))
    }

    #[must_use]
    pub fn fish_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.fish.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn mud_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.mud.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_holt(&self, point: Point) -> bool {
        self.founded
            && point.x == self.holt.x
            && point.y == self.holt.y
    }

    #[must_use]
    pub const fn is_slide(&self, point: Point) -> bool {
        self.founded
            && point.x == self.slide.x
            && point.y == self.slide.y
    }

    #[must_use]
    pub fn is_hole(&self, point: Point) -> bool {
        self.holes.contains(&point)
    }

    /// Whether a fishing hole is sealed by ice
    /// right now (the kept-open hole never is).
    #[must_use]
    pub fn hole_locked(&self, point: Point, fields: OtterFields<'_>) -> bool {
        if !self.iced {
            return false;
        }
        match self.holes.iter().position(|&hole| hole == point) {
            Some(idx) if idx == self.kept_open => false,
            Some(_) => true,
            None => fields
                .at(self.index(point).unwrap_or(0))
                .5 >= OTTER_ICE_SEAL,
        }
    }

    /// The otter on a cell, if any is out there.
    /// Diving otters are under the surface and
    /// read as ripples instead.
    #[must_use]
    pub fn otter_at(&self, point: Point) -> Option<OtterRole> {
        self.family
            .iter()
            .find(|otter| {
                otter.out
                    && otter.mood != OtterMood::Diving
                    && otter.pos == point
            })
            .map(|otter| otter.role)
    }

    /// Adults / yearlings / pups in the family.
    #[must_use]
    pub fn family_counts(&self) -> (u32, u32, u32) {
        let mut counts = (0, 0, 0);
        for otter in &self.family {
            match otter.role {
                OtterRole::Adult => counts.0 += 1,
                OtterRole::Yearling => counts.1 += 1,
                OtterRole::Pup => counts.2 += 1,
            }
        }
        counts
    }

    /// Worn swim-lane cells across the board.
    #[must_use]
    pub fn lane_cells(&self) -> u32 {
        u32::try_from(
            self.lane
                .iter()
                .filter(|&&wear| wear >= OTTER_LANE_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells currently loud with wake or ripples.
    #[must_use]
    pub fn wake_cells(&self) -> u32 {
        u32::try_from(
            self.wake
                .iter()
                .zip(self.ripple.iter())
                .filter(|&(&wake, &ripple)| {
                    wake.max(ripple) >= OTTER_WAKE_STRONG
                })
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

    /// Found the holt on the best bank: dry
    /// ground at the water's edge under flora
    /// cover, no flame, with deep water close
    /// enough to fish. Fishing holes go on the
    /// deepest, fishiest water, the mud slide
    /// down the steepest bank slope near the
    /// holt, swim lanes already worn between
    /// them, and the fish field seeded from the
    /// water. Best-site fallback keeps any
    /// board habitable, pond or no pond.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: holt, holes, slide, lanes, fish, family"
    )]
    fn found(&mut self, season: Season, fields: OtterFields<'_>) {
        let cells = self.cells();
        let width = usize::from(self.width).max(1);
        // Distance-to-water for every cell, so the
        // bank can be scored by how close the
        // fishing is. Two cheap passes are plenty.
        let mut wet_dist = vec![u32::MAX; cells];
        for (idx, dist) in wet_dist.iter_mut().enumerate() {
            if fields.at(idx).0 > 0 {
                *dist = 0;
            }
        }
        for _ in 0..8 {
            let prev = wet_dist.clone();
            for idx in 0..cells {
                if prev[idx] == 0 {
                    continue;
                }
                let x = idx % width;
                let mut best = prev[idx];
                if x > 0 {
                    best = best.min(prev[idx - 1].saturating_add(1));
                }
                if x + 1 < width && idx + 1 < cells {
                    best = best.min(prev[idx + 1].saturating_add(1));
                }
                if idx >= width {
                    best = best.min(prev[idx - width].saturating_add(1));
                }
                if idx + width < cells {
                    best = best.min(prev[idx + width].saturating_add(1));
                }
                wet_dist[idx] = best;
            }
        }
        let mut best_idx = cells / 2;
        let mut best_score = i64::MIN;
        for (idx, &wet) in wet_dist.iter().enumerate() {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
            {
                continue;
            }
            let (depth, _flow, flora, flame, level, _ice, _frogs) =
                fields.at(idx);
            // The holt is dry bank, not open water:
            // a burrow mouth above the waterline,
            // close enough to slip in.
            let bank = match wet {
                1 => 90,
                2 => 70,
                3 => 40,
                4..=6 => 10,
                _ => -60,
            };
            let cover = if flora >= 80 { 40 } else { 0 };
            let margin = point
                .x
                .min(point.y)
                .min(self.width - 1 - point.x)
                .min(self.height - 1 - point.y);
            let edge = if margin < 4 {
                i64::from(4 - margin) * 25
            } else {
                0
            };
            let score = bank
                + i64::from(flora)
                + cover
                + i64::from(level) * 2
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
        self.holt = self.point_at(best_idx);
        self.founded = true;
        // Fish field from the water itself.
        for idx in 0..cells.min(self.fish.len()) {
            let fish = fields.fish(idx);
            self.fish[idx] =
                u8::try_from(fish.min(255)).unwrap_or(255);
        }
        // Fishing holes: the deepest, fishiest
        // water, spread apart; a ring around the
        // holt on a board with no pond.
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
            let (depth, _flow, _flora, flame, _level, _ice, _frogs) =
                fields.at(idx);
            if depth == 0 || flame > 0 {
                continue;
            }
            let score = i64::from(fields.fish(idx))
                + i64::from(depth) * 20
                - i64::from(manhattan(point, self.holt)) * 2
                + i64::try_from(hash(self.seed, idx) % 23)
                    .unwrap_or(0);
            ranked.push((score, point));
        }
        ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        for &(_score, point) in &ranked {
            if self.holes.len() >= OTTER_FISHING_HOLES as usize {
                break;
            }
            if self
                .holes
                .iter()
                .all(|&hole| manhattan(hole, point) >= 4)
            {
                self.holes.push(point);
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
            if self.holes.len() >= OTTER_FISHING_HOLES as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.holt.x) + dx,
                i32::from(self.holt.y) + dy,
            );
            if !self.holes.contains(&spot) {
                self.holes.push(spot);
            }
        }
        // The kept-open hole is the one nearest
        // the holt: the family can always reach
        // it under the ice to keep it clear.
        self.kept_open = self
            .holes
            .iter()
            .enumerate()
            .min_by_key(|&(_idx, &hole)| manhattan(hole, self.holt))
            .map_or(0, |(idx, _hole)| idx);
        // Mud slide: the steepest dry bank cell
        // near the holt with water at its foot.
        let mut slide = self.holt;
        let mut slide_foot = self.holt;
        let mut slide_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if manhattan(point, self.holt) > 8 || point == self.holt {
                continue;
            }
            let (depth, _flow, _flora, flame, level, _ice, _frogs) =
                fields.at(idx);
            if depth > 0 || flame > 0 {
                continue;
            }
            // A slide needs water to splash into:
            // the wettest neighbour is its foot.
            let mut foot: Option<(u8, Point)> = None;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let near = self.clamp_interior(
                    i32::from(point.x) + dx,
                    i32::from(point.y) + dy,
                );
                if let Some(nidx) = self.index(near) {
                    let wet = fields.at(nidx).0;
                    if wet > 0 && foot.is_none_or(|(best, _)| wet > best)
                    {
                        foot = Some((wet, near));
                    }
                }
            }
            let Some((wet, foot_point)) = foot else {
                continue;
            };
            let score = i64::from(level) * 8
                + i64::from(wet) * 10
                - i64::from(manhattan(point, self.holt)) * 3
                + i64::try_from(hash(self.seed, idx) % 11)
                    .unwrap_or(0);
            if score > slide_score {
                slide_score = score;
                slide = point;
                slide_foot = foot_point;
            }
        }
        if slide_score == i64::MIN {
            // No pond bank: the slide is the holt's
            // own slope, foot one cell toward the
            // nearest fishing hole.
            slide = self.clamp_interior(
                i32::from(self.holt.x) + 1,
                i32::from(self.holt.y),
            );
            slide_foot = self.clamp_interior(
                i32::from(self.holt.x) + 2,
                i32::from(self.holt.y),
            );
        }
        self.slide = slide;
        self.slide_foot = slide_foot;
        // Generations-old swim lanes wear faintly
        // from the holt to every fishing hole and
        // down the slide, and a first mud polish
        // already shines on the slide.
        let holes = self.holes.clone();
        for hole in holes {
            self.wear_line(self.holt, hole, OTTER_LANE_MIN);
        }
        self.wear_line(self.slide, self.slide_foot, OTTER_LANE_MIN);
        if let Some(idx) = self.index(self.slide)
            && let Some(cell) = self.mud.get_mut(idx)
        {
            *cell = 3;
        }
        let (adults, yearlings, pups) =
            otter_family(self.seed, season);
        let mut roles = Vec::new();
        roles.extend(std::iter::repeat_n(
            OtterRole::Adult,
            usize::from(adults),
        ));
        roles.extend(std::iter::repeat_n(
            OtterRole::Yearling,
            usize::from(yearlings),
        ));
        roles.extend(std::iter::repeat_n(
            OtterRole::Pup,
            usize::from(pups),
        ));
        self.family = roles
            .into_iter()
            .map(|role| Otter {
                role,
                mood: OtterMood::Home,
                pos: self.holt,
                target: self.holt,
                out: false,
                busy_ticks: 0,
                picks: 0,
                carrying: false,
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

    /// Paint a swimming otter's wake: strong on
    /// the cell itself, weaker on the ring the
    /// bow wave pushes aside.
    fn paint_wake(&mut self, center: Point) {
        for (dx, dy, strength) in [
            (0, 0, 9u8),
            (1, 0, 5),
            (-1, 0, 5),
            (0, 1, 5),
            (0, -1, 5),
        ] {
            let cell = self.clamp_interior(
                i32::from(center.x) + dx,
                i32::from(center.y) + dy,
            );
            if let Some(idx) = self.index(cell)
                && let Some(wake) = self.wake.get_mut(idx)
            {
                *wake = (*wake).max(strength);
            }
        }
    }

    /// Paint a dive's ripple rings: a strong
    /// ring at radius 1, weaker at radius 2,
    /// expanding outward from the splash.
    fn paint_ripple(&mut self, center: Point) {
        self.splashes_made = self.splashes_made.saturating_add(1);
        for dy in -2..=2i32 {
            for dx in -2..=2i32 {
                let dist = dx.unsigned_abs() + dy.unsigned_abs();
                if dist == 0 || dist > 2 {
                    continue;
                }
                let strength = if dist == 1 { 9 } else { 6 };
                let cell = self.clamp_interior(
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                if let Some(idx) = self.index(cell)
                    && let Some(ripple) = self.ripple.get_mut(idx)
                {
                    *ripple = (*ripple).max(strength);
                }
            }
        }
        if let Some(idx) = self.index(center)
            && let Some(ripple) = self.ripple.get_mut(idx)
        {
            *ripple = (*ripple).max(7);
        }
    }

    /// The fishing holes open right now: all of
    /// them on open water, only the kept-open
    /// hole when the ice has sealed the rest.
    fn open_holes(&self) -> Vec<Point> {
        if self.iced {
            self.holes
                .get(self.kept_open)
                .copied()
                .into_iter()
                .collect()
        } else {
            self.holes.clone()
        }
    }

    /// Pick a fishing target: an open hole,
    /// rotating by picks so the family spreads
    /// over the pond, weighted toward the
    /// fishiest water. Yearlings stay closer to
    /// the holt; in summer a yearling sometimes
    /// picks the slide instead.
    fn pick_target(
        &self,
        otter: &Otter,
        season: Season,
        fields: OtterFields<'_>,
    ) -> Point {
        if season == Season::Summer
            && otter.role == OtterRole::Yearling
            && otter.picks.is_multiple_of(4)
            && otter.picks > 0
        {
            return self.slide;
        }
        let open = self.open_holes();
        if open.is_empty() {
            return self.holt;
        }
        let reach = if otter.role == OtterRole::Yearling {
            14
        } else {
            OTTER_TERRITORY_RADIUS
        };
        let mut best = open[0];
        let mut best_score = i64::MIN;
        for (i, &hole) in open.iter().enumerate() {
            if manhattan(hole, self.holt) > reach && open.len() > 1 {
                continue;
            }
            let fish = i64::from(self.fish_at(hole));
            let rotation = if usize::try_from(otter.picks)
                .unwrap_or(0)
                % open.len()
                == i
            {
                30
            } else {
                0
            };
            let flame = self
                .index(hole)
                .map_or(0, |idx| fields.at(idx).3);
            if flame > 0 {
                continue;
            }
            let score = fish * 2 + rotation
                - i64::from(manhattan(hole, otter.pos)) * 2
                + i64::try_from(
                    hash(
                        self.seed
                            ^ u64::from(otter.picks).wrapping_mul(131),
                        i,
                    ) % 13,
                )
                .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = hole;
            }
        }
        best
    }

    /// One tick of the family: found the holt,
    /// romp at dawn and dusk, swim and dive and
    /// slide through the outing, amble home to
    /// rest, and advance the verbs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: family, wake, verbs"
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
        fields: OtterFields<'_>,
    ) -> Vec<OtterEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.lane.len() != cells {
            self.lane = vec![0; cells];
            self.wake = vec![0; cells];
            self.ripple = vec![0; cells];
            self.fish = vec![0; cells];
            self.mud = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.witness_cooldown = self.witness_cooldown.saturating_sub(1);
        self.splash_cooldown = self.splash_cooldown.saturating_sub(1);
        self.alarm_cooldown = self.alarm_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        let _ = front_intensity;

        if !self.founded {
            self.found(season, fields);
            let (adults, yearlings, pups) = self.family_counts();
            events.push(OtterEvent::Founded {
                adults: u8::try_from(adults).unwrap_or(2),
                yearlings: u8::try_from(yearlings).unwrap_or(0),
                pups: u8::try_from(pups).unwrap_or(0),
            });
        }

        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            match phase {
                SunPhase::Dawn | SunPhase::Dusk => {
                    // A new outing: fresh latches and
                    // a fresh fishing circuit.
                    self.romp_latched = false;
                    self.rain_latched = false;
                    self.ice_latched = false;
                    self.slide_latched = false;
                    self.tour_mask = 0;
                    self.tour_done = false;
                },
                SunPhase::Day | SunPhase::Night => {
                    if self.romp_latched {
                        self.outings =
                            self.outings.saturating_add(1);
                        events.push(OtterEvent::Returned {
                            outings: self.outings,
                        });
                        self.romp_latched = false;
                    }
                    self.tour_mask = 0;
                },
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        let romp_phase =
            matches!(phase, SunPhase::Dawn | SunPhase::Dusk);
        let fair = otter_comes_out(front);
        self.rain_bonus = otter_rain_bonus(front) && romp_phase;
        // Ice: winter, or frost thick enough on a
        // hole, seals every hole but the kept-open
        // breathing hole.
        self.locked_holes = self
            .holes
            .iter()
            .enumerate()
            .filter(|&(idx, &hole)| {
                idx != self.kept_open
                    && (season == Season::Winter
                        || self
                            .index(hole)
                            .map_or(0, |cell| fields.at(cell).5)
                            >= OTTER_ICE_SEAL)
            })
            .count()
            .try_into()
            .unwrap_or(0);
        self.iced = self.locked_holes > 0;
        let active = fair && self.hide_ticks == 0 && romp_phase;
        let returning = (matches!(phase, SunPhase::Day | SunPhase::Night)
            || !fair)
            && self.family.iter().any(|otter| otter.out);

        // The romp: staggered out of the holt at
        // dawn and dusk. Adults and yearlings go
        // fishing; summer pups go straight for
        // the mud slide.
        if active {
            let mut newly = 0u32;
            for (i, otter) in self.family.iter_mut().enumerate() {
                let pup_out = otter.role == OtterRole::Pup
                    && season == Season::Summer;
                if otter.role == OtterRole::Pup && !pup_out {
                    continue;
                }
                let due = self.phase_ticks
                    >= u32::try_from(i).unwrap_or(0)
                        * OTTER_ROMP_STAGGER;
                if due && !otter.out {
                    otter.out = true;
                    otter.pos = self.holt;
                    otter.carrying = false;
                    otter.busy_ticks = 0;
                    otter.mood = OtterMood::Swimming;
                    otter.target = if pup_out {
                        self.slide
                    } else {
                        self.holt
                    };
                    newly += 1;
                }
            }
            if newly > 0 && !self.romp_latched {
                self.romp_latched = true;
                self.romps = self.romps.saturating_add(1);
                events.push(OtterEvent::Romp { out: newly });
            }
            if self.rain_bonus && !self.rain_latched {
                self.rain_latched = true;
                self.rain_runs = self.rain_runs.saturating_add(1);
                let fish = u32::try_from(
                    self.fish.iter().filter(|&&f| f >= 128).count(),
                )
                .unwrap_or(0);
                events.push(OtterEvent::RainRun { fish });
            }
            if self.iced && !self.ice_latched {
                self.ice_latched = true;
                self.ice_outings = self.ice_outings.saturating_add(1);
                events.push(OtterEvent::IceLocked {
                    locked: self.locked_holes,
                });
            }
        }

        // Alarm: a sprinting head at the holt, a
        // fox or owl waiting at the bank, or flame
        // at the holt scatters everyone home.
        // Predators elsewhere are just scenery —
        // otters in the water are nobody's prey.
        let any_out = self.family.iter().any(|otter| otter.out);
        let flame_near = self
            .index(self.holt)
            .map_or(0, |idx| fields.at(idx).3)
            > 0;
        let scatter = any_out
            && (flame_near
                || (sprinting
                    && manhattan(head, self.holt) <= OTTER_ALARM_RADIUS)
                || predators.iter().any(|&predator| {
                    manhattan(predator, self.holt)
                        <= OTTER_PREDATOR_RADIUS
                }));
        if scatter {
            for otter in &mut self.family {
                otter.out = false;
                otter.mood = OtterMood::Home;
                otter.pos = self.holt;
                otter.carrying = false;
                otter.busy_ticks = 0;
            }
            self.hide_ticks = OTTER_HIDE_TICKS;
            self.watch_ticks = 0;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = OTTER_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(OtterEvent::Alarm {
                    alarms: self.alarms,
                });
            }
        }

        // Family life: swim the lanes painting
        // wake, dive at the holes leaving ripples,
        // haul catches out to eat on the bank,
        // and shoot the mud slide in summer.
        let holt = self.holt;
        let slide = self.slide;
        let slide_foot = self.slide_foot;
        for i in 0..self.family.len() {
            if !self.family[i].out {
                continue;
            }
            if returning {
                self.family[i].mood = OtterMood::Returning;
                self.family[i].target = holt;
                self.family[i].carrying = false;
            }
            match self.family[i].mood {
                OtterMood::Home => {},
                OtterMood::Diving => {
                    if self.ticks.is_multiple_of(6) {
                        let pos = self.family[i].pos;
                        self.paint_ripple(pos);
                    }
                    self.family[i].busy_ticks =
                        self.family[i].busy_ticks.saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        let pos = self.family[i].pos;
                        self.paint_ripple(pos);
                        let density =
                            u64::from(self.fish_at(pos));
                        let luck = hash(
                            self.seed
                                ^ u64::from(self.family[i].picks)
                                    .wrapping_mul(271),
                            usize::try_from(self.ticks / 16)
                                .unwrap_or(0)
                                + i,
                        ) % 100;
                        let chance = density / 2
                            + if self.rain_bonus { 25 } else { 0 };
                        if luck < chance.max(10) {
                            self.fish_caught =
                                self.fish_caught.saturating_add(1);
                            self.family[i].carrying = true;
                            if let Some(idx) = self.index(pos)
                                && let Some(cell) =
                                    self.fish.get_mut(idx)
                            {
                                *cell = cell.saturating_sub(64);
                            }
                            // Haul out on the slide bank
                            // to eat, back to the water.
                            self.family[i].target = slide;
                        } else {
                            self.family[i].picks =
                                self.family[i].picks.saturating_add(1);
                            let otter = self.family[i];
                            self.family[i].target =
                                self.pick_target(&otter, season, fields);
                        }
                        self.family[i].mood = OtterMood::Swimming;
                    }
                },
                OtterMood::Eating => {
                    self.family[i].busy_ticks =
                        self.family[i].busy_ticks.saturating_sub(1);
                    if self.family[i].busy_ticks == 0 {
                        self.family[i].carrying = false;
                        self.family[i].picks =
                            self.family[i].picks.saturating_add(1);
                        let otter = self.family[i];
                        self.family[i].target =
                            self.pick_target(&otter, season, fields);
                        self.family[i].mood = OtterMood::Swimming;
                    }
                },
                OtterMood::Sliding => {
                    // Shoot down the slide: top to
                    // foot over a few ticks, splash,
                    // then queue again (pups) or go
                    // fishing (yearlings).
                    self.family[i].busy_ticks =
                        self.family[i].busy_ticks.saturating_sub(1);
                    if self.family[i].busy_ticks <= 2 {
                        self.family[i].pos = slide_foot;
                    }
                    if self.family[i].busy_ticks == 0 {
                        self.slides = self.slides.saturating_add(1);
                        for cell_point in [slide, slide_foot] {
                            if let Some(idx) = self.index(cell_point)
                                && let Some(cell) =
                                    self.mud.get_mut(idx)
                            {
                                *cell = cell.saturating_add(1).min(9);
                            }
                        }
                        self.paint_ripple(slide_foot);
                        if !self.slide_latched {
                            self.slide_latched = true;
                            events.push(OtterEvent::FirstSlide {
                                slides: u32::try_from(
                                    self.slides.min(u64::from(u32::MAX)),
                                )
                                .unwrap_or(u32::MAX),
                            });
                        }
                        self.family[i].picks =
                            self.family[i].picks.saturating_add(1);
                        if self.family[i].role == OtterRole::Pup {
                            self.family[i].target = slide;
                        } else {
                            let otter = self.family[i];
                            self.family[i].target =
                                self.pick_target(&otter, season, fields);
                        }
                        self.family[i].mood = OtterMood::Swimming;
                    }
                },
                OtterMood::Swimming | OtterMood::Returning => {
                    let pos = self.family[i].pos;
                    let target = self.family[i].target;
                    if pos == target {
                        if self.family[i].mood
                            == OtterMood::Returning
                        {
                            self.family[i].out = false;
                            self.family[i].mood = OtterMood::Home;
                        } else if self.family[i].carrying {
                            // Hauled out: eat on the bank.
                            self.family[i].mood = OtterMood::Eating;
                            self.family[i].busy_ticks = 18;
                        } else if target == slide
                            && (self.family[i].role
                                == OtterRole::Pup
                                || season == Season::Summer)
                        {
                            self.family[i].mood = OtterMood::Sliding;
                            self.family[i].busy_ticks = 20;
                        } else if target == holt {
                            // Just poured out: pick a hole.
                            let otter = self.family[i];
                            self.family[i].target =
                                self.pick_target(&otter, season, fields);
                        } else {
                            // Arrived at a fishing hole:
                            // slip under.
                            self.dives =
                                self.dives.saturating_add(1);
                            if self.iced {
                                self.ice_dives =
                                    self.ice_dives.saturating_add(1);
                            }
                            self.paint_ripple(pos);
                            self.family[i].mood = OtterMood::Diving;
                            self.family[i].busy_ticks =
                                if self.rain_bonus { 10 } else { 16 };
                        }
                        continue;
                    }
                    // Swim (or amble) one cell toward
                    // the target, wearing the lane
                    // and painting wake on water.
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
                    self.family[i].pos = next;
                    if let Some(idx) = self.index(next) {
                        if let Some(cell) = self.lane.get_mut(idx)
                            && (*cell > 0 || self.ticks.is_multiple_of(4))
                        {
                            *cell = cell.saturating_add(1).min(9);
                        }
                        if fields.at(idx).0 > 0 {
                            self.paint_wake(next);
                        }
                    }
                },
            }
        }

        // Weaning: at dusk the nursery works — a
        // finished stretch sends a pup (or a
        // yearling) fishing for good.
        if active && phase == SunPhase::Dusk {
            let (_, yearlings, pups) = self.family_counts();
            if pups > 0 || yearlings > 0 {
                self.wean_progress =
                    self.wean_progress.saturating_add(1);
                if self.wean_progress >= OTTER_WEAN_TICKS {
                    self.wean_progress = 0;
                    self.weanings = self.weanings.saturating_add(1);
                    let from = if pups > 0 {
                        OtterRole::Pup
                    } else {
                        OtterRole::Yearling
                    };
                    for otter in &mut self.family {
                        if otter.role == from {
                            otter.role = match from {
                                OtterRole::Pup => OtterRole::Yearling,
                                _ => OtterRole::Adult,
                            };
                            if otter.out {
                                otter.mood = OtterMood::Swimming;
                                otter.target = holt;
                            }
                            break;
                        }
                    }
                    let out = u32::try_from(
                        self.family.iter().filter(|o| o.out).count(),
                    )
                    .unwrap_or(0);
                    events.push(OtterEvent::Weaned { out });
                }
            }
        }

        // Field upkeep: wake and ripples fade
        // fast, the fish field regrows toward the
        // water, and unworn lanes slowly grass
        // over — the old lanes never quite vanish.
        if self.ticks.is_multiple_of(4) {
            for cell in &mut self.wake {
                *cell = cell.saturating_sub(1);
            }
            for cell in &mut self.ripple {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(64) {
            for idx in 0..self.fish.len() {
                let target =
                    u8::try_from(fields.fish(idx).min(255))
                        .unwrap_or(255);
                if let Some(cell) = self.fish.get_mut(idx)
                    && *cell < target
                {
                    *cell = (*cell + 8).min(target);
                }
            }
        }
        if self.ticks.is_multiple_of(512) {
            for cell in &mut self.lane {
                if *cell > OTTER_LANE_MIN {
                    *cell -= 1;
                }
            }
        }

        self.out = u32::try_from(
            self.family.iter().filter(|otter| otter.out).count(),
        )
        .unwrap_or(0);
        self.peak_out = self.peak_out.max(self.out);
        self.head_wake = self.disturbance_at(head);
        self.state = if !self.founded {
            OtterState::Searching
        } else if self.hide_ticks > 0 {
            OtterState::Scattered
        } else if !fair && romp_phase {
            OtterState::Sheltering
        } else if returning && self.out > 0 {
            OtterState::Returning
        } else if active && self.iced && self.out > 0 {
            OtterState::IceFishing
        } else if romp_phase && self.out > 0 {
            if self.phase_ticks < 120 {
                OtterState::Romping
            } else {
                OtterState::Fishing
            }
        } else {
            OtterState::Resting
        };

        // Witness: quiet company in the watch ring
        // while the family romps.
        let head_dist = manhattan(head, holt);
        let watching = !sprinting
            && romp_phase
            && self.out > 0
            && (OTTER_WATCH_MIN..=OTTER_WATCH_MAX).contains(&head_dist)
            && self.witness_cooldown == 0;
        if watching {
            self.watch_ticks = self.watch_ticks.saturating_add(1);
            if self.watch_ticks >= OTTER_WITNESS_TICKS {
                self.watch_ticks = 0;
                self.witness_cooldown = OTTER_WITNESS_COOLDOWN;
                self.witnesses = self.witnesses.saturating_add(1);
                self.witness_points = self
                    .witness_points
                    .saturating_add(OTTER_WITNESS_POINTS);
                events.push(OtterEvent::Witness {
                    points: OTTER_WITNESS_POINTS,
                    total: self.witnesses,
                });
            }
        } else if sprinting || self.out == 0 {
            self.watch_ticks = 0;
        }

        // Splashed: quiet company inside strong
        // wake and ripples gets played with.
        let in_wake = !sprinting
            && self.out > 0
            && self.head_wake >= OTTER_WAKE_STRONG
            && self.splash_cooldown == 0;
        if in_wake {
            self.splash_ticks = self.splash_ticks.saturating_add(1);
            if self.splash_ticks >= OTTER_SPLASH_TICKS {
                self.splash_ticks = 0;
                self.splash_cooldown = OTTER_WITNESS_COOLDOWN;
                self.splashed = self.splashed.saturating_add(1);
                self.splash_points =
                    self.splash_points.saturating_add(OTTER_SPLASH_POINTS);
                events.push(OtterEvent::Splashed {
                    points: OTTER_SPLASH_POINTS,
                    total: self.splashed,
                });
            }
        } else if sprinting || self.out == 0 {
            self.splash_ticks = 0;
        }

        // Lane following: a worn-lane streak under
        // the head, paid when the head leaves it.
        let moved = self.prev_head != Some(head);
        let wear = self.lane_at(head);
        if wear >= OTTER_LANE_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= OTTER_LANE_FOLLOW_MIN {
                let points =
                    otter_lane_points(self.follow_cells, self.follow_peak);
                self.lane_follows =
                    self.lane_follows.saturating_add(1);
                self.lane_points =
                    self.lane_points.saturating_add(points);
                events.push(OtterEvent::LaneFollowed {
                    points,
                    cells: self.follow_cells,
                    total: self.lane_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Fishing circuit: every hole visited in
        // one outing completes the tour. Locked
        // holes still count — visiting the ice
        // over them is the point.
        if romp_phase && !self.holes.is_empty() && !self.tour_done {
            for (i, hole) in self.holes.iter().enumerate() {
                if manhattan(head, *hole) <= 1 {
                    self.tour_mask |= 1 << i;
                }
            }
            let full = (1u32 << self.holes.len()) - 1;
            if self.tour_mask == full && full > 0 {
                self.tour_mask = 0;
                self.tour_done = true;
                self.tours = self.tours.saturating_add(1);
                self.tour_points =
                    self.tour_points.saturating_add(OTTER_TOUR_POINTS);
                events.push(OtterEvent::HoleTour {
                    points: OTTER_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Family glyph at a cell: the otter itself,
    /// then holt, slide, fishing holes, ripples,
    /// mud polish, and the worn lanes between.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.otter_at(point).is_some() {
            return Some('∿');
        }
        if self.is_holt(point) {
            return Some('◍');
        }
        if self.is_slide(point) {
            return Some('╲');
        }
        if self.is_hole(point) {
            return Some(if self.iced
                && self
                    .holes
                    .iter()
                    .position(|&hole| hole == point)
                    .is_some_and(|idx| idx != self.kept_open)
            {
                '◇'
            } else {
                '◉'
            });
        }
        if self.ripple_at(point) >= 7 {
            return Some('○');
        }
        if self.wake_at(point) >= 7 {
            return Some('∼');
        }
        if self.mud_at(point) >= 5 {
            return Some('▂');
        }
        match self.lane_at(point) {
            7..=9 => Some('∴'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// and water glyphs (the family and its holt
    /// do; lanes and ripples do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.otter_at(point).is_some() || self.is_holt(point)
    }

    /// Glyph colour at a cell: wet chestnut for
    /// the family, bank green for the holt, pale
    /// cyan for ripples, tan for lanes.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.otter_at(point).is_some() {
            return Some((215, 160, 105));
        }
        if self.is_holt(point) {
            return Some((120, 190, 110));
        }
        if self.is_slide(point) {
            return Some((170, 130, 85));
        }
        if self.is_hole(point) {
            return Some((140, 200, 230));
        }
        if self.disturbance_at(point) >= 7 {
            return Some((170, 230, 255));
        }
        if self.lane_at(point) >= OTTER_LANE_MIN {
            return Some((185, 160, 125));
        }
        None
    }

    /// Web/screenshot wash: wake, ripples, and
    /// swim lanes laid over the board. Same
    /// model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.otter_at(point).is_some() {
            return Some(((215, 160, 105), 0.55));
        }
        if self.is_holt(point) {
            return Some(((90, 150, 80), 0.45));
        }
        if self.is_slide(point) {
            return Some(((170, 130, 85), 0.4));
        }
        if self.is_hole(point) {
            return Some(((110, 180, 220), 0.35));
        }
        let disturbance = self.disturbance_at(point);
        if disturbance >= OTTER_WAKE_STRONG {
            return Some((
                (170, 230, 255),
                f32::from(disturbance).mul_add(0.02, 0.05),
            ));
        }
        let wear = self.lane_at(point);
        if wear >= OTTER_LANE_MIN {
            return Some((
                (185, 160, 125),
                f32::from(wear).mul_add(0.015, 0.05),
            ));
        }
        if self.mud_at(point) >= 5 {
            return Some(((150, 115, 75), 0.12));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (adults, yearlings, pups) = self.family_counts();
        format!(
            "🦦 {} · family {}A {}Y {}P out {} · holt ({},{}) holes {}/{} locked {} · lanes {} wake {} head-wake {} mud {} · wean {}/{} · fish {} dives {} slides {} ice-dives {} · watch {}/{} splash {}/{} lane {} tour {:b} · outings {} weanings {} alarms {} [\"]",
            self.state.tag(),
            adults,
            yearlings,
            pups,
            self.out,
            self.holt.x,
            self.holt.y,
            self.tour_mask.count_ones(),
            self.holes.len(),
            self.locked_holes,
            self.lane_cells(),
            self.wake_cells(),
            self.head_wake,
            self.mud_at(self.slide),
            self.wean_progress,
            OTTER_WEAN_TICKS,
            self.fish_caught,
            self.dives,
            self.slides,
            self.ice_dives,
            self.watch_ticks,
            OTTER_WITNESS_TICKS,
            self.splash_ticks,
            OTTER_SPLASH_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.outings,
            self.weanings,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.splashed >= 1 {
            "Pond Playmate"
        } else if self.splashed >= 1 {
            "Splashed Companion"
        } else if self.lane_follows >= 2 {
            "Lane Swimmer"
        } else if self.witnesses >= 2 {
            "Dawn Witness"
        } else if self.romps >= 1 {
            "Bank Watcher"
        } else {
            "Dry Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🦦 Otter: {} outing(s), {} romp(s), {} rain run(s), {} ice outing(s), {} weaning(s), {} alarm(s), {} fish caught, {} dive(s), {} slide(s), {} ice dive(s), {} witnessing(s) +{} pts, {} splashing(s) +{} pts, {} lane(s) followed +{} pts, {} fishing tour(s) +{} pts, peak {} out — {}",
            self.outings,
            self.romps,
            self.rain_runs,
            self.ice_outings,
            self.weanings,
            self.alarms,
            self.fish_caught,
            self.dives,
            self.slides,
            self.ice_dives,
            self.witnesses,
            self.witness_points,
            self.splashed,
            self.splash_points,
            self.lane_follows,
            self.lane_points,
            self.tours,
            self.tour_points,
            self.peak_out,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// otter fields if they are stale.
    pub fn ensure_otter(&mut self) {
        self.ensure_bat();
        self.otter.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the otter marks (`"`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_otter_view(&mut self) -> bool {
        self.ensure_otter();
        let view = self.otter.toggle_view();
        self.emit_audio(AudioEvent::Otter {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Otter,
            if view {
                format!(
                    "Otter view on: the family is {}, {} out, holt at ({}, {}) with {} fishing holes; watch the dawn romp quietly, stand inside the wake, follow the swim lanes, and tour the fishing holes in one outing",
                    self.otter.state.name(),
                    self.otter.out,
                    self.otter.holt.x,
                    self.otter.holt.y,
                    self.otter.holes.len(),
                )
            } else {
                "Otter view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Otter: family marks {} (\" toggles; watch the dawn romp, stand in the wake, tour the fishing holes).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Otter tick (see `otter.rs`): the family
    /// over the final water, flora, flame,
    /// terrain, ice, and frogs of the tick,
    /// after the bat colony and before the
    /// Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_otter(&mut self) {
        if self.state != GameState::Playing
            || !OtterEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_otter();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Foxes on the bank and owls overhead are
        // the holt's predators; the engine only
        // scatters for one waiting at the holt.
        let mut predators: Vec<Point> = self
            .fox
            .population
            .iter()
            .map(|fox| fox.pos)
            .collect();
        predators.extend(self.owl.population.iter().map(|owl| owl.pos));
        let depth = self.water.depth.clone();
        let flow = self.water.flow.clone();
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let mut frogs = vec![0u8; depth.len()];
        for frog in &self.frog.population {
            let idx = usize::from(frog.pos.y) * usize::from(self.width)
                + usize::from(frog.pos.x);
            if let Some(cell) = frogs.get_mut(idx) {
                *cell = cell.saturating_add(1);
            }
        }
        let fields = OtterFields {
            depth: &depth,
            flow: &flow,
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            frogs: &frogs,
        };
        let events = self.otter.on_tick(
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
                OtterEvent::Founded {
                    adults,
                    yearlings,
                    pups,
                } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "An otter family founded its holt on the bank: {adults} adults, {yearlings} yearlings, {pups} pups; swim lanes already lead to the fishing holes, and a mud slide shines down the slope"
                        ),
                    );
                },
                OtterEvent::Romp { out } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 0,
                        detail: u8::try_from(out.min(15)).unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦦 ROMP".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "The otters are pouring out for a romp: {out} out so far; quiet company in the watch ring witnesses it"
                        ),
                    );
                },
                OtterEvent::RainRun { fish } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "Rain brought the fish up ({fish} thick patches): the family is fishing in the wet and loving it"
                        ),
                    );
                },
                OtterEvent::IceLocked { locked } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "Ice sealed {locked} fishing hole(s); the family keeps one breathing hole open and fishes through it"
                        ),
                    );
                },
                OtterEvent::FirstSlide { slides } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 0,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "A pup shot down the mud slide with a splash ({slides} slide(s) this run)"
                        ),
                    );
                },
                OtterEvent::Weaned { out } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 0,
                        detail: u8::try_from(out.min(15)).unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "A young otter weaned and joined the fishing: {out} out now"
                        ),
                    );
                },
                OtterEvent::Alarm { alarms } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🦦 SCATTERED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "The family scattered into the holt ({alarms} alarm(s) this run); they will pour out again when it is quiet"
                        ),
                    );
                },
                OtterEvent::Witness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Otter {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦦 WITNESSED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "Witnessed the romp in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                OtterEvent::Splashed { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Otter {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦦 SPLASHED +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "The otters splashed and played with you: +{points} points ({total} splashing(s) this run)"
                        ),
                    );
                },
                OtterEvent::LaneFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Otter {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦦 LANE FOLLOWED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "Followed a worn swim lane: {cells} cells, +{points} points ({total} lane(s) this run)"
                        ),
                    );
                },
                OtterEvent::HoleTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Otter {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🦦 CIRCUIT COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "Toured every fishing hole in one outing: the circuit is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                OtterEvent::Returned { outings } => {
                    self.emit_audio(AudioEvent::Otter {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Otter,
                        format!(
                            "The family ambled home to rest: {outings} outing(s) this run"
                        ),
                    );
                },
            }
        }
    }
}
