//! Hunt Engine: the board is alive, and dinner runs away.
//!
//! Playtest evidence (2026-12-27, headless autopilot, release,
//! 20000 ticks x 5 seeds): `SinglePlayer` seed 1 ended `GameOver`
//! after 1036 ticks with 27 food and a longest food gap of 181
//! ticks; seed 7 ate only 16 food in 1097 ticks with a 405-tick
//! gap, and the rival Vex out-ate the player 17 to 16. The score
//! ledger tells the same story: seed 1's food paid 136 of 2336
//! points while pickups paid 1184. Eating — the core verb of
//! Snake — is the least valuable, least interesting thing on the
//! board: one static point, contested by rivals, worth almost
//! nothing when reached. Forage gave the floor a life cycle and
//! Territory gave traversal a mark, but nothing on the board
//! *moves* except the snakes. There is no chase in this game.
//!
//! The Hunt Engine puts living prey on every supported board:
//!
//! * **Three species graze the arena.** Mice are slow and common,
//!   hares match your speed in a straight line, fawns are rare,
//!   skittish, and worth a feast. Each one wanders and grazes
//!   while no predator is near — and grazing prey grows fatter:
//!   the longer it lives unmolested, the more it pays, so letting
//!   a fawn fatten across the board while you hunt mice is a real
//!   routing bet against a rival taking it first.
//! * **Prey senses predators.** Inside its sense radius a prey
//!   goes alert and sidles away; inside its flee radius it bolts
//!   directly away from the nearest head — yours or a rival's —
//!   choosing the escape cell with the most room, not just the
//!   farthest step. Cornering prey against your own body, arena
//!   walls, or the border is how a hare is caught: it cannot be
//!   outrun, only out-positioned.
//! * **Prey tires.** Fleeing drains stamina; a winded prey slows
//!   to a stagger and pays a cornered bonus, so a long chase is
//!   an investment that matures. Grazing restores stamina, so
//!   breaking off a chase lets the prey recover — and fatten.
//! * **Rivals hunt too.** A rival head on a prey takes it and
//!   banks the points, exactly as with forage. Prey fleeing your
//!   approach may bolt straight into a rival; prey fleeing a
//!   rival may bolt into you. The hunt is a three-way scramble.
//! * **A catch is a feast.** Points scale with species, fatness,
//!   chase length, and winded state; the snake grows a segment,
//!   the combo chains, sprint stamina refuels, and the Reflex
//!   meter charges. `H` toggles the prey markers (scent rings
//!   showing each prey's sense radius) for players who read the
//!   board clean.
//!
//! Placement, species, and wander come from a private splitmix
//! stream seeded by the run seed (never `Game::rng`), so seeded
//! runs and replays stay seeded. Academy lessons are gated out,
//! and prey never spawn within reach of the head, so staged
//! movement tests keep their exact scores.

use std::collections::HashSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::{
    FrontSenses, Game, GameMode, GameState, PREY_NOISE_ALERT,
    PREY_NOISE_BOLT,
    PREY_SCENT_ALERT, PREY_SCENT_BOLT, SIGHT_AMBUSH_BONUS_PERCENT,
    SIGHT_BLOCKED_AMBUSH_TICKS, ScentChannel, SunPhase, sight_between,
};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks between prey spawn attempts while below the cap.
pub const HUNT_SPAWN_COOLDOWN_TICKS: u32 = 90;
/// Minimum Manhattan distance from the head for fresh prey, so a
/// spawn is a destination, never a freebie underfoot.
pub const HUNT_SPAWN_HEAD_CLEARANCE: u16 = 8;
/// Reflex charge a catch grants.
pub const HUNT_CATCH_REFLEX_FILL: f32 = 12.0;
/// Extra points per fleeing tick of chase, capped.
pub const HUNT_CHASE_BONUS_CAP: u32 = 30;
/// Winded (cornered) catch bonus, percent of base.
pub const HUNT_WINDED_BONUS_PERCENT: u32 = 50;

/// What is grazing on the board. Species bend speed, senses, and
/// payoff, so two prey at the same distance are not the same hunt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreySpecies {
    /// Slow and common: the training hunt.
    Mouse,
    /// Matches snake speed fleeing; corner it or tire it.
    Hare,
    /// Rare, skittish, and worth a feast.
    Fawn,
}

impl PreySpecies {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mouse => "MOUSE",
            Self::Hare => "HARE",
            Self::Fawn => "FAWN",
        }
    }

    /// Board glyph; shape carries the species without color.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Mouse => 'm',
            Self::Hare => 'h',
            Self::Fawn => 'f',
        }
    }

    /// Species color (r, g, b) for renderers.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Mouse => (205, 175, 195),
            Self::Hare => (242, 224, 178),
            Self::Fawn => (255, 178, 92),
        }
    }

    /// Base catch points before fatness/chase/winded bonuses.
    #[must_use]
    pub const fn base_points(self) -> u32 {
        match self {
            Self::Mouse => 15,
            Self::Hare => 35,
            Self::Fawn => 80,
        }
    }

    /// Sprint stamina a catch refuels.
    #[must_use]
    pub const fn stamina(self) -> f32 {
        match self {
            Self::Mouse => 12.0,
            Self::Hare => 20.0,
            Self::Fawn => 30.0,
        }
    }

    /// Manhattan radius at which prey notices a predator.
    #[must_use]
    pub const fn sense_radius(self) -> u16 {
        match self {
            Self::Mouse => 4,
            Self::Hare => 6,
            Self::Fawn => 8,
        }
    }

    /// When this species is awake (see `shadow.rs`): the
    /// mouse is nocturnal, the hare crepuscular, the fawn
    /// diurnal. The sun cycle already turned over the
    /// board — dawn, dusk, night, real shadows — but prey
    /// eyes ignored it: a fawn sensed you at 8 cells under
    /// a moonlit head_sun of 63 exactly as at noon, and a
    /// mouse was no keener at midnight than at midday.
    #[must_use]
    pub const fn chronotype(self) -> &'static str {
        match self {
            Self::Mouse => "nocturnal",
            Self::Hare => "crepuscular",
            Self::Fawn => "diurnal",
        }
    }

    /// Sense radius under the actual sun: phase bends it
    /// by chronotype, and the light at the prey's own cell
    /// (`local_sun`, 0..=255 from the shadow map) bends it
    /// further — a diurnal fawn standing in deep shade at
    /// noon is half-blind, a nocturnal mouse in that same
    /// shade is at home. Never below the flee radius: the
    /// alert band can vanish (a night fawn bolts with no
    /// warning sidle), but prey always feels a head that
    /// is already on top of it.
    #[must_use]
    pub const fn sense_radius_in_sun(
        self,
        phase: SunPhase,
        local_sun: u8,
    ) -> u16 {
        let phase_delta: i32 = match (self, phase) {
            (Self::Mouse, SunPhase::Night) => 2,
            (Self::Mouse, SunPhase::Dawn | SunPhase::Dusk) => 1,
            (Self::Mouse, SunPhase::Day) => -1,
            (Self::Hare, SunPhase::Dawn | SunPhase::Dusk) => 2,
            (Self::Hare, SunPhase::Day) => 0,
            (Self::Hare, SunPhase::Night) => -2,
            (Self::Fawn, SunPhase::Day) => 1,
            (Self::Fawn, SunPhase::Dawn | SunPhase::Dusk) => 0,
            (Self::Fawn, SunPhase::Night) => -3,
        };
        // Deep shade at the prey's cell: home turf for the
        // mouse, a blindfold for the fawn, neutral for the
        // hare (its hours are dim either way).
        let shade_delta: i32 = if local_sun <= 60 {
            match self {
                Self::Mouse => 1,
                Self::Hare => 0,
                Self::Fawn => -1,
            }
        } else {
            0
        };
        let radius = self.sense_radius() as i32
            + phase_delta
            + shade_delta;
        let floor = self.flee_radius() as i32;
        let clamped = if radius < floor { floor } else { radius };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "radius is clamped to flee..=sense+3"
        )]
        {
            clamped as u16
        }
    }

    /// Sense radius under sun and weather: the sun-bent
    /// radius shifted by the front's prey delta (see
    /// `season.rs` `Front::senses`) — fog and storm dull
    /// prey eyes, so the same approach that alerts a fawn
    /// under clear noon reaches it unseen in the murk.
    /// Floored at the flee radius, exactly as the sun
    /// radius is.
    #[must_use]
    pub const fn sense_radius_in_weather(
        self,
        phase: SunPhase,
        local_sun: u8,
        senses: FrontSenses,
    ) -> u16 {
        let radius = self.sense_radius_in_sun(phase, local_sun)
            as i32
            + senses.prey_delta as i32;
        let floor = self.flee_radius() as i32;
        let clamped = if radius < floor { floor } else { radius };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "radius is clamped to flee..=sense+3"
        )]
        {
            clamped as u16
        }
    }

    /// Manhattan radius at which prey bolts.
    #[must_use]
    pub const fn flee_radius(self) -> u16 {
        match self {
            Self::Mouse => 3,
            Self::Hare => 4,
            Self::Fawn => 5,
        }
    }

    /// Ticks per cell while fleeing at full stamina. The snake
    /// moves every tick (twice while sprinting), so a mouse is
    /// outrun, a hare is matched, and a fawn is matched with a
    /// head start.
    #[must_use]
    pub const fn flee_period(self) -> u32 {
        match self {
            Self::Mouse => 2,
            Self::Hare | Self::Fawn => 1,
        }
    }

    /// Stamina drained per fleeing cell.
    #[must_use]
    pub const fn flee_drain(self) -> f32 {
        match self {
            Self::Mouse => 5.0,
            Self::Hare => 4.5,
            Self::Fawn => 3.0,
        }
    }

    /// Fatness points gained per 100 grazing ticks, capped at
    /// [`PreySpecies::fat_cap`]: patience pays, but not forever.
    #[must_use]
    pub const fn fat_per_100(self) -> u32 {
        match self {
            Self::Mouse => 2,
            Self::Hare => 4,
            Self::Fawn => 8,
        }
    }

    /// Most fatness points a prey can accumulate.
    #[must_use]
    pub const fn fat_cap(self) -> u32 {
        match self {
            Self::Mouse => 15,
            Self::Hare => 35,
            Self::Fawn => 80,
        }
    }

    /// 0..=2, for audio pitch.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Mouse => 0,
            Self::Hare => 1,
            Self::Fawn => 2,
        }
    }
}

