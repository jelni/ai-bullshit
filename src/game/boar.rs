//! Boar Engine: the soil finally has a
//! plough, and the thicket a sounder.
//!
//! Playtest evidence (2026-12-31, headless
//! autopilot): the board was full of resident
//! fauna — beaver, bat, otter, wolf, lynx,
//! bear, squirrel, mole, crane, and weasel all
//! working their grounds — but "boar" appeared
//! zero times. Nothing rooted up the soil,
//! nothing wallowed in mud or rubbed the mud
//! off on a tree, no sounder ran with striped
//! piglets in file behind the matriarch, and
//! nothing charged. The forest floor was
//! dug from below by the mole and hoarded
//! above by the squirrel, but never turned
//! over by a snout.
//!
//! The Boar Engine gives the land that sounder:
//!
//! * **A sounder and its sites.** A matriarch
//!   sow leads adult sows and yearlings between
//!   a farrowing nest and a resting thicket on
//!   dry covered ground, a mud wallow near
//!   water, and rubbing trees. Six feeding
//!   grounds — oak mast, beech mast, root
//!   meadow, reed bed, orchard windfall, and
//!   earthworm pasture — are scored from flora,
//!   terrain, and water, with the mast grounds
//!   scored from the Squirrel Engine's actual
//!   mast field and the worm pasture from the
//!   Mole Engine's actual worm field, one of
//!   each kind so no kind crowds out the rest.
//!   Worn trails connect nest, thicket, wallow,
//!   and grounds. Rooting disturbance, mud,
//!   rub sign, trail wear, scent, and hoof
//!   tracks are real per-cell fields that rise
//!   and decay at different rates.
//! * **Rooting turns the soil for real.** A
//!   rooted cell is queued to the Flora Engine:
//!   density dips at once where the snouts have
//!   torn the turf, then enriched regrowth
//!   arrives later on the turned, manured soil,
//!   denser than what was torn. Wallowing
//!   spreads mud outward from the wallow, and
//!   rubbing leaves mud and hair on the trees.
//! * **The year is the sounder's.** Spring
//!   farrows striped piglets — humbugs — hidden
//!   in the nest, then following in file all
//!   summer; autumn weans them onto the mast;
//!   winter disperses the young males and the
//!   solitary old boar joins for the rut,
//!   sharpening his tusks, foaming, and making
//!   mock charges. The sounder forages at dusk,
//!   night, and dawn, rests in the thicket by
//!   day, wallows through summer heat, and
//!   shelters from storm and gale.
//! * **It stands, and it charges.** A wolf pack
//!   close bunches the sounder with the piglets
//!   in the centre, standing its ground; a lone
//!   fox or lynx is scattered by a charge, and
//!   so is anything sprinting at the nest. The
//!   charge is telegraphed — pawing, foam, a
//!   grunt — before the rush. Quiet company in
//!   the watch ring witnesses the piglet file,
//!   the wallow-and-rub, and the charge defence;
//!   standing on fresh rooting reads the sign;
//!   following a worn trail pays by span; and
//!   touring every ground in one outing latches
//!   the round.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always
//! founds the same sounder, in terminal, web,
//! screenshot, and replay. No RNG stream is
//! consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Feeding grounds on the sounder's round.
pub const BOAR_GROUNDS: u32 = 6;
/// Sprinting head distance that alarms.
pub const BOAR_ALARM_RADIUS: u32 = 3;
/// Lone-predator distance that draws a charge.
pub const BOAR_CHARGE_RADIUS: u32 = 5;
/// Wolf-pack distance that bunches the sounder.
pub const BOAR_STAND_RADIUS: u32 = 8;
/// Ticks the charge is telegraphed before it
/// rushes: pawing ground, foam, a grunt.
pub const BOAR_TELEGRAPH_TICKS: u32 = 30;
/// Ticks between charge announcements.
pub const BOAR_CHARGE_COOLDOWN: u32 = 900;
/// Ticks hidden in cover post-scatter.
pub const BOAR_HIDE_TICKS: u32 = 70;
/// Watch ring: beyond alarm, within sight.
pub const BOAR_WATCH_MIN: u32 = 3;
pub const BOAR_WATCH_MAX: u32 = 10;
/// Points witnessing the piglet file pays.
pub const BOAR_PIGLET_POINTS: u32 = 15;
/// Points witnessing wallow-then-rub pays.
pub const BOAR_WALLOW_POINTS: u32 = 14;
/// Points witnessing a charge defence pays.
pub const BOAR_CHARGE_POINTS: u32 = 16;
/// Fresh rooting ticks reading takes.
pub const BOAR_SIGN_TICKS: u32 = 25;
/// Points standing on fresh rooting pays.
pub const BOAR_SIGN_POINTS: u32 = 8;
/// Rooting strength that counts as fresh.
pub const BOAR_SIGN_FRESH: u8 = 7;
/// Ticks until a verb can be kept again.
pub const BOAR_WITNESS_COOLDOWN: u32 = 600;
/// Trail wear that counts as a worn trail.
pub const BOAR_TRAIL_MIN: u8 = 4;
/// Trail cells a followed trail must span.
pub const BOAR_TRAIL_FOLLOW_MIN: u32 = 8;
/// Points completing the grounds tour.
pub const BOAR_TOUR_POINTS: u32 = 14;
/// How far from the thicket grounds reach.
pub const BOAR_TERRITORY_RADIUS: u32 = 30;
/// Ticks a wallow bout lasts.
pub const BOAR_WALLOW_TICKS: u32 = 90;
/// Ticks a rubbing bout lasts.
pub const BOAR_RUB_TICKS: u32 = 45;
/// Ticks spring piglets stay hidden in the
/// nest before they follow in file.
pub const BOAR_FARROW_TICKS: u32 = 240;
/// Ticks after rooted soil is torn before the
/// enriched regrowth is queued to Flora.
pub const BOAR_REGROWTH_TICKS: u32 = 900;
/// Mud coat that counts as properly caked.
pub const BOAR_MUD_CAKED: u32 = 60;
/// Ground kinds, one of each on the round.
pub const BOAR_GROUND_OAK: u8 = 0;
pub const BOAR_GROUND_BEECH: u8 = 1;
pub const BOAR_GROUND_ROOT_MEADOW: u8 = 2;
pub const BOAR_GROUND_REED: u8 = 3;
pub const BOAR_GROUND_ORCHARD: u8 = 4;
pub const BOAR_GROUND_WORM: u8 = 5;

/// What the sounder is doing right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BoarEngineState {
    /// No sounder founded yet.
    #[default]
    Searching,
    /// Lying up in the resting thicket.
    Resting,
    /// Travelling a worn trail in file.
    Travelling,
    /// Rooting a feeding ground, snouts down.
    Rooting,
    /// Wallowing in the mud.
    Wallowing,
    /// Rubbing mud and hair onto a tree.
    Rubbing,
    /// The matriarch alone at the nest.
    Farrowing,
    /// Bunched, piglets centred, standing.
    Standing,
    /// Pawing and foaming before the rush.
    Telegraphing,
    /// The charge itself.
    Charging,
    /// The old boar's winter rut display.
    Rutting,
    /// Sheltering from storm or gale.
    Sheltering,
    /// Scattered to cover by alarm.
    Scattered,
}

impl BoarEngineState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Searching => "searching for a thicket",
            Self::Resting => "lying up in the thicket",
            Self::Travelling => "travelling the trails in file",
            Self::Rooting => "rooting a feeding ground",
            Self::Wallowing => "wallowing in the mud",
            Self::Rubbing => "rubbing a tree",
            Self::Farrowing => "farrowing at the nest",
            Self::Standing => "bunched and standing its ground",
            Self::Telegraphing => "pawing and foaming, about to charge",
            Self::Charging => "charging",
            Self::Rutting => "the old boar in rut",
            Self::Sheltering => "sheltering from the weather",
            Self::Scattered => "scattered to cover",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Searching => "searching",
            Self::Resting => "resting",
            Self::Travelling => "travelling",
            Self::Rooting => "rooting",
            Self::Wallowing => "wallowing",
            Self::Rubbing => "rubbing",
            Self::Farrowing => "farrowing",
            Self::Standing => "standing",
            Self::Telegraphing => "telegraphing",
            Self::Charging => "charging",
            Self::Rutting => "rutting",
            Self::Sheltering => "sheltering",
            Self::Scattered => "scattered",
        }
    }
}

/// An individual's place in the sounder.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BoarRole {
    /// The matriarch; the sounder follows her.
    #[default]
    Matriarch,
    /// An adult sow of the sounder.
    Sow,
    /// A yearling, not yet dispersed.
    Yearling,
    /// This spring's striped piglet, a humbug.
    Piglet,
    /// The solitary old boar, here for the rut.
    OldBoar,
}

impl BoarRole {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Matriarch => "matriarch",
            Self::Sow => "sow",
            Self::Yearling => "yearling",
            Self::Piglet => "piglet",
            Self::OldBoar => "old boar",
        }
    }
}

/// What one boar is up to this tick.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BoarMood {
    /// Lying up in thicket or nest.
    #[default]
    Resting,
    /// On the trail, in file.
    Travelling,
    /// Snout down, turning soil.
    Rooting,
    /// Rolling in the wallow.
    Wallowing,
    /// Shoulder to a rubbing tree.
    Rubbing,
    /// A piglet trotting in file.
    Following,
    /// Hidden in the nest or cover.
    Hidden,
    /// Bunched in the defensive stand.
    Standing,
    /// Pawing, foaming, telegraphing.
    Telegraphing,
    /// Rushing the threat.
    Charging,
    /// Tusk-sharpening, mock-charging.
    Rutting,
}

/// One boar: where it is, its role, and
/// whether it is out on the board at all.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Boar {
    pub role: BoarRole,
    pub mood: BoarMood,
    pub pos: Point,
    /// On the board right now.
    pub present: bool,
    /// Hidden (nest, thicket cover).
    pub hidden: bool,
    /// Ticks left in the current bout.
    pub busy_ticks: u32,
    /// Targets picked this run (hash salt).
    pub picks: u32,
}

impl Default for Boar {
    fn default() -> Self {
        Self {
            role: BoarRole::Matriarch,
            mood: BoarMood::Resting,
            pos: Point::default(),
            present: false,
            hidden: true,
            busy_ticks: 0,
            picks: 0,
        }
    }
}

/// The landscape fields one boar tick reads.
/// All slices are row-major board cells;
/// short slices read as neutral.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoarFields<'a> {
    /// Flora density per cell (cover, forage).
    pub flora: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell (dry ground).
    pub level: &'a [u8],
    /// Ice/snow thickness per cell (Frost).
    pub ice: &'a [u8],
    /// Water depth per cell (wallow, reeds).
    pub depth: &'a [u8],
    /// Mast per cell, from the Squirrel
    /// Engine's actual mast field.
    pub mast: &'a [u8],
    /// Worms per cell, from the Mole Engine's
    /// actual worm field.
    pub worms: &'a [u8],
    /// Soil moisture per cell, from the Mole
    /// Engine: soft soil roots easily.
    pub moisture: &'a [u8],
}

impl BoarFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8, u8, u8, u8, u8) {
        (
            self.flora.get(idx).copied().unwrap_or(0),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.ice.get(idx).copied().unwrap_or(0),
            self.depth.get(idx).copied().unwrap_or(0),
            self.mast.get(idx).copied().unwrap_or(0),
            self.worms.get(idx).copied().unwrap_or(0),
            self.moisture.get(idx).copied().unwrap_or(4),
        )
    }

    /// Nest/thicket quality of a cell: dry,
    /// thickly covered, mid ground a sounder
    /// can lie up in unseen; flame, deep water,
    /// and thick ice hold no nest.
    fn cover_score(&self, idx: usize) -> u32 {
        let (flora, flame, level, ice, depth, ..) = self.at(idx);
        if flame > 0 || depth >= 2 || ice >= 4 {
            return 0;
        }
        let dry = u32::from(depth == 0) * 40;
        let bank = 40u32.saturating_sub(
            u32::from(level.abs_diff(6)) * 5,
        );
        dry + bank + u32::from(flora) * 11
    }

    /// Wallow quality: shallow water or damp
    /// low ground a sounder can churn to mud,
    /// with cover nearby to lie in after.
    fn wallow_score(&self, idx: usize) -> u32 {
        let (flora, flame, level, ice, depth, ..) = self.at(idx);
        if flame > 0 || ice >= 4 || depth >= 4 {
            return 0;
        }
        let water = match depth {
            1 => 90,
            2 => 60,
            0 => 30,
            _ => 20,
        };
        let low = 30u32.saturating_sub(u32::from(level) * 3);
        water + low + u32::from(flora) * 6
    }

    /// Rubbing-tree quality: a sturdy tree in
    /// cover on dry ground near the trails.
    fn rub_score(&self, idx: usize) -> u32 {
        let (flora, flame, _level, ice, depth, ..) = self.at(idx);
        if flame > 0 || depth >= 2 || ice >= 4 {
            return 0;
        }
        u32::from(flora) * 13 + u32::from(depth == 0) * 30
    }

    /// Feeding quality of a cell for a ground
    /// kind. Oak and beech mast are scored from
    /// the mast the squirrels actually see, the
    /// worm pasture from the moles' worms, the
    /// root meadow wants soft moist turf, the
    /// reed bed shallows, the orchard cover on
    /// gentle ground where windfalls lie.
    fn ground_score(&self, idx: usize, kind: u8) -> u32 {
        let (flora, flame, level, ice, depth, mast, worms, moisture) =
            self.at(idx);
        if flame > 0 || ice >= 4 || depth >= 4 {
            return 0;
        }
        match kind {
            BOAR_GROUND_OAK => {
                u32::from(mast) * 26
                    + u32::from(flora) * 7
                    + u32::from(depth == 0) * 20
            },
            BOAR_GROUND_BEECH => {
                u32::from(mast) * 20
                    + u32::from(flora) * 10
                    + u32::from(level) * 3
                    + u32::from(depth == 0) * 15
            },
            BOAR_GROUND_ROOT_MEADOW => {
                let turf = 40u32.saturating_sub(
                    u32::from(level.abs_diff(5)) * 5,
                );
                u32::from(flora) * 9
                    + u32::from(moisture) * 8
                    + turf
                    + u32::from(depth == 0) * 15
            },
            BOAR_GROUND_REED => {
                let water = match depth {
                    1 => 85,
                    2 => 60,
                    0 => 25,
                    _ => 15,
                };
                water + u32::from(flora) * 8
            },
            BOAR_GROUND_ORCHARD => {
                let gentle = 40u32.saturating_sub(
                    u32::from(level.abs_diff(4)) * 5,
                );
                u32::from(flora) * 11 + gentle
                    + u32::from(depth == 0) * 20
            },
            _ => {
                // Worm pasture: the moles' worms,
                // in moist soil a snout can turn.
                u32::from(worms) * 24
                    + u32::from(moisture) * 7
                    + u32::from(flora) * 5
                    + u32::from(depth == 0) * 15
            },
        }
    }
}

