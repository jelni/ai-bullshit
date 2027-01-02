//! Capybara Engine: the riverbank finally
//! keeps a herd.
//!
//! Playtest evidence (2027-01-01, headless
//! playtest): the recent engines are nearly
//! all solitary — an axolotl alone in still
//! water, a chameleon alone on a branch, a
//! pangolin alone in the night ground — and
//! `capybara` appeared in no engine. Nothing
//! grazed a lawn down as a herd and let it
//! recover, nothing soaked in the shallows
//! with birds cleaning its back, nothing
//! barked an alarm and froze as one body
//! before bolting for the water, and no
//! pups trailed their mothers along the
//! bank at dusk.
//!
//! The Capybara Engine puts the herd in:
//!
//! * **Social first: cohesion and alignment
//!   are the movement.** Every step is scored
//!   by distance to the herd centroid
//!   (cohesion), agreement with the herd's
//!   shared heading (alignment), separation
//!   from a herdmate already on the cell,
//!   and attraction to the anchor the
//!   dominant female has chosen — a grazing
//!   lawn or a soaking spring. The herd
//!   therefore moves as one loose body, not
//!   as scattered individuals, and its
//!   measured cohesion is what the player
//!   is asked to witness.
//! * **Witness the settled bout.** When
//!   three or more are out, cohesive, and
//!   grazing or soaking together, a bout
//!   builds. Stay three to seven cells from
//!   the centroid, not sprinting, while it
//!   settles, and the completed bout pays,
//!   scaled by herd size, perched birds,
//!   and a dusk bonus — one paid bout per
//!   long while. Crowd the herd, or sprint
//!   past it, and the alarm bark goes up:
//!   the whole herd freezes, then bolts for
//!   the water, and poking pays nothing.
//! * **Lawns thin and recover; springs are
//!   for soaking.** Grazers crop the lawn
//!   under them until it runs thin and the
//!   herd moves on; a rested lawn grows
//!   back. In the shallows they soak —
//!   parasites fall, and birds perch on
//!   calm backs to clean them, a mutualism
//!   state worth points in the bout. Heat
//!   sends the herd to the water; frost
//!   huddles it into torpor whose recovery
//!   outlasts the front.
//! * **Pups follow, ranks hold.** Pups trail
//!   the nearest adult and inherit their
//!   mother's coat and matriline rank;
//!   subordinates yield a contested cell to
//!   a higher rank. Five coats from common
//!   russet to the rare golden. Mud-wallow
//!   traces linger (soft going).
//! * **Visible.** Adults, juveniles, pups,
//!   the alarm freeze, the bolt, soaking,
//!   bird-perched backs, lawns, springs,
//!   and traces paint in terminal, web, and
//!   screenshot; F16 toggles them (F1-F15
//!   are all taken), and the HUD segment
//!   reports the herd by stage, how many
//!   graze and soak, its cohesion, and its
//!   birds.
//!
//! Pure arithmetic over water depth,
//! moisture, flora density, flame, sun
//! phase, and front: the same dusk always
//! raises the same herd, in terminal, web,
//! screenshot, and replay. No RNG stream
//! is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Most capybaras (all stages) alive at once.
pub const CAPYBARA_POPULATION_CAP: usize = 18;
/// Most adults on the board at once.
pub const CAPYBARA_ADULT_CAP: usize = 8;
/// Ticks a pup follows before it is a juvenile.
pub const CAPYBARA_PUP_TICKS: u32 = 900;
/// Ticks a juvenile grows before it is an adult.
pub const CAPYBARA_JUVENILE_TICKS: u32 = 1_200;
/// Ticks an adult lives before departing.
pub const CAPYBARA_ADULT_TICKS: u32 = 4_800;
/// Ticks between one-cell herd steps.
pub const CAPYBARA_STEP_TICKS: u64 = 5;
/// Settled-bout ticks before a bout completes.
pub const CAPYBARA_BOUT_TICKS: u32 = 60;
/// Witness ticks three-to-seven cells from
/// the centroid that earn the payout when
/// a bout completes.
pub const CAPYBARA_WATCH_TICKS: u32 = 35;
/// Capybaras out together, cohesive, that
/// make a herd gathering.
pub const CAPYBARA_GATHERING_MIN: u32 = 4;
/// Ticks between gathering announcements.
pub const CAPYBARA_GATHERING_COOLDOWN: u32 = 900;
/// Cohesion permille a settled bout needs.
pub const CAPYBARA_COHESION_MIN: u32 = 550;
/// Ticks the herd freezes at the alarm
/// bark before it bolts for the water.
pub const CAPYBARA_FREEZE_TICKS: u32 = 25;
/// Ticks the herd bolts after the freeze.
pub const CAPYBARA_FLEE_TICKS: u32 = 70;
/// Ticks after settling before it can
/// alarm again: the bark is not a loop.
pub const CAPYBARA_ALARM_COOLDOWN: u32 = 300;
/// Mud-wallow trace strength that
/// rewards the head.
pub const CAPYBARA_TRACE_MIN: u8 = 4;
/// Strongest habitat / lawn / spring a cell holds.
pub const CAPYBARA_MAX: u8 = 9;
/// Lawn strength worth grazing.
pub const CAPYBARA_LAWN_GRAZE_MIN: u8 = 4;
/// Lawn strength below which grazers
/// have cropped it thin.
pub const CAPYBARA_LAWN_THIN: u8 = 2;
/// Most grazing lawns standing at once.
pub const CAPYBARA_LAWN_CAP: u32 = 12;
/// Most soaking springs standing at once.
pub const CAPYBARA_SPRING_CAP: u32 = 10;
/// Spring strength that counts underfoot.
pub const CAPYBARA_SPRING_MIN: u8 = 4;
/// Base points for one witnessed bout,
/// before herd and bird scaling.
pub const CAPYBARA_BOUT_POINTS: u32 = 12;
/// Ticks between paid bouts: manners, not farming.
pub const CAPYBARA_PAID_COOLDOWN: u32 = 900;
/// Ticks of torpor recovery after frost
/// lifts before the herd works again.
pub const CAPYBARA_TORPOR_RECOVERY: u32 = 500;
/// Ticks of torpor recovery after a cold front.
pub const CAPYBARA_COLD_RECOVERY: u32 = 150;
/// Ticks in one breeding season of the
/// four-season cycle (the first quarter).
pub const CAPYBARA_BREEDING_TICKS: u64 = 1_800;
/// Parasite load a whole adult can carry:
/// soaking and birds bring it down.
pub const CAPYBARA_PARASITE_MAX: u8 = 9;

/// The five coats of the bank,
/// common to rare.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CapybaraCoat {
    #[default]
    Russet,
    Dark,
    Pale,
    Reddish,
    Golden,
}

impl CapybaraCoat {
    pub const ALL: [Self; 5] = [
        Self::Russet,
        Self::Dark,
        Self::Pale,
        Self::Reddish,
        Self::Golden,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Russet => "russet capybara",
            Self::Dark => "dark capybara",
            Self::Pale => "pale capybara",
            Self::Reddish => "reddish capybara",
            Self::Golden => "golden capybara",
        }
    }

    /// Coat colour (r, g, b): a wet,
    /// soaking coat darkens, a frozen one
    /// pales with alarm.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Russet => (150, 105, 65),
            Self::Dark => (95, 70, 50),
            Self::Pale => (190, 160, 120),
            Self::Reddish => (170, 90, 55),
            Self::Golden => (215, 165, 80),
        }
    }

    /// Alarm-bark pitch as a MIDI-ish note:
    /// the golden barks high, the dark low.
    #[must_use]
    pub const fn bark_note(self) -> u8 {
        match self {
            Self::Russet => 50,
            Self::Dark => 45,
            Self::Pale => 55,
            Self::Reddish => 58,
            Self::Golden => 64,
        }
    }

    /// Points one witnessed bout led by
    /// this coat earns before scaling.
    #[must_use]
    pub const fn bout_points(self) -> u32 {
        match self {
            Self::Russet => 6,
            Self::Dark => 8,
            Self::Pale => 10,
            Self::Reddish => 12,
            Self::Golden => 20,
        }
    }

    /// Bonus for witnessing this coat mature.
    #[must_use]
    pub const fn mature_points(self) -> u32 {
        self.bout_points() * 2
    }

    /// Rarity roll from a deterministic hash.
    #[must_use]
    pub const fn from_roll(roll: u64) -> Self {
        match roll % 20 {
            0 => Self::Golden,
            1..=3 => Self::Reddish,
            4..=7 => Self::Pale,
            8..=12 => Self::Dark,
            _ => Self::Russet,
        }
    }
}

