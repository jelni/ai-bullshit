//! Trophic Engine: the meadow finally adds up.
//!
//! Playtest evidence (2026-12-29, headless autopilot
//! runs, seeds 1-2): the meadow was full and nobody
//! could tell. Seed 1 ended at tick 167 and seed 2
//! at tick 525 with owls hunting 0, foxes hunting 0,
//! deer grazing 0, crickets singing 0, hedgehogs
//! foraging 0 — while rabbits grazed 6, butterflies
//! nectared, bees worked 42 bloom cells, birds flew,
//! and flora covered 63% of the board. Sixteen
//! living subsystems each reported their own HUD
//! segment and nothing anywhere said whether the
//! whole web was thriving, strained, or one missing
//! level from collapse, which group the rest of the
//! meadow leaned on, or where the levels actually
//! met. The fauna engines arrived one by one; the
//! food web they form never did.
//!
//! The Trophic Engine is that web, read live from
//! every living subsystem each tick:
//!
//! * **A census of sixteen groups in five levels.**
//!   Flora and bloom are the producers; bees,
//!   butterflies, crickets, snails, rabbits, and
//!   deer are the herbivores; frogs, dragonflies,
//!   hedgehogs, birds, and fireflies are the
//!   mesopredators; foxes and owls are the apex;
//!   mycelium and decay close the loop as the
//!   decomposers. Abundance and current activity
//!   are counted separately, so a sleeping level
//!   still counts toward diversity but not toward
//!   the living, working web.
//! * **Balance, diversity, and the pyramid.** One
//!   permille score folds level presence, group
//!   diversity, the share of groups actually active,
//!   and four pyramid ratios (herbivores to
//!   producers, mesopredators to herbivores, apex
//!   to mesopredators, decomposers to producers)
//!   against the shape a meadow wants. The state
//!   reads dormant, fragile, strained, balanced,
//!   thriving — or inverted, when the hunters
//!   outnumber everything they could hunt. A slow
//!   exponential average tracks the trend and the
//!   volatility, so a meadow wobbling around a good
//!   score reads differently from one holding it.
//! * **The keystone.** Every tick the engine asks
//!   what the balance would be with each group
//!   removed, and names the group whose absence
//!   costs the web most. When the keystone changes
//!   hands, that is announced: the meadow's load-
//!   bearing species is a fact the player can watch
//!   move from flora to rabbits to foxes as the
//!   seasons turn.
//! * **Hotspots where the levels meet.** Every
//!   animal sighting (and sampled producer and
//!   decomposer ground) splats its level into a
//!   small neighbourhood; cells where three or
//!   more levels overlap are hotspots, painted in
//!   terminal, web, and screenshot (`$` toggles).
//!   Sprinting through a strong hotspot scatters
//!   the meeting and breaks a building harmony;
//!   routing around it, or crossing gently, does
//!   not.
//! * **Harmony is a verb.** While the web is
//!   balanced or better, diverse, and you are not
//!   sprinting, a harmony builds; hold it and the
//!   meadow pays points scaled by balance and
//!   diversity. A web that falls fragile for a
//!   sustained stretch warns once per episode, and
//!   climbing back to balanced after that is a
//!   recovery worth announcing and chronicling.
//!
//! Pure arithmetic over the other engines' counts
//! and positions: the same meadow always adds up
//! the same way, in terminal, web, screenshot, and
//! replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Game, GameState, ScoreSource};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Living groups in the census.
pub const TROPHIC_GROUPS: usize = 16;
/// Trophic levels in the pyramid.
pub const TROPHIC_LEVELS: usize = 5;
/// Balance (permille) at which harmony can build.
pub const TROPHIC_HARMONY_BALANCE: u32 = 620;
/// Diverse groups harmony needs.
pub const TROPHIC_HARMONY_DIVERSITY: u32 = 9;
/// Quiet balanced ticks that complete a harmony.
pub const TROPHIC_HARMONY_TICKS: u32 = 180;
/// Balance below which the web is fragile.
pub const TROPHIC_FRAGILE_BALANCE: u32 = 320;
/// Fragile ticks before the warning fires.
pub const TROPHIC_FRAGILE_TICKS: u32 = 300;
/// Balance a fragile web must regain to recover.
pub const TROPHIC_RECOVERY_BALANCE: u32 = 580;
/// Levels overlapping that make a hotspot cell.
pub const TROPHIC_HOTSPOT_MIN: u8 = 3;
/// Hotspot strength sprinting scatters.
pub const TROPHIC_DISTURB_MIN: u8 = 4;
/// Ticks between disturbance announcements.
pub const TROPHIC_DISTURB_COOLDOWN: u32 = 600;
/// Ticks between keystone-shift announcements.
pub const TROPHIC_KEYSTONE_COOLDOWN: u32 = 900;
/// Neighbourhood radius a sighting splats into.
pub const TROPHIC_SPLAT_RADIUS: i32 = 1;

/// One level of the pyramid.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum TrophicLevel {
    #[default]
    Producer,
    Herbivore,
    Mesopredator,
    Apex,
    Decomposer,
}

