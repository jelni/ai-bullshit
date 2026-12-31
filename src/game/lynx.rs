//! Lynx Engine: the meadow finally has a
//! solitary cat.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot, full playtest example): the
//! board is crowded with prey and pack
//! hunters — rabbits nibbled 548 times and
//! bolted from five hunting foxes, foxes
//! pounced 32 times, deer grazed in herds,
//! and the new wolf pack chased 7 times
//! while scattered twice — but nothing
//! hunts alone, nothing ambushes from
//! cover, nothing caches a kill and returns
//! to it night after night, and the deep
//! winter snow that locked the frost engine
//! at 100% coverage slows every hunter on
//! the board alike. "lynx" appeared in zero
//! engine files. The pack owns the dusk;
//! no ear-tufted shadow owns the dawn.
//!
//! The Lynx Engine gives the land its cat:
//!
//! * **One resident, a rocky den, a circuit.**
//!   A single adult founds a den in the best
//!   rocky, covered, raised ground, claims a
//!   lookout rock for midday rest, marks a
//!   circuit of scrape posts it patrols on a
//!   crepuscular schedule, and picks ambush
//!   coverts where flora cover and the rabbit
//!   and deer engines' own animals run thick.
//!   Worn circuit paths connect den, lookout,
//!   posts, and coverts.
//! * **Ambush, not pursuit.** The lynx stalks
//!   slowly through flora to a covert, waits
//!   in cover, and pounces once — success
//!   leaves a kill cache it returns to feed
//!   from over several nights, failure sends
//!   it padding on. Foxes and badgers raid an
//!   unattended cache; the lynx drives them
//!   off by being there. Snowshoe paws move
//!   it fast over frost and snow where other
//!   hunters flounder, and winter hare hunts
//!   in deep snow are its best odds. It
//!   avoids the wolf pack's ground entirely:
//!   a wolf near a covert closes that covert,
//!   a wolf near the cat sends it home.
//! * **A seasonal household.** A mate visits
//!   in winter and courts along the circuit;
//!   kittens are denned in the rocks through
//!   spring and summer, playing at the den
//!   mouth while the resident hunts; in
//!   autumn the young disperse to the board's
//!   edge and are gone. Midday is lookout
//!   rest, storm and gale are shelter.
//! * **The verbs are witness, stand, follow,
//!   tour.** Quiet company in the watch ring
//!   witnesses a pounce, kitten play, or a
//!   cache feeding; standing at a fresh
//!   scrape reads the circuit's news; running
//!   the worn circuit paths pays by span; and
//!   touring every scrape post in one outing
//!   completes the circuit. Sprinting at the
//!   den, flame there, or a predator waiting
//!   there scatters the kittens in and drives
//!   the cat off its cache.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same den, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ambush coverts where prey runs thick.
pub const LYNX_COVERTS: u32 = 5;
/// Scrape posts around the territory circuit.
pub const LYNX_SCRAPE_POSTS: u32 = 6;
/// Sprinting head distance that scatters kittens.
pub const LYNX_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-den distance that scatters.
pub const LYNX_PREDATOR_RADIUS: u32 = 3;
/// Wolf distance that sends the cat home.
pub const LYNX_WOLF_RADIUS: u32 = 4;
/// Ticks the household stays in after a scatter.
pub const LYNX_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const LYNX_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const LYNX_WATCH_MIN: u32 = 4;
pub const LYNX_WATCH_MAX: u32 = 10;
/// Quiet ticks witnessing kitten play takes.
pub const LYNX_PLAY_TICKS: u32 = 40;
/// Points witnessing kitten play pays.
pub const LYNX_PLAY_POINTS: u32 = 10;
/// Quiet ticks witnessing a cache feeding takes.
pub const LYNX_CACHE_TICKS: u32 = 30;
/// Points witnessing a cache feeding pays.
pub const LYNX_CACHE_POINTS: u32 = 10;
/// Fresh-scrape ticks reading the news takes.
pub const LYNX_SCRAPE_TICKS: u32 = 25;
/// Points standing at a fresh scrape pays.
pub const LYNX_SCRAPE_POINTS: u32 = 8;
/// Scrape strength that counts as fresh.
pub const LYNX_SCRAPE_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const LYNX_WITNESS_COOLDOWN: u32 = 600;
/// Circuit wear that counts as a worn path.
pub const LYNX_CIRCUIT_MIN: u8 = 4;
/// Worn cells a followed circuit must span.
pub const LYNX_CIRCUIT_FOLLOW_MIN: u32 = 8;
/// Points completing the scrape-post tour pays.
pub const LYNX_TOUR_POINTS: u32 = 12;
/// Points witnessing a pounce pays.
pub const LYNX_POUNCE_POINTS: u32 = 14;
/// How far from the den the circuit reaches.
pub const LYNX_TERRITORY_RADIUS: u32 = 22;
/// Hunger (0..=100) at which the cat must hunt.
pub const LYNX_HUNGER_HUNT: u32 = 35;
/// Hunger one cache feeding takes off.
pub const LYNX_HUNGER_FEED: u32 = 25;
/// Frost/snow thickness snowshoe paws need.
pub const LYNX_SNOWSHOE_MIN: u8 = 3;
/// Ticks stalking in cover before the pounce.
pub const LYNX_STALK_TICKS: u32 = 24;
/// Ticks one cache feeding bout takes.
pub const LYNX_FEED_TICKS: u32 = 50;

/// What the household is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum LynxState {
    /// No den founded yet.
    #[default]
    Searching,
    /// Midday rest on the lookout rock.
    Resting,
    /// Walking the scrape-post circuit.
    Patrolling,
    /// Stalking through cover to a covert.
    Stalking,
    /// Feeding from the kill cache.
    Feeding,
    /// Kittens playing at the den mouth.
    Playing,
    /// The mate is visiting and courting.
    Courting,
    /// Padding home.
    Returning,
    /// Scattered in after an alarm.
    Scattered,
    /// Sheltering in the rocks from storm/gale.
    Sheltering,
}

impl LynxState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a den",
            Self::Resting => "resting on the lookout rock",
            Self::Patrolling => "patrolling the scrape circuit",
            Self::Stalking => "stalking through cover",
            Self::Feeding => "feeding from the cache",
            Self::Playing => "kittens playing at the den",
            Self::Courting => "courting along the circuit",
            Self::Returning => "padding home",
            Self::Scattered => "scattered into the rocks",
            Self::Sheltering => "sheltering from the storm",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Resting => "resting",
            Self::Patrolling => "patrolling",
            Self::Stalking => "stalking",
            Self::Feeding => "feeding",
            Self::Playing => "playing",
            Self::Courting => "courting",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Sheltering => "sheltering",
        }
    }
}

/// A household member's place in it.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum LynxRole {
    /// The one resident adult; owns the circuit.
    #[default]
    Resident,
    /// The winter visitor; courts, then leaves.
    Mate,
    /// This year's kitten, denned in the rocks.
    Kitten,
    /// Last year's young, leaving in autumn.
    Disperser,
}

impl LynxRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resident => "resident",
            Self::Mate => "mate",
            Self::Kitten => "kitten",
            Self::Disperser => "disperser",
        }
    }
}

/// What one lynx is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum LynxMood {
    /// In or at the den.
    #[default]
    Home,
    /// Walking to the next scrape post.
    Patrolling,
    /// Creeping through flora to a covert.
    Stalking,
    /// Waiting in cover, ears up.
    Waiting,
    /// Eating from the kill cache.
    Feeding,
    /// Kitten play at the den mouth.
    Playing,
    /// Resting on the lookout rock.
    Resting,
    /// Padding home, or away for good.
    Returning,
}

/// One lynx: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Lynx {
    pub role: LynxRole,
    pub mood: LynxMood,
    pub pos: Point,
    pub target: Point,
    /// Out of the den right now.
    pub out: bool,
    /// Ticks left waiting, feeding, or playing.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for Lynx {
    fn default() -> Self {
        Self {
            role: LynxRole::Resident,
            mood: LynxMood::Home,
            pos: Point::default(),
            target: Point::default(),
            out: false,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one lynx tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct LynxFields<'a> {
    /// Flora density per cell (stalking cover).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (rocky high ground).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost Engine).
    pub ice: &'a [u8],
    /// Water depth per cell (the cat stays dry).
    pub depth: &'a [u8],
    /// Rabbit + deer animals per cell, from
    /// those engines' own populations.
    pub prey_animals: &'a [u8],
}

impl LynxFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.prey_animals.get(idx).copied().unwrap_or(0),
        )
    }

    /// Prey density a cell offers the cat:
    /// stalking flora to hide in, broken rocky
    /// terrain, and actual rabbits and deer;
    /// deep water and flame hold nothing.
    fn prey(&self, idx: usize) -> u32 {
        let (flora, flame, level, _ice, depth, animals) =
            self.at(idx);
        if flame > 0 || depth >= 3 {
            return 0;
        }
        u32::from(flora)
            + u32::from(level) * 5
            + u32::from(animals) * 90
    }
}

