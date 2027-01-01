//! Pangolin Engine: the night ground finally
//! forages by smell.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): armadillos leapt and rolled,
//! platypuses hunted by electricity — and
//! `pangolin` appeared in no engine. Nothing
//! fed with a long sticky tongue at an ant or
//! termite mound until the mound ran thin,
//! nothing curled into an invulnerable ball
//! and waited to be guarded rather than
//! poked, no pup rode at its mother's tail
//! base, and nothing found you by smell
//! while barely seeing you at all.
//!
//! The Pangolin Engine puts the night in:
//!
//! * **Nocturnal, solitary, smell-led.**
//!   Pangolins work the deep night hardest,
//!   keep going at dusk, wind down at dawn,
//!   and sleep the day away in a scent-marked
//!   burrow. Their eyesight is poor: a quiet
//!   player two cells away *downwind* (wind
//!   blowing from pangolin to player) is
//!   barely noticed, but a player *upwind*
//!   is scented from four cells off, because
//!   the wind carries the player's smell
//!   straight to that long nose. Approach
//!   direction is the mechanic.
//! * **The tongue and the mound.** Adults
//!   and juveniles seek ant and termite
//!   mounds, tear in with strong claws, and
//!   feed with a long sticky tongue. A mound
//!   is a larder, not a prop: feeding
//!   depletes it tick by tick until it runs
//!   thin and the pangolin moves on, and a
//!   rested mound slowly recovers its
//!   colony. Five scale coats, from the
//!   common Sunda to the rare pale, each with
//!   its own colour and tongue-flick pitch.
//! * **The curl is a guard verb.** Startle a
//!   pangolin — crowd it, sprint past it, or
//!   let it scent you upwind — and it does
//!   not flee: it curls into a closed ball
//!   of scales and waits, invulnerable. It
//!   uncurls only after a calm stretch with
//!   no crowding, no sprinting nearby, and
//!   no upwind scent. Stay two to four cells
//!   off, downwind, not sprinting, while it
//!   is curled, and you are *guarding* the
//!   curl: when it uncurls calmly under your
//!   watch it pays points, one paid guard per
//!   long while so the ball cannot be farmed.
//!   Crowd the ball and the guard resets and
//!   the calm clock restarts: poking pays
//!   nothing, ever.
//! * **A pup rides the tail.** A mother
//!   carries her single pup at the base of
//!   her tail; the pup rides wherever she
//!   forages (and is inside the ball when she
//!   curls), then weans into an independent
//!   juvenile and finally a solitary adult.
//!   Witness one growing up beside you and
//!   it pays.
//! * **Cold and rain mean torpor.** Frost,
//!   snowfall, storm, and cold rain send
//!   pangolins into burrow torpor, and the
//!   recovery outlasts the front: the night
//!   ground does not bounce back the tick
//!   the weather lifts. Scent-marked burrow
//!   mouths and track trails linger (soft
//!   going: a little stamina back), and three
//!   or more out together is a scent meeting
//!   worth announcing — they are solitary,
//!   so it is rare.
//! * **Visible.** Adults, juveniles, riding
//!   pups, the feeding, the curled ball,
//!   mounds, burrow mouths, and tracks paint
//!   in terminal, web, and screenshot; F13
//!   toggles them (F1-F12 are all taken), and
//!   the HUD segment reports the population
//!   by stage and how many are out, feeding,
//!   and curled.
//!
//! Pure arithmetic over flora density and
//! moisture, water depth, flame, sun phase,
//! front, and the wind at the head: the same
//! night always forages the same pangolins,
//! in terminal, web, screenshot, and replay.
//! No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most pangolins (all stages) alive at once.
pub const PANGOLIN_POPULATION_CAP: usize = 16;
/// Most adults on the board at once.
pub const PANGOLIN_ADULT_CAP: usize = 6;
/// Ticks a pup rides at its mother's tail
/// base before it weans.
pub const PANGOLIN_PUP_TICKS: u32 = 900;
/// Ticks a juvenile grows before it is an adult.
pub const PANGOLIN_JUVENILE_TICKS: u32 = 900;
/// Ticks an adult lives before departing.
pub const PANGOLIN_ADULT_TICKS: u32 = 3_600;
/// Ticks between one-cell shuffles: unhurried.
pub const PANGOLIN_STEP_TICKS: u64 = 3;
/// Guard ticks two-to-four cells from a
/// curled pangolin that earn the payout when
/// it uncurls calmly.
pub const PANGOLIN_GUARD_TICKS: u32 = 30;
/// Pangolins out together that make a scent meeting.
pub const PANGOLIN_MEETING_MIN: u32 = 3;
/// Ticks between scent-meeting announcements.
pub const PANGOLIN_MEETING_COOLDOWN: u32 = 900;
/// Minimum ticks a pangolin stays curled,
/// however calm it gets.
pub const PANGOLIN_CURL_MIN_TICKS: u32 = 60;
/// Calm ticks (no crowding, no nearby
/// sprinting, no upwind scent) before a
/// curled pangolin uncurls.
pub const PANGOLIN_UNCURL_CALM_TICKS: u32 = 45;
/// Distance at which an upwind player is
/// scented: the nose outranges the eyes.
pub const PANGOLIN_SCENT_RADIUS: u32 = 4;
/// Track strength that rewards the head.
pub const PANGOLIN_TRACK_MIN: u8 = 4;
/// Flora density worth foraging the ground.
pub const PANGOLIN_FORAGE_DENSITY_MIN: u8 = 3;
/// Strongest habitat / mound / track a cell holds.
pub const PANGOLIN_MAX: u8 = 9;
/// Ticks one tongue-feeding bout at a mound lasts.
pub const PANGOLIN_FEED_TICKS: u32 = 48;
/// Mound strength worth tearing into.
pub const PANGOLIN_MOUND_FEED_MIN: u8 = 4;
/// Mound strength below which a feeding
/// pangolin gives up and moves on.
pub const PANGOLIN_MOUND_THIN: u8 = 2;
/// Most mounds standing at once.
pub const PANGOLIN_MOUND_CAP: u32 = 10;
/// Ticks after uncurling before it can curl
/// again: the ball is not a loop.
pub const PANGOLIN_CURL_COOLDOWN: u32 = 300;
/// Burrow-mouth strength that counts underfoot.
pub const PANGOLIN_BURROW_MIN: u8 = 4;
/// Base points for one guarded curl, before
/// coat and meeting scaling.
pub const PANGOLIN_GUARD_POINTS: u32 = 10;
/// Ticks between paid guards: manners, not farming.
pub const PANGOLIN_PAID_COOLDOWN: u32 = 900;
/// Most scent-marked burrow mouths at once:
/// solitary dens, not infinite.
pub const PANGOLIN_BURROW_CAP: u32 = 12;
/// Ticks of torpor recovery after frost
/// lifts before the night ground works again.
pub const PANGOLIN_TORPOR_RECOVERY: u32 = 500;
/// Ticks of torpor recovery after cold rain.
pub const PANGOLIN_RAIN_RECOVERY: u32 = 150;
/// Ticks in one breeding season of the
/// four-season cycle (the first quarter).
pub const PANGOLIN_BREEDING_TICKS: u64 = 1_800;