/// One stage of the lifecycle.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CapybaraStage {
    #[default]
    Pup,
    Juvenile,
    Adult,
}

impl CapybaraStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pup => "pup",
            Self::Juvenile => "juvenile",
            Self::Adult => "capybara",
        }
    }
}

/// What one capybara is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum CapybaraBehavior {
    #[default]
    Resting,
    Grazing,
    Soaking,
    Frozen,
    Fleeing,
}

/// One individual, whatever stage it is in.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Capybara {
    pub pos: Point,
    pub coat: CapybaraCoat,
    pub stage: CapybaraStage,
    /// Ticks spent in the current stage.
    pub age: u32,
    /// Whether this individual is male: the
    /// herd is a matriline, so the dominant
    /// female leads and only females pup.
    pub male: bool,
    /// Dominance / matriline rank, higher
    /// leads: pups inherit their mother's,
    /// subordinates yield contested cells.
    pub rank: u8,
    pub behavior: CapybaraBehavior,
    /// Shared-heading component this
    /// individual last stepped with, for
    /// alignment scoring (-1, 0, or 1).
    pub heading_x: i8,
    pub heading_y: i8,
    /// Ticks left frozen at the alarm bark.
    pub freeze_ticks: u32,
    /// Ticks left bolting for the water.
    pub flee_ticks: u32,
    /// Ticks until it can alarm again.
    pub alarm_cooldown_ind: u32,
    /// Belly load gathered from grazing.
    pub belly: u8,
    /// Soak gathered in the shallows.
    pub soak: u8,
    /// Parasite load: soaking and perched
    /// birds clean it down.
    pub parasites: u8,
    /// Ticks a cleaning bird stays perched
    /// on this back (0 = no bird).
    pub bird_ticks: u32,
}

impl Default for Capybara {
    fn default() -> Self {
        Self {
            pos: Point::default(),
            coat: CapybaraCoat::default(),
            stage: CapybaraStage::default(),
            age: 0,
            male: false,
            rank: 5,
            behavior: CapybaraBehavior::default(),
            heading_x: 0,
            heading_y: 0,
            freeze_ticks: 0,
            flee_ticks: 0,
            alarm_cooldown_ind: 0,
            belly: 0,
            soak: 0,
            parasites: 4,
            bird_ticks: 0,
        }
    }
}

/// Landscape snapshots one capybara tick reads.
#[derive(Clone, Copy)]
pub struct CapybaraFields<'a> {
    pub depth: &'a [u8],
    pub density: &'a [u8],
    pub moisture: &'a [u8],
    pub flame: &'a [u8],
}

impl CapybaraFields<'_> {
    fn get(field: &[u8], idx: usize) -> u8 {
        field.get(idx).copied().unwrap_or(0)
    }
}

/// Riverbank strength of one cell.
///
/// The bank itself is home: dry-to-shallow
/// ground over moist, flora-thick soil is
/// lawn and wallow; a cell of standing
/// water is the soak; deep current and
/// flame are nothing to a grazer.
#[must_use]
pub fn capybara_habitat_strength(
    depth: u8,
    moisture: u8,
    density: u8,
    flame: u8,
) -> u8 {
    if flame > 0 {
        return 0;
    }
    let score = match depth {
        0 => {
            3 + i32::from(moisture) / 2
                + i32::from(density) / 3
        },
        1 => {
            5 + i32::from(moisture) / 3
                + i32::from(density) / 4
        },
        2 => 4 + i32::from(density) / 4,
        3 => 2,
        _ => 0,
    };
    u8::try_from(score.clamp(0, i32::from(CAPYBARA_MAX)))
        .unwrap_or(CAPYBARA_MAX)
}

/// How readily the herd works, permille.
///
/// Dusk brings everyone out to graze, dawn
/// nearly as much, bright day is for
/// soaking and resting on the bank, and
/// night winds down. Rain and bloom are
/// friends; frost shuts the herd down
/// outright, and heat does not stop it —
/// it sends it to the water (see the
/// soaking anchor), so heat keeps a
/// middling share.
#[must_use]
pub const fn capybara_activity_permille(
    phase: SunPhase,
    front: Front,
) -> u32 {
    let front_share = match front {
        Front::Rain => 1_000,
        Front::Bloom => 950,
        Front::Fog => 900,
        Front::Clear | Front::LeafFall => 850,
        Front::Heatwave => 700,
        Front::Gale => 450,
        Front::Storm => 350,
        Front::Snowfall => 150,
        Front::Frost => 0,
    };
    let phase_share = match phase {
        SunPhase::Dusk => 1_000,
        SunPhase::Dawn => 880,
        SunPhase::Day => 620,
        SunPhase::Night => 420,
    };
    front_share * phase_share / 1_000
}

/// Whether the head is close enough to
/// alarm the herd.
///
/// Crowding any herdmate always alarms;
/// sprinting past within four cells alarms
/// too — twenty eyes felt you coming. A
/// quiet player three cells from the
/// centroid, not sprinting, is tolerated
/// and can witness the bout.
#[must_use]
pub const fn capybara_alarms(dist: u32, sprinting: bool) -> bool {
    dist <= 2 || (sprinting && dist <= 4)
}

/// Something the capybara engine wants
/// announced or applied to a neighbouring
/// subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapybaraEvent {
    /// A pup was born on the bank.
    Born { coat: CapybaraCoat },
    /// A juvenile matured into the herd.
    Matured {
        coat: CapybaraCoat,
        witnessed: bool,
        points: u32,
    },
    /// Four or more out, cohesive, at once.
    Gathering { out_count: u32, cohesion: u32 },
    /// A witnessed settled bout paid.
    BoutWitnessed {
        coat: CapybaraCoat,
        out_count: u32,
        birds: u32,
        points: u32,
        total: u32,
    },
    /// A bout completed, unwitnessed or unpaid.
    Bout { coat: CapybaraCoat },
    /// The alarm bark went up: the herd froze.
    Alarm { count: u32 },
    /// The freeze broke and the herd bolted
    /// for the water.
    Bolted { count: u32 },
    /// A bolted capybara settled again.
    Settled { coat: CapybaraCoat },
    /// A bird perched to clean a calm back.
    BirdPerched { coat: CapybaraCoat },
    /// A lawn ran thin under the grazers.
    LawnThinned { coat: CapybaraCoat },
    /// Frost sent the herd into torpor.
    Torpor { count: u32 },
    /// The head crossed a mud-wallow trace.
    TraceHit { strength: u8 },
}

