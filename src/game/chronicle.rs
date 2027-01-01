//! Chronicle Engine: the run remembers itself as a story.
//!
//! Playtesting seed 1 (679 ticks, 1,720 points, three deaths) ended on
//! a game-over wall: every subsystem appended its own summary line,
//! starting at the middle of a 40x20 board and running far past the
//! bottom, with several lines wider than the board itself. The web
//! canvas was worse — the retry hint sat at a fixed offset that the
//! summary overran after eight lines. Twenty subsystems had learned
//! to speak, and at the exact moment the player asks "what just
//! happened, and what should I do next?" they all shouted at once.
//!
//! The chronicle replaces that wall with an event-sourced memory of
//! the run. Every tick it observes the counters the other subsystems
//! already keep (score, chain, danger, contracts, forage, remnant,
//! coilcraft, wayfinder, reflex, territory, hunt, season, shadow,
//! conductor, serpent, rivals) and distils them into weighted
//! **beats**: first meal, chain thresholds, danger entries, escapes,
//! deaths, comebacks, golden harvests, enclosures, catches, Umbral
//! entries, rattles, score milestones. Routine beats merge inside a
//! cooldown window; the archive is capped and prunes its weakest
//! entries while protecting the opening, deaths, and finale. Score
//! samples are downsampled, never dropped wholesale, so the whole
//! arc survives a long run as a sparkline with danger and death
//! markers.
//!
//! At game over the chronicle prints **The Daily Coil**: a front page
//! that fits the board — headline, grade line, arc, three acts with
//! their strongest beat, the turning point, one lesson, and a
//! **next-run objective** chosen from the run's actual weakness
//! (died fast → survive longer; starved between meals → eat more;
//! missed reflexes → dodge). `C` pages through turning points, the
//! objective brief, and the full subsystem ledger, wrapped and
//! paginated instead of dumped. The objective is carried into the
//! next run, announced at the start, tracked live, and celebrated
//! when completed — the debrief changes what you play for next, not
//! just what you read. No RNG, no score: seeded trajectories and
//! fingerprints are untouched.

use serde::{Deserialize, Serialize};

use super::{Game, GameState};
use crate::accessibility::AnnouncementKind;
use crate::audio::AudioEvent;

/// Beats retained before the weakest are pruned.
pub const MAX_BEATS: usize = 96;
/// Score samples retained before downsampling by halves.
pub const MAX_SAMPLES: usize = 360;
/// Same-kind beats inside this window merge into one entry.
pub const MERGE_WINDOW_TICKS: u64 = 60;
/// Rows of wrapped ledger text per ledger page.
pub const LEDGER_ROWS: usize = 9;
/// Default debrief width: fits the 40-cell board with a margin.
pub const PAGE_WIDTH: usize = 38;

pub const SCORE_MILESTONES: [u32; 12] = [
    100, 250, 500, 1_000, 2_000, 3_500, 5_000, 7_500, 10_000, 15_000, 25_000, 50_000,
];
pub const FOOD_MILESTONES: [u32; 10] = [1, 5, 10, 15, 20, 30, 40, 50, 75, 100];
pub const CHAIN_MILESTONES: [u32; 8] = [5, 8, 12, 16, 20, 25, 30, 40];
pub const LENGTH_MILESTONES: [u32; 7] = [10, 15, 20, 25, 30, 40, 50];

/// What kind of moment a beat records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BeatKind {
    Opening,
    Feast,
    Chain,
    Milestone,
    Danger,
    Escape,
    Death,
    Comeback,
    Contract,
    Golden,
    Remnant,
    Coilcraft,
    Trail,
    Reflex,
    Territory,
    Hunt,
    Season,
    Shadow,
    Music,
    Rattle,
    Rival,
    Objective,
    Finale,
    Scent,
    Terrain,
    Water,
    Flora,
    Wind,
    Thermal,
    Echo,
    Decay,
    Fire,
    Mycelium,
    Pollinator,
    Aviary,
    Burrow,
    Dew,
    Firefly,
    Tide,
    Butterfly,
    Frog,
    Dragonfly,
    Snail,
    Hedgehog,
    Cricket,
    Owl,
    Deer,
    Fox,
    Rabbit,
    Trophic,
    Frost,
    Beaver,
    Aurora,
    Badger,
    Bat,
    Otter,
    Wolf,
    Lynx,
    Bear,
    Squirrel,
    Mole,
    Crane,
    Weasel,
    Boar,
    Ant,
    Heron,
    Raccoon,
    Skunk,
    Opossum,
    Porcupine,
    Armadillo,
    Platypus,
    Pangolin,
    Chameleon,
    Axolotl,
    Capybara,
    Meerkat,
    Kangaroo,
    Wombat,
    Echidna,
    Koala,
    Bilby,
    Quokka,
    SugarGlider,
    Devil,
    Numbat,
    Quoll,
    Bandicoot,
}

impl BeatKind {
    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Opening => "✦",
            Self::Feast => "●",
            Self::Chain => "⛓",
            Self::Milestone => "★",
            Self::Danger => "▲",
            Self::Escape => "↗",
            Self::Death => "†",
            Self::Comeback => "↺",
            Self::Contract => "§",
            Self::Golden => "✧",
            Self::Remnant => "♥",
            Self::Coilcraft => "◎",
            Self::Trail => "🧭",
            Self::Reflex => "⚡",
            Self::Territory => "🖌",
            Self::Hunt => "🏹",
            Self::Season => "🍂",
            Self::Shadow => "🌑",
            Self::Music => "𝄞",
            Self::Rattle => "∿",
            Self::Rival => "⚔",
            Self::Objective => "🎯",
            Self::Finale => "■",
            Self::Scent => "👃",
            Self::Terrain => "⛰",
            Self::Water => "🌊",
            Self::Flora => "🌿",
            Self::Wind => "🌬",
            Self::Thermal => "🌡",
            Self::Echo => "🔊",
            Self::Decay => "🍂",
            Self::Fire => "🔥",
            Self::Mycelium => "🍄",
            Self::Pollinator => "🐝",
            Self::Aviary => "🐦",
            Self::Burrow => "🦡",
            Self::Dew => "💧",
            Self::Firefly => "✨",
            Self::Tide => "🌙",
            Self::Butterfly => "🦋",
            Self::Frog => "🐸",
            Self::Dragonfly => "⋈",
            Self::Snail => "🐌",
            Self::Hedgehog => "🦔",
            Self::Cricket => "🦗",
            Self::Owl => "🦉",
            Self::Deer => "🦌",
            Self::Fox => "🦊",
            Self::Rabbit => "🐰",
            Self::Trophic => "🕸",
            Self::Frost => "🧊",
            Self::Beaver => "🦫",
            Self::Aurora => "🌌",
            Self::Badger => "🦡",
            Self::Bat => "🦇",
            Self::Otter => "🦦",
            Self::Wolf => "🐺",
            Self::Lynx => "🐱",
            Self::Bear => "🐻",
            Self::Squirrel => "🐿",
            Self::Mole => "⛏",
            Self::Crane => "🪶",
            Self::Weasel => "🐾",
            Self::Boar => "🐗",
            Self::Ant => "🐜",
            Self::Heron => "🪶",
            Self::Raccoon => "🦝",
            Self::Skunk => "🦨",
            Self::Opossum => "opossum",
            Self::Porcupine => "porcupine",
            Self::Armadillo => "armadillo",
            Self::Platypus => "platypus",
            Self::Pangolin => "pangolin",
            Self::Chameleon => "chameleon",
            Self::Axolotl => "axolotl",
            Self::Capybara => "capybara",
            Self::Meerkat => "meerkat",
            Self::Kangaroo => "kangaroo",
            Self::Wombat => "wombat",
            Self::Echidna => "echidna",
            Self::Koala => "koala",
            Self::Bilby => "bilby",
            Self::Quokka => "quokka",
            Self::SugarGlider => "sugar_glider",
            Self::Devil => "devil",
            Self::Numbat => "numbat",
            Self::Quoll => "quoll",
            Self::Bandicoot => "bandicoot",
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Opening => "opening",
            Self::Feast => "feast",
            Self::Chain => "chain",
            Self::Milestone => "milestone",
            Self::Danger => "danger",
            Self::Escape => "escape",
            Self::Death => "death",
            Self::Comeback => "comeback",
            Self::Contract => "contract",
            Self::Golden => "golden forage",
            Self::Remnant => "remnant",
            Self::Coilcraft => "coilcraft",
            Self::Trail => "trail",
            Self::Reflex => "reflex",
            Self::Territory => "territory",
            Self::Hunt => "hunt",
            Self::Season => "season",
            Self::Shadow => "shadow",
            Self::Music => "music",
            Self::Rattle => "rattle",
            Self::Rival => "rival",
            Self::Objective => "objective",
            Self::Finale => "finale",
            Self::Scent => "scent",
            Self::Terrain => "terrain",
            Self::Water => "water",
            Self::Flora => "flora",
            Self::Wind => "wind",
            Self::Thermal => "thermal",
            Self::Echo => "echo",
            Self::Decay => "decay",
            Self::Fire => "fire",
            Self::Mycelium => "mycelium",
            Self::Pollinator => "pollinator",
            Self::Aviary => "aviary",
            Self::Burrow => "burrow",
            Self::Dew => "dew",
            Self::Firefly => "firefly",
            Self::Tide => "tide",
            Self::Butterfly => "butterfly",
            Self::Frog => "frog",
            Self::Dragonfly => "dragonfly",
            Self::Snail => "snail",
            Self::Hedgehog => "hedgehog",
            Self::Cricket => "cricket",
            Self::Owl => "owl",
            Self::Deer => "deer",
            Self::Fox => "fox",
            Self::Rabbit => "rabbit",
            Self::Trophic => "trophic",
            Self::Frost => "frost",
            Self::Beaver => "beaver",
            Self::Aurora => "aurora",
            Self::Badger => "badger",
            Self::Bat => "bat",
            Self::Otter => "otter",
            Self::Wolf => "wolf",
            Self::Lynx => "lynx",
            Self::Bear => "bear",
            Self::Squirrel => "squirrel",
            Self::Mole => "mole",
            Self::Crane => "crane",
            Self::Weasel => "weasel",
            Self::Boar => "boar",
            Self::Ant => "ant",
            Self::Heron => "heron",
            Self::Raccoon => "raccoon",
            Self::Skunk => "skunk",
            Self::Opossum => "opossum",
            Self::Porcupine => "porcupine",
            Self::Armadillo => "armadillo",
            Self::Platypus => "platypus",
            Self::Pangolin => "pangolin",
            Self::Chameleon => "chameleon",
            Self::Axolotl => "axolotl",
            Self::Capybara => "capybara",
            Self::Meerkat => "meerkat",
            Self::Kangaroo => "kangaroo",
            Self::Wombat => "wombat",
            Self::Echidna => "echidna",
            Self::Koala => "koala",
            Self::Bilby => "bilby",
            Self::Quokka => "quokka",
            Self::SugarGlider => "sugar_glider",
            Self::Devil => "devil",
            Self::Numbat => "numbat",
            Self::Quoll => "quoll",
            Self::Bandicoot => "bandicoot",
        }
    }
}

/// One remembered moment of the run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChronicleBeat {
    pub tick: u64,
    pub kind: BeatKind,
    pub headline: String,
    pub detail: String,
    /// Editorial weight 0..=100: how much this moment mattered.
    pub weight: u8,
    pub score: u32,
    pub length: u32,
    /// How many same-kind moments merged into this entry.
    pub merged: u32,
}

impl Default for ChronicleBeat {
    fn default() -> Self {
        Self {
            tick: 0,
            kind: BeatKind::Opening,
            headline: String::new(),
            detail: String::new(),
            weight: 0,
            score: 0,
            length: 0,
            merged: 1,
        }
    }
}

/// One downsampled point of the run arc.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChronicleSample {
    pub tick: u64,
    pub score: u32,
    pub length: u32,
    pub danger: u8,
    pub chain: u32,
}

/// The kind of next-run objective the chronicle can set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChronicleObjectiveKind {
    SurviveTicks,
    EatFood,
    BestChain,
    CompleteContracts,
    GoldenForage,
    CatchPrey,
    Enclosures,
    ShadowFeasts,
    ReflexDodges,
    ReclaimHearts,
    TerritoryPeak,
    Trailblazers,
    Score,
}

impl ChronicleObjectiveKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SurviveTicks => "survival",
            Self::EatFood => "appetite",
            Self::BestChain => "chain",
            Self::CompleteContracts => "contracts",
            Self::GoldenForage => "golden forage",
            Self::CatchPrey => "the hunt",
            Self::Enclosures => "territory",
            Self::ShadowFeasts => "shadow feasts",
            Self::ReflexDodges => "reflex",
            Self::ReclaimHearts => "remnant hearts",
            Self::TerritoryPeak => "turf",
            Self::Trailblazers => "trailblazing",
            Self::Score => "score",
        }
    }
}

/// A concrete target carried from one run into the next.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChronicleObjective {
    pub kind: ChronicleObjectiveKind,
    pub target: u32,
    /// Why the chronicle set it, in one short clause.
    pub rationale: String,
}

impl Default for ChronicleObjective {
    fn default() -> Self {
        Self {
            kind: ChronicleObjectiveKind::SurviveTicks,
            target: 200,
            rationale: String::new(),
        }
    }
}

impl ChronicleObjective {
    #[must_use]
    pub fn label(&self) -> String {
        match self.kind {
            ChronicleObjectiveKind::SurviveTicks => format!("Survive {} ticks", self.target),
            ChronicleObjectiveKind::EatFood => format!("Eat {} food", self.target),
            ChronicleObjectiveKind::BestChain => format!("Reach a chain of {}", self.target),
            ChronicleObjectiveKind::CompleteContracts => {
                format!("Complete {} contracts", self.target)
            },
            ChronicleObjectiveKind::GoldenForage => {
                format!("Harvest {} golden forage", self.target)
            },
            ChronicleObjectiveKind::CatchPrey => format!("Catch {} prey", self.target),
            ChronicleObjectiveKind::Enclosures => {
                format!("Close {} territory enclosures", self.target)
            },
            ChronicleObjectiveKind::ShadowFeasts => {
                format!("Eat {} shadow feasts", self.target)
            },
            ChronicleObjectiveKind::ReflexDodges => {
                format!("Land {} reflex dodges", self.target)
            },
            ChronicleObjectiveKind::ReclaimHearts => {
                format!("Reclaim {} remnant hearts", self.target)
            },
            ChronicleObjectiveKind::TerritoryPeak => {
                format!("Hold {}% of the board", self.target / 10)
            },
            ChronicleObjectiveKind::Trailblazers => {
                format!("Earn {} Trailblazer bonuses", self.target)
            },
            ChronicleObjectiveKind::Score => format!("Score {} points", self.target),
        }
    }

    /// Current progress toward the target under these signals.
    #[must_use]
    pub fn progress(&self, signals: &ChronicleSignals) -> u32 {
        let value = match self.kind {
            ChronicleObjectiveKind::SurviveTicks => {
                u32::try_from(signals.tick).unwrap_or(u32::MAX)
            },
            ChronicleObjectiveKind::EatFood => signals.food,
            ChronicleObjectiveKind::BestChain => signals.best_chain,
            ChronicleObjectiveKind::CompleteContracts => signals.contracts_done,
            ChronicleObjectiveKind::GoldenForage => signals.golden,
            ChronicleObjectiveKind::CatchPrey => signals.hunt_caught,
            ChronicleObjectiveKind::Enclosures => signals.enclosures,
            ChronicleObjectiveKind::ShadowFeasts => signals.shadow_feasts,
            ChronicleObjectiveKind::ReflexDodges => signals.reflex_dodges,
            ChronicleObjectiveKind::ReclaimHearts => signals.hearts,
            ChronicleObjectiveKind::TerritoryPeak => signals.territory_peak_permille,
            ChronicleObjectiveKind::Trailblazers => signals.trailblazers,
            ChronicleObjectiveKind::Score => signals.score,
        };
        value.min(self.target)
    }

    #[must_use]
    pub fn is_complete(&self, signals: &ChronicleSignals) -> bool {
        self.progress(signals) >= self.target
    }
}