/// The five scale coats of the night ground,
/// common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum PangolinSpecies {
    #[default]
    Sunda,
    Chinese,
    Indian,
    Ground,
    Pale,
}

impl PangolinSpecies {
    pub const ALL: [Self; 5] = [
        Self::Sunda,
        Self::Chinese,
        Self::Indian,
        Self::Ground,
        Self::Pale,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sunda => "Sunda pangolin",
            Self::Chinese => "Chinese pangolin",
            Self::Indian => "Indian pangolin",
            Self::Ground => "ground pangolin",
            Self::Pale => "pale pangolin",
        }
    }

    /// Scale colour (r, g, b): keratin browns
    /// and greys, near-white for the rare pale.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Sunda => (150, 115, 80),
            Self::Chinese => (130, 105, 85),
            Self::Indian => (165, 130, 90),
            Self::Ground => (120, 100, 75),
            Self::Pale => (230, 220, 200),
        }
    }

    /// Tongue-flick pitch as a MIDI-ish note:
    /// the pale flicks high, the ground low.
    #[must_use]
    pub const fn tongue_note(self) -> u8 {
        match self {
            Self::Sunda => 62,
            Self::Chinese => 58,
            Self::Indian => 60,
            Self::Ground => 52,
            Self::Pale => 74,
        }
    }

    /// Points one guarded curl of this coat
    /// earns before meeting scaling.
    #[must_use]
    pub const fn guard_points(self) -> u32 {
        match self {
            Self::Sunda => 6,
            Self::Chinese => 8,
            Self::Indian => 10,
            Self::Ground => 12,
            Self::Pale => 20,
        }
    }

    /// Bonus for witnessing this species mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.guard_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Pale,
            1..=3 => Self::Ground,
            4..=7 => Self::Indian,
            8..=12 => Self::Chinese,
            _ => Self::Sunda,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum PangolinStage {
    #[default]
    Pup,
    Juvenile,
    Adult,
}

impl PangolinStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pup => "pup",
            Self::Juvenile => "juvenile",
            Self::Adult => "pangolin",
        }
    }
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pangolin {
    pub pos: Point,
    pub species: PangolinSpecies,
    pub stage: PangolinStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether a pup is riding at its
    /// mother's tail base right now.
    pub riding: bool,
    /// Whether this individual is male: only
    /// females carry pups.
    pub male: bool,
    /// Ticks spent curled into a ball so far
    /// (0 = not curled).
    pub curled_age: u32,
    /// Calm ticks counted inside this curl.
    pub calm_ticks: u32,
    /// Guard ticks the head has kept two to
    /// four cells away inside this curl.
    pub guard_ticks: u32,
    /// Whether this curl was triggered by
    /// scent (the upwind nose) rather than
    /// crowding or sprinting.
    pub scent_curled: bool,
    /// Ticks until it can curl again.
    pub curl_cooldown_ind: u32,
    /// Ticks left tongue-feeding at a mound.
    pub feeding: u32,
    /// Belly load gathered at mounds.
    pub belly: u8,
}

/// Landscape snapshots one pangolin tick reads.
#[derive(Clone, Copy)]
pub struct PangolinFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl PangolinFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Night-ground strength of one cell.
///
/// Dry-ish vegetated ground is home: flora
/// cover to shuffle through, soil soft
/// enough to dig mounds and burrows, no
/// standing water to speak of. Deep water,
/// flame, and bare dust are nothing to it.
#[must_use]
pub fn pangolin_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 2 {
        return 0;
    }
    let score = i32::from(density) / 2
        + i32::from(moisture) / 3
        + if depth == 1 { -2 } else { 1 };
    u8::try_from(score.clamp(0, i32::from(PANGOLIN_MAX)))
        .unwrap_or(PANGOLIN_MAX)
}

/// How readily the night ground works, permille.
///
/// Deep night brings everyone out, dusk
/// starts them, dawn winds them down, day is
/// for sleeping in the burrow. Cold rain,
/// snowfall, storm, and frost force burrow
/// torpor (with the long recovery handled in
/// the tick); heat is nearly as bad.
#[must_use]
pub const fn pangolin_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::LeafFall => 950,
        Front::Clear => 900,
        Front::Bloom => 850,
        Front::Fog => 800,
        Front::Gale => 450,
        Front::Heatwave => 350,
        Front::Rain => 180,
        Front::Storm => 150,
        Front::Snowfall => 120,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dusk => 850,
        SunPhase::Dawn => 550,
        SunPhase::Day => 60,
    };
    front_share * phase_share / 1_000
}

/// Whether the wind carries the head's scent
/// to a pangolin.
///
/// Strong air at the head blowing from head
/// toward pangolin inside the scent radius.
/// This is the poor-eyesight
/// rule: downwind of the pangolin (wind
/// blowing pangolin-to-head) you are safe at
/// two cells; upwind you are scented at four.
#[must_use]
pub fn pangolin_scents_head(
    head: Point,
    pangolin: Point,
    wind: (i8, i8),
) -> bool {
    let dx = i32::from(pangolin.x) - i32::from(head.x);
    let dy = i32::from(pangolin.y) - i32::from(head.y);
    let dist = dx.abs() + dy.abs();
    if dist == 0 || dist > i32::try_from(PANGOLIN_SCENT_RADIUS).unwrap_or(4) {
        return false;
    }
    let (vx, vy) = (i32::from(wind.0), i32::from(wind.1));
    let speed = vx.abs() + vy.abs();
    if speed < 3 {
        return false;
    }
    // Dot of wind with head->pangolin offset:
    // strongly positive = scent delivered.
    let dot = vx * dx + vy * dy;
    dot > speed * dist * 3 / 5
}

