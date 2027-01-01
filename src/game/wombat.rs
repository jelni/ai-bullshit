//! Wombat Engine: the burrow finally
//! gets a door, and the door is a rump.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the marsupial engines hold
//! together — a kangaroo mob hopping and
//! boxing, a meerkat sentinel over digging
//! foragers — but `wombat` appeared in no
//! engine, and nothing in the game lived
//! the way a wombat lives. Nothing kept a
//! burrow network with several entrances
//! and dived for the nearest one when
//! alarmed, nothing plugged that entrance
//! with a cartilage-armoured rump and
//! waited the danger out, nothing left
//! cube-shaped scat on a marking rock to
//! say *this ground is mine*, and no joey
//! rode in a backward-facing pouch so the
//! digging did not fill it with dirt.
//!
//! The Wombat Engine puts the burrow in:
//!
//! * **The burrow network and the rump
//!   door.** Several entrances share one
//!   warren. Sprint past or crowd the
//!   grazers and every wombat out dives
//!   for its *nearest* entrance — a
//!   surprising dash for so round an
//!   animal — turns around in the tunnel,
//!   and blocks it with its rump for a
//!   long while. Nothing gets past that
//!   door, and crowding pays nothing,
//!   ever. Then, quietly, they re-emerge.
//! * **Cube scat.** Adults periodically
//!   climb a marking post — a rock, a log
//!   — and leave cube-shaped droppings
//!   stacked where everyone can read them.
//!   Marks decay; fresh marks raise the
//!   territory's confidence and gate the
//!   witness payoff: a wombat that does
//!   not believe the ground is its own
//!   does not perform for you.
//! * **Slow nights.** Nocturnal and
//!   crepuscular grazing and root-digging:
//!   diggings soften the ground (easy
//!   going for the head), root patches
//!   thin under digging and recover
//!   rested. The hot day is spent in the
//!   cool burrow; frost brings torpor and
//!   a huddle whose recovery outlasts the
//!   front.
//! * **The backward pouch.** Joeys ride
//!   facing backwards with their mothers,
//!   belly growing while hers drains, and
//!   come out at foot only when grown.
//! * **Witness the marking.** Stay three
//!   to seven cells off, not sprinting,
//!   while three or more are out grazing
//!   and digging and a marking (or a
//!   joey's emergence) completes, and it
//!   pays, scaled by those out, the fresh
//!   marks, the pouch joeys, and a dusk
//!   bonus. One paid witnessing per long
//!   while.
//! * **Visible.** Grazers, diggers,
//!   markers, the dive, the rump door,
//!   burrow entrances, marking posts,
//!   cube scat, root patches, and
//!   diggings paint in terminal, web, and
//!   screenshot; F19 toggles them (F1-F18
//!   are all taken), and the HUD segment
//!   reports the warren by role, its
//!   cohesion, and its confidence.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same dusk always
//! raises the same warren, in terminal,
//! web, screenshot, and replay. No RNG
//! stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most wombats (all stages) alive at once.
pub const WOMBAT_POPULATION_CAP: usize = 24;
/// Most adults on the board at once.
pub const WOMBAT_ADULT_CAP: usize = 12;
/// Ticks a joey rides in the pouch.
pub const WOMBAT_JOEY_TICKS: u32 = 1_200;
/// Ticks a young-at-foot grows to adult.
pub const WOMBAT_JUVENILE_TICKS: u32 = 1_600;
/// Ticks an adult lives before departing.
pub const WOMBAT_ADULT_TICKS: u32 = 6_000;
/// Ticks between slow grazing steps.
pub const WOMBAT_STEP_TICKS: u64 = 6;
/// Ticks one cube-scat marking takes.
pub const WOMBAT_MARK_TICKS: u32 = 40;
/// Witness ticks three-to-seven cells from
/// the centroid that earn the payout.
pub const WOMBAT_WITNESS_TICKS: u32 = 20;
/// Wombats out together that make a
/// gathering.
pub const WOMBAT_GATHERING_MIN: u32 = 5;
/// Ticks between gathering announcements.
pub const WOMBAT_GATHERING_COOLDOWN: u32 = 900;
/// Ticks a rump plugs its entrance.
pub const WOMBAT_BLOCK_TICKS: u32 = 120;
/// Ticks spent inside after the block
/// before quietly re-emerging.
pub const WOMBAT_BURROW_TICKS: u32 = 60;
/// Ticks after an alarm before the next.
pub const WOMBAT_ALARM_COOLDOWN: u32 = 320;
/// Digging strength that rewards the head.
pub const WOMBAT_DIGGING_MIN: u8 = 4;
/// Field strength cap.
pub const WOMBAT_MAX: u8 = 9;
/// Root strength a digger will work.
pub const WOMBAT_ROOT_DIG_MIN: u8 = 4;
/// Root strength that reads as dug out.
pub const WOMBAT_ROOT_THIN: u8 = 2;
/// Most burrow entrances seeded.
pub const WOMBAT_BURROW_CAP: u32 = 6;
/// Most marking posts seeded.
pub const WOMBAT_POST_CAP: u32 = 8;
/// Most root patches seeded.
pub const WOMBAT_ROOT_CAP: u32 = 12;
/// Mark freshness that reads as fresh.
pub const WOMBAT_MARK_FRESH: u8 = 5;
/// Base points a witnessed marking pays.
pub const WOMBAT_MARK_POINTS: u32 = 12;
/// Anti-farm gate: one paid witnessing
/// per long while.
pub const WOMBAT_PAID_COOLDOWN: u32 = 900;
/// Ticks of torpor recovery after frost.
pub const WOMBAT_TORPOR_RECOVERY: u32 = 450;
/// Breeding cycle length.
pub const WOMBAT_BREEDING_TICKS: u64 = 1_800;
/// Belly cap.
pub const WOMBAT_BELLY_MAX: u8 = 9;
/// Territory confidence a witnessed
/// marking needs before it pays.
pub const WOMBAT_CONFIDENCE_MIN: u32 = 200;

/// The five coats of the warren, common
/// to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WombatCoat {
    #[default]
    Common,
    HairyNosed,
    Southern,
    Pale,
    Golden,
}

impl WombatCoat {
    pub const ALL: [Self; 5] = [
        Self::Common,
        Self::HairyNosed,
        Self::Southern,
        Self::Pale,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Common => "common wombat",
            Self::HairyNosed => "hairy-nosed wombat",
            Self::Southern => "southern wombat",
            Self::Pale => "pale wombat",
            Self::Golden => "golden wombat",
        }
    }

    /// Coat colour (r, g, b).
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Common => (140, 120, 100),
            Self::HairyNosed => (165, 140, 110),
            Self::Southern => (110, 95, 85),
            Self::Pale => (210, 190, 160),
            Self::Golden => (228, 185, 95),
        }
    }

    /// Alarm grunt pitch as a MIDI-ish
    /// note: the golden grunts high, the
    /// southern low.
    #[must_use]
    pub const fn grunt_note(self) -> u8 {
        match self {
            Self::Common => 48,
            Self::HairyNosed => 51,
            Self::Southern => 43,
            Self::Pale => 55,
            Self::Golden => 60,
        }
    }

    /// Points one witnessed marking by
    /// this coat earns before scaling.
    #[must_use]
    pub const fn mark_points(self) -> u32 {
        match self {
            Self::Common => 7,
            Self::HairyNosed => 10,
            Self::Southern => 12,
            Self::Pale => 14,
            Self::Golden => 24,
        }
    }

    /// Bonus for witnessing this coat
    /// mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.mark_points() * 2
    }

    /// Rarity roll from a deterministic
    /// hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Pale,
            4..=7 => Self::Southern,
            8..=12 => Self::HairyNosed,
            _ => Self::Common,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WombatStage {
    /// In the backward-facing pouch.
    #[default]
    Joey,
    /// Young at foot, grazing beside mother.
    Juvenile,
    Adult,
}

impl WombatStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Joey => "joey",
            Self::Juvenile => "young-at-foot",
            Self::Adult => "wombat",
        }
    }
}