/// The herd's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus gathering/watch latches, like neighbouring engines"
)]
#[serde(default)]
pub struct CapybaraEngine {
    /// Capybara marks visible (F16 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Riverbank strength per cell,
    /// recomputed every tick.
    pub habitat: Vec<u8>,
    /// Grazing-lawn strength per cell:
    /// cropped by grazers, recovering
    /// when rested.
    pub lawns: Vec<u8>,
    /// Soaking-spring strength per cell:
    /// seeded on the shallows.
    pub springs: Vec<u8>,
    /// Mud-wallow trace strength per cell,
    /// fading only very slowly.
    pub traces: Vec<u8>,
    /// Every living individual, all stages.
    pub population: Vec<Capybara>,
    /// Whether the founding herd was seeded.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// Sun phase as of the last tick.
    pub phase: SunPhase,
    /// Activity permille as of the last tick.
    pub activity: u32,
    /// Stage counts as of the last tick.
    pub pups: u32,
    pub juveniles: u32,
    pub adults: u32,
    /// Capybaras currently out on the bank.
    pub out_count: u32,
    /// Capybaras currently grazing.
    pub grazing_count: u32,
    /// Capybaras currently soaking.
    pub soaking_count: u32,
    /// Capybaras currently frozen or fleeing.
    pub alarmed_count: u32,
    /// Birds currently perched cleaning.
    pub birds: u32,
    /// Herd centroid as of the last tick.
    pub centroid: Point,
    /// Herd cohesion permille: how tightly
    /// the herd holds around its centroid.
    pub cohesion: u32,
    /// Rank of the leading (dominant) adult.
    pub leader_rank: u8,
    /// Mean parasite load of adults.
    pub mean_parasites: u32,
    /// Settled-bout ticks built so far.
    pub settle_ticks: u32,
    /// Witness ticks kept this bout.
    pub watch_ticks: u32,
    /// Ticks of torpor recovery left: the
    /// herd stays huddled until it runs
    /// out, however kind the day turns.
    pub torpor_recovery: u32,
    /// Whether a bout is being witnessed
    /// beside the head.
    pub watching: bool,
    /// Whether heat has sent the herd to
    /// the water this tick.
    pub heat_seeking: bool,
    /// Trace strength under the head.
    pub head_trace: u8,
    /// Lawn strength under the head.
    pub head_lawn: u8,
    /// Spring strength under the head.
    pub head_spring: u8,
    /// Lawn cells as of the last tick.
    pub lawn_cells: u32,
    /// Spring cells as of the last tick.
    pub spring_cells: u32,
    /// Riverbank cells as of the last tick.
    pub habitat_cells: u32,
    /// Trace cells as of the last tick.
    pub trace_cells: u32,
    // Run ledger.
    pub ticks: u64,
    pub births: u32,
    pub matured: u32,
    pub witnessed: u32,
    pub steps: u32,
    pub yields: u32,
    pub gatherings: u32,
    pub bouts: u32,
    pub witnessed_bouts: u32,
    pub bout_points: u32,
    pub alarms: u32,
    pub alarmed: u32,
    pub bolts: u32,
    pub settles: u32,
    pub bird_perchings: u32,
    pub cleanings: u32,
    pub grazes: u32,
    pub soaks: u32,
    pub torpors: u32,
    pub trace_ticks: u32,
    pub lawn_ticks: u32,
    pub spring_ticks: u32,
    pub lawn_thinnings: u32,
    pub peak_grazing: u32,
    pub peak_soaking: u32,
    pub peak_alarmed: u32,
    pub peak_adults: u32,
    pub peak_out: u32,
    pub peak_population: u32,
    pub peak_cohesion: u32,
    pub toggles: u32,
    gathering_cooldown: u32,
    alarm_cooldown: u32,
    /// Anti-farm gate: one paid bout per
    /// long while, however settled the herd.
    bout_gate: u32,
    was_out: bool,
    was_on_trace: bool,
}

impl Default for CapybaraEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            habitat: Vec::new(),
            lawns: Vec::new(),
            springs: Vec::new(),
            traces: Vec::new(),
            population: Vec::new(),
            generated: false,
            head: Point::default(),
            phase: SunPhase::Day,
            activity: 0,
            pups: 0,
            juveniles: 0,
            adults: 0,
            out_count: 0,
            grazing_count: 0,
            soaking_count: 0,
            alarmed_count: 0,
            birds: 0,
            centroid: Point::default(),
            cohesion: 0,
            leader_rank: 0,
            mean_parasites: 0,
            settle_ticks: 0,
            watch_ticks: 0,
            torpor_recovery: 0,
            watching: false,
            heat_seeking: false,
            head_trace: 0,
            head_lawn: 0,
            head_spring: 0,
            lawn_cells: 0,
            spring_cells: 0,
            habitat_cells: 0,
            trace_cells: 0,
            ticks: 0,
            births: 0,
            matured: 0,
            witnessed: 0,
            steps: 0,
            yields: 0,
            gatherings: 0,
            bouts: 0,
            witnessed_bouts: 0,
            bout_points: 0,
            alarms: 0,
            alarmed: 0,
            bolts: 0,
            settles: 0,
            bird_perchings: 0,
            cleanings: 0,
            grazes: 0,
            soaks: 0,
            torpors: 0,
            trace_ticks: 0,
            lawn_ticks: 0,
            spring_ticks: 0,
            lawn_thinnings: 0,
            peak_grazing: 0,
            peak_soaking: 0,
            peak_alarmed: 0,
            peak_adults: 0,
            peak_out: 0,
            peak_population: 0,
            peak_cohesion: 0,
            toggles: 0,
            gathering_cooldown: 0,
            alarm_cooldown: 0,
            bout_gate: 0,
            was_out: false,
            was_on_trace: false,
        }
    }
}

/// Deterministic cell hash: same dusk, same herd.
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

