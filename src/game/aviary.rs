//! Aviary Engine: the meadow finally has wings.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! plus the staged pollinator frame): the board now
//! grows flora, opens 700 bloom cells, sets 101 ripe
//! fruit cells, banks honey, and grazes prey through
//! all of it — and not one bird has ever flown over
//! any of it. `bird` appears in zero source files.
//! Fruit waits for the snake or rots where it hangs,
//! seeds travel only on the snake's back, dawn breaks
//! in silence over a shadow engine that carefully
//! moves the sun, and nothing on the board ever
//! startles. The meadow is a garden with no sky.
//!
//! The Aviary Engine puts the missing sky on the
//! board:
//!
//! * **A real flock.** Deterministic roosts hang in
//!   dense canopy and pine, each launching finches,
//!   songbirds, and a crow; one owl keeps the first
//!   roost. Birds are agents with a home, a route,
//!   a meal, and a mood — perched, flying, foraging,
//!   flushed, or roosting — and flying birds keep
//!   separation from their flockmates, so the flock
//!   reads as a flock, not a queue.
//! * **Foraging and seed dispersal.** Songbirds and
//!   crows work ripe pollinator fruit (eating it
//!   down, competing with the head and the prey);
//!   finches work mature grass and brush seed heads.
//!   A meal becomes cargo: after digestion the bird
//!   drops the seed over sparse damp ground and the
//!   Flora Engine takes it from there. The meadow
//!   now plants itself at flying speed, in places
//!   the snake has never been.
//! * **Alarm.** Perched and foraging birds flush
//!   when the head comes close — crows are bold,
//!   finches are not, and a snake concealed in flora
//!   gets twice as close before the sky notices.
//!   A flush is contagious and loud: nearby prey
//!   bolt from the alarm call, so hunting under a
//!   flock costs stealth. A concealed snake that
//!   actually reaches a bird catches it.
//! * **The day has a soundtrack.** The flock sings
//!   the dawn chorus from its roosts, returns at
//!   dusk, and sleeps through the night — when the
//!   owl wakes instead and hunts the same prey the
//!   snake is stalking, occasionally taking one
//!   first. Leaf-fall fronts gather the whole flock
//!   into a murmuration that circles the board.
//! * **Weather and flame.** Rain, storm, snow, and
//!   frost ground the flock at its roosts; gales
//!   shove flying birds downwind; flame eats a
//!   roost and the flock relocates. Nests strengthen
//!   while birds come home at dusk, and a strong
//!   nest under a Bloom front fledges a new bird
//!   into the flock at dawn.
//! * **Visible.** Birds, nests, and roosts paint in
//!   terminal, web, and screenshot; `]` toggles
//!   them, and the HUD segment reports the flock
//!   live.
//!
//! Pure arithmetic over flora kind/density, moisture,
//! water, flame, smoke, wind, fruit, front, and sun
//! phase: the same meadow always raises the same
//! flock, and the birds fly the same routes in
//! terminal, web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks between bird movement steps.
pub const BIRD_STEP_TICKS: u64 = 2;
/// Most birds on the board at once.
pub const FLOCK_CAP: usize = 24;
/// Birds one founder roost launches.
pub const BIRDS_PER_ROOST: usize = 5;
/// Strongest a nest gets.
pub const NEST_MAX: u8 = 9;
/// Nest strength a fledging needs.
pub const FLEDGE_NEST_MIN: u8 = 6;
/// Fruit ripeness a bird will work.
pub const BIRD_FRUIT_MIN: u8 = 5;
/// Flora density a finch reads as a seed head.
pub const SEED_HEAD_MIN: u8 = 6;
/// Ticks between alarm calls the frontend hears.
pub const ALARM_COOLDOWN_TICKS: u32 = 90;
/// Radius prey bolt from an alarm call.
pub const ALARM_PREY_RADIUS: u16 = 7;
/// Ticks a flushed bird bursts away from danger.
pub const FLUSH_TICKS: u16 = 12;
/// Points a caught bird pays.
pub const BIRD_CATCH_POINTS: u32 = 25;
/// Stamina a caught bird restores.
pub const BIRD_CATCH_STAMINA: f32 = 8.0;
/// Stamina the dawn chorus restores.
pub const CHORUS_STAMINA: f32 = 2.0;
/// Wind speed that shoves a flying bird downwind.
pub const BIRD_DRIFT_WIND_MIN: i8 = 6;
/// Ticks an owl rests between strikes.
pub const OWL_STRIKE_COOLDOWN: u32 = 300;

/// Who is on the wing. Diet, nerve, and hours differ.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum BirdKind {
    /// Seed-head specialist, first to flush.
    #[default]
    Finch,
    /// Fruit eater, the dawn chorus's lead voice.
    Songbird,
    /// Bold, clever, works fruit and seed alike.
    Crow,
    /// Night hunter; roosts through the day.
    Owl,
}

impl BirdKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Finch => "finch",
            Self::Songbird => "songbird",
            Self::Crow => "crow",
            Self::Owl => "owl",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Finch => 'v',
            Self::Songbird => '♪',
            Self::Crow => 'W',
            Self::Owl => '◉',
        }
    }

    /// How close the head gets before this bird
    /// flushes (halved against a concealed snake).
    #[must_use]
    pub const fn flush_radius(self) -> u16 {
        match self {
            Self::Finch => 4,
            Self::Songbird => 3,
            Self::Crow | Self::Owl => 2,
        }
    }

    /// Whether this bird works ripe fruit.
    #[must_use]
    pub const fn eats_fruit(self) -> bool {
        matches!(self, Self::Songbird | Self::Crow)
    }

    /// Whether this bird works seed heads.
    #[must_use]
    pub const fn eats_seed(self) -> bool {
        matches!(self, Self::Finch | Self::Crow)
    }

    /// Whether this bird keeps night hours.
    #[must_use]
    pub const fn nocturnal(self) -> bool {
        matches!(self, Self::Owl)
    }
}

/// What one bird is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize,
    Deserialize,
)]
pub enum BirdState {
    /// Sitting in cover, deciding.
    #[default]
    Perched,
    /// On a route to food, home, or a waypoint.
    Flying,
    /// Down at a meal.
    Foraging,
    /// Bursting away from danger.
    Flushed,
    /// Home and asleep (or pretending to be).
    Roosting,
}

impl BirdState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Perched => "perched",
            Self::Flying => "flying",
            Self::Foraging => "foraging",
            Self::Flushed => "flushed",
            Self::Roosting => "roosting",
        }
    }
}