/// Whether the cat walks in this weather:
/// storm and gale send it into the rocks;
/// rain, snow, and fog are hunting weather.
#[must_use]
pub const fn lynx_comes_out(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Whether scrapes stay fresh: fog, rain, and
/// snowfall hold the scent in the scrape.
#[must_use]
pub const fn lynx_scrape_holds(front: Front) -> bool {
    matches!(front, Front::Fog | Front::Rain | Front::Snowfall)
}

/// Cells the cat covers in one tick on this
/// ground: snowshoe paws float over frost and
/// snow, so deep snow is fast ground for the
/// lynx alone.
#[must_use]
pub const fn lynx_snow_speed(ice: u8, front: Front) -> u32 {
    if ice >= LYNX_SNOWSHOE_MIN
        || matches!(front, Front::Snowfall | Front::Frost)
    {
        2
    } else {
        1
    }
}

/// Points for running a worn circuit path:
/// span, plus deepest wear trusted, capped so
/// one path cannot outpay a level.
#[must_use]
pub const fn lynx_circuit_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Household shape for a seed and season: the
/// resident always, a visiting mate in winter,
/// kittens denned in spring and summer, and
/// dispersing young in autumn.
#[must_use]
pub const fn lynx_household(
    seed: u64,
    season: Season,
) -> (u8, u8, u8, u8) {
    let resident = 1;
    let mate = match season {
        Season::Winter => 1,
        _ => 0,
    };
    let kittens = match season {
        Season::Spring | Season::Summer => {
            2 + (hash(seed, 37) % 3) as u8
        },
        _ => 0,
    };
    let dispersers = match season {
        Season::Autumn => 1 + (hash(seed, 41) % 2) as u8,
        _ => 0,
    };
    (resident, mate, kittens, dispersers)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the cat's
/// only dice: same ground, same den.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the lynx engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LynxEvent {
    /// The resident founded its den and circuit.
    Founded {
        mate: u8,
        kittens: u8,
        dispersers: u8,
    },
    /// A crepuscular outing began.
    Outing { out: u32 },
    /// The resident completed the full circuit.
    PatrolComplete { patrols: u32 },
    /// A pounce landed; a kill cache was left.
    Kill { kills: u32, cache: u32 },
    /// Quiet company witnessed the pounce.
    PounceWitness { points: u32, total: u32 },
    /// A feeding bout finished at the cache.
    CacheFed { feedings: u32, left: u32 },
    /// Quiet company witnessed a cache feeding.
    CacheWitness { points: u32, total: u32 },
    /// Scavengers raided the unattended cache.
    CacheRaided { raids: u32, left: u32 },
    /// The mate arrived for the winter visit.
    MateVisit { courtships: u32 },
    /// The pair courted along the circuit.
    Courtship { courtships: u32 },
    /// Kittens were born in the rocky den.
    KittensBorn { kittens: u32 },
    /// Quiet company witnessed kitten play.
    PlayWitness { points: u32, total: u32 },
    /// A young lynx dispersed off the board.
    Dispersed { dispersals: u32 },
    /// The household scattered into the rocks.
    Alarm { alarms: u32 },
    /// A wolf came near; the cat gave ground.
    WolfAvoided { avoidances: u32 },
    /// Standing at a fresh scrape, news read.
    ScrapeRead { points: u32, total: u32 },
    /// A worn circuit path run and paid.
    CircuitRun {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// Every scrape post toured in one outing.
    PostTour { points: u32, total: u32 },
    /// The cat padded home to rest.
    Returned { outings: u32 },
}

/// The household's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/outing/tour/court latches, like neighbouring engines"
)]
#[serde(default)]
pub struct LynxEngine {
    /// Lynx marks visible (`6` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the den has been founded.
    pub founded: bool,
    /// The rocky den cell.
    pub den: Point,
    /// Lookout rock for midday rest.
    pub lookout: Point,
    /// Ambush coverts, prey-rich cells.
    pub coverts: Vec<Point>,
    /// Scrape posts on the territory circuit.
    pub posts: Vec<Point>,
    /// The household itself.
    pub household: Vec<Lynx>,
    /// Circuit-path wear 0..=9 per cell.
    pub circuit: Vec<u8>,
    /// Scrape freshness 0..=9 per cell.
    pub scrape: Vec<u8>,
    /// Prey density 0..=255 per cell.
    pub prey: Vec<u8>,
    /// Paw tracks in snow 0..=9 per cell.
    pub tracks: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The household's state as of the last tick.
    pub state: LynxState,
    /// Lynx out of the den as of the last tick.
    pub out: u32,
    /// Resident hunger 0..=100; drives hunting.
    pub hunger: u32,
    /// Kill cache: where it lies and how many
    /// feedings remain in it.
    pub cache_pos: Point,
    pub cache_amount: u32,
    /// Next scrape post on the patrol schedule.
    pub circuit_index: u32,
    /// Scrape posts visited this outing (resident).
    pub posts_visited: u32,
    /// Whether scrape weather is holding scent.
    pub scrape_holds: bool,
    /// Whether the resident is on snowshoe ground.
    pub snowshoe: bool,
    /// Ticks the household stays in after a scatter.
    pub hide_ticks: u32,
    /// Scrape freshness on the head last tick.
    pub head_scrape: u8,
    /// Quiet kitten-play ticks kept in the ring.
    pub play_ticks: u32,
    /// Quiet cache-feeding ticks kept in the ring.
    pub cache_ticks: u32,
    /// Fresh-scrape ticks kept standing.
    pub scrape_ticks: u32,
    /// Worn cells spanned by the current circuit
    /// running, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Scrape posts visited this outing, bitmask.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub patrols: u32,
    pub scrapes: u64,
    pub stalks: u64,
    pub pounces: u64,
    pub snow_pounces: u64,
    pub kills: u64,
    pub escapes: u64,
    pub cache_feedings: u64,
    pub kitten_feedings: u64,
    pub cache_raids: u32,
    pub kitten_plays: u64,
    pub courtships: u32,
    pub mate_visits: u32,
    pub litters: u32,
    pub dispersals: u32,
    pub wolf_avoidances: u32,
    pub driven_off: u32,
    pub alarms: u32,
    pub pounce_witnesses: u32,
    pub pounce_points: u32,
    pub play_witnesses: u32,
    pub play_points: u32,
    pub cache_witnesses: u32,
    pub cache_points: u32,
    pub scrape_reads: u32,
    pub scrape_points: u32,
    pub circuit_runs: u32,
    pub circuit_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub peak_out: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    outing_latched: bool,
    court_ticks: u32,
    court_latched: bool,
    play_cooldown: u32,
    cache_cooldown: u32,
    scrape_cooldown: u32,
    alarm_cooldown: u32,
    raid_cooldown: u32,
    wolf_cooldown: u32,
}

impl Default for LynxEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            den: Point::default(),
            lookout: Point::default(),
            coverts: Vec::new(),
            posts: Vec::new(),
            household: Vec::new(),
            circuit: Vec::new(),
            scrape: Vec::new(),
            prey: Vec::new(),
            tracks: Vec::new(),
            generated: false,
            head: Point::default(),
            state: LynxState::Searching,
            out: 0,
            hunger: 55,
            cache_pos: Point::default(),
            cache_amount: 0,
            circuit_index: 0,
            posts_visited: 0,
            scrape_holds: false,
            snowshoe: false,
            hide_ticks: 0,
            head_scrape: 0,
            play_ticks: 0,
            cache_ticks: 0,
            scrape_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            outings: 0,
            patrols: 0,
            scrapes: 0,
            stalks: 0,
            pounces: 0,
            snow_pounces: 0,
            kills: 0,
            escapes: 0,
            cache_feedings: 0,
            kitten_feedings: 0,
            cache_raids: 0,
            kitten_plays: 0,
            courtships: 0,
            mate_visits: 0,
            litters: 0,
            dispersals: 0,
            wolf_avoidances: 0,
            driven_off: 0,
            alarms: 0,
            pounce_witnesses: 0,
            pounce_points: 0,
            play_witnesses: 0,
            play_points: 0,
            cache_witnesses: 0,
            cache_points: 0,
            scrape_reads: 0,
            scrape_points: 0,
            circuit_runs: 0,
            circuit_points: 0,
            tours: 0,
            tour_points: 0,
            peak_out: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            outing_latched: false,
            court_ticks: 0,
            court_latched: false,
            play_cooldown: 0,
            cache_cooldown: 0,
            scrape_cooldown: 0,
            alarm_cooldown: 0,
            raid_cooldown: 0,
            wolf_cooldown: 0,
        }
    }
}

impl LynxEngine {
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
            && self.circuit.len() == self.cells()
            && !self.circuit.is_empty()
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
        self.circuit = vec![0; cells];
        self.scrape = vec![0; cells];
        self.prey = vec![0; cells];
        self.tracks = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.circuit.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn circuit_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.circuit.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn scrape_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.scrape.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn prey_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.prey.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn tracks_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.tracks.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_den(&self, point: Point) -> bool {
        self.founded
            && point.x == self.den.x
            && point.y == self.den.y
    }

    #[must_use]
    pub const fn is_lookout(&self, point: Point) -> bool {
        self.founded
            && point.x == self.lookout.x
            && point.y == self.lookout.y
    }

    #[must_use]
    pub fn is_covert(&self, point: Point) -> bool {
        self.coverts.contains(&point)
    }

    #[must_use]
    pub fn is_post(&self, point: Point) -> bool {
        self.posts.contains(&point)
    }

    /// Whether a kill cache still lies here.
    #[must_use]
    pub const fn is_cache(&self, point: Point) -> bool {
        self.cache_amount > 0
            && point.x == self.cache_pos.x
            && point.y == self.cache_pos.y
    }

    /// The resident's cell, out or in.
    #[must_use]
    pub fn resident_pos(&self) -> Point {
        self.household
            .iter()
            .find(|lynx| lynx.role == LynxRole::Resident)
            .map_or(self.den, |lynx| lynx.pos)
    }

    /// Whether the resident is out right now.
    #[must_use]
    pub fn resident_out(&self) -> bool {
        self.household
            .iter()
            .any(|lynx| lynx.role == LynxRole::Resident && lynx.out)
    }