impl CapybaraEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized and the founding herd
    /// re-seeded on the next tick's real bank.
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
        self.lawns = vec![0; cells];
        self.springs = vec![0; cells];
        self.traces = vec![0; cells];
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
    pub fn lawn_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.lawns.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn spring_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.springs.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn trace_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.traces.get(idx).copied())
            .unwrap_or(0)
    }

    /// Whether the mark at a cell reads through
    /// flora (adults, and any alarm flash —
    /// a settled juvenile does not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.at(point).is_some_and(|s| {
            s.stage == CapybaraStage::Adult
                || s.freeze_ticks > 0
                || s.flee_ticks > 0
        })
    }

    /// The individual at a cell, adults first
    /// (they are what the eye catches).
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Capybara> {
        self.population
            .iter()
            .filter(|s| s.pos == point)
            .max_by_key(|s| match s.stage {
                CapybaraStage::Adult => 2,
                CapybaraStage::Juvenile => 1,
                CapybaraStage::Pup => 0,
            })
            .copied()
    }

    /// Stage an individual directly (staged
    /// playtests). A staged adult is female,
    /// so she can lead and pup; use
    /// `add_ranked` for a chosen sex/rank.
    pub fn add(
        &mut self,
        pos: Point,
        coat: CapybaraCoat,
        stage: CapybaraStage,
    ) {
        self.add_ranked(pos, coat, stage, false, 7);
    }

    /// Stage an individual of a chosen sex
    /// and matriline rank.
    pub fn add_ranked(
        &mut self,
        pos: Point,
        coat: CapybaraCoat,
        stage: CapybaraStage,
        male: bool,
        rank: u8,
    ) {
        if self.population.len() < CAPYBARA_POPULATION_CAP {
            self.population.push(Capybara {
                pos,
                coat,
                stage,
                male,
                rank,
                ..Capybara::default()
            });
        }
        self.generated = true;
    }

    /// Stage a grazing lawn directly (staged playtests).
    pub fn add_lawn(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.lawns.get_mut(idx))
        {
            *cell = strength.min(CAPYBARA_MAX);
        }
        self.generated = true;
    }

    /// Stage a soaking spring directly (staged playtests).
    pub fn add_spring(&mut self, pos: Point, strength: u8) {
        if let Some(cell) = self
            .index(pos)
            .and_then(|idx| self.springs.get_mut(idx))
        {
            *cell = strength.min(CAPYBARA_MAX);
        }
        self.generated = true;
    }

    /// Whether it is breeding season: the
    /// first quarter of the four-season cycle,
    /// when a female may pup on the bank.
    #[must_use]
    pub const fn breeding_season(&self) -> bool {
        (self.ticks / CAPYBARA_BREEDING_TICKS).is_multiple_of(4)
    }

    fn habitat_of(fields: &CapybaraFields<'_>, idx: usize) -> u8 {
        capybara_habitat_strength(
            CapybaraFields::get(fields.depth, idx),
            CapybaraFields::get(fields.moisture, idx),
            CapybaraFields::get(fields.density, idx),
            CapybaraFields::get(fields.flame, idx),
        )
    }

    /// The leading adult: highest rank,
    /// females first (the matriline leads).
    fn leader(&self) -> Option<Capybara> {
        self.population
            .iter()
            .filter(|s| s.stage == CapybaraStage::Adult)
            .max_by_key(|s| (s.rank, !s.male))
            .copied()
    }

    /// Recompute centroid, cohesion, and the
    /// leader's rank from the living herd.
    /// Cohesion is 1000 minus a penalty per
    /// cell of mean distance to the centroid:
    /// a tight herd reads near 1000, a
    /// scattered one near 0.
    fn refresh_herd_metrics(&mut self) {
        let grown: Vec<&Capybara> = self
            .population
            .iter()
            .filter(|s| s.stage != CapybaraStage::Pup)
            .collect();
        if grown.is_empty() {
            self.cohesion = 0;
            self.leader_rank = 0;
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
        let mean_dist: u32 = grown
            .iter()
            .map(|s| manhattan(s.pos, self.centroid))
            .sum::<u32>()
            / n;
        self.cohesion =
            1_000u32.saturating_sub(mean_dist * 130);
        self.leader_rank =
            self.leader().map_or(0, |leader| leader.rank);
        self.peak_cohesion = self.peak_cohesion.max(self.cohesion);
    }

    /// Seed the founding herd, its lawns, and
    /// its springs from the real bank: lawns
    /// on moist grass, springs in the
    /// shallows, and — unlike the solitary
    /// engines — the founders clustered
    /// around the best bank cell as one herd
    /// with ranks already sorted, pups at
    /// their mothers' sides, so cohesion is
    /// visible from the first minute. On a
    /// bare board the densest flora stands in.
    #[expect(
        clippy::too_many_lines,
        reason = "seeding mirrors the landscape stack"
    )]
    fn seed_population(&mut self, fields: &CapybaraFields<'_>) {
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
                        CapybaraFields::get(fields.density, idx)
                            .saturating_add(
                                CapybaraFields::get(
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
                cell_hash(self.seed, point.x, point.y, 0x0C50),
            )
        });
        // Lawns and springs first: spaced
        // grazing lawns and soaking springs
        // the herd will rotate between.
        let mut lawn_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if lawn_points.len()
                >= usize::try_from(CAPYBARA_LAWN_CAP).unwrap_or(12)
            {
                break;
            }
            let point = self.point_of(idx);
            if lawn_points
                .iter()
                .any(|&m| manhattan(m, point) < 5)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C51);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_lawn(point, strength);
            lawn_points.push(point);
        }
        let mut spring_points: Vec<Point> = Vec::new();
        for &(_, idx) in &ranked {
            if spring_points.len()
                >= usize::try_from(CAPYBARA_SPRING_CAP).unwrap_or(10)
            {
                break;
            }
            let point = self.point_of(idx);
            if spring_points
                .iter()
                .any(|&m| manhattan(m, point) < 6)
            {
                continue;
            }
            let roll =
                cell_hash(self.seed, point.x, point.y, 0x0C52);
            let strength =
                6 + u8::try_from(roll % 4).unwrap_or(0);
            self.add_spring(point, strength);
            spring_points.push(point);
        }
        // The herd itself: clustered around
        // the best bank cell, ranks descending
        // from the dominant female, every
        // stage already in progress.
        let Some(&(_, best_idx)) = ranked.first() else {
            return;
        };
        let home = self.point_of(best_idx);
        let offsets: [(i32, i32); 9] = [
            (0, 0),
            (1, 0),
            (-1, 1),
            (2, 1),
            (-2, -1),
            (1, -2),
            (-1, -2),
            (0, 2),
            (2, -1),
        ];
        let stages = [
            CapybaraStage::Adult,
            CapybaraStage::Adult,
            CapybaraStage::Adult,
            CapybaraStage::Adult,
            CapybaraStage::Adult,
            CapybaraStage::Juvenile,
            CapybaraStage::Juvenile,
            CapybaraStage::Pup,
            CapybaraStage::Pup,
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
                cell_hash(self.seed, point.x, point.y, 0x0C53);
            let age = u32::try_from(roll % 140).unwrap_or(0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "founder index fits u8"
            )]
            let rank = 9u8.saturating_sub(i as u8);
            self.population.push(Capybara {
                pos: point,
                coat: CapybaraCoat::from_roll(roll >> 8),
                stage: *stage,
                age,
                male: i % 3 == 2,
                rank,
                parasites: 3 + u8::try_from(roll % 5).unwrap_or(0),
                ..Capybara::default()
            });
        }
        self.refresh_herd_metrics();
    }
}

impl CapybaraEngine {
    fn lay_trace(&mut self, point: Point, strength: u8) {
        if let Some(cell) = self
            .index(point)
            .and_then(|idx| self.traces.get_mut(idx))
        {
            *cell = (*cell).max(strength.min(CAPYBARA_MAX));
        }
    }

    /// Whether this capybara is out right
    /// now: grown past the pup stage or
    /// trailing it, not alarmed, hour kind.
    const fn is_out(&self, capybara: &Capybara) -> bool {
        capybara.freeze_ticks == 0
            && capybara.flee_ticks == 0
            && self.activity >= 300
    }