/// What one wombat is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum WombatBehavior {
    #[default]
    Resting,
    Grazing,
    /// Digging roots, softening ground.
    Digging,
    /// On a marking post, stacking cubes.
    Marking,
    /// Dashing for the nearest entrance.
    Diving,
    /// Rump plugged into the entrance.
    RumpBlocking,
    /// Inside the cool burrow.
    InBurrow,
    /// Frost torpor, huddled down.
    Torpor,
    /// In the pouch.
    Pouch,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wombat {
    pub pos: Point,
    pub coat: WombatCoat,
    pub stage: WombatStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male:
    /// the females carry the pouch joeys.
    pub male: bool,
    /// Territory rank, higher leads: joeys
    /// inherit their mother's.
    pub rank: u8,
    pub behavior: WombatBehavior,
    /// Belly load: grazing and digging fill
    /// it, the pouch and marking drain it.
    pub belly: u8,
    /// Entrance this wombat is diving for.
    pub target: Point,
    /// Ticks left plugging the entrance.
    pub block_ticks: u32,
    /// Ticks left inside after the block.
    pub burrow_ticks: u32,
    /// Ticks until this adult next marks.
    pub mark_timer: u32,
    /// Ticks left in a marking in progress.
    pub mark_ticks_left: u32,
    /// Lifetime dives to an entrance.
    pub dive_total: u32,
    /// Lifetime cube-scat markings left.
    pub mark_total: u32,
}

impl Default for Wombat {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: WombatCoat::default(),
            stage: WombatStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: WombatBehavior::default(),
            belly: 5,
            target: Point::default(),
            block_ticks: 0,
            burrow_ticks: 0,
            mark_timer: 240,
            mark_ticks_left: 0,
            dive_total: 0,
            mark_total: 0,
        }
    }
}

/// Landscape snapshots one wombat tick
/// reads.
#[derive(Clone, Copy)]
pub struct WombatFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl WombatFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Burrow-ground strength of one cell.
///
/// Dry, firm, moderately vegetated ground
/// is home: tunnels hold, roots grow,
/// marking rocks stand. Standing water
/// floods a burrow and flame is nothing
/// to a wombat.
#[must_use]
pub fn wombat_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 || depth >= 1 {
        return 0;
    }
    let score = 6 + i32::from(density) / 2 - i32::from(moisture) / 2;
    u8::try_from(score.clamp(0, i32::from(WOMBAT_MAX)))
        .unwrap_or(WOMBAT_MAX)
}

/// How readily the warren is out,
/// permille.
///
/// Wombats are nocturnal first and
/// crepuscular second: the night and the
/// two twilights bring them out to graze
/// and dig, and the hot day is spent in
/// the cool burrow. Frost shuts the
/// warren down outright; heatwave keeps
/// a middling share and the burrow
/// retreat (see the tick) does the rest.
#[must_use]
pub const fn wombat_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Clear => 1_000,
        Front::Bloom => 950,
        Front::LeafFall => 900,
        Front::Fog => 850,
        Front::Rain => 700,
        Front::Heatwave => 550,
        Front::Gale => 450,
        Front::Storm => 300,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Night => 1_000,
        SunPhase::Dawn | SunPhase::Dusk => 950,
        SunPhase::Day => 250,
    };
    front_share * phase_share / 1_000
}

/// Whether the head provokes the dive.
///
/// Sprinting past within five cells or
/// creeping within two reads as a
/// predator: everyone dives for the
/// nearest entrance and plugs it. A quiet
/// player three to seven cells from the
/// centroid, not sprinting, is tolerated
/// and can witness the marking.
#[must_use]
pub const fn wombat_alarm(dist: u32, sprinting: bool) -> bool {
    (sprinting && dist <= 5) || dist <= 2
}

/// Something the wombat engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WombatEvent {
    /// A joey was born into a pouch.
    Born { coat: WombatCoat },
    /// A young-at-foot matured.
    Matured {
        coat: WombatCoat,
        witnessed: bool,
        points: u32,
    },
    /// A joey came out of the pouch at
    /// foot, witnessed or not.
    Emerged {
        coat: WombatCoat,
        witnessed: bool,
        points: u32,
    },
    /// The warren out together, cohesive.
    Gathering { out_count: u32, cohesion: u32 },
    /// An adult climbed a marking post.
    MarkingStarted { coat: WombatCoat },
    /// A witnessed marking paid.
    MarkingWitnessed {
        coat: WombatCoat,
        out_count: u32,
        fresh_marks: u32,
        points: u32,
        total: u32,
    },
    /// A marking finished, unwitnessed or
    /// unpaid: fresh cubes on the post.
    Marked { coat: WombatCoat, fresh_marks: u32 },
    /// The alarm: everyone dives.
    Alarm { count: u32 },
    /// Rumps plugged into entrances.
    RumpBlocked { count: u32 },
    /// Wombats quietly re-emerged.
    Reemerged { count: u32 },
    /// A root patch dug out under digging.
    RootThinned { coat: WombatCoat },
    /// Heat sent the warren underground.
    BurrowRetreat { count: u32 },
    /// Frost torpor took the warren.
    Torpor { count: u32 },
    /// The head crossed soft diggings.
    DiggingHit { strength: u8 },
}

/// The warren's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gathering/retreat/torpor latches, like neighbouring engines"
)]
#[serde(default)]
pub struct WombatEngine {
    /// Wombat marks visible (F19 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Burrow-ground strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Burrow entrance strength per cell.
    pub burrows: Vec<u8>,
    /// Marking post (rock/log) per cell.
    pub posts: Vec<u8>,
    /// Cube-scat freshness per cell:
    /// stacked by marking, decaying away.
    pub marks: Vec<u8>,
    /// Root patch strength per cell: dug
    /// down by diggers, recovering rested.
    pub roots: Vec<u8>,
    /// Diggings (softened ground) per
    /// cell, fading only very slowly.
    pub diggings: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Wombat>,
    /// Whether the founding warren seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub joeys: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Wombats currently out of the burrow.
    pub out_count: u32,
    pub grazing_count: u32,
    pub digging_count: u32,
    pub marking_count: u32,
    pub diving_count: u32,
    pub blocking_count: u32,
    pub burrow_count: u32,
    /// Joeys currently riding in a pouch.
    pub pouch_count: u32,
    /// Wombats diving or rump-blocking.
    pub alarmed_count: u32,
    /// Warren cohesion permille: share of
    /// the grown warren within seven cells
    /// of the centroid.
    pub cohesion: u32,
    /// Territory confidence permille, from
    /// fresh cube-scat marks and those out.
    pub confidence: u32,
    /// Warren centroid as of the last tick.
    pub centroid: Point,
    /// Rank of the leading adult.
    pub leader_rank: u8,
    /// Mean belly of adults.
    pub mean_belly: u32,
    /// Witness ticks kept toward a payoff.
    pub witness_ticks: u32,
    /// Ticks of torpor recovery left.
    pub torpor_recovery: u32,
    /// Whether a marking/emergence is
    /// being witnessed beside the head.
    pub watching: bool,
    /// Whether heat has sent the warren
    /// underground this tick.
    pub heat_retreat: bool,
    /// Diggings strength under the head.
    pub head_digging: u8,
    /// Fresh-mark cells as of last tick.
    pub fresh_marks: u32,
    pub burrow_cells: u32,
    pub post_cells: u32,
    pub root_cells: u32,
    pub habitat_cells: u32,
    pub digging_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub emergences: u32,
    pub witnessed_emergences: u32,
    pub gatherings: u32,
    pub markings: u32,
    pub witnessed_markings: u32,
    pub mark_points: u32,
    pub alarms: u32,
    pub dives: u32,
    pub rump_blocks: u32,
    pub reemergences: u32,
    pub grazes: u32,
    pub digs: u32,
    pub root_thinnings: u32,
    pub digging_ticks: u32,
    pub pouch_ticks: u32,
    pub burrow_retreats: u32,
    pub torpors: u32,
    pub digging_head_ticks: u32,
    pub peak_marking: u32,
    pub peak_grazing: u32,
    pub peak_digging: u32,
    pub peak_alarmed: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub peak_confidence: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid witnessing
    /// per long while.
    paid_gate: u32,
    was_retreat: bool,
    was_torpor: bool,
    was_on_diggings: bool,
}