/// Everything the chronicle listens to, gathered once per tick from
/// the subsystems that already keep these counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChronicleSignals {
    pub tick: u64,
    pub score: u32,
    pub high_score: u32,
    pub food: u32,
    pub length: u32,
    pub lives: u32,
    pub deaths: u32,
    pub chain: u32,
    pub best_chain: u32,
    pub longest_gap: u64,
    pub danger_severity: u8,
    pub danger_peak: u8,
    pub grazes: u32,
    pub graze_streak: u32,
    pub escapes: u32,
    pub reflex_dodges: u32,
    pub reflex_missed: u32,
    pub contracts_done: u32,
    pub contracts_failed: u32,
    pub golden: u32,
    pub hearts: u32,
    pub legacies: u32,
    pub guard_saves: u32,
    pub lashes: u32,
    pub sheds: u32,
    pub trailblazers: u32,
    pub best_flow: u32,
    pub enclosures: u32,
    pub territory_peak_permille: u32,
    pub hunt_caught: u32,
    pub season_turns: u32,
    pub attunements: u32,
    pub shadow_feasts: u32,
    pub umbral_entries: u32,
    pub climaxes: u32,
    pub dread_passages: u32,
    pub rattles: u32,
    pub rival_knockouts: u32,
    pub rival_stolen: u32,
    pub exhaustions: u32,
    pub input_dropped: u32,
    pub scent_bonuses: u32,
    pub scent_best_track: u32,
    pub terrain_summits: u32,
    pub terrain_gravity: u32,
    pub terrain_climbed: u32,
    pub water_springs: u32,
    pub water_surges: u32,
    pub water_best_surge: u32,
    pub flora_ambushes: u32,
    pub flora_best_conceal: u32,
    pub flora_planted: u32,
    pub wind_downwind: u32,
    pub wind_best_downwind: u32,
    pub wind_best_tailwind: u32,
    pub thermal_sweet: u32,
    pub thermal_best_warm: u32,
    pub thermal_best_bask: u32,
    pub echo_silent: u32,
    pub echo_best_quiet: u32,
    pub echo_noise_bolts: u32,
    pub decay_harvests: u32,
    pub decay_rich_made: u32,
    pub decay_rotted: u32,
    pub fire_ember_eats: u32,
    pub fire_cells_burned: u32,
    pub fire_peak_flames: u32,
    pub mycelium_harvests: u32,
    pub mycelium_planted: u32,
    pub mycelium_peak_fruiting: u32,
    pub pollinator_honey_harvests: u32,
    pub pollinator_pollinated: u32,
    pub pollinator_peak_bloom: u32,
    pub aviary_choruses: u32,
    pub aviary_seeds_dropped: u32,
    pub aviary_caught: u32,
    pub burrow_caught: u32,
    pub burrow_worms_eaten: u32,
    pub burrow_mounds: u32,
    pub dew_pearls: u32,
    pub dew_drinks: u32,
    pub dew_fog_banks: u32,
    pub firefly_caught: u32,
    pub firefly_synchronies: u32,
    pub firefly_lantern_ticks: u32,
    pub tide_gifts: u32,
    pub tide_high_waters: u32,
    pub tide_spring_tides: u32,
    pub butterfly_emergences: u32,
    pub butterfly_escorts: u32,
    pub butterfly_kaleidoscopes: u32,
    pub frog_choruses: u32,
    pub frog_duets: u32,
    pub frog_matured: u32,
    pub dragonfly_squadrons: u32,
    pub dragonfly_drafts: u32,
    pub dragonfly_matured: u32,
    pub snail_processions: u32,
    pub snail_paces: u32,
    pub snail_matured: u32,
    pub hedgehog_snuffles: u32,
    pub hedgehog_ambles: u32,
    pub hedgehog_matured: u32,
    pub hedgehog_tours: u32,
    pub hedgehog_anointings: u32,
    pub hedgehog_catches: u64,
    pub raccoon_gazes: u32,
    pub raccoon_shadows: u32,
    pub raccoon_matured: u32,
    pub raccoon_raids: u32,
    pub raccoon_intercepts: u32,
    pub skunk_surfeits: u32,
    pub skunk_escorts: u32,
    pub skunk_matured: u32,
    pub skunk_sprays: u32,
    pub skunk_respects: u32,
    pub opossum_passels: u32,
    pub opossum_vigils: u32,
    pub opossum_matured: u32,
    pub opossum_feigns: u32,
    pub opossum_revivals: u32,
    pub porcupine_prickles: u32,
    pub porcupine_respects: u32,
    pub porcupine_escorts: u32,
    pub porcupine_matured: u32,
    pub porcupine_bristles: u32,
    pub porcupine_sheds: u32,
    pub armadillo_rolls: u32,
    pub armadillo_respects: u32,
    pub armadillo_escorts: u32,
    pub armadillo_matured: u32,
    pub armadillo_leaps: u32,
    pub armadillo_rolled_shut: u32,
    pub platypus_creek_calls: u32,
    pub platypus_readings: u32,
    pub platypus_escorts: u32,
    pub platypus_matured: u32,
    pub platypus_splash_flees: u32,
    pub platypus_jabs: u32,
    pub pangolin_meetings: u32,
    pub pangolin_guards: u32,
    pub pangolin_matured: u32,
    pub pangolin_curls: u32,
    pub pangolin_scent_curls: u32,
    pub chameleon_gatherings: u32,
    pub chameleon_strikes: u32,
    pub chameleon_matured: u32,
    pub chameleon_flushes: u32,
    pub chameleon_witnessed_strikes: u32,
    pub axolotl_gatherings: u32,
    pub axolotl_gulps: u32,
    pub axolotl_matured: u32,
    pub axolotl_startles: u32,
    pub axolotl_witnessed_gulps: u32,
    pub capybara_gatherings: u32,
    pub capybara_bouts: u32,
    pub capybara_matured: u32,
    pub capybara_alarms: u32,
    pub capybara_witnessed_bouts: u32,
    pub meerkat_gatherings: u32,
    pub meerkat_watches: u32,
    pub meerkat_matured: u32,
    pub meerkat_alarms: u32,
    pub meerkat_witnessed_watches: u32,
    pub kangaroo_gatherings: u32,
    pub kangaroo_bouts: u32,
    pub kangaroo_matured: u32,
    pub kangaroo_thumps: u32,
    pub kangaroo_witnessed_bouts: u32,
    pub wombat_gatherings: u32,
    pub wombat_markings: u32,
    pub wombat_matured: u32,
    pub wombat_alarms: u32,
    pub wombat_witnessed_markings: u32,
    pub echidna_gatherings: u32,
    pub echidna_bouts: u32,
    pub echidna_matured: u32,
    pub echidna_curls: u32,
    pub echidna_witnessed_bouts: u32,
    pub koala_gatherings: u32,
    pub koala_bouts: u32,
    pub koala_matured: u32,
    pub koala_freezes: u32,
    pub koala_witnessed_bouts: u32,
    pub bilby_gatherings: u32,
    pub bilby_bouts: u32,
    pub bilby_matured: u32,
    pub bilby_scatters: u32,
    pub bilby_witnessed_bouts: u32,
    pub quokka_gatherings: u32,
    pub quokka_bouts: u32,
    pub quokka_matured: u32,
    pub quokka_scatters: u32,
    pub quokka_witnessed_bouts: u32,
    pub sugar_glider_gatherings: u32,
    pub sugar_glider_glides: u32,
    pub sugar_glider_matured: u32,
    pub sugar_glider_scatters: u32,
    pub sugar_glider_witnessed: u32,
    pub devil_gatherings: u32,
    pub devil_feasts: u32,
    pub devil_matured: u32,
    pub devil_scatters: u32,
    pub devil_witnessed: u32,
    pub numbat_gatherings: u32,
    pub numbat_bouts: u32,
    pub numbat_matured: u32,
    pub numbat_dashes: u32,
    pub numbat_witnessed: u32,
    pub quoll_rendezvous: u32,
    pub quoll_kills: u32,
    pub quoll_matured: u32,
    pub quoll_flights: u32,
    pub quoll_witnessed: u32,
    pub bandicoot_rendezvous: u32,
    pub bandicoot_finds: u32,
    pub bandicoot_matured: u32,
    pub bandicoot_flights: u32,
    pub bandicoot_witnessed: u32,
    pub cricket_choruses: u32,
    pub cricket_listens: u32,
    pub cricket_matured: u32,
    pub owl_parliaments: u32,
    pub owl_watches: u32,
    pub owl_matured: u32,
    pub deer_herds: u32,
    pub deer_companies: u32,
    pub deer_matured: u32,
    pub fox_skulks: u32,
    pub fox_shadows: u32,
    pub fox_matured: u32,
    pub rabbit_colonies: u32,
    pub rabbit_stillnesses: u32,
    pub rabbit_matured: u32,
    pub trophic_harmonies: u32,
    pub trophic_recoveries: u32,
    pub trophic_diversity_peak: u32,
    pub frost_crossings: u32,
    pub frost_breakthroughs: u32,
    pub frost_peak_ice: u32,
    pub beaver_crossings: u32,
    pub beaver_breaches: u32,
    pub beaver_peak_pond: u32,
    pub aurora_crossings: u32,
    pub aurora_substorms: u32,
    pub aurora_peak_lit: u32,
    pub badger_tours: u32,
    pub badger_digs: u32,
    pub badger_nights: u32,
    pub bat_tours: u32,
    pub bat_fledges: u32,
    pub bat_nights: u32,
    pub otter_tours: u32,
    pub otter_weanings: u32,
    pub otter_outings: u32,
    pub wolf_tours: u32,
    pub wolf_choruses: u32,
    pub wolf_outings: u32,
    pub lynx_tours: u32,
    pub lynx_kills: u32,
    pub lynx_outings: u32,
    pub bear_tours: u32,
    pub bear_emergences: u32,
    pub bear_outings: u32,
    pub squirrel_tours: u32,
    pub squirrel_sprouted: u32,
    pub squirrel_outings: u32,
    pub mole_tours: u32,
    pub mole_hills: u32,
    pub mole_shifts: u32,
    pub crane_tours: u32,
    pub crane_departures: u32,
    pub crane_arrivals: u32,
    pub weasel_tours: u32,
    pub weasel_kills: u64,
    pub weasel_dances: u64,
    pub boar_tours: u32,
    pub boar_charges: u64,
    pub boar_piglet_witnesses: u32,
    pub ant_tours: u32,
    pub ant_alarms: u32,
    pub ant_flights: u32,
    pub heron_tours: u32,
    pub heron_alarms: u32,
    pub heron_catches: u64,
}

/// Something the chronicle wants the frontend to announce.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChronicleEvent {
    Beat(ChronicleBeat),
    ObjectiveStarted(ChronicleObjective),
    ObjectiveCompleted(ChronicleObjective),
    Finale,
}

/// The chronicle itself: beats, arc samples, debrief state, and the
/// objective carried between runs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "finalized/announced/completed/awaiting are independent run flags"
)]
pub struct ChronicleEngine {
    pub beats: Vec<ChronicleBeat>,
    pub samples: Vec<ChronicleSample>,
    /// Current debrief page (0 front, 1 turning, 2 objective, 3+ ledger).
    pub page: usize,
    pub headline: String,
    pub verdict: String,
    pub cause: String,
    pub grade: char,
    pub finalized: bool,
    pub final_tick: u64,
    pub peak_score: u32,
    pub high_score_at_start: u32,
    pub peak_length: u32,
    pub peak_danger: u8,
    /// Objective set by the last finished run, for the next one.
    pub next_objective: Option<ChronicleObjective>,
    /// Objective this run is playing for.
    pub active_objective: Option<ChronicleObjective>,
    pub objective_announced: bool,
    pub objective_completed: bool,
    // Lifetime bookkeeping (survives resets).
    pub chronicles_finished: u32,
    pub objectives_completed: u32,
    pub beats_recorded: u32,
    pub beats_merged: u32,
    pub beats_pruned: u32,
    pub pages_turned: u32,
    prev: Option<ChronicleSignals>,
    awaiting_comeback: bool,
    score_after_last_death: u32,
}

impl ChronicleEngine {
    /// Start a fresh run. The objective the last chronicle set becomes
    /// this run's assignment; lifetime bookkeeping survives.
    pub fn reset_for_run(&mut self) {
        let active = if self.next_objective.is_some() {
            self.next_objective.take()
        } else if self.objective_completed {
            None
        } else {
            self.active_objective.take()
        };
        let finished = self.chronicles_finished;
        let completed = self.objectives_completed;
        let recorded = self.beats_recorded;
        let merged = self.beats_merged;
        let pruned = self.beats_pruned;
        let turned = self.pages_turned;
        *self = Self::default();
        self.active_objective = active;
        self.chronicles_finished = finished;
        self.objectives_completed = completed;
        self.beats_recorded = recorded;
        self.beats_merged = merged;
        self.beats_pruned = pruned;
        self.pages_turned = turned;
    }

    fn record(
        &mut self,
        signals: &ChronicleSignals,
        kind: BeatKind,
        headline: String,
        detail: String,
        weight: u8,
        events: &mut Vec<ChronicleEvent>,
    ) {
        // Routine same-kind moments merge inside the window so a
        // busy subsystem cannot flood the archive; deaths, finales,
        // and objectives always get their own entry.
        let mergeable = weight < 80
            && !matches!(
                kind,
                BeatKind::Death | BeatKind::Finale | BeatKind::Objective
            );
        let merge_index = if mergeable {
            self.beats
                .iter()
                .rposition(|beat| {
                    beat.kind == kind
                        && signals.tick.saturating_sub(beat.tick)
                            <= MERGE_WINDOW_TICKS
                })
        } else {
            None
        };
        if let Some(last) = merge_index.and_then(|index| self.beats.get_mut(index)) {
            last.tick = signals.tick;
            last.headline = headline;
            last.detail = detail;
            last.weight = last.weight.max(weight);
            last.score = signals.score;
            last.length = signals.length;
            last.merged = last.merged.saturating_add(1);
            self.beats_merged = self.beats_merged.saturating_add(1);
            return;
        }
        let beat = ChronicleBeat {
            tick: signals.tick,
            kind,
            headline,
            detail,
            weight,
            score: signals.score,
            length: signals.length,
            merged: 1,
        };
        self.beats_recorded = self.beats_recorded.saturating_add(1);
        if weight >= 70 {
            events.push(ChronicleEvent::Beat(beat.clone()));
        }
        self.beats.push(beat);
        self.prune();
    }

    fn prune(&mut self) {
        while self.beats.len() > MAX_BEATS {
            // Drop the weakest unprotected beat; the opening, deaths,
            // objectives, and the finale are the spine of the story.
            let victim = self
                .beats
                .iter()
                .enumerate()
                .filter(|(_, beat)| {
                    !matches!(
                        beat.kind,
                        BeatKind::Opening
                            | BeatKind::Death
                            | BeatKind::Objective
                            | BeatKind::Finale
                    )
                })
                .min_by_key(|(_, beat)| (beat.weight, beat.tick))
                .map(|(index, _)| index);
            match victim {
                Some(index) => {
                    self.beats.remove(index);
                    self.beats_pruned = self.beats_pruned.saturating_add(1);
                },
                None => break,
            }
        }
    }

    fn sample(&mut self, signals: &ChronicleSignals) {
        let due = self.samples.last().is_none_or(|last| {
            signals.tick.saturating_sub(last.tick) >= 10
                || signals.score != last.score && signals.tick != last.tick
        });
        if !due {
            return;
        }
        self.samples.push(ChronicleSample {
            tick: signals.tick,
            score: signals.score,
            length: signals.length,
            danger: signals.danger_severity,
            chain: signals.chain,
        });
        if self.samples.len() > MAX_SAMPLES {
            // Halve the resolution, keep the whole arc.
            let mut kept: Vec<ChronicleSample> =
                self.samples.iter().step_by(2).copied().collect();
            if let Some(&last) = self.samples.last()
                && kept.last() != Some(&last)
            {
                kept.push(last);
            }
            self.samples = kept;
        }
    }