/// Whether birds fly under a front at all. Rain,
/// storm, snow, and frost ground the flock; a gale
/// still flies, badly.
#[must_use]
pub const fn birds_fly(front: Front) -> bool {
    !matches!(
        front,
        Front::Rain
            | Front::Storm
            | Front::Snowfall
            | Front::Frost
    )
}

/// Landscape snapshots one aviary tick reads. Bundled
/// so the tick signature stays honest as the stack
/// grows.
#[derive(Clone, Copy)]
pub struct AviaryFields<'a> {
    pub density: &'a [u8],
    pub kind: &'a [u8],
    pub moisture: &'a [u8],
    pub depth: &'a [u8],
    pub flame: &'a [u8],
    pub smoke: &'a [u8],
    pub wind_vx: &'a [i8],
    pub wind_vy: &'a [i8],
    /// Pollinator fruit ripeness per cell.
    pub fruit: &'a [u8],
}

impl AviaryFields<'_> {
    fn at(
        &self,
        idx: usize,
    ) -> (u8, u8, u8, u8, u8, u8, i8, i8, u8) {
        (
            self.density.get(idx).copied().unwrap_or(0),
            self.kind.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.smoke.get(idx).copied().unwrap_or(0),
            self.wind_vx.get(idx).copied().unwrap_or(0),
            self.wind_vy.get(idx).copied().unwrap_or(0),
            self.fruit.get(idx).copied().unwrap_or(0),
        )
    }
}

/// One bird: a real agent with a home, a route, a
/// meal in its gut, and opinions about snakes.
/// Serialized with the run, so a rewind puts every
/// bird back where it was.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bird {
    pub pos: Point,
    pub home: Point,
    pub target: Point,
    pub kind: BirdKind,
    pub state: BirdState,
    /// Flora kind code of the seed being digested
    /// (0 = empty gut).
    pub cargo_kind: u8,
    /// Ticks until the cargo seed is dropped.
    pub digest_ticks: u16,
    /// Ticks left in the current perch/forage/flush.
    pub state_ticks: u16,
    /// Completed foraging trips.
    pub trips: u32,
    /// Meals eaten this run.
    pub meals: u32,
}

impl Default for Bird {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            home: Point::default(),
            target: Point::default(),
            kind: BirdKind::Finch,
            state: BirdState::Perched,
            cargo_kind: 0,
            digest_ticks: 0,
            state_ticks: 0,
            trips: 0,
            meals: 0,
        }
    }
}

/// Something the aviary engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AviaryEvent {
    /// Dawn: the flock sang from its roosts.
    Chorus { singers: u32 },
    /// Dusk: the flock came home.
    RoostReturn { birds: u32 },
    /// The head startled the flock; prey bolt.
    Alarm { flushed: u32, point: Point },
    /// A bird ate ripe fruit down at `point`.
    FruitEaten { point: Point, total: u32 },
    /// A digested seed was dropped at `point`.
    SeedDropped {
        point: Point,
        kind: u8,
        total: u32,
    },
    /// The concealed head caught a bird.
    Caught { kind: BirdKind, points: u32 },
    /// The owl reached the prey at `point`.
    OwlStrike { point: Point },
    /// A nest fledged a new bird into the flock.
    Fledged { flock: u32 },
    /// Flame ate a roost; the flock relocated.
    RoostBurned { roosts_left: u32 },
    /// Leaf-fall gathered the flock into a murmuration.
    Murmuration { birds: u32 },
}

/// The flock's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AviaryEngine {
    /// Aviary marks visible (`]` toggles). Survives
    /// reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Nest strength per cell, 0 = no roost.
    pub nest: Vec<u8>,
    /// The flock.
    pub birds: Vec<Bird>,
    /// Whether founder roosts have been seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Birds within three cells of the head.
    pub birds_near_head: u32,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Whether a murmuration is in progress.
    pub murmuring: bool,
    // Run ledger.
    pub ticks: u64,
    pub steps: u64,
    pub roosts_seeded: u32,
    pub roosts_burned: u32,
    pub birds_launched: u32,
    pub flights: u32,
    pub meals: u32,
    pub fruit_eaten: u32,
    pub seed_meals: u32,
    pub seeds_dropped: u32,
    pub flushes: u32,
    pub alarms: u32,
    pub choruses: u32,
    pub roost_returns: u32,
    pub caught: u32,
    pub catch_points: u32,
    pub owl_strikes: u32,
    pub fledged: u32,
    pub murmurations: u32,
    pub grounded_steps: u32,
    pub wind_blown: u32,
    pub peak_flying: u32,
    pub toggles: u32,
    alarm_cooldown: u32,
    owl_cooldown: u32,
    last_phase: Option<SunPhase>,
}

impl Default for AviaryEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            nest: Vec::new(),
            birds: Vec::new(),
            generated: false,
            head: Point::default(),
            birds_near_head: 0,
            phase: SunPhase::Day,
            murmuring: false,
            ticks: 0,
            steps: 0,
            roosts_seeded: 0,
            roosts_burned: 0,
            birds_launched: 0,
            flights: 0,
            meals: 0,
            fruit_eaten: 0,
            seed_meals: 0,
            seeds_dropped: 0,
            flushes: 0,
            alarms: 0,
            choruses: 0,
            roost_returns: 0,
            caught: 0,
            catch_points: 0,
            owl_strikes: 0,
            fledged: 0,
            murmurations: 0,
            grounded_steps: 0,
            wind_blown: 0,
            peak_flying: 0,
            toggles: 0,
            alarm_cooldown: 0,
            owl_cooldown: 0,
            last_phase: None,
        }
    }
}

impl AviaryEngine {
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