impl TrophicLevel {
    pub const ALL: [Self; TROPHIC_LEVELS] = [
        Self::Producer,
        Self::Herbivore,
        Self::Mesopredator,
        Self::Apex,
        Self::Decomposer,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Producer => 0,
            Self::Herbivore => 1,
            Self::Mesopredator => 2,
            Self::Apex => 3,
            Self::Decomposer => 4,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Producer => "producers",
            Self::Herbivore => "herbivores",
            Self::Mesopredator => "mesopredators",
            Self::Apex => "apex hunters",
            Self::Decomposer => "decomposers",
        }
    }

    /// Short HUD tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Producer => "P",
            Self::Herbivore => "H",
            Self::Mesopredator => "M",
            Self::Apex => "A",
            Self::Decomposer => "D",
        }
    }

    /// Level colour (r, g, b): leaf, pollen,
    /// pond-teal, dusk-violet, soil.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Producer => (110, 190, 90),
            Self::Herbivore => (225, 195, 110),
            Self::Mesopredator => (95, 190, 185),
            Self::Apex => (165, 120, 210),
            Self::Decomposer => (165, 125, 90),
        }
    }
}

/// One living group in the census: a whole engine,
/// counted as one strand of the web.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum TrophicGroup {
    #[default]
    Flora,
    Pollinator,
    Butterfly,
    Cricket,
    Snail,
    Rabbit,
    Deer,
    Frog,
    Dragonfly,
    Hedgehog,
    Aviary,
    Firefly,
    Fox,
    Owl,
    Mycelium,
    Decay,
}

impl TrophicGroup {
    pub const ALL: [Self; TROPHIC_GROUPS] = [
        Self::Flora,
        Self::Pollinator,
        Self::Butterfly,
        Self::Cricket,
        Self::Snail,
        Self::Rabbit,
        Self::Deer,
        Self::Frog,
        Self::Dragonfly,
        Self::Hedgehog,
        Self::Aviary,
        Self::Firefly,
        Self::Fox,
        Self::Owl,
        Self::Mycelium,
        Self::Decay,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Flora => 0,
            Self::Pollinator => 1,
            Self::Butterfly => 2,
            Self::Cricket => 3,
            Self::Snail => 4,
            Self::Rabbit => 5,
            Self::Deer => 6,
            Self::Frog => 7,
            Self::Dragonfly => 8,
            Self::Hedgehog => 9,
            Self::Aviary => 10,
            Self::Firefly => 11,
            Self::Fox => 12,
            Self::Owl => 13,
            Self::Mycelium => 14,
            Self::Decay => 15,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Flora => "flora",
            Self::Pollinator => "bees",
            Self::Butterfly => "butterflies",
            Self::Cricket => "crickets",
            Self::Snail => "snails",
            Self::Rabbit => "rabbits",
            Self::Deer => "deer",
            Self::Frog => "frogs",
            Self::Dragonfly => "dragonflies",
            Self::Hedgehog => "hedgehogs",
            Self::Aviary => "birds",
            Self::Firefly => "fireflies",
            Self::Fox => "foxes",
            Self::Owl => "owls",
            Self::Mycelium => "mycelium",
            Self::Decay => "decay",
        }
    }

    /// The level this group feeds at. Bees are
    /// counted with the herbivores they graze
    /// alongside; birds, eating seed and insect
    /// alike, sit with the mesopredators.
    #[must_use]
    pub const fn level(self) -> TrophicLevel {
        match self {
            Self::Flora => TrophicLevel::Producer,
            Self::Pollinator
            | Self::Butterfly
            | Self::Cricket
            | Self::Snail
            | Self::Rabbit
            | Self::Deer => TrophicLevel::Herbivore,
            Self::Frog
            | Self::Dragonfly
            | Self::Hedgehog
            | Self::Aviary
            | Self::Firefly => TrophicLevel::Mesopredator,
            Self::Fox | Self::Owl => TrophicLevel::Apex,
            Self::Mycelium | Self::Decay => {
                TrophicLevel::Decomposer
            },
        }
    }
}

/// The web's reading of itself right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum TrophicState {
    #[default]
    Dormant,
    Fragile,
    Strained,
    Balanced,
    Thriving,
    Inverted,
}

impl TrophicState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dormant => "dormant",
            Self::Fragile => "fragile",
            Self::Strained => "strained",
            Self::Balanced => "balanced",
            Self::Thriving => "thriving",
            Self::Inverted => "inverted",
        }
    }
}

/// One tick's census: abundance and current
/// activity per group, in `TrophicGroup::ALL`
/// order. Abundance is who is alive (scaled for
/// ground-cover groups); activity is who is
/// actually working right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(default)]
pub struct TrophicCensus {
    pub abundance: [u32; TROPHIC_GROUPS],
    pub activity: [u32; TROPHIC_GROUPS],
}

impl TrophicCensus {
    /// Abundance summed per level.
    #[must_use]
    pub fn levels(&self) -> [u32; TROPHIC_LEVELS] {
        let mut levels = [0u32; TROPHIC_LEVELS];
        for group in TrophicGroup::ALL {
            levels[group.level().index()] = levels
                [group.level().index()]
            .saturating_add(self.abundance[group.index()]);
        }
        levels
    }