    /// Observe one tick of subsystem counters and distil beats.
    #[expect(
        clippy::too_many_lines,
        reason = "one match arm per subsystem counter, kept in one place"
    )]
    pub fn observe(&mut self, signals: &ChronicleSignals) -> Vec<ChronicleEvent> {
        let mut events = Vec::new();
        self.peak_score = self.peak_score.max(signals.score);
        self.peak_length = self.peak_length.max(signals.length);
        self.peak_danger = self
            .peak_danger
            .max(signals.danger_severity)
            .max(signals.danger_peak);
        self.sample(signals);

        let Some(prev) = self.prev else {
            self.high_score_at_start = signals.high_score;
            self.record(
                signals,
                BeatKind::Opening,
                "The coil sets out".to_string(),
                format!("length {} · {} lives", signals.length, signals.lives),
                40,
                &mut events,
            );
            if let Some(objective) = &self.active_objective
                && !self.objective_announced
            {
                self.objective_announced = true;
                events.push(ChronicleEvent::ObjectiveStarted(objective.clone()));
            }
            self.prev = Some(*signals);
            return events;
        };

        // Death and comeback: the spine of most runs.
        if signals.deaths > prev.deaths {
            self.awaiting_comeback = true;
            self.score_after_last_death = signals.score;
            self.record(
                signals,
                BeatKind::Death,
                format!("Death {} — {} lives left", signals.deaths, signals.lives),
                format!("score {} at length {}", signals.score, signals.length),
                92,
                &mut events,
            );
        } else if self.awaiting_comeback && signals.food > prev.food {
            self.awaiting_comeback = false;
            self.record(
                signals,
                BeatKind::Comeback,
                "Back on the board, eating again".to_string(),
                format!("first meal after death {}", signals.deaths),
                74,
                &mut events,
            );
        }

        // Milestones.
        for &mark in &SCORE_MILESTONES {
            if prev.score < mark && signals.score >= mark {
                self.record(
                    signals,
                    BeatKind::Milestone,
                    format!("{mark} points"),
                    format!("food {} · chain {}", signals.food, signals.best_chain),
                    62,
                    &mut events,
                );
            }
        }
        for &mark in &FOOD_MILESTONES {
            if prev.food < mark && signals.food >= mark {
                let (headline, weight) = if mark == 1 {
                    ("First meal".to_string(), 52)
                } else {
                    (format!("{mark} food eaten"), 56)
                };
                self.record(
                    signals,
                    BeatKind::Feast,
                    headline,
                    format!("length {} · score {}", signals.length, signals.score),
                    weight,
                    &mut events,
                );
            }
        }
        for &mark in &CHAIN_MILESTONES {
            if prev.best_chain < mark && signals.best_chain >= mark {
                self.record(
                    signals,
                    BeatKind::Chain,
                    format!("Chain of {mark}"),
                    "the combo window is shrinking".to_string(),
                    68,
                    &mut events,
                );
            }
        }
        for &mark in &LENGTH_MILESTONES {
            if prev.length < mark && signals.length >= mark {
                self.record(
                    signals,
                    BeatKind::Milestone,
                    format!("Length {mark}"),
                    format!("score {}", signals.score),
                    60,
                    &mut events,
                );
            }
        }

        // Danger, escapes, reflexes.
        if prev.danger_severity < 3 && signals.danger_severity >= 3 {
            self.record(
                signals,
                BeatKind::Danger,
                "The trap closes".to_string(),
                format!("danger severity {}", signals.danger_severity),
                72,
                &mut events,
            );
        }
        if signals.escapes > prev.escapes {
            self.record(
                signals,
                BeatKind::Escape,
                "Escaped the pocket".to_string(),
                format!("{} escapes this run", signals.escapes),
                70,
                &mut events,
            );
        } else if signals.graze_streak >= 5 && prev.graze_streak < 5 {
            self.record(
                signals,
                BeatKind::Escape,
                format!("Graze streak x{}", signals.graze_streak),
                "living alongside the hazard".to_string(),
                64,
                &mut events,
            );
        }
        if signals.reflex_dodges > prev.reflex_dodges {
            self.record(
                signals,
                BeatKind::Reflex,
                "Reflex dodge".to_string(),
                format!("{} fatal cells refused", signals.reflex_dodges),
                76,
                &mut events,
            );
        }

        // Subsystem counters: one beat kind each, merged when busy.
        if signals.contracts_done > prev.contracts_done {
            self.record(
                signals,
                BeatKind::Contract,
                format!("Contract {} complete", signals.contracts_done),
                format!("{} failed", signals.contracts_failed),
                66,
                &mut events,
            );
        }
        if signals.golden > prev.golden {
            self.record(
                signals,
                BeatKind::Golden,
                "Golden forage".to_string(),
                format!("{} golden this run", signals.golden),
                64,
                &mut events,
            );
        }
        if signals.hearts > prev.hearts || signals.legacies > prev.legacies {
            self.record(
                signals,
                BeatKind::Remnant,
                "The dead give something back".to_string(),
                format!(
                    "{} hearts · {} legacies",
                    signals.hearts, signals.legacies
                ),
                78,
                &mut events,
            );
        }
        if signals.guard_saves > prev.guard_saves {
            self.record(
                signals,
                BeatKind::Coilcraft,
                "Coil Guard absorbs the blow".to_string(),
                format!("{} fatal blows absorbed", signals.guard_saves),
                80,
                &mut events,
            );
        } else if signals.lashes > prev.lashes || signals.sheds > prev.sheds {
            self.record(
                signals,
                BeatKind::Coilcraft,
                "The body is spent as a weapon".to_string(),
                format!("{} lashes · {} sheds", signals.lashes, signals.sheds),
                58,
                &mut events,
            );
        }
        if signals.trailblazers > prev.trailblazers {
            self.record(
                signals,
                BeatKind::Trail,
                "Trailblazer route completed".to_string(),
                format!("best flow {}", signals.best_flow),
                60,
                &mut events,
            );
        }
        if signals.enclosures > prev.enclosures {
            self.record(
                signals,
                BeatKind::Territory,
                format!("Enclosure {}", signals.enclosures),
                format!("peak turf {}%", signals.territory_peak_permille / 10),
                62,
                &mut events,
            );
        }
        if signals.hunt_caught > prev.hunt_caught {
            self.record(
                signals,
                BeatKind::Hunt,
                format!("Prey caught ({})", signals.hunt_caught),
                "the hunt pays".to_string(),
                64,
                &mut events,
            );
        }
        if signals.season_turns > prev.season_turns
            || signals.attunements > prev.attunements
        {
            self.record(
                signals,
                BeatKind::Season,
                "The year turns".to_string(),
                format!(
                    "{} season turns · {} attunements",
                    signals.season_turns, signals.attunements
                ),
                58,
                &mut events,
            );
        }
        if signals.umbral_entries > prev.umbral_entries {
            self.record(
                signals,
                BeatKind::Shadow,
                "Umbral".to_string(),
                format!("{} shadow feasts", signals.shadow_feasts),
                72,
                &mut events,
            );
        } else if signals.shadow_feasts > prev.shadow_feasts {
            self.record(
                signals,
                BeatKind::Shadow,
                "Feast in the shade".to_string(),
                format!("{} shadow feasts", signals.shadow_feasts),
                56,
                &mut events,
            );
        }
        if signals.climaxes > prev.climaxes {
            self.record(
                signals,
                BeatKind::Music,
                "The band hits Climax".to_string(),
                format!("{} dread passages", signals.dread_passages),
                54,
                &mut events,
            );
        }
        if signals.rattles > prev.rattles {
            self.record(
                signals,
                BeatKind::Rattle,
                "Tail rattling".to_string(),
                format!("{} rattle warnings", signals.rattles),
                66,
                &mut events,
            );
        }
        if signals.scent_bonuses > prev.scent_bonuses {
            self.record(
                signals,
                BeatKind::Scent,
                "Followed the nose home".to_string(),
                format!(
                    "{} tracked arrival(s) · best track {} steps",
                    signals.scent_bonuses, signals.scent_best_track
                ),
                62,
                &mut events,
            );
        }
        if signals.terrain_summits > prev.terrain_summits {
            self.record(
                signals,
                BeatKind::Terrain,
                "Stood on the summit".to_string(),
                format!(
                    "{} summit(s) claimed · {} levels climbed",
                    signals.terrain_summits, signals.terrain_climbed
                ),
                68,
                &mut events,
            );
        } else if signals.terrain_gravity > prev.terrain_gravity {
            self.record(
                signals,
                BeatKind::Terrain,
                "Gravity fed the snake".to_string(),
                format!(
                    "{} gravity bonus(es) · {} levels climbed",
                    signals.terrain_gravity, signals.terrain_climbed
                ),
                58,
                &mut events,
            );
        }
        if signals.water_springs > prev.water_springs {
            self.record(
                signals,
                BeatKind::Water,
                "Drank at the spring".to_string(),
                format!(
                    "{} spring(s) claimed · best surge {} steps",
                    signals.water_springs, signals.water_best_surge
                ),
                66,
                &mut events,
            );
        } else if signals.water_surges > prev.water_surges {
            self.record(
                signals,
                BeatKind::Water,
                "The river carried the snake".to_string(),
                format!(
                    "{} surge bonus(es) · best surge {} steps",
                    signals.water_surges, signals.water_best_surge
                ),
                56,
                &mut events,
            );
        }
        if signals.flora_ambushes > prev.flora_ambushes {
            self.record(
                signals,
                BeatKind::Flora,
                "Struck from the undergrowth".to_string(),
                format!(
                    "{} ambush(es) · best concealment {} ticks · {} seed(s) planted",
                    signals.flora_ambushes,
                    signals.flora_best_conceal,
                    signals.flora_planted
                ),
                62,
                &mut events,
            );
        } else if signals.flora_planted >= 5
            && prev.flora_planted < 5
        {
            self.record(
                signals,
                BeatKind::Flora,
                "The snake gardened the meadow".to_string(),
                format!(
                    "{} seed(s) planted · best concealment {} ticks",
                    signals.flora_planted,
                    signals.flora_best_conceal
                ),
                48,
                &mut events,
            );
        }
        if signals.wind_downwind > prev.wind_downwind {
            self.record(
                signals,
                BeatKind::Wind,
                "Struck from downwind".to_string(),
                format!(
                    "{} downwind bonus(es) · best approach {} steps · best tailwind {} steps",
                    signals.wind_downwind,
                    signals.wind_best_downwind,
                    signals.wind_best_tailwind
                ),
                60,
                &mut events,
            );
        } else if signals.wind_best_tailwind >= 24
            && prev.wind_best_tailwind < 24
        {
            self.record(
                signals,
                BeatKind::Wind,
                "Rode the long tailwind".to_string(),
                format!(
                    "best tailwind {} steps · best downwind approach {} steps",
                    signals.wind_best_tailwind,
                    signals.wind_best_downwind
                ),
                46,
                &mut events,
            );
        }
        if signals.thermal_sweet > prev.thermal_sweet {
            self.record(
                signals,
                BeatKind::Thermal,
                "Ate at the perfect temperature".to_string(),
                format!(
                    "{} sweet bonus(es) · best warm streak {} ticks · best bask {} ticks",
                    signals.thermal_sweet,
                    signals.thermal_best_warm,
                    signals.thermal_best_bask
                ),
                58,
                &mut events,
            );
        } else if signals.thermal_best_bask >= 120
            && prev.thermal_best_bask < 120
        {
            self.record(
                signals,
                BeatKind::Thermal,
                "Basked like it owned the sun".to_string(),
                format!(
                    "best bask {} ticks · best warm streak {} ticks",
                    signals.thermal_best_bask,
                    signals.thermal_best_warm
                ),
                44,
                &mut events,
            );
        }
        if signals.echo_silent > prev.echo_silent {
            self.record(
                signals,
                BeatKind::Echo,
                "Took it without a sound".to_string(),
                format!(
                    "{} silent catch(es) · best quiet streak {} ticks · {} prey bolted by noise",
                    signals.echo_silent,
                    signals.echo_best_quiet,
                    signals.echo_noise_bolts
                ),
                58,
                &mut events,
            );
        } else if signals.echo_best_quiet >= 120
            && prev.echo_best_quiet < 120
        {
            self.record(
                signals,
                BeatKind::Echo,
                "Moved like weather, not a snake".to_string(),
                format!(
                    "best quiet streak {} ticks · {} prey bolted by noise",
                    signals.echo_best_quiet,
                    signals.echo_noise_bolts
                ),
                44,
                &mut events,
            );
        }
        if signals.decay_harvests > prev.decay_harvests {
            self.record(
                signals,
                BeatKind::Decay,
                "Ate from ground its kills had fed".to_string(),
                format!(
                    "{} harvest(s) · {} rich cell(s) made · {} mass rotted into soil",
                    signals.decay_harvests,
                    signals.decay_rich_made,
                    signals.decay_rotted
                ),
                56,
                &mut events,
            );
        } else if signals.decay_rich_made >= 4
            && prev.decay_rich_made < 4
        {
            self.record(
                signals,
                BeatKind::Decay,
                "The hunting ground turned rich".to_string(),
                format!(
                    "{} rich cell(s) made · {} mass rotted into soil",
                    signals.decay_rich_made, signals.decay_rotted
                ),
                44,
                &mut events,
            );
        }
        if signals.fire_ember_eats > prev.fire_ember_eats {
            self.record(
                signals,
                BeatKind::Fire,
                "Struck from inside the smoke".to_string(),
                format!(
                    "{} ember eat(s) · {} cell(s) burned out · peak {} aflame",
                    signals.fire_ember_eats,
                    signals.fire_cells_burned,
                    signals.fire_peak_flames
                ),
                58,
                &mut events,
            );
        } else if signals.fire_cells_burned >= 24
            && prev.fire_cells_burned < 24
        {
            self.record(
                signals,
                BeatKind::Fire,
                "The meadow burned and the ash stayed".to_string(),
                format!(
                    "{} cell(s) burned out · peak {} aflame",
                    signals.fire_cells_burned,
                    signals.fire_peak_flames
                ),
                46,
                &mut events,
            );
        }
        if signals.mycelium_harvests > prev.mycelium_harvests {
            self.record(
                signals,
                BeatKind::Mycelium,
                "Picked from the wood wide web".to_string(),
                format!(
                    "{} cap(s) harvested · {} colon(ies) planted · peak {} fruiting",
                    signals.mycelium_harvests,
                    signals.mycelium_planted,
                    signals.mycelium_peak_fruiting
                ),
                52,
                &mut events,
            );
        } else if signals.mycelium_peak_fruiting >= 10
            && prev.mycelium_peak_fruiting < 10
        {
            self.record(
                signals,
                BeatKind::Mycelium,
                "The rain woke the underground".to_string(),
                format!(
                    "peak {} caps fruiting at once",
                    signals.mycelium_peak_fruiting
                ),
                44,
                &mut events,
            );
        }
        if signals.pollinator_honey_harvests
            > prev.pollinator_honey_harvests
        {
            self.record(
                signals,
                BeatKind::Pollinator,
                "Robbed the colony".to_string(),
                format!(
                    "{} honey harvest(s) · {} pollination(s) · peak {} bloom cells",
                    signals.pollinator_honey_harvests,
                    signals.pollinator_pollinated,
                    signals.pollinator_peak_bloom
                ),
                56,
                &mut events,
            );
        } else if signals.pollinator_peak_bloom
            >= crate::game::SUPERBLOOM_CELLS
            && prev.pollinator_peak_bloom
                < crate::game::SUPERBLOOM_CELLS
        {
            self.record(
                signals,
                BeatKind::Pollinator,
                "The meadow opened".to_string(),
                format!(
                    "peak {} cells in open bloom",
                    signals.pollinator_peak_bloom
                ),
                46,
                &mut events,
            );
        }
        if signals.aviary_caught > prev.aviary_caught {
            self.record(
                signals,
                BeatKind::Aviary,
                "Took a bird from the grass".to_string(),
                format!(
                    "{} bird(s) caught · {} seed(s) the flock planted · {} chorus(es) heard",
                    signals.aviary_caught,
                    signals.aviary_seeds_dropped,
                    signals.aviary_choruses
                ),
                52,
                &mut events,
            );
        } else if signals.aviary_choruses
            > prev.aviary_choruses
        {
            self.record(
                signals,
                BeatKind::Aviary,
                "The dawn chorus".to_string(),
                format!(
                    "chorus {} · {} seed(s) dropped by the flock so far",
                    signals.aviary_choruses,
                    signals.aviary_seeds_dropped
                ),
                42,
                &mut events,
            );
        }
        if signals.burrow_caught > prev.burrow_caught {
            self.record(
                signals,
                BeatKind::Burrow,
                "Took a mole from its own tunnels".to_string(),
                format!(
                    "{} mole(s) caught · {} worm(s) eaten · {} molehill(s) raised",
                    signals.burrow_caught,
                    signals.burrow_worms_eaten,
                    signals.burrow_mounds
                ),
                52,
                &mut events,
            );
        } else if signals.burrow_worms_eaten
            >= prev.burrow_worms_eaten + 10
        {
            self.record(
                signals,
                BeatKind::Burrow,
                "The worm feast".to_string(),
                format!(
                    "{} worm(s) eaten · {} molehill(s) raised so far",
                    signals.burrow_worms_eaten,
                    signals.burrow_mounds
                ),
                42,
                &mut events,
            );
        }
        if signals.dew_pearls > prev.dew_pearls {
            self.record(
                signals,
                BeatKind::Dew,
                "Took the pearl off the web".to_string(),
                format!(
                    "{} pearl(s) collected · {} drink(s) of dew · {} fog bank(s) pooled",
                    signals.dew_pearls,
                    signals.dew_drinks,
                    signals.dew_fog_banks
                ),
                48,
                &mut events,
            );
        } else if signals.dew_drinks >= prev.dew_drinks + 6 {
            self.record(
                signals,
                BeatKind::Dew,
                "Drank the morning".to_string(),
                format!(
                    "{} drink(s) of dew so far · {} fog bank(s) pooled",
                    signals.dew_drinks, signals.dew_fog_banks
                ),
                40,
                &mut events,
            );
        }
        if signals.firefly_synchronies > prev.firefly_synchronies {
            self.record(
                signals,
                BeatKind::Firefly,
                "The meadow pulsed as one".to_string(),
                format!(
                    "{} synchrony wave(s) · {} firefly(ies) caught · {} lantern tick(s) carried",
                    signals.firefly_synchronies,
                    signals.firefly_caught,
                    signals.firefly_lantern_ticks
                ),
                50,
                &mut events,
            );
        } else if signals.firefly_caught >= prev.firefly_caught + 4 {
            self.record(
                signals,
                BeatKind::Firefly,
                "Carried the light".to_string(),
                format!(
                    "{} firefly(ies) caught so far · {} lantern tick(s) carried",
                    signals.firefly_caught,
                    signals.firefly_lantern_ticks
                ),
                42,
                &mut events,
            );
        }
        if signals.tide_spring_tides > prev.tide_spring_tides {
            self.record(
                signals,
                BeatKind::Tide,
                "The spring tide ran".to_string(),
                format!(
                    "{} spring tide(s) · {} high water(s) · {} gift(s) gathered from the flat",
                    signals.tide_spring_tides,
                    signals.tide_high_waters,
                    signals.tide_gifts
                ),
                48,
                &mut events,
            );
        } else if signals.tide_gifts >= prev.tide_gifts + 4 {
            self.record(
                signals,
                BeatKind::Tide,
                "Worked the mudflat".to_string(),
                format!(
                    "{} tide gift(s) gathered so far · {} high water(s) weathered",
                    signals.tide_gifts, signals.tide_high_waters
                ),
                42,
                &mut events,
            );
        }
        if signals.butterfly_kaleidoscopes
            > prev.butterfly_kaleidoscopes
        {
            self.record(
                signals,
                BeatKind::Butterfly,
                "A kaleidoscope gathered".to_string(),
                format!(
                    "{} kaleidoscope(s) · {} emergence(s) · {} escort(s) earned",
                    signals.butterfly_kaleidoscopes,
                    signals.butterfly_emergences,
                    signals.butterfly_escorts
                ),
                50,
                &mut events,
            );
        } else if signals.butterfly_escorts
            > prev.butterfly_escorts
        {
            self.record(
                signals,
                BeatKind::Butterfly,
                "Earned an escort".to_string(),
                format!(
                    "{} escort(s) earned · {} emergence(s) in the leaves",
                    signals.butterfly_escorts,
                    signals.butterfly_emergences
                ),
                44,
                &mut events,
            );
        }
        if signals.frog_choruses > prev.frog_choruses {
            self.record(
                signals,
                BeatKind::Frog,
                "A full chorus sang".to_string(),
                format!(
                    "{} chorus(es) · {} duet(s) completed · {} frog(s) matured",
                    signals.frog_choruses,
                    signals.frog_duets,
                    signals.frog_matured
                ),
                50,
                &mut events,
            );
        } else if signals.frog_duets > prev.frog_duets {
            self.record(
                signals,
                BeatKind::Frog,
                "Joined the duet".to_string(),
                format!(
                    "{} duet(s) completed · {} chorus(es) heard",
                    signals.frog_duets, signals.frog_choruses
                ),
                44,
                &mut events,
            );
        }
        if signals.dragonfly_squadrons
            > prev.dragonfly_squadrons
        {
            self.record(
                signals,
                BeatKind::Dragonfly,
                "A squadron took the pond".to_string(),
                format!(
                    "{} squadron(s) · {} draft(s) ridden · {} dragonfly(ies) matured",
                    signals.dragonfly_squadrons,
                    signals.dragonfly_drafts,
                    signals.dragonfly_matured
                ),
                50,
                &mut events,
            );
        } else if signals.dragonfly_drafts
            > prev.dragonfly_drafts
        {
            self.record(
                signals,
                BeatKind::Dragonfly,
                "Rode the draft".to_string(),
                format!(
                    "{} draft(s) ridden · {} squadron(s) seen",
                    signals.dragonfly_drafts,
                    signals.dragonfly_squadrons
                ),
                44,
                &mut events,
            );
        }
        if signals.snail_processions
            > prev.snail_processions
        {
            self.record(
                signals,
                BeatKind::Snail,
                "A procession took the damp ground".to_string(),
                format!(
                    "{} procession(s) · {} pace(s) kept · {} snail(s) matured",
                    signals.snail_processions,
                    signals.snail_paces,
                    signals.snail_matured
                ),
                50,
                &mut events,
            );
        } else if signals.snail_paces > prev.snail_paces {
            self.record(
                signals,
                BeatKind::Snail,
                "Kept pace with a snail".to_string(),
                format!(
                    "{} pace(s) kept · {} procession(s) seen",
                    signals.snail_paces,
                    signals.snail_processions
                ),
                44,
                &mut events,
            );
        }
        if signals.hedgehog_tours > prev.hedgehog_tours {
            self.record(
                signals,
                BeatKind::Hedgehog,
                "Toured every hedgehog feeding ground".to_string(),
                format!(
                    "{} tour(s) · {} anointing(s) · {} resident catch(es)",
                    signals.hedgehog_tours,
                    signals.hedgehog_anointings,
                    signals.hedgehog_catches
                ),
                52,
                &mut events,
            );
        } else if signals.hedgehog_anointings
            > prev.hedgehog_anointings
        {
            self.record(
                signals,
                BeatKind::Hedgehog,
                "The resident anointed itself".to_string(),
                format!(
                    "{} anointing(s) · {} resident catch(es)",
                    signals.hedgehog_anointings,
                    signals.hedgehog_catches
                ),
                46,
                &mut events,
            );
        } else if signals.hedgehog_snuffles
            > prev.hedgehog_snuffles
        {
            self.record(
                signals,
                BeatKind::Hedgehog,
                "A snuffle took the leaf litter".to_string(),
                format!(
                    "{} snuffle(s) · {} amble(s) along · {} hedgehog(s) matured",
                    signals.hedgehog_snuffles,
                    signals.hedgehog_ambles,
                    signals.hedgehog_matured
                ),
                50,
                &mut events,
            );
        } else if signals.hedgehog_ambles > prev.hedgehog_ambles {
            self.record(
                signals,
                BeatKind::Hedgehog,
                "Ambled along with a hedgehog".to_string(),
                format!(
                    "{} amble(s) along · {} snuffle(s) seen",
                    signals.hedgehog_ambles,
                    signals.hedgehog_snuffles
                ),
                44,
                &mut events,
            );
        }
        if signals.raccoon_intercepts > prev.raccoon_intercepts {
            self.record(
                signals,
                BeatKind::Raccoon,
                "Intercepted the bandit".to_string(),
                format!(
                    "{} intercept(s) · {} raid(s) · {} shadow(s) kept",
                    signals.raccoon_intercepts,
                    signals.raccoon_raids,
                    signals.raccoon_shadows
                ),
                52,
                &mut events,
            );
        } else if signals.raccoon_gazes > prev.raccoon_gazes {
            self.record(
                signals,
                BeatKind::Raccoon,
                "A gaze took the shore".to_string(),
                format!(
                    "{} gaze(s) · {} shadow(s) kept · {} raccoon(s) matured",
                    signals.raccoon_gazes,
                    signals.raccoon_shadows,
                    signals.raccoon_matured
                ),
                50,
                &mut events,
            );
        } else if signals.raccoon_shadows > prev.raccoon_shadows {
            self.record(
                signals,
                BeatKind::Raccoon,
                "Shadowed the bandit".to_string(),
                format!(
                    "{} shadow(s) kept · {} gaze(s) seen",
                    signals.raccoon_shadows,
                    signals.raccoon_gazes
                ),
                44,
                &mut events,
            );
        }
        if signals.skunk_respects > prev.skunk_respects {
            self.record(
                signals,
                BeatKind::Skunk,
                "Earned the skunk's respect".to_string(),
                format!(
                    "{} respect(s) · {} spray(s) · {} escort(s) kept",
                    signals.skunk_respects,
                    signals.skunk_sprays,
                    signals.skunk_escorts
                ),
                52,
                &mut events,
            );
        } else if signals.skunk_surfeits > prev.skunk_surfeits {
            self.record(
                signals,
                BeatKind::Skunk,
                "A surfeit took the meadow".to_string(),
                format!(
                    "{} surfeit(s) · {} escort(s) kept · {} skunk(s) matured",
                    signals.skunk_surfeits,
                    signals.skunk_escorts,
                    signals.skunk_matured
                ),
                50,
                &mut events,
            );
        } else if signals.skunk_escorts > prev.skunk_escorts {
            self.record(
                signals,
                BeatKind::Skunk,
                "Escorted the surfeit".to_string(),
                format!(
                    "{} escort(s) kept · {} surfeit(s) seen",
                    signals.skunk_escorts,
                    signals.skunk_surfeits
                ),
                44,
                &mut events,
            );
        }
        if signals.opossum_vigils > prev.opossum_vigils {
            self.record(
                signals,
                BeatKind::Opossum,
                "Kept vigil until it revived".to_string(),
                format!(
                    "{} vigil(s) · {} feign(s) · {} revival(s)",
                    signals.opossum_vigils,
                    signals.opossum_feigns,
                    signals.opossum_revivals
                ),
                52,
                &mut events,
            );
        } else if signals.opossum_passels > prev.opossum_passels {
            self.record(
                signals,
                BeatKind::Opossum,
                "A passel took the thicket".to_string(),
                format!(
                    "{} passel(s) · {} vigil(s) kept · {} opossum(s) matured",
                    signals.opossum_passels,
                    signals.opossum_vigils,
                    signals.opossum_matured
                ),
                50,
                &mut events,
            );
        } else if signals.opossum_feigns > prev.opossum_feigns {
            self.record(
                signals,
                BeatKind::Opossum,
                "It played dead".to_string(),
                format!(
                    "{} feign(s) · {} revival(s) · {} vigil(s) kept",
                    signals.opossum_feigns,
                    signals.opossum_revivals,
                    signals.opossum_vigils
                ),
                44,
                &mut events,
            );
        }
        if signals.porcupine_respects > prev.porcupine_respects
            || signals.porcupine_escorts > prev.porcupine_escorts
        {
            self.record(
                signals,
                BeatKind::Porcupine,
                "Manners beside the quills".to_string(),
                format!(
                    "{} respect(s) · {} escort(s) · {} bristle(s)",
                    signals.porcupine_respects,
                    signals.porcupine_escorts,
                    signals.porcupine_bristles
                ),
                52,
                &mut events,
            );
        } else if signals.porcupine_prickles
            > prev.porcupine_prickles
        {
            self.record(
                signals,
                BeatKind::Porcupine,
                "A prickle took the night woods".to_string(),
                format!(
                    "{} prickle(s) · {} respect(s) paid · {} porcupine(s) matured",
                    signals.porcupine_prickles,
                    signals.porcupine_respects,
                    signals.porcupine_matured
                ),
                50,
                &mut events,
            );
        } else if signals.porcupine_sheds > prev.porcupine_sheds {
            self.record(
                signals,
                BeatKind::Porcupine,
                "Quills shed in warning".to_string(),
                format!(
                    "{} shed(s) · {} bristle(s) · {} respect(s) paid",
                    signals.porcupine_sheds,
                    signals.porcupine_bristles,
                    signals.porcupine_respects
                ),
                44,
                &mut events,
            );
        }
        if signals.armadillo_respects > prev.armadillo_respects
            || signals.armadillo_escorts > prev.armadillo_escorts
        {
            self.record(
                signals,
                BeatKind::Armadillo,
                "Patience beside the ball".to_string(),
                format!(
                    "{} respect(s) · {} escort(s) · {} leap(s)",
                    signals.armadillo_respects,
                    signals.armadillo_escorts,
                    signals.armadillo_leaps
                ),
                52,
                &mut events,
            );
        } else if signals.armadillo_rolls > prev.armadillo_rolls {
            self.record(
                signals,
                BeatKind::Armadillo,
                "A roll took the night ground".to_string(),
                format!(
                    "{} roll(s) · {} respect(s) paid · {} armadillo(s) matured",
                    signals.armadillo_rolls,
                    signals.armadillo_respects,
                    signals.armadillo_matured
                ),
                50,
                &mut events,
            );
        } else if signals.armadillo_rolled_shut
            > prev.armadillo_rolled_shut
        {
            self.record(
                signals,
                BeatKind::Armadillo,
                "Rolled shut in warning".to_string(),
                format!(
                    "{} rolled shut · {} leap(s) · {} respect(s) paid",
                    signals.armadillo_rolled_shut,
                    signals.armadillo_leaps,
                    signals.armadillo_respects
                ),
                44,
                &mut events,
            );
        }
        if signals.platypus_readings > prev.platypus_readings
            || signals.platypus_escorts > prev.platypus_escorts
        {
            self.record(
                signals,
                BeatKind::Platypus,
                "Stillness read by electricity".to_string(),
                format!(
                    "{} reading(s) · {} escort(s) · {} splash-flee(s)",
                    signals.platypus_readings,
                    signals.platypus_escorts,
                    signals.platypus_splash_flees
                ),
                52,
                &mut events,
            );
        } else if signals.platypus_jabs > prev.platypus_jabs {
            self.record(
                signals,
                BeatKind::Platypus,
                "The spur was not a bluff".to_string(),
                format!(
                    "{} jab(s) · {} reading(s) paid · {} platypus(es) matured",
                    signals.platypus_jabs,
                    signals.platypus_readings,
                    signals.platypus_matured
                ),
                50,
                &mut events,
            );
        } else if signals.platypus_creek_calls
            > prev.platypus_creek_calls
        {
            self.record(
                signals,
                BeatKind::Platypus,
                "Solitary bills shared the creek".to_string(),
                format!(
                    "{} gathering(s) · {} reading(s) paid · {} platypus(es) matured",
                    signals.platypus_creek_calls,
                    signals.platypus_readings,
                    signals.platypus_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.pangolin_guards > prev.pangolin_guards {
            self.record(
                signals,
                BeatKind::Pangolin,
                "The ball was guarded, not poked".to_string(),
                format!(
                    "{} guard(s) · {} curl(s) · {} by scent",
                    signals.pangolin_guards,
                    signals.pangolin_curls,
                    signals.pangolin_scent_curls
                ),
                52,
                &mut events,
            );
        } else if signals.pangolin_scent_curls
            > prev.pangolin_scent_curls
        {
            self.record(
                signals,
                BeatKind::Pangolin,
                "Scented upwind, curled shut".to_string(),
                format!(
                    "{} scent curl(s) · {} guard(s) paid · {} pangolin(s) matured",
                    signals.pangolin_scent_curls,
                    signals.pangolin_guards,
                    signals.pangolin_matured
                ),
                50,
                &mut events,
            );
        } else if signals.pangolin_meetings
            > prev.pangolin_meetings
        {
            self.record(
                signals,
                BeatKind::Pangolin,
                "Solitary scales shared the night".to_string(),
                format!(
                    "{} meeting(s) · {} guard(s) paid · {} pangolin(s) matured",
                    signals.pangolin_meetings,
                    signals.pangolin_guards,
                    signals.pangolin_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.chameleon_witnessed_strikes
            > prev.chameleon_witnessed_strikes
        {
            self.record(
                signals,
                BeatKind::Chameleon,
                "The tongue struck under witness".to_string(),
                format!(
                    "{} witnessed strike(s) · {} flush(es)",
                    signals.chameleon_witnessed_strikes,
                    signals.chameleon_flushes
                ),
                52,
                &mut events,
            );
        } else if signals.chameleon_flushes > prev.chameleon_flushes
        {
            self.record(
                signals,
                BeatKind::Chameleon,
                "Flushed bright from the leaves".to_string(),
                format!(
                    "{} flush(es) · {} witnessed strike(s) paid · {} chameleon(s) matured",
                    signals.chameleon_flushes,
                    signals.chameleon_witnessed_strikes,
                    signals.chameleon_matured
                ),
                50,
                &mut events,
            );
        } else if signals.chameleon_gatherings
            > prev.chameleon_gatherings
        {
            self.record(
                signals,
                BeatKind::Chameleon,
                "Solitary colours shared the canopy".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed strike(s) paid · {} chameleon(s) matured",
                    signals.chameleon_gatherings,
                    signals.chameleon_witnessed_strikes,
                    signals.chameleon_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.axolotl_witnessed_gulps
            > prev.axolotl_witnessed_gulps
        {
            self.record(
                signals,
                BeatKind::Axolotl,
                "The gulp landed under witness".to_string(),
                format!(
                    "{} witnessed gulp(s) · {} startle(s)",
                    signals.axolotl_witnessed_gulps,
                    signals.axolotl_startles
                ),
                52,
                &mut events,
            );
        } else if signals.axolotl_startles > prev.axolotl_startles
        {
            self.record(
                signals,
                BeatKind::Axolotl,
                "Gills clamped, darted from the reeds".to_string(),
                format!(
                    "{} startle(s) · {} witnessed gulp(s) paid · {} axolotl(s) matured",
                    signals.axolotl_startles,
                    signals.axolotl_witnessed_gulps,
                    signals.axolotl_matured
                ),
                50,
                &mut events,
            );
        } else if signals.axolotl_gatherings
            > prev.axolotl_gatherings
        {
            self.record(
                signals,
                BeatKind::Axolotl,
                "Gills shared the still water".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed gulp(s) paid · {} axolotl(s) matured",
                    signals.axolotl_gatherings,
                    signals.axolotl_witnessed_gulps,
                    signals.axolotl_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.capybara_witnessed_bouts
            > prev.capybara_witnessed_bouts
        {
            self.record(
                signals,
                BeatKind::Capybara,
                "The herd settled under witness".to_string(),
                format!(
                    "{} witnessed bout(s) · {} alarm(s)",
                    signals.capybara_witnessed_bouts,
                    signals.capybara_alarms
                ),
                52,
                &mut events,
            );
        } else if signals.capybara_alarms > prev.capybara_alarms
        {
            self.record(
                signals,
                BeatKind::Capybara,
                "Alarm bark, herd frozen, then the water".to_string(),
                format!(
                    "{} alarm(s) · {} witnessed bout(s) paid · {} capybara(s) matured",
                    signals.capybara_alarms,
                    signals.capybara_witnessed_bouts,
                    signals.capybara_matured
                ),
                50,
                &mut events,
            );
        } else if signals.capybara_gatherings
            > prev.capybara_gatherings
        {
            self.record(
                signals,
                BeatKind::Capybara,
                "The herd held the bank together".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed bout(s) paid · {} capybara(s) matured",
                    signals.capybara_gatherings,
                    signals.capybara_witnessed_bouts,
                    signals.capybara_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.meerkat_witnessed_watches
            > prev.meerkat_witnessed_watches
        {
            self.record(
                signals,
                BeatKind::Meerkat,
                "The watch held under witness".to_string(),
                format!(
                    "{} witnessed watch(es) · {} alarm(s)",
                    signals.meerkat_witnessed_watches,
                    signals.meerkat_alarms
                ),
                52,
                &mut events,
            );
        } else if signals.meerkat_alarms > prev.meerkat_alarms
        {
            self.record(
                signals,
                BeatKind::Meerkat,
                "Alarm call, mob to the bolt-holes".to_string(),
                format!(
                    "{} alarm(s) · {} witnessed watch(es) paid · {} meerkat(s) matured",
                    signals.meerkat_alarms,
                    signals.meerkat_witnessed_watches,
                    signals.meerkat_matured
                ),
                50,
                &mut events,
            );
        } else if signals.meerkat_gatherings
            > prev.meerkat_gatherings
        {
            self.record(
                signals,
                BeatKind::Meerkat,
                "The mob dug under a sentinel".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed watch(es) paid · {} meerkat(s) matured",
                    signals.meerkat_gatherings,
                    signals.meerkat_witnessed_watches,
                    signals.meerkat_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.kangaroo_witnessed_bouts
            > prev.kangaroo_witnessed_bouts
        {
            self.record(
                signals,
                BeatKind::Kangaroo,
                "The bout held under witness".to_string(),
                format!(
                    "{} witnessed bout(s) · {} thump(s)",
                    signals.kangaroo_witnessed_bouts,
                    signals.kangaroo_thumps
                ),
                52,
                &mut events,
            );
        } else if signals.kangaroo_thumps > prev.kangaroo_thumps
        {
            self.record(
                signals,
                BeatKind::Kangaroo,
                "A thump, and the mob bounded".to_string(),
                format!(
                    "{} thump(s) · {} witnessed bout(s) paid · {} kangaroo(s) matured",
                    signals.kangaroo_thumps,
                    signals.kangaroo_witnessed_bouts,
                    signals.kangaroo_matured
                ),
                50,
                &mut events,
            );
        } else if signals.kangaroo_gatherings
            > prev.kangaroo_gatherings
        {
            self.record(
                signals,
                BeatKind::Kangaroo,
                "The mob grazed the open ground".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed bout(s) paid · {} kangaroo(s) matured",
                    signals.kangaroo_gatherings,
                    signals.kangaroo_witnessed_bouts,
                    signals.kangaroo_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.wombat_witnessed_markings
            > prev.wombat_witnessed_markings
        {
            self.record(
                signals,
                BeatKind::Wombat,
                "The cubes stacked under witness".to_string(),
                format!(
                    "{} witnessed marking(s) · {} alarm(s)",
                    signals.wombat_witnessed_markings,
                    signals.wombat_alarms
                ),
                52,
                &mut events,
            );
        } else if signals.wombat_alarms > prev.wombat_alarms {
            self.record(
                signals,
                BeatKind::Wombat,
                "A dive, and the rump door plugged".to_string(),
                format!(
                    "{} alarm(s) · {} witnessed marking(s) paid · {} wombat(s) matured",
                    signals.wombat_alarms,
                    signals.wombat_witnessed_markings,
                    signals.wombat_matured
                ),
                50,
                &mut events,
            );
        } else if signals.wombat_gatherings
            > prev.wombat_gatherings
        {
            self.record(
                signals,
                BeatKind::Wombat,
                "The warren grazed over its burrows".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed marking(s) paid · {} wombat(s) matured",
                    signals.wombat_gatherings,
                    signals.wombat_witnessed_markings,
                    signals.wombat_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.echidna_witnessed_bouts
            > prev.echidna_witnessed_bouts
        {
            self.record(
                signals,
                BeatKind::Echidna,
                "The tongue flicked under witness".to_string(),
                format!(
                    "{} witnessed bout(s) · {} curl(s)",
                    signals.echidna_witnessed_bouts,
                    signals.echidna_curls
                ),
                52,
                &mut events,
            );
        } else if signals.echidna_curls > prev.echidna_curls {
            self.record(
                signals,
                BeatKind::Echidna,
                "Spine balls, spines out".to_string(),
                format!(
                    "{} curl(s) · {} witnessed bout(s) paid · {} echidna(s) matured",
                    signals.echidna_curls,
                    signals.echidna_witnessed_bouts,
                    signals.echidna_matured
                ),
                50,
                &mut events,
            );
        } else if signals.echidna_gatherings
            > prev.echidna_gatherings
        {
            self.record(
                signals,
                BeatKind::Echidna,
                "The shuffle worked its mounds".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed bout(s) paid · {} echidna(s) matured",
                    signals.echidna_gatherings,
                    signals.echidna_witnessed_bouts,
                    signals.echidna_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.koala_witnessed_bouts
            > prev.koala_witnessed_bouts
        {
            self.record(
                signals,
                BeatKind::Koala,
                "The canopy fed under witness".to_string(),
                format!(
                    "{} witnessed bout(s) · {} freeze(s)",
                    signals.koala_witnessed_bouts,
                    signals.koala_freezes
                ),
                52,
                &mut events,
            );
        } else if signals.koala_freezes > prev.koala_freezes {
            self.record(
                signals,
                BeatKind::Koala,
                "Frozen high in the canopy".to_string(),
                format!(
                    "{} freeze(s) · {} witnessed bout(s) paid · {} koala(s) matured",
                    signals.koala_freezes,
                    signals.koala_witnessed_bouts,
                    signals.koala_matured
                ),
                50,
                &mut events,
            );
        } else if signals.koala_gatherings
            > prev.koala_gatherings
        {
            self.record(
                signals,
                BeatKind::Koala,
                "The canopy worked its gum trees".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed bout(s) paid · {} koala(s) matured",
                    signals.koala_gatherings,
                    signals.koala_witnessed_bouts,
                    signals.koala_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.bilby_witnessed_bouts
            > prev.bilby_witnessed_bouts
        {
            self.record(
                signals,
                BeatKind::Bilby,
                "The warren dug under witness".to_string(),
                format!(
                    "{} witnessed bout(s) · {} scatter(s)",
                    signals.bilby_witnessed_bouts,
                    signals.bilby_scatters
                ),
                52,
                &mut events,
            );
        } else if signals.bilby_scatters > prev.bilby_scatters {
            self.record(
                signals,
                BeatKind::Bilby,
                "Scattered underground, vanished".to_string(),
                format!(
                    "{} scatter(s) · {} witnessed bout(s) paid · {} bilby(s) matured",
                    signals.bilby_scatters,
                    signals.bilby_witnessed_bouts,
                    signals.bilby_matured
                ),
                50,
                &mut events,
            );
        } else if signals.bilby_gatherings
            > prev.bilby_gatherings
        {
            self.record(
                signals,
                BeatKind::Bilby,
                "The warren worked its seed patches".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed bout(s) paid · {} bilby(s) matured",
                    signals.bilby_gatherings,
                    signals.bilby_witnessed_bouts,
                    signals.bilby_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.quokka_witnessed_bouts
            > prev.quokka_witnessed_bouts
        {
            self.record(
                signals,
                BeatKind::Quokka,
                "The thicket cropped under witness".to_string(),
                format!(
                    "{} witnessed bout(s) · {} scatter(s)",
                    signals.quokka_witnessed_bouts,
                    signals.quokka_scatters
                ),
                52,
                &mut events,
            );
        } else if signals.quokka_scatters > prev.quokka_scatters {
            self.record(
                signals,
                BeatKind::Quokka,
                "Scattered into cover, vanished".to_string(),
                format!(
                    "{} scatter(s) · {} witnessed bout(s) paid · {} quokka(s) matured",
                    signals.quokka_scatters,
                    signals.quokka_witnessed_bouts,
                    signals.quokka_matured
                ),
                50,
                &mut events,
            );
        } else if signals.quokka_gatherings
            > prev.quokka_gatherings
        {
            self.record(
                signals,
                BeatKind::Quokka,
                "The colony worked its browse shrubs".to_string(),
                format!(
                    "{} gathering(s) · {} witnessed bout(s) paid · {} quokka(s) matured",
                    signals.quokka_gatherings,
                    signals.quokka_witnessed_bouts,
                    signals.quokka_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.sugar_glider_witnessed
            > prev.sugar_glider_witnessed
        {
            self.record(
                signals,
                BeatKind::SugarGlider,
                "The glide landed under witness".to_string(),
                format!(
                    "{} witnessed glide(s)/bout(s) \u{b7} {} scatter(s)",
                    signals.sugar_glider_witnessed,
                    signals.sugar_glider_scatters
                ),
                52,
                &mut events,
            );
        } else if signals.sugar_glider_scatters
            > prev.sugar_glider_scatters
        {
            self.record(
                signals,
                BeatKind::SugarGlider,
                "Frozen into the nests, vanished".to_string(),
                format!(
                    "{} scatter(s) \u{b7} {} witnessed paid \u{b7} {} sugar glider(s) matured",
                    signals.sugar_glider_scatters,
                    signals.sugar_glider_witnessed,
                    signals.sugar_glider_matured
                ),
                50,
                &mut events,
            );
        } else if signals.sugar_glider_gatherings
            > prev.sugar_glider_gatherings
        {
            self.record(
                signals,
                BeatKind::SugarGlider,
                "The colony glided its sap trees".to_string(),
                format!(
                    "{} gathering(s) \u{b7} {} glide(s) \u{b7} {} sugar glider(s) matured",
                    signals.sugar_glider_gatherings,
                    signals.sugar_glider_glides,
                    signals.sugar_glider_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.devil_witnessed > prev.devil_witnessed {
            self.record(
                signals,
                BeatKind::Devil,
                "The feast crunched under witness".to_string(),
                format!(
                    "{} witnessed bout(s) \u{b7} {} scatter(s)",
                    signals.devil_witnessed,
                    signals.devil_scatters
                ),
                52,
                &mut events,
            );
        } else if signals.devil_scatters > prev.devil_scatters {
            self.record(
                signals,
                BeatKind::Devil,
                "Scattered into the dens, vanished".to_string(),
                format!(
                    "{} scatter(s) \u{b7} {} witnessed paid \u{b7} {} devil(s) matured",
                    signals.devil_scatters,
                    signals.devil_witnessed,
                    signals.devil_matured
                ),
                50,
                &mut events,
            );
        } else if signals.devil_gatherings
            > prev.devil_gatherings
        {
            self.record(
                signals,
                BeatKind::Devil,
                "The mob screeched over its carcasses".to_string(),
                format!(
                    "{} gathering(s) \u{b7} {} feast(s) \u{b7} {} devil(s) matured",
                    signals.devil_gatherings,
                    signals.devil_feasts,
                    signals.devil_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.numbat_witnessed > prev.numbat_witnessed {
            self.record(
                signals,
                BeatKind::Numbat,
                "The gallery licked under witness".to_string(),
                format!(
                    "{} witnessed bout(s) \u{b7} {} dash(es)",
                    signals.numbat_witnessed,
                    signals.numbat_dashes
                ),
                52,
                &mut events,
            );
        } else if signals.numbat_dashes > prev.numbat_dashes {
            self.record(
                signals,
                BeatKind::Numbat,
                "Dashed for the hollow logs, vanished".to_string(),
                format!(
                    "{} dash(es) \u{b7} {} witnessed paid \u{b7} {} numbat(s) matured",
                    signals.numbat_dashes,
                    signals.numbat_witnessed,
                    signals.numbat_matured
                ),
                50,
                &mut events,
            );
        } else if signals.numbat_gatherings
            > prev.numbat_gatherings
        {
            self.record(
                signals,
                BeatKind::Numbat,
                "The drove dug over its mound cluster".to_string(),
                format!(
                    "{} gathering(s) \u{b7} {} lick bout(s) \u{b7} {} numbat(s) matured",
                    signals.numbat_gatherings,
                    signals.numbat_bouts,
                    signals.numbat_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.quoll_witnessed > prev.quoll_witnessed {
            self.record(
                signals,
                BeatKind::Quoll,
                "The pounce landed under witness".to_string(),
                format!(
                    "{} witnessed bout(s) \u{b7} {} flight(s)",
                    signals.quoll_witnessed,
                    signals.quoll_flights
                ),
                52,
                &mut events,
            );
        } else if signals.quoll_flights > prev.quoll_flights {
            self.record(
                signals,
                BeatKind::Quoll,
                "Fled for the dens, vanished".to_string(),
                format!(
                    "{} flight(s) \u{b7} {} witnessed paid \u{b7} {} quoll(s) matured",
                    signals.quoll_flights,
                    signals.quoll_witnessed,
                    signals.quoll_matured
                ),
                50,
                &mut events,
            );
        } else if signals.quoll_rendezvous
            > prev.quoll_rendezvous
        {
            self.record(
                signals,
                BeatKind::Quoll,
                "The hunters rendezvoused at the latrine".to_string(),
                format!(
                    "{} rendezvous \u{b7} {} kill(s) \u{b7} {} quoll(s) matured",
                    signals.quoll_rendezvous,
                    signals.quoll_kills,
                    signals.quoll_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.bandicoot_witnessed
            > prev.bandicoot_witnessed
        {
            self.record(
                signals,
                BeatKind::Bandicoot,
                "The dig landed under witness".to_string(),
                format!(
                    "{} witnessed bout(s) \u{b7} {} flight(s)",
                    signals.bandicoot_witnessed,
                    signals.bandicoot_flights
                ),
                52,
                &mut events,
            );
        } else if signals.bandicoot_flights
            > prev.bandicoot_flights
        {
            self.record(
                signals,
                BeatKind::Bandicoot,
                "Fled for the litter nests, vanished".to_string(),
                format!(
                    "{} flight(s) \u{b7} {} witnessed paid \u{b7} {} bandicoot(s) matured",
                    signals.bandicoot_flights,
                    signals.bandicoot_witnessed,
                    signals.bandicoot_matured
                ),
                50,
                &mut events,
            );
        } else if signals.bandicoot_rendezvous
            > prev.bandicoot_rendezvous
        {
            self.record(
                signals,
                BeatKind::Bandicoot,
                "The diggers rendezvoused at the pit field"
                    .to_string(),
                format!(
                    "{} rendezvous \u{b7} {} find(s) \u{b7} {} bandicoot(s) matured",
                    signals.bandicoot_rendezvous,
                    signals.bandicoot_finds,
                    signals.bandicoot_matured
                ),
                46,
                &mut events,
            );
        }
        if signals.cricket_choruses > prev.cricket_choruses {
            self.record(
                signals,
                BeatKind::Cricket,
                "A chorus took the warm grass".to_string(),
                format!(
                    "{} chorus(es) · {} listen(s) · {} cricket(s) matured",
                    signals.cricket_choruses,
                    signals.cricket_listens,
                    signals.cricket_matured
                ),
                50,
                &mut events,
            );
        } else if signals.cricket_listens > prev.cricket_listens {
            self.record(
                signals,
                BeatKind::Cricket,
                "Listened to a cricket".to_string(),
                format!(
                    "{} listen(s) · {} chorus(es) heard",
                    signals.cricket_listens,
                    signals.cricket_choruses
                ),
                44,
                &mut events,
            );
        }
        if signals.owl_parliaments > prev.owl_parliaments {
            self.record(
                signals,
                BeatKind::Owl,
                "A parliament took the warm grass".to_string(),
                format!(
                    "{} parliament(s) · {} watch(es) · {} owl(s) matured",
                    signals.owl_parliaments,
                    signals.owl_watches,
                    signals.owl_matured
                ),
                50,
                &mut events,
            );
        } else if signals.owl_watches > prev.owl_watches {
            self.record(
                signals,
                BeatKind::Owl,
                "Watched an owl hunt".to_string(),
                format!(
                    "{} watch(es) · {} parliament(s) out",
                    signals.owl_watches,
                    signals.owl_parliaments
                ),
                44,
                &mut events,
            );
        }
        if signals.deer_herds > prev.deer_herds {
            self.record(
                signals,
                BeatKind::Deer,
                "A herd grazed the flora edge".to_string(),
                format!(
                    "{} herd(s) · {} company kept · {} deer matured",
                    signals.deer_herds,
                    signals.deer_companies,
                    signals.deer_matured
                ),
                50,
                &mut events,
            );
        } else if signals.deer_companies > prev.deer_companies {
            self.record(
                signals,
                BeatKind::Deer,
                "Kept company with a deer".to_string(),
                format!(
                    "{} company kept · {} herd(s) out",
                    signals.deer_companies,
                    signals.deer_herds
                ),
                44,
                &mut events,
            );
        }
        if signals.fox_skulks > prev.fox_skulks {
            self.record(
                signals,
                BeatKind::Fox,
                "A skulk hunted the flora edge".to_string(),
                format!(
                    "{} skulk(s) · {} shadowed · {} foxes matured",
                    signals.fox_skulks,
                    signals.fox_shadows,
                    signals.fox_matured
                ),
                50,
                &mut events,
            );
        } else if signals.fox_shadows > prev.fox_shadows {
            self.record(
                signals,
                BeatKind::Fox,
                "Shadowed a fox".to_string(),
                format!(
                    "{} shadowed · {} skulk(s) out",
                    signals.fox_shadows,
                    signals.fox_skulks
                ),
                44,
                &mut events,
            );
        }
        if signals.rabbit_colonies > prev.rabbit_colonies {
            self.record(
                signals,
                BeatKind::Rabbit,
                "A colony grazed the short turf".to_string(),
                format!(
                    "{} colony(ies) out · {} stillness(es) · {} rabbits matured",
                    signals.rabbit_colonies,
                    signals.rabbit_stillnesses,
                    signals.rabbit_matured
                ),
                50,
                &mut events,
            );
        } else if signals.rabbit_stillnesses
            > prev.rabbit_stillnesses
        {
            self.record(
                signals,
                BeatKind::Rabbit,
                "Kept stillness with a rabbit".to_string(),
                format!(
                    "{} stillness(es) · {} colony(ies) out",
                    signals.rabbit_stillnesses,
                    signals.rabbit_colonies
                ),
                44,
                &mut events,
            );
        }
        if signals.trophic_harmonies > prev.trophic_harmonies {
            self.record(
                signals,
                BeatKind::Trophic,
                "The whole web held its balance".to_string(),
                format!(
                    "{} harmony(ies) · {} recovery(ies) · diversity peak {}",
                    signals.trophic_harmonies,
                    signals.trophic_recoveries,
                    signals.trophic_diversity_peak
                ),
                52,
                &mut events,
            );
        } else if signals.trophic_recoveries
            > prev.trophic_recoveries
        {
            self.record(
                signals,
                BeatKind::Trophic,
                "The food web recovered".to_string(),
                format!(
                    "{} recovery(ies) · diversity peak {}",
                    signals.trophic_recoveries,
                    signals.trophic_diversity_peak
                ),
                48,
                &mut events,
            );
        }
        if signals.frost_crossings > prev.frost_crossings {
            self.record(
                signals,
                BeatKind::Frost,
                "Crossed the frozen pond clean".to_string(),
                format!(
                    "{} crossing(s) · {} breakthrough(s) · peak {} ice cells",
                    signals.frost_crossings,
                    signals.frost_breakthroughs,
                    signals.frost_peak_ice
                ),
                52,
                &mut events,
            );
        } else if signals.frost_breakthroughs
            > prev.frost_breakthroughs
        {
            self.record(
                signals,
                BeatKind::Frost,
                "Through the ice".to_string(),
                format!(
                    "{} breakthrough(s) · peak {} ice cells",
                    signals.frost_breakthroughs,
                    signals.frost_peak_ice
                ),
                48,
                &mut events,
            );
        }
        if signals.beaver_crossings > prev.beaver_crossings {
            self.record(
                signals,
                BeatKind::Beaver,
                "Crossed the dam dry".to_string(),
                format!(
                    "{} dry crossing(s) · {} breach(es) · pond peak {}",
                    signals.beaver_crossings,
                    signals.beaver_breaches,
                    signals.beaver_peak_pond
                ),
                52,
                &mut events,
            );
        } else if signals.beaver_breaches
            > prev.beaver_breaches
        {
            self.record(
                signals,
                BeatKind::Beaver,
                "The dam breached".to_string(),
                format!(
                    "{} breach(es) · pond peak {}",
                    signals.beaver_breaches,
                    signals.beaver_peak_pond
                ),
                48,
                &mut events,
            );
        }
        if signals.aurora_crossings > prev.aurora_crossings {
            self.record(
                signals,
                BeatKind::Aurora,
                "Crossed a whole arc".to_string(),
                format!(
                    "{} arc crossing(s) · {} substorm(s) · peak {} lit cells",
                    signals.aurora_crossings,
                    signals.aurora_substorms,
                    signals.aurora_peak_lit
                ),
                52,
                &mut events,
            );
        } else if signals.aurora_substorms
            > prev.aurora_substorms
        {
            self.record(
                signals,
                BeatKind::Aurora,
                "The sky substormed".to_string(),
                format!(
                    "{} substorm(s) · peak {} lit cells",
                    signals.aurora_substorms,
                    signals.aurora_peak_lit
                ),
                48,
                &mut events,
            );
        }
        if signals.badger_tours > prev.badger_tours {
            self.record(
                signals,
                BeatKind::Badger,
                "Completed the latrine ring".to_string(),
                format!(
                    "{} tour(s) · {} dig(s) · {} night(s) out",
                    signals.badger_tours,
                    signals.badger_digs,
                    signals.badger_nights
                ),
                52,
                &mut events,
            );
        } else if signals.badger_digs > prev.badger_digs {
            self.record(
                signals,
                BeatKind::Badger,
                "The sett deepened".to_string(),
                format!(
                    "{} dig(s) · {} night(s) out",
                    signals.badger_digs, signals.badger_nights
                ),
                46,
                &mut events,
            );
        }
        if signals.bat_tours > prev.bat_tours {
            self.record(
                signals,
                BeatKind::Bat,
                "Completed the drinking circuit".to_string(),
                format!(
                    "{} tour(s) · {} fledge(s) · {} night(s) out",
                    signals.bat_tours,
                    signals.bat_fledges,
                    signals.bat_nights
                ),
                52,
                &mut events,
            );
        } else if signals.bat_fledges > prev.bat_fledges {
            self.record(
                signals,
                BeatKind::Bat,
                "A young bat fledged".to_string(),
                format!(
                    "{} fledge(s) · {} night(s) out",
                    signals.bat_fledges, signals.bat_nights
                ),
                46,
                &mut events,
            );
        }
        if signals.otter_tours > prev.otter_tours {
            self.record(
                signals,
                BeatKind::Otter,
                "Completed the fishing circuit".to_string(),
                format!(
                    "{} tour(s) · {} weaning(s) · {} outing(s)",
                    signals.otter_tours,
                    signals.otter_weanings,
                    signals.otter_outings
                ),
                52,
                &mut events,
            );
        } else if signals.otter_weanings > prev.otter_weanings {
            self.record(
                signals,
                BeatKind::Otter,
                "A young otter weaned".to_string(),
                format!(
                    "{} weaning(s) · {} outing(s)",
                    signals.otter_weanings, signals.otter_outings
                ),
                46,
                &mut events,
            );
        }
        if signals.wolf_tours > prev.wolf_tours {
            self.record(
                signals,
                BeatKind::Wolf,
                "Completed the boundary circuit".to_string(),
                format!(
                    "{} tour(s) · {} chorus(es) · {} outing(s)",
                    signals.wolf_tours,
                    signals.wolf_choruses,
                    signals.wolf_outings
                ),
                52,
                &mut events,
            );
        } else if signals.wolf_choruses > prev.wolf_choruses {
            self.record(
                signals,
                BeatKind::Wolf,
                "The pack howled in chorus".to_string(),
                format!(
                    "{} chorus(es) · {} outing(s)",
                    signals.wolf_choruses, signals.wolf_outings
                ),
                46,
                &mut events,
            );
        }
        if signals.lynx_tours > prev.lynx_tours {
            self.record(
                signals,
                BeatKind::Lynx,
                "Completed the scrape circuit".to_string(),
                format!(
                    "{} tour(s) · {} kill(s) · {} outing(s)",
                    signals.lynx_tours,
                    signals.lynx_kills,
                    signals.lynx_outings
                ),
                52,
                &mut events,
            );
        } else if signals.lynx_kills > prev.lynx_kills {
            self.record(
                signals,
                BeatKind::Lynx,
                "The lynx pounced from cover".to_string(),
                format!(
                    "{} kill(s) · {} outing(s)",
                    signals.lynx_kills, signals.lynx_outings
                ),
                46,
                &mut events,
            );
        }
        if signals.bear_tours > prev.bear_tours {
            self.record(
                signals,
                BeatKind::Bear,
                "Completed the rub-tree round".to_string(),
                format!(
                    "{} tour(s) · {} emergence(s) · {} outing(s)",
                    signals.bear_tours,
                    signals.bear_emergences,
                    signals.bear_outings
                ),
                52,
                &mut events,
            );
        } else if signals.bear_emergences
            > prev.bear_emergences
        {
            self.record(
                signals,
                BeatKind::Bear,
                "The bear emerged from winter sleep"
                    .to_string(),
                format!(
                    "{} emergence(s) · {} outing(s)",
                    signals.bear_emergences,
                    signals.bear_outings
                ),
                54,
                &mut events,
            );
        }
        if signals.squirrel_tours > prev.squirrel_tours {
            self.record(
                signals,
                BeatKind::Squirrel,
                "Completed the mast-tree circuit".to_string(),
                format!(
                    "{} tour(s) · {} sprouted · {} outing(s)",
                    signals.squirrel_tours,
                    signals.squirrel_sprouted,
                    signals.squirrel_outings
                ),
                52,
                &mut events,
            );
        } else if signals.squirrel_sprouted
            > prev.squirrel_sprouted
        {
            self.record(
                signals,
                BeatKind::Squirrel,
                "Forgotten caches sprouted saplings"
                    .to_string(),
                format!(
                    "{} sprouted · {} outing(s)",
                    signals.squirrel_sprouted,
                    signals.squirrel_outings
                ),
                54,
                &mut events,
            );
        }
        if signals.mole_tours > prev.mole_tours {
            self.record(
                signals,
                BeatKind::Mole,
                "Completed the feeding-ground round".to_string(),
                format!(
                    "{} tour(s) · {} hill(s) · {} shift(s)",
                    signals.mole_tours,
                    signals.mole_hills,
                    signals.mole_shifts
                ),
                52,
                &mut events,
            );
        } else if signals.mole_hills >= 10
            && prev.mole_hills < 10
        {
            self.record(
                signals,
                BeatKind::Mole,
                "Ten molehills turned the meadow".to_string(),
                format!(
                    "{} hill(s) · {} shift(s)",
                    signals.mole_hills, signals.mole_shifts
                ),
                54,
                &mut events,
            );
        }
        if signals.crane_tours > prev.crane_tours {
            self.record(
                signals,
                BeatKind::Crane,
                "Completed the staging-ground round".to_string(),
                format!(
                    "{} tour(s) · {} arrival(s) · {} departure(s)",
                    signals.crane_tours,
                    signals.crane_arrivals,
                    signals.crane_departures
                ),
                52,
                &mut events,
            );
        } else if signals.crane_departures
            > prev.crane_departures
        {
            self.record(
                signals,
                BeatKind::Crane,
                "The skein left southbound".to_string(),
                format!(
                    "{} departure(s) · {} arrival(s)",
                    signals.crane_departures,
                    signals.crane_arrivals
                ),
                54,
                &mut events,
            );
        }
        if signals.weasel_tours > prev.weasel_tours {
            self.record(
                signals,
                BeatKind::Weasel,
                "Completed the hunting-circuit round".to_string(),
                format!(
                    "{} tour(s) · {} kill(s) · {} war-dance(s)",
                    signals.weasel_tours,
                    signals.weasel_kills,
                    signals.weasel_dances
                ),
                52,
                &mut events,
            );
        } else if signals.weasel_dances > prev.weasel_dances {
            self.record(
                signals,
                BeatKind::Weasel,
                "The war-dance on the circuit".to_string(),
                format!(
                    "{} dance(s) · {} kill(s)",
                    signals.weasel_dances, signals.weasel_kills
                ),
                50,
                &mut events,
            );
        }
        if signals.boar_tours > prev.boar_tours {
            self.record(
                signals,
                BeatKind::Boar,
                "Completed the feeding-grounds round".to_string(),
                format!(
                    "{} tour(s) · {} charge(s) · {} piglet-file witnessing(s)",
                    signals.boar_tours,
                    signals.boar_charges,
                    signals.boar_piglet_witnesses
                ),
                52,
                &mut events,
            );
        } else if signals.boar_charges > prev.boar_charges {
            self.record(
                signals,
                BeatKind::Boar,
                "The sounder charged".to_string(),
                format!(
                    "{} charge(s) · {} piglet-file witnessing(s)",
                    signals.boar_charges,
                    signals.boar_piglet_witnesses
                ),
                50,
                &mut events,
            );
        }
        if signals.ant_tours > prev.ant_tours {
            self.record(
                signals,
                BeatKind::Ant,
                "Completed the foraging-stations round".to_string(),
                format!(
                    "{} tour(s) · {} alarm(s) · {} nuptial flight(s)",
                    signals.ant_tours,
                    signals.ant_alarms,
                    signals.ant_flights
                ),
                52,
                &mut events,
            );
        } else if signals.ant_flights > prev.ant_flights {
            self.record(
                signals,
                BeatKind::Ant,
                "The alates flew".to_string(),
                format!(
                    "{} nuptial flight(s) · {} alarm(s)",
                    signals.ant_flights, signals.ant_alarms
                ),
                51,
                &mut events,
            );
        } else if signals.ant_alarms > prev.ant_alarms {
            self.record(
                signals,
                BeatKind::Ant,
                "The mound swarmed".to_string(),
                format!(
                    "{} alarm(s) · {} tour(s)",
                    signals.ant_alarms, signals.ant_tours
                ),
                50,
                &mut events,
            );
        }
        if signals.heron_tours > prev.heron_tours {
            self.record(
                signals,
                BeatKind::Heron,
                "Completed the feeding-stations round".to_string(),
                format!(
                    "{} tour(s) · {} alarm(s) · {} catch(es)",
                    signals.heron_tours,
                    signals.heron_alarms,
                    signals.heron_catches
                ),
                52,
                &mut events,
            );
        } else if signals.heron_catches > prev.heron_catches
            && signals.heron_catches >= 10
            && prev.heron_catches < 10
        {
            self.record(
                signals,
                BeatKind::Heron,
                "The statue struck true".to_string(),
                format!(
                    "{} catch(es) · {} alarm(s)",
                    signals.heron_catches, signals.heron_alarms
                ),
                51,
                &mut events,
            );
        } else if signals.heron_alarms > prev.heron_alarms {
            self.record(
                signals,
                BeatKind::Heron,
                "The heron flushed".to_string(),
                format!(
                    "{} alarm(s) · {} tour(s)",
                    signals.heron_alarms, signals.heron_tours
                ),
                50,
                &mut events,
            );
        }
        if signals.rival_knockouts > prev.rival_knockouts {
            self.record(
                signals,
                BeatKind::Rival,
                "Rival knocked out".to_string(),
                format!("{} knockouts", signals.rival_knockouts),
                70,
                &mut events,
            );
        } else if signals.rival_stolen > prev.rival_stolen {
            self.record(
                signals,
                BeatKind::Rival,
                "A rival steals the meal".to_string(),
                format!("{} stolen", signals.rival_stolen),
                52,
                &mut events,
            );
        }

        // The carried objective completes live, mid-run.
        if !self.objective_completed
            && let Some(objective) = self.active_objective.clone()
            && objective.is_complete(signals)
        {
            self.objective_completed = true;
            self.objectives_completed = self.objectives_completed.saturating_add(1);
            self.record(
                signals,
                BeatKind::Objective,
                format!("Objective complete: {}", objective.label()),
                objective.rationale.clone(),
                88,
                &mut events,
            );
            events.push(ChronicleEvent::ObjectiveCompleted(objective));
        }

        self.prev = Some(*signals);
        events
    }
}

impl ChronicleEngine {
    /// Close the run: finale beat, headline, verdict, next objective.
    /// Idempotent for the same final tick.
    pub fn finalize(
        &mut self,
        signals: &ChronicleSignals,
        cause: &str,
        grade: char,
    ) -> Vec<ChronicleEvent> {
        if self.finalized && self.final_tick == signals.tick {
            return Vec::new();
        }
        let mut events = self.observe(signals);
        self.finalized = true;
        self.final_tick = signals.tick;
        self.cause = cause.to_string();
        self.grade = grade;
        self.page = 0;
        self.chronicles_finished = self.chronicles_finished.saturating_add(1);
        self.record(
            signals,
            BeatKind::Finale,
            format!("Finale — {cause}"),
            format!(
                "score {} · food {} · {} ticks",
                signals.score, signals.food, signals.tick
            ),
            100,
            &mut events,
        );
        self.headline = self.make_headline(signals);
        self.verdict = Self::make_verdict(signals);
        self.next_objective = Some(Self::choose_objective(signals));
        events.push(ChronicleEvent::Finale);
        events
    }

    fn make_headline(&self, signals: &ChronicleSignals) -> String {
        let comeback_points = signals.score.saturating_sub(self.score_after_last_death);
        if self.high_score_at_start > 0 && signals.score > self.high_score_at_start {
            "A new high score, written in scales".to_string()
        } else if signals.deaths >= 2 && comeback_points >= 400 {
            "Dead twice, still feasting at the end".to_string()
        } else if signals.tick < 150 {
            "A short life, sharply ended".to_string()
        } else if signals.territory_peak_permille >= 600 {
            "The whole map wore its colours".to_string()
        } else if signals.best_chain >= 15 {
            format!("A chain of {} carried the run", signals.best_chain)
        } else if signals.hunt_caught >= 4 {
            "The hunter outran the board".to_string()
        } else if signals.umbral_entries >= 2 {
            "It lived where the sun could not".to_string()
        } else if signals.contracts_done >= 4 {
            "Every contract honoured, then the end".to_string()
        } else if signals.deaths >= 3 {
            "Three deaths, and still a story".to_string()
        } else if signals.food >= 15 {
            "A long feast, finally interrupted".to_string()
        } else {
            "The coil writes another page".to_string()
        }
    }

    fn make_verdict(signals: &ChronicleSignals) -> String {
        if signals.tick < 150 && signals.deaths >= 2 {
            "Lesson: the opening is killing you — cruise until the board is read."
                .to_string()
        } else if signals.reflex_missed > signals.reflex_dodges && signals.reflex_missed > 0 {
            "Lesson: fatal cells went unanswered — keep Reflex charged for the trap."
                .to_string()
        } else if signals.longest_gap >= 120 {
            format!(
                "Lesson: {} ticks without food starved the chain — follow the trail sooner.",
                signals.longest_gap
            )
        } else if signals.contracts_failed > signals.contracts_done
            && signals.contracts_failed > 0
        {
            "Lesson: contracts expired unfinished — pick routes you can close."
                .to_string()
        } else if signals.exhaustions >= 3 {
            "Lesson: exhaustion kept locking the sprint — straighter lines, earlier rest."
                .to_string()
        } else if signals.input_dropped >= 8 {
            "Lesson: dropped turns shaped the ending — buffer one turn, not three."
                .to_string()
        } else if signals.deaths == 0 {
            "Lesson: a clean run — raise the stakes next time.".to_string()
        } else {
            "Lesson: the turning point below is where the run was decided."
                .to_string()
        }
    }

    /// The next assignment, chosen from this run's actual weakness.
    #[must_use]
    pub fn choose_objective(signals: &ChronicleSignals) -> ChronicleObjective {
        let objective = |kind, target, rationale: &str| ChronicleObjective {
            kind,
            target,
            rationale: rationale.to_string(),
        };
        if signals.deaths >= 3 && signals.tick < 300 {
            objective(
                ChronicleObjectiveKind::SurviveTicks,
                u32::try_from(signals.tick + 150)
                    .unwrap_or(600)
                    .clamp(200, 600),
                "the run ended before it began",
            )
        } else if signals.reflex_missed > 0 && signals.reflex_missed >= signals.reflex_dodges {
            objective(
                ChronicleObjectiveKind::ReflexDodges,
                (signals.reflex_dodges + 2).min(10),
                "fatal cells went unanswered",
            )
        } else if signals.longest_gap >= 120 {
            objective(
                ChronicleObjectiveKind::EatFood,
                (signals.food + 5).min(30),
                "long hungry stretches broke the chain",
            )
        } else if signals.contracts_failed > signals.contracts_done {
            objective(
                ChronicleObjectiveKind::CompleteContracts,
                (signals.contracts_done + 2).min(8),
                "contracts expired unfinished",
            )
        } else if signals.best_chain < 8 {
            objective(
                ChronicleObjectiveKind::BestChain,
                (signals.best_chain + 4).min(30),
                "the chain never caught fire",
            )
        } else if signals.golden == 0 {
            objective(
                ChronicleObjectiveKind::GoldenForage,
                2,
                "no golden forage was harvested",
            )
        } else if signals.hunt_caught == 0 {
            objective(ChronicleObjectiveKind::CatchPrey, 2, "the prey all escaped")
        } else if signals.enclosures < 3 {
            objective(
                ChronicleObjectiveKind::Enclosures,
                (signals.enclosures + 3).min(20),
                "the board was never claimed",
            )
        } else if signals.shadow_feasts == 0 {
            objective(
                ChronicleObjectiveKind::ShadowFeasts,
                2,
                "the shade went unused",
            )
        } else if signals.territory_peak_permille < 300 {
            objective(
                ChronicleObjectiveKind::TerritoryPeak,
                (signals.territory_peak_permille + 150).min(800),
                "turf peaked too low",
            )
        } else if signals.hearts == 0 && signals.deaths > 0 {
            objective(
                ChronicleObjectiveKind::ReclaimHearts,
                1,
                "no remnant heart was reclaimed",
            )
        } else {
            objective(
                ChronicleObjectiveKind::Trailblazers,
                (signals.trailblazers + 3).min(15),
                "push the route discipline further",
            )
        }
    }

    /// The beat the run turned on: heaviest, latest on ties, never
    /// the opening or finale.
    #[must_use]
    pub fn turning_point(&self) -> Option<&ChronicleBeat> {
        self.beats
            .iter()
            .filter(|beat| {
                !(matches!(beat.kind, BeatKind::Opening | BeatKind::Finale)
                    || (self.finalized
                        && beat.kind == BeatKind::Death
                        && beat.tick == self.final_tick))
            })
            .max_by_key(|beat| (beat.weight, beat.tick))
    }

    /// Score arc as a sparkline; `▲` marks danger, `†` a death.
    #[must_use]
    pub fn arc_line(&self, width: usize) -> String {
        if self.samples.is_empty() || width == 0 {
            return String::new();
        }
        let peak = self.peak_score.max(1);
        let mut cells = vec!['▁'; width];
        for (index, cell) in cells.iter_mut().enumerate() {
            let start = index * self.samples.len() / width;
            let end = ((index + 1) * self.samples.len() / width)
                .max(start + 1)
                .min(self.samples.len());
            let bucket = &self.samples[start..end];
            let best = bucket.iter().map(|sample| sample.score).max().unwrap_or(0);
            let danger = bucket.iter().map(|sample| sample.danger).max().unwrap_or(0);
            *cell = if danger >= 3 {
                '▲'
            } else {
                const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
                let level = usize::try_from(best.saturating_mul(7) / peak)
                    .unwrap_or(7)
                    .min(7);
                LEVELS[level]
            };
        }
        let span = self.final_tick.max(
            self.samples.last().map_or(1, |sample| sample.tick),
        );
        for beat in self.beats.iter().filter(|beat| beat.kind == BeatKind::Death) {
            let index = usize::try_from(
                beat.tick.saturating_mul(width as u64) / span.max(1),
            )
            .unwrap_or(width - 1)
            .min(width - 1);
            cells[index] = '†';
        }
        cells.into_iter().collect()
    }

    fn act_lines(&self, width: usize) -> Vec<String> {
        let end_tick = self
            .samples
            .last()
            .map_or(self.final_tick, |sample| sample.tick)
            .max(1);
        let names = ["I  Opening", "II Rising", "III Finale"];
        let mut lines = Vec::new();
        for act in 0..3u64 {
            let from = end_tick * act / 3;
            let to = if act == 2 {
                u64::MAX
            } else {
                end_tick * (act + 1) / 3
            };
            let in_act: Vec<&ChronicleSample> = self
                .samples
                .iter()
                .filter(|sample| sample.tick >= from && sample.tick < to)
                .collect();
            let gained = match (in_act.first(), in_act.last()) {
                (Some(first), Some(last)) => {
                    last.score.saturating_sub(first.score)
                },
                _ => 0,
            };
            let strongest = self
                .beats
                .iter()
                .filter(|beat| beat.tick >= from && beat.tick < to)
                .max_by_key(|beat| beat.weight);
            let note = strongest.map_or_else(
                || "quiet".to_string(),
                |beat| format!("{} {}", beat.kind.glyph(), beat.headline),
            );
            lines.push(truncate(
                &format!("{} +{} · {}", names[usize::try_from(act).unwrap_or(0)], gained, note),
                width,
            ));
        }
        lines
    }

    /// How many debrief pages the wrapped ledger needs.
    #[must_use]
    pub fn page_count(&self, detail_lines: &[String], width: usize) -> usize {
        let wrapped: usize = detail_lines
            .iter()
            .map(|line| wrap(line, width).len())
            .sum();
        3 + wrapped.div_ceil(LEDGER_ROWS).max(1)
    }

    /// Turn to the next debrief page; returns the new page index.
    pub fn cycle_page(&mut self, detail_lines: &[String], width: usize) -> usize {
        let count = self.page_count(detail_lines, width).max(1);
        self.page = (self.page + 1) % count;
        self.pages_turned = self.pages_turned.saturating_add(1);
        self.page
    }

    /// One debrief page, every line inside `width` columns.
    #[must_use]
    pub fn page_lines(&self, detail_lines: &[String], width: usize) -> Vec<String> {
        let width = width.max(20);
        match self.page {
            0 => self.front_page(width),
            1 => self.turning_page(width),
            2 => self.objective_page(width),
            page => Self::ledger_page(detail_lines, width, page - 3),
        }
    }

    fn front_page(&self, width: usize) -> Vec<String> {
        let mut lines = vec!["📰 THE DAILY COIL".to_string()];
        let headline = if self.headline.is_empty() {
            "The coil writes another page"
        } else {
            &self.headline
        };
        lines.extend(wrap(headline, width).into_iter().take(2));
        lines.push(truncate(
            &format!(
                "Grade {} · {} pts · peak len {}",
                if self.grade == '\0' { '-' } else { self.grade },
                self.peak_score,
                self.peak_length
            ),
            width,
        ));
        lines.push(format!("arc {}", self.arc_line(width.saturating_sub(4))));
        lines.extend(self.act_lines(width));
        if let Some(beat) = self.turning_point() {
            lines.push(truncate(
                &format!(
                    "turn {}t {} {}",
                    beat.tick,
                    beat.kind.glyph(),
                    beat.headline
                ),
                width,
            ));
        }
        if !self.verdict.is_empty() {
            lines.extend(wrap(&self.verdict, width).into_iter().take(2));
        }
        if let Some(objective) = &self.next_objective {
            lines.push(truncate(
                &format!("next 🎯 {}", objective.label()),
                width,
            ));
        }
        lines
    }

    fn turning_page(&self, width: usize) -> Vec<String> {
        let mut lines = vec!["📰 TURNING POINTS".to_string()];
        let mut ranked: Vec<&ChronicleBeat> = self.beats.iter().collect();
        ranked.sort_by_key(|beat| std::cmp::Reverse((beat.weight, beat.tick)));
        ranked.truncate(7);
        ranked.sort_by_key(|beat| beat.tick);
        for beat in ranked {
            lines.push(truncate(
                &format!(
                    "{}t {} {}",
                    beat.tick,
                    beat.kind.glyph(),
                    beat.headline
                ),
                width,
            ));
            if !beat.detail.is_empty() {
                lines.push(truncate(&format!("    {}", beat.detail), width));
            }
        }
        lines.push(format!(
            "{} beats kept · {} merged · {} pruned",
            self.beats.len(),
            self.beats_merged,
            self.beats_pruned
        ));
        lines.truncate(12);
        lines
    }

    fn objective_page(&self, width: usize) -> Vec<String> {
        let mut lines = vec!["📰 NEXT ASSIGNMENT".to_string()];
        if let Some(active) = &self.active_objective {
            let state = if self.objective_completed {
                "complete ✓"
            } else {
                "unfinished"
            };
            lines.extend(wrap(
                &format!("This run: {} — {state}", active.label()),
                width,
            ));
        }
        if let Some(next) = &self.next_objective {
            lines.extend(wrap(&format!("🎯 {}", next.label()), width));
            lines.extend(wrap(&format!("Why: {}", next.rationale), width));
            lines.push("It starts with the next run.".to_string());
            lines.push("Progress is announced live.".to_string());
        }
        lines.push(format!(
            "Chronicles {} · objectives done {}",
            self.chronicles_finished, self.objectives_completed
        ));
        lines.push(format!("Rank: {}", self.rank()));
        lines.push("r retry seed · n new seed".to_string());
        lines.push("t Replay Theater".to_string());
        lines.truncate(12);
        lines
    }

    fn ledger_page(
        detail_lines: &[String],
        width: usize,
        index: usize,
    ) -> Vec<String> {
        let wrapped: Vec<String> =
            detail_lines.iter().flat_map(|line| wrap(line, width)).collect();
        let pages = wrapped.len().div_ceil(LEDGER_ROWS).max(1);
        let mut lines = vec![format!(
            "📰 LEDGER {}/{}",
            index + 1,
            pages
        )];
        lines.extend(
            wrapped
                .into_iter()
                .skip(index * LEDGER_ROWS)
                .take(LEDGER_ROWS),
        );
        lines
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match (self.chronicles_finished, self.objectives_completed) {
            (0, _) => "Unwritten",
            (1..=2, 0) => "First Edition",
            (_, 1..=2) => "Beat Reporter",
            (3..=9, _) => "Chronicler of Coils",
            _ => "Editor of the Daily Coil",
        }
    }

    /// Live objective label for playtest/HUD-style consumers.
    #[must_use]
    pub fn hud_label(&self, signals: &ChronicleSignals) -> Option<String> {
        if let Some(objective) = &self.active_objective
            && !self.objective_completed
        {
            return Some(format!(
                "🎯 {} {}/{}",
                objective.kind.name(),
                objective.progress(signals),
                objective.target
            ));
        }
        self.next_objective
            .as_ref()
            .map(|objective| format!("🎯 next: {}", objective.label()))
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.beats.is_empty() {
            return Vec::new();
        }
        let turning = self.turning_point().map_or_else(
            || "none".to_string(),
            |beat| format!("{}@{}t", beat.headline, beat.tick),
        );
        let next = self.next_objective.as_ref().map_or_else(
            || "none".to_string(),
            ChronicleObjective::label,
        );
        vec![format!(
            "📰 Chronicle: {} beats ({} merged, {} pruned), turning point {}, next objective {} — {}",
            self.beats.len(),
            self.beats_merged,
            self.beats_pruned,
            turning,
            next,
            self.rank()
        )]
    }
}

/// Wrap text to `width` display columns, hard-splitting long words.
#[must_use]
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        while super::display_width(&word) > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let head = super::truncate_to_width(&word, width + 1);
            let head = head.trim_end_matches('…').to_string();
            let rest: String = word.chars().skip(head.chars().count()).collect();
            lines.push(head);
            word = rest;
        }
        if current.is_empty() {
            current = word;
        } else if super::display_width(&current) + 1 + super::display_width(&word)
            <= width
        {
            current.push(' ');
            current.push_str(&word);
        } else {
            lines.push(std::mem::take(&mut current));
            current = word;
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

fn truncate(text: &str, width: usize) -> String {
    super::truncate_to_width(text, width)
}

impl Game {
    /// Gather everything the chronicle listens to.
    #[must_use]
    pub fn chronicle_signals(&self) -> ChronicleSignals {
        ChronicleSignals {
            tick: self.sim_tick,
            score: self.score,
            high_score: self.high_score,
            food: self.food_eaten_session,
            length: u32::try_from(self.snake.body.len()).unwrap_or(u32::MAX),
            lives: self.lives,
            deaths: self.director.deaths,
            chain: self.director.combo.chain,
            best_chain: self.director.combo.best_chain,
            longest_gap: self.director.longest_food_gap,
            danger_severity: self.danger.assessment.level.severity(),
            danger_peak: self.danger.peak_level.severity(),
            grazes: self.danger.near_misses,
            graze_streak: self.danger.graze_streak,
            escapes: self.danger.escapes,
            reflex_dodges: self.reflex.dodges,
            reflex_missed: self.reflex.missed,
            contracts_done: self.contracts.completed,
            contracts_failed: self.contracts.failed,
            golden: self.forage.eaten_golden,
            hearts: self.remnant.hearts_reclaimed,
            legacies: self.remnant.legacies,
            guard_saves: self.coilcraft.guard_saves,
            lashes: self.coilcraft.lashes_cast,
            sheds: self.coilcraft.sheds_cast,
            trailblazers: self.wayfinder.trailblazer_bonuses,
            best_flow: self.wayfinder.best_flow,
            enclosures: self.territory.enclosures,
            territory_peak_permille: self.territory.peak_permille,
            hunt_caught: self.hunt.caught,
            season_turns: self.season.seasons_turned,
            attunements: self.season.attunements,
            shadow_feasts: self.shadow.feasts,
            umbral_entries: self.shadow.umbral_entries,
            climaxes: self.conductor.climax_entries,
            dread_passages: self.conductor.dread_entries,
            rattles: self.serpent.rattle_entries,
            rival_knockouts: self.rivals.knockouts,
            rival_stolen: self.rivals.food_stolen,
            exhaustions: self.momentum.exhaustions,
            input_dropped: self.input.rejected(),
            scent_bonuses: self.scent.bonuses,
            scent_best_track: self.scent.best_track,
            terrain_summits: self.terrain.summits,
            terrain_gravity: self.terrain.gravity_bonuses,
            terrain_climbed: self.terrain.climbed,
            water_springs: self.water.springs_claimed,
            water_surges: self.water.surge_bonuses,
            water_best_surge: self.water.best_surge,
            flora_ambushes: self.flora.ambushes,
            flora_best_conceal: self.flora.best_conceal,
            flora_planted: self.flora.seeds_planted,
            wind_downwind: self.wind.downwind_bonuses,
            wind_best_downwind: self.wind.best_downwind,
            wind_best_tailwind: self.wind.best_tailwind,
            thermal_sweet: self.thermal.sweet_bonuses,
            thermal_best_warm: self.thermal.best_warm_streak,
            thermal_best_bask: self.thermal.best_bask_streak,
            echo_silent: self.echo.silent_catches,
            echo_best_quiet: self.echo.best_quiet_streak,
            echo_noise_bolts: self.hunt.noise_bolts,
            decay_harvests: self.decay.harvests,
            decay_rich_made: self.decay.rich_made,
            decay_rotted: self.decay.rotted_mass,
            fire_ember_eats: self.fire.ember_eats,
            fire_cells_burned: self.fire.cells_burned,
            fire_peak_flames: self.fire.peak_flames,
            mycelium_harvests: self.mycelium.harvests,
            mycelium_planted: self.mycelium.colonies_planted,
            mycelium_peak_fruiting: self.mycelium.peak_fruiting,
            pollinator_honey_harvests: self
                .pollinator
                .honey_harvests,
            pollinator_pollinated: self.pollinator.pollinated,
            pollinator_peak_bloom: self
                .pollinator
                .peak_bloom_cells,
            aviary_choruses: self.aviary.choruses,
            aviary_seeds_dropped: self.aviary.seeds_dropped,
            aviary_caught: self.aviary.caught,
            burrow_caught: self.burrow.caught,
            burrow_worms_eaten: self.burrow.worms_eaten,
            burrow_mounds: self.burrow.mounds_raised,
            dew_pearls: self.dew.pearls,
            dew_drinks: self.dew.drinks,
            dew_fog_banks: self.dew.fog_banks,
            firefly_caught: self.firefly.caught,
            firefly_synchronies: self.firefly.synchronies,
            firefly_lantern_ticks: self.firefly.lantern_ticks_total,
            tide_gifts: self.tide.gifts_collected,
            tide_high_waters: self.tide.high_waters,
            tide_spring_tides: self.tide.spring_tides,
            butterfly_emergences: self.butterfly.emergences,
            butterfly_escorts: self.butterfly.escort_joins,
            butterfly_kaleidoscopes: self
                .butterfly
                .kaleidoscopes,
            frog_choruses: self.frog.choruses,
            frog_duets: self.frog.duets,
            frog_matured: self.frog.matured,
            dragonfly_squadrons: self.dragonfly.squadrons,
            dragonfly_drafts: self.dragonfly.drafts,
            dragonfly_matured: self.dragonfly.matured,
            snail_processions: self.snail.processions,
            snail_paces: self.snail.paces,
            snail_matured: self.snail.matured,
            hedgehog_snuffles: self.hedgehog.snuffles,
            hedgehog_ambles: self.hedgehog.ambles,
            hedgehog_matured: self.hedgehog.matured,
            hedgehog_tours: self.hedgehog.tours,
            hedgehog_anointings: self.hedgehog.anointings,
            hedgehog_catches: self.hedgehog.resident_catches,
            raccoon_gazes: self.raccoon.gazes,
            raccoon_shadows: self.raccoon.shadows,
            raccoon_matured: self.raccoon.matured,
            raccoon_raids: self.raccoon.raids,
            raccoon_intercepts: self.raccoon.intercepts,
            skunk_surfeits: self.skunk.surfeits,
            skunk_escorts: self.skunk.escorts,
            skunk_matured: self.skunk.matured,
            skunk_sprays: self.skunk.sprays,
            skunk_respects: self.skunk.respects,
            opossum_passels: self.opossum.passels,
            opossum_vigils: self.opossum.vigils,
            opossum_matured: self.opossum.matured,
            opossum_feigns: self.opossum.feigns,
            opossum_revivals: self.opossum.revivals,
            porcupine_prickles: self.porcupine.prickles,
            porcupine_respects: self.porcupine.respects,
            porcupine_escorts: self.porcupine.escorts,
            porcupine_matured: self.porcupine.matured,
            porcupine_bristles: self.porcupine.bristles,
            porcupine_sheds: self.porcupine.sheds,
            armadillo_rolls: self.armadillo.rolls,
            armadillo_respects: self.armadillo.respects,
            armadillo_escorts: self.armadillo.escorts,
            armadillo_matured: self.armadillo.matured,
            armadillo_leaps: self.armadillo.leaps,
            armadillo_rolled_shut: self.armadillo.rolls_closed,
            platypus_creek_calls: self.platypus.creek_calls,
            platypus_readings: self.platypus.readings,
            platypus_escorts: self.platypus.escorts,
            platypus_matured: self.platypus.matured,
            platypus_splash_flees: self.platypus.splash_flees,
            platypus_jabs: self.platypus.jabs,
            pangolin_meetings: self.pangolin.meetings,
            pangolin_guards: self.pangolin.guards,
            pangolin_matured: self.pangolin.matured,
            pangolin_curls: self.pangolin.curls,
            pangolin_scent_curls: self.pangolin.scent_curls,
            chameleon_gatherings: self.chameleon.gatherings,
            chameleon_strikes: self.chameleon.strikes,
            chameleon_matured: self.chameleon.matured,
            chameleon_flushes: self.chameleon.flushes,
            chameleon_witnessed_strikes: self
                .chameleon
                .witnessed_strikes,
            axolotl_gatherings: self.axolotl.gatherings,
            axolotl_gulps: self.axolotl.gulps,
            axolotl_matured: self.axolotl.matured,
            axolotl_startles: self.axolotl.startles,
            axolotl_witnessed_gulps: self
                .axolotl
                .witnessed_gulps,
            capybara_gatherings: self.capybara.gatherings,
            capybara_bouts: self.capybara.bouts,
            capybara_matured: self.capybara.matured,
            capybara_alarms: self.capybara.alarms,
            capybara_witnessed_bouts: self
                .capybara
                .witnessed_bouts,
            meerkat_gatherings: self.meerkat.gatherings,
            meerkat_watches: self.meerkat.watches,
            meerkat_matured: self.meerkat.matured,
            meerkat_alarms: self.meerkat.alarms,
            meerkat_witnessed_watches: self
                .meerkat
                .witnessed_watches,
            kangaroo_gatherings: self.kangaroo.gatherings,
            kangaroo_bouts: self.kangaroo.bouts,
            kangaroo_matured: self.kangaroo.matured,
            kangaroo_thumps: self.kangaroo.thumps,
            kangaroo_witnessed_bouts: self
                .kangaroo
                .witnessed_bouts,
            wombat_gatherings: self.wombat.gatherings,
            wombat_markings: self.wombat.markings,
            wombat_matured: self.wombat.matured,
            wombat_alarms: self.wombat.alarms,
            wombat_witnessed_markings: self
                .wombat
                .witnessed_markings,
            echidna_gatherings: self.echidna.gatherings,
            echidna_bouts: self.echidna.tongue_bouts,
            echidna_matured: self.echidna.matured,
            echidna_curls: self.echidna.curls,
            echidna_witnessed_bouts: self
                .echidna
                .witnessed_bouts,
            koala_gatherings: self.koala.gatherings,
            koala_bouts: self.koala.feed_bouts,
            koala_matured: self.koala.matured,
            koala_freezes: self.koala.freezes,
            koala_witnessed_bouts: self
                .koala
                .witnessed_bouts
                + self.koala.witnessed_bellows,
            bilby_gatherings: self.bilby.gatherings,
            bilby_bouts: self.bilby.dig_bouts,
            bilby_matured: self.bilby.matured,
            bilby_scatters: self.bilby.scatters,
            bilby_witnessed_bouts: self
                .bilby
                .witnessed_bouts
                + self.bilby.witnessed_grunts,
            quokka_gatherings: self.quokka.gatherings,
            quokka_bouts: self.quokka.browse_bouts,
            quokka_matured: self.quokka.matured,
            quokka_scatters: self.quokka.scatters,
            quokka_witnessed_bouts: self
                .quokka
                .witnessed_bouts
                + self.quokka.witnessed_grins,
            sugar_glider_gatherings: self.sugar_glider.gatherings,
            sugar_glider_glides: self.sugar_glider.glides,
            sugar_glider_matured: self.sugar_glider.matured,
            sugar_glider_scatters: self.sugar_glider.scatters,
            sugar_glider_witnessed: self
                .sugar_glider
                .witnessed_bouts
                + self.sugar_glider.witnessed_glides,
            devil_gatherings: self.devil.gatherings,
            devil_feasts: self.devil.crunch_bouts,
            devil_matured: self.devil.matured,
            devil_scatters: self.devil.scatters,
            devil_witnessed: self.devil.witnessed_bouts,
            numbat_gatherings: self.numbat.gatherings,
            numbat_bouts: self.numbat.lick_bouts,
            numbat_matured: self.numbat.matured,
            numbat_dashes: self.numbat.dashes,
            numbat_witnessed: self.numbat.witnessed_bouts,
            quoll_rendezvous: self.quoll.rendezvous,
            quoll_kills: self.quoll.kills,
            quoll_matured: self.quoll.matured,
            quoll_flights: self.quoll.flights,
            quoll_witnessed: self.quoll.witnessed_bouts,
            bandicoot_rendezvous: self.bandicoot.rendezvous,
            bandicoot_finds: self.bandicoot.finds,
            bandicoot_matured: self.bandicoot.matured,
            bandicoot_flights: self.bandicoot.flights,
            bandicoot_witnessed: self.bandicoot.witnessed_bouts,
            cricket_choruses: self.cricket.choruses,
            cricket_listens: self.cricket.listens,
            cricket_matured: self.cricket.matured,
            owl_parliaments: self.owl.parliaments,
            owl_watches: self.owl.watches,
            owl_matured: self.owl.matured,
            deer_herds: self.deer.herds,
            deer_companies: self.deer.companies,
            deer_matured: self.deer.matured,
            fox_skulks: self.fox.skulks,
            fox_shadows: self.fox.shadows,
            fox_matured: self.fox.matured,
            rabbit_colonies: self.rabbit.colonies,
            rabbit_stillnesses: self.rabbit.stillnesses,
            rabbit_matured: self.rabbit.matured,
            trophic_harmonies: self.trophic.harmonies,
            trophic_recoveries: self.trophic.recoveries,
            trophic_diversity_peak: self.trophic.diversity_peak,
            frost_crossings: self.frost.crossings,
            frost_breakthroughs: self.frost.breakthroughs,
            frost_peak_ice: self.frost.peak_ice_cells,
            beaver_crossings: self.beaver.crossings,
            beaver_breaches: self.beaver.breaches,
            beaver_peak_pond: u32::from(
                self.beaver.peak_pond_level,
            ),
            aurora_crossings: self.aurora.crossings,
            aurora_substorms: self.aurora.substorms,
            aurora_peak_lit: self.aurora.peak_lit_cells,
            badger_tours: self.badger.tours,
            badger_digs: self.badger.digs,
            badger_nights: self.badger.nights_out,
            bat_tours: self.bat.tours,
            bat_fledges: self.bat.fledges,
            bat_nights: self.bat.nights_out,
            otter_tours: self.otter.tours,
            otter_weanings: self.otter.weanings,
            otter_outings: self.otter.outings,
            wolf_tours: self.wolf.tours,
            wolf_choruses: self.wolf.choruses,
            wolf_outings: self.wolf.outings,
            lynx_tours: self.lynx.tours,
            lynx_kills: u32::try_from(
                self.lynx.kills.min(u64::from(u32::MAX)),
            )
            .unwrap_or(u32::MAX),
            lynx_outings: self.lynx.outings,
            bear_tours: self.bear.tours,
            bear_emergences: self.bear.emergences,
            bear_outings: self.bear.outings,
            squirrel_tours: self.squirrel.tours,
            squirrel_sprouted: u32::try_from(
                self.squirrel.sprouted.min(u64::from(u32::MAX)),
            )
            .unwrap_or(u32::MAX),
            squirrel_outings: self.squirrel.outings,
            mole_tours: self.mole.tours,
            mole_hills: u32::try_from(
                self.mole.hills_raised.min(u64::from(u32::MAX)),
            )
            .unwrap_or(u32::MAX),
            mole_shifts: self.mole.shifts,
            crane_tours: self.crane.tours,
            crane_departures: self.crane.departures,
            crane_arrivals: self.crane.arrivals,
            weasel_tours: self.weasel.tours,
            weasel_kills: self.weasel.kills,
            weasel_dances: self.weasel.dances,
            boar_tours: self.boar.tours,
            boar_charges: self.boar.charges,
            boar_piglet_witnesses: self.boar.piglet_witnesses,
            ant_tours: self.ant.tours,
            ant_alarms: self.ant.alarms,
            ant_flights: self.ant.nuptial_flights,
            heron_tours: self.heron.tours,
            heron_alarms: self.heron.alarms,
            heron_catches: self.heron.catches,
        }
    }

    /// Every subsystem's own summary, in one place: the chronicle
    /// ledger pages wrap and paginate these instead of the frontends
    /// dumping them down the board.
    #[must_use]
    pub fn chronicle_detail_lines(&self) -> Vec<String> {
        let mut lines = self.director.summary_lines(self.score);
        lines.extend(self.ghost.summary_lines(self.score));
        lines.extend(self.contracts.summary_lines());
        lines.extend(self.rivals.summary_lines(self.food_eaten_session));
        lines.extend(self.danger.summary_lines());
        lines.extend(self.momentum.summary_lines());
        lines.extend(self.forage.summary_lines());
        lines.extend(self.remnant.summary_lines());
        lines.extend(self.coilcraft.summary_lines());
        lines.extend(self.hud_focus.summary_lines());
        lines.extend(self.wayfinder.summary_lines());
        lines.extend(self.reflex.summary_lines());
        lines.extend(self.territory.summary_lines());
        lines.extend(self.hunt.summary_lines());
        lines.extend(self.season.summary_lines());
        lines.extend(self.digestion.summary_lines());
        lines.extend(self.calm.summary_lines());
        lines.extend(self.input.summary_lines());
        lines.extend(self.shadow.summary_lines());
        lines.extend(self.conductor.summary_lines());
        lines.extend(self.serpent.summary_lines());
        lines.extend(self.scent.summary_lines());
        lines.extend(self.terrain.summary_lines());
        lines.extend(self.water.summary_lines());
        lines.extend(self.flora.summary_lines());
        lines.extend(self.wind.summary_lines());
        lines.extend(self.thermal.summary_lines());
        lines.extend(self.echo.summary_lines());
        lines.extend(self.decay.summary_lines());
        lines.extend(self.fire.summary_lines());
        lines.extend(self.mycelium.summary_lines());
        lines.extend(self.pollinator.summary_lines());
        lines.extend(self.aviary.summary_lines());
        lines.extend(self.burrow.summary_lines());
        lines.extend(self.dew.summary_lines());
        lines.extend(self.firefly.summary_lines());
        lines.extend(self.tide.summary_lines());
        lines.extend(self.butterfly.summary_lines());
        lines.extend(self.frog.summary_lines());
        lines.extend(self.dragonfly.summary_lines());
        lines.extend(self.snail.summary_lines());
        lines.extend(self.hedgehog.summary_lines());
        lines.extend(self.raccoon.summary_lines());
        lines.extend(self.skunk.summary_lines());
        lines.extend(self.opossum.summary_lines());
        lines.extend(self.porcupine.summary_lines());
        lines.extend(self.armadillo.summary_lines());
        lines.extend(self.platypus.summary_lines());
        lines.extend(self.pangolin.summary_lines());
        lines.extend(self.chameleon.summary_lines());
        lines.extend(self.axolotl.summary_lines());
        lines.extend(self.capybara.summary_lines());
        lines.extend(self.meerkat.summary_lines());
        lines.extend(self.kangaroo.summary_lines());
        lines.extend(self.wombat.summary_lines());
        lines.extend(self.echidna.summary_lines());
        lines.extend(self.koala.summary_lines());
        lines.extend(self.bilby.summary_lines());
        lines.extend(self.quokka.summary_lines());
        lines.extend(self.sugar_glider.summary_lines());
        lines.extend(self.devil.summary_lines());
        lines.extend(self.numbat.summary_lines());
        lines.extend(self.quoll.summary_lines());
        lines.extend(self.bandicoot.summary_lines());
        lines.extend(self.cricket.summary_lines());
        lines.extend(self.owl.summary_lines());
        lines.extend(self.deer.summary_lines());
        lines.extend(self.fox.summary_lines());
        lines.extend(self.rabbit.summary_lines());
        lines.extend(self.trophic.summary_lines());
        lines.extend(self.frost.summary_lines());
        lines.extend(self.beaver.summary_lines());
        lines.extend(self.aurora.summary_lines());
        lines.extend(self.badger.summary_lines());
        lines.extend(self.bat.summary_lines());
        lines.extend(self.otter.summary_lines());
        lines.extend(self.wolf.summary_lines());
        lines.extend(self.lynx.summary_lines());
        lines.extend(self.bear.summary_lines());
        lines.extend(self.squirrel.summary_lines());
        lines.extend(self.mole.summary_lines());
        lines.extend(self.crane.summary_lines());
        lines.extend(self.weasel.summary_lines());
        lines.extend(self.boar.summary_lines());
        lines.extend(self.ant.summary_lines());
        lines.extend(self.heron.summary_lines());
        lines.extend(self.chronicle.summary_lines());
        lines.extend(self.stats.expedition.summary_lines());
        lines.extend(self.replay.summary_lines());
        lines.extend(super::seed_summary_lines(
            &self.seed_code(),
            &self.fingerprint,
            &self.seed_store,
        ));
        if self.stats.accessibility.narration {
            lines.extend(self.announcer.summary_lines());
        }
        lines
    }

    /// The current debrief page at board width.
    #[must_use]
    pub fn chronicle_page_lines(&self) -> Vec<String> {
        let details = self.chronicle_detail_lines();
        self.chronicle.page_lines(&details, PAGE_WIDTH)
    }

    /// Chronicle tick: observe while playing, finalize on game over.
    /// Runs after every subsystem it listens to.
    pub fn update_chronicle(&mut self) {
        if !matches!(
            self.state,
            GameState::Playing | GameState::GameOver | GameState::GameWon
        ) {
            return;
        }
        let signals = self.chronicle_signals();
        let events = if matches!(self.state, GameState::GameOver | GameState::GameWon) {
            let cause = if self.state == GameState::GameWon {
                "Victory".to_string()
            } else if self.death_message.is_empty() {
                "Game over".to_string()
            } else {
                self.death_message.clone()
            };
            self.chronicle
                .finalize(&signals, &cause, self.director.grade())
        } else {
            self.chronicle.observe(&signals)
        };
        for event in events {
            match event {
                ChronicleEvent::Beat(beat) => {
                    self.emit_audio(AudioEvent::Chronicle {
                        moment: 2,
                        detail: beat.weight,
                    });
                    self.narrate(
                        self.tick_counter,
                        AnnouncementKind::Chronicle,
                        format!("Chronicle: {}", beat.headline),
                    );
                },
                ChronicleEvent::ObjectiveStarted(objective) => {
                    self.emit_audio(AudioEvent::Chronicle {
                        moment: 0,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        AnnouncementKind::Chronicle,
                        format!(
                            "Objective: {} ({})",
                            objective.label(),
                            objective.rationale
                        ),
                    );
                    self.chat_log.push_back((
                        format!("🎯 Objective: {}", objective.label()),
                        crate::color::Color::Cyan,
                    ));
                },
                ChronicleEvent::ObjectiveCompleted(objective) => {
                    self.emit_audio(AudioEvent::Chronicle {
                        moment: 1,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        AnnouncementKind::Chronicle,
                        format!("Objective complete: {}", objective.label()),
                    );
                    self.chat_log.push_back((
                        format!("🎯 Objective complete: {}", objective.label()),
                        crate::color::Color::Green,
                    ));
                },
                ChronicleEvent::Finale => {
                    self.emit_audio(AudioEvent::Chronicle {
                        moment: 3,
                        detail: 0,
                    });
                    let headline = self.chronicle.headline.clone();
                    let next = self
                        .chronicle
                        .next_objective
                        .as_ref()
                        .map_or_default(ChronicleObjective::label);
                    self.narrate(
                        self.tick_counter,
                        AnnouncementKind::Chronicle,
                        format!("{headline} Next objective: {next}"),
                    );
                },
            }
        }
    }

    /// `C` on the game-over screen: turn the chronicle page.
    pub fn cycle_chronicle_page(&mut self) -> usize {
        let details = self.chronicle_detail_lines();
        let page = self.chronicle.cycle_page(&details, PAGE_WIDTH);
        self.emit_audio(AudioEvent::Chronicle {
            moment: 4,
            detail: u8::try_from(page).unwrap_or(u8::MAX),
        });
        self.narrate(
            self.tick_counter,
            AnnouncementKind::Chronicle,
            format!(
                "Chronicle page {} of {}",
                page + 1,
                self.chronicle.page_count(&details, PAGE_WIDTH)
            ),
        );
        page
    }
}