/// Whether the sounder is out in this weather:
/// storm and gale send it to the thicket;
/// rain, fog, frost, and snowfall it roots
/// through — rain softens the soil for it.
#[must_use]
pub const fn boar_forages(front: Front) -> bool {
    !matches!(front, Front::Storm | Front::Gale)
}

/// Activity permille by sun phase: a
/// crepuscular and nocturnal forager, busiest
/// at dusk and through the night, lying up
/// through the bright day.
#[must_use]
pub const fn boar_activity(phase: SunPhase) -> u32 {
    match phase {
        SunPhase::Dusk => 1000,
        SunPhase::Night => 900,
        SunPhase::Dawn => 800,
        SunPhase::Day => 200,
    }
}

/// Name of a feeding ground kind.
#[must_use]
pub const fn boar_ground_name(kind: u8) -> &'static str {
    match kind {
        BOAR_GROUND_OAK => "oak mast",
        BOAR_GROUND_BEECH => "beech mast",
        BOAR_GROUND_ROOT_MEADOW => "root meadow",
        BOAR_GROUND_REED => "reed bed",
        BOAR_GROUND_ORCHARD => "orchard windfall",
        _ => "earthworm pasture",
    }
}

/// What rooting at a ground kind turns up.
#[must_use]
pub const fn boar_food_name(kind: u8) -> &'static str {
    match kind {
        BOAR_GROUND_OAK => "acorns",
        BOAR_GROUND_BEECH => "beechnuts",
        BOAR_GROUND_ROOT_MEADOW => "roots and bulbs",
        BOAR_GROUND_REED => "reed rhizomes",
        BOAR_GROUND_ORCHARD => "windfall fruit",
        _ => "earthworms",
    }
}

/// Points for following a worn trail: span,
/// plus deepest wear trusted, capped so one
/// trail cannot outpay a level.
#[must_use]
pub const fn boar_trail_points(cells: u32, peak_wear: u8) -> u32 {
    let points = cells / 2 + peak_wear as u32;
    if points > 30 { 30 } else { points }
}

/// Sounder shape for a seed and season:
/// (adult sows including the matriarch,
/// yearlings, piglets, old boar present).
///
/// Spring farrows the humbugs; summer they
/// follow in file; autumn weans them onto the
/// mast; winter disperses the young males and
/// the solitary old boar joins for the rut,
/// last spring's piglets now yearlings.
#[must_use]
pub const fn boar_sounder(
    seed: u64,
    season: Season,
) -> (u8, u8, u8, bool) {
    let litter = 4 + (hash(seed, 131) % 3) as u8;
    match season {
        Season::Spring | Season::Summer | Season::Autumn => {
            (3, 2, litter, false)
        },
        Season::Winter => (3, 3, 0, true),
    }
}

/// Rooting success permille for one bout:
/// food stock and soft moist soil help, hard
/// dry or frozen soil and a rooted-out ground
/// hurt; mast grounds peak in autumn, when
/// the fall is on the ground.
#[must_use]
pub const fn boar_root_chance(
    kind: u8,
    food_stock: u32,
    moisture: u32,
    season: Season,
) -> u32 {
    let base = match kind {
        BOAR_GROUND_OAK | BOAR_GROUND_BEECH => {
            if matches!(season, Season::Autumn) {
                620
            } else {
                380
            }
        },
        BOAR_GROUND_WORM => 520,
        BOAR_GROUND_REED => 460,
        _ => 500,
    };
    let food = if food_stock > 80 { 80 } else { food_stock };
    let moist = if moisture > 9 { 9 } else { moisture };
    let chance = base + food * 3 + moist * 22;
    if chance > 940 { 940 } else { chance }
}

/// Heat load a summer midday puts on the
/// sounder, and how much a wallow sheds:
/// boars cannot sweat, so mud is the cooling.
#[must_use]
pub const fn boar_heat_rate(
    phase: SunPhase,
    season: Season,
    front: Front,
) -> u32 {
    let mut rate = match (season, phase) {
        (Season::Summer, SunPhase::Day) => 3,
        (Season::Summer, _)
        | (Season::Spring, SunPhase::Day) => 1,
        _ => 0,
    };
    if matches!(front, Front::Heatwave) {
        rate += 3;
    }
    rate
}

fn manhattan(a: Point, b: Point) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y))
}

/// Deterministic seed+index hash, the
/// sounder's only dice: same ground, same
/// nest, same litter size, same rooting luck.
const fn hash(seed: u64, idx: usize) -> u64 {
    let mut h = seed ^ (idx as u64).wrapping_mul(0x9E37_79B9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    h
}

/// Something the boar engine wants
/// announced or applied to a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoarEvent {
    /// The sounder claimed its sites.
    Founded { grounds: u32 },
    /// Striped piglets were farrowed.
    PigletsBorn { piglets: u32 },
    /// The piglets left the nest in file.
    PigletsFollowing { piglets: u32 },
    /// The piglets were weaned onto mast.
    Weaned { piglets: u32 },
    /// A young male dispersed in winter.
    Dispersed { dispersals: u32 },
    /// The old boar joined for the rut.
    BoarJoined { ruts: u64 },
    /// The old boar left after the rut.
    BoarLeft { departures: u32 },
    /// A rooting bout began at a ground.
    RootBout { ground: u8, bouts: u64 },
    /// A bout turned up food.
    Fed { ground: u8, feeds: u64 },
    /// The sounder went to the wallow.
    Wallow { wallows: u64 },
    /// A rubbing tree was worked.
    Rubbed { rubs: u64 },
    /// The rut display: tusks, foam, mock charge.
    RutDisplay { displays: u64 },
    /// The sounder bunched and stood.
    SounderStand { stands: u32 },
    /// A charge was telegraphed.
    ChargeTelegraph { charges: u64 },
    /// The charge rushed the threat.
    Charge { charges: u64 },
    /// Quiet company witnessed the piglet file.
    PigletWitness { points: u32, total: u32 },
    /// Quiet company witnessed wallow-then-rub.
    WallowWitness { points: u32, total: u32 },
    /// Quiet company witnessed a charge defence.
    ChargeWitness { points: u32, total: u32 },
    /// Weather sent it to shelter.
    Sheltered { shelters: u32 },
    /// Alarm scattered it to cover.
    Scattered { alarms: u32 },
    /// Standing on fresh rooting, read.
    SignRead { points: u32, total: u32 },
    /// A worn trail followed and paid.
    TrailFollowed { points: u32, cells: u32, total: u32 },
    /// Every ground toured in one outing.
    GroundTour { points: u32, total: u32 },
    /// The sounder came home to the thicket.
    Returned { returns: u32 },
}

/// Activity codes for the sounder.
const ACT_REST: u8 = 0;
const ACT_TO_GROUND: u8 = 1;
const ACT_ROOT: u8 = 2;
const ACT_TO_WALLOW: u8 = 3;
const ACT_WALLOW: u8 = 4;
const ACT_TO_RUB: u8 = 5;
const ACT_RUB: u8 = 6;
const ACT_HOME: u8 = 7;
const ACT_FARROW: u8 = 8;
const ACT_STAND: u8 = 9;
const ACT_TELEGRAPH: u8 = 10;
const ACT_CHARGE: u8 = 11;
const ACT_RUT: u8 = 12;
const ACT_HIDDEN: u8 = 13;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus founded/hidden/weaned/tour latches, like neighbouring engines"
)]
#[serde(default)]
pub struct BoarEngine {
    /// Boar marks visible (F4 toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Whether the sounder has been founded.
    pub founded: bool,
    /// The farrowing nest cell.
    pub nest: Point,
    /// The resting thicket cell.
    pub thicket: Point,
    /// The mud wallow cell.
    pub wallow: Point,
    /// Rubbing trees around the sites.
    pub rub_trees: Vec<Point>,
    /// Feeding grounds, one of each kind.
    pub grounds: Vec<Point>,
    /// Ground kind each ground favours.
    pub ground_kinds: Vec<u8>,
    /// Food stock left at each ground.
    pub ground_food: Vec<u32>,
    /// The sounder itself.
    pub sounder: Vec<Boar>,
    /// Rooting disturbance 0..=9 per cell.
    pub rooting: Vec<u8>,
    /// Mud/wallow wetness 0..=9 per cell.
    pub mud: Vec<u8>,
    /// Rub sign (hair/mud) 0..=9 per cell.
    pub rub_sign: Vec<u8>,
    /// Trail wear 0..=9 per cell.
    pub trail: Vec<u8>,
    /// Scent freshness 0..=9 per cell.
    pub scent: Vec<u8>,
    /// Hoof tracks 0..=9 per cell.
    pub tracks: Vec<u8>,
    /// Rooted cells whose flora dip the game
    /// layer has not yet applied.
    pub pending_flora_dip: Vec<Point>,
    /// Turned cells whose enriched regrowth
    /// the game layer has not yet applied.
    pub pending_flora_boost: Vec<Point>,
    /// Cells a charge rushed, whose foxes the
    /// game layer has not yet bolted.
    pub pending_predator_scatter: Vec<Point>,
    /// Whether the fields are sized yet.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The sounder's state as of the last tick.
    pub state: BoarEngineState,
    /// Sounder present on the board last tick.
    pub present: u32,
    /// Sounder hunger 0..=100; drives rooting.
    pub hunger: u32,
    /// Sounder condition 0..=100.
    pub condition: u32,
    /// Mud coat 0..=100; caked after a wallow.
    pub mud_coat: u32,
    /// Heat load 0..=100; wallowing sheds it.
    pub heat: u32,
    /// Biting flies 0..=100; mud keeps them off.
    pub flies: u32,
    /// Season as of the last tick.
    pub season: Season,
    /// The matriarch's cell.
    pub center: Point,
    /// Whether the sounder is hidden in cover.
    pub hidden: bool,
    /// Whether piglets are following in file.
    pub piglets_following: bool,
    /// Whether this litter has been weaned.
    pub weaned: bool,
    /// Next ground on the round.
    pub ground_index: u32,
    /// Grounds visited this outing.
    pub grounds_visited: u32,
    /// Rooting freshness on the head cell.
    pub head_rooting: u8,
    /// Fresh rooting ticks kept standing.
    pub sign_ticks: u32,
    /// Trail cells spanned by the current
    /// following, and its peak wear.
    pub follow_cells: u32,
    pub follow_peak: u8,
    /// Feeding grounds visited this outing.
    pub tour_mask: u32,
    tour_done: bool,
    // Run ledger.
    pub ticks: u64,
    pub outings: u32,
    pub travels: u64,
    pub root_bouts: u64,
    pub rooted_cells: u64,
    pub feeds: u64,
    pub wallows: u64,
    pub rubs: u64,
    pub rut_displays: u64,
    pub stands: u32,
    pub charges: u64,
    pub mock_charges: u64,
    pub litters: u32,
    pub piglets_raised: u32,
    pub weanings: u32,
    pub dispersals: u32,
    pub boar_departures: u32,
    pub shelters: u32,
    pub alarms: u32,
    pub returns: u32,
    pub flora_dips: u64,
    pub flora_boosts: u64,
    pub peak_present: u32,
    pub piglet_witnesses: u32,
    pub piglet_points: u32,
    pub wallow_witnesses: u32,
    pub wallow_points: u32,
    pub charge_witnesses: u32,
    pub charge_points: u32,
    pub sign_reads: u32,
    pub sign_points: u32,
    pub trail_follows: u32,
    pub trail_points: u32,
    pub tours: u32,
    pub tour_points: u32,
    pub toggles: u32,
    prev_head: Option<Point>,
    prev_phase: SunPhase,
    prev_season: Option<Season>,
    phase_ticks: u32,
    season_ticks: u32,
    activity: u8,
    activity_ticks: u32,
    target: Point,
    target_ground: usize,
    move_timer: u32,
    root_bouts_here: u32,
    rest_timer: u32,
    farrow_timer: u32,
    charge_target: Point,
    charge_steps: u32,
    charge_witnessed: bool,
    wallow_seen_timer: u32,
    sign_cooldown: u32,
    alarm_cooldown: u32,
    witness_cooldown: u32,
    wallow_cooldown: u32,
    charge_cooldown: u32,
    stand_cooldown: u32,
    shelter_cooldown: u32,
    rut_cooldown: u32,
    path: Vec<Point>,
    regrowth: Vec<(Point, u32)>,
}