/// How a prey currently feels about the nearest predator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreyMood {
    /// No predator in sense range: wander and fatten.
    Grazing,
    /// Predator sensed: sidle away, stamina recovering slowly.
    Alert,
    /// Predator close: bolt, stamina draining.
    Fleeing,
    /// Stamina spent: stagger, catchable, worth a bonus.
    Winded,
}

impl PreyMood {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grazing => "grazing",
            Self::Alert => "alert",
            Self::Fleeing => "fleeing",
            Self::Winded => "winded",
        }
    }
}

/// One living prey animal.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prey {
    pub point: Point,
    pub species: PreySpecies,
    /// 0..=100; fleeing drains it, grazing restores it.
    pub stamina: f32,
    /// Ticks since it entered the board.
    pub age_ticks: u32,
    /// Ticks spent fleeing a predator: the chase ledger.
    pub flee_ticks: u32,
    /// Ticks until it may move again (speed governor).
    pub move_cooldown: u32,
    /// Mood as of the last tick, for rendering and HUD.
    pub mood: u8,
    /// The player's head was inside sense radius last tick
    /// but no sightline reached it (see `sightline.rs`):
    /// this prey is unaware, and renders without its eye.
    #[serde(default)]
    pub sight_blocked: bool,
    /// Consecutive ticks the head has been inside sense
    /// radius yet unseen; a catch after
    /// `SIGHT_BLOCKED_AMBUSH_TICKS` of these is an ambush.
    #[serde(default)]
    pub unseen_ticks: u32,
}

impl Prey {
    /// A fresh prey at full stamina, grazing.
    #[must_use]
    pub const fn new(point: Point, species: PreySpecies) -> Self {
        Self {
            point,
            species,
            stamina: 100.0,
            age_ticks: 0,
            flee_ticks: 0,
            move_cooldown: 0,
            mood: 0,
            sight_blocked: false,
            unseen_ticks: 0,
        }
    }

    /// Current mood from the stored code.
    #[must_use]
    pub const fn mood(&self) -> PreyMood {
        match self.mood {
            1 => PreyMood::Alert,
            2 => PreyMood::Fleeing,
            3 => PreyMood::Winded,
            _ => PreyMood::Grazing,
        }
    }

    /// Fatness points banked by grazing this long.
    #[must_use]
    pub const fn fat_points(&self) -> u32 {
        let fat = self.age_ticks / 100 * self.species.fat_per_100();
        let cap = self.species.fat_cap();
        if fat > cap { cap } else { fat }
    }

    /// Points a catch pays right now: base + fatness + chase
    /// bonus, plus the winded bonus when cornered.
    #[must_use]
    pub fn catch_points(&self) -> u32 {
        let base = self.species.base_points();
        let chase = (self.flee_ticks / 4).min(HUNT_CHASE_BONUS_CAP);
        let mut points = base + self.fat_points() + chase;
        if self.mood() == PreyMood::Winded {
            points += base * HUNT_WINDED_BONUS_PERCENT / 100;
        }
        points
    }

    /// Render size 0..=1: fatter prey are visibly bigger.
    #[must_use]
    pub fn plumpness(&self) -> f32 {
        let cap = self.species.fat_cap().max(1);
        #[expect(
            clippy::cast_precision_loss,
            reason = "fatness points are small integers"
        )]
        let share = self.fat_points() as f32 / cap as f32;
        0.30f32.mul_add(share, 0.30)
    }
}

/// Things the game layer must make visible/audible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HuntEvent {
    /// Fresh prey entered the board.
    Spawned { prey: Prey },
    /// A prey started bolting (first fleeing tick of a chase).
    Bolted { prey: Prey },
    /// A prey ran itself winded: the cornering window is open.
    Winded { prey: Prey },
}

/// Result of the player catching a prey.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HuntCatch {
    pub prey: Prey,
    pub points: u32,
    /// Sprint stamina to refuel.
    pub stamina: f32,
    /// Consecutive catches including this one.
    pub streak: u32,
    /// The prey never saw the head coming (sight blocked
    /// for the whole approach): points include the ambush
    /// bonus.
    pub ambush: bool,
}