    /// Groups present at all.
    #[must_use]
    pub fn diversity(&self) -> u32 {
        u32::try_from(
            self.abundance.iter().filter(|&&n| n > 0).count(),
        )
        .unwrap_or(0)
    }

    /// Groups doing something right now.
    #[must_use]
    pub fn active_groups(&self) -> u32 {
        u32::try_from(
            self.activity.iter().filter(|&&n| n > 0).count(),
        )
        .unwrap_or(0)
    }

    /// Everyone counted, all levels.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.abundance.iter().copied().sum()
    }

    /// The same census with one group removed:
    /// the keystone question, asked of every group.
    #[must_use]
    pub const fn without(
        &self,
        group: TrophicGroup,
    ) -> Self {
        let mut census = *self;
        census.abundance[group.index()] = 0;
        census.activity[group.index()] = 0;
        census
    }
}

/// One located strand of the web, for hotspots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrophicSighting {
    pub pos: Point,
    pub level: TrophicLevel,
}

/// How close a pyramid ratio sits to the shape a
/// meadow wants, 0..=100: full marks at the ideal
/// permille, fading linearly to nothing at twice
/// the ideal or at zero.
#[must_use]
pub const fn trophic_ratio_score(
    upper: u32,
    lower: u32,
    ideal_permille: u32,
) -> u32 {
    if lower == 0 || ideal_permille == 0 {
        return 0;
    }
    let actual = upper.saturating_mul(1_000) / lower;
    let distance = actual.abs_diff(ideal_permille);
    let share = distance.saturating_mul(100) / ideal_permille;
    100u32.saturating_sub(if share > 100 { 100 } else { share })
}

/// The balance of the whole web, permille:
/// level presence (250), group diversity (200),
/// the share of present groups actually active
/// (150), and the four pyramid ratios (400).
#[must_use]
pub fn trophic_balance_permille(
    census: &TrophicCensus,
) -> u32 {
    let levels = census.levels();
    let diversity = census.diversity();
    if diversity == 0 {
        return 0;
    }
    let presence = u32::try_from(
        levels.iter().filter(|&&n| n > 0).count(),
    )
    .unwrap_or(0)
        * 50;
    let diversity_score =
        diversity * 200 / 16;
    let activity_score =
        census.active_groups().min(diversity) * 150
            / diversity;
    let pyramid = trophic_ratio_score(
        levels[TrophicLevel::Herbivore.index()],
        levels[TrophicLevel::Producer.index()],
        450,
    ) + trophic_ratio_score(
        levels[TrophicLevel::Mesopredator.index()],
        levels[TrophicLevel::Herbivore.index()],
        550,
    ) + trophic_ratio_score(
        levels[TrophicLevel::Apex.index()],
        levels[TrophicLevel::Mesopredator.index()],
        350,
    ) + trophic_ratio_score(
        levels[TrophicLevel::Decomposer.index()],
        levels[TrophicLevel::Producer.index()],
        250,
    );
    (presence + diversity_score + activity_score + pyramid)
        .min(1_000)
}

/// The state a balance and census read as.
/// Inverted outranks the score: hunters who
/// outnumber everything they could hunt are a
/// pyramid standing on its point, however diverse.
#[must_use]
pub fn trophic_state(
    balance: u32,
    census: &TrophicCensus,
) -> TrophicState {
    let levels = census.levels();
    let apex = levels[TrophicLevel::Apex.index()];
    let prey = levels[TrophicLevel::Herbivore.index()]
        .saturating_add(
            levels[TrophicLevel::Mesopredator.index()],
        );
    if census.diversity() < 4 || census.total() == 0 {
        return TrophicState::Dormant;
    }
    if apex > 0 && apex >= prey {
        return TrophicState::Inverted;
    }
    match balance {
        750.. => TrophicState::Thriving,
        580.. => TrophicState::Balanced,
        400.. => TrophicState::Strained,
        _ => TrophicState::Fragile,
    }
}

/// The keystone group: whose removal costs the
/// balance most, and by how much. Ties break
/// toward the earlier group in census order, so
/// the answer is deterministic.
#[must_use]
pub fn trophic_keystone(
    census: &TrophicCensus,
) -> Option<(TrophicGroup, u32)> {
    let balance = trophic_balance_permille(census);
    let mut best: Option<(TrophicGroup, u32)> = None;
    for group in TrophicGroup::ALL {
        if census.abundance[group.index()] == 0 {
            continue;
        }
        let drop = balance.saturating_sub(
            trophic_balance_permille(&census.without(group)),
        );
        if best.is_none_or(|(_, best_drop)| drop > best_drop)
        {
            best = Some((group, drop));
        }
    }
    best
}

/// Points one completed harmony pays: the web's
/// diversity, plus its balance in fortieths.
#[must_use]
pub const fn trophic_harmony_points(
    balance: u32,
    diversity: u32,
) -> u32 {
    diversity + balance / 40
}