impl Default for BoarEngine {
    #[expect(
        clippy::too_many_lines,
        reason = "the whole ledger, zeroed in one place"
    )]
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            founded: false,
            nest: Point::default(),
            thicket: Point::default(),
            wallow: Point::default(),
            rub_trees: Vec::new(),
            grounds: Vec::new(),
            ground_kinds: Vec::new(),
            ground_food: Vec::new(),
            sounder: Vec::new(),
            rooting: Vec::new(),
            mud: Vec::new(),
            rub_sign: Vec::new(),
            trail: Vec::new(),
            scent: Vec::new(),
            tracks: Vec::new(),
            pending_flora_dip: Vec::new(),
            pending_flora_boost: Vec::new(),
            pending_predator_scatter: Vec::new(),
            generated: false,
            head: Point::default(),
            state: BoarEngineState::Searching,
            present: 0,
            hunger: 50,
            condition: 60,
            mud_coat: 0,
            heat: 0,
            flies: 20,
            season: Season::Spring,
            center: Point::default(),
            hidden: true,
            piglets_following: false,
            weaned: false,
            ground_index: 0,
            grounds_visited: 0,
            head_rooting: 0,
            sign_ticks: 0,
            follow_cells: 0,
            follow_peak: 0,
            tour_mask: 0,
            tour_done: false,
            ticks: 0,
            outings: 0,
            travels: 0,
            root_bouts: 0,
            rooted_cells: 0,
            feeds: 0,
            wallows: 0,
            rubs: 0,
            rut_displays: 0,
            stands: 0,
            charges: 0,
            mock_charges: 0,
            litters: 0,
            piglets_raised: 0,
            weanings: 0,
            dispersals: 0,
            boar_departures: 0,
            shelters: 0,
            alarms: 0,
            returns: 0,
            flora_dips: 0,
            flora_boosts: 0,
            peak_present: 0,
            piglet_witnesses: 0,
            piglet_points: 0,
            wallow_witnesses: 0,
            wallow_points: 0,
            charge_witnesses: 0,
            charge_points: 0,
            sign_reads: 0,
            sign_points: 0,
            trail_follows: 0,
            trail_points: 0,
            tours: 0,
            tour_points: 0,
            toggles: 0,
            prev_head: None,
            prev_phase: SunPhase::Day,
            prev_season: None,
            phase_ticks: 0,
            season_ticks: 0,
            activity: ACT_REST,
            activity_ticks: 0,
            target: Point::default(),
            target_ground: 0,
            move_timer: 0,
            root_bouts_here: 0,
            rest_timer: 0,
            farrow_timer: 0,
            charge_target: Point::default(),
            charge_steps: 0,
            charge_witnessed: false,
            wallow_seen_timer: 0,
            sign_cooldown: 0,
            alarm_cooldown: 0,
            witness_cooldown: 0,
            wallow_cooldown: 0,
            charge_cooldown: 0,
            stand_cooldown: 0,
            shelter_cooldown: 0,
            rut_cooldown: 0,
            path: Vec::new(),
            regrowth: Vec::new(),
        }
    }
}

impl BoarEngine {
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

    fn size_fields(&mut self) {
        let cells = self.cells();
        self.rooting = vec![0; cells];
        self.mud = vec![0; cells];
        self.rub_sign = vec![0; cells];
        self.trail = vec![0; cells];
        self.scent = vec![0; cells];
        self.tracks = vec![0; cells];
        self.generated = true;
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.rooting.len() == self.cells()
            && !self.rooting.is_empty()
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
        self.size_fields();
    }