/// The whole hunt state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HuntEngine {
    /// Scent-ring markers visible; `H` toggles. Survives reset.
    pub markers: bool,
    pub prey: Vec<Prey>,
    /// Ticks until the next spawn attempt.
    pub spawn_cooldown: u32,
    /// True once the opening prey have been scattered.
    pub seeded: bool,
    /// Private splitmix stream; never `Game::rng`.
    rng_state: u64,
    pub spawned: u32,
    pub caught: u32,
    pub caught_mouse: u32,
    pub caught_hare: u32,
    pub caught_fawn: u32,
    pub stolen: u32,
    pub winded_catches: u32,
    pub points_total: u32,
    pub best_catch: u32,
    pub longest_chase: u32,
    /// Current run of consecutive player catches.
    pub streak: u32,
    pub best_streak: u32,
    pub toggles: u32,
    /// Centre of a flora rustle prey are bolting from
    /// (see `flora.rs`); `alert_ticks` counts it down.
    pub alert_point: Option<Point>,
    pub alert_ticks: u32,
    pub alert_radius: u16,
    /// Rustle alerts raised this run.
    pub rustle_alerts: u32,
    /// Prey bolted by sound alone (see `echo.rs`).
    pub noise_bolts: u32,
    /// Prey alerted by sound alone (see `echo.rs`).
    pub noise_alerts: u32,
    /// Grazing steps onto rich soil (see `decay.rs`).
    pub rich_grazes: u32,
    /// Prey-ticks spent blind to a head inside sense
    /// radius (see `sightline.rs`).
    pub sight_blocked_ticks: u32,
    /// Catches taken unseen after a blocked approach.
    pub ambush_catches: u32,
    /// Bonus points those ambushes paid.
    pub ambush_points: u32,
    /// Prey-ticks where the sun hid the head: inside the
    /// base sense radius but outside the sun-bent one
    /// (see `shadow.rs` chronotypes).
    pub sun_hidden_ticks: u32,
    /// Prey-ticks where the sun sharpened the prey:
    /// outside the base radius, inside the sun-bent one.
    pub sun_keen_ticks: u32,
    /// Prey-ticks where the weather hid the head: inside
    /// the sun-bent sense radius but outside the
    /// front-bent one (see `season.rs` `Front::senses`).
    #[serde(default)]
    pub front_hidden_ticks: u32,
}

impl Default for HuntEngine {
    fn default() -> Self {
        Self {
            markers: true,
            prey: Vec::new(),
            spawn_cooldown: 0,
            seeded: false,
            rng_state: 0x4855_4E54_0000_0001,
            spawned: 0,
            caught: 0,
            caught_mouse: 0,
            caught_hare: 0,
            caught_fawn: 0,
            stolen: 0,
            winded_catches: 0,
            points_total: 0,
            best_catch: 0,
            longest_chase: 0,
            streak: 0,
            best_streak: 0,
            toggles: 0,
            alert_point: None,
            alert_ticks: 0,
            alert_radius: 0,
            rustle_alerts: 0,
            noise_bolts: 0,
            noise_alerts: 0,
            rich_grazes: 0,
            sight_blocked_ticks: 0,
            ambush_catches: 0,
            ambush_points: 0,
            sun_hidden_ticks: 0,
            sun_keen_ticks: 0,
            front_hidden_ticks: 0,
        }
    }
}

impl HuntEngine {
    /// Modes where the floor is a shared arena (same set as the
    /// Territory ink and Reflex guard).
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: reseed the private stream from the run seed;
    /// the marker preference stays.
    pub fn reset(&mut self, run_seed: u64) {
        let markers = self.markers;
        *self = Self::default();
        self.markers = markers;
        self.rng_state =
            super::splitmix64(run_seed ^ 0x4855_4E54_5EED_0001).max(1);
    }

    /// Toggle the scent-ring markers (`H`). Returns the new state.
    pub const fn toggle_markers(&mut self) -> bool {
        self.markers = !self.markers;
        self.toggles = self.toggles.saturating_add(1);
        self.markers
    }

    /// A rustle in the flora (see `flora.rs`): prey near
    /// `point` bolt for a few ticks whether or not they can
    /// see what made the noise.
    pub fn alert_near(&mut self, point: Point, radius: u16) {
        self.alert_point = Some(point);
        self.alert_radius = radius;
        self.alert_ticks = 12;
        self.rustle_alerts = self.rustle_alerts.saturating_add(1);
    }

    /// Prey cap for a board: one animal per ~240 cells, 2..=5.
    #[must_use]
    pub const fn cap(width: u16, height: u16) -> usize {
        let area = width as usize * height as usize;
        let cap = area / 240;
        if cap < 2 {
            2
        } else if cap > 5 {
            5
        } else {
            cap
        }
    }

    const fn next_rand(&mut self) -> u64 {
        self.rng_state = super::splitmix64(self.rng_state);
        self.rng_state
    }

    const fn roll_species(&mut self) -> PreySpecies {
        match self.next_rand() % 20 {
            0..=11 => PreySpecies::Mouse,
            12..=17 => PreySpecies::Hare,
            _ => PreySpecies::Fawn,
        }
    }

    /// One free interior cell worth spawning on, or `None` after
    /// bounded tries. Never on `occupied`, another prey, or
    /// within [`HUNT_SPAWN_HEAD_CLEARANCE`] of the head.
    fn spawn_cell(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        head: Point,
    ) -> Option<Point> {
        if width < 5 || height < 5 {
            return None;
        }
        for _ in 0..48 {
            let x = 1 + u16::try_from(self.next_rand() % u64::from(width - 2))
                .unwrap_or(1);
            let y = 1 + u16::try_from(self.next_rand() % u64::from(height - 2))
                .unwrap_or(1);
            let point = Point { x, y };
            let clearance = x.abs_diff(head.x) + y.abs_diff(head.y);
            if clearance < HUNT_SPAWN_HEAD_CLEARANCE
                || occupied.contains(&point)
                || self.prey.iter().any(|prey| prey.point == point)
            {
                continue;
            }
            return Some(point);
        }
        None
    }

    fn spawn_one(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        head: Point,
    ) -> Option<Prey> {
        let point = self.spawn_cell(width, height, occupied, head)?;
        let prey = Prey::new(point, self.roll_species());
        self.prey.push(prey);
        self.spawned = self.spawned.saturating_add(1);
        Some(prey)
    }

    /// Mood for a prey whose nearest predator is `nearest` cells
    /// away (Manhattan), given its stamina.
    #[must_use]
    pub const fn mood_for(species: PreySpecies, nearest: u16, stamina: f32) -> PreyMood {
        Self::mood_for_radius(species, nearest, stamina, species.sense_radius())
    }

    /// Mood under the actual sun (see
    /// `PreySpecies::sense_radius_in_sun`): the alert band
    /// widens and narrows with the phase and the light at
    /// the prey's cell.
    #[must_use]
    pub const fn mood_for_sun(
        species: PreySpecies,
        nearest: u16,
        stamina: f32,
        phase: SunPhase,
        local_sun: u8,
    ) -> PreyMood {
        Self::mood_for_radius(
            species,
            nearest,
            stamina,
            species.sense_radius_in_sun(phase, local_sun),
        )
    }

    const fn mood_for_radius(
        species: PreySpecies,
        nearest: u16,
        stamina: f32,
        sense_radius: u16,
    ) -> PreyMood {
        if nearest > sense_radius {
            PreyMood::Grazing
        } else if nearest > species.flee_radius() {
            PreyMood::Alert
        } else if stamina <= 0.0 {
            PreyMood::Winded
        } else {
            PreyMood::Fleeing
        }
    }

    /// Ticks per cell for a mood: grazing ambles, alert sidles,
    /// fleeing runs at species speed, winded staggers.
    #[must_use]
    pub const fn move_period(species: PreySpecies, mood: PreyMood) -> u32 {
        match mood {
            PreyMood::Grazing => 4,
            PreyMood::Alert => 2,
            PreyMood::Fleeing => species.flee_period(),
            PreyMood::Winded => 3,
        }
    }