/// Something the pangolin engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PangolinEvent {
    /// A single pup was born and rides the tail.
    Born { species: PangolinSpecies },
    /// A pup weaned into an independent juvenile.
    Weaned { species: PangolinSpecies },
    /// A juvenile hardened into an adult.
    Matured {
        species: PangolinSpecies,
        witnessed: bool,
        points: u32,
    },
    /// Three or more solitary pangolins out
    /// on the night ground at once.
    Meeting { foraging: u32 },
    /// A guarded curl uncurled calmly and paid.
    Guarded {
        species: PangolinSpecies,
        foraging: u32,
        points: u32,
        total: u32,
    },
    /// Startled pangolins curled into balls.
    Curled { count: u32, scent: bool },
    /// A curled pangolin uncurled.
    Uncurled {
        species: PangolinSpecies,
        guarded: bool,
    },
    /// An adult tore into a mound and feeds.
    Feeding {
        species: PangolinSpecies,
        mound: u8,
    },
    /// A mound ran thin under the tongue.
    MoundDepleted { species: PangolinSpecies },
    /// Cold or rain sent the night ground
    /// into burrow torpor.
    Torpor { count: u32 },
    /// The head crossed a scent-marked burrow mouth.
    ScentHit { strength: u8 },
}

/// The night ground's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus guard/meeting latches, like neighbouring engines"
)]
#[serde(default)]
pub struct PangolinEngine {
    /// Pangolin marks visible (F13 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Night-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Track strength per cell, laid by
    /// shuffling pangolins and fading slowly.
    pub track: Vec<u8>,
    /// Ant/termite mound strength per cell:
    /// depleted by tongue-feeding, recovering
    /// slowly when rested.
    pub mounds: Vec<u8>,
    /// Scent-marked burrow-mouth strength per
    /// cell, decaying only very slowly.
    pub burrows: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Pangolin>,
    /// Whether the founding population was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Wind vector at the head as of the last tick.
    pub wind: (i8, i8),
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub pups: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Pangolins currently out foraging.
    pub foraging: u32,
    /// Pangolins currently tongue-feeding.
    pub feeding_count: u32,
    /// Pangolins currently curled into a ball.
    pub curled_count: u32,
    /// Pups currently riding a tail base.
    pub riding_count: u32,
    /// Ticks of torpor recovery left: the
    /// night ground stays in the burrow until
    /// it runs out, however kind the night turns.
    pub torpor_recovery: u32,
    /// Head cell the tick before last tick's,
    /// so stillness can be read.
    pub prev_head: Point,
    /// Whether the head stood still last tick.
    pub head_still: bool,
    /// Whether a guard is building beside the head.
    pub guarding: bool,
    /// Track strength under the head.
    pub head_track: u8,
    /// Mound strength under the head.
    pub head_mound: u8,
    /// Burrow-mouth strength under the head.
    pub head_burrow: u8,
    /// Burrow-mouth cells as of the last tick.
    pub burrow_cells: u32,
    /// Mound cells as of the last tick.
    pub mound_cells: u32,
    /// Night-ground cells as of the last tick.
    pub habitat_cells: u32,
    /// Tracked cells as of the last tick.
    pub track_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub born: u32,
    pub weaned: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub litters: u32,
    pub forages: u32,
    pub steps: u32,
    pub meetings: u32,
    pub guards: u32,
    pub guard_points: u32,
    pub curls: u32,
    pub scent_curls: u32,
    pub startled: u32,
    pub uncurls: u32,
    pub torpors: u32,
    pub track_ticks: u32,
    pub mound_ticks: u32,
    pub burrow_ticks: u32,
    pub feeds: u32,
    pub tongue_flicks: u32,
    pub mound_depletions: u32,
    pub peak_feeding: u32,
    pub peak_curled: u32,
    pub peak_adults: u32,
    pub peak_foraging: u32,
    pub peak_population: u32,
    pub toggles: u32,
    meeting_cooldown: u32,
    curl_cooldown: u32,
    /// Anti-farm gate: one paid guard per long
    /// while, however many balls are curled.
    guard_gate: u32,
    was_out: bool,
    was_on_burrow: bool,
}

impl Default for PangolinEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            track: Vec::new(),
            mounds: Vec::new(),
            burrows: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            wind: (0, 0),
            phase: SunPhase::Night,
            activity: 0,
            pups: 0,
            juveniles: 0,
            adults: 0,
            foraging: 0,
            feeding_count: 0,
            curled_count: 0,
            riding_count: 0,
            torpor_recovery: 0,
            prev_head: Point::default(),
            head_still: false,
            guarding: false,
            head_track: 0,
            head_mound: 0,
            head_burrow: 0,
            burrow_cells: 0,
            mound_cells: 0,
            habitat_cells: 0,
            track_cells: 0,
            ticks: 0,
            born: 0,
            weaned: 0,
            matured: 0,
            witnessed: 0,
            litters: 0,
            forages: 0,
            steps: 0,
            meetings: 0,
            guards: 0,
            guard_points: 0,
            curls: 0,
            scent_curls: 0,
            startled: 0,
            uncurls: 0,
            torpors: 0,
            track_ticks: 0,
            mound_ticks: 0,
            burrow_ticks: 0,
            feeds: 0,
            tongue_flicks: 0,
            mound_depletions: 0,
            peak_feeding: 0,
            peak_curled: 0,
            peak_adults: 0,
            peak_foraging: 0,
            peak_population: 0,
            toggles: 0,
            meeting_cooldown: 0,
            curl_cooldown: 0,
            guard_gate: 0,
            was_out: false,
            was_on_burrow: false,
        }
    }
}

/// Deterministic cell hash: same night, same pangolins.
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

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