/// Something the trophic engine wants announced
/// or applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrophicEvent {
    /// A harmony held and paid.
    Harmony {
        points: u32,
        total: u32,
        balance: u32,
        diversity: u32,
    },
    /// A fragile web climbed back to balanced.
    Recovery { balance: u32 },
    /// The web has been fragile a sustained
    /// stretch; warned once per episode.
    Fragile { balance: u32, missing: TrophicLevel },
    /// Sprinting scattered a strong hotspot.
    Disturbed { hotspot: u8, total: u32 },
    /// The keystone changed hands.
    Keystone { group: TrophicGroup, drop: u32 },
    /// More groups present than ever this run.
    DiversityPeak { diversity: u32 },
}

/// The web's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus harmony/fragile latches, like neighbouring engines"
)]
#[serde(default)]
pub struct TrophicEngine {
    /// Hotspot marks visible (`$` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Hotspot strength per cell (levels meeting
    /// there, 0 below `TROPHIC_HOTSPOT_MIN`),
    /// recomputed every tick.
    pub hotspot: Vec<u8>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The last census taken.
    pub census: TrophicCensus,
    /// Abundance per level as of the last tick.
    pub levels: [u32; TROPHIC_LEVELS],
    /// Balance permille as of the last tick.
    pub balance: u32,
    /// Slow average of the balance (permille),
    /// the meadow's recent memory of itself.
    pub balance_ema: i32,
    /// Balance minus its slow average: rising or
    /// falling, and by how much.
    pub trend: i32,
    /// Slow average of the balance's tick-to-tick
    /// movement: how much the web wobbles.
    pub volatility: u32,
    /// Groups present / active as of the last tick.
    pub diversity: u32,
    pub active_groups: u32,
    /// The group the web leans on most.
    pub keystone: Option<TrophicGroup>,
    /// Balance that group is holding up.
    pub keystone_drop: u32,
    /// The web's state as of the last tick.
    pub state: TrophicState,
    /// Hotspot cells as of the last tick.
    pub hotspot_cells: u32,
    /// Hotspot strength under the head.
    pub head_hotspot: u8,
    /// Quiet balanced ticks toward a harmony.
    pub harmony_streak: u32,
    /// Whether a harmony is currently building.
    pub keeping_harmony: bool,
    /// Consecutive fragile ticks.
    pub fragile_streak: u32,
    /// Inside a fragile episode already warned
    /// about; recovery ends the episode.
    pub was_fragile: bool,
    // Run ledger.
    pub ticks: u64,
    pub harmonies: u32,
    pub harmony_points: u32,
    pub recoveries: u32,
    pub fragile_episodes: u32,
    pub disturbances: u32,
    pub keystone_shifts: u32,
    pub diversity_peak: u32,
    pub balance_peak: u32,
    pub balance_sum: u64,
    pub thriving_ticks: u32,
    pub balanced_ticks: u32,
    pub peak_hotspot_cells: u32,
    pub toggles: u32,
    disturb_cooldown: u32,
    keystone_cooldown: u32,
    prev_balance: u32,
}

impl Default for TrophicEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            hotspot: Vec::new(),
            generated: false,
            head: Point::default(),
            census: TrophicCensus::default(),
            levels: [0; TROPHIC_LEVELS],
            balance: 0,
            balance_ema: 0,
            trend: 0,
            volatility: 0,
            diversity: 0,
            active_groups: 0,
            keystone: None,
            keystone_drop: 0,
            state: TrophicState::Dormant,
            hotspot_cells: 0,
            head_hotspot: 0,
            harmony_streak: 0,
            keeping_harmony: false,
            fragile_streak: 0,
            was_fragile: false,
            ticks: 0,
            harmonies: 0,
            harmony_points: 0,
            recoveries: 0,
            fragile_episodes: 0,
            disturbances: 0,
            keystone_shifts: 0,
            diversity_peak: 0,
            balance_peak: 0,
            balance_sum: 0,
            thriving_ticks: 0,
            balanced_ticks: 0,
            peak_hotspot_cells: 0,
            toggles: 0,
            disturb_cooldown: 0,
            keystone_cooldown: 0,
            prev_balance: 0,
        }
    }
}