    /// Best lawn strength within graze range
    /// (one cell) of a capybara, and its cell.
    fn lawn_near(&self, pos: Point) -> Option<(Point, u8)> {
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
                let strength = self.lawn_at(point);
                if strength >= CAPYBARA_LAWN_GRAZE_MIN
                    && best.is_none_or(|(_, s)| strength > s)
                {
                    best = Some((point, strength));
                }
            }
        }
        best
    }

    /// Whether a cell is a soaking spot:
    /// a seeded spring, or standing shallows.
    fn soaking_at(
        &self,
        point: Point,
        fields: &CapybaraFields<'_>,
    ) -> bool {
        if self.spring_at(point) >= CAPYBARA_SPRING_MIN {
            return true;
        }
        self.index(point).is_some_and(|idx| {
            (1..=2).contains(&CapybaraFields::get(fields.depth, idx))
        })
    }

    /// The anchor the dominant female has
    /// chosen for the herd right now: heat
    /// or a soaking rotation picks the best
    /// spring near the centroid, otherwise
    /// the best lawn. The rotation turns
    /// slowly so the herd grazes, then
    /// soaks, then grazes again.
    fn herd_anchor(&self, soaking: bool) -> Point {
        let mut best = self.centroid;
        let mut best_score = i64::MIN;
        for idx in 0..self.cells() {
            let strength = if soaking {
                self.springs.get(idx).copied().unwrap_or(0)
            } else {
                self.lawns.get(idx).copied().unwrap_or(0)
            };
            if strength < 4 {
                continue;
            }
            let point = self.point_of(idx);
            let score = i64::from(strength) * 4
                - i64::from(manhattan(point, self.centroid));
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        best
    }

    /// One capybara tick: refresh the bank,
    /// age every stage, graze / soak / alarm
    /// / freeze / bolt as a herd, fade the
    /// fields. Deterministic throughout.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: bank, lifecycle, herd movement, bout, alarm"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        front: Front,
        fields: &CapybaraFields<'_>,
    ) -> Vec<CapybaraEvent> {
        let mut events = Vec::new();
        if !self.is_generated() {
            return events;
        }
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.phase = phase;
        self.activity = capybara_activity_permille(phase, front);
        self.heat_seeking = front == Front::Heatwave;
        // Torpor: frost huddles the herd
        // down, a snowfall chills it, and the
        // recovery outlasts the front by a
        // long while. Heat is different: it
        // sends the herd to the water.
        if front == Front::Frost {
            self.torpor_recovery = CAPYBARA_TORPOR_RECOVERY;
        } else if front == Front::Snowfall {
            self.torpor_recovery =
                self.torpor_recovery.max(CAPYBARA_COLD_RECOVERY);
        } else if self.torpor_recovery > 0 {
            self.torpor_recovery =
                self.torpor_recovery.saturating_sub(1);
            self.activity = self.activity.min(100);
        }
        if !self.generated {
            self.seed_population(fields);
        }
        // Refresh the bank.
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
        self.gathering_cooldown =
            self.gathering_cooldown.saturating_sub(1);
        self.alarm_cooldown = self.alarm_cooldown.saturating_sub(1);
        self.bout_gate = self.bout_gate.saturating_sub(1);
        self.refresh_herd_metrics();

        let out = self.activity >= 300;
        // The alarm: crowd any herdmate, or
        // sprint past, and the bark goes up —
        // the whole herd freezes where it
        // stands, bout abandoned. Twenty eyes
        // felt you coming.
        let mut alarming_now = 0u32;
        if self.activity >= 150 {
            for i in 0..self.population.len() {
                let mut capybara = self.population[i];
                if capybara.freeze_ticks > 0
                    || capybara.flee_ticks > 0
                    || capybara.alarm_cooldown_ind > 0
                {
                    continue;
                }
                let dist = manhattan(capybara.pos, head);
                if capybara_alarms(dist, sprinting) {
                    capybara.freeze_ticks = CAPYBARA_FREEZE_TICKS;
                    capybara.behavior = CapybaraBehavior::Frozen;
                    capybara.bird_ticks = 0;
                    alarming_now = alarming_now.saturating_add(1);
                }
                self.population[i] = capybara;
            }
            if alarming_now > 0 {
                self.settle_ticks = 0;
                self.watch_ticks = 0;
                self.alarmed =
                    self.alarmed.saturating_add(alarming_now);
                if self.alarm_cooldown == 0 {
                    self.alarms = self.alarms.saturating_add(1);
                    self.alarm_cooldown = 240;
                    events.push(CapybaraEvent::Alarm {
                        count: alarming_now,
                    });
                }
            }
        }

        // Herd rotation: heat always soaks;
        // otherwise the herd grazes two
        // stretches and soaks one, and bright
        // day leans to the water.
        let soaking_rotation = self.heat_seeking
            || phase == SunPhase::Day
            || (self.ticks / 700).is_multiple_of(3);
        let anchor = self.herd_anchor(soaking_rotation);
        // Shared heading: the herd's mean
        // last step, for alignment scoring.
        let (mut heading_x, mut heading_y) = (0i32, 0i32);
        for capybara in &self.population {
            heading_x += i32::from(capybara.heading_x);
            heading_y += i32::from(capybara.heading_y);
        }

        // Lifecycle and herd behaviour.
        let mut adults_now = self
            .population
            .iter()
            .filter(|s| s.stage == CapybaraStage::Adult)
            .count();
        let mut newborns: Vec<Capybara> = Vec::new();
        let mut bolted_now = 0u32;
        for i in 0..self.population.len() {
            let mut capybara = self.population[i];
            capybara.age = capybara.age.saturating_add(1);
            capybara.alarm_cooldown_ind =
                capybara.alarm_cooldown_ind.saturating_sub(1);
            let idx = self.index(capybara.pos).unwrap_or(0);
            let roll = cell_hash(
                self.seed ^ self.ticks,
                capybara.pos.x,
                capybara.pos.y,
                0x0C50 + u64::try_from(i).unwrap_or(0),
            );
            // Freeze, then bolt: the bark
            // holds the herd still, then every
            // frozen body breaks for the water
            // at once, then settles.
            if capybara.freeze_ticks > 0 {
                capybara.freeze_ticks -= 1;
                if capybara.freeze_ticks == 0 {
                    capybara.flee_ticks = CAPYBARA_FLEE_TICKS;
                    capybara.behavior = CapybaraBehavior::Fleeing;
                    bolted_now = bolted_now.saturating_add(1);
                }
            } else if capybara.flee_ticks > 0 {
                capybara.flee_ticks -= 1;
                if capybara.flee_ticks == 0 {
                    capybara.alarm_cooldown_ind =
                        CAPYBARA_ALARM_COOLDOWN;
                    capybara.behavior = CapybaraBehavior::Resting;
                    self.settles = self.settles.saturating_add(1);
                    events.push(CapybaraEvent::Settled {
                        coat: capybara.coat,
                    });
                } else if self.ticks.is_multiple_of(2) {
                    let from = capybara.pos;
                    capybara.pos =
                        self.step_to_water(capybara.pos, head, fields);
                    if capybara.pos != from {
                        self.steps = self.steps.saturating_add(1);
                    }
                }
            }
            match capybara.stage {
                CapybaraStage::Pup => {
                    if capybara.age >= CAPYBARA_PUP_TICKS {
                        capybara.stage = CapybaraStage::Juvenile;
                        capybara.age = 0;
                    }
                },
                CapybaraStage::Juvenile => {
                    if capybara.age >= CAPYBARA_JUVENILE_TICKS
                        && adults_now < CAPYBARA_ADULT_CAP
                    {
                        capybara.stage = CapybaraStage::Adult;
                        capybara.age = 0;
                        adults_now += 1;
                        self.matured =
                            self.matured.saturating_add(1);
                        let witnessed =
                            manhattan(capybara.pos, head) <= 6;
                        let points = if witnessed {
                            self.witnessed =
                                self.witnessed.saturating_add(1);
                            capybara.coat.mature_points()
                        } else {
                            0
                        };
                        events.push(CapybaraEvent::Matured {
                            coat: capybara.coat,
                            witnessed,
                            points,
                        });
                    }
                },
                CapybaraStage::Adult => {},
            }
            // Behaviour: soak in the shallows,
            // graze a lawn in reach, else rest
            // with the herd. Birds perch only
            // on calm backs and clean as they
            // sit; soaking cleans too.
            if self.is_out(&capybara) {
                if self.soaking_at(capybara.pos, fields)
                    && (soaking_rotation
                        || capybara.parasites >= 6)
                {
                    capybara.behavior = CapybaraBehavior::Soaking;
                    if self.ticks.is_multiple_of(20) {
                        capybara.soak =
                            capybara.soak.saturating_add(1).min(9);
                        self.soaks = self.soaks.saturating_add(1);
                        if capybara.parasites > 0 {
                            capybara.parasites -= 1;
                        }
                    }
                } else if let Some((lawn_pos, _)) =
                    self.lawn_near(capybara.pos)
                {
                    capybara.behavior = CapybaraBehavior::Grazing;
                    if self.ticks.is_multiple_of(24) {
                        capybara.belly =
                            capybara.belly.saturating_add(1).min(9);
                        self.grazes = self.grazes.saturating_add(1);
                        if let Some(cell) = self
                            .index(lawn_pos)
                            .and_then(|at| self.lawns.get_mut(at))
                        {
                            *cell = cell.saturating_sub(1);
                        }
                        if self.lawn_at(lawn_pos)
                            < CAPYBARA_LAWN_THIN
                        {
                            self.lawn_thinnings =
                                self.lawn_thinnings
                                    .saturating_add(1);
                            events.push(
                                CapybaraEvent::LawnThinned {
                                    coat: capybara.coat,
                                },
                            );
                        }
                    }
                } else {
                    capybara.behavior = CapybaraBehavior::Resting;
                }
                // The mutualism: a bird settles
                // on a calm soaking or resting
                // adult and cleans it down.
                if capybara.bird_ticks > 0 {
                    capybara.bird_ticks -= 1;
                    if self.ticks.is_multiple_of(30)
                        && capybara.parasites > 0
                    {
                        capybara.parasites -= 1;
                        self.cleanings =
                            self.cleanings.saturating_add(1);
                    }
                } else if capybara.stage == CapybaraStage::Adult
                    && matches!(
                        capybara.behavior,
                        CapybaraBehavior::Soaking
                            | CapybaraBehavior::Resting
                    )
                    && roll.is_multiple_of(240)
                {
                    capybara.bird_ticks = 300;
                    self.bird_perchings =
                        self.bird_perchings.saturating_add(1);
                    events.push(CapybaraEvent::BirdPerched {
                        coat: capybara.coat,
                    });
                }
                // Herd movement: one scored step
                // every few ticks (see
                // `step_with_herd`). A contented
                // grazer or soaker mostly stays;
                // pups always trail the adults.
                let content = matches!(
                    capybara.behavior,
                    CapybaraBehavior::Grazing
                        | CapybaraBehavior::Soaking
                );
                let offset = u64::try_from(i).unwrap_or(0)
                    % CAPYBARA_STEP_TICKS;
                if (self.ticks + offset)
                    .is_multiple_of(CAPYBARA_STEP_TICKS)
                    && (!content || roll.is_multiple_of(4))
                {
                    let from = capybara.pos;
                    capybara.pos = self.step_with_herd(
                        &capybara,
                        anchor,
                        (heading_x, heading_y),
                        fields,
                        roll,
                    );
                    if capybara.pos != from {
                        self.steps = self.steps.saturating_add(1);
                        capybara.heading_x = i8::try_from(
                            i32::from(capybara.pos.x)
                                - i32::from(from.x),
                        )
                        .unwrap_or(0);
                        capybara.heading_y = i8::try_from(
                            i32::from(capybara.pos.y)
                                - i32::from(from.y),
                        )
                        .unwrap_or(0);
                    }
                }
                if capybara.stage == CapybaraStage::Adult
                    && self.soaking_at(capybara.pos, fields)
                    && roll.is_multiple_of(900)
                {
                    self.lay_trace(capybara.pos, 9);
                }
                // A female pups on the bank in
                // breeding season, near the
                // water and the herd: the pup
                // inherits her coat and rank.
                if capybara.stage == CapybaraStage::Adult
                    && !capybara.male
                    && self.breeding_season()
                    && self.spring_at(capybara.pos)
                        >= CAPYBARA_SPRING_MIN
                    && roll.is_multiple_of(800)
                    && self.population.len() + newborns.len()
                        < CAPYBARA_POPULATION_CAP
                    && !self.population.iter().any(|other| {
                        other.stage == CapybaraStage::Pup
                            && manhattan(other.pos, capybara.pos)
                                < 5
                    })
                {
                    newborns.push(Capybara {
                        pos: capybara.pos,
                        coat: capybara.coat,
                        stage: CapybaraStage::Pup,
                        male: roll & 1 == 0,
                        rank: capybara.rank,
                        ..Capybara::default()
                    });
                    self.births = self.births.saturating_add(1);
                    events.push(CapybaraEvent::Born {
                        coat: capybara.coat,
                    });
                }
                let _ = idx;
            }
            self.population[i] = capybara;
        }
        if bolted_now > 0 {
            self.bolts = self.bolts.saturating_add(1);
            events.push(CapybaraEvent::Bolted {
                count: bolted_now,
            });
        }
        self.population.extend(newborns);
        // Departures: old adults leave the herd.
        self.population.retain(|s| {
            s.stage != CapybaraStage::Adult
                || s.age < CAPYBARA_ADULT_TICKS
        });
        self.refresh_herd_metrics();

        // Counts and the herd gathering.
        self.pups = 0;
        self.juveniles = 0;
        self.adults = 0;
        self.out_count = 0;
        self.grazing_count = 0;
        self.soaking_count = 0;
        self.alarmed_count = 0;
        self.birds = 0;
        let mut parasite_sum = 0u32;
        let mut parasite_n = 0u32;
        for capybara in &self.population {
            match capybara.stage {
                CapybaraStage::Pup => self.pups += 1,
                CapybaraStage::Juvenile => self.juveniles += 1,
                CapybaraStage::Adult => self.adults += 1,
            }
            if self.is_out(capybara) {
                self.out_count += 1;
            }
            match capybara.behavior {
                CapybaraBehavior::Grazing => {
                    self.grazing_count += 1;
                },
                CapybaraBehavior::Soaking => {
                    self.soaking_count += 1;
                },
                CapybaraBehavior::Frozen
                | CapybaraBehavior::Fleeing => {
                    self.alarmed_count += 1;
                },
                CapybaraBehavior::Resting => {},
            }
            if capybara.bird_ticks > 0 {
                self.birds += 1;
            }
            if capybara.stage == CapybaraStage::Adult {
                parasite_sum += u32::from(capybara.parasites);
                parasite_n += 1;
            }
        }
        self.mean_parasites =
            parasite_sum.checked_div(parasite_n).unwrap_or(0);
        if self.out_count >= CAPYBARA_GATHERING_MIN
            && self.cohesion >= CAPYBARA_COHESION_MIN
            && self.gathering_cooldown == 0
        {
            self.gatherings = self.gatherings.saturating_add(1);
            self.gathering_cooldown = CAPYBARA_GATHERING_COOLDOWN;
            events.push(CapybaraEvent::Gathering {
                out_count: self.out_count,
                cohesion: self.cohesion,
            });
        }
        if self.activity < 150 && self.was_out && self.adults > 0 {
            self.torpors = self.torpors.saturating_add(1);
            events.push(CapybaraEvent::Torpor {
                count: self.adults,
            });
        }
        self.was_out = out && self.out_count > 0;

        // The settled bout: a cohesive herd
        // grazing or soaking together builds
        // it; a quiet witness three to seven
        // cells from the centroid earns the
        // payout when it completes. Alarm
        // resets both counters (above), so
        // crowding can never be farmed.
        self.watching = false;
        let settled = self.out_count >= 3
            && self.cohesion >= CAPYBARA_COHESION_MIN
            && self.grazing_count + self.soaking_count >= 3
            && self.alarmed_count == 0;
        if settled {
            self.settle_ticks = self.settle_ticks.saturating_add(1);
            let dist = manhattan(self.centroid, head);
            if !sprinting && (3..=7).contains(&dist) {
                self.watch_ticks = self
                    .watch_ticks
                    .saturating_add(1)
                    .min(CAPYBARA_WATCH_TICKS * 2);
                self.watching = true;
            }
            if self.settle_ticks >= CAPYBARA_BOUT_TICKS {
                self.settle_ticks = 0;
                self.bouts = self.bouts.saturating_add(1);
                let leader_coat = self
                    .leader()
                    .map_or(CapybaraCoat::Russet, |l| l.coat);
                if self.watch_ticks >= CAPYBARA_WATCH_TICKS
                    && self.bout_gate == 0
                {
                    self.bout_gate = CAPYBARA_PAID_COOLDOWN;
                    let dusk_bonus = u32::from(
                        self.phase == SunPhase::Dusk
                            && self.activity >= 850,
                    ) * 4;
                    let points = CAPYBARA_BOUT_POINTS
                        + leader_coat.bout_points()
                        + self.out_count.min(8).saturating_sub(1)
                        + self.birds.min(4) * 2
                        + dusk_bonus;
                    self.witnessed_bouts =
                        self.witnessed_bouts.saturating_add(1);
                    self.bout_points =
                        self.bout_points.saturating_add(points);
                    events.push(CapybaraEvent::BoutWitnessed {
                        coat: leader_coat,
                        out_count: self.out_count,
                        birds: self.birds,
                        points,
                        total: self.witnessed_bouts,
                    });
                } else {
                    events.push(CapybaraEvent::Bout {
                        coat: leader_coat,
                    });
                }
                self.watch_ticks = 0;
            }
        } else {
            self.settle_ticks = 0;
            self.watch_ticks = 0;
        }

        // Traces fade slowly; a rested lawn
        // (no grazer on or beside it) grows
        // back. Springs do not spread.
        if self.ticks.is_multiple_of(120) {
            for idx in 0..self.cells() {
                let lawn = self.lawns.get(idx).copied().unwrap_or(0);
                if lawn == 0 || lawn >= CAPYBARA_MAX {
                    continue;
                }
                if self.habitat.get(idx).copied().unwrap_or(0) < 3 {
                    continue;
                }
                let point = self.point_of(idx);
                let grazed = self.population.iter().any(|s| {
                    s.behavior == CapybaraBehavior::Grazing
                        && manhattan(s.pos, point) <= 1
                });
                if !grazed
                    && let Some(cell) = self.lawns.get_mut(idx)
                {
                    *cell = cell.saturating_add(1);
                }
            }
        }
        if self.ticks.is_multiple_of(256) {
            for cell in &mut self.traces {
                *cell = cell.saturating_sub(1);
            }
        }
        self.lawn_cells = 0;
        for &cell in &self.lawns {
            if cell >= CAPYBARA_LAWN_GRAZE_MIN {
                self.lawn_cells = self.lawn_cells.saturating_add(1);
            }
        }
        self.spring_cells = 0;
        for &cell in &self.springs {
            if cell >= CAPYBARA_SPRING_MIN {
                self.spring_cells =
                    self.spring_cells.saturating_add(1);
            }
        }
        self.trace_cells = 0;
        for &cell in &self.traces {
            if cell >= 3 {
                self.trace_cells = self.trace_cells.saturating_add(1);
            }
        }
        self.head_trace = self.trace_at(head);
        if self.head_trace >= CAPYBARA_TRACE_MIN {
            self.trace_ticks = self.trace_ticks.saturating_add(1);
            if !self.was_on_trace {
                events.push(CapybaraEvent::TraceHit {
                    strength: self.head_trace,
                });
            }
            self.was_on_trace = true;
        } else {
            self.was_on_trace = false;
        }
        self.head_lawn = self.lawn_at(head);
        if self.head_lawn >= CAPYBARA_LAWN_GRAZE_MIN {
            self.lawn_ticks = self.lawn_ticks.saturating_add(1);
        }
        self.head_spring = self.spring_at(head);
        if self.head_spring >= CAPYBARA_SPRING_MIN {
            self.spring_ticks = self.spring_ticks.saturating_add(1);
        }
        self.peak_adults = self.peak_adults.max(self.adults);
        self.peak_out = self.peak_out.max(self.out_count);
        self.peak_grazing = self.peak_grazing.max(self.grazing_count);
        self.peak_soaking = self.peak_soaking.max(self.soaking_count);
        self.peak_alarmed = self.peak_alarmed.max(self.alarmed_count);
        self.peak_population = self.peak_population.max(
            u32::try_from(self.population.len()).unwrap_or(0),
        );
        events
    }

    /// One herd-scored step: cohesion toward
    /// the centroid, alignment with the
    /// shared heading, attraction to the
    /// leader's anchor, separation from an
    /// occupied cell (a subordinate yields
    /// it outright), bank quality, and a
    /// hash jitter so the herd does not
    /// move in lockstep. Pups instead trail
    /// the nearest adult. Never into flame
    /// or deep water.
    #[expect(
        clippy::too_many_lines,
        reason = "one scored herd step: cohesion, alignment, separation"
    )]
    fn step_with_herd(
        &mut self,
        capybara: &Capybara,
        anchor: Point,
        heading: (i32, i32),
        fields: &CapybaraFields<'_>,
        roll: u64,
    ) -> Point {
        let from = capybara.pos;
        // Pups trail the nearest adult and
        // stay within two cells of it.
        let mother = if capybara.stage == CapybaraStage::Pup {
            self.population
                .iter()
                .filter(|s| s.stage == CapybaraStage::Adult)
                .min_by_key(|s| manhattan(s.pos, from))
                .map(|s| s.pos)
        } else {
            None
        };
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
            if CapybaraFields::get(fields.flame, idx) > 0
                || CapybaraFields::get(fields.depth, idx) >= 4
            {
                continue;
            }
            let jitter =
                i64::try_from((roll >> (step * 7)) % 5)
                    .unwrap_or(0);
            // Cohesion: stay with the herd.
            let cohesion = -i64::from(manhattan(
                point,
                self.centroid,
            )) * 6;
            // Alignment: step with the shared
            // heading, not against it.
            let alignment = i64::from(
                dx * heading.0.signum() + dy * heading.1.signum(),
            ) * 3;
            // Anchor attraction: the leader's
            // lawn or spring draws the herd.
            let anchor_pull =
                -i64::from(manhattan(point, anchor)) * 2;
            // Separation: an occupied cell is
            // poor going, and a subordinate
            // yields it to a higher rank.
            let mut separation = 0i64;
            let mut occupants = self
                .population
                .iter()
                .filter(|other| other.pos == point)
                .count();
            if point == from {
                // Do not count ourselves.
                occupants = occupants.saturating_sub(1);
            }
            if occupants > 0 {
                separation -=
                    14 * i64::try_from(occupants).unwrap_or(1);
                if self.population.iter().any(|other| {
                    other.pos == point
                        && other.rank > capybara.rank
                }) {
                    // A subordinate yields the cell.
                    separation -= 24;
                }
            }
            let bank =
                i64::from(Self::habitat_of(fields, idx)) * 2
                    + i64::from(self.lawn_at(point))
                    + i64::from(self.spring_at(point));
            let mut score = cohesion
                + alignment
                + anchor_pull
                + separation
                + bank
                + jitter;
            if let Some(mother_pos) = mother {
                // A pup's world is its mother:
                // trailing her outweighs the rest.
                score +=
                    -i64::from(manhattan(point, mother_pos)) * 16;
            }
            if score > best_score {
                best_score = score;
                best = point;
            }
        }
        if best != from
            && self.population.iter().any(|other| {
                other.pos == best && other.rank > capybara.rank
            })
        {
            self.yields = self.yields.saturating_add(1);
        }
        best
    }

    /// One bolting step toward the water
    /// (and away from the head): capybaras
    /// escape into the shallows, where only
    /// eyes and nostrils show. Never flame.
    fn step_to_water(
        &self,
        from: Point,
        head: Point,
        fields: &CapybaraFields<'_>,
    ) -> Point {
        let mut best = from;
        let mut best_score = i64::MIN;
        for (dx, dy) in [(0i32, 0i32), (1, 0), (-1, 0), (0, 1), (0, -1)] {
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
            if CapybaraFields::get(fields.flame, idx) > 0 {
                continue;
            }
            let score = i64::from(self.spring_at(point)) * 4
                + i64::from(CapybaraFields::get(fields.depth, idx))
                    * 3
                + i64::from(manhattan(point, head)) * 2;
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
            return "huddled in torpor";
        }
        if self.torpor_recovery > 0 && self.activity <= 100 {
            return "torpor recovery";
        }
        if self.activity < 150 {
            return "resting on the bank";
        }
        if self.alarmed_count > 0 {
            return "alarm bark, herd frozen";
        }
        if self.watching && self.settle_ticks > 0 {
            return "settled bout under your watch";
        }
        if self.heat_seeking && self.soaking_count > 0 {
            return "soaking out the heat";
        }
        if self.soaking_count >= 3 {
            return "soaking together";
        }
        if self.grazing_count >= 3 {
            return "grazing the lawn together";
        }
        if self.out_count >= CAPYBARA_GATHERING_MIN {
            return "herd together on the bank";
        }
        if self.out_count > 0 {
            return "out on the riverbank";
        }
        "waiting for dusk"
    }

    /// Board glyph at a cell: alarm freeze
    /// (`!`) over bolt (`»`) over bird-perched
    /// (`▣`) over soaking (`◒`) over adult
    /// (`▬`) over juvenile (`▭`) over pup
    /// (`▪`) over spring (`≈`) over lawn
    /// (`♣`) over mud trace (`∿`).
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(s) = self.at(point) {
            if s.freeze_ticks > 0 {
                return Some('!');
            }
            if s.flee_ticks > 0 {
                return Some('»');
            }
            if s.bird_ticks > 0 {
                return Some('▣');
            }
            if s.behavior == CapybaraBehavior::Soaking {
                return Some('◒');
            }
            return Some(match s.stage {
                CapybaraStage::Adult => '▬',
                CapybaraStage::Juvenile => '▭',
                CapybaraStage::Pup => '▪',
            });
        }
        if self.spring_at(point) >= CAPYBARA_SPRING_MIN {
            return Some('≈');
        }
        if self.lawn_at(point) >= CAPYBARA_LAWN_GRAZE_MIN {
            return Some('♣');
        }
        if self.trace_at(point) >= CAPYBARA_TRACE_MIN {
            return Some('∿');
        }
        None
    }

    /// The colour a capybara actually shows:
    /// wet and dark while soaking, pale with
    /// alarm while frozen.
    fn shown_color(capybara: &Capybara) -> (u8, u8, u8) {
        let (r, g, b) = capybara.coat.color();
        if capybara.freeze_ticks > 0 {
            return (
                r.saturating_add(60),
                g.saturating_add(55),
                b.saturating_add(50),
            );
        }
        if capybara.behavior == CapybaraBehavior::Soaking {
            // u16 math: bright coats overflow u8 when doubled.
            let dim = |c: u8| u8::try_from(u16::from(c) * 2 / 3).unwrap_or(u8::MAX);
            return (dim(r), dim(g), dim(b));
        }
        (r, g, b)
    }

    /// Glyph colour (r, g, b) at a cell.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(s) = self.at(point) {
            return Some(Self::shown_color(&s));
        }
        if self.spring_at(point) >= CAPYBARA_SPRING_MIN {
            return Some((90, 150, 170));
        }
        if self.lawn_at(point) >= CAPYBARA_LAWN_GRAZE_MIN {
            return Some((110, 170, 80));
        }
        if self.trace_at(point) >= CAPYBARA_TRACE_MIN {
            return Some((140, 115, 85));
        }
        None
    }

    /// Web/screenshot wash: shown colour
    /// over a capybara (darker wet, paler
    /// alarmed), spring blue, lawn green.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        if let Some(s) = self.at(point) {
            if s.freeze_ticks > 0 || s.flee_ticks > 0 {
                return Some((Self::shown_color(&s), 0.55));
            }
            let alpha = match s.stage {
                CapybaraStage::Adult => 0.42,
                CapybaraStage::Juvenile => 0.32,
                CapybaraStage::Pup => 0.24,
            };
            return Some((Self::shown_color(&s), alpha));
        }
        let spring = self.spring_at(point);
        if spring >= 3 {
            return Some((
                (90, 150, 170),
                f32::from(spring).mul_add(0.04, 0.04),
            ));
        }
        let lawn = self.lawn_at(point);
        if lawn >= 3 {
            return Some((
                (110, 170, 80),
                f32::from(lawn).mul_add(0.04, 0.04),
            ));
        }
        let trace = self.trace_at(point);
        if trace >= 3 {
            return Some((
                (140, 115, 85),
                f32::from(trace).mul_add(0.03, 0.04),
            ));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "capybara {} · {} adult · {} out · {} grazing · {} soaking · {} alarmed · {} juvenile · {} pup · cohesion {} · {} bird(s) [F16]",
            self.display_state(),
            self.adults,
            self.out_count,
            self.grazing_count,
            self.soaking_count,
            self.alarmed_count,
            self.juveniles,
            self.pups,
            self.cohesion,
            self.birds,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.witnessed_bouts >= 2 && self.gatherings >= 1 {
            "Herd Keeper"
        } else if self.witnessed_bouts >= 2 {
            "Bout Witness"
        } else if self.witnessed_bouts >= 1
            || self.bird_perchings >= 2
        {
            "Bank Watcher"
        } else if self.gatherings >= 1 || self.matured >= 2 {
            "Herd Watcher"
        } else if self.matured >= 1 || self.births >= 1 {
            "Bank Spotter"
        } else {
            "Bank Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "capybara: {} matured ({} witnessed), {} birth(s), {} step(s), {} yield(s), {} gathering(s), {} bout(s) ({} witnessed +{} pts), {} alarm(s) ({} alarmed, {} bolt(s), {} settle(s)), {} bird perchings ({} cleanings), {} graze(s), {} soak(s), {} lawn thinning(s), {} torpor(s), {} trace tick(s), {} lawn tick(s), {} spring tick(s), peak {} adult / {} out / {} grazing / {} soaking / {} alarmed, peak cohesion {} — {}",
            self.matured,
            self.witnessed,
            self.births,
            self.steps,
            self.yields,
            self.gatherings,
            self.bouts,
            self.witnessed_bouts,
            self.bout_points,
            self.alarms,
            self.alarmed,
            self.bolts,
            self.settles,
            self.bird_perchings,
            self.cleanings,
            self.grazes,
            self.soaks,
            self.lawn_thinnings,
            self.torpors,
            self.trace_ticks,
            self.lawn_ticks,
            self.spring_ticks,
            self.peak_adults,
            self.peak_out,
            self.peak_grazing,
            self.peak_soaking,
            self.peak_alarmed,
            self.peak_cohesion,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// capybara fields if they are stale.
    pub fn ensure_capybara(&mut self) {
        self.ensure_axolotl();
        self.capybara
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the capybara marks (F16), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_capybara_view(&mut self) -> bool {
        self.ensure_capybara();
        let view = self.capybara.toggle_view();
        self.emit_audio(AudioEvent::Capybara {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Capybara,
            if view {
                format!(
                    "Capybara view on: {}, {} adult(s) ({} out, {} grazing, {} soaking, {} alarmed), {} juvenile(s), {} pup(s), cohesion {}, {} bird(s); witness the settled bout from three to seven cells off and it pays, crowding the herd raises the alarm bark and pays nothing",
                    self.capybara.display_state(),
                    self.capybara.adults,
                    self.capybara.out_count,
                    self.capybara.grazing_count,
                    self.capybara.soaking_count,
                    self.capybara.alarmed_count,
                    self.capybara.juveniles,
                    self.capybara.pups,
                    self.capybara.cohesion,
                    self.capybara.birds,
                )
            } else {
                "Capybara view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Capybara: herd marks {} (F16 toggles; the herd grazes and soaks as one cohesive body, crowding or sprinting past raises the alarm bark and bolts it for the water — witness the settled bout from three to seven cells off, never crowd the herd).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Capybara tick (see `capybara.rs`):
    /// the herd over the final flora and
    /// water. Runs after axolotl, before
    /// the Chronicle.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: every capybara event narrated"
    )]
    pub fn update_capybara(&mut self) {
        if self.state != GameState::Playing
            || !CapybaraEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_capybara();
        let head = self.snake.head();
        let depth = self.water.depth.clone();
        let density = self.flora.density.clone();
        let moisture = self.flora.moisture.clone();
        let flame = self.fire.flame.clone();
        let fields = CapybaraFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let events = self.capybara.on_tick(
            head,
            self.is_sprinting,
            self.shadow.sun().phase,
            self.season.front,
            &fields,
        );
        // Mud-wallow traces under the head
        // are soft going: a little stamina back.
        if self.capybara.head_trace >= CAPYBARA_TRACE_MIN {
            self.momentum.stamina =
                (self.momentum.stamina + 0.02).min(100.0);
        }
        for event in events {
            match event {
                CapybaraEvent::Matured {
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
                            format!("capybara +{points}"),
                            crate::color::Color::Yellow,
                        );
                    }
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 1,
                        detail: if witnessed { 15 } else { 4 },
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        if witnessed {
                            format!(
                                "A {} grew up beside you, +{points} points",
                                coat.name()
                            )
                        } else {
                            format!(
                                "A {} matured somewhere in the herd",
                                coat.name()
                            )
                        },
                    );
                },
                CapybaraEvent::Gathering {
                    out_count,
                    cohesion,
                } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 0,
                        detail: u8::try_from(out_count.min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "capybara HERD GATHERING".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "{out_count} capybaras hold together on the bank at once, cohesion {cohesion}"
                        ),
                    );
                },
                CapybaraEvent::BoutWitnessed {
                    coat,
                    out_count,
                    birds,
                    points,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 1,
                        detail: u8::try_from(total.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("capybara BOUT +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "You witnessed the {}'s herd settle and it paid, +{points} points ({out_count} out, {birds} bird(s) cleaning, {total} witnessed bout(s) this run)",
                            coat.name()
                        ),
                    );
                },
                CapybaraEvent::Bout { coat } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 4,
                        detail: coat.bark_note() % 15,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "The {}'s herd finished a settled bout on the bank",
                            coat.name()
                        ),
                    );
                },
                CapybaraEvent::Alarm { count } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 2,
                        detail: u8::try_from(count.min(14))
                            .unwrap_or(14),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "capybara ALARM BARK".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "The alarm bark went up and {count} capybara(s) froze; crowding pays nothing — witness the settled bout from three to seven cells off"
                        ),
                    );
                },
                CapybaraEvent::Bolted { count } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 2,
                        detail: 8,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "The freeze broke and {count} capybara(s) bolted for the water"
                        ),
                    );
                },
                CapybaraEvent::Settled { coat } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 5,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "The {} settled back onto the bank with the herd",
                            coat.name()
                        ),
                    );
                },
                CapybaraEvent::BirdPerched { coat } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 5,
                        detail: 10,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "A bird perched on the calm {} to clean its back",
                            coat.name()
                        ),
                    );
                },
                CapybaraEvent::LawnThinned { coat } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 4,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "The lawn ran thin under the {}'s herd; it moves on while the grass recovers",
                            coat.name()
                        ),
                    );
                },
                CapybaraEvent::TraceHit { strength } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 5,
                        detail: strength.min(14),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        "You crossed a mud-wallow trace; the soft bank is easy going"
                            .to_string(),
                    );
                },
                CapybaraEvent::Torpor { count } => {
                    self.emit_audio(AudioEvent::Capybara {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Capybara,
                        format!(
                            "{count} capybara(s) huddled down in torpor; frost shuts the herd down and recovery is long"
                        ),
                    );
                },
                CapybaraEvent::Born { .. } => {},
            }
        }
    }
}