impl PangolinEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding
    /// population re-seeded on the next tick's
    /// real night ground.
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

    const fn interior(&self, point: Point) -> bool {
        point.x >= 1
            && point.y >= 1
            && point.x + 1 < self.width
            && point.y + 1 < self.height
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.habitat.len() == self.cells()
            && !self.habitat.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        let keep = self.seed == seed;
        let population = if keep {
            std::mem::take(&mut self.population)
        } else {
            Vec::new()
        };
        let generated = keep && self.generated;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.population = population;
        self.generated = generated;
        let cells = self.cells();
        self.habitat = vec![0; cells];
        self.track = vec![0; cells];
        self.mounds = vec![0; cells];
        self.burrows = vec![0; cells];
    }

    /// Whether the fields are sized yet
    /// (renderers skip the marks until the first
    /// reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.habitat.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn habitat_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.habitat.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn track_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.track.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn mound_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.mounds.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn burrow_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.burrows.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, and any curled ball).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == PangolinStage::Adult || s.curled_age > 0
        })
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Pangolin> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                PangolinStage::Adult => 2,
                PangolinStage::Juvenile => 1,
                PangolinStage::Pup => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests). A staged adult is female, so
    /// a pup can be staged riding her; use
    /// `add_sexed` for a male.
    pub fn add(
        &mut self,
        pos: Point,
        species: PangolinSpecies,
        stage: PangolinStage,
    ) {
        self.add_sexed(pos, species, stage, false);
    }

    /// Stage an individual of a chosen sex.
    pub fn add_sexed(
        &mut self,
        pos: Point,
        species: PangolinSpecies,
        stage: PangolinStage,
        male: bool,
    ) {
        if self.population.len() < PANGOLIN_POPULATION_CAP {
            self.population.push(Pangolin {
                pos,
                species,
                stage,
                male,
                riding: stage == PangolinStage::Pup,
                ..Pangolin::default()
            });
        }
        self.generated = true;
    }

    /// Stage a mound directly (staged playtests).
    pub fn add_mound(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.mounds.get_mut(idx))
        {
            *cell = strength.min(PANGOLIN_MAX);
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when a female may bear a single pup.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / PANGOLIN_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &PangolinFields<'_>, idx: usize) -> u8 {
        pangolin_habitat_strength(
            PangolinFields::get(fields.depth, idx),
            PangolinFields::get(fields.moisture, idx),
            PangolinFields::get(fields.density, idx),
            PangolinFields::get(fields.flame, idx),
        )
    }

    /// Seed the founding population and its
    /// mounds from the real night ground:
    /// adults and juveniles on the vegetated
    /// ground, pups riding, mounds spaced
    /// apart like real colonies — every stage
    /// already in progress so the lifecycle is
    /// visible from the first minute. On a
    /// bare board the densest flora stands in.
    fn seed_population(&mut self, fields: &PangolinFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 3)
            .collect();
        if ranked.is_empty() {
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        PangolinFields::get(fields.density, idx)
                            .saturating_add(
                                PangolinFields::get(
                                    fields.moisture,
                                    idx,
                                ) / 2,
                            ),
                        idx,
                    )
                })
                .filter(|&(score, _)| score >= 4)
                .collect();
        }
        ranked.sort_by_key(|&(habitat, idx)| {
            let point = self.point_of(idx);
            (
                std::cmp::Reverse(habitat),
                cell_hash(self.seed, point.x, point.y, 0x0A60),
            )
        });
        // Mounds first: spaced colonies the
        // founders will shuffle between.
        let mut mound_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if mound_points.len()
                >= usize::try_from(PANGOLIN_MOUND_CAP).unwrap_or(10)
            {
                break;
            }
            let point = self.point_of(idx);
            if mound_points
                .iter()
                .any(|&m| manhattan(m, point) < 6)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0A61);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_mound(point, strength);
            mound_points.push(point);
        }
        let stages = [
            (PangolinStage::Adult, 4usize),
            (PangolinStage::Juvenile, 2),
            (PangolinStage::Pup, 2),
        ];
        let mut cursor = 0usize;
        for (stage, want) in stages {
            let mut placed = 0usize;
            while placed < want && cursor < ranked.len() {
                let idx = ranked[cursor].1;
                cursor += 7; // stride: spread the founders
                let point = self.point_of(idx);
                if self
                    .population
                    .iter()
                    .any(|s| manhattan(s.pos, point) < 5)
                {
                    continue;
                }
                let roll =
                    cell_hash(self.seed, point.x, point.y, 0x0A62);
                let age = u32::try_from(roll % 140).unwrap_or(0);
                self.population.push(Pangolin {
                    pos: point,
                    species: PangolinSpecies::from_roll(roll >> 8),
                    stage,
                    age,
                    male: roll & 1 == 0,
                    riding: stage == PangolinStage::Pup,
                    ..Pangolin::default()
                });
                placed += 1;
            }
        }
    }
}