impl TrophicEngine {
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

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.hotspot.len() == self.cells()
            && !self.hotspot.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        let keep = self.seed == seed;
        let census = if keep {
            self.census
        } else {
            TrophicCensus::default()
        };
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.census = census;
        self.hotspot = vec![0; self.cells()];
        self.generated = true;
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.hotspot.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn hotspot_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.hotspot.get(idx).copied())
            .unwrap_or(0)
    }

    /// Mean balance over the run so far.
    #[must_use]
    pub fn mean_balance(&self) -> u32 {
        if self.ticks == 0 {
            return 0;
        }
        u32::try_from(self.balance_sum / self.ticks)
            .unwrap_or(1_000)
    }

    /// The emptiest level: the one a fragile web
    /// is missing most.
    #[must_use]
    pub fn missing_level(&self) -> TrophicLevel {
        TrophicLevel::ALL
            .into_iter()
            .min_by_key(|level| self.levels[level.index()])
            .unwrap_or(TrophicLevel::Producer)
    }

    /// One tick of the web: take the census, read
    /// the balance and the keystone, splat the
    /// sightings into hotspots, and advance the
    /// harmony / fragile / recovery arcs.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: census, pyramid, hotspots, arcs"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        census: TrophicCensus,
        sightings: &[TrophicSighting],
    ) -> Vec<TrophicEvent> {
        let mut events = Vec::new();
        if self.hotspot.len() != self.cells() {
            self.hotspot = vec![0; self.cells()];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.census = census;
        self.levels = census.levels();
        self.diversity = census.diversity();
        self.active_groups = census.active_groups();
        self.balance = trophic_balance_permille(&census);
        self.state = trophic_state(self.balance, &census);
        self.balance_peak = self.balance_peak.max(self.balance);
        self.balance_sum = self
            .balance_sum
            .saturating_add(u64::from(self.balance));
        match self.state {
            TrophicState::Thriving => {
                self.thriving_ticks =
                    self.thriving_ticks.saturating_add(1);
                self.balanced_ticks =
                    self.balanced_ticks.saturating_add(1);
            },
            TrophicState::Balanced => {
                self.balanced_ticks =
                    self.balanced_ticks.saturating_add(1);
            },
            _ => {},
        }
        // Trend and volatility: a slow average the
        // balance is read against, seeded by the
        // first real census so a fresh run does not
        // read as a recovery from nothing.
        let balance_i = i32::try_from(self.balance).unwrap_or(0);
        if self.ticks == 1 {
            self.balance_ema = balance_i;
        } else {
            self.balance_ema +=
                (balance_i - self.balance_ema) / 64;
            let movement =
                self.balance.abs_diff(self.prev_balance);
            self.volatility = self
                .volatility
                .saturating_add(movement)
                .saturating_sub(self.volatility / 32);
        }
        self.prev_balance = self.balance;
        self.trend = balance_i - self.balance_ema;

        // Diversity peak: a new strand in the web.
        if self.diversity > self.diversity_peak {
            let first = self.diversity_peak == 0;
            self.diversity_peak = self.diversity;
            if !first && self.diversity >= 10 {
                events.push(TrophicEvent::DiversityPeak {
                    diversity: self.diversity,
                });
            }
        }

        // Keystone: who the web leans on, and when
        // that changes hands.
        let (keystone, drop) = trophic_keystone(&census)
            .map_or((None, 0), |(group, drop)| {
                (Some(group), drop)
            });
        if keystone != self.keystone {
            let had_keystone = self.keystone.is_some();
            self.keystone = keystone;
            if had_keystone
                && let Some(group) = keystone
                && self.keystone_cooldown == 0
            {
                self.keystone_shifts =
                    self.keystone_shifts.saturating_add(1);
                self.keystone_cooldown =
                    TROPHIC_KEYSTONE_COOLDOWN;
                events.push(TrophicEvent::Keystone {
                    group,
                    drop,
                });
            }
        }
        self.keystone_drop = drop;
        self.keystone_cooldown =
            self.keystone_cooldown.saturating_sub(1);

        // Hotspots: splat each sighting's level
        // into its neighbourhood; cells where
        // enough levels overlap are meetings.
        let mut mask = vec![0u8; self.cells()];
        for sighting in sightings {
            let bit = 1u8 << sighting.level.index();
            for dy in -TROPHIC_SPLAT_RADIUS
                ..=TROPHIC_SPLAT_RADIUS
            {
                for dx in -TROPHIC_SPLAT_RADIUS
                    ..=TROPHIC_SPLAT_RADIUS
                {
                    let x = i32::from(sighting.pos.x) + dx;
                    let y = i32::from(sighting.pos.y) + dy;
                    if x < 1
                        || y < 1
                        || x + 1 >= i32::from(self.width)
                        || y + 1 >= i32::from(self.height)
                    {
                        continue;
                    }
                    #[expect(
                        clippy::cast_sign_loss,
                        reason = "bounds checked above"
                    )]
                    let idx = y as usize
                        * usize::from(self.width)
                        + x as usize;
                    if let Some(cell) = mask.get_mut(idx) {
                        *cell |= bit;
                    }
                }
            }
        }
        self.hotspot_cells = 0;
        for (cell, &bits) in self.hotspot.iter_mut().zip(&mask) {
            let strength =
                u8::try_from(bits.count_ones()).unwrap_or(5);
            *cell = if strength >= TROPHIC_HOTSPOT_MIN {
                strength
            } else {
                0
            };
            if *cell > 0 {
                self.hotspot_cells += 1;
            }
        }
        self.peak_hotspot_cells =
            self.peak_hotspot_cells.max(self.hotspot_cells);
        self.head_hotspot = self.hotspot_at(head);

        // Disturbance: sprinting through a strong
        // meeting scatters it and breaks harmony.
        self.disturb_cooldown =
            self.disturb_cooldown.saturating_sub(1);
        if sprinting
            && self.head_hotspot >= TROPHIC_DISTURB_MIN
            && self.disturb_cooldown == 0
        {
            self.disturbances =
                self.disturbances.saturating_add(1);
            self.disturb_cooldown = TROPHIC_DISTURB_COOLDOWN;
            self.harmony_streak = 0;
            events.push(TrophicEvent::Disturbed {
                hotspot: self.head_hotspot,
                total: self.disturbances,
            });
        }

        // Harmony: a balanced, diverse web and a
        // player not sprinting through it.
        self.keeping_harmony = self.balance
            >= TROPHIC_HARMONY_BALANCE
            && self.diversity >= TROPHIC_HARMONY_DIVERSITY
            && !sprinting
            && self.state != TrophicState::Inverted;
        if self.keeping_harmony {
            self.harmony_streak =
                self.harmony_streak.saturating_add(1);
            if self.harmony_streak >= TROPHIC_HARMONY_TICKS {
                self.harmony_streak = 0;
                self.harmonies =
                    self.harmonies.saturating_add(1);
                let points = trophic_harmony_points(
                    self.balance,
                    self.diversity,
                );
                self.harmony_points =
                    self.harmony_points.saturating_add(points);
                events.push(TrophicEvent::Harmony {
                    points,
                    total: self.harmonies,
                    balance: self.balance,
                    diversity: self.diversity,
                });
            }
        } else if self.balance < TROPHIC_HARMONY_BALANCE
            || self.diversity < TROPHIC_HARMONY_DIVERSITY
        {
            // The web itself broke the harmony;
            // merely sprinting only pauses it (the
            // disturbance above is what resets it).
            self.harmony_streak = 0;
        }

        // Fragile episodes and recoveries.
        if self.balance < TROPHIC_FRAGILE_BALANCE
            && self.state != TrophicState::Dormant
        {
            self.fragile_streak =
                self.fragile_streak.saturating_add(1);
            if self.fragile_streak >= TROPHIC_FRAGILE_TICKS
                && !self.was_fragile
            {
                self.was_fragile = true;
                self.fragile_episodes =
                    self.fragile_episodes.saturating_add(1);
                events.push(TrophicEvent::Fragile {
                    balance: self.balance,
                    missing: self.missing_level(),
                });
            }
        } else {
            self.fragile_streak = 0;
            if self.was_fragile
                && self.balance >= TROPHIC_RECOVERY_BALANCE
            {
                self.was_fragile = false;
                self.recoveries =
                    self.recoveries.saturating_add(1);
                events.push(TrophicEvent::Recovery {
                    balance: self.balance,
                });
            }
        }
        events
    }

    /// Board glyph at a cell: the meeting of
    /// levels, brighter the more of them meet.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        match self.hotspot_at(point) {
            5 => Some('✦'),
            4 => Some('✧'),
            3 => Some('·'),
            _ => None,
        }
    }

    /// Glyph colour (r, g, b) at a cell: teal
    /// where three levels meet, gold where the
    /// whole web does.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        match self.hotspot_at(point) {
            5 => Some((240, 210, 110)),
            4 => Some((150, 220, 160)),
            3 => Some((95, 190, 185)),
            _ => None,
        }
    }

    /// Web/screenshot wash: hotspot strength as a
    /// green-to-gold glow. Same model both
    /// renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let strength = self.hotspot_at(point);
        if strength < TROPHIC_HOTSPOT_MIN {
            return None;
        }
        let color = self.color_at(point)?;
        Some((
            color,
            f32::from(strength).mul_add(0.05, 0.02),
        ))
    }

    /// Always-visible HUD segment while supported.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let keystone = self
            .keystone
            .map_or("none", TrophicGroup::name);
        format!(
            "🕸 {} · balance {}‰ · diversity {}/{} ({} active) · P{} H{} M{} A{} D{} · keystone {} (+{}) · hotspots {} [$]",
            self.state.name(),
            self.balance,
            self.diversity,
            TROPHIC_GROUPS,
            self.active_groups,
            self.levels[TrophicLevel::Producer.index()],
            self.levels[TrophicLevel::Herbivore.index()],
            self.levels[TrophicLevel::Mesopredator.index()],
            self.levels[TrophicLevel::Apex.index()],
            self.levels[TrophicLevel::Decomposer.index()],
            keystone,
            self.keystone_drop,
            self.hotspot_cells,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.harmonies >= 3 && self.diversity_peak >= 14 {
            "Meadow Keeper"
        } else if self.harmonies >= 1 || self.recoveries >= 1 {
            "Web Tender"
        } else if self.diversity_peak >= 12
            || self.balance_peak >= 750
        {
            "Pyramid Watcher"
        } else if self.diversity_peak >= 8 {
            "Strand Counter"
        } else {
            "Single-Thread Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🕸 Trophic: {} harmony(ies) +{} pts, {} recovery(ies), {} fragile episode(s), {} disturbance(s), {} keystone shift(s), diversity peak {}/{}, balance peak {}‰ mean {}‰ trend {:+} volatility {}, {} thriving / {} balanced tick(s), peak {} hotspot cell(s), keystone {} — {}",
            self.harmonies,
            self.harmony_points,
            self.recoveries,
            self.fragile_episodes,
            self.disturbances,
            self.keystone_shifts,
            self.diversity_peak,
            TROPHIC_GROUPS,
            self.balance_peak,
            self.mean_balance(),
            self.trend,
            self.volatility,
            self.thriving_ticks,
            self.balanced_ticks,
            self.peak_hotspot_cells,
            self.keystone.map_or("none", TrophicGroup::name),
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// trophic fields if they are stale.
    pub fn ensure_trophic(&mut self) {
        self.ensure_rabbit();
        self.trophic
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the trophic hotspot marks (`$`),
    /// with audio, narration, and chat
    /// confirmation like every view verb.
    pub fn toggle_trophic_view(&mut self) -> bool {
        self.ensure_trophic();
        let view = self.trophic.toggle_view();
        self.emit_audio(AudioEvent::Trophic {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Trophic,
            if view {
                format!(
                    "Trophic view on: the web is {}, balance {} permille, diversity {} of {} groups ({} active), keystone {}; hotspots mark where three or more levels meet — hold a balanced web without sprinting to build harmony",
                    self.trophic.state.name(),
                    self.trophic.balance,
                    self.trophic.diversity,
                    TROPHIC_GROUPS,
                    self.trophic.active_groups,
                    self.trophic
                        .keystone
                        .map_or("none", TrophicGroup::name),
                )
            } else {
                "Trophic view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Trophic: hotspot marks {} ($ toggles; the whole food web in one balance, keystone, and meeting places).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// Trophic tick (see `trophic.rs`): the census
    /// over every living subsystem, taken after
    /// the rabbit colony has grazed and before
    /// the Chronicle distils the tick.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: census of sixteen groups, every event narrated"
    )]
    pub fn update_trophic(&mut self) {
        if self.state != GameState::Playing
            || !TrophicEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_trophic();
        let head = self.snake.head();

        // Ground-cover groups are counted in
        // scaled cells so they sit on the same
        // scale as animal head-counts.
        let cells = |n: usize| {
            u32::try_from(n).unwrap_or(u32::MAX)
        };
        let flora_cells = cells(
            self.flora
                .density
                .iter()
                .filter(|&&d| d >= 2)
                .count(),
        );
        let bloom_cells = cells(
            self.pollinator
                .bloom
                .iter()
                .filter(|&&b| b > 0)
                .count(),
        );
        let hyphae_cells = cells(
            self.mycelium
                .hyphae
                .iter()
                .filter(|&&h| h > 0)
                .count(),
        );
        let fruit_cells = cells(
            self.mycelium
                .fruit
                .iter()
                .filter(|&&f| f > 0)
                .count(),
        );
        let fertile_cells = cells(
            self.decay
                .fertility
                .iter()
                .filter(|&&f| f >= 4)
                .count(),
        );
        let remains_cells = cells(
            self.decay
                .remains
                .iter()
                .filter(|&&r| r > 0)
                .count(),
        );

        let mut census = TrophicCensus::default();
        let mut set = |group: TrophicGroup,
                       abundance: u32,
                       activity: u32| {
            census.abundance[group.index()] = abundance;
            census.activity[group.index()] = activity;
        };
        set(
            TrophicGroup::Flora,
            flora_cells / 4 + bloom_cells / 8,
            flora_cells / 8,
        );
        set(
            TrophicGroup::Pollinator,
            u32::try_from(self.pollinator.bees.len())
                .unwrap_or(u32::MAX),
            u32::try_from(self.pollinator.bees.len())
                .unwrap_or(u32::MAX),
        );
        set(
            TrophicGroup::Butterfly,
            self.butterfly.adults,
            self.butterfly.flying + self.butterfly.nectaring,
        );
        set(
            TrophicGroup::Cricket,
            self.cricket.adults,
            self.cricket.singing,
        );
        set(
            TrophicGroup::Snail,
            self.snail.adults,
            self.snail.grazing,
        );
        set(
            TrophicGroup::Rabbit,
            self.rabbit.adults,
            self.rabbit.grazing,
        );
        set(
            TrophicGroup::Deer,
            self.deer.adults,
            self.deer.grazing,
        );
        set(
            TrophicGroup::Frog,
            self.frog.adults,
            self.frog.calling,
        );
        set(
            TrophicGroup::Dragonfly,
            self.dragonfly.adults,
            self.dragonfly.hawking,
        );
        set(
            TrophicGroup::Hedgehog,
            self.hedgehog.adults,
            self.hedgehog.foraging,
        );
        set(
            TrophicGroup::Aviary,
            u32::try_from(self.aviary.birds.len())
                .unwrap_or(u32::MAX),
            self.aviary.flying_count(),
        );
        set(
            TrophicGroup::Firefly,
            u32::try_from(self.firefly.flies.len())
                .unwrap_or(u32::MAX),
            self.firefly.flashing,
        );
        set(
            TrophicGroup::Fox,
            self.fox.adults,
            self.fox.hunting,
        );
        set(
            TrophicGroup::Owl,
            self.owl.adults,
            self.owl.hunting,
        );
        set(
            TrophicGroup::Mycelium,
            hyphae_cells / 4,
            fruit_cells / 2,
        );
        set(
            TrophicGroup::Decay,
            fertile_cells / 8 + remains_cells / 16,
            fertile_cells / 16,
        );

        // Sightings: every animal, plus sampled
        // producer and decomposer ground so those
        // levels can meet the others without
        // painting the whole board.
        let mut sightings: Vec<TrophicSighting> = Vec::new();
        let mut sight = |pos: Point, level: TrophicLevel| {
            sightings.push(TrophicSighting { pos, level });
        };
        for bee in &self.pollinator.bees {
            sight(bee.pos, TrophicLevel::Herbivore);
        }
        for animal in &self.butterfly.population {
            sight(animal.pos, TrophicLevel::Herbivore);
        }
        for animal in &self.cricket.population {
            sight(animal.pos, TrophicLevel::Herbivore);
        }
        for animal in &self.snail.population {
            sight(animal.pos, TrophicLevel::Herbivore);
        }
        for animal in &self.rabbit.population {
            sight(animal.pos, TrophicLevel::Herbivore);
        }
        for animal in &self.deer.population {
            sight(animal.pos, TrophicLevel::Herbivore);
        }
        for animal in &self.frog.population {
            sight(animal.pos, TrophicLevel::Mesopredator);
        }
        for animal in &self.dragonfly.population {
            sight(animal.pos, TrophicLevel::Mesopredator);
        }
        for animal in &self.hedgehog.population {
            sight(animal.pos, TrophicLevel::Mesopredator);
        }
        for bird in &self.aviary.birds {
            sight(bird.pos, TrophicLevel::Mesopredator);
        }
        for fly in &self.firefly.flies {
            sight(fly.pos, TrophicLevel::Mesopredator);
        }
        for animal in &self.fox.population {
            sight(animal.pos, TrophicLevel::Apex);
        }
        for animal in &self.owl.population {
            sight(animal.pos, TrophicLevel::Apex);
        }
        let width = usize::from(self.width).max(1);
        for (idx, &density) in
            self.flora.density.iter().enumerate()
        {
            if density >= 6
                && (idx % width * 7 + idx / width * 13) % 5
                    == 0
            {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "board coords fit u16"
                )]
                sight(
                    Point {
                        x: (idx % width) as u16,
                        y: (idx / width) as u16,
                    },
                    TrophicLevel::Producer,
                );
            }
        }
        for (idx, &hyphae) in
            self.mycelium.hyphae.iter().enumerate()
        {
            if hyphae >= 4
                && (idx % width * 11 + idx / width * 5) % 5
                    == 0
            {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "board coords fit u16"
                )]
                sight(
                    Point {
                        x: (idx % width) as u16,
                        y: (idx / width) as u16,
                    },
                    TrophicLevel::Decomposer,
                );
            }
        }

        let events = self.trophic.on_tick(
            head,
            self.is_sprinting,
            census,
            &sightings,
        );
        for event in events {
            match event {
                TrophicEvent::Harmony {
                    points,
                    total,
                    balance,
                    diversity,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Trophic {
                        moment: 0,
                        detail: u8::try_from(
                            (balance / 70).min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🕸 HARMONY +{points}"),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Trophic,
                        format!(
                            "Harmony held: the web balanced at {balance} permille across {diversity} groups, +{points} points ({total} harmonies this run)"
                        ),
                    );
                },
                TrophicEvent::Recovery { balance } => {
                    self.emit_audio(AudioEvent::Trophic {
                        moment: 1,
                        detail: 8,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🕸 WEB RECOVERED".to_string(),
                        crate::color::Color::Green,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Trophic,
                        format!(
                            "The food web recovered to {balance} permille after its fragile stretch"
                        ),
                    );
                },
                TrophicEvent::Fragile { balance, missing } => {
                    self.emit_audio(AudioEvent::Trophic {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Trophic,
                        format!(
                            "The food web is fragile at {balance} permille; the {} are missing most",
                            missing.name()
                        ),
                    );
                },
                TrophicEvent::Disturbed { hotspot, total } => {
                    self.emit_audio(AudioEvent::Trophic {
                        moment: 2,
                        detail: hotspot,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Trophic,
                        format!(
                            "Sprinting scattered a meeting of {hotspot} trophic levels ({total} disturbance(s) this run)"
                        ),
                    );
                },
                TrophicEvent::Keystone { group, drop } => {
                    self.emit_audio(AudioEvent::Trophic {
                        moment: 1,
                        detail: u8::try_from(drop.min(15))
                            .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Trophic,
                        format!(
                            "The keystone shifted: the web now leans most on the {} (holding up {drop} permille of balance)",
                            group.name()
                        ),
                    );
                },
                TrophicEvent::DiversityPeak { diversity } => {
                    self.emit_audio(AudioEvent::Trophic {
                        moment: 1,
                        detail: u8::try_from(
                            diversity.min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Trophic,
                        format!(
                            "Diversity peak: {diversity} of {TROPHIC_GROUPS} living groups present at once"
                        ),
                    );
                },
            }
        }
    }
}
