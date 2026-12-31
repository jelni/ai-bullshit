//! Wolf Pack Engine: the meadow finally has
//! an apex.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the board is full of prey —
//! deer graze, rabbits scatter, foxes hunt
//! small things, owls strike from above —
//! but nothing hunts as a pack, nothing owns
//! a territory, and the dusk is silent: no
//! howl ever crosses the board, no scent
//! ring says "ours". "wolf" appeared in zero
//! engine files. The pond just got otters;
//! the land still has no apex predator.
//!
//! The Wolf Pack Engine gives the land a pack:
//!
//! * **A den and a rendezvous are founded.**
//!   On the first tick the pack picks the best
//!   dry, covered, raised ground it can find
//!   for the den, a rendezvous clearing beside
//!   it where pups wait and play, hunting
//!   grounds where prey density (flora cover,
//!   terrain, and the deer and rabbit engines'
//!   own animals) runs thick, and scent posts
//!   around a territory ring, already marked.
//!   Generations-old game trails connect den
//!   to grounds and post to post.
//! * **The pack hunts at dusk and night.**
//!   Hunger drives the hunt: a fed pack rests
//!   and sings, a hungry pack gathers, scouts
//!   fan out to the grounds, hunters encircle
//!   and stalk, then the chase — stamina
//!   against prey — ends in a takedown (the
//!   prey scatters and is gone; nothing gory
//!   is shown) or an empty return. Hunters
//!   carry food home and feed the pups at the
//!   rendezvous. Dawn brings everyone home.
//! * **Howling carries.** At dusk and through
//!   the night the pack choruses: the howl is
//!   a field that propagates ring by ring
//!   across the board, and a rival pack
//!   answers from the board's edge, marking
//!   its own scent there. Winter nights the
//!   pack huddles tight at the den for warmth
//!   between hunts; storm and gale shelter
//!   everyone inside.
//! * **The verbs are witness, stand, run,
//!   tour.** Quiet company in the watch ring
//!   witnesses a howl chorus; standing inside
//!   the marked territory ring gets you
//!   scent-marked as tolerated; running the
//!   worn game trails with the pack pays by
//!   span; witnessing a takedown pays; and
//!   touring every scent post in one outing
//!   completes the boundary circuit. Sprinting
//!   at the den, flame there, or a predator
//!   waiting at the den scatters the pups in.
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

/// Hunting grounds where prey runs thick.
pub const WOLF_HUNTING_GROUNDS: u32 = 5;
/// Scent posts around the territory ring.
pub const WOLF_SCENT_POSTS: u32 = 6;
/// Dusk ticks one pup weaning takes.
pub const WOLF_WEAN_TICKS: u32 = 300;
/// Ticks between one wolf pouring out and next.
pub const WOLF_GATHER_STAGGER: u32 = 8;
/// Sprinting head distance that scatters pups.
pub const WOLF_ALARM_RADIUS: u32 = 3;
/// Predator-at-the-den distance that scatters.
pub const WOLF_PREDATOR_RADIUS: u32 = 3;
/// Ticks the pack stays in after a scatter.
pub const WOLF_HIDE_TICKS: u32 = 90;
/// Ticks between alarm announcements.
pub const WOLF_ALARM_COOLDOWN: u32 = 240;
/// Watch ring: beyond alarm, within sight.
pub const WOLF_WATCH_MIN: u32 = 4;
pub const WOLF_WATCH_MAX: u32 = 10;
/// Quiet ticks witnessing a chorus takes.
pub const WOLF_CHORUS_TICKS: u32 = 40;
/// Points witnessing a howl chorus pays.
pub const WOLF_CHORUS_POINTS: u32 = 10;
/// Marked-ring ticks being tolerated takes.
pub const WOLF_MARKED_TICKS: u32 = 30;
/// Points standing marked in the ring pays.
pub const WOLF_MARKED_POINTS: u32 = 8;
/// Scent strength that counts as marked ground.
pub const WOLF_SCENT_STRONG: u8 = 6;
/// Ticks until a verb can be kept again.
pub const WOLF_WITNESS_COOLDOWN: u32 = 600;
/// Trail wear that counts as a worn game trail.
pub const WOLF_TRAIL_MIN: u8 = 4;
/// Worn cells a followed trail must span.
pub const WOLF_TRAIL_FOLLOW_MIN: u32 = 8;
/// Points completing the boundary tour pays.
pub const WOLF_TOUR_POINTS: u32 = 12;
/// Points witnessing a takedown pays.
pub const WOLF_TAKEDOWN_POINTS: u32 = 14;
/// How far from the den the pack hunts.
pub const WOLF_TERRITORY_RADIUS: u32 = 22;
/// Hunger (0..=100) at which the pack must hunt.
pub const WOLF_HUNGER_HUNT: u32 = 35;
/// Hunger one takedown takes off the pack.
pub const WOLF_HUNGER_FEED: u32 = 30;
/// Ticks one howl chorus propagates.
pub const WOLF_HOWL_TICKS: u32 = 70;
/// Full stamina a hunter starts a chase with.
pub const WOLF_STAMINA_MAX: u32 = 100;

/// What the pack is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WolfState {
    /// No den founded yet.
    #[default]
    Searching,
    /// At the den; the territory is quiet.
    Resting,
    /// Pouring out and gathering at dusk.
    Gathering,
    /// Scouts out, hunters stalking/chasing.
    Hunting,
    /// The chorus is carrying across the board.
    Howling,
    /// Trotting home with the dawn.
    Returning,
    /// Scattered in after an alarm.
    Scattered,
    /// Sheltering in the den from storm/gale.
    Sheltering,
    /// Winter night: huddled tight for warmth.
    Huddling,
}

impl WolfState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a den",
            Self::Resting => "resting at the den",
            Self::Gathering => "gathering for the hunt",
            Self::Hunting => "hunting the grounds",
            Self::Howling => "howling in chorus",
            Self::Returning => "trotting home",
            Self::Scattered => "scattered into the den",
            Self::Sheltering => "sheltering from the storm",
            Self::Huddling => "huddled against the cold",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Resting => "resting",
            Self::Gathering => "gathering",
            Self::Hunting => "hunting",
            Self::Howling => "howling",
            Self::Returning => "returning",
            Self::Scattered => "scattered",
            Self::Sheltering => "sheltering",
            Self::Huddling => "huddling",
        }
    }
}

/// A pack member's place in the pack.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WolfRole {
    /// One of the breeding pair; leads, sings first.
    #[default]
    Alpha,
    /// Adult hunter; scouts, stalks, chases.
    Hunter,
    /// Young of last year; hunts close, babysits.
    Yearling,
    /// This summer's pup; waits at the rendezvous.
    Pup,
}

impl WolfRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Alpha => "alpha",
            Self::Hunter => "hunter",
            Self::Yearling => "yearling",
            Self::Pup => "pup",
        }
    }
}

/// What one wolf is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WolfMood {
    /// In or at the den.
    #[default]
    Home,
    /// Fanning out toward a hunting ground.
    Scouting,
    /// Circling in on prey, low and slow.
    Stalking,
    /// Full chase; stamina draining.
    Chasing,
    /// Eating, or carrying food home to pups.
    Feeding,
    /// Head back, singing with the pack.
    Howling,
    /// Pup play at the rendezvous clearing.
    Playing,
    /// Trotting home along the trails.
    Returning,
}

/// One wolf: where it is and what it wants.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wolf {
    pub role: WolfRole,
    pub mood: WolfMood,
    pub pos: Point,
    pub target: Point,
    /// Out of the den right now.
    pub out: bool,
    /// Ticks left stalking, feeding, or playing.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
    /// Carrying food home to the pups.
    pub carrying: bool,
    /// Chase stamina, capped at the max.
    pub stamina: u32,
}