    /// Size the fields if the board changed. Founder
    /// roosts wait for the first tick's landscape
    /// snapshot: birds nest where the flora says.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.nest.len() == self.cells()
            && !self.nest.is_empty()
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
        self.nest = vec![0; self.cells()];
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.nest.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn nest_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.nest.get(idx).copied())
            .unwrap_or(0)
    }

    /// The bird standing on a cell, if any.
    #[must_use]
    pub fn bird_at(&self, point: Point) -> Option<&Bird> {
        self.birds.iter().find(|bird| bird.pos == point)
    }

    /// Roosts still standing.
    #[must_use]
    pub fn roost_count(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board cell count fits u32"
        )]
        {
            self.nest.iter().filter(|&&n| n > 0).count() as u32
        }
    }

    /// Birds currently on the wing.
    #[must_use]
    pub fn flying_count(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "flock size fits u32"
        )]
        {
            self.birds
                .iter()
                .filter(|bird| {
                    matches!(
                        bird.state,
                        BirdState::Flying | BirdState::Flushed
                    )
                })
                .count() as u32
        }
    }

    /// Found a roost directly (staged playtests) and
    /// launch its birds. Returns birds launched.
    pub fn found_roost(
        &mut self,
        point: Point,
        strength: u8,
        with_owl: bool,
    ) -> usize {
        let Some(idx) = self.index(point) else {
            return 0;
        };
        if self.nest.get(idx).copied().unwrap_or(0) > 0 {
            return 0;
        }
        if let Some(cell) = self.nest.get_mut(idx) {
            *cell = strength.clamp(1, NEST_MAX);
        }
        self.roosts_seeded =
            self.roosts_seeded.saturating_add(1);
        let kinds = [
            BirdKind::Finch,
            BirdKind::Songbird,
            BirdKind::Finch,
            BirdKind::Songbird,
            BirdKind::Crow,
        ];
        let mut launched = 0;
        for kind in kinds {
            if self.birds.len() >= FLOCK_CAP {
                break;
            }
            self.birds.push(Bird {
                pos: point,
                home: point,
                target: point,
                kind,
                state_ticks: 20,
                ..Bird::default()
            });
            launched += 1;
        }
        if with_owl && self.birds.len() < FLOCK_CAP {
            self.birds.push(Bird {
                pos: point,
                home: point,
                target: point,
                kind: BirdKind::Owl,
                state: BirdState::Roosting,
                ..Bird::default()
            });
            launched += 1;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "bird count fits u32"
        )]
        {
            self.birds_launched = self
                .birds_launched
                .saturating_add(launched as u32);
        }
        launched
    }

    /// Small deterministic hash per (seed, step, cell,
    /// salt), same family as the other landscape
    /// engines. No RNG stream is consumed.
    fn hash(&self, step: u64, idx: usize, salt: u64) -> u64 {
        let mut hash = self.seed
            ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ u64::try_from(idx)
                .unwrap_or(0)
                .wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ salt.wrapping_mul(0x1656_6679_19E3_779F);
        hash ^= hash >> 29;
        hash = hash.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        hash ^= hash >> 32;
        hash
    }

    /// Seed founder roosts from the landscape: birds
    /// nest in dense canopy and pine, spaced so the
    /// flock partitions the meadow, with a best-site
    /// fallback so a vegetated board always has a
    /// flock.
    fn seed_roosts(&mut self, fields: &AviaryFields<'_>) {
        self.generated = true;
        let max_roosts = (self.cells() / 300).clamp(1, 3);
        let mut homes: Vec<Point> = Vec::new();
        let mut best: Option<(i32, Point)> = None;
        for idx in 0..self.cells() {
            let (density, kind, moisture, depth, flame, ..) =
                fields.at(idx);
            let point = self.point_of(idx);
            if depth == 0 && flame == 0 && density >= 5 {
                let border = point.x == 0
                    || point.y == 0
                    || point.x + 1 >= self.width
                    || point.y + 1 >= self.height;
                let site = i32::from(density) * 2
                    - if border { 100 } else { 0 }
                    + match kind {
                        4 | 5 => 8,
                        3 => 4,
                        _ => 0,
                    }
                    + i32::from(moisture.min(6));
                if best.is_none_or(|(score, _)| site > score) {
                    best = Some((site, point));
                }
            }
            if homes.len() < max_roosts
                && density >= 6
                && matches!(kind, 4 | 5)
                && depth == 0
                && flame == 0
                && self.hash(0, idx, 0xB12D).is_multiple_of(13)
                && homes
                    .iter()
                    .all(|home| manhattan(*home, point) >= 8)
            {
                homes.push(point);
            }
        }
        if homes.is_empty()
            && let Some((_, point)) = best
        {
            homes.push(point);
        }
        for (i, home) in homes.into_iter().enumerate() {
            self.found_roost(home, 5, i == 0);
        }
    }

    /// One aviary tick: settle the head against the
    /// flock, sing/roost on phase turns, then fly
    /// every bird against the landscape. Events carry
    /// everything the frontend must announce or apply
    /// to flora, fruit, and prey.
    #[expect(
        clippy::too_many_arguments,
        reason = "one tick reads head, sky, and landscape"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        concealed: bool,
        phase: SunPhase,
        front: Front,
        nearest_prey: Option<Point>,
        fields: &AviaryFields<'_>,
    ) -> Vec<AviaryEvent> {
        let mut events = Vec::new();
        if !self.generated {
            self.seed_roosts(fields);
        }
        self.head = head;
        self.phase = phase;
        self.ticks = self.ticks.saturating_add(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.owl_cooldown =
            self.owl_cooldown.saturating_sub(1);

        // Phase turns: dawn chorus and fledging, dusk
        // roost return and nest strengthening.
        if self.last_phase != Some(phase) {
            let first = self.last_phase.is_none();
            self.last_phase = Some(phase);
            if !first {
                match phase {
                    SunPhase::Dawn => {
                        self.dawn(front, &mut events);
                    },
                    SunPhase::Dusk => {
                        self.dusk(&mut events);
                    },
                    SunPhase::Day | SunPhase::Night => {},
                }
            }
        }

        // Murmuration: leaf-fall gathers the flock.
        let murmuring = front == Front::LeafFall
            && matches!(phase, SunPhase::Day | SunPhase::Dawn)
            && birds_fly(front);
        if murmuring && !self.murmuring {
            self.murmuring = true;
            self.murmurations =
                self.murmurations.saturating_add(1);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "flock size fits u32"
            )]
            events.push(AviaryEvent::Murmuration {
                birds: self.birds.len() as u32,
            });
        } else if !murmuring {
            self.murmuring = false;
        }

        self.burn_roosts(fields, &mut events);
        self.settle_head(head, concealed, &mut events);

        if self.ticks.is_multiple_of(BIRD_STEP_TICKS) {
            self.steps = self.steps.saturating_add(1);
            self.bird_step(
                head,
                phase,
                front,
                nearest_prey,
                fields,
                &mut events,
            );
        }
        self.birds_near_head = {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "flock size fits u32"
            )]
            {
                self.birds
                    .iter()
                    .filter(|bird| {
                        manhattan(bird.pos, head) <= 3
                    })
                    .count() as u32
            }
        };
        self.peak_flying =
            self.peak_flying.max(self.flying_count());
        events
    }

    /// Dawn: non-owls sing from wherever they roosted;
    /// a strong nest under a Bloom front fledges.
    fn dawn(
        &mut self,
        front: Front,
        events: &mut Vec<AviaryEvent>,
    ) {
        let singers = {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "flock size fits u32"
            )]
            {
                self.birds
                    .iter()
                    .filter(|bird| !bird.kind.nocturnal())
                    .count() as u32
            }
        };
        if singers > 0 {
            self.choruses = self.choruses.saturating_add(1);
            events.push(AviaryEvent::Chorus { singers });
        }
        for bird in &mut self.birds {
            if !bird.kind.nocturnal()
                && bird.state == BirdState::Roosting
            {
                bird.state = BirdState::Perched;
                bird.state_ticks = 30;
            }
        }
        if front == Front::Bloom
            && self.birds.len() < FLOCK_CAP
            && let Some(idx) = self
                .nest
                .iter()
                .position(|&n| n >= FLEDGE_NEST_MIN)
        {
            if let Some(cell) = self.nest.get_mut(idx) {
                *cell = cell.saturating_sub(3);
            }
            let home = self.point_of(idx);
            let kind = if self.fledged.is_multiple_of(2) {
                BirdKind::Finch
            } else {
                BirdKind::Songbird
            };
            self.birds.push(Bird {
                pos: home,
                home,
                target: home,
                kind,
                state_ticks: 40,
                ..Bird::default()
            });
            self.fledged = self.fledged.saturating_add(1);
            self.birds_launched =
                self.birds_launched.saturating_add(1);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "flock size fits u32"
            )]
            events.push(AviaryEvent::Fledged {
                flock: self.birds.len() as u32,
            });
        }
    }

    /// Dusk: the flock comes home; nests strengthen
    /// where birds actually roost.
    fn dusk(&mut self, events: &mut Vec<AviaryEvent>) {
        let mut returning = 0u32;
        for bird in &mut self.birds {
            if bird.kind.nocturnal() {
                if bird.state == BirdState::Roosting {
                    bird.state = BirdState::Perched;
                    bird.state_ticks = 10;
                }
            } else {
                bird.target = bird.home;
                if bird.state != BirdState::Roosting {
                    bird.state = BirdState::Flying;
                    returning = returning.saturating_add(1);
                }
            }
        }
        if returning > 0 {
            self.roost_returns =
                self.roost_returns.saturating_add(1);
            events.push(AviaryEvent::RoostReturn {
                birds: returning,
            });
        }
        let homes: Vec<Point> =
            self.birds.iter().map(|bird| bird.home).collect();
        for home in homes {
            if let Some(idx) = self.index(home)
                && let Some(cell) = self.nest.get_mut(idx)
                && *cell > 0
            {
                *cell = (*cell + 1).min(NEST_MAX);
            }
        }
    }

    /// Flame eats roosts; homeless birds adopt the
    /// best remaining nest, or the board's centre.
    fn burn_roosts(
        &mut self,
        fields: &AviaryFields<'_>,
        events: &mut Vec<AviaryEvent>,
    ) {
        let mut burned: Vec<Point> = Vec::new();
        for idx in 0..self.cells() {
            let nest = self.nest.get(idx).copied().unwrap_or(0);
            let flame = fields.at(idx).4;
            if nest > 0 && flame > 0 {
                if let Some(cell) = self.nest.get_mut(idx) {
                    *cell = 0;
                }
                burned.push(self.point_of(idx));
            }
        }
        if burned.is_empty() {
            return;
        }
        self.roosts_burned = self.roosts_burned.saturating_add(
            u32::try_from(burned.len()).unwrap_or(0),
        );
        let fallback = self
            .nest
            .iter()
            .enumerate()
            .filter(|&(_, &n)| n > 0)
            .max_by_key(|&(_, &n)| n)
            .map_or(
                Point {
                    x: self.width / 2,
                    y: self.height / 2,
                },
                |(idx, _)| self.point_of(idx),
            );
        for bird in &mut self.birds {
            if burned.contains(&bird.home) {
                bird.home = fallback;
                bird.target = fallback;
                bird.state = BirdState::Flushed;
                bird.state_ticks = FLUSH_TICKS;
            }
        }
        events.push(AviaryEvent::RoostBurned {
            roosts_left: self.roost_count(),
        });
    }

    /// The head against the flock: a concealed snake
    /// on a bird's cell catches it; otherwise birds
    /// inside their nerve radius flush, contagiously,
    /// and the alarm goes up.
    fn settle_head(
        &mut self,
        head: Point,
        concealed: bool,
        events: &mut Vec<AviaryEvent>,
    ) {
        if concealed
            && let Some(idx) = self.birds.iter().position(|bird| {
                bird.pos == head
                    && matches!(
                        bird.state,
                        BirdState::Perched
                            | BirdState::Foraging
                            | BirdState::Roosting
                    )
            })
        {
            let bird = self.birds.remove(idx);
            let points = match bird.kind {
                BirdKind::Crow | BirdKind::Owl => {
                    BIRD_CATCH_POINTS + 15
                },
                _ => BIRD_CATCH_POINTS,
            };
            self.caught = self.caught.saturating_add(1);
            self.catch_points =
                self.catch_points.saturating_add(points);
            events.push(AviaryEvent::Caught {
                kind: bird.kind,
                points,
            });
            return;
        }
        let mut flushed = 0u32;
        let mut alarm_point = head;
        for bird in &mut self.birds {
            if !matches!(
                bird.state,
                BirdState::Perched | BirdState::Foraging
            ) {
                continue;
            }
            let radius = if concealed {
                bird.kind.flush_radius() / 2
            } else {
                bird.kind.flush_radius()
            };
            if manhattan(bird.pos, head) <= radius.max(1) {
                bird.state = BirdState::Flushed;
                bird.state_ticks = FLUSH_TICKS;
                flushed = flushed.saturating_add(1);
                alarm_point = bird.pos;
            }
        }
        if flushed > 0 {
            // Contagion: the whole neighbourhood goes up.
            for bird in &mut self.birds {
                if matches!(
                    bird.state,
                    BirdState::Perched | BirdState::Foraging
                ) && manhattan(bird.pos, alarm_point) <= 3
                {
                    bird.state = BirdState::Flushed;
                    bird.state_ticks = FLUSH_TICKS;
                    flushed = flushed.saturating_add(1);
                }
            }
            self.flushes = self.flushes.saturating_add(flushed);
            if self.alarm_cooldown == 0 {
                self.alarm_cooldown = ALARM_COOLDOWN_TICKS;
                self.alarms = self.alarms.saturating_add(1);
                events.push(AviaryEvent::Alarm {
                    flushed,
                    point: alarm_point,
                });
            }
        }
    }

    /// One movement step for the whole flock.
    #[expect(
        clippy::too_many_lines,
        reason = "one step: every bird state, kept together"
    )]
    fn bird_step(
        &mut self,
        head: Point,
        phase: SunPhase,
        front: Front,
        nearest_prey: Option<Point>,
        fields: &AviaryFields<'_>,
        events: &mut Vec<AviaryEvent>,
    ) {
        let grounded = !birds_fly(front);
        if grounded {
            self.grounded_steps =
                self.grounded_steps.saturating_add(1);
        }
        // Flock centroid for murmuration steering and
        // separation reference.
        let positions: Vec<Point> =
            self.birds.iter().map(|bird| bird.pos).collect();
        for i in 0..self.birds.len() {
            let bird = self.birds[i];
            // Digestion runs whatever the bird is doing;
            // the seed drops over sparse damp ground,
            // or anywhere dry once it has waited long.
            if bird.cargo_kind > 0 {
                let digest = bird.digest_ticks.saturating_sub(2);
                self.birds[i].digest_ticks = digest;
                if digest == 0
                    && let Some(idx) = self.index(bird.pos)
                {
                    let (density, _, moisture, depth, flame, ..) =
                        fields.at(idx);
                    let good = depth == 0
                        && flame == 0
                        && density <= 2
                        && moisture >= 2;
                    if good
                        || matches!(
                            bird.state,
                            BirdState::Perched
                                | BirdState::Roosting
                        )
                    {
                        let kind = bird.cargo_kind;
                        self.birds[i].cargo_kind = 0;
                        self.seeds_dropped = self
                            .seeds_dropped
                            .saturating_add(1);
                        events.push(AviaryEvent::SeedDropped {
                            point: bird.pos,
                            kind,
                            total: self.seeds_dropped,
                        });
                    } else {
                        self.birds[i].digest_ticks = 20;
                    }
                }
            }
            match bird.state {
                BirdState::Roosting => {
                    let wake = if bird.kind.nocturnal() {
                        phase == SunPhase::Night && !grounded
                    } else {
                        matches!(
                            phase,
                            SunPhase::Dawn | SunPhase::Day
                        ) && !grounded
                    };
                    if wake {
                        self.birds[i].state = BirdState::Perched;
                        self.birds[i].state_ticks = 10;
                    }
                },
                BirdState::Perched => {
                    let left =
                        bird.state_ticks.saturating_sub(2);
                    self.birds[i].state_ticks = left;
                    if left > 0 || grounded {
                        continue;
                    }
                    if self.murmuring && !bird.kind.nocturnal() {
                        self.birds[i].state = BirdState::Flying;
                        self.flights =
                            self.flights.saturating_add(1);
                        continue;
                    }
                    let night = phase == SunPhase::Night;
                    if bird.kind.nocturnal() != night
                        && !matches!(phase, SunPhase::Dusk)
                    {
                        // Wrong hours: go home and sleep.
                        self.birds[i].target = bird.home;
                        self.birds[i].state = BirdState::Flying;
                        self.flights =
                            self.flights.saturating_add(1);
                        continue;
                    }
                    if let Some(target) =
                        self.forage_target(i, fields)
                    {
                        self.birds[i].target = target;
                        self.birds[i].state = BirdState::Flying;
                        self.flights =
                            self.flights.saturating_add(1);
                    } else {
                        // Nothing worth flying to: sit a
                        // while longer, watching.
                        self.birds[i].state_ticks = 60;
                    }
                },
                BirdState::Foraging => {
                    let left =
                        bird.state_ticks.saturating_sub(2);
                    self.birds[i].state_ticks = left;
                    if left == 0 {
                        self.birds[i].target = bird.home;
                        self.birds[i].state = BirdState::Flying;
                        self.birds[i].trips =
                            bird.trips.saturating_add(1);
                        self.flights =
                            self.flights.saturating_add(1);
                    }
                },
                BirdState::Flushed => {
                    // Burst away from the head, two cells
                    // a step while the panic lasts.
                    let dx = i32::from(bird.pos.x)
                        - i32::from(head.x);
                    let dy = i32::from(bird.pos.y)
                        - i32::from(head.y);
                    let (sx, sy) = if dx.abs() >= dy.abs() {
                        (if dx == 0 { 1 } else { dx.signum() }, 0)
                    } else {
                        (0, if dy == 0 { 1 } else { dy.signum() })
                    };
                    let mut pos = bird.pos;
                    for _ in 0..2 {
                        pos = shift(
                            pos,
                            sx,
                            sy,
                            self.width,
                            self.height,
                        );
                    }
                    self.birds[i].pos = pos;
                    let left =
                        bird.state_ticks.saturating_sub(2);
                    self.birds[i].state_ticks = left;
                    if left == 0 {
                        self.birds[i].target = bird.home;
                        self.birds[i].state = BirdState::Flying;
                    }
                },
                BirdState::Flying => {
                    if grounded
                        && manhattan(bird.pos, bird.home) > 1
                    {
                        // Weather caught it out: make for
                        // home anyway, low and unhappy.
                        self.birds[i].target = bird.home;
                    }
                    let target = if self.murmuring
                        && !bird.kind.nocturnal()
                    {
                        self.murmuration_waypoint(i, &positions)
                    } else if bird.kind.nocturnal()
                        && phase == SunPhase::Night
                        && self.owl_cooldown == 0
                    {
                        nearest_prey.unwrap_or(bird.target)
                    } else {
                        bird.target
                    };
                    let mut next = step_toward(
                        bird.pos,
                        target,
                        self.width,
                        self.height,
                    );
                    // Separation: never stack two birds
                    // on one cell if a sidestep exists.
                    if manhattan(next, target) > 1
                        && positions
                            .iter()
                            .enumerate()
                            .any(|(j, &p)| j != i && p == next)
                    {
                        let side = shift(
                            bird.pos,
                            0,
                            1,
                            self.width,
                            self.height,
                        );
                        if side != bird.pos
                            && !positions.contains(&side)
                        {
                            next = side;
                        }
                    }
                    // Gale drift.
                    if let Some(idx) = self.index(next) {
                        let (.., wind_vx, wind_vy, _) =
                            fields.at(idx);
                        if wind_vx.abs() >= BIRD_DRIFT_WIND_MIN
                            || wind_vy.abs()
                                >= BIRD_DRIFT_WIND_MIN
                        {
                            next = shift(
                                next,
                                i32::from(wind_vx.signum()),
                                i32::from(wind_vy.signum()),
                                self.width,
                                self.height,
                            );
                            self.wind_blown = self
                                .wind_blown
                                .saturating_add(1);
                        }
                    }
                    self.birds[i].pos = next;
                    // Owl strike: reached the prey.
                    if bird.kind.nocturnal()
                        && phase == SunPhase::Night
                        && self.owl_cooldown == 0
                        && nearest_prey == Some(next)
                    {
                        self.owl_cooldown =
                            OWL_STRIKE_COOLDOWN;
                        self.owl_strikes = self
                            .owl_strikes
                            .saturating_add(1);
                        self.birds[i].target = bird.home;
                        events.push(AviaryEvent::OwlStrike {
                            point: next,
                        });
                        continue;
                    }
                    // A roost is a tree, not a cell:
                    // arriving within one cell of home
                    // counts, or a roosting owl would
                    // block the whole flock's landing.
                    if next == target
                        || (target == bird.home
                            && manhattan(next, bird.home) <= 1)
                    {
                        self.arrive(i, phase, fields, events);
                    }
                },
            }
        }
    }

    /// A flying bird reached its target: home means
    /// perch or roost, food means eat.
    fn arrive(
        &mut self,
        i: usize,
        phase: SunPhase,
        fields: &AviaryFields<'_>,
        events: &mut Vec<AviaryEvent>,
    ) {
        let bird = self.birds[i];
        if bird.target == bird.home
            && manhattan(bird.pos, bird.home) <= 1
        {
            let sleep = if bird.kind.nocturnal() {
                phase != SunPhase::Night
            } else {
                matches!(phase, SunPhase::Night | SunPhase::Dusk)
            };
            self.birds[i].state = if sleep {
                BirdState::Roosting
            } else {
                BirdState::Perched
            };
            self.birds[i].state_ticks = 40;
            return;
        }
        // At the meal: eat what is actually here.
        let Some(idx) = self.index(bird.pos) else {
            self.birds[i].state = BirdState::Perched;
            self.birds[i].state_ticks = 30;
            return;
        };
        let (density, kind, _, depth, flame, _, _, _, fruit) =
            fields.at(idx);
        let mut ate = false;
        if bird.kind.eats_fruit()
            && fruit >= BIRD_FRUIT_MIN
            && flame == 0
        {
            ate = true;
            self.fruit_eaten =
                self.fruit_eaten.saturating_add(1);
            events.push(AviaryEvent::FruitEaten {
                point: bird.pos,
                total: self.fruit_eaten,
            });
            if kind > 0 && bird.cargo_kind == 0 {
                self.birds[i].cargo_kind = kind;
            }
        } else if bird.kind.eats_seed()
            && density >= SEED_HEAD_MIN
            && matches!(kind, 1 | 3)
            && depth == 0
            && flame == 0
        {
            ate = true;
            self.seed_meals =
                self.seed_meals.saturating_add(1);
            if bird.cargo_kind == 0 {
                self.birds[i].cargo_kind = kind;
            }
        }
        if ate {
            self.meals = self.meals.saturating_add(1);
            self.birds[i].meals =
                bird.meals.saturating_add(1);
            // A full gut keeps its first seed: later
            // meals do not restart digestion, or a bird
            // feeding in an orchard would never drop.
            if bird.cargo_kind == 0 {
                let digest = 120
                    + u16::try_from(
                        self.hash(self.steps, idx, 0xD16E)
                            % 120,
                    )
                    .unwrap_or(0);
                self.birds[i].digest_ticks = digest;
            }
            self.birds[i].state = BirdState::Foraging;
            self.birds[i].state_ticks = 36;
        } else {
            // The meal was gone (the snake, a crow, the
            // weather): perch and reconsider.
            self.birds[i].state = BirdState::Perched;
            self.birds[i].state_ticks = 30;
        }
    }

    /// Best food cell for one bird, or `None` when
    /// the board offers nothing worth the flight.
    fn forage_target(
        &self,
        i: usize,
        fields: &AviaryFields<'_>,
    ) -> Option<Point> {
        let bird = self.birds[i];
        if bird.kind.nocturnal() {
            // The owl patrols: a rotating waypoint over
            // the dark board, prey or no prey.
            let idx = usize::try_from(
                self.hash(self.steps / 40, i, 0x0B1)
                    % u64::try_from(self.cells().max(1))
                        .unwrap_or(1),
            )
            .unwrap_or(0);
            return Some(self.point_of(idx));
        }
        let mut best: Option<(i32, Point)> = None;
        for idx in 0..self.cells() {
            let (density, kind, _, depth, flame, smoke, _, _, fruit) =
                fields.at(idx);
            if depth > 0 || flame > 0 || smoke >= 4 {
                continue;
            }
            let mut score = 0i32;
            if bird.kind.eats_fruit() && fruit >= BIRD_FRUIT_MIN {
                score += i32::from(fruit) * 4;
            }
            if bird.kind.eats_seed()
                && density >= SEED_HEAD_MIN
                && matches!(kind, 1 | 3)
            {
                score += i32::from(density) * 2;
            }
            if score == 0 {
                continue;
            }
            let point = self.point_of(idx);
            let dist = i32::from(manhattan(bird.pos, point));
            let jitter = i32::try_from(
                self.hash(self.steps, idx, 0xF00D + i as u64)
                    % 7,
            )
            .unwrap_or(0);
            let total = score - dist + jitter;
            if best.is_none_or(|(s, _)| total > s) {
                best = Some((total, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// Where the murmuration is heading: a point
    /// circling the flock centroid, each bird offset
    /// so the flock folds instead of stacking.
    fn murmuration_waypoint(
        &self,
        i: usize,
        positions: &[Point],
    ) -> Point {
        // Eight compass points, turning with the step
        // count; per-bird phase keeps the fold loose.
        const COMPASS: [(i32, i32); 8] = [
            (6, 0),
            (4, 4),
            (0, 6),
            (-4, 4),
            (-6, 0),
            (-4, -4),
            (0, -6),
            (4, -4),
        ];
        if positions.is_empty() {
            return self.birds[i].pos;
        }
        let n = i32::try_from(positions.len()).unwrap_or(1);
        let cx = positions
            .iter()
            .map(|p| i32::from(p.x))
            .sum::<i32>()
            / n.max(1);
        let cy = positions
            .iter()
            .map(|p| i32::from(p.y))
            .sum::<i32>()
            / n.max(1);
        let turn = usize::try_from(self.steps / 6).unwrap_or(0);
        let (dx, dy) = COMPASS[(turn + i) % 8];
        let x = (cx + dx)
            .clamp(1, i32::from(self.width.saturating_sub(2)));
        let y = (cy + dy)
            .clamp(1, i32::from(self.height.saturating_sub(2)));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to the board"
        )]
        Point {
            x: x as u16,
            y: y as u16,
        }
    }

    /// What the flock is doing, loudest first, for
    /// the HUD.
    #[must_use]
    pub fn flock_state(&self) -> &'static str {
        if self.murmuring {
            "murmuration"
        } else if self
            .birds
            .iter()
            .any(|b| b.state == BirdState::Flushed)
        {
            "alarmed"
        } else if self.phase == SunPhase::Night {
            "roosting · owl hunting"
        } else if self.flying_count() > 0 {
            "on the wing"
        } else if self
            .birds
            .iter()
            .any(|b| b.state == BirdState::Foraging)
        {
            "foraging"
        } else {
            "perched"
        }
    }

    /// Aviary glyph for a cell. Birds read first,
    /// then nests.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(bird) = self.bird_at(point) {
            return Some(match bird.state {
                BirdState::Flushed => '!',
                BirdState::Roosting => 'z',
                _ => bird.kind.glyph(),
            });
        }
        let nest = self.nest_at(point);
        if nest >= FLEDGE_NEST_MIN {
            return Some('⌂');
        }
        if nest > 0 {
            return Some('⌒');
        }
        None
    }

    /// Aviary colour: finch olive, songbird sky,
    /// crow near-black violet, owl moonlit amber,
    /// nests twig brown.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(bird) = self.bird_at(point) {
            return Some(match bird.kind {
                BirdKind::Finch => (170, 190, 90),
                BirdKind::Songbird => (110, 180, 240),
                BirdKind::Crow => (90, 70, 130),
                BirdKind::Owl => (240, 200, 120),
            });
        }
        if self.nest_at(point) > 0 {
            return Some((170, 130, 80));
        }
        None
    }

    /// Wash colour and alpha for web/screenshot:
    /// birds strongest, nests a twig haze.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let color = self.color_at(point)?;
        let alpha = if self.bird_at(point).is_some() {
            0.55
        } else {
            0.3
        };
        Some((color, alpha))
    }

    /// Run rank, flock-flavoured.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.caught >= 2 {
            "Birdcatcher"
        } else if self.seeds_dropped >= 10 {
            "Flock Gardener"
        } else if self.alarms >= 5 {
            "Sky Menace"
        } else if self.choruses >= 1 {
            "Dawn Listener"
        } else if self.ticks > 0 {
            "Under the Flight Path"
        } else {
            "Unflown"
        }
    }

    /// HUD segment: flock state and the ledger that
    /// matters, live.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🐦 {} · flock {} flying {} roosts {} seeds {} alarms {} []]",
            self.flock_state(),
            self.birds.len(),
            self.flying_count(),
            self.roost_count(),
            self.seeds_dropped,
            self.alarms,
        )
    }

    /// One-line run summary for the chronicle ledger
    /// pages.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks == 0 {
            return Vec::new();
        }
        vec![format!(
            "🐦 Aviary: {} roost(s) seeded ({} burned), {} bird(s) launched, {} still flying the run · {} flight(s), {} meal(s) ({} fruit, {} seed), {} seed(s) dropped · {} flush(es), {} alarm(s), {} chorus(es), {} roost return(s) · {} caught +{} pts, {} owl strike(s), {} fledged, {} murmuration(s), {} grounded, {} wind-blown, peak {} airborne — {}",
            self.roosts_seeded,
            self.roosts_burned,
            self.birds_launched,
            self.birds.len(),
            self.flights,
            self.meals,
            self.fruit_eaten,
            self.seed_meals,
            self.seeds_dropped,
            self.flushes,
            self.alarms,
            self.choruses,
            self.roost_returns,
            self.caught,
            self.catch_points,
            self.owl_strikes,
            self.fledged,
            self.murmurations,
            self.grounded_steps,
            self.wind_blown,
            self.peak_flying,
            self.rank(),
        )]
    }
}