impl PangolinEngine {
    fn lay_track(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.track.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PANGOLIN_MAX));
        }
    }

    fn lay_burrow(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.burrows.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(PANGOLIN_MAX));
        }
    }

    /// Whether this pangolin is out foraging
    /// right now: grown past the tail ride,
    /// not curled, and the weather kind. A pup
    /// rides instead of ranging.
    const fn is_foraging(&self, pangolin: &Pangolin) -> bool {
        matches!(
            pangolin.stage,
            PangolinStage::Juvenile | PangolinStage::Adult
        ) && pangolin.curled_age == 0
            && self.activity >= 300
    }

    /// Pangolins out together right now:
    /// foraging plus curled where they are.
    const fn out_together(&self) -> u32 {
        self.foraging + self.curled_count
    }

    /// One pangolin tick: refresh the night
    /// ground, age every stage, shuffle / feed
    /// / curl / guard, fade the fields.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, curl, guard, feeding"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        wind: (i8, i8),
        fields: &PangolinFields<'_>,
    ) -> Vec<PangolinEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head_still = head == self.prev_head;
        self.prev_head = head;
        self.head = head;
        self.wind = wind;
        self.phase = phase;
        self.activity = pangolin_activity_permille(phase, front);
        // Cold and rain torpor: frost and cold
        // rain send pangolins into the burrow,
        // and the recovery outlasts the front
        // by a long while.
        if front == Front::Frost {
            self.torpor_recovery = PANGOLIN_TORPOR_RECOVERY;
        } else if front == Front::Rain {
            self.torpor_recovery =
                self.torpor_recovery.max(PANGOLIN_RAIN_RECOVERY);
        } else if self.torpor_recovery > 0 {
            self.torpor_recovery =
                self.torpor_recovery.saturating_sub(1);
            self.activity = self.activity.min(100);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the night ground.
        self.habitat_cells = 0;
        for idx in 0..self.cells() {
            let habitat = Self::habitat_of(fields, idx);
            if habitat >= 4 {
                self.habitat_cells =
                    self.habitat_cells.saturating_add(1);
            }
            if let Some(cell) = self.habitat.get_mut(idx) {
                *cell = habitat;
            }
        }
        self.meeting_cooldown =
            self.meeting_cooldown.saturating_sub(1);
        self.curl_cooldown = self.curl_cooldown.saturating_sub(1);
        self.guard_gate = self.guard_gate.saturating_sub(1);

        let out = self.activity >= 300;
        // The curl: crowd it, sprint past it, or
        // let it scent you upwind, and it balls
        // up where it stands. Poor eyesight cuts
        // both ways: a quiet downwind player two
        // cells off is barely noticed, an upwind
        // player is scented from four.
        let mut curling_now = 0u32;
        let mut scent_now = false;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut pangolin = self.population[i];
                if pangolin.stage == PangolinStage::Pup
                    || pangolin.curled_age > 0
                    || pangolin.curl_cooldown_ind > 0
                {
                    continue;
                }
                let dist = manhattan(pangolin.pos, head);
                let scented =
                    pangolin_scents_head(head, pangolin.pos, wind);
                if dist <= 1 || (sprinting && dist <= 2) || scented
                {
                    pangolin.curled_age = 1;
                    pangolin.calm_ticks = 0;
                    pangolin.guard_ticks = 0;
                    pangolin.feeding = 0;
                    pangolin.scent_curled = scented
                        && dist > 1
                        && !(sprinting && dist <= 2);
                    if pangolin.scent_curled {
                        scent_now = true;
                        self.scent_curls =
                            self.scent_curls.saturating_add(1);
                    }
                    curling_now = curling_now.saturating_add(1);
                }
                self.population[i] = pangolin;
            }
            if curling_now > 0 {
                self.startled =
                    self.startled.saturating_add(curling_now);
                if self.curl_cooldown == 0 {
                    self.curls = self.curls.saturating_add(1);
                    self.curl_cooldown = 240;
                    events.push(PangolinEvent::Curled {
                        count: curling_now,
                        scent: scent_now,
                    });
                }
            }
        }

        // Lifecycle and foraging behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == PangolinStage::Adult)
            .count();
        let mut newborns: Vec<Pangolin> = Vec::new();
        // Where the mothers are, so riding pups
        // can follow the tail base.
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| {
                s.stage == PangolinStage::Adult && !s.male
            })
            .map(|s| s.pos)
            .collect();
        self.guarding = false;
        for i in 0..self.population.len() {
            let mut pangolin = self.population[i];
            pangolin.age = pangolin.age.saturating_add(1);
            pangolin.curl_cooldown_ind =
                pangolin.curl_cooldown_ind.saturating_sub(1);
            // The ball: invulnerable, patient, and
            // watching by smell. Calm ticks build
            // only with no crowding, no nearby
            // sprinting, and no upwind scent;
            // crowding the ball also wipes the
            // guard. Guard ticks build two to four
            // cells off, downwind, not sprinting.
            if pangolin.curled_age > 0 {
                pangolin.curled_age =
                    pangolin.curled_age.saturating_add(1);
                let dist = manhattan(pangolin.pos, head);
                let scented =
                    pangolin_scents_head(head, pangolin.pos, wind);
                let crowding =
                    dist <= 1 || (sprinting && dist <= 2);
                if crowding {
                    pangolin.calm_ticks = 0;
                    pangolin.guard_ticks = 0;
                } else if sprinting && dist <= 3 {
                    pangolin.calm_ticks = 0;
                } else if scented {
                    // Scented but not crowded: the
                    // ball stays shut, the guard is
                    // not wiped — move downwind.
                    pangolin.calm_ticks = 0;
                } else {
                    pangolin.calm_ticks =
                        pangolin.calm_ticks.saturating_add(1);
                }
                if !sprinting
                    && !scented
                    && (2..=4).contains(&dist)
                {
                    pangolin.guard_ticks = pangolin
                        .guard_ticks
                        .saturating_add(1)
                        .min(PANGOLIN_GUARD_TICKS * 2);
                    self.guarding = true;
                }
                self.lay_track(pangolin.pos, 9);
                if pangolin.curled_age >= PANGOLIN_CURL_MIN_TICKS
                    && pangolin.calm_ticks
                        >= PANGOLIN_UNCURL_CALM_TICKS
                {
                    let guarded = pangolin.guard_ticks
                        >= PANGOLIN_GUARD_TICKS;
                    pangolin.curled_age = 0;
                    pangolin.calm_ticks = 0;
                    pangolin.curl_cooldown_ind =
                        PANGOLIN_CURL_COOLDOWN;
                    self.uncurls = self.uncurls.saturating_add(1);
                    events.push(PangolinEvent::Uncurled {
                        species: pangolin.species,
                        guarded,
                    });
                    if guarded && self.guard_gate == 0 {
                        self.guard_gate = PANGOLIN_PAID_COOLDOWN;
                        let night_bonus = u32::from(
                            self.phase == SunPhase::Night
                                && self.activity >= 850,
                        ) * 4;
                        let points = PANGOLIN_GUARD_POINTS
                            + pangolin.species.guard_points()
                            + self
                                .out_together()
                                .min(6)
                                .saturating_sub(1)
                            + night_bonus;
                        self.guards =
                            self.guards.saturating_add(1);
                        self.guard_points =
                            self.guard_points.saturating_add(points);
                        events.push(PangolinEvent::Guarded {
                            species: pangolin.species,
                            foraging: self.out_together(),
                            points,
                            total: self.guards,
                        });
                    }
                    pangolin.guard_ticks = 0;
                }
            }
            let idx = self.index(pangolin.pos).unwrap_or(0);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                pangolin.pos.x,
                pangolin.pos.y,
                0x0A60 + u64::try_from(i).unwrap_or(0),
            );
            match pangolin.stage {
                PangolinStage::Pup => {
                    if pangolin.age >= PANGOLIN_PUP_TICKS {
                        pangolin.stage = PangolinStage::Juvenile;
                        pangolin.age = 0;
                        pangolin.riding = false;
                        self.weaned = self.weaned.saturating_add(1);
                        events.push(PangolinEvent::Weaned {
                            species: pangolin.species,
                        });
                    }
                },
                PangolinStage::Juvenile => {
                    if pangolin.age >= PANGOLIN_JUVENILE_TICKS
                        && adults_now < PANGOLIN_ADULT_CAP
                    {
                        pangolin.stage = PangolinStage::Adult;
                        pangolin.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(pangolin.pos, head) <= 5;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            pangolin.species.mature_points()
                        } else {
                            0
                        };
                        events.push(PangolinEvent::Matured {
                            species: pangolin.species,
                            witnessed,
                            points,
                        });
                    }
                },
                PangolinStage::Adult => {},
            }
            // The pup rides the tail base: it is
            // wherever its mother is (one cell
            // behind her, so it can be seen), and
            // inside the ball when she curls.
            if pangolin.stage == PangolinStage::Pup
                && pangolin.riding
                && let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&pos| {
                        manhattan(pos, pangolin.pos)
                    })
            {
                let behind = Point {
                    x: mother.x,
                    y: mother.y.saturating_add(1),
                };
                pangolin.pos = if self.interior(behind) {
                    behind
                } else {
                    mother
                };
            }
            // Tongue-feeding at a mound: claws
            // tear in, the long sticky tongue
            // flicks, the mound depletes tick by
            // tick until it runs thin.
            if pangolin.stage != PangolinStage::Pup
                && self.is_foraging(&pangolin)
            {
                if pangolin.feeding > 0 {
                    pangolin.feeding -= 1;
                    if pangolin.feeding.is_multiple_of(4) {
                        self.tongue_flicks =
                            self.tongue_flicks.saturating_add(1);
                    }
                    if pangolin.feeding.is_multiple_of(8) {
                        pangolin.belly =
                            pangolin.belly.saturating_add(1).min(9);
                    }
                    if pangolin.feeding.is_multiple_of(10)
                        && let Some(cell) = self
                            .index(pangolin.pos)
                            .and_then(|at| self.mounds.get_mut(at))
                    {
                        *cell = cell.saturating_sub(1);
                    }
                    self.lay_track(pangolin.pos, 5);
                    let mound_now = self.mound_at(pangolin.pos);
                    if mound_now < PANGOLIN_MOUND_THIN
                        && pangolin.feeding > 0
                    {
                        pangolin.feeding = 0;
                        self.feeds = self.feeds.saturating_add(1);
                        self.mound_depletions =
                            self.mound_depletions.saturating_add(1);
                        events.push(
                            PangolinEvent::MoundDepleted {
                                species: pangolin.species,
                            },
                        );
                    } else if pangolin.feeding == 0 {
                        self.feeds = self.feeds.saturating_add(1);
                    }
                } else if self.mound_at(pangolin.pos)
                    >= PANGOLIN_MOUND_FEED_MIN
                    && roll.is_multiple_of(60)
                {
                    pangolin.feeding = PANGOLIN_FEED_TICKS;
                    events.push(PangolinEvent::Feeding {
                        species: pangolin.species,
                        mound: self.mound_at(pangolin.pos),
                    });
                }
            }
            // Shuffling: one slow cell every few
            // ticks toward better ground and
            // richer mounds, laying a track and
            // now and then scent-marking a burrow.
            if self.is_foraging(&pangolin)
                && pangolin.feeding == 0
            {
                let offset = u64::try_from(i).unwrap_or(0)
                    % PANGOLIN_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(PANGOLIN_STEP_TICKS)
                {
                    let from = pangolin.pos;
                    pangolin.pos =
                        self.step_toward(pangolin.pos, fields, roll);
                    if pangolin.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                    let here =
                        self.index(pangolin.pos).unwrap_or(0);
                    if PangolinFields::get(fields.density, here)
                        >= PANGOLIN_FORAGE_DENSITY_MIN
                    {
                        self.forages =
                            self.forages.saturating_add(1);
                    }
                }
                self.lay_track(pangolin.pos, 9);
                if pangolin.stage == PangolinStage::Adult
                    && self.burrow_cells < PANGOLIN_BURROW_CAP
                    && roll.is_multiple_of(500)
                {
                    self.lay_burrow(pangolin.pos, 9);
                }
                // A female bears a single pup in
                // breeding season, well away from
                // any other pup: pangolins are
                // solitary, and one pup is the rule.
                if pangolin.stage == PangolinStage::Adult
                    && !pangolin.male
                    && self.breeding_season()
                    && PangolinFields::get(fields.density, idx)
                        >= 3
                    && roll.is_multiple_of(800)
                    && self.population.len() + newborns.len()
                        < PANGOLIN_POPULATION_CAP
                    && !self.population.iter().any(|other| {
                        other.stage == PangolinStage::Pup
                            && manhattan(other.pos, pangolin.pos)
                                < 6
                    })
                {
                    newborns.push(Pangolin {
                        pos: pangolin.pos,
                        species: pangolin.species,
                        stage: PangolinStage::Pup,
                        male: roll & 1 == 0,
                        riding: true,
                        ..Pangolin::default()
                    });
                    self.born = self.born.saturating_add(1);
                    self.litters = self.litters.saturating_add(1);
                    events.push(PangolinEvent::Born {
                        species: pangolin.species,
                    });
                }
            }
            self.population[i] = pangolin;
        }
        self.population.extend(newborns);
        // Departures: old adults leave the night ground.
        self.population.retain(|s| {
            s.stage != PangolinStage::Adult
                || s.age < PANGOLIN_ADULT_TICKS
        });

        // Counts and the scent meeting.
        self.pups = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.foraging = 0;
        self.feeding_count = 0;
        self.curled_count = 0;
        self.riding_count = 0;
        for pangolin in &self.population {
            match pangolin.stage {
                PangolinStage::Pup => self.pups += 1,
                PangolinStage::Juvenile => self.juveniles += 1,
                PangolinStage::Adult => self.adults += 1,
            }
            if pangolin.riding {
                self.riding_count += 1;
            }
            if pangolin.stage != PangolinStage::Pup {
                if self.is_foraging(pangolin) {
                    self.foraging += 1;
                }
                if pangolin.feeding > 0 {
                    self.feeding_count += 1;
                }
                if pangolin.curled_age > 0 {
                    self.curled_count += 1;
                }
            }
        }
        if self.out_together() >= PANGOLIN_MEETING_MIN
            && self.meeting_cooldown == 0
        {
            self.meetings = self.meetings.saturating_add(1);
            self.meeting_cooldown = PANGOLIN_MEETING_COOLDOWN;
            events.push(PangolinEvent::Meeting {
                foraging: self.out_together(),
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(PangolinEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.foraging > 0;

        // Tracks fade, burrow scent lingers
        // longest, and a rested mound slowly
        // recovers its colony. None spread.
        if self.ticks.is_multiple_of(8) {
            for cell in &mut self.track {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(160) {
            for idx in 0..self.cells() {
                if self.mounds.get(idx).copied().unwrap_or(0) > 0
                    && self.mounds.get(idx).copied().unwrap_or(0)
                        < PANGOLIN_MAX
                    && self.habitat.get(idx).copied().unwrap_or(0)
                        >= 3
                    && let Some(cell) = self.mounds.get_mut(idx)
                {
                    *cell = cell.saturating_add(1);
                }
            }
        }
        if self.ticks.is_multiple_of(256) {
            for cell in &mut self.burrows {
                *cell = cell.saturating_sub(1);
            }
        }
        self.burrow_cells = 0;
        for &cell in &self.burrows {
            if cell >= 3 {
                self.burrow_cells =
                    self.burrow_cells.saturating_add(1);
            }
        }
        self.mound_cells = 0;
        for &cell in &self.mounds {
            if cell >= PANGOLIN_MOUND_FEED_MIN {
                self.mound_cells =
                    self.mound_cells.saturating_add(1);
            }
        }
        self.head_burrow = self.burrow_at(head);
        if self.head_burrow >= PANGOLIN_BURROW_MIN {
            self.burrow_ticks = self.burrow_ticks.saturating_add(1);
            if !self.was_on_burrow {
                events.push(PangolinEvent::ScentHit {
                    strength: self.head_burrow,
                });
            }
            self.was_on_burrow = true;
        } else {
            self.was_on_burrow = false;
        }
        self.track_cells = 0;
        for &cell in &self.track {
            if cell >= 3 {
                self.track_cells =
                    self.track_cells.saturating_add(1);
            }
        }
        self.head_track = self.track_at(head);
        if self.head_track >= PANGOLIN_TRACK_MIN {
            self.track_ticks = self.track_ticks.saturating_add(1);
        }
        self.head_mound = self.mound_at(head);
        if self.head_mound >= PANGOLIN_MOUND_FEED_MIN {
            self.mound_ticks = self.mound_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_foraging = self.peak_foraging.max(self.foraging);
        self.peak_feeding =
            self.peak_feeding.max(self.feeding_count);
        self.peak_curled = self.peak_curled.max(self.curled_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One greedy step toward better night
    /// ground and richer mounds, hash-jittered
    /// so the ground does not move in lockstep.
    /// Never into deep water or flame.
    fn step_toward(
        &self,
        from: Point,
        fields: &PangolinFields<'_>,
        roll: u64,
    ) -> Point {
        let mut best = from;
        let mut best_score = i64::MIN;
        for (step, (dx, dy)) in [
            (0i32, 0i32),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
        ]
        .iter()
        .enumerate()
        {
            let nx = i32::from(from.x) + dx;
            let ny = i32::from(from.y) + dy;
            if nx < 1 || ny < 1 {
                continue;
            }
            let (Ok(nx), Ok(ny)) =
                (u16::try_from(nx), u16::try_from(ny))
            else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let Some(idx) = self.index(point) else {
                continue;
            };
            if PangolinFields::get(fields.flame, idx) > 0
                || PangolinFields::get(fields.depth, idx) >= 2
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            let score = i64::from(Self::habitat_of(fields, idx)) * 3
                + i64::from(self.mound_at(point)) * 2
                + i64::from(PangolinFields::get(fields.density, idx))
                + jitter;
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One-line state for HUD/narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "burrow torpor";
        }
        if self.activity < 150 {
            return "asleep in the burrow";
        }
        if self.curled_count > 0 && self.guarding {
            return "guarding the curl";
        }
        if self.curled_count > 0 {
            return "curled into a ball";
        }
        if self.feeding_count > 0 {
            return "tongue in the mound";
        }
        if self.out_together() >= PANGOLIN_MEETING_MIN {
            return "sharing the night ground";
        }
        if self.foraging > 0 {
            return "foraging by smell";
        }
        "waiting for dark"
    }

    /// Board glyph at a cell: curled ball
    /// (`⊚`) over feeding (`⦾`) over adult
    /// (`⦿`) over juvenile (`◎`) over riding
    /// pup (`∘`) over mound (`▲`) over burrow
    /// mouth over track.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.curled_age > 0 {
                return Some('⊚');
            }
            if s.feeding > 0 {
                return Some('⦾');
            }
            return Some(match s.stage {
                PangolinStage::Adult => '⦿',
                PangolinStage::Juvenile => '◎',
                PangolinStage::Pup => '∘',
            });
        }
        if self.mound_at(point) >= PANGOLIN_MOUND_FEED_MIN {
            return Some('▲');
        }
        if self.burrow_at(point) >= PANGOLIN_BURROW_MIN {
            return Some('◌');
        }
        if self.track_at(point) >= PANGOLIN_TRACK_MIN {
            return Some('·');
        }
        None
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            if s.curled_age > 0 {
                return Some((235, 220, 190));
            }
            return Some(match s.stage {
                PangolinStage::Adult => s.species.color(),
                PangolinStage::Juvenile => (165, 135, 100),
                PangolinStage::Pup => (200, 170, 135),
            });
        }
        if self.mound_at(point) >= PANGOLIN_MOUND_FEED_MIN {
            return Some((160, 110, 70));
        }
        if self.burrow_at(point) >= PANGOLIN_BURROW_MIN {
            return Some((85, 65, 45));
        }
        if self.track_at(point) >= PANGOLIN_TRACK_MIN {
            return Some((140, 115, 85));
        }
        None
    }

    /// Web/screenshot wash: scale colour over
    /// an adult, pale ball where curled, mound
    /// earth, dark burrow mouths. Same model
    /// both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.curled_age > 0 {
                return Some(((235, 220, 190), 0.55));
            }
            return Some(match s.stage {
                PangolinStage::Adult => (s.species.color(), 0.4),
                PangolinStage::Juvenile => ((165, 135, 100), 0.28),
                PangolinStage::Pup => ((200, 170, 135), 0.22),
            });
        }
        let mound = self.mound_at(point);
        if mound >= 3 {
            return Some((
                (160, 110, 70),
                f32::from(mound).mul_add(0.04, 0.04),
            ));
        }
        let burrows = self.burrow_at(point);
        if burrows >= 3 {
            return Some((
                (85, 65, 45),
                f32::from(burrows).mul_add(0.045, 0.05),
            ));
        }
        let track = self.track_at(point);
        if track >= 3 {
            return Some((
                (140, 115, 85),
                f32::from(track).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "pangolin {} · {} adult · {} out · {} feeding · {} curled · {} juvenile · {} pup [F13]",
            self.display_state(),
            self.adults,
            self.foraging,
            self.feeding_count,
            self.curled_count,
            self.juveniles,
            self.pups,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.guards >= 2 && self.meetings >= 1 {
            "Scale Keeper"
        } else if self.guards >= 2 {
            "Ball Guardian"
        } else if self.guards >= 1 {
            "Curl Watcher"
        } else if self.meetings >= 1 || self.matured >= 2 {
            "Mound Watcher"
        } else if self.matured >= 1 || self.born >= 1 {
            "Burrow Spotter"
        } else {
            "Night Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "pangolin: {} matured ({} witnessed), {} born, {} weaned, {} litter(s), {} forage(s), {} step(s), {} scent meeting(s), {} guard(s) +{} pts, {} feed(s), {} tongue flick(s), {} mound depletion(s), {} curl(s) ({} by scent, {} startled, {} uncurl(s)), {} torpor(s), {} track tick(s), {} mound tick(s), {} burrow tick(s), peak {} adult / {} out / {} feeding / {} curled — {}",
            self.matured,
            self.witnessed,
            self.born,
            self.weaned,
            self.litters,
            self.forages,
            self.steps,
            self.meetings,
            self.guards,
            self.guard_points,
            self.feeds,
            self.tongue_flicks,
            self.mound_depletions,
            self.curls,
            self.scent_curls,
            self.startled,
            self.uncurls,
            self.torpors,
            self.track_ticks,
            self.mound_ticks,
            self.burrow_ticks,
            self.peak_adults,
            self.peak_foraging,
            self.peak_feeding,
            self.peak_curled,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// pangolin fields if they are stale.
    pub fn ensure_pangolin(&mut self) {
        self.ensure_platypus();
        self.pangolin
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the pangolin marks (F13), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_pangolin_view(&mut self) -> bool {
        self.ensure_pangolin();
        let view = self.pangolin.toggle_view();
        self.emit_audio(AudioEvent::Pangolin {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Pangolin,
            if view {
                format!(
                    "Pangolin view on: {}, {} adult(s) ({} out, {} feeding, {} curled), {} juvenile(s), {} pup(s); they barely see you but scent you upwind — guard a curled ball from downwind and it pays when it uncurls, crowding it pays nothing",
                    self.pangolin.display_state(),
                    self.pangolin.adults,
                    self.pangolin.foraging,
                    self.pangolin.feeding_count,
                    self.pangolin.curled_count,
                    self.pangolin.juveniles,
                    self.pangolin.pups,
                )
            } else {
                "Pangolin view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Pangolin: night-ground marks {} (F13 toggles; pups ride the tail base, tongues deplete mounds, an upwind approach is scented and curls the ball — guard it from downwind, never crowd it).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Pangolin tick (see `pangolin.rs`): the
    /// lifecycle and night ground over the
    /// final flora, reading the wind at the
    /// head for the scent rule. Runs after
    /// platypus, before the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every pangolin event narrated"
    )]
    pub fn update_pangolin(&mut self) {
        if self.state != GameState::Playing
            || !PangolinEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_pangolin();
        let head = self.snake.head();
        let wind = self.wind.vector_at(head);
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = PangolinFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.pangolin.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            wind,
            &fields,
        );
        // Scent-marked burrow mouths and tracks
        // under the head are soft going: a
        // little stamina back.
        if self.pangolin.head_burrow >= PANGOLIN_TRACK_MIN
            || self.pangolin.head_track >= PANGOLIN_TRACK_MIN
        {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                PangolinEvent::Matured {
                    species,
                    witnessed,
                    points,
                } => {
                    if points > 0 {
                        self.score =
                            self.score.saturating_add(points);
                        self.director
                            .award(ScoreSource::Pickup, points);
                        self.spawn_floating_text(
                            f32::from(head.x),
                            f32::from(head.y.saturating_sub(1)),
                            format!("pangolin +{points}"),
                            crate::color::Color::Green,
                        );
                    }
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                species.name()
                            )
                        } else {
                            format!(
                                "A {} grew up somewhere in the cover",
                                species.name()
                            )
                        },
                    );
                },
                PangolinEvent::Meeting { foraging } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 0,
                        detail: u8::try_from(foraging.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "pangolin SCENT MEETING".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        format!(
                            "{foraging} solitary pangolins share the night ground at once"
                        ),
                    );
                },
                PangolinEvent::Guarded {
                    species,
                    foraging,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("pangolin GUARDED +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        format!(
                            "You guarded the curled {} from downwind and it uncurled calmly, +{points} points ({foraging} out, {total} guard(s) this run)",
                            species.name()
                        ),
                    );
                },
                PangolinEvent::Curled { count, scent } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "pangolin CURLED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        if scent {
                            format!(
                                "{count} pangolin(s) scented you upwind and curled into a ball; approach from downwind next time, and guard the curl from two to four cells off"
                            )
                        } else {
                            format!(
                                "{count} pangolin(s) curled into a ball; crowding it pays nothing — guard it from downwind and let it uncurl"
                            )
                        },
                    );
                },
                PangolinEvent::Uncurled { species, guarded } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 5,
                        detail: if guarded { 12 } else { 6 },
                    });
                    if !guarded {
                        self.narrate(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Pangolin,
                            format!(
                                "The {} uncurled and shuffles on",
                                species.name()
                            ),
                        );
                    }
                },
                PangolinEvent::Feeding { species, mound } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 4,
                        detail: species.tongue_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        format!(
                            "A {} tears into a mound (strength {mound}) and feeds with its long sticky tongue",
                            species.name()
                        ),
                    );
                },
                PangolinEvent::MoundDepleted { species } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        format!(
                            "The mound ran thin under the {}'s tongue; it moves on while the colony recovers",
                            species.name()
                        ),
                    );
                },
                PangolinEvent::ScentHit { strength } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        "You crossed a scent-marked pangolin burrow mouth; the dug ground is soft going"
                            .to_string(),
                    );
                },
                PangolinEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Pangolin {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Pangolin,
                        format!(
                            "{count} pangolin(s) sink into burrow torpor; cold and rain are dangerous for them and recovery is long"
                        ),
                    );
                },
                PangolinEvent::Born { .. }
                | PangolinEvent::Weaned { .. } => {},
            }
        }
    }
}