    /// Escape-cell score: distance from the nearest predator,
    /// plus breathing room (free neighbors), so prey prefers a
    /// cell it can keep running from over a far dead end.
    fn escape_score(
        point: Point,
        predators: &[Point],
        blocked: &HashSet<Point>,
        width: u16,
        height: u16,
        predator_scent: u8,
        elevation: u8,
        water_depth: u8,
        cover_density: u8,
        ground: i32,
    ) -> i32 {
        let nearest = predators
            .iter()
            .map(|predator| {
                i32::from(point.x.abs_diff(predator.x))
                    + i32::from(point.y.abs_diff(predator.y))
            })
            .min()
            .unwrap_or(99);
        let mut room = 0i32;
        for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "neighbors are clamped to the interior below"
            )]
            let next = Point {
                x: (i32::from(point.x) + dx) as u16,
                y: (i32::from(point.y) + dy) as u16,
            };
            if next.x > 0
                && next.y > 0
                && next.x < width.saturating_sub(1)
                && next.y < height.saturating_sub(1)
                && !blocked.contains(&next)
            {
                room += 1;
            }
        }
        // Pooled predator scent (see `scent.rs`) makes a cell
        // feel hunted even when the head is far: prey run from
        // the smell, not just the snake. High ground (see
        // `terrain.rs`) is worth running to: a ridge cell beats
        // an equally distant valley cell, so cornered prey bolt
        // uphill where a gravity-fed chase wants them.
        // Deep water (see `water.rs`) is ground prey will not
        // flee into — a river is a wall with a current — while
        // a shallow edge is grazing ground worth running to.
        let water = match water_depth {
            0 => 0,
            1 => 2,
            2 => -3,
            _ => -9,
        };
        // Cover (see `flora.rs`) is ground worth running to:
        // prey flee into the brush, where a predator's eyes
        // and nose both work worse.
        let cover = i32::from(cover_density.min(9));
        // Ground (see `decay.rs`): rich soil is grazing
        // worth running to, ripe carrion is a warning prey
        // refuse even mid-flight — a kill site repels the
        // next meal until it turns to garden.
        nearest * 4 + room - i32::from(predator_scent) / 6
            + i32::from(elevation)
            + water
            + cover
            + ground
    }

    /// One hunt tick: age prey, sense predators, move (graze
    /// wander / alert sidle / flee bolt / winded stagger), drain
    /// or restore stamina, and keep the board stocked under the
    /// cap. Catches are resolved by the caller before this runs,
    /// so a prey under a head is already gone.
    pub fn tick(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
    ) -> Vec<HuntEvent> {
        self.tick_with_scent(width, height, occupied, predators, head, None)
    }

    /// Hunt tick with the Scent Engine's predator trail: prey
    /// read the player's own-scent pooled at their cell, so a
    /// downwind approach is smelled before it is seen and an
    /// upwind approach is stealth. `scent_at` returns the
    /// own-channel level at a cell.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: stock, sense, move, restock"
    )]
    pub fn tick_with_scent(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
        scent_at: Option<&dyn Fn(Point) -> u8>,
    ) -> Vec<HuntEvent> {
        self.tick_with_senses(
            width, height, occupied, predators, head, scent_at, None,
            None, None, false,
        )
    }

    /// Hunt tick with scent, terrain, water, and flora: as
    /// `tick_with_scent`, plus `elevation_at` returning the
    /// terrain level at a cell, which escape scoring rewards
    /// (prey run uphill), `water_at` returning the water
    /// depth at a cell, which escape scoring avoids when deep
    /// and prefers at a shallow edge, and `cover_at` returning
    /// the flora density at a cell, which escape scoring
    /// rewards (prey flee into cover). A `concealed` head is
    /// sensed as cells farther away than it is.
    #[expect(
        clippy::too_many_arguments,
        reason = "board, actors, and the two sense fields"
    )]
    pub fn tick_with_senses(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
        scent_at: Option<&dyn Fn(Point) -> u8>,
        elevation_at: Option<&dyn Fn(Point) -> u8>,
        water_at: Option<&dyn Fn(Point) -> u8>,
        cover_at: Option<&dyn Fn(Point) -> u8>,
        concealed: bool,
    ) -> Vec<HuntEvent> {
        self.tick_with_hearing(
            width, height, occupied, predators, head, scent_at,
            elevation_at, water_at, cover_at, concealed, None,
            (0, 0),
        )
    }

    /// Hunt tick with hearing (see `echo.rs`): as
    /// `tick_with_senses`, plus `noise_at` returning the
    /// heard level at a cell — a loud approach bolts prey
    /// beyond sight radius, a soft one only alerts — and
    /// `sense_adjustment` `(bonus, penalty)` bending how far
    /// the head is sensed from: quiet heads are sensed late,
    /// loud heads early.
    #[expect(
        clippy::too_many_arguments,
        reason = "board, actors, and the sense fields"
    )]
    pub fn tick_with_hearing(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
        scent_at: Option<&dyn Fn(Point) -> u8>,
        elevation_at: Option<&dyn Fn(Point) -> u8>,
        water_at: Option<&dyn Fn(Point) -> u8>,
        cover_at: Option<&dyn Fn(Point) -> u8>,
        concealed: bool,
        noise_at: Option<&dyn Fn(Point) -> i32>,
        sense_adjustment: (u16, u16),
    ) -> Vec<HuntEvent> {
        self.tick_with_ground(
            width,
            height,
            occupied,
            predators,
            head,
            scent_at,
            elevation_at,
            water_at,
            cover_at,
            concealed,
            noise_at,
            sense_adjustment,
            None,
            None,
        )
    }

    /// Hunt tick with ground (see `decay.rs`): as
    /// `tick_with_hearing`, plus `ground_at` returning how
    /// prey read the soil at a cell — rich humus draws
    /// grazing and escape, ripe carrion repels both — and
    /// `sight_blocked_at` (see `sightline.rs`) saying which
    /// cells stop a sightline, so prey behind a wall, ridge,
    /// thicket, or the snake's own coils get no sight sense
    /// of a predator head at all.
    #[expect(
        clippy::too_many_arguments,
        reason = "board, actors, and the sense fields"
    )]
    pub fn tick_with_ground(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
        scent_at: Option<&dyn Fn(Point) -> u8>,
        elevation_at: Option<&dyn Fn(Point) -> u8>,
        water_at: Option<&dyn Fn(Point) -> u8>,
        cover_at: Option<&dyn Fn(Point) -> u8>,
        concealed: bool,
        noise_at: Option<&dyn Fn(Point) -> i32>,
        sense_adjustment: (u16, u16),
        ground_at: Option<&dyn Fn(Point) -> i32>,
        sight_blocked_at: Option<&dyn Fn(Point) -> bool>,
    ) -> Vec<HuntEvent> {
        self.tick_with_sun(
            width, height, occupied, predators, head, scent_at,
            elevation_at, water_at, cover_at, concealed, noise_at,
            sense_adjustment, ground_at, sight_blocked_at, None,
        )
    }

    /// Hunt tick under the sun (see `shadow.rs`): as
    /// `tick_with_ground`, plus `sun` — the phase and the
    /// light at any cell from the shadow map. Eyes follow
    /// the sun: each species' sense radius bends by its
    /// chronotype and by the shade it is standing in, so
    /// the same approach that alerts a fawn at noon
    /// reaches it unseen at night, and a mouse at midnight
    /// hears your silhouette two cells earlier. `None`
    /// keeps the base radii (staged tests, old callers).
    #[expect(
        clippy::too_many_arguments,
        reason = "board, actors, and the sense fields"
    )]
    pub fn tick_with_sun(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
        scent_at: Option<&dyn Fn(Point) -> u8>,
        elevation_at: Option<&dyn Fn(Point) -> u8>,
        water_at: Option<&dyn Fn(Point) -> u8>,
        cover_at: Option<&dyn Fn(Point) -> u8>,
        concealed: bool,
        noise_at: Option<&dyn Fn(Point) -> i32>,
        sense_adjustment: (u16, u16),
        ground_at: Option<&dyn Fn(Point) -> i32>,
        sight_blocked_at: Option<&dyn Fn(Point) -> bool>,
        sun: Option<(SunPhase, &dyn Fn(Point) -> u8)>,
    ) -> Vec<HuntEvent> {
        self.tick_with_weather(
            width,
            height,
            occupied,
            predators,
            head,
            scent_at,
            elevation_at,
            water_at,
            cover_at,
            concealed,
            noise_at,
            sense_adjustment,
            ground_at,
            sight_blocked_at,
            sun,
            None,
        )
    }

    /// Hunt tick under sun and weather: as
    /// `tick_with_sun`, plus `front` — the sense profile
    /// of the weather front over the board (see
    /// `season.rs` `Front::senses`). Fog, rain, and storm
    /// shrink every prey's sense radius below its sun-bent
    /// value, so hunting in bad weather is a real stealth
    /// window and the forecast is a routing decision for
    /// the chase, not only for the land. `None` keeps the
    /// sun-only radii (staged tests, old callers).
    #[expect(
        clippy::too_many_arguments,
        reason = "board, actors, and the sense fields"
    )]
    pub fn tick_with_weather(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        predators: &[Point],
        head: Point,
        scent_at: Option<&dyn Fn(Point) -> u8>,
        elevation_at: Option<&dyn Fn(Point) -> u8>,
        water_at: Option<&dyn Fn(Point) -> u8>,
        cover_at: Option<&dyn Fn(Point) -> u8>,
        concealed: bool,
        noise_at: Option<&dyn Fn(Point) -> i32>,
        sense_adjustment: (u16, u16),
        ground_at: Option<&dyn Fn(Point) -> i32>,
        sight_blocked_at: Option<&dyn Fn(Point) -> bool>,
        sun: Option<(SunPhase, &dyn Fn(Point) -> u8)>,
        front: Option<FrontSenses>,
    ) -> Vec<HuntEvent> {
        let mut events = Vec::new();
        if width < 5 || height < 5 {
            return events;
        }
        if self.alert_ticks > 0 {
            self.alert_ticks -= 1;
            if self.alert_ticks == 0 {
                self.alert_point = None;
            }
        }

        // Opening scatter: a stocked board from the first tick,
        // staggered ages so fatness is already a decision.
        if !self.seeded {
            self.seeded = true;
            let opening = Self::cap(width, height).min(3);
            for index in 0..opening {
                if let Some(prey) = self.spawn_one(width, height, occupied, head) {
                    let age = u32::try_from(index).unwrap_or(0) * 140;
                    if let Some(last) = self.prey.last_mut() {
                        last.age_ticks = age;
                    }
                    events.push(HuntEvent::Spawned { prey });
                }
            }
        }

        let mut blocked: HashSet<Point> = occupied.clone();
        for prey in &self.prey {
            blocked.insert(prey.point);
        }

        for index in 0..self.prey.len() {
            let prey = self.prey[index];
            // A head concealed in flora (see `flora.rs`) is
            // sensed as farther away than it is; rivals out
            // in the open are sensed true. A rustle nearby
            // bolts prey regardless of what they can see.
            let head_dist = prey.point.x.abs_diff(head.x)
                + prey.point.y.abs_diff(head.y);
            // Eyes need a line (see `sightline.rs`): a head
            // behind a wall, ridge, thicket, or the snake's
            // own coils gives this prey no sight sense at
            // all, however close it is. Adjacent heads are
            // always felt. Scent, noise, and rustle alerts
            // below still bend around the corner.
            let head_seen = head_dist <= 1
                || sight_blocked_at.is_none_or(|blocked_at| {
                    sight_between(prey.point, head, blocked_at)
                        .is_clear()
                });
            // Eyes follow the sun (see `shadow.rs`): the
            // radius this prey actually senses at, bent by
            // phase and by the light on its own cell.
            let (phase, local_sun) = sun.map_or(
                (SunPhase::Day, 255),
                |(phase, sun_at)| (phase, sun_at(prey.point)),
            );
            let sun_radius = if sun.is_some() {
                prey.species.sense_radius_in_sun(phase, local_sun)
            } else {
                prey.species.sense_radius()
            };
            // Weather bends prey eyes (see `season.rs`):
            // the front over the board shifts the sun-bent
            // radius, floored at the flee radius.
            let sense_radius = front.map_or(sun_radius, |senses| {
                prey.species
                    .sense_radius_in_weather(phase, local_sun, senses)
            });
            let sight_blocked =
                !head_seen && head_dist <= sense_radius;
            if sight_blocked {
                self.sight_blocked_ticks =
                    self.sight_blocked_ticks.saturating_add(1);
            }
            let unseen_ticks = if sight_blocked {
                prey.unseen_ticks.saturating_add(1)
            } else {
                0
            };
            let mut sensed_head = if !head_seen {
                u16::MAX
            } else if concealed {
                head_dist
                    .saturating_add(super::CONCEALED_SENSE_BONUS)
            } else {
                head_dist
            };
            // Sound bends sight-sensing (see `echo.rs`): a
            // quiet head is sensed as farther than it is, a
            // loud head as closer — prey hear you coming
            // before they see you.
            sensed_head = sensed_head
                .saturating_add(sense_adjustment.0)
                .saturating_sub(sense_adjustment.1);
            let mut nearest = predators
                .iter()
                .filter(|predator| **predator != head)
                .filter(|predator| {
                    let dist = prey.point.x.abs_diff(predator.x)
                        + prey.point.y.abs_diff(predator.y);
                    dist <= 1
                        || sight_blocked_at.is_none_or(|blocked_at| {
                            sight_between(
                                prey.point,
                                **predator,
                                blocked_at,
                            )
                            .is_clear()
                        })
                })
                .map(|predator| {
                    prey.point.x.abs_diff(predator.x)
                        + prey.point.y.abs_diff(predator.y)
                })
                .min()
                .unwrap_or(u16::MAX)
                .min(sensed_head);
            if let Some(alert) = self.alert_point
                && self.alert_ticks > 0
                && prey.point.x.abs_diff(alert.x)
                    + prey.point.y.abs_diff(alert.y)
                    <= self.alert_radius
            {
                nearest = nearest.min(prey.species.flee_radius());
            }
            // Ledger the sun's work before scent/noise can
            // override the sight verdict: ticks where the
            // bent radius, not the base one, decided.
            if sun.is_some() && nearest != u16::MAX {
                let base = prey.species.sense_radius();
                if sense_radius < base
                    && nearest > sense_radius
                    && nearest <= base
                {
                    self.sun_hidden_ticks =
                        self.sun_hidden_ticks.saturating_add(1);
                } else if sense_radius > base
                    && nearest > base
                    && nearest <= sense_radius
                {
                    self.sun_keen_ticks =
                        self.sun_keen_ticks.saturating_add(1);
                }
            }
            // Ledger the weather's work the same way: ticks
            // where the front-bent radius, not the sun-bent
            // one, decided the head was unseen.
            if front.is_some()
                && nearest != u16::MAX
                && sense_radius < sun_radius
                && nearest > sense_radius
                && nearest <= sun_radius
            {
                self.front_hidden_ticks =
                    self.front_hidden_ticks.saturating_add(1);
            }
            let sight_mood = Self::mood_for_radius(
                prey.species,
                nearest,
                prey.stamina,
                sense_radius,
            );
            // The nose outranges the eyes: strong predator scent
            // bolts prey beyond sight radius, faint scent alerts
            // it. Wind decides which approaches get smelled.
            let predator_scent =
                scent_at.map_or(0, |scent_at| scent_at(prey.point));
            let scent_mood = if predator_scent >= PREY_SCENT_BOLT {
                if prey.stamina <= 0.0 {
                    PreyMood::Winded
                } else {
                    PreyMood::Fleeing
                }
            } else if predator_scent >= PREY_SCENT_ALERT
                && sight_mood == PreyMood::Grazing
            {
                PreyMood::Alert
            } else {
                sight_mood
            };
            // The ears outrange the eyes too (see `echo.rs`):
            // a loud approach bolts prey beyond sight radius,
            // a soft one only alerts it. Sound-caused bolts
            // and alerts are ledgered so the echo summary can
            // prove the noise mattered.
            let heard = noise_at.map_or(0, |noise_at| {
                noise_at(prey.point)
            });
            let mood = if heard >= PREY_NOISE_BOLT
                && scent_mood != PreyMood::Fleeing
                && scent_mood != PreyMood::Winded
            {
                self.noise_bolts =
                    self.noise_bolts.saturating_add(1);
                if prey.stamina <= 0.0 {
                    PreyMood::Winded
                } else {
                    PreyMood::Fleeing
                }
            } else if heard >= PREY_NOISE_ALERT
                && scent_mood == PreyMood::Grazing
            {
                self.noise_alerts =
                    self.noise_alerts.saturating_add(1);
                PreyMood::Alert
            } else {
                scent_mood
            };
            let was = prey.mood();
            let mut next = prey;
            next.sight_blocked = sight_blocked;
            next.unseen_ticks = unseen_ticks;
            next.age_ticks = next.age_ticks.saturating_add(1);
            next.mood = match mood {
                PreyMood::Grazing => 0,
                PreyMood::Alert => 1,
                PreyMood::Fleeing => 2,
                PreyMood::Winded => 3,
            };
            if mood == PreyMood::Fleeing {
                next.flee_ticks = next.flee_ticks.saturating_add(1);
                if was != PreyMood::Fleeing && was != PreyMood::Winded {
                    events.push(HuntEvent::Bolted { prey: next });
                }
            }
            if mood == PreyMood::Winded && was == PreyMood::Fleeing {
                events.push(HuntEvent::Winded { prey: next });
            }

            // Stamina: fleeing drains per cell moved (below),
            // grazing restores, alert recovers slowly, winded
            // catches its breath.
            match mood {
                PreyMood::Grazing => {
                    next.stamina = (next.stamina + 1.2).min(100.0);
                }
                PreyMood::Alert => {
                    next.stamina = (next.stamina + 0.4).min(100.0);
                }
                PreyMood::Winded => {
                    next.stamina = (next.stamina + 0.8).min(100.0);
                }
                PreyMood::Fleeing => {}
            }

            if next.move_cooldown > 0 {
                next.move_cooldown -= 1;
                self.prey[index] = next;
                continue;
            }

            // Candidate cells: stay, or step to a free interior
            // neighbor (never onto a body, obstacle, or prey).
            let mut candidates: Vec<Point> = vec![prey.point];
            for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "neighbors are clamped to the interior below"
                )]
                let cell = Point {
                    x: (i32::from(prey.point.x) + dx) as u16,
                    y: (i32::from(prey.point.y) + dy) as u16,
                };
                if cell.x == 0
                    || cell.y == 0
                    || cell.x >= width.saturating_sub(1)
                    || cell.y >= height.saturating_sub(1)
                    || (blocked.contains(&cell) && cell != prey.point)
                {
                    continue;
                }
                candidates.push(cell);
            }

            let chosen = match mood {
                PreyMood::Grazing => {
                    // Amble: half the time stay and graze, else
                    // wander — toward rich soil and away from
                    // carrion when the ground is readable
                    // (see `decay.rs`), else at random.
                    if candidates.len() > 1
                        && ground_at.is_some()
                        && self.next_rand().is_multiple_of(2)
                    {
                        let jitter = self.next_rand();
                        let chosen = candidates
                            .iter()
                            .enumerate()
                            .max_by_key(|(slot, cell)| {
                                let ground = ground_at.map_or(
                                    0,
                                    |ground_at| {
                                        ground_at(**cell)
                                    },
                                );
                                let tie = i32::try_from(
                                    (jitter >> (slot * 8)) & 0x3,
                                )
                                .unwrap_or(0);
                                ground * 4 + tie
                            })
                            .map_or(prey.point, |(_, cell)| *cell);
                        if chosen != prey.point
                            && ground_at.is_some_and(|ground_at| {
                                ground_at(chosen) >= 12
                            })
                        {
                            self.rich_grazes =
                                self.rich_grazes.saturating_add(1);
                        }
                        chosen
                    } else if candidates.len() > 1 && self.next_rand().is_multiple_of(2) {
                        let pick = usize::try_from(
                            self.next_rand()
                                % u64::try_from(candidates.len()).unwrap_or(1),
                        )
                        .unwrap_or(0);
                        candidates[pick.min(candidates.len() - 1)]
                    } else {
                        prey.point
                    }
                }
                PreyMood::Alert | PreyMood::Fleeing | PreyMood::Winded => {
                    // Best escape cell; ties broken by the private
                    // stream so identical boards still vary by seed.
                    let jitter = self.next_rand();
                    candidates
                        .iter()
                        .enumerate()
                        .max_by_key(|(slot, cell)| {
                            let cell_scent = scent_at
                                .map_or(0, |scent_at| scent_at(**cell));
                            let cell_elevation = elevation_at.map_or(
                                0,
                                |elevation_at| elevation_at(**cell),
                            );
                            let cell_water = water_at
                                .map_or(0, |water_at| water_at(**cell));
                            let cell_cover = cover_at
                                .map_or(0, |cover_at| cover_at(**cell));
                            let cell_ground = ground_at.map_or(
                                0,
                                |ground_at| ground_at(**cell),
                            );
                            let score = Self::escape_score(
                                **cell,
                                predators,
                                &blocked,
                                width,
                                height,
                                cell_scent,
                                cell_elevation,
                                cell_water,
                                cell_cover,
                                cell_ground,
                            );
                            let tie = i32::try_from(
                                (jitter >> (slot * 8)) & 0x3,
                            )
                            .unwrap_or(0);
                            score * 4 + tie
                        })
                        .map_or(prey.point, |(_, cell)| *cell)
                }
            };

            if chosen != prey.point {
                blocked.remove(&prey.point);
                blocked.insert(chosen);
                next.point = chosen;
                if mood == PreyMood::Fleeing {
                    next.stamina =
                        (next.stamina - prey.species.flee_drain()).max(0.0);
                }
            }
            next.move_cooldown =
                Self::move_period(prey.species, mood).saturating_sub(1);
            self.prey[index] = next;
        }

        // Restock under the cap.
        if self.spawn_cooldown > 0 {
            self.spawn_cooldown -= 1;
        } else if self.prey.len() < Self::cap(width, height) {
            self.spawn_cooldown = HUNT_SPAWN_COOLDOWN_TICKS;
            if let Some(prey) = self.spawn_one(width, height, occupied, head) {
                events.push(HuntEvent::Spawned { prey });
            }
        }

        events
    }

    /// Player catch check: a prey under `head` is taken.
    pub fn catch_at(&mut self, head: Point) -> Option<HuntCatch> {
        let index = self.prey.iter().position(|prey| prey.point == head)?;
        let prey = self.prey.remove(index);
        // An unseen approach pays (see `sightline.rs`): the
        // head stayed inside sense radius behind cover for
        // the whole stalk and the prey never alerted.
        let ambush = prey.unseen_ticks
            >= SIGHT_BLOCKED_AMBUSH_TICKS
            && prey.mood() == PreyMood::Grazing;
        let base_points = prey.catch_points();
        let ambush_bonus = if ambush {
            base_points * SIGHT_AMBUSH_BONUS_PERCENT / 100
        } else {
            0
        };
        if ambush {
            self.ambush_catches =
                self.ambush_catches.saturating_add(1);
            self.ambush_points =
                self.ambush_points.saturating_add(ambush_bonus);
        }
        let points = base_points.saturating_add(ambush_bonus);
        self.caught = self.caught.saturating_add(1);
        match prey.species {
            PreySpecies::Mouse => {
                self.caught_mouse = self.caught_mouse.saturating_add(1);
            }
            PreySpecies::Hare => {
                self.caught_hare = self.caught_hare.saturating_add(1);
            }
            PreySpecies::Fawn => {
                self.caught_fawn = self.caught_fawn.saturating_add(1);
            }
        }
        if prey.mood() == PreyMood::Winded {
            self.winded_catches = self.winded_catches.saturating_add(1);
        }
        self.points_total = self.points_total.saturating_add(points);
        self.best_catch = self.best_catch.max(points);
        self.longest_chase = self.longest_chase.max(prey.flee_ticks);
        self.streak = self.streak.saturating_add(1);
        self.best_streak = self.best_streak.max(self.streak);
        Some(HuntCatch {
            prey,
            points,
            stamina: prey.species.stamina(),
            streak: self.streak,
            ambush,
        })
    }

    /// Rival catch check: a prey under a rival head is taken and
    /// banked by the rival. Returns the prey and its points.
    pub fn rival_catch_at(&mut self, head: Point) -> Option<(Prey, u32)> {
        let index = self.prey.iter().position(|prey| prey.point == head)?;
        let prey = self.prey.remove(index);
        self.stolen = self.stolen.saturating_add(1);
        self.streak = 0;
        Some((prey, prey.catch_points()))
    }

    /// Nearest prey to `head` as (prey, Manhattan distance).
    #[must_use]
    pub fn nearest(&self, head: Point) -> Option<(Prey, u16)> {
        self.prey
            .iter()
            .map(|prey| {
                (
                    *prey,
                    prey.point.x.abs_diff(head.x)
                        + prey.point.y.abs_diff(head.y),
                )
            })
            .min_by_key(|(_, distance)| *distance)
    }

    /// True when any prey is bolting or winded: the hunt is on
    /// and the HUD should say so.
    #[must_use]
    pub fn chase_live(&self) -> bool {
        self.prey.iter().any(|prey| {
            matches!(prey.mood(), PreyMood::Fleeing | PreyMood::Winded)
        })
    }

    /// Hunter rank from catches and points, for the summary.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match (self.caught, self.caught_fawn) {
            (0, _) => "Vegetarian",
            (1..=2, _) => "Opportunist",
            (3..=5, 0) => "Mouse Catcher",
            (3..=5, _) => "Fawn Hunter",
            (6..=10, _) => "Apex Predator",
            _ => "The Reason Prey Evolved",
        }
    }

    /// HUD fragment, e.g. `🏹 hare fleeing 4 · 3 prey [H]`.
    /// Always non-empty while supported, so the verb is
    /// discoverable; markers off says how to bring them back.
    #[must_use]
    pub fn hud_label(&self, head: Point) -> String {
        if !self.markers {
            return "\u{1f3f9} hunt markers off [H]".to_string();
        }
        let Some((prey, distance)) = self.nearest(head) else {
            return "\u{1f3f9} no prey [H]".to_string();
        };
        let mut label = format!(
            "\u{1f3f9} {} {} {}",
            prey.species.name().to_lowercase(),
            prey.mood().name(),
            distance
        );
        if prey.sight_blocked {
            label.push_str(" · sight blocked");
        }
        if self.prey.len() > 1 {
            let _ = write!(label, " · {} prey", self.prey.len());
        }
        if self.streak > 1 {
            let _ = write!(label, " · streak x{}", self.streak);
        }
        label.push_str(" [H]");
        label
    }

    /// Game-over summary lines. Empty when nothing spawned: a
    /// quiet run stays quiet.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.spawned == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Hunt {}: {} catch(es) ({} mouse, {} hare, {} fawn) for {} pts, best catch {}, longest chase {}t",
            self.rank(),
            self.caught,
            self.caught_mouse,
            self.caught_hare,
            self.caught_fawn,
            self.points_total,
            self.best_catch,
            self.longest_chase,
        )];
        if self.stolen > 0 || self.winded_catches > 0 {
            lines.push(format!(
                "Hunt ledger: rivals took {} prey first; {} catch(es) were winded and cornered",
                self.stolen, self.winded_catches
            ));
        }
        if self.sun_hidden_ticks > 0 || self.sun_keen_ticks > 0 {
            lines.push(format!(
                "Sun ledger: darkness and shade hid you for {} prey-tick(s); keen hours sharpened prey for {} prey-tick(s)",
                self.sun_hidden_ticks, self.sun_keen_ticks
            ));
        }
        if self.front_hidden_ticks > 0 {
            lines.push(format!(
                "Weather ledger: fog, rain, and storm hid you for {} prey-tick(s)",
                self.front_hidden_ticks
            ));
        }
        if self.sight_blocked_ticks > 0 || self.ambush_catches > 0 {
            lines.push(format!(
                "Sightlines: prey spent {} tick(s) blind to you inside sense radius; {} ambush catch(es) paid +{} pts",
                self.sight_blocked_ticks,
                self.ambush_catches,
                self.ambush_points
            ));
        }
        lines
    }
}