impl Default for WombatEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            burrows: Vec::new(),
            posts: Vec::new(),
            marks: Vec::new(),
            roots: Vec::new(),
            diggings: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Dusk,
            activity: 0,
            joeys: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            grazing_count: 0,
            digging_count: 0,
            marking_count: 0,
            diving_count: 0,
            blocking_count: 0,
            burrow_count: 0,
            pouch_count: 0,
            alarmed_count: 0,
            cohesion: 0,
            confidence: 0,
            centroid: Point::default(),
            leader_rank: 0,
            mean_belly: 0,
            witness_ticks: 0,
            torpor_recovery: 0,
            watching: false,
            heat_retreat: false,
            head_digging: 0,
            fresh_marks: 0,
            burrow_cells: 0,
            post_cells: 0,
            root_cells: 0,
            habitat_cells: 0,
            digging_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            emergences: 0,
            witnessed_emergences: 0,
            gatherings: 0,
            markings: 0,
            witnessed_markings: 0,
            mark_points: 0,
            alarms: 0,
            dives: 0,
            rump_blocks: 0,
            reemergences: 0,
            grazes: 0,
            digs: 0,
            root_thinnings: 0,
            digging_ticks: 0,
            pouch_ticks: 0,
            burrow_retreats: 0,
            torpors: 0,
            digging_head_ticks: 0,
            peak_marking: 0,
            peak_grazing: 0,
            peak_digging: 0,
            peak_alarmed: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            peak_confidence: 0,
            toggles: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            paid_gate: 0,
            was_retreat: false,
            was_torpor: false,
            was_on_diggings: false,
        }
    }
}

/// Deterministic cell hash: same dusk,
/// same warren.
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

impl WombatEngine {
    /// Modes where the floor is a shared
    /// arena (same set as the other
    /// landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay
    /// kept, fields re-sized and the
    /// founding warren re-seeded on the
    /// next tick's real ground.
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
        self.burrows = vec![0; cells];
        self.posts = vec![0; cells];
        self.marks = vec![0; cells];
        self.roots = vec![0; cells];
        self.diggings = vec![0; cells];
    }

    /// Whether the fields are sized yet.
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.habitat.is_empty() && self.width > 0
    }

    fn field_at(&self, field: &[u8], point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| field.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn habitat_at(&self, point: Point) -> u8 {
        self.field_at(&self.habitat, point)
    }

    #[must_use]
    pub fn burrow_at(&self, point: Point) -> u8 {
        self.field_at(&self.burrows, point)
    }

    #[must_use]
    pub fn post_at(&self, point: Point) -> u8 {
        self.field_at(&self.posts, point)
    }

    #[must_use]
    pub fn mark_at(&self, point: Point) -> u8 {
        self.field_at(&self.marks, point)
    }

    #[must_use]
    pub fn root_at(&self, point: Point) -> u8 {
        self.field_at(&self.roots, point)
    }

    #[must_use]
    pub fn digging_at(&self, point: Point) -> u8 {
        self.field_at(&self.diggings, point)
    }

    /// Whether the mark at a cell reads
    /// through flora (adults, markers, and
    /// any dive/rump flash).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == WombatStage::Adult
                || s.behavior == WombatBehavior::Marking
                || s.behavior == WombatBehavior::Diving
                || s.behavior == WombatBehavior::RumpBlocking
        })
    }

    /// The individual at a cell, adults
    /// first. A joey in the pouch rides at
    /// its mother's cell and is not shown
    /// separately; a wombat inside the
    /// burrow is not shown either — its
    /// entrance is.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Wombat> {
        self.population
            .iter()
            .filter(|s| {
                s.pos == point
                    && s.behavior != WombatBehavior::Pouch
                    && s.behavior != WombatBehavior::InBurrow
                    && s.behavior != WombatBehavior::Torpor
            })
            .max_by_key(|s| match s.stage {
                WombatStage::Adult => 2,
                WombatStage::Juvenile => 1,
                WombatStage::Joey => 0,
            })
            .copied()
    }

    /// Stage an individual directly.
    pub fn add(
        &mut self,
        pos: Point,
        coat: WombatCoat,
        stage: WombatStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and territory rank. Higher ranks
    /// mark sooner.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: WombatCoat,
        stage: WombatStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < WOMBAT_POPULATION_CAP {
            self.population.push(Wombat {
                pos,
                coat,
                stage,
                male,
                rank,
                target: pos,
                mark_timer: 90
                    + u32::from(9u8.saturating_sub(rank)) * 45,
                ..Wombat::default()
            });
        }
        self.generated = true;
    }

    fn stage_field(
        &mut self,
        which: u8,
        pos: Point,
        strength: u8,
    ) {
        let Some(idx) = self.index(pos) else {
            return;
        };
        let field = match which {
            0 => &mut self.burrows,
            1 => &mut self.posts,
            2 => &mut self.roots,
            _ => &mut self.marks,
        };
        if let Some(cell) = field.get_mut(idx) {
            *cell = strength.min(WOMBAT_MAX);
        }
        self.generated = true;
    }

    /// Stage a burrow entrance directly.
    pub fn add_burrow(&mut self, pos: Point, strength: u8) {
        self.stage_field(0, pos, strength);
    }

    /// Stage a marking post directly.
    pub fn add_post(&mut self, pos: Point, strength: u8) {
        self.stage_field(1, pos, strength);
    }

    /// Stage a root patch directly.
    pub fn add_root(&mut self, pos: Point, strength: u8) {
        self.stage_field(2, pos, strength);
    }

    /// Stage cube-scat freshness directly.
    pub fn add_mark(&mut self, pos: Point, strength: u8) {
        self.stage_field(3, pos, strength);
    }

    /// Whether it is breeding season.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / WOMBAT_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &WombatFields<'_>, idx: usize) -> u8 {
        wombat_habitat_strength(
            WombatFields::get(fields.depth, idx),
            WombatFields::get(fields.moisture, idx),
            WombatFields::get(fields.density, idx),
            WombatFields::get(fields.flame, idx),
        )
    }

    fn leader(&self) -> Option<Wombat> {
        self.population
            .iter()
            .filter(|s| s.stage == WombatStage::Adult)
            .max_by_key(|s| s.rank)
            .copied()
    }

    /// Recompute centroid, cohesion, and
    /// the leader's rank from the grown
    /// warren.
    fn refresh_metrics(&mut self) {
        let grown: Vec<&Wombat> = self
            .population
            .iter()
            .filter(|s| s.stage != WombatStage::Joey)
            .collect();
        if grown.is_empty() {
            self.leader_rank = 0;
            self.cohesion = 0;
            return;
        }
        let n = u32::try_from(grown.len()).unwrap_or(1).max(1);
        let sum_x: u32 =
            grown.iter().map(|s| u32::from(s.pos.x)).sum();
        let sum_y: u32 =
            grown.iter().map(|s| u32::from(s.pos.y)).sum();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "board coords fit u16"
        )]
        {
            self.centroid = Point {
                x: (sum_x / n) as u16,
                y: (sum_y / n) as u16,
            };
        }
        let near = grown
            .iter()
            .filter(|s| manhattan(s.pos, self.centroid) <= 7)
            .count();
        self.cohesion =
            u32::try_from(near).unwrap_or(0) * 1_000 / n;
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
    }

    /// Seed the burrow network, marking
    /// posts, and root patches spaced over
    /// the best dry ground, then the
    /// founding warren around the home
    /// entrance, joeys in pouches, so the
    /// warren is visible from the first
    /// minute.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &WombatFields<'_>) {
        self.generated = true;
        let mut ranked: Vec<(u8, usize)> = (0..self.cells())
            .filter(|&idx| self.interior(self.point_of(idx)))
            .map(|idx| (Self::habitat_of(fields, idx), idx))
            .filter(|&(habitat, _)| habitat >= 4)
            .collect();
        if ranked.is_empty() {
            ranked = (0..self.cells())
                .filter(|&idx| self.interior(self.point_of(idx)))
                .map(|idx| {
                    (
                        9u8.saturating_sub(WombatFields::get(
                            fields.moisture,
                            idx,
                        )),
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
                cell_hash(self.seed, point.x, point.y, 0x0B60),
            )
        });
        let home_idx = ranked
            .iter()
            .find(|&&(_, idx)| {
                let point = self.point_of(idx);
                point.x >= 3
                    && point.y >= 3
                    && point.x + 3 < self.width
                    && point.y + 3 < self.height
            })
            .or_else(|| ranked.first())
            .map(|&(_, idx)| idx);
        let Some(home_idx) = home_idx else {
            return;
        };
        let home = self.point_of(home_idx);
        // The home entrance first, then the
        // rest of the network spaced out.
        let mut burrow_points = vec![home];
        self.add_burrow(home, 9);
        for &(_, idx) in &ranked {
            if burrow_points.len()
                >= usize::try_from(WOMBAT_BURROW_CAP).unwrap_or(6)
            {
                break;
            }
            let point = self.point_of(idx);
            if burrow_points
                .iter()
                .any(|&m| manhattan(m, point) < 5)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0B61);
            self.add_burrow(
                point,
                6 + u8::try_from(roll % 4).unwrap_or(0),
            );
            burrow_points.push(point);
        }
        let mut post_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if post_points.len()
                >= usize::try_from(WOMBAT_POST_CAP).unwrap_or(8)
            {
                break;
            }
            let point = self.point_of(idx);
            if burrow_points.contains(&point)
                || post_points
                    .iter()
                    .any(|&m| manhattan(m, point) < 4)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0B62);
            self.add_post(
                point,
                6 + u8::try_from(roll % 4).unwrap_or(0),
            );
            post_points.push(point);
        }
        let mut root_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if root_points.len()
                >= usize::try_from(WOMBAT_ROOT_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if root_points
                .iter()
                .any(|&m| manhattan(m, point) < 3)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0B63);
            self.add_root(
                point,
                6 + u8::try_from(roll % 4).unwrap_or(0),
            );
            root_points.push(point);
        }
        let offsets: [(i32, i32); 11] = [
            (0, 0),
            (1, 0),
            (-1, 1),
            (2, 1),
            (-2, -1),
            (1, -2),
            (-1, -2),
            (0, 2),
            (2, -1),
            (-2, 2),
            (3, 0),
        ];
        let stages = [
            WombatStage::Adult,
            WombatStage::Adult,
            WombatStage::Adult,
            WombatStage::Adult,
            WombatStage::Adult,
            WombatStage::Adult,
            WombatStage::Juvenile,
            WombatStage::Juvenile,
            WombatStage::Joey,
            WombatStage::Joey,
            WombatStage::Joey,
        ];
        for (i, stage) in stages.iter().enumerate() {
            let (dx, dy) = offsets[i];
            let (Ok(nx), Ok(ny)) = (
                u16::try_from(i32::from(home.x) + dx),
                u16::try_from(i32::from(home.y) + dy),
            ) else {
                continue;
            };
            let point = Point { x: nx, y: ny };
            if !self.interior(point) {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0B64);
            let age = u32::try_from(roll % 160).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Wombat {
                pos: point,
                coat: WombatCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                target: home,
                belly: 4 + u8::try_from(roll % 5).unwrap_or(0),
                behavior: if *stage == WombatStage::Joey {
                    WombatBehavior::Pouch
                } else {
                    WombatBehavior::Grazing
                },
                mark_timer: 90 + u32::try_from(i.min(9)).unwrap_or(9) * 45,
                ..Wombat::default()
            });
        }
        self.refresh_metrics();
    }
}