impl Default for Wolf {
    fn default() -> Self {
        Self {
            role: WolfRole::Alpha,
            mood: WolfMood::Home,
            pos: Point::default(),
            target: Point::default(),
            out: false,
            busy_ticks: 0,
            picks: 0,
            carrying: false,
            stamina: WOLF_STAMINA_MAX,
        }
    }
}

/// The landscape fields one wolf tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct WolfFields<'a> {
    /// Flora density per cell (cover, grazing).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (high ground).
    pub level: &'a [u8],
    /// Ice thickness per cell from the Frost Engine.
    pub ice: &'a [u8],
    /// Water depth per cell (wolves avoid deep).
    pub depth: &'a [u8],
    /// Deer + rabbit animals per cell, from
    /// those engines' own populations.
    pub prey_animals: &'a [u8],
}

impl WolfFields<'_> {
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

    /// Prey density a cell offers the pack:
    /// grazing flora, broken terrain to stalk
    /// through, and actual deer and rabbits;
    /// deep water and flame hold nothing.
    fn prey(&self, idx: usize) -> u32 {
        let (flora, flame, level, _ice, depth, animals) =
            self.at(idx);
        if flame > 0 || depth >= 3 {
            return 0;
        }
        u32::from(flora)
            + u32::from(level) * 6
            + u32::from(animals) * 90
    }
}

/// Whether the pack hunts in this weather:
/// storm and gale send wolves into the den;
/// rain, snow, and fog do not.
#[must_use]
pub const fn wolf_comes_out(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Whether scent carries well: fog and rain
/// hold the marks, gale would tear them away.
#[must_use]
pub const fn wolf_scent_carries(front: Front) -> bool {
    matches!(front, Front::Fog | Front::Rain | Front::Snowfall)
}

/// Points for running a worn game trail with
/// the pack: span, plus deepest wear trusted,
/// capped so one trail cannot outpay a level.
#[must_use]
pub const fn wolf_trail_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Pack shape for a seed and season: the alpha
/// pair always, hunters and yearlings by seed,
/// pups in the spring/summer nursery.
#[must_use]
pub const fn wolf_pack(seed: u64, season: Season) -> (u8, u8, u8, u8) {
    let alphas = 2;
    let hunters = 2 + (hash(seed, 23) % 3) as u8;
    let yearlings = 1 + (hash(seed, 29) % 3) as u8;
    let pups = match season {
        Season::Spring | Season::Summer => {
            2 + (hash(seed, 31) % 4) as u8
        },
        Season::Autumn | Season::Winter => 0,
    };
    (alphas, hunters, yearlings, pups)
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the pack's
/// only dice: same ground, same den.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the wolf engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WolfEvent {
    /// The pack founded its den and territory.
    Founded {
        alphas: u8,
        hunters: u8,
        yearlings: u8,
        pups: u8,
    },
    /// The pack gathered for the hunt.
    Gather { out: u32 },
    /// The chorus started; voices joined.
    Chorus { voices: u32 },
    /// A rival pack answered from the edge.
    RivalAnswer { choruses: u32 },
    /// A chase ended in a takedown.
    Takedown { takedowns: u32 },
    /// Quiet company witnessed the takedown.
    TakedownWitness { points: u32, total: u32 },
    /// Hunters fed the pups at the rendezvous.
    PupsFed { feedings: u32 },
    /// A pup weaned and joined the hunt.
    Weaned { out: u32 },
    /// The pups scattered into the den.
    Alarm { alarms: u32 },
    /// Quiet watch-ring company heard the chorus.
    ChorusWitness { points: u32, total: u32 },
    /// Standing in the ring, marked tolerated.
    Marked { points: u32, total: u32 },
    /// A worn game trail run and paid.
    TrailRun {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// Every scent post toured in one outing.
    PostTour { points: u32, total: u32 },
    /// The pack trotted home to rest.
    Returned { outings: u32 },
}

/// The pack's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/gather/chorus/rival/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct WolfEngine {
    /// Wolf marks visible (`/` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the den has been founded.
    pub founded: bool,
    /// The den cell, dry and covered.
    pub den: Point,
    /// Rendezvous clearing where pups wait.
    pub rendezvous: Point,
    /// Hunting grounds, prey-rich cells.
    pub grounds: Vec<Point>,
    /// Scent posts on the territory ring.
    pub posts: Vec<Point>,
    /// The pack itself.
    pub pack: Vec<Wolf>,
    /// Game-trail wear 0..=9 per cell.
    pub trail: Vec<u8>,
    /// Howl strength 0..=9 per cell.
    pub howl: Vec<u8>,
    /// Scent-mark strength 0..=9 per cell.
    pub scent: Vec<u8>,
    /// Prey density 0..=255 per cell.
    pub prey: Vec<u8>,
    /// Den-earth churn 0..=9 per cell.
    pub earth: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The pack's state as of the last tick.
    pub state: WolfState,
    /// Wolves out of the den as of the last tick.
    pub out: u32,
    /// Pack hunger 0..=100; drives hunting.
    pub hunger: u32,
    /// Ticks left in the current chorus.
    pub howling_ticks: u32,
    /// Radius the current howl has reached.
    pub howl_radius: u32,
    /// Whether scent weather is carrying marks.
    pub scent_carries: bool,
    /// Ticks the pack stays in after a scatter.
    pub hide_ticks: u32,
    /// Scent strength on the head last tick.
    pub head_scent: u8,
    /// Howl strength on the head last tick.
    pub head_howl: u8,
    /// Quiet chorus ticks kept in the ring.
    pub chorus_ticks: u32,
    /// Marked-ring ticks kept standing.
    pub marked_ticks: u32,
    /// Worn cells spanned by the current trail
    /// running, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Scent posts visited this outing, bitmask.
    pub tour_mask: u32,
    tour_done: bool,
    /// Dusk progress toward the next weaning.
    pub wean_progress: u32,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub gathers: u32,
    pub choruses: u32,
    pub rival_answers: u32,
    pub hunts: u32,
    pub chases: u64,
    pub takedowns: u64,
    pub escapes: u64,
    pub pup_feedings: u64,
    pub pup_plays: u64,
    pub weanings: u32,
    pub alarms: u32,
    pub chorus_witnesses: u32,
    pub chorus_points: u32,
    pub marked: u32,
    pub marked_points: u32,
    pub trail_runs: u32,
    pub trail_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub takedown_witnesses: u32,
    pub takedown_points: u32,
    pub peak_out: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    phase_ticks: u32,
    gather_latched: bool,
    chorus_latched: bool,
    rival_latched: bool,
    fed_latched: bool,
    chorus_cooldown: u32,
    marked_cooldown: u32,
    alarm_cooldown: u32,
}

impl Default for WolfEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            den: Point::default(),
            rendezvous: Point::default(),
            grounds: Vec::new(),
            posts: Vec::new(),
            pack: Vec::new(),
            trail: Vec::new(),
            howl: Vec::new(),
            scent: Vec::new(),
            prey: Vec::new(),
            earth: Vec::new(),
            generated: false,
            head: Point::default(),
            state: WolfState::Searching,
            out: 0,
            hunger: 55,
            howling_ticks: 0,
            howl_radius: 0,
            scent_carries: false,
            hide_ticks: 0,
            head_scent: 0,
            head_howl: 0,
            chorus_ticks: 0,
            marked_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            wean_progress: 0,
            ticks: 0,
            outings: 0,
            gathers: 0,
            choruses: 0,
            rival_answers: 0,
            hunts: 0,
            chases: 0,
            takedowns: 0,
            escapes: 0,
            pup_feedings: 0,
            pup_plays: 0,
            weanings: 0,
            alarms: 0,
            chorus_witnesses: 0,
            chorus_points: 0,
            marked: 0,
            marked_points: 0,
            trail_runs: 0,
            trail_points: 0,
            tours: 0,
            tour_points: 0,
            takedown_witnesses: 0,
            takedown_points: 0,
            peak_out: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            phase_ticks: 0,
            gather_latched: false,
            chorus_latched: false,
            rival_latched: false,
            fed_latched: false,
            chorus_cooldown: 0,
            marked_cooldown: 0,
            alarm_cooldown: 0,
        }
    }
}