    /// Whether the fields are sized yet.
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.rooting.is_empty() && self.width > 0
    }

    fn field_at(field: &[u8], idx: Option<usize>) -> u8 {
        idx.and_then(|i| field.get(i).copied()).unwrap_or(0)
    }

    #[must_use]
    pub fn rooting_at(&self, point: Point) -> u8 {
        Self::field_at(&self.rooting, self.index(point))
    }

    #[must_use]
    pub fn mud_at(&self, point: Point) -> u8 {
        Self::field_at(&self.mud, self.index(point))
    }

    #[must_use]
    pub fn rub_sign_at(&self, point: Point) -> u8 {
        Self::field_at(&self.rub_sign, self.index(point))
    }

    #[must_use]
    pub fn trail_at(&self, point: Point) -> u8 {
        Self::field_at(&self.trail, self.index(point))
    }

    #[must_use]
    pub fn scent_at(&self, point: Point) -> u8 {
        Self::field_at(&self.scent, self.index(point))
    }

    #[must_use]
    pub fn tracks_at(&self, point: Point) -> u8 {
        Self::field_at(&self.tracks, self.index(point))
    }

    #[must_use]
    pub fn is_nest(&self, point: Point) -> bool {
        self.founded && point == self.nest
    }

    #[must_use]
    pub fn is_thicket(&self, point: Point) -> bool {
        self.founded && point == self.thicket
    }

    #[must_use]
    pub fn is_wallow(&self, point: Point) -> bool {
        self.founded && point == self.wallow
    }

    #[must_use]
    pub fn is_rub_tree(&self, point: Point) -> bool {
        self.rub_trees.contains(&point)
    }

    #[must_use]
    pub fn is_ground(&self, point: Point) -> bool {
        self.grounds.contains(&point)
    }

    #[must_use]
    pub fn ground_kind_at(&self, point: Point) -> Option<u8> {
        self.grounds
            .iter()
            .position(|&ground| ground == point)
            .and_then(|i| self.ground_kinds.get(i).copied())
    }

    #[must_use]
    pub fn grounds_of_kind(&self, kind: u8) -> u32 {
        self.ground_kinds
            .iter()
            .fold(0u32, |acc, &k| acc + u32::from(k == kind))
    }

    /// The boar on a cell, if it is out there
    /// (hidden in cover is invisible).
    #[must_use]
    pub fn boar_at(&self, point: Point) -> Option<BoarRole> {
        self.sounder
            .iter()
            .find(|boar| {
                boar.present && !boar.hidden && boar.pos == point
            })
            .map(|boar| boar.role)
    }

    /// (sows, yearlings, piglets, old boars)
    /// present; the matriarch counts as a sow.
    #[must_use]
    pub fn sounder_counts(&self) -> (u32, u32, u32, u32) {
        let mut counts = (0, 0, 0, 0);
        for boar in &self.sounder {
            if !boar.present {
                continue;
            }
            match boar.role {
                BoarRole::Matriarch | BoarRole::Sow => {
                    counts.0 += 1;
                },
                BoarRole::Yearling => counts.1 += 1,
                BoarRole::Piglet => counts.2 += 1,
                BoarRole::OldBoar => counts.3 += 1,
            }
        }
        counts
    }

    fn count_cells(field: &[u8], min: u8) -> u32 {
        u32::try_from(field.iter().filter(|&&v| v >= min).count())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn rooting_cells(&self) -> u32 {
        Self::count_cells(&self.rooting, 1)
    }

    #[must_use]
    pub fn fresh_rooting_cells(&self) -> u32 {
        Self::count_cells(&self.rooting, BOAR_SIGN_FRESH)
    }

    #[must_use]
    pub fn mud_cells(&self) -> u32 {
        Self::count_cells(&self.mud, 1)
    }

    #[must_use]
    pub fn rub_sign_cells(&self) -> u32 {
        Self::count_cells(&self.rub_sign, 1)
    }

    #[must_use]
    pub fn trail_cells(&self) -> u32 {
        Self::count_cells(&self.trail, BOAR_TRAIL_MIN)
    }

    #[must_use]
    pub fn scent_cells(&self) -> u32 {
        Self::count_cells(&self.scent, 1)
    }

    #[must_use]
    pub fn track_cells(&self) -> u32 {
        Self::count_cells(&self.tracks, 1)
    }

    /// Test/staging hooks: paint sign directly.
    pub fn set_rooting(&mut self, point: Point, fresh: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.rooting.get_mut(idx)
        {
            *cell = fresh.min(9);
        }
    }

    pub fn set_trail(&mut self, point: Point, strength: u8) {
        if let Some(idx) = self.index(point)
            && let Some(cell) = self.trail.get_mut(idx)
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

    fn paint(field: &mut [u8], idx: usize, strength: u8) {
        if let Some(cell) = field.get_mut(idx) {
            *cell = (*cell).max(strength.min(9));
        }
    }

    fn paint_at(&mut self, which: u8, point: Point, strength: u8) {
        let Some(idx) = self.index(point) else {
            return;
        };
        match which {
            0 => Self::paint(&mut self.rooting, idx, strength),
            1 => Self::paint(&mut self.mud, idx, strength),
            2 => Self::paint(&mut self.rub_sign, idx, strength),
            3 => Self::paint(&mut self.trail, idx, strength),
            4 => Self::paint(&mut self.scent, idx, strength),
            _ => Self::paint(&mut self.tracks, idx, strength),
        }
    }

    /// Paint a soft disc of a field: sign
    /// spreads wider than the animal that
    /// made it.
    fn paint_disc(
        &mut self,
        which: u8,
        center: Point,
        strength: u8,
    ) {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let point = self.clamp_interior(
                    i32::from(center.x) + dx,
                    i32::from(center.y) + dy,
                );
                let falloff = if dx == 0 && dy == 0 {
                    strength
                } else {
                    strength.saturating_sub(2)
                };
                self.paint_at(which, point, falloff);
            }
        }
    }

    /// Wear a trail between two cells, cell by
    /// cell: the route the sounder trusts,
    /// readable on the ground.
    fn drive_trail(&mut self, from: Point, to: Point, strength: u8) {
        let mut pos = from;
        for _ in 0..512 {
            self.paint_at(3, pos, strength);
            if pos == to {
                break;
            }
            pos = step_toward(pos, to);
        }
        self.paint_at(3, to, strength);
    }

    /// Best interior cell by a scoring closure,
    /// kept `apart` from cells already claimed,
    /// within `range` of an anchor when given.
    /// Deterministic hash jitter breaks ties so
    /// the same seed founds the same sites.
    fn best_site(
        &self,
        salt: usize,
        apart: &[Point],
        anchor: Option<(Point, u32, u32)>,
        score: impl Fn(usize) -> u32,
    ) -> Option<Point> {
        let width = i32::from(self.width);
        let height = i32::from(self.height);
        let mut best: Option<(u32, Point)> = None;
        for idx in 0..self.cells() {
            let point = self.point_at(idx);
            if point.x == 0
                || point.y == 0
                || i32::from(point.x) >= width - 1
                || i32::from(point.y) >= height - 1
            {
                continue;
            }
            if apart
                .iter()
                .any(|&other| manhattan(other, point) < 4)
            {
                continue;
            }
            if let Some((from, near, far)) = anchor {
                let dist = manhattan(point, from);
                if !(near..=far).contains(&dist) {
                    continue;
                }
            }
            let value = score(idx);
            if value == 0 {
                continue;
            }
            let edge = u32::from(point.x)
                .min(u32::from(point.y))
                .min(
                    u32::try_from(width - 1 - i32::from(point.x))
                        .unwrap_or(0),
                )
                .min(
                    u32::try_from(height - 1 - i32::from(point.y))
                        .unwrap_or(0),
                );
            let total = value + edge.min(6) * 6
                + (hash(self.seed, idx + salt) % 17) as u32;
            if best.is_none_or(|(top, _)| total > top) {
                best = Some((total, point));
            }
        }
        best.map(|(_, point)| point)
    }

    /// Found the sounder on the best ground the
    /// board offers: farrowing nest and resting
    /// thicket on dry cover, a mud wallow near
    /// water, rubbing trees, and six feeding
    /// grounds (one of each kind, mast from the
    /// squirrels' field, worms from the moles'),
    /// worn trails out to every site, and the
    /// sounder shaped for the season. Best-site
    /// fallbacks keep any board habitable.
    #[expect(
        clippy::too_many_lines,
        reason = "founding: nest, thicket, wallow, trees, grounds, trails, sounder"
    )]
    fn found(&mut self, season: Season, fields: BoarFields<'_>) {
        self.founded = true;
        self.season = season;
        let width = i32::from(self.width);
        let height = i32::from(self.height);
        let fallback = self.clamp_interior(width / 2, height / 2);
        // Thicket first: the sounder's home.
        self.thicket = self
            .best_site(0, &[], None, |idx| fields.cover_score(idx))
            .unwrap_or(fallback);
        // Nest: dry cover a short way off, where
        // the matriarch farrows alone.
        self.nest = self
            .best_site(
                8192,
                &[self.thicket],
                Some((self.thicket, 4, 14)),
                |idx| fields.cover_score(idx),
            )
            .unwrap_or_else(|| {
                self.clamp_interior(
                    i32::from(self.thicket.x) + 3,
                    i32::from(self.thicket.y),
                )
            });
        // Wallow: shallow water or damp low
        // ground within travelling distance.
        self.wallow = self
            .best_site(
                16384,
                &[self.thicket, self.nest],
                Some((self.thicket, 4, BOAR_TERRITORY_RADIUS)),
                |idx| fields.wallow_score(idx),
            )
            .unwrap_or_else(|| {
                self.clamp_interior(
                    i32::from(self.thicket.x) - 4,
                    i32::from(self.thicket.y) + 2,
                )
            });
        // Rubbing trees: sturdy cover near the
        // wallow and thicket, mud after wallow.
        self.rub_trees.clear();
        for tree in 0..3usize {
            let claimed = self.rub_trees.clone();
            let mut apart = vec![self.thicket, self.nest, self.wallow];
            apart.extend(claimed);
            if let Some(point) = self.best_site(
                24576 + tree * 1024,
                &apart,
                Some((self.wallow, 2, 16)),
                |idx| fields.rub_score(idx),
            ) {
                self.rub_trees.push(point);
            }
        }
        if self.rub_trees.is_empty() {
            self.rub_trees.push(self.clamp_interior(
                i32::from(self.wallow.x) + 2,
                i32::from(self.wallow.y),
            ));
        }
        // Feeding grounds: best score per kind,
        // kept apart, within round range. One of
        // each kind — the per-kind cap that keeps
        // oak mast from crowding out the reeds.
        self.grounds.clear();
        self.ground_kinds.clear();
        self.ground_food.clear();
        for kind in 0..6u8 {
            let apart = self.grounds.clone();
            if let Some(point) = self.best_site(
                32768 + usize::from(kind) * 2048,
                &apart,
                Some((self.thicket, 5, BOAR_TERRITORY_RADIUS)),
                |idx| fields.ground_score(idx, kind),
            ) {
                self.grounds.push(point);
                self.ground_kinds.push(kind);
                self.ground_food.push(food_seed(kind, season));
            }
        }
        // Sparse boards still get grounds: ring
        // the thicket at fixed bearings, kinds in
        // order so the round is always whole.
        let bearings = [
            (9, 0),
            (-9, 0),
            (0, 6),
            (0, -6),
            (7, 5),
            (-7, -5),
            (11, -4),
            (-11, 4),
        ];
        let mut bearing = 0usize;
        while self.grounds.len() < BOAR_GROUNDS as usize {
            let (dx, dy) = bearings[bearing % bearings.len()];
            bearing += 1;
            let point = self.clamp_interior(
                i32::from(self.thicket.x) + dx,
                i32::from(self.thicket.y) + dy,
            );
            if self.grounds.contains(&point) {
                continue;
            }
            let kind =
                u8::try_from(self.grounds.len()).unwrap_or(0);
            self.grounds.push(point);
            self.ground_kinds.push(kind);
            self.ground_food.push(food_seed(kind, season));
        }
        // Worn trails: thicket to nest, wallow,
        // rubbing trees, and every ground; scent
        // and rub sign at the sites, mud already
        // churned at the wallow.
        self.drive_trail(self.thicket, self.nest, 6);
        self.drive_trail(self.thicket, self.wallow, 7);
        let trees = self.rub_trees.clone();
        for tree in trees {
            self.drive_trail(self.wallow, tree, 6);
            self.paint_disc(2, tree, 6);
            self.paint_disc(4, tree, 6);
        }
        let grounds = self.grounds.clone();
        for ground in grounds {
            self.drive_trail(self.thicket, ground, 6);
            self.paint_disc(4, ground, 4);
        }
        self.paint_disc(1, self.wallow, 9);
        self.paint_disc(4, self.nest, 7);
        self.paint_disc(4, self.thicket, 8);
        // Sounder and condition for the season.
        let (sows, yearlings, piglets, boar) =
            boar_sounder(self.seed, season);
        self.build_sounder(sows, yearlings, piglets, boar);
        self.hunger = match season {
            Season::Spring => 55,
            Season::Summer => 45,
            Season::Autumn => 40,
            Season::Winter => 65,
        };
        self.condition = match season {
            Season::Autumn => 75,
            Season::Winter => 65,
            _ => 60,
        };
        self.mud_coat = 0;
        self.heat = 0;
        self.flies = 20;
        self.center = self.thicket;
        self.target = self.thicket;
        self.hidden = true;
        self.weaned = matches!(season, Season::Autumn | Season::Winter);
        // Spring piglets start hidden in the
        // nest; later seasons they already follow.
        if season == Season::Spring && piglets > 0 {
            self.piglets_following = false;
            self.farrow_timer = BOAR_FARROW_TICKS;
            self.activity = ACT_FARROW;
            self.center = self.nest;
        } else {
            self.piglets_following = piglets > 0;
            self.activity = ACT_REST;
        }
        self.rest_timer = 20;
        self.path.clear();
        self.path.push(self.center);
        self.peak_present = self.present_count();
    }

    fn build_sounder(
        &mut self,
        sows: u8,
        yearlings: u8,
        piglets: u8,
        boar: bool,
    ) {
        self.sounder.clear();
        self.sounder.push(Boar {
            role: BoarRole::Matriarch,
            mood: BoarMood::Resting,
            pos: self.thicket,
            present: true,
            hidden: true,
            ..Boar::default()
        });
        for _ in 1..sows {
            self.sounder.push(Boar {
                role: BoarRole::Sow,
                mood: BoarMood::Resting,
                pos: self.thicket,
                present: true,
                hidden: true,
                ..Boar::default()
            });
        }
        for _ in 0..yearlings {
            self.sounder.push(Boar {
                role: BoarRole::Yearling,
                mood: BoarMood::Resting,
                pos: self.thicket,
                present: true,
                hidden: true,
                ..Boar::default()
            });
        }
        for _ in 0..piglets {
            self.sounder.push(Boar {
                role: BoarRole::Piglet,
                mood: BoarMood::Hidden,
                pos: self.nest,
                present: true,
                hidden: true,
                ..Boar::default()
            });
        }
        if boar {
            self.sounder.push(Boar {
                role: BoarRole::OldBoar,
                mood: BoarMood::Resting,
                pos: self.thicket,
                present: true,
                hidden: true,
                ..Boar::default()
            });
        }
        if piglets > 0 {
            self.litters = self.litters.saturating_add(1);
            self.piglets_raised = self
                .piglets_raised
                .saturating_add(u32::from(piglets));
        }
    }

    fn present_count(&self) -> u32 {
        u32::try_from(
            self.sounder
                .iter()
                .filter(|boar| boar.present)
                .count(),
        )
        .unwrap_or(0)
    }

    /// The season turned: spring farrows the
    /// humbugs and sends the old boar off,
    /// summer they follow in file, autumn weans
    /// them onto the mast fall, winter disperses
    /// the young males and brings the old boar
    /// in for the rut.
    #[expect(
        clippy::too_many_lines,
        reason = "the four season turns in one place"
    )]
    fn season_turn(
        &mut self,
        season: Season,
        events: &mut Vec<BoarEvent>,
    ) {
        self.season = season;
        self.season_ticks = 0;
        match season {
            Season::Spring => {
                let had_boar = self.sounder_counts().3 > 0;
                for boar in &mut self.sounder {
                    if boar.role == BoarRole::OldBoar {
                        boar.present = false;
                        boar.hidden = true;
                    }
                }
                if had_boar {
                    self.boar_departures =
                        self.boar_departures.saturating_add(1);
                    events.push(BoarEvent::BoarLeft {
                        departures: self.boar_departures,
                    });
                }
                let piglets =
                    boar_sounder(self.seed ^ self.ticks, season).2;
                if self.sounder_counts().2 == 0 && piglets > 0 {
                    for _ in 0..piglets {
                        self.sounder.push(Boar {
                            role: BoarRole::Piglet,
                            mood: BoarMood::Hidden,
                            pos: self.nest,
                            present: true,
                            hidden: true,
                            ..Boar::default()
                        });
                    }
                    self.litters = self.litters.saturating_add(1);
                    self.piglets_raised = self
                        .piglets_raised
                        .saturating_add(u32::from(piglets));
                    events.push(BoarEvent::PigletsBorn {
                        piglets: u32::from(piglets),
                    });
                }
                self.weaned = false;
                self.piglets_following = false;
                self.farrow_timer = BOAR_FARROW_TICKS;
                self.activity = ACT_FARROW;
                self.center = self.nest;
                self.hidden = true;
            },
            Season::Summer => {
                if self.sounder_counts().2 > 0
                    && !self.piglets_following
                {
                    self.piglets_following = true;
                    events.push(BoarEvent::PigletsFollowing {
                        piglets: self.sounder_counts().2,
                    });
                }
            },
            Season::Autumn => {
                // The mast fall: oak and beech
                // grounds refill, piglets wean.
                for (i, food) in
                    self.ground_food.iter_mut().enumerate()
                {
                    let kind =
                        self.ground_kinds.get(i).copied().unwrap_or(0);
                    if matches!(
                        kind,
                        BOAR_GROUND_OAK | BOAR_GROUND_BEECH
                    ) {
                        *food = (*food).max(80);
                    }
                }
                if self.sounder_counts().2 > 0 && !self.weaned {
                    self.weaned = true;
                    self.weanings =
                        self.weanings.saturating_add(1);
                    events.push(BoarEvent::Weaned {
                        piglets: self.sounder_counts().2,
                    });
                }
            },
            Season::Winter => {
                // Piglets graduate to yearlings;
                // the young males among them
                // disperse; the old boar joins.
                let mut dispersed = 0u32;
                let mut graduated = 0u32;
                for boar in &mut self.sounder {
                    if boar.role == BoarRole::Piglet
                        && boar.present
                    {
                        graduated += 1;
                        if graduated.is_multiple_of(2) {
                            boar.present = false;
                            boar.hidden = true;
                            dispersed += 1;
                        } else {
                            boar.role = BoarRole::Yearling;
                        }
                    }
                }
                self.piglets_following = false;
                if dispersed > 0 {
                    self.dispersals = self
                        .dispersals
                        .saturating_add(dispersed);
                    events.push(BoarEvent::Dispersed {
                        dispersals: self.dispersals,
                    });
                }
                if self.sounder_counts().3 == 0 {
                    self.sounder.push(Boar {
                        role: BoarRole::OldBoar,
                        mood: BoarMood::Resting,
                        pos: self.thicket,
                        present: true,
                        hidden: true,
                        ..Boar::default()
                    });
                    events.push(BoarEvent::BoarJoined {
                        ruts: self.rut_displays,
                    });
                }
            },
        }
    }

    /// Lay the sounder out around the matriarch:
    /// sows and yearlings in a loose cluster,
    /// piglets in file along the recent path
    /// behind her, the old boar a little apart.
    /// In the stand the piglets bunch at the
    /// centre; in the nest they stay hidden.
    #[expect(
        clippy::too_many_lines,
        reason = "laying out every role around the matriarch"
    )]
    fn place_sounder(&mut self) {
        let center = self.center;
        let nest = self.nest;
        let thicket = self.thicket;
        let hidden = self.hidden;
        let following = self.piglets_following;
        let standing = self.activity == ACT_STAND;
        let farrowing = self.activity == ACT_FARROW;
        let path = self.path.clone();
        let (width, height) = (self.width, self.height);
        let cluster = [
            (1, 0),
            (-1, 1),
            (0, -1),
            (2, 1),
            (-2, 0),
            (1, -1),
            (-1, -1),
            (2, -1),
        ];
        let mut slot = 0usize;
        let mut piglet_slot = 0usize;
        for boar in &mut self.sounder {
            if !boar.present {
                continue;
            }
            match boar.role {
                BoarRole::Matriarch => {
                    boar.pos = center;
                    boar.hidden = hidden;
                },
                BoarRole::Sow | BoarRole::Yearling => {
                    // Clustered around the matriarch,
                    // or waiting at the thicket while
                    // she farrows alone at the nest.
                    let anchor = if farrowing {
                        thicket
                    } else {
                        center
                    };
                    let (dx, dy) = cluster[slot % cluster.len()];
                    boar.pos = clamp_point(
                        width,
                        height,
                        i32::from(anchor.x) + dx,
                        i32::from(anchor.y) + dy,
                    );
                    boar.hidden = farrowing || hidden;
                    slot += 1;
                },
                BoarRole::Piglet => {
                    if following && !standing {
                        // In file: each humbug on
                        // the path behind the last.
                        let back = piglet_slot * 2 + 2;
                        boar.pos = path
                            .iter()
                            .rev()
                            .nth(back)
                            .copied()
                            .unwrap_or_else(|| {
                                clamp_point(
                                    width,
                                    height,
                                    i32::from(center.x)
                                        - i32::try_from(
                                            piglet_slot + 1,
                                        )
                                        .unwrap_or(1),
                                    i32::from(center.y),
                                )
                            });
                        boar.hidden = hidden;
                        if !hidden {
                            boar.mood = BoarMood::Following;
                        }
                    } else if standing {
                        // Piglets in the centre of
                        // the stand, sows around.
                        let (dx, dy) =
                            cluster[piglet_slot % 4];
                        boar.pos = clamp_point(
                            width,
                            height,
                            i32::from(center.x) + dx / 2,
                            i32::from(center.y) + dy / 2,
                        );
                        boar.hidden = false;
                        boar.mood = BoarMood::Standing;
                    } else {
                        boar.pos = nest;
                        boar.hidden = true;
                        boar.mood = BoarMood::Hidden;
                    }
                    piglet_slot += 1;
                },
                BoarRole::OldBoar => {
                    if self.activity == ACT_RUT {
                        boar.pos = center;
                        boar.hidden = false;
                        boar.mood = BoarMood::Rutting;
                    } else {
                        boar.pos = clamp_point(
                            width,
                            height,
                            i32::from(center.x) + 3,
                            i32::from(center.y) - 2,
                        );
                        boar.hidden = hidden;
                    }
                },
            }
        }
    }

    fn set_sounder_mood(&mut self, mood: BoarMood) {
        for boar in &mut self.sounder {
            if boar.present
                && matches!(
                    boar.role,
                    BoarRole::Matriarch
                        | BoarRole::Sow
                        | BoarRole::Yearling
                )
            {
                boar.mood = mood;
            }
        }
    }

    fn in_watch_ring(&self, head: Point, sprinting: bool) -> bool {
        if sprinting {
            return false;
        }
        let dist = manhattan(head, self.center);
        (BOAR_WATCH_MIN..=BOAR_WATCH_MAX).contains(&dist)
    }

    /// One tick of the sounder: found or turn
    /// the season, decay sign, answer weather,
    /// predators, and the player's verbs, and
    /// root, wallow, rub, stand, or charge.
    /// `wolves` are the pack, answered by the
    /// stand; `lone_predators` are fox and lynx,
    /// answered by the charge.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one tick: sounder, weather, verbs, ledger"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        front_intensity: u8,
        wolves: &[Point],
        lone_predators: &[Point],
        fields: BoarFields<'_>,
    ) -> Vec<BoarEvent> {
        let mut events = Vec::new();
        if self.rooting.len() != self.cells() {
            self.size_fields();
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.season_ticks = self.season_ticks.saturating_add(1);
        self.head = head;
        self.sign_cooldown = self.sign_cooldown.saturating_sub(1);
        self.alarm_cooldown =
            self.alarm_cooldown.saturating_sub(1);
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.wallow_cooldown =
            self.wallow_cooldown.saturating_sub(1);
        self.charge_cooldown =
            self.charge_cooldown.saturating_sub(1);
        self.stand_cooldown =
            self.stand_cooldown.saturating_sub(1);
        self.shelter_cooldown =
            self.shelter_cooldown.saturating_sub(1);
        self.rut_cooldown = self.rut_cooldown.saturating_sub(1);
        self.wallow_seen_timer =
            self.wallow_seen_timer.saturating_sub(1);
        let _ = front_intensity;

        if !self.founded {
            self.found(season, fields);
            events.push(BoarEvent::Founded {
                grounds: u32::try_from(self.grounds.len())
                    .unwrap_or(0),
            });
            if self.sounder_counts().2 > 0 {
                events.push(BoarEvent::PigletsBorn {
                    piglets: self.sounder_counts().2,
                });
            }
            if self.sounder_counts().3 > 0 {
                events.push(BoarEvent::BoarJoined {
                    ruts: self.rut_displays,
                });
            }
            self.prev_season = Some(season);
        } else if self.prev_season != Some(season) {
            self.prev_season = Some(season);
            self.season_turn(season, &mut events);
        }
        self.season = season;

        // Phase turns reset the outing tour at
        // dawn; hunger and heat grow by the hour.
        if phase != self.prev_phase {
            self.prev_phase = phase;
            self.phase_ticks = 0;
            if phase == SunPhase::Dawn {
                self.tour_mask = 0;
                self.tour_done = false;
                self.grounds_visited = 0;
            }
        }
        self.phase_ticks = self.phase_ticks.saturating_add(1);
        if self.ticks.is_multiple_of(30) {
            self.hunger = self.hunger.saturating_add(1).min(100);
        }
        if self.hunger >= 90 && self.ticks.is_multiple_of(60) {
            self.condition =
                self.condition.saturating_sub(1).max(5);
        }
        if self.ticks.is_multiple_of(20) {
            let rate = boar_heat_rate(phase, season, front);
            if self.activity == ACT_WALLOW {
                self.heat = self.heat.saturating_sub(6);
            } else {
                self.heat =
                    self.heat.saturating_add(rate).min(100);
            }
            // Flies gather in heat, mud keeps
            // them off a caked sounder.
            if self.mud_coat >= BOAR_MUD_CAKED {
                self.flies = self.flies.saturating_sub(4);
            } else if rate > 0 {
                self.flies =
                    self.flies.saturating_add(2).min(100);
            }
            if self.ticks.is_multiple_of(200) {
                self.mud_coat = self.mud_coat.saturating_sub(1);
            }
        }

        self.decay_fields(front);
        self.regrow_food(season);
        self.tick_regrowth();

        // Weather, predators, sprint, flame.
        self.answer_threats(
            head,
            sprinting,
            front,
            wolves,
            lone_predators,
            fields,
            &mut events,
        );

        // The sounder at work.
        self.act(phase, season, front, fields, &mut events);

        // Player verbs.
        self.player_verbs(head, sprinting, &mut events);

        // State and ledger for HUD and summary.
        self.place_sounder();
        self.present = self.present_count();
        self.peak_present = self.peak_present.max(self.present);
        self.head_rooting = self.rooting_at(head);
        self.state = self.derive_state(front);
        self.prev_head = Some(head);
        events
    }

    fn derive_state(&self, front: Front) -> BoarEngineState {
        if !self.founded {
            return BoarEngineState::Searching;
        }
        if !boar_forages(front) && self.center == self.thicket {
            return BoarEngineState::Sheltering;
        }
        match self.activity {
            ACT_TO_GROUND | ACT_TO_WALLOW | ACT_TO_RUB
            | ACT_HOME => BoarEngineState::Travelling,
            ACT_ROOT => BoarEngineState::Rooting,
            ACT_WALLOW => BoarEngineState::Wallowing,
            ACT_RUB => BoarEngineState::Rubbing,
            ACT_FARROW => BoarEngineState::Farrowing,
            ACT_STAND => BoarEngineState::Standing,
            ACT_TELEGRAPH => BoarEngineState::Telegraphing,
            ACT_CHARGE => BoarEngineState::Charging,
            ACT_RUT => BoarEngineState::Rutting,
            ACT_HIDDEN => BoarEngineState::Scattered,
            _ => BoarEngineState::Resting,
        }
    }

    /// Sign decays: scent fast in rain, tracks
    /// and mud middling, rub sign slower,
    /// rooting slower still — turned soil reads
    /// for days — and trail wear slowest.
    fn decay_fields(&mut self, front: Front) {
        let scent_gap = if front == Front::Rain { 40 } else { 100 };
        if self.ticks.is_multiple_of(scent_gap) {
            for cell in &mut self.scent {
                *cell = cell.saturating_sub(1);
            }
        }
        let track_gap = if front == Front::Snowfall {
            35
        } else {
            80
        };
        if self.ticks.is_multiple_of(track_gap) {
            for cell in &mut self.tracks {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(140) {
            for cell in &mut self.mud {
                // The wallow itself stays wet.
                if *cell > 5 {
                    *cell -= 1;
                }
            }
        }
        if self.ticks.is_multiple_of(200) {
            for cell in &mut self.rub_sign {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(260) {
            for cell in &mut self.rooting {
                *cell = cell.saturating_sub(1);
            }
        }
        if self.ticks.is_multiple_of(520) {
            for cell in &mut self.trail {
                if *cell > 4 {
                    *cell -= 1;
                }
            }
        }
        // Rain re-wets the wallow.
        if front == Front::Rain && self.ticks.is_multiple_of(60) {
            let wallow = self.wallow;
            self.paint_disc(1, wallow, 9);
        }
    }

    /// Food stocks recover behind the sounder:
    /// worms and roots steadily, mast only in
    /// the autumn fall.
    fn regrow_food(&mut self, season: Season) {
        if !self.ticks.is_multiple_of(90) {
            return;
        }
        for (i, food) in self.ground_food.iter_mut().enumerate() {
            let kind = self.ground_kinds.get(i).copied().unwrap_or(0);
            let cap = food_seed(kind, season) + 25;
            let gain = match kind {
                BOAR_GROUND_OAK | BOAR_GROUND_BEECH => {
                    u32::from(season == Season::Autumn) * 2
                },
                _ => 1,
            };
            *food = food.saturating_add(gain).min(cap);
        }
    }

    /// Turned soil comes back richer: cells
    /// rooted long enough ago queue their
    /// enriched regrowth to the Flora Engine.
    fn tick_regrowth(&mut self) {
        if self.regrowth.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        for (point, ticks) in &mut self.regrowth {
            *ticks = ticks.saturating_sub(1);
            if *ticks == 0 {
                ready.push(*point);
            }
        }
        self.regrowth.retain(|(_, ticks)| *ticks > 0);
        for point in ready {
            if !self.pending_flora_boost.contains(&point) {
                self.pending_flora_boost.push(point);
                self.flora_boosts =
                    self.flora_boosts.saturating_add(1);
            }
        }
    }

    /// Predators, sprint, flame, and weather.
    /// A wolf pack close bunches the sounder
    /// into the stand, piglets centred; a lone
    /// fox or lynx, a sprint at the nest, or
    /// flame there draws the telegraphed charge;
    /// storm and gale shelter in the thicket.
    #[expect(
        clippy::too_many_arguments,
        reason = "head, weather, both predator kinds, fields"
    )]
    fn answer_threats(
        &mut self,
        head: Point,
        sprinting: bool,
        front: Front,
        wolves: &[Point],
        lone_predators: &[Point],
        fields: BoarFields<'_>,
        events: &mut Vec<BoarEvent>,
    ) {
        if !boar_forages(front) {
            if self.center == self.thicket
                && self.shelter_cooldown == 0
                && self.activity != ACT_FARROW
            {
                self.shelter_cooldown = 600;
                self.shelters = self.shelters.saturating_add(1);
                events.push(BoarEvent::Sheltered {
                    shelters: self.shelters,
                });
            }
            return;
        }
        if matches!(
            self.activity,
            ACT_TELEGRAPH | ACT_CHARGE | ACT_HIDDEN | ACT_STAND
        ) {
            return;
        }
        let center = self.center;
        // Wolf pack: two or more wolves inside
        // the stand radius bunch the sounder.
        let wolves_close = wolves
            .iter()
            .filter(|&&wolf| {
                manhattan(wolf, center) <= BOAR_STAND_RADIUS
            })
            .count();
        if wolves_close >= 2 && !self.hidden {
            self.activity = ACT_STAND;
            self.activity_ticks = 120;
            self.set_sounder_mood(BoarMood::Standing);
            if self.stand_cooldown == 0 {
                self.stand_cooldown = 600;
                self.stands = self.stands.saturating_add(1);
                events.push(BoarEvent::SounderStand {
                    stands: self.stands,
                });
            }
            return;
        }
        // Charge triggers: lone predator close,
        // sprint at nest or sounder, flame at
        // the nest or thicket.
        let lone_close = lone_predators
            .iter()
            .filter(|&&predator| {
                manhattan(predator, center) <= BOAR_CHARGE_RADIUS
                    || manhattan(predator, self.nest)
                        <= BOAR_ALARM_RADIUS
            })
            .min_by_key(|&&predator| manhattan(predator, center))
            .copied();
        let sprint_threat = sprinting
            && (manhattan(head, center) <= BOAR_ALARM_RADIUS
                || manhattan(head, self.nest)
                    <= BOAR_ALARM_RADIUS);
        let flame_near = [self.nest, self.thicket, center]
            .iter()
            .any(|&point| {
                self.index(point)
                    .map_or(0, |idx| fields.at(idx).1)
                    > 0
            });
        let threat = lone_close
            .or_else(|| (sprint_threat || flame_near).then_some(head));
        if let Some(threat) = threat {
            if self.charge_cooldown == 0 && !self.hidden {
                // Telegraph first: pawing, foam,
                // a grunt the player can read.
                self.charge_cooldown = BOAR_CHARGE_COOLDOWN;
                self.charge_target = threat;
                self.charge_steps = 0;
                self.charge_witnessed = false;
                self.activity = ACT_TELEGRAPH;
                self.activity_ticks = BOAR_TELEGRAPH_TICKS;
                self.hidden = false;
                self.set_sounder_mood(BoarMood::Telegraphing);
                let center = self.center;
                self.paint_disc(4, center, 9);
                events.push(BoarEvent::ChargeTelegraph {
                    charges: self.charges.saturating_add(1),
                });
            } else if self.hidden
                && (sprint_threat || flame_near)
            {
                // Hidden sounder, threat at the
                // nest: scatter to cover instead.
                self.activity = ACT_HIDDEN;
                self.activity_ticks = BOAR_HIDE_TICKS;
                self.center = self.thicket;
                self.set_sounder_mood(BoarMood::Hidden);
                if self.alarm_cooldown == 0 {
                    self.alarm_cooldown = 240;
                    self.alarms = self.alarms.saturating_add(1);
                    events.push(BoarEvent::Scattered {
                        alarms: self.alarms,
                    });
                }
            }
        }
    }

    /// The sounder at work: lie up through the
    /// bright hours, root the grounds at dusk
    /// and night, wallow through summer heat,
    /// rub after, farrow in spring, rut in
    /// winter, stand or charge when threatened.
    fn act(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
        fields: BoarFields<'_>,
        events: &mut Vec<BoarEvent>,
    ) {
        // Storm/gale: hurry home, then shelter.
        if !boar_forages(front)
            && !matches!(self.activity, ACT_FARROW | ACT_HIDDEN)
        {
            if self.center == self.thicket {
                self.activity = ACT_REST;
                self.hidden = true;
                self.set_sounder_mood(BoarMood::Resting);
            } else {
                self.activity = ACT_HOME;
                self.target = self.thicket;
                self.travel();
            }
            return;
        }
        match self.activity {
            ACT_HIDDEN | ACT_STAND => {
                if self.activity_ticks > 0 {
                    self.activity_ticks -= 1;
                }
                if self.activity_ticks == 0 {
                    self.activity = ACT_REST;
                    self.rest_timer = 40;
                    self.hidden = self.center == self.thicket;
                }
            },
            ACT_FARROW => self.farrow(events),
            ACT_TELEGRAPH => {
                if self.activity_ticks > 0 {
                    self.activity_ticks -= 1;
                    // Pawing the ground to mud.
                    if self.activity_ticks.is_multiple_of(10) {
                        let center = self.center;
                        self.paint_at(0, center, 8);
                        self.paint_at(5, center, 9);
                    }
                    return;
                }
                self.activity = ACT_CHARGE;
                self.activity_ticks = 90;
                self.charges = self.charges.saturating_add(1);
                self.set_sounder_mood(BoarMood::Charging);
                events.push(BoarEvent::Charge {
                    charges: self.charges,
                });
            },
            ACT_CHARGE => self.charge(events),
            ACT_RUT => self.rut(events),
            ACT_WALLOW => self.wallow_bout(),
            ACT_RUB => self.rub_bout(events),
            ACT_TO_GROUND | ACT_TO_WALLOW | ACT_TO_RUB
            | ACT_HOME => {
                if self.travel() {
                    self.arrive(phase, season, events);
                }
            },
            ACT_ROOT => self.root(phase, season, fields, events),
            _ => self.rest(phase, season, front),
        }
    }

    /// Spring farrowing: the matriarch alone at
    /// the nest, humbugs hidden in the bedding,
    /// until they are old enough to follow.
    fn farrow(&mut self, events: &mut Vec<BoarEvent>) {
        self.center = self.nest;
        self.hidden = true;
        self.set_sounder_mood(BoarMood::Resting);
        if self.farrow_timer > 0 {
            self.farrow_timer -= 1;
            return;
        }
        self.piglets_following = true;
        self.activity = ACT_REST;
        self.rest_timer = 10;
        self.center = self.thicket;
        events.push(BoarEvent::PigletsFollowing {
            piglets: self.sounder_counts().2,
        });
    }

    /// The charge: a rush at the threat, a few
    /// cells a bound, scattering lone predators
    /// (queued for the game layer to bolt), then
    /// a turn back to the sounder's ground.
    fn charge(&mut self, events: &mut Vec<BoarEvent>) {
        if !self.charge_witnessed
            && self.in_watch_ring(self.head, false)
        {
            // One witness per charge; charges
            // themselves are cooldown-gated.
            self.charge_witnessed = true;
            self.charge_witnesses =
                self.charge_witnesses.saturating_add(1);
            self.charge_points = self
                .charge_points
                .saturating_add(BOAR_CHARGE_POINTS);
            events.push(BoarEvent::ChargeWitness {
                points: BOAR_CHARGE_POINTS,
                total: self.charge_witnesses,
            });
        }
        self.move_timer = self.move_timer.saturating_add(1);
        if self.move_timer < 3 {
            return;
        }
        self.move_timer = 0;
        if self.center != self.charge_target
            && self.charge_steps < 8
        {
            self.center =
                step_toward(self.center, self.charge_target);
            self.charge_steps += 1;
            self.push_path();
            let center = self.center;
            self.paint_at(3, center, 7);
            self.paint_at(5, center, 9);
            self.paint_at(4, center, 8);
            if !self.pending_predator_scatter.contains(&center) {
                self.pending_predator_scatter.push(center);
            }
            return;
        }
        // Threat scattered; trot home.
        self.activity = ACT_HOME;
        self.target = self.thicket;
        self.set_sounder_mood(BoarMood::Travelling);
    }

    /// Winter rut: the old boar sharpens his
    /// tusks on a rubbing tree, foams, and makes
    /// mock charges at the sounder's edge.
    fn rut(&mut self, events: &mut Vec<BoarEvent>) {
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            if self.activity_ticks.is_multiple_of(15) {
                let center = self.center;
                self.paint_disc(2, center, 9);
                self.paint_disc(4, center, 9);
                self.paint_at(0, center, 7);
            }
            if self.activity_ticks == 45 {
                self.mock_charges =
                    self.mock_charges.saturating_add(1);
            }
            return;
        }
        self.rut_displays = self.rut_displays.saturating_add(1);
        events.push(BoarEvent::RutDisplay {
            displays: self.rut_displays,
        });
        self.activity = ACT_HOME;
        self.target = self.thicket;
    }

    /// Thicket rest: lie up through the day,
    /// then set out when the foraging hours (or
    /// hunger, or heat) call — to a ground, the
    /// wallow, or, in winter, the rut.
    fn rest(
        &mut self,
        phase: SunPhase,
        season: Season,
        front: Front,
    ) {
        self.center = self.thicket;
        self.hidden = true;
        self.set_sounder_mood(BoarMood::Resting);
        if self.rest_timer > 0 {
            self.rest_timer -= 1;
            return;
        }
        // Heat first: a hot sounder wallows
        // before it roots, even at midday.
        let hot = self.heat >= 45
            || (season == Season::Summer
                && phase == SunPhase::Day
                && front == Front::Heatwave);
        if hot && self.wallow_cooldown == 0 {
            self.set_out_to_wallow();
            return;
        }
        let activity = boar_activity(phase);
        let eager = activity >= 800 || self.hunger >= 75;
        if !eager {
            self.rest_timer = 90;
            return;
        }
        self.outings = self.outings.saturating_add(1);
        self.hidden = false;
        // Winter: the old boar's rut display
        // opens some outings.
        if season == Season::Winter
            && self.sounder_counts().3 > 0
            && self.rut_cooldown == 0
            && self.outings.is_multiple_of(2)
        {
            self.rut_cooldown = 700;
            self.activity = ACT_RUT;
            self.activity_ticks = 90;
            self.center = self
                .rub_trees
                .first()
                .copied()
                .unwrap_or(self.thicket);
            self.set_sounder_mood(BoarMood::Rutting);
            return;
        }
        // Summer days still end at the wallow
        // often enough to witness the pair.
        if season == Season::Summer
            && self.wallow_cooldown == 0
            && self.outings.is_multiple_of(3)
        {
            self.set_out_to_wallow();
            return;
        }
        self.set_out();
    }

    fn set_out(&mut self) {
        let ground = self.pick_ground();
        self.target_ground = ground;
        self.target = self.grounds[ground];
        self.activity = ACT_TO_GROUND;
        self.root_bouts_here = 0;
        self.move_timer = 0;
        self.hidden = false;
        self.set_sounder_mood(BoarMood::Travelling);
    }

    fn set_out_to_wallow(&mut self) {
        self.outings = self.outings.saturating_add(1);
        self.hidden = false;
        self.target = self.wallow;
        self.activity = ACT_TO_WALLOW;
        self.move_timer = 0;
        self.set_sounder_mood(BoarMood::Travelling);
    }

    /// Pick the next ground: work the round in
    /// order, skipping rooted-out grounds while
    /// others feed, so every kind gets its turn.
    fn pick_ground(&mut self) -> usize {
        if self.grounds.is_empty() {
            return 0;
        }
        let len = self.grounds.len();
        let start = self.ground_index as usize % len;
        let mut best = start;
        let mut best_food = 0u32;
        for step in 0..len {
            let i = (start + step) % len;
            let food = self.ground_food.get(i).copied().unwrap_or(0);
            if food > best_food {
                best_food = food;
                best = i;
            }
            if food >= 15 {
                self.ground_index =
                    u32::try_from(i).unwrap_or(0).saturating_add(1);
                return i;
            }
        }
        self.ground_index =
            u32::try_from(best).unwrap_or(0).saturating_add(1);
        best
    }

    fn push_path(&mut self) {
        if self.path.last() != Some(&self.center) {
            self.path.push(self.center);
            if self.path.len() > 64 {
                self.path.remove(0);
            }
        }
    }

    /// Trail travel in file: a steady trot,
    /// trail wear and hoof tracks left behind,
    /// scent at the sites passed. Returns true
    /// on arrival.
    fn travel(&mut self) -> bool {
        if self.center == self.target {
            return true;
        }
        self.hidden = false;
        self.set_sounder_mood(BoarMood::Travelling);
        self.move_timer = self.move_timer.saturating_add(1);
        if self.move_timer < 4 {
            return false;
        }
        self.move_timer = 0;
        self.center = step_toward(self.center, self.target);
        self.travels = self.travels.saturating_add(1);
        self.push_path();
        let center = self.center;
        self.paint_at(3, center, 7);
        self.paint_at(5, center, 7);
        if self.mud_coat >= BOAR_MUD_CAKED {
            // Mud carried from the wallow spreads
            // along the trail as it dries.
            self.paint_at(1, center, 5);
        }
        if self.travels.is_multiple_of(11) {
            self.paint_at(4, center, 6);
        }
        self.center == self.target
    }

    fn arrive(
        &mut self,
        _phase: SunPhase,
        _season: Season,
        events: &mut Vec<BoarEvent>,
    ) {
        match self.activity {
            ACT_TO_WALLOW => {
                self.activity = ACT_WALLOW;
                self.activity_ticks = BOAR_WALLOW_TICKS;
                self.wallows = self.wallows.saturating_add(1);
                self.wallow_cooldown = 500;
                self.set_sounder_mood(BoarMood::Wallowing);
                events.push(BoarEvent::Wallow {
                    wallows: self.wallows,
                });
            },
            ACT_TO_RUB => {
                self.activity = ACT_RUB;
                self.activity_ticks = BOAR_RUB_TICKS;
                self.set_sounder_mood(BoarMood::Rubbing);
            },
            ACT_HOME => {
                self.returns = self.returns.saturating_add(1);
                events.push(BoarEvent::Returned {
                    returns: self.returns,
                });
                self.activity = ACT_REST;
                self.rest_timer = 60;
                self.hidden = true;
                self.center = self.thicket;
                self.grounds_visited = 0;
                self.set_sounder_mood(BoarMood::Resting);
            },
            _ => {
                self.grounds_visited =
                    self.grounds_visited.saturating_add(1);
                let kind = self
                    .ground_kinds
                    .get(self.target_ground)
                    .copied()
                    .unwrap_or(0);
                self.root_bouts = self.root_bouts.saturating_add(1);
                self.activity = ACT_ROOT;
                self.activity_ticks = 70;
                self.set_sounder_mood(BoarMood::Rooting);
                events.push(BoarEvent::RootBout {
                    ground: kind,
                    bouts: self.root_bouts,
                });
            },
        }
    }

    /// A rooting bout: snouts down, turning the
    /// ground cell by cell around the feeding
    /// ground. Turned cells queue a flora dip
    /// now and enriched regrowth later; soft
    /// moist soil (rain, standing water, the
    /// moles' moisture) roots richer than hard
    /// dry or frozen ground.
    #[expect(
        clippy::too_many_lines,
        reason = "one rooting bout: cells, flora queue, feeding roll"
    )]
    fn root(
        &mut self,
        phase: SunPhase,
        season: Season,
        fields: BoarFields<'_>,
        events: &mut Vec<BoarEvent>,
    ) {
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            // Root a fresh cell every few ticks,
            // working outward in a rough spiral.
            if self.activity_ticks.is_multiple_of(10) {
                let anchor = self
                    .grounds
                    .get(self.target_ground)
                    .copied()
                    .unwrap_or(self.center);
                let step = usize::try_from(
                    self.rooted_cells % 9,
                )
                .unwrap_or(0);
                let ring = [
                    (0, 0),
                    (1, 0),
                    (1, 1),
                    (0, 1),
                    (-1, 1),
                    (-1, 0),
                    (-1, -1),
                    (0, -1),
                    (1, -1),
                ];
                let (dx, dy) = ring[step];
                let cell = self.clamp_interior(
                    i32::from(anchor.x) + dx,
                    i32::from(anchor.y) + dy,
                );
                self.center = cell;
                self.push_path();
                let fresh = self.rooting_at(cell) < BOAR_SIGN_FRESH;
                self.paint_at(0, cell, 9);
                self.paint_at(4, cell, 7);
                self.paint_at(5, cell, 8);
                if fresh {
                    self.rooted_cells =
                        self.rooted_cells.saturating_add(1);
                    // Real feedback into Flora:
                    // turf torn now, richer
                    // regrowth on turned soil.
                    if !self.pending_flora_dip.contains(&cell) {
                        self.pending_flora_dip.push(cell);
                        self.flora_dips =
                            self.flora_dips.saturating_add(1);
                    }
                    if !self
                        .regrowth
                        .iter()
                        .any(|(point, _)| *point == cell)
                    {
                        self.regrowth
                            .push((cell, BOAR_REGROWTH_TICKS));
                    }
                }
            }
            return;
        }
        // Bout's end: did the rooting feed?
        let kind = self
            .ground_kinds
            .get(self.target_ground)
            .copied()
            .unwrap_or(0);
        let food = self
            .ground_food
            .get(self.target_ground)
            .copied()
            .unwrap_or(0);
        let moisture = self
            .index(self.center)
            .map_or(4, |idx| u32::from(fields.at(idx).7));
        let chance = boar_root_chance(kind, food, moisture, season);
        let roll = hash(
            self.seed ^ self.ticks,
            60_000 + usize::try_from(self.root_bouts).unwrap_or(0),
        ) % 1000;
        if roll < u64::from(chance) {
            self.feeds = self.feeds.saturating_add(1);
            if let Some(stock) =
                self.ground_food.get_mut(self.target_ground)
            {
                *stock = stock.saturating_sub(7);
            }
            self.hunger = self.hunger.saturating_sub(28);
            self.condition =
                self.condition.saturating_add(3).min(100);
            events.push(BoarEvent::Fed {
                ground: kind,
                feeds: self.feeds,
            });
        } else if let Some(stock) =
            self.ground_food.get_mut(self.target_ground)
        {
            *stock = stock.saturating_sub(2);
        }
        self.root_bouts_here = self.root_bouts_here.saturating_add(1);
        // A few bouts per ground, then on around
        // the round, to the wallow if hot, or home.
        if self.root_bouts_here < 3 && self.hunger >= 25 {
            self.root_bouts = self.root_bouts.saturating_add(1);
            self.activity_ticks = 70;
            events.push(BoarEvent::RootBout {
                ground: kind,
                bouts: self.root_bouts,
            });
        } else if self.heat >= 55 && self.wallow_cooldown == 0 {
            self.set_out_to_wallow();
        } else {
            self.move_on(phase);
        }
    }

    /// Next ground on the round, or home when
    /// the outing has run its course.
    fn move_on(&mut self, phase: SunPhase) {
        if self.grounds_visited >= 4
            || self.hunger <= 15
            || boar_activity(phase) < 800
        {
            self.activity = ACT_HOME;
            self.target = self.thicket;
        } else {
            self.set_out();
        }
    }

    /// A wallow bout: rolling in the mud, heat
    /// and flies shed, mud spread outward and
    /// caked onto coats. Witnessed from the
    /// watch ring, it arms the wallow-then-rub
    /// verb; the rub that follows pays it.
    fn wallow_bout(&mut self) {
        if self.in_watch_ring(self.head, false) {
            self.wallow_seen_timer = 900;
        }
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            if self.activity_ticks.is_multiple_of(12) {
                let wallow = self.wallow;
                self.paint_disc(1, wallow, 9);
                // Mud churned outward beyond the
                // wallow's own disc.
                let spread = self.clamp_interior(
                    i32::from(wallow.x)
                        + if self.activity_ticks.is_multiple_of(24) {
                            2
                        } else {
                            -2
                        },
                    i32::from(wallow.y),
                );
                self.paint_at(1, spread, 6);
                self.paint_at(5, wallow, 9);
                self.paint_at(4, wallow, 7);
                self.mud_coat =
                    self.mud_coat.saturating_add(14).min(100);
                self.heat = self.heat.saturating_sub(9);
                self.flies = self.flies.saturating_sub(8);
            }
            return;
        }
        // Caked in mud: now a rubbing tree.
        let tree = self
            .rub_trees
            .iter()
            .min_by_key(|&&tree| manhattan(tree, self.center))
            .copied()
            .unwrap_or(self.thicket);
        self.target = tree;
        self.activity = ACT_TO_RUB;
    }

    /// A rubbing bout: shoulder to the tree,
    /// mud and hair left on the bark, scent
    /// worked in. Completes the witnessed
    /// wallow-then-rub pair.
    fn rub_bout(&mut self, events: &mut Vec<BoarEvent>) {
        if self.activity_ticks > 0 {
            self.activity_ticks -= 1;
            if self.activity_ticks.is_multiple_of(9) {
                let center = self.center;
                self.paint_disc(2, center, 9);
                self.paint_disc(4, center, 8);
                self.paint_at(1, center, 7);
                self.mud_coat = self.mud_coat.saturating_sub(6);
            }
            return;
        }
        self.rubs = self.rubs.saturating_add(1);
        events.push(BoarEvent::Rubbed { rubs: self.rubs });
        if self.wallow_seen_timer > 0
            && self.in_watch_ring(self.head, false)
        {
            // Consuming the seen-wallow latch is
            // the cooldown: it only re-arms on a
            // later witnessed wallow bout.
            self.wallow_seen_timer = 0;
            self.wallow_witnesses =
                self.wallow_witnesses.saturating_add(1);
            self.wallow_points = self
                .wallow_points
                .saturating_add(BOAR_WALLOW_POINTS);
            events.push(BoarEvent::WallowWitness {
                points: BOAR_WALLOW_POINTS,
                total: self.wallow_witnesses,
            });
        }
        self.activity = ACT_HOME;
        self.target = self.thicket;
    }

    /// The player's verbs: witness the piglet
    /// file, read fresh rooting sign, follow a
    /// worn trail, tour the feeding grounds.
    /// (Wallow-then-rub and charge witnesses
    /// fire where the moment happens.)
    fn player_verbs(
        &mut self,
        head: Point,
        sprinting: bool,
        events: &mut Vec<BoarEvent>,
    ) {
        // Piglet file witness: humbugs following
        // in file, quiet company in the ring.
        if self.piglets_following
            && self.sounder_counts().2 > 0
            && !self.hidden
            && self.witness_cooldown == 0
            && self.in_watch_ring(head, sprinting)
        {
            self.witness_cooldown = BOAR_WITNESS_COOLDOWN;
            self.piglet_witnesses =
                self.piglet_witnesses.saturating_add(1);
            self.piglet_points = self
                .piglet_points
                .saturating_add(BOAR_PIGLET_POINTS);
            events.push(BoarEvent::PigletWitness {
                points: BOAR_PIGLET_POINTS,
                total: self.piglet_witnesses,
            });
        }
        // Tour: head at each feeding ground.
        for (i, &ground) in self.grounds.clone().iter().enumerate()
        {
            if manhattan(head, ground) <= 1 {
                self.tour_mask |= 1u32 << i;
            }
        }
        let full = if self.grounds.is_empty() {
            0
        } else {
            (1u32 << self.grounds.len()) - 1
        };
        if full > 0
            && self.tour_mask & full == full
            && !self.tour_done
        {
            self.tour_done = true;
            self.tours = self.tours.saturating_add(1);
            self.tour_points =
                self.tour_points.saturating_add(BOAR_TOUR_POINTS);
            events.push(BoarEvent::GroundTour {
                points: BOAR_TOUR_POINTS,
                total: self.tours,
            });
        }
        // Sign: stand on fresh rooting, quietly.
        let rooting = self.rooting_at(head);
        if rooting >= BOAR_SIGN_FRESH && !sprinting {
            self.sign_ticks = self.sign_ticks.saturating_add(1);
            if self.sign_ticks >= BOAR_SIGN_TICKS
                && self.sign_cooldown == 0
            {
                self.sign_cooldown = BOAR_WITNESS_COOLDOWN;
                self.sign_ticks = 0;
                self.sign_reads =
                    self.sign_reads.saturating_add(1);
                self.sign_points = self
                    .sign_points
                    .saturating_add(BOAR_SIGN_POINTS);
                events.push(BoarEvent::SignRead {
                    points: BOAR_SIGN_POINTS,
                    total: self.sign_reads,
                });
            }
        } else {
            self.sign_ticks = self.sign_ticks.saturating_sub(2);
        }
        // Follow: run the worn trail.
        let trail = self.trail_at(head);
        let moved = self.prev_head.is_some_and(|prev| prev != head);
        if trail >= BOAR_TRAIL_MIN {
            if moved {
                self.follow_cells =
                    self.follow_cells.saturating_add(1);
                self.follow_peak = self.follow_peak.max(trail);
            }
        } else {
            if self.follow_cells >= BOAR_TRAIL_FOLLOW_MIN {
                let points = boar_trail_points(
                    self.follow_cells,
                    self.follow_peak,
                );
                let cells = self.follow_cells;
                self.trail_follows =
                    self.trail_follows.saturating_add(1);
                self.trail_points =
                    self.trail_points.saturating_add(points);
                events.push(BoarEvent::TrailFollowed {
                    points,
                    cells,
                    total: self.trail_follows,
                });
            }
            self.follow_cells = 0;
            self.follow_peak = 0;
        }
    }

    /// Terminal mark at a cell: the sounder by
    /// role, nest, thicket, wallow, rubbing
    /// trees, grounds, rooting, mud, rub sign,
    /// scent, tracks, and the worn trails.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        if let Some(role) = self.boar_at(point) {
            return Some(match role {
                BoarRole::Matriarch => 'B',
                BoarRole::Sow => 'b',
                BoarRole::Yearling => 'ʙ',
                // Striped humbug.
                BoarRole::Piglet => '≡',
                BoarRole::OldBoar => '♂',
            });
        }
        if self.is_nest(point) {
            return Some('◎');
        }
        if self.is_wallow(point) {
            return Some('≈');
        }
        if self.is_thicket(point) {
            return Some('♣');
        }
        if let Some(kind) = self.ground_kind_at(point) {
            return Some(match kind {
                BOAR_GROUND_OAK => '♠',
                BOAR_GROUND_BEECH => '♧',
                BOAR_GROUND_ROOT_MEADOW => '❧',
                BOAR_GROUND_REED => '≋',
                BOAR_GROUND_ORCHARD => '❀',
                _ => '◍',
            });
        }
        if self.is_rub_tree(point) {
            return Some('†');
        }
        if self.rooting_at(point) >= BOAR_SIGN_FRESH {
            return Some('∿');
        }
        if self.mud_at(point) >= 7 {
            return Some('▓');
        }
        if self.rub_sign_at(point) >= 7 {
            return Some('§');
        }
        if self.tracks_at(point) >= 7 {
            return Some('∴');
        }
        if self.scent_at(point) >= 7 {
            return Some('˘');
        }
        match self.trail_at(point) {
            7..=9 => Some('╎'),
            4..=6 => Some('┊'),
            1..=3 => Some('·'),
            _ => None,
        }
    }

    /// Whether the mark must read through flora
    /// glyphs (sounder, nest, and wallow do;
    /// trails and sign do not).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.boar_at(point).is_some()
            || self.is_nest(point)
            || self.is_wallow(point)
    }

    /// Glyph colour at a cell: dark bristle
    /// browns for the sounder, striped tan for
    /// the humbugs, mud browns below.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        if let Some(role) = self.boar_at(point) {
            return Some(match role {
                BoarRole::Matriarch => (105, 72, 48),
                BoarRole::Sow => (125, 88, 58),
                BoarRole::Yearling => (145, 105, 72),
                BoarRole::Piglet => (205, 165, 115),
                BoarRole::OldBoar => (80, 58, 42),
            });
        }
        if self.is_nest(point) {
            return Some((150, 118, 78));
        }
        if self.is_wallow(point) {
            return Some((110, 88, 62));
        }
        if self.is_thicket(point) {
            return Some((95, 130, 80));
        }
        if self.is_ground(point) {
            return Some((150, 175, 100));
        }
        if self.is_rub_tree(point) {
            return Some((160, 125, 85));
        }
        if self.rooting_at(point) >= BOAR_SIGN_FRESH {
            return Some((165, 120, 78));
        }
        if self.mud_at(point) >= 7 {
            return Some((118, 94, 66));
        }
        if self.rub_sign_at(point) >= 7 {
            return Some((215, 180, 125));
        }
        if self.tracks_at(point) >= 7 {
            return Some((190, 160, 120));
        }
        if self.trail_at(point) >= BOAR_TRAIL_MIN {
            return Some((175, 150, 105));
        }
        if self.trail_at(point) > 0 {
            return Some((150, 135, 105));
        }
        None
    }

    /// Web/screenshot wash: sounder, sites,
    /// grounds, sign, and trails over the
    /// board. Same model both renderers.
    #[must_use]
    pub fn wash_at(&self, point: Point) -> Option<((u8, u8, u8), f32)> {
        if self.boar_at(point).is_some() {
            let color = self.color_at(point).unwrap_or((105, 72, 48));
            return Some((color, 0.55));
        }
        if self.is_nest(point) {
            return Some(((150, 118, 78), 0.45));
        }
        if self.is_wallow(point) {
            return Some(((110, 88, 62), 0.45));
        }
        if self.is_thicket(point) {
            return Some(((95, 130, 80), 0.35));
        }
        if self.is_ground(point) {
            return Some(((150, 175, 100), 0.28));
        }
        if self.is_rub_tree(point) {
            return Some(((160, 125, 85), 0.35));
        }
        let rooting = self.rooting_at(point);
        if rooting >= BOAR_SIGN_FRESH {
            return Some((
                (165, 120, 78),
                f32::from(rooting).mul_add(0.02, 0.08),
            ));
        }
        let mud = self.mud_at(point);
        if mud >= 7 {
            return Some((
                (118, 94, 66),
                f32::from(mud).mul_add(0.02, 0.06),
            ));
        }
        let rub = self.rub_sign_at(point);
        if rub >= 7 {
            return Some(((215, 180, 125), 0.22));
        }
        let trail = self.trail_at(point);
        if trail >= BOAR_TRAIL_MIN {
            return Some((
                (175, 150, 105),
                f32::from(trail).mul_add(0.02, 0.04),
            ));
        }
        if trail > 0 {
            return Some(((150, 135, 105), 0.1));
        }
        None
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let (sows, yearlings, piglets, boars) =
            self.sounder_counts();
        format!(
            "🐗 {} · sounder {}S {}Y {}P {}B present {} · nest ({},{}) thicket ({},{}) wallow ({},{}) rub-trees {} · grounds {}/{} ({} oak {} beech {} meadow {} reed {} orchard {} worm) · hunger {} condition {} mud-coat {} heat {} flies {} following {} · rooting {} mud {} rub {} trails {} scent {} tracks {} head-rooting {} · bouts {} rooted {} feeds {} wallows {} rubs {} rut {} stands {} charges {} shelters {} alarms {} · sign {}/{} follow {} tour {:b} [F4]",
            self.state.tag(),
            sows,
            yearlings,
            piglets,
            boars,
            self.present,
            self.nest.x,
            self.nest.y,
            self.thicket.x,
            self.thicket.y,
            self.wallow.x,
            self.wallow.y,
            self.rub_trees.len(),
            self.tour_mask.count_ones(),
            self.grounds.len(),
            self.grounds_of_kind(BOAR_GROUND_OAK),
            self.grounds_of_kind(BOAR_GROUND_BEECH),
            self.grounds_of_kind(BOAR_GROUND_ROOT_MEADOW),
            self.grounds_of_kind(BOAR_GROUND_REED),
            self.grounds_of_kind(BOAR_GROUND_ORCHARD),
            self.grounds_of_kind(BOAR_GROUND_WORM),
            self.hunger,
            self.condition,
            self.mud_coat,
            self.heat,
            self.flies,
            u8::from(self.piglets_following),
            self.rooting_cells(),
            self.mud_cells(),
            self.rub_sign_cells(),
            self.trail_cells(),
            self.scent_cells(),
            self.track_cells(),
            self.head_rooting,
            self.root_bouts,
            self.rooted_cells,
            self.feeds,
            self.wallows,
            self.rubs,
            self.rut_displays,
            self.stands,
            self.charges,
            self.shelters,
            self.alarms,
            self.sign_ticks,
            BOAR_SIGN_TICKS,
            self.follow_cells,
            self.tour_mask,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.tours >= 1 && self.charge_witnesses >= 1 {
            "Sounder Keeper"
        } else if self.piglet_witnesses >= 1 {
            "Humbug Witness"
        } else if self.charge_witnesses >= 1 {
            "Charge Witness"
        } else if self.wallow_witnesses >= 1 {
            "Wallow Witness"
        } else if self.sign_reads >= 1 {
            "Rooting Reader"
        } else if self.trail_follows >= 2 {
            "Trail Follower"
        } else if self.feeds >= 1 {
            "Thicket Watcher"
        } else {
            "Thicket Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🐗 Boar: {} outing(s), {} trail travel(s), {} rooting bout(s), {} cell(s) rooted, {} feed(s), {} wallow(s), {} rub(s), {} rut display(s), {} mock charge(s), {} stand(s), {} charge(s), {} litter(s), {} piglet(s) raised, {} weaning(s), {} dispersal(s), {} old-boar departure(s), {} shelter(s), {} scatter(s), {} return(s), {} flora dip(s), {} enriched regrowth(s), mud-coat {}, {} piglet-file witnessing(s) +{} pts, {} wallow-rub witnessing(s) +{} pts, {} charge witnessing(s) +{} pts, {} rooting reading(s) +{} pts, {} trail(s) followed +{} pts, {} ground tour(s) +{} pts, peak {} present — {}",
            self.outings,
            self.travels,
            self.root_bouts,
            self.rooted_cells,
            self.feeds,
            self.wallows,
            self.rubs,
            self.rut_displays,
            self.mock_charges,
            self.stands,
            self.charges,
            self.litters,
            self.piglets_raised,
            self.weanings,
            self.dispersals,
            self.boar_departures,
            self.shelters,
            self.alarms,
            self.returns,
            self.flora_dips,
            self.flora_boosts,
            self.mud_coat,
            self.piglet_witnesses,
            self.piglet_points,
            self.wallow_witnesses,
            self.wallow_points,
            self.charge_witnesses,
            self.charge_points,
            self.sign_reads,
            self.sign_points,
            self.trail_follows,
            self.trail_points,
            self.tours,
            self.tour_points,
            self.peak_present,
            self.rank(),
        )]
    }
}