/// Manhattan distance between two cells.
#[must_use]
pub const fn manhattan(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

/// One cell toward a target, larger axis first,
/// clamped to the board. Birds fly: no obstacle
/// checks, water is just scenery from up there.
fn step_toward(
    from: Point,
    to: Point,
    width: u16,
    height: u16,
) -> Point {
    let dx = i32::from(to.x) - i32::from(from.x);
    let dy = i32::from(to.y) - i32::from(from.y);
    if dx == 0 && dy == 0 {
        return from;
    }
    if dx.abs() >= dy.abs() && dx != 0 {
        shift(from, dx.signum(), 0, width, height)
    } else {
        shift(from, 0, dy.signum(), width, height)
    }
}

fn shift(
    from: Point,
    dx: i32,
    dy: i32,
    width: u16,
    height: u16,
) -> Point {
    let x = (i32::from(from.x) + dx)
        .clamp(0, i32::from(width.saturating_sub(1)));
    let y = (i32::from(from.y) + dy)
        .clamp(0, i32::from(height.saturating_sub(1)));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to the board"
    )]
    Point {
        x: x as u16,
        y: y as u16,
    }
}

impl Game {
    /// Grow the landscape stack and size the aviary
    /// fields if they are stale.
    pub fn ensure_aviary(&mut self) {
        self.ensure_pollinator();
        self.aviary
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the aviary marks (`]`), with audio +
    /// narration + chat confirmation like every view
    /// verb.
    pub fn toggle_aviary_view(&mut self) -> bool {
        self.ensure_aviary();
        let view = self.aviary.toggle_view();
        self.emit_audio(AudioEvent::Aviary {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Aviary,
            if view {
                format!(
                    "Aviary view on: {} bird(s) in the flock, {} roost(s), flock {}; birds forage fruit and seed heads and drop digested seed, a close head flushes them and the alarm bolts prey, concealment gets you closer",
                    self.aviary.birds.len(),
                    self.aviary.roost_count(),
                    self.aviary.flock_state(),
                )
            } else {
                "Aviary view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Aviary: flock marks {} (] toggles; dawn chorus, dusk roost, owl at night, leaf-fall murmuration; flushed birds alarm the prey).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Aviary tick (see `aviary.rs`): fly the flock
    /// against the final flora, fruit, burn, and
    /// wind, and settle alarms, catches, seed drops,
    /// and owl strikes. Runs after pollinator, whose
    /// fruit the birds compete for.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: flock, alarm, sky"
    )]
    pub fn update_aviary(&mut self) {
        if self.state != GameState::Playing
            || !AviaryEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_aviary();
        let head = self.snake.head();
        let density = self.flora.density.clone();
        let kind = self.flora.kind.clone();
        let moisture = self.flora.moisture.clone();
        let depth = self.water.depth.clone();
        let flame = self.fire.flame.clone();
        let smoke = self.fire.smoke.clone();
        let wind_vx = self.wind.vx.clone();
        let wind_vy = self.wind.vy.clone();
        let fruit = self.pollinator.fruit.clone();
        let fields = AviaryFields {
            density: &density,
            kind: &kind,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            smoke: &smoke,
            wind_vx: &wind_vx,
            wind_vy: &wind_vy,
            fruit: &fruit,
        };
        let nearest_prey =
            self.hunt.nearest(head).map(|(prey, _)| prey.point);
        let events = self.aviary.on_tick(
            head,
            self.flora.concealed,
            self.shadow.sun().phase,
            self.season.front,
            nearest_prey,
            &fields,
        );
        for event in events {
            match event {
                AviaryEvent::Chorus { singers } => {
                    self.momentum.stamina =
                        (self.momentum.stamina + CHORUS_STAMINA)
                            .min(100.0);
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 0,
                        detail: u8::try_from(singers.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐦 DAWN CHORUS".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "Dawn chorus: {singers} bird(s) singing from the roosts; the flock is awake and foraging"
                        ),
                    );
                },
                AviaryEvent::RoostReturn { birds } => {
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 2,
                        detail: u8::try_from(birds.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "Dusk: {birds} bird(s) coming home to roost; the owl takes the night shift"
                        ),
                    );
                },
                AviaryEvent::Alarm { flushed, point } => {
                    // The alarm is information: prey near
                    // the head bolt from the call.
                    self.hunt.alert_near(head, ALARM_PREY_RADIUS);
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 1,
                        detail: u8::try_from(flushed.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(point.x),
                        f32::from(point.y.saturating_sub(1)),
                        "🐦 ALARM".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "Alarm: {flushed} bird(s) flushed and calling; prey near you are bolting — approach concealed to get closer"
                        ),
                    );
                },
                AviaryEvent::FruitEaten { point, total } => {
                    // Competition: the fruit is eaten down
                    // before the head or prey can take it.
                    let idx = usize::from(point.y)
                        * usize::from(self.width)
                        + usize::from(point.x);
                    if let Some(cell) =
                        self.pollinator.fruit.get_mut(idx)
                    {
                        *cell = cell.saturating_sub(4);
                    }
                    if total == 1 {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Aviary,
                            "A bird is working the ripe fruit; what the flock eats, the head cannot harvest"
                                .to_string(),
                        );
                    }
                },
                AviaryEvent::SeedDropped {
                    point,
                    kind,
                    total,
                } => {
                    // Planting, flora rules: sparse damp
                    // ground takes the seed.
                    let idx = usize::from(point.y)
                        * usize::from(self.width)
                        + usize::from(point.x);
                    let sparse = self
                        .flora
                        .density
                        .get(idx)
                        .copied()
                        .unwrap_or(0)
                        <= 2;
                    let damp = self
                        .flora
                        .moisture
                        .get(idx)
                        .copied()
                        .unwrap_or(0)
                        >= 2;
                    let dry_land = self
                        .water
                        .depth
                        .get(idx)
                        .copied()
                        .unwrap_or(0)
                        == 0;
                    if sparse && damp && dry_land {
                        if let Some(cell) =
                            self.flora.density.get_mut(idx)
                        {
                            *cell = (*cell).max(2);
                        }
                        if let Some(cell) =
                            self.flora.capacity.get_mut(idx)
                        {
                            *cell = (*cell).max(5);
                        }
                        if let Some(cell) =
                            self.flora.kind.get_mut(idx)
                            && *cell == 0
                        {
                            *cell = if kind == 0 { 1 } else { kind };
                        }
                        self.flora.seeds_planted = self
                            .flora
                            .seeds_planted
                            .saturating_add(1);
                    }
                    if total == 1 || total.is_multiple_of(10) {
                        self.emit_audio(AudioEvent::Aviary {
                            moment: 2,
                            detail: u8::try_from(total.min(15))
                                .unwrap_or(15),
                        });
                    }
                },
                AviaryEvent::Caught { kind, points } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina = (self.momentum
                        .stamina
                        + BIRD_CATCH_STAMINA)
                        .min(100.0);
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 0,
                        detail: 15,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!(
                            "🐦 {} +{points}",
                            kind.name().to_uppercase()
                        ),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "Caught a {} from concealment, +{points} points; the flock will remember the shape of you",
                            kind.name()
                        ),
                    );
                },
                AviaryEvent::OwlStrike { point } => {
                    if let Some((prey, _)) =
                        self.hunt.rival_catch_at(point)
                    {
                        self.emit_audio(AudioEvent::Aviary {
                            moment: 1,
                            detail: 15,
                        });
                        self.spawn_floating_text(
                            f32::from(point.x),
                            f32::from(point.y.saturating_sub(1)),
                            "🦉 OWL STRIKE".to_string(),
                            crate::color::Color::Yellow,
                        );
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Aviary,
                            format!(
                                "The owl took the {} you were stalking; night prey has two hunters",
                                prey.species.name()
                            ),
                        );
                    }
                },
                AviaryEvent::Fledged { flock } => {
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 2,
                        detail: u8::try_from(flock.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "A nest fledged at dawn; the flock is {flock} strong"
                        ),
                    );
                },
                AviaryEvent::RoostBurned { roosts_left } => {
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 1,
                        detail: u8::try_from(
                            roosts_left.min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "Flame ate a roost; {roosts_left} roost(s) left and the flock is relocating"
                        ),
                    );
                },
                AviaryEvent::Murmuration { birds } => {
                    self.emit_audio(AudioEvent::Aviary {
                        moment: 0,
                        detail: u8::try_from(birds.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐦 MURMURATION".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aviary,
                        format!(
                            "Leaf-fall murmuration: {birds} bird(s) folding over the board in one body"
                        ),
                    );
                },
            }
        }
    }
}