impl Game {
    /// Toggle the hunt scent-ring markers (`H`), with the usual
    /// audio + narration + chat confirmation.
    pub fn toggle_hunt_markers(&mut self) -> bool {
        let markers = self.hunt.toggle_markers();
        self.emit_audio(AudioEvent::Hunt {
            moment: 0,
            detail: u8::from(markers),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Hunt,
            if markers {
                "Hunt markers on: scent rings show each prey's sense radius"
                    .to_string()
            } else {
                "Hunt markers off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Hunt: markers {} (H toggles scent rings; prey flee, tire, and fatten while grazing).",
                if markers { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        markers
    }

    /// Hunt tick (see `hunt.rs`): resolve catches under every
    /// head first, then let prey sense, flee, tire, and graze,
    /// and keep the board stocked. Runs after rivals move so
    /// every head is final for this tick.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: catches, prey movement, celebration"
    )]
    pub(crate) fn update_hunt(&mut self) {
        if self.state != GameState::Playing
            || !HuntEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        let head = self.snake.head();

        // Rivals hunt too: prey under a rival head is banked by
        // that rival, exactly as with forage.
        let rival_heads: Vec<(usize, Point, &'static str)> = self
            .rivals
            .rivals
            .iter()
            .enumerate()
            .filter(|(_, rival)| rival.alive)
            .filter_map(|(index, rival)| {
                rival
                    .head()
                    .map(|point| (index, point, rival.personality.name()))
            })
            .collect();
        for (index, rival_head, name) in &rival_heads {
            if let Some((prey, points)) = self.hunt.rival_catch_at(*rival_head) {
                if let Some(rival) = self.rivals.rivals.get_mut(*index) {
                    rival.score = rival.score.saturating_add(points);
                }
                self.emit_audio(AudioEvent::RivalSteal);
                self.spawn_floating_text(
                    f32::from(prey.point.x),
                    f32::from(prey.point.y.saturating_sub(1)),
                    format!("{name} CAUGHT THE {}", prey.species.name()),
                    crate::color::Color::Magenta,
                );
                if prey.species == PreySpecies::Fawn {
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hunt,
                        format!("{name} caught the fawn first"),
                    );
                }
            }
        }

        // Player catch: a feast — points, growth, combo, stamina,
        // Reflex charge.
        if let Some(catch) = self.hunt.catch_at(head) {
            let prey = catch.prey;
            let (hx, hy) = (f32::from(head.x), f32::from(head.y));
            self.score = self.score.saturating_add(catch.points);
            self.director
                .award(super::ScoreSource::Food, catch.points);
            self.note_shadow_feast(head);
            self.note_swallow(super::BolusKind::Prey, catch.points, head);
            if let Some(tail) = self.snake.body.back().copied() {
                self.snake.body.push_back(tail);
                *self.snake.body_map.entry(tail).or_insert(0) += 1;
            }
            let (chain, _) = self.director.combo.register_eat();
            self.combo = chain;
            if let Some(event) = self.momentum.refuel(catch.stamina) {
                self.handle_momentum_events(vec![event]);
            }
            let reflex_full = self.reflex.fill(HUNT_CATCH_REFLEX_FILL);
            self.reflex_note_fill(reflex_full);
            self.emit_audio(AudioEvent::Hunt {
                moment: 3,
                detail: prey.species.level(),
            });
            let winded = if prey.mood() == PreyMood::Winded {
                " WINDED"
            } else {
                ""
            };
            let ambush = if catch.ambush {
                " AMBUSH"
            } else {
                ""
            };
            let streak = if catch.streak > 1 {
                format!(" x{} streak", catch.streak)
            } else {
                String::new()
            };
            self.spawn_floating_text(
                hx,
                hy,
                format!(
                    "CAUGHT {}{winded}{ambush} +{}{streak}",
                    prey.species.name(),
                    catch.points
                ),
                crate::color::Color::Yellow,
            );
            self.spawn_particles(
                hx,
                hy,
                14 + usize::from(prey.species.level()) * 8,
                crate::color::Color::Yellow,
                prey.species.glyph(),
            );
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Hunt,
                format!(
                    "Caught the {} for {} points after a {}-tick chase",
                    prey.species.name().to_lowercase(),
                    catch.points,
                    prey.flee_ticks
                ),
            );
            // A quiet stalk pays (see `echo.rs`): the catch
            // settles against the noise ledger.
            self.note_echo_catch(head);
        }

        // Prey sense every live head, then move.
        let mut predators: Vec<Point> = vec![head];
        predators.extend(rival_heads.iter().map(|(_, point, _)| *point));
        let mut occupied = self.biome_occupied();
        occupied.extend(self.biome.tiles.iter().map(|tile| tile.point));
        self.ensure_flora();
        // Sight blockers over the whole board (see
        // `sightline.rs`): walls, coils, thickets, ridges.
        let sight_blockers: HashSet<Point> = (0..self.height)
            .flat_map(|y| (0..self.width).map(move |x| Point { x, y }))
            .filter(|point| self.sight_blocked_at(*point))
            .collect();
        let scent = &self.scent;
        let terrain = &self.terrain;
        let water = &self.water;
        let flora = &self.flora;
        let concealed = flora.concealed;
        // Prey read last tick's noise field (see `echo.rs`),
        // the same one-tick lag as the scent trail.
        let echo = &self.echo;
        // Prey read last tick's ground (see `decay.rs`):
        // rich soil draws them, ripe carrion warns them.
        // The burn reads on the same ground (see
        // `fire.rs`): flame and smoke repel, ash draws.
        let decay = &self.decay;
        let fire = &self.fire;
        // The web reads on the same ground (see
        // `mycelium.rs`): ripe caps draw grazing prey.
        let mycelium = &self.mycelium;
        // Fruit and bloom draw grazing prey; hives
        // repel it (see `pollinator.rs`).
        let pollinator = &self.pollinator;
        // Prey eyes read the sun (see `shadow.rs`): phase
        // plus the shadow map's light at each prey cell,
        // one tick lagged like scent and noise.
        let shadow = &self.shadow;
        let sun_phase = shadow.sun().phase;
        // Prey eyes read the weather too (see `season.rs`):
        // fog, rain, and storm shrink sense radii below
        // their sun-bent values.
        let front_senses =
            self.season.front.senses(self.season.intensity);
        let events = self.hunt.tick_with_weather(
            self.width,
            self.height,
            &occupied,
            &predators,
            head,
            Some(&|point| scent.level_at(point, ScentChannel::Own)),
            Some(&|point| terrain.level_at(point)),
            Some(&|point| water.depth_at(point)),
            Some(&|point| flora.density_at(point)),
            concealed,
            Some(&|point| echo.heard_at(point)),
            echo.sense_adjustment(),
            Some(&|point| {
                decay.ground_score_at(point)
                    + fire.ground_score_at(point)
                    + mycelium.ground_score_at(point)
                    + pollinator.ground_score_at(point)
            }),
            Some(&|point| sight_blockers.contains(&point)),
            Some((sun_phase, &|point: Point| {
                shadow.sun_at_cell(point.x, point.y)
            })),
            Some(front_senses),
        );
        for event in events {
            match event {
                HuntEvent::Spawned { prey } => {
                    self.spawn_particles(
                        f32::from(prey.point.x),
                        f32::from(prey.point.y),
                        6,
                        crate::color::Color::Yellow,
                        prey.species.glyph(),
                    );
                    if prey.species == PreySpecies::Fawn {
                        self.spawn_floating_text(
                            f32::from(prey.point.x),
                            f32::from(prey.point.y.saturating_sub(1)),
                            "A FAWN GRAZES".to_string(),
                            crate::color::Color::Yellow,
                        );
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Hunt,
                            "A fawn is grazing: skittish and valuable, let it fatten or hunt it now"
                                .to_string(),
                        );
                    }
                }
                HuntEvent::Bolted { prey } => {
                    self.emit_audio(AudioEvent::Hunt {
                        moment: 1,
                        detail: prey.species.level(),
                    });
                    self.spawn_particles(
                        f32::from(prey.point.x),
                        f32::from(prey.point.y),
                        5,
                        crate::color::Color::White,
                        '!',
                    );
                }
                HuntEvent::Winded { prey } => {
                    self.emit_audio(AudioEvent::Hunt {
                        moment: 2,
                        detail: prey.species.level(),
                    });
                    self.spawn_floating_text(
                        f32::from(prey.point.x),
                        f32::from(prey.point.y.saturating_sub(1)),
                        format!("{} WINDED", prey.species.name()),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Hunt,
                        format!(
                            "The {} is winded: corner it now for the bonus",
                            prey.species.name().to_lowercase()
                        ),
                    );
                }
            }
        }
    }
}