/// Starting food stock by ground kind and
/// season: mast rich in autumn, worms and
/// roots steady, reeds lean in winter.
const fn food_seed(kind: u8, season: Season) -> u32 {
    match kind {
        BOAR_GROUND_OAK | BOAR_GROUND_BEECH => {
            if matches!(season, Season::Autumn) {
                75
            } else {
                40
            }
        },
        BOAR_GROUND_WORM => 60,
        BOAR_GROUND_REED => {
            if matches!(season, Season::Winter) {
                30
            } else {
                50
            }
        },
        _ => 55,
    }
}

fn clamp_point(width: u16, height: u16, x: i32, y: i32) -> Point {
    let max_x = i32::from(width).saturating_sub(2).max(1);
    let max_y = i32::from(height).saturating_sub(2).max(1);
    Point {
        x: u16::try_from(x.clamp(1, max_x)).unwrap_or(1),
        y: u16::try_from(y.clamp(1, max_y)).unwrap_or(1),
    }
}

/// One cell toward `target`, alternating axes
/// by parity so trails read as travelled routes.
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
    /// boar fields if they are stale.
    pub fn ensure_boar(&mut self) {
        self.ensure_weasel();
        self.boar.ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the boar marks (F4), with audio,
    /// narration, and chat confirmation like
    /// every view verb.
    pub fn toggle_boar_view(&mut self) -> bool {
        self.ensure_boar();
        let view = self.boar.toggle_view();
        self.emit_audio(AudioEvent::Boar {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Boar,
            if view {
                format!(
                    "Boar view on: the sounder is {}, nest at ({}, {}), thicket at ({}, {}), wallow at ({}, {}) with {} feeding grounds; witness the piglet file, the wallow-and-rub, and a charge defence quietly, read fresh rooting sign, follow the worn trails, and tour the grounds in one outing",
                    self.boar.state.name(),
                    self.boar.nest.x,
                    self.boar.nest.y,
                    self.boar.thicket.x,
                    self.boar.thicket.y,
                    self.boar.wallow.x,
                    self.boar.wallow.y,
                    self.boar.grounds.len(),
                )
            } else {
                "Boar view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Boar: sounder marks {} (F4 toggles; witness piglets/wallow/charge, read rooting, tour the grounds).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Yellow,
        ));
        view
    }

    /// Boar tick (see `boar.rs`): the sounder
    /// under the final flora, flame, terrain,
    /// frost, water, squirrel mast, and mole
    /// worm/moisture fields of the tick, wary
    /// of the wolf pack and of lone fox and
    /// lynx, after the weasel and before the
    /// Chronicle. Rooting tears real flora now
    /// and queues enriched regrowth later;
    /// charges bolt real foxes.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_boar(&mut self) {
        if self.state != GameState::Playing
            || !BoarEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_boar();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let intensity = self.season.intensity;
        // The pack, answered by the stand.
        let wolves: Vec<Point> = self
            .wolf
            .pack
            .iter()
            .filter(|wolf| wolf.out)
            .map(|wolf| wolf.pos)
            .collect();
        // Lone predators, answered by the charge.
        let mut lone: Vec<Point> =
            self.fox.population.iter().map(|fox| fox.pos).collect();
        lone.extend(
            self.lynx
                .household
                .iter()
                .filter(|lynx| lynx.out)
                .map(|lynx| lynx.pos),
        );
        let flora = self.flora.density.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let ice = self.frost.thickness.clone();
        let depth = self.water.depth.clone();
        let mast = self.squirrel.mast.clone();
        let worms = self.mole.worm_field.clone();
        let moisture = self.mole.moisture.clone();
        let fields = BoarFields {
            flora: &flora,
            flame: &flame,
            level: &level,
            ice: &ice,
            depth: &depth,
            mast: &mast,
            worms: &worms,
            moisture: &moisture,
        };
        let events = self.boar.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            intensity,
            &wolves,
            &lone,
            fields,
        );
        // Rooting feedback into Flora: torn turf
        // dips now; turned, manured soil regrows
        // richer than what was torn, capacity
        // lifted with it.
        let dips: Vec<Point> =
            std::mem::take(&mut self.boar.pending_flora_dip);
        for pos in dips {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = cell.saturating_sub(2);
            }
        }
        let boosts: Vec<Point> =
            std::mem::take(&mut self.boar.pending_flora_boost);
        for pos in boosts {
            let idx = usize::from(pos.y) * usize::from(self.width)
                + usize::from(pos.x);
            if let Some(cell) = self.flora.density.get_mut(idx) {
                *cell = cell.saturating_add(3).min(9);
            }
            if let Some(cell) = self.flora.capacity.get_mut(idx) {
                *cell = cell.saturating_add(1).min(9);
            }
        }
        // Charges bolt real foxes in the rush path.
        let scatters: Vec<Point> =
            std::mem::take(&mut self.boar.pending_predator_scatter);
        for pos in scatters {
            for fox in &mut self.fox.population {
                if manhattan(fox.pos, pos) <= 3 {
                    fox.bolted = fox.bolted.max(80);
                }
            }
        }
        for event in events {
            match event {
                BoarEvent::Founded { grounds } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "A sounder claimed a farrowing nest, a resting thicket, a mud wallow, and {grounds} feeding grounds on its worn trails"
                        ),
                    );
                },
                BoarEvent::PigletsBorn { piglets } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 8,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 HUMBUGS IN THE NEST".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "{piglets} striped piglet(s) farrowed in the nest, hidden in the bedding"
                        ),
                    );
                },
                BoarEvent::PigletsFollowing { piglets } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 THE FILE FOLLOWS".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The {piglets} humbug(s) left the nest and follow the matriarch in file"
                        ),
                    );
                },
                BoarEvent::Weaned { piglets } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The {piglets} piglet(s) were weaned onto the autumn mast"
                        ),
                    );
                },
                BoarEvent::Dispersed { dispersals } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: 5,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "A young male dispersed from the sounder to find his own ground ({dispersals} dispersal(s) this run)"
                        ),
                    );
                },
                BoarEvent::BoarJoined { ruts } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 8,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 THE OLD BOAR JOINS".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The solitary old boar joined the sounder for the winter rut ({ruts} rut display(s) this run)"
                        ),
                    );
                },
                BoarEvent::BoarLeft { departures } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: 3,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The old boar left the sounder after the rut ({departures} departure(s) this run)"
                        ),
                    );
                },
                BoarEvent::RootBout { ground, bouts } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The sounder settled to root the {} ({bouts} bout(s) this run)",
                            boar_ground_name(ground)
                        ),
                    );
                },
                BoarEvent::Fed { ground, feeds } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: 6,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Rooting turned up {} at the {} ({feeds} feed(s) this run)",
                            boar_food_name(ground),
                            boar_ground_name(ground)
                        ),
                    );
                },
                BoarEvent::Wallow { wallows } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 5,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 THE WALLOW".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The sounder wallowed in the mud, cooling and caking against the flies ({wallows} wallow(s) this run)"
                        ),
                    );
                },
                BoarEvent::Rubbed { rubs } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 4,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Mud and hair rubbed onto a tree ({rubs} rub(s) this run)"
                        ),
                    );
                },
                BoarEvent::RutDisplay { displays } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 THE RUT".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The old boar sharpened his tusks, foamed, and mock-charged ({displays} display(s) this run)"
                        ),
                    );
                },
                BoarEvent::SounderStand { stands } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 10,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 THE SOUNDER STANDS".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Wolves close: the sounder bunched with the piglets in the centre and stood its ground ({stands} stand(s) this run)"
                        ),
                    );
                },
                BoarEvent::ChargeTelegraph { charges } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 PAWING, FOAMING…".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The matriarch pawed the ground and foamed: a charge is coming ({charges} charge(s) this run)"
                        ),
                    );
                },
                BoarEvent::Charge { charges } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 CHARGE".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The sounder charged and scattered the threat ({charges} charge(s) this run)"
                        ),
                    );
                },
                BoarEvent::PigletWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 12,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐗 WITNESSED THE HUMBUG FILE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Witnessed the striped piglets following in file from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BoarEvent::WallowWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐗 WALLOW AND RUB +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Witnessed the wallow and the rub that followed: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BoarEvent::ChargeWitness { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 13,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐗 WITNESSED THE CHARGE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Witnessed the charge defence from the watch ring: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                BoarEvent::Sheltered { shelters } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: 2,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 SHELTERING".to_string(),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Storm weather sent the sounder to shelter in the thicket ({shelters} shelter(s) this run)"
                        ),
                    );
                },
                BoarEvent::Scattered { alarms } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 7,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🐗 SCATTERED TO COVER".to_string(),
                        crate::color::Color::Red,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The sounder scattered to cover ({alarms} alarm(s) this run)"
                        ),
                    );
                },
                BoarEvent::SignRead { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐗 FRESH ROOTING +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Stood on fresh rooting and read the sounder's sign: +{points} points ({total} reading(s) this run)"
                        ),
                    );
                },
                BoarEvent::TrailFollowed {
                    points,
                    cells,
                    total,
                } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Boar {
                        moment: 0,
                        detail: u8::try_from((cells / 2).min(15))
                            .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐗 RAN THE WORN TRAIL +{points}"),
                        crate::color::Color::Yellow,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Followed a worn trail between the sounder's sites: {cells} cells, +{points} points ({total} trail(s) this run)"
                        ),
                    );
                },
                BoarEvent::GroundTour { points, total } => {
                    self.score = self.score.saturating_add(points);
                    self.director.award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Boar {
                        moment: 2,
                        detail: 11,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🐗 THE ROUND COMPLETE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "Toured every feeding ground in one outing: the round is complete, +{points} points ({total} tour(s) this run)"
                        ),
                    );
                },
                BoarEvent::Returned { returns } => {
                    self.emit_audio(AudioEvent::Boar {
                        moment: 1,
                        detail: 2,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Boar,
                        format!(
                            "The sounder came home to the thicket ({returns} return(s) this run)"
                        ),
                    );
                },
            }
        }
    }
}