    /// The lynx on a cell, if any is out there.
    #[must_use]
    pub fn lynx_at(&self, point: Point) -> Option<LynxRole> {
        self.household
            .iter()
            .find(|lynx| lynx.out && lynx.pos == point)
            .map(|lynx| lynx.role)
    }

    /// Resident / mate / kittens / dispersers.
    #[must_use]
    pub fn household_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0, 0, 0, 0);
        for lynx in &self.household {
            match lynx.role {
                LynxRole::Resident => counts.0 += 1,
                LynxRole::Mate => counts.1 += 1,
                LynxRole::Kitten => counts.2 += 1,
                LynxRole::Disperser => counts.3 += 1,
            }
        }
        counts
    }

    /// Worn circuit-path cells across the board.
    #[must_use]
    pub fn circuit_cells(&self) -> u32 {
        u32::try_from(
            self.circuit
                .iter()
                .filter(|&&wear| wear >= LYNX_CIRCUIT_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells currently fresh with scrape scent.
    #[must_use]
    pub fn scrape_cells(&self) -> u32 {
        u32::try_from(
            self.scrape
                .iter()
                .filter(|&&fresh| fresh >= LYNX_SCRAPE_FRESH)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage circuit wear directly (tests, staged
    /// playtests, screenshot).
    pub fn set_circuit(&mut self, point: Point, wear: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.circuit.get_mut(idx)
        {
            *cell = wear.min(9);
        }
    }

    /// Stage scrape freshness directly (tests).
    pub fn set_scrape(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.scrape.get_mut(idx)
        {
            *cell = fresh.min(9);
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

    /// Found the den in the best rocky ground:
    /// raised, flora-covered, dry, no flame,
    /// prey within reach. The lookout is the
    /// highest rock nearby, coverts go where
    /// prey and cover run thickest, scrape
    /// posts ring the territory already fresh,
    /// and generations of circuit paths connect
    /// them all. Best-site fallback keeps any
    /// board habitable, meadow or no meadow.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: den, lookout, coverts, posts, paths, prey, household"
    )]
    fn found(&mut self, season: Season, fields: LynxFields<'_>) {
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
            let (flora, flame, level, _ice, depth, _animals) =
                fields.at(idx);
            let cover = if flora >= 80 { 40 } else { 0 };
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
            // Rocky: terrain level weighs double
            // for a cat that dens in stone.
            let score = i64::from(flora)
                + cover
                + i64::from(level) * 16
                - edge
                - i64::from(depth) * 160
                - i64::from(flame) * 200
                + i64::try_from(hash(self.seed, idx) % 17)
                    .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best_idx = idx;
            }
        }
        self.den = self.point_at(best_idx);
        self.founded = true;
        self.prev_season = Some(season);
        // Prey field from the land itself.
        for idx in 0..cells.min(self.prey.len()) {
            let prey = fields.prey(idx);
            self.prey[idx] =
                u8::try_from(prey.min(255)).unwrap_or(255);
        }
        // Lookout: the highest dry rock within
        // reach of the den, distinct from it.
        let mut lookout = self.clamp_interior(
            i32::from(self.den.x) + 3,
            i32::from(self.den.y) - 2,
        );
        let mut lookout_score = i64::MIN;
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || point == self.den
                || manhattan(point, self.den) > 10
            {
                continue;
            }
            let (_flora, flame, level, _ice, depth, _a) =
                fields.at(idx);
            if flame > 0 || depth >= 3 {
                continue;
            }
            let score = i64::from(level) * 20
                - i64::from(manhattan(point, self.den)) * 3
                + i64::try_from(hash(self.seed, idx) % 11)
                    .unwrap_or(0);
            if score > lookout_score {
                lookout_score = score;
                lookout = point;
            }
        }
        self.lookout = lookout;
        // Coverts: thickest prey under cover,
        // spread apart, inside the territory
        // reach; a ring around the den on a
        // bare board.
        let mut ranked: Vec<(i64, Point)> = Vec::new();
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || manhattan(point, self.den) < 4
                || manhattan(point, self.den)
                    > LYNX_TERRITORY_RADIUS
            {
                continue;
            }
            let (_flora, flame, _level, _ice, depth, _a) =
                fields.at(idx);
            if flame > 0 || depth >= 3 {
                continue;
            }
            let score = i64::from(fields.prey(idx))
                - i64::from(manhattan(point, self.den)) * 2
                + i64::try_from(hash(self.seed, idx) % 23)
                    .unwrap_or(0);
            ranked.push((score, point));
        }
        ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        for &(_score, point) in &ranked {
            if self.coverts.len() >= LYNX_COVERTS as usize {
                break;
            }
            if self
                .coverts
                .iter()
                .all(|&covert| manhattan(covert, point) >= 5)
            {
                self.coverts.push(point);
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
            if self.coverts.len() >= LYNX_COVERTS as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.den.x) + dx,
                i32::from(self.den.y) + dy,
            );
            if !self.coverts.contains(&spot) {
                self.coverts.push(spot);
            }
        }
        // Scrape posts: the circuit itself, fresh
        // from the first day.
        for &(dx, dy) in &ring {
            if self.posts.len() >= LYNX_SCRAPE_POSTS as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.den.x) + dx * 3 / 2,
                i32::from(self.den.y) + dy * 3 / 2,
            );
            if !self.posts.contains(&spot) {
                self.posts.push(spot);
            }
        }
        // Generations-old circuit paths wear
        // faintly post to post, den to lookout,
        // and den to coverts; scrapes already
        // fresh on the ring.
        let posts = self.posts.clone();
        for pair in posts.windows(2) {
            self.wear_line(pair[0], pair[1], LYNX_CIRCUIT_MIN);
        }
        if posts.len() > 2 {
            self.wear_line(
                *posts.last().unwrap_or(&self.den),
                posts[0],
                LYNX_CIRCUIT_MIN,
            );
        }
        self.wear_line(self.den, self.lookout, LYNX_CIRCUIT_MIN);
        let coverts = self.coverts.clone();
        for covert in coverts {
            self.wear_line(self.den, covert, LYNX_CIRCUIT_MIN);
        }
        for post in &posts {
            self.paint_scrape(*post, 9);
        }
        self.paint_scrape(self.den, 7);
        self.paint_scrape(self.lookout, 7);
        let (resident, mate, kittens, dispersers) =
            lynx_household(self.seed, season);
        let mut roles = Vec::new();
        roles.extend(std::iter::repeat_n(
            LynxRole::Resident,
            usize::from(resident),
        ));
        roles.extend(std::iter::repeat_n(
            LynxRole::Mate,
            usize::from(mate),
        ));
        roles.extend(std::iter::repeat_n(
            LynxRole::Kitten,
            usize::from(kittens),
        ));
        roles.extend(std::iter::repeat_n(
            LynxRole::Disperser,
            usize::from(dispersers),
        ));
        self.household = roles
            .into_iter()
            .map(|role| Lynx {
                role,
                mood: LynxMood::Home,
                pos: self.den,
                target: self.den,
                out: false,
                busy_ticks: 0,
                picks: 0,
            })
            .collect();
        if mate > 0 {
            self.mate_visits = self.mate_visits.saturating_add(1);
        }
        if kittens > 0 {
            self.litters = self.litters.saturating_add(1);
        }
    }

    /// Wear a straight-ish circuit path between
    /// two cells up to at least `wear`.
    fn wear_line(&mut self, from: Point, to: Point, wear: u8) {
        let mut pos = from;
        for _ in 0..256 {
            if let Some(idx) = self.index(pos)
                && let Some(cell) = self.circuit.get_mut(idx)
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

    /// Paint a scrape: fresh on the cell itself,
    /// weaker on the ring it drifts over.
    fn paint_scrape(&mut self, center: Point, strength: u8) {
        for (dx, dy, level) in [
            (0, 0, strength),
            (1, 0, strength.saturating_sub(2)),
            (-1, 0, strength.saturating_sub(2)),
            (0, 1, strength.saturating_sub(2)),
            (0, -1, strength.saturating_sub(2)),
            (1, 1, strength.saturating_sub(4)),
            (-1, 1, strength.saturating_sub(4)),
            (1, -1, strength.saturating_sub(4)),
            (-1, -1, strength.saturating_sub(4)),
        ] {
            let cell = self.clamp_interior(
                i32::from(center.x) + dx,
                i32::from(center.y) + dy,
            );
            if let Some(idx) = self.index(cell)
                && let Some(scrape) = self.scrape.get_mut(idx)
            {
                *scrape = (*scrape).max(level);
            }
        }
    }

    /// Pick an ambush covert: thick prey under
    /// cover, rotating by picks, and never one
    /// the wolf pack is standing on — a covert
    /// with a wolf near it is closed ground.
    fn pick_covert(
        &self,
        lynx: &Lynx,
        wolves: &[Point],
        fields: LynxFields<'_>,
    ) -> Point {
        if self.coverts.is_empty() {
            return self.den;
        }
        let mut best = self.coverts[0];
        let mut best_score = i64::MIN;
        for (i, &covert) in self.coverts.iter().enumerate() {
            let prey = i64::from(self.prey_at(covert));
            let rotation = if usize::try_from(lynx.picks)
                .unwrap_or(0)
                % self.coverts.len()
                == i
            {
                40
            } else {
                0
            };
            let flame = self
                .index(covert)
                .map_or(0, |idx| fields.at(idx).1);
            if flame > 0 {
                continue;
            }
            let wolf_near = wolves
                .iter()
                .any(|&wolf| manhattan(wolf, covert) <= 8);
            let score = prey + rotation
                - i64::from(manhattan(covert, lynx.pos)) * 2
                - if wolf_near { 500 } else { 0 }
                + i64::try_from(
                    hash(
                        self.seed
                            ^ u64::from(lynx.picks).wrapping_mul(131),
                        i,
                    ) % 13,
                )
                .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = covert;
            }
        }
        best
    }

    /// Move one household member toward its
    /// target, wearing the circuit and leaving
    /// paw tracks on snow. Returns arrival.
    fn pad_toward(
        &mut self,
        i: usize,
        steps: u32,
        front: Front,
        fields: LynxFields<'_>,
    ) -> bool {
        for _ in 0..steps {
            let pos = self.household[i].pos;
            let target = self.household[i].target;
            if pos == target {
                return true;
            }
            let next = step_toward(pos, target);
            self.household[i].pos = next;
            if let Some(idx) = self.index(next) {
                if let Some(cell) = self.circuit.get_mut(idx)
                    && (*cell > 0 || self.ticks.is_multiple_of(4))
                {
                    *cell = cell.saturating_add(1).min(9);
                }
                let ice = fields.at(idx).3;
                if (ice >= LYNX_SNOWSHOE_MIN
                    || matches!(
                        front,
                        Front::Snowfall | Front::Frost
                    ))
                    && let Some(track) = self.tracks.get_mut(idx)
                {
                    *track = track.saturating_add(3).min(9);
                }
            }
            if self.is_post(next) {
                self.paint_scrape(next, 9);
            }
        }
        self.household[i].pos == self.household[i].target
    }

    /// Seasonal household turns: the mate
    /// arrives in winter and leaves in spring
    /// as kittens are born in the rocks;
    /// kittens grow through summer and disperse
    /// in autumn; winter is the resident alone
    /// again until the mate returns.
    #[expect(
        clippy::too_many_lines,
        reason = "one turn: mate, kittens, dispersal"
    )]
    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<LynxEvent>,
    ) {
        match season {
            Season::Winter => {
                self.household.retain(|lynx| {
                    matches!(
                        lynx.role,
                        LynxRole::Resident | LynxRole::Mate
                    )
                });
                if self.household_counts().1 == 0 {
                    self.household.push(Lynx {
                        role: LynxRole::Mate,
                        mood: LynxMood::Home,
                        pos: self.den,
                        target: self.den,
                        out: false,
                        busy_ticks: 0,
                        picks: 0,
                    });
                    self.mate_visits =
                        self.mate_visits.saturating_add(1);
                    self.court_latched = false;
                    events.push(LynxEvent::MateVisit {
                        courtships: self.courtships,
                    });
                }
            },
            Season::Spring => {
                self.household.retain(|lynx| {
                    lynx.role == LynxRole::Resident
                });
                let kittens =
                    2 + (hash(self.seed, 37) % 3) as u32;
                for _ in 0..kittens {
                    self.household.push(Lynx {
                        role: LynxRole::Kitten,
                        mood: LynxMood::Home,
                        pos: self.den,
                        target: self.den,
                        out: false,
                        busy_ticks: 0,
                        picks: 0,
                    });
                }
                self.litters = self.litters.saturating_add(1);
                events.push(LynxEvent::KittensBorn { kittens });
            },
            Season::Summer => {
                // Kittens denned through spring are
                // still here; a summer founding
                // already seeded them.
                if self.household_counts().2 == 0
                    && self.household_counts().3 == 0
                {
                    let kittens =
                        2 + (hash(self.seed, 37) % 3) as u32;
                    for _ in 0..kittens {
                        self.household.push(Lynx {
                            role: LynxRole::Kitten,
                            mood: LynxMood::Home,
                            pos: self.den,
                            target: self.den,
                            out: false,
                            busy_ticks: 0,
                            picks: 0,
                        });
                    }
                    self.litters =
                        self.litters.saturating_add(1);
                    events.push(LynxEvent::KittensBorn {
                        kittens,
                    });
                }
            },
            Season::Autumn => {
                self.household.retain(|lynx| {
                    lynx.role != LynxRole::Mate
                });
                let mut young = 0u32;
                for lynx in &mut self.household {
                    if lynx.role == LynxRole::Kitten {
                        lynx.role = LynxRole::Disperser;
                        lynx.out = true;
                        lynx.mood = LynxMood::Returning;
                        lynx.busy_ticks = 0;
                        young += 1;
                    }
                }
                if young == 0
                    && self.household_counts().3 == 0
                {
                    let dispersers =
                        1 + (hash(self.seed, 41) % 2) as u32;
                    for _ in 0..dispersers {
                        self.household.push(Lynx {
                            role: LynxRole::Disperser,
                            mood: LynxMood::Returning,
                            pos: self.den,
                            target: self.den,
                            out: true,
                            busy_ticks: 0,
                            picks: 0,
                        });
                    }
                }
                // Dispersal targets: the board edge
                // farthest from the den, each young
                // cat its own way out.
                let den = self.den;
                let width = self.width;
                let height = self.height;
                for (i, lynx) in
                    self.household.iter_mut().enumerate()
                {
                    if lynx.role == LynxRole::Disperser {
                        let east = (i + usize::from(den.x))
                            .is_multiple_of(2);
                        lynx.target = Point {
                            x: if east {
                                width.saturating_sub(2).max(1)
                            } else {
                                1
                            },
                            y: if i.is_multiple_of(2) {
                                1
                            } else {
                                height.saturating_sub(2).max(1)
                            },
                        };
                    }
                }
            },
        }
    }

    /// One tick of the household: found the den,
    /// patrol the circuit at dawn and dusk,
    /// stalk and pounce from cover, feed from
    /// the cache over nights, rest at midday,
    /// and advance the verbs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: household, cache, verbs"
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
        wolves: &[Point],
        scavengers: &[Point],
        fields: LynxFields<'_>,
    ) -> Vec<LynxEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.circuit.len() != cells {
            self.circuit = vec![0; cells];
            self.scrape = vec![0; cells];
            self.prey = vec![0; cells];
            self.tracks = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.play_cooldown = self.play_cooldown.saturating_sub(1);
        self.cache_cooldown = self.cache_cooldown.saturating_sub(1);
        self.scrape_cooldown =
            self.scrape_cooldown.saturating_sub(1);
        self.alarm_cooldown = self.alarm_cooldown.saturating_sub(1);
        self.raid_cooldown = self.raid_cooldown.saturating_sub(1);
        self.wolf_cooldown = self.wolf_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        let _ = front_intensity;
        // Hunger always climbs; cache feedings
        // bring it back down. A fed cat rests.
        if self.ticks.is_multiple_of(24) {
            self.hunger = (self.hunger + 1).min(100);
        }

        if !self.founded {
            self.found(season, fields);
            let (_resident, mate, kittens, dispersers) =
                self.household_counts();
            events.push(LynxEvent::Founded {
                mate: u8::try_from(mate).unwrap_or(0),
                kittens: u8::try_from(kittens).unwrap_or(0),
                dispersers: u8::try_from(dispersers)
                    .unwrap_or(0),
            });
        } else if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, &mut events);
        }

        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            match phase {
                SunPhase::Dawn | SunPhase::Dusk => {
                    // A new crepuscular outing: fresh
                    // tour latch, fresh circuit walk.
                    self.tour_mask = 0;
                    self.tour_done = false;
                    self.posts_visited = 0;
                    self.court_latched = false;
                },
                SunPhase::Day => {
                    if self.outing_latched {
                        self.outings =
                            self.outings.saturating_add(1);
                        events.push(LynxEvent::Returned {
                            outings: self.outings,
                        });
                        self.outing_latched = false;
                    }
                    self.tour_mask = 0;
                },
                SunPhase::Night => {},
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        let fair = lynx_comes_out(front);
        self.scrape_holds = lynx_scrape_holds(front);
        // Crepuscular: dawn and dusk are the
        // cat's hours; night hunts only when
        // hungry or a cache waits; midday rests.
        let crepuscular =
            matches!(phase, SunPhase::Dawn | SunPhase::Dusk);
        let hungry = self.hunger >= LYNX_HUNGER_HUNT;
        let night_hunt = phase == SunPhase::Night
            && (hungry || self.cache_amount > 0);
        let active = fair
            && self.hide_ticks == 0
            && (crepuscular || night_hunt);
        let kitten_play = fair
            && self.hide_ticks == 0
            && matches!(season, Season::Spring | Season::Summer)
            && matches!(
                phase,
                SunPhase::Day | SunPhase::Dawn | SunPhase::Dusk
            );
        let den = self.den;
        let lookout = self.lookout;

        // Emergence: the resident pads out for
        // the outing, the mate with it in winter,
        // kittens to the den mouth to play,
        // dispersers away for good in autumn.
        if fair && self.hide_ticks == 0 {
            let mut newly = 0u32;
            for lynx in &mut self.household {
                if lynx.out {
                    continue;
                }
                let due = match lynx.role {
                    LynxRole::Resident => active,
                    LynxRole::Mate => {
                        active
                            || (phase == SunPhase::Night
                                && season == Season::Winter)
                    },
                    LynxRole::Kitten => kitten_play,
                    LynxRole::Disperser => {
                        season == Season::Autumn
                    },
                };
                if due {
                    lynx.out = true;
                    lynx.pos = den;
                    lynx.busy_ticks = 0;
                    lynx.mood = match lynx.role {
                        LynxRole::Kitten => LynxMood::Playing,
                        LynxRole::Disperser => {
                            LynxMood::Returning
                        },
                        _ => LynxMood::Patrolling,
                    };
                    if lynx.role != LynxRole::Disperser {
                        lynx.target = den;
                    }
                    newly += 1;
                }
            }
            if newly > 0 && active && !self.outing_latched {
                self.outing_latched = true;
                events.push(LynxEvent::Outing { out: newly });
            }
        }

        // Alarm: a sprinting head at the den, a
        // predator waiting there, or flame at the
        // den scatters the kittens in and drives
        // the cat off its cache. A sprint at the
        // cache itself drives it off the kill.
        let any_out = self.household.iter().any(|lynx| lynx.out);
        let flame_near = self
            .index(den)
            .map_or(0, |idx| fields.at(idx).1)
            > 0;
        let resident_feeding = self.household.iter().any(|lynx| {
            lynx.role == LynxRole::Resident
                && lynx.out
                && lynx.mood == LynxMood::Feeding
        });
        let scatter = any_out
            && (flame_near
                || (sprinting
                    && manhattan(head, den) <= LYNX_ALARM_RADIUS)
                || predators.iter().any(|&predator| {
                    manhattan(predator, den)
                        <= LYNX_PREDATOR_RADIUS
                })
                || (sprinting
                    && resident_feeding
                    && self.cache_amount > 0
                    && manhattan(head, self.cache_pos)
                        <= LYNX_ALARM_RADIUS));
        if scatter {
            if resident_feeding {
                self.driven_off =
                    self.driven_off.saturating_add(1);
            }
            for lynx in &mut self.household {
                if lynx.role != LynxRole::Disperser {
                    lynx.out = false;
                    lynx.mood = LynxMood::Home;
                    lynx.pos = den;
                    lynx.busy_ticks = 0;
                }
            }
            self.hide_ticks = LYNX_HIDE_TICKS;
            self.play_ticks = 0;
            self.cache_ticks = 0;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = LYNX_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(LynxEvent::Alarm {
                    alarms: self.alarms,
                });
            }
        }

        // Wolf avoidance: the pack is the one
        // thing a solitary cat never contests.
        // A wolf near the resident sends it home;
        // a wolf near its covert closes the covert
        // (see pick_covert).
        let resident_pos = self.resident_pos();
        if self.resident_out()
            && self.wolf_cooldown == 0
            && wolves.iter().any(|&wolf| {
                manhattan(wolf, resident_pos) <= LYNX_WOLF_RADIUS
            })
        {
            self.wolf_cooldown = LYNX_WITNESS_COOLDOWN;
            self.wolf_avoidances =
                self.wolf_avoidances.saturating_add(1);
            for lynx in &mut self.household {
                if lynx.role == LynxRole::Resident {
                    lynx.mood = LynxMood::Returning;
                    lynx.target = den;
                    lynx.busy_ticks = 0;
                }
            }
            events.push(LynxEvent::WolfAvoided {
                avoidances: self.wolf_avoidances,
            });
        }

        // Cache raiding: foxes and badgers take
        // from an unattended cache; a resident
        // feeding there drives them off by
        // presence alone.
        if self.cache_amount > 0
            && self.raid_cooldown == 0
            && manhattan(resident_pos, self.cache_pos) > 6
            && scavengers.iter().any(|&scavenger| {
                manhattan(scavenger, self.cache_pos) <= 2
            })
        {
            self.raid_cooldown = 300;
            self.cache_amount =
                self.cache_amount.saturating_sub(1);
            self.cache_raids = self.cache_raids.saturating_add(1);
            events.push(LynxEvent::CacheRaided {
                raids: self.cache_raids,
                left: self.cache_amount,
            });
        }

        // Household life.
        for i in 0..self.household.len() {
            if !self.household[i].out {
                continue;
            }
            let role = self.household[i].role;
            // Weather and midday call everyone in,
            // except dispersers, who are leaving
            // anyway, and kittens at play by day.
            if !fair && role != LynxRole::Disperser {
                self.household[i].mood = LynxMood::Returning;
                self.household[i].target = den;
            } else if phase == SunPhase::Day
                && role == LynxRole::Resident
                && self.household[i].mood != LynxMood::Resting
            {
                // Midday: rest on the lookout rock.
                self.household[i].mood = LynxMood::Resting;
                self.household[i].target = lookout;
            } else if phase == SunPhase::Day
                && role == LynxRole::Mate
            {
                self.household[i].mood = LynxMood::Returning;
                self.household[i].target = den;
            }
            let ice_here = self
                .index(self.household[i].pos)
                .map_or(0, |idx| fields.at(idx).3);
            let speed = lynx_snow_speed(ice_here, front);
            if role == LynxRole::Resident {
                self.snowshoe = speed > 1;
            }
            match self.household[i].mood {
                LynxMood::Home => {},
                LynxMood::Resting => {
                    if self.household[i].pos != lookout {
                        self.pad_toward(i, speed, front, fields);
                    } else if active {
                        // Dusk again: back to the circuit.
                        self.household[i].mood =
                            LynxMood::Patrolling;
                        self.household[i].target = den;
                    }
                },
                LynxMood::Returning => {
                    let arrived =
                        self.pad_toward(i, speed, front, fields);
                    if role == LynxRole::Disperser {
                        self.household[i].busy_ticks = self
                            .household[i]
                            .busy_ticks
                            .saturating_add(1);
                        let pos = self.household[i].pos;
                        let at_edge = pos.x <= 1
                            || pos.y <= 1
                            || pos.x + 2 >= self.width
                            || pos.y + 2 >= self.height;
                        if arrived
                            || (at_edge
                                && self.household[i].busy_ticks
                                    > 60)
                            || self.household[i].busy_ticks > 900
                        {
                            self.household[i].out = false;
                            self.household[i].mood =
                                LynxMood::Home;
                            self.dispersals =
                                self.dispersals.saturating_add(1);
                            events.push(LynxEvent::Dispersed {
                                dispersals: self.dispersals,
                            });
                        }
                    } else if arrived {
                        self.household[i].out = false;
                        self.household[i].mood = LynxMood::Home;
                    }
                },
                LynxMood::Playing => {
                    // Kittens wrestle at the den
                    // mouth, tumbling a cell or two
                    // out and back, then queue for
                    // another round.
                    let pos = self.household[i].pos;
                    if manhattan(pos, den) > 2 {
                        self.household[i].target = den;
                        self.pad_toward(i, 1, front, fields);
                    } else {
                        if self.household[i].busy_ticks == 0 {
                            self.household[i].busy_ticks = 90;
                            let offsets =
                                [(2, 0), (-2, 1), (1, -2), (0, 2)];
                            let (dx, dy) = offsets[usize::try_from(
                                self.household[i].picks,
                            )
                            .unwrap_or(0)
                                % offsets.len()];
                            self.household[i].target = self
                                .clamp_interior(
                                    i32::from(den.x) + dx,
                                    i32::from(den.y) + dy,
                                );
                        }
                        self.household[i].busy_ticks = self
                            .household[i]
                            .busy_ticks
                            .saturating_sub(1);
                        if self.ticks.is_multiple_of(6) {
                            self.pad_toward(i, 1, front, fields);
                        }
                        if self.household[i].busy_ticks == 0 {
                            self.kitten_plays =
                                self.kitten_plays.saturating_add(1);
                            self.household[i].picks = self
                                .household[i]
                                .picks
                                .saturating_add(1);
                        }
                    }
                    if !kitten_play && !active {
                        self.household[i].mood =
                            LynxMood::Returning;
                        self.household[i].target = den;
                    }
                },
                LynxMood::Patrolling => {
                    if role == LynxRole::Mate {
                        // The mate shadows the resident
                        // a few cells off, courting
                        // along the circuit.
                        let resident = self.resident_pos();
                        self.household[i].target = self
                            .clamp_interior(
                                i32::from(resident.x) + 2,
                                i32::from(resident.y) + 1,
                            );
                        if manhattan(
                            self.household[i].pos,
                            resident,
                        ) > 2
                        {
                            self.pad_toward(
                                i, speed, front, fields,
                            );
                        }
                        continue;
                    }
                    // Resident: the scheduled circuit.
                    // Hunger or an empty cache breaks
                    // the patrol for a covert or the
                    // cache; a fed cat walks it whole.
                    if self.cache_amount > 0
                        && (hungry || crepuscular)
                        && self.household[i].pos != self.cache_pos
                        && self.posts_visited
                            >= u32::try_from(self.posts.len())
                                .unwrap_or(0)
                    {
                        self.household[i].mood = LynxMood::Feeding;
                        self.household[i].target = self.cache_pos;
                        self.household[i].busy_ticks = 0;
                        continue;
                    }
                    if hungry
                        && self.cache_amount == 0
                        && self.posts_visited >= 2
                    {
                        let lynx = self.household[i];
                        self.household[i].target =
                            self.pick_covert(&lynx, wolves, fields);
                        self.household[i].mood = LynxMood::Stalking;
                        self.household[i].busy_ticks = 0;
                        self.stalks = self.stalks.saturating_add(1);
                        continue;
                    }
                    if self.posts.is_empty() {
                        self.household[i].target = lookout;
                        self.pad_toward(i, speed, front, fields);
                        continue;
                    }
                    let post = self.posts[usize::try_from(
                        self.circuit_index,
                    )
                    .unwrap_or(0)
                        % self.posts.len()];
                    self.household[i].target = post;
                    if self.household[i].pos == post {
                        // Scrape the post fresh and walk
                        // on to the next on schedule.
                        self.paint_scrape(post, 9);
                        self.scrapes =
                            self.scrapes.saturating_add(1);
                        self.posts_visited =
                            self.posts_visited.saturating_add(1);
                        self.circuit_index =
                            self.circuit_index.saturating_add(1);
                        if self.posts_visited
                            >= u32::try_from(self.posts.len())
                                .unwrap_or(0)
                        {
                            self.patrols =
                                self.patrols.saturating_add(1);
                            events.push(
                                LynxEvent::PatrolComplete {
                                    patrols: self.patrols,
                                },
                            );
                            self.posts_visited = 0;
                            // Circuit walked: feed, hunt,
                            // or rest, by hunger.
                            if self.cache_amount > 0 {
                                self.household[i].mood =
                                    LynxMood::Feeding;
                                self.household[i].target =
                                    self.cache_pos;
                                self.household[i].busy_ticks = 0;
                            } else if hungry
                                || self.hunger >= 20
                            {
                                let lynx = self.household[i];
                                self.household[i].target = self
                                    .pick_covert(
                                        &lynx, wolves, fields,
                                    );
                                self.household[i].mood =
                                    LynxMood::Stalking;
                                self.household[i].busy_ticks = 0;
                                self.stalks =
                                    self.stalks.saturating_add(1);
                            } else {
                                self.household[i].mood =
                                    LynxMood::Resting;
                                self.household[i].target = lookout;
                            }
                        }
                    } else {
                        self.pad_toward(i, speed, front, fields);
                    }
                },
                LynxMood::Stalking => {
                    // Creep through flora: half pace
                    // in cover, full snowshoe pace on
                    // snow where prey flounders.
                    let covert = self.household[i].target;
                    if self.household[i].pos == covert {
                        self.household[i].mood = LynxMood::Waiting;
                        self.household[i].busy_ticks =
                            LYNX_STALK_TICKS;
                    } else if speed > 1
                        || self.ticks.is_multiple_of(2)
                    {
                        self.pad_toward(i, speed, front, fields);
                    }
                },
                LynxMood::Waiting => {
                    self.household[i].busy_ticks =
                        self.household[i].busy_ticks.saturating_sub(1);
                    if self.household[i].busy_ticks == 0 {
                        // The pounce: one leap, decided
                        // by prey, cover, and snow.
                        let covert = self.household[i].pos;
                        let density =
                            u64::from(self.prey_at(covert));
                        let cover = self
                            .index(covert)
                            .map_or(0, |idx| fields.at(idx).0);
                        let ice = self
                            .index(covert)
                            .map_or(0, |idx| fields.at(idx).3);
                        let snow = ice >= LYNX_SNOWSHOE_MIN
                            || matches!(
                                front,
                                Front::Snowfall | Front::Frost
                            );
                        self.pounces =
                            self.pounces.saturating_add(1);
                        if snow {
                            self.snow_pounces =
                                self.snow_pounces.saturating_add(1);
                        }
                        let luck = hash(
                            self.seed
                                ^ u64::from(
                                    self.household[i].picks,
                                )
                                .wrapping_mul(271),
                            usize::try_from(self.ticks / 16)
                                .unwrap_or(0)
                                + i,
                        ) % 100;
                        let chance = 25
                            + density / 8
                            + u64::from(cover) / 16
                            + if snow {
                                if season == Season::Winter {
                                    15
                                } else {
                                    8
                                }
                            } else {
                                0
                            }
                            + if hungry { 5 } else { 0 };
                        if luck < chance.min(88) {
                            // Kill: a cache is left here,
                            // feedings for nights to come.
                            self.kills =
                                self.kills.saturating_add(1);
                            self.cache_pos = covert;
                            self.cache_amount =
                                3 + u32::try_from(density / 96)
                                    .unwrap_or(0);
                            if let Some(idx) = self.index(covert)
                                && let Some(cell) =
                                    self.prey.get_mut(idx)
                            {
                                *cell = cell.saturating_sub(80);
                            }
                            events.push(LynxEvent::Kill {
                                kills: u32::try_from(
                                    self.kills
                                        .min(u64::from(u32::MAX)),
                                )
                                .unwrap_or(u32::MAX),
                                cache: self.cache_amount,
                            });
                            // Witnessed from the ring?
                            if !sprinting
                                && (LYNX_WATCH_MIN
                                    ..=LYNX_WATCH_MAX)
                                    .contains(&manhattan(
                                        head, covert,
                                    ))
                            {
                                self.pounce_witnesses = self
                                    .pounce_witnesses
                                    .saturating_add(1);
                                self.pounce_points = self
                                    .pounce_points
                                    .saturating_add(
                                        LYNX_POUNCE_POINTS,
                                    );
                                events.push(
                                    LynxEvent::PounceWitness {
                                        points: LYNX_POUNCE_POINTS,
                                        total:
                                            self.pounce_witnesses,
                                    },
                                );
                            }
                            self.household[i].mood =
                                LynxMood::Feeding;
                            self.household[i].target = covert;
                            self.household[i].busy_ticks = 0;
                        } else {
                            self.escapes =
                                self.escapes.saturating_add(1);
                            self.household[i].picks = self
                                .household[i]
                                .picks
                                .saturating_add(1);
                            // Pad on: another covert if
                            // still hungry, else the
                            // circuit resumes.
                            if hungry {
                                let lynx = self.household[i];
                                self.household[i].target = self
                                    .pick_covert(
                                        &lynx, wolves, fields,
                                    );
                                self.household[i].mood =
                                    LynxMood::Stalking;
                                self.stalks =
                                    self.stalks.saturating_add(1);
                            } else {
                                self.household[i].mood =
                                    LynxMood::Patrolling;
                            }
                        }
                    }
                },
                LynxMood::Feeding => {
                    if self.cache_amount == 0 {
                        self.household[i].mood =
                            LynxMood::Patrolling;
                        self.household[i].busy_ticks = 0;
                        continue;
                    }
                    if self.household[i].pos == self.cache_pos {
                        if self.household[i].busy_ticks == 0 {
                            self.household[i].busy_ticks =
                                LYNX_FEED_TICKS;
                        }
                        self.household[i].busy_ticks = self
                            .household[i]
                            .busy_ticks
                            .saturating_sub(1);
                        if self.household[i].busy_ticks == 0 {
                            // One feeding from the cache;
                            // the rest keeps for later
                            // nights. Kittens share when
                            // the den is near the kill.
                            self.cache_amount = self
                                .cache_amount
                                .saturating_sub(1);
                            self.cache_feedings = self
                                .cache_feedings
                                .saturating_add(1);
                            self.hunger = self
                                .hunger
                                .saturating_sub(LYNX_HUNGER_FEED);
                            if self.household_counts().2 > 0 {
                                self.kitten_feedings = self
                                    .kitten_feedings
                                    .saturating_add(1);
                            }
                            events.push(LynxEvent::CacheFed {
                                feedings: u32::try_from(
                                    self.cache_feedings
                                        .min(u64::from(u32::MAX)),
                                )
                                .unwrap_or(u32::MAX),
                                left: self.cache_amount,
                            });
                            // Fed: rest or patrol; the
                            // cache will be revisited
                            // when hunger climbs again.
                            if self.hunger < 20 {
                                self.household[i].mood =
                                    LynxMood::Resting;
                                self.household[i].target = lookout;
                            } else {
                                self.household[i].mood =
                                    LynxMood::Patrolling;
                            }
                        }
                    } else {
                        self.household[i].target = self.cache_pos;
                        self.pad_toward(i, speed, front, fields);
                    }
                },
            }
        }
        // Dispersed young are gone from the
        // household for good.
        self.household.retain(|lynx| {
            lynx.role != LynxRole::Disperser || lynx.out
        });

        // Courtship: the mate close along the
        // circuit for a stretch is a courtship.
        let mate_close = self.household.iter().any(|lynx| {
            lynx.role == LynxRole::Mate
                && lynx.out
                && manhattan(lynx.pos, self.resident_pos()) <= 3
        });
        if mate_close && self.resident_out() {
            self.court_ticks = self.court_ticks.saturating_add(1);
            if self.court_ticks >= 60 && !self.court_latched {
                self.court_latched = true;
                self.court_ticks = 0;
                self.courtships =
                    self.courtships.saturating_add(1);
                events.push(LynxEvent::Courtship {
                    courtships: self.courtships,
                });
            }
        } else {
            self.court_ticks = 0;
        }

        // Field upkeep: scrapes fade (slower when
        // scent holds), prey regrows toward the
        // land, circuit paths grass over slowly,
        // and paw tracks melt out of the snow.
        if self.ticks.is_multiple_of(if self.scrape_holds {
            96
        } else {
            48
        }) {
            for cell in &mut self.scrape {
                *cell = cell.saturating_sub(1);
            }
            // Posts are re-scraped on patrol; the
            // circuit never fully fades.
            let posts = self.posts.clone();
            for post in posts {
                if self.scrape_at(post) < LYNX_SCRAPE_FRESH {
                    self.paint_scrape(post, LYNX_SCRAPE_FRESH);
                }
            }
        }
        if self.ticks.is_multiple_of(64) {
            for idx in 0..self.prey.len() {
                let target =
                    u8::try_from(fields.prey(idx).min(255))
                        .unwrap_or(255);
                if let Some(cell) = self.prey.get_mut(idx)
                    && *cell < target
                {
                    *cell = cell.saturating_add(8).min(target);
                }
            }
        }
        if self.ticks.is_multiple_of(512) {
            for cell in &mut self.circuit {
                if *cell > LYNX_CIRCUIT_MIN {
                    *cell -= 1;
                }
            }
        }
        if self.ticks.is_multiple_of(32) {
            for cell in &mut self.tracks {
                *cell = cell.saturating_sub(1);
            }
        }

        self.out = u32::try_from(
            self.household.iter().filter(|lynx| lynx.out).count(),
        )
        .unwrap_or(0);
        self.peak_out = self.peak_out.max(self.out);
        self.head_scrape = self.scrape_at(head);
        let resident_mood = self
            .household
            .iter()
            .find(|lynx| lynx.role == LynxRole::Resident)
            .map_or(LynxMood::Home, |lynx| lynx.mood);
        let kittens_playing = self.household.iter().any(|lynx| {
            lynx.role == LynxRole::Kitten
                && lynx.out
                && lynx.mood == LynxMood::Playing
        });
        let mate_out = self.household.iter().any(|lynx| {
            lynx.role == LynxRole::Mate && lynx.out
        });
        self.state = if !self.founded {
            LynxState::Searching
        } else if self.hide_ticks > 0 {
            LynxState::Scattered
        } else if !fair && (crepuscular || night_hunt) {
            LynxState::Sheltering
        } else if resident_mood == LynxMood::Feeding
            && self.resident_out()
        {
            LynxState::Feeding
        } else if matches!(
            resident_mood,
            LynxMood::Stalking | LynxMood::Waiting
        ) && self.resident_out()
        {
            LynxState::Stalking
        } else if mate_out && self.resident_out() {
            LynxState::Courting
        } else if resident_mood == LynxMood::Patrolling
            && self.resident_out()
        {
            LynxState::Patrolling
        } else if resident_mood == LynxMood::Resting
            && self.resident_out()
        {
            LynxState::Resting
        } else if kittens_playing {
            LynxState::Playing
        } else if resident_mood == LynxMood::Returning
            && self.resident_out()
        {
            LynxState::Returning
        } else {
            LynxState::Resting
        };

        // Kitten-play witness: quiet company in
        // the watch ring while kittens tumble.
        let head_den = manhattan(head, den);
        let watching_play = !sprinting
            && kittens_playing
            && (LYNX_WATCH_MIN..=LYNX_WATCH_MAX).contains(&head_den)
            && self.play_cooldown == 0;
        if watching_play {
            self.play_ticks = self.play_ticks.saturating_add(1);
            if self.play_ticks >= LYNX_PLAY_TICKS {
                self.play_ticks = 0;
                self.play_cooldown = LYNX_WITNESS_COOLDOWN;
                self.play_witnesses =
                    self.play_witnesses.saturating_add(1);
                self.play_points = self
                    .play_points
                    .saturating_add(LYNX_PLAY_POINTS);
                events.push(LynxEvent::PlayWitness {
                    points: LYNX_PLAY_POINTS,
                    total: self.play_witnesses,
                });
            }
        } else if sprinting {
            self.play_ticks = 0;
        }

        // Cache-feeding witness: quiet company in
        // the watch ring of the kill while the
        // resident feeds from it.
        let feeding_now = resident_mood == LynxMood::Feeding
            && self.resident_out()
            && self.cache_amount > 0;
        let watching_cache = !sprinting
            && feeding_now
            && (LYNX_WATCH_MIN..=LYNX_WATCH_MAX).contains(
                &manhattan(head, self.cache_pos),
            )
            && self.cache_cooldown == 0;
        if watching_cache {
            self.cache_ticks = self.cache_ticks.saturating_add(1);
            if self.cache_ticks >= LYNX_CACHE_TICKS {
                self.cache_ticks = 0;
                self.cache_cooldown = LYNX_WITNESS_COOLDOWN;
                self.cache_witnesses =
                    self.cache_witnesses.saturating_add(1);
                self.cache_points = self
                    .cache_points
                    .saturating_add(LYNX_CACHE_POINTS);
                events.push(LynxEvent::CacheWitness {
                    points: LYNX_CACHE_POINTS,
                    total: self.cache_witnesses,
                });
            }
        } else if sprinting {
            self.cache_ticks = 0;
        }

        // Fresh scrape: quiet standing on fresh
        // scrape scent reads the circuit's news.
        let at_scrape = !sprinting
            && self.head_scrape >= LYNX_SCRAPE_FRESH
            && self.scrape_cooldown == 0;
        if at_scrape {
            self.scrape_ticks = self.scrape_ticks.saturating_add(1);
            if self.scrape_ticks >= LYNX_SCRAPE_TICKS {
                self.scrape_ticks = 0;
                self.scrape_cooldown = LYNX_WITNESS_COOLDOWN;
                self.scrape_reads =
                    self.scrape_reads.saturating_add(1);
                self.scrape_points = self
                    .scrape_points
                    .saturating_add(LYNX_SCRAPE_POINTS);
                events.push(LynxEvent::ScrapeRead {
                    points: LYNX_SCRAPE_POINTS,
                    total: self.scrape_reads,
                });
            }
        } else if sprinting {
            self.scrape_ticks = 0;
        }

        // Circuit running: a worn-path streak
        // under the head, paid when the head
        // leaves it — following the patrol.
        let moved = self.prev_head != Some(head);
        let wear = self.circuit_at(head);
        if wear >= LYNX_CIRCUIT_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= LYNX_CIRCUIT_FOLLOW_MIN {
                let points = lynx_circuit_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                self.circuit_runs =
                    self.circuit_runs.saturating_add(1);
                self.circuit_points =
                    self.circuit_points.saturating_add(points);
                events.push(LynxEvent::CircuitRun {
                    points,
                    cells: self.follow_cells,
                    total: self.circuit_runs,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Scrape-post tour: every post visited in
        // one outing completes the circuit.
        if (crepuscular || phase == SunPhase::Night)
            && !self.posts.is_empty()
            && !self.tour_done
        {
            for (i, post) in self.posts.iter().enumerate() {
                if manhattan(head, *post) <= 1 {
                    self.tour_mask |= 1 << i;
                }
            }
            let full = (1u32 << self.posts.len()) - 1;
            if self.tour_mask == full && full > 0 {
                self.tour_mask = 0;
                self.tour_done = true;
                self.tours = self.tours.saturating_add(1);
                self.tour_points =
                    self.tour_points.saturating_add(LYNX_TOUR_POINTS);
                events.push(LynxEvent::PostTour {
                    points: LYNX_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Household glyph at a cell: the ear-tufted
    /// cat itself, then den, lookout, cache,
    /// scrape posts, coverts, fresh scrape,
    /// paw tracks, and the worn circuit paths.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.lynx_at(point) {
            return Some(match role {
                // Ear tufts: the resident reads as
                // a tufted silhouette, the mate its
                // smaller echo, kittens small marks.
                LynxRole::Resident => 'Ψ',
                LynxRole::Mate => 'ψ',
                LynxRole::Kitten => 'κ',
                LynxRole::Disperser => 'λ',
            });
        }
        if self.is_den(point) {
            return Some('▲');
        }
        if self.is_lookout(point) {
            return Some('△');
        }
        if self.is_cache(point) {
            return Some('❖');
        }
        if self.is_post(point) {
            return Some('‡');
        }
        if self.is_covert(point) {
            return Some('◉');
        }
        if self.scrape_at(point) >= LYNX_SCRAPE_FRESH {
            return Some('∿');
        }
        if self.tracks_at(point) >= 5 {
            return Some('∴');
        }
        match self.circuit_at(point) {
            7..=9 => Some('∴'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (the cat and its den do; paths
    /// and scrapes do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.lynx_at(point).is_some() || self.is_den(point)
    }

    /// Glyph colour at a cell: tawny grey for
    /// the cat, rock grey for the den, amber
    /// scrapes, pale snow for paw tracks.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.lynx_at(point).is_some() {
            return Some((215, 185, 140));
        }
        if self.is_den(point) {
            return Some((150, 150, 160));
        }
        if self.is_lookout(point) {
            return Some((190, 190, 200));
        }
        if self.is_cache(point) {
            return Some((220, 130, 110));
        }
        if self.is_post(point) {
            return Some((235, 190, 100));
        }
        if self.is_covert(point) {
            return Some((150, 205, 150));
        }
        if self.scrape_at(point) >= LYNX_SCRAPE_FRESH {
            return Some((225, 200, 140));
        }
        if self.tracks_at(point) >= 5 {
            return Some((230, 240, 255));
        }
        if self.circuit_at(point) >= LYNX_CIRCUIT_MIN {
            return Some((195, 180, 155));
        }
        None
    }

    /// Web/screenshot wash: scrape scent, paw
    /// tracks, and circuit paths over the
    /// board. Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.lynx_at(point).is_some() {
            return Some(((215, 185, 140), 0.55));
        }
        if self.is_den(point) {
            return Some(((140, 140, 155), 0.45));
        }
        if self.is_lookout(point) {
            return Some(((190, 190, 200), 0.35));
        }
        if self.is_cache(point) {
            return Some(((220, 130, 110), 0.4));
        }
        if self.is_post(point) {
            return Some(((235, 190, 100), 0.4));
        }
        if self.is_covert(point) {
            return Some(((140, 195, 140), 0.25));
        }
        let scrape = self.scrape_at(point);
        if scrape >= LYNX_SCRAPE_FRESH {
            return Some((
                (225, 200, 140),
                f32::from(scrape).mul_add(0.015, 0.05),
            ));
        }
        let tracks = self.tracks_at(point);
        if tracks >= 5 {
            return Some((
                (230, 240, 255),
                f32::from(tracks).mul_add(0.015, 0.05),
            ));
        }
        let wear = self.circuit_at(point);
        if wear >= LYNX_CIRCUIT_MIN {
            return Some((
                (195, 180, 155),
                f32::from(wear).mul_add(0.015, 0.05),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (resident, mate, kittens, dispersers) =
            self.household_counts();
        format!(
            "🐱 {} · home {}R {}M {}K {}D out {} · den ({},{}) lookout ({},{}) posts {}/{} coverts {} · hunger {} cache {}@{:?} circuit {} scrapes {} head-scrape {} snowshoe {} · patrols {} pounces {} kills {} escapes {} cache-feeds {} raids {} · play {}/{} cache {}/{} scrape {}/{} follow {} tour {:b} · outings {} courtships {} dispersals {} wolf-avoid {} alarms {} [6]",
            self.state.tag(),
            resident,
            mate,
            kittens,
            dispersers,
            self.out,
            self.den.x,
            self.den.y,
            self.lookout.x,
            self.lookout.y,
            self.tour_mask.count_ones(),
            self.posts.len(),
            self.coverts.len(),
            self.hunger,
            self.cache_amount,
            (self.cache_pos.x, self.cache_pos.y),
            self.circuit_cells(),
            self.scrape_cells(),
            self.head_scrape,
            u8::from(self.snowshoe),
            self.patrols,
            self.pounces,
            self.kills,
            self.escapes,
            self.cache_feedings,
            self.cache_raids,
            self.play_ticks,
            LYNX_PLAY_TICKS,
            self.cache_ticks,
            LYNX_CACHE_TICKS,
            self.scrape_ticks,
            LYNX_SCRAPE_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.outings,
            self.courtships,
            self.dispersals,
            self.wolf_avoidances,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.pounce_witnesses >= 1 {
            "Circuit Keeper"
        } else if self.pounce_witnesses >= 1 {
            "Pounce Witness"
        } else if self.play_witnesses >= 1 {
            "Kitten Watcher"
        } else if self.cache_witnesses >= 1 {
            "Cache Watcher"
        } else if self.scrape_reads >= 1 {
            "Scrape Reader"
        } else if self.circuit_runs >= 2 {
            "Circuit Runner"
        } else if self.patrols >= 1 {
            "Lookout Watcher"
        } else {
            "Unseen Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐱 Lynx: {} outing(s), {} patrol(s), {} scrape(s), {} stalk(s), {} pounce(s) ({} in snow), {} kill(s), {} escape(s), {} cache feeding(s), {} kitten feeding(s), {} cache raid(s), {} kitten play(s), {} courtship(s), {} mate visit(s), {} litter(s), {} dispersal(s), {} wolf avoidance(s), {} driven off cache, {} alarm(s), {} pounce witnessing(s) +{} pts, {} play witnessing(s) +{} pts, {} cache witnessing(s) +{} pts, {} scrape reading(s) +{} pts, {} circuit(s) run +{} pts, {} post tour(s) +{} pts, peak {} out — {}",
            self.outings,
            self.patrols,
            self.scrapes,
            self.stalks,
            self.pounces,
            self.snow_pounces,
            self.kills,
            self.escapes,
            self.cache_feedings,
            self.kitten_feedings,
            self.cache_raids,
            self.kitten_plays,
            self.courtships,
            self.mate_visits,
            self.litters,
            self.dispersals,
            self.wolf_avoidances,
            self.driven_off,
            self.alarms,
            self.pounce_witnesses,
            self.pounce_points,
            self.play_witnesses,
            self.play_points,
            self.cache_witnesses,
            self.cache_points,
            self.scrape_reads,
            self.scrape_points,
            self.circuit_runs,
            self.circuit_points,
            self.tours,
            self.tour_points,
            self.peak_out,
            self.rank(),
        )]
    }
}

/// One cell toward `target`, alternating axes
/// by parity so paths read as animal paths.
const fn step_toward(pos: Point, target: Point) -> Point {
    let mut next = pos;
    if pos.x != target.x
        && (pos.y == target.y || (pos.x + pos.y).is_multiple_of(2))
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
    } else if pos.x != target.x {
        next.x = if target.x > pos.x {
            pos.x + 1
        } else {
            pos.x - 1
        };
    }
    next
}

impl Game {
    /// Grow the landscape stack and size the
    /// lynx fields if they are stale.
    pub fn ensure_lynx(&mut self) {
        self.ensure_wolf();
        self.lynx.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the lynx marks (`6`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_lynx_view(&mut self) -> bool {
        self.ensure_lynx();
        let view = self.lynx.toggle_view();
        self.emit_audio(AudioEvent::Lynx {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Lynx,
            if view {
                format!(
                    "Lynx view on: the cat is {}, {} out, den at ({}, {}) with {} scrape posts and {} ambush coverts; witness a pounce quietly, stand at a fresh scrape, follow the circuit paths, and tour the scrape posts in one outing",
                    self.lynx.state.name(),
                    self.lynx.out,
                    self.lynx.den.x,
                    self.lynx.den.y,
                    self.lynx.posts.len(),
                    self.lynx.coverts.len(),
                )
            } else {
                "Lynx view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Lynx: circuit marks {} (6 toggles; witness the pounce, read a fresh scrape, tour the posts).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Lynx tick (see `lynx.rs`): the cat over
    /// the final flora, flame, terrain, frost,
    /// water, rabbits, deer, wolves, foxes, and
    /// badgers of the tick, after the wolf pack
    /// and before the Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_lynx(&mut self) {
        if self.state != GameState::Playing
            || !LynxEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_lynx();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Wolves are the cat's one true danger
        // and the ground it avoids; foxes and
        // owls near the den threaten kittens;
        // foxes and surfaced badgers raid caches.
        let wolves: Vec<Point> = self
            .wolf
            .pack
            .iter()
            .filter(|wolf| wolf.out)
            .map(|wolf| wolf.pos)
            .collect();
        // Wolves are handled by avoidance, not
        // the den alarm: the pack may den on the
        // same best ground, and a wolf at the den
        // mouth would scatter the household every
        // emergence forever.
        let mut predators: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        predators.extend(self.owl.population.iter().map(|owl| owl.pos));
        let mut scavengers: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        scavengers.extend(
            self.badger
                .clan
                .iter()
                .filter(|badger| badger.surfaced)
                .map(|badger| badger.pos),
        );
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let mut prey_animals = vec![0u8; flora.len()];
        for rabbit in &self.rabbit.population {
            let idx = usize::from(rabbit.pos.y)
                * usize::from(self.width)
                + usize::from(rabbit.pos.x);
            if let Some(cell) = prey_animals.get_mut(idx) {
                *cell = cell.saturating_add(2);
            }
        }
        for deer in &self.deer.population {
            let idx = usize::from(deer.pos.y) * usize::from(self.width)
                + usize::from(deer.pos.x);
            if let Some(cell) = prey_animals.get_mut(idx) {
                *cell = cell.saturating_add(1);
            }
        }
        let fields = LynxFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            prey_animals: &prey_animals,
        };
        let events = self.lynx.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &predators,
            &wolves,
            &scavengers,
            fields,
        );
        for event in events {
            match event {
                LynxEvent::Founded {
                    mate,
                    kittens,
                    dispersers,
                } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "A lynx founded its rocky den: one resident, {mate} visiting mate, {kittens} kittens, {dispersers} dispersing young; scrape posts ring the circuit and coverts wait in the flora"
                        ),
                    );
                },
                LynxEvent::Outing { out } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 0,
                        detail: u8::try_from(out.min(15)).unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐱 THE LYNX WALKS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The lynx is out on its circuit: {out} out so far; quiet company may witness the pounce"
                        ),
                    );
                },
                LynxEvent::PatrolComplete { patrols } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The lynx completed its scrape circuit ({patrols} patrol(s) this run)"
                        ),
                    );
                },
                LynxEvent::Kill { kills, cache } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 0,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The pounce landed; a kill cache of {cache} feeding(s) lies in the covert ({kills} kill(s) this run)"
                        ),
                    );
                },
                LynxEvent::PounceWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐱 POUNCE WITNESSED +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Witnessed the lynx pounce from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                LynxEvent::CacheFed { feedings, left } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The lynx fed from its cache ({feedings} feeding(s) this run, {left} left for later nights)"
                        ),
                    );
                },
                LynxEvent::CacheWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐱 CACHE FEEDING +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Watched the lynx feed from its cache in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                LynxEvent::CacheRaided { raids, left } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 2,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Scavengers raided the unattended cache ({raids} raid(s) this run, {left} feeding(s) left)"
                        ),
                    );
                },
                LynxEvent::MateVisit { courtships } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "A mate arrived for the winter visit ({courtships} courtship(s) this run)"
                        ),
                    );
                },
                LynxEvent::Courtship { courtships } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐱 COURTING".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The pair courted along the circuit ({courtships} courtship(s) this run)"
                        ),
                    );
                },
                LynxEvent::KittensBorn { kittens } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 7,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "{kittens} kittens were born in the rocky den"
                        ),
                    );
                },
                LynxEvent::PlayWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐱 KITTEN PLAY +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Watched the kittens play at the den mouth: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                LynxEvent::Dispersed { dispersals } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "A young lynx dispersed off the board to find its own circuit ({dispersals} dispersal(s) this run)"
                        ),
                    );
                },
                LynxEvent::Alarm { alarms } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐱 SCATTERED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The household scattered into the rocks ({alarms} alarm(s) this run); the circuit will resume when it is quiet"
                        ),
                    );
                },
                LynxEvent::WolfAvoided { avoidances } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 2,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "A wolf came near and the lynx gave ground ({avoidances} avoidance(s) this run)"
                        ),
                    );
                },
                LynxEvent::ScrapeRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐱 FRESH SCRAPE +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Stood at a fresh scrape and read the circuit's news: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                LynxEvent::CircuitRun {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐱 FOLLOWED THE CIRCUIT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Ran a worn circuit path behind the cat: {cells} cells, +{points} points ({total} run(s) this run)"
                        ),
                    );
                },
                LynxEvent::PostTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐱 CIRCUIT COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "Toured every scrape post in one outing: the circuit is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                LynxEvent::Returned { outings } => {
                    self.emit_audio(AudioEvent::Lynx {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Lynx,
                        format!(
                            "The lynx padded home to rest: {outings} outing(s) this run"
                        ),
                    );
                },
            }
        }
    }
}