impl WombatEngine {
    /// Whether this wombat is out right
    /// now: above ground, unalarmed, and
    /// the hour is kind.
    fn is_out(&self, wombat: &Wombat) -> bool {
        wombat.stage != WombatStage::Joey
            && self.activity >= 300
            && matches!(
                wombat.behavior,
                WombatBehavior::Grazing
                    | WombatBehavior::Digging
                    | WombatBehavior::Marking
                    | WombatBehavior::Resting
            )
    }

    /// Best root strength within digging
    /// range (one cell).
    fn root_near(&self, pos: Point) -> Option<(Point, u8)> {
        let mut best: Option<(Point, u8)> = None;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let (Ok(nx), Ok(ny)) = (
                    u16::try_from(i32::from(pos.x) + dx),
                    u16::try_from(i32::from(pos.y) + dy),
                ) else {
                    continue;
                };
                let point = Point { x: nx, y: ny };
                let strength = self.root_at(point);
                if strength >= WOMBAT_ROOT_DIG_MIN
                    && best.is_none_or(|(_, s)| strength > s)
                {
                    best = Some((point, strength));
                }
            }
        }
        best
    }

    /// Nearest strong cell of a field.
    fn nearest_field(
        &self,
        field: &[u8],
        from: Point,
        min: u8,
    ) -> Option<Point> {
        let mut best: Option<(u32, Point)> = None;
        for (idx, &strength) in field.iter().enumerate() {
            if strength < min {
                continue;
            }
            let point = self.point_of(idx);
            let dist = manhattan(point, from);
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// One slow step toward a target.
    fn step_toward(&self, from: Point, to: Point) -> Point {
        if from == to {
            return from;
        }
        let dx = i32::from(to.x) - i32::from(from.x);
        let dy = i32::from(to.y) - i32::from(from.y);
        let (sx, sy) = if dx.abs() >= dy.abs() && dx != 0 {
            (dx.signum(), 0)
        } else {
            (0, dy.signum())
        };
        let (Ok(nx), Ok(ny)) = (
            u16::try_from(i32::from(from.x) + sx),
            u16::try_from(i32::from(from.y) + sy),
        ) else {
            return from;
        };
        let next = Point { x: nx, y: ny };
        if self.interior(next) { next } else { from }
    }

    /// Territory confidence from fresh
    /// marks and those out: cubes on the
    /// posts say the ground is owned.
    fn refresh_confidence(&mut self) {
        self.fresh_marks = u32::try_from(
            self.marks
                .iter()
                .filter(|&&c| c >= WOMBAT_MARK_FRESH)
                .count(),
        )
        .unwrap_or(0);
        self.confidence = (self.fresh_marks * 160
            + self.out_count * 30)
            .min(1_000);
    }

    /// One wombat tick: refresh the
    /// ground, age every stage, graze /
    /// dig / mark / dive / rump-block as a
    /// warren, decay the marks.
    /// Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: ground, lifecycle, burrow, marking, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &WombatFields<'_>,
    ) -> Vec<WombatEvent> {
        let mut events = Vec::new();
        if self.cells() == 0 {
            return events;
        }
        if self.habitat.len() != self.cells() {
            let cells = self.cells();
            self.habitat = vec![0; cells];
            self.burrows = vec![0; cells];
            self.posts = vec![0; cells];
            self.marks = vec![0; cells];
            self.roots = vec![0; cells];
            self.diggings = vec![0; cells];
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = wombat_activity_permille(phase, front);
        self.heat_retreat =
            front == Front::Heatwave && phase == SunPhase::Day;
        for idx in 0..self.cells() {
            self.habitat[idx] = Self::habitat_of(fields, idx);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        self.gathering_cooldown =
            self.gathering_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.paid_gate = self.paid_gate.saturating_sub(1);
        self.torpor_recovery =
            self.torpor_recovery.saturating_sub(1);

        // Witness candidate from last tick's
        // counts: three to seven cells off,
        // not sprinting, three-plus out
        // grazing/digging. Fresh marks gate
        // the payoff itself, below.
        let head_dist = manhattan(head, self.centroid);
        let grazing_digging =
            self.grazing_count + self.digging_count;
        self.watching = (3..=7).contains(&head_dist)
            && !sprinting
            && self.out_count >= 3
            && grazing_digging >= 3
            && self.alarmed_count == 0;
        if self.watching {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
        } else if head_dist <= 2 || sprinting {
            self.witness_ticks = 0;
        }

        // Lifecycle: age, emerge, mature,
        // depart, take a joey.
        let mut matured_now: Vec<WombatCoat> = Vec::new();
        let mut emerged_now: Vec<WombatCoat> = Vec::new();
        for wombat in &mut self.population {
            wombat.age = wombat.age.saturating_add(1);
            match wombat.stage {
                WombatStage::Joey
                    if wombat.age >= WOMBAT_JOEY_TICKS =>
                {
                    wombat.stage = WombatStage::Juvenile;
                    wombat.age = 0;
                    wombat.behavior = WombatBehavior::Grazing;
                    emerged_now.push(wombat.coat);
                },
                WombatStage::Juvenile
                    if wombat.age >= WOMBAT_JUVENILE_TICKS =>
                {
                    wombat.stage = WombatStage::Adult;
                    wombat.age = 0;
                    matured_now.push(wombat.coat);
                },
                _ => {},
            }
        }
        self.population.retain(|s| {
            !(s.stage == WombatStage::Adult
                && s.age >= WOMBAT_ADULT_TICKS)
        });
        let adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == WombatStage::Adult)
            .count();
        if adults_now > WOMBAT_ADULT_CAP {
            let mut order: Vec<usize> = self
                .population
                .iter()
                .enumerate()
                .filter(|(_, s)| s.stage == WombatStage::Adult)
                .map(|(i, _)| i)
                .collect();
            order.sort_by_key(|&i| self.population[i].rank);
            let excess = adults_now - WOMBAT_ADULT_CAP;
            let mut drop: Vec<usize> =
                order.into_iter().take(excess).collect();
            drop.sort_unstable_by(|a, b| b.cmp(a));
            for i in drop {
                self.population.remove(i);
            }
        }
        self.refresh_metrics();
        self.refresh_confidence();
        for coat in emerged_now {
            self.emergences = self.emergences.saturating_add(1);
            // A witnessed emergence pays only
            // on ground the cubes already
            // claim, and only through the gate.
            let witnessed = self.watching
                && self.witness_ticks >= 10
                && self.fresh_marks >= 1
                && self.paid_gate == 0;
            let points = if witnessed {
                let pts = 8
                    + coat.mark_points() / 2
                    + self.fresh_marks * 2
                    + self.pouch_count * 2;
                self.witnessed_emergences =
                    self.witnessed_emergences.saturating_add(1);
                self.mark_points =
                    self.mark_points.saturating_add(pts);
                self.paid_gate = WOMBAT_PAID_COOLDOWN;
                pts
            } else {
                0
            };
            events.push(WombatEvent::Emerged {
                coat,
                witnessed,
                points,
            });
        }
        for coat in matured_now {
            self.matured = self.matured.saturating_add(1);
            let witnessed = manhattan(head, self.centroid) <= 8;
            let points = if witnessed {
                self.witnessed = self.witnessed.saturating_add(1);
                coat.mature_points()
            } else {
                0
            };
            events.push(WombatEvent::Matured {
                coat,
                witnessed,
                points,
            });
        }
        // A female takes a joey in season.
        let females = self
            .population
            .iter()
            .filter(|s| s.stage == WombatStage::Adult && !s.male)
            .count();
        let joeys_now = self
            .population
            .iter()
            .filter(|s| s.stage == WombatStage::Joey)
            .count();
        if self.breeding_season()
            && self.ticks.is_multiple_of(600)
            && self.population.len() < WOMBAT_POPULATION_CAP
            && joeys_now < females
            && self.activity >= 300
            && let Some(mother) = self
                .population
                .iter()
                .filter(|s| {
                    s.stage == WombatStage::Adult && !s.male
                })
                .max_by_key(|s| s.rank)
                .copied()
        {
            let roll = cell_hash(
                self.seed,
                mother.pos.x,
                mother.pos.y,
                self.ticks,
            );
            self.population.push(Wombat {
                pos: mother.pos,
                coat: mother.coat,
                stage: WombatStage::Joey,
                rank: mother.rank,
                belly: 4,
                male: roll.is_multiple_of(2),
                behavior: WombatBehavior::Pouch,
                ..Wombat::default()
            });
            self.births = self.births.saturating_add(1);
            events.push(WombatEvent::Born { coat: mother.coat });
        }

        // Frost torpor and heat retreat: the
        // warren goes down and stays down.
        let torpor = self.activity == 0 && front == Front::Frost;
        if torpor && !self.was_torpor {
            let count =
                u32::try_from(self.population.len()).unwrap_or(0);
            if count > 0 {
                self.torpors = self.torpors.saturating_add(1);
                self.torpor_recovery = WOMBAT_TORPOR_RECOVERY;
                events.push(WombatEvent::Torpor { count });
            }
        }
        self.was_torpor = torpor;
        if self.heat_retreat && !self.was_retreat {
            let count = u32::try_from(
                self.population
                    .iter()
                    .filter(|s| s.stage != WombatStage::Joey)
                    .count(),
            )
            .unwrap_or(0);
            if count > 0 {
                self.burrow_retreats =
                    self.burrow_retreats.saturating_add(1);
                events.push(WombatEvent::BurrowRetreat { count });
            }
        }
        self.was_retreat = self.heat_retreat;

        // The alarm: the nearest out wombat
        // decides whether everyone dives.
        let nearest_out = self
            .population
            .iter()
            .filter(|s| self.is_out(s))
            .map(|s| manhattan(s.pos, head))
            .min();
        if self.alarm_cooldown == 0
            && let Some(dist) = nearest_out
            && wombat_alarm(dist, sprinting)
        {
            let burrows = self.burrows.clone();
            let mut count = 0u32;
            for i in 0..self.population.len() {
                let s = self.population[i];
                if s.stage != WombatStage::Joey
                    && s.behavior != WombatBehavior::InBurrow
                    && s.behavior != WombatBehavior::Torpor
                    && s.behavior != WombatBehavior::RumpBlocking
                    && s.behavior != WombatBehavior::Diving
                {
                    count += 1;
                    let target = self
                        .nearest_field(&burrows, s.pos, 4)
                        .unwrap_or(s.pos);
                    let wombat = &mut self.population[i];
                    wombat.target = target;
                    wombat.behavior = WombatBehavior::Diving;
                    wombat.mark_ticks_left = 0;
                    wombat.dive_total =
                        wombat.dive_total.saturating_add(1);
                }
            }
            if count > 0 {
                self.alarms = self.alarms.saturating_add(1);
                self.dives = self.dives.saturating_add(count);
                self.alarm_cooldown = WOMBAT_ALARM_COOLDOWN;
                self.witness_ticks = 0;
                self.watching = false;
                events.push(WombatEvent::Alarm { count });
            }
        }

        let warren_out = self.activity >= 300
            && !self.heat_retreat
            && self.torpor_recovery == 0;
        let stepping = self.ticks.is_multiple_of(WOMBAT_STEP_TICKS);
        let dive_stepping = self.ticks.is_multiple_of(2);
        let centroid = self.centroid;
        let burrows = self.burrows.clone();
        let posts = self.posts.clone();
        let roots = self.roots.clone();
        let mothers: Vec<Point> = self
            .population
            .iter()
            .filter(|s| s.stage == WombatStage::Adult && !s.male)
            .map(|s| s.pos)
            .collect();
        let mut root_crops: Vec<Point> = Vec::new();
        let mut thinned: Vec<WombatCoat> = Vec::new();
        let mut blocked_now = 0u32;
        let mut reemerged_now = 0u32;
        let mut markings_done: Vec<(WombatCoat, Point)> = Vec::new();
        for i in 0..self.population.len() {
            let s = self.population[i];
            // Alarm states run first: dive,
            // plug the door, wait inside,
            // re-emerge.
            if s.behavior == WombatBehavior::Diving {
                if s.pos == s.target {
                    let wombat = &mut self.population[i];
                    wombat.behavior = WombatBehavior::RumpBlocking;
                    wombat.block_ticks = WOMBAT_BLOCK_TICKS;
                    self.rump_blocks =
                        self.rump_blocks.saturating_add(1);
                    blocked_now += 1;
                } else if dive_stepping {
                    let next = self.step_toward(s.pos, s.target);
                    self.population[i].pos = next;
                    if next == s.target {
                        let wombat = &mut self.population[i];
                        wombat.behavior =
                            WombatBehavior::RumpBlocking;
                        wombat.block_ticks = WOMBAT_BLOCK_TICKS;
                        self.rump_blocks =
                            self.rump_blocks.saturating_add(1);
                        blocked_now += 1;
                    }
                }
                continue;
            }
            if s.behavior == WombatBehavior::RumpBlocking {
                let wombat = &mut self.population[i];
                wombat.block_ticks =
                    wombat.block_ticks.saturating_sub(1);
                if wombat.block_ticks == 0 {
                    wombat.behavior = WombatBehavior::InBurrow;
                    wombat.burrow_ticks = WOMBAT_BURROW_TICKS;
                }
                continue;
            }
            if s.behavior == WombatBehavior::InBurrow
                && s.burrow_ticks > 0
            {
                let wombat = &mut self.population[i];
                wombat.burrow_ticks -= 1;
                if wombat.burrow_ticks == 0 && warren_out {
                    wombat.behavior = WombatBehavior::Grazing;
                    self.reemergences =
                        self.reemergences.saturating_add(1);
                    reemerged_now += 1;
                }
                continue;
            }
            // Joeys ride backwards: pouch cell
            // is the nearest mother's cell,
            // belly growing on hers.
            if s.stage == WombatStage::Joey {
                self.pouch_ticks =
                    self.pouch_ticks.saturating_add(1);
                let wombat = &mut self.population[i];
                wombat.behavior = WombatBehavior::Pouch;
                if let Some(&mother) = mothers
                    .iter()
                    .min_by_key(|&&m| manhattan(m, s.pos))
                {
                    wombat.pos = mother;
                }
                if self.ticks.is_multiple_of(90)
                    && wombat.belly < WOMBAT_BELLY_MAX
                {
                    wombat.belly += 1;
                }
                continue;
            }
            if !warren_out {
                // Heat, frost, or the hot day:
                // down the burrow, torpor in
                // frost, cool rest otherwise.
                if torpor || self.torpor_recovery > 0 {
                    self.population[i].behavior =
                        WombatBehavior::Torpor;
                    continue;
                }
                if let Some(entrance) =
                    self.nearest_field(&burrows, s.pos, 4)
                {
                    if s.pos == entrance {
                        self.population[i].behavior =
                            WombatBehavior::InBurrow;
                    } else {
                        self.population[i].behavior =
                            WombatBehavior::Resting;
                        if stepping {
                            let next =
                                self.step_toward(s.pos, entrance);
                            self.population[i].pos = next;
                        }
                    }
                } else {
                    self.population[i].behavior =
                        WombatBehavior::Resting;
                }
                continue;
            }
            // Marking in progress: stand on
            // the post and stack the cubes.
            if s.mark_ticks_left > 0 {
                self.population[i].behavior =
                    WombatBehavior::Marking;
                let wombat = &mut self.population[i];
                wombat.mark_ticks_left -= 1;
                if wombat.mark_ticks_left == 0 {
                    markings_done.push((s.coat, s.pos));
                }
                continue;
            }
            // Marking due: walk to the nearest
            // post by the warren and climb it.
            if s.stage == WombatStage::Adult {
                if s.mark_timer > 0 {
                    self.population[i].mark_timer -= 1;
                } else if let Some(post) = self
                    .nearest_field(&posts, s.pos, 4)
                    .filter(|&p| manhattan(p, centroid) <= 10)
                {
                    if manhattan(s.pos, post) <= 1 {
                        let wombat = &mut self.population[i];
                        wombat.pos = post;
                        wombat.behavior = WombatBehavior::Marking;
                        wombat.mark_ticks_left = WOMBAT_MARK_TICKS;
                        events.push(WombatEvent::MarkingStarted {
                            coat: s.coat,
                        });
                    } else {
                        self.population[i].behavior =
                            WombatBehavior::Grazing;
                        if stepping {
                            let next =
                                self.step_toward(s.pos, post);
                            self.population[i].pos = next;
                        }
                    }
                    continue;
                } else {
                    self.population[i].mark_timer = 300;
                }
            }
            // Digging or grazing, in slow
            // turns by rank: roots thin and
            // ground softens under the digger.
            let digging_turn = s.stage == WombatStage::Adult
                && (self.ticks / 360 + u64::from(s.rank))
                    .is_multiple_of(2);
            let anchored = manhattan(s.pos, centroid) <= 8;
            if digging_turn
                && anchored
                && let Some((root, _)) = self.root_near(s.pos)
            {
                self.population[i].behavior =
                    WombatBehavior::Digging;
                self.digging_ticks =
                    self.digging_ticks.saturating_add(1);
                if self.ticks.is_multiple_of(12) {
                    root_crops.push(root);
                    self.digs = self.digs.saturating_add(1);
                    if let Some(idx) = self.index(s.pos)
                        && let Some(cell) =
                            self.diggings.get_mut(idx)
                    {
                        *cell = (*cell).max(6);
                    }
                    let wombat = &mut self.population[i];
                    if wombat.belly < WOMBAT_BELLY_MAX
                        && self.ticks.is_multiple_of(24)
                    {
                        wombat.belly += 1;
                    }
                }
                continue;
            }
            self.population[i].behavior = WombatBehavior::Grazing;
            if self.ticks.is_multiple_of(12) {
                self.grazes = self.grazes.saturating_add(1);
                let good_ground = self.habitat_at(s.pos) >= 4;
                let wombat = &mut self.population[i];
                if wombat.belly < WOMBAT_BELLY_MAX
                    && self.ticks.is_multiple_of(30)
                    && good_ground
                {
                    wombat.belly += 1;
                }
            }
            if stepping {
                // Slow drift: toward roots when
                // digging calls, back toward the
                // centroid when straying. The
                // warren grazes as a warren.
                let target = if !anchored {
                    centroid
                } else if digging_turn {
                    self.nearest_field(
                        &roots,
                        s.pos,
                        WOMBAT_ROOT_DIG_MIN,
                    )
                    .filter(|&r| manhattan(r, centroid) <= 8)
                    .unwrap_or(centroid)
                } else {
                    centroid
                };
                if manhattan(s.pos, target) > 2 {
                    let next = self.step_toward(s.pos, target);
                    self.population[i].pos = next;
                }
            }
        }
        if blocked_now > 0 {
            events.push(WombatEvent::RumpBlocked {
                count: blocked_now,
            });
        }
        if reemerged_now > 0 {
            events.push(WombatEvent::Reemerged {
                count: reemerged_now,
            });
        }
        // Digging thins roots; rested roots
        // recover below.
        for root in root_crops {
            if let Some(idx) = self.index(root)
                && let Some(cell) = self.roots.get_mut(idx)
            {
                let before = *cell;
                *cell = cell.saturating_sub(1);
                if before > WOMBAT_ROOT_THIN
                    && *cell <= WOMBAT_ROOT_THIN
                {
                    self.root_thinnings =
                        self.root_thinnings.saturating_add(1);
                    if let Some(leader) = self.leader() {
                        thinned.push(leader.coat);
                    }
                }
            }
        }
        for coat in thinned {
            events.push(WombatEvent::RootThinned { coat });
        }
        // Mothers carrying joeys pay for the
        // pouch out of their own belly.
        if self.ticks.is_multiple_of(120) {
            let carrying = self
                .population
                .iter()
                .filter(|s| s.stage == WombatStage::Joey)
                .count();
            if carrying > 0
                && let Some(mother) = self
                    .population
                    .iter_mut()
                    .filter(|s| {
                        s.stage == WombatStage::Adult && !s.male
                    })
                    .max_by_key(|s| s.rank)
            {
                mother.belly = mother.belly.saturating_sub(1);
            }
        }

        // Counts, cohesion, confidence, peaks.
        self.refresh_metrics();
        self.joeys = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.grazing_count = 0;
        self.digging_count = 0;
        self.marking_count = 0;
        self.diving_count = 0;
        self.blocking_count = 0;
        self.burrow_count = 0;
        self.pouch_count = 0;
        self.alarmed_count = 0;
        let mut belly_sum = 0u32;
        for s in &self.population {
            match s.stage {
                WombatStage::Joey => self.joeys += 1,
                WombatStage::Juvenile => self.juveniles += 1,
                WombatStage::Adult => {
                    self.adults += 1;
                    belly_sum += u32::from(s.belly);
                },
            }
            if self.is_out(s) {
                self.out_count += 1;
            }
            match s.behavior {
                WombatBehavior::Grazing => {
                    self.grazing_count += 1;
                },
                WombatBehavior::Digging => {
                    self.digging_count += 1;
                },
                WombatBehavior::Marking => {
                    self.marking_count += 1;
                },
                WombatBehavior::Diving => {
                    self.diving_count += 1;
                    self.alarmed_count += 1;
                },
                WombatBehavior::RumpBlocking => {
                    self.blocking_count += 1;
                    self.alarmed_count += 1;
                },
                WombatBehavior::InBurrow
                | WombatBehavior::Torpor => {
                    self.burrow_count += 1;
                },
                WombatBehavior::Pouch => {
                    self.pouch_count += 1;
                },
                WombatBehavior::Resting => {},
            }
        }
        self.mean_belly =
            belly_sum.checked_div(self.adults).unwrap_or(0);
        self.refresh_confidence();
        self.peak_marking = self.peak_marking.max(self.marking_count);
        self.peak_grazing = self.peak_grazing.max(self.grazing_count);
        self.peak_digging = self.peak_digging.max(self.digging_count);
        self.peak_alarmed = self.peak_alarmed.max(self.alarmed_count);
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
        self.peak_confidence =
            self.peak_confidence.max(self.confidence);

        // Markings complete: fresh cubes on
        // the post, confidence up, and the
        // witness payoff if it was earned.
        for (coat, post) in markings_done {
            if let Some(idx) = self.index(post)
                && let Some(cell) = self.marks.get_mut(idx)
            {
                *cell = WOMBAT_MAX;
            }
            self.markings = self.markings.saturating_add(1);
            for wombat in &mut self.population {
                if wombat.pos == post
                    && wombat.stage == WombatStage::Adult
                    && wombat.mark_timer == 0
                {
                    wombat.mark_timer =
                        800 + u32::from(wombat.rank) * 40;
                    wombat.mark_total =
                        wombat.mark_total.saturating_add(1);
                    wombat.belly = wombat.belly.saturating_sub(1);
                    break;
                }
            }
            self.refresh_confidence();
            let paid = self.watching
                && self.witness_ticks >= WOMBAT_WITNESS_TICKS
                && self.confidence >= WOMBAT_CONFIDENCE_MIN
                && self.paid_gate == 0;
            if paid {
                let twilight_bonus = match phase {
                    SunPhase::Dusk | SunPhase::Dawn => 6,
                    SunPhase::Night => 4,
                    SunPhase::Day => 0,
                };
                let points = WOMBAT_MARK_POINTS
                    + coat.mark_points()
                    + self.out_count * 2
                    + self.fresh_marks * 3
                    + self.pouch_count * 2
                    + twilight_bonus;
                self.witnessed_markings =
                    self.witnessed_markings.saturating_add(1);
                self.mark_points =
                    self.mark_points.saturating_add(points);
                self.paid_gate = WOMBAT_PAID_COOLDOWN;
                events.push(WombatEvent::MarkingWitnessed {
                    coat,
                    out_count: self.out_count,
                    fresh_marks: self.fresh_marks,
                    points,
                    total: self.witnessed_markings,
                });
            } else {
                events.push(WombatEvent::Marked {
                    coat,
                    fresh_marks: self.fresh_marks,
                });
            }
        }

        // Gathering: the warren out together
        // and cohesive over its burrows.
        if self.out_count >= WOMBAT_GATHERING_MIN
            && self.cohesion >= 700
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = WOMBAT_GATHERING_COOLDOWN;
            events.push(WombatEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }

        // Fields: cube marks decay, diggings
        // fade slowly, roots recover rested.
        if self.ticks.is_multiple_of(150) {
            for cell in &mut self.marks {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(90) {
            for cell in &mut self.diggings {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(45) {
            for (idx, cell) in self.roots.iter_mut().enumerate() {
                if *cell > 0
                    && *cell < WOMBAT_MAX
                    && self.habitat.get(idx).copied().unwrap_or(0)
                        >= 4
                {
                    *cell += 1;
                }
            }
        }
        self.refresh_confidence();
        self.burrow_cells = u32::try_from(
            self.burrows.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.post_cells = u32::try_from(
            self.posts.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.root_cells = u32::try_from(
            self.roots
                .iter()
                .filter(|&&c| c >= WOMBAT_ROOT_DIG_MIN)
                .count(),
        )
        .unwrap_or(0);
        self.habitat_cells = u32::try_from(
            self.habitat.iter().filter(|&&c| c >= 4).count(),
        )
        .unwrap_or(0);
        self.digging_cells = u32::try_from(
            self.diggings.iter().filter(|&&c| c >= 3).count(),
        )
        .unwrap_or(0);

        // Head over the diggings.
        self.head_digging = self.digging_at(head);
        if self.head_digging >= WOMBAT_DIGGING_MIN {
            self.digging_head_ticks =
                self.digging_head_ticks.saturating_add(1);
            if !self.was_on_diggings {
                events.push(WombatEvent::DiggingHit {
                    strength: self.head_digging,
                });
            }
            self.was_on_diggings = true;
        } else {
            self.was_on_diggings = false;
        }
        events
    }
}

impl WombatEngine {
    /// One-line state for HUD and narration.
    #[must_use]
    pub const fn display_state(&self) -> &'static str {
        if self.activity == 0 {
            return "torpor in the burrow";
        }
        if self.torpor_recovery > 0 && self.activity <= 150 {
            return "torpor recovery";
        }
        if self.heat_retreat {
            return "down the cool burrow";
        }
        if self.activity < 300 {
            return "waiting out the day underground";
        }
        if self.blocking_count > 0 {
            return "rump door plugged";
        }
        if self.diving_count > 0 {
            return "diving for the entrances";
        }
        if self.watching && self.marking_count > 0 {
            return "marking under your witness";
        }
        if self.marking_count > 0 {
            return "cube scat on the post";
        }
        if self.out_count >= WOMBAT_GATHERING_MIN {
            return "warren out over its burrows";
        }
        if self.out_count > 0 {
            return "grazing and digging the night";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: rump door
    /// (`▦`) over dive (`»`) over marking
    /// (`◆`) over digging (`✦`) over adult
    /// (`♜`) over young-at-foot (`♟`) over
    /// joey (`▪`) over cube scat (`▣`)
    /// over burrow entrance (`◉`) over
    /// marking post (`†`) over roots (`ψ`)
    /// over diggings (`∿`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            return Some(match s.behavior {
                WombatBehavior::RumpBlocking => '▦',
                WombatBehavior::Diving => '»',
                WombatBehavior::Marking => '◆',
                WombatBehavior::Digging => '✦',
                _ => match s.stage {
                    WombatStage::Adult => '♜',
                    WombatStage::Juvenile => '♟',
                    WombatStage::Joey => '▪',
                },
            });
        }
        if self.mark_at(point) >= WOMBAT_MARK_FRESH {
            return Some('▣');
        }
        if self.burrow_at(point) >= 4 {
            return Some('◉');
        }
        if self.post_at(point) >= 4 {
            return Some('†');
        }
        if self.root_at(point) >= WOMBAT_ROOT_DIG_MIN {
            return Some('ψ');
        }
        if self.digging_at(point) >= WOMBAT_DIGGING_MIN {
            return Some('∿');
        }
        None
    }

    /// The colour a wombat actually shows:
    /// paler diving, deeper at the post.
    const fn shown_color(wombat: &Wombat) -> (u8, u8, u8) {
        let (r, g, b) = wombat.coat.color();
        match wombat.behavior {
            WombatBehavior::Diving
            | WombatBehavior::RumpBlocking => (
                r.saturating_add(45),
                g.saturating_add(40),
                b.saturating_add(35),
            ),
            WombatBehavior::Marking => (
                r.saturating_add(25),
                g.saturating_sub(5),
                b.saturating_sub(15),
            ),
            _ => (r, g, b),
        }
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(Self::shown_color(&s));
        }
        if self.mark_at(point) >= WOMBAT_MARK_FRESH {
            return Some((120, 95, 65));
        }
        if self.burrow_at(point) >= 4 {
            return Some((90, 70, 55));
        }
        if self.post_at(point) >= 4 {
            return Some((150, 145, 140));
        }
        if self.root_at(point) >= WOMBAT_ROOT_DIG_MIN {
            return Some((140, 165, 90));
        }
        if self.digging_at(point) >= WOMBAT_DIGGING_MIN {
            return Some((195, 165, 120));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a wombat, scat brown, burrow
    /// dark, post grey, root green,
    /// digging dust. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if matches!(
                s.behavior,
                WombatBehavior::Diving
                    | WombatBehavior::RumpBlocking
            ) {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                WombatStage::Adult => 0.42,
                WombatStage::Juvenile => 0.32,
                WombatStage::Joey => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let mark = self.mark_at(point);
        if mark >= 3 {
            return Some((
                (120, 95, 65),
                f32::from(mark).mul_add(0.04, 0.04),
            ));
        }
        let burrow = self.burrow_at(point);
        if burrow >= 3 {
            return Some((
                (90, 70, 55),
                f32::from(burrow).mul_add(0.04, 0.04),
            ));
        }
        let post = self.post_at(point);
        if post >= 3 {
            return Some((
                (150, 145, 140),
                f32::from(post).mul_add(0.03, 0.04),
            ));
        }
        let root = self.root_at(point);
        if root >= 3 {
            return Some((
                (140, 165, 90),
                f32::from(root).mul_add(0.03, 0.04),
            ));
        }
        let digging = self.digging_at(point);
        if digging >= 3 {
            return Some((
                (195, 165, 120),
                f32::from(digging).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while
    /// supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "wombat {} · {} adult · {} out · {} grazing · {} digging · {} marking · {} diving · {} rump-blocked · {} in burrow · {} young-at-foot · {} joey ({} in pouch) · {} fresh cube mark(s) · confidence {} · cohesion {} [F19]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.grazing_count,
            self.digging_count,
            self.marking_count,
            self.diving_count,
            self.blocking_count,
            self.burrow_count,
            self.juveniles,
            self.joeys,
            self.pouch_count,
            self.fresh_marks,
            self.confidence,
            self.cohesion,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_markings >= 2 && self.gatherings >= 1 {
            "Wombat Keeper"
        } else if self.witnessed_markings >= 2 {
            "Marking Witness"
        } else if self.witnessed_markings >= 1
            || self.witnessed_emergences >= 1
        {
            "Pouch Watcher"
        } else if self.gatherings >= 1 || self.markings >= 3 {
            "Warren Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Burrow Spotter"
        } else {
            "Burrow Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "wombat: {} matured ({} witnessed), {} birth(s), {} emergence(s) ({} witnessed), {} gathering(s), {} marking(s) ({} witnessed +{} pts), {} alarm(s) ({} dive(s), {} rump block(s), {} re-emergence(s)), {} graze(s), {} dig(s), {} root thinning(s), {} digging tick(s), {} pouch tick(s), {} burrow retreat(s), {} torpor(s), {} digging tick(s) under head, peak {} adult / {} out / {} marking / {} grazing / {} digging / {} alarmed, peak cohesion {}, peak confidence {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.emergences,
            self.witnessed_emergences,
            self.gatherings,
            self.markings,
            self.witnessed_markings,
            self.mark_points,
            self.alarms,
            self.dives,
            self.rump_blocks,
            self.reemergences,
            self.grazes,
            self.digs,
            self.root_thinnings,
            self.digging_ticks,
            self.pouch_ticks,
            self.burrow_retreats,
            self.torpors,
            self.digging_head_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_marking,
            self.peak_grazing,
            self.peak_digging,
            self.peak_alarmed,
            self.peak_cohesion,
            self.peak_confidence,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size
    /// the wombat fields if they are stale.
    pub fn ensure_wombat(&mut self) {
        self.ensure_kangaroo();
        self.wombat
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the wombat marks (F19), with
    /// audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_wombat_view(&mut self) -> bool {
        self.ensure_wombat();
        let view = self.wombat.toggle_view();
        self.emit_audio(AudioEvent::Wombat {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Wombat,
            if view {
                format!(
                    "Wombat view on: {}, {} adult(s) ({} out, {} grazing, {} digging, {} marking, {} diving, {} rump-blocked, {} in burrow), {} young-at-foot, {} joey(s) ({} in pouch), {} fresh cube mark(s), confidence {}, cohesion {}; witness a marking from three to seven cells off and it pays, crowding the warren sends everyone diving for the entrances and pays nothing",
                    self.wombat.display_state(),
                    self.wombat.adults,
                    self.wombat.out_count,
                    self.wombat.grazing_count,
                    self.wombat.digging_count,
                    self.wombat.marking_count,
                    self.wombat.diving_count,
                    self.wombat.blocking_count,
                    self.wombat.burrow_count,
                    self.wombat.juveniles,
                    self.wombat.joeys,
                    self.wombat.pouch_count,
                    self.wombat.fresh_marks,
                    self.wombat.confidence,
                    self.wombat.cohesion,
                )
            } else {
                "Wombat view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Wombat: warren marks {} (F19 toggles; adults stack cube scat on marking posts, the alarmed dive for the nearest entrance and plug it with a rump — witness the marking from three to seven cells off, never crowd the warren).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Wombat tick (see `wombat.rs`): the
    /// warren over the final flora and
    /// water. Runs after kangaroo, before
    /// the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every wombat event narrated"
    )]
    pub fn update_wombat(&mut self) {
        if self.state != GameState::Playing
            || !WombatEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_wombat();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = WombatFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.wombat.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Soft diggings under the head are
        // easy going: stamina back.
        if self.wombat.head_digging >= WOMBAT_DIGGING_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                WombatEvent::Matured {
                    coat,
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
                            format!("wombat +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the warren",
                                coat.name()
                            )
                        },
                    );
                },
                WombatEvent::Emerged {
                    coat,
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
                            format!("wombat EMERGED +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        if witnessed {
                            format!(
                                "A {} joey came out of the backward pouch under your witness, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} joey came out of the backward pouch to graze at foot",
                                coat.name()
                            )
                        },
                    );
                },
                WombatEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "wombat WARREN OUT".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "{out_count} wombats are out together over their burrows, cohesion {cohesion}"
                        ),
                    );
                },
                WombatEvent::MarkingStarted { coat } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 4,
                        detail: coat.grunt_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "A {} climbed a marking post to stack cube scat; witness it from three to seven cells off",
                            coat.name()
                        ),
                    );
                },
                WombatEvent::MarkingWitnessed {
                    coat,
                    out_count,
                    fresh_marks,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("wombat MARKING +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "You witnessed the {} stack its cubes and it paid, +{points} points ({out_count} out, {fresh_marks} fresh mark(s), {total} witnessed marking(s) this run)",
                            coat.name()
                        ),
                    );
                },
                WombatEvent::Marked { coat, fresh_marks } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 4,
                        detail: coat.grunt_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "The {} left fresh cube scat on a post; {fresh_marks} fresh mark(s) claim this ground",
                            coat.name()
                        ),
                    );
                },
                WombatEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "wombat DIVE".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "{count} wombat(s) dived for the nearest burrow entrance; crowding pays nothing — witness the marking from three to seven cells off"
                        ),
                    );
                },
                WombatEvent::RumpBlocked { count } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 2,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "{count} entrance(s) plugged with a cartilage rump; nothing gets past that door"
                        ),
                    );
                },
                WombatEvent::Reemerged { count } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 5,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "{count} wombat(s) quietly re-emerged from the burrows"
                        ),
                    );
                },
                WombatEvent::RootThinned { coat } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "A root patch dug out under the {}; it moves on while the patch recovers",
                            coat.name()
                        ),
                    );
                },
                WombatEvent::DiggingHit { strength } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        "You crossed soft wombat diggings; the loosened ground is easy going"
                            .to_string(),
                    );
                },
                WombatEvent::BurrowRetreat { count } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "{count} wombat(s) retreated down the cool burrows against the heat"
                        ),
                    );
                },
                WombatEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Wombat {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Wombat,
                        format!(
                            "{count} wombat(s) sank into frost torpor; recovery is long"
                        ),
                    );
                },
                WombatEvent::Born { .. } => {},
            }
        }
    }
}