impl WolfEngine {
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
            && self.trail.len() == self.cells()
            && !self.trail.is_empty()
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
        self.trail = vec![0; cells];
        self.howl = vec![0; cells];
        self.scent = vec![0; cells];
        self.prey = vec![0; cells];
        self.earth = vec![0; cells];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.trail.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn trail_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.trail.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn howl_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.howl.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.scent.get(idx).copied())
            .unwrap_or(0)
    }

    /// Strongest pack sign on a cell: howl or
    /// scent, whichever is louder.
    #[must_use]
    pub fn sign_at(&self, point: Point) -> u8 {
        self.howl_at(point).max(self.scent_at(point))
    }

    #[must_use]
    pub fn prey_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.prey.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn earth_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.earth.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub const fn is_den(&self, point: Point) -> bool {
        self.founded
            && point.x == self.den.x
            && point.y == self.den.y
    }

    #[must_use]
    pub const fn is_rendezvous(&self, point: Point) -> bool {
        self.founded
            && point.x == self.rendezvous.x
            && point.y == self.rendezvous.y
    }

    #[must_use]
    pub fn is_ground(&self, point: Point) -> bool {
        self.grounds.contains(&point)
    }

    #[must_use]
    pub fn is_post(&self, point: Point) -> bool {
        self.posts.contains(&point)
    }

    /// Inside the marked territory ring: within
    /// the posts' radius of the den and standing
    /// on scent at least `WOLF_SCENT_STRONG`, or
    /// simply close inside the ring while the
    /// posts are freshly marked.
    #[must_use]
    pub fn in_territory(&self, point: Point) -> bool {
        self.founded
            && manhattan(point, self.den) <= WOLF_TERRITORY_RADIUS
            && self.scent_at(point) >= WOLF_SCENT_STRONG
    }

    /// The wolf on a cell, if any is out there.
    #[must_use]
    pub fn wolf_at(&self, point: Point) -> Option<WolfRole> {
        self.pack
            .iter()
            .find(|wolf| wolf.out && wolf.pos == point)
            .map(|wolf| wolf.role)
    }

    /// Alphas / hunters / yearlings / pups.
    #[must_use]
    pub fn pack_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0, 0, 0, 0);
        for wolf in &self.pack {
            match wolf.role {
                WolfRole::Alpha => counts.0 += 1,
                WolfRole::Hunter => counts.1 += 1,
                WolfRole::Yearling => counts.2 += 1,
                WolfRole::Pup => counts.3 += 1,
            }
        }
        counts
    }

    /// Worn game-trail cells across the board.
    #[must_use]
    pub fn trail_cells(&self) -> u32 {
        u32::try_from(
            self.trail
                .iter()
                .filter(|&&wear| wear >= WOLF_TRAIL_MIN)
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Cells currently loud with howl or scent.
    #[must_use]
    pub fn sign_cells(&self) -> u32 {
        u32::try_from(
            self.howl
                .iter()
                .zip(self.scent.iter())
                .filter(|&(&howl, &scent)| {
                    howl.max(scent) >= WOLF_SCENT_STRONG
                })
                .count(),
        )
        .unwrap_or(u32::MAX)
    }

    /// Stage trail wear directly (tests, staged
    /// playtests, screenshot).
    pub fn set_trail(&mut self, point: Point, wear: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.trail.get_mut(idx)
        {
            *cell = wear.min(9);
        }
    }

    /// Stage scent directly (tests, staged).
    pub fn set_scent(&mut self, point: Point, strength: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.scent.get_mut(idx)
        {
            *cell = strength.min(9);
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

    /// Found the den on the best ground: dry,
    /// raised, flora-covered, no flame, prey
    /// within reach. Hunting grounds go where
    /// prey runs thickest, scent posts around
    /// a territory ring, the rendezvous in a
    /// clearing beside the den, game trails
    /// already worn between them, and the prey
    /// field seeded from the land itself.
    /// Best-site fallback keeps any board
    /// habitable, meadow or no meadow.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: den, grounds, posts, trails, prey, pack"
    )]
    fn found(&mut self, season: Season, fields: WolfFields<'_>) {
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
            let score = i64::from(flora)
                + cover
                + i64::from(level) * 8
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
        // Prey field from the land itself.
        for idx in 0..cells.min(self.prey.len()) {
            let prey = fields.prey(idx);
            self.prey[idx] =
                u8::try_from(prey.min(255)).unwrap_or(255);
        }
        // Hunting grounds: thickest prey, spread
        // apart, inside the territory reach; a
        // ring around the den on a bare board.
        let mut ranked: Vec<(i64, Point)> = Vec::new();
        for idx in 0..cells {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || point.x + 1 >= self.width
                || point.y + 1 >= self.height
                || manhattan(point, self.den) < 4
                || manhattan(point, self.den)
                    > WOLF_TERRITORY_RADIUS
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
            if self.grounds.len() >= WOLF_HUNTING_GROUNDS as usize {
                break;
            }
            if self
                .grounds
                .iter()
                .all(|&ground| manhattan(ground, point) >= 5)
            {
                self.grounds.push(point);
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
            if self.grounds.len() >= WOLF_HUNTING_GROUNDS as usize {
                break;
            }
            let spot = self.clamp_interior(
                i32::from(self.den.x) + dx,
                i32::from(self.den.y) + dy,
            );
            if !self.grounds.contains(&spot) {
                self.grounds.push(spot);
            }
        }
        // Scent posts: the territory ring itself,
        // marked strong from the first day.
        for &(dx, dy) in &ring {
            if self.posts.len() >= WOLF_SCENT_POSTS as usize {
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
        // Rendezvous: a clearing beside the den
        // where pups wait, play, and are fed.
        self.rendezvous = self.clamp_interior(
            i32::from(self.den.x) + 2,
            i32::from(self.den.y) + 1,
        );
        // Generations-old game trails wear faintly
        // from den to grounds and post to post,
        // scent already strong on the ring, and
        // den earth already churned by paws.
        let grounds = self.grounds.clone();
        for ground in grounds {
            self.wear_line(self.den, ground, WOLF_TRAIL_MIN);
        }
        let posts = self.posts.clone();
        for pair in posts.windows(2) {
            self.wear_line(pair[0], pair[1], WOLF_TRAIL_MIN);
        }
        if posts.len() > 2 {
            self.wear_line(
                *posts.last().unwrap_or(&self.den),
                posts[0],
                WOLF_TRAIL_MIN,
            );
        }
        for post in &posts {
            self.paint_scent(*post, 9);
        }
        self.paint_scent(self.den, 7);
        self.paint_scent(self.rendezvous, 7);
        if let Some(idx) = self.index(self.den)
            && let Some(cell) = self.earth.get_mut(idx)
        {
            *cell = 4;
        }
        let (alphas, hunters, yearlings, pups) =
            wolf_pack(self.seed, season);
        let mut roles = Vec::new();
        roles.extend(std::iter::repeat_n(
            WolfRole::Alpha,
            usize::from(alphas),
        ));
        roles.extend(std::iter::repeat_n(
            WolfRole::Hunter,
            usize::from(hunters),
        ));
        roles.extend(std::iter::repeat_n(
            WolfRole::Yearling,
            usize::from(yearlings),
        ));
        roles.extend(std::iter::repeat_n(
            WolfRole::Pup,
            usize::from(pups),
        ));
        self.pack = roles
            .into_iter()
            .map(|role| Wolf {
                role,
                mood: WolfMood::Home,
                pos: self.den,
                target: self.den,
                out: false,
                busy_ticks: 0,
                picks: 0,
                carrying: false,
                stamina: WOLF_STAMINA_MAX,
            })
            .collect();
    }

    /// Wear a straight-ish trail between two
    /// cells up to at least `wear`.
    fn wear_line(&mut self, from: Point, to: Point, wear: u8) {
        let mut pos = from;
        for _ in 0..256 {
            if let Some(idx) = self.index(pos)
                && let Some(cell) = self.trail.get_mut(idx)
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

    /// Paint scent: strong on the cell itself,
    /// weaker on the ring it drifts over.
    fn paint_scent(&mut self, center: Point, strength: u8) {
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
                && let Some(scent) = self.scent.get_mut(idx)
            {
                *scent = (*scent).max(level);
            }
        }
    }

    /// Paint one expanding howl ring at the
    /// current radius around the den: the sound
    /// itself, travelling cell by cell.
    fn paint_howl_ring(&mut self) {
        let radius = i32::try_from(self.howl_radius).unwrap_or(0);
        if radius == 0 {
            return;
        }
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.unsigned_abs() + dy.unsigned_abs()
                    != radius.unsigned_abs()
                {
                    continue;
                }
                let cell = self.clamp_interior(
                    i32::from(self.den.x) + dx,
                    i32::from(self.den.y) + dy,
                );
                if let Some(idx) = self.index(cell)
                    && let Some(howl) = self.howl.get_mut(idx)
                {
                    *howl = (*howl).max(8);
                }
            }
        }
        if let Some(idx) = self.index(self.den)
            && let Some(howl) = self.howl.get_mut(idx)
        {
            *howl = (*howl).max(9);
        }
    }

    /// Pick a hunting target: a ground, rotating
    /// by picks so scouts fan out, weighted to
    /// thick prey. The encirclement offset puts
    /// each hunter on its own side of the prey.
    fn pick_target(
        &self,
        wolf: &Wolf,
        index: usize,
        fields: WolfFields<'_>,
    ) -> Point {
        if self.grounds.is_empty() {
            return self.den;
        }
        let reach = if wolf.role == WolfRole::Yearling {
            15
        } else {
            WOLF_TERRITORY_RADIUS
        };
        let mut best = self.grounds[0];
        let mut best_score = i64::MIN;
        for (i, &ground) in self.grounds.iter().enumerate() {
            if manhattan(ground, self.den) > reach
                && self.grounds.len() > 1
            {
                continue;
            }
            let prey = i64::from(self.prey_at(ground));
            let rotation = if usize::try_from(wolf.picks)
                .unwrap_or(0)
                % self.grounds.len()
                == i
            {
                40
            } else {
                0
            };
            let flame = self
                .index(ground)
                .map_or(0, |idx| fields.at(idx).1);
            if flame > 0 {
                continue;
            }
            let score = prey + rotation
                - i64::from(manhattan(ground, wolf.pos)) * 2
                + i64::try_from(
                    hash(
                        self.seed
                            ^ u64::from(wolf.picks).wrapping_mul(131),
                        i,
                    ) % 13,
                )
                .unwrap_or(0);
            if score > best_score {
                best_score = score;
                best = ground;
            }
        }
        // Encircle: each wolf takes its own side.
        let offsets = [(2, 0), (-2, 0), (0, 2), (0, -2),
            (2, 2), (-2, -2), (2, -2), (-2, 2)];
        let (dx, dy) = offsets[index % offsets.len()];
        self.clamp_interior(
            i32::from(best.x) + dx,
            i32::from(best.y) + dy,
        )
    }

    /// One tick of the pack: found the den,
    /// gather and chorus at dusk, hunt through
    /// the night, trot home at dawn, and
    /// advance the verbs.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: pack, howl, verbs"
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
        fields: WolfFields<'_>,
    ) -> Vec<WolfEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.trail.len() != cells {
            self.trail = vec![0; cells];
            self.howl = vec![0; cells];
            self.scent = vec![0; cells];
            self.prey = vec![0; cells];
            self.earth = vec![0; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.chorus_cooldown = self.chorus_cooldown.saturating_sub(1);
        self.marked_cooldown = self.marked_cooldown.saturating_sub(1);
        self.alarm_cooldown = self.alarm_cooldown.saturating_sub(1);
        self.hide_ticks = self.hide_ticks.saturating_sub(1);
        let _ = front_intensity;
        // Hunger always climbs; takedowns feed it
        // back down. A fed pack sings and rests.
        if self.ticks.is_multiple_of(24) {
            self.hunger = (self.hunger + 1).min(100);
        }

        if !self.founded {
            self.found(season, fields);
            let (alphas, hunters, yearlings, pups) =
                self.pack_counts();
            events.push(WolfEvent::Founded {
                alphas: u8::try_from(alphas).unwrap_or(2),
                hunters: u8::try_from(hunters).unwrap_or(0),
                yearlings: u8::try_from(yearlings).unwrap_or(0),
                pups: u8::try_from(pups).unwrap_or(0),
            });
        }

        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            match phase {
                SunPhase::Dusk => {
                    // A new outing: fresh latches, a
                    // fresh boundary circuit, and the
                    // dusk chorus begins.
                    self.gather_latched = false;
                    self.chorus_latched = false;
                    self.rival_latched = false;
                    self.fed_latched = false;
                    self.tour_mask = 0;
                    self.tour_done = false;
                    if wolf_comes_out(front) && self.hide_ticks == 0 {
                        self.howling_ticks = WOLF_HOWL_TICKS;
                        self.howl_radius = 0;
                    }
                },
                SunPhase::Night => {
                    self.chorus_latched = false;
                    self.rival_latched = false;
                    if wolf_comes_out(front) && self.hide_ticks == 0 {
                        self.howling_ticks = WOLF_HOWL_TICKS;
                        self.howl_radius = 0;
                    }
                },
                SunPhase::Dawn | SunPhase::Day => {
                    if self.gather_latched {
                        self.outings =
                            self.outings.saturating_add(1);
                        events.push(WolfEvent::Returned {
                            outings: self.outings,
                        });
                        self.gather_latched = false;
                    }
                    self.tour_mask = 0;
                    self.howling_ticks = 0;
                },
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);

        let hunt_phase =
            matches!(phase, SunPhase::Dusk | SunPhase::Night);
        let fair = wolf_comes_out(front);
        self.scent_carries = wolf_scent_carries(front);
        // A fed pack still choruses but hunts
        // half-heartedly; hunger is the throttle.
        let hungry = self.hunger >= WOLF_HUNGER_HUNT;
        let active = fair && self.hide_ticks == 0 && hunt_phase;
        // Summer pups play at the rendezvous by
        // day while the hunters sleep it off.
        let pup_play = fair
            && self.hide_ticks == 0
            && season == Season::Summer
            && matches!(phase, SunPhase::Day | SunPhase::Dusk);
        let returning = (matches!(phase, SunPhase::Dawn | SunPhase::Day)
            || !fair)
            && self.pack.iter().any(|wolf| {
                wolf.out && wolf.role != WolfRole::Pup
            });

        // The gather: staggered out of the den at
        // dusk. Alphas first, hunters fan out,
        // yearlings stay closer, pups to the
        // rendezvous. Winter night: huddle first,
        // hunt after the chorus.
        if active || pup_play {
            let mut newly = 0u32;
            for (i, wolf) in self.pack.iter_mut().enumerate() {
                let pup_out = wolf.role == WolfRole::Pup
                    && (season == Season::Summer
                        || season == Season::Spring);
                if wolf.role == WolfRole::Pup && !pup_out {
                    continue;
                }
                if wolf.role != WolfRole::Pup && !active {
                    continue;
                }
                let due = self.phase_ticks
                    >= u32::try_from(i).unwrap_or(0)
                        * WOLF_GATHER_STAGGER;
                if due && !wolf.out {
                    wolf.out = true;
                    wolf.pos = self.den;
                    wolf.carrying = false;
                    wolf.busy_ticks = 0;
                    wolf.stamina = WOLF_STAMINA_MAX;
                    wolf.mood = if pup_out {
                        WolfMood::Playing
                    } else {
                        WolfMood::Scouting
                    };
                    wolf.target = if pup_out {
                        self.rendezvous
                    } else {
                        self.den
                    };
                    newly += 1;
                }
            }
            if newly > 0 && active && !self.gather_latched {
                self.gather_latched = true;
                self.gathers = self.gathers.saturating_add(1);
                if hungry {
                    self.hunts = self.hunts.saturating_add(1);
                }
                events.push(WolfEvent::Gather { out: newly });
            }
        }

        // The chorus: voices join, the howl ring
        // propagates outward tick by tick, and a
        // rival pack answers from the board edge.
        if self.howling_ticks > 0 && fair && self.hide_ticks == 0 {
            if !self.chorus_latched {
                self.chorus_latched = true;
                self.choruses = self.choruses.saturating_add(1);
                let voices = u32::try_from(
                    self.pack
                        .iter()
                        .filter(|w| w.role != WolfRole::Pup)
                        .count(),
                )
                .unwrap_or(0);
                events.push(WolfEvent::Chorus { voices });
            }
            self.howling_ticks = self.howling_ticks.saturating_sub(1);
            self.howl_radius = self.howl_radius.saturating_add(1);
            self.paint_howl_ring();
            let edge_reach = u32::from(self.width.max(self.height));
            if !self.rival_latched
                && self.howl_radius >= edge_reach / 2
            {
                self.rival_latched = true;
                self.rival_answers =
                    self.rival_answers.saturating_add(1);
                // The rival marks its own edge.
                let edge = self.clamp_interior(
                    i32::from(self.width) - 2,
                    i32::from(self.den.y),
                );
                self.paint_scent(edge, 8);
                events.push(WolfEvent::RivalAnswer {
                    choruses: self.choruses,
                });
            }
            // Hunters pause and sing with the pack
            // while the ring is young.
            if self.howl_radius < 12 {
                for wolf in &mut self.pack {
                    if wolf.out
                        && wolf.role != WolfRole::Pup
                        && wolf.mood == WolfMood::Scouting
                    {
                        wolf.mood = WolfMood::Howling;
                        wolf.busy_ticks = 10;
                    }
                }
            }
        }

        // Alarm: a sprinting head at the den, a
        // predator waiting there, or flame at the
        // den scatters the pups in and calls the
        // hunters home. Predators elsewhere are
        // just scenery — nobody hunts the pack.
        let any_out = self.pack.iter().any(|wolf| wolf.out);
        let flame_near = self
            .index(self.den)
            .map_or(0, |idx| fields.at(idx).1)
            > 0;
        let scatter = any_out
            && (flame_near
                || (sprinting
                    && manhattan(head, self.den) <= WOLF_ALARM_RADIUS)
                || predators.iter().any(|&predator| {
                    manhattan(predator, self.den)
                        <= WOLF_PREDATOR_RADIUS
                }));
        if scatter {
            for wolf in &mut self.pack {
                wolf.out = false;
                wolf.mood = WolfMood::Home;
                wolf.pos = self.den;
                wolf.carrying = false;
                wolf.busy_ticks = 0;
            }
            self.hide_ticks = WOLF_HIDE_TICKS;
            self.howling_ticks = 0;
            self.chorus_ticks = 0;
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = WOLF_ALARM_COOLDOWN;
                self.alarms = self.alarms.saturating_add(1);
                events.push(WolfEvent::Alarm {
                    alarms: self.alarms,
                });
            }
        }

        // Pack life: scouts fan out, hunters
        // encircle and stalk, the chase burns
        // stamina, takedowns feed hunger down and
        // pups at the rendezvous, pups play.
        let den = self.den;
        let rendezvous = self.rendezvous;
        for i in 0..self.pack.len() {
            if !self.pack[i].out {
                continue;
            }
            if returning && self.pack[i].role != WolfRole::Pup {
                self.pack[i].mood = WolfMood::Returning;
                self.pack[i].target = den;
            }
            if !fair {
                self.pack[i].mood = WolfMood::Returning;
                self.pack[i].target = den;
            }
            match self.pack[i].mood {
                WolfMood::Home => {},
                WolfMood::Howling => {
                    self.pack[i].busy_ticks =
                        self.pack[i].busy_ticks.saturating_sub(1);
                    if self.pack[i].busy_ticks == 0 {
                        self.pack[i].mood = WolfMood::Scouting;
                        self.pack[i].target = den;
                    }
                },
                WolfMood::Stalking => {
                    self.pack[i].busy_ticks =
                        self.pack[i].busy_ticks.saturating_sub(1);
                    if self.pack[i].busy_ticks == 0 {
                        // The burst: chase begins.
                        self.chases = self.chases.saturating_add(1);
                        self.pack[i].mood = WolfMood::Chasing;
                        self.pack[i].busy_ticks = 14;
                    }
                },
                WolfMood::Chasing => {
                    // Stamina against prey: the chase
                    // runs the wolf two cells a tick
                    // toward the ground's heart while
                    // stamina drains; packmates near
                    // the prey raise the odds.
                    self.pack[i].stamina =
                        self.pack[i].stamina.saturating_sub(7);
                    self.pack[i].busy_ticks =
                        self.pack[i].busy_ticks.saturating_sub(1);
                    let pos = self.pack[i].pos;
                    let target = self.pack[i].target;
                    for _ in 0..2 {
                        let cur = self.pack[i].pos;
                        if cur == target {
                            break;
                        }
                        self.pack[i].pos = step_toward(cur, target);
                    }
                    let _ = pos;
                    if self.pack[i].busy_ticks == 0
                        || self.pack[i].stamina == 0
                    {
                        let ground = self.pack[i].target;
                        let density = u64::from(self.prey_at(ground));
                        let pack_near = self
                            .pack
                            .iter()
                            .filter(|w| {
                                w.out
                                    && w.role != WolfRole::Pup
                                    && manhattan(w.pos, ground) <= 6
                            })
                            .count() as u64;
                        let luck = hash(
                            self.seed
                                ^ u64::from(self.pack[i].picks)
                                    .wrapping_mul(271),
                            usize::try_from(self.ticks / 16)
                                .unwrap_or(0)
                                + i,
                        ) % 100;
                        let chance = density / 10
                            + pack_near * 4
                            + if hungry { 8 } else { 0 }
                            + u64::from(self.pack[i].stamina) / 16;
                        if luck < chance.max(12) {
                            // Takedown: the prey scatters
                            // and is gone; the pack eats.
                            self.takedowns =
                                self.takedowns.saturating_add(1);
                            self.hunger = self
                                .hunger
                                .saturating_sub(WOLF_HUNGER_FEED);
                            self.pack[i].carrying = true;
                            if let Some(idx) = self.index(ground)
                                && let Some(cell) =
                                    self.prey.get_mut(idx)
                            {
                                *cell = cell.saturating_sub(80);
                            }
                            events.push(WolfEvent::Takedown {
                                takedowns: u32::try_from(
                                    self.takedowns
                                        .min(u64::from(u32::MAX)),
                                )
                                .unwrap_or(u32::MAX),
                            });
                            // Witnessed from the ring?
                            if !sprinting
                                && manhattan(head, ground)
                                    <= WOLF_WATCH_MAX
                                && manhattan(head, ground)
                                    >= WOLF_WATCH_MIN
                            {
                                self.takedown_witnesses = self
                                    .takedown_witnesses
                                    .saturating_add(1);
                                self.takedown_points = self
                                    .takedown_points
                                    .saturating_add(
                                        WOLF_TAKEDOWN_POINTS,
                                    );
                                events.push(
                                    WolfEvent::TakedownWitness {
                                        points: WOLF_TAKEDOWN_POINTS,
                                        total: self
                                            .takedown_witnesses,
                                    },
                                );
                            }
                            self.pack[i].target = rendezvous;
                            self.pack[i].mood = WolfMood::Feeding;
                            self.pack[i].busy_ticks = 0;
                        } else {
                            self.escapes =
                                self.escapes.saturating_add(1);
                            self.pack[i].picks =
                                self.pack[i].picks.saturating_add(1);
                            self.pack[i].stamina =
                                WOLF_STAMINA_MAX / 2;
                            let wolf = self.pack[i];
                            self.pack[i].target =
                                self.pick_target(&wolf, i, fields);
                            self.pack[i].mood = WolfMood::Scouting;
                        }
                    }
                },
                WolfMood::Feeding => {
                    // Carrying food home: trot to the
                    // rendezvous, feed pups, eat, then
                    // hunt again if still hungry.
                    let pos = self.pack[i].pos;
                    let target = self.pack[i].target;
                    if pos != target {
                        self.pack[i].pos = step_toward(pos, target);
                    } else if self.pack[i].carrying {
                        self.pack[i].carrying = false;
                        let (_, _, _, pups) = self.pack_counts();
                        if pups > 0 {
                            self.pup_feedings =
                                self.pup_feedings.saturating_add(1);
                            if !self.fed_latched {
                                self.fed_latched = true;
                                events.push(WolfEvent::PupsFed {
                                    feedings: u32::try_from(
                                        self.pup_feedings
                                            .min(u64::from(u32::MAX)),
                                    )
                                    .unwrap_or(u32::MAX),
                                });
                            }
                        }
                        self.pack[i].busy_ticks = 70;
                    } else {
                        self.pack[i].busy_ticks =
                            self.pack[i].busy_ticks.saturating_sub(1);
                        if self.pack[i].busy_ticks == 0 {
                            self.pack[i].stamina = WOLF_STAMINA_MAX;
                            self.pack[i].picks =
                                self.pack[i].picks.saturating_add(1);
                            if self.hunger < 20 {
                                // Fed: sing and rest at
                                // the den instead of
                                // hunting again.
                                self.pack[i].target = den;
                                self.pack[i].mood =
                                    WolfMood::Howling;
                                self.pack[i].busy_ticks = 60;
                            } else {
                                let wolf = self.pack[i];
                                self.pack[i].target = self
                                    .pick_target(&wolf, i, fields);
                                self.pack[i].mood =
                                    WolfMood::Scouting;
                            }
                        }
                    }
                },
                WolfMood::Playing => {
                    // Pups wrestle at the rendezvous,
                    // churning the earth, then queue
                    // for another round.
                    let pos = self.pack[i].pos;
                    if pos == rendezvous {
                        if self.pack[i].busy_ticks == 0 {
                            self.pack[i].busy_ticks = 90;
                        }
                        self.pack[i].busy_ticks =
                            self.pack[i].busy_ticks.saturating_sub(1);
                        if self.pack[i].busy_ticks == 0 {
                            self.pup_plays =
                                self.pup_plays.saturating_add(1);
                            for cell_point in [den, rendezvous] {
                                if let Some(idx) =
                                    self.index(cell_point)
                                    && let Some(cell) =
                                        self.earth.get_mut(idx)
                                {
                                    *cell =
                                        cell.saturating_add(1).min(9);
                                }
                            }
                            self.pack[i].picks =
                                self.pack[i].picks.saturating_add(1);
                        }
                    } else {
                        self.pack[i].pos =
                            step_toward(pos, rendezvous);
                    }
                    if !pup_play && !active {
                        self.pack[i].mood = WolfMood::Returning;
                        self.pack[i].target = den;
                    }
                },
                WolfMood::Scouting | WolfMood::Returning => {
                    let pos = self.pack[i].pos;
                    let target = self.pack[i].target;
                    if pos == target {
                        if self.pack[i].mood
                            == WolfMood::Returning
                        {
                            self.pack[i].out = false;
                            self.pack[i].mood = WolfMood::Home;
                        } else if target == den {
                            // Just gathered: fan out, or
                            // rest if the pack is fed.
                            if hungry || self.hunger >= 20 {
                                let wolf = self.pack[i];
                                self.pack[i].target = self
                                    .pick_target(&wolf, i, fields);
                            } else {
                                self.pack[i].busy_ticks = 30;
                                self.pack[i].mood =
                                    WolfMood::Howling;
                            }
                        } else {
                            // In position around the prey:
                            // stalk, low and slow, then
                            // burst. Mark the post passed.
                            self.paint_scent(pos, 6);
                            self.pack[i].mood = WolfMood::Stalking;
                            self.pack[i].busy_ticks =
                                if self.scent_carries { 18 } else { 28 };
                            // Chase target: the ground's
                            // heart nearest this wolf.
                            let mut heart = pos;
                            let mut best = u32::MAX;
                            for &ground in &self.grounds {
                                let dist = manhattan(pos, ground);
                                if dist < best {
                                    best = dist;
                                    heart = ground;
                                }
                            }
                            self.pack[i].target = heart;
                        }
                        continue;
                    }
                    // Trot one cell toward the target,
                    // wearing the trail, renewing
                    // scent on posts passed.
                    let next = step_toward(pos, target);
                    self.pack[i].pos = next;
                    if let Some(idx) = self.index(next)
                        && let Some(cell) = self.trail.get_mut(idx)
                        && (*cell > 0
                            || self.ticks.is_multiple_of(4))
                    {
                        *cell = cell.saturating_add(1).min(9);
                    }
                    if self.is_post(next) {
                        self.paint_scent(next, 9);
                    }
                },
            }
        }

        // Weaning: at dusk the nursery works — a
        // finished stretch sends a pup (or a
        // yearling) hunting for good.
        if active && phase == SunPhase::Dusk {
            let (_, _, yearlings, pups) = self.pack_counts();
            if pups > 0 || yearlings > 0 {
                self.wean_progress =
                    self.wean_progress.saturating_add(1);
                if self.wean_progress >= WOLF_WEAN_TICKS {
                    self.wean_progress = 0;
                    self.weanings = self.weanings.saturating_add(1);
                    let from = if pups > 0 {
                        WolfRole::Pup
                    } else {
                        WolfRole::Yearling
                    };
                    for wolf in &mut self.pack {
                        if wolf.role == from {
                            wolf.role = match from {
                                WolfRole::Pup => WolfRole::Yearling,
                                _ => WolfRole::Hunter,
                            };
                            if wolf.out {
                                wolf.mood = WolfMood::Scouting;
                                wolf.target = den;
                            }
                            break;
                        }
                    }
                    let out = u32::try_from(
                        self.pack.iter().filter(|w| w.out).count(),
                    )
                    .unwrap_or(0);
                    events.push(WolfEvent::Weaned { out });
                }
            }
        }

        // Field upkeep: howl fades fast, scent
        // slower (slower still when it carries),
        // prey regrows toward the land, and worn
        // trails slowly grass over — the old
        // trails never quite vanish.
        if self.ticks.is_multiple_of(3) {
            for cell in &mut self.howl {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(if self.scent_carries {
            96
        } else {
            48
        }) {
            for cell in &mut self.scent {
                *cell = cell.saturating_sub(1);
            }
            // Posts are re-marked by passing wolves;
            // the ring never fully fades.
            let posts = self.posts.clone();
            for post in posts {
                if self.scent_at(post) < WOLF_SCENT_STRONG {
                    self.paint_scent(post, WOLF_SCENT_STRONG);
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
            for cell in &mut self.trail {
                if *cell > WOLF_TRAIL_MIN {
                    *cell -= 1;
                }
            }
        }

        self.out = u32::try_from(
            self.pack.iter().filter(|wolf| wolf.out).count(),
        )
        .unwrap_or(0);
        self.peak_out = self.peak_out.max(self.out);
        self.head_scent = self.scent_at(head);
        self.head_howl = self.howl_at(head);
        let winter_night =
            season == Season::Winter && phase == SunPhase::Night;
        self.state = if !self.founded {
            WolfState::Searching
        } else if self.hide_ticks > 0 {
            WolfState::Scattered
        } else if !fair && hunt_phase {
            WolfState::Sheltering
        } else if self.howling_ticks > 0 && self.out > 0 {
            WolfState::Howling
        } else if winter_night && !hungry && self.out > 0 {
            WolfState::Huddling
        } else if returning && self.out > 0 {
            WolfState::Returning
        } else if hunt_phase && self.out > 0 {
            if self.phase_ticks < 120 {
                WolfState::Gathering
            } else if self.hunger >= 20 {
                WolfState::Hunting
            } else {
                // Fed pack: out, but resting and
                // singing rather than hunting.
                WolfState::Resting
            }
        } else {
            WolfState::Resting
        };
        // Winter cohesion: a huddling pack pulls
        // tight to the den between hunts.
        if self.state == WolfState::Huddling {
            for wolf in &mut self.pack {
                if wolf.out && wolf.role != WolfRole::Pup {
                    wolf.pos = step_toward(wolf.pos, den);
                }
            }
        }

        // Chorus witness: quiet company in the
        // watch ring while the howl carries.
        let head_dist = manhattan(head, den);
        let listening = !sprinting
            && self.howling_ticks > 0
            && self.out > 0
            && (WOLF_WATCH_MIN..=WOLF_WATCH_MAX + 6)
                .contains(&head_dist)
            && self.chorus_cooldown == 0;
        if listening {
            self.chorus_ticks = self.chorus_ticks.saturating_add(1);
            if self.chorus_ticks >= WOLF_CHORUS_TICKS {
                self.chorus_ticks = 0;
                self.chorus_cooldown = WOLF_WITNESS_COOLDOWN;
                self.chorus_witnesses =
                    self.chorus_witnesses.saturating_add(1);
                self.chorus_points = self
                    .chorus_points
                    .saturating_add(WOLF_CHORUS_POINTS);
                events.push(WolfEvent::ChorusWitness {
                    points: WOLF_CHORUS_POINTS,
                    total: self.chorus_witnesses,
                });
            }
        } else if sprinting || self.howling_ticks == 0 {
            // Keep partial listening across the
            // chorus only; a sprint breaks it.
            if sprinting {
                self.chorus_ticks = 0;
            }
        }

        // Marked: quiet standing inside the
        // scent ring is tolerated, then marked.
        let in_ring = !sprinting
            && self.out > 0
            && self.in_territory(head)
            && self.marked_cooldown == 0;
        if in_ring {
            self.marked_ticks = self.marked_ticks.saturating_add(1);
            if self.marked_ticks >= WOLF_MARKED_TICKS {
                self.marked_ticks = 0;
                self.marked_cooldown = WOLF_WITNESS_COOLDOWN;
                self.marked = self.marked.saturating_add(1);
                self.marked_points = self
                    .marked_points
                    .saturating_add(WOLF_MARKED_POINTS);
                events.push(WolfEvent::Marked {
                    points: WOLF_MARKED_POINTS,
                    total: self.marked,
                });
            }
        } else if sprinting || self.out == 0 {
            self.marked_ticks = 0;
        }

        // Trail running: a worn-trail streak under
        // the head, paid when the head leaves it —
        // running with the pack.
        let moved = self.prev_head != Some(head);
        let wear = self.trail_at(head);
        if wear >= WOLF_TRAIL_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
            }
            self.follow_peak = self.follow_peak.max(wear);
        } else {
            if self.follow_cells >= WOLF_TRAIL_FOLLOW_MIN {
                let points =
                    wolf_trail_points(self.follow_cells, self.follow_peak);
                self.trail_runs = self.trail_runs.saturating_add(1);
                self.trail_points =
                    self.trail_points.saturating_add(points);
                events.push(WolfEvent::TrailRun {
                    points,
                    cells: self.follow_cells,
                    total: self.trail_runs,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }

        // Boundary tour: every scent post visited
        // in one outing completes the circuit.
        if hunt_phase && !self.posts.is_empty() && !self.tour_done {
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
                    self.tour_points.saturating_add(WOLF_TOUR_POINTS);
                events.push(WolfEvent::PostTour {
                    points: WOLF_TOUR_POINTS,
                    total: self.tours,
                });
            }
        }

        self.prev_head = Some(head);
        events
    }

    /// Pack glyph at a cell: the wolf itself,
    /// then den, rendezvous, scent posts,
    /// hunting grounds, howl, scent, churned
    /// earth, and the worn trails between.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if self.wolf_at(point).is_some() {
            return Some('♞');
        }
        if self.is_den(point) {
            return Some('⌂');
        }
        if self.is_rendezvous(point) {
            return Some('✿');
        }
        if self.is_post(point) {
            return Some('†');
        }
        if self.is_ground(point) {
            return Some('◎');
        }
        if self.howl_at(point) >= 7 {
            return Some('○');
        }
        if self.scent_at(point) >= 7 {
            return Some('∿');
        }
        if self.earth_at(point) >= 5 {
            return Some('▂');
        }
        match self.trail_at(point) {
            7..=9 => Some('∴'),
            4..=6 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (the pack and its den do; trails
    /// and scent do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.wolf_at(point).is_some() || self.is_den(point)
    }

    /// Glyph colour at a cell: slate grey for
    /// the pack, den green, amber scent posts,
    /// pale silver for the travelling howl.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if self.wolf_at(point).is_some() {
            return Some((190, 198, 215));
        }
        if self.is_den(point) {
            return Some((120, 190, 110));
        }
        if self.is_rendezvous(point) {
            return Some((230, 200, 140));
        }
        if self.is_post(point) {
            return Some((235, 180, 90));
        }
        if self.is_ground(point) {
            return Some((170, 220, 160));
        }
        if self.howl_at(point) >= 7 {
            return Some((210, 220, 255));
        }
        if self.scent_at(point) >= WOLF_SCENT_STRONG {
            return Some((220, 190, 130));
        }
        if self.trail_at(point) >= WOLF_TRAIL_MIN {
            return Some((185, 170, 150));
        }
        None
    }

    /// Web/screenshot wash: howl, scent, and
    /// game trails laid over the board. Same
    /// model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.wolf_at(point).is_some() {
            return Some(((170, 180, 200), 0.55));
        }
        if self.is_den(point) {
            return Some(((90, 150, 80), 0.45));
        }
        if self.is_rendezvous(point) {
            return Some(((230, 200, 140), 0.35));
        }
        if self.is_post(point) {
            return Some(((235, 180, 90), 0.4));
        }
        if self.is_ground(point) {
            return Some(((150, 200, 140), 0.25));
        }
        let howl = self.howl_at(point);
        if howl >= WOLF_SCENT_STRONG {
            return Some((
                (190, 205, 255),
                f32::from(howl).mul_add(0.02, 0.05),
            ));
        }
        let scent = self.scent_at(point);
        if scent >= WOLF_SCENT_STRONG {
            return Some((
                (220, 190, 130),
                f32::from(scent).mul_add(0.015, 0.05),
            ));
        }
        let wear = self.trail_at(point);
        if wear >= WOLF_TRAIL_MIN {
            return Some((
                (185, 170, 150),
                f32::from(wear).mul_add(0.015, 0.05),
            ));
        }
        if self.earth_at(point) >= 5 {
            return Some(((150, 120, 85), 0.12));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (alphas, hunters, yearlings, pups) = self.pack_counts();
        format!(
            "🐺 {} · pack {}A {}H {}Y {}P out {} · den ({},{}) posts {}/{} grounds {} · hunger {} howl {} trails {} sign {} head-scent {} · wean {}/{} · takedowns {} chases {} escapes {} pup-feeds {} · chorus {}/{} marked {}/{} trail {} tour {:b} · outings {} choruses {} rival {} alarms {} [/]",
            self.state.tag(),
            alphas,
            hunters,
            yearlings,
            pups,
            self.out,
            self.den.x,
            self.den.y,
            self.tour_mask.count_ones(),
            self.posts.len(),
            self.grounds.len(),
            self.hunger,
            self.howling_ticks,
            self.trail_cells(),
            self.sign_cells(),
            self.head_scent,
            self.wean_progress,
            WOLF_WEAN_TICKS,
            self.takedowns,
            self.chases,
            self.escapes,
            self.pup_feedings,
            self.chorus_ticks,
            WOLF_CHORUS_TICKS,
            self.marked_ticks,
            WOLF_MARKED_TICKS,
            self.follow_cells,
            self.tour_mask,
            self.outings,
            self.choruses,
            self.rival_answers,
            self.alarms,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.chorus_witnesses >= 1 {
            "Packmate"
        } else if self.takedown_witnesses >= 1 {
            "Hunt Witness"
        } else if self.chorus_witnesses >= 1 {
            "Chorus Listener"
        } else if self.marked >= 1 {
            "Tolerated Stranger"
        } else if self.trail_runs >= 2 {
            "Trail Runner"
        } else if self.gathers >= 1 {
            "Territory Watcher"
        } else {
            "Unmarked Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐺 Wolf: {} outing(s), {} gather(s), {} chorus(es), {} rival answer(s), {} hunt(s), {} chase(s), {} takedown(s), {} escape(s), {} pup feeding(s), {} pup play(s), {} weaning(s), {} alarm(s), {} chorus witnessing(s) +{} pts, {} marking(s) +{} pts, {} trail(s) run +{} pts, {} boundary tour(s) +{} pts, {} takedown witnessing(s) +{} pts, peak {} out — {}",
            self.outings,
            self.gathers,
            self.choruses,
            self.rival_answers,
            self.hunts,
            self.chases,
            self.takedowns,
            self.escapes,
            self.pup_feedings,
            self.pup_plays,
            self.weanings,
            self.alarms,
            self.chorus_witnesses,
            self.chorus_points,
            self.marked,
            self.marked_points,
            self.trail_runs,
            self.trail_points,
            self.tours,
            self.tour_points,
            self.takedown_witnesses,
            self.takedown_points,
            self.peak_out,
            self.rank(),
        )]
    }
}

/// One cell toward `target`, alternating axes
/// by parity so trails read as game trails.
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
    /// wolf fields if they are stale.
    pub fn ensure_wolf(&mut self) {
        self.ensure_otter();
        self.wolf.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the wolf marks (`/`), with audio,
    /// narration, and chat confirmation like every
    /// view verb.
    pub fn toggle_wolf_view(&mut self) -> bool {
        self.ensure_wolf();
        let view = self.wolf.toggle_view();
        self.emit_audio(AudioEvent::Wolf {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Wolf,
            if view {
                format!(
                    "Wolf view on: the pack is {}, {} out, den at ({}, {}) with {} scent posts and {} hunting grounds; listen to the dusk chorus quietly, stand inside the scent ring, run the game trails, and tour the boundary posts in one outing",
                    self.wolf.state.name(),
                    self.wolf.out,
                    self.wolf.den.x,
                    self.wolf.den.y,
                    self.wolf.posts.len(),
                    self.wolf.grounds.len(),
                )
            } else {
                "Wolf view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Wolf: pack marks {} (/ toggles; hear the chorus, stand in the scent ring, tour the boundary).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Wolf tick (see `wolf.rs`): the pack over
    /// the final flora, flame, terrain, ice,
    /// water, deer, and rabbits of the tick,
    /// after the otter family and before the
    /// Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_wolf(&mut self) {
        if self.state != GameState::Playing
            || !WolfEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_wolf();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // Foxes and owls near the den are the
        // pups' danger; the engine only scatters
        // for one waiting at the den itself.
        let mut predators: Vec<Point> = self
            .fox
            .population
            .iter()
            .map(|fox| fox.pos)
            .collect();
        predators.extend(self.owl.population.iter().map(|owl| owl.pos));
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let mut prey_animals = vec![0u8; flora.len()];
        for deer in &self.deer.population {
            let idx = usize::from(deer.pos.y) * usize::from(self.width)
                + usize::from(deer.pos.x);
            if let Some(cell) = prey_animals.get_mut(idx) {
                *cell = cell.saturating_add(2);
            }
        }
        for rabbit in &self.rabbit.population {
            let idx = usize::from(rabbit.pos.y)
                * usize::from(self.width)
                + usize::from(rabbit.pos.x);
            if let Some(cell) = prey_animals.get_mut(idx) {
                *cell = cell.saturating_add(1);
            }
        }
        let fields = WolfFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            prey_animals: &prey_animals,
        };
        let events = self.wolf.on_tick(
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
                WolfEvent::Founded {
                    alphas,
                    hunters,
                    yearlings,
                    pups,
                } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "A wolf pack founded its den: {alphas} alphas, {hunters} hunters, {yearlings} yearlings, {pups} pups; scent posts ring the territory and game trails lead to the hunting grounds"
                        ),
                    );
                },
                WolfEvent::Gather { out } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 0,
                        detail: u8::try_from(out.min(15)).unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐺 THE PACK GATHERS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "The pack is gathering for the hunt: {out} out so far; quiet company in the watch ring hears the chorus"
                        ),
                    );
                },
                WolfEvent::Chorus { voices } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 1,
                        detail: u8::try_from(voices.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐺 HOWLING".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "The pack is howling in chorus: {voices} voices carrying across the board"
                        ),
                    );
                },
                WolfEvent::RivalAnswer { choruses } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "A rival pack answered from the board's edge ({choruses} chorus(es) this run); the boundary holds"
                        ),
                    );
                },
                WolfEvent::Takedown { takedowns } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 0,
                        detail: 9,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "The chase ended in a takedown; the prey scattered and the pack will eat ({takedowns} takedown(s) this run)"
                        ),
                    );
                },
                WolfEvent::TakedownWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐺 TAKEDOWN WITNESSED +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "Witnessed the takedown from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                WolfEvent::PupsFed { feedings } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "Hunters fed the pups at the rendezvous ({feedings} feeding(s) this run)"
                        ),
                    );
                },
                WolfEvent::Weaned { out } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 0,
                        detail: u8::try_from(out.min(15)).unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "A young wolf weaned and joined the hunt: {out} out now"
                        ),
                    );
                },
                WolfEvent::Alarm { alarms } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 2,
                        detail: 6,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐺 PUPS SCATTERED".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "The pups scattered into the den ({alarms} alarm(s) this run); the pack will gather again when it is quiet"
                        ),
                    );
                },
                WolfEvent::ChorusWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐺 CHORUS HEARD +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "Heard the howl chorus in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                WolfEvent::Marked { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐺 MARKED TOLERATED +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "Stood inside the scent ring and were marked tolerated: +{points} points ({total} marking(s) this run)"
                        ),
                    );
                },
                WolfEvent::TrailRun {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐺 RAN WITH THE PACK +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "Ran a worn game trail with the pack: {cells} cells, +{points} points ({total} trail(s) this run)"
                        ),
                    );
                },
                WolfEvent::PostTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐺 BOUNDARY COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "Toured every scent post in one outing: the boundary is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                WolfEvent::Returned { outings } => {
                    self.emit_audio(AudioEvent::Wolf {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wolf,
                        format!(
                            "The pack trotted home to rest: {outings} outing(s) this run"
                        ),
                    );
                },
            }
        }
    }
}
